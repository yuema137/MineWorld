"""The view's sit points (pr-s34d S34-d2, SD-d-5, AC-d-10): my place's sit points, who sits where, and which sit point a
`sit` offer is for. Expected values come from the recorded observations' raw JSON (`fixtures/SOURCE.md`), never
from `view.py`: the Social Café café with the wanderer seated, the wanderer's own seated observation, and the
renamed-sit-points variant, whose keys and groups are not the shipped ones.
"""

from __future__ import annotations

import copy
from typing import Any

import pytest
from recorded import Raw, component, decoded, raw

from mineworld_agent.models import InboxCounts, View, json_bytes
from mineworld_agent.refs import RefTable
from mineworld_agent.view import Caps, Moment, Rendered, delta_of, page_of, render, view_of

MOMENT = Moment(at=0, time_scale=1, paused=False, since=None)
INBOX = InboxCounts(unread=0, dropped=0)
SEATED = "social-cafe-seated"
"""The wanderer's own observation, seated."""
WATCHING = "social-cafe-sit-points"
"""The visitor's, in the same café, with the wanderer seated."""
RENAMED = "renamed-sit-points"
"""The visitor's first observation on the renamed-sit-points variant."""
PLACES = (WATCHING, RENAMED, SEATED)


def rendered(value: Raw) -> Rendered:
    return render(decoded(value), RefTable(), 1, True)


def whole(value: Raw, caps: Caps | None = None) -> View:
    return view_of(rendered(value), MOMENT, INBOX, Caps() if caps is None else caps)


def my_place(value: Raw) -> Raw:
    here = value["self_location"]["place"]["entity"]
    found: Raw = next(e for e in value["entities"] if e["id"] == here)
    return found


def written_sit_points(value: Raw) -> list[Raw]:
    points: list[Raw] = component(my_place(value), "sit-points")
    return points


def words_of(point: Raw) -> str:
    group = point.get("group")
    return point["key"] if group is None else str(group).replace("-", " ")


def seated_row(value: Raw, entity_id: str) -> Raw | None:
    person = next(e for e in value["entities"] if e["id"] == entity_id)
    row: Any = component(person, "posture-state")
    return None if row is None else row["seated"]


@pytest.mark.parametrize("name", PLACES)
def test_here_lists_my_places_sit_points_as_disclosed(name: str) -> None:
    value = raw(name)
    view = whole(value)
    points = written_sit_points(value)
    assert points, f"{name} records no sit-points"
    assert [s.point for s in view.here.sit_points] == [p["key"] for p in points]
    for line, point in zip(view.here.sit_points, points, strict=True):
        assert (line.position.x_mm, line.position.y_mm) == (point["at"]["x"], point["at"]["y"])
        assert view.me.place is not None and line.position.place == view.me.place.ref
        assert line.words.text == words_of(point)
        assert line.words.kind == "label"


@pytest.mark.parametrize("name", PLACES)
def test_a_sit_offer_names_the_sit_point_its_payload_names_and_no_other_offer_names_one(
    name: str,
) -> None:
    value = raw(name)
    keys = {p["key"] for p in written_sit_points(value)}
    # Every offer, not one page of them: a view shows the offers that fit its cap.
    for line, affordance in zip(rendered(value).offers, value["affordances"], strict=True):
        if affordance["action_type"] == "sit":
            assert line.sit_point == affordance["payload"]["point"]
            assert line.sit_point in keys
        else:
            assert line.sit_point is None
    assert any(a["action_type"] == "sit" for a in value["affordances"]) == (name != SEATED)


def test_another_persons_sit_point_is_read_from_that_person() -> None:
    value = raw(WATCHING)
    refs = RefTable()
    view = view_of(render(decoded(value), refs, 1, True), MOMENT, INBOX, Caps())
    sitting = [
        e["id"]
        for e in value["entities"]
        if e["entity_type"] == "person" and component(e, "posture-state") is not None
    ]
    assert sitting, "the recorded café shows nobody seated"
    assert view.me.seated is None
    by_ref = {line.ref: line for line in view.here.people}
    words = {p["key"]: words_of(p) for p in written_sit_points(value)}
    for entity_id in sitting:
        row = seated_row(value, entity_id)
        assert row is not None
        line = by_ref[refs.ref(entity_id)]
        assert line.seated is not None
        assert (line.seated.point, line.seated.since) == (row["point"], row["since"])
        assert line.seated.words.text == words[row["point"]]
    for line in view.here.people:
        if line.ref not in {refs.ref(e) for e in sitting}:
            assert line.seated is None


