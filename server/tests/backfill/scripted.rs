//! The scripted history the backfill tests run against, and the world it is the history of.

use std::net::SocketAddr;
use std::ops::ControlFlow;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use mineworld_contracts::{
    EntityId, EntityType, EventEnvelope, EventId, Observation, Visibility, Wording, WorldTime,
};
use mineworld_kernel::{Emission, World};
use mineworld_server::{
    EventPerception, HistoryUnavailable, HostConfig, HostError, HostedController, HostedWorld,
    PerceivedHistory, Perception, PerceptionContext, ReadEnd, WireObservation, WorldHost, app,
};

use crate::support::{self, ALICE, BOB, CAROL, DAVE, key};

/// The facts the world recorded after it was hosted, as the stub audience saw them.
pub type Log = Arc<Mutex<Vec<EventEnvelope>>>;

/// `Public` reaches everybody, anything else exactly its participants.
pub fn admitted(fact: &EventEnvelope, observer: EntityId) -> bool {
    match fact.visibility() {
        Visibility::Public => true,
        _ => fact.participants().contains(&observer),
    }
}

pub struct TableAudience(Log);

impl EventPerception for TableAudience {
    fn record(&mut self, fact: &EventEnvelope) {
        self.0.lock().expect("sound").push(fact.clone());
    }

    fn admits(&self, fact: &EventEnvelope, observer: EntityId) -> bool {
        admitted(fact, observer)
    }
}

// ---------------------------------------------------------------------------------------------
// The scripted history.
// ---------------------------------------------------------------------------------------------

/// Where a full read fails: never, on the first read only, or on every read — at the fact with this id.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fail {
    Never,
    Once(u64),
    Always(u64),
}

/// The longest a read waits at a closed gate.
pub const GATE_LIMIT: Duration = Duration::from_secs(20);

/// A gate a read waits at, until the test opens it or the read is stopped.
#[derive(Default)]
pub struct Gate {
    pub open: Mutex<bool>,
    pub changed: Condvar,
}

impl Gate {
    /// Whether the gate opened (rather than the read being stopped).
    /// Gives up after [`GATE_LIMIT`], so that a server that never stops its reader fails the test
    /// rather than hanging it.
    pub fn pass(&self, stop: &AtomicBool) -> bool {
        let since = Instant::now();
        let mut open = self.open.lock().expect("sound");
        while !*open {
            if stop.load(Ordering::Relaxed) || since.elapsed() > GATE_LIMIT {
                return false;
            }
            open = self
                .changed
                .wait_timeout(open, Duration::from_millis(5))
                .expect("sound")
                .0;
        }
        true
    }

    pub fn open(&self) {
        *self.open.lock().expect("sound") = true;
        self.changed.notify_all();
    }
}

/// What a test sets, and what it reads back.
pub struct Script {
    /// The world's genesis facts, set when it is built; then the live log.
    pub genesis: Mutex<Vec<EventEnvelope>>,
    pub log: Log,
    pub alice: Mutex<Option<EntityId>>,
    pub fail: Fail,
    /// The probe of a failed fact fails too (a permanent failure); otherwise it passes.
    pub probe_fails: bool,
    /// The history cannot even be opened.
    pub open_fails: bool,
    /// How long each folded fact takes.
    pub per_fact: Duration,
    /// After this many offered facts, a read waits at `gate`.
    pub gate_after: Option<usize>,
    pub gate: Gate,
    pub reads: AtomicUsize,
    pub probes: AtomicUsize,
    pub opens: AtomicUsize,
    /// Reads not yet returned: the history's open handles.
    pub reading: AtomicUsize,
    pub offered: AtomicUsize,
    pub stopped: AtomicUsize,
    pub completed: AtomicUsize,
    /// The history's open (`verify(None)`) waits at `open_gate`: the welcome cannot be written yet (#760).
    pub hold_open: bool,
    pub open_gate: Gate,
    /// How often the world was asked to word a fact; a world that words nothing when `None` (#1091).
    pub worded: Option<Arc<AtomicUsize>>,
    /// When set, `bob` is hosted by an in-server controller that counts its decisions here (#760).
    pub hosted_decisions: Option<Arc<AtomicUsize>>,
    /// The host's `words_kept`.
    pub words_kept: usize,
}

