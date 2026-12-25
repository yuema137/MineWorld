# Experiments 1 — first social-simulation studies on `main`: coverage map and pre-registration

**Status.** `DRAFT` — pre-registration, committed (`4cc10382e`) before any study run; batch 1 has since been run as
registered and is reported, as the baseline diagnostic of the current mechanisms, in
[`experiments-1-findings.md`](experiments-1-findings.md). Additions made after the first commit, on the coordinator's instruction, are marked "added 2026-12-06".
They are not in `4cc10382e`. Their timing relative to the first study run rests on the coordinator's message and the
run logs, not on a commit (findings §4 item 5). Pilots (one seed each, labelled) were
run only to check that every measure is computable and every manipulation takes effect. Nothing here
authorizes code. Findings go to `experiments-1-findings.md`; deviations from this document are listed there
as deviations.
**Effort.** `research-use` (`overall.md`, AGREED 2026-12-06). This lane runs studies with what is on `main`;
it builds no RU-1/RU-2/RU-3 tooling and edits no system, kernel, contract, controller or shipped world.
**Base.** `origin/main @ a7559b9d7` (2026-12-06), release build of `mineworld-cli`
(`CARGO_TARGET_DIR=/Users/yuema137/mineworld-worktrees/_targets/exp-social-1`).
**Author.** Delegated Claude subagent, lane `exp-social-1`, branch `research/experiments-1`.
**Operator scope (2026-12-06).** "Since we are doing this, do it comprehensively and thoroughly": a coverage
map over the social framework (§2) is the definition of comprehensive; batch 1 is every study `main` can
support (§4); later batches are planned with their dependencies (§6); a replication family re-expresses
canonical models (§5, to be refined from the literature survey under
`/Users/yuema137/mineworld-worktrees/_evidence/superstructure/`).

Binding rules carried into every study:
- **S-3.** Every conclusion is about what *this simulated world* does under stated assumptions. No claim of
  realism or external validity.
- **S-4.** A phenomenon must arise from interaction between people. Each study states why its outcome is not
  a sum over individuals run independently. A candidate whose outcome is such a sum is rejected.
- **No tuning to an effect.** Arms and levels are fixed here. Anything explored later is labelled
  exploratory and kept apart from the pre-registered analysis.
