//! `mineworld biography` — a Person's objective biography, derived from a save's fact log
//! (`docs/DECISIONS.md` `ARC-29`, `docs/CORE_CONCEPTS.md` §5.2).
//!
//! Reads the save's manifest and fact table and the World Pack: it never resumes the world, never
//! reads the journal and never writes a row. The biography is not stored anywhere — every invocation
//! regenerates it from the log, which is what makes it a projection rather than a second account.
//!
//! ```text
//! selection   the Person is among the fact's subjects or participants
//!             and, when the fact's owner has a section the save's genesis configured, that
//!             section's biography for the fact's roles (ARC-65); otherwise its event type is one
//!             the composition declares biographical (ARC-29) — the SDK's
//!             interactions::biography::selected decides
//! entry       { at, event id, event type, place, counterparts } — envelope fields; the counterparts are the
//!             fact's subjects and participants, then whomever the pack that owns the fact says it also
//!             concerns (SystemPack::also_concerns), which selects nothing
//! ```
//!
//! It names no event type of its own: the biographical set is each installed pack's own declaration
//! (its `SystemPack::BIOGRAPHICAL`), aggregated by the World Pack catalog, so a new pack adds no code
//! here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use mineworld_contracts::{
    EntityId, EntityKey, EntityType, EventEnvelope, EventTypeId, SystemId, WorldTime,
};
use mineworld_kernel::SystemDeclaration;
use mineworld_persistence::{
    Durability, Manifest, PersistError, PersistenceBackend, SqliteBackend, WorldRevision, format,
};
use mineworld_worldpack::{Capability, PackRoots, WorldPack, interactions};
use serde_json::json;

use crate::described;

const DAY: i64 = 86_400;

fn damaged(error: PersistError) -> String {
    format!("[mineworld] {error}")
}

/// What `biography` was asked.
pub struct BiographyRequest<'a> {
    pub world: &'a Path,
    pub save: &'a Path,
    pub person: &'a EntityKey,
    pub json: bool,
    /// Where the world's requirements are resolved (`ARC-54`).
    pub roots: &'a PackRoots,
}

