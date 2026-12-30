# Motivation stage MT-2c: conversation emerges from motivation (stage plan)

**Lifecycle:** `AGREED DIRECTION (operator 2026-12-13)`, r2. The operator answered Q-MC-1 … Q-MC-9 as recommended
("全部照建议，审过即定稿", relayed by the coordinator; §12). The red team passed r1 (head `650106c9d`) PASS-WITH-NITS
(`/Users/yuema137/mineworld-worktrees/_reviews/853-20261213.md`); C1–C3, N1–N5, the authored-magnitude labels and the
three added mutants are folded in (r2; §13). This is a stage plan inside [`motivation.md`](motivation.md) (AGREED
DIRECTION r2). It authorizes no code. Each of its PRs (§9) needs its own PR design and `DESIGN FROZEN` approval.
MC-0 may start at once (Q-MC-9).
**Audit base:** `origin/main @ 2048b47de` (#849 merged). Worktree `/Users/yuema137/mineworld-worktrees/design-motivation`,
branch `docs/plan-mt-conversation`.
**Operator direction (2026-12-13, relayed by the coordinator), verbatim:**

> "'你的回答必须接住对方的话'这个还是属于从外面打补丁，真实世界的人不是这样work的，人甚至不想跟对方说话的时候可以不说啊，你还是得好好想想这些怎么从底层机制涌现，而不是靠提示词和生硬的规则打补丁"
>
> ("'Your answer must take up what the other person said' is still a patch from outside. Real people don't work
> like that: when they don't even want to talk to someone, they can just not talk. Think hard about how this
> emerges from the underlying mechanisms, instead of patching it with prompts and rigid rules.")

**Evidence:** `/Users/yuema137/mineworld-worktrees/_evidence/exp-today/diagnosis-mixed-loops.md` (EXPLORATORY,
2026-12-13). Mixed worlds (6 LM + rule seats) loop at 0.135 and 0.119 overall, and 0.129 and 0.121 on model lines
alone, against a gate of 0.10. All 80 model-written repeats to rule partners follow a rule **echo**: the rule seat's
only reply, `cognition/rule-controller/src/act.rs` `reply_to` (l. 119–150), hands the hearer's own line back ("I
remember you. You said "{mine}". …"). Prompt line **L-17** (`prompt.py` l. 264–266: "your answer must take it up …
mention what they told you there") then makes the LM restate its own words.
**Binding:** `ENGINEERING_RULES.md` §23 (E-1 … E-9, E-4 as amended on #849); `motivation.md` §§3–6; audit
`audit-emergence.md` L-9, L-10, L-12, L-17 … L-19, R-2, R-3, §7.2, §7.4, Q-EM-4 … Q-EM-6, Q-EM-11;
`pr-conversation-closings.md` (CC-a farewell and parting, CC-b guards, CC-c nesting); `pr-cc-d-speaking-time.md`
(frozen); `pr-fr-worded-facts.md` (frozen: `Wording`).

---

## 1. What the direction means, stated as requirements

| ID | Requirement |
| --- | --- |
| R-C1 | Whether a Person **replies**, **starts** a conversation, **leaves** one, or **ignores** someone follows from their own states, compared by their Controller's declared choice rule. No prompt line and no hard rule decides it. The states are the social balance (company / solitude), regard and familiarity toward the other, mood and stress, their current activity and busyness, and their interest in the topic |
| R-C2 | **Silence and walking away are first-class choices.** They are the same kind of choice as replying, with no penalty imposed by a Controller |
| R-C3 | Their consequences are **natural and perceivable** and come from world rules owned by packs. The speaker perceives that they went unanswered or were walked away from. Regard may change by `relationships`' own declared rules. The ignored Person's own motives may respond (§4) |
| R-C4 | **What a Person says** draws on their own memory and motives: what they perceived, what they feel, what they were told by others, and what interests them. It never comes from a fixed echo of the hearer's words |
| R-C5 | Every **imperative prompt line** is removed; the prompt describes and does not instruct (E-5) |
| R-C6 | The rule baseline's **echo and its reply rate** are replaced in `drive` (MT-2's needs-comparing model). The dice `rule` stays only as the `legacy` baseline and is labelled in every research arm |
| R-C7 | **CC-b's guards** (G4, G5, the G2 advice line, the length backstop) are removed once this lands, after a mixed-world re-measure |
| R-C8 | **Every decision a rule handback makes for an LM seat is tagged** with its cause, so no finding counts it as the model's |
| R-C9 | **Acceptance:** the mixed-world loop share on **model lines** is ≤ 0.10, **measured** with no guard acting, never enforced by one |

## 2. Audit (repository truth at `2048b47de`)

### 2.1 Where conversation behaviour is decided today

| ID | Mechanism | Evidence | Class (§23.2) | Disposition here |
| --- | --- | --- | --- | --- |
| A-1 | `rule` answers 75 % of in-window lines | `RC/paced.rs:105, 455` (`ANSWERS`; audit R-2) | M policy, hard-coded outcome (form 5) | `drive`: reply follows from states (§5); `legacy` keeps it, labelled |
| A-2 | `rule`'s reply **content** is the echo of the hearer's own line plus a second-hand quote | `RC/act.rs:119-150` `reply_to` | M policy; the generator of the loop (diagnosis D1) | `drive` speaks from its own memory (§6). `legacy` keeps the echo, labelled, and is excluded from mixed arms (Q-MC-3) |
| A-3 | `rule` greets from six stock strings | `RC/act.rs:33-40` `GREETINGS` | interface (a rule has no language; audit R-15) | `drive` opens with content (§6.2); `legacy` unchanged |
| A-4 | `motivated` reply: scored yes/no with `reply_floor = 250` | `MO/model.rs` `reply`; audit V-5 | form 5 | MT-3 `utility` over the same states as `drive` |
| A-5 | LM: "If WHAT I REMEMBER begins with what you and that person said … your answer **must** take it up …" | `LM/controller/prompt.py:264-266`; audit L-17 | patch, form 4 | removed (§7) |
| A-6 | LM: "When you answer someone, answer as yourself, using what you remember of them, and quote the memories you used." | `prompt.py:262-263` | patch, form 4 (instructs what an answer uses) | removed; the recall format stays as interface (§7) |
| A-7 | LM: "Conversations end; you need not reply to every line." | `prompt.py:327-328`; audit L-12 | patch, form 4 (advice) | removed |
| A-8 | LM: "(480 for a night)" | `prompt.py:224-226`; audit L-19 | patch, form 4 | removed |
| A-9 | CC-b G4 (no consult on a line from someone I parted from), G5 (no consult on a repeated line) | `LM/controller/triggers.py:349-369`; `repeats.py` (audit L-9, L-10) | patch, form 3 | removed after §8's re-measure |
| A-10 | CC-a length backstop (`longest_minutes`), set to 53 min in the CC-b Gate world | `SYS/conversation/src/interactions.rs:70-72`; audit W-4 | world rule, patch in purpose | off in the Gate world (Q-EM-4) |
| A-11 | Ending: `conversation-ended { how: silence | farewell | length | begun-anew }` | `SYS/conversation/src/event.rs:60-80` | world rule | gains `departed` and the unanswered line (§4.1) |
| A-12 | Regard: `declined_regard −30`, `accepted_regard +50`, `spoke_familiarity +10`; nothing for being ignored or left | `SYS/relationships/src/interactions.rs:60-85` | world rule (I) | gains declared entries for the new facts (§4.2) |
| A-13 | Handback attribution: fallback acts on an LM seat are not tagged in any analysis table; `voting.py` treats every voter alike | diagnosis §4, §5 | reporting gap (E-1, Q-EM-11) | tagged (§8.2) |

`RC/` = `cognition/rule-controller/src/`; `MO/` = `cognition/motivated/src/`; `LM/` =
`cognition/lm-controller/src/mineworld_cognition/`; `SYS/` = `systems/`.

### 2.2 Why fixing only one side is not enough (diagnosis §6)

- Removing L-17 alone leaves the echo handing the LM its own words; whether the model restates them anyway is a model
  finding.
- Replacing the echo alone leaves the LM ordered to "take it up".
- Removing G5 first raises the mixed loop share, because G5 currently hides about 10 % of the echoes.

Hence the order in §9: the content source and the prompt change first, then the re-measure, then the guards go.

## 3. Theory (what each source teaches us; marked as in `motivation.md` §2)

| Source | What it gives | Used for |
| --- | --- | --- |
| Sacks, Schegloff & Jefferson 1974, *Language* 50(4):696 ("A simplest systematics for the organization of turn-taking for conversation") *(known text)* | Turns are allocated locally: the current speaker may select the next, else anyone may self-select, else the current speaker may continue. A turn is not owed by rule; it is taken | no Controller is told to reply; a line addressed to me makes a reply *relevant*, not required |
| Schegloff 1968, *Am Anthropol* 70(6):1075; Schegloff & Sacks 1973, *Semiotica* 8:289 *(known text)* | Adjacency pairs and **conditional relevance**: after a first pair part, the absence of a second is **noticeable and accountable**. Closings are negotiated (pre-closings, leave-taking) | the world records an unanswered line as a fact the speaker perceives (§4.1); a farewell and a walk-out are distinct closings |
| Goffman 1955, *Psychiatry* 18(3):213 ("On face-work"); 1963, *Behavior in Public Places*; 1967, *Interaction Ritual* *(known text)* | Face; avoidance and presentational rituals; civil inattention; open versus closed persons (accessibility) | approachability: a Person engaged in an activity or a conversation is less accessible (§5.2); leaving without leave-taking is a breach others perceive |
| Brown & Levinson 1987, *Politeness* *(known text)* | The weight of a face-threatening act is `W = D(distance) + P(power) + R(imposition)`: **more** redressive care with greater distance, so with strangers | the **form** of an act (how polite a line or a leave-taking is), which `drive` does not model. It is **not** used for whether to answer (red team C3) |
| Clark & Mills 1979, *JPSP* 37(1):12; Clark, Mills & Powell 1986, *JPSP* 51(2):333 (communal and exchange relationships) *(known text)* | In communal relationships people attend and respond to the other's needs and bids, and the obligation strengthens with closeness; with strangers (exchange norms) it is weak | the **responsiveness** consideration: answering a closer or better-liked person is more likely (§5.1) |
| Knapp, Hart, Friedrich & Shulman 1973, *Speech Monogr* 40(3):182 ("The rhetoric of goodbye"); Albert & Kessler 1978, *J Theory Soc Behav* 8(3):233 *(known text)* | Leave-taking signals summarise, express supportiveness and signal continuity | `end-conversation` (CC-a farewell) as the face-preserving way out; walking off as the costly one |
| Mastroianni, Gilbert, Cooney & Wilson 2021, *PNAS* 118(10):e2011809118 ("Do conversations end when people want them to?") *(known text)* | Conversations almost never end when both want them to; partners' wishes are poorly coordinated and poorly perceived | conversation length emerges from **two** independent social balances, with mismatch, not from one rule |
| Hill 1987, *JPSP* 52(5):1008 (affiliation motivation: positive stimulation, attention, emotional support, social comparison); Gottman & Driver 2005, *J Couple Fam Psychother* 4(2-3):63 ("bids for connection": turning toward, away, against) *(known text)* | Answering is turning toward a bid; ignoring is turning away | reply = an act that serves `company`; ignoring = choosing another act |
| Williams 2007, *Annu Rev Psychol* 58:425 (ostracism); Williams, Cheung & Choi 2000, *JPSP* 79(5):748 (Cyberball); Maner, DeWall, Baumeister & Schaller 2007, *JPSP* 92(1):42 ("Does social exclusion motivate interpersonal reconnection?") *(known text)* | Even brief ignoring by strangers threatens belonging. Excluded people seek reconnection with **others**, and are warier of the excluder | the ignored speaker's regard for the ignorer may fall (relationships' rule) and their own `company` need may rise (motivation's rule) (§4) |
| Altman & Taylor 1973, *Social Penetration* *(known text)*; Dunbar 2004, *Rev Gen Psychol* 8(2):100 (gossip: about two thirds of conversation time is social topics) | Disclosure deepens with familiarity; much talk is about other people | what a Person talks about: shallow topics with strangers, own experiences and hearsay with acquaintances (§6) |
| Cunningham 1988, *Motiv Emot* 12(4):309 (mood and social interest); Taylor et al. 2000 (tend and befriend); Schachter 1959 *(known text)* | Positive mood raises interest in social activity; stress may raise affiliation | mood and stress as declared modulators (§5.1), active only where `affect` (AF-1) is installed |

### 3.1 Open agent frameworks: what they do with conversation (reuse comparison)

| Framework | How it decides to talk, reply or stop | Licence / form | Fit | Decision |
| --- | --- | --- | --- | --- |
| Generative Agents (Park et al. 2023) | The LM is asked whether to react and whether to start a dialogue; dialogue is generated turn by turn, and ends when the LM says so | Python; Apache-2.0 per its repository *(not re-verified this session)* | prompt-driven: the decision lives in instructions | rejected as a mechanism (E-5); its memory-retrieval idea is already in MineWorld's memory design |
| Concordia (Google DeepMind) | A game master LM narrates outcomes; agents' components produce actions | Apache-2.0 (read 2026-12-13) | the "world" is an LM, not explicit rules (E-2) | rejected |
| Humanoid Agents (Wang et al. 2023) | closeness and emotion change by LM judgement after conversations | Python | needs set by LM judgement | rejected; the closeness-from-conversation idea is `relationships`' |
| The Sims (2, 3, 4) *(known design)* | Social interactions are menu acts with autonomy scores from motives and relationship; a rejected or ignored interaction costs relationship points and a moodlet | proprietary | the shape we want: acts chosen from motives, consequences as declared deltas | **adopt the pattern** |
| RimWorld `InteractionDef` *(known design)* | Interactions (chitchat, deep talk, slight, insult, rebuff) are drawn with weights from opinion and traits; each leaves "thought" memories that change opinion | proprietary | weights from opinion and traits; consequences as declared memories | **adopt the pattern**, without random interaction weights (`drive` compares bands) |
| Comme il Faut / Prom Week (McCoy et al. 2011, 2013) *(known text)* | "Volition" for each social exchange from weighted rules over relationship networks and norms; outcomes change networks | academic; code availability not verified | the closest research analogue: social exchanges with volition and consequences | **adopt the idea** of declared social-exchange consequences; no dependency |
| Versu (Evans & Short 2014) *(known text)* | social practices with norms; agents choose by desires; norm violations are perceived | proprietary | norms as world rules perceived by all agents | **adopt the idea** (unanswered and walk-out as perceived norm events) |

**Conclusion.** None is adoptable as a dependency: each either keeps the decision in prompts or is proprietary. The
patterns are adopted: acts chosen from motives (Sims, CiF), explicit social-exchange consequences (Sims, RimWorld,
CiF), and norms perceived as events (Versu). One DEP record states this.

## 4. World rules: the consequences of silence and walking away (family I; owners `conversation`, `relationships`, `motivation`)

### 4.1 `conversation`: the unanswered line and the walk-out are facts

- **Unanswered.** A conversation that ends by `silence` whose **last line was addressed to a member who did not
  speak after it**, and **who perceived that line** (the addressee was in the line's audience, as `conversation`'s
  emission recorded it, and awake, as `sleep`'s disclosed state at the line's instant says; red team C2b), carries
  `unanswered: { speaker, addressee, line: EventId }` in its `conversation-ended` fact. An addressee who was
  asleep, out of earshot or already gone did not ignore anyone, and no `unanswered` is stated.
  `conversation` already knows the last line and its addressee (`ConversationState`), so this adds a field, not a
  Process. This is Schegloff's noticeable absence made a fact, through the owner's existing silence gap. The fact's
  Wording (FR-1) gives the speaker, in plain words, "Bob did not answer you." No new consult kind is needed: it is a
  perceived fact under E-4 item 1.
- **Walked away.** When a member of an open conversation **leaves co-presence** (a place change heard from
  `presence`'s published facts), the conversation ends at once with `how: departed { by }`. Starting another
  conversation in the same place does **not** count: conversations are pairwise today (G-MC-4), so in a three-person
  scene answering C after B spoke would otherwise be a false walk-out (red team C2a). That pairwise case ends by
  `conversation`'s ordinary silence rule. Talk needs co-presence; this is a world rule about the conversation, not about the
  Person. Its Wording: "Ann walked away while you were talking."
- **Not a fact:** "I chose not to answer." A choice to do something else is not an event. Only its consequence in
  the world is (the silence closing, the departure).
- **Version.** `conversation-ended` gains a schema version; `departed` is a new `Closing` variant. Save compatibility
  follows the CC-a precedent (an old schema decodes as `silence` with no `unanswered`).

### 4.2 `relationships`: declared regard entries for the new facts

New Interaction List parameters, same shape as `declined_regard`:

| Parameter | Default | Meaning | Source |
| --- | --- | --- | --- |
| `unanswered_regard` | −10 | the speaker's regard for the addressee who left the line unanswered | **authored default** (magnitude not from any source). Direction informed by Williams et al. 2000: brief ignoring lowers belonging and liking. Smaller in size than the also-authored `declined_regard` (−30) only because an unanswered line is ambiguous; that ordering is a modelling choice, not a derivation |
| `departed_regard` | −15 | the regard of the person left for the one who walked away | **authored default**. Direction informed by Goffman 1967 and Knapp et al. 1973: leaving without leave-taking is a face breach |
| `farewell_regard` | 0 | a farewell closing | CC-a: a farewell is the face-preserving close |

**Sensitivity rule (red team).** Every research pre-registration whose outcome can depend on these entries, or on
§4.3's, runs a **sensitivity arm with the entries set to 0**, or states with evidence why its outcome is invariant to
them. The values stay world parameters; no study treats them as measured.

Each entry can be removed (0), varied per actor or place (existing `actor:`, `place:` forms), and governed (`while:
provision.<id>`). `relationships` already discloses regard and familiarity as levels to the holder, so the change is
perceivable through the existing disclosure, and through the Wording of the cause fact.

### 4.3 `motivation`: being ignored and being left move the social balance

New catalog entries (D-MT1-3 shape), reductions of the facts above with role paths in data:

```yaml
social:
  events:
    - { fact: conversation-ended, when: { unanswered.speaker: me }, balance: +100 }   # Maner et al. 2007: exclusion → reconnection need
    - { fact: conversation-ended, when: { how: departed, left: me },  balance: +60 }
```

`+100` and `+60` are **authored defaults**. Their direction is informed by Maner et al. 2007, which reports no
magnitude. Both are removable entries under §4.2's sensitivity rule.

## 5. `drive`'s conversation policy (data; the MT-2 choice rule extended)

### 5.1 The decision, from bands

Every conversation choice is an ordinary `drive` choice among offered acts (`talk`, `end-conversation`, `walk-to`,
`nothing`). The choice rule's data adds **considerations of the other Person** that `drive` reads as bands, so the
decision view stays discrete (the `motivation.md` §4.3 premise):

```yaml
choice:
  rule: drive
  serves:
    company:  [talk, greet, approach, invite, join]
    solitude: [end-conversation, walk-to: { home: own }, nothing]   # silence serves solitude too
  partner:                                   # per candidate partner: a band from the disclosed relation, data
    regard_bands:      [-300, 0, 300]        # relationships' disclosed regard → 4 bands
    familiarity_bands: [100, 400]
  responsiveness:                            # Clark & Mills 1979: communal norms; responding to bids strengthens with closeness
    answer_bonus_bands: { familiarity: [0, 0, 1], regard: [-1, 0, 0, 1] }   # added to company's band for this reply only (authored sizes)
  accessible:                                # Goffman: an engaged person is less approachable
    engaged_in: [conversation, group-activity, eating, shift]   # own Process kinds disclosed about them
    approach_penalty_bands: 1
  interest:                                  # topic interest (§6.3); 0 when no binding
    bonus_bands: 1
  modulators:                                # active only where the source state is disclosed (AF-1)
    mood:   { cheerful: +1, low: -1 }        # Cunningham 1988 (band shift on company)
    stress: { stressed: 0 }                  # sign left 0 by default: the literature splits (Taylor 2000 vs withdrawal)
```

- **Reply.** A line addressed to me is a **bid**. The candidate reply's band is `company`'s band, plus the
  responsiveness bonus for this partner (Clark & Mills 1979; Clark, Mills & Powell 1986: in communal relationships
  people respond to each other's bids, and more so the closer they are; red team C3 re-grounded this away from
  Brown & Levinson, whose distance term predicts more politeness toward strangers, which concerns form, not whether
  to answer), plus the interest bonus if the line's topic interests me. It competes with every other motive's
  band by the MT-2 rule (`act_from`, `precedence`, `keep_margin_bands`). If something else wins, or nothing reaches
  its `act_from`, the Person does not answer. Nobody is told to answer, and no reply rate exists.
- **Start.** `company` at or above its `act_from` picks a partner among those present: the highest partner band
  (regard, then familiarity), skipping inaccessible people unless the band margin covers the penalty. Ties are broken
  by a time-free hash of `(seed, person, partner)`.
- **Leave.** When `solitude` (or another motive) out-bands the engaged conversation by `keep_margin_bands`, the Person
  takes the first offered act serving it: `end-conversation` (farewell) when offered, otherwise walking home or
  elsewhere (a walk-out, with its §4 consequences), otherwise `nothing`. Whether a farewell is said is therefore a
  matter of what the world offers and how pressing the other motive is (a famished Person whose food is elsewhere
  walks out), not of a politeness rule.
- **Ignore.** Ignoring is not a separate act. It is the outcome whenever the bid loses.
- **Length and frequency** of conversations emerge from the two partners' balances (Mastroianni et al. 2021: each
  wants to leave at a different time) and from the other motives competing.

### 5.2 Cadence

All inputs are bands or discrete disclosures, so `motivation.md` §4.3's invariance holds. A line addressed to me is
a perceived fact (occasion 1). An engaged partner's activity end is a fact. Regard changes are facts.

## 6. What a `drive` Person says (R-C4)

### 6.1 Content from own memory and motives, never the hearer's words

A `drive` line is a **speech act with content**, chosen from candidates the Person holds:

| Candidate kind | Source (own, perceived) | Depth (Altman & Taylor) | Example rendering |
| --- | --- | --- | --- |
| felt state | own `felt` words (`needs`, `motivation`, `affect`) | 0 | "I'm famished." |
| place and moment | what the Person perceives here: place, weather, the activity under way | 0 | "Busy in here today." (today's stock line, now a description of a perceived fact) |
| own experience | a fact in the Person's own stream, worded by its owner's **Wording** (FR-1) in first person | 1 | "I was fined for being late this morning." |
| hearsay | a line someone **else** said to the Person (who, what), from the disclosed conversation history | 2 | "Carol told me the bakery is closed." |
| question | about something the partner disclosed that the Person perceives (their felt word, their activity) | 0–1 | "Are you working today?" |

- **Novelty is Grice's quantity maxim (red team C1).** A candidate is novel for this hearer when it is **not a fact
  the hearer is known to have perceived**: the speaker knows, from their own disclosed history and perception, what
  the hearer said, what was said to the hearer, and what the hearer witnessed with them (Grice 1975, "Logic and
  conversation", in Cole & Morgan, *Syntax and Semantics* 3: make your contribution as informative as required, and
  no more). The hearer's own lines therefore fail novelty naturally, as does hearsay the hearer also heard, or a
  felt word already told to them. **No special exclusion exists**; T-C4's echo check is a measure of the outcome,
  not the mechanism. Questions are novel until asked of this partner.
- **Choice of content** (data): the candidate with the highest `(depth allowed by familiarity band) × interest band ×
  novelty`, with novelty as above, read from the Person's own disclosed conversation history and perceptions. Ties are broken by a time-free hash. Depth allowed: familiarity band 0 → depth
  0, band 1 → depth ≤ 1, band 2 → depth ≤ 2.
- **Rendering.** Text comes from owners' Wordings (FR-1) and `felt` labels, with a small declared set of sentence
  frames per kind (data, per locale, ARC-129 route). The frames are interface (how a rule person without language
  voices a chosen content), not content. Nothing is invented: every proposition in a `drive` line is a perceived fact
  of the speaker's. This is the same honesty rule as the LM's recalls.
- **The AC-15 "only one Alice" property** (one Person holds two conversations) still emerges: hearsay is one
  candidate kind, so Alice may tell the second player what the first said, when it is novel and interesting enough.
  It is no longer forced on every reply. AC-15 itself keeps running against `legacy` `rule`, whose behaviour it
  specifies (Q-MC-3).

### 6.2 Topic interest

- A line's **topic** is perceivable only if the world says what it is about. For `drive` lines, the content's source
  carries the owner's topic tags: a fact type's declared topics, a notice's topics, a felt state's id.
- For LM lines, `talk` gains an **optional `about` field** from a world vocabulary (the `notices` topic vocabulary,
  ARC-120 vocabularies). The LM's decision schema offers it as an optional key, interface only. A line without
  `about` has topic interest 0 for every listener.
- **Interest** is a trait binding (`motivation.md` §5.3 form) from any attribute (MatrAIx `interests_*`, a world's
  own `set` attribute) to a per-topic band bonus. `core` has no interest attribute today, so the default binding is
  empty and interest is 0 (G-MC-1).

## 7. The LM prompt: description only (R-C5)

Every line of the system and user prompt is classified once more under §23.2. The PR (MC-3) changes these:

| Line | Today | After |
| --- | --- | --- |
| L-17 | "If WHAT I REMEMBER begins with what you and that person said … your answer **must** take it up: … mention what they told you there, and quote those lines in recalls." | **removed** |
| A-6 | "When you answer someone, answer as yourself, using what you remember of them, and quote the memories you used." | **removed**. The recall format (below) stays |
| L-12 | "Conversations end; you need not reply to every line." | **removed**. The options line stays neutral: "When someone has just spoken to you, the acts listed are open to you." |
| L-19 | "(480 for a night)" | **removed**; `sleep-terms` bounds as disclosed |
| recall format | "Each recall is an object {…}", "quote the lines … that hold those facts, not the words they just said to you", "Lines where "I said" … never quote them in recalls" | **kept as interface, reworded as format**: "A recall cites a line under WHAT I REMEMBER that states the fact, by someone other than me." The validator already refuses own-line recalls (`own_line`). This is neutral among acts |
| L-18 | "Choose only among the people and offers listed. Never invent people, events or numbers." | **reworded as format (red team N1)**: "People and offers are referred to by the names and numbers listed." The content-honesty half ("events or numbers") is not a prompt line: it is enforced, and reported, by B2's attribution validation (recalls checked against WHAT I REMEMBER; the digit rule as an E-1 declared content guard, Q-EM-12 pending), which is interface on the reply, not an instruction to the model |
| — | memory section headings ("What X and I said to each other before") | kept: description of memory |

- The **dialogue-memory rubric** (`../mvp0/pr-playable-dialogue-memory.md` §6, FROZEN) is amended in the same PR, as
  audit §7.5 requires. Memory use becomes a measured outcome (recall-citation rate), not a pass condition a prompt
  order guarantees. A fall is a model finding (Q-EM-5).
- **Sequence with FR-1** (frozen; same files): MC-3 is that audit-planned "prompt-rewrite PR", in one ready queue
  with FR-1 so the goldens are re-recorded once.

## 8. Fallback labelling and the guard removal

### 8.1 What drives an LM seat's Person after a handback

- Today the server's fallback is `rule` (dice, with the echo), so the echo reaches mixed sessions through fallback
  lines (diagnosis §2.5: 4 of 51 repeats). **Recommended (Q-MC-4):** the handback fallback becomes `drive`. It is
  still a different Controller from the LM, so its acts remain **inputs of the LM arm**, not results (E-6).

### 8.2 Tagging (R-C8)

- Every request a fallback Controller submits for an LM seat's Person is journalled by the host with `driver:
  fallback`, `cause: budget | content | disconnected | stale` and the seat's handback id. Facts stay unchanged: the
  server does not know who drives a Person (E-8, `ARC-390`).
- Analysis joins facts to the journal by request id. Every evidence script (`loop_share.py`, `voting.py`,
  `model_lines.py`, daylife) gains a `controller` column (`lm`, `fallback:<cause>`, `drive`, `legacy`). Model-only
  rows are reported beside every gate row (diagnosis §5.3). Decision logs are read with `*.decisions.jsonl*`
  (rotated files included; diagnosis §5.1).
- This is Q-EM-11's cost-control table extended to acts, and it can land before the rest (§9, MC-0).

### 8.3 Removing CC-b's guards (R-C7; audit §7.2 and Q-EM-4)

After MC-1 … MC-3 merge, one re-measure, pre-registered (§7.2's rule: no confirmatory session spans the change):

| Arm | Composition | Guards | Measure |
| --- | --- | --- | --- |
| A (primary) | Market Town, 6 LM seats (luna) + `drive` seats, seeds 101 and 103, 2 world days | G4, G5, G2 line **off**; G5 in **shadow** (counts only); backstop off | **model-line loop share ≤ 0.10** (normal-form repeats, window 3, reset per conversation; `loop_share.py`, model-origin rows) |
| B (control) | same, with `legacy` `rule` partners | same | reported, not gated: expected to fail on the echo (diagnosis D1). It shows the change came from the partner model, not from luna |
| C | all-LM, same seeds | same | loop share and its shadow count, against the 0.04–0.07 baseline |

Pass for removing the guard code (deleting it, not only switching it off): A ≤ 0.10 on model lines; shadow G5 count
≈ 0 per 1 000 lines; CC-b C-3 … C-6 within bounds with the backstop off; per-seat cost table (Q-EM-11) attached. A
failure returns to the operator with the evidence. It never brings a guard back by default. **The ≤ 0.10 is
measured: no mechanism in the run enforces it.**

**Spend (N4).** Arms A, B and C each have 6 LM seats × 2 seeds × 2 days, so about 72 LM seat-days. At the
diagnosis's uncapped estimate of about US$0.05–0.07 per seat-day, that is **about US$3.6–5.0**, within the luna
budget gates (#766). The per-seat cap stays as cost control and is reported.

**Measure definition (N4).** "Reset per conversation" in the loop-share window is option (a) of the #819 review's
C1, and it changes a pre-registered measure. It is recorded as a **dated pre-registration amendment** on the
experiments branch before arm A runs; arm A reports the share under both the original and the amended window.

**Comparability (N3).** experiments-1's results were produced with `legacy` `rule` partners. Arms with `drive`
partners are a model change: they are reported as such and are not pooled with or directly compared to
experiments-1.

## 9. PR sequence (inside the motivation step)

| PR | Content | Depends on | Size |
| --- | --- | --- | --- |
| **MC-0** | Fallback tagging in the host journal and the evidence scripts' `controller` column (§8.2); the rotated-log fix | — (independent; can start now) | 1 PR |
| **MC-1** | World side: `conversation` `unanswered` and `departed` (§4.1); `relationships` entries (§4.2); `motivation` event entries (§4.3) | MT-1; CC-a on main | 1 PR |
| **MC-2** | `drive` conversation policy (§5) and speech content from own memory (§6); `talk`'s optional `about`; handback fallback becomes `drive` (Q-MC-4) | MT-2, MC-1, FR-1 (Wordings) | 1–2 PRs |
| **MC-3** | LM prompt rewrite (§7) with the dialogue-memory rubric amendment; the `about` key in the decision schema | FR-1 in the same queue | 1 PR |
| **MC-4** | Re-measure (§8.3); on pass, delete G4, G5, the G2 advice line and the Gate-world backstop setting; amend `pr-conversation-closings.md` D-CC-9 | MC-1 … MC-3, CC-d | 1 PR + evidence |

`motivated`'s conversation policy (A-4) moves with MT-3 (`utility`) over the same bands. **CC-c** (legacy echo
nesting) and the diagnosis's **CC-e** (legacy echo rewording) are not needed for research arms once `legacy` is
excluded from mixed arms. They are **withdrawn** (Q-MC-3, ruled).

## 10. Tests and mutants (stage level; each PR design refines)

| ID | PR | What it proves |
| --- | --- | --- |
| T-C1 | MC-1 | A line to Bob, Bob silent until the gap: `conversation-ended { how: silence, unanswered: { speaker: Ann, addressee: Bob } }`; Ann's regard for Bob −10; Ann's balance +100; Bob's unchanged. Bob answering produces no `unanswered`. **Bob asleep at the line's instant, or out of its audience, produces no `unanswered`** (C2b). Restart mid-gap gives the same facts |
| T-C2 | MC-1 | Ann walks out mid-conversation: `departed { by: Ann }` when she leaves co-presence; Bob's regard −15; a farewell gives 0; entries removed (0) give no change. **Ann starting a conversation with Cal in the same place ends nothing as `departed`** (C2a) |
| T-C3 | MC-2 | Two `drive` people: an introvert with high `solitude` leaves before an extravert; the extravert keeps starting conversations with familiar people more often; the intervals match the closed form of `motivation.md` §4.3 to the second; no rate literal exists in `drive`'s code or data (grep) |
| T-C4 | MC-2 | Content: over a 3-day pair run, the share of `drive` lines containing a substring of ≥ 12 characters from the addressee's lines is **measured and reported** (expected 0, because the addressee's lines fail novelty; a measure, not the mechanism, C1); every proposition traces to a fact or line in the speaker's own stream (a provenance check over the content candidates); depth respects familiarity |
| T-C5 | MC-2 | Cadence: T-C3's world gives byte-identical fact logs at lattice 60, 300, 900 and off. **Depends on (N5):** RP-b1's reply consults (merged), and MT-2's occasion mechanism (the host-only scheduling channel and consults at perceived facts). T-C5 is not attempted before both are on main |
| T-C6 | MC-3 | Prompt goldens: no line from §7's "removed" column. A lint over `prompt.py` and `situation.py` flags, outside a justified allow-list (recall format, offer and schema format, act descriptions), **(a)** modal directives (`must`, `should`, `do not`, `never`, `need not`), **(b)** sentence-initial bare imperatives addressed to the model (`Choose`, `Use`, `Answer`, `Say`, `Reply`, `Keep`, `Remember`, …, by part-of-speech of the first token against an imperative verb list), and **(c)** second-person directives (`you need`, `you should`, `you may not`, `your answer`). Each allow-list entry is justified in the lint file (N2) |
| T-C7 | MC-0 | Every fallback request on an LM seat carries `driver: fallback` and a cause; `voting.py` splits votes by controller on the diagnosis sessions and reproduces §4's table (3 votes: 1 content, 2 budget) |
| T-C8 | MC-4 | §8.3's arms, with their pre-registration |

Planted mutants: novelty ignoring what the hearer perceived (the addressee's lines become candidates; T-C4's
measure rises); `unanswered` set when the addressee did answer (T-C1); a reply forced when `company` is below
`act_from` (T-C3); a guard left switched on in arm A (T-C8's config check); a fallback request untagged (T-C7); an
imperative line re-added to the prompt (T-C6). Added by the red team: **`departed` stated when a member starts
another conversation in the same place** (T-C2, C2a); **`unanswered` stated when the addressee was asleep or
absent** (T-C1, C2b); **a bare imperative ("Choose …") slipping past the lint** (T-C6, N2).

## 11. Gaps recorded

| ID | Gap | Placement |
| --- | --- | --- |
| G-MC-1 | `core` has no interest attribute; interest is 0 unless a world binds MatrAIx `interests_*` or its own | Q-MC-6 |
| G-MC-2 | LM lines have no topic unless the model fills `about`; listeners' interest in LM lines is then 0 | MC-3; measured (share of LM lines with `about`) |
| G-MC-3 | Non-verbal turning away (gaze, posture) is not modelled; only silence and departure are perceivable | later (`posture` pack could disclose orientation) |
| G-MC-4 | Group conversations (more than two members) are pairs in `conversation` today; `unanswered` is per pair | unchanged; noted |
| G-MC-5 | Power (Brown & Levinson's P) has no disclosed relation except a manager's (`employment`); `face` uses familiarity and regard only | later: an Office (social-framework §6) as P |

## 12. Operator questions

**Ruled 2026-12-13: every question as recommended** ("全部照建议，审过即定稿", relayed by the coordinator). r2's folds
change only wording marked below, not what was ruled.

| Q | Question | Recommendation | Ruling |
| --- | --- | --- | --- |
| Q-MC-1 | Make "unanswered" (addressee awake and in the audience, r2) and "walked away" (leaving co-presence, r2) world facts in `conversation`, with declared regard entries in `relationships` (−10, −15, farewell 0) and motivation's balance entries (+100, +60), all **authored defaults** whose directions are informed by the cited studies, under §4.2's sensitivity rule? | **Yes.** It is how silence becomes a perceivable consequence without a Controller-side rule | as recommended |
| Q-MC-2 | `drive` speaks from its own memory (felt states, perceived facts in owners' Wordings, hearsay, questions), depth by familiarity, choosing what the hearer is not known to have perceived (Grice's quantity; r2)? | **Yes** | as recommended |
| Q-MC-3 | Keep `legacy` `rule` byte-identical (echo included) as the declared baseline and the AC-15 reference, **exclude it from mixed arms with LM seats**, and withdraw CC-c / CC-e? | **Yes**; comparability with earlier results (experiments-1 ran under `legacy`, N3) | as recommended. *Changed 2026-12-29 (`ARC-423`): `rule`'s answers are no longer the echo; it stays out of mixed arms and stays the `AC-15` reference* |
| Q-MC-4 | The LM handback fallback becomes `drive` instead of `rule`, with every act tagged as a fallback input? | **Yes** (after MT-2) | as recommended |
| Q-MC-5 | Remove L-17, A-6, L-12 and L-19 together in MC-3 (L-18 reworded as format, r2), keeping the recall format as interface, and amend the dialogue-memory rubric in the same PR? | **Yes** (extends Q-EM-5) | as recommended |
| Q-MC-6 | Topic interest: an optional `about` from a world vocabulary on `talk`, and interest bound to any attribute (no `core` interest attribute now)? | **Yes** | as recommended |
| Q-MC-7 | The mood modulator `cheerful +1 / low −1` on `company`; stress left at 0 by default? | **Yes** | as recommended |
| Q-MC-8 | The MC-4 re-measure (arms A–C, **about US$3.6–5.0** of luna, r2) under the existing budget gates, with the dated pre-registration amendment for the window; on pass, delete the guard code? | **Yes** | as recommended |
| Q-MC-9 | MC-0 (fallback tagging) may start now? | **Yes** | as recommended; starts at once in a fresh session |

## 13. Red-team review disposition (`_reviews/853-20261213.md`, PASS-WITH-NITS)

| Item | Disposition |
| --- | --- |
| C1 the listener-line exclusion is an output rule in disguise | Removed. Novelty is "not a fact the hearer is known to have perceived" (Grice 1975, quantity); T-C4's echo check is a measure (§6.1, §10) |
| C2a `departed` on starting another conversation | `departed` only on leaving co-presence (§4.1); T-C2 and a mutant |
| C2b `unanswered` without perception | Only when the addressee was awake and in the line's audience (§4.1); T-C1 and a mutant |
| C3 face bonus grounding inverted | Re-grounded on Clark & Mills 1979 / Clark, Mills & Powell 1986 (communal responsiveness), renamed `responsiveness`; Brown & Levinson kept only for form, which `drive` does not model (§3, §5.1) |
| Authored magnitudes | Labelled "authored default"; −10 no longer derived from −30; sensitivity arm (entries 0) required of every pre-registration that uses them (§4.2, §4.3) |
| N1 L-18 | Reworded as format; the honesty half belongs to B2's attribution validation (§7) |
| N2 lint too narrow | Bare imperatives and "you" directives added (T-C6); a mutant |
| N3 experiments-1 under `legacy` | Stated (§8.3, Q-MC-3) |
| N4 spend and window | US$3.6–5.0 for three arms; dated pre-registration amendment, both windows reported (§8.3) |
| N5 T-C5 dependencies | RP-b1 reply consults and MT-2's occasions named; T-C5 not attempted before (§10) |
| Added mutants (3) | §10 |
