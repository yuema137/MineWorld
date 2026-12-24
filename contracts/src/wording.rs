//! A **Wording**: the owning System Pack's plain sentence about one fact, one offer or one refusal, as one
//! observer perceives it (`docs/CORE_CONCEPTS.md` §15.1, `docs/decisions/ARC-396.md`).
//!
//! The entities and quantities a sentence mentions are kept as typed references rather than spelled into the
//! text, written `{0}`, `{1}`, … in `text`. The owner knows what the fact means and who the observer is, so it
//! writes the perspective ("I was {0} late for my shift" for the late person, "{1} was {0} late" for a
//! manager); it does not know which names this observer has learned, so a reader substitutes the references —
//! a name the observer knows, or "someone" / "somewhere" / "an item".
//!
//! # Presentation only
//!
//! A wording is presentation data under `ARC-129`'s rules: it is never stated as a fact, never part of a payload,
//! a digest, a save or a resume comparison. Changing a sentence changes no fact and no replay. It is still part of
//! a language-model seat's **input**, so a wording edit is a prompt change (the PR design's I-FR-2, N1).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::ContractError;
use crate::ids::EntityId;
use crate::time::WorldTime;

/// The most bytes a wording's text may have (`ARC-396`): one line of a prompt or an event log.
pub const MAX_WORDING_BYTES: usize = 280;

/// The ellipsis a too-long text ends in after [`Wording::fit`] shortened it.
const ELLIPSIS: char = '…';

/// How a reader should speak of a referenced entity when it knows no name for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityRole {
    /// A person: "someone" when unnamed.
    Person,
    /// A place: "somewhere" when unnamed.
    Place,
    /// An organization: "someone" when unnamed.
    Organization,
    /// An item: "an item" when unnamed.
    Item,
}

/// One value a wording's text refers to as `{n}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordingRef {
    /// An entity, named by the reader from what its observer has perceived.
    Entity {
        /// The entity.
        id: EntityId,
        /// How to speak of it when no name is known.
        #[serde(rename = "as")]
        role: EntityRole,
    },
    /// An item kind, by its id, named from the observation's item catalogue.
    Kind(String),
    /// A quantity in a unit whose format a pack discloses (a `units` record).
    Amount {
        /// The quantity in the unit's minor units.
        value: i64,
        /// The unit's id.
        unit: String,
    },
    /// A world instant, read as "Day n HH:MM".
    Instant(WorldTime),
    /// A length of world time, in seconds, read as "33 minutes".
    Duration(u64),
}

/// The rule that produced a fact or a refusal (principle 2 of the PR design): its id and its title.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WordingRule {
    /// The rule's id, as its owner names it (a provision's slug).
    pub provision: String,
    /// Its title, as its owner states it.
    pub title: String,
}

/// One owner-written sentence about one fact, offer or refusal, for one observer.
///
/// Built by [`Wording::new`], which refuses a text that is empty, longer than [`MAX_WORDING_BYTES`], more than
/// one line, or whose `{n}` references do not match `refs`. Deserialization applies the same check.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "WordingFields")]
pub struct Wording {
    text: String,
    refs: Vec<WordingRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    rule: Option<WordingRule>,
}

#[derive(Deserialize)]
struct WordingFields {
    text: String,
    refs: Vec<WordingRef>,
    #[serde(default)]
    rule: Option<WordingRule>,
}

impl TryFrom<WordingFields> for Wording {
    type Error = ContractError;

    fn try_from(value: WordingFields) -> Result<Self, Self::Error> {
        let wording = Self::new(value.text, value.refs)?;
        Ok(match value.rule {
            Some(rule) => wording.with_rule(rule)?,
            None => wording,
        })
    }
}

impl Wording {
    /// A sentence whose `{n}` placeholders refer to `refs`.
    ///
    /// # Errors
    ///
    /// [`ContractError::WordingTooLong`] past [`MAX_WORDING_BYTES`]; [`ContractError::WordingMalformed`] for an
    /// empty or multi-line text, a brace that is not a placeholder, or a placeholder with no reference.
    pub fn new(text: impl Into<String>, refs: Vec<WordingRef>) -> Result<Self, ContractError> {
        let text = text.into();
        if text.len() > MAX_WORDING_BYTES {
            return Err(ContractError::WordingTooLong {
                length: text.len(),
                max: MAX_WORDING_BYTES,
            });
        }
        check_text(&text, refs.len())?;
        for reference in &refs {
            check_ref(reference)?;
        }
        Ok(Self {
            text,
            refs,
            rule: None,
        })
    }

    /// As [`Wording::new`], but a text past [`MAX_WORDING_BYTES`] is shortened to fit and ends in `…`, and the
    /// second value says so. The run-time path (the PR design's C1 failure cases): a too-long sentence is
    /// truncated and counted, never dropped.
    ///
    /// # Errors
    ///
    /// As [`Wording::new`] for anything but the length.
    pub fn fit(
        text: impl Into<String>,
        refs: Vec<WordingRef>,
    ) -> Result<(Self, bool), ContractError> {
        let text = text.into();
        if text.len() <= MAX_WORDING_BYTES {
            return Self::new(text, refs).map(|wording| (wording, false));
        }
        let room = MAX_WORDING_BYTES - ELLIPSIS.len_utf8();
        let mut cut = room;
        while !text.is_char_boundary(cut) {
            cut -= 1;
        }
        let mut kept = &text[..cut];
        // Never leave half a placeholder: cut before an unclosed `{`.
        if let Some(open) = kept.rfind('{')
            && !kept[open..].contains('}')
        {
            kept = &kept[..open];
        }
        let mut shortened = kept.trim_end().to_owned();
        shortened.push(ELLIPSIS);
        Self::new(shortened, refs).map(|wording| (wording, true))
    }

