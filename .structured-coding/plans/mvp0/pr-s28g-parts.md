# PR S28-g2: the 100-person memory gate runs in parts

`DRAFT r1` (2026-12-24). Not frozen: no code is written before the design is approved.

**Base:** `origin/main` at `dc0273b48`.
**Issues:** #846 (the weekly is red), #779 (closed: runner speed, not code), #790 (S-4 for the one-home worker).
**Amends:** `pr-s28g-scale-gates.md` §5.5 and its amendment of 2026-11-30. `ARC-83` gets a note.
**Stays as ruled:** one file for 100 people on Linux and one file per block on macOS and Windows (QS28g-2), 300 days,
every check S-1 to S-9 with its bound, weekly and before every release, 360 minutes for a job.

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

## 2. The parts

| Workflow job | Work | Starts after |
| --- | --- | --- |
| `memory-scale-100-linux-1` to `-4` | 25 people each, in key order, all into **one file** that is passed on | the part before it |
| `memory-scale-100-windows-1` to `-3` | three blocks each, one file per block | nothing |
| `memory-scale-100-mac` | all, as today | nothing |

**Every part runs the world itself.** The run is deterministic, and it is about an hour. Passing the save instead is not
possible in practice: the café with 12 people for 12 days already writes 24 MB, so 100 people for 300 days write 4 to 5
GB.

**Expected time of a part,** in minutes. "Slow" is the slowest runner seen so far.

| | Build | Run | Absorb | Rebuilds | Fast runner | Slow runner |
| --- | --- | --- | --- | --- | --- | --- |
| Linux, 1 of 4 | 5 | 69 | 80 | 4 | about 160 | about 270 |
| Windows, 1 of 3 | 9 | 80 to 135 | 50 to 90 | 5 to 10 | about 150 | about 245 |

- The figures are the measured stages of the runs of 12-12 and 12-13, scaled to the new number of facts. The slow
  Windows column is the run of 12-12; the runs of 12-13 and 12-20 were cut off, so a slower one is possible.
- **Why four parts and not three on Linux:** three would take about 315 minutes on a slow runner. Another rise like the
  last one would break them again.
- The Linux chain takes about 11 hours in all on fast runners and 18 on slow ones. It starts on Sunday at 03:41 UTC and
  normally delays nothing.
- The total rises by about three world runs on Linux and two on Windows.

### 2.1 The pieces

- **Harness.** `ScaleSpec` gets `part: tuple[int, int]` (k, n), by default (1, 1). `groups` gives the people of part k:
  on Linux the k-th quarter of the sorted keys, on Windows the k-th third of the sorted blocks. `run_scale` opens the
  file that it was given when k is greater than 1.
- **Layer.** `memory-scale-100` accepts `--shard K/N`, which the CI actions already pass on. No new layer.
- **Passed on:** one artifact `weekly-scale-chain-<k>` with `memory.sqlite`, closed and without `-wal`, and `part.json`
  (§3). Kept for 7 days.
- **Rebuilds (S-5):** the ten sampled people stay the same ten. Each part rebuilds those of its own people.

## 3. The chain's file equals the file of one pass

**The claim** is about contents: `MemoryHome.dump_lines()`, the home's canonical text, is the same for both. It is not
that the SQLite bytes are the same, although they had the same size in the trial.

**Why it should hold.** The gate absorbs one person after another, in key order. Each frame is committed before the
next. Between two people nothing is kept in the process that a later person reads.

**Trial, already run** (`main` at `dc0273b48`, macOS). One pass was compared with four parts, each in its own process,
with the file closed, copied and opened again in between:

| World | Facts | Canonical text | Every person's results | Physical bytes | File bytes |
| --- | --- | --- | --- | --- | --- |
| Café, 12 people, 12 days | 309,104 | equal, 29,694 lines | equal | equal | equal |
| Café tiled to 24 people, 8 days | 407,462 | equal, 49,445 lines | equal | equal | equal |

**It is proved again, in three places:**

1. **Each pull request that touches the harness, the memory code or the café:** the trial above becomes a test in the
   `memory-scale-probe` area. It takes about two minutes.
