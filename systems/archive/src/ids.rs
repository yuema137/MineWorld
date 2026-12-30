//! The names a world gives its collections and their headings.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The longest id, in bytes. Two of them and a separator name a shelf in a person's memory, whose
/// references hold 64 bytes.
const ID_MAX: usize = 31;

fn well_formed(text: &str) -> bool {
    let bytes = text.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= ID_MAX
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
        && bytes[0] != b'-'
        && bytes[bytes.len() - 1] != b'-'
}

macro_rules! id {
    ($(#[$meta:meta])* $Name:ident, $noun:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $Name(String);

        impl $Name {
            /// The id, if `text` is one.
            ///
            /// # Errors
            ///
            /// The refusal, worded for the author.
            pub fn new(text: impl Into<String>) -> Result<Self, String> {
                let text = text.into();
                if well_formed(&text) {
                    Ok(Self(text))
                } else {
                    Err(format!(
                        concat!("'{}' is not ", $noun, "'s id: lowercase a-z, 0-9 and inner '-', 1 to {} bytes"),
                        text, ID_MAX
                    ))
                }
            }

            /// The id as written.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl core::fmt::Display for $Name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl Serialize for $Name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $Name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
            }
        }
    };
}

id!(
    /// A collection's id, as `configure/archive.yaml` keys it.
    CollectionId,
    "a collection"
);
id!(
    /// A heading's id, unique within its collection.
    HeadingId,
    "a heading"
);
