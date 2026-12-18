use num_bigint::BigUint;
use rand::Rng;

const SMALL_PRIMES: &[u32] = &[
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
];

fn rem_u32(n: &BigUint, m: u32) -> u32 {
    (n % m).to_u32_digits().first().copied().unwrap_or(0)
}

/// Miller-Rabin probabilistic primality test.
pub fn is_probable_prime(n: &BigUint, rounds: usize) -> bool {
    let one = BigUint::from(1u32);
    let two = BigUint::from(2u32);
    if *n < two {
        return false;
    }

    for &p in SMALL_PRIMES {
        let p_big = BigUint::from(p);
        if *n == p_big {
            return true;
        }
        if rem_u32(n, p) == 0 {
            return false;
        }
    }

    let n_minus_1 = n - &one;
    let s = n_minus_1.trailing_zeros().unwrap_or(0);
    let d = &n_minus_1 >> s;
    let range = n - BigUint::from(3u32);

    let mut rng = rand::rng();
    let mut rand_buf = [0u8; 256];

    for _ in 0..rounds {
        rng.fill_bytes(&mut rand_buf);
        let a = (BigUint::from_bytes_be(&rand_buf) % &range) + &two;
        let mut x = a.modpow(&d, n);
        if x == one || x == n_minus_1 {
            continue;
        }

        let mut composite = true;
        for _ in 1..s {
            x = x.modpow(&two, n);
            if x == n_minus_1 {
                composite = false;
                break;
            }
        }
        if composite {
            return false;
        }
    }

    true
}

/// Enforces all mandatory MTProto 2.0 Diffie-Hellman security checks on `(dh_prime, g)`.
pub fn check_dh_prime_and_g(dh_prime: &BigUint, g: u32) -> Result<(), String> {
    // 1. Prime must be exactly 2048 bits (2^2047 < p < 2^2048).
    if dh_prime.bits() != 2048 {
        return Err(format!(
            "insecure dh_prime bit length: expected 2048, got {}",
            dh_prime.bits()
        ));
    }

    // 2. Generator `g` must be a valid Telegram generator and satisfy modular residue checks.
    let g_ok = match g {
        2 => rem_u32(dh_prime, 8) == 7,
        3 => rem_u32(dh_prime, 3) == 2,
        4 => true,
        5 => matches!(rem_u32(dh_prime, 5), 1 | 4),
        6 => matches!(rem_u32(dh_prime, 24), 19 | 23),
        7 => matches!(rem_u32(dh_prime, 7), 3 | 5 | 6),
        _ => false,
    };
    if !g_ok {
        return Err(format!(
            "insecure DH generator g={g} for the received dh_prime"
        ));
    }

    // 3. Safe-prime check: both `p` and `(p - 1) / 2` must be prime.
    if !is_probable_prime(dh_prime, 15) {
        return Err("dh_prime failed Miller-Rabin primality check".to_string());
    }
    let half = (dh_prime - BigUint::from(1u32)) >> 1;
    if !is_probable_prime(&half, 15) {
        return Err("(dh_prime - 1) / 2 failed safe-prime check".to_string());
    }

    Ok(())
}

/// Enforces Telegram's mandatory safety range on `g_a` and `g_b`:
/// `2^(2048 - 64) <= value <= dh_prime - 2^(2048 - 64)`.
pub fn check_g_a_or_b(value: &BigUint, dh_prime: &BigUint, label: &str) -> Result<(), String> {
    let one = BigUint::from(1u32);
    if *value <= one || *value >= dh_prime - &one {
        return Err(format!("{label} is outside (1, dh_prime - 1)"));
    }

    let bound = BigUint::from(1u32) << (2048 - 64);
    if *value < bound || *value > dh_prime - &bound {
        return Err(format!(
            "{label} failed MTProto 2.0 2^(2048-64) safety bound check"
        ));
    }

    Ok(())
}
