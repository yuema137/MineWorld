//! `publish-notice` as a scheduled act (`pr-scheduled-acts.md` §§4.1, 4.2): a seat posts a written line
//! on a topic, through the notices pack's own act and judgement.
//!
//! ```text
//! fields     topic               the notices pack's topic id
//!            text                1 … 280 UTF-8 bytes, no control character (the pack's own bound)
//!            valid_for_minutes   1 … 43 200; window_minutes must be less
//! offered    publish-notice offered with no target and available now
//! done       my own notice-board holds a current notice by me, on this topic, with this text, issued at
//!            or after P (red team 799 R1(b))
//! realised   a dispatched publish-notice of mine on this topic with this text (D-SA-1)
//! ```
//!
//! Whether the topic is declared and whether the seat may publish it are the world's to judge when the
//! act fires: the decision list does not see the world's configuration (§4.1).

use std::sync::Arc;

use mineworld_contracts::{
    Action, ActionRecord, ActionRequest, EntityId, Observation, PerceivedEntity, WorldTime,
};
use mineworld_decision::{Act, ActAdapter, ActRefusal, ScheduledAct};
use mineworld_notices::{
    NoticeBoardRecord, NoticeBody, NoticeText, PublishNotice, TEXT_MAX_BYTES, TopicId,
};
use schemars::{Schema, SchemaGenerator};
use serde_json::{Map, Value};

/// The longest validity, in minutes: thirty days, the notices pack's own outer bound.
pub const VALID_FOR_MAX: u32 = 43_200;

/// The act's own keys.
const KEYS: &[&str] = &["topic", "text", "valid_for_minutes"];

/// The `publish-notice` act adapter: `act mineworld_scheduled::PublishNoticeAct,` in `cognition/installed`.
#[derive(Debug, Default, Clone, Copy)]
pub struct PublishNoticeAct;

/// One scheduled notice, decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledNotice {
    topic: TopicId,
    text: String,
    valid_for_minutes: u32,
}

impl ScheduledNotice {
    /// A notice on `topic` saying `text`, valid for `valid_for_minutes`, after the read-time bounds.
    ///
    /// # Errors
    ///
    /// The first bound broken, naming its field.
    pub fn new(topic: &str, text: &str, valid_for_minutes: u32) -> Result<Self, ActRefusal> {
        let topic = TopicId::new(topic)
            .map_err(|error| ActRefusal::at("topic", format!("'topic': {error}")))?;
        if text.is_empty() || text.len() > TEXT_MAX_BYTES {
            return Err(ActRefusal::at(
                "text",
                format!(
                    "'text' is 1 … {TEXT_MAX_BYTES} UTF-8 bytes, not {}",
                    text.len()
                ),
            ));
        }
        if text.chars().any(char::is_control) {
            return Err(ActRefusal::at(
                "text",
                "'text' holds a control character; a notice is one line",
            ));
        }
        if !(1..=VALID_FOR_MAX).contains(&valid_for_minutes) {
            return Err(ActRefusal::at(
                "valid_for_minutes",
                format!("'valid_for_minutes' is 1 … {VALID_FOR_MAX}, not {valid_for_minutes}"),
            ));
        }
        Ok(Self {
            topic,
            text: text.to_owned(),
            valid_for_minutes,
        })
    }

    fn body(&self) -> NoticeBody {
        NoticeBody::Text(NoticeText::new(self.text.clone()))
    }

    fn mine(&self, me: EntityId, notice: &mineworld_notices::Notice, since: WorldTime) -> bool {
        notice.publisher().entity_id() == me
            && *notice.topic() == self.topic
            && *notice.body() == self.body()
            && notice.issued_at() >= since
    }
}

impl ScheduledAct for ScheduledNotice {
    fn request(&self, actor: EntityId) -> ActionRequest {
        let notice = PublishNotice::new(
            self.topic.clone(),
            self.body(),
            self.valid_for_minutes.saturating_mul(60),
        );
        ActionRequest::new(
            actor,
            ActionRecord::new::<PublishNotice>(
                serde_json::to_vec(&notice).expect("a request payload is JSON-representable"),
            ),
        )
    }

    fn offered(&self, observation: &Observation<Value>) -> bool {
        observation.affordances().iter().any(|affordance| {
            *affordance.action_type() == PublishNotice::ACTION_TYPE
                && affordance.target().is_none()
                && affordance.is_available()
        })
    }

