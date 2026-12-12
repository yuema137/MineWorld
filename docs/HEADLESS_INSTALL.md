# MineWorld — Headless-only install (simulation stack)

**Status:** specification, 2026-12-06 (`DECISIONS.md` ARC-378; plan
[`.structured-coding/plans/dual-platform/overall.md`](../.structured-coding/plans/dual-platform/overall.md) step
DP-1, operator ruling 2026-12-06).
**Audience:** coding agents, and anyone keeping the README's headless start ("Try it", step 1, and its
link to this file) correct. The README is the human summary; this file is the authority for the sparse
clone's commands, which the README no longer repeats.

This document gives the smallest checkout that builds and runs a MineWorld world with no renderer: a sparse
partial clone of the **shared skeleton** plus the **simulation stack** (`ARCHITECTURE.md` §14 note of
2026-12-06). It needs no Godot, no Git LFS and none of the game stack's art. The full clone in
[`guide/01-get-mineworld.md`](guide/01-get-mineworld.md) stays the default for creators and players.

---

## 1. What it needs

| Need | Why |
| --- | --- |
| Git 2.27 or later | `--filter=blob:none` (partial clone) and `git sparse-checkout --cone` |
| [Rust](https://rustup.rs) | builds `mineworld`; `rust-toolchain.toml` (in the checkout) installs the pinned toolchain itself |
| A C compiler | the same requirement as the full build (`guide/01-get-mineworld.md` Step 1.1: Xcode Command Line Tools, `build-essential`, or the Visual Studio C++ build tools); SQLite is compiled from source |
| Network on first build | Cargo fetches crates.io dependencies and the third-party System Pack `acme-fishing` from its Git repository (`systems/installed`, `ARC-54`) |

Not needed: Godot, Git LFS, Python, a language model. Git LFS may be installed; no file in the sparse set is
stored with LFS (`.gitattributes` keeps LFS to `clients/3d-spike/assets/characters/cast/`), so it is never
invoked.

## 2. The commands

macOS and Linux:

```sh
git clone --filter=blob:none --no-checkout https://github.com/yuema137/MineWorld
cd MineWorld
git sparse-checkout set --cone .cargo .config authoring cognition/decision cognition/installed \
  cognition/motivated cognition/price-reporter cognition/rule-controller contracts entities kernel \
  packages persistence presentation/settings sdk/rust server systems tests/acceptance tests/support \
  tools/cli tools/launch tools/weather-fetch worldpack worlds
git checkout main
cargo build --release -p mineworld-cli
target/release/mineworld validate worlds/market-town
target/release/mineworld run worlds/market-town --headless --seed 7 --days 3 --save ../market-town-run
target/release/mineworld inspect ../market-town-run
```

Windows (PowerShell): the same commands, with the line continuations joined into one line (or each `\`
replaced by a backtick) and `target\release\mineworld.exe` in place of `target/release/mineworld`.

What each step does:

1. **Partial clone, no checkout.** Downloads every commit and tree but no file contents (blobs). The
   history of the game stack's art is the bulk of the repository (about 786 MiB as GitHub counts it); none
   of it is downloaded.
2. **Sparse cone.** Selects the shared skeleton and the simulation stack (§3). Git fetches only these
   paths' blobs at the checkout.
3. **Build.** One binary, `mineworld`; the same binary as the full build.
4. **Validate, run, inspect.** Checks Market Town, runs it headless for three simulated days with seed 7,
   keeps the save outside the checkout, and reads the save back without resuming it. `biography`,
   `perceived` and `replay` work on the same save (`docs/reference/cli.md`).

## 3. Why these paths

The cone is exactly what the Rust workspace and the binary need, plus the content to run:

| Paths | Reason |
| --- | --- |
| `.cargo` | `.cargo/config.toml` patches the third-party pack's framework dependencies to the local crates; without it the build cannot resolve `acme-fishing` |
| `.config` | nextest configuration; small, kept so that the workspace's test commands behave as in a full checkout |
| `authoring contracts kernel packages persistence server worldpack sdk/rust` | the kernel layer and host (RL1b's `crates/`) |
| `systems cognition/{decision,installed,motivated,price-reporter,rule-controller}` | the System Packs and the Rust Controller Packs; every one is a workspace member |
| `tools/cli tools/launch tools/weather-fetch tests/acceptance tests/support` | the remaining workspace members (`Cargo.toml` `[workspace] members`); Cargo refuses a workspace with a missing member |
| `presentation/settings` | `mineworld far-field` embeds these reviewed settings at compile time (`tools/cli/src/far_field_cmd.rs`); 1 100 lines of YAML, no art |
| `worlds entities` | the World Packs and the Entity Packs they require |

Root files (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, …) are always part of a cone.

Measured on `main` @ `963f0ae5` (2026-12-06, macOS): the checkout including `.git` is about 33 MB, of
which `.git` is 12 MB; the full checkout is about 654 MB with LFS files, and the clone history is
about 786 MiB. The cold release build is the same as the full build's.

## 4. Limits (known, tracked in the dual-platform plan)

- **Worlds that require a Presentation Pack do not run here.** Lakeside `requires:` the two default
  Presentation Packs (`worlds/lakeside/world.yaml`), which this cone leaves out; `validate` and `run`
  refuse it by name (`ARC-54`, `ARC-102`). Market Town, Social Café and Bodies Yard require none.
- **The workspace's tests are not all runnable here.** 17 `tools/cli` tests pass
  `--packs presentation/mineworld-default`, and guard tests scan `clients/`. Use a full checkout to run
  the test suite. Dual-platform step DP-3 is to make the suite pass in a checkout without the game stack.
- **Language-model people need more paths.** The Python workspace (`pyproject.toml`) lists
  `sdk/python`, `cognition/lm-controller`, `clients/agent` and `tools/onboarding`; `uv sync` refuses a
  workspace with a missing member. Add those four with `git sparse-checkout add` before following
  [`cognition/lm-controller/README.md`](../cognition/lm-controller/README.md).
- **Paths change once.** After the RL1b repository-layout move (after the MVP trial), the cone becomes
  `crates packs/systems packs/cognition packs/worlds packs/entities sdk tools tests` minus the game
  paths; that change updates this file in the same PR.

## 5. Keeping this file true

The commands in §2 were run in a fresh clone under `/Users/yuema137/mineworld-worktrees/_scratch/` on
2026-12-06 (macOS, `main` @ `963f0ae5`; the results are recorded in the dual-platform plan §8). The Windows form, Linux and a cold Cargo cache were not run. Until DP-3 makes
CI prove the cone, any change to the workspace members, to `include_str!`/`include_bytes!` paths, or to a
World Pack's `requires:` must re-run §2 by hand and update §3.