def test_my_own_sit_point_and_my_stand_offer() -> None:
    value = raw(SEATED)
    view = whole(value)
    row = seated_row(value, value["observer"])
    assert row is not None and view.me.seated is not None
    assert (view.me.seated.point, view.me.seated.since) == (row["point"], row["since"])
    assert [o.action_type for o in rendered(value).offers if o.action_type in {"sit", "stand"}] == [
        "stand"
    ]


def test_sit_points_page_at_their_limit_and_every_sit_point_appears_once() -> None:
    value = raw(WATCHING)
    points = [p["key"] for p in written_sit_points(value)]
    caps = Caps(sit_points=2)
    first = whole(value, caps)
    assert [s.point for s in first.here.sit_points] == points[:2]
    shown = [s.point for s in first.here.sit_points]
    pages = [p for p in first.more if p.list == "sit_points"]
    held = rendered(value)
    while pages:
        page = page_of(held, pages[0], MOMENT, INBOX, caps)
        shown += [s.point for s in page.here.sit_points]
        pages = [p for p in page.more if p.list == "sit_points"]
    assert shown == points


def test_a_change_of_sit_points_answers_a_whole_view() -> None:
    value = raw(WATCHING)
    fewer = copy.deepcopy(value)
    place = my_place(fewer)
    for record in place["components"]:
        if record["component_type"] == "sit-points":
            record["payload"] = record["payload"][1:]
    base = rendered(value)
    assert delta_of(base, rendered(copy.deepcopy(value)), MOMENT, INBOX, Caps()) is not None
    assert delta_of(base, rendered(fewer), MOMENT, INBOX, Caps()) is None


def test_shapes_the_view_does_not_know_are_left_out() -> None:
    value = copy.deepcopy(raw(WATCHING))
    for e in value["entities"]:
        for record in e["components"]:
            if record["component_type"] == "posture-state":
                record["payload"] = {"seated": {"point": "Not A Key", "since": 5}}
            if record["component_type"] == "sit-points":
                record["payload"] = [{"key": "fine", "at": {"x": "1"}}, *record["payload"]]
    for affordance in value["affordances"]:
        if affordance["action_type"] == "sit":
            affordance["payload"] = {"point": 7}
    view = whole(value)
    assert all(line.seated is None for line in view.here.people)
    assert [s.point for s in view.here.sit_points] == [
        p["key"] for p in written_sit_points(raw(WATCHING))
    ]
    assert all(line.sit_point is None for line in view.offers)


def test_the_largest_place_pages_under_the_cap_and_lists_every_sit_point_once() -> None:
    # The worst case the cap allows (S34-c3: 512 sit points a place) with a crowd: 512 sit points, one `sit` offer
    # for each, and 30 more people. Every page fits the byte cap, and every sit point and offer appears once.
    value = copy.deepcopy(raw(WATCHING))
    place = my_place(value)
    points = [
        {
            "key": f"hall-bench.{n:03}",
            "group": "hall-bench",
            "at": {"x": 300 + (n % 25) * 1200, "y": 300 + (n // 25) * 1200},
            "facing": 0,
        }
        for n in range(512)
    ]
    for record in place["components"]:
        if record["component_type"] == "sit-points":
            record["payload"] = points
    template = next(a for a in value["affordances"] if a["action_type"] == "sit")
    value["affordances"] = [a for a in value["affordances"] if a["action_type"] != "sit"] + [
        {**copy.deepcopy(template), "payload": {"point": p["key"]}} for p in points
    ]
    person = next(
        e
        for e in value["entities"]
        if e["entity_type"] == "person" and e["id"] != value["observer"]
    )
    for n in range(30):
        extra = copy.deepcopy(person)
        extra["id"] = str(50_000 + n)
        for record in extra["components"]:
            record["entity"] = extra["id"]
        value["entities"].append(extra)
    held = rendered(value)
    first = view_of(held, MOMENT, INBOX, Caps())
    sizes = [json_bytes(first)]
    shown_points = [s.point for s in first.here.sit_points]
    shown_offers = [o.n for o in first.offers]
    pages = [p for p in first.more if p.list in {"sit_points", "offers"}]
    while pages:
        page = pages.pop(0)
        view = page_of(held, page, MOMENT, INBOX, Caps())
        sizes.append(json_bytes(view))
        shown_points += [s.point for s in view.here.sit_points] if page.list == "sit_points" else []
        shown_offers += [o.n for o in view.offers] if page.list == "offers" else []
        pages += [p for p in view.more if p.list == page.list]
    assert max(sizes) <= Caps().max_bytes, max(sizes)
    assert shown_points == [p["key"] for p in points]
    assert shown_offers == list(range(1, len(value["affordances"]) + 1))
    print(
        f"[sit-points] largest place: {len(sizes)} pages, largest {max(sizes)} bytes of {Caps().max_bytes}"
    )
