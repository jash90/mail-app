//! Text encoding, base64 and HTML entities.

/// Repairs UTF-8 that was read as Latin-1, up to three times over.
pub fn fix_text_encoding(text: &str) -> String {
    let mut current = text.to_owned();
    for _ in 0..3 {
        let Some(decoded) = read_as_utf8(&current) else {
            break;
        };
        current = decoded;
    }
    current
}

/// `None` when the text is not UTF-8 that was read as Latin-1.
fn read_as_utf8(text: &str) -> Option<String> {
    if text.is_ascii() {
        return None;
    }
    let bytes: Option<Vec<u8>> = text.chars().map(|c| u8::try_from(c).ok()).collect();
    let decoded = String::from_utf8(bytes?).ok()?;
    // `TextDecoder` drops one byte order mark
    match decoded.strip_prefix('\u{feff}') {
        Some(rest) => Some(rest.to_owned()),
        None => Some(decoded),
    }
}

/// Reads URL-safe or standard base64 as loosely as `Buffer` does: characters
/// outside the alphabet are skipped and padding ends the text. Broken UTF-8
/// becomes U+FFFD.
pub fn base64_decode(data: &str) -> String {
    let mut bytes = Vec::with_capacity(data.len() / 4 * 3 + 3);
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in data.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            _ => continue,
        };
        buffer = buffer << 6 | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((buffer >> bits) as u8);
        }
    }
    String::from_utf8(bytes)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len().div_ceil(3) * 4);
    for chunk in text.as_bytes().chunks(3) {
        let mut bytes = [0; 4];
        bytes[1..=chunk.len()].copy_from_slice(chunk);
        let group = u32::from_be_bytes(bytes);
        for position in 0..4 {
            let index = group >> (18 - 6 * position) & 63;
            // Two characters hold one byte, three hold two
            let is_padding = position > chunk.len();
            out.push(if is_padding {
                '='
            } else {
                char::from(ALPHABET[index as usize])
            });
        }
    }
    out
}

/// URL-safe base64 without padding.
pub fn base64_url_encode(text: &str) -> String {
    base64_encode(text)
        .trim_end_matches('=')
        .replace('+', "-")
        .replace('/', "_")
}

/// Decodes the entities of a Gmail snippet: numbers and the few names that
/// Gmail escapes. A number that is no character becomes U+FFFD.
pub fn decode_html_entities(text: &str) -> String {
    // UTF-16, because two entities may hold the halves of one character
    let mut units: Vec<u16> = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        units.extend(rest[..start].encode_utf16());
        rest = &rest[start + 1..];
        let (code, after) = entity(rest).unwrap_or((u32::from('&'), rest));
        match u16::try_from(code) {
            Ok(unit) => units.push(unit),
            Err(_) => {
                let c = char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER);
                units.extend_from_slice(c.encode_utf16(&mut [0; 2]));
            }
        }
        rest = after;
    }
    units.extend(rest.encode_utf16());
    String::from_utf16_lossy(&units)
}

/// The number of the character that the entity at the start of the text stands
/// for, and the text after it. The ampersand is already gone.
fn entity(text: &str) -> Option<(u32, &str)> {
    let end = text.find(|c: char| !c.is_ascii_alphanumeric() && c != '#')?;
    let (name, rest) = text.split_at(end);
    let rest = rest.strip_prefix(';')?;
    let named = |c: char| Some((u32::from(c), rest));
    match name {
        "amp" => return named('&'),
        "lt" => return named('<'),
        "gt" => return named('>'),
        "quot" => return named('"'),
        _ => {}
    }
    let number = name.strip_prefix('#')?;
    let (digits, radix) = match number.strip_prefix('x') {
        Some(digits) => (digits, 16),
        None => (number, 10),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    // Too many digits are as far out of range as a number can be
    let code = u32::from_str_radix(digits, radix).unwrap_or(u32::MAX);
    Some((code, rest))
}
