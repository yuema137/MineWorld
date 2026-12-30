//! Random lives: facts at random moments, told in random rooms, against a model that is written another way.
//!
//! The model keeps, for every person, each thing's days as a set and forgets by asking the question afresh at every
//! fact; the pack counts days as it goes and clears once a day. After every fact the two hold the same rows, and
//! every row that went was over, or was stated as dropped. Now and then the world is saved and loaded.

mod teller;

use std::collections::{BTreeMap, BTreeSet};

use mineworld_contracts::Event;
use mineworld_kernel::World;
use mineworld_presence::PresenceSystem;
use mineworld_presence::lesson::{LessonValue, Referent};
use mineworld_recollection::{RecollectionDropped, RecollectionSystem, Row};
use serde_json::{Value, json};
use teller::{Audience, DAY, DECREED, KEPT, SEEN, Teller, Told, hall, told};

struct Dice(u64);
impl Dice {
    fn below(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % most
    }
}

#[derive(Clone, Debug)]
struct Known {
    value: Value,
    days: BTreeSet<i64>,
    first: (i64, u64),
    last: (i64, u64),
    before: Option<(Value, i64)>,
}
type Mind = BTreeMap<(String, String), Known>;

fn over(slot: &str, known: &Known, today: i64) -> bool {
    let each = if slot == "teller.kept" { 180 } else { 30 };
    let held = (each * known.days.len().min(8) as i64).min(365);
    today > known.last.0 / DAY + held
}

/// Lets rows go until 128 are left: ordinary slots before lasting, the fullest slot first, its oldest row first.
fn make_room(mind: &mut Mind) -> Vec<(String, String)> {
    let mut gone = Vec::new();
    while mind.len() > 128 {
        let size = |slot: &str| mind.keys().filter(|key| key.1 == slot).count();
        let victim = mind
            .iter()
            .min_by_key(|((about, slot), known)| {
                (
                    slot == "teller.kept",
                    core::cmp::Reverse(size(slot)),
                    slot.clone(),
                    known.last.0,
                    about.clone(),
                )
            })
            .map(|(key, _)| key.clone())
            .expect("somebody");
        mind.remove(&victim);
        gone.push(victim);
    }
    gone
}

fn same(rows: &[Row], mind: &Mind) -> Result<(), String> {
    if rows.len() != mind.len() {
        return Err(format!("{} rows, {} in the model", rows.len(), mind.len()));
    }
    for row in rows {
        let Referent::Named { id, .. } = row.subject() else {
            return Err("a subject nobody told of".to_owned());
        };
        let key = (id.clone(), row.slot().to_string());
        let Some(known) = mind.get(&key) else {
            return Err(format!("{key:?} is held and should not be"));
        };
        let right = *row.value() == LessonValue::of(&known.value)
            && usize::from(row.days()) == known.days.len()
            && (row.first_at().seconds(), row.cites()[0].raw()) == known.first
            && (row.last_at().seconds(), row.cites()[1].raw()) == known.last
            && row
                .before()
                .map(|b| (b.value().clone(), b.last_at().seconds()))
                == known
                    .before
                    .as_ref()
                    .map(|(v, at)| (LessonValue::of(v), *at));
        if !right {
            return Err(format!("{key:?}: {row:?} against {known:?}"));
        }
    }
    Ok(())
}

#[derive(Default, Debug)]
struct Seen {
    facts: u64,
    over: u64,
    dropped: u64,
    again: u64,
    changed: u64,
    restarts: u64,
    longest_days: usize,
}

