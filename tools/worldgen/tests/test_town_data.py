"""The town generator's tables and spec: every number cited, and refused by name otherwise (pr-large-towns.md C1)."""

from __future__ import annotations

import copy
import os
import subprocess
import sys
from pathlib import Path
from typing import Any, cast

import pytest
import yaml

from conftest import REPOSITORY
from town_data import DATA, TABLES, TownRefused, check_table, load_spec, load_tables

SPEC = REPOSITORY / "worlds" / "_specs" / "larkfield.yaml"


def _table(name: str) -> dict[str, Any]:
    return yaml.safe_load((DATA / f"{name}.yaml").read_text(encoding="utf-8"))


def test_every_checked_in_table_loads_with_its_sources() -> None:
    tables = load_tables()
    assert sorted(tables) == sorted(TABLES)
    shares = tables["households"].distribution("adults-per-household")
    assert set(shares) == {"1", "2", "3", "4"}
    assert tables["labour"].value("employment-population-ratio") == pytest.approx(0.601)


def test_a_table_with_a_source_lacking_its_citation_is_refused() -> None:
    document = _table("housing")
    del document["sources"]["acs-2024-1y-sd"]["cite"]
    with pytest.raises(TownRefused, match="has no `cite`"):
        check_table("housing", document)


def test_a_read_source_without_a_read_date_is_refused() -> None:
    document = _table("labour")
    del document["sources"]["bls-atus-2024"]["read"]
    with pytest.raises(TownRefused, match="says no `read` date"):
        check_table("labour", document)


def test_an_unread_source_blocks_the_table_rather_than_falling_back() -> None:
    document = _table("floor-areas")
    document["sources"]["eia-recs-2024-hc10-1"]["status"] = "verify"
    with pytest.raises(TownRefused, match="still `verify`"):
        check_table("floor-areas", document)


def test_an_entry_naming_an_undeclared_source_is_refused() -> None:
    document = _table("households")
    document["values"]["mean-adults-per-household"]["source"] = "hearsay"
    with pytest.raises(TownRefused, match="'hearsay', which is not declared"):
        check_table("households", document)


def test_shares_that_do_not_sum_to_one_are_refused() -> None:
    document = _table("housing")
    prior = document["distributions"]["structure"]["prior"]
    prior["flat"] += 2e-6
    with pytest.raises(TownRefused, match="not 1 ± 1e-6"):
        check_table("housing", document)
    prior["flat"] -= 1e-6  # 1e-6 over: within the tolerance
    check_table("housing", copy.deepcopy(document))


def test_a_spec_number_whose_source_is_undeclared_is_refused_when_read() -> None:
    spec = load_spec(SPEC)
    assert spec.cited("geometry", "lot", "width_mm") == 15240
    cast(dict[str, Any], spec.document)["geometry"]["lot"]["width_mm"]["source"] = "guess"
    with pytest.raises(TownRefused, match="'guess', which is not declared"):
        spec.cited("geometry", "lot", "width_mm")


@pytest.mark.skipif(
    "TOWN_SOURCES" not in os.environ, reason="needs the raw sources (TOWN_SOURCES=DIR)"
)
def test_derive_reproduces_the_checked_in_tables_from_the_raw_sources() -> None:
    sources = Path(os.environ["TOWN_SOURCES"])
    command = [sys.executable, str(DATA / "derive.py"), "--sources", str(sources), "--check"]
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    assert done.returncode == 0, done.stderr


def test_derive_refuses_a_raw_file_that_is_not_the_recorded_bytes(tmp_path: Path) -> None:
    (tmp_path / "asecpub25csv.zip").write_bytes(b"not the CPS file")
    command = [sys.executable, str(DATA / "derive.py"), "--sources", str(tmp_path), "--check"]
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    assert done.returncode == 2
    assert "is not the recorded" in done.stderr
