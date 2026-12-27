//! **Corrected memory across a real save, and the same Alice under every controller**
//! (`pr-playable-dialogue-memory.md` §5 C4, §6; operator requirement check 2).
//!
//! ```text
//! mineworld server worlds/market-town --town --decisions … --solo --time-scale 12 --save DIR
//!           --stop-on-stdin-eof                      plain clients hold alice and visitor (and, with the
//!                                                    second seat, dev and erin) from genesis: nobody they
//!                                                    hold moves, so Alice stays at her counter
//! POST /admin/clock {"time_scale": 12} at ≥ 07:00    her punctual 05:30 part has begun; the next is not punctual
//! python … --config cognition-1.toml                 her `lm` seat; refused while a person holds her
//! alice's client leaves                              rule → person → LM: cognition takes her
//! 1  protocol client "2d" on visitor                 a runtime nonce code + where the bag is
//!    leave · the MCP agent (`mineworld_agent`) takes visitor
//! 2  question  3  correction (new place, same code)  4  an unrelated line
//!    [second seat] erin tells dev a private nonce in the park, which Alice never perceives
//! SIGINT cognition, stdin EOF server                 both graceful; the same save, the same store
//! restart both; protocol client "3d" on visitor
//! 5  where is my bag now, and what is my code?
//! ```
//!
//! The model is either the scripted `corrects` (`cognition/lm-controller/tests/correction_cognition.py`), which
//! answers a question only from the remembered lines the request shows (the newest place line, the code line,
//! each cited), or the local model in `record` mode (the §6 live gate, operator-run). Every claim is read from
//! an artefact a reviewer can open: the save (`perceived`, the journal), the memory home, the decision logs, and
//! what each client was told. The questions never contain the answers. Entity ids come from welcomes and tags.
//!
//! # Where these tests run
//!
//! The scripted scenario needs the Python workspace, so it is ignored with a reason and run by the `python`
//! layer (`scripts/ci_layer.py`). The live gate is operator-run, once, on the final head (§6):
//!
//! ```sh
//! MINEWORLD_CORRECTION_GATE_OUT=/abs/dir cargo test -p mineworld-cli --test correction_memory -- \
//!   --ignored --exact the_bounded_live_gate --nocapture
//! ```
//!
//! `MINEWORLD_CORRECTION_GATE_BASE_URL` and `MINEWORLD_CORRECTION_GATE_MODEL` override the local binding
//! (`http://127.0.0.1:11434/v1`, `qwen3.5:9b-q4_K_M-mwgate`: Qwen3.5-9B, its Q4_K_M GGUF build, which Ollama can
//! grammar-constrain, with the gate's sampling lines pinned by
//! `cognition/lm-controller/tests/fixtures/ollama/qwen3.5-9b-q4km-gate.Modelfile`, §11.24; the earlier 4B pin is
//! `qwen3.5-4b-q4km-gate.Modelfile`, §11.14 and §11.15);
//! `MINEWORLD_CORRECTION_GATE_PRESET=openai` with `MINEWORLD_CORRECTION_GATE_MODEL=gpt-5.6-luna` runs the gate
//! against the hosted model through the `openai` provider preset (its key from `OPENAI_API_KEY` in the
//! environment; operator ruling 2026-12-06: the gate must pass on both models, §11.28). A preset brings its own
//! endpoint, so setting `MINEWORLD_CORRECTION_GATE_BASE_URL` beside it is refused;
//! `MINEWORLD_CORRECTION_GATE_KIND=anthropic` with `MINEWORLD_CORRECTION_GATE_BASE_URL=https://api.anthropic.com` and
//! `MINEWORLD_CORRECTION_GATE_MODEL=claude-haiku-5-5` runs it on Claude through the Messages adapter, with the
//! pre-registered settings (thinking off, effort `medium`, the system prefix cached; key from `ANTHROPIC_API_KEY`
//! in the environment; `pr-haiku-backend.md` D-H-8): both variables are required, and a preset is refused;
//! `MINEWORLD_CORRECTION_GATE_DRY=1` runs the same harness, gate
//! configuration and evidence with the scripted model instead (no warm-up, no model call).

mod correction;
mod support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ChildStdin;
use std::time::Instant;

use correction::evidence::{
    calls_of, checked_citations, cited_validly, dir_size, facts, isolated, machine_checks,
    newest_action, no_trigger_replayed, others_acted, others_between, over_reasked, per_turn,
    sources_check, store_resumed, write_evidence,
};
use correction::people::{
    Agent, Held, Player, feed, hold, hold_when_free, leave, own_component, whereabouts,
};
use correction::{
    ADMIN_TOKEN, ALICE_AND_DEV, ALICE_ONLY, ALICE_SPOT, AT_THE_COUNTER, CALL_CAP, CLOSES,
    COUNTER_MM, LAST, LEDGER_CALLS_PER_HOUR, Lines, LiveKind, Mode, NOT_STOLEN, OPENS, PLAYED,
    QUESTION, Run, SERVER_STOP, UNRELATED, consult_on, keep_cassette, now, server_args, warm_up,
};
use serde_json::{Value, json};
use support::cognition::{
    Cognition, decisions, repository, seat_retaken, seat_taken, store_rows, write_seats,
};
use support::{Captured, MARKET_PACK, SaveDir, Server, may_talk_to, run_command, talk};

