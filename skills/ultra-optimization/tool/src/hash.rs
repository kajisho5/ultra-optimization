//! SHA-256（FIPS 180-4）。答えを比べるのに使う。
//!
//! CPU に専用の命令があれば使い、なければ下の `plain` で計算する。どちらも同じ答えになることを、試験で比べる

use std::io::Read;

#[rustfmt::skip]
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn plain(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0; 64];
    for (to, from) in w.iter_mut().zip(block.as_chunks().0) {
        *to = u32::from_be_bytes(*from);
    }
    for i in 16..64 {
        let (a, b) = (w[i - 15], w[i - 2]);
        let s0 = a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3);
        let s1 = b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10);
        w[i] = s0.wrapping_add(s1).wrapping_add(w[i - 16]).wrapping_add(w[i - 7]);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for (k, w) in K.iter().zip(w) {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let t1 = h.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(*k).wrapping_add(w);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        (h, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
    }
    for (to, add) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
        *to = to.wrapping_add(add);
    }
}

/// 専用の命令で計算する。この CPU に命令がなければ、何もせずに偽を返す
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn quick(state: &mut [u32; 8], blocks: &[[u8; 64]]) -> bool {
    #[cfg(target_arch = "x86_64")]
    let able = is_x86_feature_detected!("sha") && is_x86_feature_detected!("sse4.1") && is_x86_feature_detected!("ssse3");
    #[cfg(target_arch = "aarch64")]
    let able = std::arch::is_aarch64_feature_detected!("sha2");
    if able {
        // SAFETY: 要る命令がこの CPU にあることを、すぐ上で確かめた
        unsafe { chip::blocks(state, blocks) }
    }
    able
}
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn quick(_: &mut [u32; 8], _: &[[u8; 64]]) -> bool {
    false
}
fn all(state: &mut [u32; 8], blocks: &[[u8; 64]]) {
    if !quick(state, blocks) {
        blocks.iter().for_each(|b| plain(state, b));
    }
}

#[cfg(target_arch = "x86_64")]
mod chip {
    use super::K;
    use std::arch::x86_64::*;

    fn four(words: &[u32]) -> __m128i {
        let [a, b, c, d] = [words[0], words[1], words[2], words[3]].map(u32::cast_signed);
        // SAFETY: SSE2 は、x86_64 のどの CPU にもある
        #[allow(unused_unsafe)]
        unsafe {
            _mm_set_epi32(d, c, b, a)
        }
    }

    #[target_feature(enable = "sha,sse4.1,ssse3")]
    pub fn blocks(state: &mut [u32; 8], blocks: &[[u8; 64]]) {
        // 命令は、状態を (a b e f) と (c d g h) の組で扱う
        let (low, high) = (_mm_shuffle_epi32::<0xB1>(four(&state[..4])), _mm_shuffle_epi32::<0x1B>(four(&state[4..])));
        let mut abef = _mm_alignr_epi8::<8>(low, high);
        let mut cdgh = _mm_blend_epi16::<0xF0>(high, low);
        for block in blocks {
            let old = (abef, cdgh);
            let mut w = [_mm_setzero_si128(); 4];
            for (to, from) in w.iter_mut().zip(block.as_chunks::<16>().0) {
                let mut words = [0; 4];
                words.iter_mut().zip(from.as_chunks().0).for_each(|(to, from)| *to = u32::from_be_bytes(*from));
                *to = four(&words);
            }
            for round in 0..16 {
                let i = round % 4;
                if round >= 4 {
                    let sum = _mm_add_epi32(_mm_sha256msg1_epu32(w[i], w[(i + 1) % 4]), _mm_alignr_epi8::<4>(w[(i + 3) % 4], w[(i + 2) % 4]));
                    w[i] = _mm_sha256msg2_epu32(sum, w[(i + 3) % 4]);
                }
                let sum = _mm_add_epi32(w[i], four(&K[round * 4..]));
                cdgh = _mm_sha256rnds2_epu32(cdgh, abef, sum);
                abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32::<0x0E>(sum));
            }
            abef = _mm_add_epi32(abef, old.0);
            cdgh = _mm_add_epi32(cdgh, old.1);
        }
        let words = |v: __m128i| [_mm_extract_epi32::<0>(v), _mm_extract_epi32::<1>(v), _mm_extract_epi32::<2>(v), _mm_extract_epi32::<3>(v)].map(i32::cast_unsigned);
        let ([f, e, b, a], [h, g, d, c]) = (words(abef), words(cdgh));
        *state = [a, b, c, d, e, f, g, h];
    }
}

#[cfg(target_arch = "aarch64")]
mod chip {
    use super::K;
    use std::arch::aarch64::*;

