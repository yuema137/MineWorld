# PR FR-1: every effect reaches the person in words, and every rule is stated (lateness fines, provisions, offers)

## DRAFT — not frozen

**Lifecycle:** DRAFT, ready for red-team and operator review. Nothing here authorizes implementation. Freezing needs
the operator's answers to §13 and a `DESIGN FROZEN` header written from them.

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

The implementer audits the exact construction sites (C1 step 1); the two files above are the audited entry points,
and `server/src/hosted.rs` / `server/src/protocol/delta.rs` are the known consumers.

### 4.4 The reader (cognition)

`cognition/lm-controller` gains one generic module, `memory/render/worded.py`, used **before** the plug-in registry:
a fact with a `wording` renders as its text with references substituted from the seat's `NameBook`, the observation's
`item-catalogue`, the disclosed `units`, and the clock. A fact without one renders as today. Offers render
`<n>. <wording>` when worded, else as today. The governance static line goes (§6.3).

Plug-ins whose packs now word their own facts are **deleted**, not kept beside the wording (`CLAUDE.md` §4 rule 12):
in FR-1 none of the fifteen are touched, because FR-1's packs (employment, governance, economy's money facts) have no
plug-in except economy's `sold`/`listed`/`price-set`/`withdrawn`, which FR-2 moves. Each later FR PR deletes the
plug-ins its packs replace; FR-5 deletes the registry (§11).

The Python SDK (`sdk/python/src/mineworld_sdk/wire/contract.py`) gains the `Wording` model, strict, matching the
contract's schema.

### 4.5 Principle 2 in the contract: a rule is named where it acts

- A fact a rule produced carries `rule` in its wording, and — where the payload is the owner's to version — the rule
  in its payload too: `wage-deduction-due` gains `rule: Option<ProvisionId>` (schema version 2; the condition of the
  parameter entry that supplied `per_late_minute`/`cap_per_shift`, read where `lateness.rs:97` computes the amount).
