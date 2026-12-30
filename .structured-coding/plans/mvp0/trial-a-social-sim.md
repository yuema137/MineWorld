# MVP-0A social simulation — operator command checklist

**Status.** Checklist for the operator's trial of milestone MVP-0A, the headless social simulation
(operator ruling 2026-12-05; [`docs/MVP.md`](../../../docs/MVP.md) §13). It is a test script, not a
design authority: what each check must show is defined by acceptance items A-1 … A-9 in
`docs/MVP.md` §13.3. The Chinese mirror [`trial-a-social-sim.zh-CN.md`](trial-a-social-sim.zh-CN.md) is
the operator's copy; this English file is authoritative (`CLAUDE.md` §2.1 rule 5).

**Audit.** Every check below was last run as written on macOS on 2026-12-08, with the `mineworld` CLI built from
`main` @ `be60c2bec` (after #565, #677, #716 and MA-3b #751), and the examples it quotes are that run's
(evidence in the dry run's folder, `_evidence/mvp0a-dryrun-20261208/` beside the checkout; every check passed,
check 10's luna half once its configuration had one `[budgets]` table, as now written). Before that, every check was
run on 2026-12-06 with the CLI built from `main` @ `68a312f05`. Check 10 was run on
both models the operator requires (ruling 2026-12-06, "本地qwen和luna 5.6都得跑通"): the pinned local
`qwen3.5:9b-q4_K_M-mwgate` through Ollama and OpenAI `gpt-5.6-luna`. The first audit, on `963f0ae5`
(2026-12-05), ran checks 1–9 and only started check 10's server. After the #714 review, the new and changed
conditions were re-run on `68a312f05`. Checks 1–9 were re-run as now written, on a fresh save. Check 10's new
commands (the cited-id count, the recall comparison and the cost sum) were run on the files that the two models'
sessions had kept, without a new model session. In that luna run, the first session's call log was moved to
`spend-log/` rather than `calls/`. The trial adds no tooling: everything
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
# or, for faster runs: cargo build --release -p mineworld-cli  (4.4 min on 2026-12-08); MW=target/release/mineworld
T=../_trial-a                         # the trial's folder, outside the checkout
mkdir -p $T
```

Each run in checks 1–9 takes a few seconds: all their commands together ran in 18 s (debug, 2026-12-06) and in
34 s (release, 2026-12-08, on a loaded machine). Either build passes the same relations. Check 10 runs each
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
| main | On `main` (audited at `be60c2bec`). It includes FE-b #597, the wake spread #656, dialogue + memory #565, the quiet broken-pipe exit #675, the motivated residents' eating fix #677 (issue #600, closed), the example's `[budgets]` table #716 and lockstep run hosting MA-3b #751. |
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
`employment`, `consumption`, `sleep`, `needs`; 22 at `be60c2bec`), its seats (11), and `worlds/market-town is a valid World Pack.`
The decisions listing shows every seat as `rule; memory: default`.

### Check 2 — run it headless (A-1, A-2, A-3, A-4) · main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7a | tee $T/s7a.txt
$MW inspect $T/s7a --last 100000 | awk '$3=="fell-asleep" {t=substr($2,2); s=t%86400;
  printf "%02d:%02d\n", s/3600, (s%3600)/60}' | sort | uniq -c
$MW validate worlds/market-town > $T/validate.txt
for p in alice bob carol dev erin felix grace hana ivan visitor wanderer; do
  id=$(awk -v k=$p '$2==k {print $1}' $T/validate.txt)
  $MW perceived worlds/market-town --save $T/s7a --person $p --json > $T/$p.jsonl
  went=$(grep "\"event_type\":\"person-entered-place\",\"subjects\":\[\"$id\"\]" $T/$p.jsonl |
    grep -o '"place":{"entity":"[0-9]*"' | grep -o '[0-9]*' | sort -u |
    while read n; do awk -v n=$n '$1==n {print $2}' $T/validate.txt; done | sort -u | tr '\n' ' ')
  for place in $(grep -o '{ from: "[0-9:]*", place: [a-z-]*' worlds/market-town/people/$p.yaml | awk '{print $NF}' | sort -u); do
    case " $went" in *" $place "*) echo "$p reached $place";; *) echo "$p NEVER reached $place";; esac
  done
done
```

The second command lists when residents fell asleep (`fell-asleep` facts, by clock time). The loop takes each seat's
`routine:` places from its person file and checks them against the places that resident entered in the save
(its own `person-entered-place` facts). It uses only `mineworld` output, `grep` and `awk`.

Pass when, with no window, no network and no model:

- the header ends `(11 rule)`, and there is one `day` line per simulated day (`day 1` … `day 3`);
- `facts sold`, `facts items-consumed` and `facts portion-used` are present and above zero: residents
  buy food and eat it serving by serving (FE-b content, energy in kcal:
  `worlds/market-town/configure/needs.yaml`, 2000 kcal a day);
- `facts wage-due` is present and above zero, and money moves only as sales and paid wages:
  `money-transferred` = `sold` + (`wage-due` − `wage-unpaid`) + (`wage-deduction-due` −
  `deduction-unpaid`), a missing line counting as 0;
- `facts fell-asleep` and `facts woke` are present, and every `fell-asleep` time is at night, between 20:00 and
  06:00;
- the loop prints a line for every seat (11) and no `NEVER`: every resident entered every place its routine names
  within the three days;
- the `activity` line shows `move` above zero for every seat;
- `faults 0`.

Example at `be60c2bec` (the same counts as at `68a312f05` and `963f0ae5`; only the fact total moved): header
`decisions a2a0e779a366a6e1 (11 rule)`; `history 11021 facts`; `sold 47`, `items-consumed 29`,
`portion-used 87`, `wage-due 7`, `money-transferred 54` (= 47 + 7, no unpaid wage, no deduction),
`fell-asleep 34`, `woke 26`. Falling asleep: from 20:30 to 00:30 (20:30 once, 21:15–23:45 most nights, 00:00 and
00:30 twice each). The loop printed 37 `reached` lines for the 11 seats and no `NEVER`.

**What this check does not show:** that energy is kept in kcal (A-3) appears in no printed fact. `portion-used`
carries the portions left, not kcal, and the kcal figures (`nourishment-assigned`) are internal facts that
`perceived` does not show. The kcal content is the configuration (`worlds/market-town/configure/needs.yaml`, each
item file's `energy_kcal`), and FE-b #597's tests verify it.

### Check 3 — the same seed gives the same world (A-7) · main

```sh
$MW run worlds/market-town --headless --seed 7 --days 3 --save $T/s7b > $T/s7b.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7b.txt) && echo SAME
$MW replay worlds/market-town --save $T/s7a
```

Pass when both reports have a `history` line (`grep -c '^history' $T/s7a.txt $T/s7b.txt` prints 1 for each),
`diff` prints nothing and `SAME` follows (the reports may differ only in the header, which names the save, and
the wall time), and `replay` ends `… reproduced byte for byte`, its fact count equal to the `history` line of
`$T/s7a.txt`.

Example at `be60c2bec`: `8021 revision(s) re-executed from genesis, 11021 fact(s) and 4 snapshot(s)
reproduced byte for byte`.

### Check 4 — a different seed gives a different world (A-7) · main

```sh
$MW run worlds/market-town --headless --seed 8 --days 3 > $T/s8.txt
diff <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s7a.txt) \
     <(grep -v -e '^wall' -e '^\[mineworld\] run' $T/s8.txt) | head
```

Pass when `diff` prints differences and `$T/s8.txt` ends with `faults 0`. (Example at `be60c2bec`: they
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

Example at `be60c2bec` (unchanged from `68a312f05`): digests `a2a0e779a366a6e1` and `3c1981e97904a7ce`; with the spread, each morning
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

Example at `be60c2bec`: digests `3e98c9bdae9bb7b2` and `637bede51026abf8`; all motivated: `sold 115`,
`items-consumed 111`, `wage-due 7`, `money-transferred 122` (= 115 + 7). On `963f0ae5`, before #677, the
all-motivated run had no `sold` and no `items-consumed` line. Issue #600 was closed by #677 on 2026-12-06. Its
follow-up, F-600-1 (a resident whose schedule never passes a café still does not eat), was ruled by the operator
on 2026-12-06: the N-i design (a hungry person goes to the nearest place that has food) was frozen in #679
(`94e54eb9c`), and its implementation is PR #729, open at `be60c2bec`. Neither changes this check's relation.

### Check 7 — inspect the fact/event log (A-8) · main

```sh
$MW inspect $T/s7a --last 10
$MW biography worlds/market-town --save $T/s7a --person alice > $T/alice-biography.txt
head -20 $T/alice-biography.txt
$MW perceived worlds/market-town --save $T/s7a --person bob > $T/bob.txt
grep -E ' (sold|money-transferred|spoke) ' $T/bob.txt | head
$MW perceived worlds/market-town --save $T/s7a --person bob --json > $T/bob.jsonl
grep -oE '"utterance":"(I remember|Earlier)[^}]*' $T/bob.jsonl | head -3
grep -cE '"utterance":"(I remember|Earlier)' $T/bob.jsonl
```

Pass when `inspect` prints a line beginning `AC-9 every cause resolves: N fact(s) checked` with N equal to the fact
count of `$T/s7a.txt`'s `history` line (the line continues `; K caused by a process or a system tick are counted, not
resolved — …`, which is not part of the condition), and the last command prints a count of at least 1: Bob perceived at least one rule
reply recalling an earlier conversation. This is the rule half of A-5. Example at `be60c2bec`: N = 11021 (history
11021, 338 counted, not resolved), and 86 such utterances.

You should also see: `inspect` names the world instance, every system with its version, the head revision
and time, a count per fact type, the newest ten facts each with its cause, and the line
`AC-9 every cause resolves: N fact(s) checked; …`, N being the save's fact count (11021 at `be60c2bec`). `biography` lists Alice's life by time with named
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

Pass when the first header says `resumed …/s7a/world.sqlite at revision …`; both commands print a `history`
line, and the two are identical (three days, then two more, equals five days at once); and `replay` ends `reproduced byte for
byte`.

Example at `be60c2bec`: resumed at revision 8021; both `history` lines read `18105 facts, fingerprint
cc22b0becac7db67`; `replay` reproduces 13357 revisions. Interrupting a `run` with Ctrl-C and re-running the
same command finishes the same world.

### Check 9 — a model seat without a model (A-6) · main

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml
$MW run worlds/market-town --headless --seed 7 --days 1 \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml > $T/alice-lm-run.txt
grep -E '^\[mineworld\]|faults' $T/alice-lm-run.txt
```

You should see: `alice lm → rule (run hosts no out-of-process model unless run --cognition hosts it in lockstep)`
in the listing (the listing names `run --cognition`, ARC-383), a run header ending
`(11 rule); alice: lm → rule (run hosts no out-of-process model; its fallback leaves own-will acts alone)`,
and the run completes with Alice driven by her fallback, `rule`, which casts no vote in her name (ARC-407). The world
never needs a model. (This example list replaces Market Town's
own `decisions.yaml`, so its runs have no wake spread; that is the list's choice, not a fault.)

### Check 10 — an LM seat that remembers (A-5, A-6) · main; qwen; luna

Run this check once per model: the pinned local model through Ollama (`qwen`) and OpenAI `gpt-5.6-luna`
(`luna`). The operator ruled on 2026-12-06 that both must pass. Give each model its own folder, so that its world
and memory are its own:

```sh
TQ=$T/qwen; TL=$T/luna; mkdir -p $TQ $TL
```

**The configuration for each model** is a copy of `cognition/lm-controller/examples/local.toml` with the changes
below.

**qwen** (`$TQ/local.toml`). Copy the example and change only `model`, under `[backends.local]`, to
`model = "qwen3.5:9b-q4_K_M-mwgate"`. Since #716, the example itself sets `structured_output = "json_schema"`,
the setting #565's live gate 9 used for this model, and a `[budgets]` table of 120 calls an hour and 2 000 000
tokens a day. Only `structured_output` matches gate 9; gate 9's budgets and controller settings differed
(7 calls an hour, `max_calls = 1`, `feeling = false`), so this is not gate 9's configuration. The `[budgets]` table
is enough for this check: the defaults, 20 calls and 30 000 tokens, stopped the seat after about
seven consults. Without `ledger`, the budget's count lives in memory and restarts with each session, which does no
harm for a model that costs nothing.

**luna** (`$TL/local.toml`):
- under `[recording]`, set `mode = "record"` and add `cassette = "calls.jsonl"`, so that every call and its token
  usage are logged;
- under `[tiers]`, set `social = "luna"`;
- **delete the example's own `[budgets]` table** (the two lines `calls_per_wall_hour = 120` and
  `tokens_per_wall_day = 2000000` under `[budgets]`, with the comment block above it). Since #716 the example has
  that table, and the block below brings its own: with both, terminal 2 stops at once with
  `[cognition] …/local.toml: Cannot declare ('budgets',) twice (at line 43, column 9)` (dry run, 2026-12-08);
- replace `[backends.local]` with this block:

```toml
[backends.luna]
preset    = "openai"                 # key_env = OPENAI_API_KEY, read from the environment only
model     = "gpt-5.6-luna"
reasoning = "off"

[budgets]
ledger              = "cognition-state/budget.sqlite"   # kept across sessions, so the per-seat ceilings span both
calls_per_wall_hour = 120
tokens_per_wall_day = 2000000
max_in_flight       = 2                                 # the default, stated as run
call_timeout_s      = 20                                # the default, stated as run
```

After these changes the file has exactly one `[budgets]` table, the one above, and its tables are, in order:
`[recording]` (`mode = "record"`, `cassette = "calls.jsonl"`), `[tiers]` (`social = "luna"`, `summarize = "none"`),
`[backends.luna]`, `[budgets]`, then the example's unchanged `[controller]`, `[retry.*]` and `[breaker]`. Check it with
`grep -c '^\[budgets\]' $TL/local.toml`, which must print `1`.

Budgets per world day (MA-3a, PR #691) are not used here: `calls_per_world_day` and `tokens_per_world_day` are off
unless set under `[budgets]`. A `ledger` written by a build before MA-3a is not migrated. On the first start it is
renamed to `cognition-state/budget.sqlite.schema1` and a fresh ledger replaces it, and terminal 2 prints one
`[cognition] budgets.ledger:` line that says so. Run both luna sessions on the same build, so that the ceilings
span both.

**Each model, in turn** (`X` is `$TQ` or `$TL`). Use two terminals from the checkout root, then a third for the
inspection. In terminal 1, run the world headless, with Alice on the language model and everyone else on rules:

```sh
$MW server worlds/market-town --town --invite trial-a-invite \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save $X/lm
```

In terminal 2, run the LM controller. Its configuration's relative paths resolve beside the file.

For luna, first put the key into this shell only. Only `OPENAI_API_KEY` is exported, and it is never printed. Any
shell that already has `OPENAI_API_KEY` set works too. `~/.config/mineworld/secrets.env` is the operator's own local
file, not something MineWorld needs at run time.

```sh
. ~/.config/mineworld/secrets.env; export OPENAI_API_KEY; test -n "$OPENAI_API_KEY" && echo "key set"
```

Then run the following for either model. If port 7878 is already taken, give terminal 1
`--listen 127.0.0.1:<port>` and set `server = "ws://127.0.0.1:<port>/ws"` in `local.toml` to match.

```sh
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $X/seats.json
MINEWORLD_INVITE=trial-a-invite uv run python -m mineworld_cognition --config $X/local.toml
```

Let it run for ten minutes: ten simulated minutes at Market Town's default time scale 1 (real time since RP-a, `ARC-391`,
Q-RP-1 B), or pass `--time-scale 12` to terminal 1's `server` to fast-forward (about two simulated hours), enough for
residents to speak to Alice at the café. Stop terminal 2 with Ctrl-C, then terminal 1 with Ctrl-C. **Write down terminal 2's last line**
(`alice: consults N, acted M, invalid_answers …, fallbacks …, budget_refusals …`). If a `[budgets]` ceiling
stops the seat, terminal 2 prints, once per ceiling and window: `[cognition] alice: budget reached:
tokens_per_wall_day <spent> of <ceiling> tokens used in the rolling 24 h (this call asked <n> more); no model call
until the window frees. Raise [budgets] tokens_per_wall_day in the cognition configuration.` For the calls ceiling,
the line names `calls_per_wall_hour` and the rolling hour. `budget_refusals` counts those consults, and Alice falls
back to `rule` for them. Then:

```sh
$MW inspect $X/lm --last 3 | grep -E '^world|^head'      # the instance id, and the head time as t<seconds>
uv run mineworld-memory inspect $X/cognition-state/<instance>/memory.sqlite --seat alice recall --at <seconds> --trace > $X/recall-1.txt
$MW perceived worlds/market-town --save $X/lm --person alice > $X/alice-perceived.txt
grep -oE '^ +[0-9]+: held' $X/recall-1.txt | grep -oE '[0-9]+' | sort -u > $X/cited.txt
awk '{print $1}' $X/alice-perceived.txt | sort -u > $X/perceived-ids.txt
echo "cited $(wc -l < $X/cited.txt)  not perceived $(comm -23 $X/cited.txt $X/perceived-ids.txt | wc -l)"
$MW perceived worlds/market-town --save $X/lm --person alice --json > $X/alice.jsonl
grep '"speaker":{"entity":"10"' $X/alice.jsonl | grep -oE '"utterance":"[^}]*' | tail -8
```

- `<instance>` is the world instance the server printed: the one folder under `$X/cognition-state/`. Beside it are
  files, not folders: `alice.decisions.jsonl`, `alice.resume` and, for luna, `budget.sqlite`.
- `<seconds>` is the head time without its `t`.
- Entity 10 is Alice.

**luna only, before the second session:** move the first session's call log aside. A clean stop leaves
`calls.jsonl`, which the next session would replace. An interrupted stop leaves `calls.jsonl.partial`, which stops
the next session from recording.

```sh
mkdir -p $TL/calls; mv $TL/calls.jsonl $TL/calls/session-1.jsonl; [ -f $TL/calls.jsonl.partial ] && mv $TL/calls.jsonl.partial $TL/calls/session-1-interrupted.jsonl
```

Start terminals 1 and 2 again with the same two commands; do not copy `local.toml` again. Run for five minutes, stop
both as before, and write down terminal 2's last line again. Then write `recall-2.txt` the same way, at the new head
time, and compare the two recalls:

```sh
for f in recall-1 recall-2; do grep -E '^[A-Z][a-z]+ [A-Z][a-z]+: met' $X/$f.txt |
  awk -F': ' '{n=split($2,a,", "); sub(/ exchanges.*/,"",a[n]); print $1 ":" a[n]}' | sort > $X/$f.people; done
join -t: -a1 -e MISSING -o 0,1.2,2.2 $X/recall-1.people $X/recall-2.people |
  awk -F: '$3=="MISSING" || $3+0 < $2+0 {bad++; print "LOST " $0} END {print NR " people in recall-1, " bad+0 " lost or with fewer exchanges"}'
```

**luna's cost:** sum the token usage of both sessions' logs, at US$0.20 per million input tokens and US$1.20 per
million output tokens (OpenAI's price for `gpt-5.6-luna`, read 2026-11-29):

```sh
cat $TL/calls/*.jsonl $TL/calls.jsonl | grep -o '"input_tokens": [0-9]*\|"output_tokens": [0-9]*' |
  awk -F': ' '/input/ {i+=$2; n++} /output/ {o+=$2} END {printf "calls %d  input %d  output %d  US$%.4f\n", n, i, o, i*0.20/1e6 + o*1.20/1e6}'
```

**Pass, for each model, when all of these hold:**
- terminal 1 printed `alice: lm → rule (in-server until the model's process takes the seat over)` in both sessions;
- `acted` is above zero in **both** sessions' last lines, so the model drove Alice before and after the restart;
- the `cited … not perceived …` line shows at least one cited id and `not perceived 0`, so every fact the trace
  cites is one Alice perceived;
- after the restart, terminal 1 printed `resumed …`;
- the comparison names at least one person and prints `0 lost or with fewer exchanges`: everyone Alice knew before
  the restart is still recalled, with at least as many exchanges.

There is no minimum for `acted`, because `docs/MVP.md` defines none. Record both sessions' consults, acted,
invalid_answers and fallbacks anyway (§3), so that a mostly invalid run stays visible.

**Reading the counts.**
- **`acted` > 0 stays the pass relation.**
- **`invalid_answers` counts failed attempts, not consults.** It counts one per attempt whose answer was invalid,
  and a consult may retry, so it can exceed `consults` (session 1 of the qwen example: 11 of 10).
- **A healthy session acts on most consults,** with few invalid answers and timeouts compared with its consults, as
  the luna example and qwen's session 2 show.
- **If invalid answers or timeouts outnumber `acted`,** as in qwen's session 1 (acted 4, 6 timeouts), the machine is
  probably loaded. Check `uptime`, rerun on a quiet machine, and report the load with the result.

**What this check does not show.**
- A-5 also requires that the memory store hold *only* what Alice perceived. This check verifies that only for the
  ids the trace cites. The rest of the store rests on #565's own acceptance: its corrected-memory scenario.
- Whether Alice's replies actually use what she remembers is also #565's acceptance: that scenario plus live gate 9
  on the pinned qwen model. The same gate on luna (2026-12-06) failed on (e) only
  (`pr-playable-dialogue-memory.md` §11.28). Under the both-models rule, that half stays open on luna until a fix
  passes the gate on both models. The fix is B2 (`pr-dialogue-b2-fact-recalls.md`, frozen 2026-12-06),
  implemented in PR #771, open at `be60c2bec`. Until #771 merges and its gate passes on luna, record this half of
  A-5 on luna as `NOT RUN — waits for #771` (§3). It is not one of this check's pass relations, which stand.

Stopping the model, or never starting it, leaves Alice living on `rule`, as check 9 shows.

Examples (2026-12-08, both models at `be60c2bec`, each followed from the configuration as written above: qwen's
first run, and luna's re-run after the G-1 correction. luna's first run that day, with the duplicate `[budgets]`
table removed by hand, also passed: 25/24 and 16/16, US$0.0191. The 2026-12-06 examples at `d69d8b815` and
`68a312f05` had the same outcome).

| | qwen `qwen3.5:9b-q4_K_M-mwgate` | luna `gpt-5.6-luna` |
| --- | --- | --- |
| Session 1, 10 min | consults 18, acted 14, invalid answers 2, fallbacks 1, budget_refusals 0 (2 timeouts; load 3.5) | consults 18, acted 15, chose_nothing 3, invalid answers 0, fallbacks 0 |
| Session 2, 5 min | consults 18, acted 16, invalid answers 2, fallbacks 1, budget_refusals 0 (2 timeouts) | consults 25, acted 25, invalid answers 0, fallbacks 0 |
| `cited … not perceived …` | `cited 34  not perceived 0` (recall-2: 31, 0) | `cited 34  not perceived 0` (recall-2: 29, 0) |
| Comparison | `11 people in recall-1, 0 lost or with fewer exchanges`; Bob 7 → 24, Grace 22 → 37, Vera 20 → 40 | `11 people in recall-1, 0 lost or with fewer exchanges`; Bob 25 → 45, Grace 17 → 51, Vera 9 → 11 |
| Alice's lines (examples) | "Morning, Bob. Coffee?"; "You remembered again. I'll try not to drop the beans." | "Yes, I remember. Grace said it was busy, and she wasn't wrong. I'm still catching up from that late start." |
| Cost | US$0 | `calls 43  input 76900  output 3804  US$0.0199` |

Before #716, the example had `structured_output = "none"` and no `[budgets]` table. A run at `68a312f05` that
copied it and changed only `model` failed:
- of 14 consults, Alice acted on 0 and gave 14 invalid answers (`not_offered`, `unknown_person`, timeouts);
- after about seven consults, the default token budget refused every further call.

### Check 11 — a model seat in a headless run (A-5, A-7) · main; qwen

`mineworld run --cognition` hosts Alice's `lm` seat in lockstep (`ARC-383`): the world waits for each consult, so
one simulated day with the local model takes as long as its consults take. Use the qwen configuration of Check 10
(`$TQ/local.toml`) without its `server` line, and a fresh folder:

```sh
TH=$T/headless; mkdir -p $TH
grep -v '^server' $TQ/local.toml > $TH/local.toml
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > $TH/seats.json
grep -E '^(decisions_json|store)' $TH/local.toml   # the copied example already has decisions_json = "seats.json" and store = "cognition-state"
$MW run worlds/market-town --headless --seed 7 --days 1 --save $TH/save \
    --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml \
    --cognition -- .venv/bin/python -m mineworld_cognition --lockstep --config $TH/local.toml > $TH/run.txt
grep -E '^\[mineworld\]|^lockstep|faults|talk' $TH/run.txt
$MW replay worlds/market-town --save $TH/save
```

You should see: a run header ending `alice: lm (lockstep cognition)`, a line `lockstep   2880 steps, …`, at least
one `requests   talk accepted` line, `faults     0`, and the replay passing with no cognition process running. If
the model fails three times in a row, the run stops naming it; run the same command again and it resumes.

Example at `be60c2bec` (2026-12-08, 227 s): `lockstep   2880 steps, 16 submits, 5 handbacks (this invocation)`,
`requests   talk accepted 101`, `faults     0`, and `2442 revision(s) … 3547 fact(s) and 3 snapshot(s) reproduced byte for
byte`. The `activity` line shows `alice move 1`: an LM seat walks only when the model answers `go`, so Alice may
barely move in a day. That is how the LM controller works, not a condition of this check.

## 3. What to send back

For each check: its number, PASS / FAIL / NOT RUN, and for each FAIL what was printed instead. For check 10,
also send, for each model and each session, terminal 2's `consults`, `acted`, `invalid_answers` and `fallbacks`,
and luna's cost line, and record A-5's attribution half on luna (whether Alice's replies cite the lines that hold the
facts, #565 gate (e)) as `NOT RUN — waits for #771` until #771 merges. Include the commit (`git rev-parse --short HEAD`) the binary was built from.
