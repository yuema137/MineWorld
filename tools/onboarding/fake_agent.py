"""A scripted stand-in for an agent, for the harness's dry run (PROTOCOL.md §8.3): it reads the prompt on stdin,
copies a committed fixture world into the sandbox's `work/`, validates it with the sandbox's `mineworld`, writes
DONE, and prints a transcript in the agent CLI's stream-JSON shape. It calls no model.

    python3 tools/onboarding/fake_agent.py SANDBOX

For an ON round it copies the ON-1 fixture to `work/<id>`. For a brief round (the prompt names
`onboarding/ONBOARDING.md`) it copies the BR-1 fixture, with its `brief.md`, to `work/worlds/<id>`, and records a
`Write` call for every file it wrote, as an agent would.
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
from pathlib import Path

FIXTURES = Path(__file__).resolve().parent / "tests" / "fixtures"
FIXTURE = FIXTURES / "on1" / "harbour-village"
BRIEF_FIXTURE = FIXTURES / "br1" / "baia-serena"


def emit(event: dict[str, object]) -> None:
    print(json.dumps(event), flush=True)


def write_calls(written: list[Path], prefix: str = "w") -> None:
    """The `Write` calls an agent would have made for these files, and their results."""
    for index, path in enumerate(written, 1):
        number = f"{prefix}{index}"
        emit(
            {
                "type": "assistant",
                "message": {
                    "content": [
                        {
                            "type": "tool_use",
                            "id": number,
                            "name": "Write",
                            "input": {"file_path": str(path), "content": "…"},
                        }
                    ]
                },
            }
        )
        emit(
            {
                "type": "user",
                "message": {
                    "content": [
                        {"type": "tool_result", "tool_use_id": number, "content": "written"}
                    ]
                },
            }
        )


def main(arguments: list[str]) -> int:
    sandbox = Path(arguments[0])
    prompt = sys.stdin.read()
    work = sandbox / "work"
    brief = "onboarding/ONBOARDING.md" in prompt
    emit({"type": "system", "subtype": "init", "model": "scripted-stand-in"})
    if brief:
        target = work / "worlds" / BRIEF_FIXTURE.name
        shutil.copytree(BRIEF_FIXTURE, target)
        write_calls(sorted(path for path in target.rglob("*") if path.is_file()))
        world = f"worlds/{BRIEF_FIXTURE.name}"
    else:
        shutil.copytree(FIXTURE, work / FIXTURE.name)
        world = FIXTURE.name
    command = f"mineworld validate {world}"
    emit(
        {
            "type": "assistant",
            "message": {
                "content": [
                    {"type": "text", "text": "I follow chapter 02 of the guide."},
                    {"type": "tool_use", "id": "t1", "name": "Bash", "input": {"command": command}},
                ]
            },
        }
    )
    # The sandbox's `mineworld` is the guard, a Python script on PATH. A POSIX shell runs it by its
    # shebang; Windows runs no script by name, so there the stand-in starts it with this interpreter.
    mineworld = (
        [sys.executable, str(sandbox / "bin" / "mineworld")]
        if sys.platform == "win32"
        else ["mineworld"]
    )
    done = subprocess.run([*mineworld, "validate", world], cwd=work, capture_output=True, text=True)
    emit(
        {
            "type": "user",
            "message": {
                "content": [
                    {
                        "type": "tool_result",
                        "tool_use_id": "t1",
                        "content": done.stdout + done.stderr,
                        "is_error": done.returncode != 0,
                    },
                ]
            },
        }
    )
    (work / "STATUS").write_text("DONE\n", encoding="utf-8")
    if brief:
        write_calls([work / "STATUS"], "s")
    emit({"type": "result", "subtype": "success", "num_turns": 1, "total_cost_usd": 0.0})
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
