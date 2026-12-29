use crate::{Decoded, decode, decode_utf8};

const EDGES: [u8; 24] = [
    0x00, 0x7F, 0x80, 0x8F, 0x90, 0x9F, 0xA0, 0xBF, 0xC0, 0xC1, 0xC2, 0xDF, 0xE0, 0xE1, 0xEC, 0xED,
    0xEE, 0xEF, 0xF0, 0xF1, 0xF3, 0xF4, 0xF5, 0xFF,
];

fn decode_with_std(bytes: &[u8]) -> Decoded {
    let first = bytes
        .utf8_chunks()
        .next()
        .and_then(|chunk| chunk.valid().chars().next());
    match (first, std::str::from_utf8(bytes)) {
        (Some(c), _) => Decoded::Char(c, c.len_utf8()),
        (None, Err(error)) => error
            .error_len()
            .map_or(Decoded::Incomplete, Decoded::Invalid),
        (None, Ok(_)) => Decoded::Incomplete,
    }
}

#[test]
fn every_scalar_value_decodes_to_itself_and_its_length() {
    for c in (0..=0x0010_FFFF).filter_map(char::from_u32) {
        let mut buffer = [0; 4];
        let encoded = c.encode_utf8(&mut buffer).as_bytes();
        assert_eq!(decode(encoded), Decoded::Char(c, encoded.len()));
    }
}

#[test]
fn edges_of_every_byte_range_decode_as_in_the_standard_library() {
    for length in 0..=4 {
        for number in 0..EDGES.len().pow(length) {
            let bytes: Vec<u8> = (0..length)
                .map(|place| EDGES[number / EDGES.len().pow(place) % EDGES.len()])
                .collect();
            assert_eq!(decode(&bytes), decode_with_std(&bytes), "{bytes:02X?}");
        }
    }
}

#[test]
fn bytes_after_the_first_character_are_left_alone() {
    assert_eq!(decode(b"a\xFF"), Decoded::Char('a', 1));
    assert_eq!(decode(b"\xC3\xA9\xFF"), Decoded::Char('\u{E9}', 2));
    assert_eq!(decode(b"\xE2\x98\x83\xFF"), Decoded::Char('\u{2603}', 3));
    assert_eq!(
        decode(b"\xF0\x9F\x98\x80\xFF"),
        Decoded::Char('\u{1F600}', 4)
    );
}

#[test]
fn no_bytes_are_incomplete() {
    assert_eq!(decode(b""), Decoded::Incomplete);
}

#[test]
fn start_of_a_character_at_the_end_is_incomplete() {
    assert_eq!(decode(b"\xC3"), Decoded::Incomplete);
    assert_eq!(decode(b"\xE3"), Decoded::Incomplete);
    assert_eq!(decode(b"\xE3\x81"), Decoded::Incomplete);
    assert_eq!(decode(b"\xF0\x9F\x98"), Decoded::Incomplete);
}

#[test]
fn interrupted_character_is_invalid_up_to_the_byte_that_breaks_it() {
    assert_eq!(decode(b"\xE2\x98x"), Decoded::Invalid(2));
    assert_eq!(decode(b"\xE3\x1B"), Decoded::Invalid(1));
    assert_eq!(decode(b"\xF0\x9F\x98A"), Decoded::Invalid(3));
}

#[test]
fn byte_that_starts_no_character_is_invalid() {
    assert_eq!(decode(b"\x80"), Decoded::Invalid(1));
    assert_eq!(decode(b"\xF5\x80\x80\x80"), Decoded::Invalid(1));
    assert_eq!(decode(b"\xFF"), Decoded::Invalid(1));
}

#[test]
fn overlong_encoding_is_invalid() {
    assert_eq!(decode(b"\xC0\xAF"), Decoded::Invalid(1));
    assert_eq!(decode(b"\xC1\xBF"), Decoded::Invalid(1));
    assert_eq!(decode(b"\xE0\x80\x80"), Decoded::Invalid(1));
    assert_eq!(decode(b"\xF0\x80\x80\x80"), Decoded::Invalid(1));
}

#[test]
fn surrogate_is_invalid() {
    assert_eq!(decode(b"\xED\xA0\x80"), Decoded::Invalid(1));
}

#[test]
fn value_above_the_last_scalar_value_is_invalid() {
    assert_eq!(decode(b"\xF4\x90\x80\x80"), Decoded::Invalid(1));
}

#[test]
fn decode_utf8_returns_the_character_and_its_length() {
    assert_eq!(decode_utf8(b"a"), (Some('a'), 1));
    assert_eq!(decode_utf8(b"\xE2\x98\x83"), (Some('\u{2603}'), 3));
}

#[test]
fn decode_utf8_returns_the_length_of_invalid_bytes() {
    assert_eq!(decode_utf8(b"\xFF"), (None, 1));
    assert_eq!(decode_utf8(b"\xE2\x98x"), (None, 2));
}

#[test]
fn decode_utf8_takes_all_bytes_of_an_incomplete_character() {
    assert_eq!(decode_utf8(b""), (None, 0));
    assert_eq!(decode_utf8(b"\xE2\x98"), (None, 2));
}
