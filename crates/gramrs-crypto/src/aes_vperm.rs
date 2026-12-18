#![cfg(target_arch = "x86_64")]

use core::arch::x86_64::*;

// Precomputed GF(2^8) normal-basis tables for SSSE3 pshufb AES-256
const IPT_LO: [u8; 16] = [0, 17, 36, 53, 122, 107, 94, 79, 73, 88, 109, 124, 51, 34, 23, 6];
const IPT_HI: [u8; 16] = [0, 37, 178, 151, 112, 85, 194, 231, 31, 58, 173, 136, 111, 74, 221, 248];
const INV_IPT_LO: [u8; 16] = [0, 29, 64, 93, 234, 247, 170, 183, 113, 108, 49, 44, 155, 134, 219, 198];
const INV_IPT_HI: [u8; 16] = [0, 215, 40, 255, 30, 201, 54, 225, 217, 14, 241, 38, 199, 16, 239, 56];

const LOG: [u8; 16] = [192, 0, 1, 12, 2, 9, 13, 7, 3, 4, 10, 5, 14, 11, 8, 6];
const INV_LOG: [u8; 16] = [192, 0, 14, 3, 13, 6, 2, 8, 12, 11, 5, 10, 1, 4, 7, 9];
const EXP: [u8; 16] = [1, 2, 4, 8, 9, 11, 15, 7, 14, 5, 10, 13, 3, 6, 12, 0];
const SQ_NU: [u8; 16] = [0, 2, 8, 10, 11, 9, 3, 1, 7, 5, 15, 13, 12, 14, 4, 6];

const SB_A: [u8; 16] = [207, 142, 43, 53, 250, 116, 95, 106, 144, 228, 187, 209, 65, 165, 30, 0];
const SB_B: [u8; 16] = [208, 21, 2, 168, 120, 109, 111, 199, 191, 210, 189, 122, 197, 23, 170, 0];
const ISB_A: [u8; 16] = [18, 202, 197, 142, 156, 86, 147, 29, 129, 215, 68, 89, 216, 15, 75, 0];
const ISB_B: [u8; 16] = [19, 199, 148, 62, 45, 234, 126, 64, 109, 135, 249, 185, 212, 83, 170, 0];

const SHIFT_ROWS: [u8; 16] = [0, 5, 10, 15, 4, 9, 14, 3, 8, 13, 2, 7, 12, 1, 6, 11];
const INV_SHIFT_ROWS: [u8; 16] = [0, 13, 10, 7, 4, 1, 14, 11, 8, 5, 2, 15, 12, 9, 6, 3];
const ROT1: [u8; 16] = [1, 2, 3, 0, 5, 6, 7, 4, 9, 10, 11, 8, 13, 14, 15, 12];
const ROT2: [u8; 16] = [2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13];
const ROT3: [u8; 16] = [3, 0, 1, 2, 7, 4, 5, 6, 11, 8, 9, 10, 15, 12, 13, 14];

#[inline]
#[target_feature(enable = "ssse3")]
unsafe fn load16(arr: &[u8; 16]) -> __m128i {
    unsafe { _mm_loadu_si128(arr.as_ptr() as *const __m128i) }
}

#[inline]
#[target_feature(enable = "ssse3")]
unsafe fn mod15_add(a: __m128i, b: __m128i, v14: __m128i, v15: __m128i) -> __m128i {
    let s = _mm_add_epi8(a, b);
    let gt = _mm_cmpgt_epi8(s, v14);
    _mm_sub_epi8(s, _mm_and_si128(gt, v15))
}

#[inline]
#[target_feature(enable = "ssse3")]
unsafe fn xtime(x: __m128i, zero: __m128i, x1b: __m128i) -> __m128i {
    let mask = _mm_cmpgt_epi8(zero, x);
    _mm_xor_si128(_mm_add_epi8(x, x), _mm_and_si128(mask, x1b))
}

