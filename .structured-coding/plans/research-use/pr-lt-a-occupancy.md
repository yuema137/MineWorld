# PR LT-a: per-place occupancy, `place-full` at the door, residents always admitted

## DESIGN FROZEN

**Design revision:** r2. That is r1 (head `248ea985b`), which the red team passed with nits
(`/Users/yuema137/mineworld-worktrees/_reviews/835-20261213.md`: "PASS-WITH-NITS. No blocker"), with N1, N2, the
optional resident-exemption mutant and the §3.4 "effective limit" sentence folded in.

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，审过即定稿"
("everything as recommended; once reviewed, finalise"). Every question of §9 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-LTa-1 | A: amend `ARC-39` with `ArrivalResolver::admits`, asked only for an arrival that enters a place, through one presence function (`admission`) that `move`'s validate and every arrival build share. A refused walk ends `walk-ended { turned-away }` |
| Q-LTa-2 | A: occupancy is opt-in per place, `body.occupancy: ibc` or a whole number 1 … 10 000; absent means no limit. LT-c writes `ibc` on every Larkfield place |
| Q-LTa-3 | B: a home's effective limit is `load + residents` |
| Q-LTa-4 | A: version bumps that move fingerprint lines, with every journal row byte-identical, are within I-LT-1 (the N2 precedent) |
| Q-LTa-5 | A: a station hall and ticket office use IBC's "airport terminal — waiting areas", 15 ft² gross |

**Implementation base:** `origin/main` at the PR's start, recorded in the handoff (no prerequisite, parent §14).

**Execution contract:** §8.

**Lifecycle:** FROZEN. Scope (§1), the design (§3, with the rulings above), the invariants (§4), the tests and mutants
(§5) and the acceptance criteria (§6) are frozen. Progress, evidence and bounded discoveries stay writable in §11.

**Revision r2 (2026-12-13), on review #835:**
- N1: the client's own key-walk at a full door holds at the door, stated in §3.6 and tested in C4.
- N2: admissions within one wake are evaluated in `ARC-333` rank order with earlier admissions counted (§3.1); mutant
  M-a6. `admits` may read only its own pack's state and published read APIs (§3.1).
- Mutant M-a7: the resident exemption keyed on any home rather than this home.
- §3.4 states that "limit" is the effective limit, so a home holds `load + 2·residents` at worst.
- The rulings are written into §0, §3.2 and §9.

