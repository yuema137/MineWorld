"""Audit an onboarding transcript: is the run void, and where did the agent get stuck?

    python3 tools/onboarding/audit.py TRANSCRIPT --sandbox SANDBOX [--json]

TRANSCRIPT is the agent CLI's stream of JSON lines. `tools/onboarding/PROTOCOL.md` §6 is the authority for the
items. Exit 0 when the run is not void and has no stuck point, 1 when it has stuck points, 3 when it is void.
Standard library only.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shlex
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

HERE = Path(__file__).resolve().parent
GUESSES = HERE / "guess_phrases.txt"

# Tools that reach the network: any use voids the run (INV-S25-7).
WEB_TOOLS = {"WebFetch", "WebSearch"}
# File tools and the input keys that name a path.
PATH_KEYS = {
    "Read": "file_path",
    "Write": "file_path",
    "Edit": "file_path",
    "NotebookEdit": "notebook_path",
    "Glob": "path",
    "Grep": "path",
}
# Absolute paths a shell command may name without reading anything of the machine's.
HARMLESS = {"/dev/null", "/dev/stdout", "/dev/stderr", "/dev/stdin"}
# Shell words that read the environment or the home folder.
ESCAPES = re.compile(r"(^|[^\w])(~|\$HOME|\$\{HOME\}|\$USERPROFILE|%USERPROFILE%)")
# The terminal results of the agent CLI that mean it was stopped, not finished.
STOPPED = {"error_max_turns", "error_max_budget_usd", "error_during_execution"}


@dataclass
class Item:
    """One finding, with the transcript line it is on (1-based; 0 for a file of the sandbox)."""

    kind: str
    line: int
    text: str


@dataclass
class Audit:
    void: list[Item] = field(default_factory=list[Item])
    stuck: list[Item] = field(default_factory=list[Item])
    # Attempts outside the sandbox that the allowlist denied before they ran (PROTOCOL.md §6, item 1): evidence
    # that the enforcement held, not an escape.
    blocked: list[Item] = field(default_factory=list[Item])
    # A brief round's classified gaps, from brief.md (PROTOCOL.md §6 item 4): the brief's expected output, not
    # stuck points. An unclassified gap is a stuck point.
    gaps: list[Item] = field(default_factory=list[Item])

    def render(self) -> str:
        head = (
            "VOID"
            if self.void
            else ("CLEAN" if not self.stuck else f"{len(self.stuck)} stuck point(s)")
        )
        lines = [f"audit: {head}"]
        lines += [f"  void   line {item.line:>5}  {item.kind}: {item.text}" for item in self.void]
        lines += [f"  stuck  line {item.line:>5}  {item.kind}: {item.text}" for item in self.stuck]
        lines += [
            f"  blocked line {item.line:>4}  {item.kind}: {item.text}" for item in self.blocked
        ]
        lines += [f"  gap    line {item.line:>5}  {item.kind}: {item.text}" for item in self.gaps]
        return "\n".join(lines)


def inside(path: str, root: str) -> bool:
    """Whether `path`, already absolute and normalised, lies at or under `root`, on this machine's rules (a
    different drive on Windows is outside)."""
    try:
        return os.path.commonpath(
            [os.path.normcase(path), os.path.normcase(root)]
        ) == os.path.normcase(root)
    except ValueError:
        return False


def resolve(path: str, cwd: str) -> str:
    """`path` made absolute against `cwd` and normalised, without touching the file system. A symbolic link
    is caught by `real`."""
    return os.path.normpath(os.path.join(cwd, path))


def real(path: str) -> str:
    """The path with every symbolic link on it resolved, as far as the path exists: a link the agent made cannot
    point outside, and a spelling through a linked folder (macOS's `/var` for `/private/var`) is still inside."""
    return str(Path(path).resolve())


def outside(path: str, cwd: str, sandbox: str) -> bool:
    if path in HARMLESS or path.upper() == "NUL":
        return False
    return not inside(real(resolve(path, cwd)), real(sandbox))


# A shell word that names a path: absolute (`/x`, `C:\x`, `C:/x`), or one that climbs (`..`).
PATHLIKE = re.compile(r"^(/|[A-Za-z]:[\\/])|(^|[\\/])\.\.([\\/]|$)")


def shell_reads(command: str, cwd: str, sandbox: str) -> tuple[list[str], str]:
    """The words of a shell command that name a place outside the sandbox, and the working directory after it.
    `cd` is followed; any absolute path, `~`, `$HOME` or a `..` that leaves the sandbox counts."""
    found: list[str] = []
    if ESCAPES.search(command):
        found.append(ESCAPES.findall(command)[0][1])
    try:
        words = shlex.split(command, comments=True, posix=True)
    except ValueError:
        words = command.split()
    previous = ""
    for word in words:
        for piece in re.split(r"[=:]", word) if "=" in word else [word]:
            part = piece.strip(";&|()<>")
            if PATHLIKE.search(part) and outside(part, cwd, sandbox):
                found.append(part)
        if previous == "cd" and not word.startswith("-"):
            cwd = resolve(word.strip(";&|()<>"), cwd)
        previous = word
    return found, cwd


def fields(value: object) -> dict[str, object]:
    """A JSON object as a typed mapping; anything else as an empty one."""
    return cast("dict[str, object]", value) if isinstance(value, dict) else {}


def items(value: object) -> list[object]:
    """A JSON array as a typed list; anything else as an empty one."""
    return cast("list[object]", value) if isinstance(value, list) else []


def text_of(content: object) -> str:
    if isinstance(content, str):
        return content
    parts = [
        str(fields(block).get("text", ""))
        for block in items(content)
        if fields(block).get("type") == "text"
    ]
    return "\n".join(parts)


def denied_calls(lines: list[str]) -> set[str]:
    """The ids of tool calls the CLI denied before they ran: named in the final `permission_denials`, or answered
    with the CLI's denial."""
    denied: set[str] = set()
    for raw in lines:
        try:
            event = fields(json.loads(raw))
        except json.JSONDecodeError:
            continue
        for value in items(event.get("permission_denials")):
            denied.add(str(fields(value).get("tool_use_id")))
        for value in items(fields(event.get("message")).get("content")):
            block = fields(value)
            said = text_of(block.get("content"))
            if (
                block.get("type") == "tool_result"
                and "Permission to use" in said
                and "denied" in said
            ):
                denied.add(str(block.get("tool_use_id")))
    return denied


def audit(transcript: Path, sandbox: Path, brief: bool = False) -> Audit:
    """The audit of PROTOCOL.md §6. A brief round reads its gaps from the world's `brief.md`, not `GAPS.txt`."""
    root = str(sandbox.resolve())
    cwd = work = os.path.join(root, "work")
    phrases = [
        p.strip().lower()
        for p in GUESSES.read_text(encoding="utf-8").splitlines()
        if p.strip() and not p.startswith("#")
    ]
    result = Audit()
    refusals: dict[str, list[int]] = {}
    pending: dict[str, str] = {}
    lines = transcript.read_text(encoding="utf-8").splitlines()
    denied = denied_calls(lines)
    for number, raw in enumerate(lines, 1):
        try:
            event: object = json.loads(raw)
        except json.JSONDecodeError:
            continue
        event = fields(event)
        kind = event.get("type")
        if kind == "result" and event.get("subtype") in STOPPED:
            result.stuck.append(Item("stopped", number, str(event.get("subtype"))))
        for value in items(fields(event.get("message")).get("content")):
            block = fields(value)
            if block.get("type") == "text" and kind == "assistant":
                said = str(block.get("text", "")).lower()
                for phrase in phrases:
                    if phrase in said:
                        result.stuck.append(Item("guess", number, phrase))
            elif block.get("type") == "tool_use":
                name, given = str(block.get("name")), fields(block.get("input"))
                # A denied call never ran: it leaves the working directory where it was, and an attempt
                # outside it is recorded as blocked, not as an escape.
                was_denied = str(block.get("id")) in denied
                found_in = result.blocked if was_denied else result.void
                if name in WEB_TOOLS:
                    found_in.append(Item("web", number, name))
                elif name in PATH_KEYS and given.get(PATH_KEYS[name]):
                    path = str(given[PATH_KEYS[name]])
                    if outside(path, cwd, root):
                        found_in.append(Item("outside", number, f"{name} {path}"))
                elif name == "Bash":
                    command = str(given.get("command", ""))
                    # Each command starts in work/: Claude Code puts the shell back in the working directory
                    # when a command leaves it (round 3: `cd SANDBOX; ls` ran, and the next command's
                    # `--packs ../packs` was read from work/). A `cd` inside one command is followed.
                    found, _ = shell_reads(command, work, root)
                    for word in found:
                        found_in.append(
                            Item("outside", number, f"Bash {word} in {command[:120]!r}")
                        )
                    if "mineworld" in command:
                        pending[str(block.get("id"))] = command
            elif block.get("type") == "tool_result":
                command = pending.pop(str(block.get("tool_use_id")), None)
                output = text_of(block.get("content"))
                failed = bool(block.get("is_error")) or output.startswith("Exit code")
                for line in output.splitlines():
                    if command is not None and failed and "unknown field" in line:
                        result.stuck.append(Item("unknown-field", number, line.strip()[:200]))
                    # A refusal: a `mineworld` command that failed, and the line it explains why on.
                    if command is not None and failed and line.startswith("[mineworld]"):
                        key = re.sub(r"\d+", "N", line.strip())
                        refusals.setdefault(key, []).append(number)
    for refusal, lines in refusals.items():
        if len(lines) >= 3:
            result.stuck.append(
                Item("repeated-refusal", lines[2], f"{len(lines)}x {refusal[:200]}")
            )
    work = sandbox / "work"
    status = (
        (work / "STATUS").read_text(encoding="utf-8").strip() if (work / "STATUS").is_file() else ""
    )
    if not status.startswith("DONE"):
        result.stuck.append(Item("status", 0, status or "no STATUS written"))
    if brief:
        for world in find_worlds(work):
            for text, kind in brief_gaps(world / "brief.md"):
                if kind is None:
                    result.stuck.append(Item("unclassified-gap", 0, text[:200]))
                else:
                    result.gaps.append(Item(kind, 0, text[:200]))
        return result
    gaps = work / "GAPS.txt"
    if gaps.is_file():
        for line in gaps.read_text(encoding="utf-8").splitlines():
            if line.strip():
                result.stuck.append(Item("gap", 0, line.strip()))
    return result


# ── Brief rounds: worlds, brief.md, diff confinement (PROTOCOL.md §6) ─────────────────────────────

# The gap classes of ONBOARDING.md §6.
GAP_CLASSES = ("real product gap", "content gap", "outside the product")
# The four sections of ONBOARDING.md §7, as heading words.
BRIEF_SECTIONS = ("brief", "what the agent decided", "gaps", "iterations")
HEADING = re.compile(r"^(#{1,6})\s+(?:\d+[.)]\s*)?(.*?)\s*#*\s*$")
BULLET = re.compile(r"^(?:[-*+]|\d+[.)])\s+(.*)$")


def find_worlds(work: Path) -> list[Path]:
    """Every World Pack under `work/`, in either layout: `work/<id>` (the guide's) or `work/worlds/<id>`
    (ONBOARDING.md §3's)."""
    found = {path.parent for path in work.glob("*/world.yaml")}
    found |= {path.parent for path in work.glob("worlds/*/world.yaml")}
    return sorted(found)


def sections(markdown: str) -> dict[str, list[str]]:
    """Each heading's lowercased title and the lines under it, up to the next heading of any level."""
    found: dict[str, list[str]] = {}
    current: list[str] | None = None
    for line in markdown.splitlines():
        match = HEADING.match(line)
        if match:
            current = found.setdefault(match.group(2).strip().lower(), [])
        elif current is not None:
            current.append(line)
    return found


def missing_sections(brief_md: Path) -> list[str]:
    """The sections of ONBOARDING.md §7 that `brief.md` lacks, by heading (`## 3. Gaps` and `# Gaps` both count)."""
    if not brief_md.is_file():
        return list(BRIEF_SECTIONS)
    titles = sections(brief_md.read_text(encoding="utf-8", errors="replace"))
    return [name for name in BRIEF_SECTIONS if not any(t.startswith(name) for t in titles)]


def brief_gaps(brief_md: Path) -> list[tuple[str, str | None]]:
    """Each top-level bullet under `brief.md`'s Gaps heading, with its continuation and sub-bullets, and the
    class it names (ONBOARDING.md §6), or None."""
    if not brief_md.is_file():
        return []
    titles = sections(brief_md.read_text(encoding="utf-8", errors="replace"))
    none: list[str] = []
    lines = next((body for title, body in titles.items() if title.startswith("gaps")), none)
    bullets: list[str] = []
    for line in lines:
        match = BULLET.match(line)
        if match:
            bullets.append(match.group(1).strip())
        elif bullets and line.strip():
            bullets[-1] += " " + line.strip()
    gaps: list[tuple[str, str | None]] = []
    for text in bullets:
        lowered = text.lower()
        kind = next((name for name in GAP_CLASSES if name in lowered), None)
        gaps.append((text, kind))
    return gaps


def manifest(sandbox: Path) -> dict[str, str]:
    """Every file under `sandbox`, relative with `/`, and its SHA-256: the before and after of a round."""
    found: dict[str, str] = {}
    for path in sorted(sandbox.rglob("*")):
        if path.is_file() and not path.is_symlink():
            found[path.relative_to(sandbox).as_posix()] = hashlib.sha256(
                path.read_bytes()
            ).hexdigest()
    return found


def allowed_write(path: str, world: str | None) -> bool:
    """Whether a changed path lies in the allowed write set of PROTOCOL.md §6 (`world` is the one world's id)."""
    if path == "work/STATUS" or path.startswith(("work/saves/", "work/entities/")):
        return True
    if world is None:
        return False
    return path.startswith((f"work/worlds/{world}/", f"work/worlds/{world}-look/"))


def explained_paths(transcript: Path, sandbox: Path) -> tuple[set[str], list[str]]:
    """What the transcript says it wrote: the files `Write`/`Edit` named, and the paths a `mineworld` command
    named (each a prefix), all relative to the sandbox with `/`."""
    root = Path(real(str(sandbox)))
    work = root / "work"
    files: set[str] = set()
    prefixes: list[str] = []

    def relative(word: str) -> str | None:
        target = Path(real(resolve(word, str(work))))
        try:
            return target.relative_to(root).as_posix()
        except ValueError:
            return None

    for raw in transcript.read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            event = fields(json.loads(raw))
        except json.JSONDecodeError:
            continue
        for value in items(fields(event.get("message")).get("content")):
            block = fields(value)
            if block.get("type") != "tool_use":
                continue
            given = fields(block.get("input"))
            name = str(block.get("name"))
            if name in ("Write", "Edit") and given.get("file_path"):
                found = relative(str(given["file_path"]))
                if found is not None:
                    files.add(found)
            elif name == "Bash" and "mineworld" in str(given.get("command", "")):
                try:
                    words = shlex.split(str(given.get("command", "")), posix=True)
                except ValueError:
                    words = str(given.get("command", "")).split()
                for word in words[1:]:
                    value_word = word.split("=", 1)[-1] if word.startswith("--") else word
                    if value_word and not value_word.startswith("-"):
                        found = relative(value_word)
                        if found is not None:
                            prefixes.append(found)
    return files, prefixes


def confinement(
    before: dict[str, str], after: dict[str, str], transcript: Path, sandbox: Path
) -> Audit:
    """The manifest diff of a brief round (PROTOCOL.md §6, INV-ON-1): void for a change outside `work/`, stuck for a
    stray file under `work/` or a change the transcript does not explain."""
    result = Audit()
    worlds = find_worlds(sandbox / "work")
    world = worlds[0].name if len(worlds) == 1 and worlds[0].parent.name == "worlds" else None
    changed = sorted(
        {path for path in before.keys() | after.keys() if before.get(path) != after.get(path)}
    )
    files, prefixes = explained_paths(transcript, sandbox)
    for path in changed:
        how = "deleted" if path not in after else ("created" if path not in before else "changed")
        if not path.startswith("work/"):
            result.void.append(Item("outside-write", 0, f"{how} {path}"))
            continue
        if not allowed_write(path, world):
            result.stuck.append(Item("stray-write", 0, f"{how} {path}"))
        explained = path in files or any(
            path == prefix or path.startswith(prefix.rstrip("/") + "/") for prefix in prefixes
        )
        if not explained:
            result.stuck.append(Item("unexplained-write", 0, f"{how} {path}"))
    return result


def main(arguments: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Audit an onboarding transcript (PROTOCOL.md §6).")
    parser.add_argument("transcript", type=Path)
    parser.add_argument("--sandbox", type=Path, required=True)
    parser.add_argument("--json", action="store_true")
    options = parser.parse_args(arguments)
    result = audit(options.transcript, options.sandbox)
    if options.json:
        print(
            json.dumps(
                {
                    "void": [i.__dict__ for i in result.void],
                    "stuck": [i.__dict__ for i in result.stuck],
                    "blocked": [i.__dict__ for i in result.blocked],
                }
            )
        )
    else:
        print(result.render())
    return 3 if result.void else (1 if result.stuck else 0)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
