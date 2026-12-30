//! The facts this pack states.

use mineworld_archive_filing::Filing;
use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, PersonId, PlaceId, SystemId, Visibility,
};
use mineworld_kernel::{Emission, SystemIdentity};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::ids::{CollectionId, HeadingId};
use crate::shelf::{Collection, Entry, Version};
use crate::system::ArchiveSystem;

macro_rules! archive_event {
    ($Type:ty, $id:literal) => {
        impl Event for $Type {
            const EVENT_TYPE: EventTypeId = EventTypeId::from_static($id);
            const OWNER: SystemId = ArchiveSystem::ID;
            const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
        }
    };
}

/// `archive-configured`: the world's collections, stated once at genesis. SystemInternal (`ARC-61`
/// item 8): people learn of a collection where it is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveConfigured {
    collections: Vec<Collection>,
}

archive_event!(ArchiveConfigured, "archive-configured");

impl ArchiveConfigured {
    pub(crate) const fn new(collections: Vec<Collection>) -> Self {
        Self { collections }
    }

    /// The collections, in the order they are offered.
    pub fn collections(&self) -> &[Collection] {
        &self.collections
    }

    pub(crate) fn emission(&self) -> Emission {
        internal::<Self>(self)
    }
}

/// `entry-filed`: a pack put this on record, or took it off. SystemInternal: filing tells nobody
/// anything. Caused by the fact it reports, so an entry leads back to its origin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EntryFiled {
    filing: Filing,
}

archive_event!(EntryFiled, "entry-filed");

impl EntryFiled {
    pub(crate) const fn new(filing: Filing) -> Self {
        Self { filing }
    }

    /// What was filed.
    pub const fn filing(&self) -> &Filing {
        &self.filing
    }

    pub(crate) fn emission(&self) -> Emission {
        internal::<Self>(self)
    }
}

fn internal<E: Event + Serialize>(fact: &E) -> Emission {
    Emission::new::<E>(codec::encode(fact), Visibility::SystemInternal)
}

/// `look-up-began`: the reader began to look up a heading. To the reader alone, as every fact below.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookUpBegan {
    /// Who.
    pub reader: PersonId,
    /// Where.
    pub place: PlaceId,
    /// In which collection.
    pub collection: CollectionId,
    /// Under which heading.
    pub heading: HeadingId,
}

archive_event!(LookUpBegan, "look-up-began");

/// `looked-up`: the end of a look-up, and how much there was. Stated before the entries, at the same instant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookedUp {
    /// Who.
    pub reader: PersonId,
    /// In which collection.
    pub collection: CollectionId,
    /// Under which heading.
    pub heading: HeadingId,
    /// How many entries stood there when the look-up began.
    pub matched: u32,
    /// How many of them were read.
    pub shown: u32,
}

archive_event!(LookedUp, "looked-up");

/// `entry-read`: one entry, as the reader read it. It says what was filed and when, and nothing of whether it is so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryRead {
    /// Who.
    pub reader: PersonId,
    /// In which collection.
    pub collection: CollectionId,
    /// Under which heading.
    pub heading: HeadingId,
    /// The entry's number under its heading.
    pub entry: u32,
    /// Which version of it, counted from 1.
    pub version: u32,
    /// What it says.
    pub said: Version,
}

archive_event!(EntryRead, "entry-read");

impl EntryRead {
    /// `entry` as the reader of `began` reads it.
    pub(crate) fn of(began: &LookUpBegan, entry: Entry) -> Self {
        Self {
            reader: began.reader,
            collection: began.collection.clone(),
            heading: began.heading.clone(),
            entry: entry.number(),
            version: entry.versions(),
            said: entry.into_current(),
        }
    }

    /// How many versions came before this one.
    pub const fn earlier(&self) -> u32 {
        self.version.saturating_sub(1)
    }
}

/// Why a look-up ended before anything was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WhyEnded {
    /// The reader went into another Place.
    Left,
    /// The reader fell asleep.
    FellAsleep,
}

/// `look-up-ended`: a look-up ended and nothing was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LookUpEnded {
    /// Who.
    pub reader: PersonId,
    /// In which collection.
    pub collection: CollectionId,
    /// Under which heading.
    pub heading: HeadingId,
    /// Why.
    pub reason: WhyEnded,
}

archive_event!(LookUpEnded, "look-up-ended");

impl LookUpBegan {
    pub(crate) fn emission(&self) -> Emission {
        private(self, self.reader, self.place)
    }
}

impl LookedUp {
    pub(crate) fn emission(&self, place: PlaceId) -> Emission {
        private(self, self.reader, place)
    }
}

impl EntryRead {
    pub(crate) fn emission(&self, place: PlaceId) -> Emission {
        private(self, self.reader, place)
    }
}

impl LookUpEnded {
    pub(crate) fn emission(&self, place: PlaceId) -> Emission {
        private(self, self.reader, place)
    }
}

/// To the reader alone, whoever else is in the Place.
fn private<E: Event + Serialize>(fact: &E, reader: PersonId, place: PlaceId) -> Emission {
    let reader = reader.entity_id();
    Emission::new::<E>(codec::encode(fact), Visibility::Entities([reader].into()))
        .about(vec![reader])
        .with_participants(vec![reader])
        .at_place(place)
}
