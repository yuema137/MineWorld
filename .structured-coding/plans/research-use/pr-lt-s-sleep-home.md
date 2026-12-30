# PR LT-s: sleep only at one's own home, or as a resident's invited guest

## DESIGN FROZEN

**Design revision:** r2. That is r1 (head `512325fb7`), which the red team passed with nits
(`/Users/yuema137/mineworld-worktrees/_reviews/836-20261213.md`: "PASS-WITH-NITS. It is ready to freeze once C1 and
C2 are folded in"), with C1, C2 and N1–N5 and mutants M-s9 … M-s12 folded in.

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，审过即定稿"
("everything as recommended; once reviewed, finalise"). Every question of §9 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-LTs-1 | A: opt-in. `own_home_only` defaults to false; Larkfield sets it true |
| Q-LTs-2 | A: `sleep` owns the stay invitation |
| Q-LTs-3 | A: an invitation lasts until the next morning (`morning_minute`) |
| Q-LTs-4 | A: any resident may invite; no housemate consent (gap G-LTs-1) |
| Q-LTs-5 | A: an unresidented `residential` place is refused unless a world rule permits it |
| Q-LTs-6 | A: `sleep` v3 and section schema 3, journal rows identical (the N2 precedent) |
| Q-LTs-7 | A: an invited night counts as `slept_as_guest` (reported); `slept_away` keeps its gate for uninvited nights |

**Revision r3 is in §12 (2026-12-24), revision r4 in §10a (2026-12-26).** The operator approved R3-1 (19a), R3-2 (19b) and r4
(19c) on 2026-12-29; what they replace of r2 is named in each. R3-3 to R3-5 were agreed by the coordinator.

**Implementation base:** `origin/main` at the PR's start, **after LDL has merged** (parent §6, Q-LT-14), recorded
in the handoff.

**Execution contract:** §8.

**Lifecycle:** FROZEN. Scope (§1), the design (§3, with the rulings above), the invariants (§4), the tests and mutants
(§5) and the acceptance criteria (§6) are frozen. Progress, evidence and bounded discoveries stay writable in §11.

**Revision r2 (2026-12-13), on review #836:**
- C1: the check order in `sleep`'s validate (place permission before CC-d's speaking `Busy`) and the independence of
  the two reads (`home` hard, read-only; `conversation` optional) are stated in §3.1 and §7.
- C2: S3 asserts a count of `invite-to-stay` offers greater than 0 before asserting 0 invitations; mutant M-s6b for
  `motivated`'s exclusion.
- N1: a world with the rule on and no `home` is decided here (§3.1 rule 4), not left to S0.
- N2: S0 also audits that LDL's renderer tells the guest of `invited-to-stay`; a filter is a recorded H4-0
  limitation.
- N3: stray LM invitations are expected and reported (§7).
- N4: the parameter is resolved for both parties at the same place, and the host's terms govern the invitation (§3.2).
- N5: a host who later moves out (not possible today, A-1) is named with the host who dies.
- The 06:59 / 07:01 edge of `morning_minute` and the P-10 "0 by construction" property are stated.
- Mutants M-s9 … M-s12.

