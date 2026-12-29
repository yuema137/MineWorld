# Implementation plan: what a person reads about themself, and about sleepers

**DRAFT. No code may be written from it before [the design](pr-what-i-have-and-who-sleeps.md) is frozen.** It is written now, so that a yes can be built the same day.
It adds no requirement. Where it needs something the design does not say, §1 says so.
**Read against:** #1087 at `800da6497` (it words the facts B needs) and `main` at `b28b263d8`. Line numbers are left out on purpose: names are searched for, not counted.

## 1. What the reading of the code changes in the design

These go into the commit that carries the freeze header, together with notes N1 to N5 of the PR text.

| | Finding | Proposed for the freeze |
| --- | --- | --- |
| P1 | **B is almost done by #1087.** "I had Coffee (black).", "I fell asleep at The Flats.", "I woke after 8 hours of sleep." and, for a sleeper who was spoken to, "Somebody spoke to me and I woke after 8 hours of sleep." are there | B keeps only one line: what I am eating or drinking now. The waking line of N4 is met by #1087's sentence. Nothing is added for it |
| P2 | Perception drops every record whose type no enabled system declares (`observe.rs`, `disclosed`). So a pack cannot give an undeclared sentence through `discloses`, and a declared one breaks old saves (#1067) | One new default method on `PerceptionProvider`, as `ARC-417` did for places (§2). It serves A, B and C. It is a public contract, so it gets a decision record of its own |
| P3 | The reader writes money without a comma between thousands | The line reads "My money: $24996.50.", as every other amount on the page does. Changing the reader would change other lines |
| P4 | A sentence of a pack holds at most 280 bytes, and one that is longer is refused, not cut | `inventory` lists whole entries while they fit, at most 8, then "and 3 other kinds" |
| P5 | One lockstep step carries at most 5 requests: one scheduled act and two tries of two halves. A held sleep would be a sixth (T-8 of the frozen design) | A scheduled act that is due in the same step goes first, and the held sleep lapses. The limit and T-8 stay as they are |
| P6 | A lockstep person is shown the world at fixed steps, not at the second a line ends | "The first moment I am shown the world" is the first step at or after that second. So in a run the sleep can start up to one step later. It is the rule the design already has |

## 2. The seam that A, B and C share

`systems/presence/src/own_state.rs` (new, about 120 lines), beside `uses.rs`:

```rust
/// One sentence a pack says to a person about their own state.
pub struct OwnLine { words: Wording, by: Voucher }
impl OwnLine {
    pub fn state<C: Component>(words: Wording) -> Self;   // told while C's owner is enabled
    pub fn act<A: Action>(words: Wording) -> Self;        // told while A's provider is enabled
}
// PerceptionProvider, default: nothing
fn own_state(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnLine>;
```

- `Voucher` moves out of `uses.rs` and is used by both; its behaviour does not change.
- `observe.rs` asks for it only for the observer, where it already asks for `place_uses`. The record is `own-state`: a list of `{by, words}`. **It is not declared, not stored, and never given about anybody else.** At most 8 lines, in the order the world composed the packs. With no line there is no record.
- `Wording` is the contract that worded facts already use, so names, item kinds and amounts are typed and no reader learns what money is.
- Reader: `sdk/python/src/mineworld_sdk/own_state.py` (new), as `place_uses.py`: an entry it does not understand is skipped.
- Documents: `docs/MODULE_SPEC.md` and `docs/CORE_CONCEPTS.md` where they describe `ARC-417`, a new `docs/decisions/ARC-….md` and its line in `INDEX.md`. The number is taken on the day.

`rule`, `motivated` and `drive` seats, outside agents and both clients receive the record and read nothing from it.

## 3. PR 1: A with B

Base: `main` after #1087, #992, #1062 and #1110. The last two touch the same two Python files.

| File | Change |
| --- | --- |
| `systems/presence/src/{own_state,uses,interaction,observe,lib}.rs` | §2 |
| `systems/inventory/src/with_me.rs` (new), `system.rs` | `own_state`: "With me: {0}, 2 × {1}, {2} (1 of 3 portions left)." from `Holdings` and `OpenedUnits`, ordered by the kind's name, then by id. "With me: nothing." for a person who holds nothing. Given to persons only. Vouched by `Holdings` |
| `systems/economy/src/money.rs` (new), `system.rs` | `own_state`: "My money: {0}." from the person's `Wallet`, as an amount in the world's unit. No wallet, no line. Vouched by `Wallet` |
| `systems/consumption/src/meal.rs`, `system.rs` | `own_state`: "I am eating {0}." or "I am drinking {0}." while the `meal` process runs (`meal_of`). It names the kinds of this meal once each. The verb is that of the last thing taken. Vouched by the action `eat`, because a meal has no component |
| `…/controller/own_state.py` (new) | Reads the lines and turns them into text with the existing `worded.read` |
| `…/controller/situation.py` | One field `own_state`, left out of the log when empty. `opened` stays, so that old logs and worlds without the record read as before |
| `…/controller/prompt.py` | The lines stand where "Food I have started" stands, before the sleep line. "Food I have started" is printed only when `inventory` gives no line |

`Situation` and `prompt.py` are already large, so they get a field and one call; everything else is in the new module.

| Test | Must catch |
| --- | --- |
| `systems/presence/tests/own_state.rs`: told to myself, to nobody else; a disabled pack's line is gone; no line, no record | the record joined for everybody present; the voucher not asked |
| the same file: the type is in no declaration | the type declared, as in #1067's first build |
| `systems/inventory/tests/with_me.rs`: nothing; a started food; 9 kinds; long names; the order | food sorted first; an entry cut in half; the ninth kind lost without "other kinds" |
| `systems/economy/tests/money_line.rs`: the wallet's own amount, also after a purchase | the household's or the employer's money |
| `systems/consumption/tests/meal.rs`: the line lasts as long as the meal; two things, one meal; then #1087's memory line, once | the line kept after the end; a second memory line |
| `worldpack/tests/own_state.rs`: Market Town; and the committed old saves (`own_will`, `conversation_and_presence`) open and resume | a declared record |
| `sdk/python/tests/test_own_state.py`; `cognition/lm-controller/tests/test_own_state.py`: the page's lines; without the packs the page is today's, byte for byte | "Food I have started" printed beside "With me" |
| `rule-controller`, `motivated` and `drive`: the same decisions with and without the record (N3) | a rule that reads it |

Regenerated: the observation fixtures under `tests/fixtures/observations/`, by their own script, and the prompt goldens. The diff may hold these lines only, and is read before it is committed.

## 4. PR 2: C

Base: PR 1.

| File | Change |
| --- | --- |
| `systems/sleep/src/interactions.rs` | `talk_wakes_here(read, place)`: `woken_by_talk` read with `Roles::new()`, so for nobody in particular. `system.rs` keeps reading it for the sleeper when somebody is woken: what happens does not change |
| `systems/sleep/src/{wording,system}.rs` | `own_state`: "Talking to somebody asleep wakes them." for a person who is awake and stands at a place where the rule is on. Vouched by `Asleep` |
| `…/controller/own_state.py` | The line vouched by `asleep` is kept apart. It is shown only when somebody on "I can talk to" is asleep |
| `…/controller/situation.py`, `prompt.py` | "(asleep)" after a name on "I can talk to" is written by the page. `talk_to` keeps the plain names, so the answer's schema and the check stay the same |
| `…/controller/validate.py`, `parts.py` | "Vera Lindgren (asleep)" is accepted as "Vera Lindgren", unless somebody really has that whole name |

| Test | Must catch |
| --- | --- |
| `systems/sleep/tests/perception.rs`: told at a place where the rule is on; not where it is off (the hostel of `tests/support`); not to a sleeper | the rule of the world told in place of that of the place |
| the same: **a setting for one person changes no page of anybody else** | the rule read for the sleeper |
| `test_own_state.py`: once with three sleepers; none when the sleeper is out of reach; the mark on both lists; both forms of the name wake her | the sentence shown with no sleeper; the name with the mark refused |
| without `sleep` the page is today's, byte for byte; the old saves open | |

## 5. PR 3: D

Base: `main` after #1085 (the same files of the Controller). It needs neither PR 1 nor PR 2, so it can be built beside them.

**The held sleep** is a small record in a new module, `…/controller/bedtime.py`. It has no clock, no store and no connection of its own:

```python
class HeldSleep(CognitionModel):
    minutes: int | None      # None: `sleep-until`, taken from the newest offer
    until: int               # the instant my line ends
    place: EntityIdField     # where I was when I decided
    decided_at: int
    wanted: str              # for the page, should it lapse
    why: ...                 # my reason, when reasons are kept

def due(held, observation) -> Wait | Send | Lapsed(reason)
```

| File | Change |
| --- | --- |
| `bedtime.py` (new) | The record; `due`; `acted(request)`, which ends the hold when any other request of mine is accepted; the sentence for a hold that lapsed |
| `parts.py` | The refusal "I cannot lie down to sleep while I am still speaking." goes. When the words were accepted and my own `speaking` record says until when, the act half closes as `held`. Words refused or dropped: the sleep is sent at once, as today. `ended()` needs no new row: accepted words are `acted` |
| `consult.py` | `PartEnd` gains `held`; `ConsultDeps` gains `hold_sleep`. The decision record keeps that the sleep was held, and a line of the log says later what became of it, so no row is rewritten |
| `seat.py` (hosted) | One task beside `_scheduled`: at each observation it asks `due` and sends under the submit lock. `_considered` calls `acted`. The record is kept in the seat's memory home, in the table and under the lock that `reason_keeper` uses |
| `lockstep.py` | The same question at the start of a step, after the scheduled act and before the triggers. `SeatState` gains `bedtime`, left out when empty. After a scheduled act in the same step the hold lapses (P5) |

**What becomes of it in each case:**

| Case | Result |
| --- | --- |
| The other says "good night" and I choose nothing | I sleep |
| I speak again, or do something else, and the world accepts it | It lapses. The page says why |
| I am moved to another place | It lapses |
| The sleep is no longer offered then | It lapses |
| The budget is used up | I sleep: this needs no model |
| The connection is lost before it is sent | It waits for the first observation of the next connection, and `due` decides there |
| The connection is lost after it was sent | It is not sent again. The next observation shows whether I sleep |
| The seat is handed to its fallback | It lapses: somebody else acts for me now |
| The process is stopped and started again | It goes on from the memory home, or in a run from the state file. A run that steps an instant again sends the same request once, by the journal |

| Test | Must catch |
| --- | --- |
| `test_bedtime.py` (new): each row above for `due`, as a table | "at or after" read as "after"; the place not compared |
| `test_words_and_act.py`, `test_nobody_lies_down_while_they_speak` rewritten: words, then one sleep, no second question to the model; both forms, `sleep` and `sleep-until`. This is T-13 | the sleep sent at once; asked again as today |
| T-6, the same file: a sleep that carries the number of its own offer is still accepted, now with words | |
| `test_words_and_act_seats.py`, hosted: "good night" and nothing chosen; I act; I am moved; the connection lost before and after; a restart. Lockstep: the first step after the line; killed while it is held; a scheduled act in the same step | the hold kept in memory only; sent twice after a restart; six requests in one step |
| `test_words_and_act_run.py`: a real world of two people, both say "good night" and lie down | |
| The nine answers of the day that failed, with a scripted model: nine sleep, once each | |

The design's sentence in `pr-da-words-and-act.md` D-DA-1, T-6 and T-13 are amended by a dated note in the freeze commit, not in this PR.

## 6. Checks of every PR

- The free check on the 990 stored pages (design §3) after PR 1 and again after PR 2. Its script is `evidence/what-i-have/pages.py`, written with PR 1. "Old" is a build with #1087 and without the PR.
- The stored observations hold no `own-state`, so the script takes the lines from a world restored at that instant, not from a copy of the rule in Python. **If a page's world cannot be restored, the page is counted as not checked, never as passed.**
- Every fault in the tables is planted once, seen to fail, and taken out.
- `cargo fmt`, `clippy -D warnings` and the tests of the packs touched; `ruff`, and `pyright` over the whole package; the Controller's whole suite on the final head.
- All of it merges after the last paid run, and before "words and act" is used in the next experiment.

## 7. What each answer changes

| Answer | Then |
| --- | --- |
| Q-1 no | PR 1 shrinks to §2, and only if Q-2 is yes. Otherwise it is not built |
| Q-2 no | PR 2 is not built |
| Q-3 no | PR 3 is not built, and the next experiment runs with "good night" and sleep failing together, 9 of 9 on the day that was read |
| Q-4 no | Nothing in the code changes. The free checks stay |
| Q-5 | Not part of any PR |

PR 1 and PR 3 can start at once and side by side. PR 2 follows PR 1. The first commit after the yes is the freeze commit: §1 of this plan, N1 to N5, and the header.
