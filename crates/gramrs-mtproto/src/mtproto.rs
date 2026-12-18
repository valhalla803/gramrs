use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gramrs_crypto::{
    aes_ige_decrypt, aes_ige_encrypt, check_dh_prime_and_g, check_g_a_or_b, factorize_pq,
    find_matching_key, key_fingerprint, rsa_pad_encrypt, sha1, tmp_aes_key_iv, AuthKey,
};
use num_bigint::BigUint;
use rand::{Rng, RngExt};

use crate::tl::{TlReader, TlWriter};
use crate::transport::IntermediateTransport;

const REQ_PQ_MULTI: u32 = 0xbe7e_8ef1;
const RES_PQ: u32 = 0x0516_2463;
const P_Q_INNER_DATA_DC: u32 = 0xa9f5_5f95;
const REQ_DH_PARAMS: u32 = 0xd712_e4be;
const SERVER_DH_PARAMS_OK: u32 = 0xd0e8_075c;
const SERVER_DH_INNER_DATA: u32 = 0xb589_0dba;
const CLIENT_DH_INNER_DATA: u32 = 0x6643_b654;
const SET_CLIENT_DH_PARAMS: u32 = 0xf504_5f1f;
const DH_GEN_OK: u32 = 0x3bcb_f734;
const PING: u32 = 0x7abe_77ec;
const PONG: u32 = 0x3477_73c5;

/// Generates a strictly monotonic MTProto message ID (sub-second precision, divisible by 4).
pub fn generate_msg_id(time_offset: i32) -> i64 {
    static LAST_ID: AtomicI64 = AtomicI64::new(0);

    let dur = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX_EPOCH");
    let secs = (dur.as_secs() as i64) + (time_offset as i64);
    let frac = ((dur.subsec_nanos() as i64) << 32) / 1_000_000_000;
    let candidate = ((secs << 32) | (frac & 0xffff_fffc)) & !3;

    loop {
        let prev = LAST_ID.load(Ordering::Relaxed);
        let next = if candidate > prev { candidate } else { prev + 4 };
        if LAST_ID
            .compare_exchange_weak(prev, next, Ordering::SeqCst, Ordering::Relaxed)
            .is_ok()
        {
            return next;
        }
    }
}

/// Wraps a payload in an unencrypted MTProto message (used only during DH key exchange).
pub fn pack_unencrypted(payload: &[u8]) -> Vec<u8> {
    let mut w = TlWriter::new();
    w.write_i64(0);
    w.write_i64(generate_msg_id(0));
    w.write_i32(payload.len() as i32);
    w.write_raw(payload);
    w.into_bytes()
}

fn unpack_unencrypted(packet: &[u8]) -> Result<&[u8], String> {
    if packet.len() == 4 {
        let code = i32::from_le_bytes(packet[0..4].try_into().unwrap());
        return Err(format!("MTProto transport error from server: {code}"));
    }
    if packet.len() < 20 {
        return Err(format!(
            "unencrypted packet too short: {} bytes",
            packet.len()
        ));
    }
    let len = i32::from_le_bytes(packet[16..20].try_into().unwrap()) as usize;
    if 20 + len > packet.len() {
        return Err(format!("invalid unencrypted payload length: {len}"));
    }
    Ok(&packet[20..20 + len])
}

