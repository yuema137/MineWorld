"""The cognition process `test_lockstep_closings.py` hands to `mineworld run --cognition`: the shipped `--lockstep` entry
with a scripted **polite-loop** model (pr-conversation-closings §9.2 B2).

Everything but the model is the shipped controller. The model is a pure function of the request, the round-1 loop
made deterministic:

- a line spoken to me by someone I can talk to is always answered with a thank-you: `--fixed`, "Thank you, <them>."
  every time; `--varied`, one of five phrasings, chosen by the conversation's line count the prompt shows (G3), so no
  phrasing recurs within three of my lines and the repeat guard cannot see the loop;
- any other consult opens a conversation with the other LM seat ("Hello, <them>.") when I can talk to them and no
  conversation with them is running (no `end-conversation` offer); otherwise nothing.

    --partners A,B   the two LM seats' labels; each opens only to the other
    --end-at N       a line spoken to me once the conversation holds N lines is answered with `end` and a goodbye,
                     when the world offers `end-conversation` (G1)
    --hush-at N      the first line spoken to me once the conversation holds N lines, and every consult of the run after
                     it, is answered with nothing: a loop that has shown how long it runs need not fill the day
    --fail-when TEXT every model call from the first whose prompt contains TEXT on times out (the run then stops
                     `fatal`), so a resume can be started at a chosen point of an encounter
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections.abc import Callable

from milestone_d_cognition import speaker_of, talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    ModelBackend,
    Usage,
)
from mineworld_cognition.backend.scripted import ScriptedBackend

VARIED = (
    "Thanks so much, {who}.",
    "Thank you kindly, {who}!",
    "Much appreciated, {who}.",
    "Many thanks, {who}.",
    "Cheers, {who}, thank you.",
)
LINES = re.compile(r"have been talking since \d\d:\d\d: (\d+) lines?\.\)")
ME = re.compile(r"^You are (.+)\.$", re.MULTILINE)


def _choice(act: str, to: str | None = None, words: str = "") -> Completion:
    text = json.dumps({"act": act, "to": to, "words": words, "offer": None, "recalls": []})
    return Completion(
        text=text,
        finish="complete",
        usage=Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True),
    )


def polite(
    partners: tuple[str, ...], varied: bool, end_at: int = 0
) -> Callable[[CompletionRequest], Completion]:
    def answer(request: CompletionRequest) -> Completion:
        system = request.messages[0].text
        user = request.messages[1].text if len(request.messages) > 1 else ""
        reachable = talk_to(request)
        speaker = speaker_of(user)
        found = LINES.search(user)
        n = int(found.group(1)) if found else 0
        if (
            speaker is not None
            and end_at
            and n >= end_at
            and f"end-conversation with {speaker}" in user
        ):
            return _choice("end", speaker, f"Goodbye, {speaker}.")
        if speaker is not None and speaker in reachable:
            if not varied:
                return _choice("say", speaker, f"Thank you, {speaker}.")
            return _choice("say", speaker, VARIED[n % len(VARIED)].format(who=speaker))
        me = ME.search(system)
        other = [p for p in partners if me is None or p != me.group(1)]
        for partner in other:
            if partner in reachable and f"end-conversation with {partner}" not in user:
                return _choice("say", partner, f"Hello, {partner}.")
        return _choice("nothing")

    return answer


def failing_when(
    text: str, script: Callable[[CompletionRequest], Completion | BackendFailure]
) -> Callable[[CompletionRequest], Completion | BackendFailure]:
    failed = False

    def answer(request: CompletionRequest) -> Completion | BackendFailure:
        nonlocal failed
        user = request.messages[1].text if len(request.messages) > 1 else ""
        failed = failed or text in user
        return BackendFailure(reason="timeout") if failed else script(request)

    return answer


def hushed_at(
    lines: int, script: Callable[[CompletionRequest], Completion | BackendFailure]
) -> Callable[[CompletionRequest], Completion | BackendFailure]:
    hushed = False

    def answer(request: CompletionRequest) -> Completion | BackendFailure:
        nonlocal hushed
        found = LINES.search(request.messages[1].text) if len(request.messages) > 1 else None
        hushed = hushed or (found is not None and int(found.group(1)) >= lines)
        return _choice("nothing") if hushed else script(request)

    return answer


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--partners", required=True)
    parser.add_argument("--varied", action="store_true")
    parser.add_argument("--fail-when", default="")
    parser.add_argument("--end-at", type=int, default=0)
    parser.add_argument("--hush-at", type=int, default=0)
    ours, shipped = parser.parse_known_args(sys.argv[1:])
    model = polite(tuple(ours.partners.split(",")), ours.varied, ours.end_at)
    script: Callable[[CompletionRequest], Completion | BackendFailure] = model
    if ours.hush_at:
        script = hushed_at(ours.hush_at, script)
    if ours.fail_when:
        script = failing_when(ours.fail_when, script)
    scripted: ModelBackend = ScriptedBackend(script)
    raise SystemExit(main(shipped, scripted=scripted))
