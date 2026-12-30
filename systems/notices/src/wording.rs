//! How this pack words its notices for one observer (`docs/DECISIONS.md` `ARC-396`; PR FR-1 C5). It replaces the
//! language-model controller's `notice-published` plug-in (`memory/render/notices.py`, deleted with it).
//!
//! ```text
//! notice-published   I posted on {topic} until {0}: «text».   /   {0} posted on {topic} until {1}: «text».
//!                    … prices: {k} {amount}, … and N more
//!                    Posted on {topic}: <the requester's text, its references renumbered>   (a requested notice)
//! notice-withdrawn   A notice on {topic} was taken down: <its text>
//! ```
//!
//! A person's notice text is world content and is quoted as written, like a spoken line. A requested notice's text
//! is the requesting pack's, with its references; it says itself whose rule it states (FR-1 §6.1).

use mineworld_contracts::{EntityId, EntityRole, EventEnvelope, EventRecord, Wording, WordingRef};
use mineworld_kernel::WorldRead;
use mineworld_sdk::wording::words;
use serde::de::DeserializeOwned;

use crate::board::{Notice, Publisher};
use crate::body::NoticeBody;
use crate::event::{NoticePublished, NoticeWithdrawn};

/// Price lines a wording names before it says how many more there are (the plug-in's own bound).
const SHOWN_LINES: usize = 6;

/// The unit a notice's prices are stated in: economy's money (`ARC-396`); a price is in its minor units.
const MONEY: &str = "money";

fn decode<E: mineworld_contracts::Event + DeserializeOwned>(record: &EventRecord) -> Option<E> {
    serde_json::from_slice(record.payload_for::<E>().ok()?).ok()
}

/// The body as text and references appended to `refs`, its placeholders renumbered after those already there.
fn body(body: &NoticeBody, refs: &mut Vec<WordingRef>) -> String {
    match body {
        NoticeBody::Text(text) => format!("«{}»", text.as_str().replace(['«', '»'], "\"")),
        NoticeBody::Worded(worded) => {
            let offset = refs.len();
            refs.extend(worded.refs().iter().cloned());
            renumber(worded.text(), offset)
        }
        NoticeBody::Prices(lines) => {
            let mut shown = Vec::new();
            for line in lines.iter().take(SHOWN_LINES) {
                let kind = refs.len();
                refs.push(WordingRef::Kind(line.item().raw().to_string()));
                refs.push(WordingRef::Amount {
                    value: i64::try_from(line.price()).unwrap_or(i64::MAX),
                    unit: MONEY.to_owned(),
                });
                shown.push(format!("{{{kind}}} {{{}}}", kind + 1));
            }
            let mut text = shown.join(", ");
            if lines.len() > SHOWN_LINES {
                text.push_str(&format!(" and {} more", lines.len() - SHOWN_LINES));
            }
            text
        }
    }
}

