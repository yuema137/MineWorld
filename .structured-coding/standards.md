# MineWorld project standards

This file is the machine-readable part of MineWorld's engineering policy for the
`structured-coding` skill. It is **tracked in Git**, which is what makes it the project
standard rather than one developer's local preference.

The authoritative policies are [`docs/ENGINEERING_STANDARDS.md`](../docs/ENGINEERING_STANDARDS.md)
(the complete engineering policy) and [`docs/ENGINEERING_RULES.md`](../docs/ENGINEERING_RULES.md)
(the mandatory pre-implementation rules, including the playable-world and 2D/3D requirements),
alongside [`docs/REUSE_POLICY.md`](../docs/REUSE_POLICY.md) for dependency decisions. Nothing
here replaces them. The `conventions` list below is the subset that a reviewer or an
LLM can judge on a diff; the `checks` list is the subset a command can decide.

Only the single fenced `json` block is read. Everything outside it is prose for humans.

## Current state of the checks

The Cargo workspace exists (`contracts/`, `kernel/`), so the `cargo` checks below are live and
are run on every change.

The Python checks are live since the first Python package, `sdk/python` (`mineworld-sdk`, S10 PR P3).
The repository root is a uv workspace with one `uv.lock` (`docs/DECISIONS.md` DEP-26), and every Python
check runs through it, `uv run --locked`, so the locked tool versions are the ones that judge:

- `ruff-lint` and `ruff-format`: `ruff check` and `ruff format --check` over `sdk/python`,
  `cognition/lm-controller` (`mineworld-cognition`, S10 PR P5a) and `clients/agent` (`mineworld-agent`,
  S27-c), each with the rule set in its own `pyproject.toml`;
- `pyright-strict`: pyright in strict mode, configured in the root `pyproject.toml`, which covers every
  workspace member;
- `pytest`: the SDK's suite, with its network guard (only `127.0.0.1` and `::1` are reachable). Its
  `real_server` tests need the `mineworld` binary built first (`cargo build -p mineworld-cli`), and fail
  rather than skip without it;
- `pytest-cognition`: the cognition package's suite, with the same guard. It is a second command, never
  a second path on one pytest command line: pytest given two paths reads its configuration from their
  common ancestor, the repository root, and would drop both members' `addopts` and the guard with them
  (`pr-s10-p5-backends.md` D-P5-11). Every test there is scripted or replayed; the `live_model` marker
  is deselected by the member's own `addopts` and selected by no check (D-P5-12).
- `pytest-agent`: the agent player library's suite (`pr-s27c-player-library.md`), a third command for the
  same reason, with the same guard. Its `real_server` tests, like the SDK's, need the binary and fail
  rather than skip without it.

