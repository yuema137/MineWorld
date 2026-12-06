# Nightlife — shop hours (PR N1) and single-player sleep-until advance (PR N2)

## DESIGN FROZEN — 2026-11-27 (operator approved every recommendation, Q-L1 … Q-L5, Q-L4 option A)

```text
Design revision:        revision 2 (2026-11-27): revision 1 + bounded corrections from the red-team pre-freeze
                        review (_reviews/design-nightlife.md, F1–F14; disposition in §10). No approved decision changed.
Approved by / evidence: the operator, 2026-11-27, relayed by the primary coordinator: "同意三个都按推荐冻结"
                        ("agree: freeze all three as recommended" — covering #535, #536 and this design, #537)
Implementation base:    origin/main 8c971f0f7b469f05d1bf6f21fc933501eb22c404 (seams re-checked: only
                        clients/3d-spike/scripts/slice/slice_probe*.gd changed since the 7718d952 audit — not a seam)
Start condition (N1):   met now — N1-C1 and N1-C2 start on main; N1-C3's packaged launcher night check (Gate2)
                        waits for prerequisite P1 (§1.3) and is otherwise recorded INCONCLUSIVE — prerequisite
Start condition (N2):   N1 merged; N2-C1 … N2-C3 then start on main; N2-C4 additionally waits for P1, P2 and P3 (§1.3)
Execution contract:     .structured-coding/plans/mvp0/pr-nightlife-contract.md (contracts N1 and N2)
Parent:                 operator-playable-mvp-20261123.md §§2–5 (requirements); overall.md
Supersedes as authority: the recovered Codex drafts listed in §1.5 (evidence only, not ledgers)
Lifecycle:              FROZEN (2026-11-27); N1 merged (#552); N2 PR #582 READY FOR OPERATOR REVIEW (2026-11-30, §12;
                        N1-C3 packaged night check: 2D PASS, 3D/Both deferred to the Q-LS7 gate)
```

## 0. Operator rulings (2026-11-27)

Each question below was answered **as recommended** by the operator on 2026-11-27; the "Recommendation" column is
now the ruling. Ruling IDs Q-L1 … Q-L5 are binding for N1 and N2.

| ID | Question | Recommendation |
| --- | --- | --- |
| **Q-L1** | Should shops have opening hours? Proposal: hours are optional data on each shop, owned by the `economy` System (never by a client); a world that writes no hours behaves exactly as today. Market Town gets café 05:30–22:00, corner store 06:00–23:00, station newsstand 06:00–18:00. Sales are unattended (no staff needs to be present). A closed shop refuses every way of buying, including a haggle agreed before closing. | **Yes.** |
| **Q-L2** | A new `sleep-until` action, owned by the `sleep` System: "sleep until 07:00 tomorrow", with the morning configurable per world (default 07:00). The server offers the exact target; clients never calculate it. It is a normal world rule available in every world — in a shared world it is simply an exact alarm. Only the *time advance* (Q-L3/Q-L4) is single-player. The existing `sleep { for }` is unchanged. | **Yes.** |
| **Q-L3** | In a single-player (`--solo`) world, after `sleep-until` succeeds the player may ask the host to run the night faster than real time: every resident, process and event in between is really simulated in order, and it stops at morning or at any earlier wake. If the game is killed during that, the save keeps exactly what was simulated, the operation is recorded as *interrupted*, it never resumes on its own, and we do not promise that residents' future decisions are bit-identical to an uninterrupted run. Shared worlds never jump time. | **Yes.** |
| **Q-L4** | What if another mind is attached — for example Alice driven by the local language model (dialogue lane, Q-D2), or a second human? Option A: the advance is refused with a named reason ("another controller is connected") and the player sleeps normally. Option B: for the duration of the advance those Persons are temporarily driven by their default rule controller, then handed back. | **A in N2** (smallest, deterministic, no change to seat ownership). B becomes its own follow-up PR (N3) after the dialogue lane freezes, if you want sleep advance in the LM profile. Note: with A, sleep advance is unavailable while LM-Alice is attached. |
| **Q-L5** | Delivery order and homes. Proposal: N1 (shop hours) ships in the first playable delivery; N2 (sleep-until + advance) right after. Homes stay the authored shared apartments; private residences and exclusive beds are deferred. | **Yes.** |

Rulings these answers amend, recorded explicitly so nothing is silently overridden:

- **step-35 Q-S35-9** ("no time skip in a shared world; recorded for single-player MVP-1"): the shared-world exclusion
  **stays**. The single-player half moves from MVP-1 into MVP-0 because the operator required it on 2026-11-23
  (`operator-playable-mvp-20261123.md` §5). N2-C1 adds a dated note to step-35 §6 and the Q-S35-9 row.