    fn done(&self, observation: &Observation<Value>, since: WorldTime) -> bool {
        let me = observation.observer();
        // No notice-board record (nothing current on my topics) is "not done" (§4.2 step 3).
        observation.entity(me).and_then(board).is_some_and(|board| {
            board
                .notices
                .iter()
                .any(|notice| self.mine(me, notice, since))
        })
    }

    fn realised_by(&self, record: &ActionRecord) -> bool {
        record
            .payload_for::<PublishNotice>()
            .ok()
            .and_then(|bytes| serde_json::from_slice::<PublishNotice>(bytes).ok())
            .is_some_and(|notice| *notice.topic() == self.topic && *notice.body() == self.body())
    }

    fn window_below(&self) -> Option<u32> {
        Some(self.valid_for_minutes)
    }

    fn exclusive_key(&self) -> Option<String> {
        Some(self.topic.as_str().to_owned())
    }
}

/// The observer's own disclosed `notice-board`.
fn board(me: &PerceivedEntity<Value>) -> Option<NoticeBoardRecord> {
    use mineworld_contracts::Component as _;
    let record = me
        .components()
        .iter()
        .find(|record| *record.component_type() == NoticeBoardRecord::COMPONENT_TYPE)?;
    serde_json::from_value(record.payload_for::<NoticeBoardRecord>().ok()?.clone()).ok()
}

impl ActAdapter for PublishNoticeAct {
    const ID: &'static str = "publish-notice";
    const PACKAGE: mineworld_packages::Package = crate::PACKAGE;

    fn decode(fields: &Map<String, Value>) -> Result<Act, ActRefusal> {
        if let Some(unknown) = fields.keys().find(|key| !KEYS.contains(&key.as_str())) {
            return Err(ActRefusal::at(
                unknown,
                format!(
                    "'{unknown}' is not a field of publish-notice; its fields are {}",
                    KEYS.join(", ")
                ),
            ));
        }
        let text_field = |key: &str| -> Result<&str, ActRefusal> {
            match fields.get(key) {
                None => Err(ActRefusal::whole(format!("'{key}' is missing"))),
                Some(Value::String(text)) => Ok(text),
                Some(_) => Err(ActRefusal::at(key, format!("'{key}' is text"))),
            }
        };
        let topic = text_field("topic")?;
        let text = text_field("text")?;
        let valid_for_minutes = match fields.get("valid_for_minutes") {
            None => return Err(ActRefusal::whole("'valid_for_minutes' is missing")),
            Some(value) => value
                .as_u64()
                .and_then(|minutes| u32::try_from(minutes).ok())
                .ok_or_else(|| {
                    ActRefusal::at(
                        "valid_for_minutes",
                        format!("'valid_for_minutes' is 1 … {VALID_FOR_MAX}, not {value}"),
                    )
                })?,
        };
        let notice = ScheduledNotice::new(topic, text, valid_for_minutes)?;
        let mut written = Map::new();
        written.insert("text".to_owned(), Value::String(notice.text.clone()));
        written.insert(
            "topic".to_owned(),
            Value::String(notice.topic.as_str().to_owned()),
        );
        written.insert(
            "valid_for_minutes".to_owned(),
            Value::from(notice.valid_for_minutes),
        );
        Ok(Act::new(Self::ID, Arc::new(notice), written))
    }

    fn schema(_generator: &mut SchemaGenerator) -> Schema {
        schemars::json_schema!({
            "type": "object",
            "required": KEYS,
            "properties": {
                "topic": {
                    "description": "The topic it is posted on, as configure/notices.yaml declares it. \
                                    Whether the topic is declared, and whether the seat may publish it, \
                                    the world judges when the act fires.",
                    "type": "string",
                },
                "text": {
                    "description": format!(
                        "The notice's one line: 1 … {TEXT_MAX_BYTES} UTF-8 bytes, no control character."
                    ),
                    "type": "string",
                    "minLength": 1,
                },
                "valid_for_minutes": {
                    "description": "How long the notice is valid, in minutes; the topic's own bounds are \
                                    the world's check. window_minutes must be less.",
                    "type": "integer",
                    "minimum": 1,
                    "maximum": VALID_FOR_MAX,
                },
            },
        })
    }
}
