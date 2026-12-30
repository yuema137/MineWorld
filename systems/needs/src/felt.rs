//! The `felt` list (`pr-ps1-sleep-pressure.md` D-PS1-3; `ARC-129` as amended for the operator's
//! ruling of 2026-12-13 on F-PS1-5): every need the holder feels, as a state, a word, a band and the
//! words rendered by the server in each offered locale, so that every reader — an LM seat, the 2D and
//! 3D HUDs, an MCP agent — shows the same thing and translates nothing itself.
//!
//! ```text
//! felt [ { state, word, band, bands, texts: { <locale>: { state, word } } } ]   in a fixed order:
//!        hunger, then sleepiness (three-process) or tiredness (linear)
//! English  this file's declaration (`STATES`)
//! others   label packs `systems/needs/labels/<locale>.yaml`, compiled in, read by the generic rules of
//!          `mineworld_authoring::labels` (locale = stem, never `en`; each key checked here)
//! ```
//!
//! Presentation data: never a fact, never in a digest. A state the pack has no label for in a locale is
//! rendered in English there (whole, never half translated).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::OnceLock;

use mineworld_authoring::{
    DataDirectory, DataOrigin, DataSource, LabelField, LabelMerge, LabelPack, LabelRefusal,
    label_locale,
};
use serde::{Deserialize, Serialize};

/// One state the pack discloses as felt, with its English declaration: the state's name and each word's.
pub struct FeltState {
    /// The state's slug.
    pub state: &'static str,
    /// Its English name.
    pub english: &'static str,
    /// Its words in band order: slug and English text.
    pub words: &'static [(&'static str, &'static str)],
    /// Words that share the first band: another way to feel nothing amiss.
    pub beside_the_first: &'static [(&'static str, &'static str)],
}

/// The states, in the order `felt` lists them (hunger first).
pub const STATES: [FeltState; 3] = [
    FeltState {
        state: "hunger",
        // English is the pack's declaration, in the words players read before `felt` (the former client
        // catalog's "Hunger", "fine", …; red-team C2 on #848): the LM seat and every HUD read these same words.
        english: "Hunger",
        words: &[
            ("ok", "fine"),
            ("peckish", "peckish"),
            ("hungry", "hungry"),
            ("famished", "famished"),
        ],
        beside_the_first: &[],
    },
    FeltState {
        state: "tiredness",
        english: "Tiredness",
        words: &[
            ("ok", "fine"),
            ("sleepy", "sleepy"),
            ("tired", "tired"),
            ("exhausted", "exhausted"),
        ],
        beside_the_first: &[],
    },
    FeltState {
        state: "sleepiness",
        english: "Sleepiness",
        words: &[
            ("alert", "alert"),
            ("drowsy", "drowsy"),
            ("sleepy", "sleepy"),
            ("struggling-to-stay-awake", "struggling to stay awake"),
            ("fighting-sleep", "fighting sleep"),
        ],
        beside_the_first: &[("just-woken", "still waking up")],
    },
];

impl FeltState {
    /// Every word of the state, each with its band.
    fn all_words(&self) -> impl Iterator<Item = (u8, &'static str, &'static str)> {
        (0..)
            .zip(self.words)
            .chain(self.beside_the_first.iter().map(|word| (0, word)))
            .map(|(band, &(slug, english))| (band, slug, english))
    }
}

/// The label packs this pack ships: `(path in the crate, text)`.
const SHIPPED: &[(&str, &str)] = &[(
    "labels/zh_Hans.yaml",
    include_str!("../labels/zh_Hans.yaml"),
)];

/// One state's entry in a label file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawState {
    label: Option<String>,
    #[serde(default)]
    words: BTreeMap<String, String>,
}

/// One `labels/<locale>.yaml` of this pack.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct LabelFile {
    format: u8,
    locale: String,
    #[serde(default)]
    states: BTreeMap<String, RawState>,
}

/// A field of one state's labels.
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

/// A label string: non-empty, at most 80 bytes, no control character.
fn checked(path: &Path, what: &str, text: &str) -> Result<(), LabelRefusal> {
    if text.is_empty() || text.len() > 80 || text.chars().any(char::is_control) {
        return Err(LabelRefusal::new(
            path,
            format!("BadLabel: {what} must be 1 … 80 bytes with no control character"),
        ));
    }
    Ok(())
}