2. **Each link of the chain.** `part.json` holds the commit, k and n, the world's instance, the fingerprint of the
   world's history, the people absorbed so far with the SHA-256 of each one's dump, and the SHA-256 of the file. The
   next part refuses, by name, a file with another commit, another fingerprint than the world it has just run, a wrong
   k, or another digest.
3. **The last part.** It dumps every one of the 100 people from the finished file and compares each with the digest its
   own part wrote. So a later part that changed an earlier person is caught. Then it checks the whole file: S-2, S-3 and
   S-6, as today. S-5 still compares ten people with a rebuild of each alone.

**One thing the chain cannot show.** Today one process absorbs all 100 people. In the chain, a process absorbs 25.
Memory that grows from person to person within one process would show up to 25 people and not to 100. S-4 is judged in
every part. In the two finished runs the one process peaked at 242 and 243 MB after 100 people, no more than the gate
with 12 people, so nothing of the kind is known. The report says "25 people per process".

## 4. What a failed or cancelled part reports

Later parts of the chain run even if an earlier one failed (`if: always()`), so each writes its own verdict. Every part
is a row of its own in `WEEKLY_JOBS`, so the report has eight rows: four for Linux, three for Windows and one for macOS.

| What happens | Row of that part | Rows of later parts | The week |
| --- | --- | --- | --- |
| A check fails in part 2 | FAIL, with the S-n | see below | red |
| Part 2 is cut off or cancelled | INCONCLUSIVE, "timed out or cancelled" | INCONCLUSIVE, "not run: part 2 passed on no file" | red |
| Part 2's file is refused by part 3 | PASS | FAIL for part 3, with the reason; INCONCLUSIVE for part 4 | red |
| A runner is lost | INCONCLUSIVE, no verdict | INCONCLUSIVE, as above | red |

- **A failed check does not stop the chain.** If the file is complete, it is passed on, so that one Sunday shows
  everything that is wrong.
- **A part that did not finish passes nothing on.** The artifact is written only after the last commit and the digest. A
  file from an unfinished part can therefore not be taken up.
- **"Re-run failed jobs" continues from the part that failed.** The earlier parts and their files stay (to be confirmed
  in the first run). The upload replaces a file of the same name.
- **GitHub counts a skipped job as no failure.** So the workflow alone would not be red if a middle part were skipped.
  The `report` job is what makes it red: a row without a verdict is INCONCLUSIVE, and any row that is not PASS makes the
  report fail. That rule exists today; §6 tests it for a skipped part.

## 5. The passed file and the artifact limits

| | Size |
| --- | --- |
| The file with all 100 people, 300 days (runs of 12-12 and 12-13) | 54.7 MB |
| Expected since #852 | 55 to 65 MB |
| The largest one passed on (75 people) | below 50 MB |
| All files passed on in one week's run (25, 50 and 75 people) | below 100 MB |

GitHub's page on limits names 500 MB of artifact storage for the free plan. It names no limit for one artifact. By
GitHub's billing pages, storage is free for public repositories, and this one is public; the first run confirms it.
Seven days of retention keep at most one or two runs. The save (4 to 5 GB) is never uploaded.

## 6. Nothing can be left out

**The release check does not change.** It asks whether the workflow run of that name on that commit is green. The run is
green only if `report` is, and `report` is green only if all parts are PASS.

**The self-test of `ci_nightly.py` is extended:**

- The jobs of `weekly.yml` are exactly `WEEKLY_JOBS` and `report`, and `report` needs every one of them (as today).
- For each system, the shards named in the workflow are exactly 1/n to n/n of one n, each once.
- Each Linux part from the second on needs the one before it and downloads its file.
- Every part has 360 minutes. The rule "exactly three jobs" becomes "one job for each entry of `WEEKLY_JOBS`".
- A report with a skipped, cancelled or missing part is red.

**The people are counted too.** `report` reads every part's `part.json` or timings and demands that the parts of a
system together hold all 100 people, each exactly once. So a wrong division cannot pass as green.

## 7. The alarm's text

When no run has finished for eight days, the nightly writes "find why its schedule did not start", also when the
schedule did start and the run was cut off. `weekly_overdue` will look at the newest run that did not count:

