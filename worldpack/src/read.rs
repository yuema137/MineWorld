//! Reading a pack off the disk, and refusing a bad one by name.
//!
//! Everything here is validation. Nothing in this module builds a [`World`](mineworld_kernel::World)
//! — that is [`crate::load`] — and the split is what makes `mineworld validate <world>` an honest
//! command rather than a partial load: a pack that reads is a pack whose files exist, parse,
//! cross-reference and ask only for capabilities this build has.
//!
//! # The order the checks run in
//!
//! ```text
//! 1  the directory exists, and world.yaml is in it
//! 2  world.yaml parses, with unknown fields refused
//! 3  the pack's id is its directory's name, and a stated `mineworld:` range admits this framework
//! 4  every system it enables exists here, and none twice
//! 4a the world's licence policy: configure/packages.yaml when configure: lists `packages`, else the
//!    default (ARC-55 note)
//! 4b its requirements resolve in this build and the pack roots, and every pack in its composition
//!    carries a licence that policy allows (ARC-54, ARC-55)
//! 4c every configure: key is listed once, and is a framework key (classes, packages) or an enabled,
//!    configurable system of this build; configure/classes.yaml decodes (ARC-64); each system's file
//!    exists and its owner's type decodes it; every file in configure/ is listed; every system a
//!    configuration requires is enabled; every data/ file it names is read; each configuration is
//!    checked against the classes (ARC-61, ARC-63)
//! 4d every directory of the world and of each required Entity Pack is a format directory,
//!    decisions:'s, or one an installed System Pack owns and the world enables (dot directories are
//!    ignored); every enabled data owner's files — shipped, then Entity Packs', then the world's —
//!    decoded by its own type, then its context built from them and its configuration (ARC-121)
//! 5  every authoring key is declared once, across places, population, items and organizations
//! 6  every declared key has its file, and every file in people/, places/, items/ and
//!    organizations/ is declared
//! 6b every required Entity Pack's item kinds, in id order, read with this world's enabled systems,
//!    self-contained, and merged into the world's items: one key namespace across every source
//!    (ARC-71)
//! 7  every person's place exists, and every seat is one of the people
//! 8  content that needs a capability has it enabled
//! 9  every passage joins two distinct declared places, each pair once, with `movement` enabled
//! 9b a town's settlement: its station hall and landmark exist and are tagged, its station group has a
//!    stop and a ticket office and is one group, and every seat can walk to it (ARC-105,
//!    crate::settlement)
//! 10 every section's owner is enabled, its file may carry it, and every entity it names is
//!    declared, of the type its owner needs (ARC-31) — what a section says was already checked as it
//!    was read, by its owner's own type — in its owner's context when it has one (ARC-121); then
//!    every entity a configuration names, the same way
//! 10b every enabled owner that resolves across subjects (ARC-121), in `systems:` order, resolves once
//!    over every file of the kinds its section is carried by — key, kind, tags and its section, never
//!    a name, a note or a location; a seed for a key that is not a subject is refused
//! ```
//!
//! The order is deliberate: each check assumes the previous one passed, so an author fixes one thing
//! at a time rather than reading a report about a file that could not be found *and* a key it
//! contains.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mineworld_authoring::{EntityClasses, OwnerContext, SectionName};
use mineworld_contracts::{EntityKey, EntityType, SystemId, WorldTime};
use mineworld_packages::{Compatibility, Composition, LicencePolicy, License, PackRoots, Version};
use serde::de::DeserializeOwned;

use crate::catalog::{AVAILABLE, Capability, LOCATION_OWNER, PASSAGE_OWNER};
use crate::configure;
use crate::content::{ContentFile, Contexts};
use crate::data;
use crate::entities::{self, ItemSource};
use crate::error::{ContentKind, Declared, PackError};
use crate::format::{
    AuthoredItem, AuthoredOrganization, AuthoredPerson, AuthoredPlace, DecisionsFile,
    FoundConfiguration, FoundSection, SectionState, WorldManifest,
};
use crate::resolution::{self, Resolutions};
use crate::settlement::{self, Settlement, SettlementCode};

/// The file every World Pack has.
pub const MANIFEST: &str = "world.yaml";

/// A World Pack's package fields, as `world.yaml` states them (`DECISIONS.md` `ARC-53`): each typed and
/// checked when present, all optional to the loader. `mineworld packs validate` requires them, through
/// `mineworld_packages::Identity::of_world`.
#[derive(Debug, Clone, Default)]
pub struct PackageFields {
    /// `world.version`.
    pub version: Option<Version>,
    /// `world.license`.
    pub license: Option<License>,
    /// `mineworld:`, already found to admit this framework.
    pub mineworld: Option<Compatibility>,
}