- **ARC-69 item 5** (fast-forward is single-player only; "`--solo` selects no code path … it only widens one
  permission"): **amended by Q-L3's ruling.** The operator approved a single-player-only advance, which is a new
  execution path (the exact-due loop) reachable only in a `--solo` world. N2-C2 writes an amending ARC record that
  states the new rule: "`--solo` widens two permissions — scales above 24, and the advance operation; the advance
  loop is reachable only through the second; world rules, authority and persistence remain one path." A dated note
  on ARC-69 links it. No rescale is used as an advance.
- **`clients/shared/HOST.md` §3.2** ("a solo world fast-forwarding in S21"): N2-C4 rewrites that reference to the
  N2 operation. **S21 QRT-7 "doze"** (mvp1, in planning) proposes a raised time scale during a ride; N2's operation
  is generic over its stop condition, so S21 may adopt it instead of a rescale when S21 is designed. No S21 edit now.

## 1. Requirement, scope and non-goals

### 1.1 Requirement (operator, 2026-11-23)

`operator-playable-mvp-20261123.md`: a night-time town with home/sleep/shop rhythm (§1); shop schedules and home
assignments are content or owning-system configuration, never kernel or client special cases (§1); acceptance item 7,
"observe a night-to-morning routine … business availability where supported", with night workers a content choice;
§5, single-player sleep advance that interleaves controller decisions, movement and scheduled events, with
deterministic persisted results for cancellation, earlier wake, failure and restart, and **no direct timestamp jump**.

### 1.2 In scope

- **N1** — optional economy-owned daily sales hours; one availability judgement for every Shop sale path; closed
  shops disclosed so controllers do not walk to them; Market Town authoring; bounded night/morning scenario.
- **N2** — sleep-owned `sleep-until { at }` with configured morning; a generic, authenticated, solo-only host
  *advance* operation that executes every due instant in order until a composition-registered stop condition holds;
  durable lifecycle with interrupted-on-restart; 2D and 3D client flow through the shared host module.

### 1.3 Prerequisites owned elsewhere (not N1/N2 scope)

- **P1 — launcher Market Town.** The launcher starts Market Town with its own save and matching depiction, and at
  least one non-Alice resident walks home, sleeps, wakes and commutes. On 8c971f0f this is still in the active
  client-stack recovery lane. Blocks N1-C3's packaged check and N2-C4.
- **P2 — launcher per-run admin token.** On main `tools/launch/src/children.rs` starts the server with
  `env_remove("MINEWORLD_ADMIN_TOKEN")` ("no admin surface is mounted"). The operator reconciliation (§2 "Time
  controls", §3; ARC-78 getrandom exception) assigns the private per-run token to the launcher lane. Blocks N2-C4.
- **P3 — launcher starts single-player worlds `--solo`.** Not done on main. Making the packaged single-player
  world `--solo` also unlocks scales above 24 (ARC-69 item 5); that product consequence is the launcher lane's to
  surface in its own design. Blocks N2-C4 only. N2 does not edit `tools/launch`.

Without P2/P3 the packaged clients show ordinary sleep with a named "advance unavailable" message (N2-C4 item 6);
nothing else in N1/N2 depends on them.

### 1.4 Non-goals

Private homes, residence assignment, exclusive or occupied beds, door locks, lights, eviction, weekdays/holidays,
staffed hours (a keeper's presence), external/LM seats during an advance (Q-L4 B), controller-trace parity across a
crash, any kernel change, any time-scale change used as an advance, any change to Social Café or Bodies Yard (they are
S35 Q-S35-7 removal witnesses; their saves are not migrated or relabelled).

### 1.5 Source drafts imported (read-only evidence)
`/Users/yuema137/mineworld-worktrees/_recovered-docs-20261127/recovered/tmp/`:
`mineworld-night-plan-20261123/.structured-coding/plans/mvp0/pr-nightlife-next-ready.md` (the plan this design
replaces), `mineworld-nightlife-design-20261123.md` (bounded audit), `mineworld-living-world-audit-20261123.md`.
Corrections against them are listed in §8.

## 2. Audit (7718d952; seam drift re-checked on 8c971f0f)

### 2.1 Base

Freeze base `8c971f0f`: `git diff --stat 7718d952 8c971f0f` over the seam paths below (plus `tools/launch`,
`cognition`) touches only `clients/3d-spike/scripts/slice/slice_probe*.gd`, not a seam. The drafts audited
`b457a94d`. `git diff --stat b457a94d 7718d952` over `systems/{sleep,economy,schedule}`, `server`,
`persistence`, `kernel`, `worlds/market-town`, `clients/shared`, `clients/2d/scripts`, `clients/3d-spike/scripts` and
`tools/cli/src` is **empty**: every source claim below was re-read on 7718d952.

### 2.2 Ownership and seams

| Seam (actual path) | Finding | Planned responsibility |
| --- | --- | --- |
| `systems/economy/src/section.rs::AuthoredShop` | `{ at, prices, keepers }`, `deny_unknown_fields`, schemars schema | N1 adds optional `hours`; refusals by name |
| `systems/economy/src/component.rs::Shop` | `{ operator, keepers, adjustments }`; `adjustments` uses `serde(default, skip_serializing_if)` — the precedent for an additive optional field | N1 adds `hours`, same precedent or an explicit schema bump (§3 N1-I4) |
| `systems/economy/src/event.rs::ShopOpened` | genesis fact, `SCHEMA_VERSION 2` | carries authored hours |
| `systems/economy/src/sale.rs` | `resolve_seller` (1–3), `judge_self_trade` (5), `judge_goods` (6–9), `judge_exchange` = 5+6–9, `judge_sale`, `settle_buy`, `buys` | closure judged inside `judge_exchange` |
| `systems/economy/src/haggle.rs::judge_proposal` (l. 133) | calls `judge_self_trade` and `judge_goods` **separately — not `judge_exchange`** | must call the closure judgement too (§8 C2) |
| `systems/economy/src/haggle.rs` l. 256, l. 548 | accepted-proposal settlement and the `accept-proposal` offer use `judge_exchange` | covered by the `judge_exchange` change |
| `systems/economy/src/component.rs::ShopStock` | `shop-stock`: every shop's place and kinds "asked and held ≥ 1" — "what a shop window or a sold-out sign tells a passer-by"; computed, never stored, schema 1 | a closed shop discloses `stocked: []` (§3 N1-I6) |
| `cognition/rule-controller/src/fetch.rs` | hungry band: step 7 walks to a shop that stocks food **or that `shop-stock` does not list**; steps 6/8 stop when no listed shop stocks food | unchanged code if closed shops are listed with nothing stocked; proven by scenario |
| `cognition/motivated/src/{considerations,options}.rs` | hunger raises `eat`/`drink`/`buy` offers (available only); place roles `Eat`/`Shop` by tag drive walks; reads no `shop-stock` | audit in N1-C3; correct only if the scenario shows walks to closed shops (§3 N1-I7) |
| `systems/schedule/src/time.rs::TimeOfDay` | strict `"HH:MM"`, seconds since midnight, `of(at) = at mod 86 400` | reused by economy as a **type-only** dependency. `ARC-28`'s precedent is for *event* types (economy → employment, happenings); reusing a *value* type extends it, stated in N1's ARC record. Fallback if review rejects it: restate `TimeOfDay` in economy as sleep restates `DAY` |
| `cognition/rule-controller/src/{paced,offered}.rs` | in ~20 % of consults the paced rule attempts a random **available complete** affordance not in `DECIDED_BY_NAME` (talk, walks, invitations, activities, put-down, pick-up) | N2-C1 adds `sleep-until` to `DECIDED_BY_NAME` (F1) |
| `cognition/motivated/src/options.rs` (`Offered(usize)`, l. 378–386) | scores any available complete affordance except penalties and the hands | N2-C1 excludes `sleep-until` the same way (F1) |
| `server/src/host.rs` l. 312–324, `runtime.rs` l. 214, 329–348 | a ticker sends `Command::Sweep` every observation interval → `tick_at` → `consult(now)` + `advance(now)`; a session `submit` dispatches at `clock.now()` | N2-I12 fixes each command's meaning during an advance (F2) |
| `server/src/runtime/delivery.rs` l. 10–15 | a subscriber's learned-fact queue is bounded (oldest dropped and counted); a perceived stream past its bound releases the connection `lagged`; nothing waits for a client | N2-I5 narrowed; N2-I13 delivery during an advance (F4) |
| `sdk/rust/src/interactions/mod.rs` l. 157, 215; `docs/decisions/ARC-61.md` item 7 + note 2026-11-27 | a section's `*-interactions-configured` fact is a configuration fact; configuration added, removed or changed is **drift**, refused at resume | N1-I8 / N2-I14 resume policy (F6) |
| `systems/installed/src/lib.rs` `extension` lines (`ARC-62`) | extension catalogs: a trait, its register function, the packs implementing it; the CLI names no domain pack (`mineworld-sleep` is a CLI dev-dependency only) | the advance stop adapters are published the same way (N2-I4, F10) |
| `systems/calendar/src/day.rs::DAY` | calendar restates `DAY` rather than depend on schedule (`INV-TW-4`); instant 0 is local midnight | sleep restates the one constant the same way (no new dependency) |
| `systems/sleep/src/action.rs` | `Sleep { for: u16 minutes }`, `Wake {}`; alarm = now + 60·for | add `SleepUntil { at: WorldTime }` |
| `systems/sleep/src/interactions.rs::SleepParameters` | `parameters!` section: `woken_by_talk`, `longest_minutes 60…840 (840)`, `shortest_minutes 15…120 (15)`; regional per actor/place; version pinned by test | add morning (§3 N2-I2) |
| `systems/sleep/src/offer.rs::offered` | awake: parametric `sleep` (refused as validate would); asleep: complete `wake`, `sleep` refused `Busy` | add a **complete** `sleep-until` offer carrying the exact target |
| `systems/sleep/src/system.rs::validate/resolve` | ordered admission (decode, living Person/no target, not asleep, located, bounds → `sleep-for-out-of-bound`, place → `PermissionDenied`) | `sleep-until` shares the same admission and process |
| `worlds/market-town/configure/sleep.yaml` | states the pack defaults; apartments are `residential` | states the morning |
| `kernel/src/world.rs::next_instant`, `kernel/src/advance.rs::advance_to/step` | ordered queue of due Processes and deferred facts | reused unchanged; the kernel learns nothing |
| `server/src/runtime.rs` (509 lines) `tick_at`, `consult`, `advance`, `submit_at` | `consult(now)` takes one `table.due(now)` snapshot, advances to each due instant, then `slot.decide(&observation, now)` — **horizon `now`**, which skips missed lattice instants by design | the advance loop calls the one-instant path with `now = t` and recomputes due seats after every instant; lives in a new `server/src/runtime/advance.rs` (runtime.rs is already central) |
| `server/src/hosted.rs::HostedSlot` (`next`, `decide`, `answered`, `rescale`) | controller state is not persisted; factories rebuild on bind | reused; no controller checkpoint |
| `server/src/seats.rs::due`, `join` | due = (instant, seat) sorted | `join` refuses decision joins while an advance runs |
| `server/src/host.rs` (`solo`, l. 256–335) | `--solo` fixed at start, loopback only (`ARC-69` item 5) | the advance's first gate |
| `server/src/admin.rs` routes | bearer-checked `/admin/{sessions,seats,clock,stop}`; module contract: "**No route and no field names an instant**" (`ARC-40`) | new `/admin/advance` names **no instant**: the horizon is the sleeper's own alarm, read by the stop adapter |
| `persistence/src/host.rs` | `HostRecord { at, revision, change: PacingChange }`, `PacingChange::{Started, Paused, Resumed, Scaled, Stopped}`, lazily created `host_journal` (`ARC-69` items 6–8) | add the advance lifecycle as host records, never facts |
| `server/src/runtime/world.rs` l. 34–98 (`HostClock`: `now`, `now_at`, `pause_at`, `resume_at`, `rescale_at`); `runtime/pacing.rs` (`resolve`, `DAY_LENGTH_SCALE`) | the clock is in `world.rs`, not `pacing.rs` | add an in-memory hold and a forward re-anchor at the reached instant, scale unchanged |
| `clients/shared/host/{host_clock,world_tab}.gd`, `clients/shared/HOST.md` | the one shared authenticated admin transport; displayed state only from `welcome`/`clock` frames (`INV-WC-1`) | advance request/cancel/status added here, once, for both clients |
| `clients/2d/scripts/{app.gd,hud/readers.gd,hud/panels.gd}`, `clients/3d-spike/scripts/slice/needs_hud.gd` | 2D asleep panel; 3D `SliceNeedsHud` dims the view while asleep. The 3D client directory is `3d-spike` | show advance progress/Wake; no rule computed |
| `tools/cli/src/hosted.rs` (560 lines, above the 500 review trigger) | composition root that builds hosted controllers (`PacedSeat`: walking consult period = stride at scale) | **not** edited for adapters: it names no domain pack (F10) |
| `persistence/src/host.rs` l. 29–60 | `HostRecord`/`PacingChange` are `Copy`; `read_journal` refuses an undecodable record as damaged; the `host_journal` table is created lazily (ARC-69 item 6) | advance lifecycle goes to a separate lazily created table (N2-I8, F12) |

### 2.3 Residents' night on 8c971f0f

Market Town installs `schedule`, `sleep`, `needs`, `economy`, `employment`, `consumption`, `calendar`. Shops: café at
`cafe`, corner store at `store`, newsstand at `station`. All twelve people's routines (`worlds/market-town/people/*.yaml`)
visit shops only inside the ruled hours (café 05:30–22:00, store 06:00–23:00, newsstand 06:00–18:00):

| Shop | Routine visits (from) | Jobs |
| --- | --- | --- |
| café | Alice 05:30 (work), Bob 07:00, Grace 07:00, visitor 08:00, Carol 12:00, Ivan 12:00, Erin 13:00, Felix 13:00, wanderer 13:00, Hana 15:00 | Alice 05:30–14:00 |
| store | Carol 07:00, Felix 08:00 (work), Otto 09:00, Bob 16:00, visitor 16:00 | Felix 08:00–13:00 |
| station | Ivan 07:00 (work), Erin 07:30, Bob 11:00–16:00 | Ivan 07:00–12:00 (station-news) |

Dev, Grace (work at `workplace`), Hana and the parks/street visits involve no shop. Evening home times run 13:00–21:00. Hunger rises overnight; S35 has no forced consequence (Q-S35-3), so the risk is
behavioural (walking to a closed shop), not a starvation rule.

## 3. Frozen invariants

### N1 — shop hours

- **N1-I1 Ownership.** Sales hours are economy's data on `Shop`; only economy reads them to judge a sale. The kernel,
  clients, controllers and other packs never compute business hours. No stored open/closed flag, no minute
  scheduler, no Process: availability is a pure function of `Shop.hours` and the authoritative `world.at()`.
- **N1-I2 Shape.** `hours` optional. Absent ⇒ always open (today's behaviour). `hours: []` ⇒ closed all day.
  Otherwise 1…8 intervals `{ from: "HH:MM", until: "HH:MM" }` (schedule's `TimeOfDay`), half-open `[from, until)`;
  `until < from` wraps midnight; `from == until` is refused; intervals may not overlap after normalising across
  midnight. Time of day = `at mod 86 400` (instant 0 is local midnight, `INV-TW-4`).
- **N1-I3 One judgement.** A closed Shop seller refuses with `shop-closed` on every path: offers, `buy` validate and
  dispatch, `settle_buy`, `propose-price`, the `accept-proposal` offer and accepted-proposal settlement. Settlement
  re-judges at the authoritative instant. On refusal: no `sold`, no money or inventory change. Person-to-person sales
  are unaffected. Full precedence for a Shop seller: `resolve_seller` (not a living buyer → `NoSupportedInteraction`;
  no shop here; `not-for-sale`) → for `buy`, `price-changed` (`judge_sale`) / for `propose-price`, price range →
  **`shop-closed`** → self-trade → proposal limits (propose only) → funds, stock, carry, owners' rules. So a closed
  shop never reports `insufficient-funds` or `out-of-stock`; an unknown item still reports `not-for-sale`.
- **N1-I4 Persistence.** Hours enter through `AuthoredShop` → `ShopOpened` → `Shop`. Old saves and events decode with
  hours absent (always open) either by the additive-optional precedent of `adjustments` or by an explicit version
  bump with a named refusal — chosen in N1-C1 and recorded; never a serde accident.
- **N1-I5 Keepers.** Keeper rights stay listing/price authority; a keeper may re-price a closed shop. No staffing.
- **N1-I6 Disclosure.** While a shop is closed, `shop-stock` lists it with `stocked: []` ("nothing for sale now" — the
  shop window's sign). The component's documented meaning changes from "asked and held" to "asked, held and on sale
  now"; schema unchanged. Inside the shop, offers carry the `shop-closed` refusal for the player's UI.
- **N1-I7 Living town.** In the bounded night scenario no hosted resident submits more than one refused `buy` with
  `shop-closed` per shop per closed interval, and none walks to a closed shop more than once per night. If the
  motivated controller violates this, N1-C3 corrects it in its own module by reading `shop-stock`, not by a client or
  kernel rule.
- **N1-I8 Existing saves.** Policy is the accepted `ARC-61` item 7 rule, unchanged: if hours reach a configuration
  fact compared at resume, a Market Town save created before N1 is **refused at resume by name** with the existing
  drift message (never silently repurposed, never resumed without hours while fresh saves have them); if they do not,
  the save keeps exactly its genesis terms (always open). N1-C1 determines which holds from the code and records it;
  either way a pre-N1 Market Town save fixture is resumed with the N1 binary and its outcome asserted.

### N2 — sleep-until and solo advance

- **N2-I1 Sleep owns sleep.** Only `SleepSystem` creates `Asleep`, the `sleep` Process, `alarm-set` and `woke`.
  `sleep-until { at }` shares `sleep`'s admission, place rule, Interaction-List section, process, alarm privacy
  (holder-only `alarm-set`) and four ways to end. It is a world rule in every world; `--solo` changes nothing in it.
  **Rules are `sleep`'s rules (F8):** `sleep-until` adds no `ActionDecl`; its place ruling and parameters are
  resolved with `Sleep::ACTION_TYPE` exactly as `place.rs::allowed` and `interactions.rs::terms` do today, so every
  existing `{ action: sleep, … }` rule governs it and no world duplicates rules. Test: a `forbid sleep` rule
  (place and actor forms) refuses `sleep-until`; a `permit sleep` rule admits it.
- **N2-I1b Controllers never choose it by chance (F1).** Hosted rule and motivated controllers decide sleep through
  `sleep` by name; `sleep-until` is added to the rule controller's `DECIDED_BY_NAME` and excluded from motivated's
  `Offered` option. Rhythm regression: a Market Town headless day with the new offer has the same asleep share at
  14:00 and 17:00, the same sleep intervals and the same decision trace as the base for the same seed.
- **N2-I2 Morning.** A new sleep parameter, the morning as minute of day (0…1439, default 420 = 07:00), regional like
  the others. The offered target is the first instant at that time of day strictly after `now + shortest`; it is
  offered complete (exact `at`) only when `at − now ≤ longest` and the place allows sleep, else refused as validate
  would refuse it. Validate admits any `at` with `shortest·60 ≤ at − now ≤ longest·60` seconds (so 23:00:12 → 07:00 is
  exact), refusing out-of-range with `sleep-for-out-of-bound` and a past or present `at` likewise.
- **N2-I3 Advance is host state.** The advance is a host operation, never a fact, journal input or revision. It is
  permitted only when: the world was started `--solo`; the request is admin-authenticated; the named seat is bound to
  exactly one decision session; **no other seat is bound to a decision session or inside a hold window** (Q-L4 A —
  other seats may be hosted or free; observer sessions that decide nothing are allowed); the seat's Person is asleep
  through a sleep identified at start; the clock is running; no other advance runs; the world has the named adapter.
  Otherwise a typed refusal before any work. Shared and both-client hosts always refuse.
- **N2-I4 Generic server; adapters as an extension catalog (F10).** The server knows an advance *stop adapter*
  trait, not sleep. The trait lives in a domain-free crate both the server and packs may depend on (`mineworld-sdk`
  or `mineworld-contracts`, chosen by audit in N2-C2 and recorded); the sleep pack implements it; it is published
  through one `ARC-62` `extension` line in `systems/installed`, and reaches the server with the composed world, so
  `tools/cli` names no domain pack. The adapter answers, from authoritative state: the horizon (the sleeper's alarm)
  and whether the identified sleep still holds. A world without `sleep` refuses with `unknown-adapter`. The admin
  route names no instant (`ARC-40`).
- **N2-I5 Exact-due order.** Repeatedly `t = min(kernel.next_instant, earliest hosted consult, horizon)`; advance the
  kernel to `t` (existing queue/reducer order); consult every seat due at `t` in the existing (instant, seat) order
  with `now = t`, through the ordinary perception/submit/answer path; recompute due seats after the instant; after the
  instant is complete, ask the adapter. Stop at the **first completed instant** at which the identified sleep no
  longer holds; never go past an earlier wake. Scale `S`, decision periods, stride periods and speech windows are
  unchanged; no rescale. Durable history, hosted controllers' observations and answers are never dropped. Client
  delivery follows N2-I13.
- **N2-I6 Oracle parity.** For the same save, seed, scale and bindings, the advanced night equals the ordinary host
  driven by an injected wall clock that ticks at every due instant: same intents, events and order, positions, sleep
  intervals, needs, wages, stock, purchases and final instant.
- **N2-I7 Responsiveness.** Work in slices of ≤ 128 completed instants or ≤ 10 ms CPU, whichever first; between slices
  service cancel, disconnect, shutdown and status. Implementation constants, not gameplay time.
- **N2-I8 Durability.** World actions persist through the existing persisted dispatch/advance before progress is
  published. The lifecycle is host state in a **separate, lazily created table** (`host_operations`), not new
  `PacingChange` variants: `PacingChange` stays `Copy` and unchanged, and a pre-N2 binary ignores the unknown table
  exactly as ARC-69 item 6 lets a pre-TW-c binary ignore `host_journal` (no `SAVE_FORMAT` bump). Records:
  `advance-started { operation: OperationId, seat, adapter, prior scale, at, revision }` before the first instant,
  `advance-ended { operation, outcome, at, revision }` after the last. `OperationId` is a typed 128-bit value
  generated by the client (hex on the wire, refused if malformed). `verify` checks the table's coherence like the
  host journal's and never treats it as input. On startup, a started-without-ended operation gets
  `advance-ended { interrupted }` appended, the world resumes at its durable instant with ordinary pacing
  (`ARC-69` item 8), and nothing resumes automatically. A persistence failure fail-stops; a partially reduced in-memory
  advance is never retried and never reported as morning.
- **N2-I9 Idempotence.** The client generates the operation id. A repeated id with the same payload returns the
  recorded result without advancing; a repeated id with a different payload is refused.
- **N2-I10 End states (F3).** Outcomes: `woke` (alarm or any other wake, including a `wake` the sleeper's own session
  submits — the adapter's reason), `cancelled` (the cancel route: finish the current instant and stop; the **server
  submits nothing** — the sleeper stays asleep and the client sends `wake` through its own session if the player
  chose "get up"), `disconnected`/`stopped` (stop at a boundary; the night is never finished in the background),
  `interrupted` (restart), `failed` (fail-stop). After any outcome the HostClock is re-anchored at the reached
  instant with `S` unchanged and no wall time folded in.
- **N2-I12 The world thread during an advance (F2).** The advance runs as a sequence of slices; after each slice the
  world thread re-posts a continuation command to itself (via the existing bounded command channel; if
  `COMMAND_BACKLOG` is full it retries at the next Sweep) so queued commands are served between slices. Meanwhile:

  | Command / route | During an advance |
  | --- | --- |
  | `Sweep` (ticker) | sweep only: release ended holds and deliver observations; **no** `consult`, **no** `advance` |
  | HostClock | held in memory (not a journaled pause); its reading is the last completed instant; re-anchored at the reached instant on the outcome |
  | `GET /admin/clock`, `clock` frames | report that reading and the unchanged scale; one `clock` frame per slice so clients see time move |
  | `Submit` from the sleeper's session | dispatched at the current boundary instant (`world.now()`), through the ordinary path; a `wake` or any act that wakes ends the advance at the adapter's next check (`woke`) |
  | `Submit` from any other session | impossible by N2-I3 (none is seated); if one arrives it is refused `advance-in-progress` |
  | `Join` / takeover of any seat | refused `advance-in-progress` |
  | `Leave` / disconnect of the sleeper | stop at the boundary: `disconnected` |
  | `Control` (`POST /admin/clock`) | refused `advance-in-progress` |
  | `/admin/sessions/{s}/kick`, `/admin/seats/{s}/release` | of the sleeper: stop, `disconnected`; of another seat: refused `advance-in-progress` |
  | `Status`, `GET /admin/advance/{op}` | answered |
  | `/admin/stop`, `Shutdown` | stop at the boundary: `stopped`, then the ordinary graceful stop |

  Tests: a Sweep and a sleeper `wake` each arriving between slices.
- **N2-I13 Client delivery during an advance (F4).** The existing bounded delivery is unchanged: a subscriber's
  learned facts may be dropped and counted as today. To avoid releasing the sleeper `lagged` merely because the
  night runs fast, a slice ends early when the sleeper's perceived stream reaches half its bound, and the next slice
  starts only after the following sweep has drained it. A `lagged` release that still happens ends the advance as
  `disconnected` with reason `lagged`, named. N2-C3 records the queue high-water mark on the reference night.
- **N2-I14 Existing saves (F6).** The morning parameter changes the `sleep-interactions-configured` configuration
  fact, so under the accepted `ARC-61` item 7 rule a Market Town save created before N2 is **refused at resume by name
  as drift** — never silently repurposed. A pre-N2 Market Town save fixture resumed with the N2 binary asserts that
  named refusal; a fresh save gets the morning.
- **N2-I11 No controller checkpoint.** Recovery rebinds controllers through their factories (`ARC-42`, L-TWc-1); only
  durable world history and the interrupted classification are guaranteed.

## 4. Reuse decision

The ordered kernel queue (`next_instant`, `advance_to`), `HostedSlot` cadence, the host journal and SQLite
persistence, the `parameters!` Interaction-List machinery, schedule's `TimeOfDay`, and the shared client admin
transport cover every mechanism. No event engine, scheduler, calendar library, persistence backend or framework is
justified; none is adopted and none is rejected in favour of new infrastructure, so no `DEP` record is required. If
implementation finds a substantial need, it stops for a decision record first (`REUSE_POLICY.md`).

## 5. PR N1 — optional shop hours

Branch `feat/nightlife-n1-shop-hours`, one worktree under `/Users/yuema137/mineworld-worktrees/`.
Integration checkpoint: in Market Town an open shop sells, a closed shop refuses every path with no state change,
residents eat across a night/morning, and save/restart reproduces the hours.

### N1-C1 — typed, persistent shop hours

1. **Goal.** Make hours a typed economy contract before any consumer reads it, so C2 judges against a settled shape.
2. **Scope.** `systems/economy/src/{section,component,event,system,code,lib}.rs`, `systems/economy/Cargo.toml`
   (type-only `mineworld-schedule`), economy pack documentation, regenerated
   `docs/reference/schema/section-economy.schema.json`. Non-goals: sale semantics (C2), content (C3), staffing.
3. **Implementation.**
   - [x] `Hours` type: 0…8 `[from, until)` intervals of `TimeOfDay`, normalised across midnight; `open_at(WorldTime)`.
         → `systems/economy/src/hours.rs` (`Hours`, `Opening`, `HoursError`, `MAX_OPENINGS`); `Hours::new` refuses a
         ninth, an empty interval and an overlap after splitting a wrapping interval into `[from, 86 400) ∪ [0, until)`;
         valid on every decode (`Deserialize` re-runs `new`), the `Segments` pattern of schedule.
   - [x] `AuthoredShop.hours: Option<Vec<…>>`; refusals naming the source file and interval index.
         → `AuthoredShop.hours: Option<Hours>`; refused at decode (serde custom error: "hours interval 1 opens and
         closes at 09:00", "hours intervals 0 and 1 overlap", "at most 8 intervals, but these have 9", schedule's
         `"7:00"` message); the loader names the file (asserted: `day-co.yaml`).
   - [x] Thread through `ShopOpened` → `Shop` reducer; decide additive-optional vs version bump (N1-I4) and record.
         → **Additive-optional, no bump** (decision D-N1-1 in §11). `ShopOpened` (schema 2) and `Shop` (schema 2) gain
         `#[serde(default, skip_serializing_if = "Option::is_none")] hours`, the `adjustments` precedent (added by WE-a
         C4 `4dca8647` without a bump). Economy `SystemVersion` stays 5. A shop without hours encodes byte-identically
         to the pre-N1 encoding, so worlds without hours keep their digests.
   - [x] Determine whether hours reach a resume-compared configuration fact and record the N1-I8 branch.
         → They do **not**: hours are an organization's `economy:` **section** (content), seeded as `shop-opened`;
         economy's `configuration_facts` are `currency-declared` and `economy-configured` only (`system.rs` `FACTS`).
         `ARC-61` item 7 compares configuration facts only, and its "Accepted limitations" state content drift is
         not checked. **N1-I8 branch: the save keeps exactly its genesis terms (always open).**
   - [x] Regenerate the schema; document defaults and refusals in the pack's module docs.
         → `mineworld reference --out docs/reference` (section-economy.schema.json +62, sections.md +28: `hours`,
         `Hours`, `Opening`, `TimeOfDay`); `section.rs`/`lib.rs` docs, `systems/economy/README.md`,
         `docs/MODULE_SPEC.md` economy row.
4. **Validation.** [x] authoring+seeding integration for absent, `[]`, ordinary, overnight (22:00–06:00), equal
   endpoints, overlap after midnight, ninth interval, malformed `"7:00"`; [x] save → reopen → equal `Shop` terms;
   [x] a pre-N1 save fixture (existing economy persistence fixtures) decodes as always-open; [x] a pre-N1 Market Town
   save resumed with the N1 binary and pack: the N1-I8 outcome (named drift refusal, or old terms kept) asserted;
   [x] a test-fixture world authoring *different* hours (e.g. a 24 h shop and a split 08:00–12:00/14:00–18:00 shop)
   loads and judges correctly with no code change (operator acceptance 8, F14).
   Evidence: `systems/economy/tests/hours.rs` (4 tests, real loader + real SQLite):
   `authored_hours_reach_every_shop_and_judge_its_day` (always/[]/06–23/22–06/split, 9 hand-computed instants on
   day 0 and day 7); `malformed_hours_stop_the_load_naming_the_file_and_the_interval` (equal, overlap after
   midnight, ninth, `"7:00"`, unknown key); `hours_are_the_same_after_save_and_reopen`;
   `a_save_from_before_hours_resumes_with_its_shops_always_open` (a save created from the pack without hours —
   byte-identical to a pre-N1 save, since an hours-less shop encodes as before — passes `check_configuration`
   against the pack *with* hours, resumes, and sells at 23:30 in the shop the pack now closes at 23:00). No economy
   persistence fixture existed (bounded deviation D-N1-2): the pre-N1 save is produced in-test. The Market Town
   variant of the N1-I8 check runs in N1-C3 (`tools/cli`). Unit: `hours::tests` (boundaries 05:59:59 / 06:00:00 /
   23:59:59 / 00:00:00; overlap after wrap; touching intervals allowed).
5. **Acceptance.** 22:00–06:00 is open at 23:59:59 and 00:00:00, closed at 06:00:00; every malformed form fails load
   naming file and index; absent hours change no existing economy test outcome. **Met** (unit + integration above;
   all 16 pre-existing economy test targets unchanged and passing).
6. **Failure/edges.** Invalid hours stop world load (never silently always-open); an unsupported old payload is a
   named version refusal; no runtime System dependency on schedule (type-only, checked in `declaration`).
   **Met**: `EconomySystem::declaration` unchanged (`depending_on([Inventory, Presence])`); `mineworld-schedule` is a
   type-only Cargo dependency, as employment's.
7. **Commands/evidence.** `cargo test -p mineworld-economy` (owning crate only; `R-LOAD-1`: no local full workspace),
   `cargo fmt --all --check`, `cargo clippy -p mineworld-economy -- -D warnings`, `mineworld reference --check
   docs/reference`. **Run 2026-11-27 on the C1 tree (local, macOS arm64, debug-optimized test profile)**: economy
   17 targets PASS (5 lib + 64 integration tests incl. 4 new); clippy `--all-targets -D warnings` PASS; fmt PASS;
   `reference --check` PASS (46 files). Mutation: removing the overlap check fails
   `overlap_is_judged_after_wrapping…` (caught).
8. **Boundary.** Typed configuration and persistence only. [x] logic review of normalisation and migration
   (author self-review at commit: adjacent-pair overlap after sorting is complete because any overlap of span *i*
   with a later *j* implies *i*'s successor starts before *i* ends; a wrap's two pieces are disjoint; no version
   bump is safe because decode re-validates and absent hours skip serialization. The independent review of the
   whole PR is recorded in §11); [x] staged diff and ledger recorded before commit.

### N1-C2 — one availability judgement and disclosure

1. **Goal.** No sale path, current or alternate, can bypass closure; controllers can see closure without walking in.
2. **Scope.** `systems/economy/src/{sale,haggle,offer,code,component}.rs` (`ShopStock` computation), economy
   sale/haggle integration tests. Depends on C1.
3. **Implementation.**
   - [x] `judge_open(world, &sale)` for Shop sellers, called first inside `judge_exchange`.
         → `sale.rs::judge_open` ("step 4½"): a `Seller::Shop` whose `Shop::open_at(world.at())` is false →
         `shop-closed`; a person seller has no hours; a shop that is gone falls through to the existing steps.
         `judge_exchange` = `judge_open` → `judge_self_trade` → `judge_goods`; `judge_sale` keeps `price-changed`
         before it, so the N1-I3 precedence holds for `buy`.
   - [x] Call it in `haggle.rs::judge_proposal` (which does not use `judge_exchange`).
         → after `resolve_seller` and the price range, before self-trade and the limits (N1-I3 for propose).
   - [x] New code `shop-closed` in `code.rs`; offers carry it.
         → `code::SHOP_CLOSED`. `buy` offers carry it through `judge_sale`; the `accept-proposal` offer through
         `judge_exchange`; the shop-directed `propose-price` offer explicitly (`haggle::offers`, closed before the
         keeper/self-trade refusal, the dispatch's order).
   - [x] `ShopStock`: closed shop ⇒ `stocked: []`; update its documented meaning (N1-I6).
         → `offer.rs::shop_stock` reads `world.at()` (the observation's read is at the world's now); doc on
         `component.rs::ShopStock`: "asks, holds at least one of, and has on sale now". Schema 1 unchanged.
   - [x] Audit every other `Seller::Shop` consumer (`buys`, `settle_buy`, listing, price-survey reads) and record.
         → `buys` and `validate` → `judge_sale` (covered); `settle_buy` re-judges `judge_sale` at the resolution's
         instant (covered); accepted-proposal settlement → `judge_acceptance` → `judge_exchange` (covered);
         `listing.rs` (list/set-price/withdraw) judges seller authority only — unchanged by design (N1-I5);
         the shop `Listing` disclosure (operator, prices, stock) is unchanged: prices in a window are still
         readable while closed, and `price-survey` (`judge.rs` reads `Listing`) surveys asks, never buys —
         unaffected. No other crate reads `Shop` to sell (`git grep mineworld_economy::` outside economy:
         price-survey only).
4. **Validation.** [x] hand-computed boundaries (open, `from`, `until`, overnight) through the `buy` offer, direct
   `buy`, `propose-price`, `accept-proposal` offer and accepted settlement; [x] proposal made open, accepted closed ⇒
   refused; [x] balances, `Holdings`, absence of `sold` unchanged on refusal; [x] reopen succeeds; [x] closed shop with
   zero stock reports `shop-closed`, not `out-of-stock`; [x] person-to-person sale unaffected; [x] `shop-stock` for a
   closed shop is empty, open shop unchanged. Negative: no test merely restates getters.
   Evidence: `systems/economy/tests/closed.rs` (5 tests): `every_way_of_buying_agrees_at_the_open_and_close_instants`
   (08:00–20:00 at 07:59:59 / 08:00:00 / 19:59:59 / 20:00:00 and 22:00–06:00 at 21:59:59 / 23:59:59 / 00:00:00 /
   06:00:00: `buy` offer, `propose-price` offer, `shop-stock`, direct `buy` with state/wallet/holdings unchanged and
   no facts on refusal, direct `propose-price`); `a_proposal_made_open_cannot_be_accepted_after_closing` (19:50
   proposal accepted 19:55 settles; accepted 20:02 refused in offer and dispatch, nothing moves; next day 08:00 a
   buy sells); `closed_comes_after_the_seller_and_price_and_before_funds_and_stock` (out-of-stock and
   insufficient-funds become shop-closed when closed; not-for-sale and price-changed precede it);
   `a_person_still_sells_and_a_keeper_still_reprices_in_a_closed_shop`; `a_shop_without_hours_is_always_open`.
   `hours.rs::hours_are_the_same_after_save_and_reopen` now also asserts the reopened save refuses `shop-closed`.
5. **Acceptance.** All Shop paths agree exactly at the close instant; accepted haggles cannot bypass hours; keepers
   still re-price closed shops. **Met** (above).
6. **Failure/edges.** Removed shop/stale seller keeps existing precedence; same-instant close vs accept follows the
   kernel's instant order (judged at `world.at()`); no client-only refusal exists. **Met**: `judge_open` answers
   `Ok` when the `Shop` component is gone; every judgement reads `world.at()`; no client or controller code changed.
7. **Commands/evidence.** `cargo test -p mineworld-economy --test buy --test sale --test haggle --test
   haggle_settlement --test settlement` plus the new boundary target; `cargo test -p mineworld-price-survey`.
   **Run 2026-11-27 on the C2 tree (local, macOS arm64)**: `cargo test -p mineworld-economy -p
   mineworld-price-survey` — every target PASS (economy 18 targets incl. `closed` 5/5 and `hours` 4/4;
   price-survey all PASS); clippy `-p mineworld-economy --all-targets -D warnings` PASS; fmt PASS.
   Mutations (each reverted): M1 drop `judge_open` from `judge_proposal` → `every_way…` FAILS (caught);
   M2 drop it from `judge_exchange` → 3 tests FAIL (caught); M3 move it after `judge_goods` →
   `closed_comes_after…` FAILS (caught); M4 `shop_stock` ignores hours → `every_way…` FAILS (caught).
8. **Boundary.** One sale rule with evidence. [x] caller-path review covering `judge_proposal` (author's
   caller-path audit in item 3; every `judge_self_trade` / `judge_goods` caller now has `judge_open` before it:
   `judge_exchange` and `judge_proposal` are the only two — `git grep judge_goods` — independent PR review in
   §11); [x] staged diff/ledger before commit.
### N1-C3 — Market Town hours, residents' night, decision record

1. **Goal.** Configured closures in the reference town without breaking residents' food access or S35 rhythm.
2. **Scope.** `worlds/market-town/organizations/{cafe-company,corner-store,station-news}.yaml`; `cognition/motivated`
   only if N1-I7 fails; Market Town baselines (`scripts/baselines.txt [world market-town]`) re-recorded under the
   golden-token rule; new `docs/decisions/ARC-<next>.md` (shop hours) and `docs/DECISIONS.md`/INDEX row; this ledger.
3. **Implementation.**
   - [x] Author Q-L1 intervals; keep prices, nutrition, wages, shared apartments.
         → `worlds/market-town/organizations/{cafe-company,corner-store,station-news}.yaml`: one `hours` line each
         (05:30–22:00, 06:00–23:00, 06:00–18:00); nothing else changed.
   - [x] Bounded headless night scenario (CLI `run`, Market Town, 1 night + morning).
         → `tools/cli/tests/shop_hours.rs`: `mineworld run worlds/market-town --headless --seed 7 --days 2 --save <scratch>`
         (command fixed in the test), under `rule` (default) and under every seat `motivated`
         (`--decisions cognition/motivated/examples/social-cafe-all-motivated.yaml`).
   - [x] If walks/refusals exceed N1-I7, correct the owning controller and add its regression.
         → **Not exceeded; no controller edited.** rule: 0 `shop-closed` refusals; closed-shop entries
         `{(person #10, place #2, night 0): 1, (…, night 1): 1}` — one entry per night into one shop before it opens,
         the pattern of the café employee's punctual pre-05:30 arrival. motivated: identical entries, 0 refusals,
         0 purchases — `motivated` makes no purchase in this 2-day Market Town window on the base content either
         (same 5 492 facts with and without hours; pre-existing behaviour of that model, not N1's). The motivated
         run stays as a regression (`motivated_residents_do_not_haunt_closed_shops`).
   - [x] Decision record (states the value-type extension of `ARC-28`); amend `operator-playable-mvp-20261123.md` §3
         "Shop hours" row to point here. → `docs/decisions/ARC-364.md` (item 7 states the `ARC-28` value-type
         extension) + INDEX row; dated note on `ARC-360` (shop-stock meaning, N1-I6); the reconciliation row amended.
   - [x] Record citations for the ruled hours as evidence. → In each organization file: café — US coffeehouse
         chains commonly open 05:30–06:00 and close 20:00–22:00 (Starbucks general hours, about.starbucks.com /
         store locator); store — 7-Eleven named in 1946 for its 07:00–23:00 day (Britannica, "7-Eleven",
         https://www.britannica.com/money/7-Eleven); newsstand — no independent source recorded (operator-ruled
         content, stated so). No source contradicts the ruled values.
4. **Validation.** [x] scenario: a purchase before close, `shop-closed` after, breakfast after opening, at least one
   resident home → sleep → wake → work; [x] N1-I7 counts from the event log; [x] Social Café unchanged (removal
   witness, absent hours); [x] save/reopen reproduces hours; [x] packaged launcher night check when P1 has landed
   (Gate2, one heavy slot, ≤ 10 min) — **2D: PASS** (2026-11-30, packaged bundle of d5b25d25; §12 "Packaged 2D
   night check"). **3D and Both: DEFERRED to the Q-LS7 gate** — the launcher keeps them on Social Café until the
   packaged 3D Market Town timing passes (`tools/launch/src/config.rs`, 7ebe740e), so no packaged 3D Market Town
   night exists to check; the unpackaged 3D Gate2 (N2-C4, 2/2) covers the 3D client's night.
   Evidence (local, 2026-11-27, macOS arm64): `cargo test -p mineworld-cli --test shop_hours` 3/3 PASS —
   ruled hours read back from `shop-opened`; 98 shop sales, none outside its shop's hours (hours parsed in-test
   from the fact, independent of economy's code); 29 evening sales (16:00–22:00), 15 day-1 breakfast sales
   (05:30–10:00); a resident woke on day 1 then started a shift present. "`shop-closed` after": no resident
   attempted a closed shop in this window (residents see the sign through `shop-stock`); the refusal itself is
   proven on every path in `systems/economy/tests/closed.rs`. N1-I7 entries are counted from the stored
   `person-entered-place` facts; refusals from the run report (aggregated by code, format-checked). Social Café
   and Bodies Yard author no hours and their files are untouched; an hours-less shop encodes byte-identically
   (D-N1-1), so their histories cannot move. Save/reopen: `hours.rs::hours_are_the_same_after_save_and_reopen`;
   pre-N1 Market Town save: `shop_hours.rs::a_market_town_save_from_before_hours_resumes_without_drift`.
   Behaviour is otherwise unchanged in this window: the same request counts with and without hours (rule,
   seed 7, 2 days: buy 98, eat 92, sleep 33 …); only the genesis `shop-opened` bytes differ.
   **Long records (F7):** [x] re-record `scripts/baselines.txt [world market-town]` — first deferred to the
   primary (dispatch rule "report before re-recording any world golden"); done in N1 (#552) under coordinator
   ruling 1 ("Market Town baselines re-recorded", §11) and again after main a2be71e4. [x] AC-S35-8 — PASS on N1's
   final head (§11, 4807b618 and ae34d202).
5. **Acceptance.** Sales close at authored times; residents eat across the night/morning; AC-S35-8 measured PASS on
   the final head — see §11.
6. **Failure/edges.** Closure that starves a routine is a content defect (none observed: every routine visits shops
   inside the hours, §2.3); absence of the launcher prerequisite blocks only the packaged check, recorded
   `INCONCLUSIVE — prerequisite`.
7. **Commands/evidence.** See item 4 and §11 (targeted `mineworld-cli` run).
8. **Boundary.** Completes N1's checkpoint. [x] independent review (red-team subagent, read-only, §11 R-1…R-8);
   [x] maintainability review (§11); [x] staged diff/ledger before commit.

## 6. PR N2 — sleep-until and single-player advance

Branch `feat/nightlife-n2-sleep-advance`, fresh session, base = main after N1 merged (re-audit the seams). N2-C1 …
N2-C3 need nothing else; N2-C4 needs P1, P2 and P3 (§1.3).
Integration checkpoint: in a `--solo` Market Town save, the player sleeps until 07:00 and the host runs a multi-event
night faster than wall time with oracle parity, stopping early on an earlier wake; cancel, kill/reopen and repeat-id
behave as N2-I8 … I14 in both reference clients.

### N2-C1 — `sleep-until`, the morning, and controllers that ignore it

1. **Goal.** An exact, server-computed sleep target, before any host machinery depends on it, with no change to
   residents' behaviour.
2. **Scope.** `systems/sleep/src/{action,interactions,offer,system,lib}.rs`, sleep docs/README section table,
   `worlds/market-town/configure/sleep.yaml`, `docs/reference` regeneration, `docs/decisions/ARC-<next>.md`
   (sleep-until), step-35 dated note on Q-S35-9; `cognition/rule-controller/src/paced.rs` (`DECIDED_BY_NAME`) and
   `cognition/motivated/src/options.rs` (`Offered` exclusion) with their regressions (N2-I1b); offer-list
   tests/goldens that enumerate Market Town offers (`tools/cli/tests/{shown_parity,client_2d_interact,ac13_clients,
   …}.rs` — re-audit); Market Town baselines.
3. **Implementation.**
   - [x] `SleepUntil { at }` action; `providing::<SleepUntil>()`; **no new `ActionDecl`** — rulings and parameters
         resolved with `Sleep::ACTION_TYPE` (N2-I1, F8).
         → `action.rs::SleepUntil` (`sleep-until`, `at: WorldTime`); `system.rs` declaration; `place.rs` / `terms`
         unchanged (already keyed by `Sleep::ACTION_TYPE`).
   - [x] Morning parameter (N2-I2); version pin test updated; N2-I14 resume outcome recorded.
         → `morning_minute: u16 = 420, 0 ..= 1439`; `SleepSystem` v2, `sleep-interactions-configured` /
         `sleep-interactions` schema 2 (D-N2-2); pre-N2 save refused by name (`sleep_until.rs`).
   - [x] Shared admission helper for `sleep` and `sleep-until` (one ordered list; the alarm is the only difference).
         → `system.rs::may_sleep(world, actor, target, Asked::{For, Until})` → `(PlaceId, alarm)`; `alarm_within`.
   - [x] Complete offer with the exact target; refused offers mirror validate.
         → `offer.rs::offered` + `morning_after`; order located → bounds → place, as validate.
   - [x] Rule controller `DECIDED_BY_NAME` += `sleep-until`; motivated `Offered` excludes it (N2-I1b, F1).
         → `rule-controller/src/paced.rs` (+4 lines), `motivated/src/options.rs` (+3 lines); nothing else in either.
   - [x] Citation for the 07:00 default recorded as evidence (the ATUS wake-time source step-35 already uses); the
         value is operator-ruled. → ATUS A-3 2025 *Sleeping* 659 ‰ (06:00 hour) → 425 ‰ (07:00 hour): the share asleep
         falls through one half in the 07:00 hour; in `worlds/market-town/configure/sleep.yaml` and `ARC-373`.
4. **Validation.** [x] 23:00:12 → 07:00:00 alarm exact; [x] 06:59 and 15:00 out of bound; [x] past/now `at`;
   [x] forbidden place; [x] `forbid sleep` place/actor rules refuse `sleep-until`, `permit sleep` admits it;
   [x] `Busy` while asleep; [x] regional morning override; [x] alarm holder-only in disclosures;
   [x] all four wake ways end a `sleep-until`; [x] save mid-sleep → reopen → alarm fires; [x] pre-N2 Market Town
   save → named drift refusal (N2-I14); [x] rhythm regression (N2-I1b): same seed, same decisions, asleep share at
   14:00 and 17:00 unchanged (evidence §12); [x] long records as N1-C3 (baselines re-record + AC-S35-8 once on the final head, same
   slot rule, ≤ 60 min for N2) — baselines re-recorded at 3f1316b2 from a long record of f77f4e45 (3 487 s, priority
   slot; only Market Town's summaries' fingerprint line and `sealed-300s` move; §12 "Baselines re-recorded after
   #605"); AC-S35-8 PASS on the final head 3f1316b2 (§12 "Final head").
5. **Acceptance.** No client arithmetic exists; the offered `at` validates unchanged at dispatch or is refused as stale.
6. **Failure/edges.** Overflowing `at` refused; a world without `sleep` offers nothing; shared worlds offer it too.
7. **Commands/evidence.** `cargo test -p mineworld-sleep`; targeted `mineworld-cli` offer tests. Run: §12.
8. **Boundary.** World rule plus the two controllers' exclusion, no server. [x] independent review of admission
   order, privacy and the controllers' unchanged behaviour (PR-level red-team, §12) — `_reviews/pr582.md` (head
   1bb69314, BLOCK on F1, F2–F7, D-N2-12; dispositions §12) and `_reviews/n2-582-rereview.md` (head d92aec67,
   PASS-WITH-NOTES; F1 mutation caught); [x] diff/ledger.

### N2-C2 — advance contract, lifecycle and durable identity (no loop)

1. **Goal.** Authenticated, idempotent, recoverable operation and its refusals, reviewable before acceleration.
2. **Scope.** `server/src/admin.rs` (`POST /admin/advance`, `GET /admin/advance/{operation}`, `POST
   /admin/advance/{operation}/cancel`), `server/src/host.rs`, new `server/src/runtime/advance.rs` (state machine),
   the `AdvanceStop` trait in the domain-free crate chosen per N2-I4, the sleep pack's implementation
   (`systems/sleep/src/advance.rs`), one `extension` line in `systems/installed/src/lib.rs`, `server/src/seats.rs`
   refusals, `server/PROTOCOL.md` §§4, 11, `persistence/src/host.rs` + backend (the `host_operations` table),
   `docs/decisions/ARC-<next>.md` (advance; **amends ARC-69 item 5** as §0 states) with a dated note on `ARC-69`.
   `tools/cli/src/hosted.rs` is not edited.
3. **Implementation.**
   - [x] Typed request `{ operation, seat, until: "<adapter name>" }` — no instant; typed refusals: `not-solo`,
         `unauthenticated`, `seat-mismatch`, `other-controller-connected` (N2-I3 wording, incl. holds),
         `not-asleep`, `paused`, `busy`, `unknown-adapter`, `operation-conflict`, `advance-in-progress`.
         → `runtime/advance.rs::{AdvanceRequest, AdvanceRefusal, admit}`; `admin.rs` routes; wire spelling D-N2-9.
   - [x] `host_operations` table records; legacy saves without it read as empty; recovery appends `interrupted`.
         → `persistence/src/operation.rs` (`OperationId`, `OperationRecord`, `read_operations`), backend
         `append_operation_record`/`operation_records`, `sqlite.rs` lazy table; `WorldRuntime::close_interrupted`.
   - [x] Command/route behaviour of N2-I12 for everything except the loop itself. → join/other submit refused
         `advance_in_progress`; clock change, kick/release of another `409 advance_in_progress`; sleeper leave/drop/
         kick/release → `disconnected` (`connection_lost`, lag → `reason: lagged`); Shutdown → `stopped`; Sweep sweeps
         only. HostClock hold/re-anchor and per-slice `clock` frames are the loop's (C3).
   - [x] Idempotent status by operation id. → `advance_status`; `GET /admin/advance/{op}`; cancel of an ended one.
   - [x] Until C3 wires the loop, an admitted request records `advance-started`, moves no time, and ends
         `stopped` with reason `not-yet-executable` — never a false `woke`. C3 removes that branch.
         → `request_advance` (the one marked line).
4. **Validation.** [x] each refusal; [x] repeated id same/different payload; [x] shared host and two-session host
   refused; [x] a seat inside a hold window refused; N/A an observer session allowed — this server has no
   observer-only session (every connection is seated, `PROTOCOL.md` §3), so free and hosted seats are what N2-I3
   allows, and they are; [x] crash between records →
   reopen → `interrupted`, no re-advance; [x] `verify` coherence still passes; [x] a world without `sleep` →
   `unknown-adapter`; [x] a pre-N2 save (no table) resumes with an empty operation history. Evidence §12.
5. **Acceptance.** Rejected requests cause no action and no record; neither the server crate nor `tools/cli` names a
   sleep type.
6. **Failure/edges.** Journal write failure fail-stops; unknown record kind is a named recovery error.
7. **Commands/evidence.** `cargo test -p mineworld-persistence --test host_journal`; `cargo test -p mineworld-server`
   filtered to admin/host/advance; `cargo test -p mineworld-cli --test <hosted target>`. NOT RUN.
8. **Boundary.** [x] independent auth/privacy/recovery review (PR-level red-team, §12) — `_reviews/pr582.md`
   (head 1bb69314; F1 durable-instant BLOCK and F2–F7 dispositioned in §12) and `_reviews/n2-582-rereview.md` (head
   d92aec67, PASS-WITH-NOTES: F1 fixed at the only stamp point across every restart path); [x] diff/ledger.

### N2-C3 — exact-due execution

1. **Goal.** Execute every intervening decision and process, stopping at the first completed wake instant.
2. **Scope.** `server/src/runtime/advance.rs`, a small extraction in `server/src/runtime.rs` (one-instant consult
   shared with `consult`), `server/src/{hosted,seats}.rs` (earliest due without mutation), `runtime/world.rs`
   (`HostClock` hold and re-anchor), `runtime/delivery.rs` (queue-depth query for N2-I13), runtime tests.
3. **Implementation.**
   - [x] **First**, freeze the ordinary-host oracle trace (injected wall clock ticking at every due instant) as a
         fixture from the current code; never compute expectations with the new loop. → commit 75645621, before
         any loop code; `runtime/advance/{town,parity}.rs`, `fixtures/night-{whole,nudged}.txt` (D-N2-12).
   - [x] Loop per N2-I5; slices per N2-I7 with self-posted continuation (N2-I12); delivery per N2-I13;
         durable-before-publish; cancel stops only (N2-I10); re-anchor per N2-I10. → `runtime/advance/slice.rs`;
         `HostClock::{hold_at, release_at}`; `Command::AdvanceSlice` on a `WeakSender`; `stream_depth` (D-N2-6).
   - [x] Ordinary `tick_at` semantics unchanged (its jitter-skip behaviour remains). → `tick_at` now calls
         `step_to(now)`, the same consult-then-advance it ran inline; oracle and all hosted tests unchanged.
4. **Validation.** [x] oracle parity (N2-I6) — on the synthetic night (D-N2-12), plus the Market Town night through
   the binary for behaviour and speed; [x] early wake stops there (a kernel-instant wake between consults: the
   oracle's instant exactly); [x] alarm at target (Market Town: 07:00:00 = 111 600 s reached); [x] mutation
   checks: a jump to the horizon (M2) and skipping the kernel's instants (M3) and checking the wake only at slice
   end (M4) each FAIL parity; [x] cancel/disconnect/shutdown between slices (cancel and disconnect tested; shutdown
   ends `stopped` in `run`, C2); [x] a `Sweep` between slices neither consults nor advances; [x] a sleeper `wake`
   between slices ends the advance `woke` at the boundary instant; [x] cancel leaves the sleeper asleep and submits
   nothing; [x] scale unchanged; [x] fault mid-advance not retried; [x] sleeper queue high-water mark recorded.
5. **Acceptance.** Visited instants equal the oracle's, in order; final instant = first completed wake instant;
   cursor never ahead of durable history. **Speed (F14):** a Market Town 23:00 → 07:00 night (scale 12; at ordinary
   pace 40 wall minutes) completes in ≤ 60 wall seconds in a release build on the reference Mac, recorded with
   visited-instant, consult and commit counts (operator reconciliation §7.1). Missing the bound is reported with a
   profile as a material stop, never tuned by skipping work.
6. **Failure/edges.** No next kernel entry; simultaneous due seats; destroyed sleeper; zero-progress controller (bounded
   by slice + horizon); overflow; queue saturation — none spins or reports morning.
7. **Commands/evidence.** `cargo test -p mineworld-server` filtered to runtime/advance; focused CLI hosted cadence
   tests. Record fixture hash, visited-instant count, wall vs world time. NOT RUN.
8. **Boundary.** [x] independent red-team review (missed stride, horizon skip, first wake, same instant, join race,
   durability) — PR-level: `_reviews/pr582.md` (head 1bb69314) and `_reviews/n2-582-rereview.md` (head d92aec67,
   PASS-WITH-NOTES; mutation log `_reviews/n2-582-rereview-mutation.log`); [x] runtime.rs growth reviewed — orchestration lives in
   `advance/slice.rs`; [x] diff/ledger.

### N2-C4 — both clients and real recovery

1. **Goal.** Server-owned sleep/advance/cancel in packaged play; real kill/reopen.
2. **Scope.** `clients/shared/host/{host_clock,world_tab}.gd`, `clients/shared/HOST.md` (§3.2 S21 reference),
   `clients/shared/checks/host_check.gd`, `clients/2d/scripts/{app.gd,hud/readers.gd,hud/panels.gd}`,
   `clients/3d-spike/scripts/slice/needs_hud.gd`. **Not** `tools/launch`: the `--solo` start and the per-run token
   are prerequisites P2/P3 owned by the launcher lane.
3. **Implementation.** [x] `Sleep until 07:00` from the offer; after success, request advance with a fresh id;
   [x] progress/asleep state from frames only; [x] "Wake up" sends `wake` through the player's session (which ends
   the advance `woke`); a separate "stop fast-forward" sends cancel and leaves the player asleep;
   [x] reconnect polls status by id, never resubmits; [x] named "unavailable" when refused (shared host, other
   controller, no admin capability).
   → `clients/shared/host/advance.gd` (`MineWorldAdvance`, HOST.md §3.7): `attach(client)` follows the player's
   own `submitted_request`/`resolved` — an accepted `sleep-until` (`STARTS`, adapter `sleep`) calls
   `start(client.seat, …)` with a fresh `Crypto` 128-bit id; `cancel()`; `on_reconnected()` on every `welcomed`
   (GET by id only); status polled every 1 s; refusals worded `ui.night.unavailable.<code>`, no token
   `ui.night.no_admin`. `host_clock.gd`: a `409 advance_in_progress` is worded by its body. `world_tab.gd`: optional
   advance → a Night row and "Stop fast-forward". 2D: `app.gd` makes it beside `host_clock` and toasts each new
   message once; `_with_advance` adds the asleep panel's progress row and `panels.gd`'s "Stop fast-forward" button
   (`stop_advance_pressed`); "Wake up…" is the existing button. 3D: `slice_clock.gd` owns it beside the host clock
   (World tab), `needs_hud.gd::bind_advance` toasts and turns the asleep line into `ui.night.hint` while it runs
   (`slice_main.gd` one wiring line). Locale: `action.sleep-until(.done)`, `reason.advance_in_progress`,
   `ui.night.*`, `ui.world.night`, `ui.world.error.advance_in_progress`, `ui.button.stop_advance` (en, zh_Hans,
   `messages.pot`). Bounded deviation **D-N2-17**: the menu label is "Sleep until morning" without the clock time —
   the menus' label builders pass names only; the asleep row then shows the server's alarm (07:00). Showing the
   offered `at` would touch both clients' label builders for formatting alone; not needed for the rule.
   `HOST.md` §3.2's S21 reference rewritten (§0).
4. **Validation (Gate2, heavy slot, each ≤ 10 min, total ≤ 60 min).** [x] 2D and 3D: sleep → advance → morning;
   early wake; cancel; [x] kill during advance → reopen → interrupted, durable state, no repeated wages/restock;
   [x] repeat id after reopen; [x] shared host and second client refused; [x] day length unchanged afterwards.
   → `tools/cli/tests/client_advance.rs` 6/6 PASS (evidence table below). Early wake through the client: the
   2D/3D "Wake up" is the sleeper's own `wake` (its server path is `parity::the_sleepers_own_wake…`; the client
   path is the cancel test's final `wake`). Shared host refused: `not_solo` at the server and binary
   (`advance.rs::a_shared_world_never_advances`) and its wording in `host_check`; a shared world cannot reach
   23:00 within the Gate2 budget (≤ 24×). No repeated wages/restock: durable state is the committed history
   (replay, `verify`); the client re-submits nothing (same id after reopen, asserted).
5. **Acceptance.** Both clients finish at the authoritative instant with prior pacing; disconnect does not finish the
   night; tokens never appear in observations, logs or the save.
6. **Failure/edges.** Missing admin token ⇒ ordinary sleep only, with a named message; UI waits never become
   wall-time simulation.
7. **Commands/evidence.** Launcher/client lifecycle commands predeclared at the execution head; logs, screenshots,
   world cursor. NOT RUN.
8. **Boundary.** [x] independent client-authority/privacy/restart/maintainability review —
   `_reviews/n2-582-rereview.md` (head d92aec67: d930a17c clients and d92aec67 Gate2 fix; PASS-WITH-NOTES — clients
   only send intents/admin requests, `advance.gd` holds no game rule); 84afe082's `advance.gd` / `host_check.gd`
   edits are under red-team review on the final head (coordinator, 2026-11-30); [x] diff/ledger (§12 N2-C4 evidence
   and its dispositions).

## 7. Test ownership, review and load

- Static: fmt, clippy `-D warnings`, schema/reference consistency. Deterministic integration: hours, sale/haggle
  agreement, sleep bounds, admission, journal replay, oracle parity. Gate1: **N/A** (no model, no prompt).
  Gate2: packaged launcher night (N1-C3) and both-client advance/kill/reopen (N2-C4).
- Local runs are owning-crate targets only; CI on the exact final head is the full gate (`R-LOAD-1`). The only long
  records are the ones N1-C3 and N2-C1 name (baselines re-record + AC-S35-8, once each on the final head, in the
  primary-assigned heavy slot, ≤ 60 min per PR); no other 30/300/1000-day campaign. Record local and remote
  results separately.
- Every ready-PR review records findings on technical debt, module boundaries, readability, robustness, extensibility,
  oversized functions/files (`runtime.rs` 509, `haggle.rs` 558, `sleep/system.rs` 356 are watched), coupling.

## 8. Corrections against the recovered drafts

| # | Draft said | Corrected here |
| --- | --- | --- |
| C1 | Audit base `b457a94d` | Re-audited on `7718d952`; relevant paths unchanged (§2.1) |
| C2 | Closure "in `judge_exchange`" guards every path | `haggle.rs::judge_proposal` bypasses `judge_exchange`; it calls the closure judgement explicitly |
| C3 | Food access only "audited" | Rule fetch band step 7 walks to shops; closed shops are now disclosed `stocked: []` (N1-I6) and walks/refusals are bounded (N1-I7); motivated controller audited |
| C4 | Advance bound to "target" | Admin surface must name no instant (`ARC-40`); horizon comes from the sleeper's alarm via the adapter |
| C5 | `sleep-until` framed as single-player | It is a world rule in every world; only the advance is solo (and that amends `ARC-69` item 5, §0) |
| C6 | Morning in a new "optional minute-of-day configuration" | A `SleepParameters` entry in the existing section; pre-N2 saves refused as drift (N2-I14); offer goldens re-recorded |
| C7 | Economy depends on schedule for `TimeOfDay` (only option) | Kept as type-only (`ARC-28`); sleep restates `DAY` like calendar (`INV-TW-4`) |
| C8 | "External/model sessions are rejected" without consequence | Conflicts with the dialogue lane's LM-Alice profile; surfaced as Q-L4 |
| C9 | N2 as three commits mixing contract and loop | Four commits: sleep rule, lifecycle, loop, clients — each independently reviewable; oracle frozen before the loop |
| C10 | S21 "doze" and HOST.md references unreconciled | Reconciled in §0; HOST.md fixed in N2-C4; S21 may reuse the operation |
| C11 | Launcher prerequisite assumed landing | Still in the active client-stack lane on `7718d952`; blocks only packaged checks |

## 9. Evidence and readiness

Design-only lane. Source audit on `7718d952`, seam drift re-checked on `8c971f0f` (§2.1). No production edit, build,
test or model call was made. Deterministic/runtime/UI checks: NOT RUN. Independent red-team pre-freeze review:
DONE (`/Users/yuema137/mineworld-worktrees/_reviews/design-nightlife.md`, verdict FREEZE-AFTER-FIXES); every finding
dispositioned in §10. Operator freeze: 2026-11-27 (header). Implementation is dispatchable per the header's start
conditions in a fresh session with the filled contract.

## 10. Red-team pre-freeze review — disposition (revision 2)

None of the corrections changes an operator ruling; each is a bounded design correction within Q-L1 … Q-L5.

| Finding | Disposition |
| --- | --- |
| F1 BLOCKER — complete `sleep-until` offer drawn at random by hosted controllers | Fixed: N2-I1b, N2-C1 scope/implementation/validation (rule `DECIDED_BY_NAME`, motivated exclusion, rhythm regression). Keeps Q-L2's complete server-computed offer |
| F2 — world thread during an advance | Fixed: N2-I12 command/route table, HostClock hold, continuation; N2-C3 tests |
| F3 — cancel submitting `wake` for a human | Fixed: N2-I10 — cancel stops only; the sleeper's own `wake` ends the advance; N2-C4 UI split |
| F4 — "never dropped" vs bounded delivery | Fixed: N2-I5 narrowed; N2-I13 delivery rule and `lagged` outcome |
| F5 — launcher not `--solo`, no admin token | Fixed: §1.3 P2, P3 owned by the launcher lane; N2-C4 no longer touches `tools/launch`; the `--solo` product consequence is the launcher design's to surface |
| F6 — existing-save resume | Fixed: N1-I8, N2-I14 apply the accepted `ARC-61` item 7 rule; fixture tests in N1-C1 and N2-C1 |
| F7 — long records unbudgeted | Fixed: N1-C3 / N2-C1 name the runs, slot and ≤ 60 min budget; §7 |
| F8 — split Interaction-List rules | Fixed: option (b) without a second `ActionDecl` — `sleep`'s rules govern `sleep-until` (N2-I1) with a forbid/permit test |
| F9 — ARC-69 item 5 quietly amended | Fixed: §0 records the amendment as a consequence of the Q-L3 ruling; N2-C2's ARC record supersedes item 5's wording |
| F10 — CLI depending on a domain pack | Fixed: N2-I4 — trait in a domain-free crate, sleep implements, `ARC-62` extension line in `systems/installed`; `tools/cli` untouched |
| F11 — admission wording | Fixed: N2-I3 (sessions and hold windows; observers allowed) |
| F12 — journal shape | Fixed: N2-I8 — separate lazily created `host_operations` table, `PacingChange` unchanged, typed `OperationId` |
| F13 — stale claims | Fixed: HostClock location (§2.2), all twelve routines (§2.3), full refusal precedence (N1-I3), `ARC-28` value-type extension stated |
| F14 — speed bound, references, variant world, restamp | Fixed: N2-C3 speed acceptance; citations as evidence in N1-C3/N2-C1; N1-C1 variant-hours fixture; N2 `unknown-adapter` test; header restamped to `8c971f0f` |
| F15 — confirmed sound | No action |

## 11. N1 execution ledger (implementation session, 2026-11-27)

```text
Branch / worktree:   mvp0/pr-nightlife-n1 @ /Users/yuema137/mineworld-worktrees/impl-nightlife-n1
                     (the contract names feat/nightlife-n1-shop-hours; the primary's dispatch named
                     mvp0/pr-nightlife-n1 — bounded deviation D-N1-0, name only)
Implementation base: origin/main 8c971f0f (freeze base) at start; origin/main c161c120 merged in 2026-11-27
                     (after #537 merged; 50 commits, none in economy, market-town organizations or §2.2 seams' N1 paths)
Ledger carriage:     PR #537 (this design, docs-only) was not merged at the start; this PR carries the frozen
                     design and contract byte-identical to 86e65cf6 plus the N1 evidence, so the ledger lives
                     with the code it records. Whichever of #537 / N1 merges second takes the other's text.
Scope:               N1-C1, N1-C2, N1-C3 (N1-C3's packaged launcher check waits for P1). N2 not started.
```

### Decisions and bounded deviations

| ID | Question | Evidence | Decision |
| --- | --- | --- | --- |
| D-N1-0 | Branch name | dispatch from the primary | `mvp0/pr-nightlife-n1`, one worktree, one session |
| D-N1-1 | N1-I4: additive-optional or a version bump | `component.rs` `Shop.adjustments` added by WE-a C4 (`4dca8647`) with `serde(default, skip_serializing_if)` and no schema bump; `codec` decodes the payload with serde | Additive-optional; `ShopOpened` stays schema 2, `Shop` schema 2, economy `SystemVersion` 5. Hours are re-validated on every decode, so a stored invalid value is refused, never read as always-open |
| D-N1-2 | "Existing economy persistence fixtures" for a pre-N1 save | none exist (`persistence/tests/fixtures` holds format-2/3 only; economy tests build saves in-test) | The pre-N1 save is created in-test from the same pack without hours; it is byte-identical to a pre-N1 binary's save of that pack because an hours-less shop encodes exactly as before |
| D-N1-3 | N1-I8 branch | §5 N1-C1 item 4 above (hours are content; `ARC-61` compares configuration facts only) | "the save keeps exactly its genesis terms (always open)", asserted |

### Progress

| Checkpoint | Commit | State |
| --- | --- | --- |
| Frozen design + contract carried | `953f3331` (#537 later merged the same bytes; main merged in, no force-push) | done |
| N1-C1 typed, persistent shop hours | `39e9b0cd` | done |
| N1-C2 one availability judgement and disclosure | `d102ab5c` | done |
| N1-C3 Market Town hours, scenario, ARC-364 | `d0381dd2` (+ merge `4807b618`) | done |
| Hidden consumers: midnight-hosted buys, fact mirror | (this commit) | test adaptations; Godot client tests escalated (D-N1-4) |

### Independent review (red-team subagent, read-only, on the C1+C2 commits and the C3 working tree)

Verdict READY-AFTER-FIXES. Confirmed sound: every Shop sale path passes `judge_open` with the N1-I3
precedence; `Hours` normalisation and overlap completeness; additive-optional persistence and the N1-I8 branch;
`shop-stock` reads the same instant as the offers. Findings and disposition:

| # | Finding | Disposition |
| --- | --- | --- |
| R-1 MAJOR | C3 uncommitted; baselines untouched although Market Town genesis bytes move; AC-S35-8 unmeasured | C3 committed here; AC-S35-8 run on the final head (below); baselines **deferred to the primary** by the dispatch rule (report before re-recording a world golden) — open item, nightly-only |
| R-2 MINOR | N1-I7 refusal bound aggregate, interval count off by the day-0 morning, stdout parse could silently read 0 | Bound corrected to 3 × (nights + 1); every refused-buy line must parse its count (format change fails loudly); per-shop keying not possible from the run report — recorded limitation; the per-path refusal is proven in `closed.rs` |
| R-3 MINOR | CLI resume test cannot fail on behaviour | Its doc now states the discriminating part (a drift refusal would fail the resume) and points to `hours.rs`, which asserts the sale after the new closing time on a real save |
| R-4 MINOR | closed vs self-trade untested | Added to `closed.rs`: Felix's `propose-price` and `buy` offers are `shop-closed` at 23:00 and `PreconditionFailed` at 09:00 |
| R-5 NIT | byte-identity not golden-tested | Covered by the unchanged Social Café / Bodies Yard / Lakeside histories (their files untouched; the nightly baselines compare them) |
| R-6 NIT | MODULE_SPEC wording | Reworded |
| R-7 NIT | observation instant assumption | Stated in `offer.rs::shop_stock`'s doc |
| R-8 NIT | `haggle.rs` 564 lines (> 500 trigger) | Existing debt (558 on main); +6 lines here. No business-hours logic outside economy |

### Maintainability review (§7)

New: `hours.rs` (≈ 250 lines incl. tests, one concept); `sale.rs` +15, `haggle.rs` +6, `offer.rs` +6,
`component.rs` +20. No function over 50 lines added; no new abstraction beyond the `Hours` value type; ownership
unchanged (economy alone); kernel, clients and controllers untouched. Existing debt `haggle.rs` > 500 noted, not grown
materially.

### Discovery D-N1-4 — hosted Market Town begins at 00:00, when every authored shop is closed

```text
Previous assumption (§2.3):
  Closures are safe because every resident routine visits shops inside the hours.
Audit evidence:
  The targeted mineworld-cli run (below) failed ac5_takeover, ac7_many_players and milestone_c: each hosts
  Market Town and has a player buy at the café right after genesis or at the 2-day head — both midnight
  (instant 0 is local midnight, INV-TW-4). The buy offer is (correctly) refused `shop-closed`; the tests wait
  20 s for an available buy and fail. market_town, market_settlement, milestone_c and newsstand also failed on
  the test-side `shop-opened` mirror (`tests/market/mod.rs`), which refuses unknown fields by design.
Corrected understanding:
  Hosted play — tests and the packaged game — starts the town at midnight, so a player cannot buy anything
  for 5.5 world hours (≈ 27 wall minutes at scale 12). This is what Q-L1's hours mean; it was not visible in
  the residents-only audit.
Implementation consequence (bounded, test-only):
  - the mirror accepts the optional `hours` field (shape check stays strict);
  - `market::AlwaysOpen` — a scratch copy of Market Town with no `hours` lines — for the three default-run
    tests whose subject is takeover / many players / work-earn-buy, not hours. Their assertions are unchanged.
Not done (escalated): the Godot client acceptance tests that buy at the café in hosted Market Town at start
  (`client_3d_market`, `client_2d_interact`, `ac13_clients`, `demo_a`; `#[ignore]`d locally, run by the client
  lanes) will meet the same closed café. They belong to the active client lane (S34-e) and the packaged
  first-minute experience is a product decision (start the hosted day later, give the opening scene an
  open shop, or adapt the tests as above) — for the primary/operator.
Validation consequence:
  ac5_takeover 2/2, ac7_many_players 1/1, milestone_c 1/1, market_settlement 3/3 (+1 ignored), market_town 1/1,
  newsstand 6/6 PASS after the adaptations (local).
```

### Validation record (local, macOS arm64, 2026-11-27)

| Check | Head | Result |
| --- | --- | --- |
| `cargo test -p mineworld-economy -p mineworld-price-survey` | C2 tree | PASS (all targets) |
| `cargo clippy -p mineworld-economy -p mineworld-cli --all-targets -D warnings`, `cargo fmt --all --check`, `mineworld reference --check` | final tree | PASS |
| `shop_hours` 3/3 | C3 tree | PASS |
| Targeted `mineworld-cli` (21 targets touching Market Town, `--no-fail-fast`) | 4807b618 | 5 targets FAILED (D-N1-4); after the adaptations each of the 5 re-run PASS; the other 16 PASS (Godot client targets are `#[ignore]` locally — not run) |
| **AC-S35-8** (`needs_town::the_towns_sleep_at_night_and_eat_at_meal_times`, release, `--ignored`, 30 days × seeds 1/7/42, Market Town + Commute Town; projection ≤ 15 min, actual 924 s wall incl. slot wait and release build, 67 s test) | 4807b618 | **PASS** every row. Market Town: asleep 03:00 1000 ‰ (all seeds); 14:00 0 ‰; sleep 7.45 / 7.43 / 7.47 h; TV(food, ATUS) 275 / 275 / 273 ‰; longest famished 15.8 / 5.8 / 7.0 h. Later commits are test-only, so the measurement stands for the final head's behaviour |
| `scripts/baselines.txt [world market-town]` re-record | — | NOT DONE — deferred to the primary (dispatch rule); every Market Town key moves (genesis `shop-opened` bytes) |
| Packaged launcher night check (Gate2) | — | INCONCLUSIVE — prerequisite P1 |
| CI `fast` | 4807b618 | PASS (run 46081089009); re-run on the final head below |

### Coordinator rulings (2026-11-27, after the first hand-back)

1. Re-record `scripts/baselines.txt [world market-town]` in this PR (the genesis `shop-opened` change is the frozen
   design's own consequence); Market Town only; Lakeside was re-recorded by #553 and is not touched.
2. D-N1-4 (hosted day starts at 00:00 with every shop closed) goes to the operator; no product change here. The
   always-open test copies stay. **Follow-up for the client lane (S34-e):** the Godot acceptance tests that buy at
   the café in hosted Market Town at start will meet `shop-closed` — `tools/cli/tests/client_3d_market.rs`,
   `client_2d_interact.rs`, `ac13_clients.rs`, `demo_a.rs` (all `#[ignore]` locally; run by the client lanes).
   `market::AlwaysOpen` (in `tools/cli/tests/market/mod.rs`) is available to them if the operator keeps 00:00.
3. `fast` green on the final head.

### Market Town baselines re-recorded (coordinator ruling 1)

```text
Run:     ci_parity.py record --binary target/release/mineworld --root <root> --profile long, where <root> holds only
         worlds/market-town (+ entities, presentation/mineworld-default) as links into this checkout; commit 9af926e7
         (merge with main 29401a26); Darwin/arm64; 1 401 s in the shared heavy slot (projection ≤ 40 min, budget 60).
Write:   ci_parity.py baseline write <record> <copy of baselines.txt>; only the [world market-town] keys spliced back,
         with a reason line; Social Café, Bodies Yard and Lakeside untouched (Lakeside: #553).
Check:   baseline check <record> scripts/baselines.txt — market-town's 6 keys equal; the only failures are the three
         worlds the single-world record does not carry (expected).
```

| Key | Before (milestone F) | After (9af926e7) |
| --- | --- | --- |
| summary-300 | 399 4a7c7a1d… | 401 bb959647… |
| summary-1000 | 1123 4448c2d4… | 1127 8d27edd3… |
| summary-300s | 398 5074ddc0… | 400 c43a95c0… |
| facts-300s | 6135 460d89d0… | 6032 0bb704b8… |
| journal-300s | 4540 c19fd50b… | 4170 b825bc57… |
| sealed-300s | 528 e97e994d… | 263 9e90d6b6… |

The before keys date from the milestone F re-record (2026-10-20); the after keys therefore also absorb main's
Market Town drift since then (summaries +2/+4 lines), not only N1's genesis `shop-opened` bytes. A full-world
nightly record on the merged head is the cross-check.

### Review minors (coordinator, red-team `_reviews/pr552.md`)

- **N1-I7 now met, not just absent**: `shop_hours.rs::residents_meet_a_lunchtime_closure_and_neither_buy_there_nor_haunt_it`
  — a copy of Market Town with the café closed 12:00–14:00: 8 entries into the closed café over 2 days, 0 sales
  and 0 `shop-closed` refusals inside the window, 16 café sales 14:00–22:00. Mutation M5 (drop `judge_open`):
  the test fails ("sold at shop 2 at 49502 s, outside its hours") — caught. `motivated` buys nothing in Market
  Town on base content either (7 days: no `buy`, no `eat` request), so its run remains a bound on walks; a
  purchase cannot be attempted by that model without changing it (out of N1 scope).
- **Helpers deduplicated**: `tools/cli/tests/market/mod.rs::MarketCopy` (`always_open`, `with_hours`) replaces
  `AlwaysOpen` and `shop_hours.rs`'s private copy-and-strip.
- **Locale**: `reason.shop-closed` in `clients/shared/settings/locale/en.po` ("the shop is closed") and
  `zh_Hans.po` ("店铺已打烊"); `messages.pot` regenerated (`MINEWORLD_WRITE_POT=1`); `mineworld-acceptance
  --test client_text` 6/6 PASS.

### Operator ruling on D-N1-4 (2026-11-27, relayed by the coordinator) — audit and material stop

Ruling: "新世界早上 7 点开始" — new worlds begin at 07:00, not 00:00.

**Audit (head 125b98fc, main a8a74659).** The genesis instant is not authored anywhere: every host hard-codes
`WorldTime::EPOCH` (instant 0 = local midnight of the calendar epoch, `INV-TW-4`) — `tools/cli/src/run.rs`
`Begun::new` (l. 318), `server/src/host/config.rs` `HostConfig::epoch` default (l. 96, used by `serve.rs` to create
a save and to load an ephemeral world), `tools/cli/src/create.rs` l. 72, and the inspection paths
(`main.rs` l. 776, `biography.rs`, `packs.rs`, `perceived.rs`). Resume reads genesis from the save. `run --days N`
already counts from genesis (`run.rs` l. 132). `world.yaml`'s only time key is `hosting: time_scale` (host
pacing, "never seeded, ignored by `run`", `ARC-69` item 9), so a start time does not belong there.

**Smallest correct change (proposed, not implemented).**
1. A new optional `world.yaml` key `begins: "HH:MM"` (schedule's `TimeOfDay` convention), the time of day of
   genesis on day 0; absent = `"00:00"` (today's behaviour, no world's bytes move). Owned by `worldpack`
   (`format.rs` field + `WorldPack::begins()`), documented in `MODULE_SPEC.md` beside `hosting:`, recorded as a
   new ARC (amends no invariant: midnights stay multiples of 86 400 s; genesis simply need not be one).
2. Every host that **creates** a world uses `pack.begins()` instead of `WorldTime::EPOCH`: `run.rs`,
   `serve.rs`/`HostConfig` (when creating or loading ephemeral), `create.rs`; the inspection paths likewise.
3. Content: `worlds/{market-town,social-cafe,lakeside}/world.yaml` `begins: "07:00"`; Bodies Yard unchanged.

**Why this stops here (contract N1 MATERIAL STOP; CLAUDE.md §2.2, §3.1).**
- It adds a public `world.yaml` contract outside N1's frozen scope (N1-C1…C3 touch economy and Market Town
  organizations only); a contract addition needs its design text and ARC before code.
- Ripple measured by audit: three worlds' baselines move (three long records ≈ 25 min each ≈ 75 min, above N1's
  60-min heavy budget); tests that assert a quiet first hour after genesis (`ac5_takeover`, `milestone_c` via
  `fixture::assert_quiet_in(…, 0, 3600)`) break at 07:00, where Bob, Grace, Carol and Ivan's routine boundaries
  fall, and need reworking, not a constant change; AC-S35-8 must be re-measured (the first night is gone);
  ~30 test files load worlds at `EPOCH` in memory and need a per-file audit; the Godot café-buy tests
  (`client_3d_market`, `client_2d_interact`, `ac13_clients`, `demo_a`) are the ruling's beneficiaries and must be
  run in a heavy slot.
- Recommendation: merge N1 as is (its `MarketCopy` test copies keep the three Rust tests honest), and open a
  small follow-up PR "world start time" with the design above (one commit for the key + hosts, one for content
  and goldens), budget ≈ 2 h heavy. Alternative, if the operator wants it inside #552: approve the scope and a
  2 h heavy budget, and this session continues.

### Merge with main a2be71e4 (after #553 Lakeside, #555 FE-a needs v2, #544 …) — Market Town re-recorded again

Merged without conflict (no rebase). Other worlds' sections are main's. `[world market-town]` re-recorded from a
long-profile record of the merged tree (`ae34d202`, Market Town only, 1 674 s) and written by `baseline write`:

| Key | #552 before merge | After merge (ae34d202) |
| --- | --- | --- |
| summary-300 | 401 bb959647… | 401 65c42943… |
| summary-1000 | 1127 8d27edd3… | 1127 0264a9eb… |
| summary-300s | 400 c43a95c0… | 400 a357530d… |
| facts-300s | 6032 0bb704b8… | unchanged |
| journal-300s | 4170 b825bc57… | unchanged |
| sealed-300s | 263 9e90d6b6… | 263 6867e8ea… |

On the merged tree: economy `closed` 5/5, `hours` 4/4; `shop_hours` 4/4; `ac5_takeover` 2/2, `ac7_many_players`
1/1, `milestone_c` 1/1, `newsstand` 6/6 PASS. AC-S35-8 re-run (release, `ae34d202`): PASS, every row as before
(Market Town 1000 ‰ at 03:00, 0 ‰ at 14:00, 7.45 / 7.43 / 7.47 h, TV 275 / 275 / 273 ‰; Commute Town PASS).

## 12. N2 execution ledger (implementation session, 2026-11-27)

```text
Branch / worktree:   mvp0/pr-nightlife-n2 @ /Users/yuema137/mineworld-worktrees/impl-nightlife-n2 (the contract names
                     feat/nightlife-n2-sleep-advance; the primary's dispatch named mvp0/pr-nightlife-n2 — D-N2-0, name only)
Implementation base: origin/main bdb83457 (N1 #552, launcher P2 #549 and P3 #561 merged; #564 world start 07:00 not
                     depended on). Seams re-audited on bdb83457: sleep, rule/motivated controllers, server runtime/hosted/
                     seats/admin/control/delivery/world, persistence host journal, systems/installed — as §2.2 states.
Handoff:             .structured-coding/plans/mvp0/handoff-nightlife-n2.md
Cargo target:        /Users/yuema137/mineworld-worktrees/_targets/nightlife-n2 (own; heavy commands through with-slot.sh)
```

### Decisions and bounded deviations

| ID | Question | Evidence | Decision |
| --- | --- | --- | --- |
| D-N2-0 | Branch name | dispatch from the primary | `mvp0/pr-nightlife-n2`, one worktree, one session |
| D-N2-1 | Name and unit of the morning parameter | `parameters!` admits integer bounds only (`sdk/rust/src/interactions/section.rs`) | `morning_minute: u16 = 420, 0 ..= 1439` (minute of the day), as N2-I2 states |
| D-N2-2 | Version bump for the morning (N2-I14) | `parameters!`'s full struct has no serde default, so an old resolved payload lacks a field; `ARC-370` bumped `needs` the same way; `kernel/src/system.rs` "a system that changes the schema of state it owns raises this number" | `SleepSystem` 2, `CONFIGURED_SCHEMA_VERSION` 2, `COMPONENT_SCHEMA_VERSION` 2. Only Market Town configures `sleep` (Commute Town, a test world, installs it unconfigured: its saves meet `PersistedSystemOutdated`) |
| D-N2-3 | Pre-N2 save fixture | the design asks for a Market Town fixture; `tools/cli/tests/fixtures/pre-fe-save` is the precedent | a real genesis-only Market Town save from the base binary (999 424 bytes, `fixtures/pre-n2-market-town/SOURCE.md`) |
| D-N2-4 | Rhythm regression's form ("same decision trace as the base") | a two-day run is 4 s; the base binary was built before any edit | a frozen copy of the base build's two-day summary (`run-seed-7-days-2.txt`) compared line for line by `sleep_until.rs`; the journal-row identity (below) recorded once as evidence; the 300-day `journal-300s` key is the long cross-check |
| D-N2-5 | Refused `sleep-until` offers | validate's order | refused offers are parametric (no `at`); only an available offer carries a payload |
| D-N2-6 | N2-I13's "the next slice starts only after the following sweep has drained it" (C3), recorded before C2/C3 code per the coordinator (2026-11-27) | `runtime/delivery.rs`: the world thread never waits for a client (`try_send` only; `NETWORKING.md` §4); a blocking "wait until drained" would make the world thread wait on a socket, which step-12 I-11 forbids | **Bounded deviation: the drain condition is a non-blocking check.** Before posting each continuation the world thread reads the sleeper's queue depth (its waiting perceived facts and its channel's used capacity, `Sender::max_capacity() − capacity()`); at or above half the bound it does not post a continuation and waits for nothing — the next ticker `Sweep` drains with `try_send` as today and then re-checks and re-posts. No thread blocks, delivery's bounds and drop/`lagged` rules are unchanged, and a `lagged` release still ends the advance `disconnected { lagged }`. Recorded high-water mark per N2-C3 item 4 |
| D-N2-7 | Where the `AdvanceStop` trait lives (N2-I4) | `mineworld-contracts` depends on no kernel (the adapter must read `&World`); `mineworld-sdk` is domain-free, already depends on `mineworld-kernel`, is depended on by every pack and by `cognition/decision`; the kernel is frozen | `mineworld-sdk` (`sdk/rust/src/advance.rs`): trait, one process-wide write-once catalog (`register_stops`, as `ARC-62` catalogs do), lookup by name. The server gains a `mineworld-sdk` dependency and names no pack |
| D-N2-9 | Wire spelling of the C2 refusals | every existing wire code is `snake_case` (`RefusalCode`, `fast_forward_solo_only`, `world_stopped`); the admin bearer check answers every permission failure `401 unauthorized` after 500 ms (`PROTOCOL.md` §11.1) | the design's kebab names are written `snake_case` (`not_solo`, `other_controller_connected`, …); `unauthenticated` **is** the existing `401 unauthorized` — no second code. `advance_in_progress` is a new `RefusalCode` (WS) and a `409` (admin) |
| D-N2-10 | The instant on operation records and `interrupted` | the world may advance in memory past its last commit when nothing fires; a restart resumes at the committed instant | **Superseded 2026-11-28 (red-team #582 F1; see "D-N2-10 (revised)" below):** persisted records carry the durable instant (`committed_at`, the head revision's), so instants never decrease across a restart; the read-side `interrupted` exemption stays as tolerance. *Original (wrong):* records carried `world.now()`, which an idle advance moves past the last commit |
| D-N2-17 | The `sleep-until` menu label (N2-C4, accepted by the red-team re-review N4) | both clients' menu label builders pass names only, no formatted argument | "Sleep until morning" without the clock time; the offer is complete with the server's `at`, and the asleep row shows the alarm. Follow-up: show the offered `at` once the label builders accept a formatted argument (a world's `morning_minute` need not be 07:00). Recorded for the operator's milestone review by the coordinator |
| D-N2-11 | The external agent adapter (`clients/agent`) and `advance_in_progress` | its join-refusal vocabulary is a closed `Literal`; an unknown code maps to `protocol_violation` (`player.py::_join_code`) | not extended in N2 (out of scope; an outside agent seated in a solo world already refuses the advance by N2-I3). Follow-up if an agent may join a sleeping solo world mid-advance |
| D-N2-12 | Where the oracle runs (N2-I6) | the Market Town composition and its hosted adapter (`tools/cli/src/hosted.rs`) exist only in the `mineworld` binary, which has no injected wall clock; `mineworld-server` tests drive `new_at`/`tick_at` but compose no pack | **Bounded deviation:** exact parity is proved in `mineworld-server` on a synthetic night (stub rest Process with a horizon, hosted probes on two cadences scheduling kernel work, 120 same-instant fact ties, an early wake at a kernel instant), byte for byte against the frozen ordinary-host fixture; the Market Town night is proved through the binary for behaviour (07:00 alarm, residents' strides and processes, scale unchanged) and speed, not parity. The loop and the ordinary tick share one step (`step_to`), so Market Town parity reduces to visiting the same instants, which the synthetic test and mutations M2–M4 pin. Raise if Market Town byte parity is required: it needs a test-only driven host in the binary |
| D-N2-13 | Order of the wake check | a sleeper's own `wake` between slices must end it at the boundary (N2-I12) | the occurrence is checked at the start of every slice as well as after every instant; the sleeper's `submit` during an advance is dispatched at `world.now()` |
| D-N2-14 | No horizon and nothing due | the trait allows `horizon = None`; with nothing scheduled the loop could not move | ends `stopped` (nothing could ever end the state) — never `woke` while it holds; a seat that stays due without being consulted moves the cursor one second, never spins |
| D-N2-15 | `EndReason::NotYetExecutable` | C2's placeholder only; never in a shipped save | removed with the branch (no compatibility debt, `CLAUDE.md` §4 rule 12); the pinned-bytes test now pins `disconnected/lagged` |
| D-N2-16 | Speed build | contract: release build; the workspace's `dev` profile is `opt-level = 1` with debug assertions (`ARC-30`) | measured in the `dev` profile through the binary — a stricter bound than release — so no release build was spent |
| D-N2-8 | Main merged into the branch (2026-11-27, after the disk-full stop) | `origin/main` 805498ce: #564 (worlds begin at their authored time, Market Town 07:00, ARC-371) and #568 | merged cleanly; C1 targets re-run on the merge (evidence below); C1's frozen two-day summary and pre-N2 fixture re-checked against the 07:00 start |

### N2-C1 evidence (local, macOS arm64, 2026-11-27)

| Check | Result |
| --- | --- |
| `cargo test -p mineworld-sleep` (all targets incl. new `until` 10/10) | PASS |
| `cargo test -p mineworld-rule-controller -p mineworld-motivated` | PASS (50 + 90 lib tests) |
| `cargo test -p mineworld-cli --test sleep_until --test sleep_sections --test needs_sections --test food_energy --test shop_hours` | PASS (2, 2, 6, 7, 4) |
| `cargo clippy -p mineworld-sleep -p mineworld-rule-controller -p mineworld-motivated -p mineworld-cli --all-targets -D warnings`; `cargo fmt --all --check`; `mineworld reference --check docs/reference` | PASS |
| Rhythm regression, base `bdb83457` binary vs this tree: `mineworld run worlds/market-town --headless --seed 7 --days 2 --save …` | summary identical except the save path, wall time and fact fingerprint (the configuration fact); **all 6 458 journal rows after genesis byte-identical** (`sqlite3 … select revision, at, action_id, hex(entry) from journal where revision > 1`, sha256 `da2935d1…` both) |
| Counterfactual (F1): the same run with `sleep-until` removed from `DECIDED_BY_NAME` | differs: revision 6 564 vs 6 459; `sleep-until accepted 6`, `sleep accepted 27` (base 33) — the exclusion is load-bearing |
| Mutation M1: `may_sleep` skips the place rule for `sleep-until` | `until.rs` 2 tests FAIL (caught) |
| Long records (baselines re-record + AC-S35-8) | NOT RUN yet — once on the final head (§7, contract budget) |

### Merge of `origin/main` 805498ce (D-N2-8), C1 re-checked (local, macOS arm64, 2026-11-28)

| Check | Result |
| --- | --- |
| `sleep_until::residents_decide_exactly_as_before_sleep_until` against the bdb83457 summary | FAIL as expected: #564 begins Market Town at 07:00 and moves every resident's day (revision 6 743 vs 6 459) |
| Base re-recorded from `origin/main` 805498ce's binary (temporary worktree + cloned target, both removed); `run-seed-7-days-2.txt` sha256 `d9e49fd2…`, `SOURCE.md` updated | done |
| `cargo test -p mineworld-cli --test sleep_until` on the merge | PASS (2/2) |
| Journal-row identity, base 805498ce binary vs this tree, `run … --seed 7 --days 2` | **6 742 rows after genesis byte-identical** (sha256 `747047f6…` both) |
| `cargo test -p mineworld-cli --test sleep_sections --test host_clock` | PASS (2, 5) |

### N2-C2 evidence (local, macOS arm64, 2026-11-28)

| Check | Result |
| --- | --- |
| `cargo test -p mineworld-server` (lib incl. `runtime::advance::tests` 7/7; integration incl. `admin` 8/8 with the new advance-route test) | PASS (all targets, 0 failed) |
| `cargo test -p mineworld-persistence` (incl. new `host_operations` 3/3, `operation` unit 1/1; `host_journal`, `save`, `retention`, `kill_and_resume` unchanged) | PASS |
| `cargo test -p mineworld-sleep` (incl. `until::the_advance_stop_identifies_a_sleep_its_alarm_and_its_end`) | PASS (11/11 in `until`) |
| `cargo test -p mineworld-installed-systems -p mineworld-sdk` (extension lines 6, guard passes) | PASS |
| `cargo test -p mineworld-cli --test advance` (real binary, Market Town: real adapter found by name → `not_asleep`; `unknown_adapter`; asleep → `stopped/not_yet_executable`, revision unchanged; repeat, conflict; kill → restart → same status by id; shared host → `not_solo`, nothing recorded) | PASS (2/2) |
| `cargo clippy -p mineworld-server -p mineworld-persistence -p mineworld-sleep -p mineworld-sdk -p mineworld-installed-systems --all-targets -D warnings`; `cargo fmt --all`; `cargo check --workspace --all-targets`; `mineworld reference --check docs/reference` | PASS |
| Remote CI | NOT RUN (no push yet) |

Maintainability (§7): `runtime.rs` 509 → 533 (+24: two fields, the startup close, three guard lines; the operation
logic lives in `runtime/advance.rs`, 343 lines incl. docs); `admin.rs` 348 → 465 (three thin routes and their view;
under the 500 review line); `control.rs` +40 (the N2-I12 guard). `persistence/src/sqlite.rs` host journal and host
operations now share `append_lazy`/`lazy_rows` (no duplicated SQL). Two `#[expect(dead_code)]` fields on `Running`
(the adapter, occurrence and sleeper) are read by C3's loop and go with it. No new dependency beyond the server's
use of the workspace's own `mineworld-sdk` (D-N2-7).

### N2-C3 evidence (local, macOS arm64, 2026-11-28)

| Check | Result |
| --- | --- |
| Oracle frozen first (commit 75645621, ordinary host only); re-frozen once from the ordinary host when the nudge became a kernel-instant wake so that M3 could fail (`night-nudged` now ends 85 809) | sha256 `a25e1d85…` (whole, 719 facts, 781 consults, 120 same-instant fact ties) |
| `cargo test -p mineworld-server --lib advance` (parity 7, admission/lifecycle 8) | PASS 15/15 |
| Mutations: M2 next instant = horizon; M3 kernel instants skipped; M4 wake checked only at slice end | each FAIL parity (caught) |
| `cargo test -p mineworld-server -p mineworld-persistence` (all targets) | PASS |
| `cargo test -p mineworld-cli --test advance` — Market Town `--town --solo`, Carol by the `sleep-until` offer 23:01 → 07:00:00 | PASS; **1.13 s wall** for 2 392 instants in 104 slices (40 wall minutes at 12×), high-water 0, 0 yields; a second run 1.15 s / 1 987 instants; an earlier run woke at 06:21 (a resident's talk — a real early wake, ended `woke` there) |
| `cargo test -p mineworld-cli --test host_clock --test sleep_until --test admin --test server_command` | PASS |
| clippy `-D warnings` (server, persistence, cli), fmt | PASS |
| Remote CI | pending (PR opened on C3) |

Maintainability (§7): `runtime.rs` 533 → 553 (`step_to` extraction, the continuation field, the submit instant);
the loop is `runtime/advance/slice.rs` (241 lines with docs); `advance.rs` 364. Test support
`advance/town.rs` is test-only. Finding for review: a sleeper's client that stops reading stalls the advance
indefinitely (D-N2-6 by design: never released for speed); cancel or disconnect ends it.

### Red-team review of C1–C3 (`_reviews/pr582.md`, head 1bb69314, verdict BLOCK) — disposition (2026-11-28)

| # | Finding | Disposition |
| --- | --- | --- |
| F1 HIGH | Operation records stamped with the in-memory `world.now()`, which runs past the last commit through idle instants (`ARC-25`); cancel/disconnect at such an instant → kill → restart at the durable instant → a new advance records an earlier instant → the save is refused `Damaged` at the next open | **Fixed.** Persisted records carry `PersistentWorld::committed_at()` (new accessor: the head revision's instant), so every record's instant is the durable one and the history is non-decreasing across any restart (`runtime/advance.rs::record_operation`). D-N2-10 revised (below); `PROTOCOL.md` §11.4 and `ARC-374` item 4 amended. Regression: `advance::tests::an_end_after_idle_instants_then_a_kill_and_a_new_advance_leaves_a_save_that_opens` (idle eight hours, cancel, kill, reopen, second advance, kill, reopen → opens, four records at the durable instant, `verify` passes) |
| F2 MED | Full-channel continuation untested | **Fixed.** `parity::a_full_command_channel_defers_the_next_slice_to_the_sweep`: capacity-1 channel filled by a busy host before the slice runs → `awaiting_sweep`, nothing else posted, the next `tick_at` re-posts, the night equals `night-whole` |
| F3 LOW-MED | Market Town binary test asserts less than the ledger claimed | **Fixed / wording corrected.** `tools/cli/tests/advance.rs` now asserts the residents' night reached the save (head revision +100 or more across the advance) and `0 nudged`. "Alarm at target 07:00:00" is one run's evidence (the C3 run), not an assertion: the binary test asserts *never past the alarm*; exact stop-at-the-alarm is asserted by the stub parity (`DAWN` exactly) |
| D-N2-12 | Stub oracle: add a controller whose cadence follows its answers | **Done.** `town.rs::Walker` (next consult +7 s after an even action id, +19 s otherwise) replaces the `watch` lattice under `Setup { walker: true }`; `night-walker.txt` frozen **from the ordinary host** (`MINEWORLD_WRITE_FIXTURES=1`, the oracle path only); `parity::a_cadence_that_follows_its_answers_is_still_the_oracle_night` — the advance equals it byte for byte |
| F4 LOW | A stale slice could start a second chain | **Fixed.** `Command::AdvanceSlice(OperationId)`; a slice for another operation runs nothing (asserted in the F2 test) |
| F5 LOW | +1 s nudge only in the advance | **Counted.** `Progress.nudged`, printed in the operator line; the Market Town test asserts `0 nudged`. The permanently-due-seat stub test is left as a follow-up (termination is bounded by the horizon; no false `woke` by construction: the end is judged by the adapter) |
| F6 LOW | In-tree Python clients' closed vocabularies | Recorded with D-N2-11: `cognition/lm-controller` (`seat.py`, `failures.py`) as well as `clients/agent` meet `advance_in_progress` as unknown; follow-up with the dialogue lane (Q-L4 A makes it rare: an LM seat already refuses the advance) |
| F7 NIT | `AdvanceOutcome::Stopped` doc stale | Fixed; the `PROTOCOL.md` §11.2 example no longer shows `not_yet_executable` |

**D-N2-10 (revised 2026-11-28, F1).** Persisted operation records carry the durable instant (the head revision's,
`committed_at`), not `world.now()`. Previous assumption: the in-memory instant, with an `interrupted` end allowed
to go back. Audit: idle advances are not revisions (`persistence/src/world.rs::advance_to`, `checkpoint`); a
restart resumes at the head's instant; only `interrupted` was exempted, so any other end at an idle instant
followed by a crash and a new start broke coherence. Consequence: every record is non-decreasing by construction;
the read-side `interrupted` exemption remains as harmless tolerance. An ephemeral world (no save) keeps
`world.now()`.

Evidence (local, macOS arm64, 2026-11-28, on the fix tree): `cargo test -p mineworld-server --lib advance` 18/18
PASS (incl. the F1 regression, the F2 full-channel test with the F4 stale-slice assertion, the walker parity);
`cargo test -p mineworld-persistence` PASS; `cargo test -p mineworld-cli --test advance` 3/3 PASS (F3/F5
assertions); clippy `-p mineworld-server -p mineworld-persistence -p mineworld-cli --all-targets -D warnings` PASS;
fmt PASS. `night-walker.txt` frozen from the ordinary host only (2 217 lines, 599 walker consults at varying
7/19 s steps). Mutation F1 (stamp `world.now()` again): **NOT RUN** — the heavy slots stayed occupied by other
lanes for over an hour; the regression is written to the red-team's exact sequence and asserts the durable
instant on all four records, which the mutation would violate (the cancelled end would be at 28 800 s).

### N2-C4 evidence (local, macOS arm64, 2026-11-28)

| Check | Result |
| --- | --- |
| `godot --headless --path clients/shared --script res://checks/host_check.gd` (58 checks, incl. the advance module's: no token, start body/fresh id, poll, deferred cancel, ended/refusal wording, reconnect never re-submits, only an accepted `sleep-until` starts) | PASS |
| `cargo test -p mineworld-acceptance --test client_text` | FAIL only on `loading.*` "is not a key" — **pre-existing on the branch base** (#548's family, already added to `KEY_FAMILIES` on `origin/main`); no finding about any N2 key. `messages.pot` regenerated (`MINEWORLD_WRITE_POT=1`). After merging `origin/main` (cff82dc4): **PASS 6/6**; `cargo test -p mineworld-server --lib advance` 18/18 PASS; `cargo clippy -p mineworld-cli --all-targets -D warnings` PASS |
| Gate2 2D (`tools/cli/tests/client_advance.rs`, 3 `#[ignore]` tests, real binary + headless Godot 4.7.2, `--solo --town` Market Town, day at 3600× to 23:00 then 12×; Carol walked home by a test connection that then leaves) | **PASS 3/3** (66.5 s, one slot; log `_reviews/n2c4-gate2.log`). Morning: the client chose `sleep-until`, saw the advance running with its panel row and "Stop fast-forward", ended `woke`; server status `woke`; clock 111 627 s (07:00:27, the alarm 07:00 plus the clock running on), scale 12, not paused — **4.5 s wall including the client** for a 40-wall-minute night. Stop: `cancelled` on both sides, still asleep, then got up through her own `wake` offer. Second client (Bob connected): `ui.night.unavailable.other_controller_connected`, the operation unknown to the server (404, nothing recorded). First attempt FAILED on a fixture precondition (Carol in the street at 23:00 → `sleep-until` refused by the place rule); fixed in the test (walk home first), not in the product |
| Gate2 3D (`client_advance.rs` `the_3d_…` ×2; `slice_probe_market.gd` gains 13b's `optional` choose, `await` offered/component and `advance` steps) | **PASS 2/2** (priority slot, 2026-11-29). Morning: B menu → `sleep-until`, the advance seen running with the needs HUD's `ui.night.hint` line, ended `woke`; server `woke`; clock ≤ 07:02, scale 12. Stop (`MineWorldAdvance.cancel`, the World tab button's call): `cancelled` both sides, still asleep, then up by the `wake` offer |
| Kill during a client's advance → reopen → `interrupted` (`a_host_killed_during_the_advance_reopens_it_interrupted`, 2D) | **PASS**: SIGKILL while the client showed it running; the restarted host recorded `interrupted`; the reconnected client read it by the **same** id (`ui.night.ended.interrupted`), sent no second start. Also at the server and binary level (`advance::tests`, `tools/cli/tests/advance.rs`) |
| Re-review N5/N6 | `advance.gd`: a `404 unknown_operation` while running ends the reading (`host_check` case added, PASS). `carol_home` now waits for the world's own precondition (`sleep-until` offered available) and names it on a timeout |
| F1 mutation (stamp `world.now()` again) | **caught**: the regression FAILS with `Damaged { "host operation record 3 is not coherent: its instant is earlier than the record before it" }` (log `_reviews/n2c4-mutation-f1.log`); the red team reproduced it independently |
| Final Gate2 run (all 6 `client_advance` tests, host_check, clippy `-p mineworld-cli --tests -D warnings`) | PASS, 210.7 s in one priority slot (log `_reviews/n2c4-gate2-final.log`); Gate2 total for N2-C4 ≈ 9 min, within 60 |

### Red-team re-review at d92aec67 (`_reviews/n2-582-rereview.md`, PASS-WITH-NOTES) — disposition (2026-11-29)

| # | Disposition |
| --- | --- |
| N1 MEDIUM (pre-existing): host-journal `PacingChange` records stamped with the in-memory instant (same class as F1) | Not N2 scope; filed as **#602** with the file:line evidence; follow-up PR after #582: a reproducing test first, then the F1 approach or `record_host`/`record_operation` deriving the instant themselves |
| N2 LOW: `verify` could catch an F1 regression | Covered by the existing coherence check in `verify` (the regression asserts `verify` passes); no change |
| N3 LOW: D-N2-10 row stale | Amended in place (marked superseded, pointing to the revision) |
| N4 LOW: D-N2-17 not in the table | Row added |
| N5 LOW: `404 unknown_operation` polled forever | Fixed in `advance.gd`; `host_check` case. `STARTS` coupling and the "(B)" in `ui.night.hint`: accepted as noted (a trigger, not a rule; follow-up: an offer-carried hint) |
| N6 LOW: evidence gaps | 3D Gate2 run (PASS 2/2); kill during a client's advance run (PASS); `carol_home` asserts its precondition; F5 permanently-due-seat stub test stays a follow-up |

### Merge of `origin/main` 9d8ef203 (after #551 S34-d1, #639 D-d1-4) — prepared for the baseline re-record (2026-11-30)

Merged as 12ca8636. Conflicts, each resolved by keeping both sides: `DECIDED_BY_NAME` in the paced rule (N2's
`SleepUntil` beside S34-d1's `sit` and `stand`, now 13 entries); the motivated model's offered-choice filter (both
exclusions); `docs/decisions/ARC-69.md` (the 2026-11-27 ARC-374 note and #602's 2026-11-29 note, in date order).

Local, macOS arm64, release, one priority slot (`_targets/nightlife-n2`):

| Check | Result |
| --- | --- |
| `cargo fmt --check`; clippy `-D warnings` (cli, rule-controller, motivated, server; all targets) | PASS |
| rule-controller 98, motivated 56, sleep, persistence (all targets) | PASS |
| `mineworld-server` (all targets, incl. `advance`) | PASS |
| cli: sleep_until, sleep_sections, needs_sections, food_energy, shop_hours, advance 3/3, host_clock, admin, server_command, decisions 7/7, activity_length, market_town (ASRB 1/1) | PASS |
| cli `posture_life` | PASS after re-recording the Market Town no-posture fixture (below) |
| `mineworld-acceptance --test client_text` | PASS 6/6 |
| **AC-S35-8** `needs_town::the_towns_sleep_at_night_and_eat_at_meal_times` (`--ignored`) | **PASS** every row. Market Town seeds 1/7/42: asleep 03:00 1000 ‰, 14:00 0 ‰; sleep 7.45 / 7.46 / 7.48 h; TV 281 / 242 / 263 ‰; longest famished 7.3 / 15.2 / 15.2 h. Commute Town seeds 1/7: sleep 7.13 h, longest famished 0.2 / 0.4 h |
| `needs_town` others: `market_town_without_the_packs_is_the_base_town`, `motivated_towns_sleep_by_the_two_process_model_and_go_for_food` | FAIL — **pre-existing on main**: the same two tests fail identically on main 9d8ef203 (motivated towns eat 0 meals; sleep 9.73 h), run in the same session; not this PR's |
| Gate2 `client_advance` (`--ignored`, 2D + 3D, headless Godot) | PASS 6/6 (55 s) |

- No-posture fixture (AC-d-6, D-d1-2): `market-town-seed-7-3-days.txt` re-recorded with
  `MINEWORLD_WRITE_NO_POSTURE=1`; every count is unchanged and only the history fingerprint moves (this PR's
  history bytes, as the baselines). Social Café and Lakeside unchanged.
- `scripts/baselines.txt`: **not re-recorded yet** — held by the coordinator until #605's baselines are on main.

### Baselines re-recorded after #605 (coordinator: N2's turn in the queue, 2026-11-30)

Merged origin/main 88b338a5 (#605 bodies v10; f77f4e45), then 3b9e34c5 (CI scripts only; c9f84c29). Local, macOS
arm64, CAST_PRIORITY=1:

- `ci_parity.py record --profile long` of f77f4e45 (3 487 s), `baseline write`, one `reason N2 #582` line:
  **only `[world market-town]` moves**, and only `summary-300`, `summary-1000`, `summary-300s` and `sealed-300s`;
  `facts-300s` and `journal-300s` are equal; bodies-yard, lakeside and social-cafe are equal to main's (#605) sections.
  `baseline check` of the record against the written file: PASS.
- Explanation, checked: a 300-day Market Town run (seed 7) of main 3b9e34c5 and of this head prints the same summary
  except the `history … fingerprint` line (every count equal: 1 595 768 facts both). That is N2's prediction —
  residents decide exactly as before (`sleep-until` is in `DECIDED_BY_NAME` and excluded by the motivated model), while
  the genesis carries sleep SystemVersion 2 and Market Town's `configure/sleep.yaml` morning. Genesis lies in sealed
  block 1, so `sealed-300s` moves and the live-tail digests do not. No key moves beyond that prediction.
- On f77f4e45: `decisions` 7/7 PASS (golden unchanged); `posture_life` 7 PASS (1 ignored); **AC-S35-8 PASS** every row
  (Market Town seeds 1/7/42: asleep 03:00 1000 ‰, 14:00 0 ‰; sleep 7.45 / 7.46 / 7.48 h; TV 281 / 242 / 263 ‰; longest
  famished 7.3 / 15.2 / 15.2 h; Commute Town sleep 7.13 h, longest famished ≤ 0.4 h).

### Final head — AC-S35-8 re-run and ready (2026-11-30)

- **AC-S35-8** `needs_town::the_towns_sleep_at_night_and_eat_at_meal_times` (release, `--ignored`, priority slot) on
  **3f1316b2**: **PASS**, 1/1 test, every row (92 s). Market Town seeds 1/7/42: asleep 03:00 1000 ‰, 14:00 0 ‰; sleep
  7.45 / 7.46 / 7.48 h; TV(food, ATUS) 281 / 242 / 263 ‰; longest famished 7.3 / 15.2 / 15.2 h. Commute Town seeds
  1/7/42: asleep 03:00 1000 ‰, 14:00 0 ‰; sleep 7.13 h; TV 268 / 273 / 262 ‰; longest famished 0.2 / 0.4 / 0.4 h.
- Stale boxes closed with their evidence (N1-C3 long records, N2-C1 long records, the independent-review boxes of
  N2-C1 … N2-C4 pointing to `_reviews/pr582.md` and `_reviews/n2-582-rereview.md`); N1-C3's packaged launcher night
  check was first marked DEFERRED to P1, then run for 2D at the coordinator's request (next section). 84afe082's `advance.gd` / `host_check.gd` edits and
  a `sleep-until` mutation are with the red team on the final head.
- Remote CI on the final head: not recorded here (the coordinator's gate).

### Packaged 2D night check (N1-C3 Gate2; coordinator, 2026-11-30)

The operator will play a packaged 2D Market Town night in the MVP trial, so the packaged check runs now for 2D.
Local, macOS arm64, one priority slot. Evidence folder: `/Users/yuema137/mineworld-worktrees/_reviews/n2-packaged-night/`.

1. **Bundle.** `scripts/package.py assemble --clients 2d --no-archive` on d5b25d25 (7 min 21 s): `MineWorld-0.1.0-
   macos-universal`, `BUNDLE.toml` commit d5b25d25, universal server `runtime/mineworld`, the shared Godot runtime
   with `clients/mineworld-2d.pck`, `runtime/worlds/market-town`; contents and budget checks passed (the script's own).
2. **Night, packaged.** N2-C4's 2D Gate2 (`tools/cli/tests/client_advance.rs`) pointed at the bundle by a local,
   uncommitted harness patch (`packaged-night-harness.patch`: the bundle's server, its `runtime/worlds/market-town`,
   and its runtime executable with `-- --client=2d --root=<runtime> --settings=none` in place of `godot --path
   clients/2d`; nothing else changed): `--solo --town` Market Town, the day fast to 23:00 then 12×, Carol at home, the
   admin token in the client's environment only (as the launcher hands it). **PASS 4/4** (87 s): the 2D client sleeps
   until morning and the night runs fast; it stops the fast-forward and stays asleep; a second client makes the
   fast-forward unavailable by name; a host killed during the advance reopens it `interrupted`. A verbose re-run of the
   morning case shows the packaged runtime mounting `clients/mineworld-2d.pck` and drawing from the bundle's
   `runtime/presentation`; the advance ended `woke` (server status `woke`), clock 109 875 s (an early wake before the
   07:00 alarm, which the test admits), 4.6 s wall for the night including the client. The patch was reverted; the
   tree is unchanged.
3. **Launcher hand-off.** `cargo test -p mineworld-launch --test launcher -- market_town_by_default played_town`:
   **PASS 2/2** — 2D starts Market Town by default with `--solo` when one player plays alone, and the played client
   gets a fresh per-run admin token in its environment only (never argv, never output).
4. **Scope of the claim.** The night runs on the packaged server, packaged 2D client and packaged world; the launcher
   process itself is covered by (3) with a renderer stub, not driven through a whole night. The seat is Carol (the
   Gate2 fixture); the launcher's default 2D seat is the visitor. 3D and Both remain DEFERRED to the Q-LS7 gate (line
   455). Build caches and the bundle were deleted afterwards.

### The launcher's default 2D seat can sleep until morning (coordinator, 2026-11-30)

Question: the launcher's default 2D seat in Market Town is `visitor` (`tools/launch/src/config.rs`); is `sleep-until`
offered anywhere the visitor can reach? Answer: **yes — PASS, no fix needed.**

- Rule (static): Market Town's `configure/sleep.yaml` writes no place rule, so the sleep pack's own rule holds — sleep
  (and `sleep-until`, `ARC-373`) at any place tagged `residential` (`systems/sleep/src/place.rs`), for any person, not
  only its residents. In Market Town that is The Flats (`places/apartments.yaml`: `apartments`, `residential`), one
  door off the street; no world rule restricts entry.
- Run (headless, this head's release binary, priority slot): a local probe (not committed; kept with its log in
  `_reviews/n2-packaged-night/visitor_night_probe.rs`, `visitor-probe.log`) starts `server market-town --town --solo`,
  runs the day fast to 23:00, joins as `visitor` and walks door by door toward a `residential` place: at 23:00 the
  visitor is in the café (place 2): `sleep` and `sleep-until` offered **unavailable**; the street (8): unavailable;
  The Flats (1), reached in two walks: `sleep` and `sleep-until` offered **available**. 1/1 PASS, 20 s.
- Consequence for the trial: as the visitor, the player walks to The Flats (west end of the street) to sleep to
  morning; elsewhere the night menu offers it unavailable. The advance itself is the same path as Carol's (packaged
  2D night check above).

### Red-team re-review items (coordinator, 2026-11-30): surviving mutation and kill-test window

- **Mutation (`morning_after` ignores `shortest_minutes`) now caught.** New `sleep::until::
  within_the_shortest_sleep_of_the_morning_the_offer_is_for_tomorrows_morning`: at 06:52:30 (morning − shortest/2,
  default shortest 15) the offer is computed for **tomorrow's** 07:00 — the server's out-of-bound verdict names
  `not 198000` (day 2 07:00), not 111 600 (day 1 07:00) — and today's 07:00 asked by hand is refused, nothing
  recorded. Correction to the request as relayed: the offer there cannot be *complete* under the frozen bounds —
  tomorrow's morning is at least 24 h − shortest ≥ 22 h ahead, above `longest_minutes` (60 … 840), so it is refused
  as validate refuses it (N2-I2; `when_the_morning_is_too_far…` already covers the refusal); the test therefore
  pins the instant the offer was computed for through its verdict. Mutation run (priority slot): `until` 11 passed,
  **1 FAILED** (this test); restored: `mineworld-sleep` all targets PASS (until 12/12).
- **Kill-during-advance window widened, assertion unchanged.** `a_host_killed_during_the_advance_reopens_it_interrupted`
  now goes to bed at 17:00 — the earliest bedtime whose next 07:00 is within 840 minutes, so the longest night
  `sleep-until` can be offered for (14 h instead of 8 h, about 1.75× the instants). A first attempt at 17:00 hung once
  in 4 runs: before the shops close, Carol's hosted controller can walk her out for food between the test
  connection leaving and the client joining. `carol_home` therefore leaves her in an ordinary `sleep` (60 min) at home
  when it runs before 23:00; the client's `to_bed` already wakes her first. Runs: kill test **8/8 PASS**; all six
  `client_advance` Gate2 tests (2D + 3D) PASS; clippy `-p mineworld-cli --tests -D warnings` PASS.
- **Boundary mutation (`candidate >= earliest` in `morning_after`, coordinator) now caught.** New
  `sleep::until::exactly_the_shortest_sleep_before_the_morning_the_offer_is_still_for_tomorrows`: at 06:45:00
  (morning − shortest exactly) the offer is refused and its verdict names tomorrow's 07:00 (198 000), per N2-I2's
  "strictly more than `shortest_minutes`". Mutant: `until` 12 passed, **1 FAILED** (this test); restored:
  `mineworld-sleep` all targets PASS (until 13/13), clippy `-D warnings` PASS.

### Post-merge follow-ups (#648 and its nits, 2026-11-30)

#540's full run (46477653701) found two main regressions from #582 that #582's impact-selected CI never reached;
both fixed in #648 (`fix/n2-followups`): I-S14-1 `client_rules` (the clients spelled `sleep-until` / `sleep`) and the
N2-I1b rhythm golden (`sleep_until.rs`, captured before #551, #605, #639; the property re-verified on 73730c9d by a
with/without-offer build pair, identical; the golden re-recorded from the without-offer build). The nits PR
(`fix/n2-followups-nits`) has `host_check.gd` iterate `MineWorldAdvance.STARTS` and check it holds exactly one entry,
and quotes the one-line withholding patch verbatim in the fixture's `SOURCE.md`.

**Operator decision candidate — the server discloses advance triggers and adapters (not decided; not implemented).**
- Today `clients/shared/host/advance.gd` keeps one map, `STARTS = {"sleep-until": "sleep"}`: which accepted action
  starts a host advance, and the stop adapter `until` that `POST /admin/advance` names (`server/PROTOCOL.md` §11.4,
  N2-I4). It is admitted in `client_rules`' `ACTION_LITERALS` with its reason, because no offer, disclosure or admin
  route carries either word: an offer carries only `{action_type, target, payload, availability, requirement}`, and
  `sleep-until`'s payload `{at}` is submitted back as the action itself.
- Candidate: the server discloses them, e.g. a token-guarded `GET /admin/advance` capability answering
  `[{ "after": "<action type>", "until": "<adapter>" }]` from the registered adapters (the extension catalog, N2-I4),
  or the sleep pack disclosing its adapter on a `sleep-until` sleep. Then no client names a domain action and a new
  advance-capable pack needs no client edit.
- Cost: a public protocol addition (§11.4) and `advance.gd` reading it at setup; frozen contracts change, so it is the
  operator's to rule. Recommendation: rule on it before a second advance-capable pack exists; until then the one
  admitted map is the smallest honest state.

**Two advance-test defects (same follow-up PR, coordinator 2026-11-30):**
- *Linux, intermittent "3599 s"* (`cli::advance::an_advance_finds_the_sleep_adapter_and_its_record_survives_a_kill`,
  #583's milestone run 46482512648). Root cause: the test measured the hour from a `/admin/status` read made *after*
  the `sleep` was accepted; at 12× the world moves about one second per 83 ms of wall time, so on a slower runner that
  read already lay a second past the sleep's start, and "alarm − that read" was 3 599 s although the advance ended at
  the alarm exactly. Fix, no loosening: the test reads the sleep's own instants from the sleeper's `asleep` disclosure
  (`since`, `alarm`), asserts `alarm − since = 3 600`, and asserts the clock after the advance is in
  `[alarm, alarm + 60)` — the property the old bound stood for.
- *Windows scratch leak* `mineworld-n2c3-<pid>-advance-failed` (#648's run 46486379055, test-windows 5/8,
  `check_scratch.py`). Root cause: `server/src/runtime/advance/town.rs`'s `impl Drop for Night` removed the save
  directory while its own fields — the runtime holding the open SQLite save — were still alive (a struct's `drop`
  runs before its fields drop); Windows cannot remove an open file, so the directory stayed. Fix: the removal moves
  to a `RemoveOnDrop` guard declared as `Night`'s **last** field, so it runs after the runtime has closed the save,
  on every outcome including a panic's unwind. macOS run: 18/18 `advance` server tests, no `mineworld-n2c3-*` left.
