# PR S28-g2: the 100-person memory gate runs in parts

## DESIGN FROZEN (operator approved 2026-12-29, item 5)

The operator's words: "全部同意" and "方向基本都同意，但是要注意generic 不要hardcode". Q-P-1 and Q-P-2 are both answered "yes"
(§11). The second sentence binds: generic, nothing hardcoded; §2.4 says how. Revision 4 (2026-12-29) adds this header,
§2.4, AC-P-9 and the answers. Nothing else changed since r3.

**Rulings it changes:** QS28g-2 stays (one file for 100 people on Linux), but is reached by three processes in a chain
instead of one. The time to a final release rises from at most 6 hours to 7 to 13.

**Base:** `origin/main` at `dc0273b48`.
**Issues:** #846 (the weekly is red), #779 (closed: runner speed, not code), #790 (S-4, a separate small change; §8).
**Amends:** `pr-s28g-scale-gates.md` §5.5 and its amendment of 2026-11-30. `ARC-83` gets a note.
**Stays as ruled:** one file for 100 people on Linux and one file per block on macOS and Windows (QS28g-2), 300 days,
the checks S-1 to S-9 and their bounds, weekly and before every release, 360 minutes for a job. **One check covers less
than before:** S-4 on Linux (§3.1).

## 1. The problem

The gate no longer fits into one job. Since #852 people talk more, as intended, so there is more to remember: 48.8 M
facts became 58.2 M (+19%). The cost per fact is the same.

| Job, 100 people | Last pass | Since #852 | Limit |
| --- | --- | --- | --- |
| Linux | 340 min (12-13, a fast runner) | cut off at 360 min; about 400 to 415 min expected on a fast runner | 360 min |
| Windows | 355 min (12-12) | cut off at 360 min | 360 min |
| macOS | 220 to 239 min | 279 min | 360 min |

