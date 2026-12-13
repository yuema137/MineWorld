# PR design — `messages`: letters between people, delivered to a home mailbox

**DESIGN FROZEN 2026-12-09.** The operator approved the freeze: **"定稿，开始实现"** ("finalized, start
implementing"), 2026-12-09, relayed by the coordinator, on text **r5**. r5 passed the red team
(`_reviews/798-20261209.md`): r2 passed with nits N4–N6 (applied in r3); r4 applied the operator's rulings below
and passed except text fixes F1 and F2, applied in r5 and confirmed. §14 lists every revision.

**Frozen:** scope (§3–§11), invariants (§3.3, §4, §5's bounds, §7), and acceptance (§12). Progress, evidence and
bounded corrections stay writable in §16. A change to an invariant, a fact, a refusal, a bound, the ownership or the
acceptance goes back to the operator. The execution contract is §15. Design branch: `docs/messages-design`.

**Request.** The operator, 2026-12-09: "每个人应该都有inbox才对呀，就是得到各种信息 跟agent一样" ("everyone should
have an inbox, receiving all kinds of information, like an agent does") and "我们要做的尽量真实" ("make it as
realistic as we can").

## Operator rulings 2026-12-09

Relayed by the coordinator, on the r3 questions (§13 keeps the questions and records each answer):

- **Q1:** a new `messages` System Pack.
- **Q2:** the `inbox` memory section is 800 bytes; L0 goes 1 000 → 800 and L3 1 600 → 1 000. The 6 000-byte ceiling
  is unchanged.
- **Q3 (revised by the operator):** r1 has **only letters, delivered to the recipient's home mailbox**, beside the
  existing face-to-face conversation. Text messages, phones and calls are later amendments; text is removed from r1.
  **Q6** (a default phone) therefore drops out.
- **Q4:** letters are **read only at home**. The mailbox belongs to the recipient's home Place, and reading needs the
  reader's presence there.
- **Q5:** delivery takes **1 day local** and **2–5 days far**, with the sources re-checked (§3.2).
- **Q7:** postage is **paid before sending**; there is no `postage-due`. A sender who cannot pay is refused by name.
  Money still moves only in `economy`: `messages` asks, `economy` settles and answers, and the letter enters delivery
  only on success. **The default postage is 0**; US$0.82 stays a cited reference a world may set, and with 0 there is
  no `economy` round-trip.

## What exists today (audited on `origin/main` be60c2bec)

- A Person's "inbox" is what that Person perceives: the facts presence's audience rule (`ARC-43`) puts into their
  perceived stream. The outside agent's inbox (`clients/agent/src/mineworld_agent/inbox.py`, step-27 §5.4) is the
  same thing, bounded. LM seats read the same stream through memory.
- `systems/notices` (`ARC-115`) delivers public, time-limited notices on declared topics to subscribers, with no
  spatial requirement, a `per_day` rolling limit and lazy expiry.
- `systems/conversation` owns `talk` (same Place, within 3 m, target available) and `spoke`; `relationships` reduces
  `spoke` into familiarity.
- **No person-to-person remote message exists.** `CORE_CONCEPTS.md` §584 and `ENGINEERING_RULES.md` name
  `send message` as an action that declares no spatial requirement.
- The kernel has what delivery needs: owned Processes with an expected end (`SystemView::start_process`, then this
  System's `wake`; `kernel/src/view.rs`), persisted in the snapshot and the schedule. `SystemView::defer` records a
  pre-built fact and cannot decide at delivery time, so it is not used (R1).
- The kernel exposes no random stream to Systems; the precedent for a seeded draw is `happenings`: a pure,
  counter-based draw from a `seed` in the pack's configuration (`systems/happenings/src/draw.rs`, SplitMix64).
- `Visibility` has `Public`, `Place`, `Participants`, `Entities` and `SystemInternal` (`contracts/src/event.rs`).

## 1. Reuse first: the models compared

| Model | What it gives | Verdict |
| --- | --- | --- |
| **W3C ActivityPub / ActivityStreams 2.0** (Recommendation 2018-01-23) | An **inbox** and an **outbox** per actor; the server delivers from one to the other; objects carry `to`, `cc`, `inReplyTo`, `published`. | **Borrow the model, not the stack.** Outbox = the sender's `message-sent` facts; inbox = the reader's `message-read` facts (§4). No federation, JSON-LD or HTTP: delivery is world state and perception, as `ARC-115` ruled for notices. |
| **Internet Message Format (RFC 5322)** | `From`, `To`, `Date`, `Message-ID`, `In-Reply-To`; immutable once sent. | **Borrow the fields** and the immutability. |
| **Postal mail** (the domain itself) | A letter is posted, paid for, carried for days, put in the recipient's mailbox at home, and read there. | **The behaviour r1 models** (rulings Q3, Q4, Q5, Q7). |
| A message broker (NATS, MQTT, Redis pub/sub) | Queues and fan-out. | **Declined** (`ARC-115`'s reason: state outside the log and replay). |
| LM-to-LM agent message buses | A channel between models. | **Declined as a model**: here a letter is a world fact, so a world with no LM still has letters. |

Nothing is adopted as a dependency; the decision record (`ARC-` number at freeze) records the borrowed models and the
declined stacks, per `REUSE_POLICY.md`.

## 2. New pack, not an extension of `notices` (ruled Q1)

| | Extend `notices` | **New `messages` pack** |
| --- | --- | --- |
| Audience | topic subscribers | named recipients |
| Timing | immediate, expiring lazily | carried for days, never expiring |
| Where it lands | the subscriber's perception, anywhere | the recipient's **home mailbox**, read only there |
| Privacy | public to the topic | private to sender and reader |
| Ownership | two unrelated kinds of state in one pack | one owner per state (§7) |
| Removability | part of `notices` configured off | a world without the pack stays valid; `notices` untouched |

Patterns are reused (the `per_day` rolling window, body size checks, duration strings), not code; a shared helper is
extracted only if a third pack needs it.

## 3. The act: `send-message` (letters only in r1)

```text
send-message { channel: letter, to: [PersonId, …], body: { text }, reply_to: MessageId? }
```

- **`channel`** is a closed enum whose only r1 value is `letter`, so text and calls arrive later as amendments that
  add variants without changing the act's wire shape (ruling Q3). Any other value is `unknown-channel`.
- **Spatial requirement: none** (`place: Any`, no range, no line of access, target not required to be available),
  as `CORE_CONCEPTS.md` §584 states. Posting is not tied to a post box in r1 (a later amendment may add one).
- **Recipients:** 1 … `max_recipients` (default 8) living Persons who **have a home Place**. Every recipient sees the
  whole `to[]` (as with CC); no blind copy.
- **Body:** text, at most `max_body_bytes` (default 4 000), NFC-normalized; no enclosures in r1 (an item sent by post
  is `item-transfer`'s and a later amendment).
- **Offered incomplete** (no ready payload), as `notices` does, so a generic NPC never writes at random.
- **Refusals, by name, one function for offer and dispatch, in this order:** `NoSupportedInteraction` (not a living
  Person, or no configuration), `unknown-channel`, `no-recipient`, `too-many-recipients`, `recipient-unknown`,
  `recipient-unreachable` (no home Place), `body-too-large`, `body-invalid`, `unknown-reply`, `over-daily-limit`,
  **`cannot-pay`** (§3.3).

### 3.1 Configuration

```yaml
# configure/messages.yaml
letter:
  local: "1d"                       # within one postal area (ruling Q5)
  far: { min: "2d", max: "5d" }     # between postal areas (ruling Q5)
  post_hours: "10:00..16:00"        # a letter is put in a mailbox only within these hours
  postage: { amount: "0", currency: USD }   # default 0 (ruling Q7); US$0.82 is the cited reference (§3.2)
  per_day: 20                       # at most 20 letters by one sender in any 24 h (capacity, not a real limit)
max_recipients: 8
mailbox_max: 64                     # letters a home mailbox holds before further letters are returned
postal_areas: {}                    # area → [Place]; empty means the whole world is one area (all letters local)
seed: 20261209                      # the delay draw's seed (world state, not --seed)
postage_payee: post-office          # required only when postage > 0: the Organization paid (§3.3)
```

### 3.2 Delivery time: local and far (ruling Q5), and the sources re-checked

- **Locality.** A letter is **local** when the sender's home and the recipient's home are in the same postal area;
  otherwise **far**. `postal_areas` maps area names to Places; a Place in no area is its own area. With the default
  `{}` the whole world is one area, so in one town every letter is local.
- **Local:** `deliver_at` = the first `post_hours` opening at or after `sent_at + 1d`.
- **Far:** a delay drawn uniformly in `[2d, 5d]`, then moved to the next `post_hours` opening. The draw is pure, the
  `happenings` pattern (R2): `u = mix(seed, id, DRAW_DELAY) / 2^64` with SplitMix64's mixer over `(seed, message id,
  draw index)`; the message id is the pair `(sender, n)` (§4). No draw depends on how many came before it. The result
  is recorded in `message-sent.deliver_at`, so replay never draws again. The mixer is a fourth copy of the weather /
  happenings function until follow-up F-WE-a-8 extracts it.
- **The seed belongs to the world, not the run** (`configure/messages.yaml`, not `--seed`). All runs of one world copy
  share one delay function; a study varying delays across seeds uses world copies with different `seed` values (§10).
- **Not modelled in r1:** delivery days (USPS delivers to street addresses Monday–Friday, not on federal holidays);
  worlds have no weekday calendar for the post yet. Recorded as a later amendment.
- **Sources (re-checked 2026-12-09):**
  - *Service standard:* First-Class Mail's standard is **1–5 days** after acceptance, computed as the sum of days
    over three operational legs, with zero transit days added for mail that stays within a short drive of the
    originating processing hub (39 CFR §121.1, eCFR; USPS final rule, Federal Register 90 FR, 2025-02-28, document
    2025-03168, which kept the 1–5 day range; USPS fact sheet: about 70 % of First-Class Mail at three days or less).
    The ruling's **1 day local** sits at the standard's lower bound for mail within one processing area, and **2–5
    days far** spans the rest of the range. Neither is a guarantee in the real service, and the model draws
    accordingly for far mail only.
  - *Postage reference:* the USPS First-Class Forever stamp, **US$0.82** from 2026-07-12 (US$0.78 before; USPS
    newsroom release 2026-04-09, PRC approval 2026-05-27). A world may set it; the default is 0 (ruling Q7).

### 3.3 Postage: paid before sending (ruling Q7)

- **Postage 0 (the default):** no money moves and `economy` is not consulted; the letter is sent at dispatch.
- **Postage > 0:**
  1. **Precondition:** the sender's balance, read from `economy`'s **disclosed** wallet component (read-only, an
     optional dependency), must cover the postage; otherwise the request is refused **`cannot-pay`**, with nothing
     recorded.
  2. **Ask:** dispatch emits `postage-requested { letter: id, payer, payee, amount }` (visibility
     `Entities{payer, payee}`), and nothing else yet.
  3. **Settle and answer, in the same dispatch cascade:** `economy` subscribes to `postage-requested`, moves the
     money with its one money fact, `money-transferred` (visibility `Entities{payer, payee}`, never public: the
     amount would reveal that a letter was sent), and answers `postage-paid { letter }`; if it cannot pay it
     answers `postage-refused { letter, reason }`. Both answers are `economy`'s facts.
  4. **Enter delivery only on success:** `messages` subscribes to `economy`'s answer. On `postage-paid` it emits
     `message-sent` and starts the `delivery` Process; on `postage-refused` it emits `message-not-sent { id, reason:
     cannot-pay }` to the sender only, and nothing is delivered. Because the precondition read the same balance in
     the same cascade, `postage-refused` is not expected; it exists so the answer is total, not because it is
     designed to happen.
- **The payee** is an Organization the world declares (`postage_payee`), with an `economy: { wallet }` section, so
  the postal account is economy state on a declared entity. A world with postage > 0 and no such Organization, or
  without `economy`, is refused at composition (`postage-payee-missing`, `postage-needs-economy`).
- **`economy` changes, in its own commit, reviewed by its owner:** the `postage-requested` subscription and the two
  answer facts. Nothing in `economy` changes for a world with postage 0.

## 4. The letter's life: facts, mailbox, reading

| Fact (owner) | Visibility | When |
| --- | --- | --- |
| `postage-requested { letter, payer, payee, amount }` (messages) | `Entities{payer, payee}` | dispatch, postage > 0 only |
| `postage-paid` / `postage-refused` (economy) | `Entities{payer}` | same cascade |
| `message-sent { id, channel, from, to[], body, reply_to?, sent_at, deliver_at, postage }` (messages) | the **sender only** | at dispatch (postage 0) or on `postage-paid` |
| `message-not-sent { id, reason }` (messages) | the **sender only** | on `postage-refused` |
| `letter-delivered { id, home, to[] }` (messages) | `SystemInternal` | at `deliver_at`, per recipient home |
| `message-undeliverable { id, recipient, reason }` (messages) | the **sender only** | at `deliver_at`, per recipient who cannot receive it |
| `message-read { id, reader, from, to[], body, reply_to?, sent_at, read_at }` (messages) | the **reader only** | when the reader reads it at home |

- **Delivery is an owned Process (R1).** `message-sent` comes with one `delivery` Process per letter
  (`start_process`, expected end `deliver_at`; its state is the letter). At `deliver_at`, `wake` decides per
  recipient: a recipient who is still a living Person with a home and whose home mailbox has room gets the letter
  put in that home's `Mailbox` (`letter-delivered`, one per home, naming that home's recipients); otherwise the sender
  receives `message-undeliverable { reason }` with `died`, `no-home` (the home was lost in transit), `mailbox-full`,
  or **`left`, reserved (N6)** until persons can leave a world mid-run (A-1, G-18); no test expects `left` now. The
  Process then ends.
- **The mailbox belongs to the home Place (ruling Q4).** `Mailbox` is a component on each home Place, owned by
  `messages`: the letters delivered there and not yet read, each `{ id, from, to, sent_at, body }`, at most
  `mailbox_max`. Housemates share one mailbox; each reads only letters addressed to them.
- **Arrival is not perceived remotely.** `letter-delivered` is `SystemInternal`: nobody learns of a letter while away
  from home.
- **The Mailbox is projected per observer, never disclosed raw (F1).** The `Mailbox` component itself is never put in
  any observation. `messages` discloses, to one observer only, a projection computed for that observer: the
  envelopes (`id`, `from`, `sent_at`) **addressed to that observer**, **only while that observer is at that home
  Place**, and **never a body**. A housemate at the same home sees none of another resident's envelopes; a visitor at
  the home sees none at all; the resident away from home sees nothing. The only fact that carries a body to anyone
  other than the sender is that reader's own `message-read`.
- **Reading needs presence at home (ruling Q4).** `read-message { id }` declares
  `SpatialRequirement { place: Specific(<the reader's home Place>) }`; it is offered **complete**, one offer per
  envelope addressed to the reader, only while the reader is at home. Reading removes the letter from the mailbox
  and emits `message-read`, which carries the body: **this is the inbox** — the reader's perceived `message-read`
  facts, exactly as the agent's inbox is its perceived facts. Elsewhere `read-message` is refused `TooFarAway` by the
  kernel's one evaluation, never by a client.
- **Message ids (N4, F2).** A message id is `(sender, n)`: the sender's PersonId and `n`, the sender's count of
  ids issued, kept in the sender's own `Correspondence` component (`issued: u64`). `n` is advanced by the reduction
  of **the first fact that names the id**: `postage-requested` when postage > 0, or `message-sent` when postage is 0.
  So an id whose postage is refused (`postage-refused` → `message-not-sent`) is spent, and the next letter gets
  `n + 1`: no `(sender, n)` is ever reused. The id is known at dispatch (the delay draw needs it before the fact
  exists, so the fact's event id cannot serve), persisted in the snapshot, and rebuilt identically on replay.
- **Correspondence** (a component on each Person, owned by `messages`, disclosed in that Person's own observation
  only): `issued`, and `unanswered: [MessageId]`, the letters read and not yet answered by a letter whose `reply_to`
  names them, bounded at 32 (oldest dropped from the list only, never from the log).
- **Bounds (N5).** One `delivery` Process exists per letter in transit, so their number is at most
  `per_day` × the number of Persons × the longest delay in days (defaults: 20 × people × 5). The `per_day` limit is
  that bound: removing or raising it needs another bound on in-flight deliveries in the same change. Each home
  mailbox holds at most `mailbox_max` letters.

## 5. What the LM prompt shows (AC-10 bounded; ruling Q2)

- **Budgets:** a new `retrieve.BUDGETS` entry `inbox`, 6 lines / **800 bytes**, header "Letters I have read and not
  answered:", from `Correspondence.unanswered` newest first, each `Day N HH:MM, letter from <name>: «<first 160
  bytes>»`. **L0 1 000 → 800, L3 1 600 → 1 000** (ruling Q2); the sum stays 6 000 bytes (`ARC-59`), so AC-10's bound
  holds by construction. **The byte bound binds (N3):** a full line is about 200 bytes, so about 4 lines show.
- **Situation lines (counted where AC-10 and the prompt budget count the situation; N3):**
  - at home only: "Letters waiting for me here: from <name> (Day N), …", at most 4 envelopes / 200 bytes, cut at a
    whole envelope;
  - "People I can write to": known people (L3) who have a home, at most **12 names / 400 bytes**, cut at a whole
    name. MSG-b's prompt-size test states the situation's increase (at most 600 bytes).
- **Reading** is an ordinary offer under "Offers" ("Read the letter from Bob"), taken with the existing `attempt`;
  no new act kind.
- **Writing:** the act schema gains `message`: `{"act": "message", "to": "<name from People I can write to>",
  "words": "…", "reply_to": <envelope number or null>, "recalls": [...]}`; the channel is `letter` in r1.
- **Trigger:** a new kind `mail`: one consult when the seat is at home and envelopes addressed to it are waiting
  (on arriving home, or on a delivery while home), rate-limited by the existing pending slot; it never preempts a
  person speaking in reach.
- **Memory renderers** (`memory/render/messages.py`): `message-read` ("Bob wrote to me (sent Day 3): «…»") and
  `message-sent` ("I wrote to Bob: «…»"), consolidating into L1–L3 with provenance (the fact id).
- **Recall attribution:** a read letter is a line *said to me* and citable; my own sent letter is `mine`, not citable,
  traced like my spoken lines (B2-compatible).

## 6. Rule and motivated controllers

- `rule`: two optional policies per class, both **off** by default so existing worlds behave identically:
  `read_mail` (at home, take the read offers) and `answer_letters { within: "2d", reply: "Thank you for your
  letter." }`. **Replies never quote the incoming body** (avoids #740's echo), so scripted arms never relay content
  by letter; content travels by letter only from LM seats or a scheduled act. Consistent with T2's design.
- `motivated`: envelopes waiting at home raise a "read" option; an unanswered letter older than `within` raises a
  "reply" option; utilities come from the decision list; no hidden state beyond what the observation discloses.
- **Scheduled sends are not designed here.** Sending a letter at a given time is one case of the shared
  **scheduled acts in decision lists** capability the MA-3b lane is designing (it began as `announcer`, #799);
  `send-message` is an ordinary act and needs nothing from this pack to be scheduled.

## 7. Ownership, dependencies, mutual exclusion

- **Owns:** `Mailbox` (on home Places), `Correspondence` (on Persons), the `delivery` Process kind, the configuration,
  and the facts `postage-requested`, `message-sent`, `message-not-sent`, `letter-delivered`,
  `message-undeliverable`, `message-read`.
- **Reads, never writes:** the home of each Person (the existing home component), `economy`'s disclosed wallet (only
  when postage > 0), `naming` for display names. Optional dependencies, refused at composition when a configured
  feature needs one that is missing.
- **Others own, and answer:** `economy` owns `postage-paid`, `postage-refused` and the money. `relationships` may
  subscribe to `message-read` for familiarity (`message_familiarity`, default 0), in its own PR (MSG-c); it moves
  **familiarity only**; regard stays driven by invitations and talk (G-5).
- **Mutual exclusion with `talk`:** separate acts, facts and requirements; neither stands in for the other. A `talk`
  out of reach stays `TooFarAway`, never becomes a letter; a letter is never rendered as speech. One consult chooses
  one act. Face-to-face conversation stays the only synchronous channel in r1 (ruling Q3). A sleeping person cannot
  act, as for every act.

## 8. Persistence, restart, replay

- Every change is a fact; `Mailbox` and `Correspondence` are reductions of the log, rebuilt on replay.
- A letter in transit is a running `delivery` Process in the snapshot with its wake in the schedule: a restart before
  `deliver_at` wakes it then and decides then; after it, the delivery or return is already recorded.
- `deliver_at` is recorded in `message-sent`; replay never draws again.
- A sleep-until night advance (N2) wakes due deliveries in order, like any Process end; letters arriving outside
  `post_hours` cannot occur, since `deliver_at` is always inside them.

## 9. What it touches

| Pack / layer | Change | PR |
| --- | --- | --- |
| `systems/messages` (new) | the pack | MSG-a |
| `economy` | `postage-requested` subscription, `postage-paid` / `postage-refused` answers (used only when postage > 0) | MSG-a (own commit) |
| `notices`, `conversation` | **none** (README cross-link only) | MSG-a |
| `relationships` | optional `message_familiarity` | MSG-c |
| cognition (`render`, `retrieve`, `prompt`, `choice`, `triggers`) | renderers; `inbox` 800 B with L0 800 / L3 1 000; situation lines; `message` act; `mail` trigger | MSG-b |
| `rule` / `motivated` | `read_mail`, `answer_letters`, read and reply options | MSG-c |
| clients (2D, 3D) | the mailbox at home and a "Write a letter" action, generated from affordances and the observation | MSG-d |
| MCP agent | `send-message` and `read-message` are ordinary acts | MSG-b (one test) |

## 10. Research uses

- **T2 (diffusion):** a remote-channel arm seeds news by letter and compares spread through talk against letters with
  their day-scale delays; the channel-cut placebo extends to "letters off" (the pack removed). Letter ids make a
  diffusion path reconstructable from the log.
- **T1 (ties at a distance):** with `message_familiarity > 0`, familiarity can grow between people who rarely share a
  Place; measured as the share of familiarity growth from `message-read` versus `spoke`. Regard is not moved by
  letters (§7).
- **Export:** `mineworld perceived --json --person P` lists P's `message-read`, `message-sent`,
  `message-not-sent` and `message-undeliverable` (presence's audience rule includes every `Entities` fact naming P,
  `systems/presence/src/audience.rs`; pinned for notices by `tools/cli/tests/notices.rs`
  `audience_through_perceived`). `letter-delivered` is `SystemInternal` and appears in no person's export; a study
  reads it from the save's log. MSG-a adds the export test.
- **Seeds:** the far-delay function is per world copy (§3.2).
- Both remain removable: the same world without the pack is the baseline arm.

## 11. Removability

A world without `messages` is valid and unchanged: no act or offer, no prompt section or situation line, no trigger,
no client panel, and `economy` behaves as today. Composition refuses only a world whose configuration needs what it
lacks (postage > 0 without `economy` or a payee).

## 12. PR plan, tests and acceptance (each a PR under Structured Coding after freeze)

1. **MSG-a — the pack (and `economy`'s commit).** Integration tests, all through the real server path:
   - create world → send a local letter → restart while in transit → advance → delivered to the home mailbox at
     `sent_at + 1d` inside post hours → the recipient away from home perceives nothing → walks home → sees the
     envelope → reads → `message-read` with the body → persist → restart → `Mailbox` and `Correspondence` identical;
   - `read-message` away from home is refused `TooFarAway` and records nothing;
   - a far letter (two postal areas): `deliver_at` within `[2d, 5d]` and inside post hours, identical across a
     restart and across replay; the same `seed` gives the same delays, a different `seed` different ones;
   - postage 0: no `postage-requested`, no `economy` fact;
   - postage US$0.82: paid before sending (`money-transferred` with `Entities{payer, payee}`, then `message-sent`);
     a sender with US$0.50 is refused `cannot-pay` and nothing is recorded; a world with postage and no payee is
     refused at composition;
   - group letter: recipients in two homes, each home's mailbox gets one entry, each recipient sees `to[]`;
   - returns: a recipient who dies in transit → `message-undeliverable { died }` to the sender; a full mailbox →
     `mailbox-full`;
   - every refusal by name; `over-daily-limit` at the 21st letter in 24 h;
   - export (`perceived --json`) for sender and reader;
   - removability: the same world without the pack is valid and its history is unchanged.
   - mailbox privacy (F1): with two residents of one home and a visitor present, each resident's observation lists
     only the envelopes addressed to them; the housemate and the visitor see none of the other resident's envelopes;
     the resident away from home sees none; and across the whole run **no observation of anyone carries a letter
     body** (a scan of every observation frame for every body text);
   - id allocation (F2): a vector where letter 1's postage is refused (`postage-refused`, forced in a test world
     whose economy refuses) and letter 2 is then sent: letter 2's id is `(sender, 2)`, not `(sender, 1)`, and both
     ids are stable across a restart and replay; with postage 0, ids advance at `message-sent`;
   - Planted mutants each caught: reading allowed away from home; delivery decided at dispatch instead of at the
     wake; the draw keyed by a counter that is not persisted; postage moved by `messages`; a letter sent before
     `postage-paid`; **the raw `Mailbox` component disclosed in observations** (F1); **`n` advanced at
     `message-sent` only, so a refused postage reuses its id** (F2).
   - `ARC-` decision record.
2. **MSG-b — cognition.** Renderers; `inbox` with the new budgets (a test that the six sections sum to 6 000 bytes);
   situation lines and their bounds; the `message` act and `mail` trigger; prompt goldens; scripted stubs; the MCP
   agent test.
3. **MSG-c — controllers and relationships**, each default-off: `read_mail`, `answer_letters` (a test that a reply
   never quotes), the motivated options, `message_familiarity` (familiarity only).
4. **MSG-d — clients.** 2D and 3D mailbox at home and the write action, from affordances only; client tests.

MSG-a and MSG-b are the MVP of the feature; MSG-c and MSG-d follow.

## 13. Questions and the operator's answers

| # | Question | Answer (2026-12-09) |
| --- | --- | --- |
| **Q1** | New `messages` pack, or extend `notices`? | **New pack.** |
| **Q2** | Which sections give up the inbox's bytes? | **Inbox 800 B; L0 1 000 → 800; L3 1 600 → 1 000.** |
| **Q3** | Channels in r1? | **Letters to a home mailbox only**, plus face-to-face conversation; text, phones and calls later. |
| **Q4** | Read at home, or anywhere? | **Only at home**; the mailbox belongs to the home Place. |
| **Q5** | Delivery time and sources? | **1 day local, 2–5 days far**, sources re-checked (§3.2). |
| **Q6** | A phone by default? | **Dropped** with text (Q3). |
| **Q7** | How postage is paid? | **Paid before sending**, no `postage-due`; `cannot-pay` refusal; `economy` settles and answers; **default 0**, US$0.82 a cited reference. |

## 14. Revisions

- **r2** (red team `_reviews/798-20261209.md`): R1, delivery by an owned `delivery` Process deciding at its wake;
  R2, the pure seeded draw (`happenings` pattern), the seed the world's; N1, a declared payee Organization and a
  non-public settlement; N2, settlement in the same dispatch cascade; N3, the binding byte bounds and the counted
  situation list; CC visibility; `answer_messages` never quotes; familiarity only; presence export; scheduled sends
  left to the shared capability.
- **r3** (nits of the r2 re-check): N4, ids `(sender, n)` from a persisted per-sender counter; N5, the bound on
  in-flight deliveries tied to `per_day`; N6, `left` reserved until A-1/G-18.
- **r4** (operator rulings 2026-12-09): letters only (text, phones and the `device` need removed; `channel` kept as
  a one-value enum); the mailbox is a component of the home Place, arrival is `SystemInternal`, envelopes show only at
  home, and `read-message` requires the reader's home Place; delivery 1 day local / 2–5 days far with postal areas and
  post hours, sources re-checked (39 CFR §121.1; the 2025 USPS final rule); postage paid before sending through
  `postage-requested` → `economy` settles and answers `postage-paid` / `postage-refused` → `message-sent` only on
  success, default postage 0 with no round-trip; `postage-due` removed; the inbox is `message-read`; budgets L0 800 /
  L3 1 000 / inbox 800; the `mail` trigger replaces the `message` trigger; reading is an offer; tests and acceptance
  rewritten to match (§12). The delivery Process, the SplitMix64 seed and everything else reviewed are unchanged.
- **r5** (red team on r4, text fixes): F1, the Mailbox is projected per observer (own envelopes, only at that home,
  never a body), with privacy tests and a raw-disclosure mutant; F2, `n` advances at the first fact naming the id
  (`postage-requested`, or `message-sent` at postage 0), so a refused postage never reuses `(sender, n)`, with a
  vector and a mutant.
- **r6, operator-ruled amendments 2026-12-09** (relayed by the coordinator, on MSG-a's start-up stop, §16):
  - **S1(a):** a Person's home comes from a small **`home` System Pack**, designed, frozen and merged as its own
    prerequisite PR. `messages` reads it as an **optional dependency**; a person without a home is covered by
    the existing `recipient-unreachable` (at send) and `no-home` (at delivery). The "existing home component"
    of §7 and §15 is replaced by this pack's component. **MSG-a resumes only after the `home` pack merges.**
  - **S2(a):** `PostageRequested` (owner still `messages`) lives in a tiny shared crate holding only that type,
    added by an explicit workspace-member line, so `economy` and `messages` both depend on it without a Cargo
    cycle (`ARC-28` item 3 kept). `economy`'s change in §9 gains that one Cargo line.
  - **S3:** the body's NFC normalization adopts `unicode-normalization`, with a `DEP-` record in
    `docs/decisions/`.
  - **`max_body_bytes`:** accepted as an optional key of `configure/messages.yaml` with the default 4 000.
  - **Q9 (with the `home` pack freeze):** `messages` discloses to an observer, for each person the observer
    knows, one boolean **`has-postal-address`**, computed from `home_of`; never which home, never housemates.
    It promises an address, not delivery: a full mailbox or a death stays a `message-undeliverable` return.
    MSG-b's "People I can write to" reads this record.
  - **Q10 (with the `home` pack freeze):** a sender without a home has as **postal origin the Place the
    letter is posted from**, like a postmark; locality (§3.2) compares that Place's postal area with the
    recipient's home's. `messages` reads the sender's current Place through presence's published API
    (`mineworld_presence::Presence`). *Dependency check (audit 2026-12-09):* presence is **not** in §7's
    dependency list, and `messages` does not exist yet, so nothing declares it. `messages` already needs
    presence's current Place for the at-home envelope projection, the read offers and this origin, and links
    `mineworld-presence` for `PerceptionProvider` as every pack does; it declares
    `depending_on([PresenceSystem::ID])`, as `conversation` and `economy` do
    (`systems/conversation/src/system.rs`, `systems/economy/src/system.rs`). A bounded consequence of Q10, not
    a further change.

## 15. Execution contract

**Authority.** This document, frozen at r5. Read it in full first, then: `CLAUDE.md`, `docs/ENGINEERING_RULES.md`,
`docs/ENGINEERING_STANDARDS.md`, `docs/CORE_CONCEPTS.md` (§584 spatial requirements, Process), `docs/decisions/ARC-115.md`
(the `notices` precedent), `systems/notices/` and `systems/happenings/src/draw.rs` (patterns), `systems/economy/README.md`
and `systems/conversation/README.md`. No other document widens scope.

**Dependencies.**
- **On main already:** the kernel's owned Processes (`start_process`, `wake`), `Visibility::{Entities, SystemInternal}`,
  `SpatialRequirement::Specific(PlaceId)`, presence's audience rule, `economy`'s wallets and `money-transferred`, the
  home component.
- **#799 (shared scheduled acts in decision lists, MA-3b lane):** a relation, not a prerequisite. This pack does
  **not** depend on #799: MSG-a defines `send-message` as an ordinary act. #799's adapter for scheduled
  `send-message` depends on **MSG-a's** published act type and payload; it can be built once MSG-a merges, and
  nothing in MSG-a may change shape to suit it without the operator. If #799 freezes first and names a
  `send-message` payload, MSG-a uses exactly §3's payload and reports any difference to the coordinator before
  either side changes.

**Base and ownership.** Each PR from current `origin/main`, its own branch and worktree under
`/Users/yuema137/mineworld-worktrees/` (never `/tmp`), held by one session: `mvp1/pr-msg-a-pack`,
`mvp1/pr-msg-b-cognition`, `mvp1/pr-msg-c-controllers`, `mvp1/pr-msg-d-clients`. MSG-b, MSG-c and MSG-d start after
MSG-a merges (they read its facts and components). Squash merges.

**Commits.** Each commit tracks **implementation**, **deterministic validation** and **LLM logic review** as
separate items, each `[x]` only with its evidence, or `N/A` with the audited reason. One never completes another.

*MSG-a (the pack, and economy's own commit):*
- **a1** configuration and composition: `configure/messages.yaml` parsing (letter block, postal areas, seed,
  postage, payee, bounds), the composition refusals (`postage-payee-missing`, `postage-needs-economy`); unit tests
  only where they pin parsing errors by name.
- **a2** `send-message`: the refusals in §3's order through one function for offer and dispatch; `Correspondence`
  with `issued` advanced at the first fact naming the id (F2); `message-sent` at postage 0.
- **a3** delivery: the `delivery` Process, the pure SplitMix64 far draw and post hours, `wake` deciding per
  recipient (`letter-delivered` into the home's `Mailbox`, or `message-undeliverable` `died` / `no-home` /
  `mailbox-full`; `left` reserved), the per-observer envelope projection (F1), `read-message` with
  `Specific(home)`, `message-read`.
- **a4** `economy` (own commit, reviewed as economy's change): the `postage-requested` subscription settling in the
  same cascade with `money-transferred` (`Entities{payer, payee}`) and answering `postage-paid` / `postage-refused`;
  `messages` entering delivery only on `postage-paid`, else `message-not-sent`.
- **a5** integration tests of §12 item 1, the `perceived --json` export test, removability, the `ARC-` decision record,
  the pack README (human orientation, links to this design).

*MSG-b (cognition):* **b1** renderers (`message-read`, `message-sent`); **b2** `retrieve.BUDGETS`: `inbox` 800 B, L0
800, L3 1 000, with a test that the sections sum to 6 000 B; **b3** situation lines (envelopes 4 / 200 B at home only,
people 12 / 400 B) and the prompt-size test; **b4** the `message` act with `reply_to` and the `mail` trigger; prompt
and schema goldens; scripted stubs; the MCP agent test.

*MSG-c (controllers, relationships), each default-off:* **c1** `rule` `read_mail` and `answer_letters` (a test that a
reply never quotes); **c2** `motivated` read and reply options; **c3** `relationships` `message_familiarity`
(familiarity only), its own commit reviewed as relationships' change.

*MSG-d (clients):* **d1** 2D mailbox at home and write action; **d2** 3D the same; both generated from affordances and
the observation, no rule in a client; client tests.

**Planted mutants (each must be caught by a named test, recorded in the PR evidence).**
- MSG-a: reading allowed away from home; delivery decided at dispatch instead of at the wake; the draw keyed by an
  unpersisted counter; postage moved by `messages`; a letter sent before `postage-paid`; the raw `Mailbox` disclosed
  in observations (F1); `n` advanced only at `message-sent` so a refused postage reuses its id (F2); a far delay
  outside `[2d, 5d]`; a delivery outside post hours.
- MSG-b: the inbox section over 800 B; the section sum over 6 000 B; envelopes shown away from home; a sent letter
  citable as a recall.
- MSG-c: a rule reply that quotes the incoming body; `message_familiarity` moving regard.
- MSG-d: a client deciding reachability or reading itself (a client-side rule).

**Checks.**
- **Local, through the slots** (`/Users/yuema137/mineworld-worktrees/cast-slots/with-slot.sh`, respecting
  `cast-slots/PAUSE`), the smallest sufficient set: `cargo fmt --check`, `cargo clippy -p <touched crates> --tests -D
  warnings`, `cargo test -p mineworld-messages` and the touched crates' tests; for MSG-b, ruff, pyright (strict) and
  the impact-selected pytest set. No local full-workspace runs while other lanes are busy.
- **Remote:** each PR runs `fast` plus the tests its change reaches (`scripts/ci_impact.py`), on the exact head.
  **Never** the `milestone` label on these component PRs. Record local and remote results separately; a test not run
  is not a pass.
- **Platforms:** macOS, Linux and Windows through CI; anything time- or socket-sensitive is checked on Windows CI
  before ready.

**Spending.** **$0.** No paid model or API call in any PR: tests use scripted models and recorded cassettes; no live
LM gate is part of this feature's acceptance.

**Review.** Each PR gets the independent red team and the coordinator's own review with a planted mutation caught,
before merge; reviews evaluate debt, boundaries, readability, robustness, oversized functions/files and coupling,
per `CLAUDE.md` §3.4.

**Stop conditions (stop the dependent action and go to the coordinator with evidence and the smallest revision).**
- Any change to a frozen fact, field, refusal name or order, visibility, bound, budget, ownership, or the acceptance.
- `economy` or `relationships` needing more than the change §9 names.
- A kernel change of any kind (none is expected: Processes, visibilities and spatial requirements exist).
- A need for a live LM call or any spend.
- A conflict with #799's `send-message` payload.
- A test that can only pass by loosening an assertion this design states.

**Lane rules.** No `sed -i`, no inline `python -c`, no heredocs, no `curl`; scripts and commit messages are files.
Never push `main`, never force-push, never merge, never tag. One push per review round unless the coordinator says
otherwise.

## 16. Progress and evidence

- 2026-12-09: frozen at r5 (this commit). Implementation not started.
- 2026-12-09, MSG-a implementation session (worktree `impl-msg-a`, branch `mvp1/pr-msg-a-pack` from
  `origin/main` e40c664a1 merged with `docs/messages-design` e7ba1c2bd). **STOPPED before a1 on §15 stop
  conditions.** No production code written. The start-up audit found two false premises in the frozen design
  and one dependency the design implies but does not record.

  **S1. No home component exists (stop: a central assumption is false; resolving it changes ownership).**
  - *Previous assumption:* "Reads, never writes: the home of each Person (the existing home component)" (§7);
    §15 lists "the home component" as on main already.
  - *Audit evidence:* no component, relation, section or attribute names a Person's home anywhere in
    `systems/`, `contracts/`, `kernel/`, `worldpack/`, `authoring/` or `cognition/` (searched `home`,
    `residence`, `household`, `lives`, `dwelling`). What exists: `sleep` treats any Place tagged `residential`
    as somewhere to sleep (`systems/sleep/src/place.rs`, not per Person); `motivated` gives a Place the role
    Home from configured tags (`cognition/motivated/src/considerations.rs` `role_of`, not per Person); people's
    schedules carry a free-text segment label `home` (`worlds/*/people/*.yaml`, a world's own word, e.g.
    `{ place: apartments, label: home }`). `CORE_CONCEPTS.md` names `PersonMovedHome` only as an example
    event.
  - *Consequence:* `recipient-unreachable`, the `Mailbox` on the home Place, `read-message`'s
    `Specific(home)`, `no-home` returns and postal locality (the sender's and recipient's homes) all need a
    per-Person home Place that no pack owns. Choosing who owns "home" and how a world authors it is an
    ownership and ontology decision.
  - *Options:* (a) a small `home` (or `residence`) System Pack, its own PR first: `Home { place }` on a
    Person from a person-file section, genesis only in r1, `messages` reading it as an optional dependency
    (generic; `sleep` and `motivated` could later read the same); (b) `messages` owns a mailing address of its
    own: a `messages: { address: <place> }` person-file section and a `MailingAddress` component, scoped to
    post so it does not claim the ontology word "home"; (c) derive it from the schedule label `home` or the
    `residential` tag: rejected, a free-text label and a non-personal tag.
  - *Recommendation:* (a), as the ontology-correct and reusable concept; (b) is acceptable if the operator
    prefers no new pack now.

  **S2. Crate cycle between `messages` and `economy` (stop: the honest fixes change structure or ownership).**
  - *Audit evidence:* `messages` must read economy's `Wallet`/`balance` for the `cannot-pay` precondition
    (§3.3 step 1) and decode economy's `postage-paid`/`postage-refused` (§3.3 step 4), so
    `mineworld-messages` depends on `mineworld-economy`. `economy` must decode `postage-requested`, a
    `messages` fact (§4, §7), and `ARC-28` item 3 requires decoding through the owner crate's published type
    ("a local mirror of another pack's payload is refused in review"), so `mineworld-economy` would depend on
    `mineworld-messages`. Cargo refuses the cycle.
  - *Options:* (a) a vocabulary crate for the postage request, e.g. `systems/messages/postage`
    (`mineworld-messages-postage`), holding `PostageRequested` with `OWNER = messages`; `economy` and
    `messages` both depend on it; one explicit workspace-member line (the `systems/*` glob does not reach a
    nested crate). Ownership, facts and `ARC-28` are unchanged; `economy`'s change gains one Cargo line
    beyond §9. (b) Make `postage-requested` economy's vocabulary stated by `messages` (`ARC-26`): changes the
    frozen ownership and forces a declared dependency on `economy`, breaking the optional dependency and
    removability with postage 0. (c) Drop the wallet precondition: changes the frozen `cannot-pay` refusal.
  - *Recommendation:* (a).

  **S3. NFC normalization needs a new dependency (recorded for the operator's confirmation).**
  - §3 requires the body "NFC-normalized". No Unicode normalization exists in the workspace or `Cargo.lock`.
    The reuse path is to adopt `unicode-normalization` (MIT/Apache-2.0, pure Rust) with a `DEP-` record, per
    `REUSE_POLICY.md`; the alternative is to drop NFC from r1.

  **Bounded note (no decision needed):** §3 names `max_body_bytes` (default 4 000) but §3.1's YAML omits it;
  the implementation would accept it as an optional configuration key with that default.

  **Not a conflict:** #799 (`pr-scheduled-acts.md` on `impl-sa-scheduled`) defers `send-message` to "#798,
  with fields from that pack's own types"; it names no payload that differs from §3.
- 2026-12-09: **operator ruled on S1–S3** (recorded as r6 in §14): S1(a) a separate `home` pack first, read as an
  optional dependency; S2(a) a shared crate holding only `PostageRequested`; S3 adopt `unicode-normalization`
  with a `DEP-` record; `max_body_bytes` optional, default 4 000. With the `home` pack freeze, Q9
  (`has-postal-address` disclosure) and Q10 (a homeless sender's postal origin is the posting Place; presence a
  declared dependency) were added to r6. **MSG-a is WAITING for the `home` pack to
  merge**; then main is merged into `impl-msg-a` and a1 begins. Worktree kept, branch not pushed.
- 2026-12-09: **HOME-a merged (#808, 672c2003c)**; main merged into `impl-msg-a` (a3adb532c). MSG-a implemented.

  **Files.** `systems/messages/postage/` (`mineworld-messages-postage`: `MessageId`, `PostageRequested`, owner
  `messages`; explicit workspace member); `systems/messages/` (`mineworld-messages`: `src/{lib, system,
  configuration, timing, body, action, judge, delivery, post, event, component, codec}.rs`, tests `letters`,
  `postage`, `refusals`, `privacy`, `removable`); `systems/economy/src/postage.rs` + 4 lines in `system.rs`
  (version 5 → 6) + one Cargo line; `systems/installed`; `tools/cli/tests/messages.rs`; `ARC-389`, `DEP-167`,
  index; `MODULE_SPEC.md` (configure/messages.yaml); READMEs; generated reference.

  **Commit mapping (bounded deviation).** The planned a1–a5 are committed as: C1 = a4's economy half with the
  postage crate (economy's own commit); C2 = a1 + a2 + a3 + a4's messages half (the pack: one crate whose
  `system.rs` dispatches all of them, so intermediate states would be throwaway code); C3 = a5 (CLI export test,
  `ARC-389`, `DEP-167`, MODULE_SPEC, READMEs, reference). Each commit lists its implementation, validation and
  review below.

  **Implementation decisions recorded (bounded, within the frozen scope):**
  - *Configuration reaches the world as `messages-configured`* (SystemInternal genesis fact, `ARC-61` item 8),
    reduced into a never-woken `messages-post` Process — the standard configured-pack mechanism (`notices-configured`,
    `currency-declared`); not a fact any person perceives.
  - *Postage in minor units.* `letter.postage.amount` is a decimal in the currency's major units; economy's currency
    has a name, symbol and exponent but no ISO code, so `currency` names it by name or symbol. The post converts once
    both `messages-configured` and economy's `currency-declared` are reduced (either order); a mismatch is refused at
    genesis as `postage-currency-mismatch`. Economy's API is unchanged (no currency reader added).
  - *Composition refusals.* `postage-payee-missing` is the decoder's refusal (and the genesis reduction's, for a payee
    that is not an Organization); `postage-needs-economy` is the loader's `requires` (economy) and, for a world
    composed without the loader, the genesis reduction's (economy declares no component).
  - *The pending letter.* `postage-requested` carries only `{letter, payer, payee, amount}` (§4), so the letter
    itself is held by its `delivery` Process, started at dispatch in the same cascade with expected end
    `deliver_at`. Economy's `postage-paid` makes `messages` state `message-sent` from it; `postage-refused` ends it
    and states `message-not-sent`. The cascade is atomic (kernel `reduce`, generation order verified in
    `kernel/src/dispatch.rs`), so no Process outlives a refused postage.
  - *The wake writes the Mailbox* beside its `letter-delivered` facts (the body is in the Process state, not in
    `letter-delivered`); replay re-executes the advance, so the Mailbox is reproduced (`verify` passes).
  - *A letter is local only when every recipient's home is in the origin's area*; one `deliver_at` per letter.
  - *Far delay within [min, max] and inside post hours (§12).* The drawn instant is moved to the next opening; when
    that passes `sent_at + max`, the last post-hours instant at or before `sent_at + max` is used (always ≥ min for
    the defaults). Without this, §3.2's "moved to the next opening" could exceed 5 days, contradicting §12.
  - *`per_day`* counts `Correspondence.recent` (send times of the last 24 h, pruned at each send): a third field on
    `correspondence`, disclosed to its owner only.
  - *`unknown-reply`*: `reply_to` must name a letter in the sender's `unanswered` list.
  - *`read-message` refusals*: `no-such-letter` for a letter not waiting for this reader (says nothing about anyone
    else's letters), then the home requirement (`TooFarAway` / `PreconditionFailed` without a position).
  - *A duplicate recipient, a dead person, or an id that is not a Person* is `recipient-unknown`. A body with a control
    character other than a line break or a tab, or blank, is `body-invalid`.
  - *Q9 record* `postal-addresses { known: [{ person, has-postal-address }] }` about the observer, from
    relationships' `knows` edges read by relation id (relationships will hear `message-read` in MSG-c, so this crate
    must not depend on it); omitted when the observer knows nobody.
  - *Letters waiting* are disclosed as `letters-waiting { envelopes: [{id, from, sent_at}] }` about the observer, only
    at home; the raw `mailbox` component is never returned by `discloses`.
  - *F2 test vector, deviation in the vector, not the assertion.* Past the wallet precondition, economy can only be
    driven to refuse by a payee it cannot pay (destroyed), which stays unpayable, so letter 2 is refused too; the test
    pins letter 2's id `(ana, 2)` (the F2 property). Consecutive paid ids across restart and replay are pinned by
    `ids_advance_at_the_first_fact_and_survive_restart_and_replay`.
  - *Lane-rule slip:* one test-file rewrite was done with a `python3` heredoc (refusals.rs) instead of the Edit tool;
    it touched only that test file, and was not repeated.
  - *Review (size):* `system.rs` reached 570 lines; the reductions moved to `src/reduce.rs` (system.rs 388). Economy's
    `system.rs` (720 → 731, existing debt) grew by 11 lines only; its postage logic is its own `src/postage.rs`.

  **Commits.**
  - C1 `feat(economy): settle a letter's postage in the same cascade` (a4, economy's own).
    - [x] Implementation: `mineworld-messages-postage`; `economy/src/postage.rs` (`PostagePaid`, `PostageRefused`,
      `answer`); `system.rs` subscription, two `emitting`, one `react` branch, VERSION 6; Cargo line.
    - [x] Validation: exercised through the real economy by `messages/tests/postage.rs` (all 6 PASS): order and
      visibilities of `postage-requested → money-transferred → postage-paid → message-sent`, balances 918/82,
      forced `postage-refused`. Clippy `-D warnings` on economy PASS.
    - [x] Review: money moves only through `pay` (admit re-checked at reduction); the payment's audience is
      `Entities{payer, payee}`; no system dependency on messages; postage 0 states nothing economy hears.
  - C2 `feat(messages): letters delivered to a home mailbox and read there` (a1–a3, a4's messages half).
    - [x] Implementation: the crate as listed above; installed.
    - [x] Validation: `cargo test -p mineworld-messages` 24 PASS (6 unit, 18 integration); clippy `-D warnings` PASS;
      fmt PASS. Mutants below.
    - [x] Review: one judge for offer and dispatch; §3 refusal order; F1 projection; replay via `verify` in the
      lifecycle, far and id tests; no kernel change; no other pack changed but economy (§9) and installed.
  **Planted mutants (§15, MSG-a's nine), all CAUGHT** — patches, runner and logs in
  `/Users/yuema137/mineworld-worktrees/_evidence/msg-a/mutants/` (run on C2, 38a715936; clean run after: exit 0):

  | # | Mutant | Catching test | How |
  | --- | --- | --- | --- |
  | M1 | reading allowed away from home | `letters::reading_away_from_home_is_too_far_away` | `Accepted` instead of `TooFarAway` |
  | M2 | delivery decided at dispatch, not at the wake | `letters::a_recipient_who_dies_in_transit_returns_it` | no `died` return |
  | M3 | the draw keyed by an unpersisted counter | `letters::far_letters_take_two_to_five_days_inside_post_hours` | resume `ReplayDiverged` |
  | M4 | postage moved by `messages` | (compile) | `E0624`: economy's `Wallet::new` is private; the ownership gate holds statically |
  | M5 | a letter sent before `postage-paid` | `postage::postage_is_paid_before_the_letter_is_sent` | dispatch faults: `message-sent` refused by the id check |
  | M6 | the raw `Mailbox` disclosed | `privacy::each_resident_sees_only_their_own_envelopes_and_no_body_anywhere` | body found in a frame |
  | M7 | `n` advanced only at `message-sent` | `postage::a_refused_postage_spends_its_id` | letter 2 got `(ana, 1)` |
  | M8 | a far delay outside [2d, 5d] | `letters::far_letters_take_two_to_five_days_inside_post_hours` | a 102 754 s delay |
  | M9 | a delivery outside post hours | `letters::a_letter_from_posting_to_reading_survives_two_restarts` | `deliver_at` 09:00, not 10:00 |

  - C3 `test+docs(messages): the export through the real loader, ARC-389, the reference` (a5).
    - [x] Implementation: `tools/cli/tests/messages.rs` (a scratch Social Café with `home` and `messages`, alice and
      carol housed at the apartments; a save from the real loader; alice posts, carol reads two days later at home;
      `mineworld perceived --json` per person); `ARC-389`; `MODULE_SPEC.md` (configure/messages.yaml); READMEs;
      `docs/reference` regenerated (`configure.md`, `configure-messages.schema.json`, README); this ledger.
    - [x] Validation: `cargo test -p mineworld-cli --test messages` 1 PASS (alice's export lists `message-sent`;
      carol's lists one `message-read` whose body decodes to the text sent, and no `message-sent` or
      `letter-delivered`; bob's lists no letter fact; the save holds the `letter-delivered`); `--test reference` 9
      PASS (checked-in reference is what the build generates); `scripts/check_decision_ids.py` PASS (index
      current); clippy `-D warnings` on the test and installed PASS; `cargo fmt --all --check` PASS.
    - [x] Review: the export oracle is presence's audience rule run by the binary, independent of messages' own
      reporting; `letter-delivered` (SystemInternal) appears in nobody's export, as §10 states.

  **Local validation summary (exact-tree, before push).** PASS: `cargo test -p mineworld-messages` (24),
  `cargo test -p mineworld-cli --test messages` (1) and `--test reference` (9), clippy `-D warnings`
  (messages, messages-postage, economy, cli `messages` test, installed), fmt, decision index. NOT RUN locally
  (R-LOAD-1; CI on the exact head gates): economy's own suite, the full workspace, Windows/Linux. Spend: $0.

  **CI round 1 (#816, head b942864a7, run 48495561118): FAIL, one class.** 43 checks passed; every failing shard
  (`test 5/6`, `test-macos core 3/4`, `test-windows 8/8`, `removability-shard 3d 5/6` and `lm 5/6`, plus their
  aggregates) failed only `mineworld-acceptance::client_text::the_catalogs_are_complete_and_consistent`: the
  shared client catalogs had no `action.send-message` / `action.read-message` (AC-SET-4: every action code a pack
  sends has a label). *Diagnosis:* implementation omission (a new pack's actions need catalog labels; notices'
  precedent `action.publish-notice`). *Fix (C4):* the four labels (`…`, `….done`) in `en.po` and `zh_Hans.po`,
  `messages.pot` regenerated with `MINEWORLD_WRITE_POT=1`. *Validation:* `cargo test -p mineworld-acceptance --test
  client_text` 6 PASS locally. No assertion changed.

  **CI round 2 (head 6cf3c6a31): PASS** — 53 checks pass, none fail (PR comment on #816).

  **Red team (`_reviews/816-20261210.md`): PASS-WITH-NITS on condition C1.** One push (C5), with origin/main merged:
  - *C1 (Q10 untested):* `letters::a_homeless_sender_posts_from_where_they_are` — vic, homeless, posts from the
    street (town) to cy (local: day 1 10:00) and to dee (far, [2d, 5d]), then from the farm (country) to dee (local:
    day 1 11:00) and to cy (far). Mutant M10 (drop `.or_else(location)` in `delivery::origin`): see results below.
  - *N1:* `body-invalid` now goes through `refused()` (exact rejection with its detail, no facts, unchanged state);
    three adjacent-pair cases pin the order: unreachable + too large → `recipient-unreachable`; too large + unknown
    reply → `body-too-large`; blank + unknown reply → `body-invalid`. Mutant M11 (swap reachability and the body
    check in `judge.rs`): see below.
  - *N2:* a `far` window shorter than the post's daily closed time (`24 h − post_hours`) is refused at load
    (`letter.far: …`); `refusals::a_far_window_with_no_opening_is_refused_at_load` (2d/2d and 2d/65h refused, 2d/66h
    admitted, and four letters in that narrowest window land in [min, max] and in hours). `far_arrival`'s fallback is
    now unreachable for any admitted configuration.
  - *N3:* ARC-389, MODULE_SPEC and the README state the rolling 24 h window (and the N2 rule).
  - *N4:* `KNOWS_RELATION` (pub const, comment naming the owner) and `privacy::the_knows_id_is_relationships_own`,
    asserting it equals `mineworld_relationships::knows()`.
  - *N5:* process only (recorded above).
