"""Self-tests of `scripts/relayout.py` (repo-layout RL1, design §4): a positive and a negative case per
rule class, each from a real site; every case is re-run to prove idempotence, and the forward cases are
run back through the inverse map to prove `--reverse` restores them. Also: V-10's detector (`--exists`)
on the two silent-skip sites the red team found (H-1), and the K-9 and P-1 patches on the real source.

    python3 scripts/relayout.py --self-test
"""

from __future__ import annotations

import subprocess

import relayout
import relayout_patches as patches
from relayout import (
    C1_MAP,
    PRESERVE_BEGIN,
    PRESERVE_END,
    Layout,
    missing_in,
    rewrite_text,
)

FILES = [
    "crates/server/PROTOCOL.md",
    "crates/server/tests/frames/x.json",
    "crates/server/tests/traces/t.json",
    "crates/server/src/app.rs",
    "crates/worldpack/Cargo.toml",
    "crates/worldpack/tests/social_cafe.rs",
    "worlds/social-cafe/world.yaml",
    "crates/packages/Cargo.toml",
    "crates/packages/tests/depiction.rs",
    "presentation/p/a.yaml",
    "crates/packages/tests/fixtures/depiction/a.json",
    "tools/cli/Cargo.toml",
    "tools/cli/tests/r.rs",
    "crates/authoring/attributes/Cargo.toml",
    "crates/authoring/attributes/tests/structure.rs",
    "crates/authoring/attributes/tests/fixtures/c.json",
    "crates/authoring/src/section.rs",
    "crates/kernel/src/lib.rs",
    "crates/kernel/Cargo.toml",
    "crates/contracts/Cargo.toml",
    "crates/contracts/src/lib.rs",
    "scripts/bundle/PLAY.txt",
    "scripts/package.py",
    "scripts/ci_changes.py",
    "bin/mineworld-slice",
    "bin/mineworld-2d",
    "README.md",
    "docs/guide/06.md",
    "Cargo.toml",
    ".cargo/config.toml",
    "clients/3d-spike/project.godot",
    "clients/3d-spike/scripts/checks/d.gd",
    "clients/agent/tests/test_view.py",
    "sdk/python/tests/scripted.py",
    "docs/decisions/ARC-1.md",
    ".structured-coding/plans/p.md",
    "systems/installed/src/lib.rs",
    "systems/economy/src/lib.rs",
    "cognition/x/src/lib.rs",
    "clients/2d/x.gd",
    "tests/acceptance/tests/precursor_vocabulary.rs",
    "tests/acceptance/tests/currency_names.rs",
    ".dockerignore",
    "docs/X.md",
    "crates/server/README.md",
    "docs/HUMAN_REVIEW_QUEUE.md",
    "clients/agent/tests/fixtures/SOURCE.md",
    "tools/cli/tests/ac15.rs",
]

