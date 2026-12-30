//! What this build's packs file in a world's records (`DECISIONS.md` `ARC-411`), on the real installed set. A subscription
//! by name cannot notice a misspelled kind, and only a list written here makes a reviewer see that one more internal
//! fact became public reading.

use mineworld_archive_filing::registered_filers;
use mineworld_installed_systems::{AVAILABLE, Capability};
use mineworld_kernel::SystemDeclaration;

/// The kinds of system-internal fact that this build states for the record.
const FOR_THE_RECORD: [&str; 1] = ["governance-configured"];

fn declaration(system: &mineworld_contracts::SystemId) -> SystemDeclaration {
    let owner = AVAILABLE.into_iter().find(|pack| pack.id() == *system);
    owner.expect("a filer is an installed pack").declaration()
}

#[test]
fn a_filer_reads_its_own_packs_facts_and_says_which_internal_ones() {
    Capability::register_extensions();
    for filer in registered_filers() {
        let system = filer.system();
        let declared = declaration(&system);
        for kind in filer.kinds() {
            assert!(
                declared.emits_event(&kind),
                "'{system}' files '{kind}', which it never states"
            );
            assert_eq!(
                declared.internal().contains(&kind),
                filer.for_the_record().contains(&kind),
                "'{system}': '{kind}' is for the record exactly when it is internal"
            );
        }
    }
}

#[test]
fn the_internal_facts_stated_for_the_record_are_these() {
    Capability::register_extensions();
    let mut listed: Vec<String> = registered_filers()
        .iter()
        .flat_map(|filer| filer.for_the_record())
        .map(|kind| kind.to_string())
        .collect();
    listed.sort();
    assert_eq!(listed, FOR_THE_RECORD);
}

/// What an entry says is never learnt as if it were so: reading one teaches the archive's own slot, and no other pack
/// may teach from it.
#[test]
fn only_the_archive_teaches_from_an_entry_that_was_read() {
    Capability::register_extensions();
    let teaching: Vec<String> = mineworld_presence::registered_lessons()
        .iter()
        .filter(|provider| {
            provider
                .taught_by()
                .iter()
                .any(|kind| kind.as_str() == "entry-read")
        })
        .map(|provider| provider.lessons_of().to_string())
        .collect();
    assert_eq!(teaching, ["archive"]);
    let archive = mineworld_presence::LessonProvider::slots(&mineworld_archive::ArchiveSystem);
    let slots: Vec<&str> = archive.iter().map(|slot| slot.slot().as_str()).collect();
    assert_eq!(slots, ["archive.i-read"]);
}
