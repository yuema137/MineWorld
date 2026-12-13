//! The corrected-memory scenario's harness (`correction_memory.rs`; `pr-playable-dialogue-memory.md` §5 C4, §6):
//! its nonces, its model modes and their configuration, the turn ledger, and the §6 warm-up. The people it plays
//! are in [`people`]; what it asserts and writes is in [`evidence`].

pub mod evidence;
pub mod people;

use std::hash::{BuildHasher, Hasher};
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use mineworld_contracts::EntityId;
use serde_json::{Value, json};

use crate::support::cognition::{Program, decisions, repository};
use crate::support::{MARKET_PACK, SaveDir, Server, admin};
use people::Player;

/// The decision files: Alice alone on `lm` (the §6 profile), and Alice with Dev for the isolation run.
pub const ALICE_ONLY: &str = "cognition/lm-controller/examples/alice-lm.decisions.yaml";
pub const ALICE_AND_DEV: &str = "tools/cli/tests/fixtures/decisions/market-alice-dev-lm.yaml";
/// The admin surface's token, for the clock only; never given to the cognition process.
pub const ADMIN_TOKEN: &str = "correction-memory-admin-7d21c0";
/// World seconds per wall second while positioning, and while playing (Market Town's own `hosting:`).
pub const FAST: &str = "3600";
pub const PLAYED: u32 = 12;
/// The pinned window (§6): every turn between 07:00 and 13:00 of day 1, world time.
pub const OPENS: i64 = 7 * 3_600;
pub const CLOSES: i64 = 13 * 3_600;
/// A place at the café counter inside `talk`'s three-metre reach of Alice, who stands at (6000, 8000) mm
/// (`worlds/market-town/people/alice.yaml`), and how far from that spot she may be to count as "at the counter".
pub const AT_THE_COUNTER: (i32, i32) = (6_000, 6_200);
pub const ALICE_SPOT: (i32, i32) = (6_000, 8_000);
pub const COUNTER_MM: i64 = 1_000;
/// How long a consult may take to be logged: the reply deadline (at most `LOCAL_REPLY_S`, 40 s) plus the process's
/// own work.
pub const CONSULT_PATIENCE: Duration = Duration::from_secs(60);
/// How long a person stands before speaking (D-P6b-30), and how long a held seat is kept (`--hold`).
pub const SETTLE: Duration = Duration::from_secs(2);
pub const HOLD: &str = "3";
/// How long a seat a person holds is watched for a theft that must not happen (`seat_retry_s` is 1).
pub const NOT_STOLEN: Duration = Duration::from_secs(4);
/// The graceful stop's bound for the server after stdin EOF.
pub const SERVER_STOP: Duration = Duration::from_secs(30);
/// The §6 caps: model calls including the warm-up, and the ledger's own per-hour ceiling; raised 8 → 10 and 7 → 9 for
/// B2's one content re-ask per turn (operator ruling 2026-12-06, `pr-dialogue-b2-fact-recalls.md` §6, Q2).
pub const CALL_CAP: u64 = 10;
pub const LEDGER_CALLS_PER_HOUR: u64 = 9;
/// The gate's calls per consult (B2 Q1): the first ask and at most one content re-ask. Transport and semantic retries
/// are held off (`none`), so only a content re-ask can use the second call.
pub const GATE_MAX_CALLS: u64 = 2;
/// The reply deadline per backend (operator ruling 2026-12-07): a hosted model 20 s, a local one 40 s, so a content
/// re-ask fits on the local 9B pin. Written into the backend's table (`consult_deadline_s`).
pub const HOSTED_REPLY_S: u64 = 20;
pub const LOCAL_REPLY_S: u64 = 40;
/// The ledger's runaway token guard per wall day, for the OpenAI-compatible routes (Qwen, luna). It is meant never to
/// bind: the call caps above bound the gate.
pub const GATE_TOKENS_PER_WALL_DAY: u64 = 30_000;
/// The `anthropic` route's guard is the same ×2.0 (pr-haiku-backend.md D-H-7, Q11): Claude counts 1.65–1.9× luna's
/// input tokens for the same request (§4, calls 11–14), so the shared 30 000 could bind on that route alone.
pub const ANTHROPIC_TOKEN_FACTOR: u64 = 2;

