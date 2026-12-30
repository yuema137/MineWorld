//! What a resident without a language model says, as data (`docs/DECISIONS.md` `ARC-423`;
//! `pr-740-own-words.md`): the greetings, and what they tell of their own day, one thing for each line they
//! are told.
//!
//! ```text
//! count    the lines I remember from this speaker that began at or after my agenda's `since`
//!          (no agenda: every line I remember from them)
//! answer   the count-th tell that can be filled; past the last one, a greeting for a line that opens a new talk
//!          (they had said nothing to me for `greets_again_after_s`), else nothing
//! ```
//!
//! Every sentence is a setting of the decision list. The names a sentence may hold in braces are the parts of a
//! disclosed agenda; no word that was heard enters an answer, so an answer cannot quote. Shared by `rule` and
//! `motivated`. No draw is taken for a tell and nothing is kept between consults (`ARC-27`).

use std::borrow::Cow;

use mineworld_contracts::{EntityId, Observation, WorldTime};
use mineworld_conversation::{
    CONVERSATION_GAP, ConversationHistory, UTTERANCE_MAX_BYTES, Utterance,
};
use mineworld_decision::Draw;
use mineworld_schedule::{DisclosedAgenda, LABEL_MAX_BYTES, TimeOfDay};
use schemars::JsonSchema;
use serde::de::Error as DeError;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::commute::disclosed_agenda;

/// The most greetings a block may list.
const GREETINGS_AT_MOST: usize = 32;

/// The most tells a block may list.
const TELLS_AT_MOST: usize = 8;

/// The default greetings: what `rule` and `motivated` said before the block existed.
const DEFAULT_GREETINGS: [&str; 6] = [
    "Good morning.",
    "Lovely day, isn't it?",
    "Have you been here long?",
    "Hello again.",
    "Busy in here today.",
    "Nice to see you.",
];

/// The default tells: what my day says now, what comes next, and that there is no more.
const DEFAULT_TELLS: [&str; 3] = [
    "My day says {label}, until {until}.",
    "After that: {next_label}, from {next_from}.",
    "That is all I have to tell at the moment.",
];

/// The bounds of [`Conversation::greets_again_after_s`], in world seconds: those of conversation's own `gap`.
const GREETS_AGAIN_AFTER_S: std::ops::RangeInclusive<u32> = 1..=86_400;

/// The default of [`RuleConversation::answers_percent`]: below 100, so that an exchange can end and people get
/// on with their day. *Reactive*: a chance per line, never converted (`ARC-392`).
const DEFAULT_ANSWERS_PERCENT: u8 = 75;

/// What a sentence may name in braces: a part of my own disclosed agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    /// What the part of my day in force is for.
    Label,
    /// When it ends.
    Until,
    /// What the part after it is for.
    NextLabel,
    /// When that begins.
    NextFrom,
}

impl Field {
    const ALL: [(&'static str, Self); 4] = [
        ("label", Self::Label),
        ("until", Self::Until),
        ("next_label", Self::NextLabel),
        ("next_from", Self::NextFrom),
    ];

    /// The most bytes this field can put into a sentence.
    const fn longest(self) -> usize {
        match self {
            Self::Label | Self::NextLabel => LABEL_MAX_BYTES,
            Self::Until | Self::NextFrom => "HH:MM".len(),
        }
    }

    /// This field of `agenda`, or none when it does not say.
    fn of(self, agenda: Option<&DisclosedAgenda>) -> Option<String> {
        let disclosed = agenda?;
        let next = disclosed.next.as_ref();
        match self {
            Self::Label => Some(disclosed.agenda.label().as_str().to_owned()),
            Self::Until => clock(disclosed.agenda.until()),
            Self::NextLabel => Some(next?.label.as_str().to_owned()),
            Self::NextFrom => clock(next?.from),
        }
    }
}

/// `at` as the world's clock shows it, `HH:MM`.
fn clock(at: WorldTime) -> Option<String> {
    let seconds = TimeOfDay::of(at);
    let time = TimeOfDay::new(seconds / 3_600, seconds % 3_600 / 60).ok()?;
    Some(time.to_string())
}

/// One piece of a sentence: words as written, or a field.
enum Piece<'a> {
    Words(&'a str),
    Field(Field),
}

/// The pieces of `text`, or why it cannot be read.
fn pieces(text: &str) -> Result<Vec<Piece<'_>>, String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(['{', '}']) {
        let (words, tail) = rest.split_at(at);
        found.push(Piece::Words(words));
        let (name, after) = tail
            .strip_prefix('{')
            .and_then(|tail| tail.split_once('}'))
            .ok_or_else(|| format!("'{text}' has a brace without its partner"))?;
        let (_, field) = Field::ALL
            .into_iter()
            .find(|(known, _)| *known == name)
            .ok_or_else(|| {
                let known: Vec<&str> = Field::ALL.iter().map(|(known, _)| *known).collect();
                format!(
                    "'{text}' names '{{{name}}}'; a sentence may name {}",
                    known.join(", ")
                )
            })?;
        found.push(Piece::Field(field));
        rest = after;
    }
    found.push(Piece::Words(rest));
    Ok(found)
}

