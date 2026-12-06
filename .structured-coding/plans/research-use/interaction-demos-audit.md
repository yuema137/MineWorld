# Interaction-driven simulation demos: mechanism audit, metrics and validity checks

**Status.** `DRAFT`, an audit and a proposal. It authorizes no code. It sits under the research-use
overall plan (PR #667, `research-use/overall.md`, not yet merged) and does not override it. Long-term gaps
in the person model (motivation, evolving persona, institutions) belong to the sibling document
`research-use/person-model.md` and are not repeated here.
**Base.** `origin/main @ 963f0ae5`, built with `cargo build -p mineworld-cli`, audited 2026-12-05/06.
**Author.** A delegated Claude subagent for the primary coordinator.

## 0. Criterion (operator, 2026-12-06)

A demo counts only if its outcome comes from **interaction between people**: a macro pattern that cannot
be computed by summing individuals run independently (Coleman's boat: macro condition → each person's
situation → interaction → macro outcome). The platform owes **internal validity** only: the causal chain
from the lever to the outcome must exist in the simulation, and agents must be able to respond. Matching
reality is out of scope (#667 §1.3).

Verdicts per controller kind: **LIVE** means every link exists and the outcome moves. **DEAD** means a link
is missing, so the lever changes nothing. **TRIVIAL** means the effect is mechanical, with no behavioural or
interactive response.

## 1. Dropped as stand-alone demos: food price and lateness fine (both TRIVIAL)

- **Food price.** Prices are genesis data in `organizations/*.yaml` (`cafe-company.yaml:23`,
  `corner-store.yaml:17`). They are not an Interaction List parameter, so changing them needs a World Pack
  copy. No `run` flag overrides a section (`tools/cli/src/main.rs:486-495`: only `--decisions` and
  `--seat-model`).
  - `rule` buys the kind that nourishes most (by kcal) and never reads a price. Money matters to it only
    when a buy is refused `insufficient-funds` (`cognition/rule-controller/src/fetch.rs:13-27`).
  - `motivated` scores food by hunger and never reads a price (`cognition/motivated/src/considerations.rs:169-186`).
    On `main` it never eats at all (#600).
  - The LM prompt lists a buy as `N. buy`, with no item, no price and no wallet
    (`cognition/lm-controller/src/mineworld_cognition/controller/prompt.py:207-213`,
    `situation.py:169-180`). The agent client does show prices.
  - Wallets hold USD 10,000 to 25,000, against at most about USD 48 a day of food. Money never binds within
    a demo's horizon.
  - Result: accounting only.
- **Lateness fine.** Under the default `commute: plan`, `rule` is never late. The test asserts this:
  AC-LE2-1, `tools/cli/tests/lateness.rs:5`. Lateness exists only under `commute.mode: at-boundary`, a
  decision-list knob.
  - No controller reads `late-for-shift`, a deduction or its income. Only a manager's `penalize` band reads
    lateness (`cognition/rule-controller/src/boss.rs`).
  - Market Town has no `configure/employment.yaml`, so the deduction is off and needs a World Pack copy.
  - Pay is per second present (`worlds/market-town/people/alice.yaml:66-75`), so lateness already
    lowers income mechanically.
  - Result: accounting only.
- Both remain valid *inputs* to a richer person model. See `person-model.md`.

## 2. Empirical baseline (no model, no paid call)

Market Town, `mineworld run --headless --days 3`, rule seats unless stated. Talk metrics come from the
`spoke` facts, collected from every person's `perceived --json` and deduplicated by fact id. There are 12
persons, so 66 possible pairs. Each cell gives the values at seeds 7 / 8 / 9.

| Arm | `spoke` facts | distinct talk pairs | `became-acquainted` pairs | relay lines (`Earlier, …`) |
| --- | --- | --- | --- | --- |
| baseline (range 3 000 mm) | 396 / 367 / 391 | 47 / 48 / 42 | 52 / 52 / 53 | 239 / 193 / 229 |
| `conversation.range` 1 500 | 251 / 286 / 288 | 40 / 40 / 39 | 50 / 49 / 51 | 138 / 130 / 169 |
| range 6 000 | 406 / 403 / 401 | 44 / 44 / 40 | 51 / 54 / 50 | 245 / 231 / 238 |
| range 12 000 | 454 / 393 / 405 | 50 / 41 / 40 | 54 / 52 / 50 | 293 / 216 / 239 |
| talk forbidden in the café (region rule) | 307 / 301 / 306 | 37 / 37 / 35 | 51 / 49 / 51 | 192 / 152 / 162 |
| knock-out: `spoke` `remember: off` | 160 / 151 / 157 | 47 / 45 / 43 | 53 / 55 / 54 | **0 / 0 / 0** |
| wake spread 0 (`--decisions`), seed 7 | 419 | 46 | 50 | 251 |
| negative control: currency symbol `US$`, seed 7 | 396, **byte-identical `spoke` rows** | 47 | 52 | 239 |
| all `motivated`, seed 7 | **0** | 0 | 0 | 0 |

How the arms were built and checked:

- The conversation levers are World Pack copies with a `configure/conversation.yaml` and `conversation`
  added to `configure:`. Each copy passes `mineworld validate`.
- The same seed reproduced byte-identical `spoke` rows.

What the table shows:

- **Volume.** Talk volume responds to voice range, saturating above 3 000 mm.
- **Structure.** Distinct pairs fall only at 1 500 mm (−6 against a seed spread of about ±3). The café ban
  lowers them more (−10).
- **Ceiling.** The binary acquaintance graph is near-complete (≈52/66) in every arm. Binary density is
  therefore a useless metric for a 12-person town.
- **Weak lever.** The wake spread moves nothing beyond seed noise.
- **Motivated.** All-`motivated` Market Town produces **no talk and no invitations** (`activity … talk 0`
  for every seat, with 540 `stopped-short`). All-`motivated` Social Café talks (15 `spoke` a day).
  - Probable cause, unconfirmed: in a needs-and-posture world, `agenda` (900), `sit` and `stay-seated`
    (1 000) outscore `greet` (≤ 300), so a social choice never reaches the top band
    (`cognition/motivated/src/settings.rs:242-259`).
  - This is a #600-class defect and must be fixed before any `motivated` demo.

## 3. Candidates: chain, verdict and the facts that carry it

### 3.1 Message diffusion (keep)

The chain: seed line → listener's state → listener's later speech → next listener.

- **Lever and injection.** Headless `run` has **no way to tell one person something**. It hosts no player,
  and no decision model says a scripted line. Today the only path is a hosted `server` plus
  `clients/agent` (`mineworld-agent`) speaking from a seat, which runs in real time (`time_scale` 12).
- **State.** `conversation` keeps a listener-only `ConversationHistory`: at most 32 lines, and only lines
  *addressed* to that person (`systems/conversation/src/system.rs:230-261`). The `spoke` fact itself has a
  place audience, so bystanders *perceive* it (`systems/conversation/src/interactions.rs:28`).
- **rule.** A seat relays only when answering someone.
  - The reply quotes the line just heard, plus the newest line of the **lowest-id** other speaker
    (`cognition/rule-controller/src/act.rs:119-139`, `paced.rs:420-437`).
  - Each quotation is cut to 80 characters (`act.rs:26`) and every hop adds a 26-character prefix, so
    content dies within about 2 hops. Observed runs nest only echoes: `You said "I remember you. You said "I remember you. …`.
  - What spreads is an artefact of reply formatting, not a message a person chose to pass on.
  - Verdict: **TRIVIAL** (mechanical echo, ≤ 2 hops).
  - The knock-out confirms the pathway is real: `remember: off` gives 0 relays.
- **motivated.** It uses the same `reply_to` (`cognition/motivated/src/model.rs:177-205`), but in Market
  Town it never speaks. Verdict: **DEAD** (§2).
- **LM.** Memory holds every *perceived* `spoke`, overheard lines included, rendered as "X said … to Y"
  (`memory/render/__init__.py:133`). Recall with `--trace` cites fact ids, so attribution is auditable.
  Whether a seat actually uses what it remembers is #565's acceptance. Verdict: **LIVE in principle,
  unproven**. It needs a model, and #565.
- **Smallest changes to make it live with no model.**
  1. A deterministic **scripted-line seat model**, a Controller Pack with no kernel or System change: say
     these words to this person at this time.
  2. A rule/`motivated` **pass-on band**: when talking, with probability `p`, repeat the innermost
     non-reply line heard and not yet passed to this listener, verbatim and attributed. `p` becomes the
     dose lever.

### 3.2 Social network formation

The chain: shared condition → co-presence → `greet`/`invite`/`accept` → `spoke` and `group-activity-ended`
→ `relationships` values.

- **Values.** `relationships` reduces facts into edge values (`systems/relationships/src/lib.rs:10-16`):
  - each `spoke` adds familiarity +10;
  - an accepted invitation adds regard +50;
  - a declined invitation subtracts 30 from the inviter's regard for the decliner;
  - an ended activity adds familiarity +50 and regard +20.
- **rule.** The greeting target and the invitee are uniform among the people within reach
  (`paced.rs:466-475`, `social.rs:86-108`), and acceptance is a fixed 70 % (`social.rs:36`). Nothing reads
  `relationships`.
  - The network is shaped by co-presence alone: voice range, place rules and schedules. It is a genuine
    macro outcome of interaction, but it has **no feedback**: no preferential attachment and no triadic
    closure.
  - Verdict: **LIVE (structure only, no feedback)**. Measured in §2.
- **motivated.** `greet`, `approach`, `invite` and `join`, and the yes/no on an invitation or a reply, are
  multiplied by curves of familiarity and regard (`considerations.rs:242-299`, `model.rs:121-172`). This is
  real feedback. Two problems:
  - It is silent in Market Town (§2).
  - Flaw: a person with **no** acquaintance record scores 1 000, while a known person at familiarity 0
    scores 400 (`settings.rs:271`, `considerations.rs:247-249`). So strangers are preferred over new
    acquaintances, which inverts homophily.
  - Verdict: **DEAD today, LIVE once fixed.**
- **LM.** It sees `became-acquainted` and `relationship-changed` in memory (`render/__init__.py:137-138`),
  and invitations as numbered offers. It never sees values. Verdict: **partial and untested**; needs a model.

### 3.3 Price formation by bargaining

- **Bargaining.** `economy` implements `propose-price` → `accept-proposal`/`decline`/`withdraw`
  (`systems/economy/src/haggle.rs:1-47`). No controller ever submits one:
  - the haggle band in `rule`/`motivated` is still a placeholder comment
    (`cognition/rule-controller/src/price/block.rs:164`);
  - `propose-price` is offered incomplete, and the LM fills only `publish-notice`
    (`controller/fill/__init__.py:30`).
  - Verdict: **DEAD for every kind.**
- **Posted-price adjustment.** This exists only in a test world: W2 is Market Town plus `notices` and
  `price-survey`, with a price-clerk seat (`tools/cli/tests/price_reporter.rs:1-12`). The loop:
  1. the clerk's book notes perceived sales;
  2. the clerk publishes the median as a suggestion (`cognition/price-reporter/src/suggest.rs:1-9`);
  3. keepers on `toward-suggestion` or `scarcity` move their prices (`price/block.rs:38-46`).

  Buyers are price-blind (§1): `buy.choose: cheapest` picks only among sellers of the *same* kind
  (`price/buy.rs`), and Market Town's two shops sell no common kind. Demand never answers price, so the loop
  is sellers echoing their own asks. `scarcity` responds to stock that buyers deplete, which is one-way.
  - Verdict: **TRIVIAL (rule/motivated), DEAD (LM**: it sees no prices).
- **Smallest changes.**
  - Price-aware buying: a budget or kcal-per-cent choice in `fetch`, and a price term in `motivated`'s `eat`.
  - Overlapping kinds across two sellers.
  - Then the planned S31-h haggle band.

  That gives Bertrand-style competition as a demo.

### 3.4 Peer influence and reputation (group-activity as coordination)

The chain: A declines B → B's regard for A falls → B invites A less and accepts A less.

- The facts exist and fire: seed 7 rule produced 78 `invited`, 55 `invitation-accepted`,
  21 `invitation-declined` and 55 `group-activity-ended`.
- **rule** reads none of them. Verdict: **DEAD**.
- **motivated** closes the loop in code (§3.2). Verdict: **DEAD in Market Town today; LIVE after the
  §2 defect and the stranger curve are fixed.**
- **LM.** Verdict: **untested**. The decline is perceived (a generic render), but values are never shown.
- Nothing else gates behaviour on reputation: refusing a trade has no consequence, and naming and talk are
  not gated by acquaintance (`systems/naming/src/lib.rs:20`).

### 3.5 Collective choice

**NONE.** No pack offers a proposal, ballot, tally or any group decision. The kind of a group activity is
the inviter's alone (`social.rs:44`). The smallest missing piece is an additive System Pack:
`propose { options }`, `vote { option }` and a `decided` fact on a quorum or deadline, owned by that pack.
Alternatively, `group-activity` could take members' kind proposals. This is new mechanism; see
`person-model.md` for institutions.

### 3.6 Summary

| Candidate | rule | motivated | LM | Works today with no model? |
| --- | --- | --- | --- | --- |
| Message diffusion | TRIVIAL (echo ≤ 2 hops) | DEAD (silent) | LIVE in principle (#565) | No: needs a scripted seed line and a pass-on band |
| Network formation | LIVE, no feedback | DEAD (silent; stranger curve) | partial | **Yes, rule only** |
| Bargaining / prices | DEAD / TRIVIAL | DEAD / TRIVIAL | DEAD | No: needs price-aware buyers and a haggle band |
| Reputation / invitations | DEAD | DEAD today, LIVE after fix | untested | No: needs the `motivated` fix |
| Collective choice | NONE | NONE | NONE | No: needs a new pack |

## 4. Metrics: relational only, defined from facts

Every metric is computed from the fact log (`perceived --json` or an export); none is a per-person sum.

- **Diffusion.**
  - The seed is the `spoke` fact `s0` whose utterance carries a token `T`.
  - Exposure of `p` is the first fact `f` with `T` in its utterance that `p` perceived (the *heard*
    definition, by the audience rule) or of which `p` is the listener (the *told* definition). Its parent is
    `f.speaker`.
  - Reach: `R(t) = |exposed by t| / N`. Also time to 50 % reach, the who-told-whom tree (depth, mean
    branching, share of exposures that are first-hand), and the gap between heard and told.
  - Fidelity for LM seats: the share of relayed utterances that still contain `T`, and an edit distance
    from the seed text.
  - Attribution accuracy: recall `--trace` ids that resolve to a fact naming the true source.
- **Network.**
  - Build an undirected graph weighted by `spoke` counts per pair, plus binary layers from
    `became-acquainted` and from co-membership in `group-activity-ended`.
  - Measures: distinct pairs, weighted degree Gini, clustering coefficient, isolates, concentration (share
    of the top three pairs), and modularity against workplace and home.
  - Compare arms by edge Jaccard. Binary density is excluded because of the ceiling (§2).
- **Reputation.**
  - P(B invites or accepts A | A declined B earlier) minus the base rate.
  - Assortativity of regard; time to the next interaction after a decline.
- **Prices**, once live: the coefficient of variation of the same kind across sellers by day, the time for
  asks to converge, and the correlation between price and stock.

## 5. Validity checks every demo must pass

1. **Manipulation check.** The lever took effect, and this is shown by facts or a resolved configuration.
   - `mineworld interactions <pack>` shows the resolved `range` or region rule.
   - In the café-ban arm, no `spoke` has the café as its place.
   - The seed `spoke` exists with the intended listener.
2. **Dose-response over at least 3 levels**, decided in advance. Example: range 1 500 / 3 000 / 6 000 /
   12 000 gave volume 275 / 385 / 403 / 417 (seed means). For diffusion, the pass-on `p` at 0 / 250 / 500 /
   1 000 ‰.
3. **Negative controls.**
   - An unrelated setting changes nothing. The currency symbol gave byte-identical `spoke` rows.
   - The same seed is identical: verified, and `mineworld replay` is clean.
   - A weak lever is reported as null rather than tuned: the wake spread here.
4. **Seed replicates.** Run at least 5 common seeds per arm and report the effect against the spread
   between seeds. Example: −6 distinct pairs at 1 500 mm against about ±3.
5. **Accounting invariants.**
   - Every `spoke` has a cause (inspect AC-9).
   - Folding the facts (+10 per `spoke`, +50/−30 for an accepted/declined invitation, +50/+20 per activity)
     reproduces each disclosed `Acquaintances`.
   - The `became-acquainted` pairs are a subset of the talk or activity pairs.
   - Every exposure has a parent that was itself exposed earlier.
   - For prices: total money is constant and every `sold` has its `money-transferred`.
6. **Mechanism knock-out.** Remove the pathway and the effect must vanish.
   - `spoke` `remember: off` → relays 239 → 0 (measured).
   - A talk ban in a place → pairs 47 → 37.
   - For reputation: flatten the regard curve → the decline effect is 0.
   - For diffusion: pass-on `p = 0` → reach is 1 hop.

## 6. What must be built or fixed before a demo means anything

1. **`motivated` is silent in Market Town** (§2). Find the cause and fix it. This is #600-class.
2. **The stranger curve.** An unknown person must not outscore a new acquaintance
   (`settings.rs:271`, `considerations.rs:247-249`). This needs an operator ruling on the intended default.
3. **Seed-line injection for headless runs**: a scripted-line seat model (Controller Pack).
4. **A pass-on band** for rule and `motivated`, with quotation by innermost original line and not by nested
   reply. Without it, rule diffusion is formatting noise.
5. **A run-level section override**, in the manner of `--decisions`, so that a lever does not require
   copying the World Pack (#667 G-1).
6. **For prices:** price-aware buyers, overlapping kinds and the haggle band. For LM seats: item and price
   in the prompt's offers.
7. **Collective choice:** a new additive pack. Out of scope until the operator asks.

**Today, with no model:** only network formation on rule seats is demonstrable, and only as a
co-presence network with no feedback. Diffusion needs items 3 and 4, or LM seats with #565. Reputation
needs items 1 and 2. Bargaining needs item 6. Collective choice needs a new pack.
