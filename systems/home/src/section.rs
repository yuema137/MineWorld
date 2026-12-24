//! The `home:` section of a person's file, which this pack owns (`ARC-31`).

use mineworld_authoring::{AuthoredSection, ContentKind, Reference, SectionName, Seeding};
use mineworld_contracts::{EntityId, EntityKey, EntityType, PersonId, PlaceId, Rejection};
use mineworld_kernel::Emission;
use serde::Deserialize;

use crate::event::Housed;
use crate::system::HomeSystem;

/// This person's home.
///
/// ```yaml
/// home:
///   place: apartments        # a place key
/// ```
///
/// A map, never a bare key, so that later fields (a household, a tenure) can join it without a second
/// form. Leave the section out for someone with no home here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(from = "RawHome")]
#[schemars(with = "RawHome", example = serde_json::json!({ "place": "apartments" }))]
pub struct AuthoredHome {
    place: EntityKey,
}

impl AuthoredHome {
    /// The place key, as authored.
    pub const fn place(&self) -> &EntityKey {
        &self.place
    }
}

/// The fields as written.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawHome {
    /// This person's home: a place key. Several people may name the same place; they are housemates.
    /// Leave the section out for someone with no home here.
    #[schemars(with = "mineworld_authoring::schema::Key")]
    place: EntityKey,
}

impl From<RawHome> for AuthoredHome {
    fn from(raw: RawHome) -> Self {
        Self { place: raw.place }
    }
}

impl AuthoredSection for HomeSystem {
    /// `home: { place: apartments }`.
    const SECTION: SectionName = SectionName::from_static("home");
    const CARRIED_BY: &'static [ContentKind] = &[ContentKind::Person];

    type Authored = AuthoredHome;

    /// The home is a Place; the loader refuses an undeclared key, or a key of another type, by name
    /// before a world exists.
    fn references(authored: &AuthoredHome) -> Vec<Reference<'_>> {
        vec![Reference {
            key: &authored.place,
            entity_type: EntityType::Place,
        }]
    }

    /// One `housed` about the person whose file it is. A subject that is not a Person, or a key that
    /// does not resolve to a Place, is refused: paths the loader has already closed.
    fn seed(
        seeding: &Seeding<'_, '_>,
        subject: EntityId,
        authored: &AuthoredHome,
    ) -> Result<Vec<Emission>, Rejection> {
        let entity_type = seeding
            .world()
            .entity(subject)
            .map(|record| record.entity_type())
            .ok_or(Rejection::PreconditionFailed)?;
        let person =
            PersonId::new(subject, entity_type).map_err(|_| Rejection::PreconditionFailed)?;
        let place = seeding
            .resolve(&authored.place, EntityType::Place)
            .ok_or(Rejection::PreconditionFailed)?;
        let place =
            PlaceId::new(place, EntityType::Place).map_err(|_| Rejection::PreconditionFailed)?;
        Ok(vec![Housed::new(person, place).emission()])
    }
}
