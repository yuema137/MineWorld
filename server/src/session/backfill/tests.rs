//! The reader's own bounds, without a socket in between (pr-ca13 F-7, I-CA13-7): an operating
//! system's socket buffers would absorb a client that stops reading long before the reader's channel
//! fills, so a socket test cannot tell how far ahead the reader ran.

use std::ops::ControlFlow;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use mineworld_contracts::{
    Causation, EntityId, Event, EventEnvelope, EventId, EventRecord, EventSchemaVersion,
    EventTypeId, Provenance, SystemId, Visibility, WorldTime,
};

use super::{Backfills, CHANNEL_FRAMES};
use crate::host::Backfill;
use crate::perception::{HistoryUnavailable, PerceivedHistory, ReadEnd};
use crate::protocol::BACKFILL_FRAME;

#[derive(serde::Serialize, serde::Deserialize)]
struct Noted;

impl Event for Noted {
    const EVENT_TYPE: EventTypeId = EventTypeId::from_static("noted");
    const OWNER: SystemId = SystemId::from_static("notes");
    const SCHEMA_VERSION: EventSchemaVersion = EventSchemaVersion::new(1);
}

/// A history of `facts` public facts, counting how many it has offered and whether a read is open.
struct Counted {
    facts: u64,
    offered: AtomicUsize,
    open: AtomicUsize,
}

impl Counted {
    fn new(facts: u64) -> Arc<Self> {
        Arc::new(Self {
            facts,
            offered: AtomicUsize::new(0),
            open: AtomicUsize::new(0),
        })
    }
}

fn noted(id: u64) -> EventEnvelope {
    EventEnvelope::new(
        EventId::from_raw(id),
        WorldTime::EPOCH,
        EventRecord::new::<Noted>(b"{}".to_vec()),
        Causation::WorldGenesis,
        Visibility::Public,
        Provenance::new(SystemId::from_static("notes")),
    )
}

impl PerceivedHistory for Counted {
    fn perceived(
        &self,
        _observer: EntityId,
        _since: Option<EventId>,
        _through: EventId,
        stop: &AtomicBool,
        each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
    ) -> Result<ReadEnd, HistoryUnavailable> {
        self.open.fetch_add(1, Ordering::SeqCst);
        let mut end = ReadEnd::Completed;
        for id in 1..=self.facts {
            if stop.load(Ordering::Relaxed) {
                end = ReadEnd::Stopped;
                break;
            }
            self.offered.fetch_add(1, Ordering::SeqCst);
            if each(noted(id)).is_break() {
                end = ReadEnd::Stopped;
                break;
            }
        }
        self.open.fetch_sub(1, Ordering::SeqCst);
        Ok(end)
    }

    fn verify(&self, _at: Option<EventId>) -> Result<(), HistoryUnavailable> {
        Ok(())
    }
}

/// Waits until `count` has not moved for a while: the reader is blocked, or done.
async fn settled(count: &AtomicUsize) -> usize {
    let mut last = count.load(Ordering::SeqCst);
    let mut still = 0;
    while still < 6 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let now = count.load(Ordering::SeqCst);
        if now == last {
            still += 1;
        } else {
            (last, still) = (now, 0);
        }
    }
    last
}

/// F-7: a session that takes nothing from its backfill leaves the reader blocked with at most
/// `CHANNEL_FRAMES + 2` frames' worth of facts read — those in the channel, the one it waits to send and
/// the one it fills — however long the history. Dropping the session's end stops it, and the server's
/// stop then finds nothing running and the read closed.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_backfill_nobody_reads_is_read_no_further_than_its_channel() {
    let history = Counted::new(20 * BACKFILL_FRAME as u64);
    let backfills = Arc::new(Backfills::new());
    let streaming = backfills.start(
        &Backfill {
            history: Arc::clone(&history) as Arc<dyn PerceivedHistory>,
            since: None,
            through: EventId::from_raw(history.facts),
            words: Arc::default(),
        },
        EntityId::from_raw(7),
    );

    let read = settled(&history.offered).await;
    let bound = (CHANNEL_FRAMES + 2) * BACKFILL_FRAME;
    eprintln!(
        "F-7: {read} facts read ({:.2} frames) while nobody reads; bound {bound}",
        read as f64 / BACKFILL_FRAME as f64
    );
    assert!(
        read <= bound,
        "the reader ran {read} facts ahead of a session that reads nothing (bound {bound})"
    );
    assert!(
        read > CHANNEL_FRAMES * BACKFILL_FRAME,
        "not vacuous: the reader filled its channel ({read} facts read)"
    );
    assert_eq!(history.open.load(Ordering::SeqCst), 1, "still reading");

    drop(streaming);
    tokio::time::timeout(Duration::from_secs(1), backfills.stop())
        .await
        .expect("the stopped reader ends at once");
    assert_eq!(history.open.load(Ordering::SeqCst), 0, "the read is closed");
}