#[inline]
#[target_feature(enable = "ssse3")]
unsafe fn mix_columns(
    s: __m128i,
    rot1: __m128i,
    rot2: __m128i,
    rot3: __m128i,
    zero: __m128i,
    x1b: __m128i,
) -> __m128i {
    let s1 = _mm_shuffle_epi8(s, rot1);
    let s2 = _mm_shuffle_epi8(s, rot2);
    let s3 = _mm_shuffle_epi8(s, rot3);
    let xt = unsafe { xtime(_mm_xor_si128(s, s1), zero, x1b) };
    _mm_xor_si128(_mm_xor_si128(xt, s1), _mm_xor_si128(s2, s3))
}

#[inline]
#[target_feature(enable = "ssse3")]
unsafe fn inv_mix_columns(
    s: __m128i,
    rot1: __m128i,
    rot2: __m128i,
    rot3: __m128i,
    zero: __m128i,
    x1b: __m128i,
) -> __m128i {
    let s2 = _mm_shuffle_epi8(s, rot2);
    let u = unsafe { xtime(xtime(_mm_xor_si128(s, s2), zero, x1b), zero, x1b) };
    unsafe { mix_columns(_mm_xor_si128(s, u), rot1, rot2, rot3, zero, x1b) }
}

/// Encrypts `plaintext` directly into `out` using SSSE3 VPERM AES-256-IGE.
#[target_feature(enable = "ssse3")]
pub unsafe fn encrypt_into_vperm(
    plaintext: &[u8],
    out: &mut [u8],
    rk_words: &[u32; 60],
    iv: &[u8; 32],
) {
    let mut rk = [_mm_setzero_si128(); 15];
    for r in 0..15 {
        rk[r] = unsafe { _mm_loadu_si128(rk_words.as_ptr().add(r * 4) as *const __m128i) };
    }

    let mask_0f = _mm_set1_epi8(0x0f);
    let v14 = _mm_set1_epi8(14);
    let v15 = _mm_set1_epi8(15);
    let v63 = _mm_set1_epi8(0x63);
    let zero = _mm_setzero_si128();
    let x1b = _mm_set1_epi8(0x1b);

    let ipt_lo = unsafe { load16(&IPT_LO) };
    let ipt_hi = unsafe { load16(&IPT_HI) };
    let log_t = unsafe { load16(&LOG) };
    let inv_log_t = unsafe { load16(&INV_LOG) };
    let exp_t = unsafe { load16(&EXP) };
    let sq_nu_t = unsafe { load16(&SQ_NU) };
    let sb_a = unsafe { load16(&SB_A) };
    let sb_b = unsafe { load16(&SB_B) };
    let sr = unsafe { load16(&SHIFT_ROWS) };
    let rot1 = unsafe { load16(&ROT1) };
    let rot2 = unsafe { load16(&ROT2) };
    let rot3 = unsafe { load16(&ROT3) };

    let mut iv1 = unsafe { _mm_loadu_si128(iv.as_ptr() as *const __m128i) };
    let mut iv2 = unsafe { _mm_loadu_si128(iv.as_ptr().add(16) as *const __m128i) };

    let blocks = plaintext.len() / 16;
    let in_ptr = plaintext.as_ptr();
    let out_ptr = out.as_mut_ptr();

    for i in 0..blocks {
        let plain = unsafe { _mm_loadu_si128(in_ptr.add(i * 16) as *const __m128i) };
        let mut s = _mm_xor_si128(_mm_xor_si128(plain, iv1), rk[0]);

        for r in 1..14 {
            let lo = _mm_and_si128(s, mask_0f);
            let hi = _mm_and_si128(_mm_srli_epi16(s, 4), mask_0f);
            let t = _mm_xor_si128(_mm_shuffle_epi8(ipt_lo, lo), _mm_shuffle_epi8(ipt_hi, hi));

            let a = _mm_and_si128(t, mask_0f);
            let b = _mm_and_si128(_mm_srli_epi16(t, 4), mask_0f);
            let la = _mm_shuffle_epi8(log_t, a);
            let lb = _mm_shuffle_epi8(log_t, b);
            let sq = _mm_shuffle_epi8(sq_nu_t, _mm_xor_si128(a, b));
            let ab = _mm_shuffle_epi8(exp_t, unsafe { mod15_add(la, lb, v14, v15) });
            let d_inv = _mm_shuffle_epi8(inv_log_t, _mm_xor_si128(sq, ab));

            let oa = _mm_shuffle_epi8(sb_a, unsafe { mod15_add(lb, d_inv, v14, v15) });
            let ob = _mm_shuffle_epi8(sb_b, unsafe { mod15_add(la, d_inv, v14, v15) });
            s = _mm_xor_si128(_mm_xor_si128(oa, ob), v63);

            s = _mm_shuffle_epi8(s, sr);
            s = unsafe { mix_columns(s, rot1, rot2, rot3, zero, x1b) };
            s = _mm_xor_si128(s, rk[r]);
        }

        let lo = _mm_and_si128(s, mask_0f);
        let hi = _mm_and_si128(_mm_srli_epi16(s, 4), mask_0f);
        let t = _mm_xor_si128(_mm_shuffle_epi8(ipt_lo, lo), _mm_shuffle_epi8(ipt_hi, hi));

        let a = _mm_and_si128(t, mask_0f);
        let b = _mm_and_si128(_mm_srli_epi16(t, 4), mask_0f);
        let la = _mm_shuffle_epi8(log_t, a);
        let lb = _mm_shuffle_epi8(log_t, b);
        let sq = _mm_shuffle_epi8(sq_nu_t, _mm_xor_si128(a, b));
        let ab = _mm_shuffle_epi8(exp_t, unsafe { mod15_add(la, lb, v14, v15) });
        let d_inv = _mm_shuffle_epi8(inv_log_t, _mm_xor_si128(sq, ab));

        let oa = _mm_shuffle_epi8(sb_a, unsafe { mod15_add(lb, d_inv, v14, v15) });
        let ob = _mm_shuffle_epi8(sb_b, unsafe { mod15_add(la, d_inv, v14, v15) });
        s = _mm_xor_si128(_mm_xor_si128(oa, ob), v63);
        s = _mm_shuffle_epi8(s, sr);

        let cipher = _mm_xor_si128(_mm_xor_si128(s, rk[14]), iv2);
        unsafe { _mm_storeu_si128(out_ptr.add(i * 16) as *mut __m128i, cipher) };

        iv1 = cipher;
        iv2 = plain;
    }
}

