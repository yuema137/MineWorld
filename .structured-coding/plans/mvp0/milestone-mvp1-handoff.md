# First MVP milestones — MVP-0A social simulation and MVP-0B town game — operator handoff (draft)

**Status.** DRAFT. It was first prepared on 2026-11-29 on `main` @ `73e0f91a`, and revised on 2026-12-05 on `main` @
`963f0ae5` for the operator ruling of 2026-12-05: *"Split the first MVP into two parts: social simulation, and the town
game."* It is a handoff and decision register, not a design authority. The two milestones and their acceptance lists
(A-1 … A-9, B-0 … B-5) are defined in [`docs/MVP.md`](../../../docs/MVP.md) §13 (PR #670). The playable requirements
live in [`operator-playable-mvp-20261123.md`](operator-playable-mvp-20261123.md). The two test scripts are
[`trial-a-social-sim.md`](trial-a-social-sim.md) for MVP-0A and [`mvp-trial-checklist.md`](mvp-trial-checklist.md) for
MVP-0B. Each decision's authority is the design or PR it names. The Chinese mirror
[`milestone-mvp1-handoff.zh-CN.md`](milestone-mvp1-handoff.zh-CN.md) is the operator's page. This English file is
authoritative (`CLAUDE.md` §2.1 rule 5).

Before each handoff, the coordinator must refresh five things:

- §1's head and bundle folder;
- §3's gap lists, removing what has merged;
- §4's decision list, removing what was ruled;
- §5's merged list;
- the milestone each gap belongs to.

## 0. Two milestones, one core

| | MVP-0A — social simulation | MVP-0B — town game |
| --- | --- | --- |
| What | Market Town runs headless: routines and the wake spread, food in kcal with buying, work and money, dialogue memory, rule and LLM controllers. | The 2D/3D playable town of the current trial. |
| Trial | A command checklist: run, change a setting, re-run with the same seed, confirm the same result, inspect the fact/event log. No bundle and no new tooling. | The trial bundle and the 14-check trial checklist. |
| Extra gates | #565 (dialogue + memory) and #600 (motivated residents eat). | #608 (3D sit and stand), #658 (arm clearance), the neck refit, and trial packaging. |
| Order | It may be accepted first. | B-0 re-runs MVP-0A's checklist on the bundle's source commit. |

Both milestones compose the same World Pack, Systems and rules, with no fork. MVP-0B is MVP-0A plus presentation and a
player. Not in MVP-0A: the experiment runner and data export of the research-use plan (#667), which are the next
milestone, and step-level or line-level world time.

## 1. How to run the trials

### 1.1 MVP-0A — the command checklist (no bundle)

From a checkout of `main`, build the CLI once and follow [`trial-a-social-sim.md`](trial-a-social-sim.md) (operator
copy: its `.zh-CN.md` mirror):

```sh
git fetch origin && git checkout origin/main
cargo build -p mineworld-cli
```

It has 10 checks. Checks 1–9 take seconds each and need no model. Check 10 needs a local model. Each check names what it
waits for, and a check whose work has not merged is recorded `NOT RUN`.

### 1.2 MVP-0B — the trial bundle

1. On the milestone head (after the remaining MVP-0B work merges), from a checkout of `main`:

   ```sh
   git fetch origin
   gh workflow run release.yml --ref main -f draft=false      # D-7: the dry run, publishes nothing
   python3 scripts/trial_bundle.py --root ../_trial --from-run <run id> --smoke
   ```

   This makes one trial folder per platform (`macos-universal`, `linux-x86_64`, `linux-arm64`, `windows-x86_64`),
   each with a carry zip for its machine ([`mvp-trial-checklist.md`](mvp-trial-checklist.md) §0). A macOS-only
   trial built here is `python3 scripts/trial_bundle.py --root ../_trial --smoke`. Use the machine's shared heavy-job slot when other builds run. On this machine, the build and smoke took
   1283 s (21 min) on 2026-11-28 (`_trial/20261128-f0c06ae3/manifest.json`). The bundle holds 775 files and is
   541 MB uncompressed.
2. Before playing, run MVP-0A's checklist (§1.1) on the bundle's source commit (`manifest.json` `source_sha`). This is
   B-0.
3. Open `_trial/<date>-<sha8>/<target>/START-HERE.txt`. It has one start line each for 2D, 3D and 2D + 3D. All three modes
   play Market Town on one trial save (`trial-data/`), kept apart from the operator's normal saves.
4. Follow [`mvp-trial-checklist.md`](mvp-trial-checklist.md) (operator copy: its `.zh-CN.md` mirror). It has 14
   checks. Each one names what it waits for. A check whose work has not merged is recorded `NOT RUN`.

3D Market Town is the trial's choice, made by its per-user profile `trial-data/cognition/profile.toml`; the bundle itself is unchanged. The released 3D default stays Social
Café until the Q-LS7 gate passes (§4, D-8). The trial's 3D start time is a first observation, not that gate.

## 2. What is new since the 2026-11-23 trial

The 11-23 trial found a stationary town, unanswered speech, no clock controls, no night and a long silent 3D
start. Since then, on `main`:

| Area | What changed | PR |
| --- | --- | --- |
| Start | A loading screen that names its current stage, also when the window is covered. | #548, #560 |
| Start | macOS clients draw through Vulkan (MoltenVK): the first 3D start fell from about 164 s to about 47 s. | #569 |
| Living town | The packaged launcher hosts the town: residents are driven by rules. Private per-run clock controls (day length). | #549 |
| Living town | 2D plays Market Town as `visitor` by default. Single-player runs are `--solo`. | #561 |
| Living town | Residents wake across 06:00–09:00 by a seeded per-person offset (BLS ATUS), not all at once. | #656, #661 |
| Time | Worlds begin at a set time; Market Town, Social Café and Lakeside begin at 07:00. A restart keeps the host clock. | #564, #604 |
| Night | Shops keep hours (economy-owned, optional): café 05:30–22:00, corner store 06:00–23:00. | #552 |
| Night | `Sleep until` and the single-player night advance. | #582, #648, #650 |
| Food | The food-energy engine: a kcal reserve that drains at 2000 kcal a day. | #555 |
| Food | Food is eaten by the portion. | #620 |
| Food | Market Town food in kcal, dated US prices, and a USD 10,000 visitor start. | #597 |
| Bodies | A shared seated pose, the sit chain and 2D seated drawing. Lakeside sit points. Walkers route round seated people. | #544, #553, #576 |
| Bodies | NPCs sit and stop bobbing. A shove lands only where a route can start. Agents see seats. | #551, #639, #605, #594 |
| Cast | Wes's neck keeps CharMorph's direction, with a CC-13 neck gate against ANSUR II. | #662 |
| Clients | A client that quits, closes or ends a drive sends `leave`, so its seat is free at once. | #568 |
| Clients | Place and door display names, localisable. Attribute localisation. | #588, #580 |
| Clients | The 3D client joins a hosted world with the 2D line. | #630 |
| Dialogue | An absolute consult deadline, and a line at the consult instant is answered exactly once. | #547, #566 |
| Attributes | The optional MatrAIx backend pack, with a 38-entry default self-view mask (F-h1-2 ruling). | #583 |
| Onboarding | The agent onboarding guide, brief scaffold and three example briefs; the cold-start check; brief rounds; setting far fields. | #578, #570, #624, #619 |
| CI | Impact-selected tests per pull request; full matrix at milestones. | #540 |
| Trial | A reproducible local trial bundle (`scripts/trial_bundle.py`), the trial checklist, a refreshed README. | #579, #572, #581 |

## 3. Known gaps (as of `963f0ae5`, 2026-12-05)

### 3.1 MVP-0A — social simulation

| Gap | Effect on the trial | Owner / state |
| --- | --- | --- |
| Remembered conversation through an LM seat | The commands of check 10 exist on `main`. Until #565 merges, the accepted memory behaviour (A-5) is `NOT RUN`. | #565 (dialogue + memory PR-B), head `d28a71a2`, armed to merge with CI pending. Its live gate 9 passed (a)–(f) on 2026-11-30/12-01 on the pinned local model Qwen3.5-9B q4_K_M (tag `qwen3.5:9b-q4_K_M-mwgate`), and the red team concurred. |
| Motivated residents never buy or eat | Check 6's food result is `NOT RUN`. On `main`, an all-motivated 3-day run has 0 `sold` and 0 `items-consumed` (audited 2026-12-05). | #600. The operator approved the fix on 2026-12-05; it is PR #677 (branch `fix/600-residents-eat`), open. No longer deferred after the MVP: it gates A-3. |
| Residents whose schedule never passes a café still don't eat | Finding F-600-1 of #677: with the fix, residents whose schedule never passes a café still don't eat. | Awaits an operator ruling, raised in #677. |
| Quoted numbers move | The checklist quotes counts and fingerprints from `963f0ae5`. #600 and the action-duration PRs (#669, frozen; AD-a/AD-b in flight: a meal `Process` and a conversation `Process`) change them. | The checks pass on relations, not counts, so they hold either way; the quoted values are a labelled example the coordinator refreshes on the milestone head. MVP-0A acceptance does not wait for #669, AD-a or AD-b. |
| A broken pipe panics the CLI | `mineworld … \| head` prints `failed printing to stdout: Broken pipe` and exits 101. The checklist avoids such pipes. | Issue #672; the fix PR handles it at the CLI's output boundary (no decision needed). |
| Rule replies nest quotes | Between rule residents, "I remember you. You said …" replies quote earlier replies, so the quotes nest. This is not a failure of check 7. | No owner yet. The LM social layer (#615, draft) is the design answer for LM speakers. |

### 3.2 MVP-0B — town game

| Gap | Effect on the trial | Owner / state |
| --- | --- | --- |
| Everything in §3.1 | B-0 re-runs MVP-0A, and checks 8–9 of the trial need #565. | As in §3.1. |
| 3D sit and stand | Seated people in 3D are not yet driven by recorded motion (B-2). | #608 (S34-f), draft. |
| Arm clearance | Standing hands and arms may cross the thigh (B-3). | #658 (S26-ac design, option A): approved by the operator 2026-12-05 and frozen at `471700a8`; implementation next. |
| Neck refit | B-4: the 19-body neck refit clears the recorded findings — Felix's, Greta's and Nils's runtime-change findings and the 19 tilt findings — after #608. The gate is CC-13a option 2 (operator ruling 2026-12-05): only the runtime change, standing link minus bind link, within 1 SD of ANSUR II D20, scaled by stature. | Gate implemented in #666 at `3a94c0db` (red team passed); the refit follows #608. |
| Trial packaging | One bundle per platform on the milestone head (B-5). Only macOS has a local recipe. | §1.2; Linux and Windows through D-7. |
| Walker stops | Walkers still stop short at other walkers and at idle people, for example queues at a door. | #576 A4 missed its threshold (D-6). |
| 3D Market Town as the released default | Not yet measured under Q-LS7. | D-8 |
| Residents' chance buying | Residents' casual coffee or newspaper purchases stay off. | FE-c, frozen 2026-11-28 (USD 7 over a rolling 7 days); implementation not yet dispatched. |
| Signing | Bundles are unsigned. On macOS, use "Open Anyway" or `xattr -dr com.apple.quarantine`. | Out of MVP scope. |

## 4. Pending operator decisions

Each row gives the question, the options, the recommendation and where the full question lives. Ruling one changes only
what its design or PR names. Ruled since the first draft and removed: D-1 (S30-h1 F-h1-2: the 38-entry mask, #583
merged), D-2 (FE-c: USD 7 over a rolling 7 days, frozen 2026-11-28), D-4 (ON-c1, frozen 2026-11-29, #619 merged), D-5
(ON-b, frozen 2026-11-29, #624 merged), D-9 (#658 arm clearance: approved 2026-12-05, frozen at `471700a8`), D-10 (#666
neck gate: CC-13a option 2, ruled 2026-12-05, implemented in #666 at `3a94c0db`). The remaining IDs keep their numbers.

| ID | Milestone | Decision | Options | Recommendation | Source |
| --- | --- | --- | --- | --- | --- |
| D-3 | after both | **Staggered departures (SD).** Seeded staggered departures. The design is frozen (2026-11-28) for implementation after the MVP. | Schedule it after the trials; schedule it now. | **Schedule it after the trials.** The trials show whether synchronized departures are visible; the wake spread (#656) already staggers the morning. | #584; `mvp1/pr-sd-staggered-departures.md` |
| D-6 | MVP-0B | **Walker stops follow-up.** #576 cut `stopped-short` by about 9 % (68,259 → 62,221 on seed 7) against a frozen fall of 8,759. Most remaining stops are walker-to-walker or walker-to-idle, including door queues. | Open the walker rule-set design (yield, keep right, queue at the door; `pr-s35-ng-walkers.md`, reuse-first: Recast/Detour crowd rules); accept the remaining stops for MVP. | **Accept for MVP. Open the walker rule-set design after the trial**, using the trial's observations of check 3. | #576; `pr-s35-ng-walkers.md` |
| D-7 | MVP-0B | **Linux and Windows trial bundles (B-5).** Build them through the CI release workflow's dispatch dry run. It builds and probes each bundle and publishes nothing, but it spends CI minutes and needs operator authorization. | Authorize one dry-run dispatch on the milestone head; macOS-only trial. | **Authorize one dry run on the MVP-0B milestone head.** The project supports all three platforms. The dry run is the existing path (#498, #529), with no public write. | #498, #529; `step-23-release.md`. **Ruled 2026-12-13: as recommended**, two dry runs (one on main for PR TB, one on the milestone head; `pr-mvp0b-trial-bundle.md` Q-TB-1). |
| D-8 | MVP-0B | **3D Market Town Q-LS7 gate.** 3D and 2D + 3D move to Market Town only after the frozen measurement passes: median of three interleaved runs against Social Café, ≤ 1.25× and ≤ 240 s; the market probe; a far-field screenshot judged by the operator. | Run the gate at the milestone; keep Social Café for 3D. | **Run the gate at the MVP-0B milestone** (the operator ruled "3D 实跑放到里程碑"). Put its far-field screenshot on the progress page. The trial bundle's 15.1 s client-ready time (warm cache, covered window, 2026-11-28) is not that measurement. | `pr-launcher-solo.md` Q-LS7 |

## 5. Merged since 2026-11-27

Generated with `gh pr list --state merged --search "merged:>=2026-11-27"` on 2026-12-05; 109 PRs, oldest first. Dates are UTC.

| PR | Merged | What |
| --- | --- | --- |
| #531 | 11-27 | Docs: Codex-era operator rulings and the Claude takeover |
| #532 | 11-27 | 3D: seat-independent link probe; a failed check exits non-zero (F-RC-7) |
| #533 | 11-27 | S31-b2: notices adopts AttributeOwner; the topics record |
| #529 | 11-27 | S23 R-b: CI release workflow (tag check, smoke legs, checksums, SBOM, attestations, draft release) |
| #498 | 11-27 | CI release: a dispatch dry run that builds and probes each bundle, publishing nothing |
| #524 | 11-27 | S23 R-d: publishing behind a default-off switch; CITATION.cff, CHANGELOG, download docs |
| #537 | 11-27 | Nightlife N1/N2 design frozen |
| #535 | 11-27 | Dialogue + persistent memory design frozen |
| #542 | 11-27 | Tests: agent MCP and Godot client_trade regressions repaired |
| #538 | 11-27 | Docs: lifecycle headers of the 2026-10-27 freezes reconciled |
| #536 | 11-27 | Food energy step and FE-a engine design |
| #545 | 11-27 | S30-j: predeclared newcomers, fidelity revision A |
| #539 | 11-27 | Repository top-level layout, RL1 design |
| #546 | 11-27 | Tests: test currencies no longer reuse Market Town's name |
| #547 | 11-27 | Cognition: absolute consult deadline (dialogue + memory PR-A) |
| #534 | 11-27 | CI: cargo-nextest per-OS archives for the core suite |
| #544 | 11-27 | S34-e: shared seated pose, sit chain, 2D seated drawing |
| #554 | 11-27 | Tests: server::seats and clients/agent pytest repaired |
| #553 | 11-28 | S34-c2: Lakeside sit points, posture enabled |
| #555 | 11-28 | FE-a: food-energy engine (kcal reserve) |
| #556 | 11-28 | Docs: the 2026-11-27 CI, push and merge rulings |
| #550 | 11-28 | Launcher P1 Market Town + P3 `--solo` design |
| #548 | 11-28 | Client: truthful startup loading UI |
| #549 | 11-28 | Launcher: played towns, private per-run clock controls |
| #558 | 11-28 | Economy: a shop's ask disclosed during a price adjustment |
| #552 | 11-28 | Nightlife N1: optional shop hours, Market Town nights |
| #559 | 11-28 | Docs: ask on unchanged lines during an adjustment |
| #557 | 11-28 | Bodies: a nudge or give-way never strands a person |
| #563 | 11-28 | Guide: chapter 01 download blocks no longer stop the clone chain |
| #560 | 11-28 | Loading: a covered window no longer stalls startup |
| #561 | 11-28 | Launcher: Market Town by default (2D), `--solo`, pinned smoke fixtures |
| #566 | 11-28 | Rule controller: a line at the consult instant answered once |
| #564 | 11-28 | World start time `begins:`; three worlds at 07:00 |
| #568 | 11-28 | Clients: send `leave` on quit, window close and drive exit |
| #569 | 11-28 | macOS: packaged clients through Vulkan; first 3D start 164 s → 47 s |
| #567 | 11-28 | Tests: main's full-run regressions repaired |
| #574 | 11-28 | Agent onboarding design |
| #575 | 11-28 | 3D: client_3d_market against today's world; far-field checks stop when the window never draws |
| #578 | 11-28 | Onboarding guide, brief scaffold, three example briefs (ON-a) |
| #572 | 11-28 | MVP trial checklist |
| #577 | 11-29 | FE-b Market Town food content design |
| #576 | 11-29 | Bodies: walkers route round seated people (S34-b A1) |
| #570 | 11-29 | S25 25g: onboarding cold-start check |
| #581 | 11-29 | README: what you can play today |
| #579 | 11-29 | Trial bundle script |
| #584 | 11-29 | SD staggered departures design (post-MVP) |
| #573 | 11-29 | macOS bundles: MoltenVK licence; source runs use Metal |
| #587 | 11-29 | FE-c chance buying under a daily cap (design frozen) |
| #580 | 11-29 | S30-k1: attribute localisation mechanism |
| #589 | 11-29 | 2D: Lakeside benches along their footprints; reseat stands first |
| #595 | 11-29 | S33-j amendment 1 (design) |
| #593 | 11-29 | CI nightly: longer limits for slow parity legs |
| #590 | 11-29 | Tests: three main regressions from the E4 full run |
| #604 | 11-30 | Server: a restart keeps the host clock |
| #588 | 11-30 | PDN: place and door display names, localisable |
| #586 | 11-30 | ON-c1 setting far fields design |
| #591 | 11-30 | ON-b brief rounds design |
| #606 | 11-30 | FE-d food eaten by the portion (design) |
| #614 | 11-30 | Docs: coordinator takeover, handoff and decisions log |
| #596 | 11-30 | S33-h amendment 1 (design) |
| #598 | 11-30 | scripts/relayout.py and the RL1 dry run (nothing moved) |
| #615 | 11-30 | LM social layer design (draft) |
| #616 | 11-30 | Launcher hosted-backend amendment (draft) |
| #624 | 11-30 | ON-b: brief rounds in the onboarding harness |
| #625 | 11-30 | Docs: coordinator update 2026-11-29/30 |
| #626 | 11-30 | 3D: far-field shots wait for a settled frame (#514) |
| #627 | 11-30 | 3D join of a hosted world design (draft) |
| #594 | 11-30 | S34-d2: agents see seats and sit over MCP |
| #613 | 11-30 | Tests: main-green expectations after bodies v9, labels and PDN |
| #629 | 11-30 | RL1b layout amendment (draft) |
| #571 | 11-30 | Test support: scratch trees removed robustly on Windows |
| #551 | 11-30 | S34-d1: NPCs sit and stop bobbing |
| #631 | 11-30 | Onboarding: scripted seat via the agent Player, never MCP |
| #619 | 11-30 | ON-c1: setting far fields (`mineworld far-field`, clients' `--far-field`) |
| #628 | 11-30 | ON-c1b: the plain drawing's ground ends at the far field |
| #632 | 11-30 | Onboarding: scripted seat applies the byte cap |
| #634 | 11-30 | CI: ci_layer streams bytes (Windows cp1252) |
| #630 | 11-30 | Slice: the 3D client joins a hosted world; `--join-check` |
| #637 | 11-30 | Tests: 2D panel stub discloses a currency |
| #638 | 11-30 | Tests: seat fixture source hashes re-pinned |
| #635 | 11-30 | CI nightly: repeat runs as shards on every OS |
| #633 | 11-30 | Cognition: scale harness on Windows |
| #639 | 11-30 | Rest band leaves group-activity members alone |
| #640 | 11-30 | Tests: D-d1-4 pinned; sit scenario check made non-vacuous |
| #641 | 11-30 | ON-c1 regressions fixed |
| #605 | 11-30 | Bodies: a shove lands only where a route can start |
| #636 | 11-30 | CI nightly: one memory-scale job per gate |
| #644 | 11-30 | Tests: process liveness through psutil |
| #643 | 11-30 | Guide tests: links into an absent 3D client are skipped |
| #645 | 11-30 | Agent tests: sit scenario re-picks a free neighbour |
| #582 | 11-30 | Nightlife N2: sleep-until and the single-player night advance |
| #647 | 11-30 | Nightly report reads a single artifact |
| #646 | 11-30 | CI removability: six shards per target |
| #649 | 11-30 | Agent tests: play step 10 re-picks a listener |
| #648 | 11-30 | N2 follow-ups: client rules and the sleep-until golden |
| #653 | 11-30 | Agent tests: sit step 4 re-picks only when needed |
| #540 | 11-30 | CI: impact-selected tests per PR; full matrix at milestones |
| #654 | 11-30 | CI fast: MCP confinement scan on every PR |
| #622 | 11-30 | CI python: three shards per platform |
| #655 | 11-30 | CI core: archive shards fetch dependencies first |
| #656 | 12-01 | Rule controller: seeded wake spread, 06:00–09:00 |
| #652 | 12-01 | 3D: protagonist base colour at 2048²; strap grip fingers |
| #661 | 12-01 | Tests: Market Town goldens re-recorded for the wake spread |
| #657 | 12-01 | 3D: check and probe modes quit after pipeline compilation drains (#609) |
| #650 | 12-01 | N2 follow-ups: Windows advance scratch, 3599 s test |
| #620 | 12-01 | FE-d: food is eaten by the portion |
| #662 | 12-01 | Cast: Wes's neck; CC-13 neck gate against ANSUR II |
| #583 | 12-06 | S30-h1: optional MatrAIx backend pack, 38-entry mask |
| #597 | 12-06 | FE-b: Market Town food in kcal, dated US prices, USD 10,000 start |
