//! What somebody said.

use mineworld_contracts::SimDuration;
use serde::{Deserialize, Serialize};

use crate::error::ConversationError;

/// The most a single utterance may carry, in bytes.
///
/// A conversational turn, not a document: 480 bytes is several sentences of any language this
/// project's worlds are written in. The number is this pack's own policy and becomes a configuration
/// field when World Packs gain a configuration schema (S7); what must not happen in the meantime is
/// for the bound to be *absent*, because the value reaches the event log.
pub const UTTERANCE_MAX_BYTES: usize = 480;

/// What one person said to another, as far as the world records it.
///
/// A newtype rather than a `String`, so that an utterance cannot be confused with a name, a tag or an
/// identifier, and so that the bound is checked once — where the value is built — rather than at
/// every place that stores one. Deserialization goes through the same check, which is what keeps a
/// hand-written client frame and a persisted record on the same terms as Rust code.
///
/// It carries no language, no speaker and no time. The speaker and the time are the fact's, recorded
/// on the [`Spoke`](crate::Spoke) event and the [`Heard`](crate::Heard) entry; a language tag is
/// presentation, and a contract that carried one would pull localization into the simulation
/// (`DD-13`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Utterance(String);

impl Utterance {
    /// Records what was said, refusing an empty or over-long utterance.
    pub fn new(said: impl Into<String>) -> Result<Self, ConversationError> {
        let said = said.into();
        if said.is_empty() {
            return Err(ConversationError::EmptyUtterance);
        }
        if said.len() > UTTERANCE_MAX_BYTES {
            return Err(ConversationError::UtteranceTooLong {
                length: said.len(),
                max: UTTERANCE_MAX_BYTES,
            });
        }
        Ok(Self(said))
    }

    /// What was said.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Utterance {
    type Error = ConversationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<Utterance> for String {
    fn from(value: Utterance) -> Self {
        value.0
    }
}

impl core::fmt::Display for Utterance {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// What a line is made of, for the time it takes to say it (`ARC-393`, `pr-cc-d-speaking-time.md`
/// §4.1.1): words, Han characters, kana morae, and grapheme clusters of the scripts written without
/// spaces (Thai, Lao, Khmer, Myanmar).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Units {
    /// Words of every script written with spaces, Hangul eojeol and runs of digits included.
    pub words: u32,
    /// Han characters, one per ideograph (Japanese kanji included: the Script property cannot tell
    /// them from hanzi).
    pub han: u32,
    /// Kana morae: small kana that combine with the one before are not counted; っ/ッ, ー and the
    /// iteration marks are.
    pub morae: u32,
    /// Grapheme clusters, holding a letter, of Thai, Lao, Khmer and Myanmar.
    pub sa: u32,
}

/// How fast people speak in a world: the section's `words_per_minute`, `han_per_minute` and
/// `morae_per_minute` (§4.1.2). Conversational, elapsed-time rates, so a line's extent includes its
/// pauses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpeakingRates {
    /// Words a minute: 193, Yuan, Liberman & Cieri (2006), Table 2, English Fisher.
    pub words_per_minute: u16,
    /// Han characters a minute: 228, the same paper and table, Chinese Fisher (HKUST).
    pub han_per_minute: u16,
    /// Kana morae a minute: 345, *derived* — 228 × 7.84 ÷ 5.18, the Japanese-to-Mandarin syllable
    /// rate ratio of Pellegrino, Coupé & Marsico (2011), Table 1.
    pub morae_per_minute: u16,
}

impl Default for SpeakingRates {
    fn default() -> Self {
        Self::of(&crate::interactions::ConversationParameters::default())
    }
}

impl SpeakingRates {
    /// The rates a world's section gives. World-level only: a line's length is not a social rule.
    pub const fn of(parameters: &crate::interactions::ConversationParameters) -> Self {
        Self {
            words_per_minute: parameters.words_per_minute,
            han_per_minute: parameters.han_per_minute,
            morae_per_minute: parameters.morae_per_minute,
        }
    }

    /// How long `units` take to say: each class's microseconds rounded up, then whole seconds rounded
    /// up, and at least one second.
    pub fn duration_of(&self, units: Units) -> SimDuration {
        const MINUTE_US: u64 = 60_000_000;
        let term = |count: u32, per_minute: u16| {
            (u64::from(count) * MINUTE_US).div_ceil(u64::from(per_minute.max(1)))
        };
        let micros = term(units.words, self.words_per_minute)
            + term(units.han, self.han_per_minute)
            + term(units.morae, self.morae_per_minute)
            + term(units.sa, self.han_per_minute);
        let seconds = micros.div_ceil(1_000_000).max(1);
        SimDuration::from_seconds(i64::try_from(seconds).expect("a line lasts minutes, not aeons"))
    }

