//! Played-launch integration: real hosting and protocol, with a renderer process stub.
//! The child consumes its admin capability in memory and never sends it to test output/files.
use super::*;
use std::io::{Read, Write};
use std::net::TcpStream;

pub const PROBE: &str = "MINEWORLD_LAUNCH_LIVING_PROBE";
const INHERITED: &str = "launcher-test-unrelated-parent-capability";
pub(super) type Socket =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

pub fn child(record: &Path, label: &str, args: &[String], phase: &str) {
    let value = |key: &str| {
        args.iter()
            .find_map(|v| v.strip_prefix(key))
            .expect("client argument")
    };
    let admin = std::env::var("MINEWORLD_ADMIN_TOKEN").expect("played client has a capability");
    assert!(
        admin.len() == 32 && admin.bytes().all(|b| b.is_ascii_hexdigit()),
        "OS token shape"
    );
    assert!(
        admin != INHERITED && admin != value("--invite="),
        "fresh capability independent of invite and parent"
    );
    assert!(
        !args.iter().any(|v| v.contains(&admin)),
        "no secret in client argv"
    );
    assert!(
        !args.iter().any(|v| v == "--hosted-here"),
        "supervisor owns shutdown"
    );
    let address = value("--server=");
    assert_eq!(
        http(address, None, "/admin/clock", Some(json!({"time_scale":6}))).0,
        401
    );
    assert_eq!(
        http(
            address,
            Some(INHERITED),
            "/admin/clock",
            Some(json!({"time_scale":6}))
        )
        .0,
        401
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (mut socket, welcome) = join(address, value("--seat="), value("--invite=")).await;
        assert_eq!(
            welcome["took_over"], "hosted",
            "played seat was controlled before joining"
        );
        let instance = welcome["world"]["instance"].as_str().unwrap();
        if phase == "resume" {
            assert_eq!(
                welcome["world"]["time_scale"], 6,
                "last day length persisted"
            );
            assert_eq!(
                fs::read_to_string(record.join("world-instance")).unwrap(),
                instance,
                "same saved world"
            );
        } else if label == "2d" {
            fs::write(record.join("world-instance"), instance).unwrap();
            assert_eq!(
                welcome["world"]["time_scale"], 1,
                "the world's own clock: real time (ARC-391)"
            );
            for scale in [6, 12, 24] {
                assert_eq!(
                    http(
                        address,
                        Some(&admin),
                        "/admin/clock",
                        Some(json!({"time_scale":scale}))
                    )
                    .0,
                    200
                );
                let frame = until(&mut socket, |v| {
                    v["t"] == "clock" && v["time_scale"] == scale
                })
                .await;
                assert_eq!(frame["paused"], false);
            }
            assert_eq!(
                http(
                    address,
                    Some(&admin),
                    "/admin/clock",
                    Some(json!({"time_scale":48}))
                )
                .0,
                409,
                "both is not solo"
            );
            for paused in [true, false] {
                assert_eq!(
                    http(
                        address,
                        Some(&admin),
                        "/admin/clock",
                        Some(json!({"paused":paused}))
                    )
                    .0,
                    200
                );
                until(&mut socket, |v| v["t"] == "clock" && v["paused"] == paused).await;
            }
            eprintln!("living probe: clock controls confirmed; checking Bob reply");
            dialogue(&mut socket, &welcome).await;
            eprintln!("living probe: Bob reply confirmed; checking released Carol movement");
            movement_after_release(&mut socket, address, value("--invite=")).await;
            assert_eq!(
                http(
                    address,
                    Some(&admin),
                    "/admin/clock",
                    Some(json!({"time_scale":6}))
                )
                .0,
                200
            );
            until(&mut socket, |v| v["t"] == "clock" && v["time_scale"] == 6).await;
        }
        socket
            .send(Message::Text(json!({"t":"leave"}).to_string().into()))
            .await
            .unwrap();
        until(&mut socket, |v| {
            v["t"] == "closing" && v["reason"] == "left"
        })
        .await;
    });
    // The log folder is supplied as non-secret probe metadata. Inspect all process logs while the
    // capability is still available in memory; report no credential or response body on failure.
    let logs = record.parent().unwrap().join("user/logs");
    for entry in fs::read_dir(logs).unwrap() {
        let bytes = fs::read(entry.unwrap().path()).unwrap();
        assert!(
            !String::from_utf8_lossy(&bytes).contains(&admin),
            "secret leaked into a process log"
        );
    }
    fs::write(record.join(format!("{label}.verified")), "PASS").unwrap();
}

