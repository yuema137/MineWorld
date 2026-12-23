//! Where the topics and the current notices live: one `notices-board` Process, started by
//! `notices-configured` and never woken (SD-S31b-1).
//!
//! Only the newest notice of each (topic, publisher) is state (SD-S31b-2). Older notices live in the
//! log, in inboxes and in memory, never here, so the state stays bounded: at most 32 × 16 notices, and
//! at most `per_day` issue times per (topic, publisher), pruned to the last 24 hours at each post.

use mineworld_contracts::{EntityId, OrganizationId, PersonId, ProcessTypeId, WorldTime};
use mineworld_kernel::{Process, ProcessKind, WorldRead};
use serde::{Deserialize, Serialize};

use crate::body::NoticeBody;
use crate::event::ConfiguredTopic;
use crate::system::NoticesSystem;
use crate::topic::TopicId;

/// The length of the rolling window `per_day` counts in: 24 hours of world time (Q-S31b-4).
pub const WINDOW_SECONDS: i64 = 86_400;

/// The kind of process the board is, owned — as a type — by [`NoticesSystem`].
pub struct NoticesProcess;

impl ProcessKind for NoticesProcess {
    const PROCESS_TYPE: ProcessTypeId = ProcessTypeId::from_static("notices-board");
    type Owner = NoticesSystem;
}

/// A notice's number, allocated from 1 in posting order and never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NoticeId(u64);

impl NoticeId {
    /// The first notice's number.
    pub(crate) const fn first() -> Self {
        Self(1)
    }

    /// The number.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Who posted a notice: a named publisher of the topic, or — for a notice another pack requested — an
/// Organization (FR-1, `ARC-396`). Written as the typed reference it holds, so a person publisher's encoding is
/// unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Publisher {
    /// A person the topic names.
    Person(PersonId),
    /// An organization, through another pack's `notice-requested`.
    Organization(OrganizationId),
}

impl Publisher {
    /// The publisher's entity.
    pub const fn entity_id(self) -> EntityId {
        match self {
            Self::Person(person) => person.entity_id(),
            Self::Organization(organization) => organization.entity_id(),
        }
    }
}

/// One notice: what was posted, on what, by whom, when, and until when it is valid.
///
/// A **standing** notice (`standing` is its key; FR-1, `ARC-396`) was requested by another pack: it stays on the
/// board until a withdrawal with the same key, whatever `valid_until` says, and it reaches only its `audience`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    id: NoticeId,
    topic: TopicId,
    publisher: Publisher,
    body: NoticeBody,
    issued_at: WorldTime,
    valid_until: WorldTime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    standing: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    audience: Vec<PersonId>,
}

impl Notice {
    pub(crate) const fn new(
        id: NoticeId,
        topic: TopicId,
        publisher: PersonId,
        body: NoticeBody,
        issued_at: WorldTime,
        valid_until: WorldTime,
    ) -> Self {
        Self {
            id,
            topic,
            publisher: Publisher::Person(publisher),
            body,
            issued_at,
            valid_until,
            standing: None,
            audience: Vec::new(),
        }
    }

    /// A notice another pack requested for `publisher` (FR-1): standing under `key` when `standing`, else valid
    /// until `valid_until`; to `audience` only.
    #[allow(clippy::too_many_arguments)]
    pub(crate) const fn requested(
        id: NoticeId,
        topic: TopicId,
        publisher: OrganizationId,
        body: NoticeBody,
        (issued_at, valid_until): (WorldTime, WorldTime),
        standing: Option<String>,
        audience: Vec<PersonId>,
    ) -> Self {
        Self {
            id,
            topic,
            publisher: Publisher::Organization(publisher),
            body,
            issued_at,
            valid_until,
            standing,
            audience,
        }
    }

    /// Its standing key, when another pack requested it to stand until withdrawn.
    pub fn standing(&self) -> Option<&str> {
        self.standing.as_deref()
    }

    /// Whom a requested notice is for; empty for a person's notice, which is for the topic's subscribers.
    pub fn audience(&self) -> &[PersonId] {
        &self.audience
    }

    /// Its number.
    pub const fn id(&self) -> NoticeId {
        self.id
    }

    /// Its topic.
    pub const fn topic(&self) -> &TopicId {
        &self.topic
    }

    /// Who posted it.
    pub const fn publisher(&self) -> Publisher {
        self.publisher
    }

    /// What it carries.
    pub const fn body(&self) -> &NoticeBody {
        &self.body
    }

    /// When it was posted.
    pub const fn issued_at(&self) -> WorldTime {
        self.issued_at
    }

    /// The first instant it is no longer valid.
    pub const fn valid_until(&self) -> WorldTime {
        self.valid_until
    }

    /// Valid at `now`: `issued_at ≤ now < valid_until`; a standing notice from its issue on, until withdrawn.
    pub fn valid_at(&self, now: WorldTime) -> bool {
        self.issued_at <= now && (self.standing.is_some() || now < self.valid_until)
    }
}

/// The issue times of one (topic, publisher) within the window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Issued {
    topic: TopicId,
    publisher: PersonId,
    times: Vec<WorldTime>,
}

/// The board's state: what was configured, the next notice number, the newest notice per (topic,
/// publisher), and the recent issue times the rolling limit counts.
///
/// Lists rather than maps keyed by (topic, publisher), because a JSON map key must be a string; each
/// list is kept sorted by (topic, publisher), so the bytes have one form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardState {
    topics: Vec<ConfiguredTopic>,
    next: u64,
    latest: Vec<Notice>,
    issued: Vec<Issued>,
    /// Standing notices, by (topic, publisher, key) (FR-1, C3): a second key from one publisher on one topic never
    /// replaces the first. Absent from the encoding when empty, so a board without one keeps its bytes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    standing: Vec<Notice>,
}

