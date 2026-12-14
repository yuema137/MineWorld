# PR TB — the MVP-0B trial bundle on every platform (B-5)

## Status

**DESIGN FROZEN — 2026-12-13.** The operator answered Q-TB-1 … Q-TB-6 as recommended and approved the freeze after
review ("全部同意，审过即定稿", relayed by the primary coordinator). That includes authorization for the two `release.yml`
dispatch dry runs of Q-TB-1 (`-f draft=false`; no publish, no tag, no upload). Red team (second reviewer)
`_reviews/837-20261213.md`: PASS-WITH-NITS. Its C1, C2 and N1–N8 are folded in below (§10 maps each one). Q-TB-7
(N1) is added with its recommendation; it follows the operator's "as recommended" unless the operator says
otherwise. Scope, invariants and acceptance are frozen; progress, evidence and bounded corrections stay writable.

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
   **Provenance (red team C2).** A dry run may come from any ref, including a `release-dry-run/**` branch whose
   `release.yml` was edited. So the script also refuses unless (i) `headSha` equals `--rev`, or, without `--rev`, is
   an ancestor of `origin/main` (`git merge-base --is-ancestor`), and (ii) the blob of
   `.github/workflows/release.yml` at `headSha` equals the blob at `origin/main` (or at `--rev` when given), compared
   by `git rev-parse <commit>:.github/workflows/release.yml`. A `headSha` this checkout lacks is refused, with the
   instruction to `git fetch origin`. Each refusal names the condition that failed. It also checks, read-only, that
   no release `test-<run id>` exists (`gh release view`; "not found" is the pass) and records the result (N6 b).
   **Per-mode smoke (red team C1).** On a dry run, the `Steps 4+5, 6: the launcher with both clients` step runs with
   `continue-on-error`, so its job can conclude `success` after a 2D + 3D failure. The script reads every smoke job's
   **steps** from the same `jobs` JSON and records each leg's per-mode results: `2d` and `3d` from step
   `Steps 2, 4-6: the launcher with the 2D and the 3D client`, and `both` from the both-clients step. `ci` is
   recorded only for a step whose own conclusion is `success`; a step that failed is `ci-failed`; a missing or
   skipped step is `not-run`. A target whose `both` is anything but `ci` (or `local`, §3.2 step 4) keeps its 2D +
   3D line on START-HERE, under the heading "未经验证" ("not verified on this run"), with the step's conclusion.
   A failed 2D or 3D step fails the target.
2. `gh run download RUN_ID --name MineWorld-<target> --dir DIR/<stamp>/download/<target>` per target
   (the release workflow's artifact interface; `gh` is the read-only GitHub CLI, already required by `package.py`
   for Godot's notices). Downloaded files are untrusted data: only read, hashed and copied by the script.
3. Per target: exactly one `MineWorld-<version>-<target>.<zip|tar.gz>` and its `.sha256`; the archive's SHA-256 must
   equal the `.sha256` line. Then the archive's members are listed **without extracting** (`zipfile`/`tarfile`,
   streamed member reads, Python 3.9 standard library): every regular file's path (with the top folder removed),
   size and SHA-256; and the digest `package.py file_digest` would compute from them is compared with the member
   `runtime/BUNDLE.toml`'s `files_sha256` and its `target`. A member whose path is absolute or holds `..` fails
   the target.
   **Members that are not regular files (N2).** These are treated as `package.py file_digest` sees an unpacked
   bundle: it walks `rglob` with `is_file()`, which follows links.
   - Directory entries are skipped.
   - A symbolic-link member, or a tar hard-link member, is digested under its own path with the content of the
     regular member it resolves to inside the archive.
   - A link whose target leaves the bundle's top folder, is absolute, is missing, or forms a cycle fails the target.
   - Any other member type (device, FIFO) fails the target.