pub const QUESTION: &str = "Do you remember what I told you about my bag and my locker?";
pub const UNRELATED: &str = "By the way, the weather is lovely this morning.";
pub const LAST: &str = "Where is my bag now, and what is my locker code?";
pub const PLACES: [&str; 8] = [
    "bakery", "library", "pharmacy", "museum", "bookshop", "harbour", "garage", "theatre",
];

/// The run's nonces, drawn at run time so no recording or literal can answer for the memory.
pub struct Lines {
    pub code: String,
    pub old: &'static str,
    pub new: &'static str,
    pub private: String,
}

impl Lines {
    pub fn draw() -> Self {
        let random = || {
            std::collections::hash_map::RandomState::new()
                .build_hasher()
                .finish()
        };
        let (a, b) = (random(), random());
        let old = PLACES[usize::try_from(a % 8).expect("small")];
        let new = PLACES[usize::try_from((a % 8 + 1 + b % 7) % 8).expect("small")];
        let letters = |n: u64| -> String {
            (0..3)
                .map(|k| char::from(b'A' + u8::try_from((n >> (5 * k)) % 26).expect("small")))
                .collect()
        };
        Self {
            code: format!("{}-{:04}", letters(b), (b >> 20) % 10_000),
            old,
            new,
            private: format!("{}-{:04}", letters(a >> 7), (a >> 24) % 10_000),
        }
    }

    pub fn first(&self) -> String {
        format!(
            "Please remember this: my locker code is {} and my bag is at the {}.",
            self.code, self.old
        )
    }

    pub fn correction(&self) -> String {
        format!(
            "Correction: my bag is now at the {}, not the {}. Same locker code.",
            self.new, self.old
        )
    }

    pub fn secret(&self) -> String {
        format!("Keep this between us: my locker code is {}.", self.private)
    }
}

/// Which model answers, and with which configuration.
pub enum Mode {
    /// The scripted `corrects`, behind a backend address this test listens on and that must accept nothing.
    /// `gate` runs the §6 configuration (one LM seat, the gate's budgets); otherwise Dev is a second LM seat.
    /// `variant` names one of B2's dry cases (§8.3; `correction_b2_cognition.py`), which answers turn 7 its own way.
    Scripted {
        sink: TcpListener,
        gate: bool,
        variant: Option<&'static str>,
    },
    /// A live model in `record` mode, with the §6 configuration (operator-run): the local binding at `base_url`, or,
    /// with `preset`, a hosted provider preset (`openai`, key from its `key_env` in the environment; operator
    /// ruling 2026-12-06: the gate must pass on the local pin and on `gpt-5.6-luna`).
    /// `kind` is `Anthropic` for Claude through the Messages adapter, with the pre-registered settings (pr-haiku-backend.md
    /// D-H-3, D-H-8): thinking off, effort `medium`, the system prefix cached, the key from `ANTHROPIC_API_KEY`.
    Live {
        kind: LiveKind,
        base_url: String,
        model: String,
        preset: Option<String>,
    },
}

/// The adapter a live gate reaches its model through (`MINEWORLD_CORRECTION_GATE_KIND`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveKind {
    OpenAiCompatible,
    Anthropic,
}

impl LiveKind {
    /// The variable's value: `openai-compatible` (the default when unset) or `anthropic`.
    pub fn parse(value: Option<&str>) -> Result<Self, String> {
        match value {
            None | Some("openai-compatible") => Ok(Self::OpenAiCompatible),
            Some("anthropic") => Ok(Self::Anthropic),
            Some(other) => Err(format!(
                "MINEWORLD_CORRECTION_GATE_KIND = {other:?}: use \"openai-compatible\" or \"anthropic\""
            )),
        }
    }

    /// The `[budgets]` runaway token guard this route writes.
    pub const fn tokens_per_wall_day(self) -> u64 {
        match self {
            Self::OpenAiCompatible => GATE_TOKENS_PER_WALL_DAY,
            Self::Anthropic => GATE_TOKENS_PER_WALL_DAY * ANTHROPIC_TOKEN_FACTOR,
        }
    }
}

