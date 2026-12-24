//! What a letter carries in r1: text, NFC-normalized (`pr-messages-pack.md` §3; `DEP-167`). No
//! enclosures: an item sent by post is `item-transfer`'s and a later amendment.

use mineworld_contracts::{Rejection, RejectionCode};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

/// A letter's body: `{ "text": "…" }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LetterBody {
    text: String,
}

impl LetterBody {
    /// A body of `text`, unchecked: [`judge_body`] is the check, and the form it returns is the one
    /// stored.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    /// The text.
    pub fn text(&self) -> &str {
        &self.text
    }
}

fn code(code: &'static str, detail: Option<String>) -> Rejection {
    Rejection::System {
        code: RejectionCode::from_static(code),
        detail,
    }
}

/// The body as it is stored: NFC-normalized; then at most `max_bytes` bytes, else `body-too-large`;
/// then not blank and with no control character other than a line break or a tab, else
/// `body-invalid` (a letter has lines, a notice does not).
///
/// # Errors
///
/// The first rule the normalized body breaks.
pub fn judge_body(body: &LetterBody, max_bytes: u32) -> Result<LetterBody, Rejection> {
    let text: String = body.text.nfc().collect();
    if text.len() > usize::try_from(max_bytes).unwrap_or(usize::MAX) {
        return Err(code("body-too-large", None));
    }
    if text.trim().is_empty() {
        return Err(code("body-invalid", Some("the letter is blank".to_owned())));
    }
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(code(
            "body-invalid",
            Some("the text holds a control character other than a line break or a tab".to_owned()),
        ));
    }
    Ok(LetterBody { text })
}

#[cfg(test)]
mod tests {
    use super::{LetterBody, judge_body};

    /// "é" written as e + U+0301 is stored as the one code point U+00E9 (UAX #15).
    #[test]
    fn a_decomposed_accent_is_stored_composed() {
        let judged = judge_body(&LetterBody::new("Caf\u{0065}\u{0301}"), 4_000).expect("admitted");
        assert_eq!(judged.text(), "Caf\u{00E9}");
    }

    /// The bound applies to the stored form: six bytes decomposed, five composed.
    #[test]
    fn the_size_bound_counts_the_normalized_bytes() {
        assert!(judge_body(&LetterBody::new("Cafe\u{0301}"), 5).is_ok());
        assert!(judge_body(&LetterBody::new("Cafe\u{0301}x"), 5).is_err());
    }
}
