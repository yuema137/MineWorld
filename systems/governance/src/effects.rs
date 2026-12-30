//! What a ballot would change, in the words of the pack whose rule changes (PR BT-a, `docs/DECISIONS.md` `ARC-412`).
//!
//! `governance` decides whether a ballot shows effects (`show_effects`), to whom and when. It does not know what a
//! provision changes: each pack whose section may name a provision with `while:` answers for its own rules through
//! [`ProvisionEffects`], an extension catalog (`ARC-62`). So `governance` still depends on no System.
//!
//! The lines are information, never advice: they say what changes, not how to vote.

use std::sync::OnceLock;

use mineworld_contracts::{SystemId, Wording};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;

use crate::ids::{Change, ProvisionId};

/// What a pack's rules would change if a provision were enacted or repealed. Pure: reads the world, states nothing.
pub trait ProvisionEffects: Send + Sync {
    /// The pack that answers: the catalog's key.
    fn effects_of(&self) -> SystemId;

    /// `None` when this pack's section does not name `provision`, or the pack is not in this world.
    fn effects(
        &self,
        world: &WorldRead<'_>,
        provision: &ProvisionId,
        change: Change,
    ) -> Option<Effects>;
}

/// One pack's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effects {
    /// Complete lines, in the order they are read.
    pub lines: Vec<Wording>,
    /// False when the provision also changes something of this pack's that no line describes.
    pub complete: bool,
}

impl Effects {
    /// The answer of a pack that is tied to the provision and has no words for what it changes.
    pub const fn undescribed() -> Self {
        Self {
            lines: Vec::new(),
            complete: false,
        }
    }
}

/// The build's answering packs, sorted by id: written once per process, by [`register_effects`].
static CATALOG: OnceLock<Vec<Box<dyn ProvisionEffects>>> = OnceLock::new();

fn ids(effects: &[Box<dyn ProvisionEffects>]) -> Vec<SystemId> {
    effects.iter().map(|pack| pack.effects_of()).collect()
}

/// Registers the packs that answer a provision: once per process, before any world is assembled. The same list again
/// does nothing.
///
/// # Panics
///
/// When the list names one pack twice, and when a different list was registered before, naming both (`ARC-62`).
pub fn register_effects(mut effects: Vec<Box<dyn ProvisionEffects>>) {
    effects.sort_by_key(|pack| pack.effects_of());
    let offered = ids(&effects);
    if let Some(pair) = offered.windows(2).find(|pair| pair[0] == pair[1]) {
        panic!(
            "register_effects was given two answers for '{}': a build has one per system (DECISIONS.md ARC-62)",
            pair[0]
        );
    }
    let mut pending = Some(effects);
    let registered = CATALOG.get_or_init(|| pending.take().unwrap_or_default());
    if pending.is_none() {
        return;
    }
    let current = ids(registered);
    assert!(
        current == offered,
        "register_effects was called with {offered:?}, but this process already registered {current:?}: one build \
         has one catalog of provision effects (DECISIONS.md ARC-62)"
    );
}

/// The ids of the registered packs, in the order they are asked; [`None`] until something registers.
pub fn registered_effects() -> Option<Vec<SystemId>> {
    CATALOG.get().map(|effects| ids(effects))
}

/// What a voter reads about `change` to `provision`: every tied pack's lines, then what nobody described.
pub(crate) fn lines(
    world: &WorldRead<'_>,
    provision: &ProvisionId,
    change: Change,
) -> Vec<Wording> {
    // A host that registered no catalog cannot say that no rule is tied to the provision.
    let Some(catalog) = CATALOG.get() else {
        return assembled(vec![Effects::undescribed()]);
    };
    assembled(
        catalog
            .iter()
            .filter_map(|pack| pack.effects(world, provision, change))
            .collect(),
    )
}

/// The answers put together, with governance's own closing sentence where one is due.
fn assembled(answers: Vec<Effects>) -> Vec<Wording> {
    if answers.is_empty() {
        return plain("No rule in this world is tied to it.");
    }
    let complete = answers
        .iter()
        .all(|answer| answer.complete && !answer.lines.is_empty());
    let mut lines: Vec<Wording> = answers
        .into_iter()
        .flat_map(|answer| answer.lines)
        .collect();
    if !complete {
        lines.extend(plain(if lines.is_empty() {
            "It changes rules that are not described here."
        } else {
            "It also changes rules that are not described here."
        }));
    }
    lines
}

fn plain(text: &str) -> Vec<Wording> {
    words(text, Vec::new()).into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str) -> Wording {
        Wording::new(text, Vec::new()).expect("a line")
    }

    fn texts(answers: Vec<Effects>) -> Vec<String> {
        assembled(answers)
            .iter()
            .map(|line| line.text().to_owned())
            .collect()
    }

    /// Every closing sentence, as exact text.
    #[test]
    fn what_nobody_described_is_said() {
        let told = |complete| Effects {
            lines: vec![line("If it passes, tea is free.")],
            complete,
        };
        assert_eq!(texts(vec![]), ["No rule in this world is tied to it."]);
        assert_eq!(texts(vec![told(true)]), ["If it passes, tea is free."]);
        assert_eq!(
            texts(vec![told(false)]),
            [
                "If it passes, tea is free.",
                "It also changes rules that are not described here."
            ]
        );
        assert_eq!(
            texts(vec![Effects::undescribed()]),
            ["It changes rules that are not described here."]
        );
        assert_eq!(
            texts(vec![Effects::undescribed(), told(true)]),
            [
                "If it passes, tea is free.",
                "It also changes rules that are not described here."
            ]
        );
    }

    /// A pack that claims to have described everything and said nothing has described nothing.
    #[test]
    fn an_empty_answer_is_not_complete() {
        assert_eq!(
            texts(vec![Effects {
                lines: Vec::new(),
                complete: true
            }]),
            ["It changes rules that are not described here."]
        );
    }
}
