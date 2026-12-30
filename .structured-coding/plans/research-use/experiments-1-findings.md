# Experiments 1 — findings (batch 1): baseline diagnostic of the current mechanisms

**Scope (coordinator, relaying the operator, 2026-12-06).** Batch 1 is the **baseline diagnostic of the
social mechanisms on `main`**, not the research programme. The research themes, settings and success criteria
are being agreed with the operator separately, and batch 2 will be re-planned against them. Nothing here
proposes a study.

**Status.** Findings of batch 1, pre-registered in [`experiments-1.md`](experiments-1.md) (DRAFT, committed before
any study run). Everything below is about **what this simulated world does under the stated configuration**
(operator ruling S-3): no claim of realism or external validity is made or implied.
**Base.** `main @ a7559b9d7` (2026-12-06), release build of `mineworld-cli`. Every manifest row records this commit.
`motivated` results are **"before #689"**; the second pass after #689 is listed under §9 (not yet run).
**Data.** Manifests, per-run metric tables, analysis scripts and small result tables are in
[`evidence/experiments-1/`](evidence/experiments-1/). The saves were deleted after extraction; any run is
reproduced by `scripts/run_one.sh ARM SEED DAYS WORLD [ARGS]` with the world copy rebuilt by
`scripts/make_arms.py` (and `make_nobodies.py`, `make_scaled.py`). The shell scripts hard-code this host's paths
(`/Users/yuema137/mineworld-worktrees/…`): they reproduce a run on this machine, and on another host only
after those paths are edited. A portable runner is RU-2's job.
**Author.** Delegated Claude subagent, lane `exp-social-1`.

---

## 0. Ten-line summary

1. **Relations have no causal role in `rule` behaviour.** Changing every relationship increment, or removing the
   `relationships` pack, leaves every `spoke` row byte-identical (30/30 seeds in each of 5 arms over 2 worlds).
   The partner a rule person greets is uniform with respect to prior familiarity. The percentile is 0.507
   [0.497, 0.518] in Market Town, 0.501 in Social Café and 0.497 in Lakeside, against 0.5 under independence.
2. **In `motivated`, relations steer behaviour strongly, but against friendship.** People greet the person they
   know *least*: percentile 0.18 [0.17, 0.19] in Social Café and 0.24 in Lakeside. Nobody greets anyone twice in
   7 days. Talk collapses to 66 lines a week (rule: 1 941), and no friendly tie forms. Remove `relationships` and
   talk rises ×13. This is the stranger curve of #689, measured.
3. **Who talks to whom is set by co-presence, which is set by the authored schedule.** Market Town ρ(talk,
   co-presence) = 0.68 and ρ(co-presence, schedule) = 0.81; Lakeside 0.91 and 0.98.
4. **Homophily by home is entirely co-presence.** In Lakeside, same-home pairs talk 10× more, but per co-present
   hour they talk no more than pairs from different homes: 0.78 against 0.87.
5. **No triadic closure beyond co-presence.** Friendly-tie clustering is *below* the co-presence graph of equal
   density in all 7 Market Town sensitivity arms (−0.19 [−0.24, −0.13] at base).
6. **A genuine interaction effect: spillover.** Moving three people to a late shift raises talk among the people
   who were *not* moved: +1.86 [1.33, 2.41] lines per pair, with unchanged co-presence. Partners are drawn from
   whoever is present, so removing some raises the share of the rest.
7. **A rule-in-use** (talk forbidden in the café) removes talk rather than displacing it: −200 lines against the
   café's 207. Forbidding *invitations* in the café costs more ties (−6.9) than forbidding talk (−1.3).
8. **Memory sets volume, not structure.** With no remembered lines, talk falls from 881 to 360, while who talks to
   whom and the tie count do not change.
9. **Null results.** Cutting café production 11-fold changes no purchase in a 12-person town; demand never
   reaches stock. Wake spread and voice range move volume, not structure.
10. **Validation.** In all 645 runs that have relationships without decay and at least one level crossing (no failure in any run), the relation values
    reconstructed by folding the facts reproduce every `relationship-changed` crossing exactly. Placebo arms give
    byte-identical behaviour.

---

## 1. What was run

| Block | World(s) | People | Arms | Seeds × days | Runs | Faults |
| --- | --- | --- | --- | --- | --- | --- |
| Market Town arms (B1-ENC, NET, SHIFT, RULE, COORD, CONT, MEM, DIFF-R, CTRL) | `market-town` + 15 copies | 12 (11 seats) | 17 | 30 × 7 | 510 | 0 |
| Controllers and robustness (B1-CTRL, ENC, NET) | `social-cafe`, `lakeside` + 2 copies | 12 / 10 | 9 | 30 × 7 | 270 | 0 |
| Population (B1-SCALE, B1-CONT) | `mt-nb` composition × 1, 4, 8 | 12 / 45 / 89 | 3 | 10 × 7 | 30 | 0 |
| Duration (B1-SCALE) | `market-town`, `mt-rel-halflife30` | 12 | 2 | 3 d × 30, 7 d (base), 30 d × 10 (×2 arms), 300 d × 5 | 55 | 0 |
| Determinism reruns | 7 arms | — | — | seeds 1–3 | 21 | see §2 |
| LM news (B1-DIFF-LM) | `lm-news/market-town` | 12 | luna, qwen, control | 3 sessions × 20 wall min | 7 | see §3.10 |