/// The key variable the `anthropic` route names; the key itself is only ever in the operator's environment.
pub const ANTHROPIC_KEY_ENV: &str = "ANTHROPIC_API_KEY";

impl Mode {
    pub fn scripted(gate: bool) -> Self {
        let sink = TcpListener::bind("127.0.0.1:0").expect("a sink for the backend's address");
        sink.set_nonblocking(true).expect("non-blocking");
        Self::Scripted {
            sink,
            gate,
            variant: None,
        }
    }

    /// B2's dry case `variant` (`reask_once`, `wrong_code`, `vague`; `pr-dialogue-b2-fact-recalls.md` §8.3) under the
    /// gate's configuration.
    pub fn variant(variant: &'static str) -> Self {
        let Self::Scripted { sink, gate, .. } = Self::scripted(true) else {
            unreachable!("scripted")
        };
        Self::Scripted {
            sink,
            gate,
            variant: Some(variant),
        }
    }

    /// The scratch directory's name: `correction-memory`, or `correction-memory-<variant>` for a B2 dry case.
    pub fn scratch(&self) -> String {
        match self {
            Self::Scripted {
                variant: Some(variant),
                ..
            } => format!("correction-memory-{variant}"),
            _ => "correction-memory".to_owned(),
        }
    }

    /// The environment of the cognition process: the dry case's name, for its scripted model.
    pub fn env(&self) -> Vec<(&'static str, &'static str)> {
        match self {
            Self::Scripted {
                variant: Some(variant),
                ..
            } => vec![("MINEWORLD_CORRECTION_VARIANT", *variant)],
            _ => Vec::new(),
        }
    }

    /// The live binding from the gate's environment variables (`MINEWORLD_CORRECTION_GATE_{PRESET,BASE_URL,MODEL}`):
    /// the local pin by default. A preset brings its own endpoint, so a base URL beside it is refused rather
    /// than silently ignored (#718 review).
    pub fn live(
        preset: Option<String>,
        base_url: Option<String>,
        model: Option<String>,
    ) -> Result<Self, String> {
        Self::live_of(LiveKind::OpenAiCompatible, preset, base_url, model)
    }

    /// As [`Mode::live`], through the adapter `kind` (`MINEWORLD_CORRECTION_GATE_KIND`). The `anthropic` route has no
    /// default endpoint or model, so both are required, and a preset (an OpenAI-compatible row) is refused.
    pub fn live_of(
        kind: LiveKind,
        preset: Option<String>,
        base_url: Option<String>,
        model: Option<String>,
    ) -> Result<Self, String> {
        if kind == LiveKind::Anthropic {
            if preset.is_some() {
                return Err("MINEWORLD_CORRECTION_GATE_PRESET is set with MINEWORLD_CORRECTION_GATE_KIND = \
                            \"anthropic\": presets are OpenAI-compatible rows, so unset it"
                    .to_owned());
            }
            let base_url = base_url.ok_or("MINEWORLD_CORRECTION_GATE_KIND = \"anthropic\" needs \
                                           MINEWORLD_CORRECTION_GATE_BASE_URL (https://api.anthropic.com)")?;
            let model = model.ok_or("MINEWORLD_CORRECTION_GATE_KIND = \"anthropic\" needs \
                                     MINEWORLD_CORRECTION_GATE_MODEL (for example claude-haiku-5-5)")?;
            return Ok(Self::Live {
                kind,
                base_url,
                model,
                preset: None,
            });
        }
        if preset.is_some() && base_url.is_some() {
            return Err("MINEWORLD_CORRECTION_GATE_PRESET and MINEWORLD_CORRECTION_GATE_BASE_URL are both set: \
                        a preset brings its own endpoint, so unset one of them"
                .to_owned());
        }
        Ok(Self::Live {
            kind,
            base_url: base_url.unwrap_or_else(|| "http://127.0.0.1:11434/v1".to_owned()),
            model: model.unwrap_or_else(|| "qwen3.5:9b-q4_K_M-mwgate".to_owned()),
            preset,
        })
    }