/// The extension a content file has. Anything else in a content directory is not content and is
/// left alone — a README belongs in a pack as much as it does anywhere else.
const CONTENT_EXTENSION: &str = "yaml";

/// A World Pack that has been read and found consistent: the content, and nothing derived from it.
///
/// Holds no [`World`](mineworld_kernel::World) and allocates no identity. Two `WorldPack`s read from
/// one directory are equal in everything a load depends on, which is what makes loading the same pack
/// twice produce the same world (`AC-12`).
#[derive(Debug, Clone)]
pub struct WorldPack {
    root: PathBuf,
    id: String,
    name: String,
    package: PackageFields,
    composition: Composition,
    systems: Vec<Capability>,
    places: BTreeMap<EntityKey, AuthoredPlace>,
    people: BTreeMap<EntityKey, AuthoredPerson>,
    items: BTreeMap<EntityKey, AuthoredItem>,
    item_sources: BTreeMap<EntityKey, ItemSource>,
    organizations: BTreeMap<EntityKey, AuthoredOrganization>,
    seats: BTreeSet<EntityKey>,
    configuration: Vec<FoundConfiguration>,
    classes: EntityClasses,
    licence_policy: LicencePolicy,
    /// `world.yaml`'s `hosting: time_scale`, if stated (`ARC-69` item 9): host pacing, never read by a pack.
    hosting_time_scale: Option<NonZeroU32>,
    /// `world.yaml`'s `begins:`, the genesis instant of a world this pack creates (`ARC-371`); 0 when unstated.
    begins: WorldTime,
    decisions: Option<DecisionsFile>,
    /// `world.yaml`'s `settlement:`, already checked (`ARC-105`); `None` when the world does not say.
    settlement: Option<Settlement>,
    /// Every enabled data owner's context (`ARC-121`), held erased: finalized after resolution,
    /// before configuration checks.
    contexts: Contexts,
    /// Every enabled resolving owner's resolution (`ARC-121` item 3), held erased: what genesis seeds
    /// in place of its sections.
    resolved: Resolutions,
}

/// The largest scale a World Pack may state: a day in 24 hours (`ARC-69` item 5).
const DAY_LENGTH_SCALE: u32 = 24;

/// The genesis instant `world.yaml`'s `begins:` states (`ARC-371`): a strict "HH:MM" on day 0, refused by
/// name otherwise; local midnight when unstated.
fn begins(manifest_path: &Path, manifest: &WorldManifest) -> Result<WorldTime, PackError> {
    let Some(text) = manifest.begins.as_deref() else {
        return Ok(WorldTime::EPOCH);
    };
    let refused = || PackError::Begins {
        path: manifest_path.to_path_buf(),
        value: text.to_owned(),
    };
    let (hours, minutes) = text.split_once(':').ok_or_else(refused)?;
    let two_digits = |part: &str| part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
    if !two_digits(hours) || !two_digits(minutes) {
        return Err(refused());
    }
    let (hours, minutes): (i64, i64) = (
        hours.parse().map_err(|_| refused())?,
        minutes.parse().map_err(|_| refused())?,
    );
    if hours >= 24 || minutes >= 60 {
        return Err(refused());
    }
    Ok(WorldTime::from_seconds(hours * 3_600 + minutes * 60))
}

/// The day-length scale a `world.yaml` states under `hosting:`, checked to lie in 1 to 24 (`ARC-69` item 9).
fn hosting_time_scale(
    manifest_path: &Path,
    manifest: &WorldManifest,
) -> Result<Option<NonZeroU32>, PackError> {
    let Some(value) = manifest
        .hosting
        .as_ref()
        .and_then(|hosting| hosting.time_scale)
    else {
        return Ok(None);
    };
    if !(1..=DAY_LENGTH_SCALE).contains(&value) {
        return Err(PackError::HostingTimeScale {
            path: manifest_path.to_path_buf(),
            value,
        });
    }
    Ok(NonZeroU32::new(value))
}

impl WorldPack {
    /// Reads the pack in `root` and validates it, or says what is wrong and where — resolving its
    /// requirements in this build alone, with no pack root. A world without `requires:` reads exactly
    /// as it did before requirements existed.
    pub fn read(root: impl Into<PathBuf>) -> Result<Self, PackError> {
        Self::read_with(root, &PackRoots::none())
    }