    /// Names the rule that produced this fact or refusal.
    ///
    /// # Errors
    ///
    /// [`ContractError::WordingMalformed`] when the rule's id or title is empty or its title is not one line.
    pub fn with_rule(mut self, rule: WordingRule) -> Result<Self, ContractError> {
        if rule.provision.is_empty() || rule.title.is_empty() {
            return Err(malformed("a wording's rule needs an id and a title"));
        }
        if rule.title.contains('\n') || rule.title.len() > MAX_WORDING_BYTES {
            return Err(malformed("a wording's rule title must be one short line"));
        }
        self.rule = Some(rule);
        Ok(self)
    }

    /// The sentence, with `{n}` where reference `n` goes.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The referenced values, in placeholder order.
    pub fn refs(&self) -> &[WordingRef] {
        &self.refs
    }

    /// The rule that produced the fact or refusal, when one did.
    pub const fn rule(&self) -> Option<&WordingRule> {
        self.rule.as_ref()
    }
}

impl fmt::Display for Wording {
    /// The text as written, placeholders included: a log line, not a reader's rendering.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

fn malformed(reason: &str) -> ContractError {
    ContractError::WordingMalformed {
        reason: reason.to_owned(),
    }
}

/// One line, not empty, and every brace part of a `{n}` whose `n` has a reference.
fn check_text(text: &str, refs: usize) -> Result<(), ContractError> {
    if text.trim().is_empty() {
        return Err(malformed("a wording's text must not be empty"));
    }
    if text.contains(['\n', '\r']) {
        return Err(malformed("a wording's text must be one line"));
    }
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '{' => {
                let mut index = String::new();
                while let Some(&(_, digit)) = chars.peek()
                    && digit.is_ascii_digit()
                {
                    index.push(digit);
                    chars.next();
                }
                if index.is_empty() || chars.next().map(|(_, close)| close) != Some('}') {
                    return Err(malformed(&format!(
                        "a '{{' at byte {at} does not start a placeholder {{n}}"
                    )));
                }
                let n: usize = index
                    .parse()
                    .map_err(|_| malformed("a placeholder index is too large"))?;
                if n >= refs {
                    return Err(malformed(&format!(
                        "placeholder {{{n}}} has no reference ({refs} given)"
                    )));
                }
            }
            '}' => {
                return Err(malformed(&format!(
                    "a '}}' at byte {at} closes no placeholder"
                )));
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_ref(reference: &WordingRef) -> Result<(), ContractError> {
    match reference {
        WordingRef::Kind(kind) if kind.is_empty() => Err(malformed("a kind reference needs an id")),
        WordingRef::Amount { unit, .. } if unit.is_empty() => {
            Err(malformed("an amount reference needs a unit"))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn bob() -> WordingRef {
        WordingRef::Entity {
            id: EntityId::from_raw(11),
            role: EntityRole::Person,
        }
    }

    #[test]
    fn a_wording_reads_back_as_written_with_its_references_typed() {
        let wording = Wording::new(
            "{0} deducted {1} from my pay",
            vec![
                WordingRef::Entity {
                    id: EntityId::from_raw(48),
                    role: EntityRole::Organization,
                },
                WordingRef::Amount {
                    value: 165,
                    unit: "money".to_owned(),
                },
            ],
        )
        .expect("valid")
        .with_rule(WordingRule {
            provision: "lateness-fines".to_owned(),
            title: "Fines for lateness".to_owned(),
        })
        .expect("valid rule");
        let written = serde_json::to_value(&wording).expect("serializes");
        assert_eq!(
            written,
            json!({
                "text": "{0} deducted {1} from my pay",
                "refs": [
                    {"entity": {"id": "48", "as": "organization"}},
                    {"amount": {"value": 165, "unit": "money"}}
                ],
                "rule": {"provision": "lateness-fines", "title": "Fines for lateness"}
            })
        );
        let read: Wording = serde_json::from_value(written).expect("reads back");
        assert_eq!(read, wording);
    }

    #[test]
    fn a_placeholder_without_a_reference_or_a_stray_brace_is_refused_on_both_paths() {
        assert!(Wording::new("{1} arrived", vec![bob()]).is_err());
        assert!(Wording::new("{0} arrived }", vec![bob()]).is_err());
        assert!(Wording::new("{name} arrived", vec![bob()]).is_err());
        assert!(Wording::new("two\nlines", vec![]).is_err());
        assert!(Wording::new("  ", vec![]).is_err());
        let forged = json!({"text": "{3} arrived", "refs": [{"instant": 60}]});
        assert!(serde_json::from_value::<Wording>(forged).is_err());
    }

    #[test]
    fn a_text_over_the_limit_is_refused_by_new_and_shortened_by_fit_without_splitting_a_placeholder()
     {
        let long = format!("{} {{0}}", "a".repeat(MAX_WORDING_BYTES - 2));
        assert!(matches!(
            Wording::new(long.clone(), vec![bob()]),
            Err(ContractError::WordingTooLong { .. })
        ));
        let (fitted, shortened) = Wording::fit(long, vec![bob()]).expect("fits");
        assert!(shortened);
        assert!(fitted.text().len() <= MAX_WORDING_BYTES);
        assert!(fitted.text().ends_with('…'));
        assert!(!fitted.text().contains('{'), "{}", fitted.text());
        let (short, shortened) = Wording::fit("{0} arrived", vec![bob()]).expect("fits");
        assert!(!shortened);
        assert_eq!(short.text(), "{0} arrived");
    }
}