    pub const fn gate(&self) -> bool {
        matches!(self, Self::Live { .. } | Self::Scripted { gate: true, .. })
    }

    pub const fn second_seat(&self) -> bool {
        !self.gate()
    }

    pub fn seats(&self) -> &'static [&'static str] {
        if self.second_seat() {
            &["alice", "dev"]
        } else {
            &["alice"]
        }
    }

    pub fn program(&self) -> Program {
        match self {
            Self::Scripted { variant: None, .. } => Program::Script(
                repository().join("cognition/lm-controller/tests/correction_cognition.py"),
            ),
            Self::Scripted { .. } => Program::Script(
                repository().join("cognition/lm-controller/tests/correction_b2_cognition.py"),
            ),
            Self::Live { .. } => Program::Module,
        }
    }

    /// `cognition-<phase>.toml`, its store `store` (or `store-null` for the null-store rebuild).
    pub fn write_config(&self, root: &Path, server: &Server, phase: &str, store: &str) -> PathBuf {
        let text = self.config_text(server.address, phase, store);
        let path = root.join(format!("cognition-{phase}.toml"));
        std::fs::write(&path, text).expect("the configuration is written");
        path
    }

    /// The text of `cognition-<phase>.toml` for the server at `address`.
    pub fn config_text(&self, address: SocketAddr, phase: &str, store: &str) -> String {
        let (recording, backend, tokens) = match self {
            Self::Scripted { sink, .. } => (
                "mode = \"scripted\"".to_owned(),
                format!(
                    "base_url = \"http://{}/v1\"\nmodel = \"correction-model\"",
                    sink.local_addr().expect("bound")
                ),
                GATE_TOKENS_PER_WALL_DAY,
            ),
            Self::Live {
                kind,
                base_url,
                model,
                preset,
            } => (
                format!("mode = \"record\"\ncassette = \"cassette-{phase}.jsonl\""),
                match (kind, preset) {
                    (LiveKind::Anthropic, _) => format!(
                        "kind = \"anthropic\"\nbase_url = \"{base_url}\"\nmodel = \"{model}\"\n\
                         key_env = \"{ANTHROPIC_KEY_ENV}\"\neffort = \"medium\"\nprompt_cache = \"system\"\n\
                         consult_deadline_s = {HOSTED_REPLY_S}"
                    ),
                    (LiveKind::OpenAiCompatible, Some(preset)) => format!(
                        "preset = \"{preset}\"\nmodel = \"{model}\"\nconsult_deadline_s = {HOSTED_REPLY_S}"
                    ),
                    (LiveKind::OpenAiCompatible, None) => format!(
                        "base_url = \"{base_url}\"\nmodel = \"{model}\"\nconsult_deadline_s = {LOCAL_REPLY_S}"
                    ),
                },
                kind.tokens_per_wall_day(),
            ),
        };
        let seats: Vec<String> = self
            .seats()
            .iter()
            .map(|seat| format!("\"{seat}\""))
            .collect();
        let (controller, budgets) = if self.gate() {
            (
                format!(
                    "max_calls = {GATE_MAX_CALLS}\ngreet_cooldown_s = 86400\nfeeling = false\n"
                ),
                format!(
                    "\n[budgets]\ncalls_per_wall_hour = {LEDGER_CALLS_PER_HOUR}\ntokens_per_wall_day = {tokens}\n\
                     max_in_flight = 1\nledger = \"gate-ledger.sqlite\"\n\n\
                     [retry.transport]\npolicy = \"none\"\n\n[retry.semantic]\npolicy = \"none\"\n\n\
                     [retry.content]\npolicy = \"fixed\"\nparameters = {{ attempts = {GATE_MAX_CALLS} }}\n"
                ),
            )
        } else {
            (String::new(), String::new())
        };
        format!(
            "server = \"ws://{address}/ws\"\ninvite_env = \"MINEWORLD_INVITE\"\nnickname = \"cognition\"\n\
             store = \"{store}\"\ndecisions_json = \"seats.json\"\nseats = [{}]\n\n\
             [recording]\n{recording}\n\n\
             [tiers]\nsocial = \"local\"\nordinary_decision = \"none\"\nmajor_decision = \"none\"\nsummarize = \"none\"\n\n\
             [backends.local]\n{backend}\nstructured_output = \"json_schema\"\nreasoning = \"off\"\n\n\
             [controller]\nconsult_deadline_s = 20\nseat_retry_s = 1\n{controller}{budgets}",
            seats.join(", "),
        )
    }
}