impl BoardState {
    pub(crate) const fn configured(topics: Vec<ConfiguredTopic>) -> Self {
        Self {
            topics,
            next: 1,
            latest: Vec::new(),
            issued: Vec::new(),
            standing: Vec::new(),
        }
    }

    /// The topic, if declared.
    pub fn topic(&self, topic: &TopicId) -> Option<&ConfiguredTopic> {
        self.topics
            .iter()
            .find(|declared| declared.topic() == topic)
    }

    /// Every declared topic, in id order.
    pub fn topics(&self) -> &[ConfiguredTopic] {
        &self.topics
    }

    /// The number the next notice gets.
    pub const fn next_id(&self) -> NoticeId {
        NoticeId(self.next)
    }

    /// How many notices `publisher` posted on `topic` in the window ending at `now`: issued after
    /// `now - 24 h`.
    pub fn issued_within(&self, topic: &TopicId, publisher: PersonId, now: WorldTime) -> usize {
        let since = now.seconds() - WINDOW_SECONDS;
        self.issued
            .iter()
            .find(|row| row.topic == *topic && row.publisher == publisher)
            .map_or(0, |row| {
                row.times.iter().filter(|at| at.seconds() > since).count()
            })
    }

    /// `publisher`'s own issue times on `topic` that the rolling limit may still count, oldest first: every
    /// one issued within 24 hours before their newest (the row is pruned at each post). Empty when they never
    /// posted on it.
    pub fn issued_times(&self, topic: &TopicId, publisher: PersonId) -> &[WorldTime] {
        self.issued
            .iter()
            .find(|row| row.topic == *topic && row.publisher == publisher)
            .map_or(&[], |row| row.times.as_slice())
    }

    /// The notices current at `now`, in (topic, publisher) order: the newest of each pair, while it is
    /// valid. A newest notice that has expired means the publisher has nothing current on that topic,
    /// because it superseded every older one.
    pub fn current(&self, now: WorldTime) -> impl Iterator<Item = &Notice> {
        self.latest
            .iter()
            .chain(&self.standing)
            .filter(move |notice| notice.valid_at(now))
    }

    /// The standing notice under (topic, publisher, key), if it stands.
    pub fn standing_notice(
        &self,
        topic: &TopicId,
        publisher: Publisher,
        key: &str,
    ) -> Option<&Notice> {
        self.standing.iter().find(|notice| {
            notice.topic == *topic
                && notice.publisher == publisher
                && notice.standing.as_deref() == Some(key)
        })
    }

    /// The board without the standing notice under (topic, publisher, key).
    pub(crate) fn withdrawn(mut self, topic: &TopicId, publisher: Publisher, key: &str) -> Self {
        self.standing.retain(|notice| {
            !(notice.topic == *topic
                && notice.publisher == publisher
                && notice.standing.as_deref() == Some(key))
        });
        self
    }

    /// The board after `notice` is posted: the counter past it, it the newest of its pair, and its
    /// issue time counted, with times older than the window dropped.
    pub(crate) fn posted(mut self, notice: Notice) -> Self {
        self.next = notice.id.0 + 1;
        if notice.standing.is_some() {
            let key = |held: &Notice| (held.topic.clone(), held.publisher, held.standing.clone());
            let wanted = key(&notice);
            match self
                .standing
                .binary_search_by(|held| key(held).cmp(&wanted))
            {
                Ok(index) => self.standing[index] = notice,
                Err(index) => self.standing.insert(index, notice),
            }
            return self;
        }
        let Publisher::Person(person) = notice.publisher else {
            // A requested notice that does not stand: the newest of its (topic, publisher), with no issue limit.
            let key = (notice.topic.clone(), notice.publisher);
            match self
                .latest
                .binary_search_by(|held| (held.topic.clone(), held.publisher).cmp(&key))
            {
                Ok(index) => self.latest[index] = notice,
                Err(index) => self.latest.insert(index, notice),
            }
            return self;
        };
        let key = (notice.topic.clone(), notice.publisher);
        let issued_key = (notice.topic.clone(), person);
        let at = notice.issued_at;
        match self
            .latest
            .binary_search_by(|held| (held.topic.clone(), held.publisher).cmp(&key))
        {
            Ok(index) => self.latest[index] = notice,
            Err(index) => self.latest.insert(index, notice),
        }
        let since = at.seconds() - WINDOW_SECONDS;
        let index = match self
            .issued
            .binary_search_by(|row| (row.topic.clone(), row.publisher).cmp(&issued_key))
        {
            Ok(index) => index,
            Err(index) => {
                self.issued.insert(
                    index,
                    Issued {
                        topic: issued_key.0,
                        publisher: issued_key.1,
                        times: Vec::new(),
                    },
                );
                index
            }
        };
        let times = &mut self.issued[index].times;
        times.retain(|time| time.seconds() > since);
        times.push(at);
        self
    }
}

/// The world's board process, if it has one.
pub(crate) fn board_process<'a>(world: &WorldRead<'a>) -> Option<&'a Process> {
    world.processes().find(|process| {
        *process.owner() == <NoticesSystem as mineworld_kernel::SystemIdentity>::ID
            && *process.process_type() == NoticesProcess::PROCESS_TYPE
    })
}

/// The board's state, read back; [`None`] when the world has no configuration.
pub fn board(world: &WorldRead<'_>) -> Option<BoardState> {
    let process = board_process(world)?;
    let bytes = process.state_for::<NoticesProcess>().ok()?;
    serde_json::from_slice(bytes).ok()
}