pub(super) fn http(
    address: &str,
    admin: Option<&str>,
    path: &str,
    body: Option<Value>,
) -> (u16, Value) {
    let mut stream = TcpStream::connect(address).expect("local host HTTP");
    stream
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    let method = if body.is_some() { "POST" } else { "GET" };
    let body = body.map_or_else(String::new, |v| v.to_string());
    let auth = admin.map_or_else(String::new, |v| format!("Authorization: Bearer {v}\r\n"));
    write!(stream, "{method} {path} HTTP/1.1\r\nHost: {address}\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (headers, body) = answer
        .split_once("\r\n\r\n")
        .expect("HTTP response boundary");
    let status = headers.split_whitespace().nth(1).unwrap().parse().unwrap();
    (status, serde_json::from_str(body).unwrap_or(Value::Null))
}

pub(super) async fn join(address: &str, seat: &str, invite: &str) -> (Socket, Value) {
    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://{address}/ws"))
        .await
        .unwrap();
    socket.send(Message::Text(json!({"t":"join", "protocol":2, "invite":invite, "nickname":"launcher-living-test", "seat":seat}).to_string().into())).await.unwrap();
    let welcome = until(&mut socket, |v| v["t"] == "welcome").await;
    (socket, welcome)
}

/// Leaves the seat and waits for the server to close the connection. The server releases the seat
/// before it closes (`server/src/session.rs`), so the next `join` of the same seat is never refused as
/// still taken; a slow runner showed that race (`protocol request refused`, launcher solo on Windows).
pub(super) async fn leave(mut socket: Socket) {
    socket
        .send(Message::Text(json!({"t":"leave"}).to_string().into()))
        .await
        .unwrap();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(40);
    loop {
        let next = tokio::time::timeout_at(deadline, socket.next())
            .await
            .expect("the server closes a connection that left within 40 s");
        match next {
            None | Some(Err(_)) | Some(Ok(Message::Close(_))) => return,
            Some(Ok(_)) => {}
        }
    }
}

pub(super) async fn until(socket: &mut Socket, predicate: impl Fn(&Value) -> bool) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(40);
    loop {
        let next = tokio::time::timeout_at(deadline, socket.next())
            .await
            .expect("expected protocol evidence within 40 s");
        if let Some(Ok(Message::Text(text))) = next {
            let frame: Value = serde_json::from_str(&text).unwrap();
            if predicate(&frame) {
                return frame;
            }
            assert!(frame["t"] != "refused", "protocol request refused");
        } else if next.is_none() {
            panic!("connection ended before expected evidence");
        }
    }
}

async fn dialogue(socket: &mut Socket, welcome: &Value) {
    let view = until(socket, |v| v["t"] == "observation").await;
    let entities = view["observation"]["entities"].as_array().unwrap();
    // The fixture keeps Bob nearby at night. Resolve him from the named disclosure, not numeric ids.
    let bob = entities
        .iter()
        .find(|v| {
            v["components"].as_array().is_some_and(|cs| {
                cs.iter().any(|c| {
                    c["component_type"] == "display-name"
                        && c["payload"]["name"] == "Bob Achterberg"
                })
            })
        })
        .expect("Bob perceived");
    let target = bob["id"].clone();
    assert!(!target.is_null(), "observed Person identity");
    // The fixture's decision list has Bob answer every line he may, and he has three things to tell (`ARC-423`). A
    // line may still meet an invitation he answers first, so up to three are said, each given a bounded wait.
    for attempt in 0..3 {
        let utterance = format!("launcher living reply witness {attempt}");
        let token = format!("living-talk-{attempt}");
        socket.send(Message::Text(json!({"t":"submit", "token":token, "request":{
            "actor":welcome["observer"], "action_type":"talk", "target":target,
            "payload":{"action_type":"talk", "payload":{"utterance":utterance}}, "actor_location":null
        }}).to_string().into())).await.unwrap();
        let result = until(socket, |v| v["t"] == "result" && v["token"] == token).await;
        assert!(
            result["result"]["accepted"].is_object(),
            "nearby talk accepted"
        );
        let reply =
            tokio::time::timeout(Duration::from_secs(15), answered(socket, welcome, &target));
        if reply.await.is_ok() {
            return;
        }
    }
    panic!("Bob answered none of three lines");
}

/// Waits for what `target` tells the observer of their own day, by `rule`'s default sentences.
async fn answered(socket: &mut Socket, welcome: &Value, target: &Value) {
    until(socket, |v| {
        let body = match v["t"].as_str() {
            Some("observation") => &v["observation"],
            Some("delta") => &v["delta"],
            _ => return false,
        };
        body["events"].as_array().is_some_and(|events| {
            events.iter().any(|event| {
                let said = &event["payload"]["payload"];
                event["event_type"] == "spoke"
                    && said["speaker"]["entity"] == *target
                    && said["listener"]["entity"] == welcome["observer"]
                    && said["utterance"].as_str().is_some_and(|line| {
                        line.starts_with("My day says ")
                            || line.starts_with("After that: ")
                            || line.starts_with("That is all I have to tell")
                    })
            })
        })
    })
    .await;
}

/// How long released Carol may take to set out, in wall seconds. Setting out for the part of the day she is already in
/// is a chance, about one in 900 world seconds (`ARC-392`): at this phase's 24x, about 37 wall seconds on average,
/// and more than this once in some six hundred runs.
const SETS_OUT_WITHIN: Duration = Duration::from_secs(240);

