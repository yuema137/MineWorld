"""Checks of drivers.py, decisions.py, voting.py --controllers and daylife_controllers.py (MC-0).

Run: python3 -I test_drivers.py (exit 0 = every check passed).

A scratch session: Alice (person 10) is an LM seat falling back to `rule`, Dev (13) is a `rule` seat. Alice votes three
times; her decision logs say the consult at 1000 was refused by the budget (in the rotated `.1` file), the one at 2000
fell back on content, and the one at 3000 was the model's. Checked:
  inferred  without a journal, the three votes are fallback:budget, fallback:content, lm; Dev's is `rule`
  rotated   the budget refusal is found only because `.1` is read (a glob of `*.decisions.jsonl` alone misses it)
  journal   with save/drivers.jsonl, the request id decides: a row for the vote at 3000 makes it fallback:stale
            although the decision log says the model chose, and the vote at 1000, with no row, is `lm`
  tables    decisions.py's total counts 3 consults, 1 budget refusal; voting.py prints the controller column and
            the split per controller, an open ballot's yes/no from its votes, and the eligible people who did not vote
  daylife   daylife_controllers.py prints what the frozen daylife.py prints, and writes the rows it writes, each with
            one more column: Alice's three consults by controller, `-` for Dev, who has no decision record
"""
import ast
import contextlib
import gzip
import io
import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import daylife  # noqa: E402
import daylife_controllers  # noqa: E402
import decisions  # noqa: E402
import voting  # noqa: E402
from drivers import CLASS, UNKNOWN, Drivers  # noqa: E402

LOCKSTEP = "cognition/lm-controller/src/mineworld_cognition/controller/lockstep.py"

SEATS = {"format": 4, "seats": [
    {"seat": "alice", "model": {"id": "rule", "assigned": "lm", "chain": ["lm", "rule"]}},
    {"seat": "dev", "model": {"id": "rule"}},
]}


def record(consult, at, outcome, cause):
    return {"kind": "decision", "seat": "alice", "consult": consult, "world_instance": "w",
            "input": {"situation": {"me": "Alice Moreau", "at": at}},
            "record": {"outcome": outcome, "cause": cause}, "answers": []}


def vote(fid, at, voter, action, choice):
    return {"id": str(fid), "at": at, "event_type": "voted", "caused_by": {"action": str(action)},
            "payload": {"payload": {"ballot": 1, "choice": choice, "voter": {"entity": voter}}}}


def session(folder):
    (folder / "cognition-state").mkdir(parents=True)
    (folder / "seats.json").write_text(json.dumps(SEATS), encoding="utf-8")
    (folder / "people.tsv").write_text("10\tAlice Moreau\n13\tDev Rao\n", encoding="utf-8")
    logs = folder / "cognition-state"
    (logs / "alice.decisions.jsonl.1").write_text(json.dumps(record(1, 1000, "budget", "budget")) + "\n")
    (logs / "alice.decisions.jsonl").write_text(
        json.dumps(record(2, 2000, "fell_back", "content")) + "\n" + json.dumps(record(3, 3000, "acted", None)) + "\n")
    facts = [vote(101, 1000, "10", 7, "no"), vote(102, 2000, "10", 8, "yes"), vote(103, 3000, "10", 9, "yes"),
             vote(104, 3001, "13", 10, "no")]
    with gzip.open(folder / "all.jsonl.gz", "wt", encoding="utf-8") as handle:
        for fact in facts:
            handle.write(json.dumps(fact, separators=(",", ":")) + "\n")
    rows = [f"{f['id']}\t{f['at']}\tvoted\t\tballot=1|choice={f['payload']['payload']['choice']}|"
            f"voter={f['payload']['payload']['voter']['entity']}" for f in facts]
    with gzip.open(folder / "facts.tsv.gz", "wt", encoding="utf-8") as handle:
        handle.write("100\t900\tballot-opened\t\tballot=1|provision=fines\n" + "\n".join(rows) + "\n")


def check(condition, what):
    if not condition:
        raise SystemExit(f"FAIL: {what}")
    print(f"ok    {what}")


