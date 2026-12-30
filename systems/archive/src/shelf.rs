//! Where entries are kept (`ARC-410`): this pack's Processes, changed only by its own reductions.
//!
//! ```text
//! archive        one: the collections, and for each heading its pages, how many entries it holds and
//!                the next entry's number. Written when an entry or a page is added or leaves.
//! archive-page   at most 64 entries of one heading. Written when one of its entries changes.
//! ```
//!
//! An entry that gets a new version moves to its heading's newest page, so pages run from old to new
//! and a look-up reads only the newest, however large the archive is. A page is stored as two JSON
//! lines, the index and the entries: finding one entry among thousands reads the indexes alone.

use mineworld_archive_filing::{Filed, Filing, FilingKey, Statement, Topic};
use mineworld_contracts::{
    OrganizationId, PlaceId, ProcessId, ProcessTypeId, WordingRef, WorldTime,
};
use mineworld_kernel::{KernelError, ProcessKind, ProcessStart, WorldRead, WorldView};
use serde::{Deserialize, Serialize};

use crate::codec;
use crate::ids::{CollectionId, HeadingId};
use crate::system::ArchiveSystem;
use crate::title;

/// How many entries one page holds: storage, which no person can tell.
const PAGE_ENTRIES: usize = 64;

/// One collection as the world configured it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Collection {
    /// Its id.
    pub id: CollectionId,
    /// What people call it.
    pub title: String,
    /// The Places it is kept at.
    pub kept_at: Vec<PlaceId>,
    /// World minutes spent finding the papers.
    pub search_minutes: u32,
    /// How many words a minute are read.
    pub reading_words_per_minute: u32,
    /// The most entries one look-up reads.
    pub results: u32,
    /// The most entries kept under one heading.
    pub keep_entries: u32,
    /// The most versions kept of one entry, the current one included.
    pub keep_versions: u32,
    /// Its headings, in the order they are offered.
    pub headings: Vec<Heading>,
}

/// One heading of a collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Heading {
    /// Its id.
    pub id: HeadingId,
    /// What people call it.
    pub title: String,
    /// The topics it lists.
    pub files: Vec<Topic>,
}

/// The kind of process the archive's register is.
#[derive(Debug)]
pub struct ArchiveProcess;

impl ProcessKind for ArchiveProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("archive");
    type Owner = ArchiveSystem;
}

/// The kind of process one page of entries is.
#[derive(Debug)]
pub struct PageProcess;

impl ProcessKind for PageProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("archive-page");
    type Owner = ArchiveSystem;
}

/// The register: what the world keeps, and where each heading's entries are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Register {
    collections: Vec<Collection>,
    shelves: Vec<Shelf>,
}

/// One heading's pages, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Shelf {
    collection: CollectionId,
    heading: HeadingId,
    pages: Vec<ProcessId>,
    entries: u32,
    next: u32,
}

/// What a page's first line says of each of its entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Indexed {
    topic: Topic,
    key: FilingKey,
    number: u32,
    filed_at: WorldTime,
}

/// One entry: what is on record under one key, and what was before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    number: u32,
    current: Version,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    earlier: Vec<Version>,
    versions: u32,
}

/// What an entry said from one instant on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    /// The title as it was printed.
    pub title: String,
    /// The text, `{n}` for the value `n`.
    pub text: String,
    /// The values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<WordingRef>,
    /// The organization whose position it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<OrganizationId>,
    /// When it was filed, or withdrawn.
    pub filed_at: WorldTime,
    /// Whether it says that this no longer holds.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub withdrawn: bool,
}

impl Entry {
    /// Its number under its heading; no number is used twice.
    pub const fn number(&self) -> u32 {
        self.number
    }

    /// What is on record now.
    pub const fn current(&self) -> &Version {
        &self.current
    }

    /// The versions before, oldest first, as far as they are kept.
    pub fn earlier(&self) -> &[Version] {
        &self.earlier
    }

    /// What is on record now, alone.
    pub(crate) fn into_current(self) -> Version {
        self.current
    }

    /// How many versions there ever were.
    pub const fn versions(&self) -> u32 {
        self.versions
    }
}

impl Version {
    fn of(world: &WorldRead<'_>, statement: &Statement) -> Self {
        Self {
            title: title::printed(world, &statement.title),
            text: statement.text.clone(),
            values: statement.values.clone(),
            by: statement.by,
            filed_at: world.at(),
            withdrawn: false,
        }
    }