| Newest run | Text |
| --- | --- |
| none since the last finished one | as today: find why the schedule did not start |
| ended as `cancelled` | "run N of <date> was cut off or cancelled: <the jobs>. The schedule works; see the run" |
| still running | "run N is still running" |

GitHub reports a time-out and a cancellation by hand with the same word, so the text names both. The marker that
prevents repeats includes that run's number, so a new cut-off is said once. The nightly still starts nothing by itself.

## 8. S-4 on the 12-person gate

**The gate is red on macOS for this reason alone.** On both nights since #852 one check failed: the process peaked at
342 and 348 MB, and the bound is 338 MB. The bound stays.

**Likely cause, not yet measured in the gate.** For each of the ten people it follows, the harness itself keeps the id
of every fact in a list, and then puts them all into a set, to draw 1,000 of them for S-9. No host does that. Two things
point to it:

- The gate with 100 people keeps no ids. Its largest process on macOS peaked at 162 MB before #852 and at 167 MB after.
- In a small Python test, the list and the set together peak at 75 MB for 526,000 ids and at 110 MB for 640,000. The
  step comes from the set, which doubles its table.

**The measurement is prepared and waits for the build slot.** It absorbs the same saved 300-day café twice, as the gate
does: once as it is, and once without the list. Its result goes here before this design is frozen. If the second run is
not clearly below the bound, item 2 of §10 is dropped, and the cause is looked for in the memory code.

**The change, if the cause is confirmed:** the 1,000 ids of S-9 are drawn while the facts are read, by a seeded
reservoir, so 1,000 are kept instead of all of them. `explain` needs to know only whether a drawn id was perceived, and
a drawn one always was. S-9 then asks the same question of a different sample of the same size.

## 9. Alternatives

| Way | Why not |
| --- | --- |
| One file per block on Linux as well | Fits in one job, but nothing asks any longer whether one file serves 100 people. That is the operator's question QS28g-2 |
| Fewer days or fewer people | Weakens what was ruled |
| A larger or our own runner | Costs money, or keeps the operator's machine busy for hours |
| Absorb several people at once into one file | SQLite has one writer; it would test something no host does |
| Read ahead: parse the facts in a second process | Reading and parsing is about 28% of the absorb stage on Linux (4,437 of 16,122 s), so at best it saves that. The gate would fit on a fast runner only |
| Make the absorb itself faster | Worth a look for its own sake: about 0.24 ms for each fact. For a player it is under a second for each world day. No reason to hold up the gate |

## 10. Order of work

1. The harness: parts, `part.json`, the refusals, and the equality test. No workflow change yet.
2. S-4: the harness keeps no list of ids (§8).
3. `weekly.yml`, the layer's shard, `WEEKLY_JOBS`, the report's count, the self-test, the alarm's text, the `ARC-83`
   note, and the amendment in `pr-s28g-scale-gates.md`.
4. One run of the workflow on a `scratch/…-weekly` branch, before the merge. It uses hosted runners for up to 18 hours
   and costs no money. It needs the coordinator's word first.

| Acceptance | |
| --- | --- |
| AC-P-1 | One pass and four parts give the same canonical text and the same results for every person |
| AC-P-2 | A file with a wrong commit, history, part number or digest is refused, each by name |
| AC-P-3 | A part that ends early passes nothing on; the next one says which part is missing |
| AC-P-4 | A person changed by a later part is caught by the last one |
| AC-P-5 | The report is red for a failed, cancelled, skipped or missing part, and when a person is missing or counted twice |
| AC-P-6 | The release check refuses a commit whose run lacks a part |
| AC-P-7 | The alarm says "cut off or cancelled" for such a run, and once only |
| AC-P-8 | A run on hosted runners is green, or red only for a reason that it names; each part's time is recorded here |

| Commit | Implemented | Validated | Reviewed |
| --- | --- | --- | --- |
| Design r1 | [x] | N/A: documents only; the trial of §3 was run; the measurement of §8 is waiting | [ ] red team |

**Question for the operator: none.** Everything ruled stays as it is.
