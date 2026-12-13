# PR TB — the MVP-0B trial bundle on every platform (B-5)

## Status

**DRAFT — awaiting operator freeze.** Not frozen; no implementation starts before the operator approves a
`DESIGN FROZEN` header on this file. The operator questions are in §9, each with a recommendation.

- Design branch `docs/pr-mvp0b-trial-bundle`, worktree `/Users/yuema137/mineworld-worktrees/design-bundle`.
- Implementation (after freeze): branch `impl/mvp0b-bundle`, worktree
  `/Users/yuema137/mineworld-worktrees/impl-bundle`, base the `origin/main` that holds this design.
- Design base: `origin/main` `ce6b9dec0` (#828).

## 1. Authority and requirement

- `docs/MVP.md` §13.4 **B-5**: "The operator receives one bundle per supported platform built from the milestone
  head, with `START-HERE.txt` and `manifest.json`, and starts every mode from it without a build tool." Needs: "trial
  packaging (bundle on the milestone head; Linux/Windows bundles by operator-authorized dry run)".
- `docs/MVP.md` §13.4 **B-1**: the trial checklist is played "on a bundle built from one commit by
  `scripts/trial_bundle.py --smoke`".
- `milestone-mvp1-handoff.md` §1.2 and decision **D-7** (recommended, not yet ruled): Linux and Windows trial bundles
  come from one dispatch dry run of the release workflow on the milestone head.
- Operator rule (memory, all platforms): macOS, Linux and Windows are all supported; designs and CI cover all three.
- Binding: `step-23-release.md` (ARC-78 launcher, ARC-79 channels, ARC-80 bundle layout and per-user data),
  `pr-s23-rb-release-workflow.md` (the release workflow and its artifact interface, design §4.3),
  `tools/launch/LAUNCHER.md` §§2, 5, 6, 10.1, `pr-launcher-solo.md` (Q-LS7), `mvp-trial-checklist.md` §0.

## 2. Audit (repository truth at `ce6b9dec0`)

| What | Where | Fact |
| --- | --- | --- |
| Local trial recipe | `scripts/trial_bundle.py` (379 lines, #579) | macOS only (`platform.system() != "Darwin"` refuses). Detached checkout + `git lfs pull` → `package.py assemble --target macos-universal --no-archive` → optional `package.py smoke` → writes `runtime/launch.toml` **inside the bundle** (every mode Market Town) → `START-HERE.txt` (Chinese, `open -n` lines) → `manifest.json` (source sha, tools, steps, every file's size and SHA-256). `--self-test` runs in CI's fast layer (`scripts/ci_layer.py:108`). |
| Bundle layout and checks | `scripts/package.py` | Four targets: `macos-universal` (zip), `windows-x86_64` (zip, `.exe`), `linux-x86_64` and `linux-arm64` (tar.gz, executables + `.desktop`). Entry points `MineWorld 2D`/`3D`/`2D + 3D` (Linux files `MineWorld-2D`, `MineWorld-3D`, `MineWorld-2D+3D`). `BUNDLE.toml` records `files_sha256`, a digest of every file but itself (`file_digest`); `probe` and `smoke` (`check_bundle`) fail when it does not match. `smoke` takes an archive or a folder and unpacks it itself. |
| Release workflow | `.github/workflows/release.yml` (563 lines) | `workflow_dispatch` (input `draft`, default false) is a dry run that publishes nothing. Jobs: `bundle` (linux-x86_64, windows-x86_64, macos-universal), `bundle-arm64`, `smoke` legs `macos-26`, `macos-15`, `windows-2025`, `ubuntu-24.04`, `ubuntu-24.04-arm` (unpack as a player would into a path with a space and 世界, checksum, `package.py smoke --modes 2d,3d`, then the 2D + 3D leg non-blocking on a dry run, F-RC-7). Artifact interface: `MineWorld-<target>` holding `MineWorld-<version>-<target>.<zip\|tar.gz>` and `.sha256`, kept 7 days on a dry run. Last dispatch: run 46233945611 at `73e0f91a` (2026-11-29), success; its artifacts have expired. |
| Launcher world choice | `tools/launch/src/config.rs`, `LAUNCHER.md` §§2, 6, 10.1 | 3D and 2D + 3D still default to `social-cafe` (`WORLD_3D`, Q-LS7 not passed). `runtime/launch.toml` overrides world/seats. **The per-user `cognition/profile.toml` replaces `launch.toml` for every mode, and a section with no cognition keys plays that mode without conversation** (`config::profile`, `(None, None, None, None) => None`). The launcher never checks `files_sha256`. |
| Per-user folder | `LAUNCHER.md` §5 | `--user-dir=<dir>` replaces the OS folder; saves, cognition and logs live there; nothing is written beside the executable. `--fresh` deletes the mode's world save first. |
| Earlier trial outputs | `/Users/yuema137/mineworld-worktrees/_trial/` | `20261128-f0c06ae3`: 1283 s build + smoke, 775 files, 541 MB uncompressed. |
| Gap | — | No Linux or Windows trial bundle exists: the release dry run makes plain release archives (3D on Social Café, no `START-HERE.txt`, no trial `manifest.json`), and `trial_bundle.py` refuses to run off macOS. The macOS trial edits the bundle after it was smoked, so its `BUNDLE.toml` no longer matches and `package.py smoke`/`probe` of the delivered bundle FAIL. |

## 3. Design

### 3.1 The trial is an overlay outside the bundle; the bundle stays byte-identical

The trial's world choice moves from `bundle/…/runtime/launch.toml` to **`trial-data/cognition/profile.toml`**, the
per-user profile in the one save folder every START-HERE line already passes as `--user-dir`. Its text:

```toml
# Written by scripts/trial_bundle.py for an operator trial: every mode plays Market Town, without conversation.
[2d]
world = "market-town"

[3d]
world = "market-town"

[both]
world = "market-town"
```

`LAUNCHER.md` §10.1 makes this exactly the old `launch.toml`'s effect (Market Town for every mode, default seats,
conversation off). Consequences, which are the reason for the change:

1. The bundle the operator plays is **byte-identical** to the bundle that was built, checksummed and smoke-tested:
   `BUNDLE.toml`'s `files_sha256` still matches, so `package.py smoke` and `probe` of the delivered bundle PASS.
2. One overlay serves all four targets: it is plain text in a folder the launcher already reads on every OS.
3. A CI-built archive needs no repacking: the trial adds files beside it, never inside it.

### 3.2 Two sources of a bundle, one trial layout

`trial_bundle.py` keeps its local build (`--root DIR [--rev REV] --smoke`, macOS, unchanged recipe) and gains
**`--from-run RUN_ID`**: take every target's archive from one release-workflow run, on any host OS.

```text
python3 scripts/trial_bundle.py --root DIR --from-run RUN_ID [--targets T,…] [--smoke]
```

`--from-run` steps, each recorded by the existing `Recorder` (command, seconds, exit, log):

1. `gh run view RUN_ID --json workflowName,path,event,headSha,status,conclusion,jobs` — refuse unless the workflow
   file is `.github/workflows/release.yml`, the event is `workflow_dispatch` or a push to `release-dry-run/**`
   (a dry run; a tag run is a release and is refused here), the run is completed, and every `bundle (<target>)`,
   `server (linux-arm64)` and `smoke (<leg>)` job of a requested target, plus `verify-tag`, concluded `success`. The run's
   `headSha` becomes `source_sha`; with `--rev`, it must equal that commit or the script refuses.
2. `gh run download RUN_ID --name MineWorld-<target> --dir DIR/<stamp>/download/<target>` per target
   (the release workflow's artifact interface; `gh` is the read-only GitHub CLI, already required by `package.py`
   for Godot's notices). Downloaded files are untrusted data: only read, hashed and copied by the script.
3. Per target: exactly one `MineWorld-<version>-<target>.<zip|tar.gz>` and its `.sha256`; the archive's SHA-256 must
   equal the `.sha256` line. Then the archive's members are listed **without extracting** (`zipfile`/`tarfile`,
   streamed member reads, Python 3.9 standard library): every regular file's path (with the top folder removed),
   size and SHA-256; and the digest `package.py file_digest` would compute from them is compared with the member
   `runtime/BUNDLE.toml`'s `files_sha256` and its `target`. A member whose path is absolute or holds `..` fails
   the target.
4. Optional `--smoke`, host target only: `package.py smoke <archive> --modes 2d,3d,both --sums <archive>.sha256`,
   under the shared heavy-job slot when run by an agent. Other targets are recorded `smoke: "ci"` with their CI
   job names and conclusions; the script never claims a local run it did not make.
5. The trial layout (§3.3) and one carry archive per target.

Default `--targets`: every target the run built (`macos-universal`, `linux-x86_64`, `linux-arm64`,
`windows-x86_64`), subject to Q-TB-2.

### 3.3 The trial layout

```text
DIR/<YYYYMMDD>-<sha8>/
  manifest.json                         the whole trial: source, run, tools, steps, one entry per target
  logs/
  download/<target>/                    the run's artifact as downloaded (removed unless --keep-download)
  <target>/                             one per target; a folder the operator can copy to that machine
    START-HERE.txt                      the target's start page (§3.4)
    manifest.json                       this target's entry of the trial manifest, standing alone
    MineWorld-<version>-<target>.<ext>  the archive, byte-identical to the run's artifact
    MineWorld-<version>-<target>.<ext>.sha256
    trial-data/cognition/profile.toml   the overlay of §3.1
  MineWorld-trial-<sha8>-<target>.zip   the <target>/ folder, stored (no compression), to carry it as one file
```

The local build path writes the same `macos-universal/` folder, with the bundle already unpacked as
`macos-universal/bundle/MineWorld-<version>-macos-universal/` (as today) and no archive; its manifest entry lists
the unpacked files. The old top-level `START-HERE.txt`, `bundle/` and `trial-data/` of a local trial move under
`macos-universal/`; `--measure TRIAL` follows them.

`manifest.json` (schema `trial-bundle/2`; the old flat form had no version):

```text
schema, source_sha, subject, rev?, run?: {id, url, event, head_sha, conclusion, jobs: [{name, conclusion}]},
started, seconds, verdict, tools, steps,
targets: {<target>: {archive?: {name, bytes, sha256}, bundle: {version, files_sha256, digest_ok},
                     files: [{path, bytes, sha256}], bundle_files, bundle_bytes,
                     smoke: "local" | "ci" | "not-run", smoke_evidence, overlay: {path, sha256},
                     carry?: {name, bytes, sha256}}}
```

### 3.4 START-HERE.txt per target

Chinese, the operator's language, as today (a plain-text note beside a local bundle; `CLAUDE.md` §2.1 governs
Markdown only). Every path relative to the target folder. Each page says: unpack the archive into `bundle/`
(macOS: `ditto -x -k <zip> bundle`; Linux: `mkdir bundle && tar -xzf <tar.gz> -C bundle`; Windows: Explorer
"Extract All" to `bundle`, or `tar -xf <zip> -C bundle` in PowerShell), then one start line per mode, every line on
`trial-data`:

