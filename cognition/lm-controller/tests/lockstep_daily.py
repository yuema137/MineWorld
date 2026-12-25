"""The cognition process `test_lockstep_daily_life.py` hands to `mineworld run --cognition`: the shipped `--lockstep`
entry with a scripted **daily-life** model (`pr-lm-daily-life.md` §8 C3).

Everything but the model is the shipped controller. The model is a pure function of the request: it reads the
prompt's own lines and nothing of the world, so what it can do is exactly what the prompt and the triggers give an
LM. Its rules, in order (test-oracle constants, never defaults; I-LDL-6):

1. asleep (`I am asleep since`): on the `upcoming` line, attempt the `wake` offer; otherwise nothing;
2. `sleep` is an act, tiredness reads `tired` or `exhausted` and the `Now:` clock is in the night (22:00 to 06:00),
   or it reads `exhausted` (rule's bed band, read from the body and the clock the prompt shows; no consult names
   either), I am at the place of my part in force (or have none), and at least `LIE_DOWN` minutes remain before I
   must leave for my next punctual part: `sleep-until` when its `until` is not later than that, else `sleep` for
   the minutes until then (at most `LONGEST`);
3. hunger reads `hungry`/`famished`, or I have just arrived somewhere and am not `ok`: attempt the first `eat`
   offer, else the first `drink`, else, at a place whose name
   says it sells food (`FOOD_PLACES`), the first `buy`. Offers carry no item names (gap G-28), so the place's name
   is all a reader of the prompt has to go on, as an LM would;
4. awake on the `upcoming` line: `go` to the next punctual part's place (`rule`'s commute);
5. at night, not at my home: `go` to my home's label;
6. `My day now: <label> at <P>` without `I am there.`, and not walking: `go` to `<P>`;
7. otherwise nothing. It never speaks.
"""

from __future__ import annotations

import json
import re
import sys
from collections.abc import Callable

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import Completion, CompletionRequest, ModelBackend, Usage
from mineworld_cognition.backend.scripted import ScriptedBackend

NIGHT = (22 * 60, 6 * 60)
LONGEST = 840
"""Market Town's `longest_minutes` (configure/sleep.yaml): the most one `sleep` may ask for."""
LIE_DOWN = 60
"""The least time worth lying down for before I must leave (a test-oracle constant)."""
FOOD_PLACES = ("The Daily Bean", "Everyday Mart")
"""Market Town's café and corner shop, by the names `naming` discloses: places a reader knows sell food."""
NOW = re.compile(r"^Now: (\d\d):(\d\d)$", re.MULTILINE)
PLACE = re.compile(r"^Place: (.+)$", re.MULTILINE)
HOME = re.compile(r"^My home: (.+)\.$", re.MULTILINE)
DAY_NOW = re.compile(r"^My day now: .+? at (.+?) until \d\d:\d\d\.( I am there\.)?$", re.MULTILINE)
PUNCTUAL = re.compile(
    r"^My .+? at (.+?) starts at (\d\d):(\d\d); I mean to be there when it begins\."
    r" (?:Walking there takes about (\d+) minutes\.|I do not know how far it is\.)$",
    re.MULTILINE,
)
OFFER = re.compile(r"^(\d+)\. (\S+)(.*)$", re.MULTILINE)
UNTIL = re.compile(r"\(until (\d\d):(\d\d)\)")
HUNGER = re.compile(r"hunger: (\w+)", re.IGNORECASE)
TIRED = re.compile(r"tiredness: (tired|exhausted)", re.IGNORECASE)
UPCOMING = "I think about what comes next in my day."
ARRIVED = "I have arrived at "


def _choice(act: str, **fields: object) -> Completion:
    body: dict[str, object] = {"act": act, "to": None, "words": "", "offer": None, "recalls": []}
    body.update(fields)
    text = json.dumps(body)
    return Completion(
        text=text,
        finish="complete",
        usage=Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True),
    )


def _offers(user: str) -> list[tuple[int, str, str]]:
    section = user.split("Offers:\n", 1)[1].split("\n\n", 1)[0] if "Offers:\n" in user else ""
    return [(int(n), kind, rest) for n, kind, rest in OFFER.findall(section)]


def _first(offers: list[tuple[int, str, str]], kind: str) -> int | None:
    return next((number for number, offered, _ in offers if offered == kind), None)


def _ahead(now: int, then: int) -> int:
    """Minutes from `now` until the next `then`, both minutes of the day."""
    return (then - now) % 1440


def _sleep(user: str, now: int) -> Completion | None:
    part = DAY_NOW.search(user)
    if part is not None and part.group(2) is None:
        return None
    leave = None
    plan = PUNCTUAL.search(user)
    if plan is not None:
        start = int(plan.group(2)) * 60 + int(plan.group(3))
        leave = (start - int(plan.group(4) or 0)) % 1440
    room = 720 if leave is None else _ahead(now, leave)
    if room < LIE_DOWN:
        return None
    for number, kind, rest in _offers(user):
        until = UNTIL.search(rest)
        if kind == "sleep-until" and until is not None:
            if _ahead(now, int(until.group(1)) * 60 + int(until.group(2))) <= room:
                return _choice("attempt", offer=number)
    return _choice("sleep", minutes=min(room, LONGEST))


def _eat(user: str) -> Completion | None:
    offers = _offers(user)
    for kind in ("eat", "drink"):
        number = _first(offers, kind)
        if number is not None:
            return _choice("attempt", offer=number)
    place = PLACE.search(user)
    number = _first(offers, "buy")
    if number is not None and place is not None and place.group(1) in FOOD_PLACES:
        return _choice("attempt", offer=number)
    return None


def daily(request: CompletionRequest) -> Completion:
    system = request.messages[0].text
    user = request.messages[1].text if len(request.messages) > 1 else ""
    heard = user.rsplit("WHAT JUST HAPPENED\n", 1)[-1]
    clock = NOW.search(user)
    now = 0 if clock is None else int(clock.group(1)) * 60 + int(clock.group(2))
    night = now >= NIGHT[0] or now < NIGHT[1]
    if "I am asleep since" in user:
        wake = _first(_offers(user), "wake")
        return _choice("attempt", offer=wake) if UPCOMING in heard and wake else _choice("nothing")
    tired = TIRED.search(user)
    sleepy = tired is not None and (night or tired.group(1) == "exhausted")
    if 'You may also use "sleep"' in system and sleepy:
        slept = _sleep(user, now)
        if slept is not None:
            return slept
    hunger = HUNGER.search(user)
    word = None if hunger is None else hunger.group(1)
    if word in ("hungry", "famished") or (ARRIVED in heard and word not in (None, "ok", "fine")):
        eaten = _eat(user)
        if eaten is not None:
            return eaten
    walking = "I am walking now." in user
    plan = PUNCTUAL.search(user)
    if UPCOMING in heard and plan is not None and not walking:
        return _choice("go", place=plan.group(1), amount=None)
    place, home = PLACE.search(user), HOME.search(user)
    if night and home is not None and (place is None or place.group(1) != home.group(1)):
        if not walking:
            return _choice("go", place=home.group(1), amount=None)
    part = DAY_NOW.search(user)
    if part is not None and part.group(2) is None and not walking:
        return _choice("go", place=part.group(1), amount=None)
    return _choice("nothing")


if __name__ == "__main__":
    script: Callable[[CompletionRequest], Completion] = daily
    scripted: ModelBackend = ScriptedBackend(script)
    raise SystemExit(main(sys.argv[1:], scripted=scripted))
