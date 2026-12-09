//! `parameters!`'s `omitted at default` group (`ARC-386`; `pr-g20-a2-produce-permille.md` §2, C1): a marked field
//! is absent from the full struct's encoding at its default, present when set, and read back as its default
//! when absent; every other field is written exactly as before.

use mineworld_sdk::interactions::{Fields, Parameters};
use serde::{Deserialize, Serialize};

mineworld_sdk::parameters! {
    /// A block with one field of each kind.
    pub struct Mixed, partial MixedPartial {
        /// An existing field.
        gap: u32 = 300, 1 ..= 86_400;
        @omitted at default {
            /// A field added later.
            scale: u32 = 1_000, 0 ..= 2_000;
        }
    }
}

mineworld_sdk::parameters! {
    /// The same block before the marked field existed.
    pub struct Plain, partial PlainPartial {
        /// An existing field.
        gap: u32 = 300, 1 ..= 86_400;
    }
}

/// What a derive would write for the existing field alone: the encoding every earlier payload holds.
#[derive(Serialize, Deserialize)]
struct Derived {
    gap: u32,
}

#[test]
fn a_marked_field_is_absent_at_its_default_and_present_when_set() {
    let default = serde_json::to_string(&Mixed::default()).expect("encodes");
    assert_eq!(default, r#"{"gap":300}"#);
    assert_eq!(
        default,
        serde_json::to_string(&Plain::default()).expect("encodes")
    );
    assert_eq!(
        default,
        serde_json::to_string(&Derived { gap: 300 }).expect("encodes")
    );
    let set = Mixed {
        gap: 300,
        scale: 500,
    };
    let written = serde_json::to_string(&set).expect("encodes");
    assert_eq!(written, r#"{"gap":300,"scale":500}"#);
    assert_eq!(
        serde_json::from_str::<Mixed>(&written).expect("decodes"),
        set
    );
    assert_eq!(
        serde_json::from_str::<Mixed>(r#"{"gap":42}"#).expect("decodes"),
        Mixed {
            gap: 42,
            scale: 1_000
        },
        "absent: the default"
    );
}

#[test]
fn a_marked_field_is_a_field_like_any_other_in_a_section() {
    assert_eq!(<MixedPartial as Fields>::NAMES, ["gap", "scale"]);
    let mut partial = MixedPartial::default();
    let mut map = serde_json::Deserializer::from_str(r#"{"scale": 2001}"#);
    let refused: Result<MixedPartial, _> = serde::Deserialize::deserialize(&mut map);
    assert!(
        refused.is_ok(),
        "the twin itself has no bound; the section decoder checks it"
    );
    partial.scale = Some(500);
    let mut full = Mixed::default();
    full.apply(&partial);
    assert_eq!(full.scale, 500);
    assert_eq!(partial.set_names(), ["scale"]);
}
