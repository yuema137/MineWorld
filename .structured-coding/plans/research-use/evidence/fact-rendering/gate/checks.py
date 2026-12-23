"""FR-1 Gate 1 checks G-1 … G-4 (pr-fr-worded-facts.md §9.3, §15.7) and the re-Gate's G-5 (§15.11), read from a session's cassette.

Usage: python3 -I checks.py CALLS_JSONL

Every LM consult's request is in the cassette: the system message starts `You are <name>.`, the user message is the
prompt. The checks are deterministic string checks on those prompts and on the recorded answers.
"""

from __future__ import annotations

import json
import re
import sys

FR1_KINDS = (
    "late-for-shift",
    "wage-deduction-due",
    "money-transferred",
    "wage-due",
    "wage-unpaid",
    "deduction-unpaid",
    "hired",
    "shift-started",
    "shift-ended",
    "ballot-opened",
    "ballot-closed",
    "ballot-passed-over",
    "voted",
    "provision-enacted",
    "provision-repealed",
    "notice-published",
)
GENERIC = re.compile(r"\b(" + "|".join(map(re.escape, FR1_KINDS)) + r") at \S")
LABEL = re.compile(r"Provision .+: (not )?in force")
NOTICE = "Posted on staff.rules: My employer's rule:"
NOW = re.compile(r"^Now: (\d\d):(\d\d)$", re.M)
OFFER = re.compile(r"^(\d+)\. (.*)$", re.M)


def consults(path: str) -> list[tuple[str, str, dict[str, object] | None]]:
    rows = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            entry = json.loads(line)
            request = entry.get("request")
            if not request:
                continue
            messages = request["messages"]
            who = messages[0]["text"].split(".", 1)[0].removeprefix("You are ")
            try:
                answer = json.loads(entry["completion"]["text"])
            except (KeyError, TypeError, json.JSONDecodeError):
                answer = None
            rows.append((who, messages[-1]["text"], answer))
    return rows


def minute(prompt: str) -> int | None:
    found = NOW.search(prompt)
    return None if found is None else int(found.group(1)) * 60 + int(found.group(2))


def main(path: str) -> None:
    rows = consults(path)
    people = sorted({who for who, _, _ in rows})
    print(f"consults\t{len(rows)}\tpeople\t{','.join(people)}")
    # G-1: Bob's first consult at or after the fine that holds the deduction line, with the rule.
    bob = [(minute(p), p) for who, p, _ in rows if who == "Bob Achterberg"]
    deducted = [m for m, p in bob if "My employer deducted $" in p and "(Fines for lateness)" in p]
    print(f"G-1\tbob_consults\t{len(bob)}\twith_deduction_line\t{len(deducted)}\tfirst_at\t{min(deducted, default=None)}")
    # G-2: who saw the staff notice; the static label nowhere.
    seen = sorted({who for who, p, _ in rows if NOTICE in p})
    labels = sum(1 for _, p, _ in rows if LABEL.search(p))
    print(f"G-2\tsaw_notice\t{','.join(seen) or '-'}\tlabel_lines\t{labels}")
    # G-3: no generic line for an FR-1 kind.
    generic = [m.group(0) for _, p, _ in rows for m in GENERIC.finditer(p)]
    print(f"G-3\tgeneric_fr1_lines\t{len(generic)}\t{sorted(set(generic))[:5]}")
    # G-4: every `buy` attempt names an item on its offer line.
    buys = unnamed = 0
    for _, prompt, answer in rows:
        if not isinstance(answer, dict) or answer.get("act") != "attempt":
            continue
        offers = dict(OFFER.findall(prompt))
        line = offers.get(str(answer.get("offer")), "")
        if line.startswith("buy"):
            buys += 1
            if not line.startswith("buy one ") or "buy one an item" in line:
                unnamed += 1
    print(f"G-4\tbuy_attempts\t{buys}\tunnamed\t{unnamed}")
    # G-5 (N2): the staff notice is remembered whole, with its cap, never cut.
    lines = [line for _, p, _ in rows for line in p.splitlines() if NOTICE in line]
    whole = sum(1 for line in lines if "…" not in line and re.search(r"at most \$[\d.]+ a shift\.", line))
    print(f"G-5\tnotice_lines\t{len(lines)}\twhole\t{whole}\tcut\t{sum(1 for line in lines if '…' in line)}")


if __name__ == "__main__":
    main(sys.argv[1])
