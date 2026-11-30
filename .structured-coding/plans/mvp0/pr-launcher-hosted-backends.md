# Launcher amendment — packaged play may use a hosted (online) model, with the key from local config only, a mandatory spend cap, and rule fallback

## DESIGN FROZEN 2026-11-29 (operator approved in the primary session: every question answered as recommended)

**Ruled 2026-11-29 (operator, primary session):** every question below is answered as recommended.

```text
Design revision:        HB-20261129-2 (red-team FREEZE-AFTER-FIXES applied: _reviews/616-20261129.md; §7.3)
Merge order with #615:  implementation of this design merges before #615's SL-b (layered seats live), so no layered
                        seat ever runs on a hosted backend without the cap; the two design docs merge in either order
Effort:                 mvp0
Author:                 design lane (delegated Claude subagent), 2026-11-29, for the primary coordinator
Operator ruling:        2026-11-29, option A of Q-LB-1 (relayed by the primary coordinator; quoted in §0.1)
Amends (frozen):        pr-playable-dialogue-memory.md DM-20261127-3 — §0 Q-D1 ("talks to local Ollama"),
                        §3.1 ("the configured backend URL is loopback"), §3.4.1 (closed reason set:
                        `backend_not_loopback`), §4 invariant 12 ("No hidden cloud tier")
Decision record to change: docs/decisions/ARC-372.md (lands with #565) — Choice item 2, "every bound backend is on
                        loopback"; a dated amendment note, never a silent rewrite (§3.8)
Audit base:             origin/main @ ef370b48; #565 (mvp0/pr-dialogue-b) @ 200131d5; trial worktree
                        /Users/yuema137/mineworld-worktrees/trial-luna (trial/luna.toml, start-npcs.sh, spend.py)
Depends on:             #565 merged (it introduces supervised cognition, the profile, the status line and ARC-372)
Start condition:        this amendment FROZEN (Q-HB1 … Q-HB6 answered) AND #565 merged
Execution contract:     §8 (filled at freeze)
Lifecycle:              DESIGN FROZEN 2026-11-29 (Q-HB1 … Q-HB6 as recommended; operator: "几个问题都按照你的推荐来就行了，不用问我")
```

**Freeze notes (2026-11-29, primary).** Red-team re-check FREEZE-READY (`_reviews/616-20261129.md` addendum). Bounded
corrections carried into C2: (1) if actual usage exceeds the reserved worst case, settle at the actual cost and log
the violation — settlement never under-counts; (2) the framing-bound check also runs in the live gate AT-HB9, because
the committed cassettes come from local tokenizers.

**In one paragraph.** Today a packaged player can talk to a resident only through a local model: the supervised
cognition child's preflight refuses any backend that is not on loopback (`backend_not_loopback`). Tonight's trial
needed hand-written scripts to use OpenAI `gpt-5.6-luna`, including a dollar watchdog (`trial/start-npcs.sh`,
`trial/spend.py`). The operator ruled that the launcher may use hosted models, under three protections. This amendment
lets the supervised child bind an `https` hosted backend when (1) its API key comes **only** from the player's local
secrets file, and never reaches a save, log, cassette, status line or the launcher; (2) a **spend cap** and the
backend's prices are configured, a persistent spend ledger is below the cap, and every call is admitted only if its
worst-case cost still fits under the cap; (3) if the service is unreachable — at start or later — the residents are
driven by their rule controllers and the game never waits. The launcher itself still never reads the cognition
configuration and never names a model, endpoint, price or key; it only learns the new closed status reasons.

---

## 0. Ruling and questions

### 0.1 The operator's ruling (2026-11-29, session log of the previous coordinator)

The question put (in Chinese) and the answer:

> **A（推荐）：** 允许启动器接在线模型，并加三条保护：API key 只从你本机的配置文件读取，不写进存档或日志；必须先设好
> 花费上限才能启动；在线服务连不上时，居民自动改由规则驱动，游戏不会卡住。

Translation (English is authoritative for this document): "A (recommended): allow the launcher to use online models,
with three protections: the API key is read only from your local configuration file and is never written to a save
or a log; a spending cap must be set before it can start; when the online service cannot be reached, residents are
driven by rules automatically, and the game does not freeze." The coordinator relays the answer as **A**.

### 0.2 Questions for the freeze