/// Prints `person`'s biography from the save.
pub fn biography(request: &BiographyRequest<'_>) -> Result<(), String> {
    let pack = WorldPack::read_with(request.world, request.roots).map_err(described)?;
    if !SqliteBackend::exists(request.save) {
        return Err(format!(
            "[mineworld] {} holds no save (no {})",
            request.save.display(),
            SqliteBackend::file(request.save).display()
        ));
    }
    let backend = SqliteBackend::open(request.save, Durability::ProcessCrash).map_err(damaged)?;
    let manifest_row = backend.manifest().map_err(damaged)?;
    format::check_format(manifest_row.format).map_err(damaged)?;
    let manifest: Manifest = format::decode(&manifest_row.body, "manifest").map_err(damaged)?;
    if manifest.pack != pack.id() {
        return Err(format!(
            "[mineworld] the save in {} is a world of '{}', not of '{}'",
            request.save.display(),
            manifest.pack,
            pack.id()
        ));
    }
    let selected = biographical(&manifest)?;

    let loaded = pack.load(WorldTime::EPOCH).map_err(described)?;
    let keys: BTreeMap<EntityId, &EntityKey> =
        loaded.ids().iter().map(|(key, id)| (*id, key)).collect();
    let person = loaded
        .id(request.person)
        .filter(|id| {
            loaded
                .world()
                .read()
                .entity(*id)
                .is_some_and(|entity| entity.entity_type() == EntityType::Person)
        })
        .ok_or_else(|| {
            format!(
                "[mineworld] '{}' is not a person of {}",
                request.person,
                pack.id()
            )
        })?;

    let configured = configured(&backend, &manifest, &loaded)?;
    // One streamed pass over the log (`ARC-89`, `F-S24-1`): the person's entries are kept, and the
    // display names come from the save's own `named` facts, through naming's projection of them one
    // fact at a time — so this command still decodes no pack's payload itself (ARC-31). A world without
    // naming names nobody.
    let keep = |fact: &EventEnvelope| {
        interactions::biography::selected(fact, person, &selected, &configured)
    };
    let mut entries: Vec<EventEnvelope> = Vec::new();
    let mut names = BTreeMap::new();
    let mut facts: usize = 0;
    for row in backend.facts_after(None).map_err(damaged)? {
        let fact: EventEnvelope =
            format::decode(&row.map_err(damaged)?.bytes, "fact").map_err(damaged)?;
        facts += 1;
        names.extend(mineworld_naming::names_in(std::slice::from_ref(&fact)));
        if keep(&fact) {
            entries.push(fact);
        }
    }
    let display = |id: EntityId| names.get(&id).map(|name| name.as_str().to_owned());
    let name = |id: EntityId| {
        keys.get(&id)
            .map_or_else(|| format!("entity {}", id.raw()), ToString::to_string)
    };
    let named = |id: EntityId| match display(id) {
        Some(display) => format!("{} \"{display}\"", name(id)),
        None => name(id),
    };
    if !request.json {
        let types: Vec<&str> = selected.iter().map(EventTypeId::as_str).collect();
        println!(
            "biography  {} (entity {}) in {}: {} entries from {} facts; biographical: {}",
            named(person),
            person.raw(),
            pack.id(),
            entries.len(),
            facts,
            types.join(", "),
        );
    }
    let composition: Vec<&SystemDeclaration> = manifest
        .composition
        .iter()
        .map(|installed| &installed.declaration)
        .collect();
    for fact in &entries {
        let place = fact.place().map(|place| name(place.entity_id()));
        let concerned = owner(&composition, fact)
            .and_then(Capability::resolve)
            .map_or_else(|| Ok(Vec::new()), |pack| pack.also_concerns(fact))
            .map_err(|error| {
                format!(
                    "[mineworld] fact #{} ({}) does not say whom it concerns: {error}",
                    fact.id().raw(),
                    fact.event_type()
                )
            })?;
        let met = counterparts(fact, person, &concerned);
        if request.json {
            let others: Vec<String> = met.iter().copied().map(name).collect();
            let their_names: Vec<Option<String>> = met.iter().copied().map(display).collect();
            println!(
                "{}",
                json!({
                    "at": fact.at().seconds(),
                    "event_id": fact.id().raw(),
                    "event_type": fact.event_type().as_str(),
                    "place": place,
                    "counterparts": others,
                    "name": display(person),
                    "counterpart_names": their_names,
                })
            );
        } else {
            let others: Vec<String> = met.iter().copied().map(named).collect();
            let at = fact.at().seconds();
            println!(
                "  t{at:<10} day {:<4} {}  #{:<8} {:<24} at {:<10} with {}",
                at / DAY + 1,
                clock(at),
                fact.id().raw(),
                fact.event_type().as_str(),
                place.unwrap_or_else(|| "-".to_owned()),
                if others.is_empty() {
                    "-".to_owned()
                } else {
                    others.join(", ")
                },
            );
        }
    }
    Ok(())
}

/// The event types the save's composition declares biographical; a system this build does not
/// provide is refused by name rather than skipped, since skipping it would drop its part of a life.
fn biographical(manifest: &Manifest) -> Result<BTreeSet<EventTypeId>, String> {
    let mut selected = BTreeSet::new();
    for installed in &manifest.composition {
        let system = installed.declaration.system();
        let capability = Capability::resolve(system).ok_or_else(|| {
            format!("[mineworld] the save's world installs '{system}', which this build does not provide")
        })?;
        selected.extend(capability.biographical().iter().cloned());
    }
    Ok(selected)
}

/// What the save says about its world's configured sections (`ARC-65` item 4): for each composed
/// capability with a section, the genesis fact it was configured by, read into the table the
/// selection asks; and each entity's key, type and tags — from the World Pack this command already
/// reads for keys and names, since tags are fixed at genesis (`A-1`). With no configured section the
/// selection is `ARC-29` exactly.
fn configured(
    backend: &SqliteBackend,
    manifest: &Manifest,
    loaded: &mineworld_worldpack::LoadedWorld,
) -> Result<interactions::Configured, String> {
    let genesis: Vec<EventEnvelope> = backend
        .facts_of(WorldRevision::GENESIS)
        .map_err(damaged)?
        .iter()
        .map(|fact| format::decode(&fact.bytes, "fact"))
        .collect::<Result<_, _>>()
        .map_err(damaged)?;
    let read = loaded.world().read();
    let entities = read
        .entities()
        .map(|entity| {
            (
                entity.id(),
                interactions::Known {
                    key: entity.key().clone(),
                    entity_type: entity.entity_type(),
                    tags: entity.tags().clone(),
                },
            )
        })
        .collect();
    let mut configured = interactions::Configured::none().with_entities(entities);
    for installed in &manifest.composition {
        let Some(section) = Capability::resolve(installed.declaration.system())
            .and_then(Capability::interaction_section)
        else {
            continue;
        };
        if let Some(fact) = genesis
            .iter()
            .find(|fact| *fact.event_type() == section.configured)
        {
            let table = (section.consequences)(fact.payload().payload()).map_err(|error| {
                format!("[mineworld] the save's {}: {error}", section.configured)
            })?;
            configured = configured.with_section(section.facts, &table);
        }
    }
    Ok(configured)
}

