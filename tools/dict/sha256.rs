//! SHA-256, only to recognise the downloaded files.

fn primes() -> impl Iterator<Item = u64> {
    (2u64..).filter(|n| (2..*n).all(|d| n % d != 0))
}

/// The first 32 bits after the point of the `root`-th root (2 or 3) of a prime.
fn fraction(prime: u64, root: u32) -> u32 {
    // The largest x with x^root <= prime * 2^(32 * root).
    let target = u128::from(prime) << (32 * root);
    let (mut low, mut high) = (0u128, 1u128 << 37);
    while high - low > 1 {
        let middle = (low + high) / 2;
        if middle.pow(root) <= target { low = middle } else { high = middle }
    }
    low as u32
}

pub fn hex(data: &[u8]) -> String {
    let k: Vec<u32> = primes().take(64).map(|p| fraction(p, 3)).collect();
    let mut h: Vec<u32> = primes().take(8).map(|p| fraction(p, 2)).collect();
    let mut data = data.to_vec();
    let bits = data.len() as u64 * 8;
    data.push(0x80);
    data.resize(data.len().next_multiple_of(64), 0);
    if bits / 8 % 64 >= 56 {
        data.resize(data.len() + 64, 0);
    }
    let end = data.len() - 8;
    data[end..].copy_from_slice(&bits.to_be_bytes());
    for block in data.as_chunks::<64>().0 {
        let mut w: Vec<u32> = block.as_chunks::<4>().0.iter().map(|b| u32::from_be_bytes(*b)).collect();
        for i in 16..64 {
            let (a, b) = (w[i - 15], w[i - 2]);
            let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
            let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
            w.push(w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1));
        }
        let mut v = h.clone();
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let choice = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(choice).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let most = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v.rotate_right(1);
            v[4] = v[4].wrapping_add(t1);
            v[0] = t1.wrapping_add(s0).wrapping_add(most);
        }
        for (h, v) in h.iter_mut().zip(v) {
            *h = h.wrapping_add(v);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
