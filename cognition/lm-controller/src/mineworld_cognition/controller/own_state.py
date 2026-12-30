"""What I know about my own state, as the packs of this world say it (`ARC-419`): the lines of the page's `WHERE I AM`.

The packs wrote the sentences; the names in them are filled in from what this seat knows. This module understands none of
them. A sentence about other people is shown while I can talk to one of them: only then can I do anything about it.
"""

from __future__ import annotations

from collections.abc import Collection, Mapping

from mineworld_sdk import own_state
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId

from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import worded


def lines(
    observation: Observation,
    names: NameBook,
    kinds: Mapping[EntityId, str],
    can_talk_to: Collection[EntityId],
) -> tuple[str, ...]:
    return tuple(
        worded.read(line.words, names, kinds).text
        for line in own_state.of(observation)
        if not line.about or not set(line.about).isdisjoint(can_talk_to)
    )
