"""Attribution probes A (wording 2) and B (one recall per stated fact, with a value check), on one model, for the
recorded turn-7 decision input of a gate. Prototype only: nothing here is wired into the controller.

A: the clarified prompt plus one more sentence; the shipped `{"quote"}` schema; resolution as the seat does it.
B: the answer's `recalls` become `{"fact", "quote"}` items, one per stated fact; the check resolves the quote to one
   shown citable line (direct or traced) and requires every token with a digit verbatim in that line. A failed check
   is re-asked once (one more call, as the existing content re-ask would), with the reason.

KNOWN DEFECT, kept as run: this script's checker also demands every other word of four letters or more. That is not
the specified rule, and it rejected luna's correct first answers on a pronoun ("your" vs "my"). `recheck_b.py`
re-scores the recorded B answers offline with the rule as specified; §11.30 reports those scores.

A depends on the prompt at the head it ran on (08fb3d294, carrying the §11.29 sentence, removed since by #718): run
on a later head, A measures a different prompt.

    python -I probe_ab2.py <luna|qwen> <A|B> <n> <alice.decisions.jsonl> <out.jsonl>
The key (luna) comes from OPENAI_API_KEY in the environment and is never printed. Every exchange is appended to
<out.jsonl> with its usage.
"""

import asyncio
import json
import sys
from pathlib import Path

from mineworld_sdk.wire.ids import EntityKey, JsonValue

from mineworld_cognition.backend.model import BackendFailure, CompletionRequest, Message
from mineworld_cognition.backend.registry import build_backend
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import SocialChoice, choice_schema, parse_choice
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import build_request
from mineworld_cognition.controller.validate import Say, validate
from mineworld_cognition.memory.retrieve import MemorySection, normal_words
from mineworld_cognition.secrets import resolve_key

IN_USD, OUT_USD = 0.20 / 1e6, 1.20 / 1e6
WORDING_2 = (
    "A line that says 'same code' or 'as before' does not state the code; quote the line that gives it."
)
OLD_RECALL = (
    'Each recall is an object {"quote": "<words>"}, where <words> are a few words copied exactly from'
    " one line under WHAT I REMEMBER that you rely on, enough to tell that line apart from the others."
    " Never write a recall in any other form."
)
NEW_RECALL = (
    'Each recall is an object {"fact": "<one fact you state, as you state it>", "quote": "<words copied exactly'
    ' from the line under WHAT I REMEMBER that states that fact>"}: one recall for each fact you state. The quoted'
    " line must contain the fact itself: a code or a number must be written out in it. Never write a recall in"
    " any other form."
)
OLD_EXAMPLE = '[<{"quote": "<words copied from a line>"} for each line you rely on>]'
NEW_EXAMPLE = '[<{"fact": "<a fact you state>", "quote": "<words copied from the line that states it>"} for each fact>]'
CLARIFIED = "not a later line that only refers back to it."


def _swap(request: CompletionRequest, swaps: list[tuple[str, str]], schema: JsonValue | None) -> CompletionRequest:
    messages: list[Message] = []
    for message in request.messages:
        text = message.text
        for old, new in swaps:
            text = text.replace(old, new)
        messages.append(message.model_copy(update={"text": text}))
    assert messages != list(request.messages), "the probe changed the prompt"
    update: dict[str, object] = {"messages": tuple(messages)}
    if schema is not None:
        update["output_schema"] = schema
    return request.model_copy(update=update)


def _schema_b() -> JsonValue:
    schema = json.loads(json.dumps(choice_schema(go=False, amount=False)))
    schema["properties"]["recalls"]["items"] = {
        "type": "object",
        "additionalProperties": False,
        "required": ["fact", "quote"],
        "properties": {"fact": {"type": "string"}, "quote": {"type": "string"}},
    }
    return schema


def _line_text(memory: MemorySection, token: str) -> str | None:
    return next((line.text for line in memory.lines if line.citation.token() == token), None)


