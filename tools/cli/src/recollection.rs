//! `mineworld recollection`: what a Person held in memory at an instant gone by, from a save
//! (`docs/DECISIONS.md` `ARC-405`, `docs/MODULE_SPEC.md` §8.1).
//!
//! The rows are world state, so they are found by re-executing the save up to the instant
//! ([`replay_until`]), with `mineworld replay`'s comparison of every revision on the way. The save is
//! read and never written.
//!
//! ```text
//! default       <subject> <slot> [<key>] = <value>  day <n>  days=<n>  facts=<first>,<newest>
//! --forgotten   the same, for what the Person had held by then and holds no more
//! --json        one object per Person: { person, at, rows, forgotten, observation }
//! ```
//!
//! `observation` is what the Person perceived at that instant, their rows with their owners' words
//! included: what a measuring tool builds a prompt section from without running a model.

use std::collections::BTreeMap;
use std::path::PathBuf;

use mineworld_contracts::{EntityId, EntityKey, EntityType, WorldTime};
use mineworld_kernel::World;
use mineworld_persistence::{Durability, SqliteBackend, replay_until};
use mineworld_presence::lesson::{Referent, SlotId};
use mineworld_recollection::{Row, rows_of};
use mineworld_server::{Perception, PerceptionContext};
use mineworld_worldpack::WorldPack;
use serde_json::json;

use crate::perceive::PackPerception;
use crate::perceived::check_save;
use crate::{PackDirs, described};

const DAY: i64 = 86_400;

/// The arguments of `mineworld recollection`, declared here as `perceived`'s are.
#[derive(Debug, clap::Args)]
pub struct RecollectionArgs {
    /// The World Pack the save was created from (it names people by their keys).
    world: PathBuf,
    /// The save to read.
    #[arg(long, value_name = "DIR")]
    save: PathBuf,
    /// The Person, by authoring key, such as alice; may be repeated.
    #[arg(long, value_name = "KEY", required = true, value_parser = crate::seat)]
    person: Vec<EntityKey>,
    /// The world time to look at, in seconds. An instant after the save's last is refused.
    #[arg(long, value_name = "SECONDS", allow_negative_numbers = true)]
    at: i64,
    /// What they had held by then and hold no more, instead of what they hold.
    #[arg(long, conflicts_with = "json")]
    forgotten: bool,
    /// One JSON object per Person: rows, forgotten rows, and what they perceived at that instant.
    #[arg(long)]
    json: bool,
    /// Lines "key seconds", ascending by seconds: what each perceived when the world first stood there.
    #[arg(long, value_name = "FILE")]
    pages: Option<PathBuf>,
    #[command(flatten)]
    packs: PackDirs,
}

/// What a row is found by, owned.
type Place = (Referent, SlotId, Option<Referent>);

fn place(row: &Row) -> Place {
    (
        row.subject().clone(),
        row.slot().clone(),
        row.key().cloned(),
    )
}

