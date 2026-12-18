use std::cell::RefCell;
use std::ptr;

use aes::cipher::consts::U16;
use aes::cipher::inout::InOut;
use aes::cipher::{
    BlockCipherDecBackend, BlockCipherDecClosure, BlockCipherDecrypt, BlockCipherEncBackend,
    BlockCipherEncClosure, BlockCipherEncrypt, BlockSizeUser, KeyInit,
};
use aes::{Aes256Dec, Aes256Enc, Block};

/// C-layout 64-byte aligned AES tables so a single base pointer addresses all 4 T-tables + S-box
/// via constant x86_64 displacements (+0, +1024, +2048, +3072, +4096), preventing register spills.
#[repr(C, align(64))]
struct EncTables {
    te0: [u32; 256],
    te1: [u32; 256],
    te2: [u32; 256],
    te3: [u32; 256],
    sbox: [u8; 256],
}

#[repr(C, align(64))]
struct DecTables {
    td0: [u32; 256],
    td1: [u32; 256],
    td2: [u32; 256],
    td3: [u32; 256],
    inv_sbox: [u8; 256],
}

const fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    let mut i = 0;
    while i < 8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1b;
        }
        b >>= 1;
        i += 1;
    }
    p
}

const fn gf_inv(a: u8) -> u8 {
    if a == 0 {
        return 0;
    }
    let mut res = 1u8;
    let mut base = a;
    let mut exp = 254u8;
    while exp > 0 {
        if (exp & 1) != 0 {
            res = gf_mul(res, base);
        }
        base = gf_mul(base, base);
        exp >>= 1;
    }
    res
}

const fn build_enc_tables() -> EncTables {
    let mut sbox = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        let b = gf_inv(i as u8);
        sbox[i] = b ^ b.rotate_left(1) ^ b.rotate_left(2) ^ b.rotate_left(3) ^ b.rotate_left(4) ^ 0x63;
        i += 1;
    }

    let mut te0 = [0u32; 256];
    let mut te1 = [0u32; 256];
    let mut te2 = [0u32; 256];
    let mut te3 = [0u32; 256];

    let mut i = 0;
    while i < 256 {
        let s = sbox[i];
        let ve = u32::from_le_bytes([gf_mul(s, 2), s, s, gf_mul(s, 3)]);
        te0[i] = ve;
        te1[i] = ve.rotate_left(8);
        te2[i] = ve.rotate_left(16);
        te3[i] = ve.rotate_left(24);
        i += 1;
    }

    EncTables {
        te0,
        te1,
        te2,
        te3,
        sbox,
    }
}

const fn build_dec_tables() -> DecTables {
    let enc = build_enc_tables();
    let mut inv_sbox = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        inv_sbox[enc.sbox[i] as usize] = i as u8;
        i += 1;
    }

    let mut td0 = [0u32; 256];
    let mut td1 = [0u32; 256];
    let mut td2 = [0u32; 256];
    let mut td3 = [0u32; 256];

    let mut i = 0;
    while i < 256 {
        let d = inv_sbox[i];
        let vd = u32::from_le_bytes([
            gf_mul(d, 0x0e),
            gf_mul(d, 0x09),
            gf_mul(d, 0x0d),
            gf_mul(d, 0x0b),
        ]);
        td0[i] = vd;
        td1[i] = vd.rotate_left(8);
        td2[i] = vd.rotate_left(16);
        td3[i] = vd.rotate_left(24);
        i += 1;
    }

    DecTables {
        td0,
        td1,
        td2,
        td3,
        inv_sbox,
    }
}

static ENC_T: EncTables = build_enc_tables();
static DEC_T: DecTables = build_dec_tables();
const RCON: [u32; 7] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40];

struct KeyCache {
    enc_key: [u8; 32],
    enc_rk: [u32; 60],
    enc_valid: bool,
    dec_key: [u8; 32],
    dec_rk: [u32; 60],
    dec_valid: bool,
}

thread_local! {
    static KEY_CACHE: RefCell<KeyCache> = const {
        RefCell::new(KeyCache {
            enc_key: [0u8; 32],
            enc_rk: [0u32; 60],
            enc_valid: false,
            dec_key: [0u8; 32],
            dec_rk: [0u32; 60],
            dec_valid: false,
        })
    };
}

