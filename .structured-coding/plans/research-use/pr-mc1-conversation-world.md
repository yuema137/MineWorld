# PR MC-1: silence and walking away become world facts with consequences (conversation, relationships, motivation)

## DESIGN FROZEN r2, with revision r3 (2026-12-22): ruled, and passed by the red team

**Revision r3, 2026-12-22** (from [`pr-talk-regard.md`](pr-talk-regard.md) §§1.4, 3.6; red team `_reviews/870-20261222.md` C4). It repairs an inconsistency: D-MC1-1 r2 held
at every silence, against T-1's "Bob answering → none".
- **Part A, ruled by the operator on 2026-12-22 (relayed by the coordinator):** a line is unanswered only if its addressee said nothing in the whole conversation.
- **Part B, ruled by the operator on 2026-12-22 (Q-MC1-4, relayed by the coordinator):** `departed` gains `walked_out`, and only a walk-out has consequences. Its passages are marked "r3-B".
- **Red team:** `/Users/yuema137/mineworld-worktrees/_reviews/870-r2-20261222.md`, PASS-WITH-NITS. Its F2 is folded in: `while:` scoping is dropped (D-MC1-3, T-3).
- **C1 may not start until this revision is merged.**

Everything else of r2 stays frozen. The passages changed are marked "r3".

