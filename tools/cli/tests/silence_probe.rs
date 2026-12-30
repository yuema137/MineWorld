//! One-off measurement for #740; never merged.
mod headless;
mod social;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use headless::{BINARY, Tables, fresh, stderr};
use mineworld_contracts::EntityId;
use mineworld_conversation::{ConversationEnded, Spoke};
use mineworld_relationships::BecameAcquainted;

fn measure(world: &Path, seed: u64, days: u64) -> String {
    let name = world.file_name().unwrap().to_str().unwrap().to_owned();
    let save = fresh(&format!("probe-{name}-{seed}"));
    let output = Command::new(BINARY)
        .args(["run", world.to_str().unwrap(), "--headless", "--seed", &seed.to_string()])
        .args(["--packs", concat!(env!("CARGO_MANIFEST_DIR"), "/../../presentation/mineworld-default")])
        .args(["--packs", concat!(env!("CARGO_MANIFEST_DIR"), "/../../entities")])
        .args(["--days", &days.to_string(), "--save", save.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    // Who would have answered whom, had there been anything left to tell: `SILENT <me> <speaker> <at>`.
    let mut silent: BTreeMap<(String, String), Vec<i64>> = BTreeMap::new();
    for line in stderr(&output).lines() {
        let parts: Vec<&str> = line.split(' ').collect();
        if let ["SILENT", me, speaker, at] = parts[..] {
            silent
                .entry((me.into(), speaker.into()))
                .or_default()
                .push(at.parse().unwrap());
        }
    }
    let facts = social::facts_of(&Tables::read(&save));
    let mut lines: Vec<(i64, EntityId, EntityId, String)> = Vec::new();
    let mut talks: Vec<(i64, i64, EntityId, EntityId, u32)> = Vec::new();
    let mut known = 0;
    for fact in &facts {
        if let Some(said) = social::decoded::<Spoke>(fact) {
            lines.push((
                fact.at().seconds(),
                said.speaker().entity_id(),
                said.listener().entity_id(),
                said.utterance().as_str().to_owned(),
            ));
        } else if let Some(end) = social::decoded::<ConversationEnded>(fact) {
            talks.push((
                end.first_line_at().seconds(),
                end.last_line_at().seconds(),
                end.speaker().entity_id(),
                end.listener().entity_id(),
                end.lines(),
            ));
        } else if social::decoded::<BecameAcquainted>(fact).is_some() {
            known += 1;
        }
    }
    let quoting = lines.iter().filter(|l| l.3.contains("You said \"")).count();
    let nested = lines.iter().filter(|l| l.3.matches("You said").count() > 1).count();
    let people: BTreeSet<EntityId> = talks.iter().flat_map(|t| [t.2, t.3]).collect();
    let longest = talks.iter().map(|t| t.4).max().unwrap_or(0);
    let (mut one_sided, mut only_news, mut mixed, mut single) = (0, 0, 0, 0);
    let mut met_before = 0;
    for (index, (from, to, a, b, count)) in talks.iter().enumerate() {
        let said = |by: EntityId, other: EntityId| {
            lines
                .iter()
                .filter(|l| l.0 >= *from && l.0 <= *to && l.1 == by && l.2 == other)
                .count()
        };
        // The one spoken to first never says a word.
        if said(*b, *a) > 0 {
            continue;
        }
        one_sided += 1;
        single += usize::from(*count == 1);
        let quiet = silent
            .get(&(b.to_string(), a.to_string()))
            .map_or(0, |at| at.iter().filter(|at| **at >= *from && **at <= *to + 120).count());
        // Every line of it met with "nothing left", or only some.
        if quiet >= *count as usize {
            only_news += 1;
        } else if quiet > 0 {
            mixed += 1;
        }
        met_before += usize::from(talks[..index].iter().any(|t| {
            t.0.div_euclid(86_400) == from.div_euclid(86_400)
                && [(t.2, t.3), (t.3, t.2)].contains(&(*a, *b))
        }));
    }
    let greeting = |w: &str| ["Good morning.", "Lovely day, isn't it?", "Have you been here long?", "Hello again.", "Busy in here today.", "Nice to see you.", "Hei der."].contains(&w);
    let (mut hello_only, mut spoken_lines, mut examples) = (0, 0, 0);
    let mut thrice = 0;
    for (from, to, a, b, count) in &talks {
        spoken_lines += *count as usize;
        let of: Vec<_> = lines.iter().filter(|l| l.0 >= *from && l.0 <= *to && ((l.1 == *a && l.2 == *b) || (l.1 == *b && l.2 == *a))).collect();
        let both = of.iter().any(|l| l.1 == *a) && of.iter().any(|l| l.1 == *b);
        if both && of.iter().all(|l| greeting(&l.3)) { hello_only += 1; }
        if both && of.len() > 2 && of[..3].iter().all(|l| greeting(&l.3)) { thrice += 1; }
        if seed == 1 && examples < 14 && *from > 86_400 {
            examples += 1;
            println!("EX {name} {from}: {}", of.iter().map(|l| format!("[{} {}] {}", l.0 - from, l.1, l.3)).collect::<Vec<_>>().join(" | "));
        }
    }
    let silences: usize = silent.values().map(Vec::len).sum();
    format!(
        "ROW {name} seed={seed} days={days} lines={} quoting={quoting} nested={nested} talks={} people={} \
         longest={longest} acquainted={known} one_sided={one_sided} single={single} met_that_day={met_before} \
         only_nothing_new={only_news} partly={mixed} silences={silences} hello_only={hello_only} thrice={thrice} per_talk={:.2}",
        lines.len(),
        talks.len(),
        people.len(),
        spoken_lines as f64 / talks.len() as f64,
    )
}

#[test]
#[ignore = "a measurement"]
fn silence() {
    let root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let worlds = std::env::var("PROBE_WORLDS").unwrap();
    let days = std::env::var("PROBE_DAYS").unwrap().parse().unwrap();
    std::thread::scope(|scope| {
        for lane in 0..4_u64 {
            let (root, worlds) = (&root, &worlds);
            scope.spawn(move || {
                for world in worlds.split(' ') {
                    for seed in (1..=8).filter(|seed| seed % 4 == lane) {
                        println!("{}", measure(&root.join(world), seed, days));
                    }
                }
            });
        }
    });
}
