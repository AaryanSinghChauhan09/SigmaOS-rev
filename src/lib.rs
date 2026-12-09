// SPDX-License-Identifier: GPL-3.0-or-later
//! rev — reverse lines characterwise.
//!
//! Faithful port of util-linux `rev(1)`: reads records separated by `\n`
//! (or `\0` with `-0`/`--zero`), reverses the characters before the
//! separator and writes them back unchanged. Reversal is by wide
//! character, not byte, matching `fgetwc`/`fputwc` locale semantics.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Decode input bytes to wide chars. In UTF-8 mode an invalid sequence
/// truncates the stream (as `fgetwc` hitting `WEOF` would); in single-byte
/// mode each byte maps to its value and bytes >= 0x80 end the stream.
fn decode(data: &[u8], utf8: bool) -> Vec<u32> {
    if !utf8 {
        return data
            .iter()
            .take_while(|&&b| b < 0x80)
            .map(|&b| b as u32)
            .collect();
    }
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        if b < 0x80 {
            out.push(b as u32);
            i += 1;
            continue;
        }
        let (len, mut cp) = if b >= 0xf0 {
            (4usize, (b & 0x07) as u32)
        } else if b >= 0xe0 {
            (3, (b & 0x0f) as u32)
        } else if b >= 0xc0 {
            (2, (b & 0x1f) as u32)
        } else {
            break;
        };
        if i + len > data.len() {
            break;
        }
        let mut ok = true;
        for k in 1..len {
            let cb = data[i + k];
            if cb & 0xc0 != 0x80 {
                ok = false;
                break;
            }
            cp = (cp << 6) | (cb & 0x3f) as u32;
        }
        if !ok || cp > 0x10ffff || (0xd800..0xe000).contains(&cp) {
            break;
        }
        out.push(cp);
        i += len;
    }
    out
}

/// Emit `c` like `fputwc`: UTF-8 in UTF-8 locales, raw byte otherwise.
fn put_char(out: &mut Vec<u8>, c: u32, utf8: bool) {
    if utf8 {
        if let Some(ch) = char::from_u32(c) {
            let mut buf = [0u8; 4];
            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
        }
    } else if c <= 0xff {
        out.push(c as u8);
    }
}

/// Reverse every record in `data`. `sep` is `b'\n'` normally or `0` for
/// `-0`/`--zero` mode. The separator stays at the end of its record.
pub fn run(data: &[u8], sep: u32, utf8: bool) -> Vec<u8> {
    let chars = decode(data, utf8);
    let mut out = Vec::with_capacity(data.len());
    let mut start = 0usize;
    for (i, &c) in chars.iter().enumerate() {
        if c == sep {
            // record is chars[start..=i]; reverse everything before sep
            for &ch in chars[start..i].iter().rev() {
                put_char(&mut out, ch, utf8);
            }
            put_char(&mut out, sep, utf8);
            start = i + 1;
        }
    }
    // trailing partial record (no separator)
    for &ch in chars[start..].iter().rev() {
        put_char(&mut out, ch, utf8);
    }
    out
}