impl Script {
    pub fn new() -> Self {
        Self {
            genesis: Mutex::default(),
            log: Arc::default(),
            alice: Mutex::default(),
            fail: Fail::Never,
            probe_fails: false,
            open_fails: false,
            per_fact: Duration::ZERO,
            gate_after: None,
            gate: Gate::default(),
            reads: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
            opens: AtomicUsize::new(0),
            reading: AtomicUsize::new(0),
            offered: AtomicUsize::new(0),
            stopped: AtomicUsize::new(0),
            completed: AtomicUsize::new(0),
            hold_open: false,
            open_gate: Gate::default(),
            worded: None,
            words_kept: HostConfig::default().words_kept,
            hosted_decisions: None,
        }
    }

    /// (full reads, probes, opens).
    pub fn asked(&self) -> (usize, usize, usize) {
        (
            self.reads.load(Ordering::SeqCst),
            self.probes.load(Ordering::SeqCst),
            self.opens.load(Ordering::SeqCst),
        )
    }

    pub fn reading(&self) -> usize {
        self.reading.load(Ordering::SeqCst)
    }

    /// Everything the world has recorded, oldest first.
    pub fn facts(&self) -> Vec<EventEnvelope> {
        let mut facts = self.genesis.lock().expect("sound").clone();
        facts.extend(self.log.lock().expect("sound").iter().cloned());
        facts
    }
}

pub struct ScriptedHistory(Arc<Script>);

impl ScriptedHistory {
    fn fold(
        &self,
        (observer, since, through, read): (EntityId, Option<EventId>, EventId, usize),
        stop: &AtomicBool,
        each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
    ) -> Result<ReadEnd, HistoryUnavailable> {
        let script = &self.0;
        // Like a save's fold: every fact from the first, judged one at a time.
        for fact in script
            .facts()
            .into_iter()
            .take_while(|fact| fact.id() <= through)
        {
            if stop.load(Ordering::Relaxed) {
                return Ok(ReadEnd::Stopped);
            }
            if !script.per_fact.is_zero() {
                std::thread::sleep(script.per_fact);
            }
            let failing = match script.fail {
                Fail::Never => None,
                Fail::Once(at) => (read == 1).then_some(at),
                Fail::Always(at) => Some(at),
            };
            if failing == Some(fact.id().raw()) {
                return Err(HistoryUnavailable::new("a scripted failure").at(fact.id()));
            }
            if !admitted(&fact, observer) || since.is_some_and(|since| fact.id() <= since) {
                continue;
            }
            if script.gate_after == Some(script.offered.load(Ordering::SeqCst))
                && !script.gate.pass(stop)
            {
                return Ok(ReadEnd::Stopped);
            }
            script.offered.fetch_add(1, Ordering::SeqCst);
            if each(fact).is_break() {
                return Ok(ReadEnd::Stopped);
            }
        }
        Ok(ReadEnd::Completed)
    }
}

impl PerceivedHistory for ScriptedHistory {
    fn perceived(
        &self,
        observer: EntityId,
        since: Option<EventId>,
        through: EventId,
        stop: &AtomicBool,
        each: &mut dyn FnMut(EventEnvelope) -> ControlFlow<()>,
    ) -> Result<ReadEnd, HistoryUnavailable> {
        let script = &self.0;
        let read = script.reads.fetch_add(1, Ordering::SeqCst) + 1;
        script.reading.fetch_add(1, Ordering::SeqCst);
        let end = self.fold((observer, since, through, read), stop, each);
        match end {
            Ok(ReadEnd::Stopped) => script.stopped.fetch_add(1, Ordering::SeqCst),
            Ok(ReadEnd::Completed) => script.completed.fetch_add(1, Ordering::SeqCst),
            Err(_) => 0,
        };
        script.reading.fetch_sub(1, Ordering::SeqCst);
        end
    }

    fn verify(&self, at: Option<EventId>) -> Result<(), HistoryUnavailable> {
        let script = &self.0;
        match at {
            None => {
                script.opens.fetch_add(1, Ordering::SeqCst);
                if script.hold_open {
                    script.open_gate.pass(&AtomicBool::new(false));
                }
                if script.open_fails {
                    return Err(HistoryUnavailable::new(
                        "a scripted history that will not open",
                    ));
                }
            }
            Some(at) => {
                script.probes.fetch_add(1, Ordering::SeqCst);
                if script.probe_fails {
                    return Err(HistoryUnavailable::new("a scripted failure").at(at));
                }
            }
        }
        Ok(())
    }
}

