"""Plants one fault at a time; a fault that no test notices is a missed one."""
import pathlib, subprocess, sys
M = [
    ('the default told', 'systems/sleep/src/interactions.rs', '(read, place, &Roles::new()).woken_by_talk\n', '(read, place, &Roles::new()).woken_by_talk || true\n', 'mineworld-sleep'),
    ('never told', 'systems/sleep/src/interactions.rs', '(read, place, &Roles::new()).woken_by_talk\n', '(read, place, &Roles::new()).woken_by_talk && false\n', 'mineworld-sleep'),
    ('told to a sleeper', 'systems/sleep/src/system.rs', 'living_person(world, person) && !world.has_component::<Asleep>(person)', 'living_person(world, person)', 'mineworld-sleep'),
    ('about somebody asleep elsewhere', 'systems/sleep/src/system.rs', '            .filter(|sleeper| located(world, *sleeper) == Some(here))\n            .collect();\n        if sleepers', '            .collect();\n        if sleepers', 'mineworld-sleep'),
    ('read for the sleeper', 'systems/sleep/src/system.rs', '!talk_wakes_here(world, here)', '!sleepers.iter().all(|each| terms(world, *each, here).woken_by_talk)', 'mineworld-sleep'),
]
bad = 0
for name, file, old, new, crate in M:
    path = pathlib.Path(file); text = path.read_text()
    if text.count(old) != 1:
        print("NOT PLANTED", name, text.count(old)); bad += 1; continue
    path.write_text(text.replace(old, new))
    try:
        run = subprocess.run(["cargo", "test", "--locked", "-p", crate], capture_output=True, text=True)
        failed = [l for l in run.stdout.splitlines() if l.endswith("... FAILED")]
        state = "CAUGHT" if failed else ("DOES NOT BUILD" if "could not compile" in run.stderr else "MISSED")
        bad += state != "CAUGHT"
        print(state, name, failed[:3], flush=True)
        if state == "DOES NOT BUILD": print(run.stderr[-1500:])
    finally:
        path.write_text(text)
sys.exit(bad)