- A refusal a rule caused carries `rule` in its wording. FR-1 covers employment's `penalize` refusals (`lateness.rs:32,
  192`); FR-4 covers every pack once refusals are declared (§11).

---

## 5. Invariants

- **I-FR-1 (owner words).** A Wording is produced only by the pack that owns the fact, provides the offer, or issued
  the refusal. No cognition, client or kernel code composes domain text.
- **I-FR-2 (presentation only).** A Wording is never a fact, never in a payload, digest, save or resume comparison.
  Changing any wording changes no fact, no digest and no replay (pinned by a digest test, C1).
- **I-FR-3 (one Observation).** Every controller receives the same Observation for the same observer and revision,
  wordings included. The in-server rule controller and a joined LM seat are tested on one frozen world revision.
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

Recommended (Q-FR-4 option A): **the employer's notice on the `notices` board.**

- `notices` gains a request path any pack may use: a new notices-owned event type `notice-requested {topic, publisher:
  Organization, body: text-with-refs, until: provision-lifted | instant}` that another pack emits
  (`SystemDeclaration::emitting` of an event owned by another system, `emits_owned_by_others`, the pattern by which
  employment's `wage-due` is answered by economy, ARC-28). Notices validates the topic, accepts an **Organization**
  publisher for requested notices only, and publishes as today (`notice-published`). A requested notice stays on the
  board until its `until` condition (a standing rule), not for `valid_for`.
- `employment` emits `notice-requested` when it applies or lifts a provision (it already hears `provision-enacted`/
  `provision-repealed`, `provisions.rs`), on the topic the world names in employment's section (`announce: { topic:
  staff.rules }`), one notice per employer whose staff the conditional entries bind.
- Subscribers — the world's choice, e.g. `defaults.by_tag: { employee: [staff.rules] }` — get it in their inbox and see
  it on their board, which is how a working person learns a workplace rule. Memory keeps it (the existing
  `notice-published` renderer, replaced in FR-1 by notices' own wording).
- Governance's `provision-enacted` keeps its audience (public) and gains its wording: the town's announcement.

Without `notices` in a world, employment states `terms-posted` directly to each bound employee at their next arrival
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
- **A-2 (the rule is stated).** Every employee subscribed to `staff.rules` perceives one notice whose rendered text
  states grace, rate, cap and the provision, with numbers equal to the resolved parameters; an employee whose
  parameters differ (a scoped entry) reads their own numbers.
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
| Integration (Rust, `server`) | one world revision: in-server rule controller and a joined seat receive identical Observations with wordings (I-FR-3); wording change → same digest (I-FR-2); `notice-requested` → `notice-published` on the board until `provision-lifted` | — |
| Gate test (Rust, `systems/installed/tests/wordings.rs`) | I-FR-6 over every installed pack | — |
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
| M6 | Server attaches wordings on the wire path only, not to in-server Observations | I-FR-3 integration |
| M7 | Rule controller branches on wording presence | I-FR-4 golden decision sequence |
| M8 | `situation.py` keeps the `Provision … in force` line | A-3 golden |
| M9 | `buy` offer worded without the kind ref | A-4 golden |
| M10 | `worded.py` shows an unknown person's id instead of "someone" | Python unit |
| M11 | Requested notice expires at `valid_for` instead of `provision-lifted` | notices integration |
| M12 | `wage-deduction-due` v2 without `rule` | employment unit |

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
  - G-2: every LM seat's consults after the notice contain the notice text on the board or in memory; no prompt
    contains `Provision … in force`. **FAIL** otherwise.
  - G-3: zero `fallback` renders and zero entity ids in any prompt. **FAIL** otherwise.
  - G-4: every `buy` the LM seats attempt names an item in its offer line. **FAIL** otherwise.
- **Measured, reported, not pass/fail:** M-a rule mentions in LM utterances, before (Day 1 slice of the baseline) vs
  after, count and share; M-b mentions by the fined person; M-c `buy` attempts by kind. A person is free not to talk
  about a rule; FR's claim is that they *can*, so a behavioural threshold would push the design toward prompting
  people to talk (I-FR-8). If M-a stays 0 with G-1…G-4 passing, the ledger records it and the coordinator decides.
- **INCONCLUSIVE** if Bob is not late in the run (the lateness is endogenous). Then the scripted deterministic world
  of C4 owns A-1 and the live run reports M-a/M-c only.

## 10. Commit plan (FR-1)

Each commit tracks implementation, validation and review separately. Paths were audited on base `634db98df`; the
implementer re-audits each seam before editing.

### C1 — `Wording` in the contract and the perception seam

1. **Goal.** A pack can word a fact, offer or refusal for one observer, and every controller receives it in the same
   Observation. Nothing is worded yet.
2. **Scope.** `contracts/src/observation.rs` (`Wording`, optional field on `PerceivedEvent`, `Affordance`),
   `contracts/src/action.rs` (refusal wording), `sdk/rust/src/pack.rs` (`word_fact`, `word_offer`, `word_refusal`,
   default `None`), `server/src/perception.rs`, `server/src/protocol/fact.rs` (`wire_fact` takes the observer),
   `server/src/hosted.rs` consumers, `server/PROTOCOL.md` §5.2, `docs/CORE_CONCEPTS.md` §15.1, `sdk/python/.../wire/
   contract.py`, a new `docs/decisions/ARC-<next>.md`. Non-goals: no pack words anything; kernel untouched.
3. **Implementation.**
   - [ ] Audit every `PerceivedEvent`/`Affordance`/outcome construction site in `server/` and `tools/cli`.
   - [ ] `Wording`, its refs and limits in `contracts`; serde skip when absent.
   - [ ] `SystemPack` methods; a registry from the composition built where `provider_in` is.
   - [ ] Attach in the perception seam; `wire_fact(fact, observer, …)`.
   - [ ] Python `Wording` model.
   - [ ] CORE_CONCEPTS, PROTOCOL, ARC record (presentation-only, ARC-129 rules extended).
4. **Validation.** Unit: serde round-trip, absent → base bytes; limits refused. Integration: a test pack that words one
   fact — in-server and joined Observations identical; digest unchanged when the wording text changes (I-FR-2, M4, M6).
5. **Acceptance.** Base goldens byte-identical (no pack words yet); the two integration tests green.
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
   each emitted kind is internal, worded (a sample payload from the pack's own test fixture, worded for an observer in
   its audience, returns `Some`), or pending; pending must equal the frozen list minus worded kinds.
4. **Validation.** M1, M2; the kernel refuses an internal kind emitted publicly (unit).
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
   prompt.py` (offer line). A frozen observation of Bob at Day 1 13:40 captured from the session's save into
   `cognition/lm-controller/tests/fixtures/` (production-shaped, wordings added by hand per §6.1).