**Approved by / evidence:** the operator, 2026-12-14, relayed by the coordinator: "全部照建议，审过即定稿". Q-MC1-1 …
Q-MC1-3 answered as recommended (§9). The red team passed r1 (head `9f90db4c8`) PASS-WITH-NITS
(`/Users/yuema137/mineworld-worktrees/_reviews/865-20261214.md`): MC-1's perception rules and the sleep-facts crate
(option a) were found correct, with no MC-1 condition.
**Frozen scope:** §§0–9. Progress, evidence and bounded discoveries (§10) stay writable.
**Lifecycle:** `DESIGN FROZEN` r2 (2026-12-14). Implementation needs a fresh session, the filled execution contract
(§8) and the dependencies of §0.2 on `main` (CC-d for C1–C2; FR-1 for C3).
**Step:** [`mt-conversation.md`](mt-conversation.md) (stage MT-2c, AGREED DIRECTION r2), PR MC-1 (§9); binding sections
§4.1–4.3 (world rules), §10 (T-C1, T-C2 and their mutants), §12 (Q-MC-1 ruled as recommended).
**Sibling designs:** [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (MT-2),
[`pr-mc2-drive-conversation.md`](pr-mc2-drive-conversation.md) (MC-2, which reads these facts).
**Audit base:** `origin/main @ 92ea967a3`, 2026-12-14. Worktree `/Users/yuema137/mineworld-worktrees/design-mt2`,
branch `docs/pr-design-mt2-mc`.
**Binding:** `CLAUDE.md` §4 rules 1, 2, 4, 7; `ENGINEERING_RULES.md` §23 (E-2, E-3, E-7, E-8); `CORE_CONCEPTS.md` INV-7,
INV-11; `ARC-28` (types-only fact dependencies), `ARC-390` (conversation v7, CC-a closings), `ARC-393` (CC-d, once
merged), `ARC-397` (motivation).

---

## 0. Inputs and dependencies

### 0.1 Inputs folded in

| Input | Where |
| --- | --- |
| `mt-conversation.md` §4.1 as ruled (Q-MC-1): `unanswered` only when the addressee was awake and in the line's audience (C2b); `departed` only on leaving co-presence, never on starting another conversation in the same place (C2a) | D-MC1-1, D-MC1-2; T-1, T-2; mutants M-1 … M-4 |
| §4.2 regard entries (−10, −15, farewell 0), **authored defaults**; the sensitivity rule (every pre-registration that depends on them runs an arm with the entries at 0) | D-MC1-3; the MODULE_SPEC text; T-3 |
| §4.3 motivation balance entries (+100, +60), authored defaults | D-MC1-4; T-4 |
| MT-1 review N2 (`_reviews/860-20261214.md`): `motivation` compiles against `conversation`; MC-1 must not reverse an edge | I-MC1-6 |
| CC-d (#862): a line takes speaking time; the floor; silence is measured from the end of the last line; a farewell takes effect at `max(now, until)` | D-MC1-1 (the silence and the unanswered line are judged from CC-d's end of line), D-MC1-2 (a pending farewell beats a walk-out) |

### 0.2 Dependencies

| Dependency | State 2026-12-14 | Why |
| --- | --- | --- |
| MT-1 #860 | merged | `motivation`'s balance and its reduction of `conversation-ended` (`contact.rs`) |
| CC-a #815 | merged | `Closing`, farewell, parting |
| **CC-d** #862 | open, in review | **Hard.** CC-d changes `conversation`'s state (`Speaking`, `until`, pending farewell) and when silence is measured. MC-1 edits the same files (`system.rs`, `process.rs`, `closing.rs`, `event.rs`). MC-1 starts on a base with CC-d merged, so the schema bump of `conversation-ended` is made once on top of CC-d's |
| **FR-1** #861 | open, in review | E-3: the speaker perceives "Bob did not answer you" and the left person "Ann walked away while you were talking" **in words**. The Wordings are FR-1's mechanism. C3 needs FR-1 merged; C1, C2 do not |
| MT-2 | design (this PR) | **Not** needed: these are world facts; any Controller perceives them. MC-2 reads them |
| RP-a, LT-e | open / frozen | not needed |

---

## 1. Audit (repository truth at `92ea967a3`)

| ID | Finding | Evidence | Consequence |
| --- | --- | --- | --- |
| F-MC1-1 | `ConversationState` holds `speaker`, `listener`, `first_line_at`, `last_line_at`, `lines`, `gap_s`, `closes_at`, **but not who spoke the last line** | `systems/conversation/src/process.rs` l.73–152 | The stage plan's "`conversation` already knows the last line and its addressee" is **stale**. MC-1 adds `last_by: PersonId` (and `last_line: EventId`) to the state; the addressee is the other member (conversations are pairs, G-MC-4) |
| F-MC1-2 | `conversation` reacts only to its own `spoke` | `system.rs` l.250–275 (`react`: `*event.event_type() != Spoke::EVENT_TYPE` → return) | `departed` needs a subscription to `presence`'s place-change fact. `conversation` already depends on `mineworld-presence` (`Cargo.toml` l.13), so no new edge |
| F-MC1-3 | Sleep depends on conversation's types (`sleep/Cargo.toml` l.19–21: "being spoken to wakes a sleeper; speaking wakes the speaker"; `sleep/src/system.rs` l.70, l.225). `Asleep` is `sleep`'s component (`sleep/src/component.rs` l.16) | `conversation` cannot depend on `mineworld-sleep` (cycle) |
| F-MC1-4 | `talk` requires the listener in the speaker's place (co-presence), so an accepted line's addressee is always in its audience at the line's instant | `conversation/src/action.rs`, `system.rs` validate | The audience half of C2b holds by the talk rule; MC-1 asserts it (debug check) and tests it, and needs no new state for it |
| F-MC1-5 | `conversation-ended` is schema 2 (CC-a added `how`); a schema-1 payload decodes as `Silence` | `event.rs` l.60–107 | MC-1 bumps to schema 3 with `unanswered: Option<Unanswered>` (default `None`) and `Closing::Departed { by }`; a schema-2 payload decodes with `unanswered: None` |
| F-MC1-6 | `relationships` parameters: `spoke_familiarity 10`, `accepted_regard 50`, `declined_regard −30`, with `actor:`/`place:` scoping; it depends on conversation's types | `systems/relationships/src/interactions.rs` l.61–70; `Cargo.toml` l.16 | new entries are parameters of the same block; no new dependency |
| F-MC1-7 | `motivation` reduces `conversation-ended` as a contact close by typed field paths (`contact.rs` `fields_of`, MT-1 D1) and its configuration is a flat `parameters!` block (MT-1 D4) | `systems/motivation/src/contact.rs`, `interactions.rs` | the balance entries are two flat parameters; the reduction reads the new fields by the same mechanism |

## 2. Goal

### 2.1 Outcome

1. (r3) A conversation that falls silent and in which the last line's addressee, awake, never said a word, ends with
   `conversation-ended { how: silence, unanswered: { speaker, addressee, line } }`.
2. A member who leaves the conversation's place ends it at once: `conversation-ended { how: departed { by, walked_out } }` (r3-B).
3. `relationships` lowers the speaker's regard for the addressee who left the line unanswered (−10), and the regard of
   the one left for the one who walked out on them (−15; r3-B: only when `walked_out`); a farewell changes nothing (0). All three are declared, removable,
   scoped and governable parameters, authored defaults.
4. `motivation` raises the ignored speaker's and the left person's social balance (+100, +60): being ignored makes one
   want company more (Maner et al. 2007, direction only).
5. Each fact reaches the affected Person in plain words (FR-1 Wording).

### 2.2 Integration checkpoint (real binary)

`systems/conversation/tests/worlds/silence/` (two scripted seats, Ann and Bob, a café and a street; `relationships`,
`motivation`, `sleep`): Ann speaks to Bob, Bob does nothing → after the silence gap `conversation-ended` carries
`unanswered { speaker: Ann, addressee: Bob }`, Ann's disclosed regard for Bob falls one step (−10), Ann's `motives`
company intensity rises by the fold + 100 → Ann speaks again, Bob answers, both fall silent → no `unanswered` (r3) → they talk again and Ann leaves
during Bob's line → `departed { by: Ann, walked_out: true }` (r3-B), Bob's regard for Ann −15 → Bob asleep, Ann speaks to him (and wakes him) → silence, no
`unanswered` → resume at each fact's instant gives the uninterrupted log.

### 2.3 In scope

| Path | Change |
| --- | --- |
| `systems/conversation/src/{process.rs, event.rs, closing.rs, system.rs, codec.rs}` | `last_by`, `last_line`, `addressee_asleep_at_line` in the state; `Unanswered`; `Closing::Departed`; schema 3; the presence subscription |
| `systems/sleep-facts/` (new types-only crate) **or** the alternative of D-MC1-1 | the `Asleep` component's type moved out of `mineworld-sleep` so `conversation` can read it without a cycle (`mineworld-needs-facts` precedent) |
| `systems/relationships/src/{interactions.rs, system.rs}` | three parameters; reactions to `conversation-ended` |
| `systems/motivation/src/{interactions.rs, contact.rs}` | two parameters; the step on the balance |
| FR-1 Wording catalogue entries for the two new closings (C3) | words for the speaker and for the one left |
| docs | MODULE_SPEC (conversation closings, relationships parameters, motivation parameters, the sensitivity rule), `docs/reference/interaction-list.md` regenerated, ARC amendment of ARC-390 |

### 2.4 Non-goals

- No Controller change. `rule`, `motivated`, LM prompts unchanged (MC-2, MC-3).
- No "I chose not to answer" fact: a choice is not an event (stage plan §4.1).
- No group conversations: `unanswered` is per pair (G-MC-4).
- No change to how long silence lasts (CC-a gap) or to CC-d's line durations.

### 2.5 Invariants

- **I-MC1-1 (removal).** A world whose parameters set all five entries to 0 changes no regard and no balance; a world
  without `relationships` or `motivation` runs unchanged except for the two new fact fields. Bundled worlds' fact
  logs change only by `conversation-ended`'s schema 3 encoding (re-recorded under the golden-token rule, listed).
- **I-MC1-2 (perceived).** `unanswered` is stated only when the addressee was in the line's audience (F-MC1-4) and not
  asleep at the line's instant nor at the closing.
- **I-MC1-2a (r3).** `unanswered` is never stated about someone who spoke in that conversation. `walked_out` (r3-B) is never true of someone who had spoken in it and left between lines.
- **I-MC1-3 (departure is leaving).** `departed` is stated only when a member's place changes away from the
  conversation's place while it is open; starting or holding another conversation never states it.
- **I-MC1-4 (single ownership).** `conversation` writes only its own state and facts; `relationships` and `motivation`
  only reduce the facts.
- **I-MC1-5 (restart).** Kill and resume at any instant gives the uninterrupted log.
- **I-MC1-6 (no reversed edge, N2).** No crate among `conversation`, `presence`, `sleep` gains a dependency on
  `relationships` or `motivation`.

## 3. Design

### D-MC1-1 · `unanswered`

- **State (r3).** The state also keeps `both_spoke: bool`, set when a line's speaker differs from the first line's. An old snapshot decodes it as true, so a conversation resumed across the version states no `unanswered`.
- **State.** On each accepted `talk`, the conversation's state records `last_by` (the speaker), `last_line` (the
  `spoke` fact's id) and `addressee_asleep` = whether the addressee had `Asleep` at the line's resolve (read before
  `sleep` reduces the same `spoke`, which wakes them: subscriber order is irrelevant because the read is in
  `conversation`'s own resolve, which runs before any reaction to the fact it states).
- **At the silence closing** (CC-d: measured from the end of the last line), `unanswered` is stated iff `last_by` is
  set, **the addressee spoke no line in this conversation (r3; r2 said "after `last_line`", which is always true, since `last_line` is the last line of either member)**, `addressee_asleep` is false, and the addressee is not `Asleep`
  at the closing instant (falling asleep before the gap passed is not ignoring). Other closings (`farewell`,
  `departed`, `length`, `begun-anew`) carry no `unanswered`.
- **Reading `Asleep` without a cycle.** Option (a), recommended: a types-only crate `mineworld-sleep-facts` declares
  the `Asleep` component type (owner id `sleep`, as `mineworld-needs-facts` declares `needs`' facts); `sleep` keeps
  owning and writing it; `conversation` reads it through `WorldRead`. Option (b): `sleep` publishes a pure function in
  a types-only crate. Option (c): drop the sleep half of C2b and rely on "being spoken to wakes a sleeper" — rejected:
  a Person woken by a line did not hear it as a bid, and Q-MC-1 ruled the awake condition. Q-MC1-1.
- **Wording (FR-1, C3).** To the speaker: "Bob did not answer you." To the addressee: no special wording (the
  ordinary conversation-ended line). To others in the audience: the ordinary line.

### D-MC1-2 · `departed`

- `conversation` subscribes to `presence`'s place-change fact (C1 audits whether `arrived` or `person-entered-place`
  is the one that states a Person's place changing; `presence/src/event.rs` l.32–40, l.224). When its Person is a
  member of an open conversation and the new place differs from the conversation's place, the conversation ends at
  that fact's instant with `how: departed { by }`, and the pair is parted for the gap (CC-a's parting rule).
- **`walked_out` (r3-B).** The departure states `walked_out: true` iff the leaver was awake when last spoken to and either (a) leaves before `until` of a line addressed to them (they were being
  spoken to), or (b) had said no line in this conversation while the other had. Leaving after both have spoken and nobody is speaking is the end of an exchange that trailed off, not a breach: people often part
  without a formula. A speaker who leaves before the other has answered walks out on nobody, and the other has not ignored them.
  *Evidence:* in eight recorded sessions 26 members left before the silence closed, 19 after both had spoken. Under r3-B 10 of the 26 are walk-outs (3 mid-line, 7 who never spoke) and 16 are not.
- **A pending farewell wins.** If the leaver has a farewell in flight (CC-d: a farewell with words takes effect at
  `max(now, until)`), the conversation ends as `farewell { by }` at the departure instant: leave was taken.
- **Not a departure:** a member starting another conversation in the same place (pairs, G-MC-4; red team C2a); a
  member falling asleep in place (silence handles it).
- **Wording (C3).** To the one left: (a) "Ann walked away while you were talking."; (b) (r3-B) "Ann left without answering you."; otherwise "Ann left." To the leaver: the ordinary line.

### D-MC1-3 · `relationships`: three parameters

```yaml
# configure/relationships.yaml (defaults shown; actor:, target:, place: scoping as today; no while:, r3)
- { unanswered_regard: -10, departed_regard: -15, farewell_regard: 0 }
```

Bounds −1 000 … 1 000. On `conversation-ended` with `unanswered`, the speaker's regard for the addressee changes by
`unanswered_regard` (a `relationship-changed` fact, as `declined_regard` emits one). On `departed { by }` with
`walked_out` (r3-B), the other member's regard for `by` changes by `departed_regard`. (r3) `relationship-changed` is stated only when a level is crossed, as for `declined_regard`;
and `while:` scoping is **not** part of this PR: `relationships` answers no conditions (`CONDITIONS` is unset), and adding that is unrelated work. On `farewell { by }`, the other's by `farewell_regard`. A 0
entry emits nothing. Sources in the schema: **authored default**; direction informed by Williams et al. 2000 and
Goffman 1967 / Knapp et al. 1973 (stage plan §4.2). The sensitivity rule is written into MODULE_SPEC.

### D-MC1-4 · `motivation`: two parameters

`unanswered_balance: 100` (the speaker of an unanswered line) and `departed_balance: 60` (the one left; r3-B: only when `walked_out`), bounds
0 … 1 000, **authored defaults** (direction: Maner et al. 2007). At the fact's instant the balance is folded under the
old situation, the contact close is applied (the conversation ended), then the step is added and clamped to
±1 000. No fact is emitted (I-MT1-2). Read through MT-1's typed path mechanism (F-MC1-7).

## 4. Tests

| ID | Where | What it proves |
| --- | --- | --- |
| T-1 | `systems/conversation/tests/unanswered.rs` (real kernel) | T-C1: silence after Ann's line → `unanswered { Ann, Bob, line }`; Bob answering → none; **(r3) Bob answering and Ann speaking last → none; three lines of Ann's and none of Bob's → stated**; **Bob asleep at the line → none**; Bob falling asleep before the gap → none; a line whose addressee was not in the audience is impossible (talk refused; asserted) |
| T-2 | `systems/conversation/tests/departed.rs` | T-C2: Ann leaves the place → `departed { by: Ann }` at that instant; a farewell in flight → `farewell`; **Ann starting a conversation with Cal in the same place states no `departed`**; falling asleep in place states none. **(r3-B) both spoke, silence, Ann leaves before the gap → `walked_out: false`; Ann leaves during Bob's line → true; Ann, spoken to, leaves without a word → true; Ann speaks and leaves before Bob answers → false** |
| T-3 | `systems/relationships/tests/conversation_consequences.rs` | regard −10 / −15 / 0 from the facts; entries at 0 emit nothing; `actor:`/`place:` scoping applies; (r3) a `while:` entry is refused by the decoder, as today |
| T-4 | `systems/motivation/tests/ignored.rs` | balance steps +100 / +60 after the fold; clamped; the addressee's and the leaver's balances unchanged by the step; entries at 0 change nothing |
| T-5 | `systems/conversation/tests/restart.rs` (extended) | resume mid-gap, at the closing instant and at a departure: the uninterrupted log |
| T-6 | `systems/conversation/tests/schema.rs` | a schema-2 `conversation-ended` decodes with `unanswered: None`; schema 3 round-trips |
| T-7 | `tools/cli/tests/` goldens | I-MC1-1: the bundled worlds' logs differ only by the schema-3 encoding of `conversation-ended`; counts of every fact type unchanged except `relationship-changed` (listed and explained per world) |
| T-8 | FR-1 Wording tests (C3) | the two new sentences render for the speaker and the one left, in `en` and `zh_Hans`; the LM situation fixture shows them as perceived facts |
| T-9 | the integration checkpoint (real binary) | §2.2 end to end |

### 4.1 Mutants

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-1 | `unanswered` stated when the addressee did answer | T-1 |
| M-2 | `unanswered` stated when the addressee was asleep at the line | T-1 |
| M-3 | `departed` stated when a member starts another conversation in the same place | T-2 |
| M-4 | `departed` not stated on a place change (only silence) | T-2 |
| M-5 | `departed_regard` applied to the leaver instead of the one left | T-3 |
| M-6 | the balance step applied before the fold (wrong instant) | T-4 |
| M-7 | schema-2 payload rejected | T-6 |
| M-8 (r3) | `unanswered` judged only after the last line (r2's rule) | T-1 |
| M-9 (r3-B) | every departure a walk-out | T-2, T-3, T-4 |
| M-10 (r3-B) | a mid-line departure not a walk-out because both had spoken | T-2 |

## 5. Acceptance

- **AC-MC1-1** §2.2 on the real binary; evidence under `evidence/mc-1/`.
- **AC-MC1-2** T-1 … T-9 pass locally (package-scoped) and on CI on the exact head; every mutant caught.
- **AC-MC1-3** I-MC1-6 checked with `cargo tree -i` on `mineworld-relationships` and `mineworld-motivation`.
- **AC-MC1-4** Every new parameter's schema description says "authored default" with its direction source and the
  sensitivity rule.

## 6. Test ownership and CI impact

Unit/in-process: T-1 … T-6. Real binary: T-7, T-9. Gate 1: none (no model behaviour is claimed). Static: clippy,
`cargo tree` check. CI impact: `systems/conversation` reaches every world test (goldens), so the selection is broad;
one run on the final head.

## 7. Commit plan

### C1 `feat(conversation,sleep-facts): unanswered lines and walk-outs are facts (schema 3)`

- **Goal.** D-MC1-1, D-MC1-2. **Scope.** conversation's state, event, closing, system; `mineworld-sleep-facts` (option
  (a)) and `sleep` re-export; ARC-390 amendment; MODULE_SPEC closings.
- [ ] `last_by`, `last_line`, `addressee_asleep` in the state (versioned state; old snapshots decode with `None`)
- [ ] `both_spoke` (r3); `walked_out` (r3-B)
- [ ] `Unanswered`, `Closing::Departed`, schema 3 with defaults
- [ ] the presence subscription and the departure rule; the farewell-in-flight rule
- [ ] the types-only crate and its re-export
- **Validation.** [ ] T-1, T-2, T-5, T-6; M-1 … M-4, M-7, M-8 … M-10. **Review.** [ ] no cycle (`cargo tree`); `system.rs` size
  (CC-d's ≤ ~650 lines kept: closings live in `closing.rs`).
- **Failure cases.** A departure fact for a Person in no conversation (ignored); two departures at one instant (each
  ends its own conversation); a save from before MC-1 resumed mid-conversation (`last_by: None` → no `unanswered`).

### C2 `feat(relationships,motivation): regard and balance answer silence and walk-outs`

- **Goal.** D-MC1-3, D-MC1-4. [ ] parameters with bounds and sources; [ ] reactions; [ ] MODULE_SPEC sensitivity rule.
- **Validation.** [ ] T-3, T-4; M-5, M-6. **Review.** [ ] single ownership; authored labels.

### C3 `feat(wording): the two closings in words (FR-1); goldens; checkpoint evidence`

- **Goal.** E-3 in words; goldens re-recorded; the checkpoint. **Depends on** FR-1 merged.
- **Validation.** [ ] T-7, T-8, T-9. **Review.** [ ] E-5: the words describe; no instruction.

## 8. Execution contract

- **Base:** `origin/main` with CC-d merged (C1, C2) and FR-1 merged (C3).
- **Owner:** one session, one worktree under `/Users/yuema137/mineworld-worktrees/`, branch `impl/mc1-conversation-world`.
- **Validation:** package-scoped tests and the checkpoint; CI by impact selection; no local full-workspace run.
- **Spending:** none.
- **Stop and return to the operator if:** reading `Asleep` needs anything other than a types-only crate (a dependency
  of `conversation` on `sleep`, or a kernel change); a fact count other than `relationship-changed` moves in a bundled
  world; CC-d's merged state makes "silence measured from the end of the line" incompatible with the unanswered rule.

## 9. Operator questions

**Q-MC1-1 … Q-MC1-3 ruled 2026-12-14, as recommended** ("全部照建议，审过即定稿", relayed by the coordinator).

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-MC1-1 | Let `conversation` read whether the addressee is asleep through a new types-only crate `mineworld-sleep-facts` holding the `Asleep` component type (owner still `sleep`), rather than dropping the asleep half of the ruled condition? | **Yes.** It keeps Q-MC-1's ruling, adds no cycle, and follows the `mineworld-needs-facts` precedent; it is also MT-1 review N2's preferred exit |
| Q-MC1-2 | Count a Person who falls asleep before the silence gap passes as not having ignored the line? | **Yes.** Falling asleep (often overcome) is not turning away |
| Q-MC1-4 (r3-B; **ruled 2026-12-22, as recommended**; Q-TR-8 of `pr-talk-regard.md`) | Is leaving after both have talked, without a goodbye, a walk-out? | **No.** Only leaving while being spoken to, or without having said a word to the one who spoke |
| Q-MC1-3 | A farewell in flight at the moment of leaving ends the conversation as `farewell`, not `departed`? | **Yes.** Leave was taken (Knapp et al. 1973) |

## 10. Ledger (live)

Started 2026-12-29 on main `b47eb6d56`, branch `impl/mc1-conversation-world`.

- **Deviation, recorded 2026-12-29: older saves are refused.** §7's failure case "a save from before MC-1 resumed mid-conversation" does not arise. A save
  states each System's version and what it hears, and MC-1 changes both for `conversation`, `relationships` and `motivation`. So there is no
  decoding of an older Process state, and the PR waits for the common window for such changes. The facts of an old journal still decode (T-6).
- **Generic (2026-12-29).** All five sizes were parameters already; nothing else in the design is a number or a name. T-1 to T-6 run in a world that is not
  shipped, with other people and other values.
- A line nobody answered counts as a contact for the fading of a relationship, as a declined invitation does today: the fade starts again from what is left at that
  moment, and no familiarity is added. At `unanswered_regard: 0` it is no contact at all.
- **Deviation, recorded 2026-12-29: who is worded (C3).** The wording gate, merged since, demands a sentence for both members of a worded fact. So being ignored and being walked out on are worded for the doer too ("I did not
  answer {0}."), who knows it. "Ann left." is not worded by the pack: the memory line says it and keeps when and how long they talked, which a wording would replace. The mechanism words in English only, so T-8's `zh_Hans` is
  N/A. Everybody else reads the ordinary line, as designed.
- **Found by T-7, 2026-12-29: a walk may arrive in the very second a line ends.** The departure then came before the conversation's own wake, the pair was parted with the
  floor still held, and the Process was asked to wake at the present instant, which the kernel refuses: Market Town stopped in its first hour. The floor is now freed by the
  same step in both places (`floor_freed`), with a test of its own in T-2.
- **T-7, what moves (seed 0, three days, against the same worlds without MC-1).** Market Town 11,553 facts to 11,552: one `relationship-changed` fewer (20 to 19), 47 of 161 ends name
  somebody unanswered, 6 are departures (4 of them walk-outs). Social Café 13,851 facts, the count of every kind unchanged; 109 of 373 ends name somebody unanswered, 2 are walk-outs. An older
  save is refused by name: "system 'conversation' is v9 here, but the save was written by the older v8".
- **Planted mistakes, 2026-12-30:** M-1/M-8, M-2 (at the line, and at the end), M-4, M-5, M-6, M-7, M-9, M-10, the floor kept when leaving, and a farewell in flight taken for a departure: all caught.
  M-6 survived at first, because the end of a conversation brings the balance up to date itself; a world where talk is no company (`contact_from` empty) shows the order, and T-4 now has one. Planting
  "a departure in the same place" survives and must: `presence` states `person-entered-place` only for another place, so that condition is a guard. M-3 itself is T-2's "talking to somebody else ... is no departure".
- **AC-MC1-3, 2026-12-30:** `cargo tree -i`: `relationships` is used only by `installed-systems` and `motivated`, `motivation` only by `installed-systems`.
- `sleep`'s `asleep` is in `systems/sleep/facts` (crate `mineworld-sleep-facts`), beside `systems/needs/facts`.

- 2026-12-22, r3 (above). **Readers of both facts, to change together:** `relationships` (−10, −15), `motivation` (+100, +60) and MC-2's `drive`
  (`pr-mc2-drive-conversation.md` §§0, 2, which reads both; its text needs no change, but its expected counts of losses do). `mt-conversation.md` §4.1's "whose last line was addressed to a member who did not answer" is read with r3.
- **Cost of part A:** a question ignored in mid-conversation is not recorded; 18 of 271 last lines in the eight sessions contain one.
- **For any study that uses these facts:** of the 87 non-answers in those sessions, 53 were the host's failures; in 34 the person was never asked about the line, though it was in their prompt; none is recorded as chosen.
  The 34 come from `Pending.offer` in the LM controller's `triggers.py`, which drops a second speaker's line (fix on branch `fix/second-speaker-waits`, a precondition for LM studies). The world
  cannot tell these apart, so the run must report them (`pr-talk-regard.md` §6).

| Commit | Implementation | Validation | Review | Evidence |
| --- | --- | --- | --- | --- |
| C1 | [x] | [x] T-1, T-2, T-5, T-6 PASS; clippy PASS | [ ] red team | macOS, joined with main |
| C2 | [x] | [x] T-3, T-4 PASS | [ ] red team | macOS, joined with main |
| C3 | [x] | [x] T-7 (counts above), T-8 (`en`), T-9 `tools/cli/tests/silence_checkpoint.rs` PASS | [ ] red team | macOS, joined with main |
