use encoding_rs::GBK;

pub fn is_valid_utf8(raw: &[u8]) -> bool {
    std::str::from_utf8(raw).is_ok()
}

fn escape_bytes(raw: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out: Vec<u8> = Vec::new();
    for &c in raw {
        if (0x20..0x7f).contains(&c) && c != b'\\' {
            out.push(c);
        } else if c == b'\\' {
            out.extend_from_slice(b"\\\\");
        } else {
            out.extend_from_slice(b"\\x");
            out.push(DIGITS[(c >> 4) as usize]);
            out.push(DIGITS[(c & 15) as usize]);
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

// Converts raw VC:MP text (UTF-8 first, then GBK/CP936) to UTF-8.
// Undecodable bytes are rendered as \xNN.
pub fn to_utf8_lossy(raw: &[u8]) -> String {
    if let Ok(s) = std::str::from_utf8(raw) {
        return s.to_string();
    }
    let (cow, _, had_errors) = GBK.decode(raw);
    if !had_errors {
        return cow.into_owned();
    }
    escape_bytes(raw)
}

pub fn escape_for_log(utf8: &str) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out: Vec<u8> = Vec::with_capacity(utf8.len() + 8);
    for &c in utf8.as_bytes() {
        match c {
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            _ if c < 0x20 || c == 0x7f => {
                out.extend_from_slice(b"\\x");
                out.push(DIGITS[(c >> 4) as usize]);
                out.push(DIGITS[(c & 15) as usize]);
            }
            _ => out.push(c),
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

pub fn json_escape(utf8: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(utf8.len() + 8);
    for &c in utf8.as_bytes() {
        match c {
            b'"' => out.extend_from_slice(b"\\\""),
            b'\\' => out.extend_from_slice(b"\\\\"),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            _ if c < 0x20 || c == 0x7f => {
                out.extend_from_slice(format!("\\u{:04x}", c as u32).as_bytes());
            }
            _ => out.push(c),
        }
    }
    String::from_utf8(out).unwrap_or_default()
}

pub fn json_string(raw: &[u8]) -> String {
    format!("\"{}\"", json_escape(&to_utf8_lossy(raw)))
}
