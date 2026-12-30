"""What happens when people can vote on policy (codebook-talk.md §4; operator question 2026-12-12; T3).

Usage: voting.py FACTS [--electorate ID,...] [--advocate ID] [--units UNITS_JSONL --codes CODES_TSV]
                       [--controllers SESSION]
Sections printed (tab-separated):
  ballot     per ballot: opened, closed, outcome, yes, no, voters, turnout (voters / electorate when given); an
             open ballot's yes and no are counted from its votes (MC-0: `ballot-closed` alone printed 0 and 0)
  absent     per ballot: eligible, voted, did_not_vote (n/a without --electorate) and who they are. Since ARC-407 a
             fallback never votes for a person, so a model seat that did not answer is counted here, and turnout is
             not comparable with a run made before it. An open ballot's absent may still vote.
             `--electorate` is one list for every ballot: where provisions have different electorates, run it once for
             each and read only its ballots. A voter who is not on the list is named on stderr
  vote       each vote: ballot, voter, choice, at, the voter's employer (from wage-due / late-for-shift)
             and, with --controllers, who drove it (drivers.py: the seat's model, `lm`, `fallback:<cause>`)
  controllers with --controllers: votes per ballot and controller, and the source (`journal` or `inferred`)
  blocs      share of voter pairs choosing alike: all pairs, pairs with a tie (acquainted or closer at the later
             vote), stranger pairs, same-employer pairs, different-employer pairs
  advocate   with --advocate: voters who had a conversation with the advocate before voting vs those who had not,
             with each group's yes share
  after      per provision enacted: late-for-shift and wage-deduction-due per employee-day before and after
  talk       with --units and --codes: policy-coded lines (primary or secondary) before / during / after each
             ballot, with stance counts, and the con-stance lines after enactment (complaints), as unit ids
"""
import json
import sys
from collections import Counter, defaultdict
from itertools import combinations

from pathlib import Path as _Path

sys.path.insert(0, str(_Path(__file__).resolve().parent))
from facts_lib import Ties, day_of, load
from drivers import Drivers


