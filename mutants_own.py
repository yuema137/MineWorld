"""Plants one fault at a time; a fault that no test notices is a missed one."""
import pathlib, subprocess, sys
M = [
 ("told of everybody", "systems/presence/src/observe.rs", "            components.extend(own_state(world, read, observer, present, providers));\n        }\n", "        }\n        components.extend(own_state(world, read, entity, present, providers));\n", "mineworld-presence"),
 ("voucher not asked", "systems/presence/src/own_state.rs", "        .filter(|line| line.by.stands(world))\n", "", "mineworld-presence"),
 ("about people not here", "systems/presence/src/own_state.rs", ".filter(|each| present.contains(each))", ".filter(|_| !present.is_empty())", "mineworld-presence"),
 ("no bound", "systems/presence/src/own_state.rs", "        .take(OWN_LINES)\n", "", "mineworld-presence"),
 ("not by name", "systems/inventory/src/with_me.rs", "    kinds.sort_by_key(|(name, item, _)| (*name, *item));\n", "    kinds.reverse();\n", "mineworld-inventory"),
 ("other kinds not named", "systems/inventory/src/with_me.rs", "(text + &ending(kinds.len() - listed), listed)", "(text + \".\", listed)", "mineworld-inventory"),
 ("bound without the names", "systems/inventory/src/with_me.rs", "placed.len().max(entry.len() - NAME.len_utf8() + name.len())", "placed.len().max(name.len().min(1))", "mineworld-inventory"),
 ("nothing said of nothing", "systems/inventory/src/with_me.rs", "return (format!(\"{START}nothing.\"), 0);", "return (String::new(), 0);", "mineworld-inventory"),
 ("an organization is told", "systems/economy/src/system.rs", "            .filter(|_| is_person)\n", "            .filter(|_| is_person || true)\n", "mineworld-economy"),
 ("the first thing taken", "systems/consumption/src/meal.rs", "let last = *meal.items().last()?;", "let last = *meal.items().first()?;", "mineworld-consumption"),
 ("eating for drinking", "systems/consumption/src/meal.rs", "words(\"I am drinking {0}.\"", "words(\"I am eating {0}.\"", "mineworld-consumption"),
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