    /// Whether both say the same, whenever they were filed.
    fn says_as(&self, other: &Self) -> bool {
        let same_time = Self {
            filed_at: self.filed_at,
            ..other.clone()
        };
        *self == same_time
    }
}

impl Register {
    pub(crate) fn of(collections: Vec<Collection>) -> Self {
        let shelves = collections
            .iter()
            .flat_map(|collection| {
                collection.headings.iter().map(|heading| Shelf {
                    collection: collection.id.clone(),
                    heading: heading.id.clone(),
                    pages: Vec::new(),
                    entries: 0,
                    next: 1,
                })
            })
            .collect();
        Self {
            collections,
            shelves,
        }
    }

    /// The register and its process, once the world is configured.
    pub(crate) fn read(world: &WorldRead<'_>) -> Option<(ProcessId, Self)> {
        let process = world
            .processes()
            .find(|process| *process.process_type() == ArchiveProcess::PROCESS_TYPE)?;
        let state = process.state_for::<ArchiveProcess>().ok()?;
        let register = serde_json::from_slice(state).expect("this pack wrote its register");
        Some((process.id(), register))
    }

    /// The shelves whose heading lists `topic`, with what their collection keeps: entries, versions.
    fn listing(&self, topic: &Topic) -> Vec<(usize, u32, u32)> {
        self.shelves
            .iter()
            .enumerate()
            .filter_map(|(at, shelf)| {
                let held = |collection: &&Collection| collection.id == shelf.collection;
                let collection = self.collections.iter().find(held)?;
                collection
                    .headings
                    .iter()
                    .any(|heading| heading.id == shelf.heading && heading.files.contains(topic))
                    .then_some((at, collection.keep_entries, collection.keep_versions))
            })
            .collect()
    }

    pub(crate) fn collection(&self, id: &CollectionId) -> Option<&Collection> {
        self.collections
            .iter()
            .find(|collection| collection.id == *id)
    }

    /// The collections kept at `place`, in the world's order.
    pub(crate) fn kept_at(&self, place: PlaceId) -> impl Iterator<Item = &Collection> {
        self.collections
            .iter()
            .filter(move |collection| collection.kept_at.contains(&place))
    }

    fn shelf(&self, collection: &CollectionId, heading: &HeadingId) -> Option<&Shelf> {
        self.shelves
            .iter()
            .find(|shelf| shelf.collection == *collection && shelf.heading == *heading)
    }

    /// How many entries stand under a heading, and the `most` filed last, newest first; of those filed at one
    /// instant, the higher number.
    pub(crate) fn shown(
        &self,
        world: &WorldRead<'_>,
        collection: &CollectionId,
        heading: &HeadingId,
        most: usize,
    ) -> (u32, Vec<Entry>) {
        self.shelf(collection, heading)
            .map_or((0, Vec::new()), |shelf| {
                (shelf.entries, shelf.newest(world, most))
            })
    }

    /// When something was last filed under a heading.
    pub(crate) fn last_filed(
        &self,
        world: &WorldRead<'_>,
        collection: &CollectionId,
        heading: &HeadingId,
    ) -> Option<WorldTime> {
        let newest = self.shelf(collection, heading)?.pages.last()?;
        let index = Page::index(world, *newest);
        index.iter().map(|entry| entry.filed_at).max()
    }

    /// Whether `filing` would change what is on record anywhere. A pack may state its position again.
    pub(crate) fn changed_by(&self, world: &WorldRead<'_>, filing: &Filing) -> bool {
        self.listing(&filing.topic).into_iter().any(|(at, _, _)| {
            let shelf = &self.shelves[at];
            let page = shelf
                .find(world, filing)
                .map(|(page, slot)| (Page::read(world, shelf.pages[page]), slot));
            let held = page.as_ref().map(|(page, slot)| &page.entries[*slot]);
            amended(world, held, filing).is_some()
        })
    }
}

/// The version `filing` makes of `held`; none when it says what is on record already, or withdraws
/// what is not.
fn amended(world: &WorldRead<'_>, held: Option<&Entry>, filing: &Filing) -> Option<Version> {
    let next = match &filing.filed {
        Filed::Current(statement) => Version::of(world, statement),
        Filed::Withdrawn => Version {
            filed_at: world.at(),
            withdrawn: true,
            ..held?.current.clone()
        },
    };
    let same = held.is_some_and(|entry| entry.current.says_as(&next));
    (!same).then_some(next)
}

/// A page, decoded whole. The two lists run in step.
struct Page {
    index: Vec<Indexed>,
    entries: Vec<Entry>,
}