| Target | 2D line (3D and 2D + 3D alike) |
| --- | --- |
| macOS | `open -n 'bundle/MineWorld-<v>-macos-universal/MineWorld 2D.app' --args --user-dir="$PWD/trial-data"` |
| Linux | `./bundle/MineWorld-<v>-linux-x86_64/MineWorld-2D --user-dir="$PWD/trial-data"` |
| Windows (PowerShell) | `& '.\bundle\MineWorld-<v>-windows-x86_64\MineWorld 2D.exe' "--user-dir=$PWD\trial-data"` |

It keeps today's notes (3D Market Town is the trial's choice and its first Q-LS7 observation; close every window to
save and stop; switch modes only after closing; controls; rule-driven residents, no model, no network), states that
starting over is `--fresh` added to a line (never deleting `trial-data`, which holds the overlay), and carries the
first-open note of `packaging/PLAY.txt` for that OS (unsigned app; Windows SmartScreen; Linux executable bit is kept
by `tar`). Windows pages use CRLF line ends and UTF-8; the others LF.

### 3.5 What does not change

- `scripts/package.py`, `release.yml`, the launcher, every client, server, world and pack: **untouched**. The trial
  is a consumer of the release workflow's artifact interface (R-b design §4.3), as onboarding layer B is.
- The release's own defaults: 3D and 2D + 3D stay on Social Café until Q-LS7 (D-8); only the trial chooses Market
  Town, through a per-user file.