    /// As [`WorldPack::read`], resolving the world's requirements in this build and in `roots`
    /// (`DECISIONS.md` `ARC-54`).
    pub fn read_with(root: impl Into<PathBuf>, roots: &PackRoots) -> Result<Self, PackError> {
        let root = root.into();
        if !root.is_dir() {
            return Err(PackError::NotAPackDirectory { path: root });
        }

        let manifest_path = root.join(MANIFEST);
        let manifest: WorldManifest = parse(&manifest_path, "world")?;
        let hosting_time_scale = hosting_time_scale(&manifest_path, &manifest)?;
        let begins = begins(&manifest_path, &manifest)?;

        check_pack_id(&root, &manifest.world.id)?;
        if let Some(range) = &manifest.mineworld {
            range
                .require_framework()
                .map_err(|refusal| PackError::FrameworkNotSupported {
                    path: manifest_path.clone(),
                    refusal: Box::new(refusal),
                })?;
        }
        let systems = resolve_systems(&manifest.systems)?;
        if let Some(decisions) = &manifest.decisions {
            check_decisions_file(&root, &manifest_path, decisions)?;
        }
        let licence_policy = configure::licence_policy(&root, &manifest.configure)?;
        let composition = crate::requirements::resolve(
            &manifest_path,
            &manifest,
            &systems,
            roots,
            &licence_policy,
        )?;
        // A section may name an extension catalog's entry (a decay curve, `ARC-86`), checked while it
        // decodes, so the build's catalogs are registered first — as `compose` does, idempotently.
        Capability::register_extensions();
        let (classes, configuration) = configure::read(&root, &manifest.configure, &systems)?;
        let contexts = data::read(&root, &manifest, &composition, &systems, &configuration)?;
        check_keys_are_declared_once(&manifest)?;

        let places = read_content(&root, &manifest.places, ContentKind::Place, |text| {
            serde_saphyr::with_deserializer_from_str(text, |file| {
                ContentFile::new(ContentKind::Place, &systems, &contexts).place(file)
            })
        })?;
        let people = read_content(&root, &manifest.population, ContentKind::Person, |text| {
            serde_saphyr::with_deserializer_from_str(text, |file| {
                ContentFile::new(ContentKind::Person, &systems, &contexts).person(file)
            })
        })?;
        let items = read_content(&root, &manifest.items, ContentKind::Item, |text| {
            serde_saphyr::with_deserializer_from_str(text, |file| {
                ContentFile::new(ContentKind::Item, &systems, &contexts).item(file)
            })
        })?;
        let organizations = read_content(
            &root,
            &manifest.organizations,
            ContentKind::Organization,
            |text| {
                serde_saphyr::with_deserializer_from_str(text, |file| {
                    ContentFile::new(ContentKind::Organization, &systems, &contexts)
                        .organization(file)
                })
            },
        )?;
        for (kind, declared, list) in [
            (ContentKind::Place, &manifest.places, Declared::Places),
            (
                ContentKind::Person,
                &manifest.population,
                Declared::Population,
            ),
            (ContentKind::Item, &manifest.items, Declared::Items),
            (
                ContentKind::Organization,
                &manifest.organizations,
                Declared::Organizations,
            ),
        ] {
            check_nothing_undeclared(&root, kind, declared, list)?;
        }
        let (items, item_sources) =
            entities::compose(&manifest, &composition, &systems, &contexts, items)?;

        let seats = seats_of(&manifest, &people)?;
        check_locations(&root, &people, &places, &systems)?;
        check_passages(&root, &places, &systems)?;
        if let Some(settlement) = &manifest.settlement {
            let place_path =
                |kind: ContentKind, key: &EntityKey| content_path(&root, kind, key.as_str());
            settlement::check(
                settlement,
                &settlement::Town {
                    manifest_path: &manifest_path,
                    place_path: &place_path,
                    places: &places,
                    people: &people,
                    seats: &seats,
                    systems: &systems,
                },
            )?;
        }

        let mut pack = Self {
            root,
            id: manifest.world.id,
            name: manifest.world.name,
            package: PackageFields {
                version: manifest.world.version,
                license: manifest.world.license,
                mineworld: manifest.mineworld,
            },
            composition,
            systems,
            places,
            people,
            items,
            item_sources,
            organizations,
            seats,
            configuration,
            classes,
            licence_policy,
            hosting_time_scale,
            begins,
            decisions: manifest.decisions,
            settlement: manifest.settlement,
            contexts,
            resolved: Resolutions::new(),
        };
        check_sections(&pack)?;
        resolution::finalize(&mut pack)?;
        configure::check_references(&pack)?;
        Ok(pack)
    }

    /// The world's resolved composition (`DECISIONS.md` `ARC-54`): each requirement with the pack that
    /// met it, each enabled system's pack — for `mineworld validate` and `mineworld packs` only. Nothing
    /// that builds a world reads it: it is not world state.
    pub fn composition(&self) -> &Composition {
        &self.composition
    }

    /// Whether this world is a town, as `world.yaml`'s `settlement:` says and the loader checked
    /// (`ARC-105`); `None` when the world does not say.
    pub fn settlement(&self) -> Option<&Settlement> {
        self.settlement.as_ref()
    }