impl Page {
    /// The index and the entries as stored, borrowed: an observation reads the index of a full page.
    fn lines<'a>(world: &WorldRead<'a>, page: ProcessId) -> (&'a [u8], &'a [u8]) {
        let state = world
            .process(page)
            .and_then(|process| process.state_for::<PageProcess>().ok())
            .expect("the register lists pages that run");
        let end = state
            .iter()
            .position(|byte| *byte == b'\n')
            .expect("a page has two lines");
        (&state[..end], &state[end + 1..])
    }

    fn index(world: &WorldRead<'_>, page: ProcessId) -> Vec<Indexed> {
        serde_json::from_slice(Self::lines(world, page).0).expect("this pack wrote its page")
    }

    fn read(world: &WorldRead<'_>, page: ProcessId) -> Self {
        let (index, entries) = Self::lines(world, page);
        Self {
            index: serde_json::from_slice(index).expect("this pack wrote its page"),
            entries: serde_json::from_slice(entries).expect("this pack wrote its page"),
        }
    }

    fn encoded(&self) -> Vec<u8> {
        let mut state = codec::encode(&self.index);
        state.push(b'\n');
        state.extend(codec::encode(&self.entries));
        state
    }
}

impl Shelf {
    /// The page and place on it of the entry `filing` is about, looking from the newest page.
    fn find(&self, world: &WorldRead<'_>, filing: &Filing) -> Option<(usize, usize)> {
        self.pages.iter().enumerate().rev().find_map(|(at, page)| {
            let index = Page::index(world, *page);
            let held = |entry: &Indexed| entry.topic == filing.topic && entry.key == filing.key;
            Some((at, index.iter().position(held)?))
        })
    }

    /// The `most` entries filed last, newest first; of those filed at one instant, the higher number.
    fn newest(&self, world: &WorldRead<'_>, most: usize) -> Vec<Entry> {
        let mut found: Vec<(WorldTime, u32, ProcessId, usize)> = Vec::new();
        for page in self.pages.iter().rev() {
            let index = Page::index(world, *page);
            // Older pages were filed no later: with enough in hand, only an equal instant can matter.
            let full = found.len() == most;
            if full
                && index.iter().map(|entry| entry.filed_at).max() < found.last().map(|last| last.0)
            {
                break;
            }
            let here = index.iter().enumerate();
            found.extend(here.map(|(slot, entry)| (entry.filed_at, entry.number, *page, slot)));
            found.sort_unstable_by_key(|entry| core::cmp::Reverse((entry.0, entry.1)));
            found.truncate(most);
        }
        let mut read: Vec<(ProcessId, Vec<Entry>)> = Vec::new();
        let mut entries = Vec::with_capacity(found.len());
        for (_, _, page, slot) in found {
            let at = read
                .iter()
                .position(|(id, _)| *id == page)
                .unwrap_or_else(|| {
                    read.push((page, Page::read(world, page).entries));
                    read.len() - 1
                });
            entries.push(read[at].1[slot].clone());
        }
        entries
    }
}

/// What stands under a heading: the `most` entries filed last, newest first, and of those filed at one
/// instant the higher number. [`None`] when the world keeps no such heading. For the pack's own look-up, and
/// for hosts and tests; no System reads an entry (`ARC-410`).
pub fn on_record(
    world: &WorldRead<'_>,
    collection: &CollectionId,
    heading: &HeadingId,
    most: usize,
) -> Option<Vec<Entry>> {
    let (_, register) = Register::read(world)?;
    Some(register.shelf(collection, heading)?.newest(world, most))
}

/// Whether the world was ready to take an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Applied {
    /// It is on its shelves, if any lists it.
    Placed,
    /// The world has no `configure/archive.yaml`.
    Unconfigured,
}

/// Applies one `entry-filed` to every shelf that lists its topic.
pub(crate) fn apply(
    world: &mut WorldView<'_, ArchiveSystem>,
    filing: &Filing,
) -> Result<Applied, KernelError> {
    let Some((process, mut register)) = Register::read(&world.read()) else {
        return Ok(Applied::Unconfigured);
    };
    let before = register.shelves.clone();
    for (at, keep_entries, keep_versions) in register.listing(&filing.topic) {
        let shelf = &mut register.shelves[at];
        place(world, shelf, filing, keep_versions)?;
        while shelf.entries > keep_entries {
            drop_oldest(world, shelf)?;
        }
    }
    if register.shelves != before {
        world.set_process_state::<ArchiveProcess>(process, codec::encode(&register))?;
    }
    Ok(Applied::Placed)
}

