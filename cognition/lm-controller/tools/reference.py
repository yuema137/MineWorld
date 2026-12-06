"""The generated reference for the operator's cognition configuration (S25 PR 25b; step-25 §5).

Writes `cognition-toml.md` and `schema/cognition-toml.schema.json` into `--out`, from the Pydantic models in
`mineworld_cognition.config`. Nothing is read from a model, a key, a world or a network: the generator only
imports the models and runs its own examples through the same loader an operator's file goes through.

    uv run --locked python cognition/lm-controller/tools/reference.py --out docs/reference

Two refusals keep the page honest. A field with no description fails generation, naming the model and the
field. An example that the loader refuses fails generation, naming the example.
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from dataclasses import dataclass
from importlib.metadata import version
from pathlib import Path
from typing import Any, get_args, get_origin

from mineworld_sdk.wire.ids import EntityKey
from pydantic import BaseModel

from mineworld_cognition import config
from mineworld_cognition.config import CognitionConfig, ConfigError
from mineworld_cognition.memory.retention.selection import MemoryPolicyChoice
from mineworld_cognition.memory.scopes.errors import ScopeError
from mineworld_cognition.memory.scopes.registry import (
    BASE_DISTRIBUTION,
    BASE_SCOPES,
    ScopeRegistry,
)
from mineworld_cognition.memory.scopes.stack import MemoryScopeChoice, resolve_stack

PACKAGE = "mineworld-cognition"
PAGE = "cognition-toml.md"
SCHEMA = "schema/cognition-toml.schema.json"
COMMAND = "uv run --locked python cognition/lm-controller/tools/reference.py --out docs/reference"
JSON_SCHEMA_DRAFT = "https://json-schema.org/draft/2020-12/schema"

JsonObject = dict[str, Any]


class GenerationError(Exception):
    """The reference cannot be generated: a field without a description, or an example the loader refuses."""


@dataclass(frozen=True)
class Example:
    """One complete `cognition.toml`, printed on the page and loaded to prove it."""

    title: str
    text: str


EXAMPLES: tuple[Example, ...] = (
    Example(
        "A local model",
        """[recording]
mode = "live"

[tiers]
social = "local"

[backends.local]
base_url = "http://127.0.0.1:11434/v1"
model = "qwen3.5:4b"
reasoning = "off"
""",
    ),
    Example(
        "A hosted provider, a budget and a key file",
        """[recording]
mode = "live"

[tiers]
social = "deepseek"

[budgets]
calls_per_wall_hour = 20
tokens_per_wall_day = 30000
ledger = "cognition-state/budget.sqlite"

[secrets]
env_file = "mineworld.env"

[backends.deepseek]
preset = "deepseek"
model = "your-model-name"
""",
    ),
    Example(
        "Claude, through an API key",
        """[recording]
mode = "live"

[tiers]
social = "claude"

[backends.claude]
kind = "anthropic"
base_url = "https://api.anthropic.com"
model = "your-model-name"
key_env = "ANTHROPIC_API_KEY"
""",
    ),
    Example(
        "Replay a recording, with no network",
        """[recording]
mode = "replay"
cassette = "cassettes/recorded.jsonl"

[tiers]
social = "local"

[backends.local]
base_url = "http://127.0.0.1:11434/v1"
model = "qwen3.5:4b"
""",
    ),
    Example(
        "Keep one memory file per seat",
        """[recording]
mode = "replay"
cassette = "cassettes/recorded.jsonl"

[tiers]
social = "local"

[backends.local]
base_url = "http://127.0.0.1:11434/v1"
model = "qwen3.5:4b"

[memory]
sharing = "none"
""",
    ),
)


def nested_models(annotation: object) -> list[type[BaseModel]]:
    """Every Pydantic model an annotation names, through unions, `Annotated` and generic arguments."""
    if (
        get_origin(annotation) is None
        and isinstance(annotation, type)
        and issubclass(annotation, BaseModel)
    ):
        return [annotation]
    return [model for argument in get_args(annotation) for model in nested_models(argument)]


def undescribed_fields(model: type[BaseModel]) -> list[str]:
    """`Model.field` for every field, of this model and of every model it nests, that has no description."""
    missing: list[str] = []
    seen: set[type[BaseModel]] = set()
    pending: list[type[BaseModel]] = [model]
    while pending:
        current = pending.pop(0)
        if current in seen:
            continue
        seen.add(current)
        for name, field in current.model_fields.items():
            if not field.description:
                missing.append(f"{current.__name__}.{name}")
            pending.extend(nested_models(field.annotation))
    return missing


def check_described(model: type[BaseModel]) -> None:
    missing = undescribed_fields(model)
    if missing:
        raise GenerationError(
            "fields without a description (add Field(description=...) and regenerate): "
            + ", ".join(missing)
        )


def check_examples() -> None:
    """Every example must pass `config.load`, the loader an operator's file goes through."""
    with tempfile.TemporaryDirectory() as directory:
        for index, example in enumerate(EXAMPLES):
            path = Path(directory) / f"example-{index}.toml"
            path.write_text(example.text, encoding="utf-8", newline="\n")
            try:
                config.load(path)
            except ConfigError as error:
                raise GenerationError(
                    f"example {example.title!r} is refused by the loader: {error}"
                ) from None


