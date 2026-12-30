//! What a look-up teaches (`docs/DECISIONS.md` `ARC-405`): that I read an entry of this title, and nothing of
//! what it says as if it were so.
//!
//! ```text
//! archive.i-read   (heading of a collection, the entry's number) = its title      from entry-read, to the reader
//! ```
//!
//! One slot of this pack's own, so an entry never replaces what somebody saw: a false opening hour leaves the hour
//! they know as it was.

use mineworld_contracts::{EntityId, Event, EventEnvelope, EventTypeId, SystemId, Wording};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::lesson::{
    Lesson, LessonProvider, LessonSource, LessonValue, Referent, SlotDeclaration, SlotId,
};
use mineworld_sdk::wording::words;

use crate::codec;
use crate::event::EntryRead;
use crate::ids::{CollectionId, HeadingId};
use crate::system::ArchiveSystem;
use crate::wording::titles;

/// An entry I read.
pub const I_READ: SlotId = SlotId::from_static("archive.i-read");

/// What kind of thing the subject is: a heading of a collection, `<collection>/<heading>`.
const SHELF: &str = "shelf";

impl LessonProvider for ArchiveSystem {
    fn lessons_of(&self) -> SystemId {
        Self::ID
    }

    fn slots(&self) -> Vec<SlotDeclaration> {
        vec![SlotDeclaration::ordinary(I_READ)]
    }

    fn taught_by(&self) -> Vec<EventTypeId> {
        vec![EntryRead::EVENT_TYPE]
    }

    fn teaches(&self, _: &WorldRead<'_>, fact: &EventEnvelope, learner: EntityId) -> Vec<Lesson> {
        codec::event_payload::<EntryRead>(fact.payload())
            .ok()
            .filter(|read| read.reader.entity_id() == learner)
            .map(|read| Lesson {
                subject: Referent::named(SHELF, format!("{}/{}", read.collection, read.heading)),
                slot: I_READ,
                key: Some(Referent::named("entry", read.entry.to_string())),
                value: LessonValue::of(&read.said.title),
                source: LessonSource::Read,
            })
            .into_iter()
            .collect()
    }

    /// `I read "Fines for lateness" under Rules in Town records.`
    fn words_lesson(&self, world: &WorldRead<'_>, _: EntityId, lesson: &Lesson) -> Option<Wording> {
        let Referent::Named { id, .. } = &lesson.subject else {
            return None;
        };
        let (collection, heading) = id.split_once('/')?;
        let (collection, heading) = (
            CollectionId::new(collection).ok()?,
            HeadingId::new(heading).ok()?,
        );
        let title: String = lesson.value.read()?;
        let (under, _) = titles(world, &collection, &heading);
        words(format!("I read \"{title}\" under {under}."), vec![])
    }
}