    /// The world's settlement, or `SETTLEMENT_UNDECLARED` naming `world.yaml`: the authoring gate of
    /// `mineworld validate` and `mineworld packs validate` (`MODULE_SPEC.md` §4.3). `run` and `server`
    /// never call it.
    pub fn require_settlement(&self) -> Result<&Settlement, PackError> {
        self.settlement.as_ref().ok_or_else(|| PackError::Settlement {
            code: SettlementCode::Undeclared,
            path: self.root.join(MANIFEST),
            key: None,
            detail: "world.yaml does not say whether this world is a town: add `settlement: { kind: \
                     town, station: <place>, landmark: <place> }` or `settlement: { kind: none }` \
                     (MODULE_SPEC.md §4.3)"
                .to_owned(),
        })
    }

    /// What each section's owner would tell an author about it — information `mineworld validate`
    /// prints, never a refusal (`AuthoredSection::notes`): `(file key, section, note)`, in the order
    /// sections are seeded (items', organizations', places', people's, each in key order).
    pub fn notes(&self) -> Vec<(EntityKey, SectionName, String)> {
        let tags = |kind: ContentKind, key: &EntityKey| match kind {
            ContentKind::Item => self.items.get(key).map(|item| &item.tags),
            ContentKind::Organization => self.organizations.get(key).map(|org| &org.tags),
            ContentKind::Place => self.places.get(key).map(|place| &place.tags),
            ContentKind::Person => self.people.get(key).map(|person| &person.tags),
        };
        let mut notes = Vec::new();
        for (kind, key, sections) in self.sectioned_files() {
            let Some(tags) = tags(kind, key) else {
                continue;
            };
            for section in sections {
                if let SectionState::Decoded(content) = &section.state {
                    for note in content.notes(tags) {
                        notes.push((key.clone(), section.name, note));
                    }
                }
            }
        }
        notes
    }

    /// The directory this pack was read from.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The pack's id, which is its directory's name.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// What the world is called, for a person.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The package fields `world.yaml` states (`DECISIONS.md` `ARC-53`), each already checked —
    /// for `mineworld packs` only. Nothing that builds a world reads them: they are not world state.
    pub fn package_fields(&self) -> &PackageFields {
        &self.package
    }

    /// The systems this world enables, in the order the pack states — which is installation order,
    /// and therefore reduction order.
    pub fn systems(&self) -> &[Capability] {
        &self.systems
    }

    /// The places, in key order.
    pub fn places(&self) -> &BTreeMap<EntityKey, AuthoredPlace> {
        &self.places
    }

    /// The people, in key order.
    pub fn people(&self) -> &BTreeMap<EntityKey, AuthoredPerson> {
        &self.people
    }

    /// The item kinds, in key order (`ARC-36`): the world's own and every required Entity Pack's,
    /// composed (`ARC-71`).
    pub fn items(&self) -> &BTreeMap<EntityKey, AuthoredItem> {
        &self.items
    }

    /// The pack a content file belongs to: the Entity Pack's id for a kind it declared, this world's
    /// otherwise — a kind's `source_pack` (`ARC-71` point 7).
    pub(crate) fn source_pack(&self, kind: ContentKind, key: &EntityKey) -> &str {
        match self.item_source(kind, key) {
            Some(ItemSource::EntityPack { id, .. }) => id,
            Some(ItemSource::World) | None => &self.id,
        }
    }

    /// The file a key's content was read from: in a required Entity Pack's directory for a kind it
    /// declared, in this world's otherwise — for every refusal that names a content file.
    pub(crate) fn source_file(&self, kind: ContentKind, key: &EntityKey) -> PathBuf {
        match self.item_source(kind, key) {
            Some(ItemSource::EntityPack { dir, .. }) => entities::item_file(dir, key),
            Some(ItemSource::World) | None => content_path(&self.root, kind, key.as_str()),
        }
    }

    fn item_source(&self, kind: ContentKind, key: &EntityKey) -> Option<&ItemSource> {
        match kind {
            ContentKind::Item => self.item_sources.get(key),
            ContentKind::Person | ContentKind::Place | ContentKind::Organization => None,
        }
    }

    /// The organizations, in key order.
    pub fn organizations(&self) -> &BTreeMap<EntityKey, AuthoredOrganization> {
        &self.organizations
    }

    /// The seats a client may occupy, in key order.
    pub fn seats(&self) -> &BTreeSet<EntityKey> {
        &self.seats
    }

    /// The instant a world this pack creates begins at: `world.yaml`'s `begins:` on day 0 (`ARC-371`),
    /// local midnight when unstated. A saved world keeps the instant it was created at.
    pub const fn begins(&self) -> WorldTime {
        self.begins
    }

    /// The time scale this world's `world.yaml` states for a host (`hosting: time_scale`, `ARC-69` item 9),
    /// if it states one. Host pacing: the world's state, and every rule, is the same at any scale.
    pub fn hosting_time_scale(&self) -> Option<NonZeroU32> {
        self.hosting_time_scale
    }

