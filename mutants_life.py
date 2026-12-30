"""Plants one fault at a time; a fault that no test notices is a missed one."""
import pathlib, subprocess, sys
M = [
    ('the pack answers nobody', 'systems/relationships/src/system.rs', '.map(|tie| vec![tie.counterpart().entity_id()])', '.map(|_| Vec::new())', 'mineworld-cli'),
    ('it answers the holder', 'systems/relationships/src/system.rs', 'vec![tie.counterpart().entity_id()]', 'vec![tie.person().entity_id()]', 'mineworld-cli'),
    ('a decoding error is an empty list', 'systems/relationships/src/system.rs', '            .map_err(|error| error.to_string())\n', '            .or_else(|_| Ok(Vec::new()))\n', 'mineworld-cli'),
    ('selection uses the answer', 'tools/cli/src/biography.rs', 'interactions::biography::selected(fact, person, &selected, &configured)', 'interactions::biography::selected(fact, person, &selected, &configured)\n            || owner(&manifest, fact.event_type()).is_some_and(|pack| pack.also_concerns(fact).unwrap_or_default().contains(&person))', 'mineworld-cli'),
    ('each may come twice', 'tools/cli/src/biography.rs', '*entity != person && !others.contains(entity)', '*entity != person', 'mineworld-cli'),
]
bad = 0
for name, file, old, new, crate in M:
    path = pathlib.Path(file); text = path.read_text()
    if text.count(old) != 1:
        print("NOT PLANTED", name, text.count(old)); bad += 1; continue
    path.write_text(text.replace(old, new))
    try:
        run = subprocess.run(["cargo", "test", "--locked", "-p", crate, "--test", "knows", "--bins"], capture_output=True, text=True)
        failed = [l for l in run.stdout.splitlines() if l.endswith("... FAILED")]
        state = "CAUGHT" if failed else ("DOES NOT BUILD" if "could not compile" in run.stderr else "MISSED")
        bad += state != "CAUGHT"
        print(state, name, failed[:3], flush=True)
        if state == "DOES NOT BUILD": print(run.stderr[-1500:])
    finally:
        path.write_text(text)
sys.exit(bad)