/// Prints what each Person held at `--at`.
pub fn recollection(args: RecollectionArgs) -> Result<(), String> {
    let roots = args.packs.roots()?;
    let pack = WorldPack::read_with(&args.world, &roots).map_err(described)?;
    check_save(&args.save, pack.id())?;
    let at = WorldTime::from_seconds(args.at);

    let loaded = pack.load(WorldTime::EPOCH).map_err(described)?;
    let people = people(
        &loaded.world().read(),
        loaded.ids(),
        &args.person,
        pack.id(),
    )?;
    let keys: BTreeMap<EntityId, &EntityKey> =
        loaded.ids().iter().map(|(key, id)| (*id, key)).collect();

    let failed = |error| format!("[mineworld] {error}");
    let backend = SqliteBackend::open(&args.save, Durability::ProcessCrash).map_err(failed)?;
    let genesis = crate::saved_genesis(&backend).map_err(failed)?;
    pack.check_configuration(&genesis).map_err(described)?;
    let composed = pack.compose().map_err(described)?;

    if let Some(file) = &args.pages {
        let text = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
        let mut asked = text
            .lines()
            .map(|line| line.split_once(' ').expect("key seconds"))
            .map(|(key, at)| (key.to_owned(), at.parse::<i64>().expect("seconds"), false))
            .collect::<Vec<_>>();
        let ids = loaded.ids();
        let perception = PackPerception::new(composed.providers, composed.wordings);
        replay_until(&backend, composed.world, at, |world| {
            let now = world.now();
            // Every state of the second asked for; when there is none, the first one after it.
            asked.retain(|(_, wanted, printed)| !(*printed && *wanted < now.seconds()));
            for (key, wanted, printed) in asked.iter_mut().take_while(|(_, wanted, _)| *wanted <= now.seconds()) {
                *printed = true;
                let person = ids[&EntityKey::new(key.as_str()).expect("a key")];
                let context = PerceptionContext::new(world, person, now, &[]);
                let seen = perception.observe(&context);
                println!("{}", json!({ "person": key, "wanted": wanted, "at": now.seconds(), "observation": seen }));
            }
        })
        .map_err(failed)?;
        return Ok(());
    }

    // Every row a Person was ever seen to hold, as it last stood. A row learned and dropped within one
    // revision is not seen here; its `recollection-dropped` fact names it.
    let mut ever: BTreeMap<EntityId, BTreeMap<Place, Row>> = BTreeMap::new();
    let world = replay_until(&backend, composed.world, at, |world| {
        for (_, person) in &people {
            note(world, *person, ever.entry(*person).or_default());
        }
    })
    .map_err(failed)?;

    let perception = PackPerception::new(composed.providers, composed.wordings);
    for (key, person) in &people {
        let held = rows_of(&world.read(), *person);
        let gone: Vec<&Row> = ever[person]
            .iter()
            .filter(|(at, _)| !held.iter().any(|row| place(row) == **at))
            .map(|(_, row)| row)
            .collect();
        if args.json {
            let context = PerceptionContext::new(&world, *person, at, &[]);
            println!(
                "{}",
                json!({
                    "person": key.as_str(),
                    "at": args.at,
                    "rows": held,
                    "forgotten": gone,
                    "observation": perception.observe(&context),
                })
            );
            continue;
        }
        let shown: Vec<&Row> = if args.forgotten {
            gone
        } else {
            held.iter().collect()
        };
        let what = if args.forgotten { "forgotten" } else { "held" };
        println!("{key}: {} row(s) {what} at {}", shown.len(), args.at);
        for row in shown {
            println!("  {}", line(row, &keys));
        }
    }
    Ok(())
}

fn people(
    world: &mineworld_kernel::WorldRead<'_>,
    ids: &BTreeMap<EntityKey, EntityId>,
    asked: &[EntityKey],
    pack: &str,
) -> Result<Vec<(EntityKey, EntityId)>, String> {
    asked
        .iter()
        .map(|key| {
            ids.get(key)
                .copied()
                .filter(|id| {
                    world
                        .entity(*id)
                        .is_some_and(|entity| entity.entity_type() == EntityType::Person)
                })
                .map(|id| (key.clone(), id))
                .ok_or_else(|| format!("[mineworld] '{key}' is not a person of {pack}"))
        })
        .collect()
}

fn note(world: &World, person: EntityId, ever: &mut BTreeMap<Place, Row>) {
    for row in rows_of(&world.read(), person) {
        let at = place(row);
        if ever.get(&at) != Some(row) {
            ever.insert(at, row.clone());
        }
    }
}

fn line(row: &Row, keys: &BTreeMap<EntityId, &EntityKey>) -> String {
    let named = |referent: &Referent| match referent.entity().and_then(|id| keys.get(&id)) {
        Some(key) => key.to_string(),
        None => referent.to_string(),
    };
    let key = row
        .key()
        .map_or_else(String::new, |key| format!(" [{}]", named(key)));
    let [first, newest] = row.cites();
    let before = row.before().map_or_else(String::new, |before| {
        format!(
            "  before={} until day {}",
            before.value().encoded(),
            day(before.last_at())
        )
    });
    format!(
        "{} {}{key} = {}  day {}  days={}  facts={},{}{before}",
        named(row.subject()),
        row.slot(),
        row.value().encoded(),
        day(row.last_at()),
        row.days(),
        first.raw(),
        newest.raw(),
    )
}

/// The world day, counted from 1 as every reader of this tool's sisters counts it.
const fn day(at: WorldTime) -> i64 {
    at.seconds().div_euclid(DAY) + 1
}