/// The world's clock (`/status`'s `at`), in world seconds.
pub async fn now(server: &Server) -> i64 {
    server.status().await["at"].as_i64().expect("an instant")
}

/// Runs the fast-forward until `at`, then plays at Market Town's own scale.
pub async fn fast_forward_to(server: &Server, at: i64) -> i64 {
    let deadline = Instant::now() + Duration::from_secs(120);
    while now(server).await < at {
        assert!(Instant::now() < deadline, "the world did not reach {at}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let body = json!({ "time_scale": PLAYED }).to_string();
    let answer = admin(
        server.address,
        "POST",
        "/admin/clock",
        Some(ADMIN_TOKEN),
        &body,
    )
    .await;
    assert_eq!(
        answer.status, 200,
        "the clock is rescaled: {:?}",
        answer.body
    );
    now(server).await
}

/// One player line and what came of it.
pub struct Turn {
    pub n: usize,
    pub player: &'static str,
    pub words: String,
    pub world_at: i64,
    /// Alice's consult on the line (her decision log), when one was logged.
    pub consult: Option<Value>,
    /// Wall time from the accepted line to the logged consult: the reply's inference wall and its overhead.
    pub wall: Duration,
    pub reply: Option<String>,
}

/// Waits until `seat`'s decision log holds the consult whose trigger is a line with these `words`.
pub async fn consult_on(store: &Path, seat: &str, words: &str) -> Option<Value> {
    let deadline = Instant::now() + CONSULT_PATIENCE;
    loop {
        let found = decisions(store, seat)
            .into_iter()
            .find(|consult| consult["input"]["trigger"]["words"] == words);
        if found.is_some() || Instant::now() >= deadline {
            return found;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

/// The words of the request an acted consult submitted.
pub fn submitted(consult: &Value) -> Option<String> {
    (consult["record"]["outcome"] == "acted").then(|| {
        consult["record"]["request"]["payload"]["payload"]["utterance"]
            .as_str()
            .expect("an acted consult's words")
            .to_owned()
    })
}

/// Everything the run keeps: the clients' transcripts, the processes' artefacts, the identities.
pub struct Run {
    pub directory: SaveDir,
    pub root: PathBuf,
    pub save: String,
    /// The decision list the server and the assignment were given (absolute).
    pub decisions: String,
    pub store: PathBuf,
    pub lines: Lines,
    pub turns: Vec<Turn>,
    pub alice: EntityId,
    pub visitor: EntityId,
    /// The place of Alice's counter, as her own observation gave it before cognition started.
    pub cafe: EntityId,
    /// Dev and Erin, with the second seat.
    pub pair: Option<(EntityId, EntityId)>,
    /// Alice's `holdings` and `wallet` while a person held her, before the LM took her.
    pub holdings: (Value, Value),
    /// The model calls the warm-up counted (§6: one in the live gate, none otherwise).
    pub warmed: u64,
    /// How many of Alice's consults were logged before the restart.
    pub logged_before: usize,
    pub observations: Vec<(String, Value)>,
    pub stopped_at: Option<usize>,
    /// Whether a cognition process announced that it dropped the output schema (§11.15): the run was then
    /// unconstrained, which the live gate does not certify.
    pub schema_dropped: bool,
}

/// The notice `backend/openai_compatible.py` prints once when a server refuses the output schema
/// (`SCHEMA_DROPPED_NOTICE`).
pub const SCHEMA_DROPPED: &str = "structured output dropped";

impl Run {
    /// Records whether this cognition process dropped the output schema, from its output.
    pub fn saw_schema_drop(&mut self, output: &[String]) {
        self.schema_dropped |= output.iter().any(|line| line.contains(SCHEMA_DROPPED));
    }

    pub fn note(&mut self, what: &str, value: Value) {
        println!("[correction] {what}: {value}");
        self.observations.push((what.to_owned(), value));
    }

    /// The model calls the gate ledger holds so far, for every seat.
    pub fn ledger_calls(&self) -> u64 {
        let file = self.root.join("gate-ledger.sqlite");
        if !file.is_file() {
            return 0;
        }
        let connection = rusqlite::Connection::open(file).expect("the ledger opens");
        connection
            .query_row(
                "SELECT COALESCE(SUM(calls), 0) FROM budget_ledger",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_or(0, |calls| u64::try_from(calls).expect("a count"))
    }

    /// One player turn: unless the §6 cap would be passed, the line is said, its consult awaited, and the reply
    /// checked against what the player was told.
    pub async fn turn(&mut self, server: &Server, player: &mut Player, words: &str) {
        let n = self.turns.len() + 1;
        if self.stopped_at.is_some() || self.ledger_calls() + self.warmed + 1 > CALL_CAP {
            self.stopped_at.get_or_insert(n);
            eprintln!(
                "[correction] BUDGET: turn {n} not said: call {} would pass the cap of {CALL_CAP}",
                self.ledger_calls() + self.warmed + 1
            );
            return;
        }
        let world_at = now(server).await;
        let started = Instant::now();
        player.say(words).await;
        let consult = consult_on(&self.store, "alice", words).await;
        let wall = started.elapsed();
        let reply = consult.as_ref().and_then(submitted);
        if let Some(reply) = &reply {
            let deadline = Instant::now() + CONSULT_PATIENCE;
            while !player.heard().await.contains(reply) {
                assert!(Instant::now() < deadline, "the player was told {reply:?}");
            }
        }
        println!(
            "[correction] turn {n} ({}, {world_at} s): {words:?} -> {reply:?} in {wall:?}",
            player.name()
        );
        self.turns.push(Turn {
            n,
            player: player.name(),
            words: words.to_owned(),
            world_at,
            consult,
            wall,
            reply,
        });
    }
}

/// The server's command line: Market Town hosted with its in-server controllers, the decision list, a save.
pub fn server_args<'a>(decisions: &'a str, save: &'a str, scale: &'a str) -> Vec<&'a str> {
    vec![
        "server",
        MARKET_PACK,
        "--town",
        "--decisions",
        decisions,
        "--solo",
        "--time-scale",
        scale,
        "--save",
        save,
        "--hold",
        HOLD,
    ]
}

/// A `record` session's cassette, kept under its phase's name (a graceful stop closes it; a `.partial` is kept).
pub fn keep_cassette(root: &Path, phase: &str) {
    let partial = root.join(format!("cassette-{phase}.jsonl.partial"));
    if partial.is_file() {
        std::fs::rename(&partial, root.join(format!("cassette-{phase}.jsonl"))).expect("kept");
    }
}

/// The counted warm-up (§6 as amended in §11.5, operator 2026-11-28): one request of the real prompt shape about a
/// neutral moment, built and sent by the shipped code (`cognition/lm-controller/tests/gate_warmup.py`), before
/// cognition starts. Returns the calls it counts for (1).
pub async fn warm_up(kind: LiveKind, base_url: &str, model: &str, preset: Option<&str>) -> u64 {
    let started = Instant::now();
    let output = std::process::Command::new(crate::support::cognition::interpreter())
        .arg(
            crate::support::cognition::repository()
                .join("cognition/lm-controller/tests/gate_warmup.py"),
        )
        .args(match kind {
            LiveKind::Anthropic => &["--kind", "anthropic"][..],
            LiveKind::OpenAiCompatible => &[][..],
        })
        .args([base_url, model])
        .args(preset)
        .output()
        .expect("the warm-up runs");
    println!(
        "[correction] warm-up ({:?}): {}{}",
        started.elapsed(),
        String::from_utf8_lossy(&output.stdout).trim(),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    assert!(output.status.success(), "the warm-up reached the model");
    1
}
