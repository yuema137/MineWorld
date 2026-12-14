"""Shared reading of extract.py's facts.tsv(.gz) for the content and voting analyses (codebook-talk.md).

Fact rows: (id, at, kind, payload dict). The spoke text, when kept, is payload["text"].
"""
import gzip
from collections import defaultdict

BEGIN, DAY = 25200, 86400


def load(path):
    opener = gzip.open if path.endswith(".gz") else open
    out = []
    with opener(path, "rt", encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split("\t")
            if len(parts) < 5:
                continue
            head, sep, text = parts[4].partition("|text=")
            if not sep and parts[4].startswith("text="):
                head, text, sep = "", parts[4][len("text="):], "y"
            payload = dict(item.split("=", 1) for item in head.split("|") if "=" in item)
            if sep:
                payload["text"] = text
            out.append((int(parts[0]), int(parts[1]), parts[2], payload))
    out.sort()
    return out


def names(people_tsv):
    table = {}
    with open(people_tsv, encoding="utf-8") as handle:
        for line in handle:
            pid, _, name = line.rstrip("\n").partition("\t")
            table[pid] = name
    return table


def day_of(at):
    return (at - BEGIN) // DAY


def clock(at):
    seconds = (at - BEGIN) % DAY + BEGIN % DAY
    return f"day {day_of(at)} {seconds // 3600 % 24:02d}:{seconds // 60 % 60:02d}"


class Ties:
    """The speaker's relation level toward each counterpart over time (became-acquainted, relationship-changed)."""

    def __init__(self):
        self.level = {}

    def see(self, kind, p):
        if kind == "became-acquainted":
            self.level.setdefault((p["person"], p["counterpart"]), "acquaintance")
        elif kind == "relationship-changed":
            self.level[(p["person"], p["counterpart"])] = p["to"]

    def of(self, person, counterpart):
        return self.level.get((person, counterpart), "stranger")


class Places:
    """Where each person is, from person-entered-place."""

    def __init__(self):
        self.where = {}

    def see(self, kind, p):
        if kind == "person-entered-place":
            self.where[p["person"]] = p["place"]

    def with_(self, person):
        here = self.where.get(person)
        return [o for o, pl in self.where.items() if pl == here and o != person] if here else []


def conversations(facts):
    """Spoke rows grouped by conversation: key (pair, start id) -> list of fact rows, by conversation-started."""
    current, groups = {}, defaultdict(list)
    for fid, at, kind, p in facts:
        if kind == "conversation-started":
            pair = frozenset((p["speaker"], p["listener"]))
            current[pair] = (pair, fid)
        elif kind == "spoke":
            pair = frozenset((p.get("speaker"), p.get("listener")))
            key = current.setdefault(pair, (pair, fid))
            groups[key].append((fid, at, kind, p))
        elif kind == "conversation-ended":
            current.pop(frozenset((p["speaker"], p["listener"])), None)
    return groups
