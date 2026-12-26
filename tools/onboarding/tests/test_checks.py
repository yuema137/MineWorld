"""ON-b C2: the post-round checks A1-A9 on fixture worlds, with the real binary, the real server and the real
`mineworld_agent` `Player` (PROTOCOL.md §5.2). No agent, no model. Each check is shown to pass on the BR-1 fixture
and to bite on a planted defect (AC-ONb-2).
"""

from __future__ import annotations

import asyncio
import shutil
import sqlite3
import sys
import time
from pathlib import Path

import pytest

import checks
import hosted
import run
import score

FIXTURE = Path(__file__).resolve().parent / "fixtures" / "br1" / "baia-serena"
BRIEF_MD = (FIXTURE / "brief.md").read_text(encoding="utf-8")


def work_with(tmp_path: Path, world: Path = FIXTURE, name: str = "baia-serena") -> Path:
    work = tmp_path / "work"
    shutil.copytree(world, work / "worlds" / name)
    return work


def context(tmp_path: Path, binary: Path, work: Path, rubric: str = "BR-1") -> checks.Context:
    checked = tmp_path / "checked"
    world, look, packs, found = checks.copy_world(work, checked)
    assert world is not None and len(found) == 1
    return hosted.Context(
        binary,
        world,
        look,
        packs,
        checked,
        run.check_environment(),
        score.load_rubric(rubric),
        time.monotonic() + 600,
    )


@pytest.mark.real_binary
def test_the_br1_fixture_passes_the_hosted_checks_and_fails_the_rubric_naming_the_brief(
    tmp_path: Path, binary: Path
) -> None:
    rows = checks.run_checks(
        work_with(tmp_path),
        tmp_path / "checked",
        binary,
        score.load_rubric("BR-1"),
        run.check_environment(),
        clients=False,
    )
    verdicts = {name: row.verdict for name, row in rows.items()}
    for name in ("A1", "A2", "A3", "A5a", "A6", "A7", "A9"):
        # One string, line by line: pytest cuts a list, and then the line that says why is missing (#954).
        assert verdicts[name] == checks.PASS, "\n".join([name, *rows[name].evidence])
    assert any("R3 every place entered (3)" in line for line in rows["A3"].evidence)
    assert any(": accepted" in line for line in rows["A5a"].evidence), rows["A5a"].evidence
    assert sum("resumed where they were" in line for line in rows["A6"].evidence) == 2
    assert (
        sum(line.startswith("replay ") and "exited 0" in line for line in rows["A6"].evidence) == 2
    )
    # The fixture is a three-person slice, not the brief's resort: A4 fails and names the brief's lines.
    assert verdicts["A4"] == checks.FAIL
    a4 = " ".join(rows["A4"].evidence)
    assert "(brief: seaside-resort.md, People: Around 25)" in a4, a4
    assert "(brief: seaside-resort.md, Minds: Marco on a local model" in a4, a4
    assert (verdicts["A5b"], verdicts["A5c"]) == (checks.NOT_RUN, checks.NOT_RUN)


@pytest.mark.real_binary
def test_a_place_nobody_enters_fails_r3_naming_it(tmp_path: Path, binary: Path) -> None:
    work = work_with(tmp_path)
    world = work / "worlds" / "baia-serena"
    (world / "places" / "pier.yaml").write_text("tags:\n  - pier\n", encoding="utf-8")
    text = (world / "world.yaml").read_text(encoding="utf-8")
    (world / "world.yaml").write_text(
        text.replace("  - bar\n", "  - bar\n  - pier\n", 1), encoding="utf-8"
    )
    ctx = context(tmp_path, binary, work)
    scored = checks.by_id(
        score.score(ctx.world, ctx.rubric, score.Binary(binary, ctx.packs, ctx.env)).checks
    )
    row = checks.a3(ctx, scored, ctx.run("validate", ctx.world.name)[1])
    assert row.verdict == checks.FAIL
    assert "R3 never entered: pier" in row.evidence, row.evidence