/// Carol's controller moves her once her seat is released. She is looked at by taking the seat again every seven
/// seconds, and released again while she has not moved.
async fn movement_after_release(player: &mut Socket, address: &str, invite: &str) {
    let (mut socket, before) = join(address, "carol", invite).await;
    assert_eq!(before["took_over"], "hosted");
    let view = until(&mut socket, |v| v["t"] == "observation").await;
    let initial = view["observation"]["self_location"].clone();
    assert!(!initial.is_null());
    leave(socket).await;
    let started = Instant::now();
    loop {
        // The player's own frames are read meanwhile: the server releases a client that stops reading.
        let looks_again = tokio::time::Instant::now() + Duration::from_secs(7);
        while tokio::time::timeout_at(looks_again, player.next())
            .await
            .is_ok_and(|frame| frame.is_some())
        {}
        let (mut resumed, after) = join(address, "carol", invite).await;
        assert_eq!(
            after["took_over"], "hosted",
            "leave restores the town controller"
        );
        assert_eq!(
            before["observer"], after["observer"],
            "same Person after controller switch"
        );
        let seen = until(&mut resumed, |v| v["t"] == "observation").await;
        leave(resumed).await;
        if seen["observation"]["self_location"] != initial {
            eprintln!(
                "living probe: Carol moved within {:?} of her release",
                started.elapsed()
            );
            return;
        }
        assert!(
            started.elapsed() < SETS_OUT_WITHIN,
            "non-Alice controller did not move its Person within {SETS_OUT_WITHIN:?} of her release"
        );
    }
}

pub fn played_town_and_private_clock_controls() {
    let bundle = Bundle::new("launch-living", &["social-cafe"]);
    bundle.overrides(
        "[both]\nworld = \"social-cafe\"\nseat-2d = \"alice\"\nseat-3d = \"wanderer\"\n",
    );
    // Deterministic fixture: Bob is available to talk; Carol has a due trip after release. No shipped
    // world is edited, and neither controller is replaced or told the expected action; Bob's answers every line.
    let people = bundle.runtime().join("worlds/social-cafe/people");
    for (name, from, to) in [
        ("bob", "place: apartments", "place: cafe"),
        (
            "carol",
            "place: apartments, label: home",
            "place: cafe, label: home",
        ),
    ] {
        let path = people.join(format!("{name}.yaml"));
        fs::write(&path, fs::read_to_string(&path).unwrap().replace(from, to)).unwrap();
    }
    let world = bundle.runtime().join("worlds/social-cafe");
    fs::write(
        world.join("decisions.yaml"),
        "models: { rule: { parameters: { conversation: { answers_percent: 100 } } } }\ndefault: rule\n",
    )
    .unwrap();
    let manifest = fs::read_to_string(world.join("world.yaml")).unwrap();
    assert!(!manifest.contains("\ndecisions:"), "the town lists none");
    fs::write(
        world.join("world.yaml"),
        manifest + "\ndecisions: decisions.yaml\n",
    )
    .unwrap();
    let mut launcher = Background {
        bundle: &bundle,
        child: bundle
            .launcher("both", &[])
            .env(STUB_WAIT, "1")
            .env(PROBE, "first")
            .env("MINEWORLD_ADMIN_TOKEN", INHERITED)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    };
    bundle.record_of("2d");
    bundle.record_of("3d");
    let deadline = Instant::now() + SETS_OUT_WITHIN + Duration::from_secs(120);
    while !bundle.record().join("2d.verified").exists()
        || !bundle.record().join("3d.verified").exists()
    {
        for name in ["2d.failed", "3d.failed"] {
            if let Ok(why) = fs::read_to_string(bundle.record().join(name)) {
                panic!("living probe failed ({name}): {why}");
            }
        }
        assert!(Instant::now() < deadline, "living probe timed out");
        std::thread::sleep(Duration::from_millis(100));
    }
    bundle.release("2d", 0);
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        launcher.child.try_wait().unwrap().is_none(),
        "one remaining client keeps the server"
    );
    bundle.release("3d", 0);
    assert!(launcher.child.wait().unwrap().success());
    let old_logs = bundle.logs("server");
    for path in &old_logs {
        let text = fs::read_to_string(path).unwrap();
        assert!(text.contains("11 seat(s) driven in-server"));
        assert!(stopped_gracefully(&text));
    }
    for name in [
        "2d.args",
        "3d.args",
        "2d.verified",
        "3d.verified",
        "2d.release",
        "3d.release",
    ] {
        fs::remove_file(bundle.record().join(name)).unwrap();
    }
    let resumed = bundle
        .launcher("both", &[])
        .env(PROBE, "resume")
        .env("MINEWORLD_ADMIN_TOKEN", INHERITED)
        .output()
        .unwrap();
    assert!(resumed.status.success(), "launcher resume failed");
    assert!(
        bundle.record().join("2d.verified").exists()
            && bundle.record().join("3d.verified").exists(),
        "both clients confirmed saved clock and identity"
    );
    assert!(new_log(&old_logs, &bundle.logs("server")).contains("[mineworld] resumed "));
}