# (file, before, after): after == before is a negative case; reversible cases are round-tripped.
CASES = [
    ("README.md", "see server/PROTOCOL.md", "see crates/server/PROTOCOL.md"),  # K-1
    (
        "README.md",
        "the server/client split",
        "the server/client split",
    ),  # P-4: not a path
    (
        "README.md",
        "systems/installed/src/lib.rs",
        "systems/installed/src/lib.rs",
    ),  # P-4
    (
        "README.md",
        "at server/src/app.rs:42-44 and",
        "at crates/server/src/app.rs:42-44 and",
    ),  # M-2 :line
    (
        "README.md",
        "worldpack/tests/social_cafe.rs::a_person runs",
        "crates/worldpack/tests/social_cafe.rs::a_person runs",
    ),  # M-2 ::item
    (
        "docs/X.md",
        "a [link](../server/PROTOCOL.md)",
        "a [link](../crates/server/PROTOCOL.md)",
    ),  # K-1 link
    ("docs/X.md", "prose server/PROTOCOL.md", "prose crates/server/PROTOCOL.md"),
    (
        "crates/server/README.md",
        "[x](../docs/X.md)",
        "[x](../../docs/X.md)",
    ),  # moved file's link
    (
        "crates/server/README.md",
        "[`../docs/X.md`](../docs/X.md)",
        "[`../../docs/X.md`](../../docs/X.md)",
    ),
    (
        "crates/worldpack/tests/social_cafe.rs",
        'const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../worlds/social-cafe");',
        'const PACK: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../worlds/social-cafe");',
    ),  # K-2
    (
        "crates/packages/tests/depiction.rs",
        'let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");',
        'let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");',
    ),  # K-2 depth-only
    (
        "crates/packages/tests/depiction.rs",
        'Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/depiction")',
        'Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/depiction")',
    ),  # inside the crate
    (
        "crates/authoring/attributes/tests/structure.rs",
        'const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");',
        'const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");',
    ),
    (
        "tools/cli/tests/r.rs",
        'concat!(env!("CARGO_MANIFEST_DIR"), "/../../server/tests/traces/t.json")',
        'concat!(env!("CARGO_MANIFEST_DIR"), "/../../crates/server/tests/traces/t.json")',
    ),  # K-4
    (
        "tools/cli/tests/r.rs",
        'repository("packages/tests/fixtures/depiction")',
        'repository("crates/packages/tests/fixtures/depiction")',
    ),  # K-4
    (
        "clients/3d-spike/scripts/checks/d.gd",
        'const DEFAULT_CORPUS := "../../packages/tests/fixtures/depiction"',
        'const DEFAULT_CORPUS := "../../crates/packages/tests/fixtures/depiction"',
    ),  # K-5
    (
        "sdk/python/tests/scripted.py",
        'FRAMES = Path(__file__).resolve().parents[3] / "server" / "tests"',
        'FRAMES = Path(__file__).resolve().parents[3] / "crates" / "server" / "tests"',
    ),  # K-3
    (
        "clients/agent/tests/test_view.py",
        'GOLDEN = (\n    Path(__file__).resolve().parents[3]\n    / "authoring"\n    / "attributes"\n)',
        'GOLDEN = (\n    Path(__file__).resolve().parents[3]\n    / "crates"\n    / "authoring"\n    / "attributes"\n)',
    ),
    (
        "sdk/python/tests/scripted.py",
        'args = [binary, "server", world]',
        'args = [binary, "server", world]',
    ),
    (
        "scripts/package.py",
        'PACKAGING = ROOT / "packaging"',
        'PACKAGING = ROOT / "scripts" / "bundle"',
    ),
    (
        "scripts/package.py",
        'command = ["bash", str(ROOT / "mineworld-slice")]',
        'command = ["bash", str(ROOT / "bin" / "mineworld-slice")]',
    ),
    (
        "scripts/package.py",
        'Client("2d", "clients/2d", "mineworld-2d", "res://")',
        'Client("2d", "clients/2d", "mineworld-2d", "res://")',
    ),  # P-2
    (
        "scripts/ci_changes.py",
        'CLIENT_FILES = {"mineworld-2d", "mineworld-slice"}',
        'CLIENT_FILES = {"bin/mineworld-2d", "bin/mineworld-slice"}',
    ),  # K-6
    (
        "README.md",
        "run ./mineworld-2d --seat visitor",
        "run ./bin/mineworld-2d --seat visitor",
    ),  # K-8
    (
        "README.md",
        "the [mineworld-2d] log prefix",
        "the [mineworld-2d] log prefix",
    ),  # P-2
    (".dockerignore", "mineworld-slice", "bin/mineworld-slice"),
    (
        "Cargo.toml",
        'members = ["kernel", "systems/*"]',
        'members = ["crates/kernel", "systems/*"]',
    ),  # K-7
    (
        "crates/kernel/Cargo.toml",
        'mineworld-contracts = { path = "../contracts" }',
        'mineworld-contracts = { path = "../contracts" }',
    ),
    (
        "crates/authoring/src/section.rs",
        "$WORKSPACE/authoring/src/section.rs",
        "$WORKSPACE/crates/authoring/src/section.rs",
    ),  # K-7 trybuild stderr
    (
        "crates/authoring/attributes/tests/structure.rs",
        '    for crate_dir in ["kernel", "contracts"] {',
        '    for crate_dir in ["crates/kernel", "crates/contracts"] {',
    ),  # K-11 (H-1)
    (
        "tests/acceptance/tests/currency_names.rs",
        '    for path in tracked(&["systems", "clients", "cognition", "server"]) {',
        '    for path in tracked(&["systems", "clients", "cognition", "crates/server"]) {',
    ),  # K-11 (H-1)
    (
        "tools/cli/tests/ac15.rs",
        '    let server = Server::start(&["server", support::PACK]).await;',
        '    let server = Server::start(&["server", support::PACK]).await;',
    ),  # the subcommand, not a folder
    (
        "tools/cli/tests/ac15.rs",
        '    "server": {"backend": "local"},',
        '    "server": {"backend": "local"},',
    ),
    (
        "docs/HUMAN_REVIEW_QUEUE.md",
        "mineworld-2d      # as the visitor: walk to the counter",
        "bin/mineworld-2d  # as the visitor: walk to the counter",
    ),  # hand-fix (L-8)
    (
        "clients/agent/tests/fixtures/SOURCE.md",
        "at `f8e30c6`, whose `server/`, `systems/`, `worlds/` and",
        "at `f8e30c6`, whose `server/`, `systems/`, `worlds/` and",
    ),  # L-5 provenance
    (
        "docs/decisions/ARC-1.md",
        "see server/PROTOCOL.md",
        "see server/PROTOCOL.md",
    ),  # P-3
    (
        ".structured-coding/plans/p.md",
        "ran server/PROTOCOL.md [l](../../server/PROTOCOL.md)",
        "ran server/PROTOCOL.md [l](../../crates/server/PROTOCOL.md)",
    ),  # Q-RL-7: links only
    (
        "tests/acceptance/tests/precursor_vocabulary.rs",
        f'// {PRESERVE_BEGIN}\n    path: "authoring/src/section.rs",\n// {PRESERVE_END}',
        f'// {PRESERVE_BEGIN}\n    path: "authoring/src/section.rs",\n// {PRESERVE_END}',
    ),  # P-1
    (
        "README.md",
        "https://github.com/o/r/blob/main/server/PROTOCOL.md",
        "https://github.com/o/r/blob/main/server/PROTOCOL.md",
    ),  # P-4: URL path
]


