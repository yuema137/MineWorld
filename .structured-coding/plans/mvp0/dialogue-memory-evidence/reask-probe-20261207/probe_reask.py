"""B2 re-ask probe (2026-12-07): turn 7 of the 2026-12-07 luna gate, whose first answer joined two facts in one recall
and whose re-ask then quoted Alice's own line. The recorded first answer is fed back as the re-ask's `previous`; the
re-asked answer is drawn N times per variant and checked by the branch's `validate`.

  current: the reason as the branch wrote it (`unsupported_fact: recall 1 (...): the line you quoted does not state
           0926, ogl; quote the line that states it`).
  split:   the same reason, then "A fact joined from different lines is several facts: give one recall for each fact,
           each quoting the line that states it."

    python -I probe_reask.py <current|split> <n> <alice.decisions.jsonl> <out.jsonl>
The key comes from OPENAI_API_KEY in the environment and is never printed. Every exchange is appended with its usage.
"""

import asyncio
import json
import sys
from pathlib import Path

from mineworld_sdk.wire.ids import EntityKey

from mineworld_cognition.backend.model import BackendFailure
from mineworld_cognition.backend.registry import build_backend
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import SocialChoice, parse_choice
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import Reask, build_request
from mineworld_cognition.controller.validate import Say, Unattributed, validate
from mineworld_cognition.secrets import resolve_key

SPLIT = (
    "A fact joined from different lines is several facts: give one recall for each fact, each quoting the line"
    " that states it."
)


async def main(variant: str, n: int, log: str, out: str) -> int:
    record = next(r for r in read_decisions(Path(log)) if r.input.trigger.words.startswith("Where"))
    given = record.input
    first = record.record.attempts[0].text
    assert first is not None
    parsed = parse_choice_text(first)
    checked = validate(parsed, given.situation, given.memory, heard=given.trigger.words)
    assert isinstance(checked, Unattributed), checked
    detail = checked.failure.detail if variant == "current" else f"{checked.failure.detail}. {SPLIT}"
    note = Reask(kind="reask", previous=first, reason=checked.failure.reason, detail=detail)
    request = build_request(
        EntityKey(record.seat), given.persona, given.situation, given.memory, given.trigger, (note,),
        attributes=given.attributes,
    )
    config = BackendConfig.model_validate(
        {"preset": "openai", "model": "gpt-5.6-luna", "structured_output": "json_schema", "reasoning": "off"}
    )
    backend = build_backend(config, resolve_key(config.key_env, None, backend="probe"))
    tin = tout = 0
    with Path(out).open("a", encoding="utf-8") as sink:
        for i in range(n):
            answer = await backend.complete(request)
            if isinstance(answer, BackendFailure):
                print(f"[{variant} {i}] failure {answer.reason}")
                continue
            tin += answer.usage.input_tokens
            tout += answer.usage.output_tokens
            again = validate(parse_choice_text(answer.text), given.situation, given.memory, heard=given.trigger.words)
            verdict = (
                f"PASS {again.recalls}" if isinstance(again, Say)
                else f"REFUSED {again.failure.reason}" if isinstance(again, Unattributed) else f"OTHER {again}"
            )
            print(f"[{variant} {i}] {verdict}")
            sink.write(json.dumps({"variant": variant, "run": i, "answer": answer.text,
                                   "usage": answer.usage.model_dump(), "verdict": verdict}) + "\n")
    await backend.aclose()
    print(f"[{variant}] input {tin} output {tout} cost ${tin * 0.20 / 1e6 + tout * 1.20 / 1e6:.5f}")
    return 0


def parse_choice_text(text: str) -> SocialChoice:
    from mineworld_cognition.backend.model import Completion, Usage

    parsed = parse_choice(Completion(text=text, finish="complete", usage=Usage(input_tokens=0, output_tokens=0, estimated=True)))
    assert isinstance(parsed, SocialChoice), parsed
    return parsed


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main(sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4])))
