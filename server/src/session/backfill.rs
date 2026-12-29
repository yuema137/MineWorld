//! A joining connection's `perceived` backfill, sent as it is read (`PROTOCOL.md` §5.8, pr-ca13).
//!
//! ```text
//! open     before the welcome: the history is opened and one fact read — or, while the history's
//!          failed-read latch is set, the fact it failed at is probed (§3.1, §3.5)
//! reader   after it: a blocking task folds the history into frames of at most 256 facts and hands
//!          them to the connection's session through a channel of CHANNEL_FRAMES, waiting while it
//!          is full, so it runs only as fast as the client reads (§3.2)
//! end      Completed (clears the latch), Stopped (the session let go, or the server is stopping),
//!          or a failure (sets the latch; a second failure makes it sticky until restart)
//! stop     the server's stop raises every reader's stop flag and waits for each to end before
//!          the world, and with it the save, is closed (§4)
//! ```
//!
//! At most `CHANNEL_FRAMES + 2` frames of one backfill exist at once: those in the channel, the one
//! the reader waits to send, and the one it fills (F-7, I-CA13-7). The reader holds the history's read
//! — on a save, one SQLite read transaction — for as long as it runs; the session bounds that with the
//! stall deadline [`STALL`] on every send, so a client that stops reading cannot hold it for good.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use mineworld_contracts::{EntityId, EventId};
use tokio::sync::{Notify, mpsc, watch};
use tokio::task::JoinHandle;

use crate::host::Backfill;
use crate::perception::{HistoryUnavailable, PerceivedHistory, ReadEnd};
use crate::protocol::{BackfillFrames, Refusal, RefusalCode, ServerFrame};

/// How many finished frames wait between a reader and its session (pr-ca13 §3.2).
pub(crate) const CHANNEL_FRAMES: usize = 4;

/// The longest one frame may take to be sent while a backfill runs, the first frame included; past it
/// the connection is released `lagged` (pr-ca13 §4, operator ruling Q2b: S = 10 s).
pub(crate) const STALL: Duration = Duration::from_secs(10);

/// The host's backfill readers, and its history's failed-read latch (pr-ca13 §3.5, §4). One per host:
/// a hosted world has one history.
pub(crate) struct Backfills {
    latch: Mutex<Latch>,
    /// The readers running now, by number: what a stop raises and waits on.
    running: watch::Sender<BTreeMap<u64, Arc<Stop>>>,
    numbers: AtomicU64,
    /// Set by the server's stop: a reader started afterwards stops at once.
    stopping: AtomicBool,
}

/// Where the history's reads stand. Not persisted: a restart clears it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
enum Latch {
    /// No read has failed since the last complete one.
    #[default]
    Clear,
    /// A read failed at `at`: a join is admitted only if the probe of `at` passes.
    Failed(Failure),
    /// A read failed again while the latch was set: every backfill join is refused, unprobed.
    Sticky(Failure),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Failure {
    at: Option<EventId>,
    cause: String,
}

impl Failure {
    fn of(error: &HistoryUnavailable) -> Self {
        Self {
            at: error.position(),
            cause: error.cause().to_owned(),
        }
    }

    /// `cursor_unavailable`, saying where the history could not be read (pr-ca13 §3.5).
    fn refusal(&self) -> Refusal {
        let detail = match self.at {
            Some(at) => format!(
                "the history could not be read at {}: {}",
                at.raw(),
                self.cause
            ),
            None => format!("the history could not be read: {}", self.cause),
        };
        Refusal::new(RefusalCode::CursorUnavailable).detail(detail)
    }
}

/// One reader's stop: a flag the history reads on every folded fact, and a wake for a reader waiting
/// to send into a full channel.
#[derive(Default)]
struct Stop {
    flag: AtomicBool,
    wake: Notify,
}

impl Stop {
    fn raise(&self) {
        self.flag.store(true, Ordering::Relaxed);
        // A stored permit if the reader is not waiting yet: its next wait ends at once.
        self.wake.notify_one();
    }

