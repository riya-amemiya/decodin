use std::hint::black_box;
use std::time::{Duration, Instant};

use decodin::{Decoded, decode, decode_utf8};

const RUNS: usize = 30;

const REPEATS: u32 = 64;

const SIZE: u32 = 64 << 10;

const TEXTS: [(&str, &str); 5] = [
    ("ASCII", "The quick brown fox jumps over the lazy dog. "),
    ("2 bytes", "\u{41F}\u{440}\u{438}\u{432}\u{435}\u{442}"),
    (
        "3 bytes",
        "\u{3053}\u{3093}\u{306B}\u{3061}\u{306F}\u{4E16}\u{754C}",
    ),
    ("4 bytes", "\u{1F600}\u{1F680}\u{1F389}"),
    (
        "mixed",
        "fox \u{41F}\u{440}\u{438} \u{4E16}\u{754C}\u{3002} \u{1F600}",
    ),
];

type Sum = fn(&[u8]) -> u32;

fn sum_decode(mut bytes: &[u8]) -> u32 {
    let mut sum = 0_u32;
    while !bytes.is_empty() {
        let (c, len) = match decode(bytes) {
            Decoded::Char(c, len) => (c, len),
            Decoded::Invalid(len) => (char::REPLACEMENT_CHARACTER, len),
            Decoded::Incomplete => (char::REPLACEMENT_CHARACTER, bytes.len()),
        };
        sum = sum.wrapping_add(u32::from(c));
        bytes = &bytes[len..];
    }
    sum
}

fn sum_decode_utf8(mut bytes: &[u8]) -> u32 {
    let mut sum = 0_u32;
    while !bytes.is_empty() {
        let (c, len) = decode_utf8(bytes);
        sum = sum.wrapping_add(u32::from(c.unwrap_or(char::REPLACEMENT_CHARACTER)));
        bytes = &bytes[len..];
    }
    sum
}

fn sum_std(bytes: &[u8]) -> u32 {
    let mut sum = 0_u32;
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            sum = sum.wrapping_add(u32::from(c));
        }
        if !chunk.invalid().is_empty() {
            sum = sum.wrapping_add(u32::from(char::REPLACEMENT_CHARACTER));
        }
    }
    sum
}

fn random_bytes() -> Vec<u8> {
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    (0..SIZE)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed.to_le_bytes()[3]
        })
        .collect()
}

fn rates(input: &[u8], sums: [Sum; 3]) -> [f64; 3] {
    let mut best = [Duration::MAX; 3];
    for _ in 0..RUNS {
        for (best, sum) in best.iter_mut().zip(sums) {
            let start = Instant::now();
            for _ in 0..REPEATS {
                black_box(sum(black_box(input)));
            }
            *best = start.elapsed().min(*best);
        }
    }
    best.map(|time| f64::from(SIZE) * f64::from(REPEATS) / time.as_secs_f64() / f64::from(1 << 20))
}

fn main() {
    let mut inputs: Vec<(&str, Vec<u8>)> = TEXTS
        .iter()
        .map(|&(name, text)| {
            let bytes = text.bytes().cycle().take(SIZE as usize).collect();
            (name, bytes)
        })
        .collect();
    inputs.push(("random", random_bytes()));
    println!("| MiB/s | decodin | std `utf8_chunks` |");
    println!("| --- | --- | --- |");
    for (name, input) in inputs {
        assert_eq!(sum_decode(&input), sum_std(&input));
        assert_eq!(sum_decode_utf8(&input), sum_std(&input));
        let [decode, decode_utf8, std] = rates(&input, [sum_decode, sum_decode_utf8, sum_std]);
        println!("| `decode` {name} | {decode:.0} | {std:.0} |");
        println!("| `decode_utf8` {name} | {decode_utf8:.0} | {std:.0} |");
    }
}
