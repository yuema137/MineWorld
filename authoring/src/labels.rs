//! Label packs, generically (`DECISIONS.md` `ARC-129`, amended by PS-1 for the operator's ruling of
//! 2026-12-13 on F-PS1-5): the rules every owner's `labels/<locale>.yaml` follows, whatever its keys.
//!
//! ```text
//! a file        format: 1, locale: <its name's stem>, never `en` (English is the owner's declaration)
//! keys          the owner's own: it decodes the entries with its own type and validates each key
//! merge         per field, in collection order: the world's file wins over every pack's; two packs
//!               giving one field is `DuplicateLabel` (`put`), or, for a field of the locale itself,
//!               only when their values differ (`put_agreeing`)
//! result        LabelPack<K, V>: per offered locale, the owner's merged value per key
//! ```
//!
//! Presentation data only: never stated as a fact, so no label file moves a digest. `attributes` is one
//! owner of these rules (its catalogue keys, its entry shape); `needs` another (its felt states).

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::data::{DataOrigin, DataSource};
use crate::locale::Locale;

/// A refusal of a label file, naming the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelRefusal {
    /// The file.
    pub file: PathBuf,
    /// The refusal, named.
    pub reason: String,
}

impl LabelRefusal {
    /// A refusal of `file` for `reason`.
    pub fn new(file: &Path, reason: String) -> Self {
        Self {
            file: file.to_path_buf(),
            reason,
        }
    }
}

impl fmt::Display for LabelRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file.display(), self.reason)
    }
}

/// The stem of `path`.
fn stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The locale a label file at `path` states as `written` (`at` names where, for a refusal): canonical,
/// its file name's stem, and not English, which is the owner's declaration (`EnglishIsTheDeclaration`,
/// `BadLabelFile`). `english_is` says where the English words live, for the refusal's hint.
///
/// # Errors
///
/// The refusal, naming the file.
pub fn label_locale(
    path: &Path,
    written: &str,
    at: &dyn fmt::Display,
    english_is: &str,
) -> Result<Locale, LabelRefusal> {
    if stem(path) == "en" || written == "en" {
        return Err(LabelRefusal::new(
            path,
            format!("{at}: EnglishIsTheDeclaration: {english_is}"),
        ));
    }
    let locale = Locale::canonical(written)
        .map_err(|error| LabelRefusal::new(path, format!("{at}: BadLabelFile: {error}")))?;
    if stem(path) != locale.as_str() {
        return Err(LabelRefusal::new(
            path,
            format!(
                "{at}: BadLabelFile: the locale '{locale}' is not the file name's stem '{}'",
                stem(path)
            ),
        ));
    }
    Ok(locale)
}

/// A field of a label pack an owner merges: it describes itself for a `DuplicateLabel`.
pub trait LabelField: Ord + Clone {
    /// The field as a refusal names it, e.g. `hunger words.peckish`.
    fn describe(&self) -> String;
}

/// One locale's merge in progress: each field with its value and the file that gave it.
#[derive(Debug, Clone)]
pub struct LabelMerge<F, T> {
    fields: BTreeMap<F, (T, DataOrigin)>,
}

impl<F, T> Default for LabelMerge<F, T> {
    fn default() -> Self {
        Self {
            fields: BTreeMap::new(),
        }
    }
}

impl<F: LabelField, T> LabelMerge<F, T> {
    /// Gives `field` the value `value` from `origin`: the world's file wins over a pack's in either
    /// order; two packs (or two world files) giving one field is `DuplicateLabel`.
    ///
    /// # Errors
    ///
    /// `DuplicateLabel`, naming both files.
    pub fn put(&mut self, field: F, value: T, origin: &DataOrigin) -> Result<(), LabelRefusal> {
        match self.fields.get(&field) {
            Some((_, first))
                if first.source == DataSource::World && origin.source != DataSource::World =>
            {
                Ok(())
            }
            Some((_, first))
                if origin.source == DataSource::World && first.source != DataSource::World =>
            {
                self.fields.insert(field, (value, origin.clone()));
                Ok(())
            }
            Some((_, first)) => Err(LabelRefusal::new(
                &origin.path,
                format!(
                    "DuplicateLabel: {} is given in {} and again in {}",
                    field.describe(),
                    first.path.display().to_string().replace('\\', "/"),
                    origin.path.display().to_string().replace('\\', "/")
                ),
            )),
            None => {
                self.fields.insert(field, (value, origin.clone()));
                Ok(())
            }
        }
    }

    /// As [`put`](Self::put), except that two packs giving `field` the **same** value agree and the first is
    /// kept (`ARC-129` note 2026-12-22): for a field that is a property of the locale rather than of one pack,
    /// such as attributes' joining words, so that independently installable packs that each must give it still
    /// compose. Two packs giving different values stay `DuplicateLabel`, naming both files. The world's files
    /// keep `put`'s rules whatever the values: the world's value replaces a pack's, an equal one included (so
    /// it is the world's from then on), and two world files giving one field is `DuplicateLabel`.
    ///
    /// # Errors
    ///
    /// `DuplicateLabel`, naming both files.
    pub fn put_agreeing(
        &mut self,
        field: F,
        value: T,
        origin: &DataOrigin,
    ) -> Result<(), LabelRefusal>
    where
        T: PartialEq,
    {
        let two_packs = self.fields.get(&field).filter(|(_, first)| {
            first.source != DataSource::World && origin.source != DataSource::World
        });
        match two_packs {
            Some((first, _)) if *first == value => Ok(()),
            Some(_) => self
                .put(field, value, origin)
                .map_err(|refusal| LabelRefusal {
                    reason: format!("{} with a different value", refusal.reason),
                    ..refusal
                }),
            None => self.put(field, value, origin),
        }
    }

