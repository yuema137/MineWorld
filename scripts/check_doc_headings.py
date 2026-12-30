#!/usr/bin/env python3
"""No specification may number two sections the same, or its top-level sections out of order.

Companion to `check_decision_ids.py`, and it exists for the same reason: a duplicate was found by
a reader rather than by a check. `docs/CORE_CONCEPTS.md` carried two sections numbered `## 6.1` —
the spatial frame, and `Location` — and the frame section is the one `space.gd`, `ADOPTION.md` and
the client protocol all cite as "§6.1". An author following that citation found two candidates and
no way to tell which was meant. `docs/VISION.md` had a second `## 2.5` that nobody had noticed at
all.

Specifications in this repository are cited by section number across documents and from code
comments (`CLAUDE.md` §2.1). A number naming two sections makes those citations unresolvable,
which is the contradiction §2.1(4) forbids leaving unrecorded.

Top-level sections (`## 4. Title`, `## 4 Title`) are read too, and must also ascend; a gap is allowed. Lines in a code
fence are not headings.

Exits non-zero and names every collision with its line numbers. `--self-test` runs the rule's own cases.
"""

from __future__ import annotations

import re
import sys
from collections import defaultdict
from pathlib import Path

# A numbered heading at any depth: "## 6.1 Title", "### 2.10.3 Title".
HEADING = re.compile(r"^#{2,6}\s+(\d+(?:\.\d+)+)\s+(.*)$")
# A top-level one: "## 4. Title" or "## 4 Title", never "## 2026-10-14".
TOP = re.compile(r"^##\s+(\d+)\.?\s+(.*)$")
FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")


def lines_outside_fences(text: str) -> list[tuple[int, str]]:
    found = []
    fence = ""
    for number, line in enumerate(text.splitlines(), start=1):
        mark = FENCE.match(line)
        if fence:
            if mark and mark.group(1).startswith(fence) and not mark.group(2).strip():
                fence = ""
        elif mark:
            fence = mark.group(1)
        else:
            found.append((number, line))
    return found


def problems_in(name: str, text: str) -> tuple[int, list[str]]:
    """How many sections `text` numbers, and every number used twice or, at the top level, out of order."""
    seen: dict[str, list[tuple[int, str]]] = defaultdict(list)
    problems = []
    highest = 0
    for number, line in lines_outside_fences(text):
        if not (match := HEADING.match(line) or TOP.match(line)):
            continue
        section, title = match.group(1), match.group(2).strip()
        if "." not in section:
            if int(section) < highest and section not in seen:
                problems.append(f"{name}:{number}: section {section} stands after section {highest}  {title}")
            highest = max(highest, int(section))
        seen[section].append((number, title))
    for section in sorted(key for key, places in seen.items() if len(places) > 1):
        places = "".join(f"\n  {name}:{number}  {title}" for number, title in seen[section])
        problems.append(f"{name}: section {section} is used twice:{places}")
    return len(seen), problems


def self_test() -> int:
    cases: list[tuple[str, str, list[str]]] = [
        ("ascending, with a gap", "## 1. A\n### 1.1 B\n## 2. C\n### 2.1 D\n## 4 E", []),
        ("a planted duplicate top-level number", "## 4. A\n## 5. B\n## 4. C", ["section 4 is used twice:\n  d:1  A\n  d:3  C"]),
        ("a duplicate in the other spelling", "## 4. A\n## 4 B", ["section 4 is used twice"]),
        ("top-level numbers out of order", "## 1. A\n## 3. B\n## 2. C", ["d:3: section 2 stands after section 3"]),
        ("a duplicate nested number", "### 6.1 A\n## 6.1 B", ["section 6.1 is used twice"]),
        ("a number in a code fence", "## 1. A\n````md\n```\n## 1. B\n````\n## 2. C", []),
        ("a heading after a closed fence", "## 1. A\n```\n```\n## 1. B", ["section 1 is used twice"]),
        ("dates and words", "## 2026-10-14 A\n## 2026-10-14 B\n## Two C", []),
    ]
    failures = 0
    for case, text, expected in cases:
        _, found = problems_in("d", text)
        if len(found) != len(expected) or any(want not in got for want, got in zip(expected, found)):
            failures += 1
            print(f"self-test: {case}: expected {expected}, found {found}", file=sys.stderr)
    print(f"check_doc_headings self-test: {len(cases) - failures} of {len(cases)} cases hold")
    return 1 if failures else 0


def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if sys.argv[1:]:
        print("usage: check_doc_headings.py [--self-test]", file=sys.stderr)
        return 2
    root = Path(__file__).resolve().parent.parent
    documents = sorted(root.glob("docs/**/*.md"))
    if not documents:
        print("no documents found under docs/ — has the layout changed?", file=sys.stderr)
        return 2

    failures = 0
    checked = 0
    for document in documents:
        name = document.relative_to(root).as_posix()
        numbered, problems = problems_in(name, document.read_text(encoding="utf-8"))
        checked += numbered
        failures += len(problems)
        for problem in problems:
            print(problem, file=sys.stderr)

    if failures:
        print(
            "\nRenumber the later section and move every citation of it in the same commit. "
            "A citation is not only in another document — code comments carry them too.",
            file=sys.stderr,
        )
        return 1

    print(f"{checked} numbered sections across {len(documents)} documents, none duplicated or out of order")
    return 0


if __name__ == "__main__":
    sys.exit(main())
