/// Factorizes a 64-bit semiprime `pq` into `(p, q)` with `p < q` using Brent's Pollard Rho.
pub fn factorize_pq(pq: u64) -> Result<(u64, u64), String> {
    if pq < 4 {
        return Err(format!("invalid pq value: {pq}"));
    }
    if pq % 2 == 0 {
        return Ok((2, pq / 2));
    }

    let n = pq as u128;
    let mut c: u128 = 1;

    loop {
        let mut y: u128 = 2;
        let mut r: u64 = 1;
        let mut q_acc: u128 = 1;
        let mut g: u128 = 1;
        let mut x: u128 = 0;
        let mut ys: u128 = 0;

        while g == 1 {
            x = y;
            for _ in 0..r {
                y = (y * y + c) % n;
            }
            let mut k = 0;
            while k < r && g == 1 {
                ys = y;
                let limit = (r - k).min(128);
                for _ in 0..limit {
                    y = (y * y + c) % n;
                    let diff = if x > y { x - y } else { y - x };
                    q_acc = (q_acc * diff) % n;
                }
                g = gcd(q_acc, n);
                k += limit;
            }
            r *= 2;
        }

        if g == n {
            loop {
                ys = (ys * ys + c) % n;
                let diff = if x > ys { x - ys } else { ys - x };
                g = gcd(diff, n);
                if g > 1 {
                    break;
                }
            }
        }

        if g < n {
            let p = g as u64;
            let q = pq / p;
            return Ok(if p < q { (p, q) } else { (q, p) });
        }

        c += 1;
        if c > 1000 {
            return Err(format!("failed to factorize pq={pq}"));
        }
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}