def schema_document() -> JsonObject:
    check_described(CognitionConfig)
    return {"$schema": JSON_SCHEMA_DRAFT, **CognitionConfig.model_json_schema()}


def resolve(node: JsonObject, defs: JsonObject) -> JsonObject:
    reference = node.get("$ref")
    if isinstance(reference, str):
        return dict(defs[reference.removeprefix("#/$defs/")])
    return node


def cell(text: str) -> str:
    return text.replace("|", "\\|").replace("\n", " ")


def type_text(node: JsonObject) -> str:
    if "anyOf" in node:
        options = [option for option in node["anyOf"] if option != {"type": "null"}]
        return f"{type_text(options[0])}, or unset" if len(options) == 1 else "see the description"
    if "enum" in node:
        return "one of " + ", ".join(f"`{value}`" for value in node["enum"])
    kinds = {
        "string": "text",
        "integer": "whole number",
        "object": "table",
        "boolean": "true or false",
    }
    return kinds.get(str(node.get("type")), "see the description")


def default_text(node: JsonObject) -> str:
    if "default" not in node:
        return "none"
    if node["default"] is None:
        return "unset"
    return f"`{json.dumps(node['default'])}`"


def bounds_text(node: JsonObject) -> str:
    parts: list[str] = []
    options = [option for option in node.get("anyOf", [node]) if option != {"type": "null"}]
    bounded = options[0] if options else node
    if "minimum" in bounded:
        parts.append(f">= {bounded['minimum']}")
    if "maximum" in bounded:
        parts.append(f"<= {bounded['maximum']}")
    if "minLength" in bounded:
        parts.append(f"length >= {bounded['minLength']}")
    if "maxLength" in bounded:
        parts.append(f"length <= {bounded['maxLength']}")
    return ", ".join(parts) if parts else "none"


