//! What this pack lets a Person see and do where they are: the offers, and two records.

use mineworld_contracts::{
    Component, ComponentRecord, ComponentSchemaVersion, ComponentTypeId, EntityId, EntityType,
    PlaceId, Rejection, SpatialRequirement, SystemId, WorldTime,
};
use mineworld_kernel::{SystemIdentity, WorldRead};
use mineworld_presence::Offer;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ids::{CollectionId, HeadingId};
use crate::lookup::{LookUp, LookingUp, living_person, located};
use crate::shelf::{Collection, Register};
use crate::system::ArchiveSystem;

/// `collections-here`, on a Place, to whoever is there: which records are kept at it. No entry's title and no
/// text: those are read by looking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionsHere {
    /// The collections, in the world's order.
    pub collections: Vec<CollectionHere>,
}

/// One collection of a [`CollectionsHere`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionHere {
    /// Its id.
    pub id: CollectionId,
    /// What people call it.
    pub title: String,
    /// Its headings, in the world's order.
    pub headings: Vec<HeadingHere>,
}

/// One heading of a [`CollectionHere`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadingHere {
    /// Its id.
    pub id: HeadingId,
    /// What people call it.
    pub title: String,
    /// When something was last filed under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_filed: Option<WorldTime>,
}

impl Component for CollectionsHere {
    const COMPONENT_TYPE: ComponentTypeId = ComponentTypeId::from_static("collections-here");
    const OWNER: SystemId = ArchiveSystem::ID;
    const SCHEMA_VERSION: ComponentSchemaVersion = ComponentSchemaVersion::new(1);
}

/// What others see of somebody's look-up: in which collection. Neither the heading nor what is found.
#[derive(Serialize)]
struct LookingUpRecord<'a> {
    collection: &'a CollectionId,
}

/// One complete `look-up` for each heading kept where the observer is, refused `Busy` during their own.
pub(crate) fn offered(
    world: &WorldRead<'_>,
    observer: EntityId,
    target: Option<EntityId>,
) -> Vec<Offer> {
    if target.is_some() || !living_person(world, observer) {
        return Vec::new();
    }
    let Some(here) = located(world, observer) else {
        return Vec::new();
    };
    let busy = world.component::<LookingUp>(observer).is_some();
    let Some((_, register)) = Register::read(world) else {
        return Vec::new();
    };
    let kept = register.kept_at(here);
    kept.flat_map(|collection| {
        let of = |id: &HeadingId| LookUp::new(collection.id.clone(), id.clone());
        let headings = collection.headings.iter();
        headings
            .map(move |heading| of(&heading.id))
            .collect::<Vec<_>>()
    })
    .filter_map(|act| Offer::complete(&act, SpatialRequirement::at_place(here)).ok())
    .map(|offer| {
        if busy {
            offer.refused(Rejection::Busy)
        } else {
            offer
        }
    })
    .collect()
}

/// `looking-up` of a Person, to whoever perceives them; `collections-here` of a Place, to whoever is in it.
pub(crate) fn disclosed(
    world: &WorldRead<'_>,
    observer: EntityId,
    subject: EntityId,
) -> Vec<ComponentRecord<Value>> {
    if let Some(looking) = world.component::<LookingUp>(subject) {
        let record = LookingUpRecord {
            collection: &looking.collection,
        };
        return vec![ComponentRecord::new::<LookingUp>(subject, value(&record))];
    }
    let Ok(place) = PlaceId::new(subject, EntityType::Place) else {
        return Vec::new();
    };
    if located(world, observer) != Some(place) {
        return Vec::new();
    }
    let Some((_, register)) = Register::read(world) else {
        return Vec::new();
    };
    let collections: Vec<CollectionHere> = register
        .kept_at(place)
        .map(|collection| here(world, &register, collection))
        .collect();
    if collections.is_empty() {
        return Vec::new();
    }
    let record = CollectionsHere { collections };
    vec![ComponentRecord::new::<CollectionsHere>(
        subject,
        value(&record),
    )]
}

fn here(world: &WorldRead<'_>, register: &Register, collection: &Collection) -> CollectionHere {
    let headings = collection.headings.iter().map(|heading| HeadingHere {
        id: heading.id.clone(),
        title: heading.title.clone(),
        last_filed: register.last_filed(world, &collection.id, &heading.id),
    });
    CollectionHere {
        id: collection.id.clone(),
        title: collection.title.clone(),
        headings: headings.collect(),
    }
}

fn value<T: Serialize>(record: &T) -> Value {
    serde_json::to_value(record).expect("this pack's records are JSON-representable")
}
