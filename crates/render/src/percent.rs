use core::fmt::Write as _;

/// Encodes every byte that is no ASCII letter, no digit and not in `plain`.
#[must_use = "the encoded text is only built"]
pub fn percent_encode(bytes: &[u8], plain: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len());

    for &byte in bytes {
        if byte.is_ascii_alphanumeric() || plain.contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            write!(encoded, "%{byte:02X}").ok();
        }
    }

    encoded
}

/// A `%` without two hex digits behind it stays as it is.
#[must_use = "the decoded bytes are only built"]
pub fn percent_decode(text: &str) -> Vec<u8> {
    let mut decoded = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();

    while let Some((&first, tail)) = rest.split_first() {
        if first == b'%'
            && let [high, low, after @ ..] = tail
            && let (Some(high), Some(low)) = (hex_value(*high), hex_value(*low))
        {
            decoded.push((high << 4_u32) | low);
            rest = after;
        } else {
            decoded.push(first);
            rest = tail;
        }
    }

    decoded
}

fn hex_value(digit: u8) -> Option<u8> {
    let value = char::from(digit).to_digit(16)?;
    u8::try_from(value).ok()
}

#[cfg(test)]
mod tests;
