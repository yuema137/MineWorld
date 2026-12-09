# PR design — `messages`: person-to-person messages over channels with real delivery (DRAFT)

**Status:** DRAFT r3, 2026-12-09 (r2 passed the red team with nits N4–N6, applied in r3). **Not approved; do not implement.** Revised after the red team's FAIL on R1 and
R2 (`_reviews/798-20261209.md`; §14 lists what changed). Needs the red team again, then the operator's freeze.
Branch for the design: `docs/messages-design`. Implementation branches are named at freeze (§12).

**Request.** The operator, 2026-12-09: "每个人应该都有inbox才对呀，就是得到各种信息 跟agent一样" ("everyone should
have an inbox, receiving all kinds of information, like an agent does") and "我们要做的尽量真实" ("make it as
realistic as we can").

**What exists today (audited on `origin/main` be60c2bec).**
- A Person's "inbox" is what that Person perceives: the facts presence's audience rule (`ARC-43`) puts into their
  perceived stream. The outside agent's inbox (`clients/agent/src/mineworld_agent/inbox.py`, step-27 §5.4) is the
  same thing, bounded, as an agent reads it. LM seats read the same stream through memory.
- `systems/notices` (`ARC-115`) delivers **public, time-limited notices on declared topics** to subscribers:
  `publish-notice` by listed publishers only, `Visibility::Entities(subscribers ∪ publisher)`, no spatial
  requirement, `per_day` rolling limit, lazy expiry. Memory renders `notice-published`
  (`memory/render/notices.py`).
- `systems/conversation` owns `talk` (same Place, within 3 m, target available) and `spoke` facts; a `conversation`
  Process spans one conversation. `relationships` reduces `spoke` into familiarity.
- **No person-to-person remote message exists**: no letter, text or call. `CORE_CONCEPTS.md` §584 and
  `ENGINEERING_RULES.md` already name `send message` (and `make phone call`) as actions that declare **no** spatial
  requirement.
- The kernel already has what delivery needs: owned Processes with an expected end (`SystemView::start_process`,
  then this System's `wake` at that instant; `kernel/src/view.rs`), persisted in the snapshot and the schedule.
  (`SystemView::defer` records a **pre-built** fact later and cannot decide anything at delivery time, so it is not
  used; R1.)
- The kernel exposes no random stream to Systems. The precedent for a seeded draw is `happenings`: a pure,
  counter-based draw from a `seed` in the pack's own configuration (`systems/happenings/src/draw.rs`, SplitMix64).

## 1. Reuse first: the models compared

| Model | What it gives | Verdict |
| --- | --- | --- |
| **W3C ActivityPub / ActivityStreams 2.0** (Recommendation 2018-01-23) | Every actor has an **inbox** (what it receives) and an **outbox** (what it sends); a client posts to its outbox, the server delivers to the recipients' inboxes; objects carry `to`, `cc`, `inReplyTo`, `published`. | **Borrow the model, not the stack.** Outbox = the sender's `message-sent` fact; inbox = the recipient's perceived `message-delivered` facts. No federation, JSON-LD or HTTP: delivery is perception, which presence owns (`ARC-43`), as `ARC-115` already ruled for notices. |
| **Internet Message Format (RFC 5322)** | `From`, `To`, `Date`, `Message-ID`, `In-Reply-To` threading; a message is immutable once sent. | **Borrow the fields**: `id`, `from`, `to`, `sent_at`, `reply_to`; immutability (a sent message is a fact). |
| A message broker (NATS, MQTT, Redis pub/sub) | Queues and fan-out. | **Declined**, for the reason `ARC-115` gave: it would hold world state outside the event log and outside replay. |
| Agent-simulation precedents (Generative Agents, AgentSociety-style message buses) | An LM-to-LM message channel. | **Declined as a model**: they pass messages between models outside a world's authority. Here a message is a world fact with a channel, a delay and a cost, so a world with no LM still has letters. |

Nothing mature is adopted as a dependency; the decision record (`ARC-` number at freeze) records both the borrowed
model and the declined stack, per `REUSE_POLICY.md`.

## 2. New pack, or an extension of `notices`? (compared honestly)

| | Extend `notices` | **New `messages` pack** |
| --- | --- | --- |
| Audience | Notices go to a topic's subscribers; a message goes to named recipients. Adding "a topic of one" bends `notices`' published/subscribed model and its refusals (`not a publisher`) into something else. | Recipients are named per message; no subscription. |
| Delivery | Notices are delivered at once and expire lazily. Messages need a **delay per channel** (deferred delivery) and **never expire**. | Owns deferred delivery and read state. |
| Privacy | A notice is public to its topic. A message is private to sender and recipients. | Private by construction (`Visibility::Entities{from, to…}`). |
| Ownership | `notices` would own two unrelated kinds of state (topics/subscriptions and mailboxes). | One owner per state (§7). |
| Removability | Disabling messages would mean configuring part of `notices` off. | A world without the pack stays valid; `notices` is untouched. |
| Cost | Reuses the pack's body codec and `per_day` window. | Re-uses the **patterns** (the `per_day` rolling window, body size checks, duration strings), not the code. A shared helper is extracted only if a third pack needs it (`ENGINEERING_STANDARDS` "no premature abstraction"). |

**Recommendation: a new `messages` System Pack.** Group messages to a topic stay `notices`' job (a public posting);
a message to several named people is a `messages` message with up to `max_recipients` recipients.

## 3. The act: `send-message`

```text
send-message { channel, to: [PersonId, …], body: { text }, reply_to: MessageId? }
```

- **Spatial requirement: none** (`SpatialRequirement { place: Any, within_range: None,
  requires_line_of_access: false, requires_target_available: false }`), exactly as `CORE_CONCEPTS.md` §584 states.
  The recipient may be anywhere, asleep, or in another conversation.
- **Recipients:** 1 … `max_recipients` (default 8) living Persons who are **reachable** on that channel (below).
  Not a topic; group broadcast to followers stays `notices`. Every recipient of a group message sees the whole `to[]`
  (as with CC); there is no blind copy in r1.
- **Body:** text, at most `max_body_bytes` (default 1 000 bytes for `text`, 4 000 for `letter`), NFC-normalized; no
  attachments in r1 (an item sent by post is `item-transfer`'s and a later amendment).
- **Offered incomplete** (no ready payload), as `notices` does, so a generic NPC never sends at random.
- **Refusals, by name, one function for offer and dispatch:** `unknown-channel`, `no-recipient`,
  `too-many-recipients`, `recipient-unknown`, `recipient-unreachable` (no address on that channel, e.g. no phone),
  `body-too-large`, `body-invalid`, `over-daily-limit`, `cannot-pay` (§3.2), `unknown-reply`, and
  `NoSupportedInteraction` for a sender who is not a living Person or a world without the configuration.

### 3.1 Channels (world configuration, realistic defaults)

```yaml
# configure/messages.yaml
channels:
  letter:
    delivery: { min: "1d", max: "5d", at: "10:00..16:00" }   # posted mail: delivered on a later day, in post hours
    cost: { amount: "0.82", currency: USD }                   # payable through economy (§3.2)
    per_day: 20
    needs: { address: home }                                  # the recipient has a home Place
  text:
    delivery: { min: "5s", max: "2m" }
    cost: none
    per_day: 200
    needs: { device: phone }                                  # both sides carry a phone (§3.3)
reachable: { default: [letter, text] }                        # who has which channel when their file says nothing
max_recipients: 8
seed: 20261209                                                # the delay draw's seed (world state, not --seed)
postage: { payee: post-office }                               # the Organization whose economy wallet receives postage
```

- **Delivery delay** is a pure draw, the `happenings` pattern (R2): `configure/messages.yaml` carries
  `seed: <u64>`, and the delay of message `id` (the pair `(sender, n)`, §4) is `min + (max − min) · u`, with
  `u = draw(seed, id, DRAW_DELAY) / 2^64` from SplitMix64's mixer over `(seed, message id, draw index)`; an `at`
  window then moves a letter to the next window opening. No draw depends on how many came before it. The result is
  recorded in `message-sent.deliver_at`, so replay never draws again. The mixer is a fourth copy of the weather /
  happenings function until follow-up F-WE-a-8 extracts it.
- **The seed belongs to the world, not to the run.** It is world configuration, not the server's `--seed`. All runs
  of one world copy share one delay function; a study that wants delays to vary across seeds uses world copies with
  different `seed` values (§10).
- **Defaults and their sources** (the cited values are inputs to freeze, re-read then):
  - letter cost: the USPS First-Class Forever stamp, **US$0.82** from 2026-07-12 (US$0.78 before), USPS newsroom
    release of 2026-04-09 ("USPS recommends new prices for July"), PRC approval 2026-05-27;
  - letter delay 1–5 days: the USPS First-Class Mail service standard (1–5 days), **to be confirmed** against USPS
    Postal Explorer at freeze (the search on 2026-12-09 did not return the standard itself);
  - text delay seconds to minutes: the regulator's SMS performance tests (IMDA Singapore, annual, reporting the
    share delivered within 15 s, 15 min and 12 h); r1 uses 5 s … 2 min, noted as an approximation;
  - `per_day` limits are capacity defaults, not real-world limits; a world tunes them.
- A world may declare other channels (a pneumatic tube, a courier) with the same four keys. The **catalog of keys**
  is closed (`delivery`, `cost`, `per_day`, `needs`); the channel names are the world's.

### 3.2 Cost, without owning money

`messages` never moves money (single ownership, `CLAUDE.md` §4.1). A channel with a `cost`:
- the act's precondition reads the sender's balance through `economy`'s **disclosed** balance component (read-only,
  declared as an optional dependency);
- dispatch emits `message-sent` **and** `postage-due { payer, payee, amount, message }`, which `economy` settles
  with its one money fact, `money-transferred`, the same pattern as `employment` emitting a wage due that `economy`
  settles. `economy` does not subscribe to `postage-due` today: that subscription is `economy`'s change, in its own
  commit, reviewed by its owner;
- **the payee (N1)** is an Organization the world declares (`postage.payee`, e.g. `post-office` in
  `organizations/`), with an `economy: { wallet }` section, so the postal account is economy state on a declared
  entity. A world with a costed channel and no such Organization is refused at composition (`postage-payee-missing`);
- **the settlement's audience (N1)** is `Visibility::Entities{payer, payee}`, never public: the amount would reveal
  that a letter was sent (`economy::pay` takes the visibility per call);
- **settled in the same dispatch cascade (N2):** `economy` handles `postage-due` as a subscriber within the cascade
  of the `send-message` request, before the next request is dispatched, exactly as it settles a sale. So the balance
  the precondition read is the balance it debits; an unpaid postage (`postage-unpaid`) cannot occur and is not
  designed;
- the alternative, **stamps as items** bought at a shop through the existing buying path and used up by sending,
  is more realistic but needs a "use up an item" request that `inventory` would own; it is **Q7**;
- in a world without `economy`, a channel with a cost is refused at composition (`cost-needs-economy`), naming what
  is missing. A channel with `cost: none` needs nothing.

### 3.3 Reachability ("needs")

- `address: home`: the recipient has a home Place (read from the `schedule`/home component if present; else
  refused at composition for that channel).
- `device: phone`: an item kind the world names (`inventory`'s holding, read-only). A person without one cannot
  send or receive texts: `recipient-unreachable`. A world that does not model phones writes `needs: {}`.
- A per-Person override (`messages: { reachable: [letter] }`) lets a world give someone no phone.

## 4. Delivery, the inbox, read state

**Facts (all owned by `messages`):**

| Fact | Visibility | When |
| --- | --- | --- |
| `message-sent { id, channel, from, to[], body, reply_to?, sent_at, deliver_at }` | the **sender only** | at dispatch |
| `message-delivered { id, channel, from, to[], body, reply_to?, sent_at, delivered_at }` | `Entities(deliverable to[])` | at `deliver_at`, from the delivery Process's `wake` |
| `message-undeliverable { id, recipient, reason }` | the **sender only** | at `deliver_at`, for each recipient who cannot receive it |
| `message-read { id, reader }` | the **reader only** | when the reader runs `read-message { id }` |

- **Delivery is an owned Process (R1).** Dispatch starts one `delivery` Process per message
  (`start_process` with expected end `deliver_at`; its state is the message). At `deliver_at` the kernel calls
  this System's `wake`, which **decides then**: each recipient who is still a living Person in the world receives
  `message-delivered`; each who is not gets the sender a `message-undeliverable { reason: died | left }` (a
  returned letter). The Process then ends. **`left` is reserved (N6):** it cannot occur until persons can leave a
  world mid-run (A-1, G-18); until then only `died` is produced, and no test expects `left`.
- **Message ids (N4).** A message id is `(sender, n)`: the sender's PersonId and `n`, the sender's count of
  messages sent, kept in the sender's own `Mailbox` (`sent: u64`) and incremented by the `message-sent` reduction.
  It is known at dispatch (the delay draw needs it before the fact is recorded, so the fact's own event id cannot
  serve), is persisted in the snapshot, and is rebuilt identically on replay, so the draw and `deliver_at` are
  stable across a restart. The draw key is the pair, mixed as two words.
- **Bound on in-flight deliveries (N5).** One `delivery` Process exists per message in transit, so their number is
  bounded by Σ over channels of `per_day` × the number of Persons × the channel's longest delay in days (for the
  defaults: letters 20 × people × 5, texts 200 × people × 2 min ≈ 0.3 × people). The `per_day` limits are therefore
  also the bound on live Processes: removing or raising them without bound needs another bound on in-flight
  deliveries, stated in the same change.
- **Outbox** = the sender's own `message-sent` facts; **inbox** = the recipient's perceived `message-delivered`
  facts, exactly as the agent's inbox is its perceived facts. No hidden queue: a message in transit is a running
  `delivery` Process in the snapshot.
- **Read/unread** is the recipient's own `Mailbox` component (owned by `messages`), a projection of the log:
  `unread: [MessageId]` (bounded, `unread_max` default 64, oldest dropped from the *unread list* only, never from
  the log) and `last_read_at`. It is disclosed **in that Person's own observation only**, like
  `ConversationHistory`.
- `read-message { id }` (no spatial requirement in r1; whether a letter must be read at home is **Q4**) marks it
  read and emits `message-read`. A rule controller marks a message read when its
  policy has acted on it (§6).

## 5. What the LM prompt shows (AC-10 bounded)

- **Trigger:** a new trigger kind `message` (beside `spoken_to`, `arrived`, `due`, …): one consult per delivered
  message addressed to the seat, rate-limited by the existing trigger pending slot; a message never preempts a
  person speaking in reach (the `spoken_to` trigger keeps priority).
- **Memory section `inbox`**, a new `retrieve.BUDGETS` entry: header "Messages I have not answered:", at most
  **6 lines / 800 bytes**, the **unread** messages newest first, each as
  `Day N HH:MM, <channel> from <name>: «<first 160 bytes>»`. **The byte bound binds (N3):** a full line is about
  200 bytes, so 800 bytes hold about **4 lines**; the 6-line cap only matters for short messages. Its 800 bytes come
  out of the existing 6 000-byte memory ceiling (`ARC-59`); which sections give them up is **Q2**. The ceiling does
  not grow, so AC-10's bound holds by construction.
- Read messages fall to ordinary memory: `message-delivered` and `message-sent` get renderers in
  `memory/render/messages.py` ("Bob texted me: «…»", "I wrote to Bob: «…»"), so they consolidate into L1–L3 like any
  fact, with provenance kept (the fact id).
- **The act schema** gains `message` beside `say`, `attempt`, `go`, `nothing`: `{"act": "message", "to": "<name from
  People I can write to>", "channel": "text", "words": "…", "recalls": [...]}`. The prompt lists "People I can write
  to" from the seat's own known people (L3) intersected with the channel's reachability.
- **"People I can write to" is bounded and counted (N3):** at most **12 names and 400 bytes** (names in L3 order,
  each with its channels, e.g. `Bob Achterberg (letter, text)`), cut at a whole name. It sits in the *situation*
  part of the prompt, not in memory, so it is counted wherever AC-10 and the prompt budget count the situation
  (the situation's own bound grows by these 400 bytes, stated in MSG-b's prompt-size test).
- **Recall attribution:** quoting a message line follows the existing recall rules (and B2's `{fact, quote}` when
  it lands): a delivered message is a line *said to me*; my own sent message is `mine`, not citable, traced like
  my spoken lines.

## 6. Rule and motivated controllers

- `rule` controller: a new optional policy `answer_messages { within: "4h", reply: "Thanks, got it." }` per class
  (default **off**, so existing worlds behave identically): a delivered message from a known person is answered on
  the same channel within the window and marked read. **Replies never quote the incoming body** (avoids #740's
  echo), so scripted arms never relay content by message: content travels by message only from LM seats or from a
  scheduled act (below). This is consistent with T2's design.
- `motivated` controller: `messages` contributes a need-free **obligation** signal: an unread message older than
  `within` raises a "reply" option with a utility the decision list configures; no hidden state beyond the
  `Mailbox` the controller reads from the observation.
- **Scheduled sends are not designed here.** Seeding news by letter or text at given times is one case of a
  shared capability, **scheduled acts in decision lists**, which the MA-3b lane is designing (it began as an
  `announcer` for scheduled `publish-notice`). `send-message` is an ordinary act, so it needs nothing from this pack
  to be scheduled once that capability lands.

## 7. Ownership, dependencies, mutual exclusion

- **Owns:** `Mailbox` (per Person), the `delivery` Process kind, the `messages` configuration, facts
  `message-sent`, `message-delivered`, `message-read`, `message-undeliverable`, `postage-due`.
- **Reads, never writes:** `economy`'s disclosed balance (optional), `inventory` holdings for `device` needs
  (optional), the home component for `address` (optional), `naming` for display names. Declared optional
  dependencies; a channel whose need cannot be read is refused at composition.
- **Emits for others to own:** `postage-due` (economy settles). `relationships` may subscribe to
  `message-delivered` to update familiarity (`message_familiarity`, default 0 so behaviour is unchanged until a
  world sets it): that is a `relationships` change in its own PR (MSG-c), owned there. It moves **familiarity only**;
  regard stays driven by invitations and talk (G-5).
- **Mutual exclusion with `talk`:** they are separate acts with separate facts and requirements and never stand in
  for each other: `talk` is never turned into a message when the listener is out of reach (the refusal stays
  `TooFarAway`), and a message is never rendered as speech. One consult chooses one act, so a seat cannot both speak
  and message in the same decision. A person in a `conversation` Process may still send a message (people text
  while talking); a sleeping person cannot act at all, as for every act.

## 8. Persistence, restart, replay

- Every state change is a fact; `Mailbox` is rebuilt from the log on replay (a reduction, like
  `ConversationHistory`). A message in transit is a running `delivery` Process in the snapshot, with its wake in the
  schedule: a restart before `deliver_at` wakes it at `deliver_at` and decides then; a restart after has the
  delivery (or the return) already recorded and the Process ended.
- The delay is recorded in `message-sent.deliver_at`; replay never draws again.
- A sleep-until night advance (N2) wakes due deliveries at their instants, in order, like any Process end.

## 9. What it touches

| Pack / layer | Change | PR |
| --- | --- | --- |
| `systems/messages` (new) | the pack | MSG-a |
| `notices` | **none**; README cross-link ("private messages: `messages`") | MSG-a |
| `conversation` | **none** | — |
| `economy` | subscribes to `postage-due` and settles it with `money-transferred` (its own commit, reviewed by its owner; Q7) | MSG-a |
| `relationships` | optional `message_familiarity` subscription | MSG-c |
| cognition (`memory/render`, `retrieve`, `prompt`, `choice`, `triggers`) | renderers, the `inbox` section, the `message` act and trigger | MSG-b |
| `rule` / `motivated` controllers | `answer_messages` policy, reply option | MSG-c |
| clients (2D, 3D) | an inbox panel and a "Write to…" action **generated from affordances and the observation**, no rule in the client | MSG-d |
| MCP agent | `send-message` and `read-message` are ordinary acts; the inbox already shows perceived facts | MSG-b (one test) |

## 10. Research uses

- **T2 (diffusion):** the pre-registered T2 (`research-plan-social-sim.md`, #770) measures diffusion through
  conversation; with `messages`, a **remote-channel arm** seeds news by letter or text and compares spread through
  in-person talk against remote channels with their delays; the existing channel-cut placebo extends to "remote
  channel off" (the pack removed). Message facts carry ids, so a diffusion path is reconstructed from the log.
- **Export:** `mineworld perceived --json --person P` lists `message-delivered` (and P's own `message-sent`,
  `message-read`, `message-undeliverable`) because presence's audience rule includes every
  `Visibility::Entities` fact that names P (`systems/presence/src/audience.rs`); `notices` relies on the same rule
  and `tools/cli/tests/notices.rs` (`audience_through_perceived`) pins it. MSG-a adds the same test for messages.
- **Seeds:** the delay function is per world copy (§3.1). Seeds of one run vary only what the run's `--seed`
  varies; a study varying delays across seeds needs world copies with different `seed` values.
- **T1 (ties at a distance):** ties maintained without co-presence: with `message_familiarity > 0`, familiarity
  can grow between people who rarely share a Place; the measure is the share of familiarity growth from
  `message-delivered` versus `spoke`. Regard is not moved by messages (§7).
- Both remain removable: the same world with the pack off is the baseline arm.

## 11. Removability

A world without `messages` is valid and unchanged: no act offered, no section in the prompt (the `inbox` section is
omitted when the observation carries no `Mailbox`), no trigger, no client panel. Composition refuses only a world
that configures channels with needs it cannot read.

## 12. PR plan (each a PR under Structured Coding after freeze)

1. **MSG-a — the pack.** `systems/messages`: configuration, `send-message` / `read-message`, refusals, the
   `delivery` Process (delivered or returned, decided at the wake), the seeded delay draw, `perceived` export test,
   `Mailbox`, `postage-due` (with economy's subscription in its own commit); integration tests: create world →
   send letter → restart while in transit → advance a day → delivered → persist → restart → mailbox identical; a
   recipient who leaves before delivery → returned; text delay; refusals; removability (the same world without the
   pack).
   `ARC-` decision record.
2. **MSG-b — cognition.** Renderers, `inbox` section within the 6 000-byte ceiling, `message` act and trigger,
   prompt goldens, scripted stubs; the MCP agent test.
3. **MSG-c — controllers and relationships.** `answer_messages` (rule), reply option (motivated),
   `message_familiarity` (relationships), each default-off.
4. **MSG-d — clients.** 2D and 3D inbox panel and write action, from affordances only; client tests.

MSG-a and MSG-b are the MVP of the feature; MSG-c and MSG-d follow.

## 13. Open questions for the operator

| # | Question | Recommendation |
| --- | --- | --- |
| **Q1** | New `messages` pack, or extend `notices`? | **New pack** (§2). |
| **Q2** | Which memory section gives up bytes for the 800-byte `inbox` section (the 6 000 ceiling stays)? | L0 1 000 → 800 and L3 1 600 → 1 000, or a smaller inbox (4 lines / 500 bytes) taken from L0 alone. |
| **Q3** | Channels in r1: `letter` and `text` only, or also `call` (a synchronous remote conversation, a Process with both parties busy)? | **letter + text**; `call` is a later amendment (it needs a remote `conversation` Process). |
| **Q4** | Must a letter be **read at home** (where it was delivered), or anywhere once delivered? | Realism says at home (the letter is in the mailbox); r1 recommends **anywhere** for simplicity, with a later `mailbox` Place amendment. |
| **Q5** | Default postage: US$0.82 (current Forever stamp) and the 1–5 day standard? | Yes, cited and re-read at freeze. |
| **Q6** | Does every Person get a phone by default (`reachable.default: [letter, text]`)? | Yes for modern-town worlds; a world can remove it. |
| **Q7** | Postage: `postage-due` settled by `economy` (a new economy subscription), or stamps as items bought at a shop and used up (needs an `inventory`-owned use-up request)? | **`postage-due`** in r1 (one new subscription in the money owner); stamps as items later if the operator wants buying stamps in play. |

## 14. Revision r2 (red team `_reviews/798-20261209.md`)

- **R1:** delivery is an owned `delivery` Process woken at `deliver_at`, which checks each recipient and states
  `message-delivered` or `message-undeliverable`; `SystemView::defer` is not used. §4, §8 updated.
- **R2:** the delay is a pure counter-based draw from `seed` in `configure/messages.yaml`, keyed by message id
  (`happenings` pattern); the seed is the world's, not `--seed`, with the research consequence stated (§3.1, §10).
- **N1:** the postal account is a world-declared Organization (`postage.payee`) with an economy wallet; settlement
  audience `Entities{payer, payee}`.
- **N2:** postage is settled by `economy` within the same dispatch cascade, so it cannot go unpaid.
- **N3:** the inbox's byte bound binds (about 4 lines at about 200 bytes); "People I can write to" is bounded to
  12 names / 400 bytes and counted in the situation.
- **r3 (nits of the r2 re-check):** N4, message ids are `(sender, n)` from a persisted per-sender counter; N5, the
  bound on in-flight delivery Processes is stated and tied to `per_day`; N6, `left` is reserved until A-1/G-18.
- Also: group recipients see `to[]` (CC); `answer_messages` never quotes; `message_familiarity` moves familiarity
  only; presence's export includes message facts (pinned by a test in MSG-a); scheduled sends are the shared
  scheduled-acts capability of the MA-3b lane, not designed here.
