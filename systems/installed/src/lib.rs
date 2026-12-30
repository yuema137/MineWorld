//! The System Packs this build provides — the build's **installed set**, and its only list of packs
//! (`docs/DECISIONS.md` `ARC-33`, `docs/MODULE_SPEC.md` §3.1).
//!
//! Installing a pack is one line in this crate's `Cargo.toml` and one line below, then a rebuild.
//! Nothing else in the build learns the pack: the World Pack loader reads this list through the
//! [`Capability`] it expands to, and the pack says everything else about itself in its own
//! `impl SystemPack`. Installing puts a pack into the build; a world enables it by naming it in its
//! `systems:` list.
//!
//! The order below is the order a refusal lists the available systems in. It is not installation
//! order — a world's `systems:` list is.
//!
//! # Why this crate lives under `systems/`
//!
//! It is the list of System Packs, so installing one is an edit under `systems/` and nowhere else,
//! which is what `ARC-35` measures. Installing without a rebuild is `ARC-8`'s WASM component model,
//! outside MVP-0.
//!
//! A test (`tests/installed.rs`) holds this list and the manifest's dependencies equal, and refuses
//! two packs with one id.
//!
//! Each `extension` line is an extension catalog (`docs/DECISIONS.md` `ARC-62`): a trait one pack
//! owns, that pack's register function, and the packs that implement the trait; every host registers
//! them by composing a world. The lines today are presence's — the packs that answer what an arrival
//! actually achieves (`ARC-39`) — movement's — the packs that plan the route a walk follows through
//! a place they know the geometry of (`ARC-75`) — relationships' — the decay curves a world may
//! select by name in `configure/relationships.yaml`, none listed yet (`ARC-86`) — and happenings' — the
//! packs that contribute happening generators, empty until one is installed (`ARC-88`) — and the advance
//! stops a host runs a single-player night until, which sleep answers (`ARC-374`) — and governance's — the packs
//! whose rules a provision may change, which word that change for voters (`ARC-412`) — and presence's again:
//! the packs that say what their facts teach whoever perceived them (`ARC-405`) — and the archive's: the
//! packs that file their own facts in a world's records (`ARC-411`). A type on an
//! extension line is listed below as well,
//! and a test
//! (`tests/resolution.rs`) refuses one that is not, or one listed twice on a line. A world that does not
//! enable a listed resolver's pack is untouched by it, because a resolver answers "unchanged" where its
//! own state is absent; the first one listed (`DEP-13`) resolves only arrivals into places that carry
//! its section.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mineworld_sdk::installed! {
    perception: mineworld_presence::PerceptionProvider;
    occasions: mineworld_presence::OccasionProvider => [mineworld_conversation::ConversationSystem, mineworld_motivation::MotivationSystem, mineworld_needs::NeedsSystem, mineworld_economy::EconomySystem, mineworld_group_activity::GroupActivitySystem, mineworld_schedule::ScheduleSystem, mineworld_sleep::SleepSystem,];
    extension mineworld_presence::ArrivalResolver => mineworld_presence::register_resolvers: [mineworld_bodies::BodiesSystem,];
    extension mineworld_movement::Wayfinder => mineworld_movement::register_wayfinders: [mineworld_bodies::BodiesSystem,];
    extension mineworld_bodies::Anchoring => mineworld_bodies::register_anchorings: [mineworld_posture::PostureSystem,];
    extension mineworld_relationships::DecayCurve => mineworld_relationships::register_curves: [];
    extension mineworld_happenings::HappeningGenerator => mineworld_happenings::register_generators: [];
    extension mineworld_sdk::advance::AdvanceStop => mineworld_sdk::advance::register_stops: [mineworld_sleep::SleepSystem,];
    extension mineworld_governance::ProvisionEffects => mineworld_governance::register_effects: [mineworld_conversation::ConversationSystem, mineworld_employment::EmploymentSystem, mineworld_motivation::MotivationSystem,];
    extension mineworld_presence::LessonProvider => mineworld_presence::register_lessons: [mineworld_economy::EconomySystem, mineworld_consumption::ConsumptionSystem, mineworld_governance::GovernanceSystem, mineworld_archive::ArchiveSystem,];
    extension mineworld_archive_filing::Filer => mineworld_archive_filing::register_filers: [mineworld_governance::GovernanceSystem, mineworld_economy::EconomySystem,];
    Presence => mineworld_presence::PresenceSystem,
    Movement => mineworld_movement::MovementSystem,
    Conversation => mineworld_conversation::ConversationSystem,
    GroupActivity => mineworld_group_activity::GroupActivitySystem,
    Relationships => mineworld_relationships::RelationshipsSystem,
    Naming => mineworld_naming::NamingSystem,
    Persona => mineworld_persona::PersonaSystem,
    Schedule => mineworld_schedule::ScheduleSystem,
    Item => mineworld_item::ItemSystem,
    Inventory => mineworld_inventory::InventorySystem,
    ItemTransfer => mineworld_item_transfer::ItemTransferSystem,
    Economy => mineworld_economy::EconomySystem,
    Employment => mineworld_employment::EmploymentSystem,
    Consumption => mineworld_consumption::ConsumptionSystem,
    Bodies => mineworld_bodies::BodiesSystem,
    Calendar => mineworld_calendar::CalendarSystem,
    Weather => mineworld_weather::WeatherSystem,
    Happenings => mineworld_happenings::HappeningsSystem,
    Governance => mineworld_governance::GovernanceSystem,
    Fishing => acme_fishing::FishingSystem,
    Appearance => mineworld_appearance::AppearanceSystem,
    Attributes => mineworld_attributes::AttributesSystem,
    Posture => mineworld_posture::PostureSystem,
    Sleep => mineworld_sleep::SleepSystem,
    Needs => mineworld_needs::NeedsSystem,
    Notices => mineworld_notices::NoticesSystem,
    PriceSurvey => mineworld_price_survey::PriceSurveySystem,
    Home => mineworld_home::HomeSystem,
    Messages => mineworld_messages::MessagesSystem,
    Motivation => mineworld_motivation::MotivationSystem,
    Recollection => mineworld_recollection::RecollectionSystem,
    Archive => mineworld_archive::ArchiveSystem,
}