/// Runs the full MTProto 2.0 DH key exchange with all mandatory security checks.
/// Returns `(AuthKey, initial_salt, time_offset)`.
pub async fn create_auth_key(
    transport: &mut IntermediateTransport,
    wire_dc_id: i32,
    test_mode: bool,
    custom_rsa_n_be: Option<&[u8]>,
) -> Result<(AuthKey, i64, i32), String> {
    // 1. req_pq_multi
    let mut nonce = [0u8; 16];
    rand::rng().fill_bytes(&mut nonce);

    let mut w = TlWriter::new();
    w.write_u32(REQ_PQ_MULTI);
    w.write_raw(&nonce);
    transport
        .send(&pack_unencrypted(&w.into_bytes()))
        .await
        .map_err(|e| format!("failed to send req_pq_multi: {e}"))?;

    let res_raw = transport.recv().await.map_err(|e| e.to_string())?;
    let mut r = TlReader::new(unpack_unencrypted(&res_raw)?);
    let cid = r.read_u32()?;
    if cid != RES_PQ {
        return Err(format!("expected resPQ (0x{RES_PQ:08x}), got 0x{cid:08x}"));
    }
    if r.read_u128_bytes()? != nonce {
        return Err("nonce mismatch in resPQ".to_string());
    }
    let server_nonce = r.read_u128_bytes()?;
    let pq_bytes = r.read_bytes()?;
    let fingerprints = r.read_vec_i64()?;

    let (rsa_fp, rsa_n_be, rsa_e): (i64, &[u8], u64) = match custom_rsa_n_be {
        Some(n) => {
            let fp = key_fingerprint(n, &[0x01, 0x00, 0x01]);
            if !fingerprints.contains(&fp) {
                return Err(format!(
                    "custom RSA key fingerprint 0x{fp:016x} not accepted by server"
                ));
            }
            (fp, n, 65537)
        }
        None => {
            let key = find_matching_key(&fingerprints, test_mode).ok_or_else(|| {
                format!("no built-in Telegram RSA key matched server fingerprints: {fingerprints:?}")
            })?;
            (key.fingerprint, &key.n_be, key.e)
        }
    };

    let mut pq_u64 = 0u64;
    for &b in &pq_bytes {
        pq_u64 = (pq_u64 << 8) | (b as u64);
    }
    let (p, q) = factorize_pq(pq_u64)?;
    if p <= 1 || q <= 1 || p >= q || (p as u64).saturating_mul(q as u64) != pq_u64 {
        return Err("invalid pq factorization result".to_string());
    }
    let p_bytes = (p as u32).to_be_bytes();
    let q_bytes = (q as u32).to_be_bytes();

    // 2. req_DH_params
    let mut new_nonce = [0u8; 32];
    rand::rng().fill_bytes(&mut new_nonce);

    let mut inner = TlWriter::new();
    inner.write_u32(P_Q_INNER_DATA_DC);
    inner.write_bytes(&pq_bytes);
    inner.write_bytes(&p_bytes);
    inner.write_bytes(&q_bytes);
    inner.write_raw(&nonce);
    inner.write_raw(&server_nonce);
    inner.write_raw(&new_nonce);
    inner.write_i32(wire_dc_id);

    let encrypted_data = rsa_pad_encrypt(&inner.into_bytes(), rsa_n_be, rsa_e)?;

    let mut req_dh = TlWriter::new();
    req_dh.write_u32(REQ_DH_PARAMS);
    req_dh.write_raw(&nonce);
    req_dh.write_raw(&server_nonce);
    req_dh.write_bytes(&p_bytes);
    req_dh.write_bytes(&q_bytes);
    req_dh.write_i64(rsa_fp);
    req_dh.write_bytes(&encrypted_data);
    transport
        .send(&pack_unencrypted(&req_dh.into_bytes()))
        .await
        .map_err(|e| format!("failed to send req_DH_params: {e}"))?;

    let dh_raw = transport.recv().await.map_err(|e| e.to_string())?;
    let mut r = TlReader::new(unpack_unencrypted(&dh_raw)?);
    let cid = r.read_u32()?;
    if cid != SERVER_DH_PARAMS_OK {
        return Err(format!(
            "expected server_DH_params_ok (0x{SERVER_DH_PARAMS_OK:08x}), got 0x{cid:08x}"
        ));
    }
    if r.read_u128_bytes()? != nonce || r.read_u128_bytes()? != server_nonce {
        return Err("nonce mismatch in server_DH_params_ok".to_string());
    }
    let encrypted_answer = r.read_bytes()?;

    let (tmp_key, tmp_iv) = tmp_aes_key_iv(&new_nonce, &server_nonce);
    let answer_with_hash = aes_ige_decrypt(&encrypted_answer, &tmp_key, &tmp_iv)?;
    if answer_with_hash.len() < 20 {
        return Err("decrypted server_DH_inner_data is too short".to_string());
    }
    let answer = &answer_with_hash[20..];

    let mut ar = TlReader::new(answer);
    let inner_cid = ar.read_u32()?;
    if inner_cid != SERVER_DH_INNER_DATA {
        return Err(format!(
            "expected server_DH_inner_data, got 0x{inner_cid:08x}"
        ));
    }
    if ar.read_u128_bytes()? != nonce || ar.read_u128_bytes()? != server_nonce {
        return Err("nonce mismatch inside server_DH_inner_data".to_string());
    }
    let g = ar.read_i32()? as u32;
    let dh_prime_bytes = ar.read_bytes()?;
    let g_a_bytes = ar.read_bytes()?;
    let server_time = ar.read_i32()?;

    let local_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX_EPOCH")
        .as_secs() as i64;
    let time_offset = (server_time as i64 - local_time) as i32;

    // Verify SHA-1 integrity hash of server_DH_inner_data.
    let inner_len = ar.pos();
    let expected_answer_hash = sha1(&[&answer[..inner_len]]);
    if answer_with_hash[..20] != expected_answer_hash {
        return Err("SHA-1 verification failed on server_DH_inner_data".to_string());
    }

    // Mandatory MTProto 2.0 DH security checks.
    let dh_prime = BigUint::from_bytes_be(&dh_prime_bytes);
    let g_a = BigUint::from_bytes_be(&g_a_bytes);
    check_dh_prime_and_g(&dh_prime, g)?;
    check_g_a_or_b(&g_a, &dh_prime, "g_a")?;

    let mut b_bytes = [0u8; 256];
    rand::rng().fill_bytes(&mut b_bytes);
    let b = BigUint::from_bytes_be(&b_bytes);

    let g_b = BigUint::from(g).modpow(&b, &dh_prime);
    check_g_a_or_b(&g_b, &dh_prime, "g_b")?;
    let g_b_bytes = g_b.to_bytes_be();

    let auth_key_raw = g_a.modpow(&b, &dh_prime).to_bytes_be();
    let mut auth_key_bytes = [0u8; 256];
    let offset = 256 - auth_key_raw.len();
    auth_key_bytes[offset..].copy_from_slice(&auth_key_raw);
    let auth_key = AuthKey::from_bytes(auth_key_bytes);

    // 3. set_client_DH_params
    let mut cdh = TlWriter::new();
    cdh.write_u32(CLIENT_DH_INNER_DATA);
    cdh.write_raw(&nonce);
    cdh.write_raw(&server_nonce);
    cdh.write_i64(0);
    cdh.write_bytes(&g_b_bytes);
    let cdh_bytes = cdh.into_bytes();

    let mut data_with_hash = Vec::new();
    data_with_hash.extend_from_slice(&sha1(&[&cdh_bytes]));
    data_with_hash.extend_from_slice(&cdh_bytes);
    while data_with_hash.len() % 16 != 0 {
        data_with_hash.push(rand::rng().random());
    }
    let enc_cdh = aes_ige_encrypt(&data_with_hash, &tmp_key, &tmp_iv)?;

    let mut set_dh = TlWriter::new();
    set_dh.write_u32(SET_CLIENT_DH_PARAMS);
    set_dh.write_raw(&nonce);
    set_dh.write_raw(&server_nonce);
    set_dh.write_bytes(&enc_cdh);
    transport
        .send(&pack_unencrypted(&set_dh.into_bytes()))
        .await
        .map_err(|e| format!("failed to send set_client_DH_params: {e}"))?;

    let gen_raw = transport.recv().await.map_err(|e| e.to_string())?;
    let mut r = TlReader::new(unpack_unencrypted(&gen_raw)?);
    let cid = r.read_u32()?;
    if cid != DH_GEN_OK {
        return Err(format!("DH key exchange failed: got constructor 0x{cid:08x}"));
    }
    if r.read_u128_bytes()? != nonce || r.read_u128_bytes()? != server_nonce {
        return Err("nonce mismatch in dh_gen_ok".to_string());
    }
    let server_new_nonce_hash1 = r.read_u128_bytes()?;

    let expected_hash1_full = sha1(&[&new_nonce[..], &[1u8], &auth_key.aux_hash()[..]]);
    if server_new_nonce_hash1 != expected_hash1_full[4..20] {
        return Err("dh_gen_ok new_nonce_hash1 verification failed (possible MITM)".to_string());
    }

    let initial_salt = i64::from_le_bytes(new_nonce[0..8].try_into().unwrap())
        ^ i64::from_le_bytes(server_nonce[0..8].try_into().unwrap());

    Ok((auth_key, initial_salt, time_offset))
}

