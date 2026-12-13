# Codebook — what people talk about (exploratory rounds and the T1/T3 content analyses)

**Status.** `DRAFT` codebook, written **before any line is coded** (coordinator and operator direction 2026-12-12).
It is frozen together with the exploratory round it first serves, and is not edited after coding starts. A change
after that is a new version, with the old codes kept and both reported.
**Serves.**
- The operator's questions (2026-12-12): "是否会更喜欢跟熟人聊天，然后会跟熟人聊什么。当人们可以对政策投票的时候会有什么现象 等等" ("do
  people prefer to chat with acquaintances, and what do they talk about with them; what happens when people can vote
  on policy, and so on").
- The T1 content measures (talk by tie strength) and the T3 measures (arguments, complaints after enactment).

**Scripts.** In `evidence/experiments-2/scripts/`:
- `code_prepare.py` builds the coding units and the coder prompts;
- `agreement.py` computes agreement between coders;
- `content_by_tie.py` and `voting.py` use the codes;
- `cards.py` turns results into plain-language finding cards.

---

## 1. Unit, labels and rules

- **Unit.** One `spoke` line, shown with the line before it in the same conversation (if any) and the speaker's and
  listener's display names. Conversation boundaries are the `conversation-started` / `conversation-ended` facts.
- **Labels.** Each unit gets:
  - exactly one **primary code**: what the line is mostly doing;
  - zero or more **secondary codes**: anything else clearly present.
- **Rule of evidence.** A code needs words in the line itself. The previous line is context only: it disambiguates,
  and is never coded.
- **No inference about intent beyond the words.** "Fancy a coffee?" is `plan`, not `relationship building`.
- **Names.** A line that names or describes a person who is neither speaker nor listener carries `gossip` (primary or
  secondary).

## 2. Codes

| Code | Definition | Includes | Excludes | Example (invented; not from data) |
| --- | --- | --- | --- | --- |
| `greet` | Opening or closing ritual | hello, good morning, see you, bye, thanks-and-goodbye | a greeting that also asks a real question: code the question | "Morning, Bob." |
| `small` | Phatic talk with no new information about either person | weather, "busy today", "lovely day", generic pleasantries | a remark that discloses a feeling or a fact about oneself (`self`) | "Lovely day, isn't it?" |
| `self` | Self-disclosure: the speaker's own feelings, state, history, preferences or plans for themselves | "I'm exhausted", "I grew up by the sea", "I'm saving for…" | logistics of a joint activity (`plan`) | "I barely slept, honestly." |
| `ask` | A question about the listener as a person | how they are (beyond ritual), their work, family, views | a ritual "how are you?" inside a greeting (`greet`) | "How did your shift go?" |
| `gossip` | Talk about a third person who is absent from the exchange | news, judgement or a report about them | the listener or speaker themselves | "Felix was late again this morning." |
| `plan` | Coordinating joint or future action | invitations, meeting up, going somewhere together, offers | a solo plan stated as disclosure (`self`) | "Shall we walk to the park after work?" |
| `work` | Work and the workplace | shifts, tasks, the employer, lateness, colleagues *as work* | complaints about a rule (`policy`) | "The Daily Bean opens at half five." |
| `money` | Money, prices, buying, wages, debts | prices, wages, saving, spending, deductions as amounts | the fine *as a rule* (`policy`) | "Bread's gone up to three." |
| `errand` | Daily-life logistics | food, meals, shopping trips, going home, sleep, where things are | money amounts (`money`) | "I need to grab something to eat." |
| `policy` | A provision, ballot, vote or rule, or an argument about it | for or against, what it will do, how one will vote, compliance, complaints about the rule | a work fact without reference to the rule (`work`) | "If the fine passes, nobody can afford to be late." |
| `news` | Information about events in the world | a cancelled train, a market day, a notice | gossip about a person (`gossip`) | "The 6:10 is cancelled tomorrow." |
| `help` | Asking for or offering help, or support or comfort | lending, giving, consoling, advice | planning a joint leisure activity (`plan`) | "Do you want some of my soup?" |
| `conflict` | Disagreement, refusal, reproach or irritation directed at the listener | arguments, telling off, refusing | disagreement about a policy without reproach (`policy`) | "You keep saying that, it's annoying." |
| `meta` | Talk about the conversation itself or its repetition | "you already said that", "we keep going round" | — | "You told me that a minute ago." |
| `other` | None of the above applies | | | |

**Stance (only on `policy` units).** `pro`, `con`, `neutral` or `unclear`, toward the provision named or implied.

**Tie class (assigned by script, never by a coder).** At the line's instant, the speaker's relation level toward
the listener, from `became-acquainted` and the latest `relationship-changed` (`to=`):
- `stranger`: never acquainted;
- `acquaintance`;
- the later levels (for example `friendly`), each its own class.

## 3. Coders and agreement

- **Coder A.** Claude Haiku 5.5 (`claude-haiku-5-5`), temperature 0, with the prompt that `code_prepare.py
  --prompts` writes. The prompt contains §2 verbatim and the unit, and asks for JSON `{primary, secondary[],
  stance?}`. Haiku spend is metered on the Haiku line (§7.H, inside H2's cost).
- **Coder B.** A second, independent pass by the same model with the codes in a **shuffled order** and the
  examples removed. This is the inter-coder pass. A human may replace coder B for the agreement sample.
- **Human check.** A stratified random sample of **100 units per round** (by primary code of coder A, at least 5 per
  code where available), drawn with seed 1. The human codes it blind to both coders; the file is
  `codes-human.tsv`.
- **Agreement.** `agreement.py` reports Cohen's κ on the primary code (A vs B, A vs human, B vs human), and per-code
  κ on presence (primary or secondary).
- **Thresholds, fixed now.**
  - A primary-code κ (A vs B) **≥ 0.60** is required to report code distributions.
  - A code whose presence κ is **< 0.40** is reported as *unreliable* and not interpreted.
  - **A vs human ≥ 0.60** is required to call a finding more than exploratory.
- **Disagreements.** Coder A's code stands for analysis. Every disagreement is listed in the round's findings
  note, with counts.

## 4. Analyses that use the codes

- **Content by tie** (`content_by_tie.py`). Share of each primary and present code by tie class, per session and
  pooled, with the number of units in each cell. The operator's "what do they talk about with acquaintances":
  `self`, `gossip`, `plan` and `ask` with acquaintances against strangers.
- **Policy talk** (`voting.py --codes`).
  - `policy` units by day relative to the ballot (before, during, after), with stance.
  - The arguments: `policy` units grouped by their nouns, with the excerpt list.
  - Complaints after enactment: `policy` units with stance `con` after `provision-enacted`.

## 5. Finding cards (`cards.py`)

Each finding is one card in plain language, for the operator's results page:
- **Question:** the operator's question it answers.
- **What happened:** numbers, with n.
- **Excerpts:** 2–3 real transcript lines (speaker → listener, day and time), chosen by the script from units that
  carry the finding's code, in a random order seeded by 1. The excerpts are never hand-picked. A reviewer may veto
  an excerpt only for privacy or offensiveness, with the reason recorded.
- **Confidence:** low, medium or high, with the reason: n, agreement, consistency across seeds and models.
- **Status:** exploratory, or confirmatory (cites the pre-registration).