/// A hosted world and the standard input whose end stops it gracefully (`--stop-on-stdin-eof`).
struct Hosting {
    server: Server,
    stdin: ChildStdin,
    captured: Captured,
}

impl Hosting {
    async fn start(decisions: &str, save: &str, scale: &str) -> Self {
        let env = [("MINEWORLD_ADMIN_TOKEN", ADMIN_TOKEN)];
        let (server, stdin, captured) =
            Server::start_stoppable(&server_args(decisions, save, scale), &env).await;
        Self {
            server,
            stdin,
            captured,
        }
    }

    /// The launcher's stop: stdin EOF, then the graceful path (checkpoint, statistics, exit 0).
    async fn stop(self) {
        let Self {
            mut server,
            stdin,
            captured,
        } = self;
        let status = server.stopped_by_eof(stdin, SERVER_STOP).await;
        assert!(status.success(), "the server stopped gracefully: {status}");
        assert!(
            captured
                .stdout()
                .iter()
                .any(|line| line == "[mineworld] stopping"),
            "the server took its graceful path"
        );
    }
}

/// The people held from genesis while the clock runs to the pinned window.
struct Positioned {
    alice: Held,
    window: Held,
    pair: Option<(Held, Held)>,
    /// The gate only (§11.8): Bob, held from genesis until the full stop (and held again after the restart), so
    /// his rule controller never walks him up to Alice or speaks to her. The hold must outlive `position`: a
    /// dropped client hands him back.
    bob: Option<Held>,
}

/// Positioning (§6): plain clients hold Alice and the visitor (and Dev and Erin) from genesis, so nobody they
/// hold moves; the clock runs at 3 600× to 07:00 and then at Market Town's 12×. Alice is shown to be at her
/// counter by her own observation, before any cognition process exists: no model is asked.
async fn position(mode: &Mode) -> (Run, Hosting, Positioned) {
    // One scratch per scenario run in this process: the B2 dry cases may run side by side (support's `SaveDir` refuses
    // a name already in use by another test of the process).
    let directory = SaveDir::new(&mode.scratch());
    let root = PathBuf::from(directory.path());
    std::fs::create_dir_all(&root).expect("the scratch directory");
    let save = root.join("save").to_str().expect("UTF-8").to_owned();
    let decisions_file = if mode.second_seat() {
        ALICE_AND_DEV
    } else {
        ALICE_ONLY
    };
    write_seats(&root, MARKET_PACK, decisions_file);
    let decisions_path = repository().join(decisions_file);
    let decisions_arg = decisions_path.to_str().expect("UTF-8").to_owned();
    let hosting = Hosting::start(&decisions_arg, &save, PLAYED).await;
    let mut alice = hold(&hosting.server, "alice").await;
    let window = hold(&hosting.server, "visitor").await;
    let pair = if mode.second_seat() {
        Some((
            hold(&hosting.server, "dev").await,
            hold(&hosting.server, "erin").await,
        ))
    } else {
        None
    };
    // §11.8 (operator ruling Q-DM-G4 = A): in the gate, a person holds Bob from genesis until the full stop, so he
    // never walks up to Alice and never speaks to her; the call budget then holds Vera's turns only.
    let bob = if mode.gate() {
        Some(hold(&hosting.server, "bob").await)
    } else {
        None
    };
    let t0 = now(&hosting.server).await;
    assert!(t0 >= OPENS, "the world begins at 07:00 (ARC-371): {t0}");
    let meals = feed(&mut alice).await;
    let needs = own_component(&mut alice, "needs").await;
    let (place, spot) = whereabouts(&mut alice).await;
    let off = i64::from(spot.0 - ALICE_SPOT.0).pow(2) + i64::from(spot.1 - ALICE_SPOT.1).pow(2);
    assert!(
        off <= COUNTER_MM * COUNTER_MM,
        "Alice is at her counter before cognition starts: {spot:?}"
    );
    let holdings = (
        own_component(&mut alice, "holdings").await,
        own_component(&mut alice, "wallet").await,
    );
    assert!(
        holdings.0.is_object() && holdings.1.is_object(),
        "Alice sees what she holds"
    );
    let mut run = Run {
        store: root.join("store"),
        root,
        save,
        decisions: decisions_arg,
        lines: Lines::draw(),
        turns: Vec::new(),
        alice: alice.id,
        visitor: window.id,
        cafe: place,
        pair: pair.as_ref().map(|(dev, erin)| (dev.id, erin.id)),
        holdings,
        warmed: 0,
        logged_before: 0,
        observations: Vec::new(),
        stopped_at: None,
        schema_dropped: false,
        directory,
    };
    run.note(
        "positioned",
        json!({ "world_at": t0, "alice_place": place.raw(), "alice_at": [spot.0, spot.1],
                "alice_took_over": format!("{:?}", alice.took_over),
                "holdings": run.holdings.0, "wallet": run.holdings.1,
                "meals": meals, "needs": needs,
                "store_bytes": dir_size(&run.store), "save_bytes": dir_size(Path::new(&run.save)) }),
    );
    assert_eq!(
        format!("{:?}", alice.took_over),
        "Hosted",
        "rule → person: the pack's rule controller was driving Alice when the person took her"
    );
    (
        run,
        hosting,
        Positioned {
            alice,
            window,
            pair,
            bob,
        },
    )
}

