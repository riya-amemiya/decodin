# Architecture

`decodin` decodes the first character of a byte slice that holds UTF-8. The whole crate is `src/lib.rs`, with its tests in `src/tests.rs`. It works on byte slices, allocates nothing, depends on no crate, and has no `unsafe`.

The caller keeps the position. Each call looks at 4 bytes at most and returns how many of them belong to the result, and the caller takes them off the slice before the next call.

```mermaid
flowchart LR
    utf8["decode_utf8"] --> decode["decode"]
    decode -- "1, 2, or 3 bytes, common ranges" --> char["Decoded::Char"]
    decode -- "every other slice" --> general["decode_general"]
    general --> char
    general --> invalid["Decoded::Invalid"]
    general --> incomplete["Decoded::Incomplete"]
```

## Results

| Result           | Slice                                                                          | Bytes to skip                                 |
| ---------------- | ------------------------------------------------------------------------------ | --------------------------------------------- |
| `Char(c, len)`   | Starts with the encoding of `c`                                                | `len`, from 1 to 4                            |
| `Invalid(len)`   | Starts with bytes that no further byte turns into a character                  | `len`, from 1 to 3                            |
| `Incomplete`     | Is empty, or is the start of a character whose remaining bytes are not there    | None, or the whole slice when no more follows |

`Incomplete` is what a reader of a stream needs. It keeps the bytes, appends the next piece, and calls `decode` again. A caller that has all the input treats them as one invalid sequence, and `decode_utf8` does that. It returns `None` with the length of the slice.

## Valid sequences

The first byte gives the number of bytes and the range of the second byte. The third and the fourth byte are always in `80..BF`.

| First byte               | Bytes | Second byte | Characters                                                     |
| ------------------------ | ----- | ----------- | -------------------------------------------------------------- |
| `00..7F`                 | 1     |             | U+0000 to U+007F                                               |
| `C2..DF`                 | 2     | `80..BF`    | U+0080 to U+07FF                                               |
| `E0`                     | 3     | `A0..BF`    | U+0800 to U+0FFF                                               |
| `E1..EC`, `EE..EF`       | 3     | `80..BF`    | U+1000 to U+CFFF, U+E000 to U+FFFF                             |
| `ED`                     | 3     | `80..9F`    | U+D000 to U+D7FF                                               |
| `F0`                     | 4     | `90..BF`    | U+10000 to U+3FFFF                                             |
| `F1..F3`                 | 4     | `80..BF`    | U+40000 to U+FFFFF                                             |
| `F4`                     | 4     | `80..8F`    | U+100000 to U+10FFFF                                           |

This is the table of well-formed byte sequences in chapter 3 of the Unicode Standard. The narrower ranges after `E0`, `ED`, `F0`, and `F4` leave out the overlong encodings, the surrogates, and the values above U+10FFFF. `80..C1` and `F5..FF` start no character.

## Length of invalid bytes

`Invalid` counts the longest start of a valid sequence, and at least 1 byte. `E2 98 78` gives 2, because `E2 98` starts a character and `78` cannot continue it. `E0 80 80` gives 1, because `80` is outside of the range of the second byte after `E0`. The Unicode Standard names these bytes a maximal subpart and replaces each with one U+FFFD. `String::from_utf8_lossy` and the decoder of the WHATWG Encoding Standard do the same.

## Order of the checks

`decode` is inlined into the loop of the caller and matches the patterns of the frequent cases itself. These are 1 byte, 3 bytes after the first bytes that take any continuation byte, and 2 bytes. A match has checked every byte, so the character comes from shifts alone. Everything else goes to `decode_general`, which stays a call. That is each 4-byte character, a 3-byte character after `E0` or `ED`, and every invalid or incomplete slice. `decode_general` looks the second byte up in the table above and walks over the bytes one after another.

## Tests, benchmark, and fuzzing

`src/tests.rs` decodes every scalar value, and compares `decode` with the standard library on every slice of up to 4 bytes that is built from the first and the last byte of each range in the table. `benches/speed.rs` prints the rates for characters of each length, a mix of them, and random bytes next to those of the standard library, and first checks that both decode the same characters.

`fuzz/` is a workspace of its own, so its dependency stays out of the lock file of the crate. The target `decode` walks over the input and compares each result with `std::str::from_utf8` and the whole text with `String::from_utf8_lossy`. ClusterFuzzLite runs it through `.clusterfuzzlite/build.sh`.
