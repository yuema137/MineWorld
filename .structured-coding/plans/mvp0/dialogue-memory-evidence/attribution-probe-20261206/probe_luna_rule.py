"""Cheap check of the 2026-12-06 attribution clarification on gpt-5.6-luna: rebuild the luna gate's turn-7 request
from its logged decision input with the current prompt (the clarified rule), send it N times through the `openai`
preset, validate each answer as the seat would, and print the resolved recalls and token usage. The key comes from
OPENAI_API_KEY in the environment and is never printed. Every exchange is appended to <out>.jsonl.

Ran at 08fb3d294, whose prompt carried the §11.29 sentence. #718 removed that sentence, so on a later head the
script's own assertion that the rule is in the prompt fails: it is kept as the record of what was run.

    python -I probe_luna_rule.py <alice.decisions.jsonl> <n> <out.jsonl>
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
from mineworld_cognition.controller.prompt import build_request
from mineworld_cognition.controller.validate import Say, validate
from mineworld_cognition.secrets import resolve_key

IN_USD, OUT_USD = 0.20 / 1e6, 1.20 / 1e6


async def main(log: str, n: int, out: str) -> int:
    record = read_decisions(Path(log))[-1]
    given = record.input
    request = build_request(
        EntityKey(record.seat),
        given.persona,
        given.situation,
        given.memory,
        given.trigger,
        (),
        attributes=given.attributes,
    )
    rule = "quote the line that states it in full"
    assert any(rule in message.text for message in request.messages), "the clarified rule is in the prompt"
    config = BackendConfig.model_validate(
        {"preset": "openai", "model": "gpt-5.6-luna", "structured_output": "json_schema", "reasoning": "off"}
    )
    backend = build_backend(config, resolve_key(config.key_env, None, backend="probe"))
    tin = tout = 0
    with Path(out).open("a", encoding="utf-8") as sink:
        for i in range(n):
            answer = await backend.complete(request)
            if isinstance(answer, BackendFailure):
                print(f"[{i}] failure {answer.reason}")
                continue
            tin += answer.usage.input_tokens
            tout += answer.usage.output_tokens
            parsed = parse_choice(answer)
            outcome = validate(parsed, given.situation, given.memory) if isinstance(parsed, SocialChoice) else parsed
            recalls = outcome.recalls if isinstance(outcome, Say) else None
            print(f"[{i}] recalls {recalls} words {getattr(outcome, 'words', None)!r}")
            sink.write(json.dumps({"answer": answer.text, "usage": answer.usage.model_dump(), "recalls": recalls}) + "\n")
    await backend.aclose()
    print(f"calls {n} input {tin} output {tout} cost ${tin * IN_USD + tout * OUT_USD:.5f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main(sys.argv[1], int(sys.argv[2]), sys.argv[3])))
