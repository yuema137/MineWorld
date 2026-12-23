//! Where a world's sampled attributes come from: the run report's `sources` lines and
//! `mineworld attributes check --strict-sources` (`docs/MODULE_SPEC.md` §4.1; red team on #860, N5).
//!
//! ```text
//! sources    sampled 4 attribute(s): 0 read, 0 authored, 4 unverified
//! sources    unverified traits-mbti.ei: mbti-manual-1998 (2 people): share E 49.3 %, …
//! ```
//!
//! A world that samples nothing prints nothing. A figure marked `verify` never refuses a run: the report
//! names it, and a confirmatory analysis reads the report.

use mineworld_attributes_model::AttributesContext;
use mineworld_attributes_model::profile::SourceStatus;
use mineworld_attributes_model::sample::{SampledSource, sampled_sources};
use mineworld_worldpack::{Capability, WorldPack};

use crate::attributes_resolve::resolved_people;

/// Every attribute somebody in the world is sampled for, with its source; empty when the world has no
/// attributes, no profile, or everybody's values are fixed.
pub fn sampled(pack: &WorldPack) -> Result<Vec<SampledSource>, String> {
    let Some(context) = pack
        .context(Capability::Attributes)
        .and_then(|context| context.as_any().downcast_ref::<AttributesContext>())
    else {
        return Ok(Vec::new());
    };
    let Some(profile) = context
        .population
        .as_ref()
        .and_then(|population| population.profile.as_ref())
    else {
        return Ok(Vec::new());
    };
    let resolution = resolved_people(pack, context, None)?;
    let later = context
        .newcomers
        .iter()
        .flat_map(|newcomers| newcomers.deferred.values());
    Ok(sampled_sources(profile, &resolution, later))
}

/// One unverified source, worded: the attribute, its source, how many people it drew, how many are pinned without
/// saying where their value came from, and the mark.
fn unverified(source: &SampledSource) -> String {
    let mark = source
        .verify
        .as_ref()
        .map_or_else(String::new, |mark| format!(": {mark}"));
    let pinned = match source.pinned {
        0 => String::new(),
        pinned => format!(", {pinned} pinned, provenance unknown"),
    };
    format!(
        "unverified {}: {} ({} people{pinned}){mark}",
        source.attribute, source.source, source.people
    )
}

/// The run report's lines: the counts by status, then one line per unverified source.
pub fn report_lines(sources: &[SampledSource]) -> Vec<String> {
    if sources.is_empty() {
        return Vec::new();
    }
    let count = |status: SourceStatus| {
        sources
            .iter()
            .filter(|source| !source.is_unverified() && source.status == status)
            .count()
    };
    let flagged: Vec<String> = sources
        .iter()
        .filter(|source| source.is_unverified())
        .map(unverified)
        .collect();
    let mut lines = vec![format!(
        "sampled {} attribute(s): {} read, {} authored, {} unverified",
        sources.len(),
        count(SourceStatus::Read),
        count(SourceStatus::Authored),
        flagged.len()
    )];
    lines.extend(flagged);
    lines
}

/// `--strict-sources`: refuses a world that samples anybody from a source still to be verified, or pins anybody
/// (origin `locked`) for an attribute such a source describes, naming each.
pub fn strict(pack: &WorldPack) -> Result<(), String> {
    let flagged: Vec<String> = sampled(pack)?
        .iter()
        .filter(|source| source.is_unverified())
        .map(|source| format!("[mineworld] {}", unverified(source)))
        .collect();
    if flagged.is_empty() {
        Ok(())
    } else {
        Err(flagged.join("\n"))
    }
}