/// One sentence of the block, checked when it is read: not empty, only known names in braces, and short enough
/// for an [`Utterance`] whatever fills them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct Sentence(String);

impl From<Sentence> for String {
    fn from(sentence: Sentence) -> Self {
        sentence.0
    }
}

impl TryFrom<String> for Sentence {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        if text.trim().is_empty() {
            return Err("a sentence is empty".to_owned());
        }
        let longest: usize = pieces(&text)?
            .iter()
            .map(|piece| match piece {
                Piece::Words(words) => words.len(),
                Piece::Field(field) => field.longest(),
            })
            .sum();
        if longest > UTTERANCE_MAX_BYTES {
            return Err(format!(
                "'{text}' can reach {longest} bytes; a line holds at most {UTTERANCE_MAX_BYTES}"
            ));
        }
        Ok(Self(text))
    }
}

impl Sentence {
    fn shipped(text: &str) -> Self {
        Self::try_from(text.to_owned()).expect("a shipped sentence is valid")
    }

    /// The sentence with its fields filled from `agenda`; none when one of them has nothing to say.
    fn filled(&self, agenda: Option<&DisclosedAgenda>) -> Option<Utterance> {
        let said = pieces(&self.0)
            .ok()?
            .into_iter()
            .map(|piece| match piece {
                Piece::Words(words) => Some(Cow::Borrowed(words)),
                Piece::Field(field) => field.of(agenda).map(Cow::Owned),
            })
            .collect::<Option<String>>()?;
        Utterance::new(said).ok()
    }

    fn names_a_field(&self) -> bool {
        self.0.contains('{')
    }
}

/// The sentences of a seat: the `conversation` block of `motivated`, and the part `rule` shares with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct Conversation {
    /// What I say when I speak first, one chosen by a draw: 1 … 32 sentences, without names in braces.
    #[schemars(length(min = 1, max = 32))]
    greetings: Vec<Sentence>,
    /// What I tell somebody who speaks to me, one for each line they say to me within one part of my day, in this
    /// order; after the last one I say nothing until a new part begins. 0 … 8 sentences; with none I never answer.
    /// A sentence may name `{label}`, `{until}`, `{next_label}` and `{next_from}`: my own agenda.
    #[schemars(length(max = 8))]
    tells: Vec<Sentence>,
    /// When I have told them everything: a line of theirs after at least this many world seconds in which they said
    /// nothing to me opens a new talk, and I greet them back. 1 … 86 400; by default the silence that ends a
    /// conversation, 300.
    #[schemars(range(min = 1, max = 86_400))]
    greets_again_after_s: u32,
}

impl Default for Conversation {
    fn default() -> Self {
        Self {
            greetings: DEFAULT_GREETINGS.map(Sentence::shipped).to_vec(),
            tells: DEFAULT_TELLS.map(Sentence::shipped).to_vec(),
            greets_again_after_s: u32::try_from(CONVERSATION_GAP.seconds())
                .expect("a gap within a day"),
        }
    }
}

impl Conversation {
    /// Whether this is the default block, which the canonical encoding leaves out.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// How many remembered lines of one speaker decide what I answer. A person who remembers no more lines than
    /// this would never pass the last tell, so a host refuses such a world.
    pub fn lines_counted(&self) -> usize {
        self.tells.len()
    }

    /// The greeting `draw` chooses at index `n`.
    pub fn greeting(&self, draw: &Draw, n: u64) -> Option<Utterance> {
        let index = usize::try_from(draw.below(self.greetings.len() as u64, n)).ok()?;
        self.greetings.get(index)?.filled(None)
    }

    /// What I answer the newest line of `speaker` in `history`. When I have told them everything: a greeting, chosen by
    /// `draw` at index `n`, if their line opens a new talk, else nothing.
    pub fn answer(
        &self,
        observation: &Observation<Value>,
        history: &ConversationHistory,
        speaker: EntityId,
        (draw, n): (&Draw, u64),
    ) -> Option<Utterance> {
        if self.tells.is_empty() {
            return None;
        }
        let agenda = disclosed_agenda(observation);
        let since = agenda.as_ref().map(|disclosed| disclosed.agenda.since());
        let told = history
            .heard()
            .iter()
            .filter(|heard| heard.speaker().entity_id() == speaker)
            .filter(|heard| since.is_none_or(|since| heard.at() >= since))
            .count();
        // A line begun just before a new part of my day is answered in the new one, as its first.
        let nth = told.saturating_sub(1);
        self.tells
            .iter()
            .filter_map(|tell| tell.filled(agenda.as_ref()))
            .nth(nth)
            .or_else(|| {
                self.opens_a_talk(history, speaker)
                    .then(|| self.greeting(draw, n))?
            })
            .or_else(|| {
                eprintln!("SILENT {} {speaker} {}", observation.observer(), observation.at().seconds());
                None
            })
    }