/// `text` with every `{n}` moved to `{n + offset}`.
fn renumber(text: &str, offset: usize) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('}').unwrap_or(0);
        match after[..close].parse::<usize>() {
            Ok(n) => out.push_str(&format!("{{{}}}", n + offset)),
            Err(_) => out.push_str(&rest[open..=open + close + 1]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// What stands before an organization's text while its notice is up.
fn posted_on(topic: &str) -> String {
    format!("Posted on {topic}: ")
}

/// What stands before a notice's text when it is taken down.
fn taken_down(topic: &str) -> String {
    format!("A notice on {topic} was taken down: ")
}

fn notice(notice: &Notice, observer: EntityId) -> Option<Wording> {
    let topic = notice.topic();
    let mut refs = Vec::new();
    let head = match notice.publisher() {
        Publisher::Organization(_) => posted_on(topic.as_str()),
        Publisher::Person(person) if person.entity_id() == observer => {
            refs.push(WordingRef::Instant(notice.valid_until()));
            format!("I posted on {topic} until {{0}}: ")
        }
        Publisher::Person(person) => {
            refs.push(WordingRef::Entity {
                id: person.entity_id(),
                role: EntityRole::Person,
            });
            refs.push(WordingRef::Instant(notice.valid_until()));
            format!("{{0}} posted on {topic} until {{1}}: ")
        }
    };
    let said = body(notice.body(), &mut refs);
    words(format!("{head}{said}"), refs)
}

/// This pack's wording of `fact` for `observer`; `None` for a kind it does not word yet (FR-5 words the rest).
pub(crate) fn fact(
    fact: &EventEnvelope,
    observer: EntityId,
    _world: &WorldRead<'_>,
) -> Option<Wording> {
    let record = fact.payload();
    match fact.event_type().as_str() {
        "notice-published" => notice(decode::<NoticePublished>(record)?.notice(), observer),
        "notice-withdrawn" => {
            let withdrawn: NoticeWithdrawn = decode(record)?;
            let taken = withdrawn.notice();
            let mut refs = Vec::new();
            let said = body(taken.body(), &mut refs);
            words(
                format!("{}{said}", taken_down(taken.topic().as_str())),
                refs,
            )
        }
        _ => None,
    }
}

/// One sample per worded kind, for the installed set's wording gate (I-FR-6).
pub(crate) fn samples() -> Vec<mineworld_sdk::wording::WordingSample> {
    use mineworld_contracts::{
        EntityKey, EntityType, OrganizationId, PersonId, Visibility, WorldTime,
    };
    use mineworld_sdk::wording::{WordingSample, sample_fact};

    use crate::body::{NoticeText, WordedText};
    use crate::topic::TopicId;

    let build = || {
        let mut world = mineworld_kernel::World::new();
        let mut entity = |key: &str, kind: EntityType| {
            world
                .create_entity(EntityKey::new(key).expect("a key"), kind)
                .expect("an entity")
        };
        let (ada, ben) = (
            entity("ada", EntityType::Person),
            entity("ben", EntityType::Person),
        );
        let employer = entity("station-news", EntityType::Organization);
        (world, ada, ben, employer)
    };
    let at = WorldTime::from_seconds(9 * 3_600);
    let topic = || TopicId::new("staff.rules").expect("a topic");
    let mut samples = Vec::new();

    let (world, ada, ben, _) = build();
    let posted = Notice::new(
        crate::board::NoticeId::first(),
        topic(),
        PersonId::new(ada, EntityType::Person).expect("a person"),
        NoticeBody::Text(NoticeText::new("The market opens late tomorrow.")),
        at,
        WorldTime::from_seconds(at.seconds() + 86_400),
    );
    samples.push(WordingSample {
        fact: sample_fact::<NoticePublished>(
            crate::codec::encode(&NoticePublished::new(posted)),
            at,
            Visibility::Entities([ada, ben].into_iter().collect()),
            vec![ada],
            vec![ada],
        ),
        world,
        actor: ada,
        other: ben,
        perspectives_differ: true,
    });

    let (world, ada, ben, employer) = build();
    let standing = Notice::requested(
        crate::board::NoticeId::first(),
        topic(),
        OrganizationId::new(employer, EntityType::Organization).expect("an organization"),
        NoticeBody::Worded(
            WordedText::new(
                "My employer's rule: a shift started late or missed costs {0} for each started minute.",
                vec![WordingRef::Amount {
                    value: 5,
                    unit: MONEY.to_owned(),
                }],
            )
            .expect("a worded text"),
        ),
        (at, at),
        Some("lateness-fines.1".to_owned()),
        vec![
            PersonId::new(ada, EntityType::Person).expect("a person"),
            PersonId::new(ben, EntityType::Person).expect("a person"),
        ],
    );
    samples.push(WordingSample {
        fact: sample_fact::<NoticeWithdrawn>(
            crate::codec::encode(&NoticeWithdrawn::new(standing)),
            at,
            Visibility::Entities([ada, ben].into_iter().collect()),
            vec![ada, ben],
            vec![ada, ben],
        ),
        world,
        actor: ada,
        other: ben,
        perspectives_differ: false,
    });
    samples
}

#[cfg(test)]
mod tests {
    use mineworld_employment_notice_requests::FRAME_BYTES;

    use super::{posted_on, renumber, taken_down};

    /// A requester reckons the room for its text with `FRAME_BYTES`: a longer frame here would cut the end off.
    #[test]
    fn no_frame_is_longer_than_requesters_are_told() {
        assert_eq!(taken_down("").len(), FRAME_BYTES);
        assert!(posted_on("").len() <= FRAME_BYTES);
    }

    #[test]
    fn a_requesters_placeholders_move_past_the_ones_before_them() {
        assert_eq!(
            renumber("costs {0}, at most {1} a shift", 2),
            "costs {2}, at most {3} a shift"
        );
        assert_eq!(renumber("no references", 3), "no references");
    }
}
