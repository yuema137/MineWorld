"""#812 (F4) root-cause probe on gpt-5.6-luna: replay the CC-b Gate 1 requests whose answers were padded with
whitespace to `finish: length`, once as recorded and once with `recalls` moved to the end of the schema's keys, and
count the finishes. The key comes from OPENAI_API_KEY in the environment and is never printed.

    python -I probe_padding.py <calls.jsonl> <out.jsonl> [<local model tag>]

With a third argument the same requests go to a local Ollama model through the OpenAI-compatible endpoint at
127.0.0.1:11434 instead (free; red team #820 R1: the pinned Qwen gate builds decode in schema order too). Each answer
is also parsed as the seat would (`parse_choice`).
"""

import asyncio
import json
import re
import sys
from pathlib import Path

from mineworld_cognition.backend.model import BackendFailure, CompletionRequest
from mineworld_cognition.backend.registry import build_backend
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import SocialChoice, parse_choice
from mineworld_cognition.secrets import resolve_key

IN_USD, OUT_USD = 0.20 / 1e6, 1.20 / 1e6
PADDED = re.compile(r"[ \t\n]{8,}")


def recalls_last(request: CompletionRequest) -> CompletionRequest:
    schema = dict(request.output_schema or {})
    properties = dict(schema["properties"])
    recalls = properties.pop("recalls")
    properties["recalls"] = recalls
    required = [key for key in schema["required"] if key != "recalls"] + ["recalls"]
    return request.model_copy(update={"output_schema": {**schema, "properties": properties, "required": required}})


async def main(calls: str, out: str, local: str | None = None) -> int:
    padded = []
    for line in Path(calls).read_text(encoding="utf-8").splitlines():
        entry = json.loads(line)
        if (entry.get("completion") or {}).get("finish") == "length":
            padded.append(CompletionRequest.model_validate_json(json.dumps(entry["request"])))
    if local is None:
        config = BackendConfig.model_validate(
            {"preset": "openai", "model": "gpt-5.6-luna", "structured_output": "json_schema", "reasoning": "off"}
        )
        backend = build_backend(config, resolve_key(config.key_env, None, backend="probe"))
    else:
        config = BackendConfig.model_validate(
            {
                "kind": "openai-compatible",
                "base_url": "http://127.0.0.1:11434/v1",
                "model": local,
                "structured_output": "json_schema",
                "reasoning": "off",
                "request_timeout_s": 120,
            }
        )
        backend = build_backend(config, None)
    tin = tout = 0
    tally = {}
    with Path(out).open("a", encoding="utf-8") as sink:
        for i, request in enumerate(padded):
            for arm, sent in (("recorded", request), ("recalls-last", recalls_last(request))):
                answer = await backend.complete(sent)
                if isinstance(answer, BackendFailure):
                    print(f"[{i}] {arm} failure {answer.reason}")
                    continue
                tin += answer.usage.input_tokens
                tout += answer.usage.output_tokens
                parsed = isinstance(parse_choice(answer, fillers="fill" in json.dumps(sent.output_schema)), SocialChoice)
                key = (arm, answer.finish, bool(PADDED.search(answer.text)), parsed)
                tally[key] = tally.get(key, 0) + 1
                sink.write(json.dumps({"i": i, "arm": arm, "finish": answer.finish, "text": answer.text,
                                       "usage": answer.usage.model_dump()}) + "\n")
    await backend.aclose()
    for (arm, finish, pad, parsed), n in sorted(tally.items()):
        print(f"{arm}\tfinish={finish}\tpadded={pad}\tparsed={parsed}\t{n}")
    print(f"calls {sum(tally.values())} input {tin} output {tout} cost ${tin * IN_USD + tout * OUT_USD:.5f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)))
