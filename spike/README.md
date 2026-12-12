# Renderer-integration spike (historical)

**This folder is history, not a working part of MineWorld.** It was a throwaway experiment from
September 2026, before the kernel existed. The question was whether MineWorld's first contracts would
survive a real renderer. A tiny server and two minimal Godot clients (2D and 3D) walked to Alice and
talked to her. Their logs and screenshots showed which contract shapes broke.

The answer is recorded in [`FINDINGS.md`](FINDINGS.md). Its findings were fixed in the real contracts,
and the real clients now live in [`clients/2d`](../clients/2d/README.md) and
[`clients/3d-spike`](../clients/3d-spike/README.md). [`unreal/`](unreal/README.md) holds a later probe of
the same kind, a client written with no engine at all.

## Why it is still here

Plans and decision records cite `FINDINGS.md` and the screenshots in `evidence/`. The folder's
retirement is already designed: the repository-layout PR (RL1, commit C2) moves `FINDINGS.md`, this
README, `evidence/`, `unreal/` and `client-3d/main.gd` to `docs/history/renderer-spike/` and deletes the
rest. A script does that move and rewrites every reference. Deleting the folder by hand first would break
those citations and that script. The design is in
`.structured-coding/plans/repo-layout/pr-rl1-top-level-layout.md` (Q-RL-4, C2).

## Running it, if you must

It is not maintained and not built by CI. It needs Rust and Godot 4.7.2 (as `godot`), and opens windows:

```sh
./run.sh 2d      # the 2D client alone
./run.sh 3d      # the 3D client alone
./run.sh both    # both, one after the other, against one server; writes evidence/parity.json
```
