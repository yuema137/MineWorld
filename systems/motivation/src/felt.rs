//! The urges' words and the `felt` list (`pr-mt1-traits-social.md` D-MT1-5; PS-1 D-PS1-3; `ARC-129` as
//! amended): every owned motive the holder feels, as a state, a word, a band and the words rendered by
//! the server in each offered locale, read by every reader generically.
//!
//! ```text
//! words      company   content · wanting-company · lonely
//!            solitude  content · had-enough-company · craving-solitude
//!            food      not-hungry · peckish · hungry · famished          (record only)
//!            sleep     alert · sleepy · struggling-to-stay-awake · fighting-sleep   (record only)
//! felt       company, solitude only: `food` and `sleep` are urges over body states that `needs` already
//!            words as felt hunger and sleepiness, so felt again they would double one perception
//! English    this file's declaration (`STATES`)
//! others     label packs `systems/motivation/labels/<locale>.yaml`, read by the generic rules of
//!            `mineworld_authoring::labels`, each key checked here
//! ```
//!
//! Presentation data: never a fact, never in a digest. A state without a label in a locale is rendered
//! in English there, whole.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use mineworld_authoring::{
    DataDirectory, DataOrigin, DataSource, LabelField, LabelMerge, LabelPack, LabelRefusal,
    label_locale,
};
use serde::{Deserialize, Serialize};

use crate::derived::UrgeId;

/// One urge's English declaration: its name and its words in band order (slug, English).
pub struct UrgeWords {
    /// The urge.
    pub id: UrgeId,
    /// Its English name.
    pub english: &'static str,
    /// Its words in band order.
    pub words: &'static [(&'static str, &'static str)],
}

/// Every urge's words, in the record's order.
pub const STATES: [UrgeWords; 4] = [
    UrgeWords {
        id: UrgeId::Company,
        english: "Company",
        words: &[
            ("content", "content"),
            ("wanting-company", "wanting company"),
            ("lonely", "lonely"),
        ],
    },
    UrgeWords {
        id: UrgeId::Solitude,
        english: "Solitude",
        words: &[
            ("content", "content"),
            ("had-enough-company", "had enough company"),
            ("craving-solitude", "craving solitude"),
        ],
    },
    UrgeWords {
        id: UrgeId::Food,
        english: "Food",
        words: &[
            ("not-hungry", "not hungry"),
            ("peckish", "peckish"),
            ("hungry", "hungry"),
            ("famished", "famished"),
        ],
    },
    UrgeWords {
        id: UrgeId::Sleep,
        english: "Sleep",
        words: &[
            ("alert", "alert"),
            ("sleepy", "sleepy"),
            ("struggling-to-stay-awake", "struggling to stay awake"),
            ("fighting-sleep", "fighting sleep"),
        ],
    },
];

/// An urge's declaration.
pub fn declared(id: UrgeId) -> &'static UrgeWords {
    STATES
        .iter()
        .find(|state| state.id == id)
        .expect("every urge is declared")
}

/// The word slug of `id` in `band`, the last word for a band past the declaration.
pub fn word(id: UrgeId, band: u8) -> &'static str {
    let words = declared(id).words;
    words[usize::from(band).min(words.len() - 1)].0
}

/// How many bands `id` has.
pub fn bands(id: UrgeId) -> u8 {
    u8::try_from(declared(id).words.len()).expect("a few")
}

const SHIPPED: &[(&str, &str)] = &[(
    "labels/zh_Hans.yaml",
    include_str!("../labels/zh_Hans.yaml"),
)];

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawState {
    label: Option<String>,
    #[serde(default)]
    words: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct LabelFile {
    format: u8,
    locale: String,
    #[serde(default)]
    states: BTreeMap<String, RawState>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Field {
    Label(&'static str),
    Word(&'static str, &'static str),
}

impl LabelField for Field {
    fn describe(&self) -> String {
        match self {
            Self::Label(state) => format!("{state} label"),
            Self::Word(state, word) => format!("{state} words.{word}"),
        }
    }
}

/// One state's words in one locale.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StateLabels {
    /// The state's name.
    pub label: Option<String>,
    /// Each word's text, by slug.
    pub words: BTreeMap<&'static str, String>,
}

fn checked(path: &Path, what: &str, text: &str) -> Result<(), LabelRefusal> {
    if text.is_empty() || text.len() > 80 || text.chars().any(char::is_control) {
        return Err(LabelRefusal::new(
            path,
            format!("BadLabel: {what} must be 1 … 80 bytes with no control character"),
        ));
    }
    Ok(())
}

/// The label packs `files` give, checked against the felt states (the owned urges).
fn build(
    files: &[(DataOrigin, &str)],
) -> Result<LabelPack<&'static str, StateLabels>, LabelRefusal> {
    let mut merging: BTreeMap<_, LabelMerge<Field, String>> = BTreeMap::new();
    for (origin, text) in files {
        let path = origin.path.as_path();
        let file: LabelFile = serde_saphyr::from_str(text)
            .map_err(|error| LabelRefusal::new(path, format!("BadLabelFile: {error}")))?;
        if file.format != 1 {
            return Err(LabelRefusal::new(
                path,
                "BadLabelFile: format must be 1".to_owned(),
            ));
        }
        let locale = label_locale(
            path,
            &file.locale,
            &"locale",
            "English is the motivation pack's own declaration (systems/motivation/src/felt.rs)",
        )?;
        let merge = merging.entry(locale).or_default();
        for (state, raw) in &file.states {
            let Some(declared) = STATES
                .iter()
                .find(|known| known.id.owned() && known.id.slug() == state.as_str())
            else {
                return Err(LabelRefusal::new(
                    path,
                    format!("UnknownState: motivation feels no state '{state}'"),
                ));
            };
            let slug = declared.id.slug();
            if let Some(label) = &raw.label {
                checked(path, &format!("{state} label"), label)?;
                merge.put(Field::Label(slug), label.clone(), origin)?;
            }
            for (word, text) in &raw.words {
                let Some(&(known, _)) = declared.words.iter().find(|(w, _)| *w == word.as_str())
                else {
                    return Err(LabelRefusal::new(
                        path,
                        format!("OutOfDomain: '{state}' has no word '{word}'"),
                    ));
                };
                checked(path, &format!("{state} words.{word}"), text)?;
                merge.put(Field::Word(slug, known), text.clone(), origin)?;
            }
        }
    }
    let mut locales = BTreeMap::new();
    for (locale, merge) in merging {
        let mut states: BTreeMap<&'static str, StateLabels> = BTreeMap::new();
        for (field, text, _) in merge.into_fields() {
            match field {
                Field::Label(state) => states.entry(state).or_default().label = Some(text),
                Field::Word(state, word) => {
                    states.entry(state).or_default().words.insert(word, text);
                }
            }
        }
        locales.insert(locale, states);
    }
    Ok(LabelPack::new(locales))
}

fn labels() -> &'static LabelPack<&'static str, StateLabels> {
    static LABELS: OnceLock<LabelPack<&'static str, StateLabels>> = OnceLock::new();
    LABELS.get_or_init(|| {
        let files: Vec<(DataOrigin, &str)> = SHIPPED
            .iter()
            .map(|(path, text)| {
                (
                    DataOrigin {
                        pack: "motivation".to_owned(),
                        source: DataSource::SystemPack,
                        directory: DataDirectory::from_static("labels"),
                        path: Path::new(path).to_path_buf(),
                    },
                    *text,
                )
            })
            .collect();
        build(&files).expect("the shipped label packs are checked by felt::tests")
    })
}

/// One locale's rendering of a felt entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FeltText {
    /// The state's name.
    pub state: String,
    /// The word.
    pub word: String,
}

