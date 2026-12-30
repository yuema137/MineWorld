# PR MC-2: `drive` replies, starts, leaves and stays silent from its bands, and speaks from its own memory

## DESIGN FROZEN

**Approved by / evidence:** the operator, 2026-12-14, relayed by the coordinator: "全部照建议，审过即定稿". Q-MC2-1 …
Q-MC2-3 answered as recommended (§9). The red team passed r1 (head `9f90db4c8`) PASS-WITH-NITS
(`/Users/yuema137/mineworld-worktrees/_reviews/865-20261214.md`): novelty, the `said` record and the deferral of own
experience were found correct. MT-2's r2 folds (no remote stock in any walk filter, red team C1; the P5 audit including
`talk`, N1) apply to the policies this PR adds.
**Frozen scope:** §§0–10. Progress, evidence and bounded discoveries (§11) stay writable.
**Lifecycle:** `DESIGN FROZEN` r2 (2026-12-14). Implementation needs a fresh session, the filled execution contract
(§8) and MT-2, MC-1, FR-1 and CC-d on `main`.
**Step:** [`mt-conversation.md`](mt-conversation.md) (AGREED DIRECTION r2), PR MC-2 (§9); binding sections §5 (the
decision from bands), §6 (content from own memory; novelty as Grice's quantity), §8.1 (the handback fallback), §10
(T-C3 … T-C5 and their mutants), §12 (Q-MC-2, Q-MC-4, Q-MC-6, Q-MC-7 ruled as recommended).
**Sibling designs:** [`pr-mt2-drive-occasions.md`](pr-mt2-drive-occasions.md) (the `drive` model and occasions this PR
extends), [`pr-mc1-conversation-world.md`](pr-mc1-conversation-world.md) (the facts this PR's people perceive).
**Audit base:** `origin/main @ 92ea967a3`, 2026-12-14. Worktree `/Users/yuema137/mineworld-worktrees/design-mt2`,
branch `docs/pr-design-mt2-mc`.
**Binding:** `CLAUDE.md` §4; `ENGINEERING_RULES.md` §23 (E-4, E-5, E-6, E-8, E-9); `ARC-390`, `ARC-393` (CC-d), FR-1's
Wording ARC, MT-2's occasions ARC.

---

## 0. Dependencies

| Dependency | State 2026-12-14 | Why |
| --- | --- | --- |
| **MT-2** | design (`pr-mt2-drive-occasions.md`) | the `drive` model, its decision view `V`, the occasion channel, exact cadence invariance |
| **MC-1** | design | `unanswered` and `departed` facts and their regard/balance entries (the consequences of `drive`'s silences and walk-outs) |
| **FR-1** #861 | open, in review | owners' Wordings: the text of a felt word and of a place, and the sentence frames' route; the fallback content of LM seats |
| **CC-d** #862 | open, in review | `talk` is unavailable while a floor is held (P4 of MT-2: `drive` never submits a refused line); the reply instant is the line's `until` |
| MC-0 #855 | merged | the fallback journal and `controller` column used when `drive` becomes the LM handback fallback |
| RP-a, LT-e | via MT-2 | as MT-2 |

## 1. Audit (repository truth at `92ea967a3`)

| ID | Finding | Evidence | Consequence |
| --- | --- | --- | --- |
| F-MC2-1 | An in-process Observation carries **no events** (`systems/presence/src/observe.rs` l.14, l.28–37: "`Observation::with_events` exists and this function leaves it empty") | `drive` cannot read "a fact in the Person's own stream" from its Observation. The stage plan's **own experience** candidate kind (depth 1: "I was fined this morning") has no source for a stateless in-process model. It needs a world-side, holder-only memory of one's own facts (the Q-EM-10 memory direction). MC-2 ships the other four kinds and defers this one (Q-MC2-1) |
| F-MC2-2 | `ConversationHistory` is what a Person **heard** (≤ 32 lines, `REMEMBERED_AT_MOST`), on the listener only; "whom have I spoken to … is answered from the event log" | `systems/conversation/src/component.rs` l.21, l.63–110 | Novelty needs "what I already told this hearer". MC-2 adds a holder-only `said` record (what I said, to whom, when; same bound and forgetting) as a projection of `spoke` (D-MC2-4) |
| F-MC2-3 | History disclosure drops lines older than `forget_after_days` **at the read's instant** | `conversation/src/system.rs` l.406–435 (`forget_older_than(before(world.at(), kept))`) | A time-driven change of `V`: `conversation`'s occasion provider (MT-2 D-MT2-4) must also publish the next forgetting instant (MT-2 P3), or `drive`'s content view would change between occasions |
| F-MC2-4 | `rule`'s reply is the echo (`cognition/rule-controller/src/act.rs` l.119–150 `reply_to`: "I remember you. You said "{mine}" …") | — | untouched (`legacy`, Q-MC-3); excluded from mixed arms |
| F-MC2-5 | The LM seat's fallback after a handback is today's `rule` | `tools/cli/src/run/schedule.rs` l.159–197 (handback runs the seat's in-process model at the same instant); `pr-mc0-fallback-tagging.md` | Q-MC-4 (ruled): it becomes `drive`; every act is journaled `driver: fallback` (MC-0) |
| F-MC2-6 | `talk`'s payload is `{ utterance }` (≤ 480 bytes) | `conversation/src/action.rs` l.30–47 | MC-2 adds an optional `about` (a topic id from the world vocabulary, Q-MC-6); `talk` schema bump with default `None` |

## 2. Goal

### 2.1 Outcome

1. **Reply, start, leave and ignore** are ordinary `drive` choices among offered acts, from bands (MT-2's choice rule)
   plus considerations of the other Person read as **bands** (regard, familiarity, accessibility, interest; mood once
   AF-1 exists). No reply rate, no forced answer: ignoring is the outcome whenever the bid loses.
2. **Content** is chosen from candidates the speaker holds (felt states, place and moment, hearsay, questions), by
   depth allowed by familiarity, interest and **novelty for this hearer** (not a fact the hearer is known to have
   perceived). Every proposition in a `drive` line is a perceived fact of the speaker's.
3. `drive` becomes the **handback fallback** of LM seats; its acts are tagged as fallback inputs.
4. Cadence invariance (MT-2 I-MT2-4) still holds with conversation: byte-identical fact logs at lattice 60/300/900/off.

### 2.2 Integration checkpoint (real binary)

`cognition/drive/tests/worlds/pair-talk/`: Ivy (`ei −0.8`) and Ed (`+0.8`), acquainted, a café, homes; Cal, a stranger,
in the café; all `drive`. 3 days, seeds 1–2:

```text
→ Ed starts conversations with Ivy more often than with Cal (partner band), Ivy leaves first (solitude) with a
  farewell when offered, or walks home when famished and the food is elsewhere (departed, MC-1 consequences)
→ a line to Ivy while her company band is below act_from goes unanswered (MC-1 unanswered; Ed's regard −10; Ed's balance +100)
→ no drive line contains a ≥ 12-character substring of a line its addressee said (measured: expected 0)
→ every drive line traces to a candidate whose source is in the speaker's own Observation (provenance log)
→ fact logs byte-identical at lattice off / 60 / 300 / 900; zero refused drive requests
```

### 2.3 In scope

| Path | Change |
| --- | --- |
| `cognition/drive/src/{talk.rs, partner.rs, content/{mod, candidates, novelty, frames}.rs}` | the conversation policy and the content chooser |
| `cognition/drive/src/parameters.rs` | `partner`, `responsiveness`, `accessible`, `interest`, `modulators`, `content` sections |
| `cognition/drive/frames/{en,zh_Hans}.yaml` | the declared sentence frames per candidate kind (interface, ARC-129 route) |
| `systems/conversation/src/{component.rs, system.rs, action.rs, event.rs}` | the `said` record (projection of `spoke`, holder-only, bounded, forgetting); `talk.about` optional; `next_forget` in conversation's occasion provider |
| `cognition/installed`, `tools/cli/src/lockstep/`, `server` fallback wiring | `drive` as the handback fallback (configurable; default `drive`) |
| docs | MODULE_SPEC (`drive` conversation parameters; `said` record; `talk.about`); the `drive` reference page; ARC amendment |

### 2.4 Non-goals

- The own-experience candidate kind (F-MC2-1; Q-MC2-1).
- LM prompt changes and the `about` key in the LM decision schema (MC-3).
- Guard removal and the re-measure (MC-4).
- `motivated` under `utility` (MT-3).
- Group conversations (G-MC-4).

### 2.5 Invariants

- **I-MC2-1 (no echo by mechanism).** No candidate is built from a line the hearer said; T-C4's substring share is a
  measure, not the mechanism.
- **I-MC2-2 (provenance).** Every `drive` line's content candidate cites its source record in the speaker's
  Observation (felt entry, place record, a `heard` entry by a third person, the partner's disclosed activity).
- **I-MC2-3 (cadence).** MT-2's I-MT2-4 with conversation: every input is a band or a discrete disclosure; history
  forgetting is published (F-MC2-3).
- **I-MC2-4 (no refusal).** `drive` talks only when `talk` is offered available (CC-d's floor).
- **I-MC2-5 (legacy unchanged).** `rule` bytes and goldens unchanged by this PR. *`ARC-423` replaced the echo of `rule` and
  `motivated` on 2026-12-29; the baseline is `rule` as it stands on this PR's base. Note 2026-12-29 (operator, item 51, #888): a second exception is
  [`pr-line-while-busy.md`](pr-line-while-busy.md): a line stays answerable while it is the last one of a running conversation, its yes or no is
  drawn once, and a person is also asked when their own line ends.*
- **I-MC2-6 (fallback tagged).** Every fallback request is journaled with `driver: fallback` and its cause.

## 3. Design

### D-MC2-1 · The decision (data; stage plan §5.1)

```yaml
models:
  drive:
    parameters:
      choice:
        serves:
          company:  [talk, accept-invitation, join-group-activity, invite, { walk-to: { tags: [cafe, park], people: present } }]
          solitude: [end-conversation, leave-group-activity, { walk-to: { home: own } }]
      partner:          { regard_bands: [-300, 0, 300], familiarity_bands: [100, 400] }
      responsiveness:   { answer_bonus_bands: { familiarity: [0, 0, 1], regard: [-1, 0, 0, 1] } }   # authored sizes
      accessible:       { engaged_in: [conversation, group-activity, eating, shift], approach_penalty_bands: 1 }
      interest:         { bonus_bands: 1 }      # 0 without a binding (G-MC-1)
      modulators:       { mood: { cheerful: 1, low: -1 }, stress: { stressed: 0 } }   # active only where AF-1 discloses
      content:          { depth_by_familiarity: [0, 1, 2] }
```

- **Reply.** A line addressed to me that I have not answered (my `heard` entries after my last `said` to that speaker,
  in the open conversation) is a bid. Its candidate band = `company`'s band + responsiveness bonus for this partner
  (Clark & Mills 1979) + interest bonus if its `about` interests me + mood modulator. It competes with every other
  motive under MT-2's rule (`act_from`, `precedence`, `keep_margin_bands`). If it loses, I do not answer.
- **Start.** `company` at or above `act_from` and `talk` offered toward people present: partner = highest partner
  band (regard, then familiarity), skipping inaccessible people unless the margin covers `approach_penalty_bands`;
  ties by MT-2's time-free hash of `(seed, person, partner)`.
- **Turn-taking from the view.** I start or continue only when the last line between us is not mine (my own line is
  the latest `said` to them and no `heard` from them follows it): waiting for an answer is a fact of `V`, not a rule
  about speaking. With nothing novel to say (D-MC2-3), `talk` is not a candidate.
- **Leave.** When `solitude` or another motive out-bands the engaged conversation by the margin: the first offered act
  serving it, `end-conversation` (farewell) before walking; walking away is a walk-out (MC-1 consequences).
- **Length and frequency** follow from the two balances and competing motives (Mastroianni et al. 2021).

> **Amendment, 2026-12-29 (operator, item 45b; #1134).** The bid of a line said to me also wins while I am content, if no
> other motive is at or past its `act_from`, my wish for company is at least `choice.takes_company_from` (default: just above
> its middle), and my regard for the speaker is not in the lowest of `partner.regard_bands`. `keep_margin_bands` does not
> hold an answer back: it belongs to the conversation I am in. Who starts a talk does not change. Reasons, limits and tests:
> [`pr-accepts-company.md`](pr-accepts-company.md) §9. The `cafe` and `park` in the list above are the bundled default of a
> list that every world writes itself; no rule names them.

### D-MC2-2 · Content candidates (stage plan §6.1, without own experience)

| Kind | Source in the speaker's Observation | Depth | Novel for this hearer unless |
| --- | --- | --- | --- |
| felt | own `felt` entries (`needs`, `motivation`, `affect`) | 0 | I already said this word to this hearer while it holds (my `said` record) |
| place and moment | own place record (tags, activity under way, people present count) | 0 | already said to this hearer in this conversation |
| hearsay | a `heard` entry whose speaker is neither me nor this hearer | 2 | the hearer was its speaker's addressee (the `heard` entry names me as listener only; the hearer is known to have perceived it when the same line's speaker told it to them in my presence — not knowable today, so: only the hearer's own lines and my lines to the hearer count, G-MC2-2) or I already passed it to this hearer |
| question | the partner's disclosed engaged activity or place | 0–1 | I already asked this hearer this question (my `said` record) |

- Depth allowed by the familiarity band: 0 → depth 0; 1 → ≤ 1; 2 → ≤ 2.
- **Choice:** the candidate with the highest `(allowed) × interest band × novel`, ties by the time-free hash of
  `(seed, person, candidate key)`. Candidate keys are stable (felt state id and word, place id, the `heard` entry's
  `spoke` id, question kind and target).
- **No candidate built from the hearer's lines.** The hearer's own lines are never candidates (they fail novelty by
  construction: the hearer perceived them).
- **`about`.** A `drive` line's `about` is its candidate's topic: the felt state id, the place's tag, or the `heard`
  line's `about`.

### D-MC2-3 · Rendering

A declared frame per kind and locale renders the candidate with owners' words (FR-1 Wordings, `felt` labels):
`felt: "I'm {word}."`, `place: "{activity} here at {place}."`, `hearsay: "{speaker} told me: {quoted ≤ 120 bytes}."`,
`question: "Are you {activity}?"`. The frames are interface (how a Person without language voices a chosen content),
listed in data, not content. The rendered text fits `Utterance`'s 480 bytes by construction (a frame-length test).

### D-MC2-4 · `conversation`: the `said` record and the forgetting instant

- `SaidLately { said: Vec<Said { to: PersonId, at: WorldTime, utterance: Utterance, about: Option<TopicId> }> }`:
  a projection of `spoke` on the speaker, written only in `conversation`'s `react`, bounded by `remembered`, forgotten
  by `forget_after_days`, disclosed to the holder only, as `ConversationHistory` is. No fact changes.
- `conversation`'s occasion provider returns the earliest of the floor's end (MT-2) and the next instant a `heard` or
  `said` entry is forgotten (F-MC2-3).

### D-MC2-5 · The handback fallback becomes `drive`

The fallback model of an LM seat is configurable in the decision list (`fallback: drive`, default `drive`; `rule`
selectable for comparison with experiments-1). Every request it submits is journaled `driver: fallback` with its cause
(MC-0). Reports keep fallback acts as inputs of the LM arm (E-6).

## 4. Tests

| ID | Where | What it proves |
| --- | --- | --- |
| T-1 | `cognition/drive/tests/talk_choice.rs` | reply/start/leave/ignore semantics on constructed Observations: a bid answered only when its band wins; responsiveness and accessibility bonuses as declared; turn-taking from `V`; nothing to say → no `talk` |
| T-2 | `cognition/drive/tests/pair_talk.rs` (real binary) | **T-C3**: Ivy leaves before Ed; Ed starts more conversations with familiar Ivy than with Cal; the per-person conversation intervals equal the reference generator's closed form (`tests/reference/talk_interval.py`) to the second; grep: no rate literal in `cognition/drive` |
| T-3 | same runs | **T-C4**: the share of `drive` lines with a ≥ 12-character substring of the addressee's lines, measured and reported (expected 0); provenance: every line's candidate key resolves to a record in the speaker's Observation at its instant; depth ≤ allowed by familiarity |
| T-4 | same runs, lattice off / 60 / 300 / 900 | **T-C5**: byte-identical fact logs; zero refused `drive` requests |
| T-5 | `systems/conversation/tests/said.rs` | `said` is a projection (rebuilt from the log equals the live one), holder-only, bounded, forgotten; `talk.about` round-trips; old `talk` payloads decode with `about: None` |
| T-6 | `systems/conversation/tests/occasion.rs` (extended) | the forgetting instant: no `heard`/`said` disclosure changes before it |
| T-7 | `tools/cli/tests/fallback_drive.rs` | an LM seat's handback runs `drive`; every request journaled `driver: fallback` with its cause; `fallback: rule` reproduces today's journal |
| T-8 | goldens | `rule` worlds unchanged (I-MC2-5) |

### 4.1 Mutants

| ID | Mutation | Caught by |
| --- | --- | --- |
| M-1 | the addressee's lines admitted as candidates (novelty ignores what the hearer perceived) | T-3 (substring share rises) |
| M-2 | a reply forced when `company` is below `act_from` | T-1, T-2 |
| M-3 | content chosen by a hash keyed on the instant | T-4 |
| M-4 | forgetting not published | T-6, T-4 |
| M-5 | `drive` talks while the floor is held | T-4 (refusals > 0) |
| M-6 | a fallback request untagged | T-7 |
| M-7 | depth not limited by familiarity (hearsay to a stranger) | T-3 |

## 5. Acceptance

- **AC-MC2-1** §2.2 on the real binary; evidence under `evidence/mc-2/`.
- **AC-MC2-2** T-1 … T-8 pass locally and on CI on the exact head; mutants caught.
- **AC-MC2-3** T-C4's measured substring share and the provenance check are reported in the PR.
- **AC-MC2-4** MC-4's re-measure is not part of this PR (no LM spend here).

## 6. Test ownership and CI impact

Unit: T-1, T-5, T-6. Real binary: T-2, T-3, T-4, T-7, T-8. Gate 1: none (MC-4 measures LM partners). CI: `cognition/drive`,
`systems/conversation` (broad: every world), `tools/cli` lockstep tests.

## 7. Commit plan

### C1 `feat(conversation): what I said is remembered; talk may say what it is about; forgetting is published`

- [ ] `SaidLately` projection and disclosure; [ ] `talk.about` (schema bump, default); [ ] provider's forgetting instant.
- **Validation.** [ ] T-5, T-6; M-4. **Review.** [ ] projection written only in `react`; holder-only; sizes.

### C2 `feat(drive): reply, start, leave and silence from bands; partner, responsiveness, accessibility, interest`

- [ ] parameters and refusals; [ ] `talk.rs`, `partner.rs`; [ ] T-1.
- **Validation.** [ ] T-1; M-2. **Review.** [ ] bands only; no rate.

### C3 `feat(drive): content from own memory, novelty for the hearer, frames`

- [ ] candidates, novelty, frames (`en`, `zh_Hans`); [ ] provenance log in the test support.
- **Validation.** [ ] T-2, T-3, T-4; M-1, M-3, M-5, M-7. **Review.** [ ] no proposition not perceived by the speaker.

### C4 `feat(cli,server): drive as the LM handback fallback, tagged`

- [ ] fallback configuration and default; [ ] journaling.
- **Validation.** [ ] T-7, T-8; M-6. **Review.** [ ] E-6 reporting of fallback acts.

## 8. Execution contract

- **Base:** `origin/main` with MT-2, MC-1, FR-1 and CC-d merged.
- **Owner:** one session, one worktree under `/Users/yuema137/mineworld-worktrees/`, branch `impl/mc2-drive-conversation`.
- **Validation:** package-scoped tests and the real-binary runs; CI by impact selection; no local full-workspace run.
- **Spending:** none.
- **Stop and return to the operator if:** cadence invariance fails because a conversation disclosure changes with time
  and cannot be published; a candidate kind needs a source outside the speaker's Observation; `rule` bytes move.

## 9. Operator questions

**Ruled 2026-12-14: every question as recommended** ("全部照建议，审过即定稿", relayed by the coordinator).

| Q | Question | Recommendation |
| --- | --- | --- |
| Q-MC2-1 | Ship MC-2 with four candidate kinds (felt, place and moment, hearsay, questions) and defer "own experience" until a world-side, holder-only memory of one's own facts exists (in-process Observations carry no events, F-MC2-1)? | **Yes.** Building that memory is the Q-EM-10 memory direction and a pack of its own; a per-consult event window inside the Observation would break cadence invariance |
| Q-MC2-2 | Add a holder-only `said` record to `conversation` (what I told whom), a projection of `spoke`, so that novelty can see what the hearer already heard from me? | **Yes.** It is the minimum memory novelty needs; no fact changes |
| Q-MC2-3 | Keep `fallback: rule` selectable beside the new default `drive`, for comparisons with experiments-1? | **Yes** (N3 comparability) |

## 10. Gaps

| ID | Gap | Placement |
| --- | --- | --- |
| G-MC2-1 | No own-experience content | Q-MC2-1 |
| G-MC2-2 | Novelty knows only what was said between the two of them; what the hearer witnessed elsewhere is not knowable from the Observation | with the memory pack |
| G-MC2-3 | Interest is 0 without a binding (G-MC-1) | worlds bind MatrAIx `interests_*` or their own |

## 11. Ledger (live)

Not started.

| Commit | Implementation | Validation | Review | Evidence |
| --- | --- | --- | --- | --- |
| C1 | [ ] | [ ] | [ ] | |
| C2 | [ ] | [ ] | [ ] | |
| C3 | [ ] | [ ] | [ ] | |
| C4 | [ ] | [ ] | [ ] | |