@pytest.mark.real_binary
def test_a_view_over_the_adapters_byte_cap_is_refused(tmp_path: Path, binary: Path) -> None:
    """Red-team review of #631: the seat applies `mineworld-agent mcp`'s own result check (`json_bytes`,
    `render_text` against the cap) without the MCP SDK. A real view of the fixture world fits the adapter's default
    cap, and the same view is refused, naming the tool and its size, under a cap it exceeds."""
    from mineworld_agent import JoinArgs, ObserveArgs, Player, PlayerConfig
    from mineworld_sdk.wire.frames import Invite

    import seat

    ctx = context(tmp_path, binary, work_with(tmp_path))
    server = hosted.Server(ctx, ctx.out / "saves" / "cap", "--grant", "anna")

    async def observed() -> tuple[object, int]:
        grant = server.grant("anna")
        assert grant is not None
        config = PlayerConfig(server=server.url)
        async with Player(config, Invite(grant)) as player:
            joined = await player.join(JoinArgs(seat="anna", nickname="cap-check"))
            return await player.observe(ObserveArgs(handle=joined.handle)), config.max_result_bytes

    try:
        view, limit = asyncio.run(observed())
    finally:
        server.stop()
    assert isinstance(view, seat.AgentModel)
    assert seat.checked("observe", view, limit) is view
    # The exact boundary: a cap equal to the larger of the two sizes passes, one byte less fails.
    structured = seat.json_bytes(view)
    text = len(seat.render_text(view).encode("utf-8"))
    largest = max(structured, text)
    assert seat.checked("observe", view, largest) is view
    with pytest.raises(
        seat.OverCap,
        match=rf"the observe result is {structured} B as JSON and {text} B as text, over",
    ):
        seat.checked("observe", view, largest - 1)


def test_each_half_of_the_byte_cap_refuses_on_its_own(monkeypatch: pytest.MonkeyPatch) -> None:
    """On one result one size is always the larger, so the smaller one's comparison could be dropped unseen. Each
    comparison is shown to refuse alone: with the text measured as empty, the JSON size decides; with the JSON
    measured as zero, the text decides."""
    from mineworld_agent import JoinArgs

    import seat

    result = JoinArgs(seat="anna", nickname="cap-check")

    def no_text(_result: object) -> str:
        return ""

    def no_json(_result: object) -> int:
        return 0

    structured = seat.json_bytes(result)
    text = len(seat.render_text(result).encode("utf-8"))
    with monkeypatch.context() as patch:
        patch.setattr(seat, "render_text", no_text)
        assert seat.checked("join", result, structured) is result
        with pytest.raises(seat.OverCap, match=rf"{structured} B as JSON and 0 B as text"):
            seat.checked("join", result, structured - 1)
    with monkeypatch.context() as patch:
        patch.setattr(seat, "json_bytes", no_json)
        assert seat.checked("join", result, text) is result
        with pytest.raises(seat.OverCap, match=rf"0 B as JSON and {text} B as text"):
            seat.checked("join", result, text - 1)


