#![no_main]

use std::str::from_utf8;

use decodin::{Decoded, decode, decode_utf8};
use libfuzzer_sys::fuzz_target;

fn error_of(bytes: &[u8]) -> Option<(usize, Option<usize>)> {
    from_utf8(bytes)
        .err()
        .map(|error| (error.valid_up_to(), error.error_len()))
}

fuzz_target!(|bytes: &[u8]| {
    let mut text = String::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        let (c, len) = match decode(rest) {
            Decoded::Char(c, len) => {
                assert_eq!(from_utf8(&rest[..len]), Ok(c.to_string().as_str()));
                (Some(c), len)
            }
            Decoded::Invalid(len) => {
                assert_eq!(error_of(rest), Some((0, Some(len))));
                (None, len)
            }
            Decoded::Incomplete => {
                assert_eq!(error_of(rest), Some((0, None)));
                (None, rest.len())
            }
        };
        assert_eq!(decode_utf8(rest), (c, len));
        text.push(c.unwrap_or(char::REPLACEMENT_CHARACTER));
        rest = &rest[len..];
    }
    assert_eq!(text, String::from_utf8_lossy(bytes));
});