def main():
    with tempfile.TemporaryDirectory() as scratch:
        folder = Path(scratch) / "s"
        session(folder)
        drivers = Drivers(folder)
        check(drivers.source == "inferred", "no journal: inferred")
        got = [drivers.of("10", at, fid) for fid, at in ((101, 1000), (102, 2000), (103, 3000))]
        check(got == ["fallback:budget", "fallback:content", "lm"], f"inferred LM-seat votes {got}")
        check(drivers.of("13", 3001, 104) == "rule", "a rule seat's vote is `rule`")
        check(len(drivers.records) == 3, "the rotated `.1` log is read")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            decisions.main([f"s={folder}"])
        check("s\ttotal\t3\t1\t0.333\t2" in out.getvalue(), "decisions.py total: 3 consults, 1 budget, 2 handbacks")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            voting.main([str(folder / "facts.tsv.gz"), "--controllers", str(folder)])
        text = out.getvalue()
        check("ballot\t1\t900\tNone\topen\t2\t2\t2\tn/a" in text, "an open ballot counts yes/no from its votes")
        check("vote\t1\t10\tno\t1000\t-\tfallback:budget" in text, "a vote row carries its controller")
        check("controllers\t1\tlm\t1\t1\t0\tinferred" in text, "the split per controller names its source")
        check("absent\t1\tn/a\tn/a\tn/a\tn/a" in text, "without --electorate, who did not vote is not claimed")
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            voting.main([str(folder / "facts.tsv.gz"), "--electorate", "10,13,9,21"])
        check("absent\t1\t4\t2\t2\t9,21" in out.getvalue(), "the eligible people who did not vote, counted and named")
        check(err.getvalue() == "", "every voter is on the list: no warning")
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            voting.main([str(folder / "facts.tsv.gz"), "--electorate", "10,9"])
        check("ballot 1: 13 voted but is not in --electorate" in err.getvalue(), "a voter not on the list is named")

        # The column beside the frozen check: its own lines and rows, each with one more field. The same three consults,
        # moved into world day 0, which begins at 07:00.
        lived = Path(scratch) / "lived"
        session(lived)
        logs = lived / "cognition-state"
        (logs / "alice.decisions.jsonl.1").write_text(json.dumps(record(1, 26000, "budget", "budget")) + "\n")
        (logs / "alice.decisions.jsonl").write_text(json.dumps(record(2, 27000, "fell_back", "content")) + "\n"
                                                    + json.dumps(record(3, 28000, "acted", None)) + "\n")
        asked = ["--days", "1", "--lm-speakers", "10,13", f"s={lived / 'facts.tsv.gz'}"]
        said = []
        for script, rows in ((daylife, "frozen.tsv"), (daylife_controllers, "tagged.tsv")):
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                script.main([*asked, "--rows", str(lived / rows)])
            said.append((out.getvalue().splitlines(), (lived / rows).read_text(encoding="utf-8").splitlines()))
        (lines, rows), (tagged_lines, tagged_rows) = said
        check([line.rsplit("\t", 1)[0] for line in tagged_lines] == lines, "the frozen summary, unchanged")
        check([row.rsplit("\t", 1)[0] for row in tagged_rows] == rows and len(rows) > 1, "the frozen rows, unchanged")
        columns = {row.split("\t")[1]: row.rsplit("\t", 1)[1] for row in tagged_rows[1:]}
        check(columns == {"10": "fallback:budget=1;fallback:content=1;lm=1", "13": "-"}, f"controllers {columns}")

        (folder / "save").mkdir()
        (folder / "save" / "drivers.jsonl").write_text(
            json.dumps({"kind": "opened", "next_action": "1",
                        "seats": [{"seat": "alice", "entity": "10", "fallback": "rule"}]}) + "\n"
            + json.dumps({"kind": "fallback", "action": "9", "seat": "alice", "entity": "10", "at": 3000,
                          "driver": "fallback", "model": "rule", "cause": "stale", "consult": 3}) + "\n")
        drivers = Drivers(folder)
        check(drivers.source == "journal", "a journal: exact")
        got = [drivers.of("10", at, fid) for fid, at in ((101, 1000), (102, 2000), (103, 3000))]
        check(got == ["lm", "lm", "fallback:stale"], f"the journal decides by request id {got}")
        check(drivers.of("10", 3000) == "fallback:stale", "without a fact id, the journal row at the instant")
        check("lm_by_absence=2" in drivers.summary(), f"journal holes are counted: {drivers.summary()}")
        # A later invocation without --cognition (an `opened` row with no seats from request 10 on): Alice's request
        # 11 was not hosted, so it is her seat's model's, never `lm`.
        with open(folder / "save" / "drivers.jsonl", "a", encoding="utf-8") as handle:
            handle.write(json.dumps({"kind": "opened", "next_action": "10", "seats": []}) + "\n")
        with gzip.open(folder / "all.jsonl.gz", "at", encoding="utf-8") as handle:
            handle.write(json.dumps(vote(105, 4000, "10", 11, "no"), separators=(",", ":")) + "\n")
        drivers = Drivers(folder)
        check(drivers.of("10", 4000, 105) == "unhosted:rule", "an unhosted invocation's act is the seat's model's")

        # M8: a seat whose rotated logs lost consults 1-4 is covered only from consult 5's instant.
        rotated = Path(scratch) / "rotated"
        session(rotated)
        logs = rotated / "cognition-state"
        (logs / "alice.decisions.jsonl.1").unlink()
        (logs / "alice.decisions.jsonl").write_text(json.dumps(record(5, 2000, "acted", None)) + "\n")
        drivers = Drivers(rotated)
        check(drivers.of("10", 1000, 101) == UNKNOWN, "an act before the covered interval is unknown, not lm")
        check(drivers.of("10", 2000, 102) == "lm", "an act inside it is labelled")
        check("unknown_rotated=1" in drivers.summary(), f"unknown labels are counted: {drivers.summary()}")

    # N3: the cause classes here are the lm-controller's, read from its source so they cannot drift.
    source = Path(__file__).resolve().parents[6] / LOCKSTEP
    tree = ast.parse(source.read_text(encoding="utf-8"))
    table = next(node.value for node in ast.walk(tree)
                 if isinstance(node, ast.AnnAssign) and getattr(node.target, "id", None) == "FALLBACK_CLASS")
    check(ast.literal_eval(table) == CLASS, "drivers.CLASS equals lockstep.FALLBACK_CLASS")
    print("all checks passed")


if __name__ == "__main__":
    main()