    /// The merged fields, in field order, each with the file that gave it.
    pub fn into_fields(self) -> impl Iterator<Item = (F, T, DataOrigin)> {
        self.fields
            .into_iter()
            .map(|(field, (value, origin))| (field, value, origin))
    }
}

/// Every label pack of one owner, merged: the offered locales are its keys, each holding the owner's
/// value per key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelPack<K, V> {
    locales: BTreeMap<Locale, BTreeMap<K, V>>,
}

impl<K, V> Default for LabelPack<K, V> {
    fn default() -> Self {
        Self {
            locales: BTreeMap::new(),
        }
    }
}

impl<K: Ord, V> LabelPack<K, V> {
    /// A pack of these locales' values.
    pub fn new(locales: BTreeMap<Locale, BTreeMap<K, V>>) -> Self {
        Self { locales }
    }

    /// The offered locales, sorted.
    pub fn locales(&self) -> impl Iterator<Item = &Locale> {
        self.locales.keys()
    }

    /// Every offered locale with its values, sorted.
    pub fn iter(&self) -> impl Iterator<Item = (&Locale, &BTreeMap<K, V>)> {
        self.locales.iter()
    }

    /// One locale's values, when offered.
    pub fn of(&self, locale: &Locale) -> Option<&BTreeMap<K, V>> {
        self.locales.get(locale)
    }

    /// `key`'s value in `locale`, when offered.
    pub fn get(&self, locale: &Locale, key: &K) -> Option<&V> {
        self.locales.get(locale)?.get(key)
    }

    /// Whether no locale is offered.
    pub fn is_empty(&self) -> bool {
        self.locales.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::DataDirectory;

    #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
    struct Key(&'static str);

    impl LabelField for Key {
        fn describe(&self) -> String {
            self.0.to_owned()
        }
    }

    fn origin(source: DataSource, file: &str) -> DataOrigin {
        DataOrigin {
            pack: file.to_owned(),
            source,
            directory: DataDirectory::from_static("labels"),
            path: PathBuf::from(file),
        }
    }

    /// `put_agreeing` relaxes only two packs giving one value. A world's value equal to a pack's becomes the
    /// world's, so a later pack's different value neither replaces it nor is refused; two world files collide even
    /// when they agree.
    #[test]
    fn agreement_is_between_packs_and_the_worlds_value_stands() {
        let pack = |file| origin(DataSource::EntityPack, file);
        let world = |file| origin(DataSource::World, file);
        let mut merge = LabelMerge::default();
        for (value, from) in [
            ("and", pack("a/fr.yaml")),
            ("and", pack("b/fr.yaml")),
            ("and", world("w/fr.yaml")),
            ("&", pack("c/fr.yaml")),
        ] {
            merge
                .put_agreeing(Key("words.and"), value, &from)
                .expect("agrees, or the world's stands");
        }
        let refused = merge
            .put_agreeing(Key("words.and"), "and", &world("w2/fr.yaml"))
            .expect_err("two world files");
        assert_eq!(
            refused.reason,
            "DuplicateLabel: words.and is given in w/fr.yaml and again in w2/fr.yaml"
        );
        let merged: Vec<_> = merge.into_fields().collect();
        assert_eq!(merged, [(Key("words.and"), "and", world("w/fr.yaml"))]);
    }

    /// The world's file wins in either order; two packs are a `DuplicateLabel` naming both files.
    #[test]
    fn the_world_wins_and_two_packs_collide() {
        let mut merge = LabelMerge::default();
        merge
            .put(
                Key("a"),
                "pack",
                &origin(DataSource::SystemPack, "p/zh_Hans.yaml"),
            )
            .expect("first");
        merge
            .put(
                Key("a"),
                "world",
                &origin(DataSource::World, "w/zh_Hans.yaml"),
            )
            .expect("the world replaces");
        merge
            .put(
                Key("a"),
                "late pack",
                &origin(DataSource::SystemPack, "q/zh_Hans.yaml"),
            )
            .expect("a pack after the world is ignored");
        let merged: Vec<_> = merge.into_fields().map(|(_, value, _)| value).collect();
        assert_eq!(merged, ["world"]);

        let mut merge = LabelMerge::default();
        merge
            .put(
                Key("b"),
                "one",
                &origin(DataSource::SystemPack, "p/zh_Hans.yaml"),
            )
            .expect("first");
        let refused = merge
            .put(
                Key("b"),
                "two",
                &origin(DataSource::SystemPack, "q/zh_Hans.yaml"),
            )
            .expect_err("two packs");
        assert!(
            refused.reason.contains(
                "DuplicateLabel: b is given in p/zh_Hans.yaml and again in q/zh_Hans.yaml"
            ),
            "{refused}"
        );
    }

    /// A file's locale is its stem, canonical, never English.
    #[test]
    fn a_files_locale_is_its_stem_and_never_english() {
        let at = "line 2";
        assert_eq!(
            label_locale(Path::new("labels/zh_Hans.yaml"), "zh_Hans", &at, "x")
                .expect("ok")
                .as_str(),
            "zh_Hans"
        );
        assert!(
            label_locale(Path::new("labels/en.yaml"), "en", &at, "the declaration")
                .expect_err("english")
                .reason
                .contains("EnglishIsTheDeclaration: the declaration")
        );
        assert!(
            label_locale(Path::new("labels/de.yaml"), "fr", &at, "x")
                .expect_err("stem")
                .reason
                .contains("is not the file name's stem 'de'")
        );
    }
}
