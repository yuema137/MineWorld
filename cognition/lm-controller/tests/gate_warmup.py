"""The live gate's counted warm-up with the real prompt shape (operator ruling of 2026-11-28, design
`pr-playable-dialogue-memory.md` §11.5).

One request built by the shipped prompt builder (`build_request`: the same system rules, sections, output schema and
sampling as a consult) about a neutral moment — Alice at her counter, nobody to talk to, no memory, a `feeling`
trigger — sent once through the shipped OpenAI-compatible adapter to the local model. It loads the model and runs a
consult-sized prompt before the scenario starts; its answer is printed and never used. `tools/cli/tests/correction`
runs it and counts it as one call of the gate's cap of 8.

    python gate_warmup.py <base_url> <model>
"""

from __future__ import annotations

import asyncio
import sys
import time

from mineworld_sdk.wire.ids import EntityKey, EventId

from mineworld_cognition.backend.model import BackendFailure
from mineworld_cognition.backend.registry import build_backend
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import choice_schema
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.secrets import resolve_key


async def warm(base_url: str, model: str, preset: str | None = None) -> int:
    situation = Situation(
        me="Alice Moreau", place="Café", at=25200, present=(), talk_to=(), offers=()
    )
    trigger = Trigger(
        event=EventId("1"), kind="feeling", speaker=None, words="I notice how I feel: fine."
    )
    request = build_request(
        EntityKey("alice"),
        Persona(summary="Runs the café counter."),
        situation,
        MemorySection(lines=()),
        trigger,
        (),
        choice_schema(go=False, amount=False),
    )
    fields: dict[str, str] = (
        {"preset": preset, "model": model}
        if preset is not None
        else {"base_url": base_url, "model": model}
    )
    config = BackendConfig.model_validate(
        {**fields, "structured_output": "json_schema", "reasoning": "off"}
    )
    # A hosted preset names its key's variable (`key_env`); the key is read from the environment and never shown.
    key = resolve_key(config.key_env, None, backend="warm-up") if config.key_env else None
    backend = build_backend(config, key)
    started = time.monotonic()
    answer = await backend.complete(request)
    await backend.aclose()
    elapsed = time.monotonic() - started
    if isinstance(answer, BackendFailure):
        print(f"[warm-up] failed after {elapsed:.1f} s: {answer.reason}", flush=True)
        return 1
    if answer.requests != 1:
        # §11.14: the gate counts the warm-up as one call; a refused schema would have cost two and leaves the
        # gate on an unconstrained model, so the gate stops here instead of running on a different setup.
        print(
            "[warm-up] the server refused the output schema: the gate's setup does not hold",
            flush=True,
        )
        return 1
    print(
        f"[warm-up] answered in {elapsed:.1f} s ({answer.usage.input_tokens} input + "
        f"{answer.usage.output_tokens} output tokens): {answer.text!r}",
        flush=True,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(
        asyncio.run(warm(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None))
    )
