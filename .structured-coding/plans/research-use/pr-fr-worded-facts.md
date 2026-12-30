# PR FR-1: every effect reaches the person in words, and every rule is stated (lateness fines, provisions, offers)

## DESIGN FROZEN

**Design revision:** r2. r1 is head `e5d70d0d5` (PR #839). The red team passed it with nits
(`/Users/yuema137/mineworld-worktrees/_reviews/839-20261213.md`: PASS-WITH-NITS, conditions C1–C3, nits N1–N4, three
extra mutants). All of them are folded in here, together with the check against `ENGINEERING_RULES.md` §23 (PR #840,
§5.1).

**Approved by / evidence:** the operator, 2026-12-13, relayed by the coordinator: "全部照建议，审过即定稿" ("everything
as recommended; freeze once reviewed"). Every question in §13 was answered as recommended:

| Question | Ruling |
| --- | --- |
| Q-FR-1 | A: the owning pack words the fact, server-side, per observer, with typed references |
| Q-FR-2 | A: phases FR-1 … FR-5 (§11) |
| Q-FR-3 | A: the rule's text is composed from its owners; governance gets no authored `text:` |
| Q-FR-4 | A: the employer posts a notice on the `notices` board, with a workplace fallback; letters come in FR-4 |
| Q-FR-5 | A: the static `Provision … in force` line is removed |
| Q-FR-6 | A: "my employer" in FR-1; Organization names come in FR-3 |
| Q-FR-7 | A: the Gate passes on deterministic presence; mentions are reported only |
| Q-FR-8 | A: a one-day session, hard stop US$0.90, ≤ US$1 in total |
| Q-FR-9 | A: implementation starts after LDL's implementation PR merges |
| Q-FR-10 | A: the kernel's `emitting_internal` declaration check is accepted |

**Revision history, r1 → r2:**
- **C1:** the lockstep path is covered (§4.3; I-FR-3; M6, M13).
- **C2:** per-employee scoped terms get one notice per distinct resolved term set (§6.2; M14).
- **C3:** standing notices are keyed by provision, and employment withdraws them (§6.2; M15).
- **N1:** wording is treatment (I-FR-2; §9.4).
- **N2:** the gate checks the actor's perspective and one other perceiver (C2).
- **N3:** FR-1 relays the refusal code verbatim (§4.6; C3).
- **N4:** G-2 requires the notice only for bound employees.
- **World rule:** "employers post their rules" is listed as a configurable world rule (§6.5).

**Implementation base:** `origin/main` after this PR and LDL's implementation PR have merged (Q-FR-9). The
implementation session records the exact commit in its handoff.

**Execution contract:** §14.

**Lifecycle:** FROZEN. Scope, the invariants (§5), acceptance (§8), the Gate (§9.3) and the mutants (§9.2) are frozen.
Progress, evidence and bounded discoveries stay writable in §15.

**Effort:** research-use. **Role:** the design of the fact-rendering effort (FR) as a whole (§11, the phased plan
FR-1 … FR-5) and the full PR-level design of its first PR, **FR-1**. Later PRs stay at medium scope until FR-1's
merged code justifies their detail.

**Requested by:** the coordinator, 2026-12-13, after social-sim session `x-t3-resp-on-s201`, widened the same day by
the operator's requirement, verbatim: "这些机制跟人的作用，都要通过反馈来呈现。而且这些规则都是需要明确的" ("the
effects these mechanisms have on people must all be presented as feedback, and these rules must all be explicit"),
and by the coordinator's addition of LDL gap **G-28** (offers carry no item names) to FR-1.

**Binding parents and constraints:** `CLAUDE.md` §§2, 4 (rules 1–3, 5, 7, 12, 13, 16); `docs/CORE_CONCEPTS.md` §§11,
12.1, 15 (Observation, Affordance); `docs/ENGINEERING_RULES.md`; `docs/ENGINEERING_STANDARDS.md`;
`docs/decisions/ARC-129.md` (server-rendered presentation text, readers select); `docs/decisions/ARC-380.md`
(Provisions); `docs/decisions/ARC-115.md` (notices); `pr-gov-a-provisions.md`; `pr-lm-daily-life.md` (LDL, frozen r2,
in implementation as #825's follow-up; its §11 G-28); `.structured-coding/plans/mvp0/step-17-cognition.md` §§3.8.2,
3.16.3 (renderers, I-9); `.structured-coding/plans/mvp0/pr-s10-p4-memory.md` D-P4-6. Memory rules the operator set:
`realism-first` (information reaches people through in-world channels, never persona injection),
`generic-complete-concepts`, `tools-first-no-hand-tuning`, `test-lm-model-luna`, `generation-budget`,
`no-duplicate-validation`, `local-load-ci-gate`, `ci-relevant-per-pr`.

---

## 1. The defect, from the evidence

Session `x-t3-resp-on-s201` (world `mt-jobs-resp`, seed 201, two world days, six LM seats on `gpt-5.6-luna`, US$0.97;
evidence `/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/explore/x-t3-resp-on-s201/`):

| # | Observation | Evidence |
| --- | --- | --- |
| E-1 | The lateness-fine provision was **enacted during the run**: `ballot-opened` (ballot 1, enact `lateness-fines`, Day 1 07:30), three `voted yes` by the rule seats Dev, Grace and Hana, `ballot-closed passed 3–0` and `provision-enacted` at Day 1 09:30 | `facts.tsv.gz` rows 607–1507 |
| E-2 | The LM people perceived all of it, but only as `ballot-opened at somewhere` (90 prompt lines), `ballot-closed at somewhere` (34), `provision-enacted at somewhere` (35): the generic renderer, with no provision, no outcome, no count | `calls.jsonl`, grep of the rendered lines |
| E-3 | The provision appears in **every** prompt as one bare state line, `Provision Fines for lateness (lateness-fines): in force` — no amount, no condition, no since-when, no who-decided, and the same line whether or not the person was ever told | `controller/situation.py:283–302` (`_governance`) |
| E-4 | Bob (employee 11) was fined once: `late-for-shift` (late_by 1921 s, count 1, level notice) then `wage-deduction-due` amount 165 and `money-transferred`, all at Day 1 11:32. His prompt showed `money-transferred at somewhere, with me and someone`, `wage-deduction-due at somewhere, with me and someone`, `late-for-shift at somewhere, with me` | `facts.tsv.gz` rows 2134–2135; Bob's consult at Day 1 13:40 in `calls.jsonl` |
| E-5 | "someone" is his **employer**, Organization 48: no Organization in `worlds/market-town/organizations/*.yaml` has a name, so no seat can ever learn one. "somewhere" is because these facts carry no place | `worlds/market-town/organizations/station-news.yaml`; `memory/names.py` |
| E-6 | Of 2 022 LM `say` utterances, **0** mention fines, lateness, deductions, a provision, a ballot or a vote (regex of §9.3). Five mention being "late" in the everyday sense | `calls.jsonl`, §9.3 extraction |
| E-7 | Offers render as `1. put-down 2. put-down 3. eat 4. buy`: no item, no price, no seller. In LDL's scripted run Erin and Ivan bought newspapers at the station when they meant to buy food (`no_meal`) — G-28 | Bob's prompt above; coordinator report 2026-12-13; `pr-lm-daily-life.md` §11 G-28 |

Hunger and exhaustion dominated the run because LM people never slept or ate; LDL (#825) fixes that separately and is
not this design's concern (§2.3).

## 2. Root cause

### 2.1 The wording of a fact lives in the wrong module

`cognition/lm-controller/src/mineworld_cognition/memory/render/__init__.py` turns each perceived fact into one memory
line (a *gist*). It holds a registry of fifteen per-event-type plug-ins (`conversation`, `presence`, `relationships`,
`naming`, `movement`, `notices`, `economy`'s `sold`/`listed`/`price-set`/`withdrawn`) and renders **every other event
type** generically as `<event-type> at <place>, with me and <people>` (`generic`, lines 92–104). That was the frozen
design: D-P4-6 and step-17 §3.8.2 ("a new System Pack needs **no** cognition code to be remembered, only less
eloquently", I-9), with §3.16.3 naming the intended alternative — "a pack's own renderer, registered by event type" —
which was never built.

The consequences are structural, not a missing plug-in:

1. **Domain meaning has leaked into cognition.** `memory/render/economy.py` decodes economy's payloads and knows what
   a sale is; `controller/situation.py` decodes `employment`, `provisions`, `ballots`, `needs`, `opened-units` and
   `item-catalogue` records. Each pack's meaning is restated in Python, against `CLAUDE.md` §4 rule 2's spirit (the
   *controller* must not own what money or a job is) and rule 5's change-amplification test: every new pack needs a
   cognition edit to be understood.
2. **The default is unusable for anything that matters.** A fact whose meaning is in its payload — an amount, a cause,
   a rule — loses all of it. Employment, governance, consumption, sleep and most of economy fall here (§3).
3. **The rule controller and the LM controller do not see the same thing.** The rule controller reads typed payloads
   in Rust; the LM controller sees a Python paraphrase or the bare type name. There is no single owner of "what this
   fact says", so a 2D or 3D client that wanted an event log would need a third copy.

### 2.2 Rules are labels, not statements

The governance pack owns whether a provision is in force (`systems/governance/src/component.rs`, `ShownProvision {
provision, title, in_force }`). The **terms** of the lateness-fine rule — grace minutes, 5 minor units per started
minute late, at most 600 a shift (`systems/employment/src/interactions.rs:45–61`, `EmploymentParameters`; the entries
under `while: lateness-fines`) — are employment's, and nothing ever states them to anyone. Employment's own
`provision-applied`/`provision-lifted` facts are `Visibility::SystemInternal` (`systems/employment/src/provisions.rs:299,
309`). `wage-deduction-due` does not say which rule produced it (`systems/employment/src/event.rs:245–250`: employee,
employer, amount, shift). No refusal names a rule: `Rejection::System { code, detail }` carries a code and a developer
note "nothing branches on" (`contracts/src/action.rs:237–243`).

And what *is* shown is shown wrongly: the `provisions` record puts the provision in every prompt of every person from
genesis, whether or not they have been told — a static label, which is the persona-injection pattern `realism-first`
forbids, while the actual in-world event (the town's enactment) is rendered as noise.

### 2.3 What is not the cause

- **Perception.** The facts reached the right people (E-2, E-4). No audience rule needs to change for the fine path.
- **The model.** A model cannot talk about a rule whose content it was never given.
- **LDL.** Sleep and food were the dominant prompt content, but even Bob's calm 13:40 consult carried nothing to talk
  about. LDL is in implementation; FR-1 sequences after it (§12, Q-FR-9) because both change the prompt's golden renders.

### 2.4 Existing mechanisms audited, and why none covers this

| Mechanism | What it does | Why it does not cover fact wording |
| --- | --- | --- |
| D-P4-6 cognition renderer plug-ins (`memory/render/`) | Python gist per event type, generic default | Wrong owner (§2.1); this design supersedes it (D-FR-1) |
| ARC-129 attribute label packs and the "one Rust renderer" (`attributes`, `MODULE_SPEC.md` §4.1 "Rendering") | The **server** renders an attribute's `phrase` (one `{value}` placeholder) for every offered locale; readers select; text is presentation data, never a fact, never in a digest | The right *pattern* — server-rendered, owner-authored, presentation-only text — but scoped to attribute values. FR adopts its rules (D-FR-2) and extends the pattern to facts, offers and refusals |
| `notices` (ARC-115) | Topics, publishers, a board, an inbox | The right *channel* for stating a rule (§6), but its publisher is a Person acting; no pack can post through it today |
| `messages` (ARC-389) | Letters to a home mailbox | A channel; the follow-up option for personal rule notification (Q-FR-4 option C) |
| LDL (`pr-lm-daily-life.md`) | Renders home, day, sleep-until in `situation.py` | Prompt state, not facts. G-28 is its open follow-up, folded into FR-1 by the coordinator |
| `governance` `ShownProvision.title` | A provision's title | A label without terms (§2.2) |
| CORE_CONCEPTS §15 Observation | "a value listing what was exposed" | Says nothing about how a fact is worded; FR adds the term `Wording` (§4.1) |

---

## 3. Audit: every effect on a person and every refusal (principle 1)

The complete table — one row per event type a pack can emit that changes a person's state or that a person perceives,
and one per refusal code — is the evidence file
[`evidence/fact-rendering/fact-audit.tsv`](evidence/fact-rendering/fact-audit.tsv), produced from `systems/*/src` by a
read-only audit on base `634db98df` (method: every `SystemDeclaration::emitting::<E>()`, each `E::EVENT_TYPE`, each
emission's `Visibility`/subjects/participants/place; every `RejectionCode::from_static` and kernel `Rejection` use; the
LM render path for each; whether `cognition/rule-controller` reads it). Columns: pack, kind, name, typed payload
fields, person effect, who perceives, LM rendering today, rule controller reads it, gap, source.

§3.1 is the summary the phased plan (§11) is cut from; the TSV is the authority for the row-level detail. The rows
were collected by three parallel read-only audit agents and spot-checked against source (the refusal path of F-2 was
re-verified line by line); each later FR PR re-audits its own rows before its design freezes.

### 3.1 Summary by pack

224 rows: 118 facts and 106 refusals (genesis/configuration-only refusals folded into one row per pack). "Plug-in"
means one of the fifteen cognition renderers; everything else renders generically.

| Pack | Facts / refusals | Person-affecting facts with **no** plug-in (generic line only) | Gap | FR PR |
| --- | --- | --- | --- | --- |
| employment | 9 / 5 | hired, shift-started, shift-ended, wage-due, wage-deduction-due; late-for-shift has a trigger line (`controller/triggers.py:94–121`) but its memory is generic | amount, employer, rule, shift time lost | **FR-1** |
| governance | 7 / 6 | ballot-opened, voted, ballot-closed, ballot-passed-over, provision-enacted, provision-repealed | provision, outcome, tally, instant lost; static label (E-3) | **FR-1** |
| economy | 21 / 16 | money-transferred, funded, wage-unpaid, deduction-unpaid, postage-paid, postage-refused, prices-adjusted, prices-restored, shop-opened, price-proposed, proposal-declined, proposal-withdrawn, proposal-accepted; `sold` plug-in has a bare number | amounts without unit, payer "someone", no balance anywhere in the prompt | money facts **FR-1**; the rest FR-2 |
| notices | 5 / 8 | subscribed, unsubscribed (notice-published has a plug-in) | no Organization publisher (needed by §6) | request path **FR-1**; rest FR-5 |
| consumption, needs | 4 / 3 | meal-ended (what was eaten is lost), portion-used, items-consumed | item, portions | offers **FR-1**; facts FR-2 |
| inventory, item, item-transfer | 7 / 10 | items-transferred, stocked | item kind, count, counterpart | offers **FR-1**; facts FR-2 |
| sleep | 3 / 5 | fell-asleep, alarm-set, woke | why I woke, how long I slept | FR-2 |
| conversation | 5 / 5 | (plug-ins exist) | refusals (Busy, conversation-closed) never shown | FR-4 |
| presence, movement, posture, bodies, home | 19 / 17 | stopped-short, sat-down, stood-up, person-shoved, gave-way, object-moved; posture/bodies emit `arrived`, read as "I arrived" | who blocked or shoved me lost; home has no occupancy/turned-away rule at all | FR-3 |
| messages | 7 / 12 | message-sent, message-not-sent, message-undeliverable, message-read (the letter's text is in the payload and never shown) | sender and text lost; `read-message` offer has no sender | FR-5 |
| group-activity | 7 / 6 | invited, invitation-accepted/declined, group-activity-started/ended, joined/left | direction and activity kind lost | FR-5 |
| schedule, relationships, naming, persona, attributes, appearance | 12 / 6 | agenda-changed, routine-assigned (state lines exist), acquaintance-forgotten, trait-changed (no participants: not even "with me") | — | FR-5 |
| happenings, calendar, weather | 9 / 3 | happening-announced/began/ended, day-began, daylight-changed, weather-changed: Public, no place, "at somewhere" | title, times, condition lost | FR-5 |
| price-survey | 2 / 4 | internal | — | C2 `internal` |
| genesis noise | — | appeared, persona-authored, place-sit-points, place-shaped, body-formed, item-kind-declared, needs-assigned become notable memory records | — | C2 `internal` where audited, else FR-5 |

Never perceived by any Person (candidates for `internal`, C2): `items-produced` (to the employer Organization only),
`price-noted`, `survey-book-opened`, `conversation-provision-applied/-lifted`, `provision-applied/-lifted`,
`place-named`, `housed`.

### 3.2 Findings that shape the design

- **F-1 (wording).** Most person-affecting facts render generically; the payload's typed meaning — amounts, causes,
  rules, items, durations — never reaches the LM seat (§3.1).
- **F-2 (refusals).** The wire result carries the typed refusal (`sdk/python/src/mineworld_sdk/wire/contract.py:109–134`:
  kernel kinds or a pack's code plus detail), and the LM controller discards it: `controller/consult.py:385` collapses
  every rejection to `reason = "rejected"` (or `"unavailable"`), and the model sees only, on a retry within the same
  consult, `The world refused your choice: rejected. Choose again from what is listed.` (`controller/prompt.py:164–172`).
  No code — `insufficient-funds`, `shop-closed`, `cannot-carry`, `TooFarAway`, `Busy` — is ever shown, and the refusal
  is not remembered. Unavailable offers are dropped without their reason (`situation.py:188–210`). The **rule
  controller** does read refusal codes on unavailable offers (`cognition/rule-controller/src/fetch.rs:193–198`,
  `rest.rs:161`): today it knows more about why it was refused than the LM seat — a parity defect FR-4 closes, and
  FR-1 closes for employment's `penalize`.
- **F-3 (names).** Organizations have no names in any repository world, and nothing discloses one, so every
  employer, shop owner and payer renders as "someone" (E-5). Facts with no place render "at somewhere".
- **F-4 (offers).** An affordance's payload holds the item and price (`systems/economy/src/action.rs:24–27`, `Buy {
  item, price }`), but `situation.py` renders only `action_type`, a target label and governance/penalize details;
  the model cannot tell a newspaper from a sandwich (E-7, G-28).
- **F-5 (rules).** No pack states the terms of a rule it applies (§2.2).

---

## 4. Design

### 4.1 The term: `Wording`

A **Wording** is the owning System Pack's plain, factual English sentence about one fact, one offer, or one refusal,
**as one observer perceives it**, with the entities and quantities it mentions kept as typed references rather than
spelled into the text:

```text
Wording
    text      one line, ≤ 280 bytes, English; references written as {0}, {1}, …
    refs      the referenced values, in order, each one of:
                entity   { id, as: person | place | organization | item }    the reader names it, or says
                                                                              "someone"/"somewhere"/"an item"
                kind     { item kind id }                                    named from `item-catalogue`
                amount   { value, unit }                                     formatted by the unit's record
                instant  { world time }                                      "Day n HH:MM"
                duration { seconds }                                         "33 minutes"
    rule      optional: the rule that produced this fact or refusal — { provision id, title }  (principle 2)
```

`Wording` is presentation data, exactly as ARC-129 rules a label: it is **never stated as a fact, never part of a
payload, a digest, a save or a resume comparison**; changing a sentence changes no fact and no replay. The fact's typed
payload stays the authority; the wording is its owner's reading of it.

**Why the owner renders the perspective and the reader only the references** (D-FR-3). The owning pack knows what the
fact means and who the observer is — so it alone can write "I was 33 minutes late for my shift at {0}" for Bob and
"{0} was 33 minutes late for their shift" for his manager. It does **not** know what names the observer has learned:
that is the observer's own perception history (`NameBook`, P4-5; ARC-363 says a name reaches only those who perceive
it). So names stay references, and the reader substitutes what it knows. The reader's job is generic — entity labels,
an item-kind lookup, number and unit formatting, time formatting — and needs no domain meaning: cognition stays
ignorant of what money or a job is (`CLAUDE.md` §4 rules 2–3), and the kernel is not touched at all (§4.3).

**Money without economy in cognition.** An `amount`'s `unit` is an id (`money`) whose format a pack discloses to the
observer as a generic `units` record (`{ unit: money, symbol: "$", scale: 2 }`, from economy's currency configuration
`SD-S31b-11`). The reader formats `value ÷ 10^scale` with the symbol. It never learns that the unit is money.

CORE_CONCEPTS §15.1 gains `Wording` as an optional part of a perceived event, an affordance and a refusal (C1). This
is an ontology extension, reviewed as such (`CLAUDE.md` §2.1 rule 3).

### 4.2 Who words what (ownership)

| Thing | Owner | Seam |
| --- | --- | --- |
| A fact | the pack that declares `E::OWNER` | `SystemPack::word_fact(&self, fact, observer, read) -> Option<Wording>` |
| An offer (affordance) | the pack that provides the action | `SystemPack::word_offer(&self, affordance, observer, read) -> Option<Wording>` |
| A refusal | the pack that refused | the rejecting pack's `word_refusal(&self, rejection, request, observer, read)`; kernel-classified rejections (`Busy`, `TooFarAway`, …) worded by the pack that resolved the action, since only it knows what was too far |
| A unit's format | the pack that owns the unit | a disclosed `units` record |
| A provision's title and decision record | `governance` | its own facts and wording |
| A provision's terms | the pack whose parameters the provision switches (`employment` for `lateness-fines`) | its own facts and wording (§6) |

The trait methods live on `mineworld_sdk::SystemPack` (`sdk/rust/src/pack.rs:33`), beside `provider_in` (ARC-129's
"a pack may build its perception provider from the composition's owner contexts"), with a default of `None`. A pack's
wording function receives a read-only `WorldRead` and the observer, so the perspective and the parameters actually in
force for this observer are available; it may not write.

### 4.3 Where the wording is attached (one path for every controller)

Wordings are attached where the server turns the world into what one observer perceives — the perception seam
`server/src/perception.rs` (the only seam that produces an Observation, by its own documentation) and
`server/src/protocol/fact.rs::wire_fact`, which today builds a `PerceivedEvent<Value>` per fact without an observer and
must take one. The in-server rule controllers (`server/src/hosted.rs`) and every client — LM controller, 2D, 3D, MCP —
receive Observations from that same seam, so **the rule controller and the LM controller see the same Observation,
byte for byte**, wordings included (I-FR-3). The rule controller ignores wordings (it decides from typed state, and
its decisions must not change, I-FR-4).

`contracts` gains the `Wording` type and an optional `wording` field on `PerceivedEvent`, `Affordance` and the
refusal an outcome carries; serde `skip_serializing_if = "Option::is_none"`, so a fact with no wording is the same
bytes as today. The kernel is unchanged: it never calls a wording function (wordings are presentation, and the kernel
does not present).

**The headless lockstep path (`mineworld run --cognition`) uses the same function.** LM research seats, the Gate
included, run through `tools/cli`. That path builds its facts with `mineworld_server::wire_fact`
(`tools/cli/src/lockstep/hearing.rs:14, 101`) and its frames as the server's `WireObservation`
(`tools/cli/src/lockstep/frames.rs:17, 42`). `mineworld perceived --json` builds them with the same function
(`tools/cli/src/perceived.rs:24, 103`). All three call sites get the observer-taking `wire_fact` and the same wording
registry; none of them builds its own. I-FR-3 therefore covers four paths: in-server, joined, lockstep and
`perceived --json`.

The implementer audits the exact construction sites (C1 step 1). The audited entry points are the two server files
above and the three `tools/cli` call sites. `server/src/hosted.rs` and `server/src/protocol/delta.rs` are the known
consumers.

### 4.4 The reader (cognition)

`cognition/lm-controller` gains one generic module, `memory/render/worded.py`, used **before** the plug-in registry:
a fact with a `wording` renders as its text with references substituted from the seat's `NameBook`, the observation's
`item-catalogue`, the disclosed `units`, and the clock. A fact without one renders as today. Offers render
`<n>. <wording>` when worded, else as today. The governance static line goes (§6.3).

Plug-ins whose packs now word their own facts are **deleted**, not kept beside the wording (`CLAUDE.md` §4 rule 12):
in FR-1 none of the fifteen are touched, because FR-1's packs (employment, governance, economy's money facts) have no
plug-in except economy's `sold`/`listed`/`price-set`/`withdrawn`, which FR-2 moves. Each later FR PR deletes the
plug-ins its packs replace; FR-5 deletes the registry (§11).

*2026-12-24:* `economy` words `sold`, `listed`, `price-set` and `withdrawn` now, and their Python renderer stays for the
time being: it says whose act such a fact is and how much it matters, and it reads facts that carry no words. See the
amendment of that date in `docs/decisions/ARC-396.md`.

The Python SDK (`sdk/python/src/mineworld_sdk/wire/contract.py`) gains the `Wording` model, strict, matching the
contract's schema.

### 4.5 Principle 2 in the contract: a rule is named where it acts

- A fact a rule produced carries `rule` in its wording, and — where the payload is the owner's to version — the rule
  in its payload too: `wage-deduction-due` gains `rule: Option<ProvisionId>` (schema version 2; the condition of the
  parameter entry that supplied `per_late_minute`/`cap_per_shift`, read where `lateness.rs:97` computes the amount).
- A refusal a rule caused carries `rule` in its wording. FR-1 covers employment's `penalize` refusals (`lateness.rs:32,
  192`); FR-4 covers every pack once refusals are declared (§11).

---

### 4.6 Interim refusal relay (N3)

FR-1 stops `controller/consult.py:385` collapsing every refusal to `rejected`. The re-ask note relays the wire's own
refusal verbatim: the pack's `code` for `Rejection::System`, or the kernel kind's snake-case name
(`too_far_away`, `busy`, …). An example is `The world refused your choice: insufficient-funds. Choose again from
what is listed.` (`controller/prompt.py:164–172`). Where FR-1's packs word the refusal, its wording replaces the code
(`penalize`).

This is interface under `ENGINEERING_RULES.md` §23.2: it states why the reply could not be used, and it lists the
same offers. It does not show the developer `detail`. It adds no memory record; remembering refusals is FR-4's. It
closes most of F-2's parity gap now, and FR-4's wordings replace the codes.

## 5. Invariants

- **I-FR-1 (owner words).** A Wording is produced only by the pack that owns the fact, provides the offer, or issued
  the refusal. No cognition, client or kernel code composes domain text.
- **I-FR-2 (presentation only).** A Wording is never a fact, never in a payload, digest, save or resume comparison.
  Changing a wording changes no fact, no digest and no world replay; a digest test pins this (C1). **Consequence (N1):**
  a wording is part of an LM seat's *input*, so a wording edit is a **prompt change**. A recorded cassette misses on
  it in lockstep replay, and in a pre-registered session it is a change of treatment. Research sessions therefore pin
  the build, and each run manifest records the build commit and the wording fingerprint (§9.4).
- **I-FR-3 (one Observation).** Every controller receives the same Observation for the same observer and revision,
  wordings included, on every path: in-server (rule controllers, `server/src/hosted.rs`), joined (wire frames),
  headless lockstep (`mineworld run --cognition`, `tools/cli/src/lockstep/`) and `mineworld perceived --json`. All of
  them attach wordings through the one observer-taking `wire_fact`/perception function. They are tested on one frozen
  world revision.
- **I-FR-4 (rule controller unchanged).** The rule controller reads no wording; its decision sequence on the frozen
  golden scenarios is byte-identical to the base.
- **I-FR-5 (references, not names).** A wording's text never contains a display name, an entity id or a number that
  has a reference kind; those are refs. The reader never shows an id (P4-5).
- **I-FR-6 (no regression).** Every person-perceivable fact kind of every installed pack is worded, or is on the frozen
  shrinking `pending` list, or is declared `internal` (and then the kernel refuses a non-internal emission of it).
  The Gate test of C2 fails otherwise.
- **I-FR-7 (in-world channels).** A rule's text reaches a person only through an in-world channel: a perceived notice,
  a perceived fact addressed to them at the time it happened, or a letter. No prompt section shows a rule a person
  has not perceived.
- **I-FR-8 (facts only).** Wordings state what happened in plain, factual language. No advice, no evaluation ("you
  should hurry"), no emotion (`pr-le-leave-early` §0.4).
- **I-FR-9 (absent packs, absent change).** A world without `employment`, `governance`, `economy` renders exactly as on
  the base, except for any fact the base rendered generically that FR-1's packs now word.

### 5.1 Check against `ENGINEERING_RULES.md` §23 (PR #840, branch `docs/emergence-principle`)

| Rule | How FR-1 meets it | Evidence in this design |
| --- | --- | --- |
| E-1 No patches | FR-1 adds no trigger, suppression, rewrite or instructing line. It **removes** one patch-like element: the static provision label, which is privileged disclosure under §23.2 (c)6 because it shows a rule to people who never perceived it | §6.3; A-3; M8 |
| **E-2 Explicit rules** | The fine is employment's declared world rule, with parameters, defaults and bounds (`EmploymentParameters`, `interactions.rs:45–61`). FR-1 makes its terms *stated*, worded from the resolved parameters. Posting rules is itself declared as a configurable world rule (§6.5). Nothing about the rule lives in a Controller | §§6.1, 6.5; D-FR-5; M5, M14 |
| **E-3 Plain perceivable feedback** | Each fine-path effect is worded by its owner and reaches the person at the time it happens: the deduction with its cause and rule, the lateness, the transfer, the enactment, the terms notice. A refusal shows its code (interim, §4.6) or its wording. The same Observation reaches every Controller kind (I-FR-3) | §§4.3, 4.5, 4.6, 6; A-1, A-2; G-1, G-2 |
| E-4 One thinking rhythm | FR-1 adds no consult kind. A perceived notice is a perceived change under the existing rules | — |
| **E-5 Describe, do not instruct** | Wordings state facts only (I-FR-8). Offer wordings say what the act is (`buy one newspaper for $2.00 here`), never that it should be preferred. The re-ask note keeps the same offers and states only the refusal (§4.6). The Gate does not require rule mentions (Q-FR-7) | I-FR-8; §§7, 4.6, 9.3 |
| E-6 Outcomes emerge | FR-1 adds no fixed number. The amounts shown are the institution's own parameters | §6.1 |
| E-7 Pluggable and tunable | The wording hooks default to `None`. `announce:` is optional; without it, or without `notices`, the fallback applies, and a world without employment or governance is unchanged (I-FR-9) | §§4.2, 6.2, 6.5 |
| E-8 Same rules for every Controller | Wordings are attached for every observer whatever drives it, and the rule controller ignores them (I-FR-4) | I-FR-3, I-FR-4 |
| E-9 Information, not privilege | The reader substitutes only names, kinds and units the observer has perceived. Unknown references stay "someone", "somewhere" or "an item" | §4.4; I-FR-5; M10 |

## 6. Provision text (principle 2): what a person perceives about a provision

### 6.1 The text, composed from its owners

For `lateness-fines` the person must be able to learn: **what** (a fine for lateness), **how much** (per started minute,
cap per shift, grace), **when** (since the enactment instant, while in force), **who decided** (the electorate, by
ballot 1, 3–0), **who applies it** (my employer). Two packs own these parts (§4.2), so two wordings exist:

```text
governance, provision-enacted, every perceiver:
  "The town enacted {0} on {1} by ballot 1: 3 for, 0 against."          refs: rule title, instant
employment, terms-posted (new), each employee the provision's entries bind:
  "Notice from {0}: while {1} is in force, a shift started late by more than {2} costs {3} for each started
   minute, at most {4} a shift."                                         refs: employer, rule, grace, rate, cap
employment, wage-deduction-due, the employee:
  "{0} deducted {1} from my pay for being {2} late for my shift on {3} ({4})."   rule: lateness-fines
```

The terms sentence is rendered **from the parameters actually resolved for that employee** (`EmploymentParameters`,
scoped by actor/target/place), so the stated rule cannot drift from the applied one (I-FR-1, M5). Governance's own
`text:` field is *not* added: an author-written paragraph beside the parameters is a second source that would drift
(Q-FR-3).

### 6.2 How it reaches the person (the channel)

Ruled (Q-FR-4 option A): **the employer posts a notice on the `notices` board.**

- **The request path.** `notices` gains a path any pack may use: two new event types that notices owns and other packs
  emit (`emits_owned_by_others`, the ARC-28 pattern by which economy answers employment's `wage-due`):
  - `notice-requested {topic, publisher: Organization, standing_key, audience: [PersonId], body: text-with-refs}`
  - `notice-withdrawal-requested {topic, publisher, standing_key}`

  Notices validates the topic and accepts an **Organization** publisher, for requested notices only. It publishes as
  today (`notice-published`), to the topic's subscribers **who are in `audience`**. A requested notice is **standing**:
  it stays on the board until a withdrawal with the same key, not for `valid_for`. Notices stays ignorant of
  provisions: `standing_key` is an opaque slug the requester chooses.
- **Board supersession (C3).** Today the board keeps the newest notice per `(topic, publisher)`, the rule behind #799
  R1. Standing notices are keyed instead by **`(topic, publisher, standing_key)`**. A second provision posted by the
  same employer, or any other staff notice on that topic, therefore never replaces a rule that is still in force.
  Ordinary notices keep today's rule unchanged.
- **Who takes a notice down (C3).** The requester does. When employment hears `provision-repealed` (it already does,
  `provisions.rs`), it emits `notice-withdrawal-requested` for each standing notice it posted for that provision, and
  then posts one ordinary notice saying the rule was lifted. Notices removes the board entry and states the removal
  in its own fact. Notices never reads governance's types.
- **Per-employee terms (C2).** `EmploymentParameters` can be scoped by actor, target and place, so two employees of
  one employer may resolve different terms. On apply, employment groups the employees the provision's conditional
  entries bind **by their resolved term set** (grace, rate, cap, enabled). It posts **one notice per distinct set**,
  with `standing_key = <provision>.<n>` (n numbering the sets in employee-id order) and `audience` = exactly that
  group. Each employee therefore reads their own numbers, and nobody reads terms that do not bind them. A test pins
  this: a scoped entry, two employees with different terms, each perceiving only their own (M14).
- **Topic.** The world names the topic in employment's section (`announce: { topic: staff.rules }`). Subscriptions
  are the world's choice, e.g. `defaults.by_tag: { employee: [staff.rules] }`. Subscribers get the notice in their
  inbox and see it on their board, which is how a working person learns a workplace rule. Memory keeps it: FR-1
  replaces the `notice-published` renderer with notices' own wording.
- **Governance.** `provision-enacted` keeps its audience (public) and gains its wording: the town's announcement.

Without `notices` in a world, and with `announce_at_workplace: true` (§6.5), employment states `terms-posted` (worded
per employee, so scoped terms are each employee's own) directly to each bound employee at their next arrival
at the workplace (perceived at the workplace, which employment already observes for lateness) — still in-world, still
at a time and place. A world author who wants letters chooses option C later (FR-4).

### 6.3 The static label goes

`controller/situation.py::_governance` stops printing `Provision <title> (<id>): in force` (E-3). The provision lines
are removed; ballot lines stay (they explain the person's own `vote` offers) and become governance's wordings of the
ballot. The person's knowledge of the rule is now what they perceived: the board while the notice stands, their inbox,
and memory (Q-FR-5).

### 6.4 Organization names (F-3)

FR-1 does not add Organization names. In the employee's own perspective the owner words the employer as "my employer"
when the observer is its employee (employment knows), so Bob reads "My employer deducted $1.65 from my pay…". Shops in
offers render as the place ("at Station Hall"). Organization display names, disclosed by `naming` to members and to
those at the organization's places, are FR-3 (Q-FR-6).

### 6.5 "Employers post their rules" is a world rule (E-2, E-7)

Posting is a modelled institutional behaviour, not advice to anyone. It is declared in employment's contract and
configuration like any other world rule:

| Rule | Owner | Parameter | Default | When absent |
| --- | --- | --- | --- | --- |
| An employer posts the terms of each provision that changes its staff's parameters, when the provision is applied and when it is lifted | employment | `announce: { topic }` in employment's section | absent (off) | With `notices` absent, and `announce_at_workplace: true` (default `false`): `terms-posted` at the employee's next workplace arrival. With both off: nobody is told, and the person learns the rule through its consequence (the worded deduction) |

The reference worlds that enable `governance` (`market-town` and the `mt-jobs-resp` evidence world) set `announce`.
The default stays off, so no existing world changes. The parameter's source is this design's ruling, Q-FR-4.

## 7. G-28 in FR-1: an offer says exactly what it is

| Action | Owner | Wording (observer = the actor) |
| --- | --- | --- |
| `buy` | economy | "buy one {0} for {1} here" (kind, amount); "from {2}" once Organizations are named |
| `eat`, `drink` | consumption | "eat one {0}" / "drink one {0}" (kind; portions left where `opened-units` says) |
| `pick-up`, `put-down`, `give` | inventory / item-transfer | "pick up {0}", "put down {0}", "give {0} to {1}" |
| `vote`, `propose` | governance | "vote yes on ballot 1: enact {0}" — replacing `Offer.detail`'s Python composition (`situation.py:268–281`) |
| `penalize` | employment | "fine {0} up to {1} for being late on {2}" — replacing `Offer.up_to`'s rendering |

The exact action set is the audit's offer rows for these packs (§3); an action whose payload is absent (a target-less
offer the model fills) is worded from its target and type only. `Offer.detail` and `Offer.up_to` are removed from
`situation.py` once their packs word the offer (no adapter, rule 12).

## 8. Acceptance (FR-1)

- **A-1 (Bob's prompt).** On the frozen production observation of Bob at Day 1 13:40 (captured from this session's
  save, C3), WHAT I REMEMBER contains, in this order and with no "somewhere"/"someone" on these lines:
  `My employer deducted $1.65 from my pay for being 33 minutes late for my shift on Day 1 11:00 (Fines for lateness).`,
  `I was 33 minutes late for my shift at Station Hall.`, and the transfer worded by economy. Exact strings are fixed
  in the C4 golden, written by hand from the payloads before the implementation (§9.2 rule on self-reference).
- **A-2 (the rule is stated).** Every employee who is subscribed to `staff.rules` **and bound by the provision**
  perceives one standing notice. Its rendered text states grace, rate, cap and the provision, and its numbers equal
  that employee's resolved parameters. An employee whose parameters differ (a scoped entry) reads their own numbers
  and not the others' (C2). An unbound person perceives no staff notice. Two provisions in force for one employer give
  two standing notices that are both on the board; repealing one withdraws only that one (C3).
- **A-3 (no static label).** No prompt in FR-1's goldens contains `Provision … in force`.
- **A-4 (offers).** At Station Hall's newsstand the `buy` offer reads `buy one newspaper for $2.00 here`; at a food
  shop the food is named. The scripted LDL normal-life scenario no longer buys a newspaper for a meal (`no_meal` = 0
  for Erin and Ivan, C6).
- **A-5 (parity).** I-FR-3 and I-FR-4 hold on the frozen scenarios.
- **A-6 (no regression gate).** C2's test fails on a pack with an undescribed person-perceivable kind not on the
  pending list (mutant M1) and passes on the base plus FR-1.
- **A-7 (Gate).** §9.3's live session, with its pre-registered measurements.

## 9. Tests, mutants and the Gate

### 9.1 Test ownership (test rules §26)

| Layer | Owns | Not owned here |
| --- | --- | --- |
| Static | clippy/rustfmt/ruff/pyright on changed crates and modules; serde/JSON-schema of `Wording` | — |
| Unit (Rust) | each worded kind of employment, governance, economy (money), notices, consumption, inventory, item-transfer: perspective (actor, other, absent observer), refs typed, text ≤ 280 B, no name/id/number in text (I-FR-5); the terms sentence equals resolved parameters incl. a scoped entry; `wage-deduction-due` v2 carries `rule`, v1 still decodes | prompt layout |
| Integration (Rust, `server` and `tools/cli`) | one world revision gives identical Observations, wordings included, on the in-server, joined, lockstep (`run --cognition` frames) and `perceived --json` paths (I-FR-3); changing a wording leaves the digest unchanged (I-FR-2); `notice-requested` → `notice-published` stays on the board until `notice-withdrawal-requested`; two provisions from one employer on one topic both stand (C3); a scoped entry with two employees → two notices, each to its own audience (C2) | — |
| Gate test (Rust, `systems/installed/tests/wordings.rs`) | I-FR-6 over every installed pack. Each worded kind is worded for the **actor's perspective and one other perceiver** from its audience (N2), and both must return `Some` with different text where the perspectives differ. It also writes the wording fingerprint (§9.4) | — |
| Unit (Python) | `worded.py` substitution (unknown person/place, unknown kind, unit formatting, instant/duration); goldens A-1, A-3, A-4; absent-pack goldens byte-identical (I-FR-9) | model behaviour |
| Scripted cassette (Python) | LDL normal-life scenario `no_meal` for Erin/Ivan (A-4) | — |
| Real-LLM Gate 1 | §9.3 | — |
| Real-lifecycle Gate 2 | NOT REQUIRED: no persistence, resume or lifecycle semantics change; wordings are not saved (I-FR-2) and C1's digest test owns that claim | — |
| CI | impact-selected (`scripts/ci_impact.py`); contracts change reaches most crates, so expect a wide selection; never the `milestone` label | full matrix |

### 9.2 Mutants (each must turn a named test red; recorded in the ledger)

| # | Mutant | Must fail |
| --- | --- | --- |
| M1 | Add an emitted, non-internal event type to a test pack without wording | C2 gate test |
| M2 | Remove a kind from the pending list without wording it / leave a worded kind on the list | C2 gate test (list must equal frozen minus worded) |
| M3 | Employment words `wage-deduction-due` with the employer's name spelled into `text` | I-FR-5 unit |
| M4 | Wording included in the payload / digest | C1 digest test |
| M5 | Terms sentence reads defaults instead of resolved parameters | A-2 scoped-entry unit |
| M6 | Wordings attached on the wire path only, not to in-server Observations | I-FR-3 integration (in-server vs joined) |
| M7 | Rule controller branches on wording presence | I-FR-4 golden decision sequence |
| M8 | `situation.py` keeps the `Provision … in force` line | A-3 golden |
| M9 | `buy` offer worded without the kind ref | A-4 golden |
| M10 | `worded.py` shows an unknown person's id instead of "someone" | Python unit |
| M11 | A standing notice expires at `valid_for` instead of at its withdrawal | notices integration |
| M12 | `wage-deduction-due` v2 without `rule` | employment unit |
| M13 | The lockstep frames (`tools/cli/src/lockstep/hearing.rs`) call the old observer-less `wire_fact` or skip the wording registry | I-FR-3 integration (lockstep vs joined) |
| M14 | Employment posts one notice per employer with the first employee's resolved terms | C2 scoped-terms integration |
| M15 | The board keeps standing notices by `(topic, publisher)` only, so a second provision supersedes the first | C3 two-provisions integration |
| M16 | The re-ask note still says `rejected` instead of relaying the code (§4.6) | Python unit on `consult.py`/`prompt.py` |
| M17 | The gate test words only one perspective (N2) | C2 gate test, with a pack whose wording returns `None` for a non-actor |

Expected values are written by hand from payloads and parameters before implementation, never captured from the code
under test (test rules §25). Golden renders are re-captured only for the lines FR-1 changes, and the diff is reviewed
line by line.

### 9.3 The luna Gate (≤ US$1, pre-registered)

- **Run.** World `mt-jobs-resp`, seed 201, the same six LM seats and `local.toml` as `x-t3-resp-on-s201`, **one world
  day** (the enactment is 09:30 and the fine 11:32, both on Day 1), `gpt-5.6-luna`, reasoning off. Baseline is the
  existing session's Day 1 slice (no new spend). Projected cost US$0.45–0.55 (Day 1 was about half of US$0.97); a hard
  stop at US$0.90 via `[budgets]`; at most two sessions, the second only after a diagnosed defect; logged against the
  US$100 generation cap.
- **Extraction** (`evidence/fact-rendering/gate/mentions.sh`, committed before the run): from `calls.jsonl`, LM `say`
  utterances; `RULE = \b(fines?|fined|lateness|deduct\w*|docked|penalt\w*|provision\w*|ballot\w*|vot(e|ed|es|ing))\b`
  case-insensitive. Bare "late" is excluded (E-6: everyday use).
- **Pass conditions (deterministic, from the prompts):**
  - G-1: Bob's first consult after 11:32 contains A-1's deduction line, the amount and the rule title. **FAIL** otherwise.
  - G-2: every LM seat **bound by the provision** (an employee whose parameters it changes, subscribed to the topic)
    has consults after the notice that contain the notice text, on the board or in memory. No unbound seat's prompt
    contains the staff notice, and no prompt contains `Provision … in force`. **FAIL** otherwise.
  - G-3: zero `fallback` renders and zero entity ids in any prompt. **FAIL** otherwise.
  - G-4: every `buy` the LM seats attempt names an item in its offer line. **FAIL** otherwise.
- **Measured, reported, not pass/fail:** M-a rule mentions in LM utterances, before (Day 1 slice of the baseline) vs
  after, count and share; M-b mentions by the fined person; M-c `buy` attempts by kind. A person is free not to talk
  about a rule; FR's claim is that they *can*, so a behavioural threshold would push the design toward prompting
  people to talk (I-FR-8). If M-a stays 0 with G-1…G-4 passing, the ledger records it and the coordinator decides.
- **INCONCLUSIVE** if Bob is not late in the run (the lateness is endogenous). Then the scripted deterministic world
  of C4 owns A-1 and the live run reports M-a/M-c only.
- **Path.** The Gate runs on the lockstep path (`mineworld run --cognition`), so it depends on C1's lockstep coverage
  (M13).

### 9.4 Wording is treatment (N1)

A wording edit is a prompt change for an LM seat (I-FR-2).

- **The fingerprint.** C2's gate test computes a **wording fingerprint**: SHA-256 over the sorted
  `(pack, kind, perspective, text)` of every sample wording it renders. It writes the value to
  `systems/installed/tests/wordings.fingerprint`, and the test fails when the file is stale, so a wording change
  shows in the diff.
- **The run manifest.** The experiments' run manifest (`manifest.tsv` in each session folder, as in
  `x-t3-resp-on-s201`) gains two lines: `build` (the commit) and `wordings` (the fingerprint). FR-1 provides the
  fingerprint file. The experiments lane's session script, which it owns, adds the two lines, handed over through the
  coordinator; the FR-1 Gate's own session records them by hand. A session compared
  against another with a different fingerprint states this beside the finding.
- **Pre-registered research sessions pin the build.** A wording change between arms is a declared treatment
  difference, never a silent one.
- **This Gate's own comparison.** Baseline and Gate differ by exactly this treatment, which is the point. The Gate's
  ledger row records both fingerprints, with the baseline's being "none" (no wordings).

## 10. Commit plan (FR-1)

Each commit tracks implementation, validation and review separately. Paths were audited on base `634db98df`; the
implementer re-audits each seam before editing.

### C1 — `Wording` in the contract and the perception seam

1. **Goal.** A pack can word a fact, offer or refusal for one observer, and every controller receives it in the same
   Observation. Nothing is worded yet.
2. **Scope.** `contracts/src/observation.rs` (`Wording`, optional field on `PerceivedEvent`, `Affordance`),
   `contracts/src/action.rs` (refusal wording), `sdk/rust/src/pack.rs` (`word_fact`, `word_offer`, `word_refusal`,
   default `None`), `server/src/perception.rs`, `server/src/protocol/fact.rs` (`wire_fact` takes the observer),
   `server/src/hosted.rs` consumers, `tools/cli/src/lockstep/{hearing,frames}.rs` and `tools/cli/src/perceived.rs`
   (the same observer-taking function, §4.3), `server/PROTOCOL.md` §5.2, `docs/CORE_CONCEPTS.md` §15.1,
   `sdk/python/.../wire/contract.py`, and a new `docs/decisions/ARC-<next>.md`. Non-goals: no pack words anything, and
   the kernel is untouched.
3. **Implementation.**
   - [ ] Audit every `PerceivedEvent`/`Affordance`/outcome construction site in `server/` and `tools/cli`. The audited
     sites are `lockstep/hearing.rs:101`, `perceived.rs:103` and the lockstep frames; record any further site found.
   - [ ] `Wording`, its refs and limits in `contracts`; serde skip when absent.
   - [ ] `SystemPack` methods; a registry from the composition built where `provider_in` is.
   - [ ] Attach in the perception seam; `wire_fact(fact, observer, …)`.
   - [ ] Python `Wording` model.
   - [ ] CORE_CONCEPTS, PROTOCOL, ARC record (presentation-only, ARC-129 rules extended).
4. **Validation.**
   - Unit: serde round-trip; an absent wording gives the base bytes; over-limit text is refused.
   - Integration: a test pack that words one fact gives identical Observations and facts on the in-server, joined,
     lockstep and `perceived --json` paths. The digest is unchanged when the wording text changes (I-FR-2, M4, M6, M13).
5. **Acceptance.** The base goldens are byte-identical (no pack words yet), and the integration tests are green.
6. **Failure cases.** Wording function panics → the fact is sent unworded and counted, never dropped; text over limit
   → refused at registration in tests, truncated with `…` and counted at run time.
7. **Commands.** `cargo test -p mineworld-contracts -p mineworld-server -p mineworld-sdk`; `uv run --locked pytest
   sdk/python -q`. Counts and wall time recorded here.
8. **Boundary.** Contract + seam only.

- [ ] Implementation · [ ] Validation · [ ] Review (every consumer of `wire_fact`; delta frames carry wordings
  consistently with keyframes)

### C2 — The no-regression gate test

1. **Goal.** I-FR-6: no installed pack can add a person-perceivable kind without a wording.
2. **Scope.** `kernel/src/system.rs` (`SystemDeclaration::emitting_internal::<E>()`, and the kernel's refusal of a
   non-internal emission of an internal kind — the only kernel change, a declaration check of the existing kind),
   `systems/installed/tests/wordings.rs`, `systems/installed/tests/wordings-pending.txt` (the frozen list, from the
   audit TSV, minus FR-1's kinds). Packs whose kinds are always `SystemInternal` switch to `emitting_internal`.
3. **Implementation.** [ ] declaration · [ ] kernel check · [ ] packs re-declared · [ ] test: for each installed pack,
   each emitted kind is internal, worded, or pending. "Worded" means a sample payload from the pack's own test fixture
   returns `Some` for the **actor's perspective and for one other perceiver** in its audience (N2). The pending list
   must equal the frozen list minus worded kinds · [ ] the wording fingerprint file (§9.4).
4. **Validation.** M1, M2, M17; the kernel refuses an internal kind emitted publicly (unit); the fingerprint file is
   stale after a wording edit (unit).
5. **Acceptance.** Green on base + C1 + C2 with the full pending list; red under M1/M2.
6. **Failure cases.** A pack without sample fixtures for a kind → the test names the kind and pack.
7. **Commands.** `cargo test -p mineworld-installed-systems -p mineworld-kernel`.
8. **Boundary.** No wording content.

- [ ] Implementation · [ ] Validation · [ ] Review (is "always internal" true for each re-declared kind? audit every
  emission site)

### C3 — The reader in cognition

1. **Goal.** The LM seat renders worded facts and offers; unworded ones as today.
2. **Scope.** `cognition/lm-controller/src/mineworld_cognition/memory/render/worded.py` (new), `memory/render/
   __init__.py::render` (worded first), `controller/situation.py` (offer wording; `units` record), `controller/
   prompt.py` (offer line; re-ask note), `controller/consult.py:385` (relay the refusal code, §4.6). A frozen
   observation of Bob at Day 1 13:40 is captured from the session's save into `cognition/lm-controller/tests/fixtures/`
   (production-shaped, with wordings added by hand per §6.1).
3. **Implementation.** [ ] `worded.py` · [ ] render order · [ ] offers · [ ] refusal relay · [ ] fixtures.
4. **Validation.** Python units (M10, M16: the re-ask note carries `insufficient-funds` for a `System` refusal and
   `too_far_away` for a kernel one, and lists the same offers); absent-pack goldens byte-identical (I-FR-9).
5. **Acceptance.** A worded fact never reaches `generic`; an unworded one renders exactly as on base.
6. **Failure cases.** A ref the reader cannot resolve → its generic label, counted as `fallback`.
7. **Commands.** `uv run --locked pytest cognition/lm-controller/tests -q -k "worded or render or offer"`.
8. **Boundary.** No pack change.

- [ ] Implementation · [ ] Validation · [ ] Review (memory importance of worded facts: unchanged from the renderer
  that applied before; record any change)

### C4 — Employment, governance and economy's money facts word themselves (the fine path)

1. **Goal.** Evidence rows E-2 and E-4 (§1) fixed: the fine, the deduction, the transfer, the wage, the ballot and the
   enactment are stated.
2. **Scope.** `systems/employment/src/` (wording for `hired`, `shift-started`, `shift-ended`, `wage-due`,
   `late-for-shift`, `wage-deduction-due` v2 with `rule`, `penalize` offer and refusals), `systems/governance/src/`
   (`ballot-opened`, `voted`, `ballot-closed`, `ballot-passed-over`, `provision-enacted`, `provision-repealed`, `vote`/
   `propose` offers), `systems/economy/src/` (`money-transferred`, wage paid/unpaid facts per the audit, `units`
   record). Pending list shrinks accordingly. `situation.py` drops `Offer.detail`/`up_to` for these.
3. **Implementation.** [ ] per kind, with perspective cases · [ ] v2 payload + v1 decode · [ ] units record.
4. **Validation.** Rust units per §9.1; A-1 golden (hand-written); M3, M12.
5. **Acceptance.** A-1.
6. **Failure cases.** An observer who is neither party (a manager) → third-person wording; a deduction without a
   provision (author's unconditional entry) → no `rule`, wording omits the parenthesis.
7. **Commands.** `cargo test -p mineworld-employment -p mineworld-governance -p mineworld-economy`; Python goldens.
8. **Boundary.** No channel change.

- [ ] Implementation · [ ] Validation · [ ] Review (every rule-controller read of these payloads still decodes v2)

### C5 — The rule is posted; the static label goes

1. **Goal.** §6: the terms reach bound employees through `notices` (or at the workplace without it); the provision
   label is removed.
2. **Scope.**
   - `systems/notices/src/`: `notice-requested` and `notice-withdrawal-requested`; an Organization publisher and an
     `audience` for requested notices; standing notices keyed `(topic, publisher, standing_key)`; notices' wording of
     its own facts, which deletes `memory/render/notices.py`.
   - `systems/employment/src/provisions.rs`: on apply, group bound employees by resolved term set and post one notice
     per set; on lift, withdraw and post the lifted notice; `announce` and `announce_at_workplace` in the section;
     the `terms-posted` fallback.
   - `controller/situation.py::_governance`: the provision lines are removed.
   - `docs/reference/` regenerated.
   - `worlds/market-town` and the `mt-jobs-resp` evidence world: the `staff.rules` topic, subscriptions by tag, and
     `announce` set (§6.5).
   - Notes on ARC-115 and ARC-380.
3. **Implementation.** [ ] notices request and withdrawal path · [ ] board keying · [ ] employment grouping and
   emission · [ ] fallback · [ ] remove label · [ ] world data.
4. **Validation.**
   - A-2: a scoped entry (M5, M14); two provisions standing at once, repealing one (M15); an unbound person sees nothing.
   - A-3 (M8); M11.
5. **Acceptance.** A-2, A-3.
6. **Failure cases.** Unknown topic in `announce` → refused at load naming both packs; notices absent → fallback path;
   a repeal → the notice leaves the board and a repeal notice is posted.
7. **Commands.** `cargo test -p mineworld-notices -p mineworld-employment`; Python goldens; `mineworld packs validate
   worlds/market-town`.
8. **Boundary.** No new channel beyond notices and the workplace fallback.

- [ ] Implementation · [ ] Validation · [ ] Review (realism: who perceives the notice and when; the board's size bound)

### C6 — G-28: offers say what they are

1. **Goal.** §7 / A-4.
2. **Scope.** `systems/economy/src/` (`buy`, and its sell/list offers per the audit), `systems/consumption/src/`,
   `systems/inventory/src/`, `systems/item-transfer/src/` offer wordings; scripted LDL scenario cassette.
3. **Implementation.** [ ] each offer · [ ] pending list shrinks.
4. **Validation.** A-4 goldens (M9); the scripted normal-life scenario.
5. **Acceptance.** A-4.
6. **Failure cases.** An item kind missing from the observer's `item-catalogue` → "an item" (counted).
7. **Commands.** crate tests; `uv run --locked pytest cognition/lm-controller/tests -q -k "offer or daily"`.
8. **Boundary.** Offers only.

- [ ] Implementation · [ ] Validation · [ ] Review (does any offer word reveal something the observer may not see?)

### Gate and readiness

- [ ] Gate 1 (§9.3) · [ ] CI on the exact head · [ ] red-team review · [ ] ledger and handoff current.

## 11. The phased plan (the effort FR)

Principle 1 is complete when the pending list is empty; principle 2 when every rule-caused fact and refusal names its
rule. Each row is its own design session and PR.

| PR | Scope (from §3) | Ends with |
| --- | --- | --- |
| **FR-1** (this) | Mechanism (C1–C3), gate test (C2), fine path (employment, governance, economy money), provision text and channel (notices request path), G-28 offers | the fine and its rule are stated; offers name items |
| FR-2 | economy (sales, asks, prices — deleting `memory/render/economy.py`), consumption and needs facts, sleep, inventory and item-transfer facts; the owner-worded **state** a person has no line for today: wallet balance, holdings, being seated, open invitations (audit surprise 9; the rule controller already reads these components) | people know what they bought, ate, paid, own and slept |
| FR-3 | Organization names via `naming` (Q-FR-6); conversation, presence, home/occupancy, movement, posture (deleting those plug-ins) | no "someone"/"somewhere" for a known org or place |
| FR-4 | Refusals: `SystemDeclaration::refusing(code)` for every pack, each refusal worded and rule-named where a rule caused it, the gate test extended to refusals; letters as a rule channel (Q-FR-4 C) | every refusal says why and by which rule |
| FR-5 | messages, notices' remaining kinds, schedule, group-activity, relationships, naming, calendar, happenings, weather; pending list empty; plug-in registry deleted (D-P4-6 retired) | principle 1 complete |

**Cross-reference (PS-1, [`pr-ps1-sleep-pressure.md`](pr-ps1-sleep-pressure.md) D-PS1-6, 2026-12-13; a recorded
sequencing note, not a scope change to FR-1).** PS-1 adds the kind `overcome-by-sleep` (owner `needs`), the field
`how` on `fell-asleep` (owner `sleep`) and a `wake` refusal while overcome. If FR-1 C1–C2 are on main when PS-1 is
implemented, PS-1 words all of them through `word_fact` / `word_refusal` and removes `fell-asleep` and `woke` from the
pending list. If PS-1 lands first, FR-1 C2's implementer adds `overcome-by-sleep` to the frozen pending list under the
FR-2 consumption/needs row, and `fell-asleep`/`woke` stay on `sleep`'s FR-2 row. PS-1's `felt` state words follow the
same ARC-129 rules as `Wording` (states versus facts; one localisation route).

## 12. Decisions (ruled with Q-FR-1 … Q-FR-10, 2026-12-13)

| # | Decision | Rationale |
| --- | --- | --- |
| D-FR-1 | Supersede D-P4-6/§3.16.3's cognition plug-ins with owner wordings; delete each plug-in when its pack words itself | ownership (§2.1); no compatibility shims (rule 12) |
| D-FR-2 | Wordings follow ARC-129: owner-authored, server-attached, presentation-only, English, a future label-pack path for locales | precedent, no new dependency |
| D-FR-3 | The owner renders perspective; the reader substitutes references | the owner knows meaning and observer; only the observer knows names it learned (ARC-363) |
| D-FR-4 | Reuse: no template engine. Fluent was weighed and declined in ARC-129 for the same reason that holds here (one placeholder model, no plurals needed in English); `{n}` references are the existing placeholder rule extended. Revisit with the first plural-sensitive locale (Fluent first) | `REUSE_POLICY`; ARC-129 "Revisit when" |
| D-FR-5 | Terms are worded from resolved parameters, not an authored paragraph | no second source to drift |
| D-FR-6 | FR-1 implementation starts after LDL's implementation PR merges | both re-capture the same goldens; LDL is frozen and earlier |

## 13. Questions for the operator (each with a recommendation)

| # | Question | Options | Recommendation |
| --- | --- | --- | --- |
| Q-FR-1 | Who writes the words of a fact? | **A.** The owning pack, server-side, per observer, with references (this design). **B.** Keep cognition plug-ins and add one per pack. **C.** Packs declare templates; the reader renders everything | **A.** It is the operator's "the owning pack provides the description", gives every controller and client one text, and keeps cognition ignorant. C needs the reader to know perspective rules per pack; B is the leak |
| Q-FR-2 | Phase plan | **A.** FR-1 … FR-5 as §11. **B.** One large PR | **A.** FR-1 alone touches contracts, server and six packs |
| Q-FR-3 | Where the rule's text comes from | **A.** Composed from owners: governance (title, decision), the applying pack (terms from resolved parameters). **B.** An author-written `text:` per provision in governance's section | **A.** B can say "$0.10 a minute" while the parameters say 5; A cannot drift. B may come later as an *additional* preamble, if wanted |
| Q-FR-4 | The channel for a rule's terms | **A.** Employer notice on the `notices` board (`notice-requested`), workplace fallback without notices. **B.** Direct fact to each bound employee at enactment. **C.** A letter to each employee's mailbox (`messages`) | **A.** A posted staff notice is how workplace rules are learned; it reuses notices' board and inbox. B is immediate everywhere (less real). C is realistic but needs homes and delays; offer it in FR-4 |
| Q-FR-5 | The static `Provision … in force` line | **A.** Remove it; knowledge comes from the board, inbox and memory. **B.** Keep it, but only for people who perceived the notice, with the terms | **A.** It is the persona-injection pattern `realism-first` forbids; the board already shows a standing notice every consult while it is up |
| Q-FR-6 | Organization names (employer, shop) | **A.** FR-1 uses "my employer" in the employee's perspective and the place for shops; names in FR-3 via `naming`. **B.** Add org names in FR-1 | **A.** Keeps FR-1 to the fine path; FR-3 owns naming properly (world `name:` field, disclosure rule) |
| Q-FR-7 | The Gate's behavioural measure | **A.** Pass on deterministic presence (G-1…G-4); report mentions before/after. **B.** Require ≥ N mentions | **A.** People need not talk about a rule; requiring it would push the prompt toward advice (I-FR-8) |
| Q-FR-8 | Gate budget | **A.** One 1-day session, ≤ US$0.90 hard stop, two sessions at most, ≤ US$1 total. **B.** Two days (≈ US$1) | **A.** Both events are on Day 1 |
| Q-FR-9 | Order with LDL | **A.** FR-1 implementation after LDL's implementation merges. **B.** In parallel, rebase later | **A.** Same goldens and `situation.py`; LDL is frozen and earlier |
| Q-FR-10 | Kernel change in C2 (`emitting_internal` and its check) | **A.** Accept: one declaration and one refusal, no domain meaning. **B.** No kernel change; the gate test infers internal from fixtures | **A.** B can be fooled by a fixture; A is checked at every emission |

## 14. Execution contract (final; operator freeze 2026-12-13)

```text
PROJECT / PR:
  research-use — PR FR-1 "worded facts: the fine path, provision text, offers (G-28)"

PRIMARY DESIGN DOC:
  .structured-coding/plans/research-use/pr-fr-worded-facts.md (this file)

RELATED / BINDING DOCS:
  CLAUDE.md; docs/CORE_CONCEPTS.md §§11, 12.1, 15; docs/ENGINEERING_RULES.md; docs/ENGINEERING_STANDARDS.md;
  docs/decisions/ARC-129.md, ARC-380.md, ARC-115.md; pr-gov-a-provisions.md; pr-lm-daily-life.md;
  mvp0/step-17-cognition.md §§3.8.2, 3.16.3; mvp0/pr-s10-p4-memory.md D-P4-6; ENGINEERING_RULES.md §23 (PR #840,
  once merged); red-team review _reviews/839-20261213.md

IMPLEMENTATION BASE:
  origin/main after this design PR and LDL's implementation PR have merged (Q-FR-9). Exact commit in the handoff.
  Branch impl/fr-1-worded-facts; worktree /Users/yuema137/mineworld-worktrees/impl-fr-1 (never /tmp).

APPROVED SCOPE:
  contracts (Wording), sdk/rust pack.rs, sdk/python wire, server perception/protocol/hosted, tools/cli lockstep and
  perceived (the wire_fact call sites), kernel declaration check (C2 only),
  systems/{employment,governance,economy,notices,consumption,inventory,item-transfer}, systems/installed tests and
  wordings.fingerprint, cognition/lm-controller render/situation/prompt/consult and tests, worlds/market-town data and
  the mt-jobs-resp evidence world, docs/reference
  (generated), CORE_CONCEPTS §15.1, server/PROTOCOL.md, one new ARC record, ARC-115/ARC-380 notes, this ledger.

FROZEN INVARIANTS:   I-FR-1 … I-FR-9 (§5)
SEQUENCE:            C1 → C2 → C3 → C4 → C5 → C6 → Gate 1 (§9.3) → PR ready

AUTONOMOUS VALIDATION BUDGET:
  - unit / integration / static / scripted: unrestricted per crate; no local full-workspace suite (R-LOAD-1)
  - real LLM: luna only; one 1-day session, hard stop US$0.90, at most two sessions, total ≤ US$1.00, counted
    against the US$100 cap; key via the sourced secrets file, never printed (memory api-keys-call-not-read)
  - per-Gate wall time ~35 min (one world day of the 61-min two-day baseline); envelope ~1 h
  - anything beyond: stop with a cost projection

LIVE DOCUMENTATION:  this file
HANDOFF:             .structured-coding/plans/research-use/handoff-fr-1.md
EVIDENCE:            .structured-coding/plans/research-use/evidence/fact-rendering/; bulky output under
                     /Users/yuema137/mineworld-worktrees/_evidence/fact-rendering/

ENDPOINT AUTHORITY:
  - implementation + local validation:  authorized once the base above exists     source: operator freeze 2026-12-13
                                                                                  ("全部照建议，审过即定稿")
  - semantic commits:                   authorized                                source: CLAUDE.md §3.1
  - branch push / PR create / update:   authorized, never force                   source: operator grant 2026-11-27
  - CI repair to review readiness:      authorized                                source: operator grant 2026-11-27
  - merge:                              explicit operator authorization only

POST-MERGE SYNCHRONIZATION OWNER:
  implementation session: this file's merge identity and evidence; primary coordinator: research-use overall.md and
  the detail of FR-2.

STOP CONDITION:
  C1–C6 done + mutants M1–M17 recorded red + Gate 1 PASS (or INCONCLUSIVE handled per §9.3) + PR open + CI green on
  the exact head (impact-selected; never `milestone`) → READY FOR OPERATOR REVIEW — DO NOT MERGE

PAUSE (stop and report):
  any change to I-FR-*, to the contract shape of Wording beyond §4.1, to a pack outside scope; spend about to exceed
  US$1.00; G-1…G-4 FAIL after diagnosis

MERGE AUTHORITY:  NEVER merge without explicit operator approval.
```

## 15. Ledger (live; empty until implementation)

**Implementation session:** branch `impl/fr1-worded-facts`, worktree `impl-fr1`
(names from the coordinator's kickoff, 2026-12-13; they replace §14's `impl/fr-1-worded-facts` / `impl-fr-1` /
`handoff-fr-1.md`, naming only). **Base:** `origin/main` `f68fe44c6` (LDL r5 #850 merged: Q-FR-9 met).
**Handoff:** `handoff-fr1.md`. **Merge gate (operator, 2026-12-13, relayed):** GitHub CI does not gate; local relevant
tests (through `cast-slots/with-slot.sh`, one package per command), red team, and the primary's mutant.

### 15.1 C1 — `Wording` in the contract and the perception seam

- [x] **Implementation.**
  - Audit (C1 step 1). `PerceivedEvent` construction: only `server/src/protocol/fact.rs::wire_fact` (plus test
    helpers). `wire_fact` callers: `server/src/runtime/delivery.rs` (live learn), `server/src/protocol/fact.rs`
    (`BackfillFrames`, the joined backfill), `tools/cli/src/lockstep/hearing.rs` (lockstep), `tools/cli/src/perceived.rs`
    (`perceived --json`), and two server tests. Observation construction for a seat: `server/src/runtime/delivery.rs`
    (`sweep`), `server/src/runtime.rs` (`consult`, the in-server hosted controllers), `tools/cli/src/run/host.rs`
    (lockstep host) and `tools/cli/src/run/consult.rs` (`mineworld run` rule seats) — the last two called presence's
    `observe` directly and now go through `PackPerception`. Outcome frames: `ServerFrame::Result` (built in
    `server/src/session.rs` from `Submitted`) and the lockstep `Answered::Result`. **Further sites found:**
    `server/src/runtime.rs::submit_at` (refusal wording), `worldpack/src/load.rs` (where providers are built).
  - `contracts/src/wording.rs`: `Wording { text, refs, rule }`, `WordingRef` (`entity {id, as}`, `kind`, `amount
    {value, unit}`, `instant`, `duration`), `EntityRole`, `WordingRule`, `MAX_WORDING_BYTES = 280`; `Wording::new`
    refuses an empty or multi-line text, a stray brace, a placeholder without a reference, an over-limit text;
    `Wording::fit` shortens with `…` without splitting a placeholder. Deserialization runs the same check
    (`try_from`). `ContractError::{WordingTooLong, WordingMalformed}`.
  - `PerceivedEvent` is no longer `#[serde(transparent)]`: `{ #[serde(flatten)] envelope, wording: Option }` with
    `skip_serializing_if`, so an unworded event is the same bytes (frames goldens unchanged). `Affordance.wording`
    likewise. `ServerFrame::Result.wording` and lockstep `Answered::Result.wording`, optional.
  - `sdk/rust/src/wording.rs`: object-safe `Words` (blanket over `SystemPack`), `Wordings` registry (routes a fact
    to its vocabulary owner — the emitter, or the owner its declaration names for that type — an offer and a refusal
    to the action's provider), `words()` (run-time constructor: shortens and counts, drops-and-counts a malformed
    one), `catch_unwind` around every pack call (a panic is counted, the thing goes unworded), `wording_faults()`,
    `RefusedRequest`, `WordingSample` (C2's hook). `SystemPack::{word_fact, word_offer, word_refusal,
    wording_samples}` default `None`/empty. Installed-set macro: `Capability::{wording, wording_samples,
    declaration}`.
  - `worldpack/src/load.rs`: `wordings()` built from the same `ProviderContexts` as `providers()`; a `wordings`
    field on `ComposedWorld`, `AssembledWorld`, `LoadedWorld`, `RunningWorld`.
  - Server seam: `Perception::{word_fact, word_refusal}` (default `None`); `wire_fact(fact, FactReader)` with
    `FactReader::Live { context, perception }` or `FactReader::History`; `learn_one` renders per subscriber
    (`Live`); `submit_at` words a `Rejected` result through `word_refusal`; `Submitted::wording`.
  - `tools/cli/src/perceive.rs::PackPerception` holds providers **and** wordings: words each affordance in `observe`
    and answers `word_fact`/`word_refusal`. `Begun` holds a `PackPerception` (`run`, lockstep host, rule seats);
    `Hearing::record(facts, world, perception)` words at record time (`Live`), `catch_up` uses `History`;
    `RunHost::submit` words refusals. `serve` builds `PackPerception::new(providers, wordings)`.
  - Python: `Wording`, `WordingRef` models (strict, the contract's decode checks), optional `wording` on
    `PerceivedEvent`, `Affordance`, frames `Result`, lockstep `ActionAnswer`.
  - Docs: `docs/CORE_CONCEPTS.md` §15.1 (the term) and §15.2 consequence 2; `server/PROTOCOL.md` §5.2, §5.4 and
    the landing table; `docs/decisions/ARC-396.md` (+ INDEX).
- [x] **Validation.**
  - `cargo test -p mineworld-contracts`: all green; `contracts/src/wording.rs` units (round trip with typed refs and
    rule; refusal of stray/missing placeholders and multi-line on both `new` and deserialize; `fit` shortens without
    splitting a placeholder). Two trybuild `.stderr` files re-blessed: Affordance's private-field note now lists
    `payload` and `wording`; `Entity` is now printed path-qualified because `WordingRef::Entity` exists (diagnostic
    text only).
  - `cargo test -p mineworld-server`: all green (98 lib + every integration binary). New
    `server/tests/wordings.rs` (2): one fact worded **per observer** from that observer's perspective with the
    speaker as a typed reference; the observation's `events` and the `perceived` stream carry the identical worded
    event; the envelope is byte-equal across two observers with different wordings and the payload holds no
    `wording` (I-FR-2; this is M4's owner); a `Rejected` result carries the refusal wording and an `Accepted` one none.
    `frames` and `deltas` goldens unchanged (absent wording = base bytes).
  - `cargo test -p mineworld-sdk`: green. `cargo check -p mineworld-cli --tests`: green.
  - Python `uv run --locked pytest sdk/python -q`: 170 passed; 9 `test_real_server` **errors** are the fixture's
    missing debug binary (`target/debug/mineworld`, "real_server tests never skip"), environment, not FR-1 —
    exercised when the cli is built (C4 validation).
- [x] **Review.** Every `wire_fact` consumer audited above. Delta frames: `ObservationDelta` diffs whole
  `PerceivedEvent`/`Affordance` values, so a wording rides in a delta exactly as in a keyframe (the delta's equality
  is the contract's `PartialEq`, which includes `wording`). The kernel is untouched in C1.
- **Discovery D-1 (history reads are unworded).** *Previous assumption:* `perceived --json` and every path word a
  fact. *Audit:* the joined backfill (`server/src/session/backfill.rs`) runs on a blocking-pool thread with no world;
  `mineworld perceived` reads a save offline; the lockstep catch-up reads the save before the run. A wording must be
  read against the world as it is when the fact is learned (an employee's terms, "my employer"), and that world is not
  at hand for a fact read back from history. *Decision:* `FactReader::History` — such facts go **unworded**, on all
  three history paths alike, so they still agree with each other byte for byte; live facts are worded on every live
  path (in-server, joined live stream, lockstep). *Consequence:* I-FR-3's `perceived --json` leg compares unworded
  facts; the live legs carry wordings. Recorded in `ARC-396` "Revisit when". The Gate is one live run with no resume,
  so it is unaffected.
- **Deviation D-2 (bounded).** `worldpack/src/load.rs` and `tools/cli/Cargo.toml` (adds `mineworld-sdk`) are outside
  §14's scope list. *Reason:* the registry is "built where `provider_in` is" (§10 C1), which is `worldpack`'s
  `providers()`; the composition root needs the sdk type. *Impact:* none on behaviour. *Validation:* as above.
- **Deviation D-3 (bounded).** The cross-path parity test with a pack that words (in-server vs joined vs lockstep
  vs `perceived`, M6/M13) needs a real worded pack inside the installed set; it lands with C4 (employment) in
  `tools/cli/tests`, not in C1. C1's server test owns the server's own per-observer and per-stream claims.

### 15.2 C2 — The no-regression gate

- [x] **Implementation.**
  - `kernel/src/system.rs`: `SystemDeclaration::emitting_internal::<E>()` (= `emitting` + listed in `internal`,
    serialized only when non-empty), `internal()`, `is_internal()`. `kernel/src/dispatch.rs::record` (the one path
    for genesis, dispatch and reactions) refuses an emission of an internal kind whose visibility is not
    `SystemInternal`: `KernelError::InternalEventEmittedVisibly { system, event_type }`. No domain meaning.
  - Re-declared internal, after auditing each emission site (all `Visibility::SystemInternal`, several through
    `Emission::new::<Self>` helpers): economy `currency-declared`, `reference-declared`, `economy-configured`;
    employment `provision-applied`, `provision-lifted`; needs `nourishment-assigned`; conversation
    `conversation-provision-applied/-lifted`; home `housed`; messages `messages-configured`, `letter-delivered`;
    notices `notices-configured`, `subscriptions-seeded`; happenings `happenings-configured`, `happening-withheld`;
    calendar `calendar-configured`; weather `weather-configured`, `weather-day`; naming `place-named`; price-survey
    `survey-book-opened`, `price-noted`; governance `governance-configured`; attributes `attributes-composed`,
    `attributes-handed`; and, in the sdk, every pack's `<pack>-interactions-configured`
    (`sdk/rust/src/interactions/lookup.rs::declare`, stated `SystemInternal` at genesis, `ARC-61` item 8).
  - `systems/installed/tests/wordings.rs`: for every installed pack (`Capability::declaration`,
    `Capability::wording_samples`, `Capability::wording`), each kind under its vocabulary owner is internal (every
    emitter declares it so), worded (a sample worded for the actor **and** one other perceiver, with different text
    where the sample says the perspectives differ — N2), or on `wordings-pending.txt`; the list must equal exactly
    the unworded set (a worded or internal kind left on it fails too). `wording_faults()` must not move.
  - `wordings-pending.txt`: 92 kinds, each with its FR phase, generated from the gate's own computation and
    cross-checked against `evidence/fact-rendering/fact-audit.tsv`; FR-1's 16 (employment 6, governance 6, economy
    `money-transferred`/`wage-unpaid`/`deduction-unpaid`, notices `notice-published`) leave it in C4/C5. `acme-fishing`
    (an external pack) kinds are on it under FR-5. PS-1's `overcome-by-sleep` is not on it: PS-1 has not landed
    (D-PS1-6: if it lands after FR-1 C1–C2, PS-1 words its kinds itself).
  - **Deviation D-4 (bounded): the fingerprint.** §9.4 says the gate computes SHA-256 over the sorted lines. No
    SHA-256 crate is in the workspace and adding one is a dependency decision (`REUSE_POLICY`). The gate instead
    writes the sorted lines themselves to `wordings.fingerprint` and fails while it is stale — the diff then shows the
    exact wording change, which is what N1 needs — and a run manifest records `shasum -a 256` of that file.
- [x] **Validation.**
  - `cargo test -p mineworld-installed-systems`: green, including both gate tests (`wordings`, 2).
  - `cargo test -p mineworld-kernel`: green; new `genesis.rs::an_internal_kind_stated_to_somebody_is_refused_by_name`
    (refused publicly, recorded internally), and the test pack `Almanac` now declares its always-internal kind.
  - The 14 re-declared packs' own suites (`cargo test -p` each): green — every exercised emission of a re-declared
    kind passed the new kernel check.
  - `cargo test -p mineworld-sdk`: green.
  - Mutants M1, M2, M17: recorded in §15.7.
- [x] **Review.** "Always internal" checked per kind above; the kernel check would turn any missed emission red in
  that pack's tests. **Persistence consequence (recorded, not a design change):** a `SystemDeclaration` is stored in
  each snapshot's composition and compared at resume (`persistence/src/replay.rs::check_composition`), so a save made
  before FR-1 by a world with a re-declared pack — or with employment or notices, whose declarations FR-1 also
  changes — no longer resumes (`CompositionDiffers`). Pre-stable, no compatibility shim (`CLAUDE.md` §4 rule 12);
  research sessions begin new worlds.

### 15.3 C3 — The reader in cognition

- [x] **Implementation.** `memory/render/worded.py` (new): `read(wording, names, kinds)` substitutes each `{n}` —
  entity by the seat's `NameBook` (else `someone` / `somewhere` / `an item` by role), kind by the observation's
  `item-catalogue` names (else the NameBook, else `an item`), amount by the disclosed unit (`value ÷ 10^scale` after
  the symbol, else `an amount`), instant `Day n HH:MM`, duration in started minutes (`33 minutes`, `1 hour 2
  minutes`) — and appends the rule's title in parentheses before the closing full stop. `render()` sends a worded fact
  to `render_worded` before any plug-in: the generic renderer's record (counterparts, salience, `mine`, importance)
  with the read line as the gist, so a pack that starts wording a fact changes the line and nothing else.
  `NameBook` learns unit formats (`learn_unit`, kept as `unit:<id>` rows of the seat's `meta` table) from an owner's
  `units` record in `Situation._learn`. `Offer.wording` is the read offer; the prompt shows `<n>. <wording>` (plus
  `(up to N)`, the decision schema's bound — interface, see D-5). Refusal relay (§4.6): `refusal_note` names the
  pack's code for a `System` rejection, the kernel kind's snake-case name otherwise, `unavailable` when no pack
  provides the act, or the refusal wording read with the seat's names; `ConsultDeps.refusal` supplies it (seat and
  lockstep hosts read the wording; the log replay replays the note it logged). The note is logged as
  `FailureRecord.note` (absent otherwise, so older logs read the same; an older log replays its re-ask as `rejected`
  / `unavailable`, as it was). Python `Answered.wording` from the `result` frame and the lockstep `answer`.
- [x] **Validation.** `tests/test_worded.py` (8, expected strings by hand): substitution with names, units and clock;
  unknown person / organization / place / kind / unit take generic labels and never an id (M10); a catalogue kind
  and a unit reloaded from the store; durations; a worded fact never reaches the generic line and keeps the generic
  record; the re-ask relays `insufficient-funds` for a `System` refusal and `too_far_away` for a kernel one (M16),
  and a worded refusal is read in place of its code. `test_controller_consult` and `test_fill_publish_notice` now
  expect the relayed `busy` (they asserted the collapsed `rejected`, which §4.6 removes).
  `test_home_store::test_no_id_is_ever_converted_to_a_number` admits the placeholder index `int(match.group(1)` (a
  position in the refs list, never an id). ruff check/format and pyright clean on the changed modules.
  Full `cognition/lm-controller/tests`: 1 075 passed; the 48 others are `FileNotFoundError: the mineworld binary is
  not at …/target/debug/mineworld` (real-binary tests; validated once the cli is built, §15.6) and the three fixed
  above.
- [x] **Review.** Memory importance of a worded fact: the generic renderer's (500 with me / 300 without) — unchanged for
  every FR-1 kind, all of which rendered generically before. **Decision D-5:** a reference the reader cannot resolve
  is not a decode `fallback` (that flag counts a plug-in that could not read a payload, and G-3 requires zero of
  those); unresolved references are counted in `Read.fallbacks` only. **Deviation D-5b:** `Offer.up_to` stays — it is
  the decision schema's bound on `amount` (interface under §23.2), not wording; the worded `penalize` line keeps the
  `(up to N)` suffix. `Offer.detail` keeps only `sleep-until`'s time (not an FR-1 pack).

### 15.4 C4 — Employment, governance and economy's money facts word themselves

- [x] **Implementation.**
  - `systems/employment/src/wording.rs`: `hired`, `shift-started`, `shift-ended`, `wage-due`, `late-for-shift`,
    `wage-deduction-due` (employee's perspective, else third person; "my employer" is employment's perspective, not a
    name; the workplace a place reference, left out when it cannot be read); the `penalize` offer (`fine {0} for being
    late for their shift on {1}`); `penalize` refusals by why (permission, nothing to fine, over the bound with the
    rule). `MONEY = "money"` is economy's unit id.
  - `wage-deduction-due` schema 2: `rule: Option<ProvisionId>` and `late_by` (serde defaults, so a schema-1-shaped
    payload decodes with no rule and 0). `lateness::rule_for` finds the condition in force without which the cost
    would differ (`interactions::parameters_held`); both emission paths (no manager; a manager's `penalize`) carry it.
    **Deviation D-7 (bounded):** `late_by` was added beside `rule` because the deduction's wording needs the cause and
    the open lateness is gone (or never existed) when the deduction is learned. Employment `VERSION` 3 → 4.
  - `systems/governance/src/wording.rs`: `ballot-opened`, `ballot-passed-over`, `voted`, `ballot-closed`,
    `provision-enacted`, `provision-repealed` (with the rule), and the `vote` / `propose` offers; `governance::title`
    is the published read of a provision's title. **Deviation D-8:** §6.1's enactment sentence carries the tally, which
    the `provision-enacted` payload does not have; the tally is in `ballot-closed`'s wording (both public, perceived
    together) and the enactment names its ballot.
  - `systems/economy/src/wording.rs`: `money-transferred`, `wage-unpaid`, `deduction-unpaid`, and the `buy` offer
    (G-28; landed here with the module, counted under C6). **Decision D-9:** an organization counterpart is left out
    of a transfer (`I paid $1.65.`) until Organizations have names (FR-3): "to someone" would add nothing and A-1
    forbids it on these lines. `currency.rs`: the `units` record (`{units: [{unit: money, symbol, scale}]}`), owned,
    disclosed beside `currency`. Economy `VERSION` 6 → 7.
  - Each pack's `wording_samples`; the pending list loses FR-1's 15 kinds of these packs; the fingerprint is
    regenerated (31 lines). `situation.py`: `_governance_detail` deleted (governance words its offers).
- [x] **Validation.**
  - `cargo test -p mineworld-employment` / `-p mineworld-governance` / `-p mineworld-economy`: green. New
    `employment/tests/provisions.rs::a_deduction_names_its_rule_and_is_worded_from_each_side` (Dave's capped absence
    deduction: payload `rule = lateness-fines`, schema 2, `late_by` 4 h; the employee's and another person's wording
    and refs by hand; Carol's complaint at the café by reference; I-FR-5: no digit, id or name in any text — M3's owner;
    M12's owner) and `a_schema_one_deduction_payload_decodes_with_no_rule`.
  - Gate: `cargo test -p mineworld-installed-systems --test wordings` green with the shrunk list and the new
    fingerprint.
  - A-1: `cognition/lm-controller/tests/test_fr1_bob.py` — the production facts of `x-t3-resp-on-s201` (rows
    2134–2136; Bob 11, employer 48, Station Hall 4) with the wordings these packs write, ingested into Bob's store and
    retrieved at Day 1 13:40: `Day 1 11:32: I paid $1.65.`, `Day 1 11:32: My employer deducted $1.65 from my pay for
    being 33 minutes late for my shift on Day 1 11:00 (Fines for lateness).`, `Day 1 11:32: I was 33 minutes late for my
    shift at Station Hall.` — adjacent, no `someone`/`somewhere`, no generic line. PASS.
- [x] **Review.** Every rule-controller read of these payloads: `cognition/rule-controller` does not decode
  `wage-deduction-due`; economy decodes it through the published type (schema 2), and its own tests are green.
  **Discovery D-6 (A-1's order):** A-1 lists the deduction, the lateness, then the transfer. The memory section lists
  one instant's facts newest first (event id descending; the baseline prompt shows `money-transferred`,
  `wage-deduction-due`, `late-for-shift` in that order), so the three lines appear transfer, deduction, lateness.
  Changing retrieval order is outside FR-1; the golden asserts adjacency and the section's own order, and the
  acceptance's substance (each stated, in words, with its rule, no `someone`/`somewhere`) holds.

### 15.5 C5 — The rule is posted; the static label goes

- [x] **Implementation.**
  - **Deviation D-10 (ownership of the request types — flagged for the operator).** §6.2 says notices *owns*
    `notice-requested` / `notice-withdrawal-requested` and other packs emit them. *Audit:* `ARC-26`
    (`kernel/src/registry.rs::check_emitted_vocabularies`) makes a system that emits another's vocabulary declare a
    dependency on that owner, and installation then requires the owner. Employment emitting notices-owned kinds would
    make `notices` mandatory in every world with `employment`, contradicting §6.2's own "without notices…" and E-7.
    *Resolution, by repository precedent (`ARC-28`: economy answers employment's `wage-due`; `ARC-389`: economy
    answers messages' `postage-requested`):* employment **owns** its two request kinds (`systems/employment/src/
    terms.rs`, stated `SystemInternal`, declared internal) and notices answers them through the published types (a
    types-only crate link, no system dependency). Notices still reads only topic, employer, key, audience and text —
    nothing of provisions. This changes who owns two event types relative to §6.2; it is recorded here and raised in
    the report.
    **Amended 2026-12-22 (red-team B7; the coordinator's ruling).** The two types moved, unchanged, from `terms.rs` to a
    types-only leaf crate, `mineworld-employment-notice-requests` (`systems/employment/notice-requests`); both packs link
    it and `notices` no longer links `mineworld-employment`, because `mineworld-rule-controller` links `notices` and no
    framework crate may lead to a market pack (`ARC-35` item 3; `ac1_composability`). Employment stays the owner; ids,
    schema versions and stored bytes are the same. `ARC-396` has the dated amendment.
  - notices: `Publisher` (a person, or an Organization; untagged, so a person's notice encodes as before); standing
    notices on the board keyed (topic, publisher, key) beside `latest`, valid from issue until withdrawn, each with its
    `audience`; `NoticeBody::Worded` (text with typed references, checked as a `Wording`); answering a request posts
    the notice on the board **when the request is answered**, so several requests in one cascade take consecutive
    numbers (found by the integration test: answering at the `notice-published` reduction refused the second
    request); `notice-withdrawn` (worded) takes it down; the board disclosure shows a requested notice to its audience
    only; topics may name **no** person publisher (a topic only requested notices use). Notices words
    `notice-published` and `notice-withdrawn` (`src/wording.rs`); `memory/render/notices.py` is deleted and its
    registry entry removed. `NoticeId::first`. Notices `VERSION` 1 → 2.
  - employment: `announce_topic` in the parameters (a named-choice parameter, empty by default — **Deviation D-11:**
    §6.5's `announce: { topic }` shape becomes a parameter, since the section's keys are the sdk's and parameters are
    where a pack's declared knobs live; it may be scoped like any parameter); a section that names one requires
    `notices` (`requires`). On `provision-applied`, `terms::posted` groups each employer's non-manager employees whose
    resolved terms differ with and without the provision by their terms (enabled, grace, rate, cap) and requests one
    standing notice per group (`<provision>.<n>`, n in employee-id order) worded from those resolved terms; on
    `provision-lifted`, it requests the withdrawal of each key it posted (kept in `ProvisionsState.posted`) and one
    ordinary notice, valid a day, that the rule no longer applies.
  - **Not done in FR-1 (recorded, raised in the report): the `announce_at_workplace` fallback** (`terms-posted` at the
    employee's next workplace arrival when `notices` is absent). It is off by default and used by no world here; it
    needs an arrival hook and pending state in employment, which did not fit this PR's budget. Without notices, the
    person learns the rule through the worded deduction (§6.5's "both off" row).
  - **Known limitation L-1:** a notice states the terms resolved when its provision is applied. When another
    provision later changes the same terms (in the test: `strict-grace` posted while `lateness-fines` was in force),
    its notice keeps the earlier numbers after the first provision is repealed.
  - cognition: `_governance` keeps the ballot lines and drops every provision line (A-3, M8).
  - world data: `worlds/market-town` enables neither governance nor notices, so it is unchanged. The Gate's treatment
    world is a copy of the evidence world, `_evidence/fact-rendering/worlds/mt-jobs-resp-fr1` (the preserved
    `_evidence/exp-social-2/worlds/mt-jobs-resp` is not modified): `notices` enabled, `configure/notices.yaml` with a
    publisher-less `staff.rules` and `defaults.by_tag: { resident: [staff.rules] }`, and `announce_topic: staff.rules`
    on employment's base entry.
  - `cognition/rule-controller/src/price/mod.rs`: reads a person's price notice only (an employer's requested notice
    carries no prices); its decisions are unchanged (I-FR-4).
- [x] **Validation.**
  - `employment/tests/provisions.rs::an_employer_posts_each_groups_terms_and_withdraws_them_on_repeal` (A-2, C2, C3,
    M11, M14, M15): two provisions enacted by ballot; `lateness-fines.1` to the café's three employees and
    `lateness-fines.2` to Carol alone (her workplace region resolves 9 a minute), each worded with that group's own
    numbers (hand-written: `9`, `300`, `5 minutes`); `strict-grace.1/.2` stand beside them; repealing
    `lateness-fines` withdraws exactly its two keys and posts one lifted notice; four days later only the
    `strict-grace` notices stand (past the topic's 48 h); the publisher is the employer. PASS.
  - `cargo test -p mineworld-notices` / `-p mineworld-employment` / `-p mineworld-economy` /
    `-p mineworld-rule-controller` / `-p mineworld-governance` / `-p mineworld-kernel`: green
    (`notices/tests/configuration.rs` now refuses 17 publishers, not 0). The gate: green with `notices
    notice-published` off the pending list and the fingerprint regenerated.
  - Python: `test_governance.py` (A-3: no provision line; worded vote offers), `test_memory_render.py` (a notice is
    remembered in notices' words; an unworded one now renders generically, the plug-in being gone): green.
- [x] **Review.** Who perceives a notice and when: the topic's subscribers at the request instant who are in its
  audience (the bound employees); the employer entity is in the fact's audience set and perceives nothing. The board's
  size bound: standing notices are at most (employers × provisions × term sets) and are withdrawn on repeal.

### 15.6 C6 — Offers say what they are (G-28)

- [x] **Implementation.** economy `buy` (`buy one {0} for {1} here` / `… from {2}`, landed with C4's module);
  consumption `eat one {0}` / `drink one {0}`; item-transfer `give one {0} to {1}`, `put down one {0}`, `pick up one
  {0}` — each kind a `kind` reference named from the observation's `item-catalogue`. Inventory provides no offer of
  these (pick-up and put-down are item-transfer's). Offers are not facts, so the pending list does not change.
- [x] **Validation.** `economy/src/wording.rs::tests::a_buy_offer_names_the_kind_and_the_price` (M9's owner);
  `test_fr1_bob.py::test_a4_the_buy_offer_says_which_kind_and_for_how_much` (A-4: `buy one newspaper for $2.00
  here`, from a worded affordance, Station Hall's catalogue and economy's `units`). The scripted LDL normal-life
  scenario (`no_meal` = 0 for Erin and Ivan) runs with the real binary: §15.7.
- [x] **Review.** No offer wording reveals what the observer may not see: each reads only the offer's own payload and
  target, and the kind's name comes from the catalogue the observer was shown.

### 15.7 Gate 1 — pre-registration (written before the run)

- **Claim (Gate-1 owned):** with a real model on the real lockstep path, the fine path reaches the fined person in
  words with its rule (G-1), the terms reach exactly the bound employees (G-2), no prompt shows a generic fallback
  render or an entity id (G-3), and every `buy` an LM seat attempts names its item (G-4).
- **Executable:** release binary built from `3db38f718` (C6); this ledger commit changes no executable content.
- **Command:** `evidence/fact-rendering/gate/run.sh <label>` — `mineworld run <mt-jobs-resp-fr1> --headless --seed
  201 --days 1 --stride 30 --pace 900 --decisions t3-resp-on-lm6.yaml --cognition -- … --lockstep --config
  luna-gate.toml`: the baseline's world (plus `notices` and `announce_topic`, the treatment), seed, decisions, seats and
  cadence; one world day (enactment 09:30 and fine 11:32 are both on Day 1); luna, reasoning off.
- **Budget:** projected US$0.45–0.55 (half the baseline's US$0.97); hard stop by `tokens_per_wall_day = 3 600 000`
  (≈ US$0.86 at the baseline's token mix); at most two sessions, total ≤ US$1.00; logged in the US$100 ledger.
- **PASS evidence:** G-1 Bob's first consult after the fine (if he is fined) contains the deduction line with the
  amount and `(Fines for lateness)`; G-2 every LM seat bound by the provision and subscribed has, in a later consult,
  the notice text (memory), no unbound LM seat does, and no prompt contains `Provision … in force`; G-3 no prompt
  contains a generic `<kind> at somewhere` line for an FR-1 kind and no entity id; G-4 every `buy` attempt's offer
  line names an item. **INCONCLUSIVE** if Bob is not fined (the lateness is endogenous): then A-1's golden owns G-1.
- **Measured, not pass/fail:** M-a rule mentions in LM `say` utterances (baseline 0 of 2 022, both days), M-b by the
  fined person (baseline 0 of 504), M-c `buy` attempts by kind; `mentions.sh` is committed before the run.
- **Evidence destination:** `_evidence/fact-rendering/gate/<label>/`, outside the repository.

### 15.8 Gate 1 — session 1 (FAIL, diagnosed) and the fixes

- **Session 1** `fr1-gate-s201` (built from `3db38f718`): stopped at Day 1 10:54 after 84 calls — the cognition
  process exited with `ConflictingFact: fact 806 was delivered again with different content`
  (`memory/scopes/world.py`). Spend: 152 251 input + 6 205 output tokens = **US$0.038**. Classification: **FAIL of an
  implementation defect** (the intended path ran and broke), not an infrastructure problem.
- **Discovery D-12.** The six LM seats share one memory home, which stores each fact once and verifies a re-delivery by
  the digest of its whole JSON. A fact perceived by two seats now carries two observers' wordings, so the second
  delivery "differed". The wording is presentation, never identity (I-FR-2): `memory/ingest.py::digest` now excludes
  `wording` (an unworded fact digests exactly as before). Test:
  `test_worded.py::test_one_fact_in_two_observers_words_is_one_fact_to_a_shared_home`.
- **Discovery D-13 (amends D-1 for lockstep).** Session 1's partial checks (84 consults): G-2 all six LM seats saw the
  staff notice in memory, no `Provision … in force` line, both `buy` attempts named their item — but `hired at
  somewhere` lines appeared: genesis facts reach a fresh lockstep run through the catch-up from the save, which D-1
  left unworded. The catch-up delivers those facts *now*, with the run's world at hand (on a fresh run, the world right
  after genesis), so `Hearing::catch_up` words them live against it (`lockstep::open` takes the run's world and
  perception). The server's backfill (no world on its thread) and `mineworld perceived` stay unworded.
- Partial measures, session 1: 84 consults, people as the baseline.

### 15.9 Gate 1 — session 2, mutants, spend, readiness

- **Session 2** `fr1-gate-s201-b` (release built from `3eb0d285c`; manifest `build` = `6919382548`, the handoff
  commit after it, no executable change; `wordings` = SHA-256 `50afd56e…ad4afe` of `wordings.fingerprint`; baseline's
  fingerprint: none). One world day, status 0: 384 consults, 866 submits, 2 handbacks. Evidence:
  `_evidence/fact-rendering/gate/fr1-gate-s201-b/`. `checks.py` on the baseline
  (control) gives: label lines 2 114, generic FR-1 lines 533, unnamed `buy` 12 of 12 — the checks discriminate.
  - **G-1 INCONCLUSIVE as pre-registered** (Bob was not late in this run; the lateness is endogenous), so A-1's golden
    owns it (PASS, §15.4). Supplementary: **Erin** was late 17 minutes at 13:16 and fined; her next consult (13:17)
    holds `My employer deducted $0.85 from my pay for being 17 minutes late for my shift on Day 1 13:00 (Fines for
    lateness).` — the claim, for the person fined.
  - **G-2 PASS.** All six LM seats (every one an employee the provision binds, every one subscribed) have the staff
    notice in later consults; no prompt holds a `Provision … in force` line. No LM seat is unbound here; the negative
    is owned by the C5 integration test. **Finding F-6:** the memory section cuts a line at 160 bytes
    (`memory/retrieve.py::LINE_BYTES`), so the remembered notice ends `… costs $0.05 for each started minu…` and loses
    its cap. Follow-up (FR-2 or a memory decision): a shorter notice wording, or the line budget. Not changed here:
    any wording change after the Gate would be a new treatment (§9.4).
  - **G-3 PASS.** No generic line of an FR-1 kind (session 1 had `hired at somewhere`, fixed by D-13); no entity id
    (`entity_type` / raw references) in any prompt. `someone` / `somewhere` remain for unnamed references and for
    kinds FR-2…FR-5 word.
  - **G-4 PASS.** 13 `buy` attempts, each offer line naming its item (`buy one Newspaper for $2.00 here`, `buy one
    Sandwich for $8.00 here`, …); 19 buys accepted.
  - **Measured:** M-a 200 LM utterances, 2 regex hits, both the adjective "fine" ("a fine way", "a fine start"): **0
    rule mentions** (baseline 0 of 2 022). M-b: Bob not fined; Erin 0. M-c: buys accepted 19 across bread, coffee,
    croissant, juice, milk, newspaper, sandwich and apple offers. Per Q-FR-7 this is reported, not a condition.
  - **Classification:** Gate 1 = G-2, G-3, G-4 PASS; G-1 INCONCLUSIVE, handled per §9.3 (A-1's golden).
- **Spend:** session 1 US$0.038 (152 251 in / 6 205 out), session 2 US$0.193 (744 686 in / 36 752 out), luna at
  US$0.20 / 1.20 per M: **US$0.231 total** of the US$1.00 cap (two sessions, the most allowed); against the US$100
  generation cap.
- **Mutants (each turned its named test red):** M1 (naming `place-named` made visible), M2 (`weather-changed` off the
  pending list) → gate; M3 (an id in the deduction text) → `a_deduction_names_its_rule…`; M5 (terms from the default
  rate) → `an_employer_posts…`; M8 (provision label kept) → `test_governance` (2 red); M9 (`buy` without its kind) →
  economy unit; M10 (an id for an unknown person) → `test_worded` (2 red); M11 (standing notice expires at
  `valid_for`) → `an_employer_posts…`; M12 (deduction without `rule`) → `a_deduction_names_its_rule…`; M14 (one notice
  per employer) → `an_employer_posts…`; M15 (standing notices keyed without their key) → `an_employer_posts…`; M16 (the
  re-ask says `rejected`) → `test_controller_consult`; M17 (a pack that does not word the other perspective) → the
  gate (both tests). **Not run:** M4 (its owner is `server/tests/wordings.rs`'s envelope-equality and payload
  assertions); M6, M13 (no cross-path in-server / joined / lockstep / `perceived` parity test with a worded pack was
  written — D-3 is open; the per-observer server test and the lockstep Gate exercise each path separately); M7 (the
  rule controller has no wording read to mutate; its only change is the `Publisher` match).
- **Local validation at the final code head** (`3eb0d285c`): crate tests green for contracts, sdk, kernel, server,
  worldpack (via cli), installed-systems, employment, governance, economy, notices, consumption, item-transfer,
  rule-controller, and the 14 re-declared packs (C2); clippy `-D warnings` clean on every changed crate; rustfmt clean;
  Python ruff / ruff-format / pyright clean; `cognition/lm-controller/tests` 1 075 passed earlier with the real-binary
  tests unrun, then the lockstep real-binary tests with the release build: 13 passed, 1 failed —
  `test_lockstep_run.py::test_record_then_replay…` ("Alice acted on at least one consult"; record and replay agree,
  only the scripted model's act count is 0). Not attributed: another lane was diagnosing the same assertion on its own
  branch the same day; not proven pre-existing here. Not run locally: the full real-binary Python suite, the 2D/3D
  client tests, `docs/reference` regeneration (the employment parameter schema gained `announce_topic`).
- **Lifecycle:** implementation complete except the recorded gaps (workplace fallback, cross-path parity test,
  `docs/reference` regeneration). **READY FOR OPERATOR REVIEW — DO NOT MERGE.**

### 15.10 Red-team round 1 (`_reviews/861-20261214.md`: FAIL, four bounded blockers) — repairs

- **B3 merge.** `origin/main` `92ea967a3` (PS-1 #848, 3D-UP-1 #854, MC-0 #855, MT-1 #860) merged with no textual
  conflict. PS-1's `overcome-by-sleep` (owner `needs`) goes on the pending list under FR-2 (D-PS1-6: PS-1 landed
  first); MT-1 added no person-perceivable kind the gate counts. The fingerprint did not change (no FR-1 wording moved),
  so the Gate's treatment is unaffected.
- **B1(a) one history rule (D-14, replaces D-1 and D-13):** a fact is worded only when its reader learns it with the
  world as it was at that fact. The server's backfill, `mineworld perceived` and a resumed lockstep run's catch-up are
  history and leave every fact unworded; a lockstep run that has just begun the world words the genesis it recorded,
  its world being the world right after it (`run.rs::open_hosting` passes the world only when `begun.began` is
  non-empty). Stated in `ARC-396`.
- **B2:** settled by the coordinator: `test_record_then_replay` part (iv) fails on `main` @ `ed429d7a5` without FR-1 —
  pre-existing; #859 (`fix/lockstep-regressions`) carries the test fix. Not re-run against #859 here (see the report).
- **N2 — tried and reverted.** Raising `memory/retrieve.py::LINE_BYTES` 160 → 320 (so a ≤ 280-byte wording with its
  prefix and citation is never cut) fails `test_home_golden.py::test_plain_ingest_renders_the_golden_sections`: the
  frozen s28a render oracle (`tests/golden/s28a_renders.json`, captured once from schema-3 code) contains lines cut at
  160 bytes. Re-capturing a frozen oracle, or shortening the notice wording instead (a treatment change, §9.4), is a
  decision for the coordinator; reverted, and no re-Gate was run.
- **N4:** `rule-controller/src/price_tests.rs::an_employers_notice_never_moves_a_price` — a newer employer notice that
  even carries price lines leaves the person's suggestion (320, basis 3). PASS.
- **Operator-acknowledged items (relayed by the coordinator, 2026-12-14):** the `announce_at_workplace` fallback is
  not in FR-1; L-1 (a notice keeps the terms resolved when its provision applied).
- **Not done in this round (raised in the report):** B1(b), the cross-path parity test with M6 and M13; B4, re-recording
  #854's `visitor-in-flats` saves and re-checking the legacy-refusal fixtures; N2 and the re-Gate after it.

### 15.11 Red-team round 2 — B1(b), B4, N2, the merge and the re-Gate (2026-12-22)

- **B1(b) cross-path parity — done** (`4ee7d3f7c`; closes D-3). `tools/cli/tests/worded_parity.rs` compares, from one
  save, a fresh lockstep run (L1), `mineworld perceived` (P), a server with a joined client (J) and a resumed lockstep
  run (L2). The history legs are equal and unworded; a live fact is its history form plus its wording; the wordings of
  one fact and one offer are equal across paths. **M13** (`hearing.rs::record` reads as `FactReader::History`) is red at
  "L1: Alice's `shift-started` is worded"; **M6** (`server/src/runtime/delivery.rs` live learn as `History`) is red at
  "J and L2 word one fact alike". Logs: `_evidence/fact-rendering/{m13,m6,parity-run1}.log`.
- **N2 — done** (`b823d3e7f`, on the coordinator's ruling of 2026-12-22, which replaces §15.10's revert).
  `retrieve.LINE_BYTES` 160 → 320; the s28a oracle was re-captured (`tests/golden/SOURCE.md` has the dated reason).
  `test_fr1_bob.py::test_a_remembered_staff_notice_keeps_its_cap` is red at 160.
- **B4 — done, one test corrected.** The `visitor-in-flats` saves are re-recorded (`eec73c528`). The legacy-refusal
  fixtures: `pre-n2-market-town` still refuses on `sleep` / `sleep-interactions-configured`, its own reason (PASS).
  `pre-fe-save` did **not**: `announce_topic` (D-11) changes employment's configuration fact, employment is configured
  before `needs`, and the drift check names the first difference only, so the test failed naming `employment`. The
  fixture is an earlier build's own bytes and is not rewritten. The test is now two: the binary refuses the save as
  drift, leaving every row as it was, and names the difference that comes first now (`employment`, `announce_topic`);
  and `check_configuration` on the same real facts, with only employment's fact stated as this build states it, still
  refuses on `needs` / `needs-interactions-configured`. (Corrected in §15.12, N1: this shows that the `needs`
  configuration still differs, not that FE-a's change alone makes it differ.)
- **B2.** `a_broken_child_stops_the_run_by_name_and_the_save_resumes` (its `five` case) and
  `test_record_then_replay…` are pre-existing on `main`; #859 carries both fixes and is not merged. Not changed here;
  shown below.

**Re-Gate, pre-registration (written before the run).**

- **Claim (Gate-1 owned):** with the 320-byte line, a real model's prompt holds the remembered staff notice whole, cap
  included (**G-5**), and G-1 … G-4 (§15.7) still hold on the merged head.
- **Executable / command:** the release binary of the merged head; `evidence/fact-rendering/gate/run.sh
  fr1-gate-s201-n2 luna-regate.toml` — world, seed 201, one day, seats, decisions and cadence of session 2.
- **Budget:** one session, hard stop US$0.75 (`tokens_per_wall_day = 2 000 000`); projected about US$0.20; FR-1 has
  spent US$0.231 of US$1.00.
- **PASS:** `checks.py` G-5: at least one notice line, none cut, all whole (session 2 as control: 22 lines, 22 cut, 0
  whole); G-2 all six seats saw the notice and no label line; G-3 0 generic lines; G-4 0 unnamed. G-1 as §15.7:
  **INCONCLUSIVE** if Bob is not late, A-1's golden owning it. Mentions are reported, not judged.
- **Treatment:** N2 changes memory, not wordings, so `wordings.fingerprint` is expected unchanged from session 2.

**Re-Gate, result (2026-12-22): PASS on G-2 … G-5; G-1 INCONCLUSIVE as pre-registered.** Session `fr1-gate-s201-n2`,
status 0, 15 min wall, `build` `9a38bd8e6` (the binary was built at the merge, `e871196ec`; the commits between change
only this ledger, `checks.py` and `food_energy.rs`), `wordings` `50afd56e…ad4afe`, unchanged from session 2.

| Check | Result |
| --- | --- |
| G-1 | INCONCLUSIVE: 71 Bob consults, no deduction line; nobody was late, so no `late-for-shift` or `wage-deduction-due` fact exists. A-1's golden owns it. Unlike session 2, no live fine of anyone was observed |
| G-2 | PASS: all six LM seats saw the staff notice; 0 `Provision … in force` lines |
| G-3 | PASS: 0 generic FR-1 lines in 455 consults |
| G-4 | PASS: 21 `buy` attempts, 0 unnamed |
| G-5 | PASS: 21 notice lines, 21 whole, 0 cut: `… costs $0.05 for each started minute, at most $3.00 a shift.` |

- **Measured:** `mentions.sh` counts 16 of 249 utterances (Bob 7 of 34). Every one matches only on "fine" (the
  adjective: "doing fine", "otherwise fine"); none has any other word of RULE. **Rule mentions: 0**, as in the baseline
  and session 2. RULE's `fines?` cannot tell the noun from the adjective; it was fixed before the run and is not changed.
- 455 consults, 730 submits, 4 handbacks (session 2: 384, 866, 2), all from model answers that did not pass, none from
  the budget or the network.
- **Spend:** 931 335 input + 44 497 output tokens = **US$0.2397** (stop US$0.75). FR-1 in total: **US$0.4706** of
  US$1.00. The spend ledger (`mvp0/spend-ledger.md`) has both rows; the two sessions of 2026-12-14 had not been logged.
  This is FR-1's third session; §9.3 allowed two, and the coordinator authorized this one on 2026-12-22.

**Validation on the merged head** (`e871196ec`, `origin/main` @ `cc136fb04`; later commits as above). Logs:
`_evidence/fact-rendering/merged-e871196ec/`.

- Rust, one package per command, 0 failed: contracts 78, kernel 127, sdk 35, server 177, rule-controller 114,
  installed-systems 7 (the wording gate and fingerprint), employment 33, governance 14, economy 67, notices 31,
  consumption 53, item-transfer 13, needs 22, bodies 169. CLI: `worded_parity` 1 (run with `--ignored`; it is skipped
  by default), `begins_resume` 2, `market_settlement` 3, `perceived`, `notices`, `traits_mbti_only`, `food_energy`,
  `sleep_until` and `lockstep_run`'s default cases pass. Clippy `-D warnings` clean on the changed test.
- Python: SDK 180 (the lockstep frame goldens), cognition 1 086 passed and 5 skipped without the real binary. Ruff
  clean. Pyright: 1 error, `tests/test_needs_prompt.py:53`, a file identical on `main` (PS-1).
- Lockstep on the real binary: Rust 9 passed, 1 failed; Python with the release build 35 passed, 2 failed. **None of the
  three is FR-1's:**
  - `a_broken_child…` (`five`: 2 880 steps, 0 submits) and `test_record_then_replay…`: with #859's (`be9d89ea3`) four
    lockstep test files applied to this head, then reverted, `five` passes and `test_lockstep_run.py` passes 6 of 6.
    **B2 closed.**
  - `test_six_lm_people_live_two_normal_days…`: **red on `main` since #855**, which edited `daylife.py` while the test
    pins its frozen SHA-256; it stops before any behaviour is checked. No open PR is known to fix it. With `daylife.py`
    and `extract.py` at their frozen bytes (from `f68fe44c6`, outside the tree) the file passes 2 of 2 on this head, so
    the scripted normal life holds with FR-1's prompts. Re-pinning belongs to the pre-registration's owner.
- **Not run:** `market_town` (its 300-day case was stopped unfinished on a machine at load ~100: INCONCLUSIVE), the full
  real-binary Python suite, `slow` and `scale` cases, 2D and 3D clients on this head (T-1 passed at `eec73c528`).

**Lifecycle:** B1 to B4 and N2 are done. The next step is one more merge after #859 and #845 land, with the
`visitor-in-flats` saves and any moved golden re-recorded once. **READY FOR RED-TEAM RE-REVIEW — DO NOT MERGE.**

### 15.12 Red-team round 3 — B5, B6, B7, B3 and the merge of CC-d (2026-12-22, `_reviews/861-20261222.md`)

- **B7 — done** (`46bc46f97`, the coordinator's ruling). The two request types are in the types-only leaf crate
  `mineworld-employment-notice-requests`; D-10 above and `ARC-396` have the dated amendment. `ac1_composability` passes
  unedited, 17 of 17, and so does `check_emitted_vocabularies` (the installed-systems gate, with the same fingerprint).
- **B5 — done** (`10c7f18f2`). `LockstepSeat._take_in` learns from the step's observation before it absorbs the step's
  facts; a resumed run takes the same path. The *hosted* seat had the same fault in one window: a worded (live) fact
  that arrives before the first observation. It waits for that observation now; the backfill is unworded and does not
  wait. After the first observation the watcher has already learned from the newest one.
  - Tests: `test_worded_order.py` (both facts on the first lockstep step; the hosted order) and `test_worded_genesis.py`
    (real binary, the fine in force at genesis: "I was hired to work at The Daily Bean.", "… costs $0.05 for each started
    minute, at most $3.00 a shift."). *Mutants:* the old order is red in both files; the hosted seat without its wait is
    red. On the real binary the old order remembers "hired to work at somewhere" and "costs an amount".
  - The two first runs of `test_worded_genesis.py` timed out at 600 s and are no evidence: without `[budgets]` the
    default wall ceilings wait in lockstep. The test sets them out of reach, as `test_lockstep_run.py` does.
- **B6 — done** (`71d5000b8`). `worded_parity.rs` is formatted; `scripts/ci_layer.py` runs it with `--ignored` beside
  `lockstep_run`, and the impact selection finds it there (`ci_impact.py --self-test`: 102 cases).
- **N1 — done** (`71d5000b8`), and corrected in §15.11.
- **B3 — merged** `origin/main` @ `e2a54383c` (`bbcd3564e`). Conflicts in three files, both sides kept:
  - `lockstep.py`: `wording=result.wording` and `_moved_on.acted`.
    `test_a_lockstep_refusal_reaches_the_reask_in_the_packs_words_or_its_code[worded]` is red without the first.
  - `seat.py`: the refusal relay and the hold. A held reply the world refuses at last relays the wording, or the wire's
    code, never "rejected" (`test_a_held_reply_the_world_refuses_at_last_relays_why`).
  - `situation.py`: worded offers, `_units`, `speaking`, `talk_after`. A worded `talk` refused `busy` for a line in
    flight is still in `talk_after` (its own test; a mutant that skips worded offers is red).
- **Saves** (`f43149c4e`): `visitor-in-flats` re-recorded, because CC-d raised `conversation`'s version.

**Recorded, no change.**

- *M6.* The frozen M6 is "wording on the wire only, not in in-server Observations". What §15.11 calls M6 is another
  mutant: the server's live delivery left unworded. The frozen one has not been run.
- *B1(b).* No parity leg reads a rule seat's in-server Observation; `server/tests/wordings.rs` covers two server
  streams only.
- *M4* was run by the reviewer and killed. *M7* has not been run; no line of the rule controller reads `wording`.
- *Hosted genesis (D-14)* is stated as a limit in `ARC-396`: a hosted seat gets genesis as an unworded backfill, so it
  never reads in words a notice standing from the start, while a lockstep run that begins the world does. The
  experiments lane must not compare the two on such a rule.
- *Follow-up for the FR lane:* keep a memory's wording and references and read the names when the prompt is built. Until
  then a place not yet disclosed stays "somewhere" in that memory, and #847 cannot rely on this path to name one.
- *Gate.* No new paid run; spend is unchanged at US$0.4706. Every Gate result (§§15.7–15.11) is for heads before CC-d
  and before B5. The wording fingerprint is unchanged (`50afd56e…ad4afe`), but remembered genesis lines differ from
  what those sessions' prompts held.

**Then `main` moved** (#868, #869, two designs): merged as `c89543456`, no textual conflict. #869's issue times count a
person's posts only, as FR-1's board already keeps them, so a notice requested by an Organization adds none.

**Validation.** Logs: `_evidence/fact-rendering/merged-f43149c4e/`.

- On `f43149c4e` (the merge of CC-d and every change above), one package per command, 0 failed: `ac1_composability` 17,
  installed-systems 7, employment 33, notices 31, economy 67, conversation 50 (with `speaking.rs`), server 177 (with
  `wordings.rs`), contracts 78, sdk 35, rule-controller 114, kernel 127, governance 14; CLI `food_energy` 8 (`pre-fe-save`
  still refuses for its stated reasons), `notices` 8, `perceived` 4. `cargo fmt --check` clean.
- Python: `test_worded_order.py` 8 and `test_worded_genesis.py` 1 pass. `ruff check` clean. `ruff format --check` and pyright
  each name one file, `tests/test_needs_prompt.py`, identical on `main`. The CI scripts' self-tests pass.
- The local queue was stopped there on purpose: the lane rules of 2026-12-22 leave to GitHub CI, on the pushed head, what
  it already runs. The results on the pushed head, local and remote, are in the PR description, each failure named.

### 15.13 Round 4: the re-review's nits and `main` (2026-12-23)

The red team passed `704c1f346` with nits. **R1:** `main` @ `31d5ce1a8` (#859, #876) merged, no textual conflict;
`docs/decisions/INDEX.md` rebuilt with `check_decision_ids.py --write-index` in that merge. **N1:** `ARC-396`, Limits, now
says that a hosted seat learns names from the observation first only at its first observation. No code of FR-1 changed.
Results on the pushed head are in the PR description.

### 15.14 The merge of #845 (2026-12-24)

`main` @ `5b9cbc329` merged as `2360037ed`, rehearsed first on a scratch branch that the red team read (PASS).

- **Conflicts.** `lockstep.py`, `situation.py`, `seat.py`, `lockstep/mod.rs`, `run.rs`: RP-a's removals taken (the stride,
  the pacer, `_paused`); FR-1's `learn_from` before `absorb`, worded refusals and the live wording of a begun world kept.
  #879's reset at each take of the seat stays, so the wait for the first observation applies there again (`ARC-396`, Limits);
  `test_after_a_handback_a_worded_fact_waits_for_the_new_seats_first_observation` is red without the wait or the reset.
- **The gate** found `movement-configured` and `gait-declared` unworded. Both are always `SystemInternal`: declared internal.
  `movement` stays v5 with a new declaration, so a save written by `main` between #845 and this PR does not open afterwards.
- **Re-recorded:** the two `visitor-in-flats` saves (reason, build and hashes in their SOURCE.md). Other recordings compared on
  the rehearsal, unmoved: posture_life, decisions, lakeside, pre-n2-market-town, item names, layout, station furnishings, the
  reference pages, `s28a_renders.json`, `wordings.fingerprint` (so no new Gate; spend unchanged at US$0.4706).

**RED TEAM: PASS — merge is the coordinator's.** Results on the pushed head are in the PR description.