3. **Implementation.** [ ] `worded.py` · [ ] render order · [ ] offers · [ ] fixtures.
4. **Validation.** Python unit (M10); absent-pack goldens byte-identical (I-FR-9).
5. **Acceptance.** A worded fact never reaches `generic`; an unworded one renders exactly as on base.
6. **Failure cases.** A ref the reader cannot resolve → its generic label, counted as `fallback`.
7. **Commands.** `uv run --locked pytest cognition/lm-controller/tests -q -k "worded or render or offer"`.
8. **Boundary.** No pack change.

- [ ] Implementation · [ ] Validation · [ ] Review (memory importance of worded facts: unchanged from the renderer
  that applied before; record any change)

### C4 — Employment, governance and economy's money facts word themselves (the fine path)

1. **Goal.** E-2/E-4 fixed: the fine, the deduction, the transfer, the wage and the ballot/enactment are stated.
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
2. **Scope.** `systems/notices/src/` (`notice-requested`, Organization publisher for requested notices, `until`
   condition, wording of its own facts — deleting `memory/render/notices.py`), `systems/employment/src/provisions.rs`
   (emit on apply/lift; `announce` in the section; `terms-posted` fallback), `controller/situation.py::_governance`
   (provision lines removed), `docs/reference/` regenerated, `worlds/market-town` and the `mt-jobs-resp` evidence
   world (`staff.rules` topic, subscriptions by tag), ARC-115/ARC-380 notes.
3. **Implementation.** [ ] notices request path · [ ] employment emission · [ ] fallback · [ ] remove label · [ ] world data.
4. **Validation.** A-2 (incl. scoped entry, M5), A-3 (M8), M11.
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

## 12. Decisions (proposed)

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

## 14. Execution contract (draft; to be filled at freeze)

```text
PROJECT / PR:
  research-use — PR FR-1 "worded facts: the fine path, provision text, offers (G-28)"

PRIMARY DESIGN DOC:
  .structured-coding/plans/research-use/pr-fr-worded-facts.md (this file)

RELATED / BINDING DOCS:
  CLAUDE.md; docs/CORE_CONCEPTS.md §§11, 12.1, 15; docs/ENGINEERING_RULES.md; docs/ENGINEERING_STANDARDS.md;
  docs/decisions/ARC-129.md, ARC-380.md, ARC-115.md; pr-gov-a-provisions.md; pr-lm-daily-life.md;
  mvp0/step-17-cognition.md §§3.8.2, 3.16.3; mvp0/pr-s10-p4-memory.md D-P4-6

IMPLEMENTATION BASE:
  origin/main after this design PR and LDL's implementation PR have merged (Q-FR-9). Exact commit in the handoff.
  Branch impl/fr-1-worded-facts; worktree /Users/yuema137/mineworld-worktrees/impl-fr-1 (never /tmp).

APPROVED SCOPE:
  contracts (Wording), sdk/rust pack.rs, sdk/python wire, server perception/protocol/hosted, kernel declaration check
  (C2 only), systems/{employment,governance,economy,notices,consumption,inventory,item-transfer}, systems/installed
  tests, cognition/lm-controller render/situation/prompt and tests, worlds/market-town data, docs/reference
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
  - implementation + local validation:  authorized only after DESIGN FROZEN       source: operator freeze (pending)
  - semantic commits:                   authorized                                source: CLAUDE.md §3.1
  - branch push / PR create / update:   authorized, never force                   source: operator grant 2026-11-27
  - CI repair to review readiness:      authorized                                source: operator grant 2026-11-27
  - merge:                              explicit operator authorization only

POST-MERGE SYNCHRONIZATION OWNER:
  implementation session: this file's merge identity and evidence; primary coordinator: research-use overall.md and
  the detail of FR-2.

STOP CONDITION:
  C1–C6 done + mutants M1–M12 recorded red + Gate 1 PASS (or INCONCLUSIVE handled per §9.3) + PR open + CI green on
  the exact head (impact-selected; never `milestone`) → READY FOR OPERATOR REVIEW — DO NOT MERGE

PAUSE (stop and report):
  any change to I-FR-*, to the contract shape of Wording beyond §4.1, to a pack outside scope; spend about to exceed
  US$1.00; G-1…G-4 FAIL after diagnosis

MERGE AUTHORITY:  NEVER merge without explicit operator approval.
```

## 15. Ledger (live; empty until implementation)