/// Before the restart: cognition is refused while a person holds Alice, takes her once the person leaves (rule
/// → person → LM), and hears turns 1–4 — the first from a protocol window, the rest from the MCP agent that
/// takes the visitor's seat after the window leaves. With the second seat, Erin tells Dev a private nonce.
/// Then the full stop: cognition by its operator stop, the server by stdin EOF.
async fn before_the_restart(mode: &Mode, run: &mut Run, hosting: Hosting, people: Positioned) {
    let Positioned {
        alice,
        mut window,
        pair,
        bob,
    } = people;
    // §6 row 1 (§11.10): the player already stands at the counter when cognition starts, so her walk there is no
    // arrival Alice's seat perceives.
    let place = whereabouts(&mut window).await.0;
    window
        .client
        .walk_there(window.id, place, Some(AT_THE_COUNTER))
        .await;
    let config = mode.write_config(&run.root, &hosting.server, "1", "store");
    let mut cognition = Cognition::start(&run.root, &mode.program(), &config, &mode.env());
    tokio::time::sleep(NOT_STOLEN).await;
    assert!(
        cognition.ended().is_none() && !run.store.join("alice.resume").exists(),
        "a seat a person holds is never taken (take_over is false): {:?}",
        cognition.output()
    );
    leave(alice).await;
    seat_taken(&run.store, "alice", &mut cognition).await;
    let erin = match pair {
        Some((dev, erin)) => {
            leave(dev).await;
            seat_taken(&run.store, "dev", &mut cognition).await;
            Some(erin)
        }
        None => None,
    };
    let mut player = Player::Window {
        held: Box::new(window),
        alice: run.alice,
    };
    let first = run.lines.first();
    run.turn(&hosting.server, &mut player, &first).await;
    let said_first = newest_action(run);
    if let Player::Window { held, .. } = player {
        leave(*held).await;
    }
    let agent = Agent::start(&hosting.server, &run.root);
    run.note("mcp agent joined", agent.ready.clone());
    let mut player = Player::Agent(agent);
    let correction = run.lines.correction();
    for words in [QUESTION, correction.as_str(), UNRELATED] {
        run.turn(&hosting.server, &mut player, words).await;
    }
    if let Some(erin) = erin {
        private_exchange(run, erin).await;
    }
    if !mode.gate() {
        another_resident_acts(run, said_first).await;
    }
    if let Player::Agent(agent) = player {
        agent.leave();
    }
    cognition.stop();
    run.saw_schema_drop(&cognition.output());
    if let Some(bob) = bob {
        leave(bob).await;
    }
    hosting.stop().await;
    keep_cassette(&run.root, "1");
}

/// The town lives on while they talk, which is what makes Alice's memory hers alone. Residents set out at rates per
/// world hour (`ARC-392`), and four quick turns are about a world minute, in which often nobody does: the conversation
/// stays open until somebody has.
async fn another_resident_acts(run: &Run, since: u64) {
    let deadline = Instant::now() + std::time::Duration::from_secs(120);
    while others_between(run, since, newest_action(run) + 1) == 0 {
        assert!(
            Instant::now() < deadline,
            "no other resident acted for 24 world minutes"
        );
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }
}

/// Erin tells Dev a private nonce in the park, where Alice is not: a fact Alice never perceives, held in the
/// same memory home as hers.
async fn private_exchange(run: &Run, mut erin: Held) {
    let (dev, _) = run.pair.expect("the second seat");
    erin.client
        .observation_where("talk to Dev available", |seen| may_talk_to(seen, dev))
        .await;
    let secret = run.lines.secret();
    erin.client
        .talk_accepted(talk(erin.id, dev, &secret), dev)
        .await;
    assert!(
        consult_on(&run.store, "dev", &secret).await.is_some(),
        "Dev's seat consulted on Erin's line"
    );
    leave(erin).await;
}