/// Decrypts `ciphertext` directly into `out` using SSSE3 VPERM AES-256-IGE.
#[target_feature(enable = "ssse3")]
pub unsafe fn decrypt_into_vperm(
    ciphertext: &[u8],
    out: &mut [u8],
    rk_words: &[u32; 60],
    iv: &[u8; 32],
) {
    let mut rk = [_mm_setzero_si128(); 15];
    for r in 0..15 {
        rk[r] = unsafe { _mm_loadu_si128(rk_words.as_ptr().add(r * 4) as *const __m128i) };
    }

    let mask_0f = _mm_set1_epi8(0x0f);
    let v14 = _mm_set1_epi8(14);
    let v15 = _mm_set1_epi8(15);
    let v63 = _mm_set1_epi8(0x63);
    let zero = _mm_setzero_si128();
    let x1b = _mm_set1_epi8(0x1b);

    let inv_ipt_lo = unsafe { load16(&INV_IPT_LO) };
    let inv_ipt_hi = unsafe { load16(&INV_IPT_HI) };
    let log_t = unsafe { load16(&LOG) };
    let inv_log_t = unsafe { load16(&INV_LOG) };
    let exp_t = unsafe { load16(&EXP) };
    let sq_nu_t = unsafe { load16(&SQ_NU) };
    let isb_a = unsafe { load16(&ISB_A) };
    let isb_b = unsafe { load16(&ISB_B) };
    let isr = unsafe { load16(&INV_SHIFT_ROWS) };
    let rot1 = unsafe { load16(&ROT1) };
    let rot2 = unsafe { load16(&ROT2) };
    let rot3 = unsafe { load16(&ROT3) };

    let mut iv1 = unsafe { _mm_loadu_si128(iv.as_ptr() as *const __m128i) };
    let mut iv2 = unsafe { _mm_loadu_si128(iv.as_ptr().add(16) as *const __m128i) };

    let blocks = ciphertext.len() / 16;
    let in_ptr = ciphertext.as_ptr();
    let out_ptr = out.as_mut_ptr();

    for i in 0..blocks {
        let cipher = unsafe { _mm_loadu_si128(in_ptr.add(i * 16) as *const __m128i) };
        let mut s = _mm_xor_si128(_mm_xor_si128(cipher, iv2), rk[14]);

        for r in (1..14).rev() {
            s = _mm_shuffle_epi8(s, isr);

            let y = _mm_xor_si128(s, v63);
            let lo = _mm_and_si128(y, mask_0f);
            let hi = _mm_and_si128(_mm_srli_epi16(y, 4), mask_0f);
            let t = _mm_xor_si128(
                _mm_shuffle_epi8(inv_ipt_lo, lo),
                _mm_shuffle_epi8(inv_ipt_hi, hi),
            );

            let a = _mm_and_si128(t, mask_0f);
            let b = _mm_and_si128(_mm_srli_epi16(t, 4), mask_0f);
            let la = _mm_shuffle_epi8(log_t, a);
            let lb = _mm_shuffle_epi8(log_t, b);
            let sq = _mm_shuffle_epi8(sq_nu_t, _mm_xor_si128(a, b));
            let ab = _mm_shuffle_epi8(exp_t, unsafe { mod15_add(la, lb, v14, v15) });
            let d_inv = _mm_shuffle_epi8(inv_log_t, _mm_xor_si128(sq, ab));

            let oa = _mm_shuffle_epi8(isb_a, unsafe { mod15_add(lb, d_inv, v14, v15) });
            let ob = _mm_shuffle_epi8(isb_b, unsafe { mod15_add(la, d_inv, v14, v15) });
            s = _mm_xor_si128(oa, ob);

            s = _mm_xor_si128(s, rk[r]);
            s = unsafe { inv_mix_columns(s, rot1, rot2, rot3, zero, x1b) };
        }

        s = _mm_shuffle_epi8(s, isr);
        let y = _mm_xor_si128(s, v63);
        let lo = _mm_and_si128(y, mask_0f);
        let hi = _mm_and_si128(_mm_srli_epi16(y, 4), mask_0f);
        let t = _mm_xor_si128(
            _mm_shuffle_epi8(inv_ipt_lo, lo),
            _mm_shuffle_epi8(inv_ipt_hi, hi),
        );

        let a = _mm_and_si128(t, mask_0f);
        let b = _mm_and_si128(_mm_srli_epi16(t, 4), mask_0f);
        let la = _mm_shuffle_epi8(log_t, a);
        let lb = _mm_shuffle_epi8(log_t, b);
        let sq = _mm_shuffle_epi8(sq_nu_t, _mm_xor_si128(a, b));
        let ab = _mm_shuffle_epi8(exp_t, unsafe { mod15_add(la, lb, v14, v15) });
        let d_inv = _mm_shuffle_epi8(inv_log_t, _mm_xor_si128(sq, ab));

        let oa = _mm_shuffle_epi8(isb_a, unsafe { mod15_add(lb, d_inv, v14, v15) });
        let ob = _mm_shuffle_epi8(isb_b, unsafe { mod15_add(la, d_inv, v14, v15) });
        s = _mm_xor_si128(oa, ob);

        let plain = _mm_xor_si128(_mm_xor_si128(s, rk[0]), iv1);
        unsafe { _mm_storeu_si128(out_ptr.add(i * 16) as *mut __m128i, plain) };

        iv1 = cipher;
        iv2 = plain;
    }
}
