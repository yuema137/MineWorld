# MVP-0A social simulation — operator command checklist

**Status.** Checklist for the operator's trial of milestone MVP-0A, the headless social simulation
(operator ruling 2026-12-05; [`docs/MVP.md`](../../../docs/MVP.md) §13). It is a test script, not a
design authority: what each check must show is defined by acceptance items A-1 … A-9 in
`docs/MVP.md` §13.3. The Chinese mirror [`trial-a-social-sim.zh-CN.md`](trial-a-social-sim.zh-CN.md) is
the operator's copy; this English file is authoritative (`CLAUDE.md` §2.1 rule 5).

**Audit.** Every command below was checked against the `mineworld` CLI built from `main` @ `963f0ae5`
(`cargo build -p mineworld-cli`, `mineworld --help` and each subcommand's `--help`), and checks 1–9 were
run on macOS on 2026-12-05 with the outputs quoted. Check 10 was audited by `--help`, by a decision
listing and by a 6-second server start only: no model was called. The trial adds no tooling: everything
is an existing `mineworld` subcommand, the existing LM controller (`python -m mineworld_cognition`), the
existing `mineworld-memory` inspector, and ordinary shell (`diff`, `awk`). Experiment files, sweeps and
data export are the next milestone (research-use plan, PR #667); step-level or line-level world time is
not in scope.

## 0. Setup (once)

From the root of a checkout of `main`:

```sh
git fetch origin && git checkout origin/main
cargo build -p mineworld-cli          # 10–15 minutes cold; target/debug/mineworld
MW=target/debug/mineworld
T=../_trial-a                         # the trial's folder, outside the checkout
mkdir -p $T
```

Each run below takes a few seconds (3 simulated days of Market Town took 2.4 s of wall time).

**A check passes on relations, not on absolute values.** Each check states its pass condition as a relation
that holds whatever the content: the same seed reprints the same report, `replay` reproduces the save byte for
byte, every money movement is a sale or a paid wage or deduction, wakes are spread with the setting on and
together with it off. The counts, digests and fingerprints quoted under "Example at `963f0ae5`" are what that
commit printed. They are a labelled example, not a pass condition, because #600, #565 and the action-duration
work (#669: AD-a's meal `Process`, AD-b's conversation `Process`) will move them.

**MVP-0A acceptance does not wait for action durations.** #669, AD-a and AD-b are not dependencies of any check.
If they land first, every check still holds as stated; only the example values change.

## 1. Dependency legend

| Mark | Meaning |
| --- | --- |
| main | On `main` today (audited at `963f0ae5`, which includes FE-b #597 and the wake spread #656). |
| #600 | The fix of issue #600: residents on the `motivated` controller buy and eat. Approved by the operator on 2026-12-05; in progress on branch `fix/600-residents-eat`. |
| #565 | Dialogue + memory PR-B (supervised cognition, corrected-memory acceptance). Its live gate 9 passed (a)–(f) on 2026-11-30/12-01 on the pinned local model Qwen3.5-9B q4_K_M (tag `qwen3.5:9b-q4_K_M-mwgate`), with the red team concurring; armed to merge at `d28a71a2`, CI pending. |
| model | A local model is running in Ollama: the #565 gate's pinned `qwen3.5:9b-q4_K_M-mwgate`, or the older admitted default `qwen3.5:4b`. No paid call. |

A check whose mark is not `main` is recorded `NOT RUN — waits for <mark>` until that work merges, never as
passed or failed.

## 2. The checks

Record PASS, FAIL (with what was printed instead) or NOT RUN with the reason.

Outputs go to files in `$T` and are read with `grep` or `head`. Do not pipe a `mineworld` command
straight into `head`: when `head` stops reading, `mineworld` on `963f0ae5` reports `failed printing to stdout:
Broken pipe` and exits 101 (a CLI defect found by this audit, issue #672), which is not a result of the
check.

### Check 1 — the world and its controllers (A-1, A-6) · main

```sh
$MW validate worlds/market-town
$MW decisions worlds/market-town
```

You should see: `Market Town (market-town)`, its systems (among them `schedule`, `economy`,
`employment`, `consumption`, `sleep`, `needs`; 22 at `963f0ae5`), its seats (11), and `worlds/market-town is a valid World Pack.`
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

Example at `963f0ae5`: header `decisions a2a0e779a366a6e1 (11 rule)`; `sold 47`, `items-consumed 29`,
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

Example at `963f0ae5`: `7948 revision(s) re-executed from genesis, 10917 fact(s) and 4 snapshot(s)
reproduced byte for byte`.

### Check 4 — a different seed gives a different world (A-7) · main

```sh
$MW run worlds/market-town --headless --seed 8 --days 3 > $T/s8.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s8.txt) | head
```

Pass when `diff` prints differences and `$T/s8.txt` ends with `faults 0`. (Example at `963f0ae5`: they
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

Example at `963f0ae5`: digests `a2a0e779a366a6e1` and `3c1981e97904a7ce`; with the spread, each morning
06:00, 06:02, 07:15, 07:18, 07:21, 07:49, 08:01 twice, 08:20, 08:45; without it, ten residents at 06:00;
in both, one resident woken at 04:45.

### Check 6 — swap controllers without editing the world (A-3, A-6) · main; #600 for the expected food result

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --seat-model alice=motivated > $T/alice-motivated.txt
grep -E '^\[mineworld\]|faults' $T/alice-motivated.txt
$MW run worlds/market-town --headless --seed 7 --days 3 \
    --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml > $T/motivated.txt
grep -E '^\[mineworld\]|facts      (sold|items-consumed|wage-due)|faults' $T/motivated.txt
```

You should see: the first header ends `(1 motivated, 10 rule)`; the second `(11 motivated)`, with
`wage-due` lines and `faults 0`. **Today (main)** the all-motivated run has no `sold` and no
`items-consumed` line — nobody buys or eats (issue #600); record this part `NOT RUN — waits for #600`.
**After #600** both lines are present and above zero.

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
`AC-9 every cause resolves: N fact(s) checked`, N being the save's fact count (10917 at `963f0ae5`). `biography` lists Alice's life by time with named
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

Example at `963f0ae5`: resumed at revision 7948; both `history` lines read `17924 facts, fingerprint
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

### Check 10 — an LM seat that remembers (A-5, A-6) · main (commands); #565 (accepted memory behaviour); model

Two terminals, from the checkout root, and a third for the inspection at the end. Terminal 1, the world, headless, with Alice on the language
model and everyone else on rules:

```sh
$MW server worlds/market-town --town --invite trial-a-invite \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save $T/lm
```

Terminal 2, the LM controller (its configuration's relative paths resolve beside the copied file):

```sh
cp cognition/lm-controller/examples/local.toml $T/local.toml   # then set `model` under [backends.local] (see below)
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $T/seats.json
MINEWORLD_INVITE=trial-a-invite uv run python -m mineworld_cognition --config $T/local.toml
```

**Both models must pass (operator ruling 2026-12-06).** LM acceptance of this check is held on two models: the local
pinned Qwen and OpenAI `gpt-5.6-luna`. Run the check once with each; a pass on one alone does not accept it.

- *Local Qwen:* in the copied `local.toml`, set `model` under `[backends.local]` to `qwen3.5:9b-q4_K_M-mwgate` (built
  from `cognition/lm-controller/tests/fixtures/ollama/qwen3.5-9b-q4km-gate.Modelfile` with `ollama create`;
  `structured_output = "json_schema"`). The example's `qwen3.5:4b` also runs but is not the gated model.
- *OpenAI luna:* in the copied `local.toml`, replace the `[backends.local]` table's `base_url` and `model` with
  `preset = "openai"` and `model = "gpt-5.6-luna"` (keep `reasoning = "off"`), and start terminal 2 with the key in
  its environment: `set -a; . ~/.config/mineworld/secrets.env; set +a` before the `uv run` line (never print the key;
  check it only with `test -n "$OPENAI_API_KEY"`). This costs money: under a cent per gate run; record the spend in
  `spend-ledger.md`.
- *The gate itself, per model* (§6 of `pr-playable-dialogue-memory.md`): local —
  `MINEWORLD_CORRECTION_GATE_OUT=<dir> cargo test -p mineworld-cli --test correction_memory -- --ignored --exact the_bounded_live_gate --nocapture`
  (defaults to the 9B pin; run under the coordinator's pause); luna — the same with
  `MINEWORLD_CORRECTION_GATE_PRESET=openai MINEWORLD_CORRECTION_GATE_MODEL=gpt-5.6-luna` and the key sourced as above.
  Results so far: Qwen 9B gate 9 PASS on (a)–(f) (§11.25); luna 2026-12-06 FAIL on (e) only (§11.28).

Let it run for about ten minutes (two simulated hours at Market Town's time scale 12), so that residents
speak to Alice at the café. Stop terminal 2 with Ctrl-C, then terminal 1 with Ctrl-C. Then:

```sh
$MW inspect $T/lm --last 3 | grep -E '^world|^head'      # the instance id, and the head time as t<seconds>
uv run mineworld-memory inspect $T/cognition-state/<instance>/memory.sqlite --seat alice recall --at <seconds> --trace
```

`<instance>` is the world instance the server printed (the one folder under `$T/cognition-state/`);
`<seconds>` is the head time without its `t`.

You should see: terminal 1 prints `world instance <instance>` and `alice: lm → rule (in-server until the
model's process takes the seat over)`; terminal 2 takes Alice's seat. The recall lists what Alice
remembers, and `--trace` cites for every line the fact ids it stands for; each cited id appears in
`$MW perceived worlds/market-town --save $T/lm --person alice`, so Alice remembers only what she
perceived. Start both terminals again with the same commands: the world resumes, and the same recall
still holds what she knew before. Stop the model (or never start it) and Alice keeps living on `rule`.

The commands exist on `main`. Whether Alice's replies actually use what she remembers is #565's
acceptance (its corrected-memory scenario and live gate); until #565 merges, record that part
`NOT RUN — waits for #565`.

## 3. What to send back

For each check: its number, PASS / FAIL / NOT RUN, and for each FAIL what was printed instead. Include
the commit (`git rev-parse --short HEAD`) the binary was built from.