#[inline(always)]
fn sub_word_le(w: u32) -> u32 {
    (ENC_T.sbox[w as u8 as usize] as u32)
        | ((ENC_T.sbox[(w >> 8) as u8 as usize] as u32) << 8)
        | ((ENC_T.sbox[(w >> 16) as u8 as usize] as u32) << 16)
        | ((ENC_T.sbox[(w >> 24) as u8 as usize] as u32) << 24)
}

#[inline(always)]
fn expand_enc_key_le(key: &[u8; 32]) -> [u32; 60] {
    let mut rk = [0u32; 60];
    rk[0] = u32::from_le_bytes([key[0], key[1], key[2], key[3]]);
    rk[1] = u32::from_le_bytes([key[4], key[5], key[6], key[7]]);
    rk[2] = u32::from_le_bytes([key[8], key[9], key[10], key[11]]);
    rk[3] = u32::from_le_bytes([key[12], key[13], key[14], key[15]]);
    rk[4] = u32::from_le_bytes([key[16], key[17], key[18], key[19]]);
    rk[5] = u32::from_le_bytes([key[20], key[21], key[22], key[23]]);
    rk[6] = u32::from_le_bytes([key[24], key[25], key[26], key[27]]);
    rk[7] = u32::from_le_bytes([key[28], key[29], key[30], key[31]]);

    let mut i = 8;
    let mut r = 0;
    while i < 56 {
        rk[i] = rk[i - 8] ^ sub_word_le(rk[i - 1].rotate_right(8)) ^ RCON[r];
        rk[i + 1] = rk[i - 7] ^ rk[i];
        rk[i + 2] = rk[i - 6] ^ rk[i + 1];
        rk[i + 3] = rk[i - 5] ^ rk[i + 2];
        rk[i + 4] = rk[i - 4] ^ sub_word_le(rk[i + 3]);
        rk[i + 5] = rk[i - 3] ^ rk[i + 4];
        rk[i + 6] = rk[i - 2] ^ rk[i + 5];
        rk[i + 7] = rk[i - 1] ^ rk[i + 6];
        i += 8;
        r += 1;
    }
    rk[56] = rk[48] ^ sub_word_le(rk[55].rotate_right(8)) ^ RCON[6];
    rk[57] = rk[49] ^ rk[56];
    rk[58] = rk[50] ^ rk[57];
    rk[59] = rk[51] ^ rk[58];
    rk
}

#[inline(always)]
fn expand_dec_key_le(key: &[u8; 32]) -> [u32; 60] {
    let rk = expand_enc_key_le(key);
    let mut drk = [0u32; 60];
    drk[0] = rk[56];
    drk[1] = rk[57];
    drk[2] = rk[58];
    drk[3] = rk[59];
    drk[56] = rk[0];
    drk[57] = rk[1];
    drk[58] = rk[2];
    drk[59] = rk[3];
    for r in 1..14 {
        let src = (14 - r) * 4;
        let dst = r * 4;
        for j in 0..4 {
            let w = rk[src + j];
            drk[dst + j] = DEC_T.td0[ENC_T.sbox[w as u8 as usize] as usize]
                ^ DEC_T.td1[ENC_T.sbox[(w >> 8) as u8 as usize] as usize]
                ^ DEC_T.td2[ENC_T.sbox[(w >> 16) as u8 as usize] as usize]
                ^ DEC_T.td3[ENC_T.sbox[(w >> 24) as u8 as usize] as usize];
        }
    }
    drk
}

#[inline(always)]
fn get_enc_rk(key: &[u8; 32]) -> [u32; 60] {
    KEY_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.enc_valid && cache.enc_key == *key {
            return cache.enc_rk;
        }
        let rk = expand_enc_key_le(key);
        cache.enc_key = *key;
        cache.enc_rk = rk;
        cache.enc_valid = true;
        rk
    })
}

#[inline(always)]
fn get_dec_rk(key: &[u8; 32]) -> [u32; 60] {
    KEY_CACHE.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.dec_valid && cache.dec_key == *key {
            return cache.dec_rk;
        }
        let drk = expand_dec_key_le(key);
        cache.dec_key = *key;
        cache.dec_rk = drk;
        cache.dec_valid = true;
        drk
    })
}

