//! Which sources a resolved cast was actually drawn from (`MODULE_SPEC.md` §4.1 "Population profiles"; red
//! team on #860, N5): a profile's `verify` figure matters only where a person was sampled from it, so a
//! confirmatory run is judged on this list, never on what the profile merely contains.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::id::QualifiedId;
use crate::profile::{Profile, SourceStatus};
use crate::sample::newcomer::Fixed;
use crate::sample::resolve::{Origin, Resolution};

/// One attribute at least one person was sampled for, and where its figures come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SampledSource {
    /// The attribute.
    pub attribute: QualifiedId,
    /// The source its distribution cites, or `authored`.
    pub source: String,
    /// That source's status; `authored` for the reserved source `authored`.
    pub status: SourceStatus,
    /// The distribution's own `verify` mark, if any.
    pub verify: Option<String>,
    /// How many people were sampled for it, counting those who arrive later and are not fixed for it.
    pub people: usize,
}

impl SampledSource {
    /// Whether its figures still need verifying: the source's status says so, or the distribution carries a
    /// `verify` mark. An authored convention is never flagged (step-30 Q-S30-5).
    pub fn is_unverified(&self) -> bool {
        self.status == SourceStatus::Verify || self.verify.is_some()
    }
}

/// Every attribute `resolution` sampled somebody for from `profile`, in id order. `later` holds the people
/// who arrive after genesis, each with the values already fixed for them: what is not fixed will be drawn.
pub fn sampled_sources<'f>(
    profile: &Profile,
    resolution: &Resolution,
    later: impl IntoIterator<Item = &'f Fixed>,
) -> Vec<SampledSource> {
    let mut people: BTreeMap<&QualifiedId, usize> = BTreeMap::new();
    for values in resolution.people.values() {
        for (id, (_, origin)) in values {
            if matches!(origin, Origin::Sampled { .. }) {
                *people.entry(id).or_default() += 1;
            }
        }
    }
    for fixed in later {
        for id in profile.distributions.keys() {
            if !fixed.values.contains_key(id) {
                *people.entry(id).or_default() += 1;
            }
        }
    }
    people
        .into_iter()
        .filter_map(|(id, people)| {
            let distribution = profile.distributions.get(id)?;
            Some(SampledSource {
                attribute: id.clone(),
                source: distribution.source.clone(),
                status: profile
                    .sources
                    .get(&distribution.source)
                    .map_or(SourceStatus::Authored, |source| source.status),
                verify: distribution.verify.clone(),
                people,
            })
        })
        .collect()
}