fn life(seed: u64, seen: &mut Seen) {
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut hall = hall();
    let people = [hall.ann, hall.ben, hall.carl];
    let mut minds: [Mind; 3] = Default::default();
    let mut now = 60;
    // Few things are met again and again, many things fill the room.
    let things = [6, 40, 400][dice.below(3) as usize];
    let longest = [1, 3, 40][dice.below(3) as usize];
    for _ in 0..150 {
        now += match dice.below(6) {
            0 => 0,
            1 => 1 + dice.below(3_600) as i64,
            2 | 3 => DAY,
            4 => dice.below(20 * DAY as u64) as i64,
            _ if dice.below(8) == 0 => dice.below(260 * DAY as u64) as i64,
            // Exactly on a day's border, before and after.
            _ => (now / DAY + 1 + dice.below(32) as i64) * DAY - dice.below(2) as i64 - now,
        };
        let slot = &[SEEN, KEPT, DECREED][dice.below(3) as usize];
        let count = dice.below(longest + 1);
        let about: BTreeSet<String> = (0..count)
            .map(|_| format!("t{:03}", dice.below(things)))
            .collect();
        let about: Vec<&str> = about.iter().map(String::as_str).collect();
        let value = json!(dice.below(2));
        let audience = [
            Audience::Room,
            Audience::Room,
            Audience::Everybody,
            Audience::Nobody,
        ][dice.below(4) as usize];
        let teller = dice.below(3) as usize;
        let heard: Vec<usize> = match audience {
            Audience::Nobody => vec![],
            Audience::Everybody => vec![0, 1, 2],
            Audience::Room if teller == 2 => vec![2],
            Audience::Room => vec![0, 1],
        };
        let was = hall.ann;
        hall.ann = people[teller];
        let facts = hall
            .tells(told(slot, &about, value.clone(), audience), now)
            .expect("told");
        hall.ann = was;
        let fact = facts
            .iter()
            .find(|fact| *fact.event_type() == Told::EVENT_TYPE)
            .expect("the fact")
            .id()
            .raw();
        seen.facts += 1;
        let teaches = !matches!(audience, Audience::Everybody) || *slot == DECREED;
        let mut stated = 0;
        for who in heard {
            let mind = &mut minds[who];
            let before = mind.len();
            mind.retain(|(_, slot), known| !over(slot, known, now / DAY));
            seen.over += (before - mind.len()) as u64;
            for id in about.iter().filter(|_| teaches) {
                let key = ((*id).to_owned(), slot.to_string());
                let fresh = Known {
                    value: value.clone(),
                    days: BTreeSet::from([now / DAY]),
                    first: (now, fact),
                    last: (now, fact),
                    before: None,
                };
                match mind.get_mut(&key) {
                    Some(known) if known.value == value => {
                        known.days.insert(now / DAY);
                        known.last = (now, fact);
                        seen.again += 1;
                        seen.longest_days = seen.longest_days.max(known.days.len());
                    }
                    Some(known) => {
                        let old = (known.value.clone(), known.last.0);
                        *known = Known {
                            before: Some(old),
                            ..fresh
                        };
                        seen.changed += 1;
                    }
                    None => {
                        mind.insert(key, fresh);
                    }
                }
            }
            stated += make_room(mind).len();
        }
        let dropped = facts
            .iter()
            .filter(|fact| *fact.event_type() == RecollectionDropped::EVENT_TYPE)
            .count();
        assert_eq!(dropped, stated, "life {seed}: rows that went unstated");
        seen.dropped += dropped as u64;
        for (who, mind) in minds.iter().enumerate() {
            if let Err(wrong) = same(&hall.rows(people[who]), mind) {
                panic!("life {seed}, at day {} {}: {wrong}", now / DAY, now % DAY);
            }
        }
        if dice.below(25) == 0 {
            let saved = hall.world.snapshot().expect("saved");
            let mut again = World::new();
            again.install(PresenceSystem).expect("installs");
            again.install(Teller).expect("installs");
            again.install(RecollectionSystem).expect("installs");
            again.restore(saved).expect("loaded");
            hall.world = again;
            seen.restarts += 1;
        }
    }
}

/// 200 lives of 150 facts each; `LIVES` asks for more.
#[test]
fn no_life_loses_or_keeps_what_it_should_not() {
    let lives = std::env::var("LIVES").map_or(200, |n| n.parse().expect("a number"));
    let mut seen = Seen::default();
    for seed in 1..=lives {
        life(seed, &mut seen);
    }
    println!("{lives} lives: {seen:?}");
    assert!(seen.over > 0 && seen.dropped > 0 && seen.longest_days > 8 && seen.restarts > 0);
}