GitHub's own limit for a hosted job is six hours, so the limit cannot rise. Runner speed varies by up to 1.7 times on
Linux and 1.9 times on Windows for the same work (#779).

A release needs this gate green on the commit that is tagged. While the gate cannot finish, no final release can be
tagged.

## 2. The jobs

**On each system one job runs the world and hands on its save. The other jobs only read that save.**

| Workflow job | Work | Starts after |
| --- | --- | --- |
| `memory-scale-100-<system>-world` | runs the 300 days, checks the save with `inspect`, hands it on | nothing |
| `memory-scale-100-linux-1` to `-3` | 34, 34 and 32 people in key order, all into **one file** that is passed on | the world, and the part before it |
| `memory-scale-100-windows-1` and `-2` | blocks 01 to 04, and blocks 05 to 09; one file per block | the world |
| `memory-scale-100-mac-1` | all nine blocks | the world |

### 2.1 The hand-over was measured

Draft r1 let every part run the world again, because it took the save for 4 to 5 GB and its transfer for impractical.
**Both were wrong.** The figure had been scaled up from a small save, and most of a small save is a fixed part.

Measured on hosted runners on 2026-12-24 (run 51619681136) with the 100-person world at `b72b5cb42`:

| | Linux | Windows |
| --- | --- | --- |
| Save after 20 days | 66 MB | 66 MB |
| Save after 40 days | 109 MB | 109 MB |
| Save after 60 days | 152 MB | 152 MB |
| **Projected for 300 days** (the growth is even) | about 670 MB | about 670 MB |
| Upload of 760 MB | 18 s | 21 s |
| Download of 760 MB | 17 s | 24 s |
| Run of 20 days | 239 to 258 s | 305 to 333 s |

The 760 MB are five copies of the save after 60 days. So the transfer takes under a minute. It replaces a run of the
world of an hour or more in every part but one. Packing with `zstd` first saved about 16% and is not worth a step.

**Sixty days do not prove three hundred.** The shape does not depend on it: at the measured 35 to 45 MB/s even 5 GB
would take two to three minutes each way, against an hour for the world. The world job prints the size of its save, so
the real figure is known after the first run. The run itself grew a little slower with each 20 days. If that goes on
evenly, the world takes about 76 minutes on Linux and not 62; the parts are not affected.

### 2.2 Expected times, in minutes

"Fast" is the Linux runner of 12-12; "slow" is 1.7 times that. For Windows there is only one finished run (12-12), which
was a slow one. Two later runs were cut off, so a slower runner than that exists. All absorb and rebuild times are the
measured stages of 12-12 raised by 19%.

| Job | Build | World | Absorb | Rebuilds (people) | Total | Total with 20% more facts |
| --- | --- | --- | --- | --- | --- | --- |
| Linux, world | 5 | 62 | | | fast 68, slow 115 | slow about 135 |
| Linux, parts 1 and 2 | 5 | | 112 | 5 (4 each) | fast 123, slow 211 | slow about 250 |
| Linux, part 3 | 5 | | 106 | 5 (2) | fast 117, slow 200 | slow about 240 |
| Windows, world | 10 | 79 to 119 | | | 90 to 130 | about 155 |
| Windows, part 1 | 10 | | 126 | 12 (4) | 149 | about 180 |
| Windows, part 2 | 10 | | 136 to 145 | 24 (6) | 171 to 180 | about 215 |
| macOS, world and part 1 together | | | | | 279 today, plus a second build and the transfer | about 340 for both; each job alone stays well below 360 |

- **The last Linux part has the largest file,** the canonical text of all 100 people and the checks of the whole file.
  In the run of 12-12 the text of 100 people took 1.1 s, so these add less than a minute. It has two people fewer and
  only two to rebuild. Whether absorbing is slower into a larger file is not known; the first run shows it.
- **Room to grow.** On the slow Linux runner the longest part passes 360 minutes at about 74% more facts. On Windows,
  part 2 passes it when the runner is about twice as slow as the slow one of 12-12, or the facts double.
- **Why Windows is cut after block 04.** A Windows runner absorbs four blocks at a time, each in its own process. Blocks
  01 to 04 are one round. Block 09 has only four people, so 05 to 09 are one round and a short one.
- **macOS** is not cut further. It gets the same two stages so that all systems use one path.

| From start to end | Linux | Windows | macOS |
| --- | --- | --- | --- |
| Without waiting for a runner | 7.2 h fast, 12.3 h slow | about 5.2 h (runner of 12-12) | about 4.8 h |

**Cost.** The three systems together use about an hour of runner time more than one job each would. In r1 it was 6.5 to
8.5 hours more. At most four jobs run at once.

### 2.3 The pieces

- **Harness.** `run_scale` is cut into its two stages: `run_world` writes the save and `world.json`; `absorb_part` takes
  a save. `ScaleSpec` gets `part: tuple[int, int]` (k, n), by default (1, 1). `groups` gives the people of part k. The
  12-person gate and the probes call both stages in one process, as today.
- **Layer.** `memory-scale-100` accepts `--shard world` and `--shard K/N`. No new layer.
- **`handover-save-<system>`:** the closed save without `-wal`, and `world.json` with the commit, the world, its
  instance, seed and days, and the SHA-256 and size of the save. Kept for 7 days. **The SHA-256 is taken before the
  first `inspect` or `perceived`,** on both sides, because both open the save for writing (WAL mode).
- **`handover-memory-<k>`:** the closed `memory.sqlite` and `part.json` (§3). Kept for 7 days.
- **The hand-overs are not named `weekly-…`.** `report` downloads `weekly-*`, and would fetch about 2 GB with them.
- **Every hand-over is uploaded with `if-no-files-found: error` and `overwrite: true`.** An empty one then fails in the
  job that made it, and a job that is run again can replace its own; without `overwrite` the upload refuses the name.
- **Every job puts its `world.json` or `part.json` into its verdict artifact** (`weekly-…`) as well. Linux part 3, both
  Windows parts and macOS hand nothing on, so `report` could not check them otherwise.
- **S-2 and S-3 count everybody in the file,** not only the people of this process: from the second Linux part on, the
  file holds more people than the process absorbed.
- **Each part prints its process's memory after every person** (§3.1).
- **Rebuilds (S-5):** the ten sampled people stay the same ten. Each part rebuilds those of its own people.

### 2.4 The numbers are parameters of the check

They stand in one table, the **plan of the gate**, in `scripts/memory_gate.py`, each with its unit and its reason. (Until
2026-12-29 this said "beside `ScaleSpec`"; the report's job checks out `scripts/` alone, and the harness can read it there.) The harness, the
layer, the report and the self-test read them there. No other place in the code states them.

| Parameter | Unit | Value | Reason, written beside the value |
| --- | --- | --- | --- |
| `world` | path of a World Pack | the 100-person world, as today | QS28g-2 |
| people | persons | **not stated:** counted from the World Pack | a second number could disagree with the world |
| `days` | world days | 300 | as ruled for the gate |
| `parts`, Linux | people in each part | 34, 34, 32 | the longest part takes about 211 minutes on a slow runner; none is above `people_at_most` |
| `parts`, Windows | blocks in each part | 4, 5 | a runner absorbs four blocks at a time (§2.2) |
| `parts`, macOS | blocks in each part | 9 | everything fits into one job |
| `people_at_most`, Linux | people one process absorbs | 34 | what Q-P-2 approved |
| `limit_minutes` | minutes of one job | 360 | GitHub's limit for a hosted job |
| `keep_days` | days a hand-over is kept | 7 | one week's run can be continued until the next |
| `overdue_after` | days without a finished run | 8 | as today: a week and a day |
| `running_at_most` | days | 2 | a run lasts up to about 13 hours and has begun up to 15 hours late (§7) |

- **The plan is refused, by name, if its parts do not add up to the people or blocks of its world, or if a part is larger
  than `people_at_most`.** So another world, or
  one that grew, needs another line in the table and cannot leave people out unnoticed.
- **A workflow file cannot read the table.** `weekly.yml` has to write the shards, the time limits and the days a hand-over
  is kept. The self-test compares each with the plan, and a difference fails.
- **No name in code.** The harness takes the people from the World Pack, in key order, and the blocks from the endings of
  their keys, as today.
- **Proof on another world (AC-P-9).** The equality test of §3 also runs on a small town made by `tools/worldgen/town.py`,
  with other names, another number of people and uneven parts. It fails if 100, 34 or the name of a bundled world is
  written into the code.

## 3. The chain's file equals the file of one pass

**The claim** is about contents: `MemoryHome.dump_lines()`, the home's canonical text, is the same for both. It is not
that the SQLite bytes are the same, although they had the same size in the trial.

**Why it should hold.** The gate absorbs one person after another, in key order. Each frame is committed before the
next. Between two people nothing is kept in the process that a later person reads. All parts read the same save.

**Trial, already run** (`main` at `dc0273b48`, macOS). One pass was compared with four parts, each in its own process,
with the file closed, copied and opened again in between:

| World | Facts | Canonical text | Every person's results | Physical bytes | File bytes |
| --- | --- | --- | --- | --- | --- |
| Café, 12 people, 12 days | 309,104 | equal, 29,694 lines | equal | equal | equal |
| Café tiled to 24 people, 8 days | 407,462 | equal, 49,445 lines | equal | equal | equal |

**The trial is too young.** Chapters, the plateau and long retention come only with age. So before the implementation is
merged, the 12-person café runs once for 300 days, as four parts and as one pass, and both are compared (AC-P-1).

**It is proved again, in three places:**

1. **Each pull request that touches the harness, the memory code or the café:** the short trial above becomes a test in
   the `memory-scale-probe` area. It takes about two minutes.
2. **Each link of the chain.** `part.json` holds the commit, k and n, the SHA-256 of the save it read, the SHA-256 of
   the file it started from, the SHA-256 of the file it leaves, and the SHA-256 of each person's canonical text. **A
   person's digest is taken right after that person, before the next one is absorbed,** so a change within one part is
   caught as well. The next part refuses, by name, a file with another commit, another save, a wrong k, or another
   digest.
3. **The last part.** It takes the canonical text of every one of the 100 people from the finished file and compares
   each with the digest its own part wrote. So a later person that changed an earlier one is caught. Then it checks the
   whole file: S-2, S-3 and S-6, as today. S-5 still compares ten people with a rebuild of each alone.

### 3.1 S-4 covers less on Linux

Today one Linux process absorbs 100 people, and S-4 bounds its peak memory. In the chain a process absorbs at most 34.
So memory that grows from person to person inside one process would be seen up to 34 people and not to 100. A real host
runs one process for as many people as live in its world.

What is known: in the finished run of 12-12 the one process peaked at 242 MB after 100 people, about as much as the gate
with 12 people (240 MB). Nothing that grows has been seen. Each part prints its process's memory after every person, so
a steady rise would show long before the 34th. The bound stays, S-4 is judged in every part, and the report says "34
people per process". On macOS and Windows nothing changes: there a process always absorbed one block of 12.

## 4. What a failed or cancelled job reports

Later parts of the chain run even if an earlier one failed (`if: !cancelled()`), so each writes its own verdict. They do
not start after somebody has cancelled the week, as `always()` would let them. Every job is a row of its own in
`WEEKLY_JOBS`: four for Linux, three for Windows, two for macOS.

| What happens | Row of that job | Rows that depend on it | The week |
| --- | --- | --- | --- |
| The world job fails or is cut off | FAIL or INCONCLUSIVE | all parts of that system: INCONCLUSIVE, "not run: no save was handed on" | red |
| A check fails in part 2 | FAIL, with the S-n | see below | red |
| Part 2 is cut off or cancelled | INCONCLUSIVE, "timed out or cancelled" | part 3: INCONCLUSIVE, "not run: part 2 passed on no file" | red |
| Part 2's file is refused by part 3 | PASS | part 3: FAIL, with the reason | red |
| A runner is lost | INCONCLUSIVE, no verdict | INCONCLUSIVE, as above | red |

- **A failed check does not stop the chain.** If the file is complete, it is passed on, so that one Sunday shows
  everything that is wrong.
- **A part that did not finish passes nothing on.** The artifact is written only after the last commit and the digest. A
  file from an unfinished part can therefore not be taken up.
- **"Re-run failed jobs" continues from the job that failed.** The earlier hand-overs stay (to be confirmed in the first
  run). The upload replaces a file of the same name (`overwrite: true`). After it, files and verdicts of different
  attempts lie side by side; §6 says how the report tells whether they belong together.
- **GitHub counts a skipped job as no failure.** So the workflow alone would not be red if a middle part were skipped.
  The `report` job is what makes it red: a row without a verdict is INCONCLUSIVE, and any row that is not PASS makes the
  report fail. That rule exists today; §6 tests it for a skipped part.

## 5. The hand-overs and the artifact limits

| | Size |
| --- | --- |
| The save, one for each system | about 670 MB (projected, §2.1) |
| The memory file with all 100 people, 300 days (runs of 12-12 and 12-13) | 54.7 MB |
| The same since #852, expected | 55 to 65 MB |
| The two memory files passed on (34 and 68 people) | below 25 MB and 45 MB |
| All hand-overs of one week | about 2 GB |

The 500 MB of storage in GitHub's free plan does not apply to public repositories, whose storage is free by GitHub's
billing pages, and this one is public. The measurement of §2.1 stored about 2.8 GB in one run without a refusal. Seven
days of retention keep at most one or two runs.

## 6. Nothing can be left out

**The release check does not change.** It asks whether the workflow run of that name on that commit is green. The run is
green only if `report` is, and `report` is green only if every row is PASS.

**The nightly verdict (#298) never contained the weekly's result, and will not.** It only says whether a weekly run has
finished within eight days, and a red one counts as finished. The alarm for a red week is the weekly's own issue (#846).

**`report` checks what the parts hand it, not only their verdicts:**

- The parts of a system together hold all people of the plan's world, each exactly once. So a wrong division cannot pass as green.
- All `world.json` and `part.json` files name the same commit, and it is the commit of the run.
- All parts of a system read the save that its world job made, by SHA-256.
- Each Linux part started from the file that the part before it left, by SHA-256; part 1 started from none. So files of
  different attempts that do not belong together make the week red.

**The self-test of `ci_nightly.py` is extended:**

- The jobs of `weekly.yml` are exactly `WEEKLY_JOBS` and `report`, and `report` needs every one of them (as today).
- For each system there is one world job, and the shards named in the workflow are exactly 1/n to n/n of one n, each
  once.
- Each part needs its system's world job and downloads its save. Each Linux part from the second on needs the one before
  it and downloads its file.
- Every hand-over has `if-no-files-found: error` and `overwrite: true`, and no hand-over is named `weekly-…`.
- Every job's verdict artifact holds its `world.json` or `part.json`; a missing one makes the report red.
- Every job has 360 minutes. The rule "exactly three jobs" becomes "one job for each entry of `WEEKLY_JOBS`".
- A report with a skipped, cancelled or missing part is red, and so is one with a broken chain.

## 7. The alarm's text

When no run has finished for eight days, the nightly writes "find why its schedule did not start", also when the
schedule did start and the run was cut off. Runs have begun up to 15 hours after their planned time (09:42 and 18:23 UTC
for 03:41), and a run will now last up to about 13 hours. So on Monday's nightly a healthy run may still be going.
`weekly_overdue` will look at the newest run that did not count:

| Newest run | What the nightly does |
| --- | --- |
| none since the last finished one | as today: find why the schedule did not start |
| still running, started less than two days ago | **no alarm**; the log says "run N is still running" |
| still running, started two days ago or more | alarm: "run N of <date> has not ended" |
| ended as `cancelled` | alarm: "run N of <date> was cut off or cancelled: <the jobs>. The schedule works; see the run" |

GitHub reports a time-out and a cancellation by hand with the same word, so the text names both. The marker that
prevents repeats includes that run's number, so a new cut-off is said once. The nightly still starts nothing by itself.

## 8. S-4 on the 12-person gate: not part of this design

The nightly gate with 12 people is red on macOS because of S-4. That gate keeps the id of every fact for S-9; the gate
with 100 people keeps none. So nothing in this design depends on it. The measurement, with the numbers that decide it,
and the change are in #790.

## 9. Alternatives

| Way | Why not |
| --- | --- |
| Every part runs the world itself (r1) | 6.5 to 8.5 hours of runner time a week more, against a transfer of under a minute |
| One world job for all three systems | Then the world would run for 300 days on one system only. Each system runs it today |
| Two Linux parts | About 300 min on a slow runner; another rise like the last one would break it again |
| One file per block on Linux as well | Fits in one job, but nothing asks any longer whether one file serves 100 people. That is the operator's question QS28g-2 |
| Fewer days or fewer people | Weakens what was ruled |
| A larger or our own runner | Costs money, or keeps the operator's machine busy for hours |
| Absorb several people at once into one file | SQLite has one writer; it would test something no host does |
| Read ahead: parse the facts in a second process | Reading and parsing is about 28% of the absorb stage on Linux (4,437 of 16,122 s), so at best it saves that. The gate would fit on a fast runner only |
| Make the absorb itself faster | Worth a look for its own sake: about 0.24 ms for each fact. For a player it is under a second for each world day. No reason to hold up the gate |

## 10. Order of work

1. The harness: the two stages, parts, `world.json`, `part.json`, the refusals, and the equality test. No workflow
   change yet.
2. `weekly.yml`, the layer's shard, `WEEKLY_JOBS`, the report's checks, the self-test, the alarm's text, the `ARC-83`
   note, and the amendment in `pr-s28g-scale-gates.md`.
3. Before the merge: the 300-day café as four parts against one pass (§3).
4. Before the merge: one run of the workflow on a `scratch/…-weekly` branch. It uses hosted runners for up to about 13
   hours and costs no money. It needs the coordinator's word first.

| Acceptance | |
| --- | --- |
| AC-P-1 | One pass and four parts give the same canonical text and the same results for every person: in each pull request on the short worlds, and once on 12 people for 300 days before the merge |
| AC-P-2 | A file with a wrong commit, save, part number or digest is refused, each by name; so is a damaged save |
| AC-P-3 | A job that ends early passes nothing on; the next one says which job is missing |
| AC-P-4 | A person changed by a later person is caught, within one part and across parts |
| AC-P-5 | The report is red for a failed, cancelled, skipped or missing part, for a broken chain, and when a person is missing or counted twice |
| AC-P-6 | The release check refuses a commit whose run lacks a part |
| AC-P-7 | The alarm says "cut off or cancelled" for such a run, once only, and says nothing for a run that is still going |
| AC-P-8 | A run on hosted runners is green, or red only for a reason that it names; each job's time is recorded here |
| AC-P-9 | A made town, with other names, another number of people and uneven parts, passes the equality test; a plan whose parts do not add up to its world is refused; a shard, limit or number of days in `weekly.yml` that differs from the plan fails the self-test |

| Commit | Implemented | Validated | Reviewed |
| --- | --- | --- | --- |
| Design r1 | [x] | the trial of §3 | [x] red team, 2026-12-24: do not freeze; D1 to D7 |
| Design r2 | [x] D1 to D7 taken in | the transfer of §2.1 | [x] red team, 2026-12-24: PASS for the freeze with E1 to E6 |
| Design r3 | [x] E1 to E6 taken in | N/A: text only | N/A: no further look asked for |
| Design r4 | [x] approval, §2.4, AC-P-9 | N/A: text only | [x] red team, 2026-12-29: PASS; its two lines are in |
| Build 1: harness, plan, records, refusals, equality test | [x] | [ ] short worlds pass on macOS; AC-P-1's 300 days and AC-P-8 not run | [ ] |
| Build 2: workflow, layer, report, alarm, records | [x] | [ ] | [ ] |

## 11. Questions for the operator

**Both answered "yes" on 2026-12-29 (item 5).** The questions are kept as they were asked.

**Q-P-1. The gate before a final release takes longer: 7 to 13 hours instead of at most 6, about 15 if the world grows
by another fifth, plus the wait for runners. Is that acceptable?** It is the time from starting the gate to being
allowed to tag. Today the gate would be faster, but it cannot finish. *Recommendation: yes.* It can run overnight. The
time falls only if Linux no longer puts all 100 people into one file.

**Q-P-2. On Linux, may the memory check see 34 people in one process instead of 100?** The size of the one file with 100
people is still checked. What is lost: a slow growth of the program's memory that shows only after more than 34 people
(§3.1). Each job prints its memory after every person, so a steady rise would show earlier. *Recommendation: yes.* The
finished run with 100 people in one process used about as much memory as the one with 12.