    #[target_feature(enable = "sha2")]
    pub fn blocks(state: &mut [u32; 8], blocks: &[[u8; 64]]) {
        // SAFETY: 読む先は、どれも 4 語以上ある
        let four = |words: &[u32; 4]| unsafe { vld1q_u32(words.as_ptr()) };
        let part = |from: &[u32], at: usize| four(&[from[at], from[at + 1], from[at + 2], from[at + 3]]);
        let (mut abcd, mut efgh) = (part(state, 0), part(state, 4));
        for block in blocks {
            let old = (abcd, efgh);
            let mut words = [0; 16];
            for (to, from) in words.iter_mut().zip(block.as_chunks().0) {
                *to = u32::from_be_bytes(*from);
            }
            let mut w = [part(&words, 0), part(&words, 4), part(&words, 8), part(&words, 12)];
            for round in 0..16 {
                let i = round % 4;
                if round >= 4 {
                    w[i] = vsha256su1q_u32(vsha256su0q_u32(w[i], w[(i + 1) % 4]), w[(i + 2) % 4], w[(i + 3) % 4]);
                }
                let sum = vaddq_u32(w[i], part(&K, round * 4));
                let next = vsha256hq_u32(abcd, efgh, sum);
                efgh = vsha256h2q_u32(efgh, abcd, sum);
                abcd = next;
            }
            abcd = vaddq_u32(abcd, old.0);
            efgh = vaddq_u32(efgh, old.1);
        }
        // SAFETY: 書く先は 8 語あり、4 語ずつ、重ならずに書く
        unsafe {
            vst1q_u32(state.as_mut_ptr(), abcd);
            vst1q_u32(state.as_mut_ptr().add(4), efgh);
        }
    }
}

/// 全部を読み込むと、このプロセスのメモリが増えて測定が狂うので、少しずつ読む
pub fn sha256(mut from: impl Read) -> std::io::Result<[u8; 32]> {
    let mut state = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut buffer = vec![0; 1 << 16];
    let (mut held, mut long) = (0, 0_u64);
    loop {
        let n = match from.read(&mut buffer[held..]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        held += n;
        long += n as u64;
        let whole = held - held % 64;
        all(&mut state, buffer[..whole].as_chunks().0);
        buffer.copy_within(whole..held, 0);
        held -= whole;
    }
    // 残りに 0x80 と 0 を足し、最後の 8 バイトに全体の長さ（ビット）を入れて、64 の倍数にする
    let mut last = buffer[..held].to_vec();
    last.push(0x80);
    last.resize((last.len() + 8).next_multiple_of(64) - 8, 0);
    last.extend((long * 8).to_be_bytes());
    all(&mut state, last.as_chunks().0);
    let mut out = [0; 32];
    out.as_chunks_mut().0.iter_mut().zip(state).for_each(|(to, word)| *to = word.to_be_bytes());
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{all, plain, quick, sha256};

    /// `a` を並べたものの答え。別の実装（sha256sum）で出した値で、区切り（64 バイト）の前後を入れてある
    #[rustfmt::skip]
    const ROWS: [(usize, &str); 7] = [
        (0, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (55, "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318"),
        (56, "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a"),
        (63, "7d3e74a05d7db15bce4ad9ec0658ea98e3f06eeecf16b4c6fff2da457ddc2f34"),
        (64, "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb"),
        (65, "635361c48bb9eab14198e76ea8ab7f1a41685d6ad62aa9146d301d4f17eb0ae0"),
        (1_000_000, "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"),
    ];

    #[test]
    fn known_answers() {
        let hex = |data: &[u8]| sha256(data).unwrap().iter().map(|b| format!("{b:02x}")).collect::<String>();
        // FIPS 180-4 の例
        assert_eq!(hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        for (n, want) in ROWS {
            assert_eq!(hex(&vec![b'a'; n]), want, "{n}");
        }
    }
    /// 専用の命令と、ふつうの計算が、どの長さでも同じ答えになる。命令のない CPU では、確かめるものがない
    #[test]
    fn the_chip_agrees_with_plain_code() {
        let mut seed = 0x9e37_79b9_u32;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        for count in (0..20).chain([257]) {
            for _ in 0..50 {
                let start: [u32; 8] = std::array::from_fn(|_| random());
                let blocks: Vec<[u8; 64]> = (0..count).map(|_| std::array::from_fn(|_| random() as u8)).collect();
                let (mut slow, mut fast, mut any) = (start, start, start);
                blocks.iter().for_each(|b| plain(&mut slow, b));
                all(&mut any, &blocks);
                assert_eq!(any, slow);
                if quick(&mut fast, &blocks) {
                    assert_eq!(fast, slow);
                }
            }
        }
    }
}
