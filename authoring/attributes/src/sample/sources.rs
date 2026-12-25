//! Which sources a resolved cast was actually drawn from (`MODULE_SPEC.md` §4.1 "Population profiles"; red
//! team on #860, N5): a profile's `verify` figure matters only where a person was sampled from it, so a
//! confirmatory run is judged on this list, never on what the profile merely contains.
//!
//! A lock entry of origin `locked` does not say whether its value was drawn (`attributes lock` without a value
//! pins the drawn one), so under an unverified distribution it counts too: pinning verifies nothing (red team on
//! #871, B2). An authored value and a `ruled` entry are decisions about the person, and never count.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::id::QualifiedId;
use crate::profile::{Profile, SourceStatus};
use crate::sample::newcomer::{Fixed, FixedBy};
use crate::sample::resolve::{Origin, Resolution};

/// One attribute at least one person was sampled for, or is pinned for under an unverified distribution, and where
/// its figures come from.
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
    /// How many people a `locked` entry pins for it. Counted only where the distribution is unverified; 0 elsewhere.
    pub pinned: usize,
}

impl SampledSource {
    /// Whether its figures still need verifying: the source's status says so, or the distribution carries a
    /// `verify` mark. An authored convention is never flagged (step-30 Q-S30-5).
    pub fn is_unverified(&self) -> bool {
        self.status == SourceStatus::Verify || self.verify.is_some()
    }
}

/// Every attribute `resolution` sampled somebody for from `profile`, in id order. `later` holds the people
/// who arrive after genesis, each with the values already fixed for them: what is not fixed will be drawn. An
/// attribute nobody is sampled for is listed too when somebody is pinned for it and its distribution is unverified.
pub fn sampled_sources<'f>(
    profile: &Profile,
    resolution: &Resolution,
    later: impl IntoIterator<Item = &'f Fixed>,
) -> Vec<SampledSource> {
    // Per attribute: how many are sampled, how many pinned.
    let mut people: BTreeMap<&QualifiedId, (usize, usize)> = BTreeMap::new();
    for values in resolution.people.values() {
        for (id, (_, origin)) in values {
            match origin {
                Origin::Sampled { .. } => people.entry(id).or_default().0 += 1,
                Origin::Locked => people.entry(id).or_default().1 += 1,
                Origin::Authored | Origin::Ruled | Origin::Role | Origin::Default => {}
            }
        }
    }
    for fixed in later {
        for id in profile.distributions.keys() {
            match fixed.values.get(id) {
                None => people.entry(id).or_default().0 += 1,
                Some((_, FixedBy::Locked)) => people.entry(id).or_default().1 += 1,
                Some((_, FixedBy::Authored | FixedBy::Ruled)) => {}
            }
        }
    }
    people
        .into_iter()
        .filter_map(|(id, (people, pinned))| {
            let distribution = profile.distributions.get(id)?;
            let mut source = SampledSource {
                attribute: id.clone(),
                source: distribution.source.clone(),
                status: profile
                    .sources
                    .get(&distribution.source)
                    .map_or(SourceStatus::Authored, |source| source.status),
                verify: distribution.verify.clone(),
                people,
                pinned,
            };
            if !source.is_unverified() {
                source.pinned = 0;
            }
            (source.people + source.pinned > 0).then_some(source)
        })
        .collect()
}
