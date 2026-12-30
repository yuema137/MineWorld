"""The town generator's inputs: the cited data tables and the town spec (pr-large-towns.md §5.3, §6.2 C1).

Every number the generator uses comes from here, and each traces to a source (I-LT-3). A table is refused, by
name, when a source lacks its citation, when an entry names a source the table does not declare, when a source is
still `verify` (an unread figure never feeds a town: it stops, it does not fall back), or when a distribution's
shares do not sum to 1 within 1e-6. The spec's numbers are `{value, source}` pairs held to the same rules.
"""

from __future__ import annotations

import math
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import cast

import yaml

DATA = Path(__file__).resolve().parent / "data"
TABLES = (
    "households",
    "housing",
    "floor-areas",
    "labour",
    "names-given",
    "names-surname",
    "atus-timing",
    "wages",
    "groceries",
)
STATUSES = ("read", "authored", "verify")
SHARE_TOLERANCE = 1e-6
SQUARE_FOOT_MM2 = 92_903.04
"""One international square foot in mm² (0.3048 m)², exact by definition."""

type Node = Mapping[str, object]


class TownRefused(Exception):
    """The generator cannot build this town: `what` names the table, spec field or plan element, `why` says why.

    The CLI prints it and exits 2 with nothing written."""

    def __init__(self, what: str, why: str) -> None:
        self.what = what
        self.why = why
        super().__init__(f"town: {what}: {why}")


def _mapping(node: object, what: str) -> Node:
    if not isinstance(node, Mapping):
        raise TownRefused(what, "is not a mapping")
    return cast(Node, node)


def _check_sources(sources: object, what: str) -> dict[str, Node]:
    declared = _mapping(sources, f"{what}: sources")
    if not declared:
        raise TownRefused(what, "declares no source")
    checked: dict[str, Node] = {}
    for key, entry in declared.items():
        source = _mapping(entry, f"{what}: source {key}")
        for field in ("cite", "url", "status"):
            if not source.get(field):
                raise TownRefused(f"{what}: source {key}", f"has no `{field}`")
        if source["status"] not in STATUSES:
            raise TownRefused(
                f"{what}: source {key}", f"status {source['status']!r} is not one of {STATUSES}"
            )
        if source["status"] == "read" and not source.get("read"):
            raise TownRefused(f"{what}: source {key}", "is `read` but says no `read` date")
        checked[str(key)] = source
    return checked


def _cited_by(entry: Node, sources: Mapping[str, Node], what: str) -> None:
    name = entry.get("source")
    if name not in sources:
        raise TownRefused(what, f"names source {name!r}, which is not declared")
    if sources[str(name)]["status"] == "verify":
        raise TownRefused(
            what, f"its source {name!r} is still `verify`: an unread figure feeds no town"
        )


@dataclass(frozen=True)
class Table:
    """One checked data table: its document, with every entry's source declared and read."""

    name: str
    document: Node

    def distribution(self, key: str) -> dict[str, float]:
        entry = _mapping(
            _mapping(self.document.get("distributions"), f"{self.name}: distributions").get(key),
            key,
        )
        return {str(k): float(cast(float, v)) for k, v in _mapping(entry["prior"], key).items()}

    def value(self, key: str) -> float:
        entry = _mapping(
            _mapping(self.document.get("values"), f"{self.name}: values").get(key), key
        )
        raw = entry.get("value", entry.get("square_feet"))
        return float(cast(float, raw))

    def section(self, key: str) -> Node:
        return _mapping(self.document.get(key), f"{self.name}: {key}")


def check_table(name: str, document: object) -> Table:
    """`document` as a table, or `TownRefused` naming what is wrong with it."""
    doc = _mapping(document, name)
    if doc.get("format") != 1:
        raise TownRefused(name, "is not format 1")
    if doc.get("table") != name:
        raise TownRefused(name, f"says it is table {doc.get('table')!r}")
    sources = _check_sources(doc.get("sources"), name)
    entries = 0
    for group, node in doc.items():
        if group in ("format", "table", "sources"):
            continue
        group_node = _mapping(node, f"{name}: {group}")
        # A group is either one cited entry (`source` at its top) or a mapping of cited entries.
        members = {group: group_node} if "source" in group_node else group_node
        for key, member in members.items():
            entry = _mapping(member, f"{name}: {group}: {key}")
            _cited_by(entry, sources, f"{name}: {group}: {key}")
            entries += 1
            if "prior" in entry:
                shares = [float(cast(float, v)) for v in _mapping(entry["prior"], key).values()]
                if any(share < 0 or share > 1 for share in shares):
                    raise TownRefused(f"{name}: {key}", "has a share outside [0, 1]")
                if not math.isclose(sum(shares), 1.0, abs_tol=SHARE_TOLERANCE):
                    raise TownRefused(
                        f"{name}: {key}", f"shares sum to {sum(shares):.9f}, not 1 ± 1e-6"
                    )
    if entries == 0:
        raise TownRefused(name, "holds no cited entry")
    return Table(name, doc)


def load_tables(directory: Path = DATA) -> dict[str, Table]:
    """Every table the generator reads, checked."""
    tables: dict[str, Table] = {}
    for name in TABLES:
        path = directory / f"{name}.yaml"
        if not path.is_file():
            raise TownRefused(name, f"{path} is missing")
        tables[name] = check_table(name, yaml.safe_load(path.read_text(encoding="utf-8")))
    return tables


@dataclass(frozen=True)
class Spec:
    """A checked town spec: the document, its declared sources, and where it was read from."""

    document: Node
    sources: dict[str, Node]
    path: Path

    def number(self, *path: str) -> int | float:
        """The number at `path`, a `{value, source}` pair whose source is declared and read."""
        node: object = self.document
        for step in path:
            node = _mapping(node, ".".join(path)).get(step)
        entry = _mapping(node, ".".join(path))
        _cited_by(entry, self.sources, "spec: " + ".".join(path))
        value = entry.get("value")
        if not isinstance(value, int | float) or isinstance(value, bool):
            raise TownRefused("spec: " + ".".join(path), f"value {value!r} is not a number")
        return value

    def cited(self, *path: str) -> int:
        """The whole number at `path`, as `number` reads it."""
        value = self.number(*path)
        if not isinstance(value, int):
            raise TownRefused("spec: " + ".".join(path), f"value {value!r} is not a whole number")
        return value

    def get(self, key: str) -> object:
        return self.document.get(key)

    def base(self, repository: Path) -> Path:
        return repository / str(self.document["base"])


def load_spec(path: Path) -> Spec:
    """The spec at `path`, its sources checked; its numbers are checked as they are read (`Spec.cited`)."""
    if not path.is_file():
        raise TownRefused(str(path), "no such spec")
    document = _mapping(yaml.safe_load(path.read_text(encoding="utf-8")), str(path))
    if document.get("format") != 1:
        raise TownRefused(str(path), "is not format 1")
    for field in ("name", "id", "seed", "base", "places", "station"):
        if field not in document:
            raise TownRefused(str(path), f"has no `{field}`")
    return Spec(document, _check_sources(document.get("sources"), str(path)), path)


def square_feet_to_mm2(square_feet: float) -> int:
    return round(square_feet * SQUARE_FOOT_MM2)
