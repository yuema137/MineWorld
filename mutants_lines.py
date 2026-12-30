"""Plants one fault at a time; a fault that no test notices is a missed one."""
import pathlib, subprocess, sys
M = [
    ('today: one instant per line', 'cognition/rule-controller/src/read.rs', [('*turn > complete && in_window(*turn)', 'false && *turn > complete && in_window(*turn)')], 'mineworld-cli --test open_lines'),
    ('asked at the end of my own line', 'cognition/rule-controller/src/read.rs', [('.then(|| one_second_after(spoke.until()))', '.then(|| spoke.until())')], 'mineworld-cli --test open_lines'),
    ('I take up a line as mine ends', 'cognition/rule-controller/src/read.rs', [('None if conversation.until == now => return Vec::new(),', 'None if false => return Vec::new(),')], 'mineworld-cli --test open_lines'),
    ('both: at the end of my own line', 'cognition/rule-controller/src/read.rs', [('None if conversation.until == now => return Vec::new(),', 'None if false => return Vec::new(),'), ('.then(|| one_second_after(spoke.until()))', '.then(|| spoke.until())'), ('my_turns.push(one_second_after(mine_over))', 'my_turns.push(mine_over)')], 'mineworld-cli --test open_lines'),
    ('her answer hides the end of mine', 'cognition/rule-controller/src/read.rs', [('                heard.at()\n', '                WorldTime::EPOCH\n')], 'mineworld-cli --test open_lines'),
    ('an answered line is open', 'cognition/rule-controller/src/read.rs', [('.filter(|heard| heard.until() == conversation.until)', '.filter(|_| true)')], 'mineworld-cli --test open_lines'),
    ("the draw is the instant's", 'cognition/rule-controller/src/paced.rs', [('me, speaker, heard.at())', 'me, speaker, observation.at())')], 'mineworld-cli --test open_lines'),
    ('a no ends the consult', 'cognition/rule-controller/src/paced.rs', [('            .into_iter()\n            .find_map(|heard| {\n                let speaker', '            .into_iter()\n            .take(1)\n            .find_map(|heard| {\n                let speaker')], 'mineworld-cli --test open_lines'),
    ('the lowest id first', 'cognition/rule-controller/src/read.rs', [('(heard.until(), heard.speaker().entity_id())', 'heard.speaker().entity_id()')], 'mineworld-cli --test open_lines'),
    ('a line still being said is mine', 'cognition/rule-controller/src/read.rs', [('                .any(|turn| *turn > complete && in_window(*turn)))', '                .any(|turn| *turn > complete && in_window(*turn)))\n            && my_turns.iter().all(|turn| *turn <= now)')], 'mineworld-cli --test open_lines'),
    ('the look-back not grown', 'cognition/decision/src/model.rs', [('.max(1) + 1)', '.max(1))')], 'mineworld-cli --test open_lines'),
    ('told of others', 'systems/conversation/src/system.rs', [('conversations: closing::running(world, observer),', 'conversations: world.entities().map(|each| each.id()).flat_map(|each| closing::running(world, each)).collect(),')], 'mineworld-conversation --test conversation_closings'),
    ('a parted pair listed', 'systems/conversation/src/closing.rs', [('.filter(|state| state.phase() == Phase::Talking)\n        .filter_map', '.filter(|_| true)\n        .filter_map')], 'mineworld-conversation --test conversation_closings'),
    ('the beginning in place of the end', 'systems/conversation/src/closing.rs', [('until: state.last_line_at(),', 'until: state.first_line_at(),')], 'mineworld-conversation --test conversation_closings'),
]
bad = 0
for name, file, subs, crate in M:
    path = pathlib.Path(file); text = path.read_text()
    planted = text
    if any(text.count(old) != 1 for old, _ in subs):
        print("NOT PLANTED", name, [text.count(old) for old, _ in subs]); bad += 1; continue
    for old, new in subs:
        planted = planted.replace(old, new)
    path.write_text(planted)
    try:
        run = subprocess.run(["cargo", "test", "--locked", "-p", *crate.split()], capture_output=True, text=True)
        failed = [l for l in run.stdout.splitlines() if l.endswith("... FAILED")]
        state = "CAUGHT" if failed else ("DOES NOT BUILD" if "could not compile" in run.stderr else "MISSED")
        bad += state != "CAUGHT"
        print(state, name, failed[:3], flush=True)
        if state == "DOES NOT BUILD": print(run.stderr[-1500:])
    finally:
        path.write_text(text)
sys.exit(bad)
