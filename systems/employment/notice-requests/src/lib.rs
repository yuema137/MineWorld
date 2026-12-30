//! The `employment` System Pack's requests to `notices`, published on their own.
//!
//! An employer posts the terms of a provision through the `notices` board (`ARC-396`, PR FR-1 C5). The requester
//! owns its request and the answerer decodes it through the owner's published type, never a local copy (`ARC-28`
//! item 3). `mineworld-rule-controller` links `mineworld-notices`, and no framework crate may lead to a market pack
//! (`ARC-35` item 3), so `notices` cannot link `mineworld-employment` for them: the two types live here, still
//! owned by `employment`. The one thing beside them is how long a requested text may be ([`text_room`]): what
//! `notices` writes before it, which `notices` holds to in a test. Nothing else belongs in this crate.
//!
//! ```text
//! notice-requested            { topic, employer, standing_key, audience, text, refs, valid_for? }
//! notice-withdrawal-requested { topic, employer, standing_key }
//!                                             employment → notices; SystemInternal
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use mineworld_contracts::{
    Event, EventSchemaVersion, EventTypeId, MAX_WORDING_BYTES, OrganizationId, PersonId, SystemId,
    WordingRef,
};
use serde::{Deserialize, Serialize};

/// The system that owns this vocabulary: `employment`. Stated here, not read off its type, because the pack's
/// crate depends on this one.
pub const EMPLOYMENT: SystemId = SystemId::from_static("employment");

/// The most bytes `notices` writes before a requested text, besides the topic's own: `A notice on … was taken down: `,
/// the longer of its two frames. The same text is read in both.
pub const FRAME_BYTES: usize = 29;

/// How many bytes a text requested on `topic` may have, so that it is read whole both when it is posted and when it is
/// taken down (`ARC-412`).
pub const fn text_room(topic: &str) -> usize {
    MAX_WORDING_BYTES.saturating_sub(FRAME_BYTES + topic.len())
}

/// An employer asks `notices` to post a notice on `topic` (FR-1 §6.2): standing under `standing_key` when
/// `valid_for` is absent, to the topic's subscribers in `audience`. `text` and `refs` are the notice's words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeRequested {
    topic: String,
    employer: OrganizationId,
    standing_key: String,
    audience: Vec<PersonId>,
    text: String,
    refs: Vec<WordingRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    valid_for: Option<u64>,
}

impl Event for NoticeRequested {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("notice-requested");
    const OWNER: SystemId = EMPLOYMENT;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl NoticeRequested {
    /// A standing notice under `standing_key`: on the board until it is withdrawn.
    pub const fn standing(
        topic: String,
        employer: OrganizationId,
        standing_key: String,
        audience: Vec<PersonId>,
        text: String,
        refs: Vec<WordingRef>,
    ) -> Self {
        Self {
            topic,
            employer,
            standing_key,
            audience,
            text,
            refs,
            valid_for: None,
        }
    }

    /// An ordinary notice, valid for `valid_for` world seconds; its words name nothing by reference.
    pub const fn ordinary(
        topic: String,
        employer: OrganizationId,
        audience: Vec<PersonId>,
        text: String,
        valid_for: u64,
    ) -> Self {
        Self {
            topic,
            employer,
            standing_key: String::new(),
            audience,
            text,
            refs: Vec::new(),
            valid_for: Some(valid_for),
        }
    }

    /// The topic id.
    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// For whom it is posted.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// Its standing key; empty for an ordinary notice.
    pub fn standing_key(&self) -> &str {
        &self.standing_key
    }

    /// Whom it is for.
    pub fn audience(&self) -> &[PersonId] {
        &self.audience
    }

    /// Its words.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// What its `{n}` refer to.
    pub fn refs(&self) -> &[WordingRef] {
        &self.refs
    }

    /// How long an ordinary notice is valid; `None` for a standing one.
    pub const fn valid_for(&self) -> Option<u64> {
        self.valid_for
    }
}

/// An employer asks `notices` to take down the standing notice under (topic, employer, `standing_key`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoticeWithdrawalRequested {
    topic: String,
    employer: OrganizationId,
    standing_key: String,
}

impl Event for NoticeWithdrawalRequested {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("notice-withdrawal-requested");
    const OWNER: SystemId = EMPLOYMENT;
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

impl NoticeWithdrawalRequested {
    /// The withdrawal of the notice standing under (topic, employer, `standing_key`).
    pub const fn new(topic: String, employer: OrganizationId, standing_key: String) -> Self {
        Self {
            topic,
            employer,
            standing_key,
        }
    }

    /// The topic id.
    pub fn topic(&self) -> &str {
        &self.topic
    }

    /// For whom it was posted.
    pub const fn employer(&self) -> OrganizationId {
        self.employer
    }

    /// The standing key.
    pub fn standing_key(&self) -> &str {
        &self.standing_key
    }
}
