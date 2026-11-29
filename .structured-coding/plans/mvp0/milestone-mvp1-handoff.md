# First playable MVP milestone — operator handoff (draft)

**Status.** DRAFT, prepared 2026-11-29 on `main` @ `73e0f91a`. Its purpose is that the milestone handoff is ready the
day the remaining PRs land. It is a handoff and decision register, not a design authority. Requirements live in
[`operator-playable-mvp-20261123.md`](operator-playable-mvp-20261123.md). The test script is
[`mvp-trial-checklist.md`](mvp-trial-checklist.md). Each decision's authority is the design or PR it names. The
Chinese mirror [`milestone-mvp1-handoff.zh-CN.md`](milestone-mvp1-handoff.zh-CN.md) is the operator's page. This English
file is authoritative (`CLAUDE.md` §2.1 rule 5).

Before handoff, the coordinator must refresh four things: §1's head and bundle folder, §3's gap list (remove what has
merged), §4's decision list (remove what was ruled) and §5's merged list.

## 1. How to get the trial bundle

1. On the milestone head (after the remaining PRs merge), from a checkout of `main`:

   ```sh
   git fetch origin
   python3 scripts/trial_bundle.py --root ../_trial --smoke
   ```

   Use the machine's shared heavy-job slot when other builds run. On this machine the build and smoke took
   1283 s (21 min) on 2026-11-28 (`_trial/20261128-f0c06ae3/manifest.json`). The bundle holds 775 files,
   541 MB uncompressed.
2. Open `_trial/<date>-<sha8>/START-HERE.txt`. It has one start line each for 2D, 3D and 2D + 3D. All three modes
   play Market Town on one trial save (`trial-data/`), kept apart from the operator's normal saves.
3. Follow [`mvp-trial-checklist.md`](mvp-trial-checklist.md) (operator copy: its `.zh-CN.md` mirror). It
   has 14 checks. Each one names what it waits for. A check whose work has not merged is recorded
   `NOT RUN`.

3D Market Town in the bundle is the trial's choice (`runtime/launch.toml`). The released 3D default stays Social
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
| Time | Worlds begin at a set time; Market Town, Social Café and Lakeside begin at 07:00. | #564 |
| Night | Shops keep hours (economy-owned, optional): café 05:30–22:00, corner store 06:00–23:00. | #552 |
| Food | The food-energy engine: a kcal reserve that drains at a daily use. Market Town content follows in FE-b. | #555 |
| Bodies | A shared seated pose, the sit chain and 2D seated drawing. Lakeside sit points. Walkers route round seated people. | #544, #553, #576 |
| Clients | A client that quits, closes or ends a drive sends `leave`, so its seat is free at once. | #568 |
| Dialogue | An absolute consult deadline, and a line at the consult instant is answered exactly once. | #547, #566 |
| Onboarding | The agent onboarding guide, brief scaffold and three example briefs; the cold-start check. | #578, #570 |
| Trial | A reproducible local trial bundle (`scripts/trial_bundle.py`), the trial checklist, a refreshed README. | #579, #572, #581 |

## 3. Known gaps (as of `73e0f91a`)

