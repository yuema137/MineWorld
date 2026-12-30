# PR MT-2: the `drive` controller and thinking occasions (a Person thinks when their own world changes)

## DESIGN FROZEN

**Approved by / evidence:** the operator, 2026-12-14, relayed by the coordinator: "全部照建议，审过即定稿" ("all as
recommended; final once reviewed"). Q-MT2-1 … Q-MT2-8 answered as recommended (§10), **including an explicit yes to
Q-MT2-1's reversal of LDL r4's "one 60-minute rhythm" default for LM seats** (red team C2; LDL amendment dated
2026-12-14 in `pr-lm-daily-life.md`). The red team passed r1 (head `9f90db4c8`) PASS-WITH-NITS
(review of #865, 2026-12-14); this revision (r2) folds C1, C2 and N1–N3 in (§0.3).
**Frozen scope:** §§0–10. Progress, evidence and bounded discoveries (§11) stay writable.
**Lifecycle:** `DESIGN FROZEN` r2 (2026-12-14). Implementation needs a fresh session, the filled execution contract
(§9), and the dependencies of §0.2 on `main` (RP-a for C4–C6).
**Step:** [`motivation.md`](motivation.md) (AGREED DIRECTION r2), stage MT-2 (§8). Binding sections: §4.2 (the choice
rule as data), §4.3 (cadence invariance by construction), §4.5 (when a Person thinks), §7 (what RP-b1 becomes).
**Sibling designs:** [`pr-mc1-conversation-world.md`](pr-mc1-conversation-world.md) (MC-1) and
[`pr-mc2-drive-conversation.md`](pr-mc2-drive-conversation.md) (MC-2) build on this PR.
**Audit base:** `origin/main @ 92ea967a3` (MT-1 #860 merged), 2026-12-14. Branch
`docs/pr-design-mt2-mc`.
**Binding:** [`CLAUDE.md`](../../../CLAUDE.md) §4 (rules 1, 3, 5, 7, 9, 10, 13); [`ENGINEERING_RULES.md`](../../../docs/ENGINEERING_RULES.md)
§8 (offers carry dispatch's verdict), §23 (E-1 … E-9; **E-4 as amended on #849**); `CORE_CONCEPTS.md` INV-4, INV-11,
INV-13; `ARC-27`, `ARC-341`, `ARC-383`, `ARC-392` (reply consults), `ARC-397` (motivation); `pr-research-parity.md`
§5.2 (D-RP-9), §7.2; `pr-lm-daily-life.md` r5; `pr-mt1-traits-social.md` §7 (ledger D1–D10).

---

## 0. Inputs, dependencies and what this PR folds in

### 0.1 Inputs folded in

| Input | Where folded |
| --- | --- |
| Red team on #860 (`_reviews/860-20261214.md`) **N1**: state why T-2's tolerance is 2 min while `next_band_change` is exact | C2: a comment and a named constant in `systems/motivation/tests/balance.rs` (the 50-digit reference's continuous crossing against the integer fold's world-second instants) |
| **N2**: whole-crate dependencies of `motivation` on `conversation`, `group-activity`, `governance`, `needs`, `attributes-model` | Recorded as debt with its exit in the ARC of C1 (§3 D-MT2-12): owners publish types-only fact crates (the `mineworld-needs-facts` precedent). MT-2 adds **no** new system dependency to `motivation`; MC-1 must not reverse an edge (stated in MC-1 I-MC1-6) |
| **N3**: a region-scoped `while:` provision must apply per Person's place, not town-wide | C2: T-9b and mutant M-N3 |
| **N4**: derived urges (`food`, `sleep`) are in the disclosed `motives` list, so an MCP `inspect` shows hunger twice | **Kept, as intended, and labelled** (D-MT2-11): `drive` decides only from the Observation (E-9), so it must read the urges on the common scale from `motives`; recomputing the curve from `needs`' record inside a Controller would duplicate `motivation`'s mapping (CLAUDE.md §4 rule 1). Each `motives` entry gains `form: owned | derived` and, for derived ones, `input` (`needs.hunger`); `felt` stays owned-only (M-11). MODULE_SPEC states the record is the decision record and the `felt` list the perceived words. Mutant M-N4 |
| **N5**: `verify` population figures must bite in confirmatory arms | C7: every run report names each sampled attribute's source status; `mineworld attributes check --strict-sources` exits non-zero on a `verify` source a world samples from; MODULE_SPEC: a confirmatory arm whose world samples a `verify` figure is `INCONCLUSIVE` by rule (T-21) |
| CC-d review **C3** (`_reviews/862-20261214.md`; coordinator 2026-12-14): `drive` must satisfy shop hours **N1-I7** (`pr-nightlife.md` l.185: nobody enters a closed shop more than once per closed interval; at most one refused `buy shop-closed` per shop per closed interval). `legacy` `rule` violates it through its agenda heading (Lili at 13:30) and stays byte-identical (Q-MC-3) | D-MT2-8 (`drive` never walks into a shop disclosed closed, and never attempts `buy` there); economy publishes its hours' next change on the scheduling channel (D-MT2-4); `economy`'s `shop-stock` view gains `open` per shop (D-MT2-9); T-16 asserts N1-I7, and the stronger zero-entry property, for `drive` seats in Market Town; mutant M-14 |
| v2 Haiku evidence (`_evidence/exp-v2/report-v2-20261214.html`, EXPLORATORY) | §1.4: meals 0.15–0.24 h/person-day (ATUS 1.21), 35–43 % of sleep involuntary, 23/23 model votes "yes", the interim rhythm doubling calls with no gain in sleep or meals. MT-2 acts on two of them (the rhythm default; a `drive` arm that eats and sleeps from motives) and states that it does not act on the votes (FR-1's) |

### 0.3 Red-team review of r1 (`_reviews/865-20261214.md`, PASS-WITH-NITS) and where each item is folded in (r2)

| Item | Disposition |
| --- | --- |
| **C1** remote stock is omniscience (Q-EM-10); the opening hours are a public sign | `stocks:` **dropped** from `drive`'s walk filter (D-MT2-8). The food walk goes to a shop that is **open** (the posted hours, public knowledge) and whose **public tags** say it sells food; "sold out" is learned on arrival (no `buy` offered there), and the walk goes on to the next candidate. `V` holds no remote stock (D-MT2-10). N1-I7 now depends on the sign only. The residual (no memory of a sold-out shop, so a Person may return to it later) is gap G-MT2-5, counted in AC-MT2-8's report |
| **C2** the rhythm flip reverses an operator ruling (LDL r4 "one 60-minute rhythm") | Q-MT2-1 now says so plainly; the operator's explicit yes is recorded in the header; `pr-lm-daily-life.md` carries a dated amendment (2026-12-14); frozen experiments that used 60 state `think_every_minutes = 60` (Q-MT2-2, D-MT2-7) |
| **N1** P5 needs every accepted `drive` act to change the actor's own `V` | C3's audit adds a table of every act `drive` can submit and the disclosed record it changes for the actor (D-MT2-10 "P5 audit"); an act with no such record is not admitted to `serves` (refused at load, `UnperceivedEffect`) |
| **N2** a late `economy` hours provider is not planted | mutant M-15 (`next_hours_change + 1 s`), caught by T-15 and T-16 |
| **N3** "the company walk excludes closed shops" must be knowledge of the sign, not an N1-I7 guard | D-MT2-8 rewritten: one does not go to a closed café to meet people because its sign says closed; the filter is the same `shop: open` knowledge every walk uses, documented as such |
| P5 mutant | M-16: an act whose acceptance changes nothing the actor sees (a `serves` entry whose effect record is suppressed from the actor's disclosure), caught by T-12's induction check |

### 0.2 Dependencies (each named with its state at the audit base)

| Dependency | State 2026-12-14 | Why MT-2 needs it | If it is not merged when MT-2 starts |
| --- | --- | --- | --- |
| MT-1 #860 (`motivation`, `next_band_change`) | **merged** | the bands and the band-change function | — |
| RP-b1 #852 (reply consults, `Consult::elapsed`) | **merged** | the reply-consult machinery generalised here (`tools/cli/src/run/replies.rs`, `server/src/hosted.rs`) | — |
| MC-0 #855 (fallback tagging) | **merged** | the journal's `driver` column, reused in run reports | — |
| **RP-a** #845 (walking speed; the stride clock; `walk-step` removed) | open, draft | **Hard.** Today `run` steps every walk with a `walk-step` request at `--stride` (`tools/cli/src/run/schedule.rs` l.116–150, `Kind::Stride`). A walker's position, and therefore reach, arrivals and every fact a walk causes, move at instants the **host's cadence** chooses, so no fact log can be cadence-invariant. RP-a makes walks a world Process (one stride per world second) and lets `movement` publish reach changes in closed form | C3–C6 do not start. C1, C2 and C7 may (they do not touch hosts) |
| **CC-d** #862 (a line takes speaking time; the floor) | open, in review | CC-d moves the reply instant from `h + 1` to the line's `until` in `mineworld_decision::reply_instant` (`cognition/decision/src/model.rs` l.217–230, "a world rule that gives a line a duration changes it here (CC-d)") and makes `talk` unavailable while a floor is held. MT-2's occasion (b) and the floor's clear instant must compose with it (D-MT2-3, D-MT2-4: `conversation` publishes the floor's end) | MT-2 rebases onto CC-d; if MT-2 merges first, CC-d's c3 changes `occasion_instant` instead of `reply_instant` (one function, §3 D-MT2-3) |
| **FR-1** #861 (worded facts) | open, in review | Not needed by MT-2's mechanism. Needed by MC-2's speech content. Named here because MT-2's LM-seat push (D-MT2-7) carries no text: a consult's "what prompted it" stays the LM controller's own trigger line | none for MT-2 |
| LT-a #851 (per-place occupancy; `place-full` at the door) | **merged** (main @ `bf0ec80c5`, merged into this branch) | `bodies::occupancy::admits` judges an entry at the arrival stride (`systems/bodies/src/occupancy.rs` l.291–330), so a full place stops a walk at the door, a world outcome stated as a fact. That is compatible with P4 (no refused `walk-to`). C3 confirms that `walk-to` to a full place is not itself refused at dispatch; if it is, its availability must be in the offer (P4) or the case is a listed exception | — |
| **LT-e** (round-snapshot lockstep, `pr-lt-e-lockstep.md`, FROZEN r2; implementation not merged) | design frozen, code open | External LM seats in `run --cognition` are stepped by the lockstep. MT-2 adds channel instants as step instants (D-MT2-7). In LT-e's round mode they become round instants | If LT-e is merged first, C5 adds channel instants to `lockstep/round.rs`; if MT-2 is first, C5 adds them to the sequential loop and LT-e's c-commit inherits the obligation (recorded in both ledgers) |

---

## 1. Audit (repository truth at `92ea967a3`)

### 1.1 When each host consults today

| Host | Mechanism | Evidence |
| --- | --- | --- |
| `run`, in-process seats | Rounds of `--stride`; every `pace / stride`-th round is the **lattice** (`Kind::Lattice`); between lattice rounds only a walker (`Kind::Stride`, `model.step`) or an external lockstep seat is consulted; **reply consults** at `reply_instant` (fact + 1 s) for facts the model's `addressed` accepts, merged with a lattice consult at the same `(instant, seat)` | `tools/cli/src/run/schedule.rs` l.83–110 (`run`), l.116–197 (`round_consult`), l.234–267 (`replies_before`); `run/replies.rs` (`Replies::hear`, `take`, `elapsed`, `resumed`); `run/consult.rs` (`Kind`) |
| `run`, resume | position `(instant, roster k)`; pending reply consults recomputed from the save's facts since `start − pace − reply_lookback` | `schedule.rs` l.48–78, l.274–289; `replies.rs` l.99–137 |
| `run`, scheduled acts (#807) | a seat's `scheduled:` band runs **on the lattice only**; a reply consult never runs it | `run/consult.rs` l.92–103; `pr-scheduled-acts.md` §4.2 |
| `run --cognition`, external seats | stepped at every `--step` instant (default 30 world s); they get no reply consults from `run` (their own process triggers on lines) | `schedule.rs` l.136–158; `ARC-383` |
| server, hosted in-process seats | `HostedSlot`: `next_consult` (the lattice, `cadence × scale`) plus `heard` → a reply consult at `fact + 1`; a consult missed because the wall clock outran the ticks is **skipped, never queued** | `server/src/hosted.rs` l.33–67 (`HostedController`), l.88–171 (`HostedSlot::next`, `decide`, `pass`, `heard`) |
| LM seats (lockstep or hosted) | the model is asked only on a trigger: `triggers.detect` (perceived change), `feeling_due` (a felt word changed; waking), `daily.due` (`reached`, `agenda`, `rhythm`). **`rhythm` = `think_every_minutes`, default 60** (INTERIM) | `cognition/lm-controller/src/mineworld_cognition/controller/daily.py` l.1–31, l.85–147; `triggers.py` l.146–158; `config.py` l.453–470 |

**F-MT2-1.** Occasions 2 and 3 reach LM seats today only by **polling**: the LM process compares the felt words and the
agenda part of each observation it is given with the previous one. Latency is one `--step` (30 s) in lockstep and one
observation interval when hosted. No owner publishes the instant. In-process seats have neither occasion: they are
consulted on the lattice and on addressed facts only.

**F-MT2-2 (defect in MT-1's function).** `next_band_change` returns `None` for a Person with no `Motivation` component
(`systems/motivation/src/next_change.rs` l.87: `read.component::<Motivation>(person)?`). The component is created on
the first contact fact (MT-1 D-MT1-5: absent means the configured `start`). A Person who has never talked or joined an
activity therefore has **no** band-change instant for `food` and `sleep` either, though both bands exist and are
disclosed. MT-2 fixes it (C2): absent means `start` at genesis or at the Person's arrival, as the disclosure already
treats it.

**F-MT2-3.** `next_band_change` returns `None` when no band changes within its 48 h horizon. A host that took `None`
as "never" would miss a change after 48 h. The channel's contract is therefore a **lower bound** (D-MT2-2): an owner
returns the horizon as an instant to ask again.

**F-MT2-4.** Walks are host-stepped (RP-a not merged): see §0.2. No exactness claim can be stated before RP-a.

**F-MT2-5.** Action ids are a global counter in `run` (`begun.next_action += 1` per dispatched intent,
`run/consult.rs` l.110–116), and a fact's causation carries the intent id. A refused request still takes an id. So
**a refused request at a lattice consult shifts the ids of every later fact**, and the fact logs differ in bytes.
Exactness therefore needs `drive` to submit no request the world refuses (D-MT2-10, premise P4).

**F-MT2-6 (shop hours).** `economy` discloses every shop's stocked kinds, with nothing stocked while it is closed
("still listed, so a passer-by sees the sign and does not walk in", `systems/economy/src/offer.rs` l.89–112,
`shop_stock`). A closed shop and a sold-out one look the same (empty `stocked`). `Shop::open_at` is a pure function
of the time of day (`component.rs` l.186–195); nobody publishes when it next opens or closes. Entering a place is never
refused for hours; only `buy` is (`shop-closed`, `code.rs` l.17).

**F-MT2-7.** `legacy` `rule` walks into a closed café through its agenda heading (CC-d review C3: `shop_hours`
red at `13:30`). `legacy` stays byte-identical (Q-MC-3, ruled; changed 2026-12-29 by `ARC-423`, after this PR); the disposition of that red test is CC-d's (an
`#[ignore]` with an issue naming the rule-controller owner). MT-2 states and tests N1-I7 for `drive` only.

### 1.2 Controllers

| Model | Where | Relevant facts |
| --- | --- | --- |
| `rule` | `cognition/rule-controller/src/` (`paced.rs`, `social.rs`, `agenda.rs`, `offered.rs`, `act.rs`) | dice per consult as world-time rates (RP-b1 b2); the `reply_to` echo (`act.rs` l.119); `GREETINGS`. **Untouched by MT-2** |
| `motivated` | `cognition/motivated/src/` (`model.rs`, `score.rs`, `considerations.rs`, `settings.rs`) | utility with ATUS curves and the λ_init gate (RP-b1 b3); `Draw::salted(MOTIVATED_SALT, seed, observation)` keys on the Observation's instant (F-MT-2). **Untouched by MT-2** (MT-3) |
| the trait | `cognition/decision/src/model.rs` | `DecisionModel { ID, PACKAGE, Parameters; decide, step, busiest_draw, addressed }`; `SeatModel` object-safe; `Consult { seed, elapsed, period, stride, observation }`; `reply_instant`, `reply_lookback` |
| the installed set | `cognition/installed/src/lib.rs` l.23–24 | `Rule`, `Motivated`; `drive` is added here |

### 1.3 Owners whose reads depend on the instant (the premise-5 audit set)

`grep -l "world.at()\|read.at()\|.at();" systems/*/src/*.rs` (tests excluded) gives 34 files in 25 packs. MT-2 C3
classifies every one, in a table committed to the ARC: **(i) enters `drive`'s decision view** and must publish its next
change, **(ii) does not enter the view** (no publication needed for exactness; still a candidate publisher for LM
pushes), or **(iii) a listed exception**. The expected classification, to be confirmed against the code in C3:

| Pack | What changes with time alone | Class (expected) | Publisher in MT-2 |
| --- | --- | --- | --- |
| `motivation` | bands of owned and derived motives | (i) | `next_band_change` (with F-MT2-2, F-MT2-3 fixed) |
| `needs` | felt words of hunger, tiredness / sleepiness | (ii) for `drive` (it reads `motives`), occasion 2 for LM seats | new `needs::next_felt_change` (bisection on the monotone level; the KSS grid as `motivation` does) |
| `economy` | a shop opening or closing (`shop-stock`'s `open`, D-MT2-9) | (i) | new `economy::next_hours_change` (exact: the next boundary of the day's intervals) |
| `movement` (after RP-a) | another walker entering or leaving an interaction radius; a walk's lazy position | (i) | new `movement::next_reach_change` (closed-form per pair, rounded up to the world second); a walk's end is a fact |
| `conversation` (after CC-d) | the floor's end (`talk` re-offered at `until`); the silence closing is a Process wake that states a fact | (i) | new `conversation::next_floor_change` |
| `group-activity` | an invitation's expiry (`perception.rs`); an activity's end is a fact | (i) | new `group_activity::next_offer_change` |
| `sleep` | `sleep-until`'s offered bounds (`offer.rs`); waking by alarm is a fact | (i) if the bounds' availability moves with time | `sleep::next_offer_change`, or (ii) if C3 finds availability constant |
| `schedule` | the start of my next agenda part (a Commitment's own instant, E-4 item 3) | (ii) for MT-2's `drive` (no `commitment` motive before MT-4), occasion 3 for every seat | new `schedule::next_part_start` |
| `employment` | a shift's start and end (`lateness.rs`) | occasion 3 | covered by `schedule`'s part when the routine names the shift (LDL r5: "a job's shift is a part of the agenda in every shipped world"); else `employment::next_shift_change` |
| `calendar`, `weather`, `happenings`, `governance` (ballot open/close), `notices`, `messages`, `price-survey`, `consumption` (meal end), `relationships`, `attributes`, `bodies`, `presence` reads | various | (ii) for `drive`'s view, or facts | none required for exactness; C3 records each verdict. `calendar` (the clock) is **excluded from the view by rule** (D-MT2-10) |

An owner that cannot compute an exact instant may publish a **lower bound** (D-MT2-2): exactness holds as long as no
change happens before the published instant. A pack that cannot do even that is class (iii): the claim is not stated
for a world that installs it, and C3 returns to the operator before freezing the list (stop condition, §9).

### 1.4 What the v2 Haiku evidence says (EXPLORATORY, no pre-registration; Market Town 11 LM + 1 rule, 5 seeds × 3 days per arm)

| Observation | Figure | Bearing on MT-2 |
| --- | --- | --- |
| Meals are the main failure | 0.15–0.24 h/person-day against ATUS 1.21; 55–61 % of person-days with no completed meal; every session INVALID on the daylife check | Nothing in the world *pushes* an LM person to eat beyond the `famished` word; the same word gets `eat` from one person and `nothing` from another. MT-2 gives `drive` people a food motive that acts (an exploratory arm, §5 AC-MT2-8), and delivers the band crossing to LM seats at its instant. Whether LM people eat more is a **model finding**, not a target (E-5, E-6) |
| Involuntary sleep | 35–43 % of sleep hours are `overcome-by-sleep` in a café, shop, street or station | The 60-minute rhythm asked "time has passed" at 01:03 and 02:03 and got `nothing`; Alice slept at the café at 02:34. With the band crossing as an occasion, an LM person is asked when `sleepy` begins, not on the hour. `drive` sleeps from the `sleep` band (`act_from`) before KSS reaches the overcome limit when home is reachable |
| Votes | 23/23 model votes "yes"; 49 of 72 votes were fallback | Not MT-2's: FR-1 (the voter sees no amount or target) and option order. Stated so that no reader expects MT-2 to change it |
| The fixed rhythm | 27.5 → 54 calls/person-day, 36 → 79 conversations per session, budget hits 6 → 54; sleep, meals and the invalid share unchanged; model-started meals 41–51 per 99 person-days at every period (off/120/60/30) | The rhythm buys calls, not daily life: the default goes off (D-MT2-7), as E-4 already rules |

---

## 2. Goal

### 2.1 Outcome

1. **Every Controller kind is consulted on E-4's three occasions.** (1) one world second after a fact the Person
   perceives; (2) at the instant one of their own felt states crosses a band; (3) at the instant one of their own
   Processes ends (a fact, so (1)) or their own Commitment comes due. The instants of (2) and (3) come from their
   owners on a **host-only scheduling channel** and never enter an Observation.
2. **`drive`**, a new in-process decision model: it compares motive bands by its declared choice rule (data), does the
   first offered act that serves the winning motive, keeps an engaged act unless out-banded by a margin, and breaks
   ties with a time-free hash. **No dice, no clock, no rate.**
3. **The interim rhythm is off by default** for `drive` and LM seats (`think_every_minutes` 60 → 0; the in-process
   lattice off for `drive`). `legacy` (`rule`, `motivated`) keep their lattice as part of their declared baseline
   (Q-MT2-1).
4. **Exact cadence invariance.** A world whose seats are all `drive` produces a **byte-identical fact log** at lattice
   60, 300 and 900 s and with the lattice off.
5. **Frequency emerges.** In a pair world, the interval between two people's gatherings equals the closed form of
   `motivation.md` §4.3 to the world second, and changes with E–I, not with the lattice.

### 2.2 Integration checkpoint (real binary)

World `cognition/drive/tests/worlds/pair-town/` (committed, ~10 files): Ivy (`traits-mbti.ei: −0.8`) and Ed
(`+0.8`), each with a home; a café with a shop (hours 07:00–20:00, a nourishing item) and a park; `needs`
(`three-process`, `food-energy`), `sleep`, `motivation` with the `traits-mbti` binding, `group-activity`,
`conversation`, `economy`, `presence`, `movement`; both seats `drive`; a third person, Bo, `drive`, in the park.

```text
mineworld run cognition/drive/tests/worlds/pair-town --headless --seed 1 --days 3 --lattice off --save A.sqlite
mineworld run … --pace 60  --lattice on --save B.sqlite
mineworld run … --pace 300 --lattice on --save C.sqlite
mineworld run … --pace 900 --lattice on --save D.sqlite
→ the four saves' fact logs are byte-identical (facts compared as stored bytes, in log order)
→ Ed and Ivy each eat at the café while it is open, never enter it while closed, sleep at home
→ gatherings (invite → join … leave) repeat at intervals equal to the closed form for each person's ei
→ the run report states: lattice off|on (period), think_every_minutes, occasions counted by kind
→ kill run A at a band-crossing instant, at one second after a fact, and mid-gathering; resume; the fact log
  equals the uninterrupted run's byte for byte
```

### 2.3 In scope

| Path | Change |
| --- | --- |
| `systems/presence/src/occasion.rs` (new), `lib.rs` | the `OccasionProvider` trait, beside `PerceptionProvider` (D-MT2-2) |
| `systems/{motivation,needs,economy,movement,conversation,group-activity,sleep,schedule}/src/…` | each implements `OccasionProvider` with its own pure function (§1.3); `motivation` fixes F-MT2-2/3 and gains D7's skip-ahead; `economy`'s `shop-stock` gains `open` (D-MT2-9); `motives` entries gain `form`/`input` (N4) |
| `systems/installed/src/` | collects the installed packs' occasion providers, as it collects perception providers |
| `cognition/decision/src/{model.rs, occasion.rs}` | `SeatModel::occasions()` (D-MT2-5); `occasion_instant` replaces `reply_instant` as the one place an occasion-(b) instant is decided; `Lattice` default per model |
| `cognition/drive/` (new crate) | `Cargo.toml`, `src/{lib, model, view, choice, serves, door, hash, parameters}.rs`, `tests/` and `tests/worlds/pair-town/` |
| `cognition/installed/src/lib.rs` | register `Drive` |
| `tools/cli/src/run/{schedule.rs, replies.rs → occasions.rs, consult.rs}`, `run.rs` (flag only), `lockstep/` (step instants) | occasions (b) and (c) for in-process seats; perception latency (D-MT2-6); the lattice per seat; resume; the report lines |
| `server/src/{hosted.rs, runtime/advance/town.rs}` | `HostedSlot` takes channel instants; occasions for hosted in-process seats; observation pushes to external seats (D-MT2-7) |
| `cognition/lm-controller/src/mineworld_cognition/config.py` | `think_every_minutes` default 0; the description amended |
| `authoring/attributes`, `tools/cli/src/attributes.rs`, run report | N5 (C7) |
| docs | `MODULE_SPEC.md` (occasion provider contract; `drive` model; `motives` `form`; `shop-stock.open`), `docs/reference/` regenerated, ARC (occasions + channel), ARC amendment of ARC-341/ARC-392, the `drive` model reference page, `cognition/README.md` row |

### 2.4 Non-goals

- No change to `rule` or `motivated` decisions, parameters or goldens (Q-MC-3; MT-3 for `utility`). *`ARC-423` changed what both
  say on 2026-12-29, outside this PR. Note 2026-12-29 (operator, item 51, #888): a second exception is
  [`pr-line-while-busy.md`](pr-line-while-busy.md). No parameter changes.*
- No `commitment` or `novelty` motive (MT-4, MT-5). `drive` in MT-2 does **not** go to work: a Market Town `drive`
  arm shows no shift hours, and says so.
- No conversation policy in `drive` (no `talk` reply rule, no content): MC-2. MT-2's company acts are gatherings
  (`invite`, `accept-invitation`, `join-group-activity`) and walking to a place (§3 D-MT2-8).
- No change to the LM prompt text, triggers' wording or the decision schema. The LM process keeps detecting its own
  triggers; MT-2 only gives it observations at the right instants and turns its rhythm off by default.
- No exactness claim for the server (wall-clock ticks skip missed consults, `hosted.rs` l.120–122) or for LM seats.
- No change to `--step` for external lockstep seats: a step that finds no trigger costs no model call. Its removal
  is a later question (Q-MT2-6).
- No change to the CC-d `shop_hours` disposition for `legacy` (F-MT2-7).

### 2.5 Invariants

- **I-MT2-1 (removal).** A world with no `drive` seat, and LM seats with `think_every_minutes` set explicitly, encodes
  every fact byte-identically to the base build; bundled worlds' goldens (all `rule` seats) do not move.
- **I-MT2-2 (host-only instants).** No Observation, disclosure record, render, prompt, HUD row, MCP tool result,
  journal row or run-report line carries an instant from the channel. The run report counts occasions by kind only.
- **I-MT2-3 (no clock in `drive`).** `drive`'s decision is a function of its parameters, the run seed, the seat's
  Person id and the decision view `V` (D-MT2-10). It never reads `Consult::elapsed`, `period`, `stride`, the
  Observation's instant, the calendar record or any wall time.
- **I-MT2-4 (cadence invariance, facts).** With all seats `drive`, the fact log is byte-identical at lattice 60, 300,
  900 and off, from genesis and after any resume. The request journal is not claimed equal (motivation.md N1).
- **I-MT2-5 (no refusal by `drive`).** `drive` submits only acts its Observation offers as available; any refusal of a
  `drive` request is a defect, counted in the run report and failing T-12.
- **I-MT2-6 (restart).** Pending occasions are a pure function of the save and the installed packs; a resumed run
  consults exactly as the uninterrupted one.
- **I-MT2-7 (same rules).** Occasions apply to every Controller kind that declares them; no world rule changes;
  the server does not learn who drives a Person (E-8).
- **I-MT2-8 (N1-I7 for `drive`).** No `drive` seat that is not the shop's keeper enters a shop while it is disclosed
  closed, or attempts `buy` there.

---

## 3. Design

### D-MT2-1 · The three occasions, as hosts see them

| Occasion (E-4) | Host trigger | Instant |
| --- | --- | --- |
| (b) perceived change | a fact the seat's Person perceives (`PackEventPerception::admits`, the `perceived` stream's judgement) | `occasion_instant(fact)`: `fact.at + 1` today; CC-d's `until` for a line once CC-d is merged (D-MT2-3) |
| (c) own state crosses a band; own Commitment comes due; an offer the Person sees changes with time | the minimum over installed `OccasionProvider`s for the Person | the provider's instant |
| first | the seat's first instant in a run | `genesis + k` (the lattice's `m = 0` instant, shared by every pace) |

A Process end is a fact (walk-ended, conversation-ended, left-group-activity, woke …), so it is (b). Consults of
one seat at one instant merge into one. Seats at one instant are ordered by roster (RP-b1 §5.2).

### D-MT2-2 · The host-only scheduling channel: `OccasionProvider`

```rust
// systems/presence/src/occasion.rs — beside PerceptionProvider, which hosts already hold per installed pack
pub trait OccasionProvider {
    /// A lower bound on the next instant strictly after `after` at which something this pack owns, and that
    /// `person` could perceive or be offered, changes with time alone (no new fact): no such change happens in
    /// `(after, returned)`. `None`: never, absent new facts. Host-only: never disclosed, rendered or journaled.
    fn next_occasion(&self, world: &WorldRead<'_>, person: EntityId, after: WorldTime) -> Option<WorldTime>;
}
```

- **A lower bound, not an exact instant.** The host consults at the returned instant. If nothing changed, the consult
  sees the same view and decides as before (harmless, §3 D-MT2-10 proof); the host then asks again. This lets an
  owner with a horizon (motivation's 48 h, F-MT2-3) or a grid (KSS) publish safely. **Too late is a defect** (a change
  would be seen first by a lattice consult): every provider's exactness test (T-7 style) checks that no change happens
  before its instant.
- **Placement.** `presence` already hosts `PerceptionProvider`, which every host holds per installed pack, and which a
  pack's System type implements. A second trait beside it keeps hosts on the same seam, adds no dependency, and keeps
  the instants out of `PerceptionProvider` (whose output becomes an Observation). Rejected: a method on
  `PerceptionProvider` (one wrong call site would disclose it); a kernel trait (the kernel would learn about "felt
  states", CLAUDE.md §4 rule 2).
- **Lint (M-D, AC-MT1 inheritance).** A test in `systems/installed/tests/occasion_lint.rs` greps every crate under
  `cognition/`, `clients/`, `sdk/`, `server/src/protocol*` and `tools/cli/src/{perceive,perceived,inspect}.rs` for
  `next_occasion`, `next_band_change`, `next_felt_change`, `next_hours_change`, `next_reach_change`,
  `next_floor_change`, `next_offer_change`, `next_part_start`: allowed only in `tools/cli/src/run/occasions.rs`,
  `server/src/hosted.rs`, `server/src/runtime/advance/town.rs` and the providers' own crates. The Python packages are
  grepped too. Plus a behavioural check (T-13): serialised Observations of the pair run contain no value equal to any
  instant the channel returned.

### D-MT2-3 · `occasion_instant`: one function for occasion (b)

`mineworld_decision::reply_instant(model, observer, fact)` becomes
`occasion_instant(model, observer, fact) -> Option<WorldTime>`:

- for a model whose `occasions()` is `Perceived` (D-MT2-5): every fact handed to it is perceived by construction (the
  host filters by perception), so `Some(fact.at + 1)`;
- for `Addressed` (legacy): `model.addressed(observer, fact).then(|| fact.at + 1)`, exactly today's;
- CC-d changes the `+ 1` for a `spoke` fact to its `until` here, once (its frozen M-4). `reply_lookback` becomes
  `occasion_lookback` unchanged in value.

### D-MT2-4 · Owners' providers (C3)

| Provider | Function | Exactness |
| --- | --- | --- |
| `motivation` | `next_band_change` with F-MT2-2 (absent component = `start` at genesis/arrival) and F-MT2-3 (`None` within the horizon → `Some(after + 48 h)`); D7's skip-ahead for the KSS scan | exact to the second (owned, food, linear sleep), on the grid (three-process sleep); T-7 (MT-1) extended |
| `needs` | `next_felt_change`: the next instant a felt word of hunger or tiredness/sleepiness changes; monotone levels by bisection; KSS on `motivation`'s declared grid of 60 s from the epoch (one grid constant per world, read from needs' own parameters) | as above |
| `economy` | `next_hours_change`: the next boundary of any shop's daily intervals after `after` (all shops: `shop-stock` lists every shop to every person) | exact (time-of-day arithmetic, `hours.rs`) |
| `movement` | `next_reach_change`: for each other person whose walk is under way, the first second at which their distance to the Person crosses one of the declared interaction radii (piecewise-linear walk after RP-a; integer root rounded up); a walk's end is a fact | exact to the second; T-17 |
| `conversation` | `next_floor_change`: the earliest `until + 1` of a floor held by the Person's partners or the Person (CC-d) | exact |
| `group-activity` | `next_offer_change`: the earliest invitation expiry concerning the Person | exact |
| `sleep` | `next_offer_change` if `sleep-until`'s availability moves with time (C3 decides from `offer.rs`) | exact or not needed |
| `schedule` | `next_part_start`: the `since` of the Person's next agenda part (the Commitment's own instant, never a lead time) | exact |

**Bounded correction, 2026-12-22 (F-MT2-15, §11.1; accepted by the red team on #871):** `next_floor_change` answers
`until`, not `until + 1`, and for every speaker in the Person's place, not only the Person and their partners. The table
row above keeps the frozen text. `movement` needs no provider (F-MT2-20).

The host takes the minimum over providers. Each provider names no other pack.

### D-MT2-5 · What a model declares: occasions and the lattice

```rust
// cognition/decision/src/model.rs
pub enum Occasions { Addressed, Perceived }   // legacy: Addressed (RP-b1's reply consults); drive: Perceived
pub enum Lattice   { On, Off }                // the interim rhythm for in-process seats
trait DecisionModel { …; fn occasions(&self, p: &Self::Parameters) -> Occasions; fn lattice(&self, p: &Self::Parameters) -> Lattice; }
```

- `rule`, `motivated`: `Addressed`, `On`, **fixed** (their initiative is a Δt rate that needs exposure; their consult
  period is a declared property of the null model, named in every report, Q-EM-6). Their consults, goldens and bytes do
  not change (I-MT2-1). The operator confirmed this reading of E-4's "off by default" (Q-MT2-1, 2026-12-14).
- `drive`: `Perceived`, lattice `Off` by default, `consult: { lattice: on }` in its parameters to turn it on (declared
  in the report; changes no fact, I-MT2-4).
- **Channel instants for `Addressed` seats:** not used (they would change legacy bytes). `Perceived` seats use them.

### D-MT2-6 · `run`: the occasion loop and perception latency (C4)

`run/replies.rs` becomes `run/occasions.rs` (`Occasions` replaces `Replies`; the tests move with it):

```text
hear(facts)            for each in-process seat: a pending (b) at occasion_instant(fact) for each fact its
                       Person perceives (Perceived) or that addresses it (Addressed), as today
channel(world, after)  after every instant at which facts were recorded, and after each consult of a Perceived seat:
                       its pending (c) = min over providers of next_occasion(world, person, now)   (one entry per seat)
next_before(position)  the earliest pending (b) or (c) before the loop's next lattice/first consult, (instant, roster)
take((at, k))          a pending occasion at the loop's own consult merges into it
deferred((at, k))      PERCEPTION LATENCY: a Perceived seat that is owed a (b) at at + 1 for a fact recorded at `at`
                       before its consult is not consulted at `at` (any kind); its consult is the one at at + 1
resumed(save, start)   (b): facts since start − occasion_lookback, as RP-b1's N1; (c): recomputed from the world
                       at start − 1 (a pure function of the save); last deciding consult as today
```

- **Why the latency rule.** A fact recorded at `t` changes the Person's view at `t` for any consult that comes after
  it in the same instant (a Process wake in `advance_to(t)`, or an earlier seat's request). With the lattice on, a
  consult at `t` would act on it at `t`; with the lattice off, the Person acts at `t + 1`. The fact logs would differ.
  Deferring that consult makes the view a fact enters "from `t + 1`" (`motivation.md` §4.3 item 2) regardless of
  cadence. A consult at `t` that comes before the fact in the instant sees the old view, which is unchanged since the
  seat's last occasion, and returns `nothing` (P5 below).
- **Walk strides.** After RP-a there is no `Kind::Stride` and no `--stride`; rounds are only lattice instants. If C4
  starts before RP-a merges, stop (§9).
- **Scheduled acts (#807).** A `Perceived` seat with a `scheduled:` band is consulted at each act's window start
  `P` (an occasion of the seat's own declared plan, a host-known instant). The band runs there; the model is not
  asked at `P` unless `P` is also an occasion. Lattice-on keeps today's behaviour for legacy seats.
- **Cost.** The channel is recomputed once per instant with facts, not once per fact. The KSS scan gets D7's skip-ahead.
  C4's validation records the pair world's wall time at each cadence (budget: lattice-off ≤ 1.5 × lattice-900).

### D-MT2-7 · Server, LM seats, and the rhythm default (C5)

- **Hosted in-process seats.** `HostedController` gains `fn occasions(&self) -> Occasions` (default `Addressed`) and
  `HostedSlot` holds the seat's pending (c), refreshed from the runtime's providers after each advance that recorded
  facts. `PacedSeat` with a `Perceived` model has `next_consult = never` when its lattice is off. No exactness claim
  (missed consults are skipped).
- **External seats (LM, MCP agents, humans).** At a channel instant for the seat's Person, the host pushes a fresh
  Observation: in `run --cognition`, an extra lockstep step at that instant (sequential loop now; LT-e's round loop when
  merged); on the server, an observation frame to the seat's session at that instant. The pushed Observation is an
  ordinary one: it shows the changed state and nothing else (no reason, no instant). The LM process's own triggers
  (`feeling_due`, `daily.due` `agenda`) fire on it as they do today; no prompt line changes.
- **`think_every_minutes` default 60 → 0** (`config.py` l.453), description amended to "INTERIM; off by default since
  MT-2 (E-4); a run that sets it declares it". `daily_life` keeps `reached` and `agenda`. Every run report prints the
  seat's rhythm (Q-MT2-2 asks about the sweep arms).
- **Bundled worlds.** LM worlds that relied on the rhythm (`worlds/*/cognition*.toml`, the Gate configs of LDL) are
  listed in C5; a config that needs the rhythm for a frozen experiment states `think_every_minutes = 60` explicitly
  (no silent change of a pre-registered arm).

### D-MT2-8 · `drive`: the choice rule (data)

```yaml
# decisions.yaml
models:
  drive:
    parameters:
      choice:
        act_from:   { company: 1, solitude: 1, food: 2, sleep: 1 }          # 0-based band per motive (motivation.md N5)
        precedence: [sleep, food, solitude, company]                         # ties within a band (prepotency, data)
        keep_margin_bands: 1                                                 # PSI selection threshold
        serves:
          company:  [accept-invitation, join-group-activity, invite, { walk-to: { tags: [cafe, park], people: present } }]   # invite: { kind: coffee }, amended 2026-12-22
          solitude: [leave-group-activity, end-conversation, { walk-to: { home: own } }]
          food:     [eat, { buy: { nourishes: true } }, { walk-to: { shop: open, tags: [cafe, grocery] } }]   # public tags; no remote stock (C1)
          sleep:    [sleep-until, { walk-to: { home: own } }]
      consult: { lattice: off }
```

- **Decision.** Read the `motives` record (bands). Candidates = motives whose band ≥ `act_from`. Order by band
  descending, then `precedence`. For the first candidate, take the first entry of its `serves` list that the
  Observation offers **available** and complete (or completable from the Observation alone: a target present, a
  destination disclosed); if none, the next candidate; if none at all, `nothing`.
- **Engaged act** (an own Process the Observation discloses: membership of a group activity, an open conversation, a
  walk under way, sleep, eating). It serves the motive whose `serves` list contains it (a walk serves the motive that
  chose its destination: the destination's class is recomputed from `V`). Keep it (return `nothing`) unless the top
  candidate's band exceeds the engaged motive's band by `keep_margin_bands`. A walk under way toward a destination that
  still serves the top motive is kept.
- **`walk-to` filters** (all from the Observation): `home: own` (home's disclosure to the Person, LT-s);
  `tags` (the place's disclosed tags); `people: present` (at least one acquaintance disclosed there, a later MC-2
  refinement); **`shop: open`** (the shop's posted hours say it is open now: `shop-stock`'s `open`, D-MT2-9; public
  knowledge, like a local café's hours). **No filter reads another place's current stock** (red team C1: remote stock
  is omniscience under Q-EM-10); whether a shop has food is learned on arrival, where `buy` is offered or not. A
  destination equal to the current place is never chosen. (`tags` and `people` amended 2026-12-23, below.)
- **Ties** between equal options (two open shops, two invitations): the smallest `hash(seed, person, option key)`
  (SipHash-1-3 with the run seed, as `mineworld_decision::Draw` mixes; **no instant in the key**). Option keys are
  stable ids (place id, activity id, offer id).
- **Bounds and refusals at load:** `act_from` beyond a motive's bands → `ActFromOutOfRange`; an unknown motive id →
  `UnknownMotive`; a `serves` act not installed → `UnknownAct`; a filter on an act that cannot take it →
  `FilterNotApplicable`. All with file, line and column (ARC-63).
- **N1-I7 by construction.** A `drive` Person walks to a shop only through a `walk-to` whose filter requires
  `shop: open`; `buy` is taken only when offered available (closed shops offer none, F-MT2-6). No `serves` entry walks
  to a shop's place unconditionally. **The company walk excludes closed shops as knowledge of the sign** (red team
  N3): one does not go to a closed café to meet people, because its posted hours say it is closed. It is the same
  `shop: open` knowledge every walk uses, carried in the default data (`company`'s café entry carries `shop: open`
  where the place is a shop), not a guard written for N1-I7; a world may remove it, and T-16 then measures the
  consequence. A keeper's commute is MT-4's.

**Amendment, 2026-12-22 (operator's ruling on F-MT2-9: "能看到，并等答复"; the red team's four parts on #871).** It adds to
the text above and replaces it where they differ.

1. **The inviter sees their own invitations.** `group-activity` keeps, on the inviter, what they asked: to whom, what,
   until when, and whether it was declined (`sent-invitations`, a component of its own; `invitations` stays what a Person
   *received*). It is disclosed to the inviter, whatever controls them, until the invitation would have lapsed. A decline
   stays visible that long; an acceptance removes the entry, for the activity it begins is then disclosed. A repeated
   `invite` stays accepted, as before, and replaces the entry.
2. **`drive` waits.** While an entry is open and not declined, waiting is an engaged act of the motive whose `serves` holds
   `invite`. Its keep margin is **0**, not `keep_margin_bands`: any candidate that orders before that motive (a higher band,
   or the same band earlier in `precedence`) takes the Person away; nothing else does. While waiting, the Person still
   takes an entry of the same motive that stands before `invite` in its list (an invitation they receive, an activity to
   join), and never `invite` or an entry after it.
3. **A decline is an answer.** `drive` never invites somebody whose entry it can see, declined or open.
4. **The entry's end is an occasion.** `next_offer_change` answers for the inviter too: the record disappears at
   `until + 1` with no fact.
5. **`invite` in `serves` names its `kind`:** `{ invite: { kind: coffee } }`. The offer is not complete (the kind is free
   text), and the view holds nothing to complete it from. A bare `invite` is refused at load (`KindMissing`).

**Second amendment, 2026-12-23 (operator's rulings of 2026-12-22 on F-MT2-36 and F-MT2-37).** It replaces the text above
where they differ.

1. **`tags` reaches every place the Person can walk to.** `movement`'s `ways` carries each place's tags, for every
   Controller (`ARC-281` note): the kind of place, never its occupants, stock or name.
2. **Company goes out and stays.** The default company walk is `{ walk-to: { tags: [cafe, park], shop: open, stay: true } }`,
   without `people: present`: go to an open café or the park and stay there until somebody comes, a stronger need arises or
   the place closes. `stay: true` makes being at a matching place serve the motive: nothing later in the list and no
   candidate ordered after the motive is tried. As with waiting for an answer the margin is 0, so a candidate of the same
   band that `precedence` puts first counts as stronger. `stay` alone is refused (`FilterMissing`). The filter `people:
   present` stays in the vocabulary and matches no place while nobody is told who is elsewhere.

**Third amendment, 2026-12-23 (operator's rulings of that date on F-MT2-43, F-MT2-44 and F-MT2-45; the coordinator's on
`people: present`).** It replaces the text above where they differ.

1. **Saying no.** Whoever holds an invitation and is not going to take it declines, once nothing else is to be done:
   they do not want company now, or something more pressing has them. The inviter sees it and may ask again once the
   invitation would have lapsed. **Classification (`ENGINEERING_RULES.md` §23): family M policy, in data**
   (`unwanted_invitations: decline | ignore`). It reads the Person's own bands and what they are doing; no term of it
   counts invitations or names an inviter, so it is no brake on repeated asking, which may still happen.
2. **An invitation met on the way.** A Person who walks to find company, or is in a conversation, takes an invitation up,
   and then ends the walk. Without this they would have refused the very thing they were looking for.
3. **`approach`** stands between `invite` and the walk out: walk up to somebody here whom only the distance keeps from
   being invited, then choose again. Ordinary `walk-to` a person; no new act and no new disclosure.
4. **Without a home.** No rule in `drive`. PS-1's *overcome by sleep* is the ruling's "when they cannot stay awake, where
   they are", as a rule of the body for every Controller. Research worlds with `drive` therefore use the three-process
   model with `overcome_from_kss_tenths: 95`. A hotel comes later.
5. **`people: present` is removed**; it matched nothing.
6. **Nobody disclosed asleep is invited or walked up to**, as in `motivated`.

7. **Somebody sleepy at home stays there** (F-MT2-46): sleep's walk home carries `stay: true`. For most of an hour after
   waking the three-process model still says sleepy, and at 07:00 the next morning is beyond the longest sleep, so
   `sleep-until` is not offered. Sleep sent them home, the weaker want for company out, and so on every 40 s. To stay is
   not to walk away: a weaker motive is still served by what can be done there, such as eating what one holds. This
   **replaces** "no candidate ordered after the motive is tried" in the second amendment, for every `stay`, the café and
   the park included (accepted by the coordinator, 2026-12-24; the red team checks it in the PR).

**Known limit (operator informed):** a shift starting does not end the wait, nor anything else `drive` does, before MT-4's
commitment motive (G-MT2-1).

**Amendment, 2026-12-29 (operator, item 45a; F-MT2-49, `ARC-422`).** One act may be taken below `act_from`: `accept-invitation`. Somebody
whom nothing else has takes it while their wish for company is at least `takes_company_from`, by default just above the middle.
"可以婉拒" (F-MT2-43) stays: whoever has had enough company, or has something else to do, declines. Design: `pr-accepts-company.md`.

**Amendment, 2026-12-29 (operator, item 46; F-MT2-50, `ARC-426`).** Two foods are no longer a tie. Where `eat`, `drink`, `pick-up` or
`buy` offers several kinds that nourish, the one that takes away most hunger is taken; the hash decides only between kinds that
take away the same. The number is in the Person's own `needs` record. Design: `pr-filling-food.md`.
The free runs of items 45a and 46 had one of the two rules each; no free run has had both together yet.

### D-MT2-9 · `economy`: `shop-stock` says whether each shop is open

`StockedShop { place, stocked }` gains `open: bool` (`shop.open_at(now) && !kept_by(observer)` is split: `open` is
`open_at(now)`; `stocked` stays as today). This is the shop's sign ("Closed"), which N1-I6 already intends a passer-by
to see; it adds no knowledge the empty `stocked` list did not already imply for a closed shop, and distinguishes it from
sold out. `shop-stock` schema bump with a default (`open: true` decoded from an old record). `next_hours_change`
publishes the boundary instants. E-9 note: `shop-stock` is still disclosed everywhere (N1-I6); `drive` reads only its
`open` sign remotely (public hours) and the `stocked` list only of the shop it stands in (red team C1). Q-EM-10's
memory of shops replaces the remote disclosure later (G-MT2-3).

### D-MT2-10 · The decision view and the invariance proof, restated for the code

**The view `V`** (`cognition/drive/src/view.rs`, a value type built from the Observation only):

```text
bands       per motive id: band index                                   (motives record)
engaged     the Person's own Processes disclosed, as (kind, stable id)   (group-activity, conversation, movement, sleep, consumption)
offers      per offered act: (act, target id, available, complete)       (offers)
place       the Person's place id; per disclosed place: tags, own-home flag; per shop: open (the sign); no remote stock
present     person ids disclosed present
```

`V` has no clock, no continuous quantity (no intensity: bands only, motivation.md C3), no instant, no `elapsed`. A
test (T-11) builds the Observation of one world state at two instants an hour apart with no fact between and no band
change: `V` and the decision are equal.

**Premises** (each with its check):

| P | Premise | Check |
| --- | --- | --- |
| P1 | Every band changes only at a fact concerning the Person or at an instant the channel returns (lower bound) | providers' exactness tests (MT-1 T-7, T-15, T-17) |
| P2 | `drive`'s decision is a function of `V` (and parameters, seed, person) | I-MT2-3; T-11; the lint |
| P3 | Every change of `V` other than bands is caused by a fact the Person perceives, or happens at an instant some provider returns | C3's audit table (§1.3), T-15 (offers and disclosures sampled every second over the pair run never change between occasions) |
| P4 | `drive` submits only available offers; offers carry dispatch's verdict (ENGINEERING_RULES §8), so no `drive` request is refused | I-MT2-5; T-12 counts refusals = 0 |
| P5 | An accepted `drive` request changes the **actor's own** `V` from `t + 1` (progress) | the P5 audit table below (C3); T-12: no `drive` seat has accepted identical requests at consecutive occasions with no other fact between; M-16 |

**P5 audit (red team N1; filled and verified against the code in C3).** Every act `drive` can submit, and the record
its acceptance changes in the actor's own Observation. An act without such a record is refused in `serves` at load
(`UnperceivedEffect { act }`).

| Act | Record changed for the actor (expected; C3 confirms file and line) |
| --- | --- |
| `walk-to` | `movement`'s `walking { destination, … }` appears (then `arrived` changes the place) |
| `buy` | `economy`'s `Wallet` (money) and the actor's held items (inventory) |
| `eat` | `needs`' hunger record and the `motives` food band's input; the eating Process disclosed (`consumption`) |
| `sleep-until` / `sleep` | `sleep`'s `Asleep` / the sleeping record |
| `invite` | `group-activity`'s invitation record of the inviter (pending invitation) |
| `accept-invitation`, `join-group-activity` | `group-activity`'s membership record |
| `leave-group-activity` | membership removed |
| `end-conversation` | `conversation`'s open-conversation record removed / parting |
| `talk` (MC-2) | `conversation`'s `said` record (MC-2 D-MC2-4) and the floor (CC-d `Speaking`) |
| P6 | Perception latency: a fact at `t` enters `V` at `t + 1` for every cadence (D-MT2-6 deferral) | T-10 (lattice instants placed on fact instants) |

**Proof.** Sort the (b), (c) and first instants. Between consecutive ones `V` is constant (P1, P3, P6). The first
consult in an interval returns `D(V)`. If it is an act, it is accepted (P4), yields a fact the Person perceives and a
(b) at `t + 1` where `V` changes (P5): the interval is one second long and no lattice instant lies strictly inside. If
it is `nothing`, every later consult in the interval (any lattice consult) returns `nothing` (P2) and records nothing:
no fact and, since no request is made, **no action id** (F-MT2-5). So the lattice adds no fact and shifts no id. By
induction over the sorted instants, the fact logs are equal byte for byte. ∎

### D-MT2-11 · The `motives` record (N4)

Each entry gains `form` and, for derived motives, `input`:
`{ "id": "food", "form": "derived", "input": "needs.hunger", "intensity": 140, "band": 0, "bands": 4, "word": "not-hungry" }`.
MODULE_SPEC: `motives` is the decision record on the common scale; `felt` is the perceived words and carries owned
motives only, so hunger is felt once (as `needs`' word). The MCP adapter's `inspect` renders derived entries under the
heading "urges (from needs)". No version bump is needed for an added field (MT-1's record is unversioned JSON; a reader
ignores unknown fields; C2 confirms against `codec.rs`).

### D-MT2-12 · Records

- **ARC** (next free): "A Person is consulted on E-4's three occasions; owners publish lower bounds of their next
  time-driven change on a host-only `OccasionProvider` channel; a fact enters the view one second after it is recorded;
  `drive` decides from banded state with no clock; the interim rhythm is off by default for `drive` and LM seats;
  `legacy` keeps its lattice as its declared baseline." Amends `ARC-341` (rounds), `ARC-392` (reply consults
  generalised), `ARC-383` (lockstep step instants gain channel instants). Records N2's debt and exit.
- **No DEP**: no dependency added (the hash is the existing `Draw` mixer).

---

## 4. Tests (integration first; no getter tests)

| ID | Where | What it proves |
| --- | --- | --- |
| T-1 | `cognition/drive/tests/cadence.rs` (real binary on `pair-town`, 3 days, seeds 1 and 2) | **I-MT2-4.** Lattice off and lattice 60/300/900: fact logs byte-identical (stored bytes in log order, action ids included); the journal is printed, not compared |
| T-2 | `cognition/drive/tests/restart.rs` (real binary) | I-MT2-6: kill and resume at a channel instant, at a fact's instant, at one second after it, mid-gathering, and on a deferred consult's instant; each resumed log equals the uninterrupted one |
| T-3 | `tools/cli/src/run/drive_tests.rs` (in-process, real kernel; design: `cognition/drive/tests/interval.rs`) | **Frequency emerges.** Ivy and Ed alone in the pair world (no Bo): the instants of `invited`, `joined-group-activity`, `left-group-activity` equal a committed reference table computed by an independent exact-rational generator (`tests/reference/interval.py`, as MT-1's `balance.py`) from `h_alone(ei)`, `h_contact(ei)`, the band thresholds, `act_from`, `keep_margin_bands` and the walking times; to the world second; changing `ei` changes the table and the run identically |
| T-4 | `cognition/drive/tests/choice.rs` | Decision-list semantics on constructed Observations: highest band wins; `precedence` breaks ties; nothing below `act_from`; an engaged act is kept unless out-banded by the margin; an unavailable offer is skipped; no candidate → `nothing`; load refusals by name with positions |
| T-5 | same | Ties by hash: the same seed and person choose the same option at any instant; a different seed may choose another; the key holds no instant (two Observations differing only in instant) |
| T-6 | `cognition/drive/tests/door.rs` | `walk-to` filters: own home (none without a disclosed home), tags, `shop: open`; no filter reads a remote shop's `stocked` (a fixture with an open, sold-out shop: the Person walks there, finds no `buy` offered, and walks on); never the current place |
| T-7 | `systems/motivation/tests/next_change.rs` (extended) | F-MT2-2: a Person who never had contact gets food and sleep changes; F-MT2-3: no change in 48 h returns the horizon; D7 skip-ahead returns the same instants as the full scan on 500 seeded states |
| T-8 | `tools/cli/tests/occasions.rs` | `run`'s loop: a perceived fact gives a `Perceived` seat a consult at `+1` (CC-d: at `until`); a channel instant gives one; same-instant occasions merge; roster order at shared instants; `Addressed` seats unchanged (RP-b1's reply tests still pass unmodified) |
| T-9 | `tools/cli/tests/goldens` (existing) and the base baselines | I-MT2-1: every bundled world's goldens and `scripts/baselines.txt` unchanged |
| T-10 | `cognition/drive/tests/latency.rs` | P6: lattice instants placed exactly on fact instants (a fact from a Process wake, and one from an earlier seat's request at the same instant): the deferred seat acts at `t + 1` under every cadence |
| T-11 | `cognition/drive/tests/view.rs` | P2: the same world state observed at two instants with no fact and no band change between gives equal `V` and equal decisions; `drive`'s source never names `elapsed`, `period`, `stride`, `calendar` or the Observation's instant (grep in the test) |
| T-12 | `cognition/drive/tests/cadence.rs` (same runs as T-1) | P4, P5, I-MT2-5: zero refused `drive` requests; no accepted identical requests at consecutive occasions with no other fact between |
| T-13 | `systems/installed/tests/occasion_lint.rs` and `cognition/drive/tests/cadence.rs` | I-MT2-2: the grep lint (D-MT2-2); serialised Observations and the journal of the pair run contain no value equal to any channel instant returned during it |
| T-14 | `cognition/lm-controller/tests/test_occasion_push.py` (fake backend, recorded fixture) | With `think_every_minutes = 0`, an LM seat in lockstep gets an observation at the `sleepy` crossing instant and at its agenda part's start, and its `feeling` / `agenda` trigger fires there (not 30 s later); no prompt text changed (golden prompt unchanged except the trigger's timing); default config has the rhythm off |
| T-15 | `systems/{needs,economy,conversation,group-activity,schedule,sleep}/tests/occasion.rs` | Each provider: for 200 seeded states, nothing it owns that a Person could perceive or be offered changes in `(after, returned)` (checked every second for the first 2 h, then every 60 s, plus the second before the instant), and something changes at it when exact |
| T-16 | `tools/cli/tests/shop_hours.rs` (a `drive` arm added) | **N1-I7 for `drive`** (I-MT2-8): Market Town with every resident `drive` (decisions file in the test), seed 7, 2 days: the existing N1-I7 oracles pass, and the stronger property: **zero** entries of a non-keeper into a shop while closed and zero `shop-closed` refusals. The `legacy` arm is untouched (its disposition is CC-d's) |
| T-17 | `systems/movement/tests/reach_change.rs` (after RP-a) | `next_reach_change` exact to the second against a brute-force second-by-second evaluation for 300 seeded walk pairs |
| T-18 | `systems/motivation/tests/governed.rs` (T-9b) | N3: a region-scoped `while: provision.<id>` on `alone_half_life` applies only to Persons inside the region, by each Person's place at the fold |
| T-19 | `systems/motivation/tests/disclosure.rs` (extended) | N4: derived entries carry `form: derived` and `input`; `felt` stays `company`/`solitude` |
| T-20 | `tools/cli/tests/run_report.rs` | The report prints, per seat, model, lattice on/off and period, occasions counted by kind (b, c, first, scheduled), deferred consults, refusals by model; no instant. `think_every_minutes` is **not** in it (coordinator, 2026-12-23, F-MT2-28): it stays in the cognition process's own log, and `ready` gains no field |
| T-21 | `authoring/attributes/tests/strict_sources.rs`, `tools/cli/tests/run_report.rs` | N5: `attributes check --strict-sources` exits 1 naming `traits-mbti/us-adults-mbti` (`mbti-manual-1998`, verify) when a world samples it, 0 when the values are authored; the run report lists unverified sampled sources |

**Not owned by MT-2's tests:** the LM's behaviour after a push (a model finding; Gate below), conversation behaviour
(MC-2), the server's timing (no exactness claim; its existing reply-consult tests keep passing).

### 4.1 Planted mutants (each must be caught; the reviewer plants at least one more)

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-1 | `drive` keys its tie hash on the Observation's instant | T-5, T-1 |
| M-2 | `drive` reads a motive's intensity instead of its band (a threshold at 50 points inside a band) | T-11, T-1 |
| M-3 | no perception latency (consult at `t` sees the fact at `t`) | T-10, T-1 |
| M-4 | `next_band_change` one second late in the channel adapter | T-1, T-7 |
| M-5 | channel not recomputed after facts (only after consults) | T-1 (a governance provision in the pair world changes a rate with no fact the Person perceives) |
| M-6 | `drive` submits a `walk-to` offered unavailable | T-12 (refusal count), T-1 (ids shift) |
| M-7 | engaged act never kept (`keep_margin_bands` ignored) | T-4, T-3 |
| M-8 | `rule` given `Perceived` occasions | T-9 (goldens move), T-8 |
| M-9 | pending channel instants not recomputed on resume | T-2 |
| M-10 | `think_every_minutes` default left at 60 | T-14 |
| M-11 | a channel instant written into the run report or journal | T-13, T-20 |
| M-12 | `None` within the horizon treated as never (F-MT2-3) | T-7 (a 50 h fixture) |
| M-13 | absent `Motivation` component returns `None` (F-MT2-2) | T-7, T-3 (Bo has no contact on day 1 and must still eat) |
| M-14 | `walk-to` for food without `shop: open` | T-16 |
| M-N3 | region-scoped provision applied town-wide | T-18 |
| M-N4 | `drive` computes the food urge from `needs`' hunger record (a second curve) | T-19 grep in `cognition/drive`, T-11 |
| M-D | a decision model reads a channel instant | T-13 lint |
| M-15 | `economy`'s `next_hours_change` one second late (red team N2) | T-15 (economy), T-16, T-1 |
| M-16 | an act whose acceptance changes nothing the actor sees (its effect record suppressed from the actor's disclosure; red team P5 mutant) | T-12 induction check |
| M-17 | the food walk reads a remote shop's `stocked` (red team C1) | T-6 (sold-out fixture), T-11 grep |

---

## 5. Acceptance

- **AC-MT2-1** The integration checkpoint (§2.2) passes on the real binary; evidence under `evidence/mt-2/`.
- **AC-MT2-2 (cadence, exact).** T-1: for seeds 1 and 2, the `pair-town` fact logs at lattice off, 60, 300 and 900 s are
  byte-identical (SHA-256 of the concatenated stored fact bytes equal, recorded), and `drive`'s refusal count is 0.
- **AC-MT2-3 (frequency).** T-3: every gathering instant equals the reference to the second, for `ei = −0.8, 0, +0.8`.
- **AC-MT2-4** T-1 … T-21 pass locally (package-scoped) and on CI on the exact head; every mutant in §4.1 is caught.
- **AC-MT2-5** I-MT2-1: bundled worlds' goldens and baselines unchanged.
- **AC-MT2-6** I-MT2-2: the lint and T-13 pass; no record, report line or prompt carries a channel instant.
- **AC-MT2-7 (N1-I7).** T-16's `drive` arm: zero closed-shop entries by non-keepers, zero `shop-closed` refusals.
- **AC-MT2-8 (exploratory, reported, not gated).** Market Town, all residents `drive`, seeds 1–3, 3 days, lattice off,
  free: meal hours, sleep hours, share of sleep `overcome-by-sleep`, share of sleep at home, gatherings per
  person-day, wall time, and walks to an open shop that turned out sold out (G-MT2-5). Reported beside v2's figures with the caveats that `drive` has no commitment motive (no
  shifts) and no conversation policy (MC-2), and that ATUS is a held-out evaluation for MT-5, never a target here (E-6).
- **AC-MT2-9 (Gate, LM, bounded).** One Haiku session (Market Town, 11 LM + 1 `drive`, seed 101, 1 world day,
  `think_every_minutes = 0`, `--lockstep`), ≤ US$0.10 under the HB route: the run report shows `feeling` and `agenda`
  consults at the crossing and part instants (from the decision log), zero `rhythm` consults, and no budget hit
  caused by occasions. A finding, not a pass condition on behaviour.

## 6. Test ownership and CI impact

| Layer | Owns |
| --- | --- |
| Static | `cargo clippy -D warnings` (incl. `deny(clippy::float_arithmetic)` in `cognition/drive`); the occasion lint (T-13) as a test; `ruff`/`pyright` on the LM config change |
| Unit / in-process | choice semantics (T-4 … T-6, T-11), providers' exactness (T-7, T-15, T-17), the interval closed form (T-3), governance scoping (T-18), record shape (T-19), strict sources (T-21) |
| Real binary (Gate 2 analogue, free) | cadence invariance and restart (T-1, T-2, T-10, T-12), `run` loop (T-8), N1-I7 (T-16), report (T-20), goldens (T-9) |
| Gate 1 (real LLM) | AC-MT2-9 only: occasions reach an LM seat at their instants. Not repeated in CI |
| CI impact | `scripts/ci_impact.py`: `cognition/decision` and `tools/cli/src/run` reach every in-process run test, so the selection is broad (cognition shard + CLI tests); `systems/presence` reaches every pack's tests. **C4 touches the run loop: the impact selector may fall back to the full suite**; that one full run on the final head is the PR's single expensive run (no repeat locally, R-LOAD-1) |

## 7. Commit plan

Each commit tracks implementation, deterministic validation and LLM logic review separately. `[x]` needs the work and
its evidence; an inapplicable item is `N/A` with the audited reason.

### C1 `docs: occasions, the scheduling channel and drive (ARC, MODULE_SPEC, reference)`

- **Goal.** The contracts exist before code (CLAUDE.md §2.2): the `OccasionProvider` contract, the `drive` model, the
  `motives` `form`, `shop-stock.open`, the ARC and its amendments, N2's debt record.
- **Scope.** `docs/MODULE_SPEC.md` (§4.1 decision models: `drive`; the occasion-provider contract in the perception
  section; `motivation`'s record; `economy`'s `shop-stock`), `docs/decisions/ARC-<n>.md`, `INDEX.md`, `DECISIONS.md`,
  `docs/reference/` (regenerated in C6), `cognition/README.md` row. Non-goal: no code.
- **Implementation.**
  - [ ] ARC text (D-MT2-12) with the premise table and the proof; amendments of ARC-341, ARC-383, ARC-392.
  - [ ] MODULE_SPEC sections; terminology checked against CORE_CONCEPTS (no new core term: "occasion" is a host term).
  - [ ] C3's audit table skeleton (§1.3) in the ARC, to be filled by C3.
- **Validation.** [ ] the repository's doc link check; [ ] terminology grep (no synonym of a defined term).
- **Acceptance.** Every rule an implementer needs is in a specification document, not in this design alone.
- **Review.** [ ] doc/design agreement; E-4/E-9 wording; no instant disclosed anywhere in the specified records.
- **Commit boundary.** Docs only.

### C2 `fix(motivation): band changes for Persons without contact; lower-bound horizon; skip-ahead; record form (N1, N3, N4)`

- **Goal.** `motivation`'s publisher is correct and ready for the channel; MT-1's review nits N1, N3, N4 closed.
- **Scope.** `systems/motivation/src/{next_change.rs, disclose.rs, felt.rs?}`, `tests/{next_change, governed,
  disclosure, balance}.rs`. Non-goal: no new dependency; no change to any band value.
- **Implementation.**
  - [ ] F-MT2-2: absent component → `start` at genesis or arrival (the disclosure's own rule, reused, not copied).
  - [ ] F-MT2-3: `None` within horizon → `Some(after + HORIZON)` in the provider adapter (C3); the pure function keeps
        its MT-1 contract, documented.
  - [ ] D7 skip-ahead for the KSS scan (D-MT1-6's bound).
  - [ ] N4: `form`/`input` per entry.
  - [ ] N1: T-2's tolerance named and explained in `balance.rs`.
- **Validation.** [ ] T-7 (extended), T-18 (N3), T-19 (N4); MT-1's T-1 … T-13 unchanged and passing; mutants M-12,
  M-13, M-N3.
- **Acceptance.** Every MT-1 test still passes with no expected value changed; the new tests pass.
- **Failure cases.** A Person arriving mid-run: `start` at their arrival instant (A-1); a world without `three-process`:
  linear sleep bisection.
- **Commands.** `cargo test -p mineworld-motivation` (slotted), `cargo clippy -p mineworld-motivation --all-targets`.
- **Review.** [ ] no band value moves; integer-only; sizes.

### C3 `feat(presence,systems): the OccasionProvider channel and its publishers; shop-stock says open`

- **Goal.** Owners publish lower bounds of their next time-driven change (D-MT2-2, D-MT2-4); `shop-stock.open`.
- **Scope.** `systems/presence/src/occasion.rs`, `lib.rs`; providers in `motivation`, `needs`, `economy`, `movement`
  (after RP-a), `conversation` (after CC-d), `group-activity`, `sleep` (if needed), `schedule`; `systems/installed`
  collects them; `economy`'s `StockedShop` (schema bump with default). The §1.3 audit table filled in the ARC.
- **Implementation.**
  - [ ] the trait; installed-set collection beside perception providers.
  - [ ] each provider as a pure function of `WorldRead`, named in its pack only.
  - [ ] the audit of the 34 files: verdict (i)/(ii)/(iii) per file, committed.
  - [ ] the P5 audit (D-MT2-10): every act `drive` can submit, with the record it changes for the actor, file and line.
  - [ ] `shop-stock.open` and `next_hours_change`.
- **Validation.** [ ] T-15 per provider; T-17 (movement, after RP-a); the occasion lint (T-13 part 1); mutant M-15.
- **Acceptance.** No provider returns an instant after a change it owns (T-15); no class (iii) pack is installed in any
  bundled or test world — or C3 stops and returns to the operator with the list.
- **Failure cases.** An owner whose next change is unbounded (e.g. weather drawn per hour): publish the next grid
  instant as a lower bound, or declare (ii) with evidence that it never enters `drive`'s view.
- **Review.** [ ] each provider names no other pack; no instant in any `discloses`; `shop-stock` bump decodes old saves.

### C4 `feat(cli): run consults on occasions; perception latency; the lattice per model; resume`

- **Goal.** `run` consults `Perceived` seats on (b), (c), first and scheduled-act instants, with the latency rule;
  `Addressed` seats exactly as today.
- **Scope.** `cognition/decision/src/{model.rs, occasion.rs}` (`Occasions`, `Lattice`, `occasion_instant`);
  `tools/cli/src/run/{occasions.rs (from replies.rs), schedule.rs, consult.rs}`; `run.rs` (`--lattice on|off` override
  flag, report lines). Non-goals: no `Kind::Stride` (RP-a removed it), no server change.
- **Implementation.**
  - [ ] `occasion_instant`, `occasion_lookback`; `rule`/`motivated` declare `Addressed`/`On`.
  - [ ] `Occasions`: (b) and (c) pending sets, `deferred`, `take`, `next_before`, `resumed`.
  - [ ] the loop: lattice only for `On` seats; channel recompute once per instant with facts.
  - [ ] report lines (T-20).
- **Validation.** [ ] T-8, T-10, T-2 (in-process part), T-9 (goldens unchanged), RP-b1's tests unchanged and passing;
  mutants M-3, M-5, M-8, M-9.
- **Acceptance.** Legacy runs byte-identical (T-9); `Perceived` seats consulted exactly at the specified instants.
- **Failure cases.** A resumed save whose head is a deferred consult's instant; a channel instant equal to a lattice
  instant (merge); a seat with no model (never consulted, as today); a provider panicking → refuse the run naming the
  pack (no silent skip).
- **Commands.** `cargo test -p mineworld-cli --test occasions --test cadence_invariance`, the golden tests (slotted).
- **Review.** [ ] `schedule.rs` stays ≤ ~350 lines (the loop gains a branch, the occasion state lives in
  `occasions.rs`); no function past ~60 lines; the latency rule documented at its one site.

### C5 `feat(server,lm): occasions for hosted seats; observation pushes at channel instants; the rhythm off by default`

- **Goal.** Hosted and external seats get occasions 2 and 3; `think_every_minutes` default 0.
- **Scope.** `server/src/{hosted.rs, runtime/advance/town.rs}`; `tools/cli/src/lockstep/` (step instants: sequential,
  or `round.rs` if LT-e is merged); `cognition/lm-controller/.../config.py`; LM world configs listed in D-MT2-7.
- **Implementation.**
  - [ ] `HostedController::occasions`; `HostedSlot` pending (c).
  - [ ] lockstep step at each channel instant of an external seat's Person; server observation push.
  - [ ] the default flip; explicit `think_every_minutes = 60` where a frozen experiment config relied on it.
- **Validation.** [ ] server's existing hosted tests unchanged; a server test: a `Perceived` hosted seat consulted at a
  channel instant; T-14 (LM push, fake backend); M-10.
- **Acceptance.** An LM seat with the rhythm off is consulted at the `sleepy` crossing and the agenda part's start.
- **Failure cases.** A rescale between a push's scheduling and its instant (the push moves like a pending consult,
  `rescale`); a disconnected session (no push queued; the next observation shows the state).
- **Review.** [ ] the push carries no reason or instant; E-5 (no prompt change).

### C6 `feat(drive): the needs-comparing decision model; pair-town; cadence, interval and N1-I7 evidence`

- **Goal.** `drive` exists and the step's acceptance AC-MT-2 / AC-MT-3 holds.
- **Scope.** `cognition/drive/` (new crate; `deny(clippy::float_arithmetic)`; `clippy.toml` no interior mutability, as
  the other model crates); `cognition/installed`; `tools/cli/tests/shop_hours.rs` (`drive` arm); `evidence/mt-2/`;
  `docs/reference/` regenerated.
- **Implementation.**
  - [ ] `parameters.rs` (D-MT2-8, bounds, refusals), `view.rs`, `choice.rs`, `serves.rs`, `door.rs`, `hash.rs`, `model.rs`.
  - [ ] `pair-town` world and the interval reference generator.
  - [ ] AC-MT2-8 exploratory run (free) and its table.
- **Validation.** [ ] T-1, T-3 … T-6, T-11, T-12, T-13 (part 2), T-16; mutants M-1, M-2, M-4, M-6, M-7, M-14, M-16, M-17, M-N4, M-D.
- **Acceptance.** AC-MT2-2, AC-MT2-3, AC-MT2-7.
- **Failure cases.** A motive in `act_from` the world does not install (refused at load: `UnknownMotive`); a world
  without `motivation` (every seat `nothing`, and `mineworld decisions` warns); a Person with no disclosed home
  (`home: own` never matches).
- **Review.** [ ] E-6: no rate, no time literal in `drive` (grep for `3600`, `PerHour`, `chance`); file sizes; the
  view holds no continuous quantity.

### C7 `feat(attributes,cli): unverified population sources reported and refused under --strict-sources (N5)`

- **Goal.** `verify` bites (N5).
- **Scope.** `authoring/attributes` (sampled-source status per attribute), `tools/cli/src/attributes.rs`
  (`--strict-sources`), the run report line; MODULE_SPEC §4.1 rule for confirmatory arms.
- **Validation.** [ ] T-21.
- **Review.** [ ] authored values never flagged; the rule is stated as a pre-registration rule, not a hidden switch.

## 8. Risks and gaps

| ID | Risk / gap | Handling |
| --- | --- | --- |
| R-1 | Perceived-fact occasions multiply consults in busy places (every line heard) | in-process consults are cheap; C4 records wall time; LM seats are unaffected (their own triggers decide whether to call) |
| R-2 | P3 fails for an owner not yet audited | C3's table; class (iii) stops the PR |
| R-3 | RP-a slips | C3 (except movement), C1, C2, C7 proceed; C4–C6 wait (§9) |
| G-MT2-1 | `drive` has no commitment motive: no shifts, and a shift starting does not end a wait for an answer (nor any engaged act) | MT-4 |
| G-MT2-2 | `drive` neither answers nor starts conversations | MC-2 |
| G-MT2-3 | `shop-stock` disclosed everywhere (E-9 debt from N1-I6) | Q-EM-10's shop memory; `drive` then reads the remembered sign |
| G-MT2-4 | No exactness on the server | stated; research runs use `run` |
| G-MT2-5 | `drive` keeps no memory of a shop it found sold out, so it may walk there again later (no remote stock, red team C1) | counted in AC-MT2-8; Q-EM-10's shop memory |

## 9. Execution contract

- **Base:** `origin/main` with RP-a merged for C4–C6 (C1–C3 except movement's provider, and C7, may start on the
  audit base); CC-d merged or its `reply_instant` change rebased onto `occasion_instant` (one function).
- **Owner:** one implementation session, one worktree, one branch
  `impl/mt2-drive-occasions`.
- **Validation scope:** package-scoped tests through the slot wrapper; the real-binary tests of §4; CI by impact
  selection, with the one full-suite run the run-loop change triggers on the final head; no local full-workspace run.
- **Spending:** AC-MT2-9 only, ≤ US$0.10 (Haiku, HB route), under the generation and luna budget gates; everything
  else free.
- **Stop and return to the operator if:** RP-a is not merged when C4 starts; any bundled world's golden moves; a
  class (iii) owner is found in a bundled or research world; exactness needs a kernel change (e.g. per-seat action
  ids); `drive`'s refusal count cannot be made zero without changing an owner's offer availability (that is an owner
  defect under ENGINEERING_RULES §8, raised with evidence); `legacy` behaviour would change.

## 10. Operator questions

**Ruled 2026-12-14: every question as recommended** ("全部照建议，审过即定稿", relayed by the coordinator), with an explicit
yes to Q-MT2-1's reversal of LDL r4's rhythm default (red team C2).

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-MT2-1 | E-4's "rhythm off by default": apply to `drive` and LM seats — **this reverses LDL r4's operator ruling "one 60-minute rhythm" as the LM default** (`pr-lm-daily-life.md` r4; amended 2026-12-14) — while `rule` and `motivated` (`legacy`) keep their lattice and their RP-b1 reply consults unchanged as their declared baseline? | **Yes.** Their initiative is a Δt rate that needs exposure; with no lattice they would never take initiative. Keeping them byte-identical follows Q-MC-3 and keeps every golden still. Their lattice period is named in every report as a baseline input |
| Q-MT2-2 | Keep the 30/60/120 rhythm sweep available as an explicit arm setting (`think_every_minutes`), with 0 the default? | **Yes.** v2 measured it; a frozen experiment that used 60 states it explicitly |
| Q-MT2-3 | Make `drive`'s company acts in MT-2 gatherings and walking to company places only, leaving replies and starting conversations to MC-2? | **Yes.** Conversation content needs MC-1's facts and FR-1's Wordings; gatherings give the closed-form interval check now |
| Q-MT2-4 | Add `open` to `economy`'s `shop-stock` entries (the sign) so that `drive` can tell closed from sold out, satisfying N1-I7 by construction? | **Yes.** The sign is what N1-I6 already intends a passer-by to see; it adds no knowledge beyond today's empty list |
| Q-MT2-5 | MT-2 waits for RP-a for its run-loop commits (C4–C6), because exact invariance is impossible while hosts step walks? | **Yes.** Without RP-a the claim is false; C1–C3 and C7 proceed meanwhile |
| Q-MT2-6 | Leave `--step` (30 s observation steps for external lockstep seats) unchanged in MT-2? | **Yes.** A step without a trigger makes no model call; replacing it by fact + 1 steps is a separate measurement |
| Q-MT2-7 | Classify N4 as "duplication intended and labelled" (derived urges stay in `motives` with `form: derived`), rather than dropping them from disclosure? | **Yes.** `drive` must decide from the Observation (E-9); dropping them would force a second copy of the curve inside the Controller |
| Q-MT2-8 | N5: refuse `verify` sources only under `--strict-sources` and mark confirmatory arms INCONCLUSIVE by rule, rather than refusing every run? | **Yes.** Exploratory research may use labelled figures; confirmatory claims may not |

## 11. Ledger (live)

Implementation session: branch `impl/mt2-drive-occasions`,
base `origin/main @ cc136fb04` (2026-12-22). RP-a #845 open at start:
C1–C3 (without the `movement` and `conversation` providers) and C7 first; C4–C6 wait.

| Commit | Implementation | Validation | Review | Evidence |
| --- | --- | --- | --- | --- |
| C1 docs | [x] `docs/decisions/ARC-398.md` (decision, premises, proof, options, amendments, N2 debt; audit tables filled in C3); notes appended to ARC-341, ARC-383, ARC-392; `MODULE_SPEC.md` §3.1 (occasion-provider contract and the `occasions:` line), `motivation` (record `form`/`input`, provider, absent component), economy `shop-stock.open`, §5.1 (when a seat is consulted; `drive`); INDEX regenerated. `cognition/README.md` row deferred to C6 (the crate does not exist yet). `docs/reference/` regenerated in C6 | [x] `scripts/check_decision_ids.py` (299 ids, index current); `scripts/check_doc_headings.py` (no duplicates); terminology: "occasion" is a host term, no CORE_CONCEPTS term redefined | [x] doc/design agreement checked against §§2–3; no instant in any specified record; E-4/E-9 wording quoted from §23 | §11.1 |
| C2 motivation fixes | [x] F-MT2-2, F-MT2-3 (`next_occasion`), D7 skip-ahead, `FIELD_ROLES` (N3), `form`/`input` (N4), named tolerance (N1) | [x] `mineworld-motivation` tests, clippy; M-4, M-12, M-13, M-N3, M-skip, M-form | [x] no band value, threshold or MT-1 expectation changed; integers only | §11.2 |
| C3 channel, publishers | [x] the trait, the `occasions:` line, `WorldPack::occasion_providers`; providers in motivation, needs, economy, group-activity, sleep, and conversation (after CC-d, in its own commit on top of the reviewed head); `shop-stock.open`; the owner and act audits in ARC-398. **Open:** `movement` (RP-a) | [x] T-15 per provider, T-13 part 1, clippy; M-15, M-D and six more; nine for conversation. **Open:** T-17 | [x] each provider reads its own pack's state; no instant in any `discloses`; an old `shop-stock` record decodes as open | §11.2; ARC-398 |
| C4 run occasions | [ ] | [ ] | [ ] | |
| C5 server, LM, default | [ ] | [ ] | [ ] | |
| C6 drive | [x] `cognition/drive`, `pair-town`, reference; ways carry tags (F-MT2-36), `stay` (F-MT2-37) | [x] T-1 to T-6, T-10 to T-13, T-16, T-20; the town run, `evidence/mt-2/town-run.md` | [x] | §11.2, C6 addenda. F-MT2-43 to F-MT2-46 ruled and built; closed since: F-MT2-49 (`ARC-422`), but for what a refusal costs in regard; open: F-MT2-50 |
| C7 strict sources | [x] `sampled_sources`, `attributes check --strict-sources`, the run report's `sources` lines, the MODULE_SPEC rule; `docs/reference/cli.md` regenerated | [x] T-21 (`strict_sources.rs`, `run_report.rs`); M-verify, M-strict | [x] authored conventions never flagged; stated as a pre-registration rule; a world that samples nobody prints nothing | §11.2 |

### 11.1 Findings and bounded deviations (C1–C3, C7)

| ID | Previous assumption | Evidence | Consequence |
| --- | --- | --- | --- |
| F-MT2-8 | T-18: a region-scoped `while:` on a half-life applies by each Person's place | the SDK refuses `while:` on a region's parameter entries (`ARC-380`, `ARC-384`), and motivation's half-lives are looked up by the person alone. A plain region entry decoded and was silently inert | every per-person field is listed in `FIELD_ROLES`, so a region entry is refused at its line. T-18 asserts both refusals; N3's town-wide leak cannot be written |
| **F-MT2-9** | P5: `invite` changes the inviter's own `group-activity` record | the invitation is written on the invitee and disclosed to the invitee alone; `invite` stays offered. An inviting `drive` would invite again one second later, without end | **Ruled 2026-12-22 (operator): yes, and wait for the answer.** Design: the dated amendment of D-MT2-8 (four parts, margin 0 while waiting, a declared `kind`, a repeat stays accepted). A declined entry needs state, for the answer deletes the invitee's entry, so the inviter's record is a component and not a view of the invitees' |
| F-MT2-10 | the `schedule` provider `next_part_start` is needed | every agenda part starts with an `agenda-changed` fact at its instant | no provider; E-4's occasion 3 is occasion (b) |
| F-MT2-11 | `sleep` publishes only if availability moves | it does: available at the morning − `longest_minutes`, moved a day at − `shortest_minutes` | `sleep::next_offer_change`, on the occasions line |
| F-MT2-12 | `economy` changes only at shop hours | a haggling proposal lapses with no fact | `next_proposal_lapse`, a lower bound, since a listed pack answers for all it owns |
| F-MT2-13 | a parted pair talk again after a fact | the parted Process wakes and records nothing (`closing.rs`, `wake`) | published by `next_floor_change` |
| F-MT2-14 | an eating Person can be seen as engaged | no pack discloses the meal Process | C6: `drive` keeps no engagement for eating; a view of it would be an owner's change |
| F-MT2-15 | §3 D-MT2-4: `next_floor_change` is `until + 1` of a floor held by the Person or their partners | the floor clears at `until` itself (`floor.rs`; CC-d (ii) accepts a line at exactly `until`), and `speaking` and the `Busy` offer are shown to everybody in the place | `until`, for every speaker in the Person's place. A partners-only answer is late for an onlooker (mutant M-onlooker). An occasion per line heard is R-1's cost, unchanged: the line's own `spoke` is already one. An LM seat's own triggers decide whether it calls the model |
| **F-MT2-16** | P5: `end-conversation` changes the actor's own view from `t + 1` | since CC-d a wordless farewell by somebody mid-line is accepted, states nothing and leaves the offer standing until their line ends | none in MT-2, whose `drive` says no lines. **MC-2** must close it before `drive` talks (keep the act engaged while its own floor is held, or disclose the pending farewell to the leaver) |
| F-MT2-17 | D-MT2-3: CC-d's line end replaces `+ 1` in `occasion_instant` for a `spoke` fact | for a `Perceived` seat that would leave the view changed from `t + 1` with no consult until `until`, against P6 | C4: the line's end applies to `Addressed` seats only (`reply_instant` as merged); a `Perceived` seat keeps `fact.at + 1`, and the line's end reaches it as occasion (c) from this provider |
| F-MT2-18 | T-13: no serialised Observation holds a value equal to a channel instant | CC-d discloses `speaking { until }`, which is the floor's end | C6: T-13 excludes `speaking.until`, disclosed by its owner on purpose (D-CCd C1), and only that |
| **F-MT2-19** | P3: whoever sees a record change perceives a fact | where a world narrows a fact's audience, an onlooker sees the record change with no fact of theirs: `spoke` (`speaking`, the `Busy` offer), and, red team on #871, `group-activity`'s started, joined, left and ended (`participation`, `join`, `invite`'s availability), which `drive` reads | **Settled 2026-12-22, before C6:** the invariance claim is not stated for a world that narrows any of `group-activity`'s four membership facts below `place` (`ARC-398`, "Worlds the claim excludes", with the options not taken). No shipped world does. C6's cadence tests assert that their worlds narrow none. For `spoke` MC-2 decides, because `drive` reads neither `talk` nor `speaking` before it |
| **F-MT2-20** | D-MT2-4, T-17: `movement` publishes `next_reach_change`, over a piecewise-linear walk | RP-a strides every walker once a world second and states each stride as an `arrived` heard in the walker's place, so no reach or view changes without a fact. Somebody left behind hears no departure, but heard the stride a second earlier and is consulted at the instant the walker is gone | no provider (as F-MT2-10). T-17 is the evidence instead: `systems/movement/tests/reach_change.rs`, 300 seeded towns, every second, every observer, with a control that fails |
| **F-MT2-21** | D-MT2-6, P6: a seat owed a (b) at `t + 1` is not consulted at `t` by **any** kind of consult | with a stride a second, everybody watching a walker is owed a (b) at every second, so nobody watching would ever be consulted | deferred: a consult only the lattice or the channel called for. Made: one an earlier fact owes, and the first. Their instants are functions of the fact log, so I-MT2-4 stands; T-10 as designed. ARC-398 item 3, P6 and MODULE_SPEC §5.1 amended. **For the red team** |
| F-MT2-22 | D-MT2-6: a `Perceived` seat's scheduled band runs at the window's start | an act not offered at `P` would be lost, where a legacy seat tries again at each lattice instant in the window | the band runs at `P` and at every later consult of the seat; between two occasions nothing new is offered, so the lattice still changes no fact |
| F-MT2-23 | D-MT2-6: the channel is recomputed "after each consult of a `Perceived` seat" | a lattice consult would then move the horizon answers (`after` + 48 h) with the cadence | recomputed after facts were recorded, and for one seat after its own (c) came due |
| F-MT2-24 | D-MT2-6: on resume (c) is recomputed "from the world at `start − 1`" | a save resumes at its head only; the state before the head's instant is gone | recomputed from the head's state, asked after `start − 1` for the seats still to be consulted at `start`. A change the facts of that instant made cannot be mistaken for one: its Person perceived them, so F-MT2-21 defers that consult in either run |
| F-MT2-25 | F-MT2-10: `schedule` needs no provider | true of a `Perceived` seat, which hears `agenda-changed`; an external lockstep seat is shown its Person at steps only, and D-MT2-7 promises its `agenda` trigger at the part's start | `schedule` publishes `next_part_start` after all (the end of the Agenda in force, exact; `systems/schedule/tests/occasion.rs`). A `Perceived` seat gains nothing and loses nothing: the fact at that instant defers the consult to `t + 1` |
| F-MT2-26 | D-MT2-7: the server pushes an observation frame to a session at a channel instant | the server already sends every session a fresh Observation at every sweep, once a tick | no code: the changed state is shown at the next tick, and no exactness is claimed for the server. `runtime/advance/town.rs`, named by the scope, is a test stub; the hosted seats' (c) lives in `hosted.rs`, `seats.rs` and `runtime.rs` |
| **F-MT2-27** | I-MT2-1's second clause: a world whose LM seats set `think_every_minutes` encodes the base's facts byte for byte | D-MT2-7's extra steps move an LM seat's `feeling`, `agenda` and line triggers up to 30 s earlier, whatever the rhythm, so its facts move too | D-MT2-7 is implemented; the clause cannot hold with it. The first clause (no `drive` seat, no lockstep seat) is untouched. **Settled 2026-12-23 (coordinator), with F-MT2-40:** the extra steps stay, for people answer when the other stops talking |
| F-MT2-28 | T-20: the run report states `think_every_minutes` | `run` does not know it: the cognition process reads its own configuration and `ready` carries cursors only | **Settled 2026-12-23 (coordinator):** it stays in the cognition process's own log; no field on `ready`. T-20 amended |
| F-MT2-29 | D-MT2-7: configs that relied on the rhythm state 60 | no World Pack, example or gate fixture runs on it. LDL's acceptance session does | `test_lockstep_daily_life.py` states `think_every_minutes = 60`. LDL's finished gate script (`evidence/lm-daily-life/session.sh`) and archived session configs are records and are not edited: a rerun must add the line |
| F-MT2-30 | D-MT2-6, resume: "an answer that comes due at the resumed instant is owed" | killed before anything moved the clock off the world's first instant, a resumed run took what holds from that instant on (shops opening at the 07:00 a world begins) for a change that came due there, and consulted every seat at once | nothing comes due at genesis (`Occasions::settle`). Found by T-2's kill at the first consult; mutant M-genesis |
| F-MT2-31 | N5 (red team on #871, B2) | `attributes lock` without a value pins the drawn value as `locked`, which `--strict-sources` and the report passed over | a `locked` entry under an unverified distribution counts, worded "pinned, provenance unknown", and is refused under strict; `ruled` and `authored` are exempt. Mutants M-pinned, M-pinread |
| F-MT2-32 | D-MT2-8: `food: [eat, { buy: { nourishes: true } }, …]` | a carton of milk nourishes and is drunk, not eaten: `buy` would take it, `eat` never would, and the Person would buy again | `drink` stands after `eat` in the default list, and both take only a kind that nourishes the Person |
| F-MT2-33 | D-MT2-8: sleep is an engaged act that a stronger motive may end | a sleeper is offered `walk-to` and `eat` as available, and no list holds `wake`: a famished sleeper would walk while asleep | a sleeper decides nothing; the alarm or the body wakes them. Test `a_sleeper_decides_nothing` |
| F-MT2-34 | D-MT2-6, resume (found by `drive_cadence` on `pair-town`) | a run stopped at the second its people woke asked `needs` about the second before, when the state did not exist: a panic in a debug build, a clamped answer in a release build | `Occasions::settle` does not ask for a seat that was told a fact at that second: the latency puts its consult off anyway |
| F-MT2-35 | I-MT2-8: a walk into a shop that closes on the way | the offer has no act that ends a walk, so the Person would enter it closed | with nothing else chosen, `drive` asks `move` to where it stands, which ends the walk. Test `a_walk_into_a_shop_that_has_closed_is_stopped` |
| F-MT2-36 | D-MT2-8: the `tags` filter reads a destination's disclosed tags | only places one doorway away disclose theirs; `ways` carries none by contract (`MODULE_SPEC`, `ARC-363` item 3) | **Ruled 2026-12-22 (operator): yes, for everybody.** `ways` carries each place's tags for every Controller, and no occupants, stock or name (`ARC-281`, `ARC-363`, MODULE_SPEC). Tests: `systems/movement/tests/ways.rs`, `cognition/drive/tests/door.rs`, the SDK's, the LM controller's and the agent adapter's |
| F-MT2-37 | D-MT2-8: `people: present` | who is in another place is never disclosed, and the current place is never a destination: the filter never matches | **Ruled 2026-12-22 (operator): go to an open café or the park and stay** until somebody comes, a stronger need arises or it closes. `stay: true`; D-MT2-8's second amendment |
| F-MT2-38 | T-13: no serialised Observation holds a value equal to a channel instant | the morning a `sleep-until` offer names, and the sleeper's own `alarm` after accepting it, are 07:00, which is also when pair-town's café opens and `economy` names. `sleep`'s part of the channel names only when that offer changes | T-13 exempts those two values, besides `speaking.until` (F-MT2-18). Mutant M-ahead (a real channel instant in the `motives` record) is still caught |
| **F-MT2-39** | D-MT2-6, resume: what came due at the resumed instant is asked of the save's state | the instant's own events may have removed it: a line's end takes the `speaking` record away and states no fact. A run stopped at that second lost the consult, for in-process and lockstep seats alike (I-MT2-6); a lockstep seat was refused as `SeatStateUnavailable` | `mineworld_persistence::world_before` (new, read-only, additive) rebuilds the world as it stood a second earlier from the newest snapshot before it, and `Occasions::settle` asks that one. It also replaces F-MT2-34's guard. Cost: one more partial re-execution at a resume, only when a seat listens to the channel. Tests: `a_run_killed_as_a_line_ends_still_consults_who_was_waiting`, `the_world_before_an_instant_is_the_twin_that_never_reached_it`; mutants M-9, M-after, M-before, M-clock |
| **F-MT2-40** | F-MT2-15, F-MT2-27: an LM seat's own triggers decide whether it calls the model at an extra step | they fire on a line that has ended, so two LM seats answer at each line's end instead of at the next 30 s step. Scripted Market Town pair, one world day, consults other than the rhythm's: fixed thank-yous 81 (RP-a: 140), farewells 65 (RP-a: 108). The unbudgeted, never-repeating loop: 454 in 0.3 world hours when the test's 600 s ran out (RP-a: 743 in 6.2), so `test_a_wording_varied_loop_…` fails | **Settled 2026-12-23 (coordinator): kept.** People answer when the other person stops talking. **Every paid run sets `consult_minutes` and a call budget.** The test's first lane has a 20-minute budget instead of none, so that it ends; its claim (the loop itself outlasts 11 minutes, and `consult_minutes = 11` bounds it) is unchanged |
| F-MT2-41 | C7: the rhythm is off by default | `test_daily_seat.py` relied on the old default and failed on the pushed head `9e53a0c2e` too | the test asks for 60; no assertion changed. The farewell test counts a goodbye dropped from the hold (`dropped_held`) with one suppressed on arrival: a seat stepped at a line's end is holding it when the pair parts |
| F-MT2-42 | T-3: frequency follows from `ei` alone | group-activity ends an activity after `activity_length` (3 600 s) if nobody left before. Two reserved people part by themselves after 46 min; everybody else is parted by the hour | the reference models the rule. How often people meet still follows from `ei`; how long, only for the reserved. Two rules were missing from the first reference table and were found by the run: this one, and that each stride is a perceived fact, so a walker is asked in the second they arrive |
| **F-MT2-43** | D-MT2-8: ties are broken by a hash with no instant in it; an unanswered invitation is forgotten when it lapses | a person asks the same person again every 30 min: 59 times in three days in one run, with willing people beside them (`evidence/mt-2/town-run.md`) | **Ruled 2026-12-23 (operator): they may decline.** Built: D-MT2-8, third amendment, 1 and 2 |
| **F-MT2-44** | D-MT2-8: `invite` when the other is free in the same place | an invitation reaches 3 m, and no entry walks up to somebody | **Ruled 2026-12-23 (operator): walk up, then decide.** Built: `approach`, after `invite` in the list, for whoever is in reach is asked first |
| **F-MT2-45** | D-MT2-8: sleep is `walk-to` home, then `sleep-until` | a person with no home never sleeps | **Ruled 2026-12-23 (operator): where they are, when the need is extreme.** PS-1's overcome by sleep does it; no code in `drive` |
| **F-MT2-46** | D-MT2-8: `sleep: [sleep-until, walk-to home]` | under three-process sleep, people walked between home and the café or the park for up to an hour after waking (14 round trips in one run of the first town run, unnoticed then) | corrected: `stay: true` on that walk (third amendment, 7) |
| **F-MT2-47** | T-13: no serialised Observation holds a value equal to a channel instant | an invitation states its own end; the channel names the second after it. With refusals, a person sends two invitations a second apart, and the two coincide (115744 and 115745 in pair-town) | the test exempts an invitation's `until` for its sender and holder, as it does `speaking.until`; this loosens it. Any other field is still compared |
| **F-MT2-48** | T-3's reference: who is asked first in one second | it asked Ivy before Ed; the roster is sorted by name (`WorldPack::seats`), and `ARC-392` asks in roster order | the generator corrected from the rule; 9 of its rows move by one second, all refusals |
| **F-MT2-49** | the ruling on F-MT2-43: whoever does not want company says no | 84 to 86 % of `drive`'s invitations are declined, each taking 30 from the inviter's regard, and one person asks up to ten others within minutes (`evidence/mt-2/town-run.md`) | measured, no cap added (coordinator, 2026-12-24). The refusals themselves: closed by `ARC-422` (item 45a), somebody content can say yes. Still open: whether a refusal should cost that much regard; `drive` does not read regard |
| F-MT2-50 | D-MT2-8: ties between foods are broken by a hash | one person bought almost only apples and walked to the store all day | repaired: the more filling food is taken (`ARC-426`, `pr-filling-food.md`) |
| F-MT2-51 | D-MT2-4: a host reads `occasions` and `lattice` from the seat's model | main's `LeavesOwnWill` (`ARC-407`) wraps every fallback and did not have them; both are required of a `SeatModel`, so the merge would not compile | the wrapper passes on both; a unit test, and `drive_cadence` runs `drive` as a fallback against `drive` itself |
| D-1 | T-15: 200 seeded states | the providers' instants are few and hand-computable, so each test walks two or three days (or the whole life of the offer), asks at **every** sample, and compares with instants computed by hand (`mineworld_test_support::occasions::check`: every second first, then every minute, and the last second before) | stronger: exactness is asserted from every sampled instant. The checker has its own negative controls |
| D-2 | needs' T-15 in `systems/needs/tests` | needs' integration tests live in consumption's (`consumption/Cargo.toml` says why) | `systems/consumption/tests/needs_occasion.rs` |
| D-3 | the run report names each sampled attribute's status | a sampled world has dozens | counts by status, and one line per unverified source; nothing for a world that samples nobody, so bundled worlds' summaries do not move |
| D-4 | `shop-stock.open` moves recorded observation fixtures | the fixtures are recorded by hand and read, never compared with a live run; an old record decodes as `open: true` | not re-recorded here |

### 11.2 Validation and mutants (2026-12-22, Darwin/arm64, base `cc136fb04`, through the slot wrapper)

| Package or test | Result |
| --- | --- |
| `mineworld-motivation`, `-presence` (27), `-needs` (22), `-economy` (72), `-group-activity` (19), `-sleep` (43), `-installed-systems` (8), `-sdk` (35), `-worldpack` (158), `-test-support` (22), `-attributes-model` (71) | PASS |
| `mineworld-consumption` | PASS (needs' T-15 lives here; two first-draft expectations of that new test were wrong by hand and were recomputed, and only that test target was rerun) |
| `mineworld-cli`: `run_report`, `attributes_resolve`, `attributes_builtin`, `attributes_labels`, `traits_mbti_only`, `ac5_takeover`, `shop_hours`, `cadence_invariance`, `run_restart`, `reference` | PASS |
| `mineworld-cli --test decisions` | FAIL, one of 7: `with_no_decision_list_run_prints_what_the_base_printed`. **Pre-existing:** the base prints the same fingerprint `f06956420fd73c2b` against the golden's `cf0f0e0aca891d4e`; every count agrees. This branch moves nothing there |
| `mineworld-cli --test price_reporter` | FAIL, one of 5: `clerk_publishes_and_keepers_follow`. **Pre-existing:** the same assertion (one refused publish, expected none) fails on the base |
| `cargo clippy --all-targets -D warnings` on the 13 changed packages | PASS |
| `needs_rows_parity` | NOT RUN (ignored: it needs Godot) |
| Full workspace, GitHub CI | NOT RUN locally (R-LOAD-1); CI does not gate |

| Mutant | Planted | Caught by |
| --- | --- | --- |
| M-4 | `next_band_change` one second late | `the_band_change_instant_is_exact` |
| M-12 | no change in the horizon answered "never" | `nothing_within_the_horizon_answers_the_horizon` |
| M-13 | an absent balance answers `None` | `a_person_without_a_balance_still_has_food_and_sleep_changes` |
| M-N3 | the half-life left out of the scoped fields | `a_region_scoped_provision_on_a_half_life_is_refused_at_load` |
| M-skip, M-kss | the KSS bound a twelfth of itself | motivation `the_band_change_instant_is_exact`; needs `awake_every_three_process_answer_is_a_word_changing` |
| M-form | food labelled `owned` | `every_person_in_a_needs_world_has_food_and_sleep` |
| M-15 | shop hours one second late | `a_shops_daytime_hours_are_exact_for_everybody` and one more |
| M-lapse | only the buyer's own proposals counted | `a_full_sellers_first_lapse_…`, `a_proposals_lapse_is_exact_…` |
| M-invite | an invitation's lapse one second late | `each_invitation_a_person_holds_…` |
| M-morning | the morning's move forgotten | `awake_the_offer_changes_at_17_00_and_06_45` and one more |
| M-felt | needs' word one second late | four needs tests |
| M-D | a Controller crate names `next_band_change` | `no_controller_client_sdk_or_protocol_names_the_channel` |
| M-list | a provider listed twice | `every_type_on_the_occasions_line_…` |
| M-verify | the distribution's own mark ignored | `a_marked_distribution_is_unverified_…` |
| M-strict | the flag ignored | `strict_sources_refuses_…` |

16 of 16 caught. The rest of §4.1 belongs to C4–C6.

**Addendum: `conversation`'s provider, on `origin/main @ e2a54383c` (CC-d) merged into the reviewed head `9e53a0c2e`.**

| Package or test | Result |
| --- | --- |
| `mineworld-conversation` (56, six of them T-15), `-installed-systems` (8), `-sleep` (46) | PASS |
| `mineworld-worldpack` (158) | FAIL, one: `social_cafe::a_person_at_the_counter_can_talk_to_alice`. **Pre-existing on main:** the same assertion fails at `e2a54383c` (`Busy`, expected `TooFarAway`). The test says two lines at one instant, and since CC-d the first still holds the floor. Not fixed here |
| `mineworld-cli`: `decisions`, `price_reporter`, `reference`, `cadence_invariance`, `reply_consults`, `run_report`, `shop_hours` | PASS (one `shop_hours` test is ignored). The two that failed at the milestone pass on the merged tree |
| `cargo clippy --all-targets -D warnings` on conversation and installed-systems | PASS |
| Other CLI tests, full workspace, GitHub CI | NOT RUN |

| Mutant | Planted |
| --- | --- |
| M-floor | a line's end one second late |
| M-onlooker | only lines by or to the Person |
| M-anywhere | lines said in other places too |
| M-parted | a parting's end left out |
| M-absent | a parted partner elsewhere counted |
| M-lift | the gap alone, a line still being said ignored |
| M-gap | the gap one second late |
| M-forgot | a forgotten line one second late |
| M-history | forgetting left out |

Nine of nine caught by `systems/conversation/tests/occasion.rs`. M-absent survived the first draft, whose walk stopped
before the needless answer at 401; the test now asks for the answer directly.

The results above the addendum are for the final tree of the milestone; C2 and C3 were not built as separate commits.

**Addendum: C4 and C6 (2026-12-23, on RP-a `4c7ff6cfb` merged, not pushed).** T-2, T-10, T-12 and T-13 part 2 are in
`tools/cli/src/run/drive_tests.rs` and T-20 in `tools/cli/tests/drive_cadence.rs`, not in the files §4 names: the first
four need a run that stops at any second and a watched model and channel, which only the crate's own harness has.

| Package or test | Result |
| --- | --- |
| `mineworld-drive` (20), `mineworld-group-activity` (20) | PASS |
| `mineworld-cli` bin tests `run::` (12); `drive_cadence` (3); `cargo clippy --all-targets -D warnings` on `mineworld-cli` | PASS |
| `mineworld-cli`: `reference`, `reply_consults`, `price_reporter`, `run_restart`, `motivated_town`, `run_report` | PASS |
| `mineworld-cli`: `shop_hours` (3 of 4), `lockstep_run` (3 of 13) | PASS; the rest are `#[ignore]`d and were not run |
| `mineworld-cli --test interaction_runs` | FAIL, one of 3: `a_longer_gap_and_a_shorter_lifetime_change_the_world_as_configured` (1 116 acceptances with and without a 60 s lifetime). **Pre-existing on main:** the same assertion fails at `e2a54383c` (1 091 and 1 091) and at RP-a `4c7ff6cfb` (1 116 and 1 116, this branch's counts) |
| `mineworld-cli --test decisions` | FAIL, one of 7, expected: the 11 new `occasions` lines; the golden is re-recorded after #845 |

| Mutant | Planted | Caught by |
| --- | --- | --- |
| M-1, M-2, M-6, M-7, M-14, M-17, M-wait, M-asked, M-asleep, M-stop, M-feeds | `drive`'s choice, view and doors | `cognition/drive/tests` |
| M-lapsed, M-declined, M-leak | a lapsed invitation shown; a decline not shown; anybody shown another's | `an_inviter_sees_their_own_invitations_until_they_lapse` |
| M-ahead (M-11's Observation half) | a channel instant in the `motives` record | T-13 part 2 |
| M-16 | an inviter not shown their own invitations | T-12, T-10, T-13 part 2 |
| M-3 | no perception latency | T-10 and three more |
| M-genesis, M-told, M-elapsed, M-5 | the occasion loop | the `run::` tests |
| M-after | the resumed state asked instead of the one before it | `a_run_killed_as_a_line_ends_…`, T-2 |
| M-before, M-clock | the world rebuilt one input too far; its clock left behind | `the_world_before_an_instant_…` |
| M-8 | `rule` given `Perceived` occasions | `reply_consults` |
| M-10 | the rhythm's default back at 60 | `test_a_rhythm_of_zero_is_the_default_…` |
| M-9 | what is due at the resumed instant forgotten | `a_run_killed_between_two_seats_of_one_channel_instant_consults_the_second` |
| M-first | a first consult put off | `only_a_consult_no_fact_and_no_beginning_owes_is_put_off` |

M-9 and M-first survived until those two tests were written. M-inviter, which dropped only the subject check, is
equivalent: `presence` drops a record that is not about the subject. M-leak replaces it.

| Suite, 2026-12-23 | Result |
| --- | --- |
| `mineworld-persistence` (37); 16 of 17 further packages: motivation, needs, consumption, economy, sleep, schedule, movement, presence, installed-systems, decision, rule-controller, motivated, attributes-model, sdk, worldpack, server | PASS |
| `mineworld-conversation --test conversation_and_presence` | FAIL, one of 14, **from RP-a**: `each_pack_writes_its_own_state_and_reads_the_others` passes at `e2a54383c` and fails at `4c7ff6cfb` |
| `clients/agent` (376, 1 skipped); T-14 | PASS |
| `cognition/lm-controller`, before F-MT2-39 to F-MT2-41 | 1123 passed, 12 failed. Two were F-MT2-41's. Three, `test_lockstep_closings`, fail on this branch only: F-MT2-39, F-MT2-40, F-MT2-41 |
| the other seven | FAIL, **not from MT-2**: `test_controller_server` (a, c; b fails now and then), `_unconfirmed_leave`, `_supervised_process` and `_lockstep_daily_life` fail at `e2a54383c` too; `_controller_resilience` and `_lockstep_run` fail at RP-a `4c7ff6cfb` and pass at `e2a54383c` |
| `client_2d_interact_stub` (6, Godot 4.7.2) | PASS |
| The channel's cost (D-MT2-6: lattice off at most 1.5 × lattice every 900 s) | PASS: pair-town, 10 days, seed 1, three runs each: 0.33 to 0.35 s of processor time off, 0.48 to 0.50 s on |

**Addendum: C6, second part (2026-12-23, `6f576bf3d` to `c1005e6f5`, not pushed).** F-MT2-36, F-MT2-37, T-3, T-16 and the
town runs ([`evidence/mt-2/town-run.md`](evidence/mt-2/town-run.md)).

| Package or test | Result |
| --- | --- |
| `mineworld-movement`, `-drive`, `-rule-controller` (111), `-motivated` (69); clippy on movement, drive and `mineworld-cli` | PASS |
| `mineworld-cli`: `run::drive_tests` (5, T-3 with them), `shop_hours` (4, T-16 with them; 1 ignored), `drive_cadence` (3), `reference` (9), `client_2d_interact_stub` (6, Godot) | PASS |
| `clients/agent` | 373 of 377 passed at `aaf0456ba`. Four live tests failed **because of this PR**: `me.places` took the room of the `walk-to` offer in a full view. Fixed in `c1005e6f5`, with a regression test; those four and the view tests (54) pass there. The whole suite was not run again |
| `sdk/python` without `test_real_resume.py` | FAIL, one of 169: `test_real_server::test_two_seats_hold_one_conversation_…` speaks to somebody who is still speaking (`busy`). It fails in the RP-a lane too |
| `sdk/python/tests/test_real_resume.py` | INCONCLUSIVE: hung at its first test and was stopped after ten minutes. The RP-a lane's run stopped at the same test |
| `cognition/lm-controller` | 1127 passed, 7 failed, 2 errors. The seven are the ones listed above. The shortened loop test passes |
| the two errors: `test_milestone_d_100_days.py` | FAIL every time, **origin not established**. Alice's answer is refused as `not_offered`, apparently while the visitor's line is still being said (`ARC-393`). The same with the old `situation.py`, so not the tags in the prompt. Not compared with main |

| Mutant | Planted | Caught by |
| --- | --- | --- |
| M-kind, M-who | a way without tags; a way that counts who is there | `systems/movement/tests/ways.rs` |
| M-near, M-leave, M-closed | far tags ignored; `stay` ignored; staying in a closed café | `cognition/drive/tests` |
| M-late | the band's change one second late | T-3 |
| M-7, M-14, M-15 again | as in §4.1 | package tests, which run first; T-3 and T-16 were not shown to catch them |

**Addendum, 2026-12-24: after the merge of main.** main was merged at `dc0273b48`, then at `b72b5cb42` (#902). By the
coordinator's decision the open checks are left to GitHub CI on Linux and are **not run** locally.

| Check | Result |
| --- | --- |
| at `dd735ba16` or its code (before #902): `cargo check --workspace --all-targets --locked`; `mineworld-drive`, `-decision`, `-server`; `run::drive_tests` with T-3 and T-13; `drive_cadence`; `shop_hours`; `ruff`, `pyright` | PASS |
| `decisions` | 6 of 7 PASS at `0e1e0da09`; the seventh, the golden, was re-recorded and NOT RUN since. The file differs from main's at `b72b5cb42` by eleven new `occasions` lines and nothing else, and #902 did not change main's |
| Python tests that start no server: `clients/agent` 329, `sdk/python` 164 | PASS |
| the same, `cognition/lm-controller` | 1010 passed, 1 FAILED **because of this PR**: `test_scheduled_seat::test_an_action_answered_before_a_handback_does_not_blind_the_rejoined_seat` (from #893) relied on the thinking rhythm that is now off by default. It declares the rhythm since `769db6d95`; its file passes, 7 of 7, and fails again when its bug is put back. The whole suite was not run again |
| anything on the head with #902 in it | NOT RUN locally |
| the other packages that `scripts/ci_impact.py` selects (it selects the full suite), the other CLI tests, clippy, the Python tests that need a server, `test_milestone_d_100_days`, `test_real_resume`, Godot, removability | NOT RUN, left to CI |
| 20 mutants on the rulings of 2026-12-23 and on `LeavesOwnWill` | NOT RUN yet; they wait for the slot |
| AC-MT2-9, the Haiku session | OPEN, NOT RUN. Coordinator, 2026-12-26: US$0.10 probably does not pay for a whole day with today's settings (US$0.15 to 0.28 in three earlier sessions), and the frozen limit stays. Three points (thoughts from feelings and agenda at their instants, none from a clock, no budget hit caused by them) are read from the smoke run of the paid arms (#891, seed 900). That run has another seed and no `drive` seat, so the criterion stays open for that part |

**Red team on #871 at `763cba136` (2026-12-24): PASS on the code.** Recorded from it:

- L1, to F-MT2-49: the largest cause of the refusals is that `act_from` for company is also the threshold for accepting.
  The first follow-up separates the two as declared data.
- L2: who changes without choosing `drive` is listed in the PR description (old saves of worlds with `group-activity`, LM
  seats, outside agents, the 2D client).
- L3, **for FN-1**: `systems/needs/src/occasion.rs` finds hunger's next change by bisection, which is right only while hunger
  just rises. FN-1's branch does not have this file, so its merge will conflict in `motivation/src/next_change.rs` only, and
  this one would stay wrong without a conflict (a change told too late).

**The two errors of `test_milestone_d_100_days`: cause found, not MT-2's.** The test's scripted model read only the prompt
line `I can talk to:`. Since CC-d (`e2a54383c`, `ARC-393`) somebody who has just begun to speak is named in `When that line
ends I can talk to:`, so the model answered nobody and the shared setup of both tests failed. It happens on unmodified
`e2a54383c` too (`pr-conversation-closings.md` §15.6). #859 (`3402ec52d`) taught the model the second line. The revisions
that failed here (`aaf0456ba`, `c1005e6f5`) had `e2a54383c` and lacked #859; `763cba136` has both. CI run 51614046858 shows
whether that is all.

**Addendum, 2026-12-24: CI on `763cba136` was red because of this PR** (run 51614046858, cancelled by the coordinator).

| Red | Cause | Fix |
| --- | --- | --- |
| `fast`, `removability-shard (3d, 1/6)` | the merge of #902 was clean for Git and did not compile: its new test uses `reply_instant`, here `occasion_instant`. It was pushed without a workspace check | the test uses the new name. After every merge, `cargo check --workspace --all-targets` comes first |
| `python 1/4` on three systems | `pyright`: private imports in `test_occasion_push.py`. The addendum above lists `pyright` as PASS; that was wrong for this file | the imports are marked like the other tests' |
| would have followed: `sleep_until`, `posture_life`, `lakeside_bodies` | they compare whole run summaries, which gained `occasions` lines | re-recorded; only `occasions` lines were added (11; 10, 11, 11; 10) |

Validated at `872935878` (main `fb1660030`, #900): workspace check; clippy with all features; `mineworld-rule-controller` 115;
`mineworld-drive` 38; `decisions` 7; `sleep_until` 2; `posture_life` 7; `lakeside_bodies` 4; `test_lockstep_closings` and
`test_occasion_push` on the built binary, 5; `pyright`, `ruff` and the Python tests without a server (1011, 329, 164): PASS.
main `a66b44637` (#910) was merged after that, at `f87726fb0`: `pyright`, `ruff` and the Python tests without a server
(1115, 329, 164) PASS; a Rust build of that tree is NOT RUN locally and left to CI.

**Mutants.** 16 of the first 17 were caught. `N-pursue` (walking up to somebody does not count as something a Person is
doing) survived; `walking_up_to_somebody_is_kept_until_another_motive_is_a_band_stronger` was added for it. On `3b90cccb0` it
and the remaining three, `N-town`, `M-ahead` and `N-wrap`, are caught as well: 20 of 20.

**The committed saves of `visitor-in-flats`** held `group-activity` 3, so this PR made them unreadable. Both are recorded
again (`SOURCE.md` there). Their reader, `client_3d_undrawn`, is `#[ignore]`d and in no CI job; run by hand on the new files,
3 of 3 PASS.

**`drive` seed 1 on `763cba136`:** the same 8 829 facts, byte for byte, as the run of `15706239f` in `town-run.md`.

**Addendum, 2026-12-24: CI on `55c00b482` was red because of this PR** (run 51628774869).

| Red | Cause | Fix |
| --- | --- | --- |
| `python 3/4`: `test_inspect_claims_run` (#910) | an LM person is asked more often, so Bob repeats the rumour 84 times. In 83 the report says `told`; in one his prompt held only his own earlier line, and it says `own`. The origin is Alice's first line in all 84 | the first repeat must be `told`, later ones `told` or `own`; the origin is still Alice's every time |
| `python 4/4`: `lockstep_run`, 2 of 11 | they pinned 5 760 steps and 96 handbacks: a step each 30 s and no other. D-MT2-7 adds steps where the Person's state changes with time: 5 929 (169 more) and 2 913 (33 more, so 98 handbacks) | every stride instant is still required, none missing and none twice, and at least one more; the printed totals must equal what the child received |
| `removability-shard (lm, 4/6)`: `decision_models` | `drive` in Social Café, which has no `motivation`, does almost nothing: 579 facts in ten days, under the floor of 1 000 (with `motivation`, 2 317) | the test's own copy of the café enables `motivation`, for every model; the floor is unchanged |
| the same shard: `social_composition`; `inspect` would have followed | `group-activity v3` in the expected composition | v4 |

The `lockstep_run` tests were listed above as `#[ignore]`d and not run; reading them did not show the failure, running them
does.

Ten jobs of that run were red when it was replaced, and all ten had one of these causes.

Validated locally on the tree of this commit: `cargo check --workspace --all-targets`; clippy for `mineworld-cli` with all
features; `decision_models` 1, `inspect` 4, `social_composition` 6; and every `cargo test` command of the `python` layer:
`lockstep_run` 11, `worded_parity` 1, `milestone_d` 1, `correction_memory` 1 and 3, `price_reporter_lm` 2;
`test_inspect_claims_run`; `client_3d_undrawn` 3: PASS.

**`20e4edee0`:** `test (4/6)` was red although its 310 tests passed: `drive_as_a_fallback_is_asked_when_drive_itself_would_be`
left its scratch folder behind. Fixed in `28f7240c7`; `check_scratch.py left` then finds nothing under `target/tmp`.

**Merge with main `cc3605f50` (#914, #924, #925, #942), 2026-12-24.** Git merged it cleanly, and the Python did not run: #924
renamed `_component` and `_whole` of `controller/situation.py` to `component` and `whole`, which `_invited` still called by
their old names. Both callers are fixed; the functions are otherwise unchanged. Where the changes meet in meaning:

- `received` (#924, off by default) is offered last in a step, after `feeling` and the agenda part, and joins them, so the
  steps D-MT2-7 adds only let a gain be noticed sooner.
- A gain that no model answered only joins the next thought. With the rhythm off by default there is no hourly thought to
  join, so it waits for the next feeling, agenda part or line. #924's own tests run with `think_every_minutes = 0`.
- The two-part answer (#921, off by default) takes its account of the world from the same `told()` as the one-part answer, so
  it shows the open invitations too.
- #925 changes only the checks of the memory scale gate.

Validated on this tree: `ruff` and `pyright`; every test file of `cognition/lm-controller` that starts no server (100 of 144
files, 1 293 passed, 5 skipped); `sdk/python` 173; `cargo check --workspace --all-targets`: PASS. The merge changes no Rust
but two client tests, so the Rust evidence on `3b90cccb0` stands.