    /// Whether the newest line of `speaker` comes after a silence of theirs, or is the first I remember.
    fn opens_a_talk(&self, history: &ConversationHistory, speaker: EntityId) -> bool {
        let mut theirs = history
            .heard()
            .iter()
            .rev()
            .filter(|heard| heard.speaker().entity_id() == speaker);
        match (theirs.next(), theirs.next()) {
            (Some(newest), Some(before)) => {
                newest.at().seconds() - before.until().seconds()
                    >= i64::from(self.greets_again_after_s)
            }
            (newest, _) => newest.is_some(),
        }
    }
}

/// `rule`'s `conversation` block: the sentences, and how often a line is answered at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(extend("required" = Vec::<&str>::new()))]
pub struct RuleConversation {
    /// Out of 100, 0 … 100: how often a line said to me is answered at all.
    #[schemars(range(min = 0, max = 100))]
    answers_percent: u8,
    /// The sentences.
    #[serde(flatten)]
    words: Conversation,
}

impl Default for RuleConversation {
    fn default() -> Self {
        Self {
            answers_percent: DEFAULT_ANSWERS_PERCENT,
            words: Conversation::default(),
        }
    }
}

impl RuleConversation {
    /// Whether this is the default block, which the canonical encoding leaves out.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Out of 100: how often a line is answered.
    pub fn answers_percent(&self) -> u64 {
        u64::from(self.answers_percent)
    }

    /// The sentences.
    pub const fn words(&self) -> &Conversation {
        &self.words
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWords {
    #[serde(default)]
    greetings: Option<Vec<Sentence>>,
    #[serde(default)]
    tells: Option<Vec<Sentence>>,
    #[serde(default)]
    greets_again_after_s: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRule {
    #[serde(default)]
    answers_percent: Option<u8>,
    #[serde(default)]
    greetings: Option<Vec<Sentence>>,
    #[serde(default)]
    tells: Option<Vec<Sentence>>,
    #[serde(default)]
    greets_again_after_s: Option<u32>,
}

/// The block `greetings` and `tells` make, a list that was not written keeping its default.
fn words(
    greetings: Option<Vec<Sentence>>,
    tells: Option<Vec<Sentence>>,
    greets_again_after_s: Option<u32>,
) -> Result<Conversation, String> {
    let default = Conversation::default();
    let read = Conversation {
        greetings: greetings.unwrap_or(default.greetings),
        tells: tells.unwrap_or(default.tells),
        greets_again_after_s: greets_again_after_s.unwrap_or(default.greets_again_after_s),
    };
    if !(1..=GREETINGS_AT_MOST).contains(&read.greetings.len()) {
        return Err(format!(
            "'greetings' lists 1 … {GREETINGS_AT_MOST} sentences, not {}",
            read.greetings.len()
        ));
    }
    if let Some(named) = read.greetings.iter().find(|said| said.names_a_field()) {
        return Err(format!(
            "the greeting '{}' names a part of the day; only a tell may",
            named.0
        ));
    }
    if read.tells.len() > TELLS_AT_MOST {
        return Err(format!(
            "'tells' lists 0 … {TELLS_AT_MOST} sentences, not {}",
            read.tells.len()
        ));
    }
    if !GREETS_AGAIN_AFTER_S.contains(&read.greets_again_after_s) {
        return Err(format!(
            "'greets_again_after_s' is {} … {} world seconds, not {}",
            GREETS_AGAIN_AFTER_S.start(),
            GREETS_AGAIN_AFTER_S.end(),
            read.greets_again_after_s
        ));
    }
    Ok(read)
}

impl<'de> Deserialize<'de> for Conversation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawWords::deserialize(deserializer)?;
        words(raw.greetings, raw.tells, raw.greets_again_after_s).map_err(D::Error::custom)
    }
}

impl<'de> Deserialize<'de> for RuleConversation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawRule::deserialize(deserializer)?;
        let answers_percent = raw.answers_percent.unwrap_or(DEFAULT_ANSWERS_PERCENT);
        if answers_percent > 100 {
            return Err(D::Error::custom(format!(
                "'answers_percent' is 0 … 100, not {answers_percent}"
            )));
        }
        Ok(Self {
            answers_percent,
            words: words(raw.greetings, raw.tells, raw.greets_again_after_s)
                .map_err(D::Error::custom)?,
        })
    }
}
