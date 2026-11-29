"""The one locale selection rule (`ARC-129`, `ARC-363`).

The Python twin of `mineworld_authoring`'s `Locale::matching` and `clients/protocol/mineworld/locale.gd`; all
three are held to `authoring/tests/fixtures/locale-selection.json`. English is a locale like any other here:
text whose declarations are English (attributes) decides that before asking.
"""

from __future__ import annotations

from collections.abc import Iterable

__all__ = ["matching"]


def matching(wanted: str, offered: Iterable[str]) -> str | None:
    """The offered locale a reader wanting `wanted` reads: `wanted` when offered; else the one offered locale
    with the same language, when exactly one has it; else `None`, the caller's default. `zh-Hans` is read as
    `zh_Hans`."""
    locale = wanted.replace("-", "_")
    if not locale:
        return None
    candidates = list(offered)
    if locale in candidates:
        return locale
    language = locale.split("_")[0]
    same = [candidate for candidate in candidates if candidate.split("_")[0] == language]
    return same[0] if len(same) == 1 else None
