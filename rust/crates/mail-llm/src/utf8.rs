//! A token may end in the middle of a letter: "ż" can arrive in two pieces.

use encoding_rs::{Decoder, UTF_8};

/// Turns pieces of UTF-8 into text and keeps an incomplete letter for the next
/// piece. A letter that is never completed is left out.
pub struct Utf8Joiner {
    decoder: Decoder,
}

impl Utf8Joiner {
    pub fn new() -> Utf8Joiner {
        Utf8Joiner {
            decoder: UTF_8.new_decoder_without_bom_handling(),
        }
    }

    pub fn push(&mut self, piece: &[u8]) -> String {
        let room = self
            .decoder
            .max_utf8_buffer_length(piece.len())
            .expect("a token is short");
        let mut text = String::with_capacity(room);
        let _ = self.decoder.decode_to_string(piece, &mut text, false);
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn join(pieces: &[&[u8]]) -> Vec<String> {
        let mut joiner = Utf8Joiner::new();
        pieces.iter().map(|piece| joiner.push(piece)).collect()
    }

    #[test]
    fn a_letter_split_over_pieces_arrives_whole() {
        let bytes = "zażółć 📸".as_bytes();
        let one_by_one: Vec<&[u8]> = bytes.chunks(1).collect();
        assert_eq!(join(&one_by_one).concat(), "zażółć 📸");
        assert_eq!(join(&[b"a\xC5", b"\xBCb"]), ["a", "żb"]);
    }

    #[test]
    fn a_letter_that_never_ends_is_left_out() {
        assert_eq!(
            join(&["kwota 5".as_bytes(), b"\xE2\x82"]).concat(),
            "kwota 5"
        );
    }

    #[test]
    fn bytes_that_are_no_text_do_not_swallow_what_follows() {
        assert_eq!(join(&[b"a\xFF", b"b"]).concat(), "a\u{FFFD}b");
    }
}
