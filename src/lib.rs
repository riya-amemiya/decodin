#![doc = include_str!("../README.md")]

/// What [`decode`] finds at the start of a byte slice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decoded {
    /// The slice starts with the encoding of this character, which takes this
    /// number of bytes, from 1 to 4.
    Char(char, usize),
    /// The slice starts with bytes that no further byte turns into a
    /// character. The number, from 1 to 3, is how many of them to skip before
    /// the next call.
    ///
    /// These bytes are a maximal subpart as the Unicode Standard defines it,
    /// which [`String::from_utf8_lossy`] replaces with one U+FFFD.
    Invalid(usize),
    /// The slice is empty, or it ends inside a character that more bytes can
    /// complete.
    ///
    /// A reader of a stream keeps the bytes, appends the next ones, and calls
    /// [`decode`] again. At the end of the input, the bytes that are left are
    /// one invalid sequence.
    Incomplete,
}

/// Decodes the first character of `bytes`.
///
/// A returned length never reaches past the end of `bytes`, so a loop can
/// take that many bytes off the start and call `decode` again. The function
/// never panics.
///
/// # Examples
///
/// ```
/// use decodin::{Decoded, decode};
///
/// assert_eq!(decode(b"flag"), Decoded::Char('f', 1));
/// assert_eq!(decode(b"\xC3\xA9t"), Decoded::Char('\u{e9}', 2));
/// assert_eq!(decode(b"\xFFflag"), Decoded::Invalid(1));
/// assert_eq!(decode(b"\xC3"), Decoded::Incomplete);
/// assert_eq!(decode(b""), Decoded::Incomplete);
/// ```
#[inline]
#[must_use]
pub fn decode(bytes: &[u8]) -> Decoded {
    match *bytes {
        [lead @ 0x00..=0x7F, ..] => Decoded::Char(char::from(lead), 1),
        [
            lead @ (0xE1..=0xEC | 0xEE..=0xEF),
            second @ 0x80..=0xBF,
            third @ 0x80..=0xBF,
            ..,
        ] => Decoded::Char(
            char::from_u32(
                u32::from(lead & 0x0F) << 12
                    | u32::from(second & 0x3F) << 6
                    | u32::from(third & 0x3F),
            )
            .unwrap_or(char::REPLACEMENT_CHARACTER),
            3,
        ),
        [lead @ 0xC2..=0xDF, second @ 0x80..=0xBF, ..] => Decoded::Char(
            char::from_u32(u32::from(lead & 0x1F) << 6 | u32::from(second & 0x3F))
                .unwrap_or(char::REPLACEMENT_CHARACTER),
            2,
        ),
        _ => decode_general(bytes),
    }
}

fn decode_general(bytes: &[u8]) -> Decoded {
    let Some(&lead) = bytes.first() else {
        return Decoded::Incomplete;
    };
    let (need, low, high) = match lead {
        0xC2..=0xDF => (1, 0x80, 0xBF),
        0xE0 => (2, 0xA0, 0xBF),
        0xE1..=0xEC | 0xEE..=0xEF => (2, 0x80, 0xBF),
        0xED => (2, 0x80, 0x9F),
        0xF0 => (3, 0x90, 0xBF),
        0xF1..=0xF3 => (3, 0x80, 0xBF),
        0xF4 => (3, 0x80, 0x8F),
        _ => return Decoded::Invalid(1),
    };
    let mut code = u32::from(lead) & (0x7F >> (need + 1));
    for index in 1..=need {
        let Some(&byte) = bytes.get(index) else {
            return Decoded::Incomplete;
        };
        let valid = if index == 1 {
            (low..=high).contains(&byte)
        } else {
            (0x80..=0xBF).contains(&byte)
        };
        if !valid {
            return Decoded::Invalid(index);
        }
        code = (code << 6) | u32::from(byte & 0x3F);
    }
    Decoded::Char(
        char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER),
        need + 1,
    )
}

/// Decodes the first character of `bytes`, for input that is complete.
///
/// It returns the character and its length in bytes, or `None` and the number
/// of bytes to skip. A character that is cut off at the end of `bytes` counts
/// as invalid, so all of its bytes are skipped. [`decode`] tells the two cases
/// apart.
///
/// The number is 0 only for an empty slice, so a loop that takes that many
/// bytes off the start ends once the slice is empty. The function never
/// panics.
///
/// # Examples
///
/// ```
/// use decodin::decode_utf8;
///
/// assert_eq!(decode_utf8(b"\xC3\xA9t"), (Some('\u{e9}'), 2));
/// assert_eq!(decode_utf8(b"\xFFflag"), (None, 1));
/// assert_eq!(decode_utf8(b"\xE3\x81"), (None, 2));
/// assert_eq!(decode_utf8(b""), (None, 0));
/// ```
#[inline]
#[must_use]
pub fn decode_utf8(bytes: &[u8]) -> (Option<char>, usize) {
    match decode(bytes) {
        Decoded::Char(c, len) => (Some(c), len),
        Decoded::Invalid(len) => (None, len),
        Decoded::Incomplete => (None, bytes.len()),
    }
}

#[cfg(test)]
mod tests;