/// The installed pack whose vocabulary `fact` is stated in: its emitter's, or the one its emitter says it speaks
/// for. The same rule words a fact. Nobody when that pack is not in the composition.
fn owner<'a>(composition: &[&'a SystemDeclaration], fact: &EventEnvelope) -> Option<&'a SystemId> {
    let find = |system: &SystemId| composition.iter().find(|pack| pack.system() == system);
    let emitter = find(fact.provenance().emitted_by())?;
    find(emitter.speaks_for(fact.event_type())).map(|pack| pack.system())
}

/// Everybody else the fact names, each once: its subjects, its participants, then those its owner says it also
/// concerns.
fn counterparts(fact: &EventEnvelope, person: EntityId, concerned: &[EntityId]) -> Vec<EntityId> {
    let mut others: Vec<EntityId> = Vec::new();
    for entity in fact
        .subjects()
        .iter()
        .chain(fact.participants())
        .chain(concerned)
    {
        if *entity != person && !others.contains(entity) {
            others.push(*entity);
        }
    }
    others
}

/// `hh:mm:ss` of a day.
fn clock(seconds: i64) -> String {
    let of_day = seconds.rem_euclid(DAY);
    format!(
        "{:02}:{:02}:{:02}",
        of_day / 3_600,
        of_day % 3_600 / 60,
        of_day % 60
    )
}

#[cfg(test)]
mod tests {
    use mineworld_contracts::{
        Causation, Event, EventEnvelope, EventId, EventRecord, EventSchemaVersion, EventTypeId,
        Provenance, Visibility, WorldTime,
    };

    use serde::{Deserialize, Serialize};

    use serde_json::json;

    use super::{EntityId, SystemDeclaration, SystemId, counterparts, owner};

    #[derive(Serialize, Deserialize)]
    struct Witnessed;

    impl Event for Witnessed {
        const EVENT_TYPE: EventTypeId = EventTypeId::from_static("witnessed");
        const OWNER: SystemId = SystemId::from_static("harbour-office");
        const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
    }

    fn declares(system: &str, borrows: bool) -> SystemDeclaration {
        serde_json::from_value(json!({
            "system": system, "version": 1, "depends_on": [], "owns": [], "provides": [],
            "emits": ["witnessed"], "subscribes": [],
            "emits_owned_by_others": if borrows { json!([["witnessed", "harbour-office"]]) } else { json!([]) },
        }))
        .expect("a declaration")
    }

    /// A pack that states a fact in another's vocabulary is not its owner, wherever it stands in the composition.
    #[test]
    fn a_fact_belongs_to_the_pack_whose_words_it_is_stated_in() {
        let (pilot, office) = (
            declares("pilot-boat", true),
            declares("harbour-office", false),
        );
        let stated_by = |system: &'static str| {
            EventEnvelope::new(
                EventId::from_raw(1),
                WorldTime::EPOCH,
                EventRecord::new::<Witnessed>(Vec::new()),
                Causation::WorldGenesis,
                Visibility::Participants,
                Provenance::new(SystemId::from_static(system)),
            )
        };
        for system in ["pilot-boat", "harbour-office"] {
            let fact = stated_by(system);
            assert_eq!(owner(&[&pilot, &office], &fact), Some(&Witnessed::OWNER));
            assert_eq!(owner(&[&office, &pilot], &fact), Some(&Witnessed::OWNER));
            assert_eq!(owner(&[&pilot], &fact), None, "only a borrower is there");
        }
    }

    /// Whatever pack owns the fact: those it adds come after the envelope's, in its order, each once.
    #[test]
    fn those_the_owner_names_come_last_in_its_order_and_once() {
        let id = EntityId::from_raw;
        let fact = EventEnvelope::new(
            EventId::from_raw(1),
            WorldTime::EPOCH,
            EventRecord::new::<Witnessed>(Vec::new()),
            Causation::WorldGenesis,
            Visibility::Participants,
            Provenance::new(Witnessed::OWNER),
        )
        .about(vec![id(4), id(2)]);
        assert_eq!(
            counterparts(&fact, id(4), &[id(9), id(2), id(4), id(7)]),
            [id(2), id(9), id(7)]
        );
        assert_eq!(counterparts(&fact, id(4), &[]), [id(2)]);
    }
}