/// One entry of the `felt` list: PS-1's shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Felt {
    /// The state's slug.
    pub state: &'static str,
    /// The word's slug.
    pub word: &'static str,
    /// Its band.
    pub band: u8,
    /// How many bands the state has.
    pub bands: u8,
    /// The words rendered in English and each offered locale.
    pub texts: BTreeMap<String, FeltText>,
}

/// The felt entry for an owned urge in `band`; `None` for a derived urge.
pub fn felt(id: UrgeId, band: u8) -> Option<Felt> {
    if !id.owned() {
        return None;
    }
    let declared = declared(id);
    let index = usize::from(band).min(declared.words.len() - 1);
    let (word, english) = declared.words[index];
    let mut texts = BTreeMap::new();
    texts.insert(
        "en".to_owned(),
        FeltText {
            state: declared.english.to_owned(),
            word: english.to_owned(),
        },
    );
    for (locale, states) in labels().iter() {
        let labels = states.get(id.slug());
        let label = labels.and_then(|labels| labels.label.clone());
        let word_text = labels.and_then(|labels| labels.words.get(word).cloned());
        let (state_text, word_text) = match (label, word_text) {
            (Some(label), Some(word_text)) => (label, word_text),
            _ => (declared.english.to_owned(), english.to_owned()),
        };
        texts.insert(
            locale.as_str().to_owned(),
            FeltText {
                state: state_text,
                word: word_text,
            },
        );
    }
    Some(Felt {
        state: id.slug(),
        word,
        band: u8::try_from(index).expect("a few"),
        bands: bands(id),
        texts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin(path: &str) -> DataOrigin {
        DataOrigin {
            pack: "motivation".to_owned(),
            source: DataSource::SystemPack,
            directory: DataDirectory::from_static("labels"),
            path: Path::new(path).to_path_buf(),
        }
    }

    /// The shipped zh_Hans pack labels every felt state and word; derived urges are never felt.
    #[test]
    fn the_shipped_pack_labels_every_felt_state() {
        let lonely = felt(UrgeId::Company, 2).expect("felt");
        assert_eq!(lonely.texts["en"].word, "lonely");
        assert_eq!(lonely.texts["zh_Hans"].word, "孤单");
        assert_eq!((lonely.band, lonely.bands), (2, 3));
        let enough = felt(UrgeId::Solitude, 1).expect("felt");
        assert_eq!(enough.word, "had-enough-company");
        assert_ne!(enough.texts["zh_Hans"].word, enough.texts["en"].word);
        assert!(felt(UrgeId::Food, 2).is_none() && felt(UrgeId::Sleep, 1).is_none());
        for state in STATES.iter().filter(|state| state.id.owned()) {
            for band in 0..bands(state.id) {
                let entry = felt(state.id, band).expect("felt");
                assert_ne!(
                    entry.texts["zh_Hans"].state, state.english,
                    "{}",
                    state.english
                );
            }
        }
    }

    /// A derived urge, an unknown word or English as a locale are refused by name.
    #[test]
    fn unknown_keys_are_refused() {
        let refused =
            |path: &str, text: &str| build(&[(origin(path), text)]).expect_err(text).reason;
        assert!(
            refused(
                "labels/zh_Hans.yaml",
                "format: 1\nlocale: zh_Hans\nstates:\n  food: { label: x }\n"
            )
            .contains("UnknownState: motivation feels no state 'food'")
        );
        assert!(
            refused(
                "labels/zh_Hans.yaml",
                "format: 1\nlocale: zh_Hans\nstates:\n  company: { words: { bored: x } }\n"
            )
            .contains("OutOfDomain: 'company' has no word 'bored'")
        );
        assert!(
            refused("labels/en.yaml", "format: 1\nlocale: en\n")
                .contains("EnglishIsTheDeclaration")
        );
    }
}