    /// The System Packs this world configures, each decoded by its owner, in `configure:` order —
    /// which is seeding order (`DECISIONS.md` `ARC-61`).
    pub fn configuration(&self) -> &[FoundConfiguration] {
        &self.configuration
    }

    /// The decision list `world.yaml` names (`DECISIONS.md` `ARC-84`), as written and as a path under
    /// the pack's root — checked to exist inside the pack, never parsed here. Not world state: hosts
    /// read it through `mineworld-decision`.
    pub fn decisions(&self) -> Option<(&DecisionsFile, PathBuf)> {
        self.decisions
            .as_ref()
            .map(|file| (file, file.path_under(&self.root)))
    }

    /// The context of an enabled System Pack that owns data (`DECISIONS.md` `ARC-121`): every data file of
    /// the world's composition and its configuration, as the owner built it. [`None`] for a pack that owns
    /// no data or that the world does not enable. For the owner's tools, which downcast
    /// [`OwnerContext::as_any`] to the owner's own type; nothing that builds a world reads it here.
    pub fn context(&self, owner: Capability) -> Option<&Arc<dyn OwnerContext>> {
        self.contexts.get(&owner)
    }

    /// The world's entity classes (`DECISIONS.md` `ARC-64`): `configure/classes.yaml`, or none.
    pub fn classes(&self) -> &EntityClasses {
        &self.classes
    }

    /// The licence policy this world's packs are judged by (`ARC-55` note): its
    /// `configure/packages.yaml`, or the default. Not world state.
    pub fn licence_policy(&self) -> &LicencePolicy {
        &self.licence_policy
    }

    /// Every content file's sections, in the one order every per-file pass uses: items', then
    /// organizations', then places', then people's, each in key order (`ARC-36` item 7).
    ///
    /// The loader refuses sections in this order and seeds them in this order, so the first refusal
    /// and the genesis log are the same statement. What a person's or a place's section may name is
    /// seeded before it; a pack with no items or organizations yields exactly places then people.
    pub(crate) fn sectioned_files(
        &self,
    ) -> impl Iterator<Item = (ContentKind, &EntityKey, &Vec<FoundSection>)> {
        let items = self
            .items
            .iter()
            .map(|(key, item)| (ContentKind::Item, key, &item.sections));
        let organizations = self
            .organizations
            .iter()
            .map(|(key, organization)| (ContentKind::Organization, key, &organization.sections));
        let places = self
            .places
            .iter()
            .map(|(key, place)| (ContentKind::Place, key, &place.sections));
        let people = self
            .people
            .iter()
            .map(|(key, person)| (ContentKind::Person, key, &person.sections));
        items.chain(organizations).chain(places).chain(people)
    }

    /// A pack built in memory, for this crate's own tests of what no installed pack can show yet: a
    /// section on an item or organization file (F-22). Never read from disk and never checked.
    #[cfg(test)]
    pub(crate) fn in_memory(
        systems: Vec<Capability>,
        places: BTreeMap<EntityKey, AuthoredPlace>,
        people: BTreeMap<EntityKey, AuthoredPerson>,
        items: BTreeMap<EntityKey, AuthoredItem>,
        organizations: BTreeMap<EntityKey, AuthoredOrganization>,
    ) -> Self {
        Self {
            root: PathBuf::from("in-memory"),
            id: "in-memory".to_owned(),
            name: "In Memory".to_owned(),
            package: PackageFields::default(),
            composition: Composition {
                framework: mineworld_packages::framework_version(),
                mineworld: None,
                required: Vec::new(),
                systems: Vec::new(),
            },
            systems,
            places,
            people,
            item_sources: items
                .keys()
                .map(|key| (key.clone(), ItemSource::World))
                .collect(),
            items,
            organizations,
            seats: BTreeSet::new(),
            configuration: Vec::new(),
            classes: EntityClasses::default(),
            licence_policy: LicencePolicy::default(),
            hosting_time_scale: None,
            begins: WorldTime::EPOCH,
            decisions: None,
            settlement: None,
            contexts: Contexts::new(),
            resolved: Resolutions::new(),
        }
    }

    /// Publish final contexts and seeds together, only after all owners have resolved and validated.
    pub(crate) fn install_resolutions(&mut self, resolved: Resolutions) -> Result<(), PackError> {
        let contexts = resolution::final_contexts(&resolved)?;
        self.contexts.extend(contexts);
        self.resolved = resolved;
        Ok(())
    }

    /// The same in-memory pack, with probe resolutions (`crate::load`'s tests).
    #[cfg(test)]
    pub(crate) fn with_resolved(mut self, resolved: Resolutions) -> Self {
        self.resolved = resolved;
        self
    }