    fn raised(&self) -> bool {
        self.flag.load(Ordering::Relaxed)
    }
}

/// How a backfill ended, as its session reads it.
pub(super) enum Ended {
    /// Every frame was handed over; the last was sent before this was read.
    Completed,
    /// The reader stopped while the session still read it: the server is stopping.
    Stopped,
    /// The history could not be read to the end.
    Failed(HistoryUnavailable),
}

/// A session's end of one running backfill. Dropping it stops the reader.
pub(super) struct Streaming {
    frames: mpsc::Receiver<ServerFrame>,
    reader: JoinHandle<Result<ReadEnd, HistoryUnavailable>>,
    stop: Arc<Stop>,
}

impl Streaming {
    /// The next frame, in order; `None` once the reader has handed over its last one and returned.
    /// Cancel-safe.
    pub(super) async fn next(&mut self) -> Option<ServerFrame> {
        self.frames.recv().await
    }

    /// How the backfill ended, once [`Streaming::next`] has answered `None`: the channel closes when the
    /// reader returns, so its answer is at hand.
    pub(super) async fn ended(mut self) -> Ended {
        match (&mut self.reader).await {
            Ok(Ok(ReadEnd::Completed)) => Ended::Completed,
            Ok(Ok(ReadEnd::Stopped)) => Ended::Stopped,
            Ok(Err(failure)) => Ended::Failed(failure),
            Err(failure) => Ended::Failed(HistoryUnavailable::new(format!(
                "the reader failed: {failure}"
            ))),
        }
    }
}

impl Drop for Streaming {
    fn drop(&mut self) {
        self.stop.raise();
    }
}

impl Backfills {
    /// No reader running, and a clear latch: a host as it starts.
    pub(crate) fn new() -> Self {
        Self {
            latch: Mutex::new(Latch::Clear),
            running: watch::Sender::new(BTreeMap::new()),
            numbers: AtomicU64::new(0),
            stopping: AtomicBool::new(false),
        }
    }

    /// The work before the welcome that does not depend on the history's length (pr-ca13 §3.1 steps 2
    /// and 3): refused at once while the latch is sticky; the probe of the failed fact while it is set;
    /// otherwise the history opened and its first fact read. On a blocking task.
    ///
    /// A passing probe admits the join and leaves the latch set (§3.5): one block read again proves
    /// little about a failure that spans blocks.
    pub(super) async fn open(&self, history: &Arc<dyn PerceivedHistory>) -> Result<(), Refusal> {
        let latched = match &*self.latch() {
            Latch::Clear => None,
            Latch::Failed(failure) => Some(failure.clone()),
            Latch::Sticky(failure) => return Err(failure.refusal()),
        };
        let at = latched.as_ref().and_then(|failure| failure.at);
        let history = Arc::clone(history);
        let read = tokio::task::spawn_blocking(move || history.verify(at)).await;
        let unavailable = || Refusal::new(RefusalCode::CursorUnavailable);
        match read {
            Ok(Ok(())) => Ok(()),
            Ok(Err(error)) if latched.is_some() => Err(Failure::of(&error).refusal()),
            Ok(Err(error)) => Err(unavailable().detailed(error)),
            Err(error) => Err(unavailable().detailed(error)),
        }
    }