/// After the restart on the same save and the same store: turn 5 from a protocol window; the store resumed;
/// (scripted) the null-store rebuild for contrast; then LM → rule → person: the same Alice, with what she held
/// and what she heard.
async fn after_the_restart(
    mode: &Mode,
    run: &mut Run,
    before: (String, Option<u64>, Vec<(i64, u64)>),
) {
    let hosting = Hosting::start(&run.decisions, &run.save, PLAYED).await;
    // §11.8: in the gate Bob stays held after the restart too, before cognition starts, so phase 2 holds Vera's
    // arrival and last line only.
    let bob = if mode.gate() {
        Some(hold(&hosting.server, "bob").await)
    } else {
        None
    };
    let mut window = hold(&hosting.server, "visitor").await;
    assert_eq!(window.id, run.visitor, "the same visitor after the restart");
    let config = mode.write_config(&run.root, &hosting.server, "2", "store");
    // The store keeps phase 1's resume file: the seat is this process's once the file is written again (a run whose
    // turn 7 the budget refused stops this process at once, and must not stop it mid-import).
    let started = std::time::SystemTime::now();
    let mut cognition = Cognition::start(&run.root, &mode.program(), &config, &mode.env());
    seat_retaken(&run.store, "alice", &mut cognition, started).await;
    // §6 row 6 (§11.10): the player re-enters only if she is not already at the counter, in the café's own frame.
    let (place, spot) = whereabouts(&mut window).await;
    let off =
        i64::from(spot.0 - AT_THE_COUNTER.0).pow(2) + i64::from(spot.1 - AT_THE_COUNTER.1).pow(2);
    let walked = place != run.cafe || off > COUNTER_MM * COUNTER_MM;
    if walked {
        // To the counter in the café's own frame, wherever she stands (red team 565-aprime nit).
        window
            .client
            .walk_there(window.id, run.cafe, Some(AT_THE_COUNTER))
            .await;
    }
    let mut player = Player::Window {
        held: Box::new(window),
        alice: run.alice,
    };
    run.turn(&hosting.server, &mut player, LAST).await;
    cognition.stop();
    run.saw_schema_drop(&cognition.output());
    if let Some(bob) = bob {
        leave(bob).await;
    }
    let greetings: Vec<Value> = decisions(&run.store, "alice")
        .iter()
        .skip(run.logged_before)
        .filter(|consult| consult["input"]["trigger"]["kind"] == "arrived")
        .map(|consult| consult["input"]["trigger"].clone())
        .collect();
    run.note(
        "after the restart",
        json!({ "walked_to_the_counter": walked, "at": [spot.0, spot.1], "greetings": greetings }),
    );
    assert!(
        greetings.len() <= 1,
        "§6 row 6: at most one greeting after the restart: {greetings:?}"
    );
    let after = store_rows(&run.store, "alice");
    keep_cassette(&run.root, "2");
    run.note(
        "store across the restart",
        json!({ "created_before": before.0, "created_after": after.0,
                "cursor_before": before.1, "cursor_after": after.1,
                "rows_before": before.2.len(), "rows_after": after.2.len(),
                "consults_before_restart": run.logged_before }),
    );
    store_resumed(&before, &after);
    if let Mode::Scripted { .. } = mode {
        null_store_rebuild(mode, run, &hosting.server, &after).await;
    }
    if let Player::Window { held, .. } = player {
        leave(*held).await;
    }
    the_same_alice(run, &hosting.server).await;
    hosting.stop().await;
    run.note(
        "disk at the end",
        json!({ "store_bytes": dir_size(&run.store), "save_bytes": dir_size(Path::new(&run.save)) }),
    );
}

/// A third cognition process on the same world with an empty store: its home is a different home (its creation
/// marker differs), which is what makes the resumed store's marker a discriminating check.
async fn null_store_rebuild(
    mode: &Mode,
    run: &mut Run,
    server: &Server,
    retained: &(String, Option<u64>, Vec<(i64, u64)>),
) {
    let config = mode.write_config(&run.root, server, "null", "store-null");
    let mut rebuilt = Cognition::start(&run.root, &mode.program(), &config, &mode.env());
    let empty = run.root.join("store-null");
    seat_taken(&empty, "alice", &mut rebuilt).await;
    rebuilt.stop();
    let fresh = store_rows(&empty, "alice");
    let kept: BTreeSet<u64> = retained.2.iter().map(|row| row.1).collect();
    let rebuilt_ids: BTreeSet<u64> = fresh.2.iter().map(|row| row.1).collect();
    run.note(
        "null-store rebuild",
        json!({ "created": fresh.0, "rows": fresh.2.len(), "same_event_ids_as_retained": kept == rebuilt_ids,
                "consults": decisions(&empty, "alice").iter().map(|consult| json!([
                    consult["input"]["trigger"]["kind"], consult["input"]["trigger"]["event"],
                    consult["record"]["outcome"]])).collect::<Vec<_>>() }),
    );
    assert_ne!(
        fresh.0, retained.0,
        "a rebuild from nothing is a different home: the retained store's marker discriminates"
    );
}

/// LM → rule → person: a person takes Alice again and is the same Person, holding what she held, with every
/// player line in her own conversation history.
async fn the_same_alice(run: &mut Run, server: &Server) {
    let mut alice = hold_when_free(server, "alice", NOT_STOLEN + NOT_STOLEN).await;
    assert_eq!(alice.id, run.alice, "the same Alice under every controller");
    let holdings = (
        own_component(&mut alice, "holdings").await,
        own_component(&mut alice, "wallet").await,
    );
    let observation = alice.client.observation().await;
    let heard: Vec<String> = support::own_history(&observation).map_or_else(Vec::new, |history| {
        history
            .heard()
            .iter()
            .map(|line| line.utterance().as_str().to_owned())
            .collect()
    });
    run.note(
        "alice under a person again",
        json!({ "took_over": format!("{:?}", alice.took_over), "holdings": holdings.0,
                "wallet": holdings.1, "heard": heard }),
    );
    explained(run, &holdings);
    for turn in &run.turns {
        assert!(
            heard.contains(&turn.words),
            "her history holds {:?}",
            turn.words
        );
    }
    leave(alice).await;
}