- **A study that cannot be done on `main` is reported as such**, never replaced by a look-alike.
- **Manipulation by configuration and composition only**: decision lists, `--seat-model`, and World Pack
  copies (under the lane's evidence folder) with `configure/*.yaml`, a changed `systems:` list, or changed
  authored content (routines, production). A study needing a new knob or a new fact is a platform gap (§7).

---

## 1. Audit: what `main` can express and measure (by running it)

All observations below are from runs of the release binary at `a7559b9d7`, 2026-12-06. Pilot outputs:
`/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1/pilot/` and `runs/pilot-*`.

### 1.1 Worlds

| World | People (seats) | Social systems | Runs headless | Notes |
| --- | --- | --- | --- | --- |
| `market-town` | 12 (11; Otto is not a seat and never acts) | conversation, group-activity, relationships, naming, schedule, persona; economy, employment, consumption, needs, sleep, posture, bodies, happenings | yes, 3 days in 1.8–6 s | everyone lives in one place, `apartments`; three jobs (Alice café, Felix store, Ivan newsstand) |
| `social-cafe` | 12 (11) | conversation, group-activity, relationships, naming, schedule, persona, posture, bodies | yes | no economy, needs or sleep |
| `lakeside` | 10 (10) | conversation, group-activity, relationships, schedule, consumption, fishing | yes, needs `--packs entities --packs presentation/mineworld-default` | **two homes**: `cottages` (6) and `boathouse` (4): the only shipped world with residential groups |
| `bodies-yard` | 12 (12) | conversation, bodies, naming | yes | no relationships, no group activity, no schedule: not used |

**Population ceiling (finding).** Market Town cannot be composed with more than about 13 people: `bodies`
refuses a place whose floor cannot hold everyone who can reach it (`bodies-capacity`: `station-tickets`
holds 54 grid points; 23 people need 89). A copy without `bodies` and `posture` (composition only,
`scripts/make_nobodies.py`) validates and runs with 45 and 89 people (`scripts/make_scaled.py`), but
`run` then needs `--stride 100` (`a headless run consults at most 29` seats at the default stride 30).
Scaling is therefore studied on that composition, never against the shipped world (§4, B1-SCALE).

### 1.2 Controllers

| Controller | Social behaviour on `main` (pilot, seed 7, 3 days) | Reads relationships? | Configurable from a decision list |
| --- | --- | --- | --- |
| `rule` | Market Town 396 `spoke`, 78 `invited`; Social Café 897; Lakeside 735 | **no**: greet/approach/invite targets are uniform among those within reach; acceptance is a fixed 70 % | `commute`, `boss`, `needs` (`chance_spend_permille`, `wake_spread_minutes`), `pricing`. **Not** the social bands (greet 20 %, approach 30 %, invite 10 %, join 8 %, answer 75 %, accept 70 %: constants in `cognition/rule-controller/src/{paced,social}.rs`) |
| `motivated` | **Market Town: 0 `spoke`, 0 invitations** (talk 0 for all 11 seats; still open as #689). Social Café 30 `spoke`; Lakeside 48 | **yes**: greet/approach/invite/join multiplied by familiarity and regard curves; an unknown person scores 1 000, a known person at familiarity 0 scores 400 (stranger curve, #689) | base weights per option (`base.greet` …), curves |
| `lm` | Only through `mineworld server` + the LM controller process, in real time (time scale 12). `run` hosts no model (`alice: lm → rule`) | sees `became-acquainted`/`relationship-changed` in memory; never values | backend, model, budgets |

A pilot already shows a controller×mechanism interaction worth a study: Social Café, all `motivated`,
seed 7, 3 days: **30 `spoke` with `relationships`, 218 without it** (`sc-norel`). Removing the pack that
stores who knows whom makes `motivated` people talk seven times more, consistent with the stranger curve.

### 1.3 Facts between people that a save holds (union of every Person's `perceived --json`)

| Interaction | Facts (payload) | Shape (CORE_CONCEPTS §12.2) |
| --- | --- | --- |
| speech | `spoke {speaker, listener, utterance}` (audience: place), `conversation-started` | Act |
| invitation | `invited {inviter, invitee, kind}`, `invitation-accepted`, `invitation-declined` | Agreement |
| group activity | `group-activity-started/-ended {members, kind, place}`, `joined-`/`left-group-activity` | joint Process |
| relationships | `became-acquainted {person, counterpart}`, `relationship-changed {person, counterpart, from, to}` (levels only), `acquaintance-forgotten` | reduction of the above |
| presence | `person-entered-place {person, place, from}` | — |
| market | `sold {buyer, seller, item, price, count}`, `money-transferred`, `stocked`, `items-produced` | Act (posted price) |
| work | `shift-started/-ended`, `wage-due`, `late-for-shift`, `wage-deduction-due` | (Commitment, read as such) |
| eating, sleeping, sitting | `meal-ended`, `items-consumed`, `fell-asleep`, `woke {reason}`, `sat-down`, `stood-up` | Act / Process |

**What a save does not hold as a fact, so cannot be measured directly:**
- **Relationship values.** Familiarity and regard are owned state; only level crossings
  (`relationship-changed`, levels acquaintance/friendly/friend/close) are facts. Values are **reconstructed
  by folding** the facts with the configured increments (+10 familiarity per `spoke` both ways; ±regard per
  invitation answer; +50/+20 per ended activity; clamps 0…1 000 and −1 000…1 000; no decay by default). The
  fold is validated per run: its level crossings must equal the save's `relationship-changed` facts.
- **Refused intents.** A `buy` refused for stock, a `talk` refused by a rule: only aggregate counts in
  `run`'s report (`requests <type> rejected <code> N`), not per person.
- **Hunger and nourishment** (`nourishment-assigned` has no Person audience; `perceived` cannot show it).
- **Where someone is at genesis** is not a `person-entered-place` fact; it is read from the person file.
- **Utterance content** is text only: who is quoted, and how deep, is scraped from the rule reply format.

### 1.4 CLI surfaces used

`run --headless --seed N --days D --save DIR [--decisions F] [--seat-model S=M] [--packs DIR] [--stride S]`
· `validate` (entity ids by key) · `perceived --json --person KEY` (one stream per person; the union,
deduplicated by fact id, is the study's fact table) · `inspect` (fact counts, AC-9) · `replay` (byte-for-byte
determinism) · `decisions`. `run`'s report gives the decision digest, fact count and a history fingerprint
(FNV-1a 64, "for reading; not evidence"; `replay` is the evidence).

### 1.5 Not on `main`, so not studied in batch 1

| Mechanism | Where | Consequence |
| --- | --- | --- |
| Provision vote (Collective choice) | PR #706, open | no collective choice, no Office, no Provision in force |
| World-day LM budgets | PR #691, open | an LM population in a fast headless run starves into `rule` |
| Conversation `Process` | PR #683, open | a conversation has no duration or end |
| `motivated` talks in Market Town; stranger curve | PR #689, open | `motivated` in Market Town is silent; its relation feedback is inverted for new acquaintances |
| Health, mortality, birth; Person entry and exit mid-run | designs only (#688, #687 / A-1) | no newcomers or departures during a run |
| Experiment files, sweeps, manifest, export | RU-1…RU-3, not built | batch 1 runs on shell scripts and a hand-written manifest |
| Haggling by any controller; price-aware buyers | placeholders | no bargaining, no price competition (#678 §3.3) |
| Assertion, Stance, Issue; Commitment as a type | specification only (`social-framework.md`) | no structured statements, no opinions, no obligations as facts |

---

## 2. Coverage map

Rows are the social framework's structure (`docs/CORE_CONCEPTS.md` §§4–15, `social-framework.md` §2) and
the operator's study families. Columns: what produces facts on `main`; what can be varied by configuration;
what can be measured from a save; which study covers it. "—" in the study column is always followed by the
reason.

### 2.1 The six axes

| Axis / concept | Facts on `main` | Varied by configuration | Measurable from a save | Study |
| --- | --- | --- | --- | --- |
| **Who** — Person | every seat; `named`, `appeared` | population (world copy), seat controllers | yes | all |
| Who — Organization | `hired`, shops, `wage-due`, `items-produced` | production, wage, shift (person file copy) | yes | B1-CONT |
| Who — Resource (shared stock) | `stocked`, `sold`, `items-produced` | production per shift, population | purchases per buyer; refusals aggregate only | B1-CONT |
| Who — population size | — | world copy (≤ 13 with `bodies`; 89 without) | yes | B1-SCALE |
| **Inner state** — needs (hunger, tiredness) | `meal-ended`, `fell-asleep`, `woke` | `configure/needs.yaml`, wake spread | eating/sleep times; hunger level **not** | B1-ENC (wake spread only) |
| Inner state — affect | none (no pack) | — | — | — not on main (#688 design) |
| Inner state — beliefs / memory | rule: `ConversationHistory` (owned state, not facts); LM: memory store outside the save | `remembered`, `forget_after_days`, `remember` knob | rule recall lines in `spoke` text; LM recall trace | B1-MEM, B1-DIFF-LM |
| Inner state — dispositions / traits | `persona-authored`, attributes (static) | person file copy | static only | — no pack changes them during a run (`person-model.md` §1 b) |
| **Relation** — familiarity | folded from `spoke`, activities | `configure/relationships.yaml` increments, decay curves | reconstructed (fold), validated against level crossings | B1-NET, B1-SCALE |
| Relation — regard (signed, separate) | folded from invitation answers, activities | same | reconstructed | B1-NET, B1-CTRL |
| Relation — levels | `relationship-changed` | thresholds are code constants | yes | B1-NET |
| Relation — Commitment | none as a type (a shift, an accepted invitation read as one) | — | shifts only (`late-for-shift`) | — no Commitment facts; lateness is single-person accounting (rejected, S-4) |
| **Rule / Institution** — rules-in-use (permit/forbid by place, class) | refusals (aggregate); absence of the act in the place | Interaction List `rules:` and `regions:` per pack | yes (where acts happen) | B1-RULE |
| Rule — Office, Provision, procedure | none | — | — | — #706 (batch 2, B2-GOV) |
| **Protocol** — Act (speech) | `spoke` | range, gap, audience, remember | yes | B1-ENC, B1-NET, B1-MEM |
| Protocol — Agreement (invitation) | `invited`, `-accepted`, `-declined` | invite range, lifetime, region rules | yes | B1-COORD |
| Protocol — Agreement (haggling) | `price-proposed` … exist, no controller proposes | — | — | — no controller uses it (#678 §3.3) |
| Protocol — Collective choice | none | — | — | — #706 (B2-GOV) |
| Protocol — joint Process | group activity; shift | `activity_length` | yes | B1-COORD |
| Protocol — Assertion | none | — | — | — specification only |
| **Change** — Event with cause | every fact (AC-9) | — | `inspect` | determinism checks in every study |
| Change — update functions (relation values) | reductions of the facts above | increments, decay | via the fold | B1-NET, B1-SCALE (decay sensitivity) |
| Change — trait change, persona evolution | `trait-changed` exists, no pack proposes | — | — | — no proposer on main (`person-model.md`) |

### 2.2 Study families requested by the operator

| Family | Batch 1 study | Can main do it? | What limits it |
| --- | --- | --- | --- |
| Diffusion of information through conversation | B1-DIFF-R (rule relay), B1-DIFF-LM (LM source, rule relays) | rule: only mechanical quotation (reply quotes the line heard plus one other speaker's newest line, cut at 80 characters); LM: real content, real time only | no headless way to tell one person something; no pass-on choice in rule/motivated; no adoption state |
| Formation and structure of the relation network | B1-NET | yes (rule; motivated where it talks) | values reconstructed by fold |
| Encounter structure and its drivers | B1-ENC | yes | rule's social bands not variable |
| Coordination and contention | B1-COORD (invitations), B1-CONT (shop stock) | yes | refusals not per person; seats (sit points) contention not measured (no `sit` refusal fact) |
| Controller comparison | B1-CTRL (rule vs motivated; mixed) | yes in Social Café and Lakeside; Market Town `motivated` silent (#689) | stranger curve (#689) |
| Perturbation through a social channel | B1-SHIFT (hours of one group), B1-RULE (a place closed to talk) | yes | newcomers mid-run: no (A-1); newcomers at genesis only, as B1-SCALE |
| Memory | B1-MEM | rule history (knock-out); `motivated` relation feedback (pack knock-out) | rule memory is owned state, not facts |
| Scaling | B1-SCALE | 12 → 45 → 89 people (no-`bodies` composition); 3 → 30 → 300 days (shipped world) | `bodies` capacity; stride |
| Replication of canonical models | §5 | partially | see §5 |

---

## 3. Common method (applies to every study unless the study says otherwise)

**Runs.** `mineworld run WORLD --headless --seed s --days D --save SAVE [arm args]`, seeds **1…30** for every
arm (common random numbers: an arm and its baseline share seeds, so differences are paired), D = **7** days
unless stated. 30 seeds because a run takes seconds, the measured seed-to-seed spread of pair counts is about
±3 on 47 distinct pairs (#678 §2), and a paired bootstrap over 30 gives intervals narrow enough to separate
effects of that size; larger effects need no more.

**Extraction** (`scripts/run_one.sh`, `scripts/extract.py`). After each run: `perceived --json` for every
person in `population`, union deduplicated by fact id, reduced to `facts.tsv.gz` (kept types only, `spoke`
text replaced by length, quote depth, third parties named and recall flag; text kept only for LM runs),
`counts.tsv`, `people.tsv`, `run.txt`, and one manifest row; the save is deleted.

**Manifest** (R-2 in miniature; one TSV row per run): arm, commit, world path, world content hash (SHA-256
over the sorted files of the world directory, first 16 hex), extra `run` arguments, decision digest, seed,
days, fact count, history fingerprint, faults, wall seconds, exit status.

**Determinism.** For each arm, seeds 1–3 are run twice and fingerprints compared; three saves per study
family are kept long enough for `mineworld replay` (must end `reproduced byte for byte`).

**Derived quantities** (`scripts/analyse.py`, written before the runs and kept beside the data):
- *Location timeline*: each person's place from the person file at genesis, then each
  `person-entered-place`. *Co-presence* `C_ij`: seconds i and j are in the same place.
- *Talk weight* `W_ij`: count of `spoke` with {speaker, listener} = {i, j}; directed `W_i→j`.
  *Greeting* = a `spoke` whose text is not a reply (no recall flag and depth 0); *reply* otherwise.
- *Talk rate* `W_ij / C_ij` (per co-present hour).
- *Folded values* `F_i→j`, `R_i→j` (familiarity, regard) at the end of the run, from the increments in force.
  *Fold check*: crossings of the derived level equal the save's `relationship-changed` facts (count and
  pairs); a run failing the check is reported and excluded.
- *Friendly tie*: `F ≥ 300 ∧ R ≥ 100` in both directions (level ≥ friendly), chosen because the binary
  acquaintance graph saturates (≈ 52 of 66 pairs in 3 days, #678 §2).
- *Authored schedule overlap* `S_ij`: minutes per day the two `routine:` lists put i and j in the same place.

**Statistics.** Per seed one value per metric; report median, IQR and mean with a 95 % percentile bootstrap
interval (10 000 resamples, fixed resampling seed). Arm effects are paired differences over common seeds with
a bootstrap interval. Pair-level associations are Spearman ρ computed per seed and summarised the same way.
An effect "holds" when its interval excludes 0 **and** it has the pre-registered sign. A headline result is
**fragile** if it fails in any sensitivity arm listed for it.

**Sanity checks in every study.** *Placebo*: `mt-placebo-currency` (currency symbol `$` → `US$`, no
behavioural channel) must leave `spoke` rows identical seed by seed. *Seed-only*: a second seed set changes
counts but not the direction of any headline effect. *By construction*: a check per study where the effect
must appear.

---

## 4. Batch 1 pre-registrations

Arm worlds are built by `scripts/make_arms.py`, `make_nobodies.py`, `make_scaled.py` from the shipped
worlds into `_evidence/exp-social-1/worlds/`; every copy passes `mineworld validate`.

### B1-ENC — Who meets and talks with whom, and why

- **Question.** Does the authored schedule (who is told to be where when) determine who talks to whom, or does
  talk carry structure beyond co-presence?
- **Why interaction.** `W_ij` needs both people present and one choosing the other among everybody present;
  the number of others present dilutes it.
- **Mechanism.** Routines → co-presence → rule controllers greet a uniformly drawn person within 3 m; replies
  answer the speaker.
- **Hypotheses.** H1: `ρ(W, C) ≥ 0.6` per seed (co-presence explains talk). H2: given co-presence, the talk rate
  `W/C` does **not** depend on pair identity beyond crowding: the rate is lower in crowded places (inverse to
  the mean number of others present), and no pair has a rate outside the seed spread. H3: `ρ(C, S)` is high:
  realised co-presence follows the authored schedule. **Against**: `ρ(W, C) < 0.4`, or a stable pair-specific
  rate (same pairs high across seeds after controlling for place crowding).
- **Arms.** base `market-town`; voice range 1 500 / 6 000 (`mt-range*`); wake spread 0 (`--decisions
  no-wake-spread.yaml`). Robustness: `social-cafe`, `lakeside` (rule).
- **Outcomes.** `ρ(W,C)`, `ρ(C,S)`, distinct talk pairs, talk rate by place, Gini of `W`.
- **Checks.** Placebo (above). By construction: `mt-cafe-talkban` has no `spoke` in the café.
- **Does not show.** That people seek each other out: rule controllers do not choose partners.

### B1-NET — Structure of the relation network (familiarity and regard separately)

- **Question.** What network do encounters produce: friendly ties, reciprocity, clustering, isolates,
  homophily by home or routine group, and how familiarity and regard relate?
- **Why interaction.** A tie is a joint product of two people's talk and invitations; clustering and
  homophily are properties of triads and groups.
- **Mechanism.** Fold of `spoke`, invitation answers and activities (§3).
- **Hypotheses.** H1: friendly-tie clustering equals that of the co-presence graph thresholded at the same
  density (no triadic closure beyond co-presence). H2: homophily by home in Lakeside (cottages vs boathouse)
  is positive in `W`, and vanishes in the rate `W/C`. H3: familiarity and regard are positively but weakly
  related (`ρ < 0.5`): familiarity comes from talk, regard from invitation answers. H4: some negative-regard
  edges exist (declines) and none is a friendly tie. **Against** H1: observed clustering above the
  co-presence graph's interval.
- **H5 (added 2026-12-06 on the coordinator's instruction; timing: findings §4 item 5): relations have no causal
  role in `rule` behaviour.** `rule` picks greeting partners uniformly among people in reach and never reads
  relationships. Decisive test: for every greeting, the chosen listener's percentile, among everybody in the
  speaker's place at that instant, by the speaker's prior folded familiarity (and, separately, regard) toward
  each candidate. Under independence the mean percentile is 0.5. Estimate: mean over seeds with a bootstrap
  interval. **Against**: an interval excluding 0.5. The contrast is B1-CTRL H4 (`motivated`, which reads
  relations). Limitation stated in advance: the candidate set is the place, not the 3 m reach (positions are
  not exported), so physical proximity correlated with familiarity could bias the percentile upward even under
  uniform choice within reach; a percentile of 0.5 is therefore a stronger result than a small excess.
- **Arms.** base, plus increments sensitivity: `spoke_familiarity` 5 / 20, `declined_regard` −100
  (`configure/relationships.yaml` copies). Robustness: `social-cafe`, `lakeside`.
- **Outcomes.** friendly-tie density, isolates (no friendly tie), reciprocity of greeting initiation
  (share of pairs with greetings both ways), clustering, homophily (mean `W` and `W/C` within vs between
  groups), `ρ(F, R)`, share of negative-regard edges.
- **Checks.** Fold check (every run). By construction: `mt-norel` has no relationship facts.
- **Does not show.** Feedback: rule controllers never read relationships.

### B1-SHIFT — Shifting one group's hours (perturbation through a social channel)

- **Question.** Moving the three workplace residents (Dev, Grace, Hana) to a late shift: whose ties change,
  including ties between people who were **not** moved?
- **Why interaction.** The moved group's absence changes who else is present for the unmoved; because a rule
  person picks a partner uniformly among those present, pairs among unmoved people can gain talk (spillover).
- **Mechanism.** Routine copy (`mt-shift-late`); co-presence → talk.
- **Hypotheses.** H1: pairs (moved, unmoved) whose overlap falls lose `W` (difference in differences against
  their baseline, paired by seed). H2 (spillover): pairs among unmoved people present at the café in the
  morning gain `W`. **Against** H2: no change in unmoved pairs (interval includes 0).
- **Outcomes.** ΔW per pair class (moved–moved, moved–unmoved, unmoved–unmoved, split by whether `S_ij`
  changed); Δ friendly ties.
- **Checks.** Placebo; by construction: Dev/Grace/Hana are never at the workplace before 13:00.
- **Does not show.** Any choice to keep or drop friends: no controller reads ties.

### B1-RULE — A rule-in-use: talk forbidden in the café

- **Question.** When the café forbids talk (a region rule), does talk move elsewhere or disappear, and which
  ties lose?
- **Why interaction.** Displacement depends on where the others go next; lost ties are pairs whose only
  meeting place was the café.
- **Arms.** `mt-cafe-talkban`; `mt-cafe-inviteban` (invitations forbidden there).
- **Hypotheses.** H1: total `spoke` falls by less than the café's share (partial displacement). H2: pairs whose
  `S_ij` is mostly café lose friendly ties. H3: invite ban moves invitations elsewhere and lowers total
  regard gain.
- **Checks.** By construction: 0 `spoke` (0 `invited`) in the café. Placebo.
- **Does not show.** Enforcement, sanctions or compliance: the rule is a hard refusal.

### B1-COORD — Invitations and joint activities

- **Question.** How are invitations answered, how large do activities get, and does a decline shape later
  interaction between the same two people?
- **Why interaction.** An Agreement has two parties; activity size depends on joins by others.
- **Hypotheses.** H1 (rule): acceptance ≈ 70 % regardless of pair, time or prior decline: a rule artefact.
  H2 (motivated, Social Café): after A declines B, B's later invitations to A fall relative to B's other
  invitees (regard feedback). **Against** H2: no difference.
- **Arms.** base rule; Social Café rule vs motivated.
- **Outcomes.** acceptance rate by hour and by prior decline; activity size distribution; P(B invites A
  again | A declined B) − P(B invites A again | A accepted B).
- **Does not show.** Coordination on a time or a place: an invitation names only a kind.

### B1-CONT — Contention for the café's stock

- **Question.** When the café makes fewer sandwiches, who goes without, and does it depend on who came first?
- **Why interaction.** A unit one person buys is a unit another cannot: each buyer's outcome depends on the
  others' earlier purchases (first come, first served).
- **Arms.** production 66 (base) / 22 (`mt-scarce`) / 6; and population 12 / 45 / 89 (scaling composition,
  sandwich 66) — the second is the stronger dose.
- **Hypotheses.** H1: `sold` sandwiches per day saturates at production. H2: the shortfall falls on people
  whose routines bring them to the café later in the day (rank correlation of shortfall with arrival hour).
  **Against**: shortfall uniform across people.
- **Outcomes.** sandwich `sold` per buyer per day vs baseline; aggregate `buy rejected` counts from
  `run.txt`; other food bought instead (substitution).
- **Does not show.** Hunger consequences (hunger is not a fact), prices (buyers are price-blind).

### B1-CTRL — `rule` versus `motivated`, and the relation feedback

- **Question.** Holding the world fixed, does `motivated` produce social structure that `rule` does not, and
  how much of it comes from reading relationships?
- **Why interaction.** `motivated` weighs a partner by the relation values that earlier interactions with that
  partner produced: a feedback loop between people.
- **Arms.** Social Café and Lakeside: all `rule`; all `motivated`; half `motivated` (`--seat-model` for 5
  seats); all `motivated` without `relationships` (`sc-norel`; Lakeside equivalent). Market Town all
  `motivated` (expected silent, reported).
- **Hypotheses.** H1: `motivated` talks far less than `rule` (pilot 30 vs 897). H2: removing `relationships`
  raises `motivated` talk (pilot 218 vs 30): the stranger curve makes known people less attractive than
  unknown ones. H3: with `relationships`, `motivated` talk is **less** concentrated on repeat partners than
  without (anti-preferential), the opposite of homophily. **Against** H3: repeat-partner share higher with
  relationships.
- **H4 (added 2026-12-06 on the coordinator's instruction; timing: findings §4 item 5).** In `motivated`, partner choice is **not** independent of prior
  familiarity: the percentile test of B1-NET H5 departs from 0.5. Pre-registered direction on this commit:
  **below** 0.5 (the stranger curve favours the less familiar). After #689 (stranger at familiarity 0 with
  neutral regard): above 0.5.
- **Outcomes.** spoke volume; repeat-partner share (share of greetings to someone greeted before);
  concentration (Gini of `W`); distinct pairs; partner-choice percentiles.
- **Second pass (coordinator, 2026-12-06).** When #689 is on `main`, every arm involving `motivated`
  (B1-CTRL, B1-COORD's motivated arm, Market Town all-`motivated`) is re-run on that commit, rebuilt in a
  separate target, labelled "after #689"; both passes are reported, and the change between them is itself a
  finding (sensitivity of social structure to three controller parameters).
- **Does not show.** What a fixed `motivated` (#689) would do, until the second pass.

### B1-MEM — Memory and its feedback

- **Question.** Does what people remember of each other change who they talk to?
- **Arms.** `mt-remember-off` (listeners keep no line) vs base; for `motivated`, B1-CTRL's `norel` arm.
- **Hypotheses.** H1: recall lines vanish (by construction). H2: total talk falls (pilot 396 → 160) because a
  rule reply needs a heard line in history; H3: the **pattern** of who talks to whom (`ρ` of `W` with base,
  normalised) is unchanged: memory changes volume, not partner choice.
- **Does not show.** LM memory feedback (B1-DIFF-LM is the only LM study in batch 1).

### B1-DIFF-R — Second-hand knowledge through rule replies

- **Question.** How far does attribution travel: does a person hear *about* a third party through others,
  how many hops deep, and does overhearing matter?
- **Why interaction.** A third party's line reaches a listener only through a chain of speakers.
- **Mechanism.** Rule reply: "You said "…". Earlier, <Name> said "…" to me.", each quotation cut at 80
  characters.
- **Hypotheses.** H1: the depth at which a name is still readable is ≤ 2 in almost all lines (truncation).
  H2: with `spoke` audience restricted to participants (`mt-spoke-private`), what people perceive shrinks but
  behaviour is unchanged (rule reads its own history, which holds only lines addressed to it).
- **Outcomes.** distribution of naming depth; share of (listener, third party) pairs learned only second-hand
  before any direct contact.
- **Does not show.** Diffusion of a message anyone chose to pass on.

### B1-DIFF-LM — A piece of news from one LM person (exploratory, both models)

- **Question.** If one person driven by a language model knows a piece of news, how far does it get?
- **Design.** World copy of Market Town whose Alice persona adds one sentence with a token absent from every
  rule line ("the 6:10 train to Harbor City is cancelled tomorrow"). `mineworld server` + LM controller for
  Alice only, as in `trial-a-social-sim.md` check 10, 20 wall minutes per session (≈ 4 simulated hours),
  **3 sessions per model** (`qwen3.5:9b-q4_K_M-mwgate` local; `gpt-5.6-luna`). Others `rule`.
- **Outcomes.** token mentions by Alice; persons who heard the token directly, and via a rule relay (hop 2);
  reach over simulated time.
- **Control.** The same world with Alice on `rule` (token appears 0 times by construction).
- **Spend.** luna about US$0.03 per 20-minute session at check 10's rate; ≤ US$0.20 in total; hard stop
  US$5 (lane).
- **Does not show.** Spread among LM people (only one LM seat; world-day budgets #691 not on main); n = 3 is
  exploratory.

### B1-SCALE — Do the regularities hold at larger size and longer time?

- **Population.** No-`bodies` composition at 12, 45, 89 people (`--stride 100` in all three); 10 seeds × 7 days.
  Outcomes: `ρ(W,C)`, talk rate per co-present hour vs crowding, friendly-tie density, degree Gini.
  H: talk per person stays roughly constant while partners per person grow; ties per person do **not** grow
  linearly (dilution).
- **Duration.** shipped Market Town 3 / 30 / 300 days (30 / 10 / 5 seeds). Outcomes: friendly/friend/close
  level shares over time, familiarity saturation at the 1 000 clamp. H: with no decay, every co-present pair
  reaches the top levels and the network becomes complete (saturation artefact); sensitivity with a decay
  curve (`familiarity_decay`) where the catalogue offers one.
- **Does not show.** Turnover (no entry/exit, A-1).

---

## 5. Replication family (to be refined from the literature survey)

A canonical model counts only if it is expressed by composition and configuration and its known
qualitative result is tested; a model that cannot be expressed is reported, never approximated.

| Canonical model | Known result | Expressible on `main`? | Missing |
| --- | --- | --- | --- |
| Threshold / complex contagion (Granovetter 1978; Centola & Macy 2007) | cascades depend on thresholds and clustering | **no** | an adoption state a person holds and others perceive; a pass-on choice |
| Diffusion along ties, weak ties (Granovetter 1973) | bridges carry news between clusters | partly (B1-DIFF-LM, one LM source) | headless seeding; LM populations (#691) |
| Homophily / Schelling segregation (Schelling 1971) | mild preferences → segregation | **no** for Schelling (no residential choice; one shared home in Market Town); homophily by home measurable in Lakeside (B1-NET H2) | a move-home action; a preference over neighbours |
| Triadic closure (Rapoport 1953; Kossinets & Watts 2006) | friends of friends become friends | test only (B1-NET H1): no mechanism introduces third parties | introductions; partner choice by mutual acquaintances |
| Preferential attachment / rich club | heavy-tailed degree | test only (B1-NET, B1-SCALE) | partner choice by popularity |
| Public goods / commons (Ostrom 1990) | cooperation decays without sanctions; institutions sustain it | **no** | a contribution action, a shared pool, sanctions (partly #706) |
| Posted-price market (Smith 1962; Bertrand) | prices converge; competition | **no** (buyers price-blind; two shops sell no common kind) | price-aware buying, overlapping kinds, haggling (#678 §3.3) |
| Contact structure from activity spaces (time geography, Hägerstrand) | who meets is set by space-time paths | **yes** (B1-ENC, B1-SHIFT) | — |
| Collective choice (median voter, Condorcet) | majority rule outcomes | **no** | #706 |

The framework lane's de-duplicated list of 20 canonical models (`superstructure.md` §7, draft PR #731, r2 head
`f02a5162e`: row 10 split into 10a status from expectation states, valuation layer only, and 10b status from
deference ties, a pack-declared deference value; row 14 measures trust as an act, sending money) refines this
table: rows 1, 2, 4, 5 (public goods with punishment then a voted fine; bounded confidence held vs
expressed; the iterated prisoner's dilemma tournament with Controller rebinding; threshold / complex contagion)
need packs over today's concepts plus GOV-a; rows 3, 6, 9, 10 need the proposed vocabulary; row 20 waits for
A-1. None of the 20 is runnable on `main @ a7559b9d7` as a faithful re-expression; batch 1 reports that, row by
row, in the findings' "what the simulation cannot yet do" section.

---

## 6. Batch 2 and later (planned; run when unblocked)

| ID | Study | Dependency |
| --- | --- | --- |
| B2-GOV | Provision vote: turnout, how relations and stance shape outcomes, rule change feeding back into behaviour | #706 merged |
| B2-LMPOP | LM populations (several LM seats) for diffusion and memory feedback, both models | #691 merged; budget per world day |
| B2-CTRL | `motivated` in Market Town with corrected stranger curve: repeat B1-CTRL there | #689 merged |
| B2-PROC | conversation length and turn-taking as a joint Process | #683 merged |
| B2-LIFE | health, mortality, birth, fertility policy; entry and exit of Persons | H-1 (#688), A-1 (#687) packs |
| B2-PRICE | posted-price competition, bargaining | price-aware buyers, overlapping kinds, haggle band |
| B2-REPL | replication family rows marked "no" above | per row |
| B2-SWEEP | every batch-1 study rerun through RU-2 sweeps and RU-3 tables, cross-OS fingerprints | RU-1…RU-3 |

---

## 7. Platform needs observed while preparing batch 1 (input to RU-1…RU-3; grows in the findings)

1. **Run manifest (RU-1).** Fields this lane had to assemble by hand: commit, world content hash, extra `run`
   arguments, decision digest, seed, days, fact count, fingerprint, faults, wall. Not pinnable from the CLI
   today: the hash of each pack resolved from `--packs`, and of the configure files actually read.
2. **Arms (RU-2).** Every Interaction List change required a World Pack copy; a run-level section override
   (like `--decisions`) is missing. Rule controller social bands are compile-time constants.
3. **Export (RU-3).** No all-facts export: a study unions twelve `perceived` streams. Relationship values,
   refused intents, hunger are not facts. Utterance structure (who is quoted) is scraped from text.
4. **Scale.** `bodies` capacity bounds population per place; `--stride` must grow with seats and changes
   cadence.

---

## 8. Wall time and spend estimate

| Block | Runs | Wall (estimate) |
| --- | --- | --- |
| Market Town arms, 7 days (≈ 14 arms × 30 seeds) | ≈ 420 | ≈ 50 min at 2 in parallel |
| Social Café, Lakeside arms (≈ 9 × 30) | ≈ 270 | ≈ 15 min |
| Scaling population (3 × 10 × 7 days; 89 people ≈ 2.5 min a run) | 30 | ≈ 35 min |
| Duration (3 d × 30, 30 d × 10, 300 d × 5) | 45 | ≈ 60 min; 300-day saves ≈ 1.5 GB each, deleted after extraction |
| Determinism reruns and replays | ≈ 60 | ≈ 10 min |
| B1-DIFF-LM, 2 models × 3 sessions × 20 min (+ control) | 7 | ≈ 2 h wall (models in turn) |

Total ≈ 4–5 h of machine time, through `cast-slots/with-slot.sh`. luna spend ≤ US$0.20 (cap US$5).