Every arm differs from its base by configuration or composition only (`scripts/make_arms.py`). No system,
kernel, contract, controller or shipped world file was edited.

---

## 2. Validation, placebos, determinism

- **Fold check (validation of reconstructed relation values).** Relationship values are owned state; the save
  states only level crossings. Values are reconstructed by folding `spoke`, invitation answers and ended
  activities with the increments in force (§3 of the pre-registration). In every run whose world keeps the
  relationships pack without a decay curve, the fold's crossings equal the save's `relationship-changed` facts
  exactly, pair by pair (`fold_check = 1` in 30/30 seeds of every such arm, including the three
  increment-sensitivity arms read with their own configured increments). The arms without the pack or with
  decay are excluded by construction.
- **Placebos (behaviour must not change).** Spoke rows (time, place, speaker, listener, text structure) are
  byte-identical to the base in 30/30 seeds for each of the following (`results/placebo.txt`, from
  `compare.py placebo`, which compares every `spoke` row of each seed pair):
  - `mt-placebo-currency` (`$` → `US$`);
  - `mt-spoke-private` (overhearing removed; rule reads only lines addressed to it);
  - `mt-rel-f5`, `mt-rel-f20`, `mt-rel-decl100`, `mt-norel`;
  - `sc-norel-rule`.

  Fact counts and fingerprints differ where the genesis differs (world id, configuration fact), so placebo
  identity is checked on behaviour rows, not on fingerprints.
- **Determinism.** See §2.1 (filled from the reruns).

### 2.1 Determinism reruns

- **Reruns.** Seeds 1–3 of seven arms were run again under new names: `mt-base`, `mt-cafe-talkban`,
  `mt-shift-late`, `mt-motivated`, `sc-motivated`, `lk-rule` and the 45-person `pop-mt-nb-x4`. All **21 of 21**
  reruns reproduce the original history fingerprint (`results/determinism.tsv`).
- **Replays.** Three kept saves (seed 2 of `mt-base`, `mt-shift-late` and `sc-motivated`) pass `mineworld replay`.
  Each re-executes 18 719 / 19 324 / 21 394 revisions from genesis and reproduces 25 226 / 25 652 / 34 288 facts
  and 7 / 7 / 8 snapshots **byte for byte** (`results/replay.txt`).
