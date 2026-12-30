//! `mineworld perceived` — the facts a Person learned of, judged from a save's fact log by the one
//! audience rule (`docs/DECISIONS.md` `ARC-43`, `docs/MODULE_SPEC.md` §8.1).
//!
//! The offline half of what the server's `perceived` stream delivers live (`server/PROTOCOL.md` §5.8):
//! the same function, [`perceived_by`], over the same log, so a client's recorded stream and this
//! export agree fact for fact. It reads the save's manifest and fact table and the World Pack for the
//! authoring keys, and nothing else: it never resumes the world and never writes a row. The save is
//! opened, read and closed inside [`perceived`], so no handle outlives the command — on Windows an open
//! handle would keep the save directory from being removed or renamed.
//!
//! ```text
//! default   <event id> <at> <event type> place=<place key or -> caused_by=<cause>
//! --json    one PerceivedEvent per line, exactly as the server's perceived frame carries it
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use mineworld_contracts::{Causation, EntityId, EntityKey, EntityType, EventEnvelope, EventId};
use mineworld_persistence::{
    Durability, Manifest, PersistError, PersistenceBackend, SqliteBackend, format,
};
use mineworld_presence::audience::perceived_by;
use mineworld_server::{FactReader, PayloadForm, wire_fact};
use mineworld_worldpack::WorldPack;

use crate::history::with_saved_facts;
use crate::{PackDirs, described};

/// The arguments of `mineworld perceived`, parsed by `clap` (`DEP-11`) and declared here rather than
/// in `main.rs`, which holds only the variant that flattens them.
#[derive(Debug, clap::Args)]
pub struct PerceivedArgs {
    /// The World Pack the save was created from (it names people by their keys).
    world: PathBuf,
    /// The save to read.
    #[arg(long, value_name = "DIR")]
    save: PathBuf,
    /// The Person, by authoring key, such as alice.
    #[arg(long, value_name = "KEY", value_parser = crate::seat)]
    person: EntityKey,
    /// Only the facts after this event id: the cursor of the server's perceived stream.
    #[arg(long, value_name = "ID")]
    since: Option<u64>,
    /// One PerceivedEvent per line, in the server's wire form, instead of lines for reading.
    #[arg(long)]
    json: bool,
    /// Lines "key seconds", ascending by seconds: what each perceived when the world first stood there.
    #[arg(long, value_name = "FILE", requires = "at")]
    pages: Option<PathBuf>,
    /// The last instant asked for.
    #[arg(long)]
    at: Option<i64>,
    #[command(flatten)]
    packs: PackDirs,
}

fn damaged(error: PersistError) -> String {
    format!("[mineworld] {error}")
}

/// Prints what the Person perceived, from the save.
pub fn perceived(args: PerceivedArgs) -> Result<(), String> {
    let PerceivedArgs {
        world,
        save,
        person: who,
        since,
        json,
        pages: file,
        at,
        packs,
    } = args;
    let roots = packs.roots()?;
    let pack = WorldPack::read_with(&world, &roots).map_err(described)?;
    check_save(&save, pack.id())?;

    let loaded = pack
        .load(mineworld_contracts::WorldTime::EPOCH)
        .map_err(described)?;
    let keys: BTreeMap<EntityId, &EntityKey> =
        loaded.ids().iter().map(|(key, id)| (*id, key)).collect();
    let person = loaded
        .id(&who)
        .filter(|id| {
            loaded
                .world()
                .read()
                .entity(*id)
                .is_some_and(|entity| entity.entity_type() == EntityType::Person)
        })
        .ok_or_else(|| format!("[mineworld] '{}' is not a person of {}", who, pack.id()))?;

    if let (Some(file), Some(at)) = (&file, at) {
        return pages(&save, &pack, &loaded, file, at);
    }

    let since = since.map(EventId::from_raw);
    // Printed as the stream goes: one sealed block in memory at a time, whatever the save's age
    // (`ARC-89`, `F-S24-1`).
    with_saved_facts(&save, |facts| {
        print(perceived_by(facts, person, since), json, &keys)
    })
    .map_err(damaged)?
}

