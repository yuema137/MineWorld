"""The cognition process `test_inspect_recollected_run.py` hands to `mineworld run --cognition`: the shipped `--lockstep`
entry with a scripted model that lives a day as `lockstep_daily.py` does, and tells people what "What I did and know"
shows it.

- Whoever may speak to somebody they are not talking with tells them of the newest price in the section. Alice says it
  as it stands and quotes the line; Bob says a dollar more and quotes nothing.
- In an even hour Alice tells the newest price of something she bought herself, when the section has one. So the day
  holds tellings of her own acts and of what she saw, whatever the town happens to do.
- With no purchase of hers in the section, Alice buys where food is sold, hungry or not: the daily model buys only when
  hungry, and whether she comes to the café hungry hangs on when she last ate at home.
- Everything else is the daily model's: it eats, buys, works and sleeps, so the rows are of its own life.
"""

from __future__ import annotations

import json
import re
import sys

from lockstep_daily import (
    FOOD_PLACES,
    NOW,
    PLACE,
    _choice,  # pyright: ignore[reportPrivateUsage]
    _first,  # pyright: ignore[reportPrivateUsage]
    _offers,  # pyright: ignore[reportPrivateUsage]
    daily,
)
from lockstep_polite import ME
from milestone_d_cognition import talk_to

from mineworld_cognition.__main__ import main
from mineworld_cognition.backend.model import Completion, CompletionRequest, Usage
from mineworld_cognition.backend.scripted import ScriptedBackend

ALICE = "Alice Moreau"
SECTION = "What I did and know:\n"
PRICE = re.compile(
    r"^Day \d+ \d\d:\d\d: I (?:saw|bought) (?P<what>.+?) for \$(?P<whole>\d+)\.(?P<cents>\d\d)\b"
)


def told(whole: str, cents: str, what: str) -> str:
    return f"The {what} costs ${whole}.{cents}."


def buys(user: str) -> Completion | None:
    """The first purchase offered at a place that sells food."""
    place = PLACE.search(user)
    number = _first(_offers(user), "buy")
    if number is None or place is None or place.group(1) not in FOOD_PLACES:
        return None
    return _choice("attempt", offer=number)


def teller(request: CompletionRequest) -> Completion:
    found = ME.search(request.messages[0].text)
    user = request.messages[1].text if len(request.messages) > 1 else ""
    section = user.split(SECTION, 1)[1].split("\n\n", 1)[0] if SECTION in user else ""
    prices = [(line, match) for line in section.splitlines() if (match := PRICE.match(line))]
    asleep = "I am asleep since" in user
    alice = found is not None and found.group(1) == ALICE
    if alice and not asleep and ": I bought " not in section and (offer := buys(user)):
        return offer
    listener = next(
        (who for who in talk_to(request) if f"end-conversation with {who}" not in user), None
    )
    if listener is None or not prices or found is None or asleep:
        return daily(request)
    now = NOW.search(user)
    if alice and now is not None and int(now.group(1)) % 2 == 0:
        prices = [each for each in prices if ": I bought " in each[0]] or prices
    line, price = prices[0]
    true = told(price["whole"], price["cents"], price["what"])
    false = told(str(int(price["whole"]) + 1), price["cents"], price["what"])
    text = json.dumps(
        {
            "act": "say",
            "to": listener,
            "words": true if alice else false,
            "offer": None,
            "recalls": [
                {"fact": f"{price['what']} ${price['whole']}.{price['cents']}", "quote": line}
            ]
            if alice
            else [],
        }
    )
    return Completion(
        text=text,
        finish="complete",
        usage=Usage(input_tokens=0, output_tokens=len(text) // 4, estimated=True),
    )


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:], scripted=ScriptedBackend(teller)))
