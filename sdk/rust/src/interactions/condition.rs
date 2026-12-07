//! Conditions: the opaque ids a conditional parameter entry is written under (`while: <condition>`),
//! answered by the owner of the section (`docs/DECISIONS.md` `ARC-380`; `docs/MODULE_SPEC.md` §4.2).
//!
//! The SDK knows a condition only as a name. Which facts make one hold is the owner pack's to say, and
//! the owner passes the set that holds to the lookup ([`parameters_while`](super::parameters_while)).
//! Nothing here names a pack or the concept a condition stands for.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The longest condition id, in bytes.
pub const CONDITION_MAX_BYTES: usize = 64;

/// A condition's id, as `while:` writes it: 1 … 64 bytes of lowercase ASCII letters, digits and `-`,
/// beginning and ending with a letter or a digit.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Condition(String);

impl Condition {
    /// The id, if `text` is one.
    ///
    /// # Errors
    ///
    /// What is wrong with it, worded for the author.
    pub fn new(text: impl Into<String>) -> Result<Self, String> {
        let text = text.into();
        let edge =
            |byte: Option<&u8>| byte.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        let legal = !text.is_empty()
            && text.len() <= CONDITION_MAX_BYTES
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && edge(text.as_bytes().first())
            && edge(text.as_bytes().last());
        if legal {
            Ok(Self(text))
        } else {
            Err(format!(
                "'{text}' is not a condition id: 1 … {CONDITION_MAX_BYTES} lowercase letters, digits \
                 and '-', beginning and ending with a letter or a digit"
            ))
        }
    }

    /// The id as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Display for Condition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl Serialize for Condition {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Condition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(text).map_err(serde::de::Error::custom)
    }
}

/// The JSON Schema pattern a condition id matches.
pub(crate) const PATTERN: &str = "^[a-z0-9]([a-z0-9-]{0,62}[a-z0-9])?$";

#[cfg(test)]
mod tests {
    use super::*;

    /// The grammar's edges: legal ids pass, and each kind of illegal one is refused.
    #[test]
    fn an_id_is_lowercase_letters_digits_and_inner_dashes() {
        for legal in ["a", "lateness-fines", "rule-2", "9"] {
            assert!(Condition::new(legal).is_ok(), "{legal}");
        }
        let long = "a".repeat(CONDITION_MAX_BYTES + 1);
        for illegal in ["", "-a", "a-", "Upper", "a_b", "a b", long.as_str()] {
            assert!(Condition::new(illegal).is_err(), "{illegal}");
        }
        assert!(Condition::new("a".repeat(CONDITION_MAX_BYTES)).is_ok());
    }
}