    /// Starts reading `backfill` for `observer` on a blocking task (pr-ca13 §3.2).
    pub(super) fn start(self: &Arc<Self>, backfill: &Backfill, observer: EntityId) -> Streaming {
        let (sender, frames) = mpsc::channel(CHANNEL_FRAMES);
        let stop = Arc::new(Stop::default());
        let number = self.numbers.fetch_add(1, Ordering::Relaxed);
        self.running.send_modify(|running| {
            if self.stopping.load(Ordering::Relaxed) {
                stop.raise();
            }
            running.insert(number, Arc::clone(&stop));
        });
        let backfills = Arc::clone(self);
        let reading = Arc::clone(&stop);
        let Backfill {
            history,
            since,
            through,
            words,
        } = backfill.clone();
        let reader = tokio::task::spawn_blocking(move || {
            let read = std::panic::catch_unwind(AssertUnwindSafe(|| {
                let frames = BackfillFrames::new(through, words);
                read(
                    &*history,
                    (observer, since, through),
                    frames,
                    &sender,
                    &reading,
                )
            }))
            .unwrap_or_else(|_| Err(HistoryUnavailable::new("the history's reader panicked")));
            drop(sender);
            backfills.ended(number, &read);
            read
        });
        Streaming {
            frames,
            reader,
            stop,
        }
    }

    /// Stops every reader and returns once each has ended — its read closed, its handle on the history
    /// let go. A reader waiting to send is woken; one folding stops at its next fact (pr-ca13 §4).
    pub(crate) async fn stop(&self) {
        self.running.send_modify(|running| {
            self.stopping.store(true, Ordering::Relaxed);
            for stop in running.values() {
                stop.raise();
            }
        });
        let mut running = self.running.subscribe();
        let _ = running.wait_for(BTreeMap::is_empty).await;
    }

    /// A read ended: the latch learns how (pr-ca13 §3.5), and the reader is no longer running.
    fn ended(&self, number: u64, read: &Result<ReadEnd, HistoryUnavailable>) {
        {
            let mut latch = self.latch();
            match read {
                Ok(ReadEnd::Completed) => *latch = Latch::Clear,
                Ok(ReadEnd::Stopped) => {}
                Err(error) => {
                    let failure = Failure::of(error);
                    *latch = match *latch {
                        Latch::Clear => Latch::Failed(failure),
                        Latch::Failed(_) | Latch::Sticky(_) => Latch::Sticky(failure),
                    };
                }
            }
        }
        self.running.send_modify(|running| {
            running.remove(&number);
        });
    }

    fn latch(&self) -> std::sync::MutexGuard<'_, Latch> {
        self.latch.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// One backfill read: the history folded into frames, each handed to the session as soon as it is
/// known not to be the last, and the last once the read completes.
fn read(
    history: &dyn PerceivedHistory,
    (observer, since, through): (EntityId, Option<EventId>, EventId),
    mut frames: BackfillFrames,
    sender: &mpsc::Sender<ServerFrame>,
    stop: &Stop,
) -> Result<ReadEnd, HistoryUnavailable> {
    let end = history.perceived(observer, since, through, &stop.flag, &mut |fact| {
        frames
            .push(&fact)
            .map_or(ControlFlow::Continue(()), |frame| {
                hand_over(sender, frame, stop)
            })
    })?;
    Ok(match end {
        ReadEnd::Stopped => ReadEnd::Stopped,
        ReadEnd::Completed => match hand_over(sender, frames.finish(), stop) {
            ControlFlow::Continue(()) => ReadEnd::Completed,
            ControlFlow::Break(()) => ReadEnd::Stopped,
        },
    })
}

/// Waits until the channel takes `frame`, or the reader is stopped, or the session has gone.
fn hand_over(
    sender: &mpsc::Sender<ServerFrame>,
    frame: ServerFrame,
    stop: &Stop,
) -> ControlFlow<()> {
    if stop.raised() {
        return ControlFlow::Break(());
    }
    // A blocking-pool thread is not an async context, so it may wait on the runtime here.
    tokio::runtime::Handle::current().block_on(async {
        tokio::select! {
            biased;
            () = stop.wake.notified() => ControlFlow::Break(()),
            sent = sender.send(frame) => match sent {
                Ok(()) => ControlFlow::Continue(()),
                Err(_) => ControlFlow::Break(()),
            },
        }
    })
}

#[cfg(test)]
mod tests;