def _rewrite_cases(layout: Layout, back: Layout) -> int:
    failures = 0
    for file, before, expected in CASES:
        after, _ = rewrite_text(layout, file, before)
        again, _ = rewrite_text(layout, file, after)
        if after != expected or again != after:
            failures += 1
            print(
                f"FAIL {file}: {before!r}\n  got      {after!r}\n  expected {expected!r}\n  again    {again!r}"
            )
            continue
        if after != before:
            old_file = layout.backward(file)
            restored, _ = rewrite_text(back, old_file, after)
            if restored != before:
                failures += 1
                print(
                    f"FAIL reverse {file}: {after!r}\n  got      {restored!r}\n  expected {before!r}"
                )
    return failures


def _exists_cases(layout: Layout) -> int:
    """V-10 on a tree where the two H-1 sites were not rewritten: both are reported; the subcommand is not."""
    failures = 0
    for file, text, reported in (
        (
            "crates/authoring/attributes/tests/structure.rs",
            'for crate_dir in ["kernel", "contracts"] {\n    sources(ROOT.join(crate_dir))',
            True,
        ),
        (
            "tests/acceptance/tests/currency_names.rs",
            'for path in tracked(&["systems", "clients", "cognition", "server"]) {',
            True,
        ),
        (
            "tools/cli/tests/ac15.rs",
            'Server::start(&["server", support::PACK]).await;',
            False,
        ),
        (
            "tools/cli/tests/r.rs",
            'let frames = repository("server/tests/frames");',
            True,
        ),
        (
            "tools/cli/tests/r.rs",
            'let frames = repository("crates/server/tests/frames");',
            False,
        ),
    ):
        found = missing_in(layout, file, text)
        if bool(found) != reported:
            failures += 1
            print(f"FAIL exists {file}: {text!r} reported={found}")
    return failures


def _git_show(path: str) -> str | None:
    for candidate in (path, path.replace("crates/", "", 1)):
        result = subprocess.run(
            ["git", "show", f"HEAD:{candidate}"],
            cwd=relayout.ROOT,
            check=False,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="surrogateescape",
        )
        if result.returncode == 0:
            return result.stdout
    return None


def _patch_cases() -> int:
    """K-9 and P-1 on the real source at HEAD: each patch applies, is idempotent, and lands where meant."""
    failures = 0
    checks = (
        (
            "crates/packages/src/declared.rs",
            patches.declared_text,
            "pub const FRAMEWORK_DEPTH: usize = 2;",
        ),
        (
            "crates/packages/src/lib.rs",
            patches.lib_text,
            "FRAMEWORK_DEPTH, compiled_under",
        ),
        (
            "crates/packages/tests/identity.rs",
            patches.identity_text,
            'r"C:\\w\\repo2\\systems\\x"',
        ),
        ("mineworld-2d", lambda t: patches.launcher_text(t, False), '/.." && pwd)"'),
    )
    for path, transform, needle in checks:
        text = _git_show(path)
        if text is None:
            print(f"SKIP patch {path}: not at HEAD")
            continue
        try:
            once = transform(text)
            twice = transform(once)
        except patches.PatchError as error:
            failures += 1
            print(f"FAIL patch {path}: {error}")
            continue
        if needle not in once or twice != once:
            failures += 1
            print(
                f"FAIL patch {path}: needle {needle!r} present={needle in once} idempotent={twice == once}"
            )
    for old_file, opener, closer, leader in patches.P1_SITES:
        text = _git_show(old_file)
        if text is None:
            continue
        once = patches.preserved_text(text, opener, closer, leader)
        if (
            PRESERVE_BEGIN not in once
            or patches.preserved_text(once, opener, closer, leader) != once
        ):
            failures += 1
            print(f"FAIL P-1 {old_file}: {opener}")
    return failures


def run() -> int:
    layout = Layout.of(FILES, C1_MAP)
    back = Layout.of(
        [layout.backward(f) for f in FILES], {new: old for old, new in C1_MAP.items()}
    )
    failures = _rewrite_cases(layout, back) + _exists_cases(layout) + _patch_cases()
    total = len(CASES) + 5 + 4 + len(patches.P1_SITES)
    print(
        f"relayout self-test: {total - failures}/{total} checks pass "
        "(rewrite cases idempotent and reversed; --exists; K-9 and P-1 patches)"
    )
    return 1 if failures else 0