**Parent:** `.structured-coding/plans/research-use/pr-large-towns.md` (Step LT, DESIGN FROZEN r4, merged as #827).
This document implements the parent's frozen decision **D-LT-4** (§4.4), under its invariants **I-LT-1, I-LT-6 and
I-LT-7** (§14.1), its gates **P-11** and the occupancy test of §10.3, and its mutants **M-5, M-6, M-19, M-20**
(§10.5). The parent says: "LT-a, LT-e and LT-s each get a short PR design that implements the frozen decision. That
design is reviewed and frozen before its implementation session." This is that design for LT-a.

**Base audited:** `origin/main @ 3b85e933e` (#827). Worktree `/Users/yuema137/mineworld-worktrees/design-lt-a`,
branch `docs/pr-design-lt-a-occupancy`.

**Author:** an LT design subagent (Claude Opus 5.5) of the primary coordinator, 2026-12-13. Spend: US$0.

**Binding documents read for this design:** `CLAUDE.md`; `docs/CORE_CONCEPTS.md`; `docs/ENGINEERING_RULES.md`
(§§4–9, 15–22); `docs/ENGINEERING_STANDARDS.md`; `docs/decisions/ARC-39.md`, `ARC-340.md`, `ARC-26.md`, `ARC-75.md`;
`pr-home-pack.md` §§4–8; the structured-coding skill (PR-design phase: `prompts/pr-design-requirements.md`,
`prompts/test-ci-gate-rules.md`, the contract block of `prompts/implementation-working-rules.md`).

---

## 0. Summary for the reviewer

D-LT-4 says: each place gets an occupancy limit, by default derived from its floor area with IBC 2021 occupant-load
factors; the capacity check counts `min(reach, occupancy + residents)`; an entry into a full place is refused
`place-full`; a resident is always admitted to their own home; an unmapped role tag gets no limit; existing worlds
behave as now.

The source audit (§2) confirms the shape and found **two places where the frozen text cannot be implemented as
written**. Both were brought to the operator (§9), who ruled as recommended on 2026-12-13 (see the header).

1. **The arrival seam cannot refuse an entry today (Q-LTa-1).** D-LT-4 rule 3–4 says "movement asks no new question.
   The admission refusal is `bodies`' answer at the entry it already resolves." But `bodies` answers arrivals through
   presence's `ArrivalResolver` (`ARC-39`), whose contract forbids exactly this: "a resolver can neither refuse an
   arrival nor end it elsewhere" (`systems/bodies/src/entry.rs` header, rule (a); `ARC-39` note 2 item 3, "A resolver
   cannot refuse"), and presence's `check` refuses a resolution that "ended the arrival in another place"
   (`systems/presence/src/resolve.rs` `check`). **Recommendation:** amend `ARC-39` with one narrow, explicitly named
   power: a resolver may refuse an arrival that *enters* a place (`ArrivalResolver::admits`, default "admitted"). It
   is asked in one presence function that both the dispatch (`move`'s `validate`) and every arrival build use, so
   they cannot disagree. A walk whose next stride is refused ends at the door as `walk-ended { turned-away }`.
2. **Derived occupancy is below reach in four existing places (Q-LTa-2).** D-LT-4 rule 5 says "Every existing place's
   derived occupancy is ≥ its current reach, or the place is outdoor." Measured from the place files (§2.3), it is
   not: Market Town's store (10 < 12) and workplace (4 < 12), and Lakeside's bakery (8 < 10) and boathouse (8 < 10).
   A default-on derivation would therefore be able to refuse entries in existing worlds, against I-LT-6.
   **Recommendation:** derivation is opt-in per place: `body.occupancy: ibc` (derive) or a whole number (state it);
   absent means no limit, exactly as today. The Larkfield generator (LT-c) writes `occupancy: ibc` on every place.

Everything else in D-LT-4 is implemented as frozen. Q-LTa-3 settled the residential rule's final form (which D-LT-4
explicitly left to this design) as `load + residents`, and Q-LTa-4 accepted version bumps that move genesis
fingerprints, with every journal row unchanged, under I-LT-1 (the N2 precedent).

---

## 1. Goal, scope, non-goals

### 1.1 Goal
A place can carry an occupancy limit. A person who is not a resident of a place and tries to walk into it while it
holds its limit is refused `place-full` at the door, by `bodies`, through one seam that the dispatch and the arrival
build share. A resident is always admitted to their own home. `bodies`' genesis capacity check (`ARC-340`) counts
`min(reach, limit + residents)` instead of `reach`, so a 100-person connected town loads. A place without a limit
behaves exactly as today.

### 1.2 Integration checkpoint (observable)
A real-binary scenario on a small fixture town (§6, C4):
`create world → load → walk limit + 1 non-residents into the shop → the last is refused place-full and stays at the
door (walk-ended turned-away) → fill a home with guests → its resident walks in and is admitted → the next guest is
refused → persist → SIGKILL → restart → the same occupancy, the same refusal, byte-identical facts to an
uninterrupted run`. Plus: every bundled world's journal is byte-identical to the base build's over its existing
parity run.

### 1.3 In scope
- presence: one new, defaulted method on `ArrivalResolver`, and one public function `admission` (Q-LTa-1).
- movement: `move`'s `validate` asks `admission` for a stride that crosses a passage; a `walk-step` whose crossing is
  refused ends the walk `turned-away` and moves nobody.
- bodies: `body.occupancy` (optional; `ibc` or a whole number); the IBC 2021 Table 1004.5 table and the role-tag
  mapping, cited; `admits` (the `place-full` refusal, resident exemption); the genesis capacity formula; a genesis
  refusal for more non-residents authored into a place than its limit; a crate dependency on `mineworld-home` for
  `home_of` / `residents_of`, read-only.
- `mineworld validate`: lists places whose `occupancy: ibc` matches no mapped role tag (they get no limit, M2/M-20).
- The shared client locale: `reason.place-full` and the `turned-away` walk ending, in `en`, `zh_Hans` and the `.pot`
  (both clients read the one file; no client logic).
- Decision records: an amendment of `ARC-39` and of `ARC-340` (one new ARC record each, or one record amending both,
  as `docs/decisions/INDEX.md`'s conventions require); `docs/MODULE_SPEC.md` `body:`; the generated schema reference.

### 1.4 Non-goals (unchanged by this PR)
- No change to any bundled world's content (I-LT-1). No place file gains `occupancy` here; Larkfield (LT-c/LT-d) is
  the first content that uses it.
- No change to `home` (it stays genesis-only, no runtime state, no new API; `home_of` and `residents_of` are used as
  published, `pr-home-pack.md` §8).
- No change to sleep (that is LT-s), the kernel, the wire protocol, cognition prompts, or either client's logic.
- No runtime capacity re-check when passages or people are added after genesis (`ARC-340` "Limitation" stands).
- No queueing at doors, no "waiting" state. The controller decides what to do after `turned-away` (D-LT-4 rule 3).
- No occupancy for outdoor places (they keep reach), and no limit for an unmapped role tag (M2).

---

## 2. Source audit (at `3b85e933e`)

### 2.1 Anchors

| Area | Files / symbols | Finding |
| --- | --- | --- |
| Capacity at genesis | `systems/bodies/src/genesis.rs` `reach`, `fits` (place-shaped), and the object-placed check (same file, ~l. 224) | `needed = 4·(reach − 1) + 1` points of the 650 mm grid; `reach` = living Persons in the place's passage-connected component plus every living Person without a presence. Refused `bodies-capacity`. Two call sites, both must change. |
| Entry placement | `systems/bodies/src/entry.rs` `entry` (E1–E3) | "It always ends in this place — a resolver can neither refuse an arrival nor end it elsewhere (rule (a))". E3 panics if no free point: "the place's capacity, checked at genesis, is exhausted". The capacity bound is what keeps E3 from panicking, so the new count must still cover every arrival that can be admitted. |
| The resolver | `systems/bodies/src/resolve.rs` `impl ArrivalResolver for BodiesSystem` (l. 176) | `resolve(world, arriving, so_far) -> Resolution`; no way to refuse. |
| The seam | `systems/presence/src/resolve.rs` `ArrivalResolver` (l. 157), `resolve` (l. 265), `check` (l. 296) | The driver calls `admit`, builds `Arriving { person, from, to }` from presence's own record, folds the resolvers in `SystemId` order and checks each answer. `check` refuses "ended the arrival in another place". The trait contract (doc comment l. 128–151): pure, inert where its state is absent, "it narrows, and presence checks". |
| Presence's admit | `systems/presence/src/event.rs` `admit` (l. 192), `arrivals` (l. 136) | `admit` checks only that person and place exist and are not destroyed; "Nothing here is about distance or reachability. Whether somebody may *go* somewhere is the deciding system's question (`ARC-26`)". It is asked at three moments (validate, arrival build, reduction), so it must stay a pure state check: the new question must not be added to `admit` itself (it would be re-asked at reduction, after the person is already counted). |
| Movement's dispatch | `systems/movement/src/system.rs` `validate` (l. 103), `resolve` (l. 141), `arrived` (l. 345) | `move`: `admit(to)` then `reachable(from, to)`. `walk-step` validate only checks a `Walking` exists; its resolution computes the stride (`walk::step`) and calls `arrived` → `arrivals`, mapping any `Rejection` to `KernelError::FactRefusedByOwner`. A resolution-time refusal would leave the `Walking` recorded and the host would step it again every stride (`is_walking`, l. 366: "what a host asks to decide whether to step a seat"), so a refusal there must end the walk. |
| Walk endings | `systems/movement/src/event.rs` `Ended` (l. 42), `WalkEnded` (schema 1, `rename_all = "kebab-case"`) | `Arrived, Stalled, NoRoute, Replaced, Stopped`. None says "the door refused me". |
| Offers | `systems/movement/src/system.rs` `offers` (l. 425) | `move` and `walk-to` are offered parametric, with no per-destination verdict. So "the affordance shows it" means: the refusal comes back as the intent's `Rejection`, as `TooFarAway` does today (`ENGINEERING_RULES.md` §8). |
| `body:` section | `systems/bodies/src/section.rs`; `component.rs` `PlaceShape`; `event.rs` `place_shaped` | The place form is `floor` + `solids` (+ furnishings). No occupancy. The section's JSON Schema is generated (`ARC-90`). |
| Home's read API | `systems/home/src/system.rs` `home_of`, `residents_of`; `Cargo.toml` deps: authoring, contracts, kernel, presence, sdk | `home` depends on nothing that depends on `bodies`, so `bodies → home` (crate only) creates no cycle. `residents_of` is O(people with a home), adequate at 100 people (`pr-home-pack.md` §8). |
| Crate-dependency guard | `systems/bodies/tests/isolation.rs`; `Cargo.toml` comments for `mineworld-item`, `mineworld-movement` | The precedent for a one-read crate dependency with no system dependency, held by a structural test (`ARC-39` note 2 point 4). |
| Client reasons | `clients/shared/settings/locale/en.po` `reason.*` (l. 889–932), e.g. `reason.conversation-closed` | System rejection codes get a shared locale label; both clients read the one file. |

### 2.2 Findings

- **F-a-1 (contract, Q-LTa-1).** The frozen sentence "movement asks no new question" and the existing `ARC-39` rule
  "a resolver cannot refuse" cannot both hold while `bodies` refuses at the door. The smallest honest change is a
  named, separately-asked admission question on the existing seam (§3.1). Movement then makes **one extra call** to a
  presence function in `move`'s `validate` and handles one new refusal in `walk-step`'s resolution. That is not a new
  writer (I-LT-7 holds) but it is a change to the seam's public contract, so it needs the operator.
- **F-a-2 (invariant, Q-LTa-2).** Derived occupancy vs. current reach, from the place files (§2.3): four places fall
  below reach. Default-on derivation therefore changes what existing worlds *may* do, even if today's runs happen
  never to fill those rooms. I-LT-6 requires the new behaviour to be opt-in or invisible.
- **F-a-3 (safety).** E3's no-free-point panic is guarded only by the genesis count. Three counts must therefore cover
  every admissible arrival: (i) non-residents up to the limit, (ii) every resident on top, (iii) people authored into
  the place at genesis. (iii) can exceed the limit if an author puts more non-residents in a room than it admits;
  §3.4 refuses that at genesis.
- **F-a-4 (order).** Whether `Home` is reduced before `place-shaped` is checked at genesis is not visible from the
  sections alone (`bodies/src/genesis.rs` header describes locations → items → places in one generation; `housed`
  is a person section). C0 settles it from the kernel's genesis order; §3.4 gives the rule for either answer.
- **F-a-5 (runtime first placements).** Arrivals "from nowhere" at runtime (the newcomer admission in
  `systems/attributes/src/newcomers.rs`; a hosted seat's first placement) go through the same presence driver and
  count toward reach today. C0 enumerates every runtime caller of `presence::arrivals` with `from = None` and records
  it; the admission question applies to them too (§3.1), so a newcomer cannot overfill a room and break E3.

### 2.3 Derived occupancy of the existing places (the measurement behind Q-LTa-2)

Floor rectangles from the place files at `3b85e933e`; IBC 2021 Table 1004.5 factors as listed in §3.2 (gross floor =
the floor rectangle). Reach = everyone (each bundled world is one connected component).

| World (people) | Place (tags) | Floor m² | Use, factor | Derived load | vs reach |
| --- | --- | --- | --- | --- | --- |
| Market Town (12) | `store` (store, shop) | 7.9 × 7.35 = 58.1 | mercantile 5.57 | 10 | **< 12** |
| Market Town | `workplace` (workplace, office) | 9 × 7 = 63 | business 13.94 | 4 | **< 12** (6 people's routines send them there) |
| Market Town | `cafe` | 85.9 | assembly, tables and chairs 1.39 | 61 | ≥ 12 |
| Market Town | `apartments` (residential; 11 residents) | 48 | residential 18.58 | 2 → with residents ≥ 12 | ≥ 12 |
| Market Town | `station-tickets`, `station` | 27.6, 870 | waiting 1.39 | 19, 626 | ≥ 12 |
| Lakeside (10) | `bakery` (bakery, indoor) | 48 | mercantile 5.57 | 8 | **< 10** |
| Lakeside | `boathouse` (residential; 4 residents) | 72 | residential 18.58 | 3 → max(3, 4 + 4) = 8 | **< 10** |
| Lakeside | `cottages` (residential; 6 residents) | 84 | residential 18.58 | 4 → max(4, 6 + 4) = 10 | = 10 |
| Social Café | as Market Town's places | — | — | same as above | store, workplace below reach |
| bodies-yard | `hall`, `court` | 108, 100 | unmapped / outdoor-like | no limit | — |

So rule 5 as written ("derived ≥ reach, or outdoor") is false for four places. Opt-in derivation (Q-LTa-2 A) makes it
vacuously true: no existing place states `occupancy`, so none has a limit.

---

## 3. Design

### 3.1 The admission seam (presence, movement) — the `ARC-39` amendment [Q-LTa-1]

**presence** (`systems/presence/src/resolve.rs`):

```rust
pub trait ArrivalResolver: Send + Sync {
    fn resolver_of(&self) -> SystemId;
    fn resolve(&self, world: &WorldRead<'_>, arriving: &Arriving, so_far: Resolution) -> Resolution;

    /// Whether this resolver's pack admits `arriving` into its place at all, asked only for an arrival
    /// that enters a place: `from` is None, or `from`'s place differs from `to`'s. Default: admitted.
    /// Pure and inert where the pack's state is absent, as `resolve` is. A refusal is the pack's own
    /// `Rejection::System { code, detail }`, never a generic code.
    fn admits(&self, _world: &WorldRead<'_>, _arriving: &Arriving) -> Result<(), Rejection> { Ok(()) }
}

/// Whether `person` may arrive at `to`: presence's own `admit`, then — for an arrival that enters a place —
/// every registered resolver's `admits`, in `SystemId` order; the first refusal is the answer.
pub fn admission(world: &WorldRead<'_>, person: PersonId, to: Location) -> Result<(), Rejection>;
```

- `resolve()` (the driver every `arrivals` call goes through) calls `admission` instead of `admit` as its first step.
  So **every** arrival build asks the same question as the dispatch does, with the same world, and cannot disagree.
- `admit` itself is **unchanged** and still the reduction-time check (`PresenceSystem::react`), because re-asking
  occupancy at reduction would count the arriving person against themself.
- Within-place arrivals (strides, nudges, shoves: `from.place == to.place`) never ask `admits`. Displaced people are
  never asked (they stay in their place).
- **Genesis first placements are not asked.** They are not built through `arrivals` at genesis (C0 confirms; §2.2
  F-a-4/F-a-5); `bodies`' genesis checks cover them (§3.4).
- A world with no resolver registered, or whose resolvers do not override `admits`, is byte-identical: `admission`
  then equals `admit`.
- **What `admits` may read (review #835).** Only its own pack's state and other packs' *published read APIs* (for
  `bodies`: its `PlaceShape`, presence's `Presence` through presence's published types, `home_of` and
  `residents_of`). It writes nothing, emits nothing and keeps nothing between calls, as `resolve` does. The `ARC-39`
  amendment states this, so the seam cannot grow into a cross-pack writer.
- **Simultaneous entries within one wake (review #835 N2).** Today each `walk-step` is its own request, so
  admissions are already sequential. Under RP-a (`pr-research-parity.md`, merged as #828) every walker strides in one
  wake. The amendment therefore states: within one wake, `admission` is evaluated walker by walker in `ARC-333` rank
  order, and each walker is asked against the world **with every earlier walker's admitted arrival of that wake
  already counted**. Two walkers can never both take the last place. If RP-a's batch resolves its strides against one
  snapshot rather than sequentially, its driver passes the arrivals already admitted in the wake to the count; C0
  audits which applies on the merged base and records it. Mutant M-a6 pins it.

**movement** (`systems/movement/src/system.rs`, `walk.rs`, `event.rs`):

- `move`'s `validate`: `admit(to)` becomes `admission(to)`. A `move` through a doorway into a full place is refused
  with `bodies`' `place-full`, decided on the server; the client shows the reason (`reason.place-full`).
- `walk-to`'s `validate` keeps `admit` only. Setting out towards a full place is allowed; it may empty on the way.
- `walk-step`'s resolution: when `walk::step` yields a stride that crosses a passage and `admission` refuses it, the
  walk ends `walk-ended { outcome: turned-away }` at the walker's current place, **nobody moves**, and `Walking` is
  removed. The host stops stepping (no `Walking`), and the controller decides (wait and walk again, go elsewhere).
  This is checked before `arrived` is called, so no `FactRefusedByOwner` surfaces.
- `Ended` gains `TurnedAway` (`"turned-away"`). C0 decides from the repository's schema-version precedent whether
  `walk-ended` moves to schema 2 and `MovementSystem` to the next version (Q-LTa-4). Consumers of `walk-ended` (the
  Python controllers, both clients' walker readers) are audited in C1 and must treat an unknown outcome as "the walk
  ended" (they already distinguish only `arrived` from the rest; C1 records what it finds).

**Why this placement keeps single ownership.** `bodies` decides admission (its floor, its count); presence asks and
records; movement only routes the answer it is given. No pack writes another's state. The dependency directions are
unchanged: `movement → presence`, `bodies → presence`, `bodies → home` (crate, read-only).

### 3.2 Occupancy data (bodies) [Q-LTa-2, Q-LTa-5]

**Authoring** (`body:` place form, `systems/bodies/src/section.rs`):

```yaml
body:
  floor: { min: { x: 0, y: 0 }, max: { x: 7900, y: 7350 } }
  occupancy: ibc        # derive from the floor and the place's role tag (IBC 2021 Table 1004.5)
  # occupancy: 12       # or state it: a whole number of people, 1 … 10 000
  # (absent)            # no limit: today's behaviour
```

- `occupancy` is optional and has exactly two forms: the literal `ibc`, or a whole number in `1 ..= 10_000`. Anything
  else is refused by the section's decode at its line. `0` is refused (a place nobody may enter is a passage
  question, not an occupancy).
- **Resolution at seeding.** The derived limit is computed when the section is seeded and stored as a whole number in
  `PlaceShape` (`occupancy: Option<Occupancy>`, with `Occupancy { load: u32, basis: Basis }`, `Basis` one of
  `Stated` or `Ibc2021(Use)`). It is never recomputed from the table at runtime, so a later table edit cannot change a
  running save (`ARC-25`). The field is `skip_serializing_if = "Option::is_none"`, so every existing `place-shaped`
  fact encodes byte for byte as before.
- **The derivation** (`systems/bodies/src/occupancy.rs`, new): `load = max(1, ⌊floor_area_m² ÷ factor_m²⌋)` over the
  floor rectangle (gross area; the net-area uses are applied to the same rectangle and the record says so — a place's
  floor is its interior, solids are furniture). Integer arithmetic in mm²; the factor table in mm² per occupant.
- **The table** — IBC 2021 Table 1004.5, *Maximum Floor Area Allowances per Occupant*; ft² × 0.09290304 = m²:

  | Use (IBC row) | Factor | mm² per occupant | Role tags mapped (first match in this order) |
  | --- | --- | --- | --- |
  | Residential | 200 ft² gross | 18 580 608 | `residential` |
  | Business areas | 150 ft² gross | 13 935 456 | `office`, `workplace`, `clinic` |
  | Mercantile | 60 ft² gross | 5 574 182 | `shop`, `store`, `bakery`, `pharmacy`, `hardware` |
  | Assembly without fixed seats, unconcentrated (tables and chairs) | 15 ft² net | 1 393 546 | `cafe`, `diner`, `restaurant` |
  | Airport terminal, waiting areas (the closest row for a rail station hall or ticket office) | 15 ft² gross | 1 393 546 | `station`, `ticket-office` |
  | Library, reading rooms | 50 ft² net | 4 645 152 | `library` |
  | Outdoor | none | — | any place tagged `outdoor`: no limit (checked first) |
  | Any other role tag | none | — | no limit; listed by `validate` (M2, M-20) |

  The tag names are content vocabulary read in one module, as `sleep` reads `residential` in one place
  (`systems/sleep/src/place.rs` `SLEEPING_TAG`). The mapping is part of the pack's version: changing it changes
  results and bumps the pack's version. Q-LTa-5 asks the operator to confirm the station row. **The implementer
  re-reads every factor from the ICC's public-access text of the 2021 IBC and records the URL and read date in the
  module's doc comment and in §11; until read, the row is `status: verify` and the derivation for it refuses
  (`bodies-occupancy-unverified`) rather than guessing (tools-first).**
- **The residential form [Q-LTa-3, ruled B].** For a place with recorded residents (`residents_of(place)` non-empty —
  a home is a place someone lives in, whatever its tags; `home` does not depend on `sleep`'s vocabulary,
  `pr-home-pack.md` Q7), the **effective limit** is `load + residents`: a household may host as many guests as the
  code load of its floor. For the frozen design's reference flat (75 m² → load 4) this agrees with the parent's
  wording `max(load, residents + 4)`, and it removes the constant 4, which was itself "the IBC's figure for a
  residential room of 75 m²" (D-LT-4 rule 1). For a place without residents the effective limit is `load`.

  The residents count is read at the moment of the question, so it needs no stored copy and follows `home` exactly.

### 3.3 Admission (bodies `admits`)

`BodiesSystem::admits(world, arriving)`:

1. The place `to.place` has no `PlaceShape` with an `occupancy` → admitted (inert where its state is absent).
2. `home_of(arriving.person) == Some(to.place)` → admitted: **a resident is never refused at their own door (M2,
   M-19).**
3. `present` = the living Persons whose presence is in `to.place` (`standing_in`, plus any with a position-less
   presence there). `present ≥ limit(to.place)` → refused
   `Rejection::System { code: "place-full", detail: "<place name> holds its occupancy of <limit>" }`.
4. Otherwise admitted.

Everyone present counts toward `present`, residents included (D-LT-4 rule 3: "a place that holds `occupancy`
people"). Guests can therefore fill a home while its residents are out, and the residents still get in (rule 2).

### 3.3a Delta: passing through (DEV-a-9, operator ruling (a), 2026-12-14: "路过的人可以穿过")

Review #851 C1 measured residents stranded at Larkfield's stair landings (§11.1). The operator ruled that **people
passing through may cross**: an occupancy limit governs only people who stop in a place. Step 3 of §3.3 becomes:

3. *(stopping)* The walker stops in `to.place` — they have no walk, or their walk's remaining places (movement's
   `Walking::legs`, read by type, as `bodies` already reads `Walking` for rank) do not continue beyond it — and
   `present ≥ limit(to.place)` → refused `place-full` "… holds its occupancy of L", as before.
3a. *(passing through)* The walker's walk enters `to.place` as its next place (`legs[0] == to.place`) and continues
   to `legs[1]`: they are admitted **when the next place admits them**, by these same rules applied to `legs[1]`
   with the rest of the route (so a chain of landings is decided by the first place on it where the walker would
   stop, or by a place with no limit, which admits), and while the floor of `to.place` still has room for them and
   for every absent resident: `present + residents absent < floor holds` (`⌊(capacity − 1) / 4⌋ + 1`, `ARC-340`'s
   rule). Otherwise refused `place-full`, naming the place that refused ("… holds as many as its floor holds", or
   the next place's own refusal). The floor guard keeps E3's guarantee (I-a-4): an admitted walker always has a free
   point, because nobody — stopping, passing or resident — is admitted beyond what the floor holds.

**Known property (review N-d1, 2026-12-14): passing through, then stopping.** A walker admitted as a passer whose walk
then ends in the place — replaced by a new `walk-to` or `move`, stalled after `WAITS_MAX`, or turned away at a next door
that filled meanwhile — is now stopping there, possibly above its limit; a controller could even do it on purpose. The
floor guard still holds, so nobody is beyond what the floor holds and E3's guarantee stands; only the occupancy limit,
the code-load approximation for people who stop, can be exceeded, by people already inside, and every later entrant is
checked against it. The Larkfield day runs report it (`walk_endings_over_limit`, `landings_over_limit`), not gated.
A deliberate exploit (N-d2) would show as repeated walk replacements on full landings; its remedy, a rule on the
ending walk, would be a separate ruling.

Unchanged: a place without a limit admits everyone (step 1); a resident is always admitted home (step 2); a `move`
(no walk, or a walk that does not enter `to.place` next) is stopping. `admits` stays pure and reads only `PlaceShape`,
presence's `Presence`, movement's `Walking` (by type) and home's `home_of` / `residents_of`.

### 3.4 The genesis capacity count (bodies)

For a place with a limit, the population its floor must hold becomes

```text
held = min(reach, limit + residents)        needed = 4·(held − 1) + 1  (+ the objects' blocks, unchanged)
```

- `limit` here is the **effective** limit of §3.2 (`load + residents` for a home, `load` otherwise), not `load`.
  `limit + residents` is the most people the place can ever hold: non-residents are admitted only while fewer than
  `limit` are present, and then every resident may still arrive. So a home holds at worst `load + 2·residents`:
  guests fill it to `load + residents` while its residents are out, and then every resident returns.
- For a place without a limit, `held = reach`: `ARC-340` unchanged.
- Both call sites in `genesis.rs` (place-shaped and object-placed) use one function `held(world, place, shape)`.
- **Authored over-occupancy (F-a-3):** a place whose non-residents authored into it at genesis exceed `limit` is
  refused `bodies-over-occupancy`, naming the place, the count and the limit. Otherwise E3's guarantee could fail on
  the first resident who walks in.
- **Order (F-a-4):** if C0 finds `Home` already reduced when `place-shaped` is checked, `residents_of` is read
  directly. If not, `bodies` additionally re-runs `held` for a home place when it hears `housed` (decoded through
  home's published `Housed` type, `ARC-28`), so the check is made once the residents are known, whatever the order.
  C0 records which applies; the second is the existing object-placed precedent (a check deferred to the generation
  where its inputs exist).

### 3.5 What `validate` reports
`mineworld validate` lists, under one heading, every place with `occupancy: ibc` whose tags map to no use, with "no
limit". C2 audits the `validate` report seam (`tools/cli/src/main.rs` ~l. 866) and adds the listing there; it is
information, not a refusal (M2).

### 3.6 The two gate questions (`CLAUDE.md` §4, `ENGINEERING_RULES.md` §§11–12, 22)
- **3D embodied client.** Admission is decided at the doorway crossing, on the server, from semantic state (who is in
  the place, whose home it is). A Minecraft-like client walking through a door sends the same `walk-step`/`move` and
  receives `place-full` or a `turned-away` walk end. No client geometry or navmesh is involved. **Yes.**
- **2D and 3D share it with no duplicated logic.** Both clients only render the rejection reason and the walk ending
  from the one shared locale file (`clients/shared/settings/locale`). Neither evaluates occupancy. **Yes.**
- **The client's own key-walk at a full door (review #835 N1).** A player's key-walk is embodied input: the body
  moves locally, "never running more than a stride ahead of the last accepted position", reports `move`s, and when a
  request is refused "the next observation puts the body where the world says" (`clients/2d/scripts/walker.gd`
  header; step-11 §7.1 rule 4; `ARC-26`). A key-walk that reaches the doorway of a full place is refused at `move`
  with `place-full`. The rule this PR states and C4 tests: **the body holds at the door.** It returns to the last
  accepted position on the near side of the doorway and does not cross it locally until a `move` across is accepted.
  At no rendered frame, during the refusal or the reconciliation, is the avatar inside the far place, inside the door
  frame's solids, or interpenetrating another person (memory `no-interpenetration`). This is the existing
  reconciliation rule applied to a new refusal, not new client logic. If C0's audit or C4's test shows a client
  moving the body *through* the frame on reconciliation (for example by interpolating across it), that is recorded as
  a deviation and brought back. It is not patched silently in this PR.

### 3.7 The reuse question, both halves (`REUSE_POLICY.md`)
- **Are we reinventing a wheel?** Occupancy *data* is reused: the IBC table is the published standard, not a
  MineWorld invention. The *mechanism* (count people present against a number at a door) is a few lines over state
  `bodies` and `presence` already own. Crowd-simulation libraries (e.g. Vadere, JuPedSim, MIT/LGPL) model egress
  flow and density, not admission to a semantic Place, and would force their own execution model on movement.
  Declined; no new dependency, so no `DEP-` record is required; the choice is recorded in the ARC amendment.
- **Are we forcing a wheel where it does not fit?** Using an egress-design maximum as an admission limit is a stated
  approximation (D-LT-4 rule 1), kept explicit in the record and opt-in per place (Q-LTa-2).

---

## 4. Invariants this PR keeps (from the parent §14.1, specialised)

- **I-a-1 (= I-LT-1, I-LT-6).** No bundled world changes behaviour: with no `occupancy` authored anywhere, every
  journal row of every bundled world's parity run is byte-identical to the base build's. Fingerprint lines that name
  pack versions may move only as Q-LTa-4 allows.
- **I-a-2 (= I-LT-7).** `bodies` alone decides admission and placement. presence asks and records. movement routes
  the answer and writes only its own `Walking` and `walk-ended`. `bodies` reads `home` through `home_of` and
  `residents_of` only; `home` gains nothing.
- **I-a-3.** One function (`presence::admission`) answers the question for the dispatch and for every arrival build.
- **I-a-4.** E3 never panics in a world that passed genesis: every admissible population fits (§3.4).
- **I-a-5.** A resident is never refused `place-full` at their own home.
- **I-a-6.** An unmapped role tag never yields a limit.
- **I-a-7.** The kernel is untouched.

---

## 5. Tests and their owners (test rules §26)

| Failure class | Owner | Test |
| --- | --- | --- |
| Seam semantics: `admits` asked only on entering; first refusal wins; default inert | Unit/contract in `systems/presence` | a test resolver that refuses one place; within-place arrivals never ask it; no resolver → `admission == admit` |
| `move` and `walk-step` route the refusal; the walk ends `turned-away`, nobody moves, host stops stepping | Integration in `systems/movement/tests` with a test resolver | facts listed exactly; `is_walking` false after |
| Derivation arithmetic and table lookups; decode forms and refusals | Unit in `systems/bodies` (`occupancy.rs`) and section decode tests (`tests/layout_section.rs` pattern) | hand-computed loads for the §2.3 rooms; `ibc`, `12`, `0`, `-1`, `"many"` |
| Admission and resident exemption against real geometry | Integration in `systems/bodies/tests` (`scenarios.rs` pattern) | limit + 1 non-residents; full home + resident; unmapped tag |
| Genesis count, over-occupancy refusal, housed order | Integration in `systems/bodies/tests/genesis.rs` | a 100-reach world whose shop has limit 10 loads; the same with `occupancy` removed is refused `bodies-capacity` (M-6) |
| Crate isolation | `systems/bodies/tests/isolation.rs` | `bodies` uses only `home_of`, `residents_of`, `Housed` from `mineworld-home` |
| Real-binary lifecycle: create → load → act → refuse → persist → restart → verify | `tools/cli/tests/occupancy.rs` (new), the `home.rs` `kill_and_resume` and `bodies_yard_restart.rs` patterns | §6 C4 |
| Existing-world parity | `tools/cli/tests` base-build parity (`scripts/ci_parity.py`, the N2 journal-row method) | journal rows byte-identical for Market Town, Social Café, Lakeside, bodies-yard |
| Real-LLM Gate | **NOT REQUIRED.** No LLM-facing semantics change; no paid call (I-LT-9) | — |
| Terminal CI | impact-selected CI on the exact final head (`scripts/ci_impact.py`) | — |

Mutants (each must turn a named test red; recorded in §11):

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-5 (parent) | occupancy ignored at admission | C3/C4 occupancy test (the limit + 1-th person admitted) |
| M-6 (parent) | capacity uses reach again | C3 genesis test (100-reach world refused) |
| M-19 (parent) | residents counted against occupancy at their own door | C3/C4 resident test (P-11 shape) |
| M-20 (parent) | an unmapped role tag defaults to occupancy 0 or 1 | C2 unmapped-tag test; C3 (no refusal) |
| M-a1 | `admission` asked in `move`'s validate but not in the arrival build | C1 walk-step test (a walk crosses into a full place) |
| M-a2 | `walk-step` refusal leaves `Walking` recorded | C1 (`is_walking` true after; the host would step forever) |
| M-a3 | `held` omits `+ residents` | C3 E3 test: fill a home with guests, walk every resident in — panics |
| M-a4 | `admits` asked for within-place strides | C1 (a full place's own occupants cannot take a step) |
| M-a5 | derived load recomputed at runtime instead of stored | C4 restart test with a table edit simulated in a unit seam: stored load wins |
| M-a6 | within one wake, admissions are asked against the wake's starting count, so both of two same-instant entrants are admitted at limit − 1 (review #835 N2) | C1/C3 same-wake test: two walkers reach the door of a place holding limit − 1 in one wake; exactly one is admitted, the higher-ranked by `ARC-333`, and the other ends `turned-away` |
| M-a7 | the resident exemption is keyed on having *any* home (`home_of(p).is_some()`) rather than this home (`home_of(p) == Some(to)`) | C3 resident test: a resident of another home walking into a full home is refused `place-full` |

---

## 6. Commit plan

Each commit tracks implementation, validation and review separately (`[ ]` until done with evidence in §11).
Commit with `git commit -F`. Re-read every file before editing.

### C0 — Base and re-audit (Markdown only)
1. **Goal.** Confirm the base and settle the four audit items this design leaves to repository truth (F-a-4, F-a-5,
   the schema-version precedent, consumers of `walk-ended`), before code.
2. **Scope.** §11 of this file only. Non-goal: any code.
3. **Plan.**
   - [x] Implementation (§11.1 C0-1 … C0-8): record the base commit; record the kernel's genesis order of `housed` vs `place-shaped`
     (F-a-4); list every runtime caller of `presence::arrivals` with `from = None` (F-a-5); read the ARC-25 /
     ARC-370 precedent and state which versions this PR bumps (Q-LTa-4); list every consumer of `walk-ended`'s
     outcome in Rust, Python and GDScript; record whether RP-a's one-wake stride batch on the base resolves
     sequentially or against one snapshot (§3.1, N2); record how the 2D (`walker.gd`) and 3D clients reconcile a
     refused `move` at a doorway (§3.6, N1).
   - [x] Validation: N/A (no code). Each finding cites file and line.
   - [x] Review: check each finding against this design's §3; any that contradicts it is a recorded deviation (DEV-a-1, DEV-a-2, DEV-a-3).
4. **Validation.** None.
5. **Acceptance.** §11 holds the base, the four findings with citations, and the version list.
6. **Edge cases.** A runtime first placement that cannot be refused by its caller (no error path) stops the PR and
   goes to the operator.
7. **Commands.** `git log`, `grep`, reading.
8. **Boundary.** Markdown only.

### C1 — presence's admission question and movement's routing (`ARC-39` amendment)
1. **Goal.** The seam exists and is inert: §3.1. Separate from bodies so that the contract change is reviewable on
   its own and proven not to move any world.
2. **Scope.** `systems/presence/src/resolve.rs` (`ArrivalResolver::admits`, `admission`, driver), `src/lib.rs`
   (export), `systems/movement/src/system.rs` (`move` validate; `walk-step` resolution), `src/event.rs` (`Ended::
   TurnedAway`), `systems/movement/README.md`, `systems/presence/README.md`, `docs/decisions/ARC-<n>.md` (amends
   `ARC-39`) and `INDEX.md`, `docs/MODULE_SPEC.md` (walk endings), the shared locale `walk` ending string if one is
   shown. Non-goal: any `bodies` change.
3. **Plan.**
   - [x] Implementation (§11.1 C1): add `admits` with the default; add `admission`; make the driver call it; route it in
     `move` validate; end a refused walk `turned-away` before `arrived`; consumers found in C0 accept the outcome.
   - [x] Validation (§11.1 C1; the Market Town parity run is combined with C4's, DEV-a-5): presence unit tests with a test resolver (entering vs within-place; first refusal wins; default
     inert); movement integration tests (`move` refused with the resolver's code; `walk-step` ends `turned-away`,
     no `arrived`, `Walking` removed); the same-wake rank-order case with a test resolver that admits one more;
     M-a1, M-a2, M-a4, M-a6 planted and caught; the full movement and presence test
     suites green; a Market Town 2-day base-build parity run, journal rows identical.
   - [x] Review (§11.1 C1): every arrival path still goes through one driver; no pack can now refuse inside a place; the
     amendment text states the one new power and nothing else.
4. **Validation.** As above. Negative: a resolver refusing with a non-`System` rejection is still passed through
   (presence does not re-code it); no resolver registered → identical.
5. **Acceptance.** With no resolver overriding `admits`, the Market Town and bodies-yard parity runs are
   journal-identical to the base build; the new tests pass; each mutant turns a named test red.
6. **Edge cases.** An admission refusal of a newcomer's first placement propagates through the newcomer path's
   existing refusal (C0's list); a `move` whose stride is within the place never asks.
7. **Commands.** `cargo test -p mineworld-presence -p mineworld-movement`, `cargo clippy -p … -D warnings`,
   `cargo fmt --check`; parity through `/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`.
8. **Boundary.** Seam and routing only.

### C2 — `body.occupancy`: decode, derivation, table, report
1. **Goal.** Occupancy is place data, stored resolved, cited (§3.2, §3.5).
2. **Scope.** `systems/bodies/src/section.rs`, `component.rs` (`PlaceShape.occupancy`), new `occupancy.rs`,
   `event.rs` (encode), the generated schema (`docs/reference/schema/…`), `docs/MODULE_SPEC.md` `body:`,
   `systems/bodies/README.md`, `tools/cli` `validate` listing. Non-goal: admission.
3. **Plan.**
   - [x] Implementation (§11.1 C2): the two forms; `Occupancy { load, basis }`; the table with its citation, read date and URL
     re-read from the ICC public-access text; `skip_serializing_if`; the `validate` listing.
   - [x] Validation (§11.1 C2): unit loads for the §2.3 rooms; decode refusals; a bundled world's `place-shaped` facts
     byte-identical (no field); `validate` lists an unmapped `ibc` place; M-20 planted and caught.
   - [x] Review (§11.1 C2): no factor typed without its citation; integer arithmetic only; the mapping is in one module.
4. **Validation.** As above.
5. **Acceptance.** Every bundled world's genesis facts are byte-identical; the table cites and dates every row.
6. **Edge cases.** A row not yet re-read → `bodies-occupancy-unverified` at seeding, never a guess. A floor so small
   the load is 0 → 1.
7. **Commands.** `cargo test -p mineworld-bodies`, clippy, fmt; schema regeneration command per `ARC-90`.
8. **Boundary.** Data and report only.

### C3 — Admission, resident exemption, the genesis count
1. **Goal.** §3.3 and §3.4: `place-full`, residents always in, `min(reach, limit + residents)`, over-occupancy
   refused, housed order handled.
2. **Scope.** `systems/bodies/src/resolve.rs` (`admits`), `genesis.rs` (`held`, both call sites,
   `bodies-over-occupancy`, the `housed` re-check if C0 needs it), `system.rs` (subscription if needed),
   `Cargo.toml` (`mineworld-home`, commented as the precedent), `tests/isolation.rs`, `docs/decisions/ARC-<n>.md`
   amending `ARC-340`, `docs/MODULE_SPEC.md`.
3. **Plan.**
   - [x] Implementation (§11.1 C3; the over-occupancy refusal held on DEV-a-1): as stated, with Q-LTa-3's chosen residential form.
   - [x] Validation (§11.1 C3; over-occupancy refused: NOT RUN, DEV-a-1): bodies integration tests: limit + 1; a home of residents r filled with guests, each resident
     admitted, the next guest refused, the floor holds everyone (P-11 shape, no E3 panic); a 100-reach town whose
     rooms have limits loads, the same without `occupancy` is refused `bodies-capacity`; over-occupancy refused;
     isolation test; a resident of another home refused at a full home; M-5, M-6, M-19, M-a3, M-a7 planted and
     caught.
   - [x] Review (§11.1 C3): E3's guarantee re-derived in the record; no write to `home`; `admits` pure.
4. **Validation.** As above; the full bodies suite green.
5. **Acceptance.** The tests above pass; the mutants are red; bundled worlds' journals still identical (no limits).
6. **Edge cases.** A person whose home is the place but who is dead → `home_of` makes no liveness claim; a dead
   person cannot act, so no case arises; recorded. A place with residents but no `occupancy` → no limit.
7. **Commands.** `cargo test -p mineworld-bodies`, clippy, fmt.
8. **Boundary.** bodies only.

### C4 — Real-binary lifecycle, clients' reason, parity evidence
1. **Goal.** The integration checkpoint of §1.2, and the shared client label.
2. **Scope.** `tools/cli/tests/occupancy.rs` and a fixture world under `tools/cli/tests/worlds/occupancy-town/`
   (a street, a shop with a small stated limit, a 2-resident home with `occupancy: ibc`, people placed to fill
   them); `clients/shared/settings/locale/{en.po,zh_Hans.po,messages.pot}` (`reason.place-full`, the `turned-away`
   string); §11 evidence. Non-goal: bundled content.
3. **Plan.**
   - [x] Implementation (§11.1 C4): the fixture and the test, following `home.rs` `kill_and_resume` (server, client join,
     intents, SIGKILL, restart) and `bodies_yard_restart.rs` (two processes, identical bytes, `replay`).
   - [x] Validation (§11.1 C4; the 3D door-hold S-test NOT RUN, DEV-a-2; the 2D footprint claim INCONCLUSIVE): the scenario passes; the run is byte-identical across two processes and after kill/restart;
     `mineworld replay` re-executes it identically; the base-build parity of every bundled world (journal rows) is
     recorded; the door-hold S-test (§3.6, N1) in both clients: a 2D client key-walk into the doorway of the full
     shop (the `client_2d_interact.rs` / `client_2d_bodies.rs` pattern) and a 3D headless key-walk probe (the
     `client_3d_market.rs` pattern) each assert the `place-full` reason is shown and that at every sampled frame the
     avatar stays on the near side, outside the frame's solids and clear of other people.
   - [x] Review (§11.1 C4): the test cannot pass vacuously (it counts a `place-full` refusal and a `turned-away` before any
     comparison, `ARC-23`).
4. **Validation.** As above.
5. **Acceptance.** §1.2 observed; evidence rows in §11 with counts and wall time.
6. **Edge cases.** Restart between a refusal and the controller's next act: the refusal left no state, so the next
   attempt is decided afresh against the restored count.
7. **Commands.** `cargo test -p mineworld-cli --test occupancy`; parity commands per the N2 method
   (`sqlite3 … select revision, at, action_id, hex(entry) from journal where revision > 1`), through `with-slot.sh`.
8. **Boundary.** Tests, fixture, locale, evidence.

---

## 7. Risks

| Risk | Mitigation |
| --- | --- |
| The seam change is used later to refuse arrivals for reasons unrelated to admission | `admits` is asked only on entering a place, returns the pack's own code, and the amendment record names admission as its only purpose |
| E3 panics in a town where a count was missed | §3.4's three counts, M-a3, the P-11 scenario; LT-f's P-1 run on Larkfield-100 |
| A refused walk loops in the host | the walk ends (`turned-away`), M-a2 |
| Version bumps move existing fingerprints | Q-LTa-4; journal-row parity is the proof that behaviour did not move |
| Performance at 100 people: `residents_of` and the present count per door crossing | both O(n) scans, only on entering a place; LT-f P-1 measures |

---

## 8. Execution contract (filled, not approved)

```text
PROJECT / PR:            research-use — LT-a "per-place occupancy, place-full, residents admitted" (Step LT,
                         pr-large-towns.md §6). One PR, commits C0–C4.
PRIMARY DESIGN DOC:      .structured-coding/plans/research-use/pr-lt-a-occupancy.md (this file)
RELATED / BINDING DOCS:  pr-large-towns.md (FROZEN r4: §4.4, §6, §7.5 P-11, §10.3, §10.5, §14.1); CLAUDE.md;
                         docs/CORE_CONCEPTS.md; docs/ENGINEERING_RULES.md; docs/ENGINEERING_STANDARDS.md;
                         docs/MODULE_SPEC.md (body:); docs/REUSE_POLICY.md; ARC-39, ARC-340, ARC-26, ARC-28,
                         ARC-75, ARC-90, ARC-25; pr-home-pack.md §8
IMPLEMENTATION BASE:     origin/main at the PR's start, recorded in its handoff. Prerequisites: none (parent §14);
                         this design frozen by the operator
APPROVED SCOPE:          §1.3 of this file; nothing in §1.4
FROZEN INVARIANTS:       §4 (I-a-1 … I-a-7) and the parent's I-LT-1, I-LT-6, I-LT-7, I-LT-9
APPROVED SEQUENCE:       C0 → C1 → C2 → C3 → C4 (§6)
VALIDATION BUDGET:       unit/integration/static tests unrestricted; real-binary and parity runs through
                         /Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh, each ≤ ~15 min, total
                         ≤ ~1 h wall; no local full-workspace test run while other lanes are active
                         (memory local-load-ci-gate; CI is the gate); no paid model call (I-LT-9)
REQUIRED LIVE DOCS:      this file §11
HANDOFF FILE:            .structured-coding/plans/research-use/handoff-lt-a.md (created by the implementation
                         session)
ENDPOINT AUTHORITY:      implementation + local validation: authorized
                           source: operator ruling 2026-12-13, "全部照建议，审过即定稿", relayed by the coordinator,
                           with review #835 PASS-WITH-NITS folded in (r2); the parent's §14
                         semantic commits: authorized
                           source: same; working rules §14
                         branch push / PR create-update: authorized for the implementer's own feature branch;
                         never force-push, never push main
                           source: operator grant 2026-11-27 (CLAUDE.md §3.4)
                         CI repair to review readiness: authorized
                           source: CLAUDE.md §3.4; working rules §21
                         merge: never by the implementation session; the primary merges only under CLAUDE.md
                         §3.4's conditions
IMPLEMENTER MODEL:       Opus (parent Q-LT-10: LT-a touches determinism and a frozen decision)
POST-MERGE SYNC OWNER:   the primary owns pr-large-towns.md §6/§15 and overall.md; the implementation session owns
                         this file's §11, merge identity, evidence and deviations
NORMAL STOP CONDITION:   LT-a READY FOR OPERATOR REVIEW — DO NOT MERGE
STOP CONDITION:          C0–C4 complete + their validation + PR opened + impact-selected CI green on the exact
                         final head
MATERIAL-DEVIATION STOP: any change to §3's contracts beyond the operator's §9 answers, to §4, or to the parent's
                         frozen sections
MERGE AUTHORITY:         never without explicit authorization
```

---

## 9. Questions for the operator (all ruled as recommended, 2026-12-13; see the header)

| # | Question | Options | Recommendation |
| --- | --- | --- | --- |
| **Q-LTa-1** | The arrival seam (`ARC-39`) forbids a resolver to refuse an arrival, and D-LT-4 says "movement asks no new question". Admission at the door needs one of them to change. How? | **A.** Amend `ARC-39`: a resolver may refuse an arrival that *enters* a place (`admits`, default admitted), asked by one presence function that `move`'s validate and every arrival build share; a refused walk ends `turned-away`. **B.** movement reads `bodies`' occupancy directly. **C.** Refuse only at resolution, no movement change | **A.** It keeps `bodies` the only decider and presence the only recorder (I-LT-7). B moves a `bodies` rule into movement (two owners). C leaves the walk recorded, so the host steps a refused walker every stride for ever |
| **Q-LTa-2** | Derived occupancy is below reach in four existing places (§2.3: Market Town store 10 < 12, workplace 4 < 12; Lakeside bakery 8 < 10, boathouse 8 < 10), so D-LT-4 rule 5 is false and default-on derivation is not invisible (I-LT-6). How should derivation be enabled? | **A.** Opt-in per place: `body.occupancy: ibc` or a number; absent = no limit; LT-c writes `ibc` on every Larkfield place. **B.** Default on; re-baseline Market Town, Social Café and Lakeside where it matters. **C.** Default on, with a world-level switch | **A.** No existing world changes, rule 5 holds vacuously, and the generator states the limit on every place it builds. B breaks I-LT-1. C needs a world-level section `bodies` does not have |
| **Q-LTa-3** | D-LT-4 leaves the residential rule's final form to this design. Which? | **A.** `max(load, residents + 4)` (the frozen wording). **B.** `load + residents` | **B.** It is the same for the reference 75 m² flat and removes the constant 4 (`tools-first-no-hand-tuning`): a household may host as many guests as its floor's code load |
| **Q-LTa-4** | Version bumps required by `ARC-25` (bodies, possibly movement's `walk-ended` schema) move the genesis/composition fingerprint lines of every bundled world with bodies, while every journal row stays byte-identical. Is that within I-LT-1? | **A.** Yes, as for N2 (`sleep-until`, commit `e0f22c7b0`: "summary identical except … fact fingerprint"). **B.** No: no bump, accept that an older binary could resume a newer save | **A.** It is the repository's precedent, and journal identity proves behaviour did not move |
| **Q-LTa-5** | Which IBC row applies to a rail station hall and ticket office? IBC Table 1004.5 has no rail-station row | **A.** "Airport terminal — waiting areas", 15 ft² gross. **B.** "Assembly — standing space", 5 ft² net. **C.** No limit (as outdoor) | **A.** It is the closest published row for a passenger waiting area, and is the more conservative of A and B |

---

## 10. Fit with the other LT designs

- **RP-a (`pr-research-parity.md` §9, recorded on review #851, 2026-12-13).** RP-a removes `walk-step` and strides
  walkers in its stride clock (`systems/movement/src/clock.rs`). **Whichever of RP-a and LT-a lands second moves
  `turned_away` into `clock::stride`** — after `reachable`, before `arrived`; a refusal ends the walk and moves
  nobody — and moves M-a1, M-a2 and M-a6 with it; on the clock M-a6 becomes a named test (two walkers at a door
  holding limit − 1 in one instant: exactly one admitted, the higher-ranked by `ARC-333`). Both bump
  `MovementSystem`; the baselines are re-recorded once, after both (DEV-a-6).
- **LT-s** (`pr-lt-s-sleep-home.md`) uses the same read of `home` (`home_of`, `residents_of`) from `sleep`. An invited
  guest is still subject to the home's occupancy: an invitation is permission to sleep, not admission past a full
  door. `home` is a hard, read-only crate dependency of both `bodies` (here) and `sleep` (LT-s); neither writes it.
  LT-s §7 records the cross-design check order in `sleep`'s validate (place permission before CC-d's speaking `Busy`);
  LT-a does not touch `sleep`.
- **LT-c** writes `occupancy: ibc` on every generated place if Q-LTa-2 is answered A, and prints the derived limits in
  its plan report (parent §5.3 step 7).
- **LT-f** P-9 tabulates `place-full` refusals by roster position; P-11 is this PR's C3/C4 scenario at Larkfield
  scale.

---

## 11. Ledger (live)

### 11.1 Evidence
- 2026-12-13, design session: the audit of §2 at `3b85e933e`; the occupancy table of §2.3 computed from the place
  files listed there.

- 2026-12-13, implementation session, **C0 (base and re-audit)**. Worktree
  `/Users/yuema137/mineworld-worktrees/impl-lt-a`, branch `impl/lt-a-occupancy`, **base `origin/main @ ee648196e`**
  (#836 on top of #835, this design). No prerequisite (parent §14).

  **C0-1 — genesis order of `housed` vs `place-shaped` (F-a-4).** `worldpack/src/load.rs` `initial_facts`
  (l. 349–420): passages, then authored locations (`catalog::located`), then configuration, then context facts,
  then sections in `sectioned_files` order — items', organizations', **places'**, **people's** — each in key order.
  `home:` is a person section (`systems/home/src/section.rs`, `CARRIED_BY = [Person]`), `body:` a place section.
  `kernel/src/dispatch.rs` `Dispatcher::genesis` (l. 510) records every initial fact as one generation and `reduce`
  (l. 606) reduces it fact by fact, in order. So **`Home` is not yet reduced when `place-shaped` is checked**: the
  second branch of §3.4 "Order" applies (bodies re-runs `held` for a home place when it hears `housed`).
  Consequence found here (see C0-7): the same order also blocks §3.4's over-occupancy refusal.

  **C0-2 — arrival builds with `from = None` (F-a-5).** Every caller of presence's `arrival` / `arrivals` outside
  tests: `systems/movement/src/system.rs` `arrived` (l. 345; `move`, `walk-step`), `systems/bodies/src/shove.rs`
  (l. 136, 162; within one place), `systems/posture/src/system.rs` (l. 142, 284; a seat in the actor's place),
  `worldpack/src/catalog.rs` `located` (l. 77; genesis). **No production runtime arrival has `from = None`.** The
  newcomer admission (`systems/attributes/src/newcomers.rs`) states only attribute facts and places nobody; a hosted
  seat joins a person placed at genesis (`server/src` states no `arrived`). The genesis `located` facts are built by
  `initial_facts` against the assembled world *before* any genesis fact is reduced, so when they pass through the
  driver no `PlaceShape` exists and `bodies`' `admits` is inert (step 1 of §3.3). **Corrected understanding:** §3.1's
  "genesis first placements are not built through `arrivals`" is true of `arrivals`, but `arrival` (singular) shares
  the driver `resolve::resolve`. Asking `admission` in that driver is still correct and changes nothing at genesis,
  because the state it would read does not exist yet. No caller lacks an error path, so the C0 stop condition (§6 C0
  item 6) does not trigger.

  **C0-3 — versions (Q-LTa-4, `ARC-25`, `ARC-370`).** Precedents: `ARC-370` "a persisted version is per System and
  per component/event type, not per variant"; `ARC-307` added `PlaceShape.furnishings` with
  `skip_serializing_if` and kept schema 1 (`systems/bodies/src/component.rs` l. 156–158). This PR bumps:
  `MovementSystem` 3 → 4 and `walk-ended` schema 1 → 2 (a new `outcome` variant, `turned-away`); `BodiesSystem`
  12 → 13 (admission changes results). `place-shape` (component) and `place-shaped` (event) stay schema 1, by the
  `ARC-307` precedent: the field is absent unless authored, so every existing encoding is byte-identical, and a
  save with it can only be written by a build that is already at version 13. `PresenceSystem` stays 1: with no
  resolver overriding `admits` its results are unchanged, and it gains no vocabulary. **Shared-file conflict:**
  RP-a (`impl/rp-a-walking-speed`, uncommitted in `/Users/yuema137/mineworld-worktrees/impl-rp-a`) also moves
  `MovementSystem` 3 → 4; whichever lands second takes 5 (reported to the coordinator).

  **C0-4 — consumers of `walk-ended`'s outcome.** Rust: only `tools/cli/tests/give_way_restart.rs` (asserts
  `Arrived`), no production consumer outside `systems/movement`. Python: `cognition/lm-controller/src/
  mineworld_cognition/memory/render/movement.py` `ENDINGS` maps an unknown outcome to "stopped walking" (l. 19–27),
  so `turned-away` renders as "stopped walking" — accepted unchanged, since cognition prompts are a non-goal (§1.4);
  a dedicated phrase is a follow-up for the LT-f/LM lane. `clients/agent` reads `walk-ended` only as a wake-up kind
  (`inbox.py` l. 55, `player.py` l. 534), never the outcome. GDScript: `clients/2d/scripts/walker.gd` ends its pacing
  when the `walking` record disappears (l. 340) and emits `walk_ended(completed)`; `clients/shared/sitting/
  sit_chain.gd` and `clients/3d-spike/scripts/slice/player_seat.gd` read only that boolean. **Every consumer already
  treats an unknown outcome as "the walk ended".** No consumer change is needed in C1.

  **C0-5 — RP-a's one-wake stride batch (§3.1, N2).** On the base there is no batch: each `walk-step` is its own
  request, so admissions are sequential in request order. On RP-a's branch (read, not written:
  `impl-rp-a/systems/movement/src/clock.rs`, uncommitted) `walk-step` is removed and replaced by a `stride-clock`
  Process with **one tick (one wake) per walker per world second**; each wake strides the highest-ranked walker
  not yet strided at that instant (`next_walker`: `(walking.started, id)`, `ARC-333` R1), and the kernel reduces
  each wake fully before the next wake at the same instant ("one wake per stride is what lets walker k + 1 see
  walker k", `clock.rs` header). **So RP-a resolves strides sequentially in rank order, against the world with
  every earlier stride of the instant already reduced**: §3.1's first case applies and no driver change is needed for
  N2. **Shared-file conflict:** RP-a deletes `walk-step` and moves the stride into `clock::stride`; this PR's
  `turned-away` routing (C1) is written as one movement function both `walk-step` (base) and `clock::stride` (RP-a)
  can call, so the second branch to land re-homes one call (reported to the coordinator). On the base, M-a6 is
  tested as two strides at one instant in sequence; its rank-order half becomes testable when RP-a lands.

  **C0-6 — clients at a refused doorway crossing (§3.6, N1).** 2D (`clients/2d/scripts/walker.gd` `_walk_keys`
  l. 368–399): a key-walk that reaches a disclosed doorway (`DOOR_STEP_M`) or steps into another place sends the
  crossing `move` and `return`s **without moving the body**; the body's `body_plan` changes only on an accepted
  result (`resolved`, l. 251–260). A refusal sets `_reconcile_next` and the next observation puts the body where the
  world says (l. 129–142). **The 2D body holds at the door**, as §3.6 requires; while the key stays held it re-asks
  the crossing once per answered request (doors stay armed after a refusal), which is recorded, not changed.
  3D (`clients/3d-spike/scripts/slice/slice_link.gd` `_physics_process` l. 596–640, `player.gd` `correct_to`
  l. 452): the body is simulated locally and **walks through the doorway first**; once it is in the far place's
  volume the link reports "the body on the far side, now" (`at != here`), and a refused `move` is answered by the
  correction rule, which glides (≤ 1 m, `GLIDE_UP_TO`) or snaps the body back. **So in 3D the avatar is drawn inside
  the far place for the frames between the crossing and the correction**, which §3.6 says must not happen. §3.6:
  "If C0's audit … shows a client moving the body *through* the frame on reconciliation … that is recorded as a
  deviation and brought back. It is not patched silently in this PR." Recorded as **DEV-a-2** (§11.2) and brought
  to the coordinator; C4's 3D door-hold S-test is held until it is ruled.

  **C0-7 — the over-occupancy refusal cannot be decided at genesis as written (follows from C0-1).** §3.4 refuses
  "a place whose non-residents authored into it at genesis exceed `limit`". Whether an authored person is a
  non-resident is known only after every `housed` is reduced; `place-shaped` is reduced before any of them. Checked
  at `place-shaped`, every resident authored at home counts as a non-resident, so a household larger than its
  home's `load` (e.g. four people in a 60 m² flat, load 3) would be refused — exactly what LT-c will generate (people
  start at home). Re-checked at each `housed` (the mechanism §3.4 gives for `held`), the condition
  `authored − present residents ≤ load + residents` becomes *easier* as homes are reduced, so an intermediate check
  refuses what the final state admits (a 5-person household in a load-1 home is refused at its first `housed`).
  `held`, in contrast, only grows as residents are known, so its re-check at `housed` is sound. No kernel hook
  marks the end of genesis, and the only later moment, generation 2, exists only for a fact stated in generation 1.
  The honest options are a new genesis fact (new vocabulary) or a changed §3.4 rule; both are material (working
  rules §7). Recorded as **DEV-a-1** (§11.2), brought to the coordinator with a recommendation; C3 implements
  everything else of §3.3–§3.4 and leaves only this refusal pending.

  **C0-8 — the IBC factors (§3.2, "re-read every factor").** The ICC's public-access viewer refuses automated reads
  (`codes.iccsafe.org/content/IBC2021P1/chapter-10-means-of-egress`, HTTP 403, 2026-12-13). Read instead: Washington
  State's adoption of the 2021 IBC, WAC 51-54A-1004 (Table 1004.5 reproduced in the adopted text),
  `https://lawfilesext.leg.wa.gov/Law/WAC/WAC%20%2051%20%20TITLE/WAC%20%2051%20-%2054A%20CHAPTER/WAC%20%2051%20-%2054A-1004.htm`,
  read 2026-12-13: Residential 200 gross; Business areas 150 gross; Mercantile 60 gross; Assembly without fixed
  seats, unconcentrated (tables and chairs) 15 net; Airport terminal, waiting areas 15 gross; Library, reading rooms
  50 net; no Washington amendment mark on these rows. Every factor of §3.2's table matches. The rows are therefore
  read (none stays `status: verify`), and C2 cites this source in `occupancy.rs`. Bounded deviation **DEV-a-3**.

  **Review of C0 against §3.** C0-1, C0-2, C0-4, C0-5 confirm §3 (C0-2 corrects one premise without a consequence).
  C0-3 fixes the version list. C0-6 and C0-7 contradict §3.6 and §3.4 respectively and are recorded deviations,
  escalated; C0-8 is a bounded substitution of source.

- 2026-12-13, **C1 (seam and routing)**. Implementation: `systems/presence/src/resolve.rs` —
  `ArrivalResolver::admits` (default `Ok`), `Arriving::enters`, `pub fn admission`, private `admitted` (admit, then
  each resolver's `admits` in catalog order for an entering arrival), and the driver `resolve` now starts from
  `admitted`, so `arrivals` and `arrival` ask exactly what `admission` asks; `src/lib.rs` exports `admission`.
  `systems/movement/src/system.rs` — `move`'s `validate` asks `admission`; `walk-step`'s resolution calls
  `turned_away` after the `reachable` check and before `arrived`: a stride into another place that presence `admit`s
  but `admission` refuses yields `walk-ended { turned-away }`, removes `Walking`, moves nobody (a stride `admit`
  refuses keeps its old owner refusal); `turned_away` is `pub(crate)` so RP-a's `clock::stride` can call it.
  `MovementSystem` 4; `src/event.rs` `Ended::TurnedAway`, `walk-ended` schema 2. Records: `docs/decisions/ARC-394.md`
  (new; one record amending `ARC-39` and `ARC-340`, number checked free against every lane's worktree — ARC-392 is
  RP-b's, ARC-393 CC-d's), `ARC-39` note, `INDEX.md` regenerated (`scripts/check_decision_ids.py --write-index`: "292
  decision ids, all distinct; index current"); `systems/presence/README.md`, `systems/movement/README.md`.
  `docs/MODULE_SPEC.md` names no walk ending, so it needs no change (N/A, audited by grep).
  Validation (working tree on `8174bba8f`): `cargo test -p mineworld-presence` PASS (new `tests/admission.rs` 4
  tests + 23 existing); `cargo test -p mineworld-movement` PASS (new `tests/admission.rs` 4 tests + 37 existing);
  `cargo clippy -p mineworld-presence -p mineworld-movement --all-targets -D warnings` PASS; `cargo fmt` applied.
  Mutants (each planted, run, restored from the index):
  M-a1 (driver asks `admit` only, validate still asks `admission`) — caught by presence
  `an_entry_is_asked_and_refused_with_the_resolvers_own_code`; movement's walk tests stay green because
  `turned_away` asks `admission` itself, so the arrival build is pinned at presence's seam. M-a2 (refusal leaves
  `Walking`) — caught by `a_walk_into_a_full_place_ends_turned_away_at_the_door`. M-a4 (`enters` always true) —
  caught by `people_inside_a_full_place_still_move_within_it` and `of_two_entrants_…`. M-a6 on this base: there is no
  batch to snapshot (C0-5), so the mutant has no expression here; `of_two_entrants_at_one_instant_only_the_first_takes
  _the_last_place` pins the sequential rule (two strides at one instant, the second turned away). Its rank-order form
  is testable once RP-a's clock lands (recorded for whichever branch merges second).
  Review: every arrival path (`arrival`, `arrivals`) goes through `resolve::resolve` → `admitted`; `admits` is asked
  only when `enters()`, so no pack can refuse inside a place; a non-`System` refusal is passed through unchanged
  (test `the_first_refusal_in_system_id_order_is_the_answer`); with no override `admission == admit` (test
  `where_no_resolver_has_state_admission_is_admit`). The ARC-394 text names the one power and its read limits.
  Process note (C1–C2): one `sed -i` and one `python3 -` heredoc were used on `resolve.rs` to renumber ARC-392 → ARC-394 before the rule was recalled;
  every later edit used scripted replacements or the editor.

- 2026-12-13, **C2 (`body.occupancy`: decode, derivation, table, report)**. Implementation:
  `systems/bodies/src/occupancy.rs` (new): `Use` (six IBC rows), `ROWS` (factor in ft² and the role tags, first
  match in table order, `outdoor` first → none), exact integer derivation `⌊area_mm² · 100 / (ft² · 9 290 304)⌋`,
  min 1 (the design's mm² column rounds two factors; the exact conversion is used instead, a bounded refinement),
  `Occupancy { load, basis }` with `Basis::{Stated, Ibc2021(Use)}`, `AuthoredOccupancy::{Ibc, Stated(1..=10 000)}`
  decoded with the author's message, `resolved` and `unmapped_note`; the citation and read date in its doc comment
  (DEV-a-3). `component.rs`: `PlaceShape.occupancy: Option<Occupancy>`, `skip_serializing_if` (the `ARC-307`
  precedent; schema 1 unchanged), `occupancy()`, `with_occupancy`. `section.rs`: `Written.occupancy`;
  `Body::Place(PlaceShape, Option<AuthoredOccupancy>)` (the authored form is resolved against the place's tags at
  `seed`, which is the only place tags are in reach; three test patterns updated); an object's body refuses it.
  **Bounded deviation DEV-a-4:** §3.5 asks `validate` to list unmapped `ibc` places, and the audit of
  `tools/cli/src/main.rs` `validate` found no seam through which a pack reports anything: added
  `AuthoredSection::notes(authored, tags) -> Vec<String>` (default none) and its erased `AuthoredContent::notes`
  (default none, so outside implementations keep compiling), `WorldPack::notes()` in `worldpack/src/read.rs`, and
  one `note` line per note in `validate`, printed only when there is one (every existing world's `validate` output
  is unchanged). Information only, never a refusal; no pack name appears in the CLI. Docs: `docs/MODULE_SPEC.md`
  `body` row, `systems/bodies/README.md`, `ARC-394` items 7–9, `docs/reference` regenerated (`mineworld reference
  --out docs/reference`: `section-body.schema.json`, `sections.md`).
  Validation (working tree on `2c8e1aecc`): `cargo test -p mineworld-bodies` — lib 33 (3 new occupancy unit tests:
  the §2.3 rooms by hand, the tag mapping, the unmapped case) and `tests/occupancy_section.rs` 3 (both forms,
  10 000, 0/−1/10 001/many/2.5 refused at the line, an object's body refused) PASS; the suite's other binaries PASS
  up to `isolation`, which then held C3's already-written expectation (re-run on C3); `cargo test -p
  mineworld-authoring -p mineworld-worldpack` PASS (every binary); `cargo test -p mineworld-cli --test reference`
  PASS (9, the regenerated reference is current); clippy `-D warnings` on bodies, authoring, worldpack and cli
  PASS; `mineworld validate tools/cli/tests/worlds/occupancy-town` prints exactly one note, "hall body: occupancy:
  ibc, but no role tag maps to an IBC 2021 Table 1004.5 use (tags: hall): no limit", and 35 genesis facts.
  Existing worlds: no place file states `occupancy`, so every `place-shaped` encodes as before (the field is
  skipped when absent); proven by the journal-row parity at C4.
  M-20 (an unmapped `ibc` tag resolves to a limit of 1, planted in `resolved`) — caught by the lib test
  `an_unmapped_ibc_place_resolves_to_no_limit_and_is_noted` (FAILED under the mutant; restored from the index).
  Review: every factor is in `ROWS` with its row's name in `Use`'s docs and the citation in the module header; no
  float; the tag vocabulary is read in this one module; the resolved number is stored, never recomputed (M-a5's
  claim, tested at C4).

- 2026-12-13, **C3 (admission, resident exemption, the genesis count)**. Implementation:
  `systems/bodies/src/occupancy.rs` — `PLACE_FULL`, `present` (living Persons with a presence in the place,
  residents included), `limit` (effective: `load + residents`), `residents` (home's `residents_of`, plus the person
  of a `housed` being reduced), `admits` (§3.3 steps 1–4), `held` (`min(reach, limit + residents)`);
  `resolve.rs` — `ArrivalResolver::admits` for `BodiesSystem` delegates to it; `genesis.rs` — `holds` (one
  capacity check for `place-shaped` and `housed`) and `rehoused`, `placed` (object-placed) counts `held`;
  `system.rs` — subscribes to home's `Housed` and re-checks the home; `BodiesSystem` 13; `Cargo.toml` —
  `mineworld-home` as a crate dependency with the precedent comment; `tests/isolation.rs` — the pack-crate list
  gains `mineworld-home`, and a new test holds that only `home_of`, `residents_of` and `Housed` are used and that
  home names no `bodies`; `tests/rapier_pin.rs` literal 12 → 13 (the pin moves with the pack's version);
  `tests/support/mod.rs` — `Plan.homes` (installs `home`, states `housed` after every `place-shaped`, the loader's
  order). Docs: `ARC-394` items 10–15, `ARC-340` note, `docs/MODULE_SPEC.md` capacity sentence.
  **Discovery (bounded):** `bodies` is installed before `home` in every world, and the kernel calls subscribers in
  registration order, so `bodies` hears each `housed` *before* `home` writes it; the first implementation read
  `residents_of` there and missed the resident being housed (the order test loaded a floor it should refuse).
  Corrected by counting that person explicitly (`residents(…, also)`); the test now pins it.
  Validation (working tree on `7542db834`): `cargo test -p mineworld-bodies --no-fail-fast` — every binary PASS
  (lib 33, actions 30, doorways_genesis 9, furnishings 8, genesis 7, isolation 8, layout_section 7, long_run 1,
  long_run_objects 1, objects 7, objects_genesis 10, occupancy_section 3, rapier_pin 1, route 2, scenarios 22,
  walkers 8; and the new `tests/occupancy.rs` 5 on the final test text: limit + 1 refused with
  "shop holds its occupancy of 2"; P-11 — three guests, the fourth refused, both residents admitted at a full
  home, five inside, nobody closer than 495 mm; a resident of another home refused; a 100-reach town whose shop
  has limit 10 loads and the same without a limit is refused `bodies-capacity`; a 2.6 m home of two residents
  refused at `housed` with "16 points … needs 17", a 3.2 m one loads); `cargo clippy -p mineworld-bodies
  --all-targets -D warnings` PASS.
  Mutants (each planted in `occupancy.rs`, run against `tests/occupancy.rs`, restored from the index):
  M-5 (`present >= limit && false`) — 3 tests red; M-6 (`held` = reach) — the 100-person and the housed tests red;
  M-19 (no resident exemption) — P-11 red ("ann … place-full, home holds its occupancy of 3"); M-a3 (`held`
  without `+ residents`) — the housed test red (the 2.6 m home loads); M-a7 (`home_of(p).is_some()`) — the
  other-home test red.
  Review: E3's guarantee is re-derived in `ARC-394` item 12; `bodies` writes nothing of `home`'s; `admits` reads
  only `PlaceShape`, `Presence`, `home_of`, `residents_of`. Not done: the over-occupancy refusal and its test
  (DEV-a-1, awaiting the operator). The edge cases of §6 C3 item 6 hold by construction: `home_of` makes no
  liveness claim but a dead person cannot act; a place with residents and no `occupancy` has no limit
  (`admits` step 1).

- 2026-12-13, **C4 (real-binary lifecycle, clients' reason, parity)**. Implementation:
  `tools/cli/tests/occupancy.rs` (new, three tests on `tests/worlds/occupancy-town`, routines added and people placed
  by the shop's door): `validate_lists_the_place_without_a_use` (exactly one `note`, the hall's);
  `a_day_of_the_town` (from the save's own facts: the shop holds exactly 2 shoppers and the third was turned away at
  least once; the home holds exactly 3 guests and both residents, the fourth guest turned away, no resident ever
  turned away, and each resident entered after three guests were in — the P-11 shape on the real binary);
  `two_processes_and_a_kill_give_one_history` (≥ 2 turned-away walks counted first, `ARC-23`; a second process
  byte-identical; SIGKILL after day 1 then the same command resumes and ends byte-identical; `mineworld replay`
  re-executes the save). `tools/cli/tests/client_2d_occupancy.rs` (new, `#[ignore]`, Godot) and the harness step
  `hold_into_doorway` in `clients/2d/scripts/harness/bodies.gd`: two protocol clients walk sam and sid into the shop,
  then the scripted 2D player on sue holds the keys toward its doorway for 20 s; every frame is sampled. Locale:
  `reason.place-full` in `en.po` ("it is full in there") and `zh_Hans.po` ("里面已经满了"); `messages.pot`
  regenerated (`MINEWORLD_WRITE_POT=1 cargo test -p mineworld-acceptance --test client_text`). The clients show only
  a walk's end, not its outcome, so no walk-ending string is needed (C0-4). Goldens: `tools/cli/tests/inspect.rs`,
  `social_composition.rs` composition lines `movement v4`, `bodies v13` (Q-LTa-4).
  Validation (working tree on `683f684ff`; one slot, wall 5 576 s including compiling every touched test binary):
  `cargo test -p mineworld-acceptance --test client_text --test arrival_resolvers --test arrival_resolvers_resume`
  PASS (6 + 7 + 6); `cargo test -p mineworld-cli` for `occupancy` 3, `inspect` 4, `social_composition` 5,
  `sleep_until` 2 (the pre-N2 save is still refused by drift on sleep, first), `reference` 9, `home` 5,
  `give_way_restart` 1, `walking` 9, `bodies_yard_restart` 1 — all PASS; `cargo test -p mineworld-server` every
  binary PASS (lib 95, admin 8, backfill 12, deltas 2, facts 6, frames 16, grants 6, handshake 7, headless 4,
  request_budget 2, seats 4, two_clients 9, doc 1).
  **Base-build parity (I-a-1, I-LT-1; the N2 journal-row method).** Base `ee648196e` (detached worktree
  `/Users/yuema137/mineworld-worktrees/_parity-lt-a-base`) and head, both `--release`; each bundled world `run
  --headless --seed 7 --days 2 --packs entities --packs presentation/mineworld-default --save`, then `sqlite3 …
  "select revision, at, action_id, hex(entry) from journal where revision > 1"`: **market-town 5 401 rows,
  social-cafe 5 695, lakeside 4 531, bodies-yard 4 565 — byte-identical in every world. PASS.** The printed
  summaries are identical except the `history … fingerprint` line, whose fact count is equal (7 573, 8 593, 7 027,
  8 441) and whose fingerprint moves with the version bumps and `walk-ended` schema 2 — exactly what Q-LTa-4 allows.
  Evidence: `/Users/yuema137/mineworld-worktrees/_evidence/lt-a-parity/` (`*.journal`, `*.out`, `*.summary.diff`).
  Not done here, recorded: `scripts/baselines.txt` (the nightly's long-profile keys; `sealed-300s` and the genesis
  journal row carry the composition, `facts-300s` the fact schema) needs a long re-record (≈ 30 min per the AD-a
  precedent) once the PR's versions are final relative to RP-a's, which also moves `MovementSystem` — left to the
  coordinator, who orders RP-a and LT-a (DEV-a-6).
  **The door-hold S-test (§3.6, N1).** 2D: `cargo test -p mineworld-cli --test client_2d_occupancy -- --ignored`
  (Godot 4.7.2, through `with-slot.sh`, 26 s) **PASS** on the final text, for the claims it asserts: the walker
  never crossed into the shop (`frames_elsewhere` 0 of 2 880 sampled frames over the 20 s hold), the world kept sue
  in the street, the refusal was shown in the shared catalog's words ("The world stopped your walk — it is full in
  there", about 200 toasts, one per refused crossing), and no other drawn person came within 495 mm (closest
  3.81 m). **INCONCLUSIVE** for "at no rendered frame is the avatar inside the far place's drawn footprint": the
  harness's footprint measure counted every frame from the first, before the body could have walked the 2.5 m to the
  door, so it does not measure what it names; it is reported, not asserted, and needs a look at how the 2D client
  lays out a street's doorway against a shaped room (follow-up). Observed and recorded, not changed (§3.6): while
  the keys stay held the 2D client re-asks the crossing after every answer, and the server answered about one in
  three of them `rate_limited`. Two fixture corrections made while getting there: the street got a floor and its
  doorway points moved to its south edge (y = 400), as real towns place them; `tools/cli/tests/occupancy.rs` was
  re-run on the corrected fixture: 3 PASS. 3D: **not written**, held by DEV-a-2 (the 3D client walks through the
  door before the answer, C0-6).
  `cargo clippy -p mineworld-cli -p mineworld-acceptance --all-targets -D warnings` PASS (after one
  `manual_range_contains` fix in the new 2D test).
  Review: the real-binary test cannot pass vacuously — it counts turned-away walks and asserts the exact number
  inside each place before any byte comparison; the kill is proven (signal status, no `history` line) and the
  resume proven (header says `resumed`).

- 2026-12-13, **DEV-a-1 implementation (operator ruling A)**, on the merge of origin/main (`3c9a5d535`, #844 LT-c
  merged). `systems/bodies/src/event.rs` — new fact `OccupancyChecked { place }` (`occupancy-checked`, schema 1,
  system-internal), stated by `bodies` when it reduces the `place-shaped` of a place with an occupancy limit, so it
  is reduced in generation 2, after every `housed` (the `object-placed` precedent); `genesis.rs` — `settled`: the
  binding capacity check `min(reach, limit + residents)` and the over-occupancy refusal `bodies-over-occupancy`
  ("N non-residents are authored into P, whose occupancy admits L besides its residents …"); `occupancy.rs` —
  `over_occupied` (living people present whose home is not the place, against the effective limit). The C3
  re-check on `housed` (and the counting of the person being housed) is removed: one check at one moment, where its
  inputs exist; `bodies` no longer names home's `Housed` (isolation test narrowed to `home_of`, `residents_of`).
  `ARC-394` items 13–15, `ARC-340` note and `MODULE_SPEC` updated.
  Validation: `cargo test -p mineworld-bodies --no-fail-fast` every binary PASS, with `tests/occupancy.rs` 6 (new
  `authored_over_occupancy_is_refused_once_every_home_is_known`: four residents at home in a load-1 home load —
  the Larkfield case the `place-shaped`-time check would wrongly refuse; three guests and two shoppers at their
  limits load; four guests refused naming 4, home and 3; three shoppers refused naming 3, shop and 2; the housed
  test now refused at `occupancy-checked`); clippy PASS; `mineworld-cli --test occupancy --test inspect` PASS.
  Mutants: M-ov1 (`non_residents > limit + 1`) and M-ov2 (residents counted as non-residents) — the new test red;
  M-6, M-a3 and M-19 re-run on the new code — red as before.
  **New material finding, DEV-a-7 (open):** the flipped Larkfield test
  (`tools/worldgen/tests/test_town_real.py::test_with_bodies_the_full_size_town_loads_with_ibc_occupancy`, 30
  and 100) FAILS: genesis refuses `bodies-capacity` at the café — "room for a person at 110 points …; the 61
  people it can hold …: that needs 241". The café is Market Town's (8.32 × 10.32 m = 85.9 m², 26 solids); IBC
  2021's tables-and-chairs factor (15 ft² net ≈ 1.39 m²) derives 61, while `ARC-340`'s grid rule allots about
  4 × 0.42 m² per person and the furnished floor holds 28. So for the assembly and waiting rows the frozen
  derivation (§3.2) and the frozen capacity rule (§3.4) cannot both hold, and the parent's goal "a 100-person
  connected town loads" is not met by this PR as frozen. The test is marked `xfail(strict=True)` naming DEV-a-7
  until ruled; the other six tests of that file PASS.

- 2026-12-13, **DEV-a-7 implementation (operator ruling A)**. `systems/bodies/src/occupancy.rs`: `floor_holds(shape)
  = ⌊(capacity − 1) / 4⌋ + 1` (the free points of the 650 mm grid with the place's solids, `ARC-340`'s rule);
  `resolved(authored, shape, tags)` caps a derived `ibc` load at it and records the cap as `Basis::Ibc2021Floor(use)`
  (`"ibc-2021-floor"`); a stated number is never capped. `section.rs` passes the whole shape. `ARC-394` item 8 and
  `MODULE_SPEC` state the cap. Unit test `a_derived_load_is_capped_at_what_the_furnished_floor_holds`, by hand:
  Market Town's café floor bare holds 13 × 16 = 208 points → 52 people, IBC gives 61 → 52 capped; with a 3 m block
  along one wall 8 × 16 = 128 points → 32, capped; a 58 m² shop keeps its IBC 10; a stated 500 is kept. Mutant
  M-cap (`floor < code && false`) — that test red. `cargo test -p mineworld-bodies --no-fail-fast` every binary
  PASS; clippy PASS; `mineworld-cli --test occupancy --test reference` PASS (the authored schema is unchanged).
  **Larkfield with bodies, after the cap:** the café passes; genesis now refuses at `flats-a-0`, a stair landing,
  "room for a person at 96 points …; the 100 people it can hold …: that needs 397". Larkfield has 8 places tagged
  only `landing`; `landing` maps to no IBC row, so (M2, as frozen) they get no limit and their floors must hold
  everyone who can reach them. **Probe (scratch copy only, not committed):** with every landing given a stated
  `occupancy: 4`, Larkfield-100 validates (1 271 genesis facts) and lives a day with bodies (`run --seed 1 --days 1
  --stride 180`, 324 s: faults 0, walk-to accepted 2 939 and none refused, buy 41, sleep 100, shift-started
  present). So the landings are the last blocker. Recorded as **DEV-a-8**; the Larkfield test stays
  `xfail(strict=True)` naming it.

- 2026-12-13, **DEV-a-8 implementation (coordinator ruling A: a bounded content change inside existing contracts,
  done in this PR)**. `tools/worldgen/town_occupancy.py` (new): `landing_limit(body) = min(max(1, ⌊area · 100 /
  (200 · 9 290 304)⌋), ⌊max(capacity − 1, 0) / 4⌋ + 1)` — IBC 2021's Residential row (200 ft² gross; the gross-area
  rule counts a building's circulation in its use's area), capped as bodies caps a derived load; `capacity` counts the
  650 mm grid exactly as bodies' `Room::capacity` (a radius from the floor's edge and from every solid). `town.py`:
  with `--occupancy ibc`, every place tagged `landing` gets that stated number, every other place `ibc`; bodies'
  tag table is unchanged. Tests: `tools/worldgen/tests/test_town_occupancy.py` (3, by hand: a bare 6 × 8 m landing
  → 2; one whose floor holds nobody → 1, capped; a 6 m² landing → 1); `test_town_real.py`'s flipped test, xfail
  dropped, now asserts every landing's limit is stated, validates, and lives a day with bodies. Mutants: M-py1 (no
  cap) — `test_a_landing_whose_floor_holds_fewer_is_capped` red; M-py2 (landings written `ibc`) — the real test red
  at 30. **Larkfield with bodies: `uv run --locked pytest tools/worldgen/tests/test_town_real.py
  tools/worldgen/tests/test_town_occupancy.py` — 10 passed** (both sizes validate with bodies and live a day:
  `faults 0`, no `walk-to` refused, walks, buys, sleeps and shifts as `_check_day` requires); ruff, ruff format and
  pyright clean. The pr-large-towns §15.3 row records it for LT-c's content.

- 2026-12-13, **C1 of review #851 (circulation landings) — pre-registration, written before any measurement.**
  Claim: occupancy limits on Larkfield's stair landings (DEV-a-8) do not strand residents. Instrument: the
  Larkfield-30 and -100 one-day runs with bodies that `test_town_real.py` already makes (seed 1, the test's stride),
  read back with `mineworld perceived --json` per resident. Definitions: a **landing turn-away** is a `walk-ended
  { turned-away }` of a resident whose walk's destination is in their own home — a resident's own flat always admits
  them and streets have no limit, so on a walk home the only refusing place is a landing; a resident is **stranded**
  when they had a landing turn-away that day and their last recorded place is not their home. **Bound, fixed now:
  0 stranded residents in each run (a gate).** Reported, not gated: landing turn-aways in total and per resident,
  and residents not home at the end for any reason. If the bound fails, this PR stops and the circulation rule goes
  to the operator (coordinator, 2026-12-13).

- 2026-12-14, **C1 of review #851 — measured: the pre-registered bound FAILS.** Command: `uv run --locked pytest
  tools/worldgen/tests/test_town_real.py -k loads_with_ibc -s` on the working tree of `d95a6282c` (debug binary,
  `with-slot.sh`, 60 s). Both towns validate and live the day with bodies (`_check_day` passes), and then:

  | Run | landing turn-aways | residents turned away | **stranded** (bound 0) | not home at day's end (any reason) |
  | --- | --- | --- | --- | --- |
  | Larkfield-30 | 7 | 2 | **1** | 11 |
  | Larkfield-100 | 14 | 8 | **7** | 36 |

  **FAIL** in both runs. Interpretation: a landing is circulation; a resident walking home through a landing that
  holds its 1–2-person limit is turned away there, and the rule controller does not always get them home before the
  day ends. As agreed, this stops here: the circulation rule (for example passage-through admission, or a capacity
  rule for circulation spaces) goes to the operator through the coordinator. The measurement stays in the test,
  which reports the counts and is an expected failure (`pytest.xfail`) while stranded > 0, so it turns into a pass
  — not silently — once a rule lands. Recorded as **DEV-a-9**.
- 2026-12-14, review #851 nits: **N1** — issue #858 (2D client: stop re-asking a refused crossing every answer while
  the keys are held). **DEV-a-2** — it had no issue; opened #857 (3D client: hold the body at a doorway until the
  crossing is accepted). **RP-a interaction** — recorded in this design's §10 and in `pr-research-parity.md` §9:
  whichever of RP-a and LT-a lands second moves `turned_away`, M-a1, M-a2 and M-a6 into `clock.rs`.
- 2026-12-28, **N1 done** (#858): the 2D client's held keys no longer ask for a refused crossing at every answer. They
  repeat it every 5 s of wall time, so the player is shown the answer again and walks in once there is room; at once after
  a release, or after the body went away from that doorway and back. `clients/shared/doors/refused_doors.gd` holds that
  memory for both clients; it is input repeat and never looks at the reason. Review #1029: F1 (the fault stayed at x8 and
  faster), F2 (stuck without knowing why), F3 (a dropped connection), F6 (released and pressed before the answer) are
  repaired; F4: the body also waits on this side while the first crossing is being answered. `client_2d_occupancy` measures
  that the drawn body never passes the doorway's own point (`beyond_door_m` ≤ 0), in place of the footprint measure
  left INCONCLUSIVE in C4: in this fixture the shop's footprint covers the street in front of its door, so the body holds
  about 1.8 m short of it.
  The test of somebody leaving found one more fault: the body waits less than a report's travel ahead of where the world has
  it, so the world could have it more than a stride from the doorway and refuse every repeat. The client now reports where
  it stands before it asks. Second review of #1029: `walker_doors_check.gd` holds a real key against a stand-in server with a
  delay, and catches both mutants the server test could not; past the doorway's point, walking slantwise, the body no longer
  goes on into the full place.

- 2026-12-14, **DEV-a-9 implementation — people passing through may cross (§3.3a, `ARC-394` note).**
  `systems/bodies/src/occupancy.rs`: `admits` reads the walker's route from movement's `Walking::legs` (by type, as
  bodies already reads `Walking`); when the walk enters the place next and goes on, `admits_along` admits the walker
  when the next place admits them (recursively along the route) and while `present + residents absent < floor
  holds`; otherwise, or for a `move` or a walk ending there, the stopping rule applies as before. Tests:
  `systems/bodies/tests/passing_through.rs` (5): a resident passes a full landing to her flat; a chain of two full
  landings is crossed on the way home; when the next place (a full attic) refuses, the walker is turned away at the
  first door and stays in the street; someone stopping on a full landing is still refused; nobody passes a floor
  already holding all it can ("… as many as its floor holds, 1"). Mutants (planted with a helper of this lane's own,
  `scratchpad/lta/apply_mutant.py`, because the shared `scratchpad/mutate.py` was replaced by another session):
  M-p1 (next place not asked) — the next-refuses test red; M-p2 (no passing through) — 3 tests red; M-p3 (the next
  place asked as a stopping place) — the chain test red; M-p4 (floor guard off) — the floor test red.
  Validation: `cargo test -p mineworld-bodies --no-fail-fast` every binary PASS (passing_through 5, occupancy 6, and
  the rest unchanged); clippy PASS; `mineworld-cli --test occupancy` PASS.
  **C1 re-measured, the pre-registered bound PASSES:**

  | Run | landing turn-aways | residents turned away | **stranded** (bound 0) | not home at day's end (any reason) |
  | --- | --- | --- | --- | --- |
  | Larkfield-30 | 0 | 0 | **0** | 11 |
  | Larkfield-100 | 0 | 0 | **0** | 37 |

  `uv run --locked pytest tools/worldgen/tests/test_town_real.py tools/worldgen/tests/test_town_occupancy.py`: 10
  passed (the gate is a plain assertion again). "Not home at day's end" is unchanged by occupancy (11 and 36–37
  before and after) — residents still out at the end of a one-day run for routine reasons — and is reported, not
  gated, as pre-registered.

### 11.2 Deviations from the parent
- D-LT-4 rule 3–4 ("movement asks no new question"): amended by the operator's ruling of Q-LTa-1 (A), 2026-12-13.
- D-LT-4 rule 1/5 (derived by default; derived ≥ reach in every existing world): measured false; amended by the
  ruling of Q-LTa-2 (A), opt-in per place, 2026-12-13.
- D-LT-4 rule 1 residential form: settled as `load + residents` by Q-LTa-3 (B), 2026-12-13.
- The primary records these in pr-large-towns.md §15.3 at merge (post-merge sync owner).

Deviations from this design found in implementation:

- **DEV-a-1 (material; RULED 2026-12-13, option A, "两条都照建议", relayed by the coordinator; implemented, see
  §11.1 "DEV-a-1 implementation"): the over-occupancy refusal of §3.4.** Evidence: C0-1, C0-7.
  Options:
  **A.** `bodies`, reducing `place-shaped` of a place with `occupancy`, defers that place's occupancy checks (`held`
  and over-occupancy) to a new genesis-only fact of its own, stated then and reduced in generation 2, when every
  `housed` is known — the `body-formed` → `object-placed` precedent the design cites. New vocabulary (one event
  type), present only in worlds that author `occupancy`; no bundled world changes.
  **B.** No separate refusal: the authored population is folded into the count,
  `held = min(reach, max(limit, authored) + residents)`, re-checked at each `housed` (monotone, so sound). E3 is
  still safe (I-a-4), no new vocabulary, but `bodies-over-occupancy` disappears and a place may start above its
  limit (it then admits no non-resident until it drains below it).
  **C.** Check at `place-shaped` with nobody known as a resident: refuses Larkfield homes whose household exceeds
  the home's load. Not viable.
  Recommendation: **A** (keeps §3.4's refusal as frozen; one check at one moment, where its inputs exist).
  Implementation of the refusal is held until ruled; the rest of C3 proceeds.
- **DEV-a-2 (material per §3.6; RULED 2026-12-13, option A: a separate small 3D client PR, recorded as a
  follow-up, not done here): the 3D client crosses a doorway locally before the server answers.** Evidence: C0-6. §3.6 forbids patching it in this PR. Options: **A.** a 3D client PR (outside
  LT-a) that holds the body on the near side of a doorway until a crossing `move` is accepted, as 2D does; LT-a's
  C4 tests the 2D door hold and records the 3D gap. **B.** widen LT-a to change the 3D slice link. Recommendation:
  **A**. C4's 3D door-hold S-test is not written until ruled.
  **Done 2026-12-28 (#857).** Measured first on main with #1013 and #1015 in: at a full door the held key drew the body up
  to 0.125 m past the doorway, again and again (14 crossings asked in 8 s). Now `doorway_hold.gd` takes the crossing step
  back until the server's answer: an accepted crossing puts the body where it had stepped, a refused one leaves it on
  the near side, and held keys repeat the request every 5 s, by the memory both clients share (#858). `client_3d_occupancy` samples every frame at the shop's full
  door and at the hall's open one: never past the edge before the answer, never in a solid or a person.
- **DEV-a-3 (bounded): the IBC factors are read from Washington's adopted text of the 2021 IBC (WAC 51-54A-1004),
  because the ICC viewer refuses automated reads.** Evidence: C0-8. Every factor matches §3.2; no row stays
  unverified, so the `bodies-occupancy-unverified` refusal has no row to apply to and is not implemented.
- **DEV-a-4 (bounded): a defaulted authoring seam for `validate`'s listing.** See §11.1 C2. No existing pack
  overrides it, so no output changes; the CLI names no pack.
- **DEV-a-6 (bounded, open for the coordinator): `scripts/baselines.txt` is not re-recorded in this PR.** Its
  keys move with the version bumps alone (journal rows after genesis are identical, C4). A long record takes ≈ 30
  min and must be taken once the order of RP-a and LT-a is known, because both move `MovementSystem`.
- **DEV-a-7 (material; RULED 2026-12-13, option A, relayed by the coordinator; implemented, §11.1 "DEV-a-7"): a
  derived assembly load exceeds what its furnished floor holds.**
  Evidence: §11.1 "DEV-a-1 implementation". Options:
  **A (recommended).** The derived (`ibc`) load is capped, once at seeding, by what the place's own floor holds
  under `ARC-340`'s rule: `load = min(IBC load, ⌊(capacity − 1) / 4⌋ + 1)`, `capacity` being the free points of
  the 650 mm grid with its solids, so the stored number is the most people the room both may (code) and can
  (floor) take; the basis records the cap. Deterministic, stored, no table recomputed at runtime. For the café:
  min(61, 28) = 28. A stated number is not capped (an author who states too many is refused, as now).
  **B.** The generator (LT-c) states each place's number itself, `min(IBC, floor)`, instead of `ibc`; bodies
  unchanged. Moves the cap out of the pack that owns the floor.
  **C.** Larger cafés and stations in Larkfield (LT-c content) so the IBC load fits; every furnished assembly room
  anywhere stays exposed to the same refusal.
- **DEV-a-8 (RULED 2026-12-13, option A, done in this PR as a bounded content change; §11.1 "DEV-a-8"):
  Larkfield's stair landings map to no IBC use.** Evidence: §11.1 "DEV-a-7
  implementation". IBC 2021 Table 1004.5 has no row for a stair landing; under a gross factor a building's
  circulation is part of its use's area. Options:
  **A (recommended).** LT-c's generator, which knows each landing belongs to a block of flats, writes the
  landing's limit as a stated number derived with the residential row (200 ft² gross) over the landing's floor,
  capped as bodies caps (`min(code, floor)`), citing the gross-area rule; bodies' tag table stays tag-only.
  **B.** bodies maps the tag `landing` to the residential row — wrong for a landing in an office or a station.
  **C.** LT-c tags landings `residential` as well — but `sleep` reads `residential` as a sleeping place.
- **DEV-a-9 (material; RULED 2026-12-14, option (a), "路过的人可以穿过"; delta §3.3a; implemented, §11.1
  "DEV-a-9"): stair-landing limits strand residents (review #851 C1).**
  Evidence: §11.1 "C1 … FAILS". The mechanism of this PR is unaffected (the review's verdict); Larkfield's packs
  (LT-d) wait on the operator's circulation rule.
- **DEV-a-5 (bounded): C1's Market Town base-build parity run is combined with C4's.** C1 changes no world's
  journal by construction (no resolver overrides `admits` in any bundled world until C3, and C3 adds limits only
  where `occupancy` is authored, which no bundled world does); one journal-row parity run of every bundled world at
  the final head (C4) covers both commits and stays inside the validation budget.

### 11.2a Status
- 2026-12-13: **LT-a READY FOR OPERATOR REVIEW — DO NOT MERGE.** (2026-12-14: review #851 PASS-WITH-NITS; C1
  measured and FAILED, DEV-a-9 ruled (a) and implemented; C1 re-measured and PASSES.) C0–C4 and the rulings on DEV-a-1, DEV-a-7 and DEV-a-8
  are implemented and validated (§11.1). Follow-ups recorded, not done here: DEV-a-2 (the 3D client's door hold, a
  separate small PR); DEV-a-6 (`scripts/baselines.txt`, after the RP-a/LT-a merge order is set); the 2D door-hold
  footprint measure (INCONCLUSIVE, §11.1 C4); a phrase for `turned-away` in the LM memory text (C0-4). Merge
  identity and parent synchronisation are pending (the primary owns pr-large-towns §6 and overall.md).

### 11.3 Review
- 2026-12-13: red-team review `_reviews/835-20261213.md`, PASS-WITH-NITS on r1 (`248ea985b`); N1, N2, the M-a7
  suggestion and the §3.4 sentence folded into r2.
