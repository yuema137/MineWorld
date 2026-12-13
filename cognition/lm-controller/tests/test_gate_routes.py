"""HB-a C3: each route of the live gate's harness writes a configuration the real loader accepts, with the backend it
names (pr-haiku-backend.md D-H-8). The Rust harness pins its text against these committed files
(`tools/cli/tests/correction_memory.rs`, `the_live_gate_writes_each_routes_configuration`); this test is the loader's
half, so the oracle is `config.load`, never the harness. The warm-up builds the same backend table.
"""

from __future__ import annotations

import shutil
from pathlib import Path

import pytest
from gate_warmup import warm_config

from mineworld_cognition.config import BackendConfig, load

PACKAGE = Path(__file__).resolve().parent.parent
ROUTES = PACKAGE.parent.parent / "tools" / "cli" / "tests" / "fixtures" / "correction-gate"

EXPECTED: dict[str, dict[str, object]] = {
    "qwen": {"kind": "openai-compatible", "base_url": "http://127.0.0.1:11434/v1",
             "model": "qwen3.5:9b-q4_K_M-mwgate", "key_env": "", "reasoning": "off", "effort": "unset",
             "prompt_cache": "off", "consult_deadline_s": 40},
    "luna": {"kind": "openai-compatible", "base_url": "https://api.openai.com/v1", "model": "gpt-5.6-luna",
             "key_env": "OPENAI_API_KEY", "reasoning": "off", "effort": "unset", "prompt_cache": "off",
             "consult_deadline_s": 20},
    "haiku": {"kind": "anthropic", "base_url": "https://api.anthropic.com", "model": "claude-haiku-5-5",
              "key_env": "ANTHROPIC_API_KEY", "reasoning": "off", "effort": "medium", "prompt_cache": "system",
              "consult_deadline_s": 20},
}  # fmt: skip

# The runaway token guard per route: the anthropic route is luna's times 2.0 (D-H-7, Q11), because Claude counts
# 1.65 to 1.9 times luna's input tokens for the same request (§4, calls 11 to 14). The call caps bind every route.
TOKENS_PER_WALL_DAY = {"qwen": 30_000, "luna": 30_000, "haiku": 60_000}


def _fields(table: BackendConfig) -> dict[str, object]:
    return {name: getattr(table, name) for name in EXPECTED["qwen"]}


@pytest.mark.parametrize("route", sorted(EXPECTED))
def test_each_routes_configuration_loads_with_its_backend(route: str, tmp_path: Path) -> None:
    path = tmp_path / "cognition-1.toml"
    shutil.copyfile(ROUTES / f"{route}.toml", path)
    config = load(path)
    table = config.backends["local"]
    assert _fields(table) == EXPECTED[route]
    assert table.structured_output == "json_schema"
    assert config.recording.mode == "record"
    assert config.budgets.tokens_per_wall_day == TOKENS_PER_WALL_DAY[route]


def test_the_warm_up_builds_the_harness_backend() -> None:
    claude = warm_config("https://api.anthropic.com", "claude-haiku-5-5", kind="anthropic")
    assert {**_fields(claude), "consult_deadline_s": 20} == EXPECTED["haiku"]
    local = warm_config("http://127.0.0.1:11434/v1", "qwen3.5:9b-q4_K_M-mwgate")
    assert {**_fields(local), "consult_deadline_s": 40} == EXPECTED["qwen"]
    with pytest.raises(ValueError, match="never a preset"):
        warm_config("https://api.anthropic.com", "m", "openai", kind="anthropic")
