"""Every committed cassette survives a load and a re-serialization byte for byte (pr-haiku-backend.md HB-a C1b).

`Usage` gained `cache_read_tokens` and `cache_write_tokens` (D-H-11, Q8). They are left out of a serialized entry
when 0, so no cassette written before them, and no entry from a backend that reports no cache, changes by a byte.
The file list and each file's sha256 were frozen from main at the implementation base `e4c93825b`, before the
`Usage` change: a cassette edited since fails the hash first, and a serialization change fails the line compare
(M14: a new field written when 0 changes every line).
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path
from typing import cast

import pytest

from mineworld_cognition.record import CASSETTE_KIND, Cassette

PACKAGE = Path(__file__).resolve().parent.parent
REPOSITORY = PACKAGE.parent.parent
CASSETTES = "cognition/lm-controller/tests/cassettes"
EVIDENCE = ".structured-coding/plans/mvp0/dialogue-memory-evidence"

FROZEN: dict[str, str] = {
    f"{CASSETTES}/example.jsonl": "4cd71d6e0a7a0ec1c3c310851b75ecf22f861274cc57d8bd23ace516de21b9eb",
    f"{CASSETTES}/lm-summarise.jsonl": "39c01773bdb6c1ccbe077b0514113bc5309aaea6153e2a5926c14221ac057411",
    # Re-recorded by #819 (CC-b, its prompt change) with main's recorder, which has no cache fields: re-frozen at
    # #819's bytes (02c2ab161), still written before the `Usage` change.
    f"{CASSETTES}/milestone_d.jsonl": "cb4b1f34ca5666ca6b6b7862852760b06f21cb8be19d869fb39c163758ed3a4f",
    f"{CASSETTES}/price-reporter.jsonl": "2d5f3c9b51779a1488d0fe0d7031ee624888ba07b39f9d2ac5a005ef5e70eeb1",
    f"{EVIDENCE}/live-gate-20261128-b/cassette-1.jsonl": "415ede53270d1f7e5df26790c337c28034437618859f592a435690e32f7fb5eb",
    f"{EVIDENCE}/live-gate-20261128-b/cassette-2.jsonl": "e529c3bfbbe9b567affa574f13d7a16c91ef775ed19478076e7c5c0fa34271b4",
    f"{EVIDENCE}/live-gate-20261128/cassette-1.jsonl": "9e789a94305f25ef7cb9e41163951a3986047af725e5cd38a4edc3a787a2f8bd",
    f"{EVIDENCE}/live-gate-20261128/cassette-2.jsonl": "047e601c3c3d7a55299a29d9d82a7815440ec396f3ae8fde8bf2ca7527a87208",
    f"{EVIDENCE}/live-gate-20261129-d/cassette-1.jsonl": "0774cea6385d3a67b357fd7ed165dcd3dc940a3af467551ba8caf0298b4062ae",
    f"{EVIDENCE}/live-gate-20261129-d/cassette-2.jsonl": "6905f2a42153447a36210ca81387325207d28d2168ae8bf2b01d1600b48115af",
    f"{EVIDENCE}/live-gate-20261129-e/cassette-1.jsonl": "f7aaf39a5bbbb3b86620fb81e6d211aae053a722c5528a10b070b2d2b4528d56",
    f"{EVIDENCE}/live-gate-20261129-e/cassette-2.jsonl": "f408938ba2ba74a4c54d7d9a79c92a7ee19734182a4f8c9b3bdbbc462525dbe3",
    f"{EVIDENCE}/live-gate-20261129/cassette-1.jsonl": "700181af4d4066fd062337109caf3737d666d996e34d3ddbe57e8d7a20ba1068",
    f"{EVIDENCE}/live-gate-20261129/cassette-2.jsonl": "5071be3ff29e639ae0be662a8934c756103c2dd2f8f702f7420af7eccf0d389d",
    f"{EVIDENCE}/live-gate-20261130-f/cassette-1.jsonl": "ed6ddaaa0697909c51f7025bd471128beb5cd2d64d30a08f8bf3a17c37349e33",
    f"{EVIDENCE}/live-gate-20261130-f/cassette-2.jsonl": "68009face93bdfdf89c9f1aa4f2ce9925da5118b0b314e1ab96c05a329a7822d",
    f"{EVIDENCE}/live-gate-20261130-g/cassette-1.jsonl": "fe00832318ec70c0706d611b7b29d4880c2913a66ed0f643f8edce103376d8bd",
    f"{EVIDENCE}/live-gate-20261130-g/cassette-2.jsonl": "c87db2ce6e9c46416fdaf558395fb8fdb386346ec986646eaba0d074a27c0558",
    f"{EVIDENCE}/live-gate-20261130-h/cassette-1.jsonl": "de672bc066732a4b238f83b05114df68642ac9852399f8e345300242f8a5d25a",
    f"{EVIDENCE}/live-gate-20261130-h/cassette-2.jsonl": "047e601c3c3d7a55299a29d9d82a7815440ec396f3ae8fde8bf2ca7527a87208",
    f"{EVIDENCE}/live-gate-20261130-i/cassette-1.jsonl": "aa7de6135992b6aac97d34b995b8e25b1602aac030b86ce9da598345d853e9ab",
    f"{EVIDENCE}/live-gate-20261130-i/cassette-2.jsonl": "c6b0f1ff4ca9b75924a51a9c184efef34d83bae84c26a868c3595600b252f4ef",
    f"{EVIDENCE}/live-gate-20261130-j/cassette-1.jsonl": "215862cab3ac261d6102f4e6e1981af37787ca1c12449265a24783c2d3abf523",
    f"{EVIDENCE}/live-gate-20261130-j/cassette-2.jsonl": "738665a14edb72b9ee17c8f50fc942c71f0d61ed09942730a1334468180f7cf0",
    f"{EVIDENCE}/live-gate-20261206-b2-luna/cassette-1.jsonl": "595c7a02917afefe6a39d38324b69a05cb0b9bd2de80859acac104a9e972c33d",
    f"{EVIDENCE}/live-gate-20261206-b2-luna/cassette-2.jsonl": "b1f2480416a2ca16f3d29b3c0e45880d8e8f3e10a7caacb2033d2b42870ee93f",
    f"{EVIDENCE}/live-gate-20261206-b2-qwen/cassette-1.jsonl": "6ef621d9801ca804edab173fbd5ce2872768d2b3d0da338284baa805d1e7abfb",
    f"{EVIDENCE}/live-gate-20261206-b2-qwen/cassette-2.jsonl": "047e601c3c3d7a55299a29d9d82a7815440ec396f3ae8fde8bf2ca7527a87208",
    f"{EVIDENCE}/live-gate-20261206-luna/cassette-1.jsonl": "126a4d9cbb57c38309cf08f14a617f2a257bf3da34f28e5821ce07615853224e",
    f"{EVIDENCE}/live-gate-20261206-luna/cassette-2.jsonl": "72032d7b2e614ccbbf054a68853dc0fb8d700a149c4cb438e514667f090cc4f9",
    f"{EVIDENCE}/live-gate-20261207-b2-luna-2/cassette-1.jsonl": "9cb9b82e95ea16524358603b863bc6ceb0ecbb9b7ac1f52525bec20124d2b42e",
    f"{EVIDENCE}/live-gate-20261207-b2-luna-2/cassette-2.jsonl": "723ec065e1e6697bde1ef289a3ec38b55105812e837b63e3d5d3cd413bbfcda5",
    f"{EVIDENCE}/live-gate-20261207-b2-luna/cassette-1.jsonl": "a0e9af829842ec7fc0799468c122688aad612daca3c1af9ce121da17bb7a366c",
    f"{EVIDENCE}/live-gate-20261207-b2-luna/cassette-2.jsonl": "560df11b97ed49dad62b41a3afbe545b1868857db53c009a45f1b206af70d31b",
    f"{EVIDENCE}/live-gate-20261207-b2-qwen/cassette-1.jsonl": "308387d0ba360e4eb5db25ce0d0576eb53155a288b690c60b159f3251b003927",
    f"{EVIDENCE}/live-gate-20261207-b2-qwen/cassette-2.jsonl": "2f23c1a1b86b7278acedca5d2f066736803bda51a3b2874aff803e34947431bd",
    f"{EVIDENCE}/luna-session-20261208-n3/calls.jsonl": "7614ce909a959c1d26e4774611e406e029967095ea2dc22c811b24621d2218e1",
}  # fmt: skip

# Where committed cassettes live: the package's own and every plan's evidence. A file there is a cassette when its
# header line says so, whatever its name (a session's `calls.jsonl` as much as a gate's `cassette-1.jsonl`).
ROOTS = (CASSETTES, ".structured-coding/plans")


def _is_cassette(path: Path) -> bool:
    with path.open("rb") as handle:
        first = handle.readline()
    try:
        header: object = json.loads(first)
    except ValueError:
        return False
    return (
        isinstance(header, dict)
        and cast("dict[str, object]", header).get("cassette") == CASSETTE_KIND
    )


def _committed_cassettes() -> list[Path]:
    return sorted(
        path
        for root in ROOTS
        for path in (REPOSITORY / root).rglob("*.jsonl")
        if _is_cassette(path)
    )


def _reserializes(path: Path, data: bytes) -> None:
    lines = data.decode("utf-8").split("\n")
    assert lines.pop() == ""  # LF-terminated
    entries = Cassette.load(path).entries
    assert len(entries) == len(lines) - 1  # one header line, then one entry per line
    for number, (line, entry) in enumerate(zip(lines[1:], entries, strict=True), start=2):
        written = json.dumps(entry.model_dump(mode="json"), sort_keys=True, ensure_ascii=False)
        assert written == line, f"{path.name}, line {number}"


@pytest.mark.parametrize("relative", sorted(FROZEN))
def test_a_frozen_cassette_reserializes_byte_for_byte(relative: str) -> None:
    data = (REPOSITORY / relative).read_bytes()
    assert hashlib.sha256(data).hexdigest() == FROZEN[relative], "the frozen cassette changed"
    _reserializes(REPOSITORY / relative, data)


def test_a_cassette_committed_after_the_freeze_reserializes_too() -> None:
    # Later evidence (a new live gate's cassettes) has no frozen hash, but must round-trip the same way. Listing it
    # by hand would make every evidence-adding PR edit this test, so it is found by its header line, not listed.
    found = _committed_cassettes()
    assert {path.relative_to(REPOSITORY).as_posix() for path in found} >= set(FROZEN), (
        "the scan misses a cassette"
    )
    later = [path for path in found if path.relative_to(REPOSITORY).as_posix() not in FROZEN]
    for path in later:
        _reserializes(path, path.read_bytes())