| ID | Question | Options | Recommendation |
| --- | --- | --- | --- |
| **Q-HB1 [money]** | Over what period does the spend cap apply? | (a) lifetime of the spend ledger (cumulative until the player raises the cap or deletes the ledger); (b) per calendar month; (c) per run | **(a).** It is what the operator's own US$100 budget is, it cannot silently refill, and it is the simplest to prove. A monthly cap can be added later as a second, optional limit. |
| **Q-HB2 [money]** | Where do prices come from? | (a) the player writes `price_input_usd_per_mtok` and `price_output_usd_per_mtok` per hosted backend; (b) presets ship dated prices, overridable | **(a) required, no shipped price.** Provider prices change without notice; a stale shipped price under-counts and breaks the cap's meaning. The template shows where to read them, with the date. (b) can follow once a price-refresh process exists. |
| **Q-HB3 [money]** | Where does the cap live? | (a) the operator's cognition configuration (`[spend]`), checked by the cognition preflight; (b) the launcher's profile (`cognition-spend-cap-usd`), passed as a flag | **(a).** One owner for everything about the model (backends, budgets, prices, cap); the launcher stays ignorant of money and models (`LAUNCHER.md` §10). The launcher still enforces "no start without a cap" because the preflight refuses and the launcher then starts no child. |
| **Q-HB4 [scope]** | Is one spend ledger shared by all worlds of a player? | (a) one per player (`<user dir>/cognition/spend.sqlite`), untouched by `--fresh`; (b) one per world store | **(a).** Money is the player's, not the world's; `--fresh` must not reset spending. |
| **Q-HB5 [privacy]** | Must the player acknowledge that conversation text is sent to the online service? | (a) yes: a profile key `cognition-online = "yes"` is required for a hosted backend to be allowed; (b) no, documentation only | **(a).** Copying the template must never send private conversation off the machine by accident. The launcher logs the acknowledgement state, never the provider. What leaves the machine, and the wording the player acknowledges, are in §3.6. |
| **Q-HB6 [validation]** | May the implementer run one live hosted check? | (a) yes: ≤ 20 calls, ≤ US$0.50, `gpt-5.6-luna` (the trial's model), logged per call against the operator's US$100 total; (b) no, scripted/recorded only | **(a)**, as a separate gate after deterministic tests pass; recorded as INCONCLUSIVE, never PASS, if skipped. |

---

## 1. Audit

| Seam | Current behaviour | This amendment |
| --- | --- | --- |
| `supervised.py::_check_backends` (#565) | refuses any bound backend whose host is not loopback → `backend_not_loopback` | classify each bound backend: **local** (loopback) or **hosted** (any other host; `https` is already required by `config.py::check_base_url`); allow hosted under §3.2–§3.4 |
| `supervised.py::_check_model` (#565) | lists the local service's models (`registry.serves_model`), no inference | same listing for a hosted backend, with its key, bounded 10 s; unreachable/401/404 → `model_unavailable` |
| `secrets.py::resolve_key` | environment first, then `[secrets] env_file` | in supervised mode, for a hosted backend: **only** `env_file`; an environment variable of that name is ignored and a notice names the variable (never its value) |
| `secrets.py::check_env_file` | refuses group/other-readable files on POSIX | unchanged; plus: the file must not lie inside the bundle, a save, a world store or the logs folder |
| `backend/model.py::BackendFailure` | carries a typed reason and an HTTP status, never a body, header or URL (I-16) | unchanged; relied on: a provider's error body that echoes a masked key never reaches a log |
| `budget.py` | per-seat calls/hour and tokens/day; the SQLite ledger prunes rows older than 2 days (`KEEP_S`) | add a process-wide **spend** limit with its own never-pruned ledger (§3.3) |
| `gateway.py::ModelGateway.complete` | precheck → reserve → limiter → backend → charge tokens | precheck also admits the call's worst-case cost against the cap; charge actual cost |
| Status line (`cognition-supervised.md` §2, #565) | reasons include `backend_not_loopback`, `model_unavailable` | retire `backend_not_loopback`; add `spend_cap_missing`, `spend_cap_reached`, `online_not_acknowledged` (§3.5) |
| Launcher (`tools/launch/src/cognition.rs`, `LAUNCHER.md` §10, #565) | closed reason vocabulary; never reads the cognition config | accept the new reasons and log what the player can do; `cognition-online` profile key (Q-HB5) |
| Trial (`trial/start-npcs.sh`, `trial/spend.py`) | dollar watchdog outside cognition: hard-coded prices (US$0.20 / US$1.20 per 1M tokens, read 2026-11-29), polls every 15 s, SIGINT at `STOP_USD` | replaced by the in-gateway cap, which refuses **before** a call instead of stopping after it |

Existing reasons a hosted backend needs: `ARC-60` (API keys, never subscriptions — unchanged), `DEP-32` (key by
variable name), `DEP-33` (Anthropic adapter), `ARC-58` (cassettes hold no key by construction).

---

## 2. Scope and non-goals

**In scope.** Supervised cognition's preflight and serving rules for hosted backends; the spend limit, ledger and
configuration; status reasons; the launcher's reason vocabulary, log wording and the `cognition-online` key; the
template, `PLAY.txt`, `LAUNCHER.md` §10, `cognition-supervised.md`, `cognition-toml.md` (generated); the `ARC-372`
amendment; tests.

**Non-goals.** No subscription or CLI-bridge route (`ARC-60` stays). No key entry UI and no key storage by the
launcher. No shipped prices (Q-HB2). No change to standalone (non-supervised) cognition's key resolution or budgets,
except that the spend limit is **available** there too (optional). No server, protocol, World Pack or client change:
the server never learns that a model exists. No change to how residents compose with the LM (that is
`pr-lm-social-layer.md`; this amendment works with either mode).

---

## 3. Design

### 3.1 Local versus hosted

A bound backend is **local** when its `base_url` host is a loopback address (`config.py::is_loopback_host`), and
**hosted** otherwise. `config.py` already refuses plain `http` to a non-loopback host, so a hosted backend is always
`https`. A local backend keeps every rule of #565 and needs no cap (it costs no money) — unless the player sets one.

### 3.2 Protection 1 — the key only from local configuration, never in saves or logs

1. In `--supervised` mode a hosted backend's key is read **only** from `[secrets] env_file` of the operator's cognition
   configuration (`dotenv_values`, no interpolation, no environment mutation — `DEP-32`). An environment variable with
   the same name is ignored; the process logs once "`<NAME>` in the environment is ignored in supervised mode; the key
   is read from the env file". Rationale: the launcher's inherited environment is not the player's local
   configuration, and one source makes the rule testable.
2. `env_file` must be absolute, a regular file, not group/other-readable on macOS and Linux (existing
   `check_env_file`), and outside the bundle, `saves/`, `cognition/<world>/` and `logs/` (new check; a refusal names
   the folder, not the file's contents). On Windows it should be under `%APPDATA%\MineWorld\` (documented; POSIX modes
   are not checked there, as today).
3. Missing key → `config_invalid` (existing), the run plays rule-only.
4. In supervised mode the `httpx`, `httpcore` and `hpack` loggers are pinned at `WARNING` or above, whatever the
   environment or the configuration says, so a debug trace cannot print request headers. Uncaught exceptions are
   rendered without local variables. AT-HB1 plants both cases (red-team F5).
5. On Windows, the preflight logs a notice when `env_file` lies outside `%APPDATA%\MineWorld\` (red-team F6; permissions
   are not enforced there).
6. The key exists in memory only inside `secrets.Secret` (no `repr`, no pickling) and in the outgoing request header.
   It never appears in: the status line (closed fields), the decision log, the cassette (`ARC-58`), the budget or spend
   ledger, `assignment.json`, the memory home, the cognition stderr log, the launcher log, the save, the server log or
   any client argument. The launcher never opens `env_file` and never passes a key in an argument or a variable.

### 3.3 Protection 2 — a mandatory spend cap

Configuration (operator's cognition TOML; generated into `cognition-toml.md`):

```toml
[spend]
cap_usd = 20.00                                   # required when any bound backend is hosted; 0 < cap ≤ 10000
ledger  = "/Users/<me>/Library/Application Support/MineWorld/cognition/spend.sqlite"  # absolute; default in supervised mode: <user dir>/cognition/spend.sqlite

[backends.luna]
preset = "openai"
model  = "gpt-5.6-luna"
price_input_usd_per_mtok  = 0.20                  # required for a hosted backend (Q-HB2); read from the provider's price page
price_output_usd_per_mtok = 1.20
```

Money is held as integer **micro-dollars** (no floats in the ledger or the arithmetic; the TOML decimals are parsed to
micro-dollars at load, refusing more than six decimals).

- **Ledger, write-ahead (red-team F1, HIGH).** SQLite in WAL mode with `synchronous = FULL`, one row per **HTTP
  attempt**: `(attempt_id, at, backend_name, input_tokens, output_tokens, micro_usd, state)`. `state` is `reserved` or
  `settled`. Never pruned, never reset by restart or `--fresh` (Q-HB4). The life of one attempt:
  1. **Admit.** In one immediate transaction, read `spent = Σ micro_usd over all rows` (reserved and settled
     together). If `spent + worst ≤ cap`, insert the row with `micro_usd = worst, state = reserved` and **commit
     durably before any byte is sent**. Otherwise refuse with budget reason `spend_cap`; nothing is sent.
  2. **Send.**
  3. **Settle.** After the response, update the row to the actual cost (`input_tokens × price_in + output_tokens ×
     price_out` from reported usage), `state = settled`. With no reported usage (timeout, cancellation, transport
     failure after send), the row is settled at `worst`.

  A process killed between steps 1 and 3 leaves a `reserved` row, which counts at `worst` for ever. The next start
  never under-counts. Settling can only lower a row, never raise it, so the total can only fall after a call. There is
  no separate in-memory `held`; the reserved rows are the held amount, and they are durable.
  The ledger is single-writer: a second process on it is refused with the named reason `spend_ledger_busy` (review
  item 4), so a second world running at the same time plays rule-only for an honest reason.
- **Per attempt, not per consult. This already holds structurally (red-team F2, downgraded on correction 2026-11-29).**
  Each transport retry (up to 3 attempts, QP6-7) and each content or semantic re-ask is its own gateway call:
  - The retry layers live in the controller above the gateway. `controller/consult.py::consult` loops through
    `retry_or_end` (l. 171) and calls `deps.ask(request, remaining())` (l. 201) once per attempt.
  - `deps.ask` is `SeatRunner._ask`, which calls `ModelGateway.complete` (`controller/seat.py` l. 670–671).
  - The gateway sends exactly once per call and never retries (AP5-6; `gateway.py::ModelGateway.complete`).

  Admission and the write-ahead reserve therefore sit in `ModelGateway.complete`, and so apply to every attempt with
  no change to the retry layers. A retry whose worst case does not fit is refused with `spend_cap` and is not sent.
  The AT-HB4 retry case and its mutation hold this property against future refactors.
- **Worst case (red-team F3).** `worst = in_bound × price_in + max_output_tokens × price_out`, where
  `in_bound = utf8_bytes(all message texts) + utf8_bytes(output_schema JSON) + FRAMING_PER_MESSAGE × messages +
  FRAMING_PER_REQUEST`. A BPE token covers at least one byte, so the byte count bounds the content tokens from above
  (the existing quarter-of-bytes estimate does not, for CJK text). The two framing constants bound the role markers,
  message separators and schema or tool wrappers that providers add and that have no bytes in `messages`. They are
  declared upper bounds: proposed 16 tokens per message and 512 per request. C2 checks them against every recorded
  cassette's reported `input_tokens` versus its byte count, and refuses to freeze them below the largest observed
  overhead × 2.
- **Charge.** As in Settle above. Reasoning tokens are part of output usage on the presets that report them and are
  bounded by `max_output_tokens` (#565's `max_completion_tokens` fix, `18387696`).
- **Guarantee.** `Σ micro_usd ≤ cap` at every instant, across kills and restarts, provided that: the provider bills no
  more than the usage it reports, honours the output limit, and adds no more framing than the declared bound; and the
  player entered the **highest applicable price tier**. The template says: "enter the highest price that can apply to
  this model: long-context, priority and regional tiers included". A lower tier entered makes the cap under-count. The template and `LAUNCHER.md` tell the player to also set a limit in the provider's own
  console (defence in depth); MineWorld cannot see the provider's bill.
- **When the cap is reached.** The refused consult falls back (seat handback in exclusive mode; delegate detach in the
  layered mode of `pr-lm-social-layer.md`), every seat of the process leaves, the process sends
  `degraded(spend_cap_reached)` and exits; the launcher logs it; the residents are rule-driven for the rest of the run.
  The next start's preflight refuses with the same reason until the player raises `cap_usd`.
- **Preflight.** A hosted backend with no `[spend] cap_usd` or no prices → `spend_cap_missing`; a ledger already at or
  within one worst-case call of the cap → `spend_cap_reached`. **No child serves without a cap: "a spend cap is
  mandatory before start".**

### 3.4 Protection 3 — unreachable service ⇒ rule-driven residents

- **At start.** The preflight lists the hosted backend's models with its key (`GET /models` on the presets that have
  it; a listing, no inference, no charge), bounded at 10 s. Connection failure, TLS failure, timeout, HTTP 401/403/404
  or the model missing → `model_unavailable` (existing reason). The launcher then starts the server without
  `--decisions` (#565 §10.5) and every resident is rule-driven.
- **During play.** A transport failure is a consult failure: the existing retry layers (transport ≤ 3 attempts, all
  inside the consult's absolute deadline), the breaker and the handback/detach apply. The world, the clients and the
  other residents never wait (dialogue invariant 12). Repeated failure opens the breaker and keeps the resident on its
  rule controller for the cooldown; no new mechanism is added.
- **Never** an implicit retry to a different backend, a hidden local or cloud tier, or a silent switch of provider.

### 3.5 Status reasons (amends `cognition-supervised.md` §2.3 and `LAUNCHER.md` §10.5)

| Reason | Sent when | Launcher log tells the player |
| --- | --- | --- |
| `spend_cap_missing` | preflight: a hosted backend without `[spend] cap_usd` or without both prices | "set a spend cap and prices in your cognition configuration; residents use rules" |
| `spend_cap_reached` | preflight or serving: the ledger cannot admit another call | "your online-model spend cap is reached; raise it to talk again; residents use rules" |
| `online_not_acknowledged` | preflight: a hosted backend while the profile lacks `cognition-online = "yes"` (Q-HB5; the launcher passes `--online-acknowledged` only then) | "online models send residents' personas, conversations and memories to the provider; acknowledge it in your profile (see PLAY.txt)" |
| `spend_ledger_busy` | preflight or start: another process holds the spend ledger (for example, a second world running) | "another MineWorld run is using your online-model spend ledger; residents use rules" |
| ~~`backend_not_loopback`~~ | retired (no early compatibility debt; the launcher and cognition change in one PR) | — |

Status format stays `1`: the field set is unchanged and the reason set is closed per release. A launcher older than
the cognition checkout that meets an unknown reason already fails closed (`status_invalid` → rule-only), which is the
required degraded behaviour. The status line never names a provider, model, price, amount or key.

### 3.6 The launcher

- `cognition-online` (Q-HB5): optional profile key, value exactly `"yes"`; parsed by the existing strict parser
  (`ARC-78`); when present, `--online-acknowledged` is appended to both the preflight and the supervised command.
  The launcher does not know whether the backend is hosted; cognition decides.
- **What the acknowledgement covers (red-team F4).** `PLAY.txt`, `LAUNCHER.md` §10 and the template, next to the
  key, state plainly that with an online model, each resident's request sends all of the following to the provider:
  - the resident's persona and attributes;
  - the player's and other people's lines;
  - names, places and world text from the resident's observation;
  - **recalled memories from the resident's memory home**, which can include conversations from earlier sessions.

  The text also says: what the provider keeps, and whether it trains on it, is governed by **the provider's own data
  retention and usage terms**, which the player should read. C1 records which provider terms were read and when; for
  OpenAI, its API data-usage and retention page, with the URL and read date written into the docs. Revocation:
  removing `cognition-online` takes effect at the next start; a running session continues until it stops.
- New reasons in the closed vocabulary with the §3.5 wording. Nothing else changes: the launcher still never reads the
  cognition configuration, `env_file` or the ledger.
- Logs: the launcher log carries only the state and reason; the cognition stderr log is the child's, already free of
  keys by §3.2.

### 3.7 Platforms

macOS, Linux and Windows: the spend ledger, the key-source rule and the reasons are platform-independent and tested
in CI on all three with scripted backends. `env_file` permissions are enforced on macOS and Linux only (existing
`permission_check_applies`). The live check (Q-HB6) is this Mac only.

### 3.8 The decision record

`docs/decisions/ARC-372.md` (introduced by #565) gets a dated amendment note (2026-11-29, operator ruling A),
superseding Choice item 2's clause "that every bound backend is on loopback" with: "that a local backend is on
loopback, and that a hosted backend has its key only in the operator's env file, a spend cap and prices configured
with the ledger below the cap, and the profile's online acknowledgement". Its Options table gains the row "hosted
backend in packaged play — declined 2026-11-27, accepted with three protections 2026-11-29". Consequences gain:
"packaged conversation may spend the player's money up to their cap; conversation text leaves the machine when a
hosted backend is chosen". `pr-playable-dialogue-memory.md` gets a dated note under §0 pointing here; its frozen text
is not rewritten.

---

## 4. Invariants (proposed for freeze)

- **HB-I1** No hosted call is made by a supervised child unless the preflight passed with a cap, prices and the
  acknowledgement.
- **HB-I2** `Σ ledger micro_usd ≤ cap` at every instant, across kills and restarts. Every HTTP attempt is reserved
  durably at its worst case before it is sent; an attempt whose worst case does not fit is never sent.
- **HB-I3** The key's value appears in no file the project writes and in no process argument or launcher-built
  environment.
- **HB-I4** An unreachable, failing or capped online service never blocks a tick, a client or a save; affected residents
  are rule-driven.
- **HB-I5** No LM-provider concept enters a world, protocol, kernel or client contract; the launcher names no provider.
- **HB-I6** Tests never reach a hosted API; CI uses `scripted`/`replay` and unroutable addresses only.

---

## 5. Acceptance (observable)

| ID | Criterion | How |
| --- | --- | --- |
| **AT-HB1 key never leaks** | A planted sentinel key (`sk-test-SENTINEL-<random>`) in a 0600 env file; a supervised run against a scripted HTTPS stub that answers, then one that returns 401 with a body echoing the sentinel; afterwards a byte search of the whole per-user folder (saves, `cognition/`, logs), the bundle, the cassette, the spend ledger, the status lines and every child's argv/environment finds **zero** occurrences. | real-process Python test + launcher test |
| **AT-HB2 env is ignored** | The variable set in the environment to a different value and absent from the env file → `config_invalid`; present in both → the env-file value is the one sent (stub records it), and the notice names the variable only. | Python test |
| **AT-HB3 no cap, no start** | Hosted backend without `cap_usd` → preflight `spend_cap_missing`, the launcher starts the server without `--decisions`, no child serves; same without prices; same without `cognition-online` → `online_not_acknowledged`. | launcher test with a scripted child + Python preflight tests |
| **AT-HB4 cap holds** | Scripted backend reporting fixed usage; cap set so exactly N calls fit: call N+1 is refused before reaching the backend, the ledger total ≤ cap, `degraded(spend_cap_reached)` is sent, seats leave, the next preflight refuses. Concurrency: two seats with `max_in_flight = 2` racing at the edge never exceed the cap. A cancelled in-flight call is charged its worst case. **Retries:** a scripted transport failure on attempts 1–2 and success on attempt 3 leaves three rows; with the cap fitting only two worst cases, attempt 3 is refused unsent and the consult ends `spend_cap`. | Python tests (deterministic clock) |
| **AT-HB4b kill mid-call** | A scripted HTTPS stub that stalls after receiving the request; `kill -9` the child mid-call; restart: the ledger holds that attempt as `reserved` at its worst case, and the total admitted afterwards respects it. | real-process Python test (POSIX; Windows uses `TerminateProcess`) |
| **AT-HB4c framing bound** | For every committed cassette, `reported input_tokens ≤ in_bound` (byte count + framing constants). | Python test over cassettes |
| **AT-HB5 unreachable at start** | Hosted backend `https://192.0.2.1/v1` (TEST-NET-1, unroutable): preflight returns `model_unavailable` within 10 s + slack; the run plays rule-only. | real-process test, no network needed |
| **AT-HB6 unreachable mid-run** | Scripted backend switching to transport failures after k calls: residents' walking continues (rule), breaker opens, detach/handback counted; no tick delay above the server's normal tick jitter. | real-binary test |
| **AT-HB7 local unchanged** | A loopback backend with no `[spend]` table passes preflight exactly as in #565; every #565 supervised test is green unchanged except the retired reason. | existing suites |
| **AT-HB8 ledger survives** | Restart and `--fresh` keep the spend ledger total. | launcher + Python tests |
| **AT-HB9 live gate (optional, Q-HB6)** | ≤ 20 calls, ≤ US$0.50 on `gpt-5.6-luna`: a resident answers; ledger total within 10 % of the provider-reported usage × prices; AT-HB1's byte search repeated on the real run. Logged against the US$100 total. | operator-approved run; INCONCLUSIVE if not run |

Mutations (planted, red, reverted): write the ledger row only after the call → AT-HB4b red; admit once per consult
instead of per attempt → the AT-HB4 retry case red; resolve the key from the environment first → AT-HB2 red; count only settled
rows at admission (ignore reserved ones) → AT-HB4 concurrency red; log the 401 body → AT-HB1 red; skip the cap check in preflight → AT-HB3 red.

---

## 6. Ordered semantic commits (one PR, base: `main` containing #565)

### C1 — specifications and the record amendment

1. **Goal.** The amended contract written before code.
2. **Scope.** `docs/decisions/ARC-372.md` dated note; `pr-playable-dialogue-memory.md` dated pointer note;
   `docs/reference/cognition-supervised.md` (§2.3 reasons, hosted rules, spend); `tools/launch/LAUNCHER.md` §10
   (profile key, reasons, privacy and money paragraph); `packaging/cognition-profile.template.toml` and
   `PLAY.txt` (commented hosted example, no key, no price values pre-filled); `cognition/lm-controller/README.md`.
3. **Plan.** [ ] ARC-372 note [ ] dialogue pointer [ ] supervised spec [ ] LAUNCHER §10 [ ] template + PLAY.txt [ ] README.
4. **Validation.** Docs lint; the template parses with the launcher's parser and stays inactive.
5. **Acceptance.** Each rule of §3 has one home; README only links.
6. **Edge cases.** Contradicting sentences in #565's texts ("loopback only") are rewritten with dated notes.
7. **Evidence.** Lint output, diff summary.
8. **Boundary.** Docs only.

### C2 — spend limit, prices and ledger (cognition)

1. **Goal.** HB-I2 in the gateway, for every mode.
2. **Scope.** `config.py` (`SpendConfig`, backend prices; keep net growth small — move spend config to a new
   `spend.py` if `config.py` grows), new `mineworld_cognition/spend.py` (ledger, admission, charge),
   `gateway.py` (precheck and charge hooks), `budget.py` (`BudgetRefusal` reason `spend_cap`), generated
   `cognition-toml.md` and schema; tests.
3. **Plan.** [ ] config + micro-dollar parsing [ ] write-ahead ledger (reserve → send → settle) [ ] admission in
   `ModelGateway.complete` (therefore per HTTP attempt; retries already call it) [ ] framing constants checked against cassettes [ ] settle actual/worst
   [ ] `spend_ledger_busy`
   [ ] refusal reason [ ] regenerate references.
4. **Validation.** AT-HB4; parsing refusals (negative, zero, > 6 decimals, missing one price); default parity: no
   `[spend]` and only local backends → gateway behaviour and ledger files unchanged.
5. **Acceptance.** AT-HB4, AT-HB4b and AT-HB4c, plus the reserved-rows, write-after and once-per-consult mutations.
6. **Edge cases.** Ledger unwritable → `config_invalid` at start; clock skew irrelevant (cumulative, not windowed).
7. **Evidence.** `uv run pytest cognition/lm-controller/tests -k "spend or budget or gateway"` counts, wall time.
8. **Boundary.** No supervised-mode change yet.

### C3 — supervised hosted rules (cognition)

1. **Goal.** Protections 1–3 at preflight and serving.
2. **Scope.** `supervised.py` (classification, cap/price/acknowledgement checks, hosted listing, reasons, exit on
   `spend_cap_reached`), `secrets.py` (env-file-only resolution mode, location check), `backend/registry.py` (hosted
   listing with key, 10 s); tests including AT-HB1 (Python half), AT-HB2, AT-HB5.
3. **Plan.** [ ] classify [ ] key source [ ] location check [ ] preflight checks [ ] hosted listing [ ] reasons
   [ ] cap-reached exit path.
4. **Validation.** As listed; plus `supervised.py` size check (421 lines at #565; > 500 → split hosted checks into
   `supervised_hosted.py`).
5. **Acceptance.** AT-HB1 (Python), AT-HB2, AT-HB3 (Python), AT-HB5.
6. **Edge cases.** Preset without a listing endpoint → listing skipped with a logged notice, first call failure then
   falls back; DNS failure; proxy environments (`trust_env=False`, `DEP-27`) documented as unsupported.
7. **Evidence.** Test counts, wall time.
8. **Boundary.** No launcher change.

### C4 — launcher vocabulary and acknowledgement

1. **Goal.** The launcher understands the new reasons and passes the acknowledgement.
2. **Scope.** `tools/launch/src/config.rs` (`cognition-online`), `tools/launch/src/cognition.rs` (reasons, flag,
   wording), `tools/launch/tests/launcher/cognition.rs` (scripted child emitting each reason; AT-HB3, AT-HB8; the
   launcher half of AT-HB1: no key in argv/env/launch log).
3. **Plan.** [ ] profile key [ ] flag [ ] reasons + wording [ ] retire `backend_not_loopback` [ ] tests.
4. **Validation.** `cargo test -p mineworld-launch` (heavy slot) on macOS; CI on macOS, Linux, Windows.
5. **Acceptance.** AT-HB3, AT-HB8, launcher half of AT-HB1.
6. **Edge cases.** Unknown reason from an older/newer child → `status_invalid` (unchanged rule).
7. **Evidence.** Counts, wall time; CI run ids per OS.
8. **Boundary.** No cognition change.

### C5 — real-process evidence

1. **Goal.** End-to-end proof without a hosted API; then the optional live gate.
2. **Scope.** Real-binary tests AT-HB1 (full byte search), AT-HB6; evidence in §7.
3. **Plan.** [ ] AT-HB1 full [ ] AT-HB6 [ ] AT-HB9 only if Q-HB6 = (a), logged per call.
4. **Validation.** ≤ 10 min per run, one heavy slot.
5. **Acceptance.** AT-HB1, AT-HB6 PASS; AT-HB9 PASS or INCONCLUSIVE with the reason.
6. **Edge cases.** CI without IPv4 route to TEST-NET → still a connection failure (the property tested).
7. **Evidence.** Logs, the byte-search output (count only), spend per call.
8. **Boundary.** No new feature.

---

## 7. Live sections

### 7.1 Progress

- [x] Draft HB-20261129-1 written; audit on `origin/main @ ef370b48` and #565 @ `200131d5`.
- [x] Red-team review: FREEZE-AFTER-FIXES (`_reviews/616-20261129.md`); fixes applied in HB-20261129-2 (§7.3).

### 7.3 Red-team dispositions (HB-20261129-2)

| Finding | Disposition |
| --- | --- |
| F1 HIGH: ledger not write-ahead | Fixed: §3.3 reserve → durable commit → send → settle; reserved rows count at their worst case for ever; AT-HB4b (kill -9 mid-call); mutation |
| F2: retries per attempt | Downgraded by the red team on correction (already holds). §3.3 now says it holds and cites where: `consult.py` l. 171/201 → `seat.py::_ask` l. 670 → `ModelGateway.complete`. AT-HB4 retry case and mutation kept as a guard |
| F3: framing tokens; highest price tier | Fixed: framing constants in `in_bound`, checked against cassettes (AT-HB4c); template wording on the highest tier |
| F4: what leaves the machine | Fixed: §3.6 lists persona, lines, world text and recalled memories; points to the provider's retention terms (recorded with URL and date in C1); revocation stated |
| F5: debug loggers, tracebacks | Fixed: §3.2 item 4; planted in AT-HB1 |
| F6: Windows env_file notice | Fixed: §3.2 item 5 |
| Item 4: misleading reason for a busy ledger | Fixed: `spend_ledger_busy` |
| #615 interaction: merge order | Fixed: header |
- [ ] Operator answers Q-HB1 … Q-HB6.
- [ ] DESIGN FROZEN.

### 7.2 Risks

| Risk | Mitigation |
| --- | --- |
| Player sets a wrong (too low) price → the cap under-counts | Template cites the provider's price page and its read date; AT-HB9 compares ledger and provider usage; provider-console limit recommended. |
| Conversation text leaves the machine | Q-HB5 acknowledgement; `LAUNCHER.md` and `PLAY.txt` say so plainly. |
| Masked key echoed in a provider error | `BackendFailure` never carries a body (I-16); AT-HB1 plants it. |
| Packaged launcher and checkout disagree on reasons | Unknown reason fails closed to rule-only (existing). |

## 8. Execution contract

To be filled at freeze (base SHA containing #565, owner, heavy-job slot, spending authority for AT-HB9 only within
Q-HB6's bound and the operator's US$100 total, stop conditions: any change to §3.2–§3.4 after freeze is a material
deviation).