- No upload, release, tag, draft or publication of any kind. The trial folder stays on this machine; the operator
  moves a carry zip to another machine by their own means.

## 4. Invariants

- **I-TB-1** The delivered bundle of every target is byte-identical to what was built and smoke-tested: for a
  `--from-run` target, the archive's SHA-256 equals the run's `.sha256`; for every target, `BUNDLE.toml`'s
  `files_sha256` matches the listed files.
- **I-TB-2** Every target, every mode plays `worlds/market-town` on one `trial-data` save, through the per-user
  profile only; no file under `runtime/` and no file of `worlds/market-town` is written.
- **I-TB-3** One commit: every target's bundle comes from one `source_sha`; a run whose jobs did not all succeed for
  a requested target, or whose head is not `--rev`, is refused, never partially delivered as PASS.
- **I-TB-4** Evidence is honest: `smoke` is `local` only for a smoke this script ran, `ci` names the run's jobs, and
  anything else is `not-run`. `verdict` is PASS only when every requested target passed §3.2 steps 1–3.
- **I-TB-5** No path in any START-HERE.txt or manifest the operator reads is absolute (the trial folder can move);
  the manifest's `steps` and `logs` may hold this machine's paths, as today.
- **I-TB-6** Standard library and `gh` only; nothing extracted from an untrusted archive except by `package.py
  smoke`'s own guarded unpack; no network call but `gh`.

