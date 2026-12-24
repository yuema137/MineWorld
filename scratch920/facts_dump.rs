//! Scratch for #920: every fact of the save `DUMP_SAVE`, one JSON line each, to `DUMP_OUT`.
mod headless;
mod social;
use std::io::Write as _;

#[test]
#[ignore = "scratch"]
fn dump() {
    let save = std::path::PathBuf::from(std::env::var("DUMP_SAVE").unwrap());
    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::var("DUMP_OUT").unwrap()).unwrap());
    for fact in social::facts_of(&headless::Tables::read(&save)) {
        let payload: serde_json::Value = serde_json::from_slice(fact.payload().payload()).unwrap_or_default();
        writeln!(out, "{}", serde_json::json!({"at": fact.at().seconds(), "t": fact.event_type().as_str(), "p": payload})).unwrap();
    }
}
