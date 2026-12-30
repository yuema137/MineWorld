# systems/conversation/

**`mineworld-conversation`** — speaking to somebody, and remembering that they spoke to you.

```text
owns        ConversationHistory   who spoke to this person, when, and about what
            Speaking              this person's line is still being said, until when: the floor
runs        conversation          a Process: one conversation, from its first line to its closing
provides    talk                  one person speaks to another, in reach of being heard
            end-conversation      one of a talking pair takes leave, perhaps with a last line
emits       conversation-started  the first exchange after a silence
            spoke                 every exchange
            conversation-ended    first and last line, how many, and how it ended
subscribes  spoke                 so the history above is a projection of the event log
depends on  presence              because space is that pack's state, not this one's
```

## Alice's memory is a projection, and must stay one

`ConversationHistory` is the whole of what a person remembers in MVP-0: a bounded list, written in
one place only — while reducing this pack's own `spoke` fact. That is enough for *"somebody spoke to
me three minutes ago about X"*, which is exactly what [`../../docs/MVP.md`](../../docs/MVP.md) §9.2
asks for, and it is deliberately not a cognition architecture.

Because it is a reduction of the log rather than a cache kept alongside it, a world replayed from
its events remembers the same conversations. Episodic memory, summarization and forgetting are a
later step built on that property; they are not a larger number in this file.

A controller reads it through the observation it is given, never from the world: this pack discloses
a person's history **in that person's own observation and nowhere else**. So Alice's controller
learns that somebody spoke to her, a player learns what Alice said to them out of their own history,
and neither can read a stranger's memory — because there is no request that asks for one.

## A line takes speaking time

Each line — `talk`, or a farewell with words — lasts `max(1 s, ceil(units ÷ rate))` in world time: words at 193 a
minute, Han characters at 228, kana morae at 345, from measured conversational speech. The line is heard as it begins;
`spoke` carries `until`, when it ends. Until then its speaker holds the floor: a further line by them, or to them, is
refused `Busy`, and observers see `speaking { until }`. Silence is measured from a line's end. The rule and its
sources: [`docs/decisions/ARC-393.md`](../../docs/decisions/ARC-393.md).

## Distance is checked, and not by arithmetic written here

`talk` declares a `SpatialRequirement` — the same place, within three metres, of somebody available
— and the contract layer's single `SpatialRequirement::evaluate` is what decides it. There is no
distance comparison anywhere in this crate, which is what makes the affordance a client is shown and
the answer the server gives the *same* answer. A test pins that agreement; mutating either path
turns it red.

The positions come from `Presence`, which this pack reads and can never write. Hence the declared
dependency: a world with conversation and no presence is refused when it is composed, naming what is
missing, rather than failing later as a `talk` that cannot find anybody.

```sh
cargo test -p mineworld-conversation        # the two packs in one world, AC-2, and a conversation's end
cargo doc -p mineworld-conversation --open  # the crate docs are the reference
```

[`tests/conversation_and_presence.rs`](tests/conversation_and_presence.rs) is the integration
checkpoint: a talk accepted and remembered, the same talk refused `TooFarAway` with nothing written,
and two worlds that differ by one boolean — in one of which there is no talking at all, and which is
not broken.

## Its section of the World's Interaction List

A world may say who talks to whom, how far a voice carries, how much a listener keeps, and what a
line means for history, in `configure/conversation.yaml` (listed in `world.yaml`'s `configure:`), for
everyone, for a class of speaker or listener, or in one place:

```yaml
rules:
  - { action: talk, actor: noble, target: commoner, effect: forbid }
parameters:
  - { gap: 600, range: 3000, remembered: 32 }
  - { actor: guard, range: 6000 }     # a class from configure/classes.yaml
consequences:
  - { fact: spoke, biography: on }                 # lines are not biographical unless a world says so
  - { fact: spoke, actor: servant, biography: off }
  - { fact: spoke, audience: participants }        # nobody overhears
  - { fact: spoke, target: servant, remember: off }
regions:
  library: { rules: [ { action: talk, effect: forbid } ] }
```

Roles: `actor` is the speaker, `target` the listener, `place` where the speaker is.

| Parameter | Unit | Default | Bound |
| --- | --- | --- | --- |
| `gap` | seconds of silence before a new conversation | 300 | 1 … 86 400 |
| `range` | millimetres a voice reaches | 3 000 | 1 … 100 000 |
| `remembered` | entries a listener's history keeps | 32 | 1 … 64 |
| `forget_after_days` | days a listener keeps a line; 0 = for ever | 0 | 0 … 3 650 |
| `longest_minutes` | world minutes until the world closes a conversation; 0 = never | 0 | 0 … 1 440 |
| `part_after_length` | whether a length closing parts the pair | false | false … true |

`forget_after_days` is about the listener, so it may be scoped by `target` only: an entry with
`actor:` or `place:`, or a region, that sets it is refused at load. A line older than that many days
is dropped from the history the next time the listener hears something, and is never disclosed after
it has aged out, even before then. A conversation continues only within `gap` (at most one day), so
aging out never changes who is in a conversation.

| Fact | Audience (default → narrowest) | Biography (compiled) |
| --- | --- | --- |
| `spoke` | place → participants | configurable (off) |
| `conversation-started` | participants | configurable (off) |
| `conversation-ended` | participants | configurable (off) |

A conversation has an end, and the pack records it as `conversation-ended { speaker, listener,
first_line_at, last_line_at, lines, how, unanswered? }`, so a reader of history sees how long they talked and how it
ended without knowing the rules. It survives a save and restart mid-conversation.

| `how` | When |
| --- | --- |
| `silence` | the two have been silent for longer than `gap` — the ordinary end |
| `farewell { by }` | one of them took leave with `end-conversation` |
| `length` | it ran `longest_minutes`, where a world sets that backstop (none does by default) |
| `departed { by, walked_out }` | one of them went to another place; `walked_out` if while being spoken to, or without having said a word |
| `begun-anew` | a line the start rule began anew (`remember: off`, below) |

`unanswered { speaker, addressee, line }` is there only when a silence ended it and the one spoken to, awake, had never said a word.

A farewell, a departure, and a length closing where `part_after_length` is set, **part** the pair: a `talk`
between them is refused `conversation-closed`, and offered refused for the same reason, until `gap`
has passed; then a line starts a new conversation. `end-conversation` is offered complete to each
party of a running conversation and is never forbidden by the list. Real conversations end through a
closing, not by stopping, and most end without a "bye"; the length closing is only an
anti-degeneracy backstop. The reasoning and sources are
[`../../docs/decisions/ARC-390.md`](../../docs/decisions/ARC-390.md); the rule is
[`../../docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4.2.

A forbidden `talk` is refused `PermissionDenied`, and the affordance shows it unavailable for that
reason, before distance is judged. The knob `remember: off` means the listener's history keeps
nothing of that line; the fact is still recorded, still perceived by its audience and still counted
by `relationships`. Because a conversation continues only while one of the two remembers the
other, repeated lines in one direction to a listener who keeps nothing each start a new
conversation (ending the one before); a reply keeps it going. `remember` governs only this pack's in-world history, never a
mind's memory. Biography is decided per fact, not per reader: a servant's line switched off leaves
the listener's biography too. The schema is [`../../docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md)
§4.2.
