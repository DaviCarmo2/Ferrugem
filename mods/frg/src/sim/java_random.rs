// SPDX-License-Identifier: LGPL-3.0-only

//! O sorteio do jogo base, para a mesma semente dar os mesmos numeros que na referencia.

const GOLDEN_RATIO: u64 = 0x9e37_79b9_7f4a_7c15;
const SILVER_RATIO: u64 = 0x6a09_e667_f3bc_c909;

pub struct Xoroshiro {
    lo: u64,
    hi: u64,
}

fn mix(mut value: u64) -> u64 {
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

impl Xoroshiro {
    fn from_seed(seed: i64) -> Self {
        let lo = seed.cast_unsigned() ^ SILVER_RATIO;
        Self::from_state(mix(lo), mix(lo.wrapping_add(GOLDEN_RATIO)))
    }

    /// `XoroshiroRandomSource(lo, hi)`.
    pub fn from_state(lo: u64, hi: u64) -> Self {
        if lo | hi == 0 {
            return Self { lo: GOLDEN_RATIO, hi: SILVER_RATIO };
        }
        Self { lo, hi }
    }

    fn next(&mut self) -> u64 {
        let (lo, hi) = (self.lo, self.hi ^ self.lo);
        let result = lo.wrapping_add(self.hi).rotate_left(17).wrapping_add(lo);
        self.lo = lo.rotate_left(49) ^ hi ^ (hi << 21);
        self.hi = hi.rotate_left(28);
        result
    }

    /// Um numero de 0 ate `bound`, sem ele e sem vies.
    pub fn below(&mut self, bound: u32) -> u32 {
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let product = u64::from(self.next() as u32) * u64::from(bound);
            if product as u32 >= threshold {
                return (product >> 32) as u32;
            }
        }
    }

    /// O mesmo com 24 bits, em precisao simples.
    pub fn short_fraction(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1_u32 << 24) as f32
    }

    /// Um numero de 0 a 1, sem o 1, com 53 bits.
    pub fn fraction(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }
}

/// O numero de `name` neste mundo, de 0 ate `bound`, sem ele. `bound` nao pode ser zero.
///
/// E `XoroshiroRandomSource(semente).forkPositional().fromHashOf(nome).nextInt(limite)`.
pub fn draw_by_name(seed: i64, name: &str, bound: u32) -> u32 {
    let mut world = Xoroshiro::from_seed(seed);
    let [lo, hi] = md5(name.as_bytes());
    Xoroshiro::from_state(lo ^ world.next(), hi ^ world.next()).below(bound)
}

/// MD5 de RFC 1321, como dois inteiros big-endian. Serve de mistura de bits, nao de seguranca.
pub fn md5(message: &[u8]) -> [u64; 2] {
    const TURNS: [[u32; 4]; 4] =
        [[7, 12, 17, 22], [5, 9, 14, 20], [4, 11, 16, 23], [6, 10, 15, 21]];
    let mut padded = message.to_vec();
    padded.push(0x80);
    padded.resize(padded.len().next_multiple_of(64), 0);
    if padded.len() - message.len() < 9 {
        padded.resize(padded.len() + 64, 0);
    }
    let size = padded.len() - 8;
    padded[size..].copy_from_slice(&(message.len() as u64 * 8).to_le_bytes());

    let mut state = [0x6745_2301_u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    for block in padded.as_chunks::<64>().0 {
        let word = |index: usize| {
            let at = index % 16 * 4;
            u32::from_le_bytes([block[at], block[at + 1], block[at + 2], block[at + 3]])
        };
        let [mut a, mut b, mut c, mut d] = state;
        for step in 0..64 {
            let (mixed, index) = match step / 16 {
                0 => ((b & c) | (!b & d), step),
                1 => ((d & b) | (!d & c), 5 * step + 1),
                2 => (b ^ c ^ d, 3 * step + 5),
                _ => (c ^ (b | !d), 7 * step),
            };
            let sine = (((step + 1) as f64).sin().abs() * 4_294_967_296.0) as u32;
            let sum = a.wrapping_add(mixed).wrapping_add(sine).wrapping_add(word(index));
            (a, d, c) = (d, c, b);
            b = b.wrapping_add(sum.rotate_left(TURNS[step / 16][step % 4]));
        }
        for (total, part) in state.iter_mut().zip([a, b, c, d]) {
            *total = total.wrapping_add(part);
        }
    }
    let half = |low: u32, high: u32| {
        u64::from(low.swap_bytes()) << 32 | u64::from(high.swap_bytes())
    };
    [half(state[0], state[1]), half(state[2], state[3])]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vetores da RFC 1321, mais os tamanhos em que o preenchimento muda de bloco.
    #[test]
    fn md5_matches_the_standard() {
        for (message, expected) in [
            (String::new(), [0xd41d_8cd9_8f00_b204, 0xe980_0998_ecf8_427e]),
            ("abc".into(), [0x9001_5098_3cd2_4fb0, 0xd696_3f7d_28e1_7f72]),
            ("a".repeat(55), [0xef17_72b6_dff9_a122, 0x3585_5295_4ad0_df65]),
            ("a".repeat(56), [0x3b0c_8ac7_03f8_28b0, 0x4c6c_1970_06d1_7218]),
            ("a".repeat(64), [0x0148_42d4_80b5_7149, 0x5a4a_0363_793f_7367]),
        ] {
            assert_eq!(md5(message.as_bytes()), expected, "{} bytes", message.len());
        }
    }
}