## 5. Commit plan and live ledger

### C1 — the trial overlay outside the bundle, the per-target layout and start pages

1. **Goal.** Fix the bundle-digest break (§2 gap) and make the layout, START-HERE pages and manifest
   target-generic, so C2 only adds a source. Belongs first: C2 consumes these functions.
2. **Scope.** `scripts/trial_bundle.py`: `LAUNCH_TOML` → `PROFILE_TOML` written to `<target>/trial-data/cognition/
   profile.toml`; `start_here(target, …)` for the three OS families (§3.4); `finish` and `place_bundle` write under
   `<target>/`; manifest schema `trial-bundle/2` (§3.3); `--measure` reads the new place and also accepts a
   `trial-bundle/1` folder. Non-goals: no change to the build recipe, `package.py`, the launcher.
3. **Implementation.**
   - [ ] Overlay profile written into `trial-data/cognition/`; `runtime/launch.toml` no longer written.
   - [ ] `start_here` per target family, relative paths, CRLF for Windows, `--fresh` note.
   - [ ] Per-target folder and `trial-bundle/2` manifest; `--measure` on both layouts.
   - [ ] `--self-test` extended (below).
4. **Validation.**
   - `--self-test`: (a) the planted bundle's files, `BUNDLE.toml` digest included, are unchanged after `finish`
     (I-TB-1) — a planted mutant that writes into `runtime/` must FAIL it; (b) the profile is parsed by the §6
     grammar reader into Market Town for `2d`, `3d`, `both` and holds no cognition key; (c) for each of the four
     targets the start lines are exactly the §3.4 lines, relative, on `trial-data`, Windows CRLF; (d) manifest
     totals agree with its file list; (e) no absolute path in START-HERE or the target manifest.
   - Launcher semantics check (real, macOS, bounded): the C1 local trial (`--root … --smoke`) and one 3D start
     from its START-HERE line under the slot, then `[slice] world` in the client log names `market-town` and
     `saves/market-town/` exists under `trial-data` (the prototype of §7 is this check's first run).
   - `python3 -m py_compile`, `ruff`-equivalent not configured for `scripts/` (N/A, recorded).
5. **Acceptance.** Self-test PASS and its planted mutant FAIL; a local macOS trial whose `package.py smoke
   <bundle>` re-run after `finish` PASSES (today it FAILS on the digest); the 3D START-HERE line opens Market Town.
6. **Failure cases.** `trial-data/cognition/profile.toml` already present (an operator's conversation profile):
   kept, never overwritten; the manifest records `overlay: "kept existing"` and START-HERE says so. A missing
   bundle entry point → FAIL naming it.
7. **Commands/evidence.** `python3 scripts/trial_bundle.py --self-test`; the slotted local trial; recorded here.
8. **Boundary.** One file plus this ledger.

### C2 — `--from-run`: every platform's archive from one release dry run

1. **Goal.** B-5's Linux and Windows bundles (and macOS from the same build), without a build on this machine.
2. **Scope.** `scripts/trial_bundle.py`: `--from-run`, `--targets`, `--keep-download`; `run_facts` (gh run view),
   `download` (gh run download), `archive_listing` (zip/tar member listing and digest), `carry_zip`. If the file
   passes ~650 lines, the archive reading and run checks move to `scripts/trial_sources.py` (one concern: where a
   trial bundle comes from), imported by `trial_bundle.py`; `ci_layer.py` keeps calling the one `--self-test`.
3. **Implementation.**
   - [ ] Run verification (§3.2 step 1), refusal messages naming the failed condition.
   - [ ] Download per target; archive/sha check; member listing and `files_sha256` check; path guard.
   - [ ] Optional host-target `package.py smoke` on the archive; `smoke` field per I-TB-4.
   - [ ] Carry zips (stored); per-target manifest; `download/` removed unless kept.
   - [ ] `--self-test` extended with planted archives.
4. **Validation.**
   - `--self-test`, no network and no `gh`: planted zip and tar.gz bundles built in a temporary folder, `gh` replaced by
     planted `run view` JSON and planted artifact folders: (a) PASS path for four targets; (b) a byte changed in an
     archive → its sha check FAILS; (c) a member changed after `BUNDLE.toml` was written → digest FAILS; (d) a
     member `../x` → path guard FAILS; (e) a failed `smoke (windows-2025)` job → windows refused, verdict FAIL;
     (f) a tag-push run → refused; (g) `--rev` ≠ head → refused; (h) the carry zip holds exactly the target folder.
     A planted mutant that skips the digest comparison must make (c) FAIL to be caught.
   - Real (needs Q-TB-1): one dispatch of `release.yml` on `main`, then `--from-run <id> --smoke` here: four targets
     PASS steps 1–3, macOS `smoke: local` PASS on the CI-built archive, the others `smoke: ci` naming their legs.
5. **Acceptance.** As (a)–(h) and the real run; `manifest.json` `verdict` PASS with four targets, each with
   `digest_ok: true`.
6. **Failure cases.** `gh` missing or not logged in → FAIL naming `gh auth status`; artifact expired (7-day dry-run
   retention) → FAIL naming the expiry and the dispatch to run again; partial download → FAIL; a requested target
   the run did not build → FAIL. None falls back to another source silently.
7. **Commands/evidence.** `--self-test`; `gh workflow run release.yml --ref main` (operator-authorized only);
   `trial_bundle.py --root /Users/yuema137/mineworld-worktrees/_trial --from-run <id> --smoke` under the slot.
8. **Boundary.** The same script (or its one split module) plus this ledger.

### C3 — the checklist and the handoff say how each platform's trial is made

1. **Goal.** The operator-facing instructions match the tool.
2. **Scope.** `mvp-trial-checklist.md` §0 and its `.zh-CN.md` mirror; `milestone-mvp1-handoff.md` §1.2 and its
   mirror (D-7 wording if ruled); the step-23 / overall pointers only if a stale sentence names the old layout.
3. **Implementation.** [ ] §0 describes both sources, the per-target folders and the profile overlay (replacing the
   `launch.toml` sentence); [ ] mirrors updated in the same commit (mirror introduces nothing).
4. **Validation.** `scripts/check_doc_headings.py` and the docs checks of the fast layer; a read-through that every
   command in §0 exists with those flags.
5. **Acceptance.** No sentence describes `runtime/launch.toml` as the trial's mechanism; zh-CN says nothing the
   English does not.
6. **Boundary.** Docs only.

## 6. Validation budget and execution contract (proposed; filled at freeze)

```text
PROJECT / PR:        PR TB — MVP-0B trial bundle on every platform (B-5)
PRIMARY DESIGN DOC:  .structured-coding/plans/mvp0/pr-mvp0b-trial-bundle.md
RELATED / BINDING:   docs/MVP.md §13.4; milestone-mvp1-handoff.md §1.2 (D-7, D-8); step-23-release.md;
                     pr-s23-rb-release-workflow.md §4.3; tools/launch/LAUNCHER.md §§2, 5, 6, 10.1;
                     mvp-trial-checklist.md §0
IMPLEMENTATION BASE: origin/main holding this design; branch impl/mvp0b-bundle;
                     worktree /Users/yuema137/mineworld-worktrees/impl-bundle
APPROVED SCOPE:      scripts/trial_bundle.py (and at most one split module scripts/trial_sources.py);
                     the docs of C3; this ledger
FROZEN INVARIANTS:   I-TB-1 … I-TB-6; package.py, release.yml, launcher, clients, server, worlds untouched
AUTONOMOUS BUDGET:   self-tests unrestricted; local macOS trial builds and smokes through
                     cast-slots/with-slot.sh, at most 3 builds (~25 min each); release.yml dispatches only
                     as the operator authorizes (Q-TB-1); no paid call; no release, tag, draft or upload
MERGE GATE:          operator 2026-12-13: local relevant tests + red team + primary's planted mutant; GitHub CI
                     does not block. CI impact: scripts/ → fast layer (self-test)
STOP AND ASK:        any change to package.py, release.yml or the launcher; any publication; a second dispatch
```

## 7. Prototype (investigation, not committed)

Started 2026-12-13 on this machine: `trial_bundle.py --root /Users/yuema137/mineworld-worktrees/_trial-bundle-proto
--rev ce6b9dec0 --smoke` under the heavy-job slot, then the §3.1 profile in place of `launch.toml` and one 3D start.
Results are recorded here when they arrive (§8).

## 8. Evidence

| Item | Result |
| --- | --- |
| Prototype local build + smoke at `ce6b9dec0` | pending |
| Prototype 3D start on the profile overlay (Market Town) | pending |

## 9. Operator questions (each with a recommendation)

- **Q-TB-1 (= D-7). Authorize release-workflow dispatch dry runs.** One `workflow_dispatch` of `release.yml` on
  `main` (`draft: false`, publishes nothing; the repository is public, so standard runners cost no money) as C2's
  real evidence, and one on the MVP-0B milestone head for the trial itself.
  **Recommend: authorize both** (two dispatches in total; a third needs asking again).
- **Q-TB-2. Targets.** "Supported platform" is macOS, Linux and Windows; the release also builds and smoke-tests
  `linux-arm64`. **Recommend: deliver all four** (it costs nothing extra; the run builds it anyway).
- **Q-TB-3. macOS source.** (A) the run's CI-built macOS archive, plus a local `package.py smoke` of it on this Mac;
  (B) the existing local build. **Recommend: A** for the milestone (all platforms from one build, one evidence
  chain); B stays available and is what C1 validates.
- **Q-TB-4. Hands-on play on Linux and Windows.** Do you have a Linux and a Windows machine for the checklist?
  **Recommend:** if yes, copy the carry zip and play the checklist there; if not, B-5 for those targets is the CI
  smoke legs plus this script's archive/digest checks, and their hands-on checks are recorded `NOT RUN — no
  machine`, which you accept or reject at the milestone.
- **Q-TB-5. Conversation (checks 8 and 9).** Talking with Alice needs a MineWorld checkout's Python environment and a
  local model (`PLAY.txt`, `LAUNCHER.md` §10.1) — not "without a build tool". **Recommend:** the trial bundle stays
  rule-only on every platform; on macOS you run checks 8–9 by adding the four cognition keys to
  `trial-data/cognition/profile.toml` (the script keeps an existing profile, C1 §6). No new flags in this PR.
- **Q-TB-6. Delivery.** **Recommend:** the trial stays in `/Users/yuema137/mineworld-worktrees/_trial/<date>-<sha8>/`
  on this machine with one carry zip per target; nothing is uploaded anywhere. (GitHub's own Actions artifacts of
  the run remain downloadable for 7 days, but they lack the trial overlay.)
