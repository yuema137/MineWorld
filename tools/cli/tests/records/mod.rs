//! The Ballot Room with an archive in its hall, and what looking something up there gives, written by hand.
//!
//! `T-21` asks for the same facts whoever decides: `look_up.rs` holds `rule` and a client on the wire to
//! [`one_look_up`], and `lockstep_run.rs` a scripted seat of `--cognition`. Facts are read as JSON, so neither file
//! links the archive (`ARC-35` item 3).

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use mineworld_contracts::WorldTime;
use serde_json::{Value, json};

use crate::headless::{Scratch, Tables, fresh};

const ROOM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/worlds/ballot-room");

/// One collection with one heading: a minute to find it, read at 120 words a minute.
const ARCHIVE: &str = "\
collections:
  hall-papers:
    title: Hall papers
    kept_at: [hall]
    search_minutes: 1
    reading_words_per_minute: 120
    headings:
      house-rules: { title: House rules, files: [governance.provisions] }
";

/// `\"Quiet hours in the hall\", filed {0}: \"It is not in force.\"` has 12 words: 6 s after the minute.
pub const TAKES: i64 = 66;
/// The room begins at 07:00; its ballot closes at 16:00, and until then the heading says one thing.
const BEGINS: i64 = 7 * 3_600;
pub const CLOSES: i64 = 16 * 3_600;

/// The person who reads: Ada, as facts write her.
pub const ADA: &str = "2";

pub struct Room {
    scratch: Scratch,
}

impl Room {
    pub fn new(name: &str) -> Self {
        let scratch = fresh(name);
        let world = scratch.join("ballot-room");
        copy_dir(Path::new(ROOM), &world);
        let manifest = world.join("world.yaml");
        let text = std::fs::read_to_string(&manifest).expect("reads");
        assert_eq!(text.matches("  - governance\n").count(), 2, "{text}");
        let text = text.replace("  - governance\n", "  - governance\n  - archive\n");
        std::fs::write(&manifest, text).expect("writes");
        std::fs::write(world.join("configure/archive.yaml"), ARCHIVE).expect("writes");
        Self { scratch }
    }

    pub fn world(&self) -> String {
        self.path("ballot-room")
    }

    pub fn decisions(&self, name: &str) -> String {
        self.path(&format!("ballot-room/{name}"))
    }

    pub fn path(&self, name: &str) -> String {
        let path: PathBuf = self.scratch.join(name);
        path.to_str().expect("a UTF-8 path").to_owned()
    }
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("writable");
    for entry in std::fs::read_dir(from).expect("readable") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a type").is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copied");
        }
    }
}

/// A fact of a look-up: its instant, its kind, and what it says without its reader.
pub type Said = (i64, String, Value);

/// The look-ups `reader` began before the ballot closed, each from its beginning to the last fact stated at its end.
pub fn look_ups(save: &Path, reader: &str) -> Vec<Vec<Said>> {
    let mut found: Vec<Vec<Said>> = Vec::new();
    for (_, bytes) in &Tables::read(save).facts {
        let fact: Value = serde_json::from_slice(bytes).expect("a fact is JSON");
        let kind = fact["event_type"].as_str().expect("a kind").to_owned();
        let of_a_look_up = ["look-up-began", "looked-up", "entry-read", "look-up-ended"];
        if !of_a_look_up.contains(&kind.as_str()) {
            continue;
        }
        let bytes: Vec<u8> =
            serde_json::from_value(fact["payload"]["payload"].clone()).expect("payload bytes");
        let mut says: Value = serde_json::from_slice(&bytes).expect("a JSON payload");
        let whose = says.as_object_mut().expect("fields").remove("reader");
        if whose.expect("a reader")["entity"] != reader {
            continue;
        }
        let at = fact["at"].as_i64().expect("an instant");
        if kind == "look-up-began" {
            found.push(Vec::new());
        }
        let look_up = found.last_mut().expect("nothing is read before it began");
        look_up.push((at, kind, says));
    }
    found.retain(|look_up| look_up[0].0 + TAKES < CLOSES);
    found
}

/// What one look-up gives, begun at `began` in the Place `place`: every fact of it, in order.
pub fn one_look_up(began: i64, place: &Value) -> Vec<Said> {
    let ends = began + TAKES;
    let of = |more: Value| {
        let mut says = json!({ "collection": "hall-papers", "heading": "house-rules" });
        let fields = says.as_object_mut().expect("fields");
        fields.extend(more.as_object().expect("fields").clone());
        says
    };
    vec![
        (began, "look-up-began".into(), of(json!({ "place": place }))),
        (
            ends,
            "looked-up".into(),
            of(json!({ "matched": 1, "shown": 1 })),
        ),
        (
            ends,
            "entry-read".into(),
            of(json!({ "entry": 1, "version": 1, "said": {
                "title": "Quiet hours in the hall",
                "text": "It is not in force.",
                "filed_at": WorldTime::from_seconds(BEGINS),
            } })),
        ),
    ]
}

/// Every one of `look_ups` gave what [`one_look_up`] says.
pub fn each_is_that_look_up(look_ups: &[Vec<Said>], who: &str) {
    for look_up in look_ups {
        let (began, _, says) = &look_up[0];
        assert_eq!(*look_up, one_look_up(*began, &says["place"]), "{who}");
    }
}
