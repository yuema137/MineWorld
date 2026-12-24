"""The live gate's counted warm-up with the real prompt shape (operator ruling of 2026-11-28, design
`pr-playable-dialogue-memory.md` §11.5).

One request built by the shipped prompt builder (`build_request`: the same system rules, sections, output schema and
sampling as a consult) about a neutral moment — Alice at her counter, nobody to talk to, no memory, a `feeling`
trigger — sent once through the shipped OpenAI-compatible adapter to the local model. It loads the model and runs a
consult-sized prompt before the scenario starts; its answer is printed and never used. `tools/cli/tests/correction`
runs it and counts it as one call of the gate's cap of 8.

    python gate_warmup.py [--kind anthropic] <base_url> <model> [<preset>]

`--kind anthropic` sends it through the Messages adapter with the pre-registered Claude settings the gate's harness
writes (`reasoning = "off"`, `effort = "medium"`, `prompt_cache = "system"`, key from `ANTHROPIC_API_KEY`;
pr-haiku-backend.md D-H-3, D-H-8); a preset is refused with it.
"""

from __future__ import annotations

import argparse
import asyncio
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

ANTHROPIC_KEY_ENV = "ANTHROPIC_API_KEY"


def warm_config(
    base_url: str, model: str, preset: str | None = None, kind: str = "openai-compatible"
) -> BackendConfig:
    """The warm-up's backend: the same table the gate's harness writes for its `social` tier."""
    fields: dict[str, str]
    if kind == "anthropic":
        if preset is not None:
            raise ValueError("--kind anthropic takes a base URL and a model, never a preset")
        fields = {
            "kind": "anthropic",
            "base_url": base_url,
            "model": model,
            "key_env": ANTHROPIC_KEY_ENV,
            "effort": "medium",
            "prompt_cache": "system",
        }
    elif preset is not None:
        fields = {"preset": preset, "model": model}
    else:
        fields = {"base_url": base_url, "model": model}
    return BackendConfig.model_validate(
        {**fields, "structured_output": "json_schema", "reasoning": "off"}
    )


async def warm(
    base_url: str, model: str, preset: str | None = None, kind: str = "openai-compatible"
) -> int:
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
    config = warm_config(base_url, model, preset, kind)
    # A hosted preset or the Anthropic kind names its key's variable (`key_env`); the key is read from the environment and never shown.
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
    parser = argparse.ArgumentParser(description="The live gate's counted warm-up.")
    parser.add_argument(
        "--kind", choices=("openai-compatible", "anthropic"), default="openai-compatible"
    )
    parser.add_argument("base_url")
    parser.add_argument("model")
    parser.add_argument("preset", nargs="?")
    arguments = parser.parse_args()
    raise SystemExit(
        asyncio.run(warm(arguments.base_url, arguments.model, arguments.preset, arguments.kind))
    )