def main(argv):
    path = argv[0]
    opts = dict(zip(argv[1::2], argv[2::2]))
    electorate = set(opts["--electorate"].split(",")) if "--electorate" in opts else None
    advocate = opts.get("--advocate")
    drivers = Drivers(opts["--controllers"]) if "--controllers" in opts else None
    facts = load(path)
    ties = Ties()
    employer = {}
    ballots = {}
    votes = []
    talked_with_advocate = {}
    enacted = {}
    late, deduct = defaultdict(list), defaultdict(list)
    for fid, at, kind, p in facts:
        ties.see(kind, p)
        if kind in ("wage-due", "late-for-shift"):
            employer.setdefault(p["employee"], p["employer"])
        if kind == "late-for-shift":
            late[p["employee"]].append(at)
        if kind == "wage-deduction-due":
            deduct[p["employee"]].append(at)
        if kind == "ballot-opened":
            ballots[p["ballot"]] = {"opened": at, "provision": p["provision"], "closed": None, "outcome": "open",
                                    "yes": 0, "no": 0}
        if kind == "ballot-closed":
            ballots[p["ballot"]].update(closed=at, outcome=p["outcome"], yes=int(p["yes"]), no=int(p["no"]))
        if kind == "voted":
            who = drivers.of(p["voter"], at, fid) if drivers else None
            votes.append((p["ballot"], p["voter"], p["choice"], at, who))
        if kind == "provision-enacted":
            enacted[p["provision"]] = at
        if kind == "conversation-started" and advocate in (p["speaker"], p["listener"]):
            other = p["listener"] if p["speaker"] == advocate else p["speaker"]
            talked_with_advocate.setdefault(other, at)
    print("section\tballot\topened\tclosed\toutcome\tyes\tno\tvoters\tturnout")
    for b, r in sorted(ballots.items()):
        voters = {v for bb, v, *_ in votes if bb == b}
        turnout = f"{len(voters) / len(electorate):.2f}" if electorate else "n/a"
        if r["outcome"] == "open":
            r["yes"] = sum(1 for bb, _, c, *_ in votes if bb == b and c == "yes")
            r["no"] = sum(1 for bb, _, c, *_ in votes if bb == b and c == "no")
        print(f"ballot\t{b}\t{r['opened']}\t{r['closed']}\t{r['outcome']}\t{r['yes']}\t{r['no']}\t{len(voters)}\t{turnout}")
    print("section\tballot\teligible\tvoted\tdid_not_vote\twho")
    for b in sorted(ballots):
        voters = {v for bb, v, *_ in votes if bb == b}
        if not electorate:
            print(f"absent\t{b}\tn/a\tn/a\tn/a\tn/a")
            continue
        absent = sorted(electorate - voters, key=int)
        if voters - electorate:
            unlisted = ",".join(sorted(voters - electorate, key=int))
            print(f"warning: ballot {b}: {unlisted} voted but is not in --electorate", file=sys.stderr)
        print(f"absent\t{b}\t{len(electorate)}\t{len(electorate & voters)}\t{len(absent)}\t{','.join(absent) or '-'}")
    print("section\tballot\tvoter\tchoice\tat\temployer" + ("\tcontroller" if drivers else ""))
    for b, v, c, at, who in votes:
        print(f"vote\t{b}\t{v}\t{c}\t{at}\t{employer.get(v, '-')}" + (f"\t{who}" if drivers else ""))
    if drivers:
        print("section\tballot\tcontroller\tvotes\tyes\tno\tsource")
        split = Counter((b, who, c) for b, _, c, _, who in votes)
        for b, who in sorted({(b, who) for b, *_, who in votes}):
            print(f"controllers\t{b}\t{who}\t{split[(b, who, 'yes')] + split[(b, who, 'no')]}\t"
                  f"{split[(b, who, 'yes')]}\t{split[(b, who, 'no')]}\t{drivers.source}")
        print(f"drivers\t{drivers.summary()}")
    # blocs: tie class read at the end of the history (a coarse but consistent reading for exploration)
    for b in sorted(ballots):
        choice = {v: c for bb, v, c, *_ in votes if bb == b}
        groups = Counter()
        alike = Counter()
        for u, w in combinations(sorted(choice), 2):
            same = choice[u] == choice[w]
            tied = ties.of(u, w) != "stranger" or ties.of(w, u) != "stranger"
            keys = ["all", "tie" if tied else "stranger"]
            if u in employer and w in employer:
                keys.append("same_employer" if employer[u] == employer[w] else "diff_employer")
            for k in keys:
                groups[k] += 1
                alike[k] += same
        print("section\tballot\tgroup\tpairs\tshare_alike")
        for k in ("all", "tie", "stranger", "same_employer", "diff_employer"):
            if groups[k]:
                print(f"blocs\t{b}\t{k}\t{groups[k]}\t{alike[k] / groups[k]:.2f}")
    if advocate:
        print("section\tballot\tgroup\tvoters\tyes_share")
        for b in sorted(ballots):
            exposed, unexposed = Counter(), Counter()
            for bb, v, c, at, _ in votes:
                if bb != b or v == advocate:
                    continue
                group = exposed if v in talked_with_advocate and talked_with_advocate[v] <= at else unexposed
                group["n"] += 1
                group["yes"] += c == "yes"
            for name, g in (("talked_with_advocate", exposed), ("did_not", unexposed)):
                share = f"{g['yes'] / g['n']:.2f}" if g["n"] else "n/a"
                print(f"advocate\t{b}\t{name}\t{g['n']}\t{share}")
    print("section\tprovision\tenacted_at\tlate_per_employee_day_before\tafter\tdeductions_after")
    end = facts[-1][1] if facts else 0
    for prov, at in sorted(enacted.items()):
        workers = sorted(employer)
        before_days = max(1e-9, (at - facts[0][1]) / 86400) * max(1, len(workers))
        after_days = max(1e-9, (end - at) / 86400) * max(1, len(workers))
        lb = sum(1 for w in workers for t in late[w] if t < at)
        la = sum(1 for w in workers for t in late[w] if t >= at)
        da = sum(1 for w in workers for t in deduct[w] if t >= at)
        print(f"after\t{prov}\t{at}\t{lb / before_days:.3f}\t{la / after_days:.3f}\t{da}")
    if "--units" in opts and "--codes" in opts:
        when = {}
        with open(opts["--units"], encoding="utf-8") as handle:
            for line in handle:
                u = json.loads(line)
                when[u["unit"]] = u["at"]
        print("section\tballot\tphase\tpolicy_lines\tpro\tcon\tneutral\tunclear\tcomplaint_units_after_enactment")
        coded = []
        with open(opts["--codes"], encoding="utf-8") as handle:
            handle.readline()
            for line in handle:
                cols = line.rstrip("\n").split("\t") + ["", "", ""]
                codes = {cols[1]} | {c for c in cols[2].split(",") if c}
                if "policy" in codes and int(cols[0]) in when:
                    coded.append((int(cols[0]), when[int(cols[0])], cols[3] or "unclear"))
        for b, r in sorted(ballots.items()):
            closed = r["closed"] or end
            for phase, lo, hi in (("before", -1, r["opened"]), ("during", r["opened"], closed), ("after", closed, end + 1)):
                rows = [(u, s) for u, at, s in coded if lo <= at < hi]
                stance = Counter(s for _, s in rows)
                enacted_at = enacted.get(r["provision"])
                complaints = [str(u) for u, at, s in coded if s == "con" and enacted_at and at >= enacted_at] if phase == "after" else []
                print(f"talk\t{b}\t{phase}\t{len(rows)}\t{stance['pro']}\t{stance['con']}\t{stance['neutral']}\t"
                      f"{stance['unclear']}\t{','.join(complaints[:20]) or '-'}")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    main(sys.argv[1:])
