#!/usr/bin/env python3
"""Every decision record has one identifier nobody else uses, and the index lists them all.

The decision log is `docs/decisions/`, one record per file (`docs/DECISIONS.md` states the rules;
operator ruling of 2026-10-18). This check exists because the old single-file log silently accepted a
duplicate: two agents branching from one `main` each allocated the next free `ARC-` number, their
entries landed in different regions of the file, and `git merge` reported no conflict — so `main`
gained two decisions with one identifier and every reference to either became ambiguous. With one
file per record two branches that pick the same number now collide as an add/add conflict, but a
record can still be written into the wrong file or the old log, so the rules are checked here:

1. A record file is `docs/decisions/<KIND>-<n>.md`, `KIND` being `ARC` or `DEP`, and its first line
   is `## <KIND>-<n> — <title>` naming that same identifier.
2. Every other decision heading in it is a later note on the same record, `## <KIND>-<n> note — …`.
   A heading for another identifier is a record in the wrong file.
3. `docs/DECISIONS.md` holds no record any more; an entry added there by a branch made before the
   split is reported, so it is moved instead of lost.
4. `docs/decisions/INDEX.md` is exactly what `--write-index` generates from the records.
5. Every id a tracked Markdown file cites has a record (`ARC-61/62` cites two). Not read: `.structured-coding/`, whose
   plans name ids that are reserved, unused or still to be written. A citation that waits for its record is listed in
   `AWAITED`, file by file, and an entry that no longer applies fails too.

A duplicate is not a formatting complaint. `CLAUDE.md` §2.1 makes the decision log the authority a
specification cites by identifier; an identifier that names two decisions makes the citation
unresolvable, which is the defect §2.1(4) describes.

Exits non-zero and names every problem. `--write-index` rewrites the index, then checks. `--self-test` runs the citation
rule's own cases.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIRECTORY = ROOT / "docs" / "decisions"
INDEX = DIRECTORY / "INDEX.md"
STUB = ROOT / "docs" / "DECISIONS.md"

# No leading zero, so `ARC-07.md` cannot stand beside `ARC-7.md` as a second spelling of one id.
NAME = re.compile(r"^((ARC|DEP)-([1-9]\d*))\.md$")
HEADING = re.compile(r"^## ((?:ARC|DEP)-\d+)\b(.*)$")
# ASCII: an id written against Chinese characters, which are word characters otherwise, is an id too.
CITED = re.compile(r"\b(ARC|DEP)-(\d+(?:/\d+)*)\b", re.ASCII)
PLANS = ".structured-coding/"
AWAITED: dict[str, tuple[str, ...]] = {
    # The cast's client manifest (S26-c1) and the casting convention (S26): built, but the records were never written.
    "ARC-93": (
        "clients/3d-spike/ASSETS.md",
        "clients/3d-spike/PRESENTATION.md",
        "docs/decisions/DEP-141.md",
        "docs/decisions/DEP-146.md",
    ),
    "ARC-95": (
        "docs/MODULE_SPEC.md",
        "docs/decisions/ARC-120.md",
        "docs/decisions/ARC-123.md",
        "docs/decisions/DEP-68.md",
        "presentation/mineworld-default/3D/characters/cast/CASTING.md",
        "presentation/mineworld-default/3D/characters/cast/CASTING_NOTES.md",
    ),
    # Character sources and the casting config (step-26 §§5.6, 7.4b.2): S26-src and S26-src2 write them.
    "ARC-130": ("docs/MODULE_SPEC.md",),
    "ARC-134": ("docs/MODULE_SPEC.md",),
    # Reserved for people who enter and leave a running world (A-1).
    "ARC-381": ("docs/decisions/ARC-382.md",),
    # The body's skin weights (S26-b2) and the wardrobe's runtime in the engine (S32-c).
    "DEP-53": ("docs/decisions/DEP-55.md", "docs/decisions/DEP-72.md", "docs/decisions/DEP-73.md"),
    "DEP-75": ("docs/decisions/DEP-74.md",),
}
"""The ids cited before their record exists, and where. Not a place for a new citation: write the record first."""

KINDS = {
    "ARC": "Architectural routes",
    "DEP": "Dependencies, and building our own instead",
}


def headings(path: Path) -> list[tuple[int, str, str]]:
    """Every decision heading outside a code fence: line number, identifier, the rest of the line."""
    found = []
    fenced = False
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        if line.startswith("```"):
            fenced = not fenced
        elif not fenced and (match := HEADING.match(line)):
            found.append((number, match.group(1), match.group(2)))
    return found


def relative(path: Path) -> str:
    return path.relative_to(ROOT).as_posix()


def collect(problems: list[str]) -> list[tuple[str, int, str]]:
    """(kind, number, title) for each well-formed record; every defect goes to `problems`."""
    entries = []
    for path in sorted(DIRECTORY.glob("*.md")):
        if path == INDEX:
            continue
        name = NAME.match(path.name)
        if not name:
            problems.append(f"{relative(path)}: not named <ARC|DEP>-<n>.md")
            continue
        key, kind, number = name.group(1), name.group(2), int(name.group(3))
        found = headings(path)
        first = path.read_text(encoding="utf-8").split("\n", 1)[0]
        if not found or found[0][0] != 1 or found[0][1] != key or not found[0][2].startswith(" — "):
            problems.append(f"{relative(path)}:1: the first line must be `## {key} — <title>`, not {first!r}")
            continue
        for line_number, other, rest in found[1:]:
            if other != key:
                problems.append(
                    f"{relative(path)}:{line_number}: {other} is a record of its own; "
                    f"it belongs in docs/decisions/{other}.md"
                )
            elif not rest.startswith(" note"):
                problems.append(f"{relative(path)}:{line_number}: {key} is recorded twice in one file")
        entries.append((kind, number, found[0][2][len(" — "):].strip()))
    return entries


def citations(text: str) -> list[tuple[int, str]]:
    """Each id a text cites, with its line; an id in a code fence or a link counts as any other."""
    return [
        (number, f"{match.group(1)}-{digits}")
        for number, line in enumerate(text.splitlines(), start=1)
        for match in CITED.finditer(line)
        for digits in match.group(2).split("/")
    ]


def dangling(
    texts: dict[str, str], records: set[str], awaited: dict[str, tuple[str, ...]]
) -> list[str]:
    """The citations in `texts` (path to content) of an id without a record, and the entries of `awaited` that no
    longer say what is so."""
    problems = []
    waiting = {(key, path) for key, paths in awaited.items() for path in paths}
    met = set()
    for path, text in sorted(texts.items()):
        for number, key in citations(text):
            if key in records:
                continue
            if (key, path) in waiting:
                met.add((key, path))
            else:
                problems.append(f"{path}:{number}: {key} is cited, but docs/decisions/{key}.md does not exist")
    problems += [
        f"scripts/check_decision_ids.py: AWAITED lists {key} in {path}, which cites no missing {key}; remove the entry"
        for key, path in sorted(waiting - met)
    ]
    return problems


def cited_texts() -> dict[str, str]:
    """Every tracked Markdown file outside the plans, by its path in the repository."""
    listed = subprocess.run(
        ["git", "-C", str(ROOT), "ls-files", "-z", "--", "*.md"], capture_output=True, check=True
    ).stdout.decode("utf-8")
    return {
        name: (ROOT / name).read_text(encoding="utf-8")
        for name in listed.split("\0")
        if name and not name.startswith(PLANS) and (ROOT / name).is_file()
    }


def self_test() -> int:
    """The citation rule on written cases: a planted dangling id is named with its file and line."""
    records = {"ARC-1", "ARC-2", "DEP-1"}
    missing = "docs/A.md:2: ARC-9999 is cited, but docs/decisions/ARC-9999.md does not exist"
    slash = "docs/A.md:1: ARC-3 is cited, but docs/decisions/ARC-3.md does not exist"
    stale = "AWAITED lists ARC-9 in docs/A.md, which cites no missing ARC-9; remove the entry"
    cases: list[tuple[str, str, dict[str, tuple[str, ...]], list[str]]] = [
        ("every id has a record", "`ARC-1`, [DEP-1](decisions/DEP-1.md), ARC-1/2", {}, []),
        ("a planted dangling id", "ARC-1\nsee `ARC-9999`.", {}, [missing]),
        ("the second id of a pair", "ARC-1/3", {}, [slash]),
        ("another kind of the same number", "DEP-2", {}, ["docs/A.md:1: DEP-2 is cited"]),
        ("an awaited id", "ARC-9", {"ARC-9": ("docs/A.md",)}, []),
        ("an awaited id cited in another file", "ARC-9", {"ARC-9": ("docs/B.md",)}, ["docs/A.md:1: ARC-9", "in docs/B.md"]),
        ("an entry nothing cites", "ARC-1", {"ARC-9": ("docs/A.md",)}, [stale]),
        ("no id", "SPARC-9, ARC-n, ARC-", {}, []),
        ("an id against Chinese characters", "ARC-1\n\u89c1ARC-9999\u53f7", {}, [missing]),
    ]
    failures = 0
    for name, text, awaited, expected in cases:
        found = dangling({"docs/A.md": text}, records, awaited)
        if len(found) != len(expected) or any(want not in got for want, got in zip(expected, found)):
            failures += 1
            print(f"self-test: {name}: expected {expected}, found {found}", file=sys.stderr)
    whole = {
        "the whole check runs the citation rule": any(
            problem.startswith("docs/planted.md:1: ARC-9999 is cited")
            for problem in check({"docs/planted.md": "ARC-9999"})[0]
        ),
        "the ids that await a record are these": set(AWAITED)
        == {"ARC-93", "ARC-95", "ARC-130", "ARC-134", "ARC-381", "DEP-53", "DEP-75"},
    }
    for name, holds in whole.items():
        if not holds:
            failures += 1
            print(f"self-test: {name}: it does not hold", file=sys.stderr)
    total = len(cases) + len(whole)
    print(f"check_decision_ids self-test: {total - failures} of {total} cases hold")
    return 1 if failures else 0


def render(entries: list[tuple[str, int, str]]) -> str:
    """The index. One row per record and nothing that changes when another row does — no count, no
    note tally — so two branches that each add a record touch disjoint lines, and the `union` merge
    of `.gitattributes` can keep both."""
    lines = [
        "# Decision index",
        "",
        "**Generated** by `python3 scripts/check_decision_ids.py --write-index` from the records in this",
        "directory. Do not edit it by hand: CI's fast layer fails when it is stale. The rules for the log",
        "are [`../DECISIONS.md`](../DECISIONS.md).",
    ]
    for kind, heading in KINDS.items():
        rows = sorted((e for e in entries if e[0] == kind), key=lambda e: e[1])
        lines += ["", f"## {kind} — {heading}", "", "| Id | Title |", "| --- | --- |"]
        for _, number, title in rows:
            key = f"{kind}-{number}"
            cell = title.replace("|", r"\|")
            lines.append(f"| [{key}]({key}.md) | {cell} |")
    return "\n".join(lines) + "\n"


def check(texts: dict[str, str], *, write_index: bool = False) -> tuple[list[str], int]:
    """Every problem of the records, their index and the citations in `texts`, and how many records there are."""
    problems: list[str] = []
    entries = collect(problems)
    if STUB.is_file():
        for line_number, key, _ in headings(STUB):
            problems.append(
                f"{relative(STUB)}:{line_number}: {key} is written in the old log; move it to "
                f"docs/decisions/{key}.md (scripts/split_decisions.py migrate)"
            )

    expected = render(entries)
    if write_index and entries:
        with open(INDEX, "w", encoding="utf-8", newline="\n") as handle:
            handle.write(expected)
    elif not INDEX.is_file() or INDEX.read_text(encoding="utf-8") != expected:
        problems.append(
            f"{relative(INDEX)}: stale; run `python3 scripts/check_decision_ids.py --write-index` "
            "and commit the result"
        )

    records = {f"{kind}-{number}" for kind, number, _ in entries}
    problems += dangling(texts, records, AWAITED)
    return problems, len(entries)


def main() -> int:
    parser = argparse.ArgumentParser(description="Check the decision records and their index.")
    parser.add_argument("--write-index", action="store_true", help="regenerate INDEX.md first")
    parser.add_argument("--self-test", action="store_true", help="run the citation rule's own cases")
    args = parser.parse_args()
    if not DIRECTORY.is_dir():
        print(f"{relative(DIRECTORY)}: not found", file=sys.stderr)
        return 2
    if args.self_test:
        return self_test()

    texts = cited_texts()
    problems, count = check(texts, write_index=args.write_index)
    if not count:
        print(f"{relative(DIRECTORY)}: no decision records found — has the layout changed?", file=sys.stderr)
        return 2

    if problems:
        for problem in problems:
            print(problem, file=sys.stderr)
        return 1
    print(f"{count} decision ids, all distinct; index current; "
        f"citations in {len(texts)} documents resolve, {len(AWAITED)} ids await their record")
    return 0


if __name__ == "__main__":
    sys.exit(main())
