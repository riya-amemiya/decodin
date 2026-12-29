#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decoded {
    Char(char, usize),
    Invalid(usize),
    Incomplete,
}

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
