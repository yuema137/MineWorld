# MVP-0A social simulation — operator command checklist

**Status.** Checklist for the operator's trial of milestone MVP-0A, the headless social simulation
(operator ruling 2026-12-05; [`docs/MVP.md`](../../../docs/MVP.md) §13). It is a test script, not a
design authority: what each check must show is defined by acceptance items A-1 … A-9 in
`docs/MVP.md` §13.3. The Chinese mirror [`trial-a-social-sim.zh-CN.md`](trial-a-social-sim.zh-CN.md) is
the operator's copy; this English file is authoritative (`CLAUDE.md` §2.1 rule 5).

**Audit.** Every check below was run as written on macOS on 2026-12-06, with the `mineworld` CLI built from
`main` @ `68a312f05` (after #565, #675 and #677), and the outputs it quotes are that run's. Check 10 was run on
both models the operator requires (ruling 2026-12-06, "本地qwen和luna 5.6都得跑通"): the pinned local
`qwen3.5:9b-q4_K_M-mwgate` through Ollama and OpenAI `gpt-5.6-luna`. The first audit, on `963f0ae5`
(2026-12-05), ran checks 1–9 and only started check 10's server. The trial adds no tooling: everything
is an existing `mineworld` subcommand, the existing LM controller (`python -m mineworld_cognition`), the
existing `mineworld-memory` inspector, and ordinary shell (`diff`, `awk`). Experiment files, sweeps and
data export are the next milestone (research-use plan, PR #667); step-level or line-level world time is
not in scope.

## 0. Setup (once)

From the root of a checkout of `main`:

```sh
git fetch origin && git checkout origin/main
cargo build -p mineworld-cli          # 2.5 min from a fresh target on 2026-12-06; up to 15 under load
MW=target/debug/mineworld
T=../_trial-a                         # the trial's folder, outside the checkout
mkdir -p $T
```

Each run in checks 1–9 takes a few seconds: all their commands together ran in 18 s. Check 10 runs each
model for 15 minutes. With reading, the whole checklist takes about 75 minutes after the build.

**A check passes on relations, not on absolute values.** Each check states its pass condition as a relation
that holds whatever the content: the same seed reprints the same report, `replay` reproduces the save byte for
byte, every money movement is a sale or a paid wage or deduction, wakes are spread with the setting on and
together with it off. The counts, digests and fingerprints quoted under "Example at `<commit>`" are what that
commit printed. They are a labelled example, not a pass condition, because content and rule changes, such as
the action-duration work (#669: AD-a's meal `Process`, AD-b's conversation `Process`), will move them.

**MVP-0A acceptance does not wait for action durations.** #669, AD-a and AD-b are not dependencies of any check.
If they land first, every check still holds as stated; only the example values change.

## 1. Dependency legend

| Mark | Meaning |
| --- | --- |
| main | On `main` (audited at `68a312f05`). It includes FE-b #597, the wake spread #656, dialogue + memory #565, the quiet broken-pipe exit #675 and the motivated residents' eating fix #677 (issue #600). |
| qwen | Ollama runs the #565 gate's pinned local model `qwen3.5:9b-q4_K_M-mwgate` (`ollama create qwen3.5:9b-q4_K_M-mwgate -f cognition/lm-controller/tests/fixtures/ollama/qwen3.5-9b-q4km-gate.Modelfile` after `ollama pull qwen3.5:9b-q4_K_M`). No paid call. |
| luna | An OpenAI API key is in `~/.config/mineworld/secrets.env` (`OPENAI_API_KEY=…`). Paid: check 10's 15 minutes cost US$0.0236 on 2026-12-06 (§2, check 10). |

When a check's mark beyond `main` cannot be met (no Ollama or no pinned tag for qwen, no key for luna), record
that half `NOT RUN — <reason>`, never as passed or failed, and never run another model in its place.

## 2. The checks

Record PASS, FAIL (with what was printed instead) or NOT RUN with the reason.

Outputs go to files in `$T` and are read with `grep` or `head`. Since #675, a `mineworld` command piped
into `head` also ends quietly when `head` stops reading (exit status 141, as conventional tools do); before
it, it printed `failed printing to stdout: Broken pipe` and exited 101 (issue #672).

### Check 1 — the world and its controllers (A-1, A-6) · main

```sh
$MW validate worlds/market-town
$MW decisions worlds/market-town
```

You should see: `Market Town (market-town)`, its systems (among them `schedule`, `economy`,
`employment`, `consumption`, `sleep`, `needs`; 22 at `68a312f05`), its seats (11), and `worlds/market-town is a valid World Pack.`
The decisions listing shows every seat as `rule; memory: default`.

### Check 2 — run it headless (A-1, A-2, A-3, A-4) · main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7a | tee $T/s7a.txt
```

Pass when, with no window, no network and no model:

- the header ends `(11 rule)`, and there is one `day` line per simulated day (`day 1` … `day 3`);
- `facts sold`, `facts items-consumed` and `facts portion-used` are present and above zero: residents
  buy food and eat it serving by serving (FE-b content, energy in kcal:
  `worlds/market-town/configure/needs.yaml`, 2000 kcal a day);
- `facts wage-due` is present and above zero, and money moves only as sales and paid wages:
  `money-transferred` = `sold` + (`wage-due` − `wage-unpaid`) + (`wage-deduction-due` −
  `deduction-unpaid`), a missing line counting as 0;
- `facts fell-asleep` and `facts woke` are present;
- the `activity` line shows `move` above zero for every seat;
- `faults 0`.

Example at `68a312f05` (unchanged from `963f0ae5`): header `decisions a2a0e779a366a6e1 (11 rule)`; `sold 47`, `items-consumed 29`,
`portion-used 87`, `wage-due 7`, `money-transferred 54` (= 47 + 7, no unpaid wage, no deduction),
`fell-asleep 34`, `woke 26`.

### Check 3 — the same seed gives the same world (A-7) · main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7b > $T/s7b.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7b.txt) && echo SAME
$MW replay worlds/market-town --save $T/s7a
```

Pass when `diff` prints nothing and `SAME` follows (the reports may differ only in the header, which
names the save, and the wall time), and `replay` ends `… reproduced byte for byte`, its fact count equal to
the `history` line of `$T/s7a.txt`.

Example at `68a312f05`: `7948 revision(s) re-executed from genesis, 10917 fact(s) and 4 snapshot(s)
reproduced byte for byte`.

### Check 4 — a different seed gives a different world (A-7) · main

```sh
$MW run worlds/market-town --headless --seed 8 --days 3 > $T/s8.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s8.txt) | head
```

Pass when `diff` prints differences and `$T/s8.txt` ends with `faults 0`. (Example at `68a312f05`: they
start at the first `day` line.)

### Check 5 — change a setting: the wake spread (A-2, A-7) · main

Market Town wakes its residents across 06:00–09:00 (`wake_spread_minutes: 180` in its
`decisions.yaml`). Write an operator decision list, outside the world, that switches the spread off, and
run the same seed with it:

```sh
cat > $T/no-wake-spread.yaml <<'EOF'
models:
  rule:
    parameters:
      needs: { chance_spend_permille: 0, wake_spread_minutes: 0 }
EOF
$MW run worlds/market-town --headless --seed 7 --days 3 --decisions $T/no-wake-spread.yaml --save $T/s7-nospread > $T/s7-nospread.txt
for s in s7a s7-nospread; do echo "== $s"
  $MW inspect $T/$s --last 100000 | awk '$3=="woke" {t=substr($2,2); s=t%86400;
    printf "day %d %02d:%02d\n", int(t/86400)+1, s/3600, (s%3600)/60}' | sort | uniq -c
done
```

Pass when the second run's decision digest differs from the first's; under `== s7a` each morning's
alarm wakes fall at several different times between 06:00 and 09:00; under `== s7-nospread` every alarm
wake falls at 06:00; and `git status` shows no change under `worlds/`. A wake outside 06:00–09:00 in
both runs is a resident woken by someone (reason `asked`), not by an alarm, and does not count.

Example at `68a312f05`: digests `a2a0e779a366a6e1` and `3c1981e97904a7ce`; with the spread, each morning
06:00, 06:02, 07:15, 07:18, 07:21, 07:49, 08:01 twice, 08:20, 08:45; without it, ten residents at 06:00;
in both, one resident woken at 04:45.

### Check 6 — swap controllers without editing the world (A-3, A-6) · main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --seat-model alice=motivated > $T/alice-motivated.txt
grep -E '^\[mineworld\]|faults' $T/alice-motivated.txt
$MW run worlds/market-town --headless --seed 7 --days 3 \
    --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml > $T/motivated.txt
grep -E '^\[mineworld\]|facts      (sold|items-consumed|wage-due)|faults' $T/motivated.txt
```

Pass when the first header ends `(1 motivated, 10 rule)` and its run ends `faults 0`, and the second header
ends `(11 motivated)` and its run shows `facts sold`, `facts items-consumed` and `facts wage-due` above
zero and `faults 0`: residents on the `motivated` controller buy and eat (#677, issue #600), and no file under
`worlds/` changed.

Example at `68a312f05`: digests `4b2a7abf9c9370a3` and `bb32b13cc342dc27`; all motivated: `sold 123`,
`items-consumed 114`, `wage-due 7`, `money-transferred 130` (= 123 + 7). On `963f0ae5`, before #677, the
all-motivated run had no `sold` and no `items-consumed` line. Known open finding F-600-1 (#677): a resident
whose schedule never passes a café still does not eat; it awaits an operator ruling and does not change
this check's relation.

### Check 7 — inspect the fact/event log (A-8) · main

```sh
$MW inspect $T/s7a --last 10
$MW biography worlds/market-town --save $T/s7a --person alice > $T/alice-biography.txt
head -20 $T/alice-biography.txt
$MW perceived worlds/market-town --save $T/s7a --person bob > $T/bob.txt
grep -E ' (sold|money-transferred|spoke) ' $T/bob.txt | head
$MW perceived worlds/market-town --save $T/s7a --person bob --json > $T/bob.jsonl
grep -oE '"utterance":"(I remember|Earlier)[^}]*' $T/bob.jsonl | head -3
```

You should see: `inspect` names the world instance, every system with its version, the head revision
and time, a count per fact type, the newest ten facts each with its cause, and the line
`AC-9 every cause resolves: N fact(s) checked`, N being the save's fact count (10917 at `68a312f05`). `biography` lists Alice's life by time with named
people (`with grace "Grace Liu"`). `perceived` lists, by fact id and world second, what Bob perceived:
his purchases at the store (`sold`, each followed by its `money-transferred`) and what was said near him.
Add `--json` to `perceived` to see each fact's full payload (for example a sale's `price` in cents). The
last command shows the rule controllers' conversation memory (A-5, `docs/MVP.md` §9.2): replies that
begin `I remember you. You said "…"` and continue `Earlier, Erin Walsh said "…" to me.`, built from the
perceived log. Known content finding, not a failure of this check: between two rule residents these
replies quote earlier replies, so the quoted text nests (`I remember you. You said "I remember you. …`).

### Check 8 — stop and resume (A-9) · main

```sh
$MW run worlds/market-town --headless --seed 7 --days 5 --save $T/s7a | grep -E '^\[mineworld\]|^history'
$MW run worlds/market-town --headless --seed 7 --days 5 | grep '^history'
$MW replay worlds/market-town --save $T/s7a
```

Pass when the first header says `resumed …/s7a/world.sqlite at revision …`; the two `history` lines are
identical (three days, then two more, equals five days at once); and `replay` ends `reproduced byte for
byte`.

Example at `68a312f05`: resumed at revision 7948; both `history` lines read `17924 facts, fingerprint
dbb0443cbf221393`; `replay` reproduces 13224 revisions. Interrupting a `run` with Ctrl-C and re-running the
same command finishes the same world.

### Check 9 — a model seat without a model (A-6) · main

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml
$MW run worlds/market-town --headless --seed 7 --days 1 \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml > $T/alice-lm-run.txt
grep -E '^\[mineworld\]|faults' $T/alice-lm-run.txt
```

You should see: `alice lm → rule (run hosts no out-of-process model)` in the listing, a run header ending
`(11 rule); alice: lm → rule (run hosts no out-of-process model)`, and the run completes with Alice driven
by her fallback, `rule`. The world never needs a model. (This example list replaces Market Town's
own `decisions.yaml`, so its runs have no wake spread; that is the list's choice, not a fault.)

### Check 10 — an LM seat that remembers (A-5, A-6) · main; qwen; luna

Run this check once per model: the pinned local model through Ollama (`qwen`) and OpenAI `gpt-5.6-luna`
(`luna`). The operator ruled on 2026-12-06 that both must pass. Give each model its own folder, so that its world
and memory are its own:

```sh
TQ=$T/qwen; TL=$T/luna; mkdir -p $TQ $TL
```

**The configuration for each model** is a copy of the example with three changes. `[budgets]` is needed because the
defaults (20 calls an hour, 30 000 tokens a day per seat) stop the seat after about seven consults: it then
falls back to `rule` for the rest of the run.

1. `$TQ/local.toml` (qwen):
   - copy `cognition/lm-controller/examples/local.toml`;
   - under `[backends.local]`, set `model = "qwen3.5:9b-q4_K_M-mwgate"` and `structured_output = "json_schema"`,
     as #565's live gate ran this model;
   - add the block below.
2. `$TL/local.toml` (luna):
   - copy the same example;
   - under `[tiers]`, set `social = "luna"`;
   - under `[recording]`, set `mode = "record"` and add `cassette = "calls.jsonl"`, so every call and its tokens are
     logged;
   - replace `[backends.local]` with the `[backends.luna]` block below, and add the same `[budgets]` block.

```toml
[backends.luna]
preset    = "openai"                 # key_env = OPENAI_API_KEY, read from the environment only
model     = "gpt-5.6-luna"
reasoning = "off"

[budgets]
calls_per_wall_hour = 120
tokens_per_wall_day = 2000000
```

**Each model, in turn** (`X` is `$TQ` or `$TL`). Use two terminals from the checkout root, then a third for the
inspection. Terminal 1 runs the world headless, with Alice on the language model and everyone else on rules:

```sh
$MW server worlds/market-town --town --invite trial-a-invite \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save $X/lm
```

Terminal 2 runs the LM controller. Its configuration's relative paths resolve beside the file. For luna, first load
the key into this shell only: `set -a; . ~/.config/mineworld/secrets.env; set +a`. Never print the key.

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $X/seats.json
MINEWORLD_INVITE=trial-a-invite uv run python -m mineworld_cognition --config $X/local.toml
```

Let it run for ten minutes, about two simulated hours at Market Town's time scale 12, so that residents speak to
Alice at the café. Stop terminal 2 with Ctrl-C, then terminal 1 with Ctrl-C. Terminal 2's last line counts what
happened: `alice: consults N, acted M, …`. Then:

```sh
$MW inspect $X/lm --last 3 | grep -E '^world|^head'      # the instance id, and the head time as t<seconds>
uv run mineworld-memory inspect $X/cognition-state/<instance>/memory.sqlite --seat alice recall --at <seconds> --trace > $X/recall-1.txt
$MW perceived worlds/market-town --save $X/lm --person alice > $X/alice-perceived.txt
$MW perceived worlds/market-town --save $X/lm --person alice --json > $X/alice.jsonl
grep '"speaker":{"entity":"10"' $X/alice.jsonl | grep -oE '"utterance":"[^}]*' | tail -8
```

- `<instance>` is the world instance the server printed: the one folder under `$X/cognition-state/`.
- `<seconds>` is the head time without its `t`.
- Entity 10 is Alice.

Then start terminals 1 and 2 again with the same two commands. Do not copy `local.toml` again. Run for five
minutes, stop both as before, and write `recall-2.txt` the same way at the new head time.

Pass, for each model, when:
- terminal 1 printed `alice: lm → rule (in-server until the model's process takes the seat over)`;
- terminal 2's count shows `acted` above zero, so Alice spoke through the model;
- every fact id the trace cites (`NNN: held` lines in `recall-1.txt`) is a fact id, the first column, of
  `alice-perceived.txt`, so Alice remembers only what she perceived;
- after the restart, terminal 1 printed `resumed …`;
- every person in `recall-1.txt` is also in `recall-2.txt`, with at least as many exchanges.

Stopping the model, or never starting it, leaves Alice living on `rule`, as check 9 shows.

Example at `68a312f05` (2026-12-06):

| | qwen `qwen3.5:9b-q4_K_M-mwgate` | luna `gpt-5.6-luna` |
| --- | --- | --- |
| Session 1, 10 min | consults 16, acted 11, invalid answers 2, fallbacks 1 | consults 39, acted 37, invalid answers 1, fallbacks 0 |
| Session 2, 5 min | consults 14, acted 13, invalid answers 0, fallbacks 0 | consults 11, acted 10, invalid answers 0, fallbacks 0 |
| Recall 1: cited ids that Alice perceived | 32 of 32 | 34 of 34 |
| People kept across the restart | 11 of 11; Bob 24 → 51 exchanges, Grace 33 → 48 | 11 of 11; Bob 31 → 50 exchanges, Grace 39 → 55 |
| Alice's lines (examples) | "Morning, Grace. Coffee's ready."; "Good morning, Grace. I remember you." | "I remember. You asked if I'd been here long, and I said I was meant to start at five-thirty." |
| Cost | US$0 | US$0.0236: 51 calls, 92 718 input and 4 204 output tokens |

The first run at this commit copied `local.toml` and changed only `model`. It failed: of 14 consults, Alice acted on
0 and gave 14 invalid answers (`not_offered`, `unknown_person`, timeouts). After about seven consults the default
token budget refused every further call (`tokens_per_wall_day`). The configuration changes above are what made the
check pass.

Whether Alice's replies use what she remembers is accepted by #565's own gates: its corrected-memory scenario and
its live gate 9 on the pinned qwen model. This check shows the memory is held, traced and kept. In the luna run,
Alice's lines quote what was said to her earlier in the session.

## 3. What to send back

For each check: its number, PASS / FAIL / NOT RUN, and for each FAIL what was printed instead. Include
the commit (`git rev-parse --short HEAD`) the binary was built from.
