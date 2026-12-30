# Implementation plan: what a person reads about themself, and about sleepers

**[The design](pr-what-i-have-and-who-sleeps.md) is frozen since 2026-12-29.** r3 of this plan takes in its §1a (G-1 to G-6) and names acts by property.
It adds no requirement. Where it needs something the design does not say, §1 says so. **r2** takes in the review of r1 (F1 to F4 and five smaller points).
**Read against:** #1087 at `800da6497` (it words the facts B needs) and `main` at `b28b263d8`. Line numbers are left out on purpose: names are searched for, not counted.

## 1. What the reading of the code changes in the design

These are part of the freeze, together with notes N1 to N5 of the PR text.

| | Finding | Proposed for the freeze |
| --- | --- | --- |
| P1 | **B is almost done by #1087.** "I had Coffee (black).", "I fell asleep at The Flats.", "I woke after 8 hours of sleep." and, for a sleeper who was spoken to, "Somebody spoke to me and I woke after 8 hours of sleep." are there | B keeps only one line: what I am eating or drinking now. The waking line of N4 is met by #1087's sentence. Nothing is added for it |
| P2 | Perception drops every record whose type no enabled system declares (`observe.rs`, `disclosed`). So a pack cannot give an undeclared sentence through `discloses`, and a declared one breaks old saves (#1067) | One new default method on `PerceptionProvider`, as `ARC-417` did for places (§2). It serves A, B and C. It is a public contract, so it gets a decision record of its own |
| P3 | The reader writes money without a comma between thousands | The line reads "My money: $24996.50.", as every other amount on the page does. Changing the reader would change other lines |
| P4 | A sentence of a pack holds at most 280 bytes, and one that is longer is refused, not cut | `inventory` lists whole entries while they fit **together with the ending** "and 3 other kinds". The bytes are counted with the names filled in, so that the line is one line for its reader too |
| P5 | One lockstep step carries at most 5 requests: one scheduled act and two tries of two halves. A held act would be a sixth (T-8 of the frozen design) | A scheduled act that is **sent** in the same step goes first, and the held act lapses, whether the world accepts that act or refuses it. The hosted seat follows the same rule: an act of the schedule that is sent at that moment ends the hold. The limit and T-8 stay as they are |
| P6 | A lockstep person is shown the world at fixed steps, not at the second a line ends | "The first moment I am shown the world" is the first step at or after that second. So in a run the act can start up to one step later. It is the rule the design already has |
| P7 | A step reads the world once, at its start. Somebody who lies down in it would still count as awake, and could be asked and speak in their sleep | **A step in which a held act was accepted asks the model nothing more**, whatever the act: the page of that step is out of date. What waits is kept or dropped at the next step, by the newest observation |
| P8 | A hosted seat has no journal | The hold is taken out of the memory home **before** the act is sent. A stop between the two costs one act, and never sends it twice |
| P9 | After a long loss of the connection, a sleep of 8 hours decided in the evening could begin at noon | The hold lapses when more than `held_act_minutes` of world time have passed since the line ended: a setting in `[controller]`, default 10, from 1 to 120. In a run the first step after the line always counts, however late it comes, or with long steps nobody would ever lie down. The default is ours. The page then says so |

## 2. The seam that A, B and C share

`systems/presence/src/own_state.rs` (new, about 120 lines), beside `uses.rs`:

```rust
/// One sentence a pack says to a person about their own state.
pub struct OwnLine { words: Wording, by: Voucher, about: Vec<EntityId> }
impl OwnLine {
    pub fn state<C: Component>(words: Wording) -> Self;   // told while C's owner is enabled
    pub fn act<A: Action>(words: Wording) -> Self;        // told while A's provider is enabled
    pub fn about(self, people: impl IntoIterator<Item = EntityId>) -> Self; // empty: about me alone
}
// PerceptionProvider, default: nothing
fn own_state(&self, world: &WorldRead<'_>, person: EntityId) -> Vec<OwnLine>;
```

- `Voucher` moves out of `uses.rs` and is used by both; its behaviour does not change.
- `observe.rs` asks for it only for the observer, where it already asks for `place_uses`. The record is `own-state`: a list of `{by, words}`, with `about`, left out when empty: the people the sentence is about (§4). Perception drops everybody from `about` whom the observer does not perceive, and the line with them when nobody is left. **It is not declared, not stored, and never given about anybody else.** At most `OWN_LINES` = 16 lines, in the order the world composed the packs: a named bound against a faulty pack, as `DISCLOSED_PLACES` is, not a choice of a world. With no line there is no record.
- `Wording` is the contract that worded facts already use, so names, item kinds and amounts are typed and no reader learns what money is.
- Reader: `sdk/python/src/mineworld_sdk/own_state.py` (new), as `place_uses.py`: an entry it does not understand is skipped.
- Documents: `docs/MODULE_SPEC.md` and `docs/CORE_CONCEPTS.md` where they describe `ARC-417`, a new `docs/decisions/ARC-….md` and its line in `INDEX.md`. The number is taken on the day.

`rule`, `motivated` and `drive` seats, outside agents and both clients receive the record and read nothing from it.

## 3. PR 1: A with B

Base: `main` with #1087, #992 and #1062. It does not wait for #1110.

| File | Change |
| --- | --- |
| `systems/presence/src/{own_state,uses,interaction,observe,lib}.rs` | §2 |
| `systems/inventory/src/with_me.rs` (new), `system.rs` | `own_state`: "With me: {0}, 2 × {1}, {2} (1 of 3 portions left)." Of a kind with one unit started and others whole: "3 × {0} (one of them with 1 of 3 portions left)", so that nobody reads all as started. The line comes from `Holdings` and `OpenedUnits`, ordered by the kind's name, then by id. "With me: nothing." for a person who holds nothing. Given to persons only. Vouched by `Holdings` |
| `systems/economy/src/money.rs` (new), `system.rs` | `own_state`: "My money: {0}." from the person's `Wallet`, as an amount in the world's unit. No wallet, no line. Vouched by `Wallet` |
| `systems/consumption/src/meal.rs`, `system.rs` | `own_state`: "I am eating {0}." or "I am drinking {0}." while the `meal` process runs (`meal_of`). **It names only the last thing taken**, with the verb of that thing: one meal can hold bread and coffee, and what came before is already remembered. Vouched by the action `eat`, because a meal has no component |
| `…/controller/own_state.py` (new) | Reads the lines and turns them into text with the existing `worded.read`. A line with `about` is shown when one of these people is on "I can talk to"; a line without it always. It knows no pack |
| `…/controller/situation.py` | One field `own_state`, left out of the log when empty. `opened` stays in the record of a decision, so that old logs can be read |
| `…/controller/prompt.py` | The lines stand where "Food I have started" stands, before the sleep line. "Food I have started" is no longer printed: the same pack now says it in "With me" |

`Situation` and `prompt.py` are already large, so they get a field and one call; everything else is in the new module.

| Test | Must catch |
| --- | --- |
| `systems/presence/tests/own_state.rs`: told to myself, to nobody else; a disabled pack's line is gone; no line, no record | the record joined for everybody present; the voucher not asked |
| the same file: the type is in no declaration | the type declared, as in #1067's first build |
| `systems/inventory/tests/with_me.rs`: nothing; a started food, alone and beside whole ones; more kinds than fit; long names; the order | food sorted first; an entry cut in half; the last kinds lost without "other kinds" |
| `systems/economy/tests/money_line.rs`: the wallet's own amount, also after a purchase | the household's or the employer's money |
| `systems/consumption/tests/meal.rs`: the line lasts as long as the meal; bread and then coffee in one meal: "I am drinking Coffee."; then #1087's memory lines, one for each | the line kept after the end; a second memory line; "I am drinking Bread" |
| `worldpack/tests/own_state.rs`: Market Town, and a small world written in the test, with other people, items and unit of money; and the committed old saves (`own_will`, `conversation_and_presence`) open and resume | a declared record |
| `sdk/python/tests/test_own_state.py`; `cognition/lm-controller/tests/test_own_state.py`: the page's lines; without the packs the page is today's, byte for byte | "Food I have started" printed beside "With me"; a pack's name read in the Controller: a line of a pack that exists only in the test is shown alike |
| `rule-controller`, `motivated` and `drive`: the same decisions with and without the record (N3) | a rule that reads it |

Regenerated: the observation fixtures under `tests/fixtures/observations/`, by their own script, and the prompt goldens. The diff may hold these lines only, and is read before it is committed.

## 4. PR 2: C

Base: PR 1.

| File | Change |
| --- | --- |
| `systems/sleep/src/interactions.rs` | `talk_wakes_here(read, place)`: `woken_by_talk` read with `Roles::new()`, so for nobody in particular. `system.rs` keeps reading it for the sleeper when somebody is woken: what happens does not change |
| `systems/sleep/src/{wording,system}.rs` | `own_state`: "Talking to somebody asleep wakes them." for a person who is awake and stands at a place where the rule is on and somebody else sleeps, `about` these sleepers. Vouched by `Asleep` |
| `…/controller/situation.py`, `prompt.py` | "(asleep)" after a name on "I can talk to" is written by the page (to be taken out: proposed on 2026-12-30, design §4a). `talk_to` keeps the plain names, so the answer's schema and the check stay the same |
| `…/controller/validate.py`, `parts.py` | "Vera Lindgren (asleep)" is accepted as "Vera Lindgren", unless somebody really has that whole name |

| Test | Must catch |
| --- | --- |
| `systems/sleep/tests/perception.rs`: told at a place where the rule is on; not where it is off (the hostel of `tests/support`); not to a sleeper | the rule of the world told in place of that of the place |
| the same: **a setting for one person changes no page of anybody else** | the rule read for the sleeper |
| `test_own_state.py`: another sentence of `sleep`, about nobody, is shown as any line; once with three sleepers; none when the sleeper is out of reach; the mark on "People here" only (as approved, on both lists; design §4a); both forms of the name wake her | the sentence shown with no sleeper; the name with the mark refused |
| without `sleep` the page is today's, byte for byte; the old saves open | |
| a small world of its own, where a place of another name turns `woken_by_talk` off | the rule told by a place's name; the default told in place of the world's value |

## 5. PR 3: D

Base: `main` with #1085. It needs neither PR 1 nor PR 2, so it can be built beside them.

**Two properties of an act, and where the Controller gets them.** Its code names no act.

| Property | Comes from | Read by the Controller |
| --- | --- | --- |
| **It ends the talk** (G-2): whoever does it is no longer in the conversation | The setting `acts_after_words` in `[controller]`. The default is in `controller/defaults.toml`, a data file of the package: `walk-to`, `sleep`, `sleep-until`. A list that is given replaces the default whole | In place of `MOVED_ON_ACTS`: such an act waits until the words are settled, and what was held for an earlier line is stale after it |
| **It cannot be done while I speak** (G-1) | The world's own answer: the act was open when I decided, is sent once after my words, and is answered `busy` before my line has ended. The offers cannot tell it: the observation in hand may still be the one from before my words, and in lockstep it always is | The act is held, whether or not it is in the setting |

**When my line ends** is read from the `until` of my own `spoke` fact, which the answer to the words brings, never from the `speaking` record. So a held act costs one refused request. The limit of T-8 stays: that request is one of the act's own tries, and no further try of the step follows it.

An act refused `busy` for another reason at that moment, for example because I am already seated or in an activity, is held as well. It is then sent once at the end of my line and answered by the world. That is rare, and costs a few seconds and no model call.

**A wrong entry in the setting is never silent.** What is not a well-formed kind of act, an empty entry or one given twice stops the start with an error that names it. Whether a pack of this world has the kind, the Controller cannot know: an observation shows only what is offered to me now. So for each kind a configuration names itself:

- the summary of a run and the state of a hosted seat list the kinds that were never offered: "`acts_after_words` names `moor`; the world never offered it". An act may be offered at one place only, so a warning at the start would come in nearly every run and is left out.

The default kinds are not warned about, since a world without `sleep` is a sound world.

**The held act** is a small record in a new module, `…/controller/held_act.py`. It has no clock, no store and no connection of its own:

```python
class HeldAct(CognitionModel):
    action_type: ActionTypeId
    target: EntityId | None
    payload: ... | None      # None: taken from the newest offer of this kind and target
    until: int               # the instant my line ends
    place: EntityIdField     # where I was when I decided
    decided_at: int
    wanted: str              # for the page, should it lapse
    why: ...                 # my reason, when reasons are kept

def due(held, observation, most_s) -> Wait | Send | Lapsed(reason)
```

| File | Change |
| --- | --- |
| `held_act.py` (new) | The record; `due`; `acted(request)`, which ends the hold when any other request of mine is accepted; the sentence for a hold that lapsed |
| `parts.py` | The refusal "I cannot lie down to sleep while I am still speaking." goes. When the words were accepted and the world answers the act with `busy` before the `until` of my `spoke` fact, the act half closes as `held`. `_Half.unmet` leaves `held` out: the next page must not say that something did not happen while it still waits. It is told once, when the hold lapses. Words refused or dropped: the act is sent at once, as today. `SLEEPS` goes. `ended()` needs no new row: accepted words are `acted` |
| `consult.py` | `PartEnd` gains `held`; `ConsultDeps` gains `hold_act`. The decision record keeps that the act was held, and a line of the log says later what became of it, so no row is rewritten |
| `seat.py` (hosted) | One task beside `_scheduled`: at each observation it asks `due` and sends under the submit lock. `_considered` calls `acted`. The record is kept in the seat's memory home, in the table and under the lock that `reason_keeper` uses, and is taken out before the act is sent (P8) |
| `lockstep.py` | The same question at the start of a step, after the scheduled act and before the triggers. `SeatState` gains `held_act`, left out when empty. After a scheduled act in the same step the hold lapses (P5). Once the held act is accepted, the step ends without a question to the model (P7) |
| `hold.py`, `parts.py`, `seat.py`, `lockstep.py` | `MOVED_ON_ACTS` goes; the kinds are passed in from the configuration |
| `config.py`, `controller/defaults.toml` (new, packaged), `docs/reference/cognition-toml.md` and its schema | `acts_after_words` and `held_act_minutes` |

**What becomes of it in each case**, told for sleep; it is the same for any held act:

| Case | Result |
| --- | --- |
| The other says "good night" and I choose nothing | I sleep |
| I speak again, or do something else, and the world accepts it | It lapses. The page says why |
| I am moved to another place | It lapses |
| It is no longer offered then, or refused | It lapses |
| The budget is used up | I sleep: this needs no model |
| The connection is lost before it is sent | It waits for the first observation of the next connection, and `due` decides there: later than `held_act_minutes` after the line ended, it lapses (P9) |
| The connection is lost after it was sent | It is not sent again. The next observation shows whether I sleep |
| The seat is handed to its fallback | It lapses: somebody else acts for me now |
| The process is stopped and started again | Before the sending: it goes on from the memory home, or in a run from the state file. Between taking it out and sending it, in a hosted seat: the bedtime is missed (P8). A run that steps an instant again sends the same request once, by the journal |

| Test | Must catch |
| --- | --- |
| `test_held_act.py` (new): each row above for `due`, as a table, with two values of `held_act_minutes` | "at or after" read as "after"; the place not compared; the 10 written into the code |
| the same: **an act of a pack that exists only in the test**, named in the setting and refused `busy` while I speak; only one of the two; neither; once with a target. And a configuration that sets nothing: the requests of the recorded sessions are today's, except where an answer had words and an act that the world refused as `busy` | any name of an act in the Controller; an act that is not refused held all the same |
| `test_config.py`: a malformed, an empty and a double entry are refused by name; a kind never offered is listed at the end; a default kind is not | an unknown kind passed over in silence; the default missing from the installed package |
| `test_words_and_act.py`, `test_nobody_lies_down_while_they_speak` rewritten: words, a sleep that is refused, then one that is accepted, and no second question to the model; both forms, `sleep` and `sleep-until`. This is T-13 | the sleep sent a second time before the line has ended; asked again as today; the page of the meantime saying that it did not happen |
| T-6, the same file: a sleep that carries the number of its own offer is still accepted, now with words | |
| `test_words_and_act_seats.py`, hosted: "good night" and nothing chosen; I act; I am moved; the connection lost before, for a minute and for five hours, and after; a restart; **killed between taking the hold out and sending it**. Lockstep: **a step whose observation shows no `speaking`**; the first step after the line, also with steps of 900 seconds; killed while it is held; a scheduled act in the same step, accepted and refused; **a line spoken to me in the very step in which I lie down: no question to the model, and I say nothing** | the hold kept in memory only; the hold taken out after the sending; the model asked with a page that says I am awake; six requests in one step |
| `test_words_and_act_run.py`: a real world of two people, both say "good night" and lie down | |
| The nine answers of the day that failed, with a scripted model: nine sleep, once each | |

The design's sentence in `pr-da-words-and-act.md` D-DA-1, T-6 and T-13 are amended by a dated note in the freeze commit, not in this PR.

## 6. Checks of every PR

- The free check on the 990 stored pages (design §3) after PR 1 and again after PR 2. Its script is `evidence/what-i-have/pages.py`, written with PR 1. "Old" is a build with #1087 and without the PR.
- The stored observations hold no `own-state`, so the script takes the lines from a world restored at that instant, not from a copy of the rule in Python. **If a page's world cannot be restored, the page is counted as not checked, never as passed. With fewer than 950 of the 990 checked, the acceptance is not met.**
- Every fault in the tables is planted once, seen to fail, and taken out.
- `cargo fmt`, `clippy -D warnings` and the tests of the packs touched; `ruff`, and `pyright` over the whole package; the Controller's whole suite on the final head.
- Each PR merges when it is ready, and all before the next experiment. That experiment runs on a pinned copy of the program.
- The free week in which nearly every bedtime was lost is run again after PR 3, with the same world, seed and answers.

## 7. What each answer changes

| Answer | Then |
| --- | --- |
| Q-1 no | PR 1 shrinks to §2, and only if Q-2 is yes. Otherwise it is not built |
| Q-2 no | PR 2 is not built |
| Q-3 no | PR 3 is not built, and the next experiment runs with "good night" and sleep failing together, 9 of 9 on the day that was read |
| Q-4 no | Nothing in the code changes. The free checks stay |
| Q-5 | Not part of any PR |

All were answered yes on 2026-12-29, Q-5 with "not now". PR 1 and PR 3 can be built side by side. PR 2 follows PR 1.