fn place(
    world: &mut WorldView<'_, ArchiveSystem>,
    shelf: &mut Shelf,
    filing: &Filing,
    keep_versions: u32,
) -> Result<(), KernelError> {
    let found = shelf.find(&world.read(), filing);
    let Some((at, slot)) = found else {
        let Some(current) = amended(&world.read(), None, filing) else {
            return Ok(());
        };
        let number = shelf.next;
        shelf.next = shelf.next.saturating_add(1);
        shelf.entries = shelf.entries.saturating_add(1);
        let indexed = Indexed {
            topic: filing.topic.clone(),
            key: filing.key.clone(),
            number,
            filed_at: current.filed_at,
        };
        let entry = Entry {
            number,
            current,
            earlier: Vec::new(),
            versions: 1,
        };
        return append(world, shelf, indexed, entry);
    };
    let mut page = Page::read(&world.read(), shelf.pages[at]);
    let Some(next) = amended(&world.read(), Some(&page.entries[slot]), filing) else {
        return Ok(());
    };
    let mut indexed = page.index.remove(slot);
    let mut entry = page.entries.remove(slot);
    indexed.filed_at = next.filed_at;
    entry.supersede(next, keep_versions);
    if at + 1 == shelf.pages.len() {
        // It is on the newest page already, which has room for it again.
        page.index.push(indexed);
        page.entries.push(entry);
        return store(world, shelf, at, &page);
    }
    store(world, shelf, at, &page)?;
    append(world, shelf, indexed, entry)
}

impl Entry {
    /// `next` is on record now; at most `keep` versions stay, `next` included.
    fn supersede(&mut self, next: Version, keep: u32) {
        self.earlier
            .push(core::mem::replace(&mut self.current, next));
        let most = usize::try_from(keep.saturating_sub(1)).unwrap_or(usize::MAX);
        self.earlier
            .drain(..self.earlier.len().saturating_sub(most));
        self.versions = self.versions.saturating_add(1);
    }
}

/// Puts `entry` on the newest page, or on a new one when that is full.
fn append(
    world: &mut WorldView<'_, ArchiveSystem>,
    shelf: &mut Shelf,
    indexed: Indexed,
    entry: Entry,
) -> Result<(), KernelError> {
    if let Some(newest) = shelf.pages.last().copied() {
        let mut page = Page::read(&world.read(), newest);
        if page.entries.len() < PAGE_ENTRIES {
            page.index.push(indexed);
            page.entries.push(entry);
            return world.set_process_state::<PageProcess>(newest, page.encoded());
        }
    }
    let page = Page {
        index: vec![indexed],
        entries: vec![entry],
    };
    let start = ProcessStart::<PageProcess>::new(page.encoded()).uninterruptible();
    shelf.pages.push(world.start_process(start)?);
    Ok(())
}

/// Writes page `at` back, or ends it when nothing is left on it.
fn store(
    world: &mut WorldView<'_, ArchiveSystem>,
    shelf: &mut Shelf,
    at: usize,
    page: &Page,
) -> Result<(), KernelError> {
    if page.entries.is_empty() {
        world.end_process::<PageProcess>(shelf.pages.remove(at))?;
        return Ok(());
    }
    world.set_process_state::<PageProcess>(shelf.pages[at], page.encoded())
}

/// Takes the entry filed longest ago off the shelf. The log keeps it.
fn drop_oldest(
    world: &mut WorldView<'_, ArchiveSystem>,
    shelf: &mut Shelf,
) -> Result<(), KernelError> {
    let mut oldest: Option<(WorldTime, u32, usize, usize)> = None;
    for (at, page) in shelf.pages.iter().enumerate() {
        let index = Page::index(&world.read(), *page);
        // Later pages were filed no earlier: only an equal instant can matter.
        if oldest.is_some_and(|held| index.iter().all(|entry| entry.filed_at > held.0)) {
            break;
        }
        for (slot, entry) in index.iter().enumerate() {
            let candidate = (entry.filed_at, entry.number, at, slot);
            if oldest.is_none_or(|held| candidate < held) {
                oldest = Some(candidate);
            }
        }
    }
    let Some((_, _, at, slot)) = oldest else {
        return Ok(());
    };
    let mut page = Page::read(&world.read(), shelf.pages[at]);
    page.index.remove(slot);
    page.entries.remove(slot);
    shelf.entries = shelf.entries.saturating_sub(1);
    store(world, shelf, at, &page)
}