/// The label packs `files` give, checked against [`STATES`].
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
            "English is the needs pack's own declaration (systems/needs/src/felt.rs)",
        )?;
        let merge = merging.entry(locale).or_default();
        for (state, raw) in &file.states {
            let Some(declared) = STATES.iter().find(|known| known.state == state.as_str()) else {
                return Err(LabelRefusal::new(
                    path,
                    format!("UnknownState: needs feels no state '{state}'"),
                ));
            };
            if let Some(label) = &raw.label {
                checked(path, &format!("{state} label"), label)?;
                merge.put(Field::Label(declared.state), label.clone(), origin)?;
            }
            for (word, text) in &raw.words {
                let Some((_, slug, _)) = declared
                    .all_words()
                    .find(|(_, slug, _)| *slug == word.as_str())
                else {
                    return Err(LabelRefusal::new(
                        path,
                        format!("OutOfDomain: '{state}' has no word '{word}'"),
                    ));
                };
                checked(path, &format!("{state} words.{word}"), text)?;
                merge.put(Field::Word(declared.state, slug), text.clone(), origin)?;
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

/// The shipped label packs, built once (checked by this module's tests).
fn labels() -> &'static LabelPack<&'static str, StateLabels> {
    static LABELS: OnceLock<LabelPack<&'static str, StateLabels>> = OnceLock::new();
    LABELS.get_or_init(|| {
        let files: Vec<(DataOrigin, &str)> = SHIPPED
            .iter()
            .map(|(path, text)| {
                (
                    DataOrigin {
                        pack: "needs".to_owned(),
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

/// One entry of the `felt` list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Felt {
    /// The state's slug.
    pub state: &'static str,
    /// The word's slug.
    pub word: &'static str,
    /// Its band, 0 … `bands − 1`: severity without knowing the words.
    pub band: u8,
    /// How many bands the state has.
    pub bands: u8,
    /// The words rendered in English and in each locale the pack's label packs offer.
    pub texts: BTreeMap<String, FeltText>,
}

impl fmt::Display for Felt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.state, self.word)
    }
}

/// The felt entry for `state` in band `band`; `None` for a state or band the pack does not declare.
pub fn felt(state: &str, band: u8) -> Option<Felt> {
    let declared = STATES.iter().find(|known| known.state == state)?;
    felt_word(state, declared.words.get(usize::from(band))?.0)
}

/// The felt entry for the word `slug` of `state`, with that word's band; `None` for a state or word the pack does
/// not declare.
pub fn felt_word(state: &str, slug: &str) -> Option<Felt> {
    let declared = STATES.iter().find(|known| known.state == state)?;
    let (band, word, english) = declared.all_words().find(|(_, known, _)| *known == slug)?;
    let mut texts = BTreeMap::new();
    texts.insert(
        "en".to_owned(),
        FeltText {
            state: declared.english.to_owned(),
            word: english.to_owned(),
        },
    );
    for (locale, states) in labels().iter() {
        let labels = states.get(declared.state);
        let label = labels.and_then(|labels| labels.label.clone());
        let word_text = labels.and_then(|labels| labels.words.get(word).cloned());
        // Whole or not at all: a half-translated row would mix languages.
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
        state: declared.state,
        word,
        band,
        bands: u8::try_from(declared.words.len()).expect("a handful of words"),
        texts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin(path: &str) -> DataOrigin {
        DataOrigin {
            pack: "needs".to_owned(),
            source: DataSource::SystemPack,
            directory: DataDirectory::from_static("labels"),
            path: Path::new(path).to_path_buf(),
        }
    }

    /// The shipped zh_Hans pack builds and labels every state and every word.
    #[test]
    fn the_shipped_pack_labels_every_state_and_word() {
        let pack = labels();
        let locales: Vec<_> = pack
            .locales()
            .map(|locale| locale.as_str().to_owned())
            .collect();
        assert_eq!(locales, ["zh_Hans"]);
        for declared in &STATES {
            let state = pack
                .get(pack.locales().next().expect("one"), &declared.state)
                .expect("labelled");
            assert!(state.label.is_some(), "{}", declared.state);
            for (_, word, _) in declared.all_words() {
                assert!(state.words.contains_key(word), "{} {word}", declared.state);
            }
        }
        let peckish = felt("hunger", 1).expect("declared");
        assert_eq!(peckish.texts["en"].word, "peckish");
        assert_eq!(peckish.texts["zh_Hans"].word, "有点饿");
        assert_eq!((peckish.band, peckish.bands), (1, 4));
        let woken = felt_word("sleepiness", "just-woken").expect("declared");
        assert_eq!(woken.texts["en"].word, "still waking up");
        assert_eq!(woken.texts["zh_Hans"].word, "刚醒，还没缓过来");
        assert_eq!((woken.band, woken.bands), (0, 5), "as mild as alert");
    }

    /// The owner validates its keys: an unknown state, an unknown word, English, are refused by name.
    #[test]
    fn unknown_keys_and_english_are_refused() {
        let refused =
            |path: &str, text: &str| build(&[(origin(path), text)]).expect_err(text).reason;
        assert!(
            refused(
                "labels/zh_Hans.yaml",
                "format: 1\nlocale: zh_Hans\nstates:\n  mood: { label: x }\n"
            )
            .contains("UnknownState: needs feels no state 'mood'")
        );
        assert!(
            refused(
                "labels/zh_Hans.yaml",
                "format: 1\nlocale: zh_Hans\nstates:\n  hunger: { words: { starving: x } }\n"
            )
            .contains("OutOfDomain: 'hunger' has no word 'starving'")
        );
        assert!(
            refused("labels/en.yaml", "format: 1\nlocale: en\n")
                .contains("EnglishIsTheDeclaration")
        );
    }

    /// A locale missing a word renders that entry in English whole.
    #[test]
    fn a_half_labelled_entry_is_english_whole() {
        let built = build(&[(
            origin("labels/de.yaml"),
            "format: 1\nlocale: de\nstates:\n  hunger: { label: Hunger }\n",
        )])
        .expect("builds");
        let de = built.of(built.locales().next().expect("de")).expect("de");
        assert!(de["hunger"].words.is_empty());
    }
}
