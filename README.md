# decodin

UTF-8 decoder that reads one character at a time from the start of a byte slice. It tells bytes that can never become a character from a character that is cut off at the end of the slice, so it fits input that arrives in pieces and input that is not valid UTF-8. The crate has no dependencies and no `unsafe`.

## Installation

```bash
cargo add decodin
```

## Usage

```rust
use decodin::{Decoded, decode, decode_utf8};

fn main() {
    assert_eq!(decode("\u{3042}bc".as_bytes()), Decoded::Char('\u{3042}', 3));
    assert_eq!(decode(b"\xE3\x81x"), Decoded::Invalid(2));
    assert_eq!(decode(b"\xE3\x81"), Decoded::Incomplete);

    assert_eq!(decode_utf8(b"flag{utf8}"), (Some('f'), 1));
    assert_eq!(decode_utf8(b"\xFFlag"), (None, 1));
}
```

A loop over a whole slice takes the returned length off its start each time.

```rust
fn lossy(mut bytes: &[u8]) -> String {
    let mut text = String::new();
    while !bytes.is_empty() {
        let (c, len) = decodin::decode_utf8(bytes);
        text.push(c.unwrap_or(char::REPLACEMENT_CHARACTER));
        bytes = &bytes[len..];
    }
    text
}
```

## Contents

| Item          | Contents                                                                                                            |
| ------------- | ------------------------------------------------------------------------------------------------------------------- |
| `decode`      | Decodes the first character of a slice and returns a `Decoded`                                                      |
| `Decoded`     | `Char` with the character and its length in bytes, `Invalid` with the number of bytes to skip, and `Incomplete` for a slice that is empty or ends inside a character |
| `decode_utf8` | Returns the character, or `None` for invalid and incomplete bytes, and the number of bytes to skip                  |

`Invalid` counts the bytes that the Unicode Standard replaces with one U+FFFD, which is also what `String::from_utf8_lossy` does. [docs/architecture.md](https://github.com/riya-amemiya/decodin/blob/main/docs/architecture.md) explains the rule and the order of the checks.

## Benchmark

```bash
cargo bench
```

It prints the rates of both functions next to those of [`utf8_chunks`](https://doc.rust-lang.org/std/primitive.slice.html#method.utf8_chunks) and `chars` of the standard library.

## Fuzzing

```bash
cargo +nightly install cargo-fuzz --locked
cargo +nightly fuzz run decode
```

## License

[MIT](https://github.com/riya-amemiya/decodin/blob/main/LICENSE)