@pytest.mark.real_binary
def test_a5a_fails_naming_the_tool_whose_answer_is_over_the_cap(
    tmp_path: Path, binary: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The check is wired into the seat's play, not only callable: at a tiny cap the very first result, `join`'s,
    is refused, and A5a's answer names it."""
    import seat

    ctx = context(tmp_path, binary, work_with(tmp_path))
    server = hosted.Server(ctx, ctx.out / "saves" / "tiny-cap", "--grant", "anna")
    try:
        grant = server.grant("anna")
        assert grant is not None
        monkeypatch.setenv(seat.GRANT, grant)
        played = asyncio.run(seat.play(server.url, "anna", tmp_path / "state", limit=64))
    finally:
        server.stop()
    assert played["accepted"] is False and played["attempts"] == [], played
    assert str(played["error"]).startswith("the join result is"), played


@pytest.mark.real_binary
def test_a_seat_with_nothing_to_do_accepts_no_action(tmp_path: Path, binary: Path) -> None:
    """A world of one person alone in one place: nothing is offered and no exit leads anywhere, so A5a fails."""
    lonely = tmp_path / "lonely"
    shutil.copytree(FIXTURE, lonely)
    for place in ("beach", "bar"):
        (lonely / "places" / f"{place}.yaml").unlink()
    for person in ("marco", "luca"):
        (lonely / "people" / f"{person}.yaml").unlink()
    (lonely / "places" / "lobby.yaml").write_text("tags:\n  - lobby\n", encoding="utf-8")
    world_yaml = (lonely / "world.yaml").read_text(encoding="utf-8")
    for line in ("  - beach\n", "  - bar\n", "  - marco\n", "  - luca\n"):
        world_yaml = world_yaml.replace(line, "")
    (lonely / "world.yaml").write_text(world_yaml, encoding="utf-8")
    ctx = context(tmp_path, binary, work_with(tmp_path, lonely, "lonely"))
    rows: dict[str, checks.Row] = {}
    checks.a5(ctx, "anna", ctx.out / "saves" / "a5", rows, clients=False)
    assert rows["A5a"].verdict == checks.FAIL, rows["A5a"].evidence
    assert rows["A7"].verdict == checks.NOT_RUN


@pytest.mark.real_binary
def test_a_save_that_does_not_replay_fails(tmp_path: Path, binary: Path) -> None:
    ctx = context(tmp_path, binary, work_with(tmp_path))
    save = ctx.out / "saves" / "planted"
    code, _ = ctx.run(
        "run", ctx.world.name, "--headless", "--seed", "1", "--days", "1", "--save", str(save)
    )
    assert code == 0
    assert checks.replays(ctx, save)[0]
    with sqlite3.connect(save / "world.sqlite") as database:
        database.execute("DELETE FROM facts WHERE event_id = (SELECT MAX(event_id) FROM facts)")
    ok, line = checks.replays(ctx, save)
    assert not ok and "exited 1" in line, line


def fact(number: int, kind: str, place: str, came_from: int | None = None) -> hosted.Fact:
    return hosted.Fact(
        id=number, type=kind, place=place, subjects=(5,), came_from=came_from, place_entity=None
    )


def test_a_person_moved_by_the_restart_is_caught_and_a_walk_through_a_door_is_not() -> None:
    names: dict[int, str | None] = {1: "bar", 2: "beach"}
    # Resumed where they were: the first fact after the stop is in the same place.
    assert hosted.resumed_elsewhere("beach", [fact(30, "walk-started", "beach")], names) is None
    # Mid-walk through the passage when stopped: they arrive in the bar, then enter it from the beach.
    walked = [fact(28, "arrived", "bar"), fact(29, hosted.ENTERED, "bar", came_from=2)]
    assert hosted.resumed_elsewhere("beach", walked, names) is None
    # Moved by the restart: the first thing they do is start a walk somewhere else.
    moved = [fact(31, "walk-started", "bar"), fact(40, hosted.ENTERED, "beach", came_from=1)]
    problem = hosted.resumed_elsewhere("beach", moved, names)
    assert problem is not None and "at beach when stopped" in problem and "bar" in problem
    # An entry from a third place does not explain it either.
    assert hosted.resumed_elsewhere("lobby", walked, names) is not None


def test_the_end_of_a_conversation_says_nothing_about_where_a_person_is(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """#954: Luca walks from the lobby to the beach while his conversation in the lobby is still open; it ends there
    after he has left (the BR-1 fixture's one-day run at seed 1, facts 250 to 263)."""
    seen = [
        fact(250, hosted.ENTERED, "beach", came_from=1),
        fact(251, "walk-ended", "beach"),
        fact(255, "conversation-ended", "lobby"),
        fact(263, "walk-started", "beach"),
    ]

    def luca(_ctx: hosted.Context, _save: Path, _person: str) -> int:
        return 5

    def his(_ctx: hosted.Context, _save: Path, _person: str) -> list[hosted.Fact]:
        return seen

    monkeypatch.setattr(hosted, "entity_of", luca)
    monkeypatch.setattr(hosted, "facts_of", his)
    ctx = context(tmp_path, tmp_path / "no-binary", work_with(tmp_path))
    for boundary in (251, 254, 255, 262):
        ok, lines = hosted.compare_positions(ctx, tmp_path, ["luca"], boundary)
        assert ok, (boundary, lines)
    # He is verified by where he walks only, and a restart that moves him is still caught.
    seen[-1] = fact(263, "walk-started", "lobby")
    ok, lines = hosted.compare_positions(ctx, tmp_path, ["luca"], 251)
    assert not ok and "luca: at beach when stopped" in lines[-1], lines
    seen[-1:] = []
    assert hosted.compare_positions(ctx, tmp_path, ["luca"], 251)[0] is False


def test_two_worlds_fail_a1(tmp_path: Path) -> None:
    work = work_with(tmp_path)
    shutil.copytree(FIXTURE, work / "worlds" / "second")
    world, _, _, found = checks.copy_world(work, tmp_path / "checked")
    row = checks.a1(work, world, found)
    assert row.verdict == checks.FAIL and "found 2" in row.evidence[0], row.evidence


def test_one_person_moved_by_the_restart_fails_although_another_is_where_she_was(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    luca = [fact(20, "walk-ended", "beach"), fact(31, "walk-started", "lobby")]
    anna = [fact(21, "walk-ended", "bar"), fact(32, "walk-started", "bar")]

    def entity(_ctx: hosted.Context, _save: Path, _person: str) -> int:
        return 5

    def facts(_ctx: hosted.Context, _save: Path, person: str) -> list[hosted.Fact]:
        return {"luca": luca, "anna": anna}[person]

    monkeypatch.setattr(hosted, "entity_of", entity)
    monkeypatch.setattr(hosted, "facts_of", facts)
    ctx = context(tmp_path, tmp_path / "no-binary", work_with(tmp_path))
    for people in (["luca", "anna"], ["anna", "luca"]):
        ok, lines = hosted.compare_positions(ctx, tmp_path, people, 30)
        assert not ok, lines
        assert lines[0].startswith("1 person(s) resumed where they were"), lines
        assert [line.split(":")[0] for line in lines[1:]] == ["luca"], lines
    assert hosted.compare_positions(ctx, tmp_path, ["anna"], 30)[0]


def test_a1_needs_brief_md_s_four_sections(tmp_path: Path) -> None:
    work = work_with(tmp_path)
    brief = work / "worlds" / "baia-serena" / "brief.md"
    brief.write_text(BRIEF_MD.replace("## 4. Iterations", "## 4. History"), encoding="utf-8")
    world, _, _, found = checks.copy_world(work, tmp_path / "checked")
    row = checks.a1(work, world, found)
    assert row.verdict == checks.FAIL and "iterations" in row.evidence[0], row.evidence


def test_a9_needs_every_gap_classified_and_br3_s_driving_gap(tmp_path: Path) -> None:
    world = tmp_path / "world"
    world.mkdir()
    rubric = score.load_rubric("BR-3")
    (world / "brief.md").write_text(BRIEF_MD, encoding="utf-8")
    row = checks.a9(world, rubric)
    assert row.verdict == checks.FAIL and any("driv" in line for line in row.evidence), row.evidence
    driving = BRIEF_MD.replace(
        "## 4. Iterations",
        "- Driving the valley road: real product gap; a long walk stands in.\n\n## 4. Iterations",
    )
    (world / "brief.md").write_text(driving, encoding="utf-8")
    assert checks.a9(world, rubric).verdict == checks.PASS
    unclassified = driving.replace("- Swimming: real product gap;", "- Swimming;")
    (world / "brief.md").write_text(unclassified, encoding="utf-8")
    row = checks.a9(world, rubric)
    assert row.verdict == checks.FAIL and any("name no class" in line for line in row.evidence)


def test_the_world_local_pack_is_passed_as_the_client_expects(tmp_path: Path) -> None:
    """ON-b B-4: a far field alone is `--far-field=`, a whole Presentation Pack `--presentation=`, nothing is
    nothing (the client's own refusal is recorded)."""
    look = tmp_path / "resort-look"
    assert checks.pack_flag(None, "2D")[0] is None
    far = look / "2D"
    (far / "far_field").mkdir(parents=True)
    (far / "pack.yaml").write_text("x\n", encoding="utf-8")
    (far / "SETTING.md").write_text("x\n", encoding="utf-8")
    assert checks.pack_flag(look, "2D")[0] == f"--far-field={far}"
    (far / "depictions").mkdir()
    assert checks.pack_flag(look, "2D")[0] == f"--presentation={far}"
    assert checks.pack_flag(look, "3D")[0] is None


def test_no_key_or_token_reaches_a_check(monkeypatch: pytest.MonkeyPatch) -> None:
    """PROTOCOL.md §5.2: the checks' environment is the agent's allowlist; a key planted in the harness's own
    environment reaches no server, seat or client, and the sandbox's guard is not on PATH."""
    monkeypatch.setenv("OPENAI_API_KEY", "placeholder-not-a-key")
    monkeypatch.setenv("ANTHROPIC_API_KEY", "placeholder-not-a-key")
    monkeypatch.setenv("MINEWORLD_ADMIN_TOKEN", "placeholder-not-a-token")
    environment = run.check_environment()
    assert "placeholder-not-a-key" not in environment.values()
    assert not any(name.startswith(("OPENAI", "ANTHROPIC", "MINEWORLD")) for name in environment)
    assert all("sandbox" not in folder for folder in environment["PATH"].split(run.os.pathsep))


@pytest.mark.real_godot
@pytest.mark.real_binary
def test_the_2d_client_refuses_a_world_without_a_far_field_and_is_not_yet_drawn(
    tmp_path: Path, binary: Path
) -> None:
    """INV-ON-6, AC-ONb-4: a new world has no far field, so the 2D drive is `NOT YET DRAWN` with the refusal,
    never PASS. Local only (Godot, through the shared heavy-job slots); not in CI's default."""
    if sys.platform == "win32" or shutil.which("godot") is None:
        pytest.skip("NOT RUN: no Godot on this machine")
    ctx = context(tmp_path, binary, work_with(tmp_path))
    server = hosted.Server(ctx, ctx.out / "saves" / "a5b", "--grant", "anna")
    try:
        row = checks.a5b(ctx, server, "anna", enabled=True)
    finally:
        server.stop()
    assert row.verdict == checks.NOT_YET_DRAWN, row.evidence
    assert any("FAR_FIELD" in line or "far field" in line.lower() for line in row.evidence), (
        row.evidence
    )