def field_table(body: JsonObject, defs: JsonObject) -> list[str]:
    required = set(body.get("required", []))
    lines = [
        "| Key | Type | Required | Default | Bounds | Description |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for key, raw in body["properties"].items():
        node = resolve(raw, defs) if "$ref" in raw else raw
        description = cell(str(raw.get("description", node.get("description", ""))))
        lines.append(
            f"| `{key}` | {cell(type_text(node))} | {'yes' if key in required else 'no'} "
            f"| {default_text(raw)} | {cell(bounds_text(raw))} | {description} |"
        )
    return lines


def mapping_table(node: JsonObject) -> list[str]:
    """A table whose keys are an enumerated set and whose values are strings (`[tiers]`)."""
    keys: list[str] = node["propertyNames"]["enum"]
    lines = [
        "| Key | Type | Required | Default | Bounds | Description |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    for key in keys:
        lines.append(
            f"| `{key}` | text: a backend name, or `none` | no | unset | none "
            f"| The backend that answers this tier. |"
        )
    return lines


def unwrap(node: JsonObject, defs: JsonObject) -> JsonObject:
    """An optional model reference (`Model | None`) as the model's own schema, keeping the field's
    description and default."""
    if "anyOf" in node:
        options = [option for option in node["anyOf"] if option != {"type": "null"}]
        if len(options) == 1:
            kept = {key: node[key] for key in ("description", "default") if key in node}
            return {**resolve(options[0], defs), **kept}
    return resolve(node, defs)


def is_table(node: JsonObject) -> bool:
    return any(key in node for key in ("properties", "patternProperties", "propertyNames"))


def section(name: str, node: JsonObject, defs: JsonObject) -> list[str]:
    node = unwrap(node, defs)
    if "patternProperties" in node:
        pattern, value = next(iter(node["patternProperties"].items()))
        lines = [f"## `[{name}.<name>]`", ""]
        if "description" in node:
            lines += [str(node["description"]), ""]
        lines += [f"`<name>` must match the pattern `{pattern}`. One table per backend:", ""]
        return [*lines, *field_table(resolve(value, defs), defs), ""]
    if "propertyNames" in node and "enum" not in node["propertyNames"]:
        # A table keyed by a pattern, valued by a model (`[seat_overrides.<key>]`).
        lines = [f"## `[{name}.<name>]`", ""]
        if "description" in node:
            lines += [str(node["description"]), ""]
        pattern = node["propertyNames"]["pattern"]
        lines += [f"`<name>` must match the pattern `{pattern}`. One table per seat:", ""]
        return [*lines, *field_table(resolve(node["additionalProperties"], defs), defs), ""]
    lines = [f"## `[{name}]`", ""]
    if "description" in node:
        lines += [str(node["description"]), ""]
    if "propertyNames" in node:
        lines += mapping_table(node)
    else:
        lines += field_table(resolve(node, defs), defs)
    return [*lines, ""]


def banner() -> str:
    return (
        f"<!-- GENERATED by `{COMMAND}` from {PACKAGE} {version(PACKAGE)}.\n"
        "     Do not edit. Change the field's description in the model and regenerate. -->"
    )


INTRODUCTION = """# Cognition configuration (`cognition.toml`)

This page describes the operator's cognition configuration as this build reads it. Every key, type, bound
and default comes from the Pydantic models in `cognition/lm-controller/src/mineworld_cognition/config.py`.
Rules a schema cannot express, such as which `kind` accepts which option, are written in the description of
the field they belong to, and the loader enforces them.

The file belongs to you, never to a world. The package README is
[`cognition/lm-controller/README.md`](../../cognition/lm-controller/README.md). The machine-readable schema is
[`schema/cognition-toml.schema.json`](schema/cognition-toml.schema.json).

A launcher that runs the cognition process as its child (`--supervised`) supplies `server`, `store`,
`decisions_json` and the invite's variable itself, and the file cannot override them; that mode, its status
lines and its runtime manifest are specified in [`cognition-supervised.md`](../cognition-supervised.md).

A key marked *Required* must be present. A key marked *unset* may be left out and has no value. Keys that are
not listed here are refused by the loader."""


def render_page(schema: JsonObject) -> str:
    defs: JsonObject = schema.get("$defs", {})
    lines = [banner(), "", INTRODUCTION, ""]
    scalars: JsonObject = {}
    for name, node in schema["properties"].items():
        if is_table(unwrap(node, defs)):
            lines += section(name, node, defs)
        else:
            scalars[name] = node
    if scalars:
        required = [name for name in scalars if name in schema.get("required", [])]
        lines += [
            "## Top-level keys",
            "",
            "Keys written before the first table of the file.",
            "",
            *field_table({"properties": scalars, "required": required}, defs),
            "",
        ]
    lines += [
        "## Examples",
        "",
        "Each example is a whole file. The test suite loads every block below with the loader.",
        "",
    ]
    for example in EXAMPLES:
        lines += [f"### {example.title}", "", "```toml", example.text.rstrip("\n"), "```", ""]
    return "\n".join(lines).rstrip("\n") + "\n"


SCOPES_PAGE = "memory-scopes.md"
SCOPES_SCHEMA = "schema/memory-scopes.schema.json"
EXAMPLE_STACK: tuple[tuple[str, JsonObject], ...] = (
    ("person", {"sections": {"L0": {"lines": 24, "bytes": 600}}, "l0_window_s": 43200}),
)
"""The page's example stack: resolved by `resolve_stack` before the page is written (pr-s28c §5.10)."""

SCOPES_INTRODUCTION = """# Memory scopes (`decisions.yaml` `memory: scopes`)

A **memory scope** organises and recalls what one person perceived. A seat's **memory stack** lists the
scopes its controller recalls through, in `decisions.yaml` `memory:`, beside `policy` and `store_bound_mib`
([`decisions.md`](decisions.md)). This page lists the scopes the `mineworld-cognition` package installs and the
parameters of each, generated from their models. The specification is `docs/MODULE_SPEC.md` §5.3.

Rules every stack follows; the cognition process refuses a stack that breaks one, by name, with the file, line
and column, before the seat plays:

- With no `scopes` key the stack is `[person]` with its defaults. `person` must be listed first.
- A scope is listed once. `world` is never listed: it holds the shared fact records, and where they are kept is
  the operator's choice in `cognition.toml`, because it never changes what a person recalls.
- **The 6 000-byte ceiling.** The bytes of every section of every scope in the stack add up to at most 6 000.
  The person scope's defaults use all 6 000, so a scope with a section takes its bytes from the person scope's.
- **The winning entry is whole.** A seat's memory comes from one entry, seat over class over `default`. An
  entry that does not write `scopes` gets `[person]`, even when `memory.default` lists more, as `policy`,
  `parameters` and `store_bound_mib` behave. Write the stack in each entry that overrides the default.
- The person scope's sections can only shrink. A consult also shows at most `[controller] recall_episodes`
  episode lines, so the seat shows `min(L1 lines, recall_episodes)`.

The machine-readable schema of each scope's parameters is
[`schema/memory-scopes.schema.json`](schema/memory-scopes.schema.json)."""


def _installed_scopes() -> list[tuple[str, type[BaseModel], object]]:
    """The bundled scopes, in id order: (id, its parameters model, an instance)."""
    registry = ScopeRegistry.installed()
    return [
        (scope, registry.parameters_model(scope), registry.bind(scope, {}).scope)
        for scope in registry.ids()
        if registry.distribution(scope) == BASE_DISTRIBUTION
    ]


def check_scope_example() -> None:
    """The example stack must resolve, as a world's would."""
    scopes = tuple(
        MemoryScopeChoice(id=scope, parameters=parameters) for scope, parameters in EXAMPLE_STACK
    )
    try:
        resolve_stack(
            MemoryPolicyChoice(policy="consolidate", scopes=scopes),
            ScopeRegistry.installed(),
            seat=EntityKey("example"),
        )
    except ScopeError as error:
        raise GenerationError(f"the example stack is refused: {error}") from None


def scopes_schema() -> JsonObject:
    properties: JsonObject = {}
    for scope, model, _ in _installed_scopes():
        check_described(model)
        properties[scope] = model.model_json_schema()
    return {
        "$schema": JSON_SCHEMA_DRAFT,
        "title": "MemoryScopeParameters",
        "description": "Each bundled memory scope's parameters, by scope id.",
        "type": "object",
        "properties": properties,
    }


def render_scopes_page(schema: JsonObject) -> str:
    lines = [banner(), "", SCOPES_INTRODUCTION, ""]
    for scope, model, instance in _installed_scopes():
        node: JsonObject = schema["properties"][scope]
        defs: JsonObject = node.get("$defs", {})
        lines += [f"## `{scope}`", ""]
        doc = (type(instance).__doc__ or "").strip().split("\n\n")[0]
        if doc:
            lines += [" ".join(doc.split()), ""]
        if scope in BASE_SCOPES:
            lines += ["A base scope: the memory package's own.", ""]
        sections = getattr(instance, "sections")(model())  # noqa: B009 - checked at load
        if sections:
            lines += [
                "Its sections, in the order they are shown, with their default budgets (bytes count the "
                "header and every newline):",
                "",
                "| Section | Header | Lines | Bytes |",
                "| --- | --- | --- | --- |",
                *(
                    f"| `{spec.key}` | {cell(spec.header)} | {spec.budget.lines} | {spec.budget.bytes} |"
                    for spec in sections
                ),
                "",
            ]
        else:
            lines += ["It shows no section.", ""]
        if node.get("properties"):
            lines += ["### Parameters", "", *field_table(node, defs), ""]
            # A named type alias (an enum, such as `AnchorKind`) is shown inline by its field; only models
            # with fields get a table of their own.
            for name in sorted(defs):
                if "properties" in defs[name]:
                    lines += [f"### `{name}`", "", *field_table(defs[name], defs), ""]
        else:
            lines += ["It takes no parameters.", ""]
    lines += [
        "## Example",
        "",
        "A stack whose last-day section shows half its lines, in 600 of its 1 000 bytes, over 12 hours:",
        "",
    ]
    lines += ["```yaml", "memory:", "  default:", "    policy: consolidate", "    scopes:"]
    for scope, parameters in EXAMPLE_STACK:
        lines += [f"      - id: {scope}", f"        parameters: {json.dumps(parameters)}"]
    lines += ["```", ""]
    return "\n".join(lines).rstrip("\n") + "\n"


def generate() -> dict[str, str]:
    """The files the generator owns, by path relative to `--out`. Pure: nothing is written."""
    check_examples()
    check_scope_example()
    schema = schema_document()
    scopes = scopes_schema()
    return {
        PAGE: render_page(schema),
        SCHEMA: json.dumps(schema, indent=2, sort_keys=True) + "\n",
        SCOPES_PAGE: render_scopes_page(scopes),
        SCOPES_SCHEMA: json.dumps(scopes, indent=2, sort_keys=True) + "\n",
    }


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="Generate the cognition configuration reference.")
    parser.add_argument("--out", required=True, type=Path, help="the directory to write into")
    arguments = parser.parse_args(argv)
    try:
        files = generate()
    except GenerationError as error:
        print(f"reference: {error}", file=sys.stderr)
        return 1
    for relative, text in files.items():
        target: Path = arguments.out / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {len(files)} files to {arguments.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
