"""`say_in_reach`, the play test's step 10 (#649), against scripted views: a refusal for distance (or the adapter's
`not_offered` for the same walk) re-picks only when someone moved, and is otherwise an offer the dispatch disagrees
with (ARC-34). A `still_speaking` answer (a line takes speaking time, CC-d) is tried again from a fresh view."""

from __future__ import annotations

import asyncio
from typing import Any

import pytest
from test_play_mcp import say_in_reach

TOO_FAR: dict[str, Any] = {"kind": "rejected", "reason": "too_far_away", "system_code": None}
NOT_OFFERED: dict[str, Any] = {"kind": "refused", "code": "not_offered"}
ACCEPTED: dict[str, Any] = {"kind": "accepted", "events": []}


def view(**people: int) -> dict[str, Any]:
    """Alice at x = 0 and each person at the given x; every person is offered `talk`."""
    return {
        "me": {"position": {"x": 0, "y": 0}},
        "here": {
            "people": [{"ref": ref, "position": {"x": x, "y": 0}} for ref, x in people.items()]
        },
    }


def run(
    views: list[dict[str, Any]], answers: list[dict[str, Any]]
) -> tuple[dict[str, Any], list[str]]:
    """Plays `say_in_reach` over the views and the answers in order (the last one repeats); returns its answer
    and whom it spoke to."""
    spoken: list[str] = []

    async def look() -> tuple[dict[str, Any], list[dict[str, Any]]]:
        seen = views.pop(0) if len(views) > 1 else views[0]
        return seen, [{"target": p["ref"], "available": True} for p in seen["here"]["people"]]

    async def say(target: str) -> dict[str, Any]:
        spoken.append(target)
        return {"outcome": answers.pop(0) if len(answers) > 1 else answers[0]}

    return asyncio.run(say_in_reach(look, say, patience=2.0)), spoken


def test_a_listener_who_walked_away_is_re_picked() -> None:
    # E4 offered at 1 m, refused for distance, then seen at 4 m: re-pick, and E5 hears the line.
    answer, spoken = run([view(E4=1000), view(E4=4000), view(E5=900)], [TOO_FAR, ACCEPTED])
    assert answer["outcome"] == ACCEPTED
    assert spoken == ["E4", "E5"]


def test_a_refusal_while_nobody_moved_fails_with_the_offer_and_the_refusal() -> None:
    # E4 still offered from the same place after the refusal: the offer and the dispatch disagree.
    with pytest.raises(AssertionError, match=r"ARC-34.*E4.*too_far_away"):
        run([view(E4=1000)], [TOO_FAR])


def test_the_adapters_not_offered_for_a_listener_who_walked_away_re_picks() -> None:
    # The adapter saw E4 leave first (its newest view no longer offers talk to E4): the same walk, the same re-pick.
    answer, spoken = run([view(E4=1000), view(E4=4000), view(E5=900)], [NOT_OFFERED, ACCEPTED])
    assert answer["outcome"] == ACCEPTED
    assert spoken == ["E4", "E5"]


def test_not_offered_while_nobody_moved_fails_with_the_offer_and_the_refusal() -> None:
    # Refused not_offered although E4 is still offered from the same place: the adapter and the view disagree.
    with pytest.raises(AssertionError, match=r"ARC-34.*E4.*not_offered"):
        run([view(E4=1000)], [NOT_OFFERED])


def test_another_refusal_is_the_answer_and_is_not_retried() -> None:
    # Any other answer (here the adapter refusing for another reason) is returned as it is: one line, one listener.
    other: dict[str, Any] = {"kind": "refused", "code": "busy"}
    answer, spoken = run([view(E4=1000), view(E5=900)], [other, ACCEPTED])
    assert answer["outcome"] == other
    assert spoken == ["E4"]


def test_a_listener_who_started_speaking_is_tried_again_once_offered() -> None:
    # E4 offered at the look, then mid-line by the say (CC-d, ARC-393): `still_speaking`, never an ARC-34 failure;
    # the next fresh view's offer hears the line. Nobody moved, so only the floor explains the first answer.
    still: dict[str, Any] = {"kind": "still_speaking", "speaker": "E4", "until": 25230}
    answer, spoken = run([view(E4=1000), view(E4=1000)], [still, ACCEPTED])
    assert answer["outcome"] == ACCEPTED
    assert spoken == ["E4", "E4"]
