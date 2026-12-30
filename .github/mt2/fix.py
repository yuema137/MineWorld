import re,json,sys
rows=[json.loads(m.group(1)) for l in open(sys.argv[1]) for m in [re.search(r"ROW (\{.*\})",l)] if m]
bare=list(dict.fromkeys(m.group(1).strip() for l in open(sys.argv[1]) for m in [re.search(r"BARE (.*)",l)] if m))
note=("Parts of seated bodies that are inside something drawn today (#1196, #1206): faults to repair, no permission. "
 "Read by clients/3d-spike/scripts/checks/seated_space_check.gd, which prints these rows; mm is the distance to the nearest drawn "
 "face, so in a thin board it is at most half the board's thickness. without_a_pose: the seats nobody is drawn sitting on.")
out='{\n  "note": '+json.dumps(note)+',\n  "without_a_pose": '+json.dumps(bare)+',\n  "known": [\n'+",\n".join("    "+json.dumps(r) for r in rows)+"\n  ]\n}\n"
open("/Users/yuema137/mineworld-worktrees/plan-asleep/tools/cli/tests/fixtures/seated-space.json","w").write(out); print(len(rows))