They are named `ruff-lint` and `pyright-strict` rather than `ruff` and `pyright` deliberately: for those
two names this helper supplies its own argv and runs them from `PATH`, outside the locked environment,
and it refuses a declared `command` for them. A new workspace member adds its directory to these
commands. In CI (ARC-48's note of 2026-10-08): the static checks also run in the `fast` layer, where
they cost about 6 s; the tests never join `core`. The `python` job runs the static checks, builds the
binary and runs the whole suite on Linux, Windows and macOS (`ci_layer.py` layer `python`).

All command entries need one deliberate approval before anything runs them:

```sh
python3 .claude/skills/structured-coding/scripts/standards.py approve --project .
python3 .claude/skills/structured-coding/scripts/standards.py inspect --project .
python3 .claude/skills/structured-coding/scripts/standards.py run --project . --base main
```

Nothing in this mechanism blocks a commit or a merge. It reports. The gates that must
actually block are CI's job.

CI runs the same declared checks through one entry point, `scripts/ci_layer.py`, inside the
repository's toolchain container (`docs/DECISIONS.md` `DEP-17`, `ARC-48`):

- the `fast` layer runs `cargo-fmt`, `doc-headings`, `decision-ids`, the container pin check
  `scripts/check_ci_pins.py`, `scratch-scan`, the AC-8 comparator's self-test
  (`scripts/ci_parity.py --self-test`, `ARC-49`), the cast binding's structure check and its self-test
  (`scripts/check_cast.py`, `scripts/check_cast.py --self-test`, `ARC-92`), `cargo-check`, `cargo-clippy`, then
  `uv sync --locked`, `ruff-lint`, `ruff-format` and `pyright-strict`;
- the `test` layer runs `cargo-test`, then `scripts/check_scratch.py left --target-dir target`, which
  fails if the passing suite left any scratch behind (`docs/ENGINEERING_STANDARDS.md` §22);
- the `python` layer (its own job, `python`, on Linux, Windows and macOS) runs the Python static checks,
  `cargo build -p mineworld-cli`, `pytest`, `pytest-cognition`, `pytest-agent`, and the scratch check; `python-smoke` is the same without
  the binary and with the `real_server` tests deselected, for a platform that cannot afford the build.

Layer 4 of `docs/ENGINEERING_STANDARDS.md` §16 runs nightly, in its own workflow
(`.github/workflows/nightly.yml`, `docs/DECISIONS.md` `ARC-83`), never on a pull request and never as a
required check: `parity-long` (`AC-8` at 1 000 days and with 300-day saves, plus the committed
`scripts/baselines.txt`), `stability` (the server killed and restarted, every world's 300-day save
replayed), `clients` and `clients-probes` (the Godot tests and probes, `DEP-45`) and `core-repeat` (the
default suite sampled twice more, for flakes). A red night opens or updates one issue labelled `nightly`.
A PR that intends to change a world's behaviour updates `scripts/baselines.txt` with a reason line. The
`fast` layer runs the nightly scripts' self-tests; no declaration below changes.

`python3 scripts/ci_layer.py --list <layer>` prints a layer's commands, and the same command runs
a layer locally. A command added to the declaration below that must also block is added to the
matching layer in `ci_layer.py`.

## Declaration

```json
{
  "schema": 2,
  "review": {
    "trigger": "commit",
    "conventions": [
      "Every mutable piece of authoritative state has exactly one owning system, and no system writes a component another system owns",
      "A system that needs another system's state to change emits an event and lets the owner decide, rather than reaching into it",
      "Kernel code contains no domain semantics: no knowledge of jobs, money, romance, hunger, sleep, or any specific activity",
      "Renderer, client, and presentation concepts never appear in simulation contracts or kernel code",
      "LM-provider-specific concepts never appear in cognition contracts; provider details stay behind the backend interface",
      "Controllers and clients may only submit ActionIntents; they never mutate world state directly",
      "Adding a capability adds a module; it does not require invasive edits across unrelated existing modules",
      "Dependencies point one way: World Pack depends on Systems, Systems depend on kernel contracts, and nothing depends back",
      "No God object: no type knows about rendering, networking, cognition, and domain systems at once",
      "Domain concepts crossing a module boundary are explicit named types, not dicts, maps of string to any, JSON blobs, or untyped metadata",
      "Distinct semantic identifiers are distinct types, so they cannot be swapped by accident",
      "Types are chosen so that invalid domain states are difficult or impossible to represent",
      "Abstractions are introduced after a second real implementation exists, not in anticipation of one",
      "Functions perform one conceptual operation; a function past roughly 50 lines is reviewed for mixed responsibilities and past roughly 100 lines is treated as an architectural warning",
      "A file represents one coherent responsibility; a file past roughly 500 lines is reviewed and past roughly 800 lines is a strong warning",
      "Tests assert observable behavior, events, and contracts, not internal helper calls",
      "Integration, contract, and scenario tests carry the validation weight; unit tests exist where they carry real information, not to raise a count",
      "No test exists whose only assertion is that a getter returns a field, a constructor assigns its arguments, an enum lists its variants, or a third-party library works as documented",
      "Core tests do not require a live external LM API; they use deterministic controllers or recorded cognition results",
      "A test that writes files makes them through mineworld-test-support's scratch! and holds the guard while it uses the path, so the scratch is removed when the test ends, pass or fail",
      "Randomness used in scenarios is seedable, and a fixed seed with fixed inputs and system versions reproduces the run",
      "The authoritative simulation runs and is testable headless, with no renderer present",
      "Every meaningful bug fix lands with a test that failed before the fix, at integration level when the defect spanned components",
      "Single-player and multiplayer use the same server-authoritative path; there is no separate single-player world logic",
      "Comments explain why something exists rather than restating the next line",
      "Before a public stable contract exists, a wrong early interface is changed cleanly instead of wrapped in a compatibility adapter",
      "Human-facing README.md files stay short and readable; every other Markdown file is a specification for a coding agent and must be complete and precise",
      "A design or plan that affects architecture is written into a document before implementation, so it can be reviewed",
      "A renderer or client never evaluates a world rule: it reports interaction intent and the server resolves it",
      "An action that needs spatial conditions declares them in its System contract (same Place, interaction radius, line of access, target available), and an action that needs no proximity declares that too",
      "Semantic world position and render-space position stay separate; no mesh, animation, physics, skeleton, camera, scene tree, or navmesh concept enters a generic contract",
      "Movement keeps MoveIntent, the travel Process, authoritative spatial state, and rendered movement as four distinct things, collapsing into neither renderer-local physics nor teleportation between place names",
      "A spatial or interaction contract is reviewed against whether it can support an embodied 3D client without redesigning the kernel, and whether 2D and 3D can share it without duplicating game logic",
      "The same semantic ActionIntent is produced whichever reference client initiated it; business rules are never implemented per client",
      "Rendering-related work is validated by actually running the relevant reference client, not by inferring it from server tests",
      "Substantial infrastructure is checked against mature existing solutions before being written from scratch",
      "A substantial dependency, and equally a decision to build our own instead of adopting one, carries a short record in docs/decisions/ (one file per record, docs/DECISIONS.md)",
      "An external dependency sits behind a thin MineWorld-owned interface rather than leaking its types across the codebase",
      "No substantial code is copied from another project into MineWorld without its license, attribution and recorded origin",
      "World state, system ownership, network authority, plugin contracts and persistence semantics stay under MineWorld's control rather than a framework's",
      "A presentation pack decides how an interaction looks, never whether it is valid",
      "Visual changes to the default style are judged against the reference images in the reference images of the relevant presentation pack, not against prose alone",
      "A style manifest field must be inferable from reference images, chosen by the creator, or fixed by project policy; anything else does not belong in the schema",
      "A published asset is glTF 2.0 or another canonical format, never an engine-native scene",
      "Simulation extensions are engine-neutral and sandboxed; only renderer extensions may use engine-specific code",
      "An asset's semantic bindings say where an interaction is rendered, never whether it is permitted",
      "A bundled asset is free to redistribute, not merely free to use, and its exact licence is recorded in the pack's LICENSES directory",
      "No Mixamo character or animation file is ever committed",
      "No behavioural patch (ENGINEERING_RULES.md §23): no Controller, prompt, harness or System decides for a Person when to think what; no clock trigger for a behaviour, no special-purpose trigger, no suppression or rewriting of a Person's decision, no instructing prompt line, no fixed rate or clock time that states how often or when a behaviour happens, and no read of world truth the Person could not perceive; behaviour follows from explicit world rules and perceived information, and an LM seat is consulted on one uniform world-time rhythm plus perceived change",
      "Every effect of a mechanism on a Person reaches that Person as plain perceivable feedback through an in-world channel, and every world rule is declared by its owning pack with parameters, defaults and their sources",
      "Every mechanism is classed as world rule, perceivable information, behavioural patch or cost control, and each motivation or institution mechanism lives in an installable pack or Controller policy data with declared, tunable, removable parameters, never as a constant in Controller code",
      "A cognition cost ceiling is experiment configuration, never a World Pack rule; its triggers are recorded per seat and world day and every run report states how often each ceiling triggered"
    ]
  },
  "checks": {
    "trigger": "pr",
    "tools": [
      {
        "name": "cargo-fmt",
        "command": [
          "cargo",
          "fmt",
          "--all",
          "--check"
        ],
        "scope": "repository"
      },
      {
        "name": "cargo-check",
        "command": [
          "cargo",
          "check",
          "--workspace",
          "--all-targets"
        ],
        "scope": "repository"
      },
      {
        "name": "cargo-clippy",
        "command": [
          "cargo",
          "clippy",
          "--workspace",
          "--all-targets",
          "--all-features",
          "--",
          "-D",
          "warnings"
        ],
        "scope": "repository"
      },
      {
        "name": "decision-ids",
        "command": [
          "python3",
          "scripts/check_decision_ids.py"
        ],
        "scope": "repository"
      },
      {
        "name": "doc-headings",
        "command": [
          "python3",
          "scripts/check_doc_headings.py"
        ],
        "scope": "repository"
      },
      {
        "name": "scratch-scan",
        "command": [
          "python3",
          "scripts/check_scratch.py",
          "scan"
        ],
        "scope": "repository"
      },
      {
        "name": "cargo-test",
        "command": [
          "cargo",
          "test",
          "--workspace"
        ],
        "scope": "repository"
      },
      {
        "name": "ruff-lint",
        "command": [
          "uv",
          "run",
          "--locked",
          "ruff",
          "check",
          "sdk/python",
          "cognition/lm-controller",
          "clients/agent"
        ],
        "scope": "repository"
      },
      {
        "name": "ruff-format",
        "command": [
          "uv",
          "run",
          "--locked",
          "ruff",
          "format",
          "--check",
          "sdk/python",
          "cognition/lm-controller",
          "clients/agent"
        ],
        "scope": "repository"
      },
      {
        "name": "pyright-strict",
        "command": [
          "uv",
          "run",
          "--locked",
          "pyright",
          "sdk/python",
          "cognition/lm-controller",
          "clients/agent"
        ],
        "scope": "repository"
      },
      {
        "name": "pytest",
        "enabled": true,
        "command": [
          "uv",
          "run",
          "--locked",
          "pytest",
          "sdk/python"
        ],
        "scope": "repository"
      },
      {
        "name": "pytest-cognition",
        "enabled": true,
        "command": [
          "uv",
          "run",
          "--locked",
          "pytest",
          "cognition/lm-controller"
        ],
        "scope": "repository"
      },
      {
        "name": "pytest-agent",
        "enabled": true,
        "command": [
          "uv",
          "run",
          "--locked",
          "pytest",
          "clients/agent"
        ],
        "scope": "repository"
      }
    ]
  }
}
```

## Personal additions

`.structured-coding/standards.local.md` is untracked and personal. It may only add or
tighten: add a tool, enable a disabled one, widen a scope, add a convention, raise a
trigger. An attempt to relax anything declared here is refused by name. A genuine need to
skip a project check belongs in the PR document as a recorded deviation, where a reviewer
sees it.
