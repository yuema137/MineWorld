"""The names in a line: people and places of the world, and names nobody in it bears (`pr-spoken-claims.md` §4.2).

A strange name is found where it is first said, by the same rule that refuses one at run time (`said.invented_names`):
against what the speaker was shown, or, for a speaker without a log (a player, an outside agent, a person run by rules),
against the names the world itself uses. From then on it is looked for in every line, whoever says it, since a listener
who was told it has it in their own prompt, until the world gives it to somebody or something.

As at run time, a name with one word in it that its speaker was shown, or that the world uses when the speaker has no
log, counts as partly known and is not listed.
"""

from __future__ import annotations

from collections.abc import Sequence

from mineworld_cognition.controller.log import DecisionRecord
from mineworld_cognition.controller.said import invented_names, unknown_words
from mineworld_cognition.inspect.claims.lines import find_name, names_said
from mineworld_cognition.inspect.claims.owned import World
from mineworld_cognition.inspect.claims.shown import Sources
from mineworld_cognition.inspect.claims.values import Value


class Names:
    def __init__(self, world: World, decisions: Sequence[DecisionRecord]) -> None:
        self._world = world
        languages = {record.input.locale for record in decisions}
        self._language = languages.pop() if len(languages) == 1 else None
        """What a speaker without a log is taken to speak: the language of every log there is. With none, or with
        several, their strange names are not looked for."""
        self._forms: dict[str, str] = {}
        """Each way a strange name is written → the name as it was first said."""

    def of(self, words: str, sources: Sources | None) -> tuple[Value, ...]:
        """Every name in a line, once each."""
        people, places = [*self._world.people.values()], [*self._world.places.values()]
        known = names_said(words, people, places)
        if sources is None:
            shown, language = self._world.names_text(), self._language
        else:
            shown, language = sources.everything(), sources.language
        for run in () if language is None else invented_names(words, shown, language):
            if run not in {value.words for value in known}:
                self._learn(run)
        found: dict[str, Value] = {}
        # What the world itself uses is not strange, whatever its speaker was shown: "Croissant" is an item.
        names = self._world.names_text()
        for form, name in self._forms.items():
            start = find_name(words, form)
            if start is not None and unknown_words(form, names):
                found.setdefault(name, Value("name", 0, form, start, name))
        return (*known, *found.values())

    def _learn(self, run: str) -> None:
        """The whole name, and each word of it."""
        name = self._forms.get(run, run)
        for form in (run, *run.split()):
            self._forms.setdefault(form, name)