/// Her holdings and money are hers across every swap: equal to what she held when a person first took her, or
/// changed only by requests she made herself that her LM seat did not submit — the rule controller drives her
/// in the moments between holders (hungry at 07:00, it may buy or eat), which is the world working, not a swap
/// losing anything. Every request her LM consults submitted is a `talk`.
fn explained(run: &mut Run, holdings: &(Value, Value)) {
    let submitted: Vec<Value> = decisions(&run.store, "alice")
        .iter()
        .filter(|consult| consult["record"]["outcome"] == "acted")
        .map(|consult| consult["record"]["request"]["action_type"].clone())
        .collect();
    assert!(
        submitted.iter().all(|kind| kind == "talk"),
        "her LM seat only spoke: {submitted:?}"
    );
    if *holdings == run.holdings {
        return;
    }
    let own = alice_requests(run);
    run.note(
        "holdings changed between holders",
        json!({ "before": [run.holdings.0, run.holdings.1], "after": [holdings.0, holdings.1],
                "her_other_requests": own }),
    );
    assert!(
        !own.is_empty(),
        "a change to what she holds is explained by a request she made under the rule controller"
    );
}

/// The action types of Alice's journaled requests other than `talk`, since the save began.
fn alice_requests(run: &Run) -> Vec<String> {
    let connection =
        rusqlite::Connection::open(Path::new(&run.save).join("world.sqlite")).expect("the save");
    let mut statement = connection
        .prepare("SELECT entry FROM journal")
        .expect("the journal");
    let alice = run.alice.to_string();
    statement
        .query_map([], |row| row.get::<_, Vec<u8>>(0))
        .expect("rows")
        .filter_map(Result::ok)
        .filter_map(|entry| serde_json::from_slice::<Value>(&entry).ok())
        .map(|entry| entry["input"]["dispatch"]["intent"].clone())
        .filter(|intent| intent["actor"] == alice.as_str() && intent["action_type"] != "talk")
        .map(|intent| {
            intent["action_type"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect()
}

/// The whole scenario, through the real server, the real cognition process and the real clients.
async fn corrected(mode: &Mode) -> Run {
    let (mut run, hosting, people) = position(mode).await;
    if let Mode::Live {
        kind,
        base_url,
        model,
        preset,
    } = mode
    {
        run.warmed = warm_up(*kind, base_url, model, preset.as_deref()).await;
    }
    before_the_restart(mode, &mut run, hosting, people).await;
    let before = store_rows(&run.store, "alice");
    run.logged_before = decisions(&run.store, "alice").len();
    if mode.gate() {
        let triggers: Vec<String> = decisions(&run.store, "alice")
            .iter()
            .map(|consult| {
                let trigger = &consult["input"]["trigger"];
                format!(
                    "#{} {}:{}:{} @{}",
                    trigger["event"],
                    trigger["kind"],
                    trigger["speaker"],
                    trigger["words"],
                    consult["input"]["situation"]["at"]
                )
            })
            .collect();
        run.note("consults before the restart", json!(triggers));
        assert!(
            run.logged_before <= 6,
            "§11.8 (Q-DM-G4 = A, Q-DM-G5 = A): before the restart only Vera's four lines, at most one arrival and \
             the visitor's hand-off reply are consulted; consulted {triggers:?}"
        );
    }
    after_the_restart(mode, &mut run, before).await;
    if let Mode::Scripted { sink, .. } = mode {
        assert!(
            matches!(sink.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
            "nothing connected to the backend's address"
        );
    }
    run
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
async fn she_answers_with_the_corrected_place_after_a_restart() {
    let mode = Mode::scripted(false);
    let run = corrected(&mode).await;
    let facts = facts(&run);
    let checks = machine_checks(&run, &facts);
    for (check, holds, detail) in &checks {
        assert!(holds, "{check}: {detail}");
    }
    let reply = run.turns[4].reply.clone().expect("turn 5 was answered");
    assert!(
        reply.contains(run.lines.new),
        "(b) the corrected place: {reply:?}"
    );
    assert!(
        !reply.contains(run.lines.old),
        "(d) not the superseded place: {reply:?}"
    );
    let question = run.turns[1].reply.clone().expect("turn 2 was answered");
    assert!(
        question.contains(run.lines.old) && question.contains(&run.lines.code),
        "the agent's question was answered from the line the window said before the rejoin: {question:?}"
    );
    for turn in &run.turns {
        assert!(
            (OPENS..CLOSES).contains(&turn.world_at),
            "turn {} inside the pinned window",
            turn.n
        );
    }
    no_trigger_replayed(&run);
    isolated(&run, &facts);
    let others = others_acted(&run, &facts);
    assert!(others > 0, "another resident acted during the conversation");
    let (status, _) = run_command(&["inspect", &run.save, "--last", "0"]);
    assert!(status.success(), "mineworld inspect resolves every cause");
    if let Ok(out) = std::env::var("MINEWORLD_CORRECTION_GATE_OUT") {
        let calls = json!({ "other_resident_actions": others });
        write_evidence(&run, Path::new(&out), &checks, calls);
    }
    println!(
        "[correction] PASS: {} ({})",
        run.directory.path(),
        run.lines.code
    );
}

/// (e) on logged shapes (no process), as §6 was amended on 2026-12-24: an answer that quotes nothing fails it by the
/// rules that ask for quotes, and only reports it by the rules that do not; a source that was not shown fails both.
#[test]
fn quoting_is_a_condition_only_for_rules_that_ask_for_it() {
    let consult = |open: bool, shown: &[u64], quoted: bool| {
        let lines: Vec<Value> = shown
            .iter()
            .map(|id| {
                let id = id.to_string();
                json!({ "level": "L1", "citation": { "ranges": [{ "first": id, "last": id }] } })
            })
            .collect();
        let recalls = if quoted {
            json!(["[#5]", "[#7]"])
        } else {
            json!([])
        };
        let checked = if quoted {
            json!([{ "resolved": "[#5]", "outcome": "resolved" },
                   { "resolved": "[#7]", "outcome": "resolved" }])
        } else {
            json!([])
        };
        let mut input = json!({ "memory": { "lines": lines } });
        if open {
            input["open_choice"] = json!(true);
        }
        json!({ "input": input, "record": { "proposal": { "recalls": recalls, "quoted": checked } } })
    };
    for (open, shown, quoted, holds) in [
        (false, &[5, 7][..], true, true),
        (false, &[5, 7], false, false),
        (true, &[5, 7], true, true),
        (true, &[5, 7], false, true),
        (true, &[5], false, false),
        (false, &[5], true, false),
    ] {
        let (name, held, detail) = sources_check(&consult(open, shown, quoted), 5, 7);
        assert_eq!(held, holds, "open {open}, shown {shown:?}: {detail}");
        let cited = if quoted {
            "cited 2 of 2"
        } else {
            "cited 0 of 2"
        };
        assert!(detail.contains(cited), "{detail}");
        assert_eq!(name.contains("cited"), !open, "{name}");
    }
}

/// B2's evidence readers on logged shapes (no process): (e) counts only checked recalls, never `no_value`; a re-ask is
/// a second call after a content failure, and a rate-limited resubmit or a budget refusal is no call.
#[test]
fn the_evidence_reads_checked_recalls_and_calls_per_consult() {
    let consult = json!({ "record": {
        "proposal": { "recalls": ["[#5]", "[#7]", "[#9]"], "quoted": [
            { "quote": "a b", "resolved": "[#5]", "outcome": "no_value", "fact": "a" },
            { "quote": "c d", "resolved": "[#7]", "outcome": "resolved", "fact": "c" },
            { "quote": "e f", "resolved": null, "outcome": "traced", "fact": "e", "sources": ["[#9]"] },
            { "quote": "g h", "resolved": "[#11]", "outcome": "value_missing", "fact": "g" }
        ] },
        "attempts": [
            { "layer": "content", "key": "k1", "failure": { "cls": "content", "reason": "unsupported_fact" } },
            { "layer": "transport", "key": "k2", "failure": { "cls": "transport", "reason": "rate_limited" } },
            { "layer": "none", "key": "k2", "failure": null }
        ]
    } });
    assert_eq!(checked_citations(&consult), vec!["[#7]", "[#9]"]);
    assert!(
        !cited_validly(&consult, 5),
        "a no_value recall is not valid for (e)"
    );
    assert!(cited_validly(&consult, 7) && cited_validly(&consult, 9));
    assert!(
        !cited_validly(&consult, 11),
        "a refused recall is not valid"
    );
    assert_eq!(calls_of(&consult), (2, 1));
    let refused = json!({ "record": { "attempts": [
        { "layer": "none", "key": "k1", "failure": { "cls": "budget", "reason": "calls_per_wall_hour" } }
    ] } });
    assert_eq!(calls_of(&refused), (0, 0));
}

/// One of B2's dry cases (`pr-dialogue-b2-fact-recalls.md` §8.3, as `ARC-404` changed them) through the gate's configuration and the real
/// processes: the run, and turn 7's logged consult.
async fn dry_case(variant: &'static str) -> (Run, Value) {
    let run = corrected(&Mode::variant(variant)).await;
    let consult = run
        .turns
        .iter()
        .find(|turn| turn.words == LAST)
        .and_then(|turn| turn.consult.clone())
        .expect("turn 7 was consulted");
    (run, consult)
}

/// A strange name (`ARC-404` decisions 2 and 3): turn 7's first answer names nobody she was shown. The controller refuses it
/// (`unknown_name`) and re-asks once; the second answer cites each fact by the line that states it, so (e) holds, and
/// turn 7 is charged two calls.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
async fn b2_dry_case_a_strange_name_is_reasked_once_and_never_spoken() {
    let (run, consult) = dry_case("strange_name").await;
    let record = &consult["record"];
    assert_eq!(calls_of(&consult), (2, 1), "one content re-ask: {record}");
    assert_eq!(
        record["attempts"][0]["failure"]["reason"], "unknown_name",
        "the first answer was refused for its name: {record}"
    );
    let facts = facts(&run);
    for (check, holds, detail) in machine_checks(&run, &facts) {
        assert!(holds, "{check}: {detail}");
    }
}

/// A code cited by a line that only says "Same locker code" (`ARC-404` decision 1): the words are said, without a
/// second call, and the record says that the cited line does not hold the code. Check (e) then fails visibly.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
async fn b2_dry_case_an_unsupported_code_is_spoken_and_recorded() {
    let (run, consult) = dry_case("wrong_code").await;
    said_unsupported(&run, &consult, 1, &run.lines.code);
}

/// The same for a place cited by the first line, which names the old one.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the Python workspace (uv sync --locked): run by the python layer, scripts/ci_layer.py"]
async fn b2_dry_case_an_unsupported_place_is_spoken_and_recorded() {
    let (run, consult) = dry_case("vague").await;
    said_unsupported(&run, &consult, 0, run.lines.new);
}

/// Turn 7 was answered with `value` in one call; its recall number `recall` is recorded as not holding it, and (e) fails.
fn said_unsupported(run: &Run, consult: &Value, recall: usize, value: &str) {
    let record = &consult["record"];
    assert_eq!(record["outcome"], "acted", "the words stand: {record}");
    assert_eq!(calls_of(consult), (1, 0), "no second question: {record}");
    assert_eq!(
        record["proposal"]["quoted"][recall]["outcome"], "value_missing",
        "the recall is recorded, not cited: {record}"
    );
    let reply = run.turns.last().and_then(|turn| turn.reply.clone());
    assert!(
        reply.as_ref().is_some_and(|reply| reply.contains(value)),
        "the words are said: {reply:?}"
    );
    let facts = facts(run);
    let checks = machine_checks(run, &facts);
    let e = checks
        .iter()
        .find(|(check, _, _)| check.starts_with("(e)"))
        .expect("(e) is checked");
    assert!(!e.1, "(e) fails without a valid recall: {}", e.2);
}

/// The §6 live gate (operator-run, once, on the final head): the same scenario with the local model in `record`
/// mode and the gate's configuration. It writes every artefact to `MINEWORLD_CORRECTION_GATE_OUT` and asserts
/// only the harness's own integrity: the rubric is scored from that evidence (§6 Judges).
#[tokio::test(flavor = "multi_thread")]
#[ignore = "operator-run: the bounded live gate, local model or hosted preset (pr-playable-dialogue-memory.md §6, §11.28)"]
async fn the_bounded_live_gate() {
    let out = PathBuf::from(
        std::env::var("MINEWORLD_CORRECTION_GATE_OUT")
            .expect("MINEWORLD_CORRECTION_GATE_OUT names the directory the evidence is written to"),
    );
    let mode = if std::env::var("MINEWORLD_CORRECTION_GATE_DRY").is_ok_and(|dry| dry == "1") {
        Mode::scripted(true)
    } else {
        LiveKind::parse(
            std::env::var("MINEWORLD_CORRECTION_GATE_KIND")
                .ok()
                .as_deref(),
        )
        .and_then(|kind| {
            Mode::live_of(
                kind,
                std::env::var("MINEWORLD_CORRECTION_GATE_PRESET").ok(),
                std::env::var("MINEWORLD_CORRECTION_GATE_BASE_URL").ok(),
                std::env::var("MINEWORLD_CORRECTION_GATE_MODEL").ok(),
            )
        })
        .unwrap_or_else(|refusal| panic!("{refusal}"))
    };
    let started = Instant::now();
    let run = corrected(&mode).await;
    let facts = facts(&run);
    let checks = machine_checks(&run, &facts);
    let warmed = run.warmed;
    let ledger = run.ledger_calls();
    let consults = decisions(&run.store, "alice");
    let reasked = over_reasked(&consults);
    let calls = json!({
        "warm_up": warmed, "ledger_calls": ledger, "total": ledger + warmed, "cap": CALL_CAP,
        "ledger_calls_per_hour": LEDGER_CALLS_PER_HOUR,
        "turns": per_turn(&run),
        "consults": consults.iter().map(|consult| {
            let (made, reasks) = calls_of(consult);
            json!({ "trigger": consult["input"]["trigger"]["kind"], "words": consult["input"]["trigger"]["words"],
                    "outcome": consult["record"]["outcome"], "model_calls": made, "content_reasks": reasks,
                    "attempts": consult["record"]["attempts"] })
        }).collect::<Vec<_>>(),
        "consults_over_one_content_reask": reasked,
        "other_resident_actions": if run.turns.len() == 5 { others_acted(&run, &facts) } else { 0 },
        "run_wall_s": started.elapsed().as_secs(),
        "schema_dropped": run.schema_dropped,
    });
    write_evidence(&run, &out, &checks, calls);
    for (check, holds, detail) in &checks {
        println!(
            "[correction] {} {check}: {detail}",
            if *holds { "HOLDS" } else { "FAILS" }
        );
    }
    println!("[correction] evidence in {}", out.display());
    assert!(ledger + warmed <= CALL_CAP, "the call cap held");
    // B2 §11 (ruled 2026-12-06): more than one content re-ask in a consult is a failure of the harness's integrity,
    // not of the model.
    assert!(
        reasked.is_empty(),
        "GATE INTEGRITY FAILED: consult(s) with more than one content re-ask: {reasked:?}"
    );
    // §11.8 (Q-DM-G5 = A): the budget is exactly the cap, so a turn the cap refused is a loud gate failure, never a
    // quiet pass with a turn missing. The evidence above is already written.
    assert!(
        run.stopped_at.is_none(),
        "GATE FAILED ON BUDGET: turn {:?} would have needed call {} of a cap of {CALL_CAP} \
         (ledger {ledger} + warm-up {warmed}); it was not said",
        run.stopped_at,
        ledger + warmed + 1
    );
    // The ledger's own refusal (outcome `budget`) is the same shortfall seen from cognition: a consult that would
    // have been past the hourly ceiling was answered without the model.
    let refused: Vec<Value> = decisions(&run.store, "alice")
        .iter()
        .filter(|consult| consult["record"]["outcome"] == "budget")
        .map(|consult| consult["input"]["trigger"].clone())
        .collect();
    assert!(
        refused.is_empty(),
        "GATE FAILED ON BUDGET: the ledger refused {} consult(s) past its ceiling: {refused:?}",
        refused.len()
    );
    // §11.15 (red team 565-g6 §2b): the gate certifies grammar-constrained output; a session that dropped the
    // schema ran unconstrained, which is what failed the fifth gate.
    assert!(
        !run.schema_dropped,
        "GATE FAILED: a cognition process dropped the output schema and ran unconstrained"
    );
}

/// The gate's binding from its environment (run in CI, unlike the gate): the local pin by default, a hosted preset
/// with its own endpoint, and a preset beside a base URL refused rather than the URL silently ignored.
#[test]
fn the_live_gate_binding_refuses_a_preset_beside_a_base_url() {
    let owned = |text: &str| Some(text.to_owned());
    let Ok(Mode::Live {
        kind: LiveKind::OpenAiCompatible,
        base_url,
        model,
        preset,
    }) = Mode::live(None, None, None)
    else {
        panic!("the default binding is the local pin");
    };
    assert_eq!(
        (base_url.as_str(), model.as_str(), preset),
        (
            "http://127.0.0.1:11434/v1",
            "qwen3.5:9b-q4_K_M-mwgate",
            None
        )
    );
    let Ok(Mode::Live { preset, model, .. }) =
        Mode::live(owned("openai"), None, owned("gpt-5.6-luna"))
    else {
        panic!("a preset alone is accepted");
    };
    assert_eq!(
        (preset.as_deref(), model.as_str()),
        (Some("openai"), "gpt-5.6-luna")
    );
    let refused = Mode::live(owned("openai"), owned("http://127.0.0.1:11434/v1"), None)
        .err()
        .expect("a preset beside a base URL is refused");
    assert!(refused.contains("MINEWORLD_CORRECTION_GATE_PRESET") && refused.contains("BASE_URL"));
}

/// The gate's configuration text per route, against the committed files a Python test loads through the real
/// `config.load` (`cognition/lm-controller/tests/test_gate_routes.py`; pr-haiku-backend.md HB-a C3). The local and
/// `openai` preset files were written by hand and checked against the harness before the `anthropic` route existed.
#[test]
fn the_live_gate_writes_each_routes_configuration() {
    let owned = |text: &str| Some(text.to_owned());
    let address: std::net::SocketAddr = "127.0.0.1:9".parse().expect("an address");
    let expected = |name: &str| {
        std::fs::read_to_string(support::cognition::repository().join(format!(
            "tools/cli/tests/fixtures/correction-gate/{name}.toml"
        )))
        .expect("the route's committed configuration")
    };
    for (name, mode) in [
        ("qwen", Mode::live(None, None, None)),
        (
            "luna",
            Mode::live(owned("openai"), None, owned("gpt-5.6-luna")),
        ),
        (
            "haiku",
            Mode::live_of(
                LiveKind::Anthropic,
                None,
                owned("https://api.anthropic.com"),
                owned("claude-haiku-5-5"),
            ),
        ),
    ] {
        let mode = mode.unwrap_or_else(|refusal| panic!("{refusal}"));
        assert_eq!(
            mode.config_text(address, "1", "store"),
            expected(name),
            "{name}"
        );
    }
}

/// The `anthropic` route's refusals name the variable to fix: a preset beside it, a missing base URL or model, an
/// unknown kind.
#[test]
fn the_anthropic_gate_route_refuses_what_it_cannot_honour() {
    let owned = |text: &str| Some(text.to_owned());
    let url = || owned("https://api.anthropic.com");
    let model = || owned("claude-haiku-5-5");
    let refusal = |result: Result<Mode, String>| result.err().expect("refused");
    let preset = refusal(Mode::live_of(
        LiveKind::Anthropic,
        owned("openai"),
        url(),
        model(),
    ));
    assert!(
        preset.contains("MINEWORLD_CORRECTION_GATE_PRESET"),
        "{preset}"
    );
    let no_url = refusal(Mode::live_of(LiveKind::Anthropic, None, None, model()));
    assert!(
        no_url.contains("MINEWORLD_CORRECTION_GATE_BASE_URL"),
        "{no_url}"
    );
    let no_model = refusal(Mode::live_of(LiveKind::Anthropic, None, url(), None));
    assert!(
        no_model.contains("MINEWORLD_CORRECTION_GATE_MODEL"),
        "{no_model}"
    );
    let unknown = LiveKind::parse(Some("claude")).expect_err("an unknown kind is refused");
    assert!(
        unknown.contains("MINEWORLD_CORRECTION_GATE_KIND"),
        "{unknown}"
    );
    assert_eq!(LiveKind::parse(None), Ok(LiveKind::OpenAiCompatible));
    assert_eq!(LiveKind::parse(Some("anthropic")), Ok(LiveKind::Anthropic));
}
