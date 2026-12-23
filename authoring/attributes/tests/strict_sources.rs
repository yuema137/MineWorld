//! T-21, the judgement (`pr-mt2-drive-occasions.md` §4; red team on #860, N5): a profile's unverified figure
//! counts only where somebody is drawn from it, and an authored convention never does.
//!
//! A hand-built profile of three attributes over a hand-built resolution:
//!
//! ```text
//! t.axis    source manual (verify)     ivy sampled, ed authored
//! t.height  source survey (read)       ivy and ed sampled; `verify` mark on the distribution in one case
//! t.hat     source `authored`          ivy sampled
//! ```

use std::collections::BTreeMap;

use mineworld_attributes_model::profile::{
    Covers, Distribution, Profile, Shape, Source, SourceStatus,
};
use mineworld_attributes_model::sample::{
    Fixed, FixedBy, Origin, Resolution, SampledSource, sampled_sources,
};
use mineworld_attributes_model::{AttributeValue, QualifiedId, ScaledInt};

fn id(text: &str) -> QualifiedId {
    QualifiedId::new(text).expect("an id")
}

fn value() -> AttributeValue {
    AttributeValue::Quantity(ScaledInt::new(1, 0))
}

fn drawn() -> (AttributeValue, Origin) {
    let origin = Origin::Sampled {
        stratum: String::new(),
        draw: 0,
    };
    (value(), origin)
}

fn profile(height_mark: Option<&str>) -> Profile {
    let source = |status| Source {
        cite: "A source".to_owned(),
        url: None,
        read: None,
        status,
    };
    let distribution = |source: &str, verify: Option<&str>| Distribution {
        given: Vec::new(),
        shape: Shape::Uniform { min: 0, max: 1 },
        stratify: true,
        source: source.to_owned(),
        verify: verify.map(str::to_owned),
    };
    let distributions = BTreeMap::from([
        (id("t.axis"), distribution("manual", Some("page to pin"))),
        (id("t.height"), distribution("survey", height_mark)),
        (id("t.hat"), distribution("authored", None)),
    ]);
    Profile {
        id: "t".to_owned(),
        version: 1,
        covers: Covers::All,
        sources: BTreeMap::from([
            ("manual".to_owned(), source(SourceStatus::Verify)),
            ("survey".to_owned(), source(SourceStatus::Read)),
        ]),
        order: distributions.keys().cloned().collect(),
        distributions,
        roles: Vec::new(),
    }
}

fn cast(ivys_axis: (AttributeValue, Origin)) -> Resolution {
    let authored = (value(), Origin::Authored);
    Resolution {
        people: BTreeMap::from([
            (
                "ed".to_owned(),
                BTreeMap::from([(id("t.axis"), authored), (id("t.height"), drawn())]),
            ),
            (
                "ivy".to_owned(),
                BTreeMap::from([
                    (id("t.axis"), ivys_axis),
                    (id("t.height"), drawn()),
                    (id("t.hat"), drawn()),
                ]),
            ),
        ]),
        ..Resolution::default()
    }
}

/// Each listed attribute with its count and whether it is flagged.
fn listed(sources: &[SampledSource]) -> Vec<(&str, usize, bool)> {
    sources
        .iter()
        .map(|source| {
            (
                source.attribute.as_str(),
                source.people,
                source.is_unverified(),
            )
        })
        .collect()
}

#[test]
fn only_what_somebody_is_drawn_from_is_flagged() {
    let sampled = sampled_sources(&profile(None), &cast(drawn()), []);
    assert_eq!(
        listed(&sampled),
        vec![
            ("t.axis", 1, true),
            ("t.hat", 1, false),
            ("t.height", 2, false)
        ]
    );
    // Everybody's axis authored: the profile still contains the verify figure, and nobody is drawn from it.
    let fixed = sampled_sources(&profile(None), &cast((value(), Origin::Authored)), []);
    assert_eq!(
        listed(&fixed),
        vec![("t.hat", 1, false), ("t.height", 2, false)]
    );
}

/// A mark on the distribution flags it although its source was read (a national figure used for a county).
#[test]
fn a_marked_distribution_is_unverified_whatever_its_sources_status() {
    let sampled = sampled_sources(&profile(Some("national figure")), &cast(drawn()), []);
    let height = sampled
        .iter()
        .find(|source| source.attribute == id("t.height"))
        .expect("listed");
    assert_eq!(height.status, SourceStatus::Read);
    assert!(height.is_unverified());
}

/// Red team on #871, B2: a `locked` value may be the drawn one, so it counts where the distribution is unverified,
/// and only there; a `ruled` one is a decision.
#[test]
fn a_pinned_value_counts_only_where_its_distribution_is_unverified() {
    let counted = |axis: Origin| -> Vec<(String, usize, usize)> {
        let mut cast = cast((value(), axis));
        let ivy = cast.people.get_mut("ivy").expect("ivy");
        ivy.insert(id("t.hat"), (value(), Origin::Locked));
        sampled_sources(&profile(None), &cast, [])
            .iter()
            .map(|source| {
                (
                    source.attribute.as_str().to_owned(),
                    source.people,
                    source.pinned,
                )
            })
            .collect()
    };
    let height = ("t.height".to_owned(), 2, 0);
    assert_eq!(
        counted(Origin::Locked),
        vec![("t.axis".to_owned(), 0, 1), height.clone()]
    );
    assert_eq!(counted(Origin::Ruled), vec![height]);

    let later = Fixed {
        values: BTreeMap::from([
            (id("t.axis"), (value(), FixedBy::Locked)),
            (id("t.height"), (value(), FixedBy::Locked)),
            (id("t.hat"), (value(), FixedBy::Locked)),
        ]),
        ..Fixed::default()
    };
    let sampled = sampled_sources(&profile(None), &Resolution::default(), [&later]);
    assert_eq!(listed(&sampled), vec![("t.axis", 0, true)]);
    assert_eq!(sampled[0].pinned, 1);
}

/// Somebody who arrives later will be drawn for whatever is not fixed for them.
#[test]
fn a_later_arrival_counts_where_nothing_is_fixed_for_them() {
    let fixed = Fixed {
        values: BTreeMap::from([(id("t.height"), (value(), FixedBy::Authored))]),
        ..Fixed::default()
    };
    let sampled = sampled_sources(&profile(None), &Resolution::default(), [&fixed]);
    assert_eq!(
        listed(&sampled),
        vec![("t.axis", 1, true), ("t.hat", 1, false)]
    );
}