| Gap | Effect on the trial | Owner / state |
| --- | --- | --- |
| Remembered conversation | Alice answers by rules; she does not remember you after a restart. Checks 8–9 are `NOT RUN`. | #565 (dialogue + memory PR-B), open |
| Sleep until morning | No sleep-until and no night advance. Check 12 is `NOT RUN`. | #582 (nightlife N2), draft; C4 clients in progress |
| Food in kcal, USD 10,000 start, realistic prices | Market Town still uses unitless hunger and a USD 2,000 visitor wallet. Checks 4 and 6 are `NOT RUN`. | FE-b (design #577 merged; implementation not yet a PR) |
| Residents' chance buying | Residents' casual coffee or newspaper purchases stay off. | FE-c, design #587 (D-2) |
| Seated residents | Residents may bob while seated. | #551 (S34-d1), open; two criteria escalated |
| Walker stops | Walkers still stop short at other walkers and at idle people, for example queues at a door. | #576 A4 missed its threshold (D-6) |
| 3D Market Town as the released default | Not yet measured under Q-LS7. | D-8 |
| Linux and Windows trial bundles | Only macOS has a local trial recipe. | D-7 |
| Attribute labels in Chinese | The attribute localisation mechanism is not merged, so not all content is translated. | #580 (S30-k1), open |
| Signing | Bundles are unsigned; macOS needs "Open Anyway" or `xattr -dr com.apple.quarantine`. | Out of MVP scope |

## 4. Pending operator decisions

Each row gives the question, the options, the recommendation and where the full question lives. Ruling one changes only
what its design or PR names.

| ID | Decision | Options | Recommendation | Source |
| --- | --- | --- | --- | --- |
| D-1 | **S30-h1 attribute size (F-h1-2).** The holder's own `traits` block is about 210 B per entry: 27,192 B under the default `matraix-core-100` mask (over AC-h1-9's 16 KiB) and 272,235 B under `all` (over §5.16's 64 KiB material stop). C6 and C7 wait. | (1) Shrink the default mask to about 78 entries, which fits 16 KiB. (2) Accept AC-h1-9 as measured for this optional pack (the holder block is the seat's own sheet, uncapped today; `all` is opt-in), and open R-S30-3's per-seat cap as its own PR. (3) Add a holder-block budget by `prompt_rank` now, an engine change outside h1. | **(1): keep the frozen 16 KiB bound and shrink the default self-view mask to fit.** `all` stays opt-in, governed by the separate per-seat cap PR (§5.16). Alternative: (2), accepting about 27 KB as measured, as the implementer suggests. | #583; `pr-s30h-matraix-backend.md` F-h1-2 |
| D-2 | **FE-c chance-buying cap (Q-FEc-1).** A strict USD 1/day reset allows no item, because every item costs more than USD 1. | A USD 1 daily reset; a USD 7 rolling 7-day window; a higher cap. | **USD 7 over a rolling 7 days.** It keeps FE-b's 300-day money proof (visitor keeps at least 8,300 c at day 300). Q-FEc-2 to 5 as recommended in the design. | #587 §1 |
| D-3 | **Staggered departures (SD).** Seeded staggered departures, post-MVP; six freeze questions. | Freeze as recommended; revise; defer. | **Defer to after the trial**, then freeze as recommended. It is post-MVP, and the trial shows whether synchronized departures are visible. | #584; `mvp1/pr-sd-staggered-departures.md` |
| D-4 | **ON-c1 setting far fields.** Q-OC-1 to 7. | Freeze as recommended; revise. | **Rule only after the stills are on the progress page.** It is a visual decision (`CLAUDE.md` §3.4). Then freeze as recommended if the stills hold. | #586 §9 |
| D-5 | **ON-b brief rounds in the onboarding harness.** Q-OB-1 to 9. | Freeze as recommended; revise. | **Freeze as recommended.** No real agent rounds run in ON-b. The operator attends those in ON-g, where spending is authorized separately. | #591 §8 |
| D-6 | **Walker stops follow-up.** #576 cut `stopped-short` by about 9 % (68,259 → 62,221 on seed 7) against a frozen fall of 8,759. Most remaining stops are walker-to-walker or walker-to-idle, including door queues. | Open the walker rule-set design (yield, keep right, queue at the door; `pr-s35-ng-walkers.md`, reuse-first: Recast/Detour crowd rules); accept the remaining stops for MVP. | **Accept for MVP. Open the walker rule-set design after the trial**, using the trial's observations of check 3. | #576; `pr-s35-ng-walkers.md` |
| D-7 | **Linux and Windows trial bundles.** Build them through the CI release workflow's dispatch dry run. It builds and probes each bundle and publishes nothing, but it spends CI minutes and needs operator authorization. | Authorize one dry-run dispatch on the milestone head; macOS-only trial. | **Authorize one dry run on the milestone head.** The project supports all three platforms. The dry run is the existing path (#498, #529), with no public write. | #498, #529; `step-23-release.md` |
| D-8 | **3D Market Town Q-LS7 gate.** 3D and 2D + 3D move to Market Town only after the frozen measurement passes: median of three interleaved runs against Social Café, ≤ 1.25× and ≤ 240 s; the market probe; a far-field screenshot judged by the operator. | Run the gate at the milestone; keep Social Café for 3D. | **Run the gate at the milestone** (the operator ruled "3D 实跑放到里程碑"). Put its far-field screenshot on the progress page. The trial bundle's 15.1 s client-ready time (warm cache, covered window, 2026-11-28) is not that measurement. | `pr-launcher-solo.md` Q-LS7 |

## 5. Merged since 2026-11-27

Generated with `gh pr list --state merged --search "merged:>=2026-11-27"`; 45 PRs, oldest first.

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