- **Not checked.** Reproduction on Linux or Windows (RU-1's cross-OS check). LM sessions are not deterministic
  by design (`AC-12`).

---

## 3. Results by study

Numbers: mean over seeds [95 % percentile bootstrap interval, 10 000 resamples]; "paired" means the same seeds
in both arms. Intervals are per comparison, with no correction for the roughly 100 intervals reported. A single
interval that just excludes zero should therefore be weighed as exploratory. The headline results are either
far from zero or byte-level identities. Full tables: `evidence/experiments-1/results/`.

### 3.1 B1-ENC — who meets and talks with whom

- **Question.** Does the authored schedule determine who talks to whom?
- **Run.** Market Town, 12 people, 7 days, 30 seeds per arm. Robustness: Social Café and Lakeside.

| Measure | Market Town | Social Café | Lakeside |
| --- | --- | --- | --- |
| ρ(talk W, co-presence C) per pair | 0.68 [0.66, 0.71] | 0.66 [0.63, 0.68] | 0.91 [0.90, 0.91] |
| ρ(co-presence C, authored schedule S) | 0.81 [0.79, 0.82] | 0.98 | 0.98 |
| distinct talk pairs (of 55 / 55 / 45) | 49.0 | 54.8 | 31.0 |
| `spoke` per week | 881 | 1 941 | 1 807 |

Talk rate per co-present pair-hour, Market Town base: apartments 0.06, café 0.48, park 1.5, store 1.2, station
1.7, workplace 1.7. The two crowded places (everyone sleeps in `apartments`; the café is the morning hub) have the
lowest rate per pair. This is what uniform choice among many present predicts (H2 holds).

Sensitivity (paired with base):

| Arm | Δ talk | Δ distinct pairs | Δ ρ(W, C) |
| --- | --- | --- | --- |
| voice range 1.5 m | −223 [−239, −207] | −2.2 [−3.5, −1.0] | +0.01 [−0.02, 0.04] |
| voice range 6 m | +48 [34, 62] | +0.03 [−0.9, 1.0] | +0.00 |
| wake spread 0 | +63 [52, 74] | −0.2 [−1.0, 0.6] | +0.05 [0.03, 0.08] |

**Conclusion.** Who talks to whom is set by who is in the same place, and that is set by the routines the world
author wrote. Voice range and wake spread change how much people talk, not with whom. **The encounter network is
an artefact of the schedule**: a valid and useful finding, because it tells a researcher that in this
composition the routines are the lever for any network question.
**Does not show.** That anyone seeks anyone out. Rule controllers do not choose partners.

### 3.2 B1-NET — structure of the relation network

Market Town base (30 seeds, 7 days): 18.8 friendly-or-better ties of 55 pairs (levels: of 110 directed edges, 14.6 [13.5, 15.7] friend or close, 3.8 close); 0 isolates; greeting reciprocity 0.59; 3.7 negative-regard edges.

| Hypothesis | Result | Verdict |
| --- | --- | --- |
| H1 no triadic closure beyond co-presence | clustering − co-presence null = −0.19 [−0.24, −0.13]; negative in all 7 sensitivity arms (range 1.5 m −0.12, 6 m −0.20, wake 0 −0.21, familiarity +5 −0.12, +20 −0.23, decline −100 −0.21); Social Café 0.92 vs 0.94; Lakeside 0.77 vs 0.79 | holds (observed clustering is *lower* than co-presence predicts) |
| H2 homophily by home explained by co-presence (Lakeside) | talk per pair within home 76.9 vs between 8.0; per co-present hour 0.78 [0.77, 0.79] vs 0.87 [0.83, 0.91] | holds: all homophily is co-presence |
| H3 familiarity and regard only weakly related | ρ(F, R) = 0.84 [0.83, 0.86] (Social Café 0.80, Lakeside 0.87) | **rejected**: with default increments, activities and accepted invitations raise both at once, so the two dimensions are largely redundant in these worlds |
| H4 negative-regard edges exist, none a friendly tie | 3.7 per run; by the level definition none can be friendly | holds (trivially) |
| H5 relations have no causal role in rule behaviour | see §3.7 | holds, decisively |

Sensitivity of the tie count to the **measuring rule** (increments), behaviour unchanged by construction:

| Increments | friendly ties | clustering | negative edges |
| --- | --- | --- | --- |
| familiarity +5 per line | 15.4 [14.5, 16.4] | 0.43 | 3.7 |
| +10 (default) | 18.8 [17.9, 19.7] | 0.45 | 3.7 |
| +20 | 22.3 [21.4, 23.3] | 0.50 | 3.7 |
| decline −100 | 15.3 [14.3, 16.3] | 0.36 | 10.9 |

**Conclusion.** The network's shape is co-presence; its *level labels* are set by the increment parameters. A
headline such as "19 friendships formed in a week" is fragile: it moves by ±20 % with a parameter that changes no
behaviour.

### 3.3 B1-SHIFT — moving one group's hours

Dev, Grace and Hana (the workplace residents) moved to a late shift (`mt-shift-late`), paired with base:

| Pair class | pairs | Δ talk per pair | Δ co-presence h per pair |
| --- | --- | --- | --- |
| moved–moved | 3 | +8.6 [5.2, 12.0] | −1.6 [−3.3, 0.0] |
| moved–unmoved | 24 | −4.2 [−4.7, −3.6] | −13.5 [−14.0, −13.0] |
| **unmoved–unmoved** | 28 | **+1.86 [1.33, 2.41]** | +0.06 [−0.37, 0.46] |
| of which the pre-registered subclass: unmoved people at the café in the morning (Alice, Bob, the visitor) | 3 | **+4.6 [1.3, 7.7]** | — |

H2 was registered for the subclass "pairs among unmoved people present at the café in the morning". Those are
the three pairs among Alice (café from 05:30), Bob (07:00–11:00) and the visitor (08:00–12:00). It holds there:
+4.6 [1.3, 7.7] per pair. The all-28-pairs row is a broadening, reported beside it.

Totals: distinct pairs −6.3 [−7.4, −5.2]; friendly ties −2.2 [−3.1, −1.3]; talk in the park +28.

**Conclusion.** This is the batch's clearest **interaction phenomenon**. Taking three people out of the morning
raises talk among the eight left behind, without changing when those eight meet. The cause is that a rule person
picks a partner from whoever is present. So the outcome for a pair depends on who *else* is there. That cannot
be computed by summing individuals run on their own. The pre-registered H1 and H2 both hold.
**Does not show.** A choice to keep friends: no controller reads ties. The spillover comes from rule
controllers' uniform draw among people present. Under a controller that prefers known partners it could differ.

### 3.4 B1-RULE — a rule-in-use: talk or invitations forbidden in the café

| Arm (paired with base) | Δ talk | Δ talk elsewhere | Δ distinct pairs | Δ friendly ties | Δ invitations | Δ activities |
| --- | --- | --- | --- | --- | --- | --- |
| talk forbidden in café | −200 [−215, −186] | park +4 [−0.3, 9], station +4, store +2 (all CIs include or touch 0) | −4.0 [−5.1, −3.0] | −1.3 [−2.3, −0.4] | +8 | +5 |
| invitations forbidden in café | +6 [−7, 20] | café talk +17 | +0.2 | **−6.9 [−8.1, −5.6]** | −60 | −39 |

Manipulation checks: 0 `spoke` in the café in 30/30 talk-ban seeds; 0 `invited` there in 30/30 invite-ban seeds.

**Conclusion.** Talk forbidden in a place is lost, not moved: people do not go elsewhere to talk (H1 rejected,
since it predicted partial displacement). Forbidding a joint activity costs far more ties than forbidding talk,
because one ended activity adds familiarity +50 and regard +20 to every pair in it, against +10 familiarity for
one line. The second result is an artefact of the increment parameters as much as of behaviour.
**Does not show.** Compliance, enforcement or sanction: the rule is a hard refusal, not a norm.

### 3.5 B1-COORD — invitations and joint activities

- **Rule.** Acceptance is 0.70 [0.69, 0.72] in Market Town, 0.70 in Social Café and 0.70 in Lakeside: the 70 %
  constant (`cognition/rule-controller/src/social.rs:36`). Mean activity size is 2.25 (Social Café 2.52). After A
  declines B, B invites A again with probability 0.615 [0.59, 0.64]; after an acceptance, 0.609 [0.60, 0.62].
  There is no decline feedback (H1 holds: an artefact of the rule).
- **Motivated.** It never invites, in any world (0 invitations in 120 runs: all-`motivated` Social Café and Lakeside, each with and without
  `relationships`). So H2 (decline feedback) **cannot be tested**.
- **Mixed (half rule, half motivated).** Acceptance falls to 0.49 [0.48, 0.51] (Social Café) and 0.58
  (Lakeside). Motivated invitees decline more often. Negative-regard edges rise to 14.0 (rule-only: 0.13).

### 3.6 B1-CONT — contention for the café's stock

**Null.** Cutting the café's sandwich production per shift changes no purchase in any of 30 seeds: from 66 to
22, and from 66 to 6. In both arms 36 sandwiches are sold per week (≈ 5 a day) and no buy is refused. A rule
person buys only when hungry, one serving at a time, so 12 people never reach the stock. Contention at larger
population: §3.9.
**Verdicts.**
- **H1** (sold saturates at production): **not supported at 12 people.** 36 sandwiches are sold a week against a
  production of 42–462 a week (6–66 a shift). It **is supported at 89 people** in the B1-SCALE dose, where every
  kind is bought up to its cap (§3.9).
- **H2** (the shortfall falls on late arrivals): untestable at 12 people. It is **rejected in the opposite
  direction** at 89 (§3.9).

**Conclusion.** In this composition the shared stock is not a scarce resource. "Who loses out" cannot arise at
12 people.

### 3.7 B1-CTRL — `rule` versus `motivated`, and whether relations matter (before #689)

| Arm (7 days, 30 seeds) | talk | distinct pairs | repeat-greeting share | familiarity percentile of chosen partner | friendly ties | invitations |
| --- | --- | --- | --- | --- | --- | --- |
| Market Town rule | 881 | 49.0 | 0.81 | 0.507 [0.497, 0.518] | 18.8 | 184 |
| Market Town motivated | **0** | 0 | — | — | 0 | 0 |
| Social Café rule | 1 941 | 54.8 | 0.90 | 0.501 [0.495, 0.508] | 50.7 | 350 |
| Social Café motivated | 66 | 35.6 | **0.00** | **0.18 [0.17, 0.19]** | 0 | 0 |
| Social Café half / half | 964 | 49.5 | 0.86 | 0.507 | 16.3 (2.3 isolates) | 225 |
| Social Café motivated, no `relationships` | 873 | 25.0 | 0.70 | 0.50 | (no pack) | 0 |
| Lakeside rule | 1 807 | 31.0 | 0.95 | 0.497 [0.491, 0.504] | 24.7 | 331 |
| Lakeside motivated | 45 | 26.0 | **0.00** | **0.24 [0.24, 0.25]** | 0 | 0 |
| Lakeside half / half | 897 | 27.7 | 0.91 | 0.50 | 8.8 (3.3 isolates) | 175 |
| Lakeside motivated, no `relationships` | 902 | 23.2 | 0.80 | 0.50 | (no pack) | 0 |

**Decisive test of "relations have a causal role".**
- **Rule: none.** In five arms over two worlds, changing or removing relationships leaves behaviour
  byte-identical: `mt-rel-f5`, `mt-rel-f20`, `mt-rel-decl100`, `mt-norel`, `sc-norel-rule`, 30/30 seeds each.
  Partner choice is independent of prior familiarity and of regard (percentiles 0.497–0.507; regard 0.494–0.518).
  An earlier decline does not change re-invitation.
- **Motivated: strong, and negative.** Each prior contact makes the partner *less* likely to be chosen
  (percentile 0.18 and 0.24). After one exchange a pair never greets again. Talk dies once everybody present is
  known. Removing the pack restores repeat greetings (0.70) and 13× the talk.

  Mechanism (`cognition/motivated/src/settings.rs:290-291`, `considerations.rs:233-249`): an unknown person
  scores liking 1 000 × regard 1 000. A person met once (familiarity 10, regard 0) scores 406 × 800, about 0.32
  of a stranger. Choice is a draw within the top band, so known people drop out of it.

**Conclusion.** On this commit the simulation's relation values *do* drive behaviour, but only in `motivated`, and
with the sign reversed: knowing someone makes you avoid them. That is the operator's concern, stated precisely: the
mechanism exists, but this configuration does not produce a social network. The mixed arms show something else.
The high clustering of the friendly graph against its co-presence null (0.74 vs 0.37 in Social Café) comes from
ties forming only among rule seats. That is composition by controller type, not closure.
**Does not show.** What `motivated` does after #689 (second pass, §9). Any statement about real people.

### 3.8 B1-MEM — memory and its feedback

`mt-remember-off` (listeners keep no line), paired with base: talk −521 [−535, −507], 881 → 360. A rule reply needs a
remembered line, and replies are most of the talk. Distinct pairs +1.2 [0.4, 2.1]; ρ(W, C) +0.06; friendly ties
−0.5 [−1.9, 0.9] (no change); invitations +34. The consults no longer spent on replies go to other options.
Recall lines vanish (by construction).
**Conclusion.** What a rule person remembers sets how much is said, not to whom (H2, H3 hold). For `motivated`,
the "memory" that feeds back is the relation values, and §3.7 shows that feedback is negative.
**Does not show.** LM memory feedback (only one LM seat; §3.10).

### 3.9 B1-SCALE — population and duration

**Population.** Market Town composed without `bodies`/`posture` (`mt-nb`; the shipped world refuses more than
about 13 people), its 11 seats copied ×4 and ×8 (copies are jobless, start at home and keep the original's
routine). `--stride 100` in all three arms. 10 seeds × 7 days.

| Measure | 12 people | 45 | 89 |
| --- | --- | --- | --- |
| talk per person per week | 76 | 87 | 84 |
| distinct partners per person | 8.5 | 23.7 | 31.3 |
| friendly ties per person | 2.7 | 3.4 | 2.9 |
| isolates (no friendly tie) | 0 | 0.4 | 7.3 [5.8, 8.8] |
| ρ(talk, co-presence) | 0.65 | 0.55 | 0.49 |
| Gini of pair talk | 0.61 | 0.75 | 0.82 |
| talk per co-present pair-hour | 0.187 | 0.046 | 0.021 |
| clustering − co-presence null | −0.13 | −0.33 | −0.34 |
| partner-choice percentile (familiarity) | 0.506 | 0.518 [0.511, 0.525] | 0.515 [0.511, 0.519] |

- **Holds at scale.** Talk per person is constant: a person's talk rate does not depend on how many are around.
  Talk per co-present pair-hour therefore falls about as 1/N (dilution). Ties per person stay at about 3. There is
  no closure beyond co-presence.
- **Changes at scale.** Isolates appear (7 of 89), and talk concentrates on fewer pairs (Gini 0.61 → 0.82).
- **Fragility.** At 45 and 89 people, the partner-choice percentile is slightly above 0.5, with intervals excluding
  it (0.515–0.518). The pre-registered limitation predicts this: the candidate set is the whole place, while
  choice is uniform within 3 m. Familiar people stand closer, for example co-workers at the workplace, and a
  larger place makes the gap wider. The decisive evidence that rule ignores relations is the byte-identical
  behaviour when relations change (§3.7), not this percentile.

**Contention appears only at scale (B1-CONT, second dose).** Purchases per day (`results/pop-food.txt`):
- 12 people: bread 11.8, sandwich 4.3.
- 45 people: bread 40.9 (above the store's 33 a shift), so people also buy apples, milk and juice.
- 89 people: every kind is bought to its production cap: sandwich 72, bread 38, cake, soup and croissant 6.4
  each. Items per person-day fall from 2.12 (45 people) to 1.78 (89 people).

No buy is ever refused. A sold-out kind is simply not offered, so the shortage leaves **no fact**: it shows only
as substitution and fewer purchases.

Who goes without, at 89 against 45 people: the ratio of items per person-day, grouped by the person each copy
copies (same routine):

| Group | first food place in routine | ratio 89 / 45 |
| --- | --- | --- |
| bob | café 07:00 | 0.54 |
| dev | none (park, workplace) | 0.52 |
| felix | store 08:00 (works there) | 0.66 |
| grace | café 07:00 | 0.71 |
| carol | store 07:00 | 0.77 |
| visitor | café 08:00 | 0.81 |
| alice | café 05:30 (works there) | 0.98 |
| erin | café 13:00 | 0.96 |
| wanderer | café 13:00 | 1.06 |
| ivan | café 12:00 | 1.09 |
| hana | café 15:00 | 1.09 |

- **H2 is rejected, in the opposite direction.** Those who reach the café early do *worse*, not those who come
  late. The employers produce at the end of a shift (`shift-ended` at 13:00 for the store and 14:00 for the café;
  `employment` prorates production then). So afternoon visitors meet fresh stock, and morning visitors meet
  shelves the afternoon crowd emptied.
- **Conclusion.** The shortfall is distributed by the timing of restocking relative to everyone's routines, not
  by first come, first served. It is an interaction outcome, because each person's purchases depend on who came
  before. Its *pattern*, though, is fixed by a rule of the employment pack. This is a single-seed-set result
  (10 seeds) on one composition.
- **Does not show.** Hunger: needs are not observable, so going without food cannot be measured as harm.

**Duration.** Shipped Market Town, rule, 3 days (30 seeds), 7 days (the base, 30 seeds), 30 days (10 seeds) and
300 days (5 seeds, 1.06 M facts and about 240 s per run). Levels are as the save states them (last
`relationship-changed` per directed pair, out of 110 directed pairs):

| Horizon | distinct talk pairs (of 55) | friend-or-close directed edges (of 110) | close | familiarity at the 1 000 cap | isolates | clustering vs co-presence null | ρ(talk, co-presence) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3 days | 39.6 | 1.9 | 0 | 0 | 2.0 | 0.17 vs 0.38 | 0.62 |
| 7 days | 49.0 | 14.6 [13.5, 15.7] | 3.8 | 7.2 | 0 | 0.45 vs 0.64 | 0.68 |
| 30 days | 55 | 66.2 [63.6, 68.9] | 41.9 | 49.8 | 0 | 0.88 vs 0.89 | 0.75 |
| 300 days | 55 | **110** | **109** | **110** | 0 | 1.00 vs 1.00 | 0.80 |
| 30 days, half-life 30 d decay | 55 | 55.4 [54.0, 56.8] | 30.6 | (fold invalid with decay) | 0 | — | 0.75 |

- **Saturation (H holds).** With no decay, every pair in the town becomes "close" within a year. The network
  ends complete and uniform, so on long horizons it carries no structure at all. This is an artefact of
  increments without decay plus everyone sharing one home. It is not an emergent regularity.
- **Decay.** A 30-day half-life slows the climb: 31 against 42 close edges at 30 days, behaviour byte-identical.
  It does not change who meets whom, because nothing reads the values.
- **Talk tracks co-presence more closely** the longer the horizon (ρ 0.62 → 0.80): seed noise averages out
  over the schedule.
- **Save growth (R-4.1, measured).** About 3 540 facts per simulated day, so 1.06 M facts and a union of
  `perceived` streams of 0.75–1.2 GB at 300 days. The compact extract is about 2 MB.

### 3.10 B1-DIFF-R and B1-DIFF-LM — information through talk

**Rule relay (B1-DIFF-R).** Rule replies quote the line just heard and the newest line of one other speaker
("Earlier, <Name> said "…" to me"), each cut at 80 characters. Market Town, per week:
- 47.6 (listener, third party) pairs are *told* a line naming a third party;
- 18.6 of them before the listener ever spoke with that person;
- 3.3 pairs never speak directly at all.

Social Café: 58.8 / 22.3 / 0.1. Lakeside: 38.0 / 11.0 / 2.1. Talk forbidden in the café: 46.3 / 19.2 / 5.3.
Overhearing removed: identical behaviour (rule reads only lines addressed to it). Memory off: 0 by construction.
- **Conclusion.** Rule people do learn *of* others second-hand, but only as quoted reply text. The content is
  whatever greeting was quoted, so this is attribution, not information anybody chose to pass on.
  *Note, 2026-12-29 (`ARC-420`): since then rule people quote nobody. Runs from before cannot be compared with later ones on this.*
- **Measurement failure, recorded.** The pre-registered quote-depth histogram is unreliable. A quotation cut with
  "…" loses its closing quote, so nesting scraped from text over-counts depth (depth 3 more frequent than depth 2).
  Depth is not reported.

**LM news (B1-DIFF-LM, exploratory: n = 3 sessions per model).**
- **Setup.** Market Town copy whose Alice persona adds one sentence: "She has just heard that the 6:10 train to
  Harbor City is cancelled tomorrow, and she mentions it to people." Alice is on the LM controller through
  `mineworld server`; the other ten seats are rule. Each session runs 20 wall minutes, about 4 simulated hours
  from 07:00. The token is "Harbor", which appears in no rule line.

| Session | Alice's lines | with the token | told by Alice | lines with the token by others (to Alice / to others) | told *only* by others | simulated minutes |
| --- | --- | --- | --- | --- | --- | --- |
| luna 1 | 64 | 49 | 3 (Bob, Grace, the visitor) | 28 / 32 | 0 | 241 |
| luna 2 | 50 | 48 | 3 (same) | 22 / 52 | 0 | 242 |
| luna 3 | 67 | 63 | 3 (same) | 27 / 29 | 0 | 242 |
| qwen 1 | 24 (incl. rule fallback lines) | 4 | 3 | 7 | 0 | 241 |
| qwen 2 | 51 (incl. fallback) | 0 | 0 | 0 | 0 | 241 |
| qwen 3 | 36 (incl. fallback) | 4 | 2 | 5 | 0 | 241 |
| control (Alice on rule, no model) | 60 | 0 | 0 | 0 | 0 | 240 |

- **Luna** acted on 64 / 50 / 67 of 64 / 53 / 69 consults, with 0 / 5 / 0 invalid answers and 0 / 1 / 0
  fallbacks. It spent US$0.093 over 190 calls.
- **Observed.** Alice mentions the news in 77–96 % of her lines, to everybody she talks to. The three people at
  the café counter that morning hear it from her 5–41 times each.
- **Relays happen.** Rule people pass the line on to each other as "Earlier, Alice Moreau said "…" to me"
  (29–52 such lines a session). But they pass it only among the same three, who already heard it from Alice. In
  4 simulated hours no one outside the café group was reached, not even second-hand.
- **Conclusion.** One LM person with news reaches exactly the people the schedule puts at her counter. Rule
  relays add repetition, not reach. The echo also drives Alice to repeat herself: "Yes, you remember correctly.
  The 6:10 train …" (issue #740).
- **Does not show.** Spread over a day or more, or among several LM people (world-day budgets, #691).

**Qwen and control.**
- **The pinned local `qwen3.5:9b-q4_K_M-mwgate` mostly failed to drive Alice.** Cognition logs: consults
  14 / 12 / 17; acted 4 / 7 / 8; invalid answers 16 / 7 / 21; fallbacks to rule 7 / 4 / 7; breaker trips 2 / 2 / 1;
  timeouts 4 / 4 / 0.
- Alice's lines are therefore mostly rule fallback lines. The news appeared in 4 / 0 / 4 of them and reached 3 / 0 / 2
  people, never second-hand.
- The machine was shared with other lanes' heavy jobs (a Godot matrix and CI parity runs) during these sessions.
  - The configuration here is the one MVP-0A check 10 used at `68a312f05`, before #716: the example with
    `structured_output = "json_schema"` and raised budgets, copied from `_trial-a-final/run-qwen2/local.toml`.
    That run reached 11–13 acted of 14–16 consults.
  - The red-team review reports that #737's run at `d69d8b815` also showed 4 of 10 acted under load.
  - Load is the likely cause, but it is not established.
- **Classification: INCONCLUSIVE** for qwen. The failure is a property of the local model under load, not evidence
  about diffusion.
- **Control.** With Alice on rule (no model), the token appears 0 times in 60 lines, as it must by construction.
- **Spend.** qwen and control US$0.

---

## 4. Deviations from the pre-registration

1. **Fold increments per arm.** The first analysis folded every arm with default increments, so the three
   increment-sensitivity arms failed the fold check. The analysis now reads each arm's
   `configure/relationships.yaml`, and all three pass. This changes only the derived tie counts of those arms;
   their behaviour is identical to base.
2. **Quote depth (B1-DIFF-R H1)** is not reported: the text-scraping measure is unreliable (§3.10). It is
   replaced by the second-hand-before-direct-contact count, defined after the runs and labelled as such.
3. **B1-COORD H2** cannot be tested, because `motivated` never invites.
4. **Lakeside world copy** keeps the directory name `lakeside`, so that its world id (and the Presentation
   Pack's far field) resolves. The arm is `worlds/lk-norel/lakeside`.
5. **Registered on the coordinator's instruction, after the first commit:** B1-NET H5 and B1-CTRL H4 (the
   partner-choice test), and the second pass after #689.
   - They are not in the pre-registration commit `4cc10382e` (13:33 PST). They first appear in a commit together
     with the findings (`ed37cb4c2`).
   - Their timing rests on the coordinator's message ("Go for batch 1 …", item 3, received after 13:33). Two
     run-log times bound it: the first study run's manifest is dated 13:50:58, and `batch1.log` records the start
     at 13:50:48. The lane's record is that the text was written while the sweep waited for a slot, before that
     start. No commit shows it.
   - The tests are analyses of the same saves and change no run. They were fixed, with the stated direction for
     `motivated`, before any study output was analysed. The analysis code (`analyse.py`, the choice percentile)
     was written before the Market Town sweep finished.

---

## 5. What the simulation cannot yet do (for the framework and RU lanes)

Classes:
- **concept**: no term in `CORE_CONCEPTS`.
- **mechanism**: the concepts allow it, but no pack or controller implements it.
- **knob**: implemented, but not variable by configuration.
- **observation/tooling**: the state exists, but is not exported or stated as facts.
- **world content**: a limit of a shipped World Pack, not of the framework.
- **kernel**: needs a kernel effect.

| Capability | Needed by | Class | Detail |
| --- | --- | --- | --- |
| An adoption state a person holds and others perceive | threshold / complex contagion (superstructure row 5) | mechanism | Stance/Assertion are specified, not coded; nothing a person "adopts" is a fact |
| Passing a message on by choice | diffusion along ties | mechanism | rule/`motivated` relay only by reply formatting; no pass-on option |
| Seeding information headless | any diffusion study | mechanism | no scripted-line seat model; only an LM seat in real time (§3.10) |
| Moving home | Schelling (row 8) | mechanism | no relocation Act; homes are authored |
| Contribution, shared pool, sanction | public goods / commons (rows 1, 3) | mechanism (sanction partly concept: Commitment, Provision) | — |
| Price-aware buying, overlapping kinds | posted-price market (row 13) | mechanism | buyers never read a price |
| Collective choice | votes, Provisions (rows 1, 6) | mechanism | #706 |
| Partner choice that reads relations positively | preferential attachment, closure, reputation | mechanism (`motivated` exists; its curve is inverted) | #689 |
| Rule controller's social rates (greet, invite, accept) | dose-response on sociability | knob | compile-time constants |
| Relation values as facts or panels | every network study | observation/tooling | only level crossings are facts |
| Population beyond ≈ 13 in Market Town | scale | world content | `bodies` capacity; a no-`bodies` composition runs 89 |
| Entry and exit mid-run | turnover, demography (row 20) | kernel | A-1 |

---

## 6. Platform gaps found by doing this (proposals for RU-1 … RU-3 and packs)

_Kept in sync with PR #726 (`step-ru-1-3-tooling.md` §2.1 B-1 … B-6)._

1. **All-facts export (RU-3a).** A study had to union twelve `perceived --json` streams and deduplicate them by
   fact id. Facts with no Person audience (`nourishment-assigned`) are lost. Needed: one table per fact type,
   with typed columns, plus an entity table (id, key, kind, name, genesis place, routine).
2. **Relation, needs and position panels (RU-3c).** Relationship values are reconstructed by folding (validated
   here, but only for configurations without decay). Hunger and position are not observable, so "in reach" (3 m)
   cannot be measured and the partner-choice test uses the place as the candidate set.
3. **Refusals per person (RU-3a).** `run` reports refused intents only as aggregates.
4. **Arms without World Pack copies (RU-2a).** Every Interaction List change needed a copied world plus a
   `configure:` edit. A world copy changes the world id, so placebo identity cannot be checked by fingerprint. A
   behavioural content hash that excludes genesis and configuration facts is needed (Q-RUT-17).
5. **Manifest (RU-1).** Hand-assembled: commit, world content hash, run arguments, decision digest, seed, days,
   facts, fingerprint, faults, wall. Not pinnable today: resolved pack hashes from `--packs`, configure files
   actually read, the binary's own build hash.
6. **Structured reply references (conversation pack).** Who is quoted, and at what depth, is scraped from
   text, and truncation breaks it. The `spoke` payload should carry the quoted fact ids.
7. **Rule social bands as decision-list parameters (rule-controller pack).** Without them, sociability cannot
   be a dose.
8. **Scale.** `--stride` must grow with seats (at most 29 seats at the default 30 s) and changes cadence. The
   capacity of a place bounds the population.

---

## 7. Defects found

- **No non-determinism, no crash, no fault.**
  - Every one of the 865 headless study runs, 21 reruns and 3 replays ended with `faults 0`.
  - Same seed gave the same fingerprint 21/21. Replays were byte for byte, 3/3.
- **#686 (open) confirmed and widened**, with evidence in a comment on the issue:
  - all-`motivated` Market Town is silent, 30/30 seeds;
  - `motivated` never invites in any shipped world, 0 in 120 runs across Social Café and Lakeside;
  - its partner choice is anti-familiar. The stranger curve is the subject of #689.
- **#740 (new): rule replies nest and truncate quotations; with an LM partner they become an echo loop.**
  §3.10 is the evidence.
- **Observations that are not defects, recorded for the owners:**
  - A sold-out kind is not offered, so a shortage leaves no fact (§3.9). That is by design; it is a gap for
    observation (§6).
  - Market Town holds at most about 13 people because of `bodies` capacity. That is world content.
  - With default increments, familiarity and regard move together (ρ 0.84). That is a parameter choice.

---

## 8. What was not run

- **The after-#689 pass** (§9): #689 is not merged, and the coordinator asked to hold it until the research themes
  are agreed.
- **Cross-OS reproduction** (Linux, Windows): RU-1's job.
- **Any batch-2 study** (§6 of the pre-registration): held until the operator agrees themes and success
  criteria.
- **Exploratory extensions considered and not run**, to keep batch 1 exactly as pre-registered:
  - longer LM sessions, to see whether the news leaves the café group;
  - at 12 people, production below daily demand (fewer than about 5 sandwiches a day), the only dose that could
    create contention without more people.
- **`bodies-yard`**: no relationships, schedule or group activity, so it is not usable for these studies.

---

## 9. Second pass after #689

Not yet run: #689 was not on `main` when batch 1 ran. When it merges, the arms `mt-motivated`, `sc-motivated`,
`sc-half`, `sc-norel-motivated`, `lk-motivated`, `lk-half` and `lk-norel-motivated` are re-run on that commit
(30 seeds × 7 days), labelled "after #689", and reported beside the numbers above.