4. Optional `--smoke`, host target only: `package.py smoke <archive> --modes 2d,3d,both --sums <archive>.sha256`,
   under the shared heavy-job slot when run by an agent. Its per-mode results are read from `smoke`'s step lines
   and recorded `local` for each mode this script ran and passed. Other targets keep the per-mode CI results of
   step 1; the script never claims a local run it did not make.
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
schema, source_sha, subject, rev?, run?: {id, url, event, head_sha, conclusion, jobs: [{name, conclusion}],
                                          release_yml_blob, provenance: {ancestor_of, workflow_matches},
                                          draft_release: "none" | <what gh reported>, artifacts_expire},
started, seconds, verdict, tools, steps,
targets: {<target>: {archive?: {name, bytes, sha256}, bundle: {version, files_sha256, digest_ok},
                     files: [{path, bytes, sha256, link_to?}], bundle_files, bundle_bytes,
                     smoke: {2d, 3d, both: "local" | "ci" | "ci-failed" | "not-run"}, smoke_evidence,
                     overlay: {path, sha256, state: "written" | "kept existing", worlds: {2d, 3d, both}},
                     carry?: {name, bytes, sha256}}}
```

`overlay.worlds` holds the worlds the profile in `trial-data` names, parsed by the §6 grammar reader, whether it was
written or kept (N7). `verdict` is PASS only if every target's worlds are all `market-town`. When an operator
profile was kept and names another world, the verdict is FAIL and the message names the profile.
`artifacts_expire` is the run's creation time plus the 7-day dry-run retention (§3.5).

### 3.4 START-HERE.txt per target

Chinese, the operator's language, as today (a plain-text note beside a local bundle; `CLAUDE.md` §2.1 governs
Markdown only). Every path relative to the target folder.

**The first step on every page goes into this target's folder (N3):** `cd <this folder>` on macOS and Linux,
`Set-Location <this folder>` on Windows, with the sentence "every line below must run from here: elsewhere it opens
an empty user folder and plays the default worlds". Getting there:
- If the folder arrived as a carry zip, the page first says how to unpack it.
- macOS: double-click it, or `ditto -x -k`.
- Windows: Explorer "Extract All".
- Linux: `unzip`, or, when that is not installed, `python3 -m zipfile -e MineWorld-trial-<sha8>-<target>.zip .`
  (N4).

Each page then says: unpack the archive into `bundle/`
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
first-open note of `packaging/PLAY.txt` for that OS:
- unsigned app;
- Windows SmartScreen;
- the Linux executable bit is kept by `tar`;
- on macOS, explicitly (N5): a carry zip moved by AirDrop or a browser gets the quarantine attribute. Clear it with
  `xattr -dr com.apple.quarantine .` in the folder, or use "Open Anyway".

The page also states that in 2D + 3D the 3D window plays `wanderer`, who in Market Town is a resident, the homeless
wanderer of LT-s §2.3 (N1, Q-TB-7). The 2D window and the single-mode lines play `visitor`.

Windows pages use CRLF line ends and UTF-8; the others LF.

### 3.5 What does not change

- `scripts/package.py`, `release.yml`, the launcher, every client, server, world and pack: **untouched**. The trial
  is a consumer of the release workflow's artifact interface (R-b design §4.3), as onboarding layer B is.
- The release's own defaults: 3D and 2D + 3D stay on Social Café until Q-LS7 (D-8); only the trial chooses Market
  Town, through a per-user file.
- No upload, release, tag, draft or publication of any kind. The trial folder stays on this machine; the operator
  moves a carry zip to another machine by their own means.
- **Stated plainly (N6 c).** The dispatched dry run itself stores its archives as GitHub Actions artifacts for
  **7 days**. On this public repository, any signed-in GitHub user can download them. That is an ordinary property
  of CI on a public repository, not a publication by this PR. Those artifacts do not carry the trial overlay.
- The authorized dispatch is always `gh workflow run release.yml --ref <ref> -f draft=false`, with the input given
  explicitly, never the bare form (N6 a).

## 4. Invariants

- **I-TB-1** The delivered bundle of every target is byte-identical to what was built and smoke-tested: for a
  `--from-run` target, the archive's SHA-256 equals the run's `.sha256`; for every target, `BUNDLE.toml`'s
  `files_sha256` matches the listed files.
- **I-TB-2** Every mode of every target plays `worlds/market-town` on one `trial-data` save. The world is chosen
  only through the per-user profile, and the profile's parsed worlds are recorded and must all be `market-town`
  (N7). No file under `runtime/` and no file of `worlds/market-town` is written.
- **I-TB-3** One commit, one trusted recipe. Every target's bundle comes from one `source_sha`, and it is refused,
  never partially delivered as PASS, when:
  - the run's jobs did not all succeed for a requested target;
  - its head is not `--rev`, or, without `--rev`, is not an ancestor of `origin/main`;
  - its `release.yml` differs from main's (or from `--rev`'s).
- **I-TB-4** Evidence is honest, per mode:
  - `local` only for a mode this script smoked and passed;
  - `ci` only for a CI step whose own conclusion is `success`;
  - `ci-failed` or `not-run` otherwise.

  A 2D + 3D line that is not `local` or `ci` is shown as not verified. `verdict` is PASS only when every requested
  target passed §3.2 steps 1–3, with 2D and 3D verified.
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
     targets the start lines are exactly the §3.4 lines, relative, on `trial-data`, Windows CRLF, and the
     `cd`/`Set-Location` step comes before them (N3); (d) manifest totals agree with its file list; (e) no absolute
     path in START-HERE or the target manifest; (f) an existing `profile.toml` is kept byte for byte and its worlds
     are recorded, and a kept profile naming `social-cafe` makes the verdict FAIL (N7); (g) a target whose `both` is
     `ci-failed` or `not-run` prints its 2D + 3D line under "未经验证" and one whose `both` is `ci` does not (red team
     C1).
   - Planted mutants (each must turn its named case red; recorded with the output): **M-0** a write into `runtime/`
     → (a); **M-d** Windows pages written with LF → (c); **M-f** an existing `profile.toml` overwritten → (f).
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
     (f) a tag-push run → refused; (g) `--rev` ≠ head → refused; (h) the carry zip holds exactly the target folder;
     (i) provenance (red team C2), in a temporary Git repository: a head that is not an ancestor of `main` (no
     `--rev`) → refused, and a head whose `release.yml` blob differs from `main`'s → refused, each naming its
     condition; (j) a smoke job concluded `success` with its both-clients step `failure` → `both: ci-failed`, the
     2D + 3D line not verified, the verdict still PASS for 2D and 3D; and a failed 2D/3D step → the target FAILS;
     (k) a symlink member resolving inside the bundle is digested by its target's content and matches
     `file_digest`, while a link escaping the top folder → FAILS (N2); (l) the host-target smoke stub not run →
     `not-run`, never `local`.
   - Planted mutants, each turning its named case red (red team §5), recorded with the output:
     - **M-c0**: skip the digest comparison → (c);
     - **M-a**: remove the path guard → (d);
     - **M-b**: remove the tag-run refusal → (f);
     - **M-c**: record `local` for a target not smoked → (l);
     - **M-e**: skip the provenance check → (i).
   - Real (Q-TB-1, authorized): one dispatch `gh workflow run release.yml --ref main -f draft=false`, then
     `--from-run <id> --smoke` here. Expected:
     - all four targets PASS steps 1–3;
     - macOS `local` for 2D, 3D and 2D + 3D, on the CI-built archive;
     - the others `ci` per mode, naming their legs;
     - the draft-release check records "none".
5. **Acceptance.** As (a)–(h) and the real run; `manifest.json` `verdict` PASS with four targets, each with
   `digest_ok: true`.
6. **Failure cases.** `gh` missing or not logged in → FAIL naming `gh auth status`; artifact expired (7-day dry-run
   retention) → FAIL naming the expiry and the dispatch to run again; partial download → FAIL; a requested target
   the run did not build → FAIL. None falls back to another source silently.
7. **Commands/evidence.** `--self-test`; `gh workflow run release.yml --ref main -f draft=false` (operator-authorized,
   Q-TB-1);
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

## 6. Validation budget and execution contract (filled at freeze, 2026-12-13)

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
                     cast-slots/with-slot.sh, at most 3 builds (~25 min each); exactly two release.yml
                     dispatches, `-f draft=false` (Q-TB-1: one on main for C2's evidence, one on the
                     milestone head); no paid call; no release, tag, draft or upload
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
| Prototype local build + smoke at `ce6b9dec0` | NOT RUN: it waited for a heavy-job slot and was stopped at freeze. C1's slotted local trial replaces it. |
| Prototype 3D start on the profile overlay (Market Town) | NOT RUN: C1's launcher semantics check is this evidence. The freeze precedes it deliberately (N8): `config::profile` was read in source by the designer and the red team. |
| Dry run on main for C2 (Q-TB-1, first of two) | dispatched 2026-12-13, run 49156265967 at `25c92fe3d`, `-f draft=false`; result pending |

### 8.1 Implementation ledger (branch `impl/mvp0b-bundle`)

Commits:
- `4e4a2d9df` C1+C2: `scripts/trial_bundle.py`, `scripts/trial_sources.py`, `scripts/trial_selftest.py`;
- `839ccfed5` C3: the checklist §0 and the milestone handoff §1.2 (en + zh-CN), and D-7 recorded as ruled (hashes before the rebase onto `origin/main`; after it, `bd57874b2` and `7d83d7d5a`).
- `5a12b08a4` #842 red-team fixes: C1 option (b), a CI verdict needs the leg's smoke log to agree with its step (case (m), mutant M-l); N1, folder links documented and link counts recorded; N3, case (k) reports a crash itself.
- next commit: `BUNDLE.toml` read with universal newlines (CRLF on Windows, found by the real run; mutant M-n), and a refused run keeps the targets already done in its manifest.

| Item | C1 | C2 | C3 |
| --- | --- | --- | --- |
| Implementation | [x] profile overlay, per-target folder and pages, manifest `trial-bundle/2`, `--measure` on both layouts | [x] run checks with provenance and per-mode smoke, download, sha and member digest with link handling, carry zips, host smoke | [x] §0 and §1.2 rewritten; no sentence names `runtime/launch.toml` as the trial's mechanism |
| Deterministic validation | [x] `--self-test` PASS (C1 a–g); [ ] real local trial plus 3D start (§8.2) | [x] `--self-test` PASS (C2 a–l); [ ] real `--from-run` on run 49156265967 | [x] `check_doc_headings.py`: 274 sections, none duplicated |
| LLM logic review | [x] see §8.3 | [x] see §8.3 | [x] the mirrors add nothing the English lacks |

**Planted mutants.** Each mutant was applied to a copy of `scripts/`, and each turns the self-test red. The script
is in the session scratchpad (`mutants.sh`).

| Mutant | Effect | Caught by |
| --- | --- | --- |
| M-0 | writes into `runtime/` | (a) |
| M-d | Windows pages in LF | (c) |
| M-f | an existing profile overwritten | (f) |
| M-c0 | `from_run` skips the digest check | C2 (c) through `from_run` |
| M-c0b | `listing` reports `digest_ok` as always true | (c) |
| M-a | path guard removed | (d) |
| M-b | tag-run refusal removed | (f) |
| M-c | an unrequested mode recorded `local` | (l) |
| M-c2 | missing smoke lines read as `local` | (l) |
| M-e | `release.yml` blob check skipped | (i) |
| M-e2 | ancestor check skipped | (i) |
| M-j | the both-step verdict forced to `ci` | (j) |
| M-k | link escape guard removed | (k) escape not refused (after N3; before it, a crash) |
| M-l | the smoke log not compared with the step | (m) |
| M-n | `BUNDLE.toml` CRLF not normalised | (a): the planted Windows bundle, written with CRLF as a Windows runner writes it, no longer verifies |

Lint: `ruff 0.8.4 --select E,F,W` reports only two E501 string lines (Chinese page text and a doc string).

**Bounded deviations, recorded.**
1. C1 and C2 landed as one commit: they share `finish_target` and the manifest schema, and were written together.
   Each keeps its own ledger column and validation.
2. The self-test lives in `scripts/trial_selftest.py`, a third file, instead of growing `trial_bundle.py` past
   about 950 lines. It is test-only; `ci_layer.py` still calls `trial_bundle.py --self-test`.
3. `gh run view` has no `path` field. The workflow path, event, branch, head and status come from
   `gh api repos/{owner}/{repo}/actions/runs/<id>`; the jobs and their steps come from `gh run view --json jobs`.
4. The link guard of §3.2 step 3 has no separate "leaves the top folder" check. Every member shares the one top
   folder, so that check was unreachable and was removed. A link that leaves the archive is refused.
5. A local smoke failure of a mode is recorded `local-failed`, as a fifth value next to `ci-failed`.

### 8.2 Real runs

| Run | Result |
| --- | --- |
| Local trial `--rev 25c92fe3d --smoke` under the slot (`/Users/yuema137/mineworld-worktrees/_trial-tb/local/20261213-25c92fe3`) | **PASS**, 843.8 s (sccache; 1283 s on 2026-11-28 without it). Smoke per mode: 2d `local`, 3d `local`, both `local-failed` (step 4+5 FAIL, the known F-RC-7: the 3D client seated `wanderer` fails its link probe, which is why `release.yml` runs it non-blocking on a dry run). START-HERE marks the 2D + 3D line 未经验证 with that result; the verdict stays PASS (I-TB-4). |
| Bundle unchanged after the trial (I-TB-1) | **PASS**. `package.py file_digest` of the delivered bundle equals `BUNDLE.toml`'s `files_sha256` (`80a2eb9e…878e`); `runtime/launch.toml` is absent. Before this PR the delivered bundle's digest no longer matched. |
| 3D start on the profile overlay (`--measure`, under the slot) | **PASS for the world choice**: the launcher logged `3D on market-town`, the server `Market Town (market-town)`, the client `[slice] world market-town`, `saves/market-town` was created, and it quit cleanly. `--measure` itself exits 1: the client logged no `client scene visible` line in 180 s. Its last startup lines are `seated as visitor` and `in the The Flats (not drawn by this slice)`. **Finding for the coordinator (outside this PR):** the packaged 3D Market Town seats the player in The Flats, which the 3D slice does not draw (HOME-b gave `visitor` a home), so trial check 2's "Market Town on foot" may open on an undrawn place. |
| Dry run 49156265967 (main `25c92fe3d`, `-f draft=false`) | completed `success`: every bundle, smoke and parity job green; `draft` skipped. `gh release view test-49156265967`: not found (`draft_release: none`). Its artifacts expire 2026-12-20T19:55Z. |
| `--from-run 49156265967 --smoke`, first attempt (`_trial-tb/run/20261214-25c92fe3`) | **FAIL, a real defect in this PR, now fixed.** `windows-x86_64`: "BUNDLE.toml names None". The Windows runner writes `BUNDLE.toml` with CRLF (18 CRs in the member); `package.py` reads it back through `read_text`'s universal newlines, but `listing` matched the raw bytes. The fix normalises CRLF. The self-test now plants Windows bundles with CRLF, and mutant M-n is caught by (a). macOS and both Linux targets had passed before the refusal. |
| A transient retry | `gh api` failed with "error connecting to api.github.com"; refused correctly, folder removed, rerun. |
| `--from-run 49156265967 --smoke` (`/Users/yuema137/mineworld-worktrees/_trial-tb/run2/20261214-25c92fe3`) | **PASS** in 245 s. Provenance: the head is an ancestor of `origin/main`, and the `release.yml` blob equals main's (`f6250b54…`). Per target, below. |

Per target of that run:

| Target | `digest_ok` | Links | Files | Smoke 2d / 3d / both | Carry zip |
| --- | --- | --- | --- | --- | --- |
| macos-universal | true | 0 | 783 | `local` / `local` / `local-failed` (package.py smoke on this Mac, on the CI archive) | 361.5 MB |
| linux-x86_64 | true | 0 | 774 | `ci` / `ci` / `ci-failed` | 315.2 MB |
| linux-arm64 | true | 0 | 774 | `ci` / `ci` / `ci-failed` | 313.0 MB |
| windows-x86_64 | true | 0 | 771 | `ci` / `ci` / `ci-failed` | 322.3 MB |

- **Option (a), observed: the jobs API reports a failed `continue-on-error` step as `success`.** For every leg (macos-26, macos-15, ubuntu-24.04, ubuntu-24.04-arm, windows-2025), the API gives `Steps 4+5, 6: the launcher with both clients` = `success`, while that leg's `release-smoke-<leg>.log` shows the 2D + 3D step FAIL (F-RC-7). A verdict read from the step alone would have certified 2D + 3D on every platform. Option (b), the log agreement, is what records it `ci-failed`, and every START-HERE marks that line 未经验证 (not verified).
- **N1:** the real archives hold no links (0 on all four), as `write_archive` implies.
- I-TB-1: all four archives match their `.sha256`, and their recomputed `files_sha256` matches `BUNDLE.toml`.

### 8.3 Logic review (author)

- I-TB-1: no code path writes under a bundle. The local build places the bundle and then writes only beside it;
  `--from-run` copies archives unchanged. Self-test (a) and M-0 cover it.
- I-TB-3:
  - `check_run` refuses on path, event or branch, status, head presence, `--rev` or ancestor, the workflow blob,
    and the required jobs, in that order.
  - Without `--rev`, the reference blob is `origin/main`'s. A stale local `origin/main` can only refuse more,
    never accept more.
- I-TB-4: CI per-mode verdicts come only from each step's own conclusion. `local` comes only from a parsed PASS
  pair: the mode's step and the clean exit after it.
- Untrusted data (I-TB-6):
  - archives are read through `zipfile` and `tarfile` streaming;
  - nothing is extracted except by `package.py smoke`'s own guarded unpack;
  - the carry zip is written from the trial's own folder.
- Restart behaviour: an existing non-empty trial folder is refused, never merged into.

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
- **Q-TB-7 (red team N1). The 3D player in 2D + 3D.** The launcher's default second seat is `wanderer`, which in
  Market Town is a resident. This is unchanged from the old `launch.toml` trial, and Market Town has no second
  non-resident player seat. **Recommend: keep the default and state it on START-HERE** (§3.4). It follows "as
  recommended" unless the operator rules otherwise.

**Rulings, 2026-12-13.** Q-TB-1 … Q-TB-6: as recommended ("全部同意，审过即定稿").

## 10. Red-team findings and disposition (`_reviews/837-20261213.md`)

| Finding | Disposition |
| --- | --- |
| C1: the dry run's 2D + 3D smoke is non-blocking | §3.2 step 1 "Per-mode smoke"; manifest `smoke` per mode; I-TB-4; C1 case (g), C2 case (j) |
| C2: provenance of `release.yml` | §3.2 step 1 "Provenance"; I-TB-3; C2 case (i), mutant M-e |
| N1: `wanderer` is a Market Town resident | §3.4 note; Q-TB-7 |
| N2: non-regular members | §3.2 step 3; C2 case (k) |
| N3: `$PWD` dependence | §3.4 first step; C1 case (c) |
| N4: no `unzip` on Linux | §3.4 `python3 -m zipfile -e` |
| N5: macOS quarantine | §3.4 macOS note |
| N6: `draft=false` explicit; draft-release check; 7-day artifacts stated | §3.5; §3.2 step 1; manifest `draft_release`, `artifacts_expire`; C2 §7 |
| N7: kept profile's worlds | §3.3 `overlay.worlds`; I-TB-2; C1 case (f) |
| N8: freeze before the prototype | §8 |
| §5 extra mutants M-a … M-f | C1 (M-d, M-f) and C2 (M-a, M-b, M-c, M-e) validation, each naming its case |