def _check_b(answer: str, memory: MemorySection) -> tuple[list[str], list[str]]:
    """(source tokens of supported facts, reasons for unsupported ones)."""
    sources: list[str] = []
    reasons: list[str] = []
    recalls = json.loads(answer).get("recalls", [])
    if not recalls:
        return [], ["no recall"]
    for recall in recalls:
        fact, quote = str(recall.get("fact", "")), str(recall.get("quote", ""))
        found = memory.quoted(quote)
        tokens: tuple[str, ...] = found
        if not found:
            own = memory.own_lines_holding(quote)
            tokens = memory.trace(own[0])[0] if len(own) == 1 else ()
        if len(tokens) != 1 and not (tokens and not found):
            reasons.append(f"quote of {fact!r} names no single line ({len(tokens)})")
            continue
        texts = [normal_words(_line_text(memory, token) or "").split() for token in tokens]
        needed = [w for w in normal_words(fact).split() if any(c.isdigit() for c in w) or len(w) >= 4]
        if not all(any(w in words for words in texts) for w in needed):
            reasons.append(f"the line quoted for {fact!r} does not contain {needed}")
            continue
        sources.extend(tokens)
    return sources, reasons


async def main(model: str, variant: str, n: int, log: str, out: str) -> int:
    record = read_decisions(Path(log))[-1]
    given = record.input
    base = build_request(
        EntityKey(record.seat), given.persona, given.situation, given.memory, given.trigger, (),
        attributes=given.attributes,
    )
    if variant == "A0":
        request = base  # the clarified rule alone (the branch's prompt): the baseline for A
    elif variant == "A":
        request = _swap(base, [(CLARIFIED, CLARIFIED + "\n" + WORDING_2)], None)
    else:
        request = _swap(base, [(OLD_RECALL, NEW_RECALL), (OLD_EXAMPLE, NEW_EXAMPLE)], _schema_b())
    if model == "luna":
        config = BackendConfig.model_validate(
            {"preset": "openai", "model": "gpt-5.6-luna", "structured_output": "json_schema", "reasoning": "off"}
        )
        key = resolve_key(config.key_env, None, backend="probe")
    else:
        config = BackendConfig.model_validate(
            {"base_url": "http://127.0.0.1:11434/v1", "model": "qwen3.5:9b-q4_K_M-mwgate",
             "structured_output": "json_schema", "reasoning": "off"}
        )
        key = None
    backend = build_backend(config, key)
    tin = tout = calls = 0
    with Path(out).open("a", encoding="utf-8") as sink:
        for i in range(n):
            attempt, current = 0, request
            while True:
                attempt += 1
                answer = await backend.complete(current)
                calls += 1
                if isinstance(answer, BackendFailure):
                    print(f"[{model} {variant} {i}.{attempt}] failure {answer.reason}")
                    break
                tin += answer.usage.input_tokens
                tout += answer.usage.output_tokens
                if variant in ("A", "A0"):
                    parsed = parse_choice(answer)
                    outcome = validate(parsed, given.situation, given.memory) if isinstance(parsed, SocialChoice) else parsed
                    sources = list(outcome.recalls) if isinstance(outcome, Say) else []
                    reasons: list[str] = []
                else:
                    sources, reasons = _check_b(answer.text, given.memory)
                both = "[#284]" in sources and "[#340]" in sources
                words = json.loads(answer.text).get("words")
                print(f"[{model} {variant} {i}.{attempt}] sources {sources} both={both} reasons {reasons} words {words!r}")
                sink.write(json.dumps({"model": model, "variant": variant, "run": i, "attempt": attempt,
                                       "answer": answer.text, "usage": answer.usage.model_dump(),
                                       "sources": sources, "reasons": reasons, "both": both}) + "\n")
                if variant in ("A", "A0") or not reasons or attempt == 2:
                    break
                feedback = (
                    Message(role="assistant", text=answer.text),
                    Message(role="user", text="Your recalls were not usable: " + "; ".join(reasons)
                            + ". Answer again; for each fact you state, quote the line that contains it."),
                )
                current = current.model_copy(update={"messages": (*current.messages, *feedback)})
    await backend.aclose()
    print(f"[{model} {variant}] calls {calls} input {tin} output {tout} cost ${tin * IN_USD + tout * OUT_USD:.5f}"
          if model == "luna" else f"[{model} {variant}] calls {calls} input {tin} output {tout} (local, $0)")
    return 0


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main(sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4], sys.argv[5])))