    /// The same in-memory pack, with probe data contexts (`crate::load`'s and `crate::configure`'s
    /// tests of `ARC-121` item 5).
    #[cfg(test)]
    pub(crate) fn with_contexts(mut self, contexts: Contexts) -> Self {
        self.contexts = contexts;
        self
    }

    /// Every resolving owner's resolution, by owner (`ARC-121` item 3): what genesis seeds in place of
    /// the owner's sections. Empty in a world with no resolving owner.
    pub(crate) fn resolved(&self) -> &Resolutions {
        &self.resolved
    }

    /// The same in-memory pack, configured with probe configurations (`crate::configure`'s tests).
    #[cfg(test)]
    pub(crate) fn with_configuration(mut self, configuration: Vec<FoundConfiguration>) -> Self {
        self.configuration = configuration;
        self
    }

    /// Every declared key and the entity type it will be: one namespace across the four lists.
    pub(crate) fn declared_entities(&self) -> BTreeMap<&EntityKey, EntityType> {
        let places = self.places.keys().map(|key| (key, EntityType::Place));
        let people = self.people.keys().map(|key| (key, EntityType::Person));
        let items = self.items.keys().map(|key| (key, EntityType::Item));
        let organizations = self
            .organizations
            .keys()
            .map(|key| (key, EntityType::Organization));
        places
            .chain(people)
            .chain(items)
            .chain(organizations)
            .collect()
    }
}

/// Reads and parses one file, or reports the file that could not be read or did not parse.
///
/// The parser's report becomes the error's detail unaltered: it carries the line, the column and an
/// excerpt, and rewriting it in this crate's words would lose exactly the part an author needs.
pub(crate) fn parse<T: DeserializeOwned>(path: &Path, kind: &'static str) -> Result<T, PackError> {
    parse_with(path, kind, |text| serde_saphyr::from_str(text))
}

/// [`parse`], with the decoding supplied: a content file is decoded through a seed that knows which
/// sections this build's packs own ([`ContentFile`]), a configuration file by its owner's type
/// (`crate::configure`), and a data file by its owner's (`crate::data`). `serde-saphyr` is called from
/// this module, `crate::configure`, `crate::entities` and `crate::data` only (`DEP-10`).
pub(crate) fn parse_with<T>(
    path: &Path,
    kind: &'static str,
    decode: impl FnOnce(&str) -> Result<T, serde_saphyr::Error>,
) -> Result<T, PackError> {
    if !path.exists() {
        return Err(PackError::FileMissing {
            path: path.to_path_buf(),
        });
    }
    let text = std::fs::read_to_string(path).map_err(|source| PackError::Unreadable {
        path: path.to_path_buf(),
        source,
    })?;
    decode(&text).map_err(|error| PackError::Malformed {
        path: path.to_path_buf(),
        kind,
        detail: error.to_string(),
    })
}

/// `decisions:` names a file of this pack: present, and inside the pack once its links are followed. Its
/// content is not this crate's (`pr-dl-a-decision-list.md` SD-DLa-3).
fn check_decisions_file(
    root: &Path,
    manifest: &Path,
    decisions: &DecisionsFile,
) -> Result<(), PackError> {
    let path = decisions.path_under(root);
    if !path.is_file() {
        return Err(PackError::DecisionsFileMissing {
            file: decisions.to_string(),
            path: manifest.to_path_buf(),
        });
    }
    let unreadable = |source| PackError::Unreadable {
        path: path.clone(),
        source,
    };
    let real = path.canonicalize().map_err(unreadable)?;
    let pack = root.canonicalize().map_err(unreadable)?;
    if !real.starts_with(&pack) {
        return Err(PackError::DecisionsOutsidePack {
            file: decisions.to_string(),
            path: manifest.to_path_buf(),
        });
    }
    Ok(())
}

/// A pack's id is its directory's name, or it has two identities and therefore none.
fn check_pack_id(root: &Path, declared: &str) -> Result<(), PackError> {
    let canonical = root
        .canonicalize()
        .map_err(|source| PackError::Unreadable {
            path: root.to_path_buf(),
            source,
        })?;
    let directory = canonical
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    if directory == declared {
        return Ok(());
    }
    Err(PackError::PackIdIsNotItsDirectory {
        declared: declared.to_owned(),
        directory,
    })
}

/// Every enabled system exists in this build, and none is named twice.
fn resolve_systems(declared: &[SystemId]) -> Result<Vec<Capability>, PackError> {
    let mut resolved = Vec::with_capacity(declared.len());
    let mut seen = BTreeSet::new();
    for name in declared {
        let capability = Capability::resolve(name).ok_or_else(|| PackError::UnknownSystem {
            system: name.clone(),
            available: names(AVAILABLE.into_iter().map(Capability::id)),
        })?;
        if !seen.insert(capability) {
            return Err(PackError::SystemDeclaredTwice {
                system: name.clone(),
            });
        }
        resolved.push(capability);
    }
    Ok(resolved)
}