/// Prints each perceived fact, in the server's wire form or as a line for reading.
fn print(
    facts: impl Iterator<Item = EventEnvelope>,
    json: bool,
    keys: &BTreeMap<EntityId, &EntityKey>,
) -> Result<(), String> {
    let mut not_json = Vec::new();
    for fact in facts {
        let fact = &fact;
        if json {
            // Read back from a save, with no world as it was at the fact: unworded, as the server's backfill
            // is (`ARC-396`; the PR design's §15 D-1).
            let (event, form) = wire_fact(fact, FactReader::History).map_err(|error| {
                format!(
                    "[mineworld] fact {} cannot be written: {error}",
                    fact.id().raw()
                )
            })?;
            if form == PayloadForm::NotJson && !not_json.contains(fact.event_type()) {
                not_json.push(fact.event_type().clone());
                eprintln!(
                    "[mineworld] event type {} has a payload that is not JSON; written as null",
                    fact.event_type()
                );
            }
            let line = serde_json::to_string(&event).map_err(|error| {
                format!(
                    "[mineworld] fact {} cannot be written: {error}",
                    fact.id().raw()
                )
            })?;
            println!("{line}");
        } else {
            let place = fact
                .place()
                .map_or_else(|| "-".to_owned(), |place| name(keys, place.entity_id()));
            println!(
                "{} {} {} place={place} caused_by={}",
                fact.id().raw(),
                fact.at().seconds(),
                fact.event_type(),
                cause(fact.caused_by()),
            );
        }
    }
    Ok(())
}

/// Checks the save is one this code reads, of `pack`. The backend is dropped before this returns.
pub(crate) fn check_save(save: &Path, pack: &str) -> Result<(), String> {
    if !SqliteBackend::exists(save) {
        return Err(format!(
            "[mineworld] {} holds no save (no {})",
            save.display(),
            SqliteBackend::file(save).display()
        ));
    }
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(damaged)?;
    let manifest_row = backend.manifest().map_err(damaged)?;
    format::check_format(manifest_row.format).map_err(damaged)?;
    let manifest: Manifest = format::decode(&manifest_row.body, "manifest").map_err(damaged)?;
    if manifest.pack != pack {
        return Err(format!(
            "[mineworld] the save in {} is a world of '{}', not of '{pack}'",
            save.display(),
            manifest.pack,
        ));
    }
    drop(backend);
    Ok(())
}

fn name(keys: &BTreeMap<EntityId, &EntityKey>, id: EntityId) -> String {
    keys.get(&id)
        .map_or_else(|| format!("entity-{}", id.raw()), ToString::to_string)
}

/// A cause in one word, so a line splits on spaces.
fn cause(causation: &Causation) -> String {
    match causation {
        Causation::Action(action) => format!("action:{}", action.raw()),
        Causation::Process(process) => format!("process:{}", process.raw()),
        Causation::Event(event) => format!("event:{}", event.raw()),
        Causation::SystemTick { system } => format!("tick:{system}"),
        Causation::WorldGenesis => "genesis".to_owned(),
    }
}

fn pages(
    save: &Path,
    pack: &WorldPack,
    loaded: &mineworld_worldpack::LoadedWorld,
    file: &Path,
    at: i64,
) -> Result<(), String> {
    use mineworld_server::Perception as _;
    let backend = SqliteBackend::open(save, Durability::ProcessCrash).map_err(damaged)?;
    let genesis = crate::serve::saved_genesis(&backend).map_err(damaged)?;
    pack.check_configuration(&genesis).map_err(described)?;
    let composed = pack.compose().map_err(described)?;
    let text = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
    let mut asked = text
        .lines()
        .map(|line| line.split_once(' ').expect("key seconds"))
        .map(|(key, at)| (key.to_owned(), at.parse::<i64>().expect("seconds"), false))
        .collect::<Vec<_>>();
    let perception = crate::perceive::PackPerception::new(composed.providers, composed.wordings);
    let until = mineworld_contracts::WorldTime::from_seconds(at);
    mineworld_persistence::replay_until(&backend, composed.world, until, |world| {
        let now = world.now();
            // Every state of the second asked for; when there is none, the first one after it.
            asked.retain(|(_, wanted, printed)| !(*printed && *wanted < now.seconds()));
            for (key, wanted, printed) in asked.iter_mut().take_while(|(_, wanted, _)| *wanted <= now.seconds()) {
                *printed = true;
            let person = loaded
                .id(&EntityKey::new(key.as_str()).expect("a key"))
                .expect("a person");
            let context = mineworld_server::PerceptionContext::new(world, person, now, &[]);
            let seen = perception.observe(&context);
            println!(
                "{}",
                serde_json::json!({ "person": key, "wanted": wanted, "at": now.seconds(), "observation": seen })
            );
        }
    })
    .map_err(damaged)?;
    Ok(())
}