macro_rules! enc_round_le {
    ($t:expr, $s0:expr, $s1:expr, $s2:expr, $s3:expr, $t0:expr, $t1:expr, $t2:expr, $t3:expr, $rk:expr, $i:expr) => {
        $t0 = *$t.te0.get_unchecked($s0 as u8 as usize)
            ^ *$t.te1.get_unchecked(($s1 >> 8) as u8 as usize)
            ^ *$t.te2.get_unchecked(($s2 >> 16) as u8 as usize)
            ^ *$t.te3.get_unchecked(($s3 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i);
        $t1 = *$t.te0.get_unchecked($s1 as u8 as usize)
            ^ *$t.te1.get_unchecked(($s2 >> 8) as u8 as usize)
            ^ *$t.te2.get_unchecked(($s3 >> 16) as u8 as usize)
            ^ *$t.te3.get_unchecked(($s0 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i + 1);
        $t2 = *$t.te0.get_unchecked($s2 as u8 as usize)
            ^ *$t.te1.get_unchecked(($s3 >> 8) as u8 as usize)
            ^ *$t.te2.get_unchecked(($s0 >> 16) as u8 as usize)
            ^ *$t.te3.get_unchecked(($s1 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i + 2);
        $t3 = *$t.te0.get_unchecked($s3 as u8 as usize)
            ^ *$t.te1.get_unchecked(($s0 >> 8) as u8 as usize)
            ^ *$t.te2.get_unchecked(($s1 >> 16) as u8 as usize)
            ^ *$t.te3.get_unchecked(($s2 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i + 3);
    };
}

macro_rules! dec_round_le {
    ($t:expr, $s0:expr, $s1:expr, $s2:expr, $s3:expr, $t0:expr, $t1:expr, $t2:expr, $t3:expr, $rk:expr, $i:expr) => {
        $t0 = *$t.td0.get_unchecked($s0 as u8 as usize)
            ^ *$t.td1.get_unchecked(($s3 >> 8) as u8 as usize)
            ^ *$t.td2.get_unchecked(($s2 >> 16) as u8 as usize)
            ^ *$t.td3.get_unchecked(($s1 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i);
        $t1 = *$t.td0.get_unchecked($s1 as u8 as usize)
            ^ *$t.td1.get_unchecked(($s0 >> 8) as u8 as usize)
            ^ *$t.td2.get_unchecked(($s3 >> 16) as u8 as usize)
            ^ *$t.td3.get_unchecked(($s2 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i + 1);
        $t2 = *$t.td0.get_unchecked($s2 as u8 as usize)
            ^ *$t.td1.get_unchecked(($s1 >> 8) as u8 as usize)
            ^ *$t.td2.get_unchecked(($s0 >> 16) as u8 as usize)
            ^ *$t.td3.get_unchecked(($s3 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i + 2);
        $t3 = *$t.td0.get_unchecked($s3 as u8 as usize)
            ^ *$t.td1.get_unchecked(($s2 >> 8) as u8 as usize)
            ^ *$t.td2.get_unchecked(($s1 >> 16) as u8 as usize)
            ^ *$t.td3.get_unchecked(($s0 >> 24) as u8 as usize)
            ^ *$rk.get_unchecked($i + 3);
    };
}

#[inline(never)]
fn encrypt_into_ttable(plaintext: &[u8], out: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    let rk = get_enc_rk(key);
    let t = &ENC_T;

    unsafe {
        let iv_ptr = iv.as_ptr() as *const u32;
        let mut iv1_0 = u32::from_le(ptr::read_unaligned(iv_ptr));
        let mut iv1_1 = u32::from_le(ptr::read_unaligned(iv_ptr.add(1)));
        let mut iv1_2 = u32::from_le(ptr::read_unaligned(iv_ptr.add(2)));
        let mut iv1_3 = u32::from_le(ptr::read_unaligned(iv_ptr.add(3)));

        let mut iv2_0 = u32::from_le(ptr::read_unaligned(iv_ptr.add(4)));
        let mut iv2_1 = u32::from_le(ptr::read_unaligned(iv_ptr.add(5)));
        let mut iv2_2 = u32::from_le(ptr::read_unaligned(iv_ptr.add(6)));
        let mut iv2_3 = u32::from_le(ptr::read_unaligned(iv_ptr.add(7)));

        let mut in_ptr = plaintext.as_ptr() as *const u32;
        let end_ptr = plaintext.as_ptr().add(plaintext.len()) as *const u32;
        let mut out_ptr = out.as_mut_ptr() as *mut u32;

        while in_ptr < end_ptr {
            let p0 = u32::from_le(ptr::read_unaligned(in_ptr));
            let p1 = u32::from_le(ptr::read_unaligned(in_ptr.add(1)));
            let p2 = u32::from_le(ptr::read_unaligned(in_ptr.add(2)));
            let p3 = u32::from_le(ptr::read_unaligned(in_ptr.add(3)));
            in_ptr = in_ptr.add(4);

            let mut s0 = p0 ^ iv1_0 ^ rk[0];
            let mut s1 = p1 ^ iv1_1 ^ rk[1];
            let mut s2 = p2 ^ iv1_2 ^ rk[2];
            let mut s3 = p3 ^ iv1_3 ^ rk[3];
            let (mut t0, mut t1, mut t2, mut t3);

            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 4);
            enc_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, rk, 8);
            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 12);
            enc_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, rk, 16);
            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 20);
            enc_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, rk, 24);
            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 28);
            enc_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, rk, 32);
            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 36);
            enc_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, rk, 40);
            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 44);
            enc_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, rk, 48);
            enc_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, rk, 52);

            let c0 = ((*t.sbox.get_unchecked(t0 as u8 as usize) as u32)
                | ((*t.sbox.get_unchecked((t1 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.sbox.get_unchecked((t2 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.sbox.get_unchecked((t3 >> 24) as u8 as usize) as u32) << 24))
                ^ rk[56]
                ^ iv2_0;
            let c1 = ((*t.sbox.get_unchecked(t1 as u8 as usize) as u32)
                | ((*t.sbox.get_unchecked((t2 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.sbox.get_unchecked((t3 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.sbox.get_unchecked((t0 >> 24) as u8 as usize) as u32) << 24))
                ^ rk[57]
                ^ iv2_1;
            let c2 = ((*t.sbox.get_unchecked(t2 as u8 as usize) as u32)
                | ((*t.sbox.get_unchecked((t3 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.sbox.get_unchecked((t0 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.sbox.get_unchecked((t1 >> 24) as u8 as usize) as u32) << 24))
                ^ rk[58]
                ^ iv2_2;
            let c3 = ((*t.sbox.get_unchecked(t3 as u8 as usize) as u32)
                | ((*t.sbox.get_unchecked((t0 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.sbox.get_unchecked((t1 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.sbox.get_unchecked((t2 >> 24) as u8 as usize) as u32) << 24))
                ^ rk[59]
                ^ iv2_3;

            ptr::write_unaligned(out_ptr, c0.to_le());
            ptr::write_unaligned(out_ptr.add(1), c1.to_le());
            ptr::write_unaligned(out_ptr.add(2), c2.to_le());
            ptr::write_unaligned(out_ptr.add(3), c3.to_le());
            out_ptr = out_ptr.add(4);

            iv1_0 = c0;
            iv1_1 = c1;
            iv1_2 = c2;
            iv1_3 = c3;
            iv2_0 = p0;
            iv2_1 = p1;
            iv2_2 = p2;
            iv2_3 = p3;
        }
    }
}

#[inline(never)]
fn decrypt_into_ttable(ciphertext: &[u8], out: &mut [u8], key: &[u8; 32], iv: &[u8; 32]) {
    let drk = get_dec_rk(key);
    let t = &DEC_T;

    unsafe {
        let iv_ptr = iv.as_ptr() as *const u32;
        let mut iv1_0 = u32::from_le(ptr::read_unaligned(iv_ptr));
        let mut iv1_1 = u32::from_le(ptr::read_unaligned(iv_ptr.add(1)));
        let mut iv1_2 = u32::from_le(ptr::read_unaligned(iv_ptr.add(2)));
        let mut iv1_3 = u32::from_le(ptr::read_unaligned(iv_ptr.add(3)));

        let mut iv2_0 = u32::from_le(ptr::read_unaligned(iv_ptr.add(4)));
        let mut iv2_1 = u32::from_le(ptr::read_unaligned(iv_ptr.add(5)));
        let mut iv2_2 = u32::from_le(ptr::read_unaligned(iv_ptr.add(6)));
        let mut iv2_3 = u32::from_le(ptr::read_unaligned(iv_ptr.add(7)));

        let mut in_ptr = ciphertext.as_ptr() as *const u32;
        let end_ptr = ciphertext.as_ptr().add(ciphertext.len()) as *const u32;
        let mut out_ptr = out.as_mut_ptr() as *mut u32;

        while in_ptr < end_ptr {
            let c0 = u32::from_le(ptr::read_unaligned(in_ptr));
            let c1 = u32::from_le(ptr::read_unaligned(in_ptr.add(1)));
            let c2 = u32::from_le(ptr::read_unaligned(in_ptr.add(2)));
            let c3 = u32::from_le(ptr::read_unaligned(in_ptr.add(3)));
            in_ptr = in_ptr.add(4);

            let mut s0 = c0 ^ iv2_0 ^ drk[0];
            let mut s1 = c1 ^ iv2_1 ^ drk[1];
            let mut s2 = c2 ^ iv2_2 ^ drk[2];
            let mut s3 = c3 ^ iv2_3 ^ drk[3];
            let (mut t0, mut t1, mut t2, mut t3);

            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 4);
            dec_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, drk, 8);
            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 12);
            dec_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, drk, 16);
            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 20);
            dec_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, drk, 24);
            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 28);
            dec_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, drk, 32);
            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 36);
            dec_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, drk, 40);
            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 44);
            dec_round_le!(t, t0, t1, t2, t3, s0, s1, s2, s3, drk, 48);
            dec_round_le!(t, s0, s1, s2, s3, t0, t1, t2, t3, drk, 52);

            let p0 = ((*t.inv_sbox.get_unchecked(t0 as u8 as usize) as u32)
                | ((*t.inv_sbox.get_unchecked((t3 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.inv_sbox.get_unchecked((t2 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.inv_sbox.get_unchecked((t1 >> 24) as u8 as usize) as u32) << 24))
                ^ drk[56]
                ^ iv1_0;
            let p1 = ((*t.inv_sbox.get_unchecked(t1 as u8 as usize) as u32)
                | ((*t.inv_sbox.get_unchecked((t0 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.inv_sbox.get_unchecked((t3 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.inv_sbox.get_unchecked((t2 >> 24) as u8 as usize) as u32) << 24))
                ^ drk[57]
                ^ iv1_1;
            let p2 = ((*t.inv_sbox.get_unchecked(t2 as u8 as usize) as u32)
                | ((*t.inv_sbox.get_unchecked((t1 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.inv_sbox.get_unchecked((t0 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.inv_sbox.get_unchecked((t3 >> 24) as u8 as usize) as u32) << 24))
                ^ drk[58]
                ^ iv1_2;
            let p3 = ((*t.inv_sbox.get_unchecked(t3 as u8 as usize) as u32)
                | ((*t.inv_sbox.get_unchecked((t2 >> 8) as u8 as usize) as u32) << 8)
                | ((*t.inv_sbox.get_unchecked((t1 >> 16) as u8 as usize) as u32) << 16)
                | ((*t.inv_sbox.get_unchecked((t0 >> 24) as u8 as usize) as u32) << 24))
                ^ drk[59]
                ^ iv1_3;

            ptr::write_unaligned(out_ptr, p0.to_le());
            ptr::write_unaligned(out_ptr.add(1), p1.to_le());
            ptr::write_unaligned(out_ptr.add(2), p2.to_le());
            ptr::write_unaligned(out_ptr.add(3), p3.to_le());
            out_ptr = out_ptr.add(4);

            iv1_0 = c0;
            iv1_1 = c1;
            iv1_2 = c2;
            iv1_3 = c3;
            iv2_0 = p0;
            iv2_1 = p1;
            iv2_2 = p2;
            iv2_3 = p3;
        }
    }
}

/// Encrypts `plaintext` directly into `out`:
/// Hardware AES-NI / ARMv8 Crypto when available, otherwise single-base-pointer LE T-Tables.
pub fn encrypt_into(
    plaintext: &[u8],
    out: &mut [u8],
    key: &[u8; 32],
    iv: &[u8; 32],
) -> Result<(), String> {
    if plaintext.len() % 16 != 0 {
        return Err(format!(
            "AES-IGE plaintext length must be a multiple of 16, got {}",
            plaintext.len()
        ));
    }
    if out.len() != plaintext.len() {
        return Err("output buffer length must match plaintext length".to_string());
    }

    if !aes::hardware_accelerated() {
        encrypt_into_ttable(plaintext, out, key, iv);
        return Ok(());
    }

    struct IgeEnc<'a> {
        input: &'a [u8],
        output: &'a mut [u8],
        iv: &'a [u8; 32],
    }

    impl BlockSizeUser for IgeEnc<'_> {
        type BlockSize = U16;
    }

    impl BlockCipherEncClosure for IgeEnc<'_> {
        #[inline(always)]
        fn call<B: BlockCipherEncBackend<BlockSize = U16>>(self, backend: &B) {
            let mut iv1 = u128::from_ne_bytes(self.iv[0..16].try_into().unwrap());
            let mut iv2 = u128::from_ne_bytes(self.iv[16..32].try_into().unwrap());
            let (in_blocks, _) = self.input.as_chunks::<16>();
            let (out_blocks, _) = self.output.as_chunks_mut::<16>();

            for (in_b, out_b) in in_blocks.iter().zip(out_blocks.iter_mut()) {
                let plain = u128::from_ne_bytes(*in_b);
                let mut block = Block::from((plain ^ iv1).to_ne_bytes());
                backend.encrypt_block(InOut::from(&mut block));

                let enc = u128::from_ne_bytes(block.into());
                let cipher = enc ^ iv2;
                *out_b = cipher.to_ne_bytes();

                iv1 = cipher;
                iv2 = plain;
            }
        }
    }

    let cipher = Aes256Enc::new_from_slice(key)
        .map_err(|e| format!("invalid AES-256 key: {e}"))?;
    cipher.encrypt_with_backend(IgeEnc {
        input: plaintext,
        output: out,
        iv,
    });
    Ok(())
}

/// Decrypts `ciphertext` directly into `out`:
/// Hardware AES-NI / ARMv8 Crypto when available, otherwise single-base-pointer LE T-Tables.
pub fn decrypt_into(
    ciphertext: &[u8],
    out: &mut [u8],
    key: &[u8; 32],
    iv: &[u8; 32],
) -> Result<(), String> {
    if ciphertext.len() % 16 != 0 {
        return Err(format!(
            "AES-IGE ciphertext length must be a multiple of 16, got {}",
            ciphertext.len()
        ));
    }
    if out.len() != ciphertext.len() {
        return Err("output buffer length must match ciphertext length".to_string());
    }

    if !aes::hardware_accelerated() {
        decrypt_into_ttable(ciphertext, out, key, iv);
        return Ok(());
    }

    struct IgeDec<'a> {
        input: &'a [u8],
        output: &'a mut [u8],
        iv: &'a [u8; 32],
    }

    impl BlockSizeUser for IgeDec<'_> {
        type BlockSize = U16;
    }

    impl BlockCipherDecClosure for IgeDec<'_> {
        #[inline(always)]
        fn call<B: BlockCipherDecBackend<BlockSize = U16>>(self, backend: &B) {
            let mut iv1 = u128::from_ne_bytes(self.iv[0..16].try_into().unwrap());
            let mut iv2 = u128::from_ne_bytes(self.iv[16..32].try_into().unwrap());
            let (in_blocks, _) = self.input.as_chunks::<16>();
            let (out_blocks, _) = self.output.as_chunks_mut::<16>();

            for (in_b, out_b) in in_blocks.iter().zip(out_blocks.iter_mut()) {
                let cipher = u128::from_ne_bytes(*in_b);
                let mut block = Block::from((cipher ^ iv2).to_ne_bytes());
                backend.decrypt_block(InOut::from(&mut block));

                let dec = u128::from_ne_bytes(block.into());
                let plain = dec ^ iv1;
                *out_b = plain.to_ne_bytes();

                iv1 = cipher;
                iv2 = plain;
            }
        }
    }

    let cipher = Aes256Dec::new_from_slice(key)
        .map_err(|e| format!("invalid AES-256 key: {e}"))?;
    cipher.decrypt_with_backend(IgeDec {
        input: ciphertext,
        output: out,
        iv,
    });
    Ok(())
}

/// Allocates and returns AES-256-IGE encrypted bytes.
pub fn encrypt(plaintext: &[u8], key: &[u8; 32], iv: &[u8; 32]) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; plaintext.len()];
    encrypt_into(plaintext, &mut out, key, iv)?;
    Ok(out)
}

/// Allocates and returns AES-256-IGE decrypted bytes.
pub fn decrypt(ciphertext: &[u8], key: &[u8; 32], iv: &[u8; 32]) -> Result<Vec<u8>, String> {
    let mut out = vec![0u8; ciphertext.len()];
    decrypt_into(ciphertext, &mut out, key, iv)?;
    Ok(out)
}