/// Performs a one-shot MTProto 2.0 DH handshake and sends an encrypted `ping`.
pub async fn handshake_and_ping(
    addr: &str,
    wire_dc_id: i32,
    test_mode: bool,
    rsa_n_be: Option<&[u8]>,
) -> Result<String, String> {
    let mut transport = IntermediateTransport::connect(addr)
        .await
        .map_err(|e| format!("failed to connect to {addr}: {e}"))?;

    let (auth_key, salt, time_offset) =
        create_auth_key(&mut transport, wire_dc_id, test_mode, rsa_n_be).await?;

    let session_id: i64 = rand::rng().random();
    let ping_id: i64 = rand::rng().random();
    let msg_id = generate_msg_id(time_offset);

    let mut ping = TlWriter::new();
    ping.write_u32(PING);
    ping.write_i64(ping_id);

    let enc_packet = auth_key.encrypt_message(salt, session_id, msg_id, 1, &ping.into_bytes())?;
    transport.send(&enc_packet).await.map_err(|e| e.to_string())?;

    let reply_raw = transport.recv().await.map_err(|e| e.to_string())?;
    let dec = auth_key.decrypt_message(&reply_raw)?;
    let mut pr = TlReader::new(&dec.payload);
    let reply_cid = pr.read_u32()?;

    Ok(format!(
        "AuthKey generated (id=0x{:016x}, time_offset={time_offset}s) | Encrypted reply constructor: 0x{reply_cid:08x} (PONG=0x{PONG:08x})",
        auth_key.id()
    ))
}
