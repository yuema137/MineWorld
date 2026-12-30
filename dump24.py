"""Adds a dumping test to station_visit.rs: one town, seed and pace, its facts as JSON lines."""
import pathlib
p = pathlib.Path("tools/cli/tests/station_visit.rs"); s = p.read_text()
i = s.index("fn run_town("); j = s.index('"7",', i)
s = s[:j] + "&seed,\n        \"--pace\",\n        &pace," + s[j+4:]
s = s[:i] + s[i:].replace("let (days, path) = (", 'let seed = std::env::var("SEED").unwrap();\n    let pace = std::env::var("PACE").unwrap();\n    let (days, path) = (', 1)
s += '''
#[test]
#[ignore = "scratch"]
fn dump24() {
    use std::io::Write as _;
    let (town, seed, pace) = (std::env::var("TOWN").unwrap(), std::env::var("SEED").unwrap(), std::env::var("PACE").unwrap());
    let save = fresh(&format!("dump-{town}-{seed}-{pace}"));
    run_town(&town, 30, &save);
    let pack = WorldPack::read_with(world(&town), &roots()).expect("reads");
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("OUT").unwrap()).unwrap());
    let keys: BTreeMap<String, String> = pack.load(WorldTime::EPOCH).expect("loads").ids().iter()
        .map(|(key, id)| (id.to_string(), key.as_str().to_owned())).collect();
    let raw: Vec<_> = pack.load(WorldTime::EPOCH).expect("loads").ids().iter().map(|(key, id)| serde_json::json!([id, key.as_str()])).collect();
    writeln!(out, "{}", serde_json::json!({"keys": keys, "raw": raw})).unwrap();
    const KINDS: [&str; 11] = ["arrived", "stopped-short", "walk-started", "walk-ended", "person-entered-place", "gave-way", "person-shoved", "agenda-changed", "sat-down", "stood-up", "spoke"];
    for (_, bytes) in &Tables::read(&save).facts {
        let fact: EventEnvelope = format::decode(bytes, "fact").expect("a fact");
        let kind = fact.event_type().as_str();
        if !KINDS.contains(&kind) { continue; }
        let v: serde_json::Value = serde_json::from_slice(fact.payload().payload()).unwrap_or_default();
        writeln!(out, "{}", serde_json::json!([fact.at().seconds(), kind, v])).unwrap();
    }
}
'''
p.write_text(s)
