//! Reads the user's settings files as text, whatever Windows saved them as.

use std::path::Path;

/// The text of the file at `path`: UTF-16 by its byte order mark (either
/// byte order, what some editors call "Unicode"), else UTF-8 with any byte
/// that is not (a code page's accented letter in a comment) replaced. Keys
/// and values are ASCII, so nothing the layer reads is lost.
pub(crate) fn read(path: &Path) -> std::io::Result<String> {
    std::fs::read(path).map(|bytes| decode(&bytes))
}

fn decode(bytes: &[u8]) -> String {
    let utf16 = |rest: &[u8], word: fn([u8; 2]) -> u16| {
        let words = rest.chunks_exact(2).map(|c| word([c[0], c[1]]));
        char::decode_utf16(words).map(|c| c.unwrap_or('\u{FFFD}')).collect()
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => utf16(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => utf16(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_encoding_notepad_saves_reads_the_same() {
        let text = "MoveUp = W\r\n# caf\u{e9}\r\n";
        let wide = |order: fn(u16) -> [u8; 2], mark: [u8; 2]| {
            mark.into_iter().chain(text.encode_utf16().flat_map(order)).collect::<Vec<u8>>()
        };
        assert_eq!(decode(text.as_bytes()), text);
        assert_eq!(decode(&[b"\xEF\xBB\xBF", text.as_bytes()].concat()), text);
        assert_eq!(decode(&wide(u16::to_le_bytes, [0xFF, 0xFE])), text);
        assert_eq!(decode(&wide(u16::to_be_bytes, [0xFE, 0xFF])), text);
    }

    #[test]
    fn a_stray_byte_in_a_comment_loses_no_binding() {
        assert!(decode(b"# caf\xE9\nMoveUp = W\n").contains("MoveUp = W"));
    }
}