**Parent:** `.structured-coding/plans/research-use/pr-large-towns.md` (Step LT, DESIGN FROZEN r4, merged as #827).
This document implements the parent's finding **F-LT-6 (ii)** and ruling **Q-LT-14** ("The own-home or
invited-sleep world rule comes first (LT-s, its own short design, before H4). Gate P-10 stays"), under invariants
**I-LT-1, I-LT-6, I-LT-7, I-LT-9** (§14.1). It is also the home pack's deferred adoption **A-7** for `sleep`
(`pr-home-pack.md`, "Later amendments": "`sleep` gains a rule form 'own home'").

**Base audited:** `origin/main @ 3b85e933e` (#827). Worktree `/Users/yuema137/mineworld-worktrees/design-lt-s`,
branch `docs/pr-design-lt-s-sleep-home`.

**LDL, read for fit:** `pr-lm-daily-life.md` (DESIGN FROZEN r2, #825), and the implementation worktree
`/Users/yuema137/mineworld-worktrees/impl-ldl` on branch `impl/ldl-daily-life` (at `3b85e933e` with uncommitted work in
`cognition/lm-controller/`; not pushed when audited). §7 states how the two fit.

**Author:** an LT design subagent (Claude Opus 5.5) of the primary coordinator, 2026-12-13. Spend: US$0.

**Binding documents read for this design:** `CLAUDE.md`; `docs/CORE_CONCEPTS.md`; `docs/ENGINEERING_RULES.md`
(§§4–9, 15–22); `docs/ENGINEERING_STANDARDS.md`; `pr-home-pack.md` §§4–8 and A-7; `pr-lm-daily-life.md` §§2.1, 4,
D-LDL-1, D-LDL-4, D-LDL-6, C3; `docs/decisions/ARC-373.md` (sleep-until) as the parameter/version precedent; the
structured-coding skill (PR-design phase).

---

## 0. Summary for the reviewer

Today `sleep` accepts a sleep at any place tagged `residential` when the world's Interaction List says nothing
(`systems/sleep/src/place.rs` `allowed`). In a 51-home town anyone may sleep in a stranger's house. The operator ruled
that the world must refuse it (Q-LT-14).

**The rule.** When the world turns it on, a sleep at a `residential` place on which the Interaction List says nothing
is accepted only:
1. in one's own home (`home::home_of(person) == place`), or
2. as a guest whom a resident of that place has invited to stay, while the invitation lasts.

Otherwise it is refused `PermissionDenied`, the code `sleep` already uses there. An explicit Interaction List rule
still wins, as today (an inn or a hostel is permitted by a rule).

**Ownership.** `sleep` stays the only owner of where sleep is accepted, and it owns the stay invitation as well (it is
a permission to sleep). `home` answers whose home a place is, through its published read API (`home_of`,
`residents_of`), read-only, one way: `sleep → home`. `home` is not changed.

**Opt-in.** The rule is a new parameter of `sleep`'s Interaction List section, `own_home_only`, default `false`
(today's behaviour). Larkfield turns it on. Market Town keeps it off, because its wanderer has no home and sleeps at The
Flats today (§2.3), and I-LT-1/I-LT-6 forbid changing Market Town's behaviour here (Q-LTs-1).

**Invitation.** A new action `invite-to-stay` (target: a person standing in the host's own home, who does not live
there). It states `invited-to-stay { host, guest, place, until }`, audience the two of them (an in-world channel,
`realism-first`). `until` is the next morning by `sleep`'s own `morning_minute` (07:00 by default), the same instant
`sleep-until` is offered for. No acceptance act: the guest accepts by sleeping there, or not.

Operator questions are in §9: opt-in (Q-LTs-1), owner of the invitation (Q-LTs-2), its lifetime (Q-LTs-3), who may
invite (Q-LTs-4), an unresidented residential place (Q-LTs-5), version bumps (Q-LTs-6), and how P-10 counts an
invited guest's night (Q-LTs-7).

---

## 1. Goal, scope, non-goals

### 1.1 Goal
In a world that sets `own_home_only: true`, nobody sleeps in a home that is not theirs unless a resident has invited
them for the night. The rule is evaluated in the one function the dispatch and the offers already share
(`place::allowed`), so a client, a rule controller and an LM seat all see the same verdict in their affordances.

### 1.2 Integration checkpoint (observable)
A real-binary scenario on a small fixture town (§6, S3): `create world (own_home_only: true; two homes; Ann lives in
A, Ben in B, Cy has no home) → load → Ben walks into A and asks to sleep → refused PermissionDenied (his offer was
refused too) → Ann invites Ben → Ben is told (invited-to-stay) → Ben sleeps at A → Cy, uninvited, is refused in A →
persist → SIGKILL mid-sleep → restart → Ben still asleep with the same alarm; a second guest's still-valid invitation
still admits them; after the invitation's morning it no longer does → facts byte-identical to an uninterrupted run`.
Plus: Market Town's journal is byte-identical to the base build's (the parameter is off).

### 1.3 In scope
- `systems/sleep`: the parameter `own_home_only`; the rule in `place.rs`; the action `invite-to-stay`, the fact
  `invited-to-stay`, the component `StayInvitations` (reduced from the fact, owned by `sleep`), its disclosure to the
  guest; the offer to a host; `sleep`'s version and section schema (ARC-373 precedent); a crate dependency on
  `mineworld-home` (read-only, as `messages` has).
- `cognition/rule-controller/src/paced.rs` `DECIDED_BY_NAME` and `cognition/motivated/src/options.rs` chance-pick
  exclusion: `invite-to-stay` is never taken by chance (the N2-I1b precedent for `sleep-until`), so rule runs keep
  P-10 at 0.
- The shared client locale (`clients/shared/settings/locale/{en.po,zh_Hans.po,messages.pot}`): `action.invite-to-stay`,
  its `.done` string, and the fact's line. No client logic.
- `docs/MODULE_SPEC.md` (sleep), `docs/reference/interaction-list.md` and the generated `configure-sleep` schema,
  `systems/sleep/README.md`, one new ARC record ("`sleep` adopts `home`: own home or invited guest", A-7).

### 1.4 Non-goals (unchanged by this PR)
- `home`: no new state, act or API. Households, tenure, moving house stay A-1/A-2.
- `motivated`'s `at_home` (the other half of A-7) and the routine-label lint: not here.
- Any change to LM prompts, triggers, memory or the LDL renderer (I-LDL-1 of the LDL design; parent §1.3).
- Involuntary sleep (LDL G-26), what a sleeper perceives (LDL G-29).
- Any bundled world's content or configuration (I-LT-1). Larkfield's `configure/sleep.yaml` is LT-d's content.
- Occupancy (LT-a): an invitation lets a guest sleep; it does not admit them past a full door.
- Withdrawing an invitation, or a housemate's veto: recorded as gap G-LTs-1 (Q-LTs-4).

---

## 2. Source audit (at `3b85e933e`)

### 2.1 Anchors

| Area | Files / symbols | Finding |
| --- | --- | --- |
| Where one may sleep | `systems/sleep/src/place.rs` `allowed` | `Ruling::Rule(p) → p`; `Ruling::Default(false) → false`; `Default(true) | Unconfigured → residential(place)`. The one place `SLEEPING_TAG` is read. |
| Who asks | `systems/sleep/src/system.rs` `validate` (order 1–6, l. 78–123), `may_sleep` (l. 318: `if !allowed(…) { return Err(PermissionDenied) }`); `src/offer.rs` `offered` (`allowed` → `sleep` and `sleep-until` refused `PermissionDenied`) | Dispatch and offers already share `allowed`. Changing it changes both. |
| Parameters | `systems/sleep/src/interactions.rs` `parameters!` `SleepParameters` (`woken_by_talk`, `longest_minutes`, `shortest_minutes`, `morning_minute`), resolved per (person, place) by `terms`; `CONFIGURED_SCHEMA_VERSION` 2; test pins `SleepSystem::VERSION == 2` | A `bool` parameter is supported (`woken_by_talk: bool = true, false ..= true`). Parameters are regional, so a world may turn the rule on for some places only. |
| Version precedent | commit `e0f22c7b0` (N2-C1, `ARC-373`): "SleepSystem v2 and the section's schema 2 (ARC-370's precedent): a pre-N2 Market Town save is refused by name as drift"; "summary identical except the save path, wall time and fact fingerprint (the configuration fact); all 6 458 journal rows after genesis byte-identical" | The method this PR follows (Q-LTs-6). |
| The morning instant | `systems/sleep/src/offer.rs` `morning_after(now, bounds)` | The instant `sleep-until` is offered for; reused as the invitation's `until`. |
| Home's read API | `systems/home/src/system.rs` `home_of`, `residents_of`; `home`'s deps: authoring, contracts, kernel, presence, sdk | `sleep → home` creates no cycle. `needs` depends on `sleep` (`mineworld_sleep::recovery`, LDL G-26), and `home` does not depend on `needs`. |
| Crate-dependency precedent | `pr-home-pack.md` §8: "`messages` takes the crate as a Cargo dependency and does not declare a system dependency"; "`sleep` and `motivated` adopt later (A-7)" | `sleep` follows `messages`. A world without `home` has no `Home` rows: `home_of` is `None` for everyone. |
| Existing invitations | `systems/group-activity` (`invite`, `accept-invitation`, …; an `ActivityKind` slug "this pack carries and never interprets", `ACTIVITY_LENGTH`) | An invitation to *do something together for a while*, not permission to sleep. Reusing it would make `sleep` interpret another pack's slug and its one-hour lifetime (Q-LTs-2 C). |
| Chance picks | `cognition/rule-controller/src/paced.rs` `DECIDED_BY_NAME` (14 entries, includes `SleepUntil`, `Invite`); `cognition/motivated/src/options.rs` l. 411 (excludes `SleepUntil`) | A complete targeted offer would otherwise be drawn by chance by the generic offered band. |
| Clients | `clients/2d/scripts/intents.gd` `submit_offered` (complete offers are sent as offered); `clients/shared/settings/locale/en.po` `action.*`, `action.*.done` | A complete targeted offer needs only locale strings, shared by both clients. |
| LDL | `pr-lm-daily-life.md` §2.1, D-LDL-1, C3 scripted model | LDL changes no System Pack (I-LDL-1); the LM seat gets `sleep` in its act enum only when the world offers it *available*; LDL's `night` trigger needs a `sleep`/`sleep-until` affordance "available or refused". §7. |

### 2.2 Findings

- **F-s-1.** The change is one branch of one function (`allowed`), plus the invitation. Because `validate` and
  `offered` both call `allowed`, no second evaluator appears, and every controller sees the verdict in its
  affordances (`ENGINEERING_RULES.md` §8: the server answers `PermissionDenied`).
- **F-s-2.** An explicit Interaction List rule must keep winning (`Ruling::Rule`), so an author can still open an inn,
  a hostel or a guest room to anyone (the `guest-room` cell of `tests/where.rs`).
- **F-s-3.** In a world with `home` absent and `own_home_only: true`, nobody has a home, so nobody could sleep at a
  residential place. That is a configuration error, not a world state. The observable rule is fixed in §3.1 rule 4
  (refused by name `own-home-needs-home` if the load can see the composition; otherwise only rule-permitted places
  admit sleep, documented and tested). S0 only records which of the two forms the code can take.
- **F-s-4.** The rule and P-10. Under LT-s an invited guest sleeping away is legitimate. P-10 counts "sleeps outside
  one's own home (`slept_away`)" (parent §7.5). Q-LTs-7 asks that P-10 count invited nights separately; rule runs
  stay at 0 either way, because rule controllers never invite (§1.3).

### 2.3 What Market Town would do under the rule (why it stays off there)
- 11 of 12 people have `home: { place: apartments }` (HOME-b). The wanderer (`worlds/market-town/people/wanderer.yaml`)
  has no `home:` section, and his routine ends `{ from: "21:00", place: apartments, label: stay }`.
- `apartments` is Market Town's only `residential` place, and `configure/sleep.yaml` has no rule. So today the wanderer
  may sleep at The Flats; with `own_home_only: true` he could not. Turning the rule on in Market Town would change its
  behaviour and its goldens (I-LT-1), so this PR leaves it off there. Social Café and Lakeside do not install `sleep`.
  The only other world installing `sleep`, `tools/cli/tests/worlds/commute-town`, has no `home` and is unaffected.

---

## 3. Design

### 3.1 The rule (`systems/sleep/src/place.rs`)

```text
a rule matches                 what the rule says                                (unchanged)
no rule, default: forbid       no                                                (unchanged)
no rule, otherwise             the place is tagged residential, and
                                 own_home_only is false                       →  yes   (today's rule)
                                 own_home_only is true, and
                                   home_of(person) == place                   →  yes   (own home)
                                   person holds an unexpired invitation
                                     to stay at place                         →  yes   (invited guest)
                                   otherwise                                  →  no    PermissionDenied
```

1. `own_home_only` is read from the parameters in force for (person, place) (`terms`), so it can be regional.
2. "Own home" is exactly `home_of(world, person) == Some(place)`. The tag is still required: a home that is not tagged
   `residential` is not a place to sleep by this pack's default rule (`pr-home-pack.md` Q7: homes do not depend on
   sleep's vocabulary; sleep does not infer sleepability from homes). An author who wants it adds the tag or a rule.
3. An invitation is unexpired while `now < until` (§3.2). A sleep accepted under it runs to its own alarm; the
   invitation's expiry does not wake anybody.
4. **A world with the rule on and no `home` (review #836 N1, decided here).** With `home` not installed, `home_of` is
   `None` for all, so under `own_home_only: true` nobody has a home and nobody can invite. The behaviour is fixed as
   follows. If the section's load can see the world's composition, a world whose `configure/sleep.yaml` turns
   `own_home_only` on anywhere while `home` is not in its `systems:` is **refused by name at load,
   `own-home-needs-home`**. If S0 finds the load cannot see the composition, the world loads and **only places that an
   Interaction List rule permits admit sleep**, and that behaviour is documented in `systems/sleep/README.md` and
   tested by a `where.rs` cell. Either way the observable rule is settled by this design; S0 records which form the
   code takes.
5. The refusal is `PermissionDenied`, the existing code for "not allowed here". No new code: clients already show
   `reason.permission_denied`, and LDL already treats a refused `sleep` as absent from the act enum.
6. **Check order in `validate`, with CC-d (review #836 C1).** `may_sleep` today checks, in order: 1 payload, 2 a
   living Person and no target, 3 not already asleep (`Busy`), 4 located, 5 bounds (`OUT_OF_BOUND`), 6 the place
   (`PermissionDenied`). LT-s changes only step 6 (the rule above lives inside `allowed`). CC-d
   (`pr-cc-d-speaking-time.md` §4.3, Q-CCd-8 (A)) adds a refusal `Busy` while the person is speaking. **The order is:
   the static place permission (step 6) first, then CC-d's transient speaking `Busy` (a new step 7).** So an offer
   to sleep in a stranger's house reads "not allowed here", not "busy". The existing step 3 (already asleep) stays
   where it is. The offers follow the same order (`offered` reports `PermissionDenied` before a speaking `Busy`).
   **Whichever of LT-s and CC-d lands second inherits this order and adds a test of it** (a speaking person at a
   stranger's home is refused `PermissionDenied`; a speaking person at their own home is refused `Busy`).
7. **The two reads are independent (C1).** `home` is a **hard, read-only crate dependency** of `sleep`
   (`home_of`, `residents_of`; no system dependency, the `messages` precedent). `conversation` stays **optional** for
   `sleep`, as CC-d's C2 requires: types and `is_speaking` only, inert in a world without it. Neither read writes
   anything, and neither pack learns that `sleep` reads it.

### 3.2 The invitation (`sleep` owns it) [Q-LTs-2, Q-LTs-3, Q-LTs-4]

```text
provides    invite-to-stay { }      target: the guest. Asked by the host.
emits       invited-to-stay         { host, guest, place, until }: audience participants (host, guest);
                                    biography configurable (off), like fell-asleep
owns        StayInvitations         on the guest: [(place, host, until)], at most one per place,
                                    reduced from invited-to-stay by this pack alone
discloses   StayInvitations         to the guest alone (the host has the fact)
```

**`validate` order** (refusal in brackets), mirroring `may_sleep`'s numbered style:
1. payload decodes [`PreconditionFailed`];
2. the actor is a living Person and there is a target that is a living Person, not the actor
   [`NoSupportedInteraction`];
3. the actor is located, and `own_home_only` is in force for the actor at that place [`NoSupportedInteraction`:
   where the rule is off, nobody needs an invitation];
4. the actor lives there: `home_of(actor) == here` [`PermissionDenied`];
5. the guest is in the same place [`TooFarAway`; spatial requirement same Place, declared on the offer];
6. the guest does not live there [`NoSupportedInteraction`: a resident needs no invitation].

**Which party's terms govern (review #836 N4).** The parameters are regional and resolved per (person, place). Both
parties' terms are resolved **at the same place, the host's home**. The invitation is governed by the **host's**
terms there: check 3 reads the host's `own_home_only`, and `until` uses the host's `morning_minute`. Whether the guest
may then sleep is `allowed` with the **sleeper's** terms at that place, as for every sleep. If a world sets the
parameter per actor class so that the two differ, the outcomes are: the host's terms off → no invitation is offered;
the guest's terms off → the guest may sleep there anyway (today's rule applies to them), so the invitation is moot.
A `where.rs` cell covers one such regional split.

**`resolve`.** `until = morning_after(now, terms(host, here))`. **The edge of the morning (review #836, Q-LTs-3):**
`morning_after` gives the first `morning_minute` that lies strictly more than `shortest_minutes` after `now`. With the
defaults (07:00, 15 minutes), an invitation made at 06:40 lasts 20 minutes, until 07:00 that morning. One made at
06:45 or later rolls to 07:00 the next day, and one made at 07:01 lasts almost a full day. That is "tonight" in the
ordinary sense, and an invitation made in the last minutes before the morning is a short one. S2 tests both sides of
the cut-off. States `invited-to-stay`. The reduction inserts or
replaces the guest's entry for that place and drops every entry whose `until ≤ now`, so the component cannot grow
without bound. A second invitation to the same place refreshes `until`; invitations to two homes coexist.

**Offers.** `offered(world, observer, Some(target))` returns a **complete** `invite-to-stay` with
`SpatialRequirement` same Place exactly when checks 2–6 would pass; otherwise nothing (a refused targeted offer to
every person in every room would be noise). With no target, the existing `sleep`/`sleep-until`/`wake` offers are
unchanged.

**Disclosure.** The guest's `stay-invitations` record lists `{ place, until }` (not the host, which the fact carries),
to the guest alone, as `sleep-terms` is disclosed to oneself. So a controller knows it may sleep there without a
second route to anyone's home (the host's home is disclosed to the host only, `pr-home-pack.md` §7; the guest learns
*this* place is one they may sleep in because they stand in it and were told).

**Persistence and restart.** `StayInvitations` is a reduction of `invited-to-stay`, stored in the snapshot and rebuilt
by replay. Nothing is time-driven: expiry is a comparison with `now`, so no Process or schedule entry is needed, and a
restart at any instant gives the same answers.

**Why `sleep` owns it** (Q-LTs-2). It is a permission to sleep at a place, and I-LT-7 says `sleep` alone owns where
sleep is accepted. `home` would need runtime state and an act, which its r1 rules out ("nothing changes a home at
runtime") and which belongs to households (A-2). `group-activity`'s invitation is an activity, carries a slug that
pack never interprets, and lasts one hour.

### 3.3 Versions and schema [Q-LTs-6]
- `SleepSystem::VERSION` 2 → 3 (a new action, fact and component; results change in worlds that turn the rule on).
- The section's `CONFIGURED_SCHEMA_VERSION` and `COMPONENT_SCHEMA_VERSION` 2 → 3 (the resolved section gains a field).
  A pre-LT-s save is refused at resume by name, as the N2 precedent does, proven on a base-build fixture
  (`tools/cli/tests/fixtures/pre-n2-market-town/` is the pattern).
- Market Town's 2-day run: summary identical except the lines that carry the configuration fact's fingerprint and the
  version; every journal row after genesis byte-identical (the N2 method).

### 3.4 The two gate questions
- **3D embodied client.** A player walks into a friend's home, targets them and presses interact; the server offers
  `invite-to-stay` to the host only, and answers `sleep` with the verdict. Nothing depends on geometry. **Yes.**
- **2D and 3D share it with no duplicated logic.** Both submit the offered intent and show locale strings from the
  one shared file; neither evaluates who lives where. **Yes.**

### 3.5 The reuse question, both halves
- **Reinventing a wheel?** The rule reuses `home`'s read API and `sleep`'s Interaction List machinery; the invitation
  reuses `morning_after`. No library models "permission to stay the night"; access-control libraries (e.g. Casbin,
  Apache-2.0) evaluate policies over subjects and objects but would put a second policy engine beside the Interaction
  List (`ARC-63`), which already decides `sleep` by actor and place. Declined; no new dependency.
- **Forcing a wheel?** Reusing `group-activity`'s invitation was considered and declined (§3.2): it would bend an
  activity invitation into a lodging permission.

---

## 4. Invariants this PR keeps

- **I-s-1 (= I-LT-7).** `sleep` alone decides where sleep is accepted and alone writes `StayInvitations`. It reads
  `home` only through `home_of` and `residents_of`. `home` is unchanged.
- **I-s-2 (= I-LT-6, I-LT-1).** With `own_home_only` false (the default), every world behaves as today: journal rows
  identical; only the version/configuration fingerprint lines move (Q-LTs-6).
- **I-s-3.** One function (`place::allowed`) decides for `validate` and for the offers.
- **I-s-4.** An explicit Interaction List rule outranks the default rule, own-home included.
- **I-s-5.** No controller takes `invite-to-stay` by chance.
- **I-s-6.** No LM prompt, trigger or memory change (I-LDL-1; parent §1.3). No paid model call (I-LT-9).
- **I-s-7.** In `sleep`'s validate and offers, the place permission (`PermissionDenied`) precedes CC-d's speaking
  `Busy`; `home` is a hard read-only dependency and `conversation` stays optional (§3.1 rules 6–7, §7.1).

---

## 5. Tests and their owners

| Failure class | Owner | Test |
| --- | --- | --- |
| The rule table: own home, another's home, invited, invitation expired, unresidented residential, a rule permitting, a rule forbidding, parameter off | Integration in `systems/sleep/tests/where.rs` (extend its table) | every cell, for `sleep` and `sleep-until`, via `validate` and via the offers |
| Invitation validate order and offers | Integration in `systems/sleep/tests/refusals.rs` and a new `tests/stay.rs` | each refusal by number; the offer appears exactly when it would pass |
| Persistence: restart mid-sleep and mid-invitation; replay | `systems/sleep/tests/integrity.rs` pattern (persistence dev-dependency) | snapshot and replay equal; expiry by `now` across restart |
| Real-binary lifecycle: create → load → act → refuse → persist → restart → verify | `tools/cli/tests/sleep_home.rs` (new), the `home.rs` `kill_and_resume` pattern | §1.2 |
| Market Town parity (parameter off) | the N2 journal-row method, base build vs this tree | 2 days, seed 7 |
| Old save refused by name | `tools/cli/tests` fixture pattern of `pre-n2-market-town` | a pre-LT-s save refused as drift |
| Chance-pick exclusion | `cognition/rule-controller` and `cognition/motivated` existing tests of `DECIDED_BY_NAME` / options | a rule run in the fixture town with the rule on: zero `invited-to-stay` |
| Crate isolation | a structural test in `systems/sleep/tests` (the `bodies/tests/isolation.rs` pattern) | only `home_of`, `residents_of` used |
| Real-LLM Gate | **NOT REQUIRED** in this PR (no paid call, I-LT-9). The LM's use of invitations is first observed in H4-0, owned by the experiments lane | — |
| Terminal CI | impact-selected CI on the exact final head | — |

Mutants (each must turn a named test red; recorded in §11):

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-s1 | `allowed` ignores `own_home_only` (residential for all) | `where.rs` "another's home" cell |
| M-s2 | own home checked by `residents_of(place).contains(person)` but the tag requirement dropped | `where.rs` untagged-home cell |
| M-s3 | an expired invitation still admits | `stay.rs` expiry case; the S3 after-morning step |
| M-s4 | a non-resident may invite | `stay.rs` check 4 |
| M-s5 | the offer omitted but `validate` accepts (or the reverse) | `stay.rs` offer/validate agreement over every case |
| M-s6 | `invite-to-stay` removed from `DECIDED_BY_NAME` | the rule-run zero-invitations check |
| M-s7 | an Interaction List rule no longer outranks own-home | `where.rs` `guest-room` (rule permit) cell |
| M-s8 | the reduction keeps expired entries | `stay.rs` bounded-component case |
| M-s6b | `invite-to-stay` removed from `motivated`'s chance-pick exclusion (`options.rs`) | S3's `motivated` run: offers > 0, then zero invitations (review #836 C2) |
| M-s9 | expiry tested as `now <= until` instead of `now < until` | `stay.rs` and S3: restart at exactly `until`, refused after, admitted just before |
| M-s10 | the fact or the `stay-invitations` record is disclosed beyond host and guest | `stay.rs` third-person case: a third person in the room perceives neither |
| M-s11 | an invitation admits at a place other than its own (the place key ignored) | `stay.rs` two-homes case: a guest invited to A and B is refused at a third home C |
| M-s12 | validate check 6 dropped, so a resident can be invited to their own home | `stay.rs` check 6 case; offer absent for a housemate |

---

## 6. Commit plan

Each commit tracks implementation, validation and review separately. Commit with `git commit -F`.
Evidence for every checked item is in §11.1; an open Review item waits for the independent review.

### S0 — Base and re-audit (Markdown only)
1. **Goal.** Confirm LDL merged and the base; record the form of §3.1 rule 4; re-read LDL's merged renderer for targeted offers.
2. **Scope.** §11 only.
3. **Plan.**
   - [x] Implementation: record the base; confirm LDL's merge commit; record how LDL's merged `situation.py` lists a
     complete targeted offer (it must appear as an ordinary numbered offer; if it is filtered, record it, do not
     change cognition); **record whether LDL's renderer shows the guest the `invited-to-stay` fact or the
     `stay-invitations` record as an in-world line (review #836 N2). If it filters unknown fact kinds, the guest is
     never told, only sees `sleep` become available: record it under I-LDL-1 without changing cognition, and list it
     as a known limitation for H4-0;** record which form §3.1 rule 4 takes (load-time refusal possible or not);
     record whether CC-d has landed and which commit must therefore add the §3.1 rule 6 order test; confirm no other
     caller of `place::allowed`.
   - [x] Validation: N/A (no code).
   - [ ] Review: each finding against §3; contradictions become recorded deviations.
4. **Validation.** None.
5. **Acceptance.** §11 holds the base, LDL's merge, and the form of §3.1 rule 4 with citations.
6. **Edge cases.** LDL not merged → stop; this PR's implementation waits (parent Q-LT-14 and §6).
7. **Commands.** `git log`, `grep`.
8. **Boundary.** Markdown only.

### S1 — The own-home rule (parameter, `allowed`, version)
1. **Goal.** §3.1 and §3.3, without invitations, so the rule and its parity are reviewable alone.
2. **Scope.** `systems/sleep/src/interactions.rs` (`own_home_only: bool = false`), `place.rs`, `system.rs` (version),
   `Cargo.toml` (`mineworld-home`, commented as the `messages` precedent), `lib.rs` docs, `README.md`,
   `docs/reference/interaction-list.md`, the regenerated `configure-sleep` schema, `docs/MODULE_SPEC.md`, the ARC
   record (A-7 adoption).
3. **Plan.**
   - [x] Implementation: the parameter; the branch in `allowed`; versions 3; the old-save refusal.
   - [x] Validation: `where.rs` table extended (own home, another's, unresidented, rule permit/forbid, parameter off);
     the pinned-defaults test updated; Market Town parity (journal rows identical); pre-LT-s save refused by name;
     M-s1, M-s2, M-s7 caught.
   - [ ] Review: `allowed` is still the only evaluator; no write to `home`; the regional parameter resolves per
     (person, place) as the others do.
4. **Validation.** As above; `cargo test -p mineworld-sleep`, the CLI `sleep_until`, `decisions` and `home` tests.
5. **Acceptance.** All cells as §3.1; parity as §3.3.
6. **Edge cases.** §3.1 rule 4 in the form S0 recorded; a person whose home is the place but is asleep elsewhere —
   irrelevant, `allowed` is asked about where they are; if CC-d has landed, the rule 6 order test is added here.
7. **Commands.** `cargo test -p mineworld-sleep`, clippy `-D warnings`, fmt; parity through
   `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`.
8. **Boundary.** The rule only.

### S2 — The invitation
1. **Goal.** §3.2: `invite-to-stay`, `invited-to-stay`, `StayInvitations`, offers, disclosure, chance-pick
   exclusion, locale.
2. **Scope.** `systems/sleep/src/action.rs`, `event.rs`, `component.rs`, `system.rs` (validate/resolve/react),
   `offer.rs`, `interactions.rs` (`FactDecl` for `invited-to-stay`, narrowest participants), `place.rs` (the
   invitation branch); `cognition/rule-controller/src/paced.rs` (`DECIDED_BY_NAME` 14 → 15),
   `cognition/motivated/src/options.rs`; `clients/shared/settings/locale/*`; docs.
3. **Plan.**
   - [x] Implementation: as stated.
   - [x] Validation: `stay.rs` (validate order 1–6; offer iff validate passes; refresh; two homes; expiry on both
     sides of `until` and of the `morning_minute` cut-off; bounded component; a third person in the room learns
     nothing; a guest invited to two homes may sleep at each and at no third); restart/replay in the `integrity.rs`
     pattern; controller tests: no chance invite by `rule` or `motivated`; M-s3 … M-s6, M-s6b, M-s8 … M-s12
     caught.
   - [ ] Review: the fact's audience is participants only; nothing discloses a third person's home; `until` is
     `morning_after`, not a new instant rule.
4. **Validation.** As above.
5. **Acceptance.** Every case passes; the mutants are red.
6. **Edge cases.** Host and guest in the same home but the guest also lives there → no offer (check 6). The guest
   leaves and returns before `until` → still invited. The host dies → the invitation stands until `until` (no
   liveness claim, as `home`); recorded. The host later moves out (not possible today: a home cannot change at
   runtime, `pr-home-pack.md` §6; A-1 would add it) → the same: the invitation stands until `until`, and A-1's design
   must decide whether a move ends it (review #836 N5).
7. **Commands.** `cargo test -p mineworld-sleep -p mineworld-rule-controller -p mineworld-motivated` (crate names
   per their `Cargo.toml`), clippy, fmt.
8. **Boundary.** sleep, the two exclusion lists, locale.

### S3 — Real-binary lifecycle and evidence
1. **Goal.** §1.2's checkpoint.
2. **Scope.** `tools/cli/tests/sleep_home.rs`, a fixture world `tools/cli/tests/worlds/sleep-home/` (two homes, a
   street, three people as §1.2, `configure/sleep.yaml` with `own_home_only: true`), §11 evidence.
3. **Plan.**
   - [x] Implementation: the fixture and the test, following `home.rs` `kill_and_resume` (server, client join,
     intents, SIGKILL, restart) and two-process identity plus `mineworld replay`.
   - [x] Validation: the scenario; byte identity across processes and after kill/restart; replay; a headless run of
     the fixture for 3 days with `rule` seats and again with `motivated` seats. Each run **first asserts that
     `invite-to-stay` was offered more than 0 times** (a seat stood at home with a non-resident present; the fixture's
     routines put a visitor in a home in the evening, and the count is read from the offers the seats were given),
     **then** asserts zero `invited-to-stay` and every `fell-asleep` at the sleeper's own home (the P-10 rule-run
     bound; review #836 C2). M-s6 and M-s6b are planted here and caught.
   - [ ] Review: the test cannot pass vacuously (it counts a `PermissionDenied`, an `invited-to-stay`, a guest's
     `fell-asleep` and the offer count before comparing, `ARC-23`).
4. **Validation.** As above.
5. **Acceptance.** §1.2 observed; evidence rows with counts and wall time in §11.
6. **Edge cases.** Restart exactly at `until`: `now < until` is false after, true before; tested on both sides.
7. **Commands.** `cargo test -p mineworld-cli --test sleep_home`, through `with-slot.sh`.
8. **Boundary.** Tests, fixture, evidence.

---

## 7. Fit with LDL (read from `pr-lm-daily-life.md` and its implementation worktree)
- **No shared files.** LDL changes only `cognition/lm-controller/` (C1–C4: `situation.py`, `prompt.py`, triggers,
  logs, tests). LT-s changes `systems/sleep`, two rule-controller exclusion lists, locale and docs. No merge conflict
  is expected; S0 re-checks against LDL's merged diff.
- **LDL's assumptions still hold.** LDL "renders the world's verdicts and computes none" (I-LDL-1). Under LT-s the
  verdict at a neighbour's house is "refused", so LDL omits `sleep` from the act enum there (its existing rule:
  `sleep_offered` only when *available*). LDL's `night` trigger needs a sleep affordance "available or refused", which
  LT-s keeps (refused offers are still listed). LDL's scripted Gate model goes home and sleeps at "my home", which
  LT-s always permits.
- **LDL's Gate is unaffected.** It runs Market Town (`mt-jobs-resp`), where `own_home_only` stays false.
- **What an LM seat sees new, only where the rule is on.** A host standing at home with a non-resident sees a numbered
  `invite-to-stay` offer targeting that person; a guest sees the `invited-to-stay` fact and may then sleep there. Both
  are in-world channels (`realism-first`). Whether models use them is first measured in H4-0 (Q-LTs-7, P-10).
- **Stray LM invitations (review #836 N3).** At a gathering at home, an LM host is offered one numbered
  `invite-to-stay` per non-resident present. H4-0's pre-registration (the experiments lane's) should expect stray
  invitations and report them, together with Q-LTs-7's `slept_as_guest`.
- **The guest must be told in-world (N2).** S0 checks that LDL's renderer shows the guest the `invited-to-stay` fact
  or the `stay-invitations` record. If it does not, that is recorded as an H4-0 limitation under I-LDL-1, not fixed
  here.
- **Order.** LT-s's implementation starts after LDL merges (parent Q-LT-14); this design is frozen before that.

### 7.1 Cross-design note for CC-d (`pr-cc-d-speaking-time.md`) — read by the CC-d implementation session
Two designs add a read to `sleep`'s `validate` (review #836 C1):
- **LT-s** reads `mineworld_home::home_of` / `residents_of`, inside `place::allowed` (step 6 of `may_sleep`).
- **CC-d** (Q-CCd-8 (A)) reads `mineworld_conversation::is_speaking` and refuses `Busy` while the person is speaking.

Binding on both implementation sessions:
1. **Order.** The static place permission (`PermissionDenied`, step 6) comes **before** CC-d's transient speaking
   `Busy` (step 7). The existing "already asleep" `Busy` (step 3) is unchanged. The offers report in the same order.
2. **Independence.** `home` is a hard, read-only crate dependency; `conversation` stays optional (CC-d's C2:
   `is_speaking` answers `false` in a world without it). Neither read writes anything; neither adds a system
   dependency to `sleep`'s declaration.
3. **Whoever lands second** keeps this order in `may_sleep` and `offered` and adds the order test: a speaking person
   at a stranger's home under `own_home_only` is refused `PermissionDenied`; a speaking person at their own home is
   refused `Busy`. Neither session reorders `may_sleep` silently.

LT-a (`pr-lt-a-occupancy.md` §10) carries a pointer to this note.

---

## 8. Execution contract (filled, not approved)

```text
PROJECT / PR:            research-use — LT-s "sleep only at one's own home or as an invited guest" (Step LT,
                         pr-large-towns.md §6; home pack A-7 for sleep). One PR, commits S0–S3.
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-lt-s-sleep-home.md (this file)
RELATED / BINDING DOCS:  pr-large-towns.md (FROZEN r4: F-LT-6, Q-LT-14, §6, §7.5 P-10, §14.1); pr-home-pack.md
                         §§7–8 and A-7; pr-lm-daily-life.md (FROZEN r2); CLAUDE.md; docs/CORE_CONCEPTS.md;
                         docs/ENGINEERING_RULES.md; docs/ENGINEERING_STANDARDS.md; docs/MODULE_SPEC.md (sleep);
                         ARC-63, ARC-283, ARC-370, ARC-373, ARC-28
IMPLEMENTATION BASE:     origin/main at the PR's start, after LDL has merged; recorded in its handoff
APPROVED SCOPE:          §1.3; nothing in §1.4
FROZEN INVARIANTS:       §4 (I-s-1 … I-s-7) and the parent's I-LT-1, I-LT-6, I-LT-7, I-LT-9
APPROVED SEQUENCE:       S0 → S1 → S2 → S3 (§6)
VALIDATION BUDGET:       unit/integration/static unrestricted; real-binary and parity runs through
                         /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh, each ≤ ~15 min, total
                         ≤ ~1 h wall; no local full-workspace run while other lanes are active (CI is the gate);
                         no paid model call (I-LT-9)
REQUIRED LIVE DOCS:      this file §11
HANDOFF FILE:            .structured-coding/plans/research-use/handoff-lt-s.md (created by the implementation
                         session)
ENDPOINT AUTHORITY:      implementation + local validation: authorized once LDL has merged
                           source: operator ruling 2026-12-13, "全部照建议，审过即定稿", relayed by the coordinator,
                           with review #836 PASS-WITH-NITS folded in (r2); the parent's §14 and Q-LT-14 (LDL first)
                         semantic commits: authorized
                           source: same; working rules §14
                         branch push / PR create-update: authorized for the implementer's own feature branch;
                         never force-push, never push main
                           source: operator grant 2026-11-27 (CLAUDE.md §3.4)
                         CI repair to review readiness: authorized
                           source: CLAUDE.md §3.4; working rules §21
                         merge: never by the implementation session; the primary merges only under CLAUDE.md
                         §3.4's conditions
IMPLEMENTER MODEL:       Opus (parent Q-LT-10)
POST-MERGE SYNC OWNER:   the primary owns pr-large-towns.md §6/§15, pr-home-pack.md's A-7 pointer and overall.md;
                         the implementation session owns this file's §11, merge identity, evidence and deviations
NORMAL STOP CONDITION:   LT-s READY FOR OPERATOR REVIEW — DO NOT MERGE
STOP CONDITION:          S0–S3 complete + their validation + PR opened + impact-selected CI green on the exact
                         final head
MATERIAL-DEVIATION STOP: any change to §3's contracts beyond the operator's §9 answers, to §4, or to the parent's
                         frozen sections
MERGE AUTHORITY:         never without explicit authorization
```

---

## 9. Questions for the operator (all ruled as recommended, 2026-12-13; see the header)

A property of P-10 the experiments lane should know (review #836, Q-LTs-7): where `own_home_only` is on, an
uninvited sleep away from home is refused by the world, so the uninvited `slept_away` count is **0 by construction**.
P-10 then tests that the rule is on and enforced, not people's behaviour.

| # | Question | Options | Recommendation |
| --- | --- | --- | --- |
| **Q-LTs-1** | Should the rule be on by default, or opt-in per world? | **A.** Opt-in: `own_home_only` defaults to false; Larkfield sets it true. **B.** On by default in every world with `home` | **A.** On by default would stop Market Town's homeless wanderer sleeping at The Flats (§2.3), changing Market Town against I-LT-1/I-LT-6. Turning it on there later is a content decision (house or invite the wanderer) |
| **Q-LTs-2** | Who owns the stay invitation? | **A.** `sleep` (it is permission to sleep; I-LT-7). **B.** `home` (hosting as household business). **C.** Reuse `group-activity`'s `invite` with a kind | **A.** B gives `home` runtime state its r1 rules out and pre-empts A-2; C makes `sleep` interpret another pack's slug and inherit a one-hour activity lifetime |
| **Q-LTs-3** | How long does an invitation last? | **A.** Until the next morning (`morning_minute`, 07:00 by default), the instant `sleep-until` uses. **B.** Until the host withdraws it (needs a withdraw act). **C.** Until the guest leaves the place | **A.** "Stay tonight" is the ordinary meaning, needs no extra act, and a guest who steps out and returns is still welcome |
| **Q-LTs-4** | Who may invite? | **A.** Any resident, no housemate consent. **B.** Every resident must agree | **A** for this PR, with the veto recorded as gap G-LTs-1 for households (A-2). Consent needs a household model that does not exist |
| **Q-LTs-5** | Under the rule, may anyone sleep at a `residential` place where nobody lives (an empty cottage)? | **A.** No: refused unless a world rule permits (an inn is a rule). **B.** Yes: empty homes stay open | **A.** Sleeping in an empty house that is not yours is squatting; an author who wants an inn writes one rule |
| **Q-LTs-6** | `sleep` v3 and section schema 3 move Market Town's genesis/configuration fingerprint while every journal row stays identical. Within I-LT-1? | **A.** Yes, as N2 (`e0f22c7b0`). **B.** No | **A.** The repository's precedent; the journal rows prove behaviour did not move |
| **Q-LTs-7** | Gate P-10 counts "sleeps outside one's own home". Should a night as an invited guest count toward `slept_away`? | **A.** No: LT-f counts it as `slept_as_guest`, reported, not gated; `slept_away` keeps the ≤ 2 % gate for uninvited nights (which LT-s makes impossible where the rule is on, so the gate then checks the rule). **B.** Yes: every night away counts | **A.** An invited night is normal life; B would penalise the behaviour the rule exists to allow. Rule runs are 0 either way |

---

## 10. Gaps raised
- **G-LTs-1.** No withdrawal of an invitation and no housemate veto (Q-LTs-4); owner: households (A-2).
- **G-LTs-2.** No beds: sleep is per place, not per furnishing (LDL §2.1). A guest needs no bed of their own here.
- **G-LTs-3** (r4). The 3D client has no list of invitations, neither these nor `group-activity`'s; owner: the 3D client.

---

## 10a. Revision r4 (2026-12-26): the invitation stands in view of both

`DESIGN FROZEN (operator approved 2026-12-29, item 19c)`

**Approved by / evidence.** The operator, 2026-12-29: "全部同意", then of the page that holds the question, as recommended:
"方向基本都同意，但是要注意generic 不要hardcode" ("I agree with nearly all of the direction, but mind that it is generic, do not
hardcode"). §10a.11 checks the condition. #977 and #980 are merged, so `sleep` becomes version 5 (§10a.5), §10a.10 applies, and
the code lands in the common window for changes that end older saves. **Until its code is merged no world and no run sets
`own_home_only`.**

**Source.** The red-team review of #977, F5. For `group-activity` the operator ruled on 2026-12-22 that whoever
invites sees whom, to what, until when, and whether they declined, and that a repeated `invite` stays accepted and
replaces the entry (`ARC-398`, F-MT2-9; `pr-mt2-drive-occasions.md`). r2 was frozen before that. r4 applies the same
rule here (coordinator, 2026-12-26). The first version refused a repeat and hid the offer; both are withdrawn.

### 10a.1 What is missing
- **The host** is told once, by the fact `invited-to-stay`. After that nothing they perceive says that the invitation
  stands.
- **The guest** holds `stay-invitations`, and `sleep` discloses it to them, but no client and no controller reads it.
  They too are told once, and then only find `sleep` among what they may do.

### 10a.2 What each of them perceives

| Who | Record | One entry for each | Fields of an entry |
| --- | --- | --- | --- |
| host, alone | `sent-stays` (new), `{ sent: [...] }` | guest and place | `guest`, `place`, `until`, `wording` |
| guest, alone | `stay-invitations`, `{ stays: [...] }` | host and place | `host` (new here), `place`, `until`, `wording` (new) |

- An entry is shown while now is before its `until`. With no such entry the record is absent.
- The two records mirror each other: each entry of a host is one entry of the guest, with the same `until`.
- The host's record does not say whether the guest came, slept or left. The host sees that when they are there.
- Nobody else perceives either record, a housemate included.

**The words.** `sleep` words each entry itself (`ARC-396`), as `recollection` discloses each of its rows with its
owner's `wording`. They state a fact: no advice, no reminder, no request (`ENGINEERING_RULES.md` §23, E-3).

```text
host    I invited {guest} to stay the night at {place}, until {until}.
guest   {host} invited me to stay the night at {place}, until {until}.
```

`until` is an instant reference, which every reader writes with its day: "until Day 3 07:00". An hour alone would
mislead, since an invitation can last almost 24 hours. The guest's sentence is the fact's own; the host's names the
place, where the fact says "here", because they may read it elsewhere.

| Reader | How it shows an entry |
| --- | --- |
| language-model person | the `wording`, one line for each entry, in the part of the prompt about their own situation |
| outside agent | two lists about oneself, `sent_stays` and `stays`, with the fields and the worded line; left out when empty, and paged under the size cap like `sent_invitations` |
| player, 2D | a row in the panel that lists invitations, from the fields and the shared locale, with day and time (`day_time`, not `clock`). Not from the `wording`, which is English only |
| player, 3D | nothing: see §10a.7 |

- The controller gets one reader for any record about oneself whose entries carry a `wording`; it names no component of
  `sleep`. `recollection` keeps its own section and is left out of it. No other record carries one today, so a prompt
  without these two records is byte for byte what it was.
- A record prompts nobody to think: r4 adds no trigger.
- `group-activity`'s own lines still show the hour without its day. Its invitations last one hour, so that misleads only
  around midnight. Not changed here.

### 10a.3 Asking again
Unchanged from r2: `invite-to-stay` stays listed, a repeat is accepted, states its fact and replaces the entry of the
same host, guest and place on both sides. Nothing is refused because an invitation stands. The host sees that it
stands and decides.

### 10a.4 Two hosts in one home
Any resident may invite (Q-LTs-4), and two hosts can have different mornings where a class of persons has its own
`morning_minute`. r2 keeps one entry for each place, the newest, so Bea's invitation until 07:00 would overwrite
Ann's until 09:00: the guest would be refused a bed at 08:00 while Ann still reads "until 09:00". With one entry for
each host:

> the guest may sleep there while **any** entry for that place stands, so until the latest of them

### 10a.5 Ownership, scheduling, version
- **Owner.** `sleep` owns the new component `SentStays` on the host. It is a reduction of `invited-to-stay`, written
  beside the guest's. Ended entries are dropped on writing and never disclosed, so neither component grows without
  bound.
- **The pattern** is `group-activity`'s `SentInvitations`. The code is not shared: that one has kinds, answers and
  declines, and `sleep` has none of them.
- **Scheduling (`ARC-398`).** The host's offer needs no occasion, since it does not change. An entry that ends, however,
  leaves what its holder perceives with no fact, and `ARC-398` counts that: a pack must name the first instant at which
  anything it shows changes with time alone. `group-activity` names it for both sides. So `next_offer_change` also names
  the earliest `until` of the person's own entries, host or guest, wherever they are, awake or asleep: the entries are
  asked before the function returns early for somebody asleep or nowhere. The instant itself is never shown. (#977
  corrects this for the guest's entries with or without r4; r4 adds the host's.)
- **Controllers.** `rule` and `motivated` still never ask by chance, and `drive` does not know the action.
- **Version.** #977 merged first with version 4, so `sleep` becomes version 5, which costs:
  - older saves of worlds with `sleep` refused a second time; shared with the other changes of the window;
  - `tools/cli/tests/fixtures/visitor-in-flats/market-town` recorded again, and `client_3d_undrawn` run by hand;
  - "is v4 here" in `sleep_home.rs` and the pinned version in `interactions.rs` changed;
  - a new fixture and test: a save of version 4 is refused by name and left unchanged.

  The section's schema does not change either way, so the `posture_life` file should not move again.

### 10a.6 Frozen text that r4 replaces

| Where | Frozen | With r4 |
| --- | --- | --- |
| §1.3 | the shared locale gains the action, its `.done` and the fact's line; "No client logic" | also the 2D panel's rows and their locale lines, the agent adapter's two lists, and the controller's reader |
| §1.4; I-s-6 (§4) | no change to language-model prompts | no change where neither record is present; triggers and memory stay unchanged everywhere |
| §3.2, `owns` | `StayInvitations` on the guest, "at most one per place" | one for each place and host; and `SentStays` on the host |
| §3.2, `discloses` | "to the guest alone (the host has the fact)" | each record to its holder alone |
| §3.2, `resolve` | "replaces the guest's entry for that place"; "A second invitation to the same place refreshes `until`" | the same for a second invitation by the same host; another host's is an entry of its own |
| §3.2, Disclosure | "lists `{ place, until }` (not the host, which the fact carries)" | lists the host as well, and the words |
| §3.1, who may sleep there | while the guest's entry for the place stands | while any entry for the place stands |
| M-s10 (§5) | "a third person in the room perceives neither" | also: neither of the two is shown the other's record |
| r3, §12.2 c | the earliest `until` the guest holds | the earliest `until` of the person's own entries, as guest or as host |
| `ARC-416`, point 3 (#977) | the guest's record "names places and instants, never a resident" | names the resident who asked as well: the guest was told by the fact |
| `ARC-416`, point 5 (#977) | the end of the guest's invitation is an occasion | the end of a host's entry as well |
| `MODULE_SPEC`, `invite-to-stay` (#977) | the guest holds "at most one for each home", shown as `{ stays: [{ place, until }] }` | one for each home and host, shown with `host` and `wording`; the host holds and is shown `sent-stays` |
| `ARC-398`, the owner table, row `sleep` (#977) | `sleep-until`'s two instants and the end of the guest's entry | also the end of a host's entry |

Unchanged: §3.2's check list, "exactly when checks 2–6 would pass" (with r3's additions), the length of an
invitation, and the test `nobody_asks_or_is_asked_asleep`.

### 10a.7 Not in r4
- **3D.** The 3D client has no list of invitations, neither for these nor for `group-activity`'s (gap G-LTs-3). A 3D
  player is told once, by the fact. They miss a reminder, not a reason: nothing is refused or hidden because an
  invitation stands.
- **A guest's "no".** A guest can say no in words, or not stay. An action to decline, which the host would then see as
  `group-activity`'s does, is possible later and needs a design of its own.
- Withdrawing an invitation, and a housemate's veto (G-LTs-1).

### 10a.8 Tests and mutants

| Test | Mutant it must catch |
| --- | --- |
| the host alone sees `sent-stays`, the guest alone `stay-invitations`; a housemate and a third person see neither | either record disclosed to whoever sees its holder |
| after asking, the offer is still listed; a repeat is accepted and leaves one entry on each side, with the new `until` | the old entry kept beside the new one |
| a second before `until` both entries are there; at `until` neither is | `<=` for `<` |
| two hosts with different mornings: two entries, the bed open until the later one, and refused at it | the entry keyed by place alone; the bed read from the first entry |
| the next occasion of host and guest is the earliest `until` of their own entries, also when they are apart | the host's entries left out; only the place where they stand asked about |
| asleep with an alarm at 09:00 and an entry until 07:00, for host and for guest: the next occasion is 07:00. Asleep with no entry: none | the entries asked after the early return for a sleeper |
| both records and their ends are the same after a restart | the host's entry dropped when the save is read |
| each entry's words, for host and guest, with day and time | host's and guest's sentence exchanged |
| language model: one line for each entry; without the records the prompt is unchanged, byte for byte; `recollection`'s rows are not shown twice | the reader that skips `recollection` made to include it |
| the 2D row and the agent's two lists: day and time shown; the lists left out when empty, and paged | `clock` for `day_time`; an entry removed |
| real binary: after SIGKILL host and guest still see it | none of its own |

### 10a.9 The operator's answer (19c)

| # | Question | Ruling, 2026-12-29 |
| --- | --- | --- |
| Q-LTs-8 | Do host and guest both see that an invitation to stay stands, and until when? As for ordinary invitations, the host may still ask again. | Yes, as recommended |

### 10a.10 The invited guest reads where they can sleep (#980, merged 2026-12-29)
#980 (`ARC-417`) tells a person, wherever they are, what they can do at places that are theirs: "The Flats (my home; I
can sleep there)". A guest who is away reads nothing of the kind about the host's home, because no pack names it as
theirs. `sleep` owns the invitation, so it answers `own_places` with the place of each entry that stands
(`OwnPlace::by::<StayInvitations>`). Its `uses` then says the same "I can sleep there" as anywhere, by `may_sleep_at`,
the rule that judges the request. The sentence names neither the host nor the end; both are in the guest's record
(§10a.2). It goes at `until`, which is already the guest's occasion (§10a.5). Nobody else is told. Tests, in a town with
`own_home_only`: a guest in the street reads it a second before `until` and not at it; a stranger never does. Mutant: an
ended entry still named.

`sleep`'s `uses` already judges by `may_sleep_at(...).is_ok()` on main, so it needs no other change.

### 10a.11 Generic, nothing hardcoded
- **Names.** No world, place or person is named in the code. A home is what `home` says it is; the tag of a place one sleeps in is
  the pack's own word (`SLEEPING_TAG`), which any world may give a place; the bed is `may_sleep_at`'s answer; the reader of the controller asks for a `wording` and names no component.
- **Numbers.** r4 adds none. The end of an invitation is the world's `morning_minute` (`sleep`'s section, minutes after
  midnight, by class of person), as in r2.
- **Proof.** The tests of §10a.8 run in a town made up for them, with names of its own, a home that is not called one, and
  `morning_minute` 540 for one host and 430 for the other. Mutant: 420 (07:00, Market Town's value) written into the code.

---

## 11. Ledger (live)

### 11.1 Evidence
- 2026-12-13, design session: the audit of §2 at `3b85e933e`; Market Town's wanderer and sleep configuration read from
  `worlds/market-town/people/wanderer.yaml` and `configure/sleep.yaml`; worlds installing `sleep` enumerated from every
  `world.yaml` in the tree (Market Town; the `commute-town` CLI fixture).

- 2026-12-24, S0, base `83d5da726`: LDL is merged and lists a complete targeted offer as an ordinary numbered one. The
  guest is told through the pack's own wording (§12.2 b). §3.1 rule 4 is a refusal at load (§12.2 e). CC-d had landed
  (§12.2 f). `place::allowed` had no caller outside `sleep`.
- 2026-12-24, parity (S1), before main was merged: Market Town, rule off, 2 days, seed 7, the base's binary against this
  one. PASS: all 2,918 journal rows after genesis are identical, and 7,900 of 7,901 facts. The other fact is `sleep`'s own
  configuration.
- 2026-12-26, on `116564753` merged with this branch and the licence repair of #974 (not part of this branch; without it
  no world of this repository starts), macOS, debug build:

| Check | Result |
| --- | --- |
| `mineworld-sleep` | PASS, 67 tests, 1 ignored |
| `mineworld-rule-controller`, `mineworld-motivated` | PASS, 185 tests, before the test of M-s6b was added; `mineworld-motivated` again with it: PASS, 71 tests |
| `mineworld-installed-systems` (wording gate and its fingerprint) | PASS, 10 tests |
| CLI `sleep_home` | PASS, 4 tests, 3.6 s: refusal, invitation, SIGKILL and resume; five days each of `rule` and of `motivated` seats, twice, identical; a save from before the parameter refused by name and unchanged |
| CLI `sleep_sections`, `sleep_until`, `reference`, `needs_controllers`, `recollection` | PASS, 18 tests, 3 ignored |
| clippy `-D warnings`, all targets, on sleep, both controllers, installed-systems and the CLI | PASS |
| Mutants | 19 of 19 caught: M-s1 to M-s12 (without M-s6b), M-s16, and four for §3.1 rule 4, R3-4 and R3-5; M-s6b see §11.2 |
| Linux, Windows | NOT RUN locally |
| M-s13, M-s14, M-s15 | not in this run: R3-1 was approved after it (2026-12-29); see the run of 2026-12-29 below |

- 2026-12-29, R3-1 (branch `impl/lt-s-why-refused`), a hosted Linux runner, debug build:

| Check | Result |
| --- | --- |
| clippy `-D warnings`, all targets, `mineworld-sleep` and the CLI | PASS |
| `mineworld-sleep` | `stay.rs` FAIL in one test, which expected `not-my-home` in the street; the test was wrong (§12.1: only a home has the new code) and is corrected. Everything before it PASS. The corrected test: see the pull request |
| `mineworld-installed-systems` (wording gate), `mineworld-rule-controller`, `mineworld-motivated` | PASS |
| CLI `sleep_home`, `sleep_sections`, `sleep_until`, `overcome` | PASS |
| M-s13, M-s14 | caught by `own_home.rs`; so are two more: a stranger's home still refused by `PermissionDenied`, and every refusal worded, which is M-s15 at its source |
| M-s15 at the reader (`test_needs_prompt.py`) | caught: the prompt's line left out; an offer with a payload read as a refusal; an available offer read as a refusal (missed at first, so the test has such an offer now) |

- 2026-12-30, r4 (§10a, branch `impl/lt-s-r4`), hosted Linux runners, debug build:

| Check | Result |
| --- | --- |
| clippy `-D warnings`, all targets, on sleep, both controllers and the CLI | PASS |
| `mineworld-sleep` | PASS, 80 tests, 1 ignored; again after main was merged in |
| `mineworld-installed-systems` (wording gate), `mineworld-rule-controller`, `mineworld-motivated` | PASS; again after main was merged in |
| CLI `sleep_home`, `sleep_sections`, `sleep_until`, `overcome` | PASS; again after main was merged in |
| the panels of the 2D client, in Godot | PASS |
| Mutants of this change | 14 of 14 caught: who reads each record, old entries kept, the key by place alone, the first entry instead of the latest, `<=` for `<` on both sides, the occasions, the sentences exchanged, "a place of your own" kept or never given, 07:00 written into the code. One of them, the guest's own place left after the end, was missed at first; `both_sides.rs` now counts it before and after |
| Every shipped world against main d8908a8f8 (`ci_parity.py`, Linux) | of 2,036 lines of the record 6 differ, all in Market Town, the one shipped world with `sleep`: the manifest, the sealed block and the snapshots, which hold `sleep`'s version and configuration. Its live tail (13,703 facts and 5,010 journal rows), every summary and every decision are the same. Bodies Yard, Lakeside and Social Café are the same throughout |
| `fast`, `client_rules`, `client_text`, the reader's tests in Python | PASS; 34 agent tests NOT RUN (they start the `mineworld` binary, which was not built on that machine) |

- 2026-12-26, after the red-team review of #977, same base, again with #974's repair applied locally:

| Check | Result |
| --- | --- |
| `mineworld-sleep`, with the test for F3 | PASS, 68 tests, 1 ignored |
| CLI `sleep_home`, with the undisturbed run and Ben's alarm (F4) | PASS, 4 tests |
| CLI `posture_life`, `a_world_without_posture_decides_as_before` | FAIL before its Market Town file was re-written (F1), PASS after; only the fingerprint line moved. Its other tests NOT RUN |
| CLI `food_energy`, `sleep_until`, `sleep_sections`, `overcome`, `needs_sections`, `configure`, `decisions` | PASS, 30 tests |
| clippy `-D warnings`, all targets, on sleep and the CLI | PASS |
| Mutants for F3 | 3 of 3 caught: the host's check removed, the guest's removed, the guest's asked first |
| The rest of what `ci_impact.py` selects (34 dependent packages, 155 CLI test targets, the Godot client tests) | NOT RUN: to be read from the full CI run once #974 is on main |

- 2026-12-26, the end of the guest's invitation as an occasion wherever they are, awake or asleep (§12.2 c; found while
  writing r4), on this branch itself, since the package's tests start no world: `mineworld-sleep` PASS, 69 tests,
  1 ignored; clippy `-D warnings` on it PASS; 12 of 12 mutants caught, among them the entry left out altogether, left out for a
  sleeper, and asked only about the place where the guest stands. The CLI tests were NOT RUN again.

- 2026-12-26, merged with main `eaeb8ba07` (#974, #915 and others), macOS, debug build:

| Check | Result |
| --- | --- |
| `mineworld-sleep`; `mineworld-installed-systems`; `mineworld-rule-controller` with `mineworld-motivated` | PASS, 69, 11 and 189 tests |
| CLI `sleep_home` | PASS, 4 tests |
| CLI `posture_life`, `a_world_without_posture_decides_as_before` | PASS after its Market Town file was re-written; only the fingerprint line moved |
| CLI `client_3d_undrawn`, by hand | PASS, 3 tests, on Market Town's save recorded again and Social Café's as it was |
| CLI `needs_sections`, `food_energy`, `sleep_until`, `sleep_sections`, `overcome`, `reference`, `configure`, `decisions`, `needs_controllers`, `recollection`, `needs_town`, `own_will`, `facts`, `run`, `inspect` | PASS, 62 tests; the ignored ones NOT RUN |
| `test_notice_told.py` | PASS, 27 tests |
| CLI `needs_fixtures` (all its tests are ignored), `perceived`, `place_names`, `shown_parity`, `motivated_town`, `punctuality`, `scheduled`, `save_retention`, `home`, `interaction_runs` | NOT RUN |
| clippy `-D warnings`, all targets, on sleep, installed-systems, both controllers and the CLI | PASS |
| the mutants, Linux, Windows | NOT RUN since the merge |

- Two things the merge needed. The save from before `own_home_only` is written again, from a world that configures nothing:
  #915 gave `needs`' section new fields, and the configuration is compared before the versions, so `needs` would have been
  named and not `sleep`. And since #960 a worded kind raises a thought in a model person unless it is left out until
  those thoughts have been counted: `invited-to-stay` is left out (`told.py`). The guest still perceives the fact.
- **Steps at the merge.** (1) Market Town's visitor save holds `sleep` v3 and becomes unreadable. The last pull request merged in
  the same sitting records it once for all of them and runs `client_3d_undrawn` by hand; if that is #977, it records it
  itself. Social Café installs no `sleep`. The other committed saves that hold `sleep` are there to be refused. (2) Market Town's section of `scripts/baselines.txt` moves for
  F1's reason. It is re-recorded after the merges, together with the other changes that move it, not here. (3) Not between two arms of a
  comparison: older saves with `sleep` become unreadable.

### 11.2 Deviations from the parent
- None. F-LT-6 (ii) is implemented as stated; Q-LTs-1 … Q-LTs-7, ruled as recommended on 2026-12-13, settle details
  the parent leaves to this design.
- 2026-12-26, M-s6b survived S3's `motivated` run, as it was planned. That model scores a stray complete offer by the
  shopping hours, which is next to nothing in the evening, when there are guests. It is now caught where the choice
  is made: `social_tests.rs`, `a_complete_offer_to_stay_is_never_a_choice`. The run stays as an integration check.
- S3's runs do not count the offers the seats were given, since no record holds them. They count the consults at which a host
  stood awake at home with an awake guest, which is when `sleep` offers it, and require at least five. The runs are
  five days long instead of three; in three the situation arose too seldom.

### 11.3 Review
- 2026-12-26: red-team review of #977 at `195a4cfe4`, CHANGES NEEDED: F1 the stale `posture_life` file, F3 who sleeps
  elsewhere (§12, R3-4) and F4 the missing comparison are fixed; F2 is a step at the merge (§11.1); F5, the host does
  not see that the invitation stands, is a revision of its own (#978).
- 2026-12-13: red-team review `_reviews/836-20261213.md`, PASS-WITH-NITS on r1 (`512325fb7`); C1, C2, N1–N5 and
  M-s9 … M-s12 folded into r2.

---

## 12. Revision r3 (2026-12-24)

`DESIGN FROZEN (operator approved 2026-12-29, items 19a and 19b)`

**Approved by / evidence.** The operator, 2026-12-29: "全部同意", then of the page that holds both questions, as recommended:
"方向基本都同意，但是要注意generic 不要hardcode". R3-1 is 19a, R3-2 is 19b. Neither changes a save: the refusal is no part of one,
and a collapse is counted from the journal as it is. So their code lands before r4's and does not wait for the window.
**Generic:** the code `not-my-home` and both sentences name no world, place or person; the refusal is made where the rule is
judged (`place::may_sleep_at`), so any `residential` place of any world gives it; no number is added. The proof is a test in a
town of its own names whose homes are tagged like any other.

**Status.** R3-3, R3-4 and R3-5 were agreed by the coordinator on 2026-12-24 and are in force; the last two are bounded
completions of §3.2 that use its existing refusals. Base audited: `origin/main @ 83d5da726`. LDL (the order's
condition) is merged.

**The rule does not change.** Who may sleep where is §3.1's table, word for word; so are the invitation (§3.2), the
default "off" (Q-LTs-1) and every answer of §9.

### 12.1 What the operator ruled

**R3-1. The person who is refused reads why.** r2 refuses with `PermissionDenied`. A player then reads "not allowed",
which is also what they read in the park. A language-model person reads nothing: `sleep` is only missing from what
they may do, and I-s-6 forbids changing that. Ruled, and only for the refusal this rule adds:

| Reader | What changes | What they read |
| --- | --- | --- |
| player, 2D and 3D | the refusal has a code of its own, `not-my-home` (a `Rejection::System` of `sleep`), and the shared locale words it. No client logic: both menus already show a code's `reason.*` text | "this is not your home, and nobody who lives here has asked you to stay" |
| outside agent | nothing to build: the adapter already gives a system's code | `not-my-home` |
| language-model person | `sleep` words the refused offer and the refusal (`ARC-396`). The controller shows a refused `sleep`'s wording as one line about the place, when the pack gives one | "I may not sleep here: this is not my home, and nobody who lives here has asked me to stay." |

- Every other refusal stays `PermissionDenied` and unworded: a place that is not `residential`, a rule or a default that
  forbids. So with `own_home_only` off no refusal and no prompt changes.
- The sentence is the same whether anybody lives there or not, so it tells nobody whose home a place is.
- *Frozen text it replaces:* §3.1 rule 5 ("No new code"); in I-s-6 "No LM prompt change" becomes "no LM prompt change
  where the rule is off"; I-s-7, §3.1 rule 6 and §7.1 name `not-my-home` for a stranger's home. The order is the same:
  the place before the speaking `Busy`.

**R3-2. A collapse is not refused.** Since PS-1 a person can fall asleep where they stand, and the operator ruled then
that this ignores place rules, `own_home_only` by name (Q-PS-6). §9 says that uninvited sleep away from home is "0 by
construction". That is true of sleep somebody chooses, not of `how: overcome`. S3 therefore asserts the sleeper's own
home for chosen sleeps and counts the others. Ruled: gate P-10 counts the nights a
person chose (a `fell-asleep` without `how: overcome`) against the 2 %; a collapse in a stranger's home is reported by itself, outside it (parent §7.5).

**R3-3. The generated town does not switch the rule on by itself.** Its generator copies Market Town's `sleep` section,
where the rule is off. r2 leaves Larkfield's configuration to LT-d, which nobody has begun. Recommended: a small pull
request of its own right after this one, which lets the town's specification set `own_home_only: true`.

**R3-4. Nobody invites, or is invited, asleep.** §3.2's checks do not ask it, so a sleeping host may invite and a
sleeping guest may be asked. Found while implementing. Coordinator, 2026-12-24: both are refused `Busy`
(`stay.rs`, `nobody_asks_or_is_asked_asleep`).

*Corrected by the coordinator, 2026-12-26 (review of #977, F3).* Both used to be asked after check 2. Then anybody could
name any person, anywhere, and read from `Busy` whether they were asleep, in every world with `sleep`. The host's own
sleep is still asked after check 2; the guest's is asked after check 5, so only somebody in the same place learns it
(`the_answer_does_not_tell_who_sleeps_elsewhere`, with the rule on and off).

**R3-5. No invitation to a home without a bed.** In a home that is not tagged `residential` nobody sleeps by the pack's
own rule, an invited guest included (§3.1), yet a resident there is offered to invite. Coordinator,
2026-12-24: not offered, and refused `NoSupportedInteraction` after check 6, wherever the guest would be refused a bed all the same (`stay.rs`,
`nobody_is_asked_where_there_is_no_bed_for_them`).

### 12.2 What follows from merged work (bounded, recorded here)

| # | r2 | Now |
| --- | --- | --- |
| a | `sleep` version 2 → 3 | 3 → 4, since PS-1 took 3. The section's schema stays 2 → 3 |
| b | the `invited-to-stay` fact has a locale line | its pack must also word it, for host and guest (`ARC-396`, gate I-FR-6). This closes r2's N2: the guest is told in words |
| c | "nothing is time-driven" | still no Process, but an invitation that ends changes with no fact what the guest is offered in that home and what they are shown anywhere, so `sleep`'s answer on the scheduling channel (`ARC-398`, `occasion.rs`) includes the earliest `until` they hold, wherever they are, awake or asleep (corrected 2026-12-26: it was named only while the guest stood there awake) |
| d | `DECIDED_BY_NAME` 14 → 15 | 13 → 14. `drive` needs nothing: it submits only the acts its audit names |
| e | §3.1 rule 4 leaves the form to S0 | the load can refuse: a section can require a system (`requires`, as `messages` requires `economy`). The loader words the refusal and names `home` |
| f | CC-d may land second | CC-d landed first, with a test for a place that is not `residential`. This PR adds the two tests with homes |
| g | the record's number is not named | `ARC-416`. 408, 409, 413, 414 and 415 are named by other open designs |

Mutants added: M-s13, the new code also given in the park; M-s14, the refused offer unworded; M-s15, the model's line
shown with the rule off; M-s16, the invitation's end missing from `occasion.rs`.

### 12.3 A person without a home

Wes Calloway in Market Town has none. The rule is off there, so nothing changes: he may sleep at The Flats, the only
`residential` place. Where a world turns the rule on, a person without a home

- **may** sleep in a home for the night when somebody who lives there, and stands there with them, invites them;
- **may** sleep wherever a rule of the world permits it: an inn, a hostel, a bench in the park;
- **falls asleep** where they are once they can no longer stay awake, if the world has that tiredness model
  (`three-process` with `overcome_from_kss_tenths`);
- **may not** lie down in a home uninvited, an empty one included, and reads why.

With the `linear` model, no such rule and no invitation, they never sleep. Market Town has that model, so it needs an
inn or a home for Wes before the rule could be on there. The generated town houses everybody.

### 12.4 Open work on the same ground

- **#871 (merged), #939:** the kind of a place is known to everybody. "Residential" says that it is a home, not whose.
- **#951 (draft):** when `rule` and `motivated` go to bed, not where. No shared file with this PR except by its wording.
- **#937 (draft):** will refuse sleep to a rested person, in the same function. Proposed order: the place, then the
  body, then speaking. Whichever lands second adds the test.
- **#935 (draft):** no change to `sleep`.
- `motivated` treats every `residential` place as "home" (the other half of A-7, a non-goal of r2). With the rule on
  it may walk to a neighbour's home and be refused. S3's run with `motivated` people shows how often; it is reported.
- Older saves become unreadable (Q-LTs-6), so the merge must not fall between two arms of a paid comparison.