/// One key, one entity, across all four lists. A repeat is refused rather than merged, because a key
/// is how authored content refers to an entity and the kernel refuses the second entity claiming one.
fn check_keys_are_declared_once(manifest: &WorldManifest) -> Result<(), PackError> {
    let mut seen: BTreeMap<&EntityKey, Declared> = BTreeMap::new();
    let lists = [
        (&manifest.places, Declared::Places),
        (&manifest.population, Declared::Population),
        (&manifest.items, Declared::Items),
        (&manifest.organizations, Declared::Organizations),
    ];
    let entities = lists
        .into_iter()
        .flat_map(|(keys, list)| keys.iter().map(move |key| (key, list)));
    for (key, list) in entities {
        if let Some(first) = seen.insert(key, list) {
            return Err(PackError::KeyDeclaredTwice {
                key: key.clone(),
                first,
                second: list,
            });
        }
    }

    // Seats are checked among themselves: a seat *is* one of the people, so a seat repeating a
    // population key is the normal case, not a clash.
    let mut seats = BTreeSet::new();
    for seat in &manifest.seats {
        if !seats.insert(seat) {
            return Err(PackError::KeyDeclaredTwice {
                key: seat.clone(),
                first: Declared::Seats,
                second: Declared::Seats,
            });
        }
    }
    Ok(())
}

/// Reads the file each declared key names.
fn read_content<T>(
    root: &Path,
    declared: &[EntityKey],
    kind: ContentKind,
    decode: impl Fn(&str) -> Result<T, serde_saphyr::Error>,
) -> Result<BTreeMap<EntityKey, T>, PackError> {
    let mut content = BTreeMap::new();
    for key in declared {
        let path = content_path(root, kind, key.as_str());
        if !path.exists() {
            return Err(PackError::ContentFileMissing {
                key: key.clone(),
                kind,
                path,
            });
        }
        content.insert(key.clone(), parse_with(&path, kind.describes(), &decode)?);
    }
    Ok(content)
}

/// Nothing in a content directory is left out of the manifest.
///
/// The commonest authoring mistake this format admits: write `people/carol.yaml`, forget to add
/// `carol` to `population`, and get a world with no Carol in it and nothing to explain why. Only
/// `.yaml` files are considered content; a README or a subdirectory is not.
fn check_nothing_undeclared(
    root: &Path,
    kind: ContentKind,
    declared: &[EntityKey],
    list: Declared,
) -> Result<(), PackError> {
    let directory = root.join(kind.directory());
    if !directory.is_dir() {
        return Ok(());
    }
    let entries = std::fs::read_dir(&directory).map_err(|source| PackError::Unreadable {
        path: directory.clone(),
        source,
    })?;

    // Collected and sorted, so that a pack with two undeclared files is refused for the same one on
    // every machine: `read_dir` order is the filesystem's, and a refusal that varied between runs
    // would be a refusal an author cannot reproduce.
    let mut found = BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|source| PackError::Unreadable {
            path: directory.clone(),
            source,
        })?;
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some(CONTENT_EXTENSION) {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) {
            found.insert(stem.to_owned());
        }
    }

    let declared: BTreeSet<&str> = declared.iter().map(EntityKey::as_str).collect();
    for stem in &found {
        if !declared.contains(stem.as_str()) {
            return Err(PackError::ContentFileNotDeclared {
                key: stem.clone(),
                kind,
                list,
                path: content_path(root, kind, stem),
            });
        }
    }
    Ok(())
}

/// Every seat is one of this pack's people.
fn seats_of(
    manifest: &WorldManifest,
    people: &BTreeMap<EntityKey, AuthoredPerson>,
) -> Result<BTreeSet<EntityKey>, PackError> {
    let mut seats = BTreeSet::new();
    for seat in &manifest.seats {
        if !people.contains_key(seat) {
            return Err(PackError::SeatIsNotOneOfThePeople { seat: seat.clone() });
        }
        seats.insert(seat.clone());
    }
    Ok(seats)
}

/// Every authored location names a place this pack has, and asks for a capability it enabled.
fn check_locations(
    root: &Path,
    people: &BTreeMap<EntityKey, AuthoredPerson>,
    places: &BTreeMap<EntityKey, AuthoredPlace>,
    systems: &[Capability],
) -> Result<(), PackError> {
    for (key, person) in people {
        let Some(location) = &person.location else {
            continue;
        };
        let path = content_path(root, ContentKind::Person, key.as_str());
        if !places.contains_key(&location.place) {
            return Err(PackError::PersonInUnknownPlace {
                person: key.clone(),
                place: location.place.clone(),
                known: names(places.keys().cloned()),
                path,
            });
        }
        if !systems.contains(&LOCATION_OWNER) {
            return Err(PackError::ContentNeedsASystem {
                subject: key.clone(),
                content: "location",
                system: LOCATION_OWNER.id(),
                path,
            });
        }
    }
    Ok(())
}

