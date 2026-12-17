//! Shared utility functions for the preprocessor module.
//!
//! Provides both char-oriented and byte-oriented helpers for scanning C source text.
//! The byte-oriented variants (`*_byte`, `*_bytes`) are preferred in hot paths since
//! they avoid the overhead of `Vec<char>` allocation. The char-oriented versions are
//! retained for code that still operates on `&[char]`.

/// Check if an ASCII byte can start a C identifier (letter, underscore, or dollar sign).
/// GCC extension: '$' is allowed in identifiers (-fdollars-in-identifiers, on by default).
///
/// Knows nothing of non-ASCII identifier characters: use `is_ident_start_at`
/// wherever the byte's position is at hand.
#[inline(always)]
pub fn is_ident_start_byte(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$'
}

/// Check if a lone byte may be part of a C identifier: ASCII alphanumeric,
/// underscore, dollar sign, or any byte of a non-ASCII UTF-8 character.
/// GCC extension: '$' is allowed in identifiers (-fdollars-in-identifiers, on by default).
///
/// For a non-ASCII byte this is a guess made without its neighbours (it also
/// says yes to the bytes of Unicode white space). It is only for deciding
/// whether two adjacent bytes need a separator between them; scanning uses
/// `is_ident_cont_at`.
#[inline(always)]
pub fn is_ident_cont_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80
}

/// Whether an identifier can start at `bytes[i]`: an ASCII letter, `_`, `$`,
/// or the first byte of a non-ASCII identifier character (`привет`, `café`).
#[inline(always)]
pub fn is_ident_start_at(bytes: &[u8], i: usize) -> bool {
    let b = bytes[i];
    if b < 0x80 {
        return is_ident_start_byte(b);
    }
    extended_ident_char_start(bytes, i) == Some(i)
}

/// Whether `bytes[i]` continues an identifier: an ASCII letter, digit, `_`,
/// `$`, or any byte of a non-ASCII identifier character. True for every byte
/// of such a character, so loops that step a byte at a time, forwards or
/// backwards, cross it whole and identifier slices stay valid UTF-8.
#[inline(always)]
pub fn is_ident_cont_at(bytes: &[u8], i: usize) -> bool {
    let b = bytes[i];
    if b < 0x80 {
        return b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    }
    extended_ident_char_start(bytes, i).is_some()
}

/// If the non-ASCII byte `bytes[i]` belongs to a UTF-8 character that may
/// appear in an identifier, the index of that character's first byte.
///
/// The same characters as the lexer accepts (Lexer::utf8_ident_char_len):
/// every well-formed multi-byte character except Unicode white space and the
/// byte order mark, which stay separators as before, and the PUA characters
/// U+E080..U+E0FF, which stand for the raw bytes of a non-UTF-8 source file.
fn extended_ident_char_start(bytes: &[u8], i: usize) -> Option<usize> {
    let mut s = i;
    while s > 0 && i - s < 3 && (bytes[s] & 0xC0) == 0x80 {
        s -= 1;
    }
    let len = match bytes[s] {
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return None,
    };
    if i - s >= len {
        return None;
    }
    let c = std::str::from_utf8(bytes.get(s..s + len)?).ok()?.chars().next()?;
    match c as u32 {
        0xE080..=0xE0FF => None,
        0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF => None,
        _ => Some(s),
    }
}

/// Extract a `&str` slice from `bytes[start..end]`.
///
/// Identifiers are ASCII letters, digits, underscores and dollar signs plus
/// whole non-ASCII UTF-8 characters, so an identifier's bytes are valid UTF-8.
#[inline(always)]
pub fn bytes_to_str(bytes: &[u8], start: usize, end: usize) -> &str {
    std::str::from_utf8(&bytes[start..end]).expect("bytes_to_str: input is not valid UTF-8")
}

/// Skip past a string or character literal in a byte slice, starting at position `i`.
/// Returns the position after the closing quote. Handles backslash escapes.
/// Byte-oriented version for code that processes `&[u8]` directly.
pub fn skip_literal_bytes(bytes: &[u8], start: usize, quote: u8) -> usize {
    let len = bytes.len();
    let mut i = start + 1; // skip opening quote
    while i < len {
        if bytes[i] == b'\\' && i + 1 < len {
            i += 2;
        } else if bytes[i] == quote {
            return i + 1;
        } else {
            i += 1;
        }
    }
    i
}

/// Copy a string or character literal from a byte slice into a byte buffer result.
/// Returns the position after the closing quote. Handles backslash escapes.
/// Copies raw bytes without any char conversion to preserve UTF-8 sequences.
pub fn copy_literal_bytes_raw(bytes: &[u8], start: usize, quote: u8, result: &mut Vec<u8>) -> usize {
    let len = bytes.len();
    result.push(bytes[start]); // opening quote
    let mut i = start + 1;
    while i < len {
        if bytes[i] == b'\\' && i + 1 < len {
            result.push(bytes[i]);
            result.push(bytes[i + 1]);
            i += 2;
        } else if bytes[i] == quote {
            result.push(bytes[i]);
            return i + 1;
        } else {
            result.push(bytes[i]);
            i += 1;
        }
    }
    i
}

/// Copy a string or character literal from a byte slice into a String result.
/// Returns the position after the closing quote. Handles backslash escapes.
/// Copies the entire literal as a single `&str` slice for efficiency, rather than
/// pushing individual bytes.
pub fn copy_literal_bytes_to_string(bytes: &[u8], start: usize, quote: u8, result: &mut String) -> usize {
    let len = bytes.len();
    // Find the end of the literal first, then copy as a single &str slice
    // (the common case), avoiding per-byte push.
    let mut i = start + 1; // skip opening quote
    while i < len {
        if bytes[i] == b'\\' && i + 1 < len {
            i += 2; // skip escape sequence
        } else if bytes[i] == quote {
            i += 1; // include closing quote
            // Source text is valid UTF-8 and we copy a contiguous substring.
            let slice = std::str::from_utf8(&bytes[start..i])
                .expect("literal copy produced non-UTF8");
            result.push_str(slice);
            return i;
        } else {
            i += 1;
        }
    }
    // Unterminated literal - copy what we have
    let slice = std::str::from_utf8(&bytes[start..i])
        .expect("literal copy produced non-UTF8");
    result.push_str(slice);
    i
}