    /// How long saying `utterance` takes: [`units`], then [`Self::duration_of`].
    pub fn duration(&self, utterance: &Utterance) -> SimDuration {
        self.duration_of(units(utterance.as_str()))
    }

    /// The longest any utterance can take at these rates: what a host's reply-consult resume window
    /// reads, never a constant (§4.1.3, §4.4).
    ///
    /// The bound is taken over the three shapes that can be longest within [`UTTERANCE_MAX_BYTES`]:
    /// one-letter words with one-byte separators (`"a a …"`, 240 words), three-byte units alone (160
    /// Han characters, morae or SA clusters, whichever class is slowest), and one-letter words
    /// alternating with three-byte units (`"a中a中…"`, 120 of each), where no separator
    /// is needed because the two break apart under UAX #29. Every other line has fewer units of each
    /// kind per byte. At the defaults it is the first, 75 s; within the bounds at most 240 s.
    pub fn max_line_duration(&self) -> SimDuration {
        let slowest = |count: u32| {
            [
                Units {
                    han: count,
                    ..Units::default()
                },
                Units {
                    morae: count,
                    ..Units::default()
                },
                Units {
                    sa: count,
                    ..Units::default()
                },
            ]
        };
        let bytes = u32::try_from(UTTERANCE_MAX_BYTES).expect("480 bytes");
        let words = bytes.div_ceil(2);
        let alternating = bytes / 4;
        let mut shapes = vec![Units {
            words,
            ..Units::default()
        }];
        shapes.extend(slowest(bytes / 3));
        shapes.extend(slowest(alternating).map(|units| Units {
            words: alternating,
            ..units
        }));
        shapes
            .into_iter()
            .map(|units| self.duration_of(units))
            .max()
            .unwrap_or(SimDuration::ZERO)
    }
}

/// Counts what `said` is made of (§4.1.1): UAX #29 word segments, each classified by the
/// `Script_Extensions` of its first letter or digit. The one place this pack reads the Unicode crates.
///
/// ```text
/// scx ∋ Hiragana or Katakana   morae += the segment's kana, less the small kana that combine
/// scx ∋ Han                    han   += the segment's letters
/// Thai | Lao | Khmer | Myanmar sa    += the segment's grapheme clusters that hold a letter
/// otherwise                    words += 1   (Latin, Cyrillic, Greek, Hangul, digits …)
/// no letter or digit           nothing      (spaces, punctuation, emoji)
/// ```
///
/// A character of the Common or Inherited script (a digit, say) carries every script in the
/// crate's representation, so it is classified as a word, never as kana or Han.
pub fn units(said: &str) -> Units {
    use unicode_script::{Script, UnicodeScript};
    use unicode_segmentation::UnicodeSegmentation;

    let mut units = Units::default();
    for segment in said.split_word_bounds() {
        let Some(first) = segment.chars().find(|c| c.is_alphanumeric()) else {
            continue;
        };
        let scripts = first.script_extension();
        let specific = !scripts.is_common() && !scripts.is_inherited();
        let kana = |c: char| {
            let scripts = c.script_extension();
            !scripts.is_common()
                && !scripts.is_inherited()
                && (scripts.contains_script(Script::Hiragana)
                    || scripts.contains_script(Script::Katakana))
        };
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        if specific && kana(first) {
            let morae = segment
                .chars()
                .filter(|c| c.is_alphanumeric() && kana(*c) && !combines(*c))
                .count();
            units.morae = units.morae.saturating_add(count(morae));
        } else if specific && scripts.contains_script(Script::Han) {
            let han = segment.chars().filter(|c| c.is_alphanumeric()).count();
            units.han = units.han.saturating_add(count(han));
        } else if specific
            && [Script::Thai, Script::Lao, Script::Khmer, Script::Myanmar]
                .into_iter()
                .any(|script| scripts.contains_script(script))
        {
            let clusters = segment
                .graphemes(true)
                .filter(|cluster| cluster.chars().any(char::is_alphanumeric))
                .count();
            units.sa = units.sa.saturating_add(count(clusters));
        } else {
            units.words = units.words.saturating_add(1);
        }
    }
    units
}

/// The small kana that combine with the kana before them into one mora (§4.1.1).
const fn combines(c: char) -> bool {
    matches!(
        c,
        'ぁ' | 'ぃ'
            | 'ぅ'
            | 'ぇ'
            | 'ぉ'
            | 'ゃ'
            | 'ゅ'
            | 'ょ'
            | 'ゎ'
            | 'ァ'
            | 'ィ'
            | 'ゥ'
            | 'ェ'
            | 'ォ'
            | 'ャ'
            | 'ュ'
            | 'ョ'
            | 'ヮ'
            | '\u{31F0}'..='\u{31FF}'
    )
}