/// Every passage joins two distinct places this pack has, each pair is joined once, and the pack
/// enables the system that owns passages.
fn check_passages(
    root: &Path,
    places: &BTreeMap<EntityKey, AuthoredPlace>,
    systems: &[Capability],
) -> Result<(), PackError> {
    let mut joined = BTreeSet::new();
    for (key, place) in places {
        let path = content_path(root, ContentKind::Place, key.as_str());
        for passage in &place.passages {
            if !places.contains_key(&passage.to) {
                return Err(PackError::PassageToUnknownPlace {
                    place: key.clone(),
                    to: passage.to.clone(),
                    known: names(places.keys().cloned()),
                    path,
                });
            }
            if passage.to == *key {
                return Err(PackError::PassageToItself {
                    place: key.clone(),
                    path,
                });
            }
            let pair = if *key < passage.to {
                (key.clone(), passage.to.clone())
            } else {
                (passage.to.clone(), key.clone())
            };
            if !joined.insert(pair.clone()) {
                return Err(PackError::PassageStatedTwice {
                    first: pair.0,
                    second: pair.1,
                    path,
                });
            }
            if !systems.contains(&PASSAGE_OWNER) {
                return Err(PackError::ContentNeedsASystem {
                    subject: key.clone(),
                    content: "passage",
                    system: PASSAGE_OWNER.id(),
                    path,
                });
            }
        }
    }
    Ok(())
}

/// Every section is owned by an enabled pack, sits in a kind of file its owner lets carry it, and
/// names only entities this pack declares, of the type its owner needs (`ARC-31`).
///
/// What a section *says* was checked as it was read, by its owner's own type; this checks only what
/// every section shares. Files are checked in [`WorldPack::sectioned_files`]' order, so the first
/// refusal is the same on every machine. A reference is accepted iff its key is declared in the list of
/// the type it requires (`ARC-36` item 5).
pub(crate) fn check_sections(pack: &WorldPack) -> Result<(), PackError> {
    let declared_entities = pack.declared_entities();
    for (kind, subject, sections) in pack.sectioned_files() {
        let path = pack.source_file(kind, subject);
        for section in sections {
            let content = match &section.state {
                SectionState::Decoded(content) => content,
                SectionState::OwnerNotEnabled => {
                    return Err(PackError::ContentNeedsASystem {
                        subject: subject.clone(),
                        content: section.name.as_str(),
                        system: section.owner.id(),
                        path,
                    });
                }
                SectionState::NotCarriedHere => {
                    return Err(not_carried_here(subject, section, kind, path));
                }
            };
            for requires in content.requires() {
                if !pack.systems.iter().any(|system| system.id() == requires) {
                    return Err(PackError::SectionRequiresSystem {
                        subject: subject.clone(),
                        section: section.name,
                        system: section.owner.id(),
                        requires,
                        path,
                    });
                }
            }
            for reference in content.references() {
                let declared = declared_entities.get(reference.key) == Some(&reference.entity_type);
                if !declared {
                    return Err(PackError::SectionNamesUnknownEntity {
                        subject: subject.clone(),
                        section: section.name,
                        key: reference.key.clone(),
                        expected: reference.entity_type,
                        path,
                    });
                }
            }
        }
    }
    Ok(())
}

/// The refusal of a section found in a kind of file its owner does not let carry it, listing the kinds
/// that may.
pub(crate) fn not_carried_here(
    subject: &EntityKey,
    section: &FoundSection,
    kind: ContentKind,
    path: PathBuf,
) -> PackError {
    let carried_by = section
        .owner
        .section()
        .map(|owner| {
            owner
                .carried_by
                .iter()
                .map(|kind| kind.describes())
                .collect::<Vec<_>>()
                .join(" and ")
        })
        .unwrap_or_default();
    PackError::SectionNotCarriedHere {
        subject: subject.clone(),
        section: section.name,
        kind,
        carried_by,
        path,
    }
}

/// Where a content file lives, from the key that names it.
fn content_path(root: &Path, kind: ContentKind, key: &str) -> PathBuf {
    root.join(kind.directory())
        .join(format!("{key}.{CONTENT_EXTENSION}"))
}

/// A list of names for a person to read, in the order given.
fn names(values: impl IntoIterator<Item = impl core::fmt::Display>) -> String {
    let listed: Vec<String> = values
        .into_iter()
        .map(|value| format!("'{value}'"))
        .collect();
    if listed.is_empty() {
        "none".to_owned()
    } else {
        listed.join(", ")
    }
}