/// `support`'s two packs and four people, then `facts` public lines of `words` bytes each, all stated at
/// genesis — ids 5 onward, after the four `placed` facts nobody learns of. Alice and Bob are the seats.
pub fn scripted_world(
    script: &Arc<Script>,
    facts: usize,
    words: usize,
) -> Result<HostedWorld, HostError> {
    let mut world = World::new();
    world.install(support::Placement)?;
    world.install(support::Chatter)?;
    let mut genesis = Vec::new();
    let mut people = Vec::new();
    for (person, room) in [
        (ALICE, support::CAFE),
        (BOB, support::STREET),
        (CAROL, support::CAFE),
        (DAVE, support::STREET),
    ] {
        let entity = world.create_entity(key(person), EntityType::Person)?;
        genesis.push(support::placed(entity, room));
        people.push(entity);
    }
    let line = "w".repeat(words);
    for _ in 0..facts {
        let spoke = support::Spoke {
            words: line.clone(),
            to: people[1],
        };
        genesis.push(
            Emission::new::<support::Spoke>(support::payload(&spoke), Visibility::Public)
                .about(vec![people[0], people[1]]),
        );
    }
    *script.genesis.lock().expect("sound") = world.genesis(WorldTime::EPOCH, genesis)?;
    *script.alice.lock().expect("sound") = Some(people[0]);
    let hosted = HostedWorld::new(world)
        .seating(support::seats())
        .perceiving(Counts(script.worded.clone()))
        .perceiving_events(TableAudience(Arc::clone(&script.log)))
        .with_history(ScriptedHistory(Arc::clone(script)));
    Ok(match &script.hosted_decisions {
        Some(decisions) => {
            let decisions = Arc::clone(decisions);
            hosted.hosting(key(BOB), move |_bound| {
                Box::new(Counting(Arc::clone(&decisions)))
            })
        }
        None => hosted,
    })
}

/// Shows nothing, and words each fact with the number of times it was asked: a fact worded a second time
/// would read otherwise.
struct Counts(Option<Arc<AtomicUsize>>);

impl Perception for Counts {
    fn observe(&self, context: &PerceptionContext<'_>) -> WireObservation {
        Observation::new(context.observer(), context.at())
    }

    fn word_fact(
        &self,
        _context: &PerceptionContext<'_>,
        _fact: &EventEnvelope,
    ) -> Option<Wording> {
        let asked = self.0.as_ref()?.fetch_add(1, Ordering::SeqCst) + 1;
        Wording::new(format!("worded {asked}"), vec![]).ok()
    }
}

/// An in-server controller that decides nothing, every world second, and counts each time it is asked: what
/// shows the fallback drives a seat.
struct Counting(Arc<AtomicUsize>);

impl HostedController for Counting {
    fn next_consult(&self, after: WorldTime) -> WorldTime {
        WorldTime::from_seconds(after.seconds() + 1)
    }

    fn decide(
        &mut self,
        _observation: &mineworld_server::WireObservation,
    ) -> Option<mineworld_contracts::ActionRequest> {
        self.0.fetch_add(1, Ordering::SeqCst);
        None
    }

    fn rescaled(&mut self, _pending: WorldTime, _scale: std::num::NonZeroU32) {}
}

/// The id of the n-th public line, counting from 1 (the four `placed` facts come first).
pub const fn line(n: u64) -> u64 {
    n + 4
}

/// Hosts the scripted world and serves it. `small` gives the listening socket a small send buffer, which
/// accepted sockets inherit, so that a client that reads nothing blocks the server's sends at once.
pub async fn serve(
    script: &Arc<Script>,
    facts: usize,
    words: usize,
    small: bool,
) -> (WorldHost, SocketAddr) {
    let built = Arc::clone(script);
    let config = HostConfig {
        words_kept: script.words_kept,
        ..support::brisk()
    };
    let host = WorldHost::spawn(config, move || scripted_world(&built, facts, words))
        .await
        .expect("the world starts");
    let socket = tokio::net::TcpSocket::new_v4().expect("a socket");
    if small {
        socket.set_send_buffer_size(4_096).expect("a send buffer");
    }
    socket
        .bind("127.0.0.1:0".parse().expect("an address"))
        .expect("bound");
    let listener = socket.listen(64).expect("listening");
    let address = listener.local_addr().expect("an address");
    let served = host.clone();
    tokio::spawn(async move {
        let _ = app::serve(listener, served, support::admission()).await;
    });
    (host, address)
}
