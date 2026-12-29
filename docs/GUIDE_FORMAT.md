# The guide format: how a `docs/guide/` page is written and executed

**Status.** Specification, `ARC-90` (guide part), written by PR S25c, commit C0. **Authority.** This file is the
only authority for the block grammar, the directives, the page rules and the mirror rules of the executable guide.
The guide pages themselves are never an authority (`CLAUDE.md` §2.1, the guide class). **Executed by**
`tools/cli/tests/guide.rs` and `tools/cli/tests/guide/` (the runner, PR S25c). **Parent** `.structured-coding/plans/mvp0/step-25-creator-docs.md`
§§6.2, 8, 4.3 (`G1`).

A guide page is a Markdown page a person follows step by step. Each page is run against the real `mineworld`
binary, in page order, so a page that stops working is a red test. This file says exactly which parts of a page the
runner executes, which it only shows, and which it refuses.

---

## 1. Files

| Path | What it is |
| --- | --- |
| `docs/guide/README.md` | The human index of the guide. Not a page: it is never executed. |
| `docs/guide/README.zh-CN.md` | The index's Chinese mirror. Not a page and not a page's mirror: it is never executed and not held to §7's parity. (Bounded correction, PR 25d: the runner of 25c treated it as a mirror without an English page.) |
| `docs/guide/NN-name.md` | An English page. Executed. Pages are named with a two-digit prefix and a hyphenated name. |
| `docs/guide/NN-name.zh-CN.md` | The Chinese mirror of the page with the same name (§7). Never executed; it is checked for parity. |
| `docs/guide/compare/name.md` | A comparison page (PR 25e). Same rules as chapter pages, including its `name.zh-CN.md` mirror; run after every chapter page (§1.1 rule 4). |
| `docs/guide/compare/README.md` | The comparison folder's human index, and `README.zh-CN.md` its mirror. Like the guide's index: never executed and not held to §7's parity. |
| `tools/cli/tests/guide/fixture.md` | The runner's own fixture page (create, check, run one day). Not a guide page: it is run by a test, not listed by the guide. |
| `docs/guide/examples/corner-shop/` | The committed example world the runner compares a scratch folder with (`equals`, §6.1). Not a page. |
| `docs/guide/features.toml` | Which guide features are merged (§9). |
| `docs/reference/` | The generated reference (`mineworld reference`, PR 25a). Never hand-edited. Link target only. |

The runner is given a **guide root** (the directory holding `features.toml` and the pages), a **repository root**
(against which `equals` paths are resolved) and optionally a **reference directory** (against which reference links
are resolved). The real guide uses `docs/guide`, the repository root and `docs/reference`. A test may give any
directory of the same shape.

### 1.1 Page discovery and order

1. A page is a file directly inside the guide root whose name ends in `.md`, excluding `README.md`,
   `README.zh-CN.md` and any other name ending in `.zh-CN.md`. Subdirectories are not pages, except `compare/`
   (rule 4).
2. Pages run in ascending order of their file name (byte order). The two-digit prefix makes that the reading order.
3. A page whose file name has no two-digit prefix is refused: the run fails naming the file.
4. **Comparison pages** (PR 25e, bounded correction). A file directly inside `compare/` is a page by rule 1's test,
   applied in that folder. Comparison pages run after every page of the guide root, in ascending byte order of their
   file names, and need no two-digit prefix. A comparison page's name, wherever this file says "page name" (reports,
   `continues`, mirrors), is `compare/` followed by its file name without `.md`, such as `compare/weather`. Its mirror
   is `compare/name.zh-CN.md` (§1.2).

### 1.2 Mirror presence

Every English page has a mirror with the same file name and the suffix `.zh-CN.md`. A mirror without its English
page, and an English page without its mirror, both fail the run naming the file.

---

## 2. Fenced blocks

Only **backtick fences** (three or more backticks, as CommonMark defines them) are read. A tilde fence (`~~~`) or
an indented code block fails the page, naming the line, because a reader and the runner must agree on what a block
is. Every fence has an **info string**. Its first word is the language, unless that first word contains `=`: then the
block has no language word and every word is a token (so `file=PATH` alone is a valid info string). The page is read
with CRLF line endings converted to LF before parsing, so a checkout made with CRLF runs the same blocks and writes
LF files on every platform (`.gitattributes` checks text out as LF). The rest of the info string is a list of
space-separated tokens. The runner recognises exactly these tokens:

| Token | Valid on | Meaning |
| --- | --- | --- |
| `file=PATH` | any language | The block is a **file block** (§3). At most one per block. |
| `console` | the language word `console` only | The block is a **command block** (§4). |
| `exit=N` | `console` blocks only | Every command in the block is expected to exit with code `N` (§4.3). |

The language words `sh` and `powershell` (with no token) make a **shell block** (§4.6).

Rules for the info string:

1. A block with `file=` is a file block, whatever its language word. It is always executed.
2. A block whose language word is `console` is a command block. It must carry no `file=`.
3. A block whose language word is `sh` or `powershell` is a shell block (§4.6). It is executed on the operating
   systems that use that shell. (Operator ruling, 2026-10-18: a command a page shows a reader is a command the
   test runs; until then these blocks were shown only.)
4. Any other fenced block (language words such as `text`, `yaml`, `toml`, `json`, `rust`, `markdown`, or no
   language at all) is **shown only**. The runner does not execute it and does not read it.
5. A token the runner does not recognise, a repeated token, `file=` together with `console`, or `exit=` on a
   non-console block **fails the page**, naming the page, the line and the token. An unlisted info string is a
   failure, never a silent skip. (This is the decision the S25 design left open, recorded here.)
6. A `file=` path is validated when it is read (§3.2). A `console` block that contains no command line, and a
   shell block with no command, fail the page.

Blocks are read in document order. A block inside an HTML comment is not a block.

---

## 3. File blocks

### 3.1 Effect

A file block writes its text to `PATH` inside the page's scratch folder (§5), creating missing parent folders and
replacing the file if it exists. The text is the block's content with the fence lines removed; the content is
written byte for byte, with its own line endings. The runner never adds, trims or reformats a file block.

### 3.2 Path confinement

`PATH` must satisfy all of the following, or the page fails naming the path:

1. It is not empty.
2. It uses `/` as its only separator. A `\` anywhere in the path is refused.
3. It is not absolute: it does not begin with `/`, and it has no Windows drive prefix (`C:`, `c:/`) or UNC prefix.
4. It has no component equal to `..`, and no empty component (`a//b`), and no component equal to `.`.
5. Once joined to the scratch folder, it resolves to a path inside that folder. (The runner checks the joined
   path's components, so a symbolic link already present in the scratch folder cannot be followed out.)

A colon anywhere in a path is also refused (it names a drive or an alternate stream on Windows). A file block never
writes outside its page's scratch folder, and a symbolic link already on the way to `PATH` is refused rather than
followed. A test asserts that `../x` is refused (AC-25c-2).

---

## 4. Command blocks

### 4.1 Lines

Inside a `console` block, a line that begins with `$ ` (dollar and one space) is a **command line**. Every other
line is **expected output** for the nearest preceding command line. Lines before the first command line, other than
blank lines, fail the page. A command line with no expected-output lines after it expects no output, which is
written as an empty expectation.

### 4.2 Commands

1. The command is split into words on ASCII spaces. No shell is involved: the runner calls the binary directly.
2. The first word must be exactly `mineworld`. The runner runs the `mineworld` binary built for the test
   (`CARGO_BIN_EXE_mineworld`), not whatever `mineworld` is on the path. Any other first word fails the page.
3. These characters are refused anywhere in a command line (the runner names the first one it finds), and the page fails naming the character: `|`, `&`, `;`,
   `<`, `>`, `*`, `?`, `$`, `` ` ``, `(`, `)`, `{`, `}`, `~`, `"` and `'`. A command therefore never depends on a shell,
   so it runs the same on every OS.
4. A path argument uses `/` as its separator and is relative to the page's scratch folder. The runner cannot tell
   which arguments name paths, so it refuses every argument that contains `\`, begins with `/`, or has a `..`
   component. (A colon is not refused: `--listen 127.0.0.1:7878` is a valid argument.)
5. The working directory of every command is the page's scratch folder.
6. Commands in one block run in order. A command that exits with a code other than the expected one stops the block.
   Expected output of a command is matched even when its exit code is wrong, so the failure report shows both.

### 4.3 Exit codes

The expected exit code of a command is `0`, unless the block's info string has `exit=N`, which sets it to `N` for
every command in that block. A command that exits with another code fails the block, and the failure names the
expected and actual code.

### 4.4 Output matching

1. The actual output of a command is its standard output and its standard error, combined in the order the process
   wrote them.
2. The expected output and the actual output are compared with `snapbox` (the matching library of `trycmd`, `DEP-50`),
   using its two matching rules:
   - a line consisting of `...` matches any number of lines (including none);
   - `[..]` inside a line matches any text inside that line, including nothing.
3. The only normalisation applied to actual output before matching is line endings (`\r\n` becomes `\n`) and path
   separators inside printed paths (`\` becomes `/`). Nothing else is rewritten, so a difference in wording, spacing,
   order or number fails the page.
4. A reader is shown the lines the page quotes. Every line the page quotes must match, in order, and the output must
   not contain extra lines where the page quotes none, unless the page uses `...`.
5. snapbox's other filters (`[EXE]`, JSON wildcards) are also in force. No guide page uses them, and a page that
   does is a review finding.

### 4.5 Other blocks

A `console` block and a shell block (§4.6) are the only command forms. A block the runner does not execute (§2
rule 4) is never run, and a shell prompt inside any other block is text, not a command.

### 4.6 Shell blocks

A shell block holds the commands a reader types to do what `mineworld` does not do itself: get the source,
build it, put it on `PATH`, make a folder or copy one. The operator ruled on 2026-10-18 that these commands run
on CI as written, per platform, and that no directive stands in for them.

1. **Which systems.** A `sh` block runs on macOS and Linux, with `sh -e`. A `powershell` block runs on Windows,
   with Windows PowerShell (`powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File`), stopping at
   the first cmdlet error (`$ErrorActionPreference = 'Stop'`) and at the first line whose program exits non-zero.
   On the other systems the block is reported as `OTHER OS` by page and step: it is not run there, and it is never
   counted as passed. A page that shows a shell command for one family shows the other family's command for the
   same action beside it, so every reader's system runs that action.
2. **Where.** The block's text is written to a script outside the page's scratch folder and run with the scratch
   folder as its working directory, as a reader runs it in their worlds folder.
3. **The reader's home.** Each run has one home folder, created empty when the run starts and removed when it ends.
   Every shell block sees it as `HOME` (and, on Windows, as `USERPROFILE`, `HOMEDRIVE` and `HOMEPATH`, which
   PowerShell's `$HOME` follows). Cargo's and rustup's own folders (`CARGO_HOME`, `RUSTUP_HOME`) stay the test
   process's, so a build finds the installed toolchain and the downloaded crates.
4. **The clone.** `git clone https://github.com/yuema137/MineWorld` reads the repository under test, not the
   network: the runner sets git's `url.<repository>.insteadOf` for that address (through `GIT_CONFIG_COUNT`), as
   the ruling allows. The command itself runs as written, so a clone that fails fails the page. The clone holds
   the repository's committed state.
5. **The build.** `cargo build` in a shell block runs as written. Its output goes to `guide-build/` beside the test
   binary's own target folder (`CARGO_TARGET_DIR`), so a second run, and CI's target cache, reuse it; the clone's own
   `target/` stays empty. A later shell block that names `MineWorld/target/release` therefore names a folder the
   run does not fill; no executed command reads the program from it (every `console` command runs the test's
   binary, §4.2).
6. **Outcome.** The block passes when the script exits 0. Its output is not matched; a failure shows the exit code
   and everything it printed. `requires`, `operator-only` and `equals` qualify a shell block as they qualify any
   executed block; `packs` does not. A `cold-start` block (§6) is not run in this mode: it is listed by page and
   step with the reason `cold-start`, and, unlike a pending block, it does not make the blocks after it pending.

### 4.7 Cold-start mode

The repository's own guide test (§4.6) runs on a CI machine that already has Rust, Git LFS and a warm build, and
its clone reads the checked-out copy. Cold-start mode answers a different question: can a stranger with a clean
computer follow the guide from its first line? It is run only by `.github/workflows/cold-start.yml`
([`ARC-362`](decisions/ARC-362.md)), on a hosted runner whose preinstalled Rust and Git LFS were removed and shown
absent first, through the ignored test `cold_start` of `tools/cli/tests/guide.rs`. That test reads its configuration
from the TOML file named by the environment variable `MINEWORLD_COLD_START`; without the variable or the file it
fails, naming this section. It never passes by doing nothing.

A run is in exactly one mode. A cold-start run differs from §4.6 in these ways, and in no other:

1. **The reader's home is the real home** of the runner's user. Shell blocks see the process's own `HOME` (on
   Windows `USERPROFILE`, `HOMEDRIVE`, `HOMEPATH`). `CARGO_HOME`, `RUSTUP_HOME` and `CARGO_TARGET_DIR` are removed
   from a shell block's environment.
2. **The clone is real.** No `insteadOf`, no `safe.directory`, no `GIT_LFS_SKIP_SMUDGE`: `git clone
   https://github.com/yuema137/MineWorld` reads GitHub.
3. **The build is real.** `cargo build --release -p mineworld-cli` writes the clone's own `target/`.
4. **Every block starts as a new terminal.** On macOS and Linux a shell block runs as `sh -l -e FILE`: a login
   shell reads `~/.profile`, where rustup's installer puts `~/.cargo/bin` on `PATH`. On Windows, the block's first
   line rebuilds `PATH` from the Machine and User `Path` in the registry, as a newly opened PowerShell window has it.
5. **The binary.** Every console command and every feature probe (§9.1) runs the file the configuration names, not
   the test's own build. In layer A that is the reader's `$HOME/MineWorld/target/release/mineworld[.exe]`; after page
   `01-get-mineworld` the runner checks that it exists, and a missing file fails the run with "the reader's build
   made no binary at PATH". In layer B it is the downloaded bundle's `runtime/mineworld[.exe]`.
6. **`cold-start` blocks run** (§6).
7. **Pages** may be limited to a list (layer B runs `02-your-first-world` … `06-play-it`). A listed page must not
   continue a page outside the list.
8. **The commit.** Layer A checks, after page 01, that the clone's `HEAD` is the commit the test was built from and
   that the clone's `docs/guide` equals the pages the run read, byte for byte; layer B checks that the bundle's
   `runtime/BUNDLE.toml` names that commit. A difference is `INCONCLUSIVE`, which fails the run: a run that proved
   nothing is never a pass. On a branch other than `main` (pre-merge evidence), layer A checks the branch's commit
   out in the clone after page 01 and builds it again, and layer B records the bundle's commit beside the harness's;
   such a run is headed **PRE-MERGE** and is never acceptance evidence.
9. **Guards.** Layer A runs the guards of §§7–9 against the clone. Layer B runs the feature probes of §9.1 against
   the bundled binary; it has no repository, so mirror parity and links are the default test's and layer A's.
10. **Expectation.** The blocks a cold-start run does not run are held to `tools/cli/tests/guide/expected_cold_start.toml`
    (tables `[a]` and `[b]`, each a `not_run` list and a `minimum_passed`), compared as §11.1 compares the default
    run.
11. **Substitutes.** An `operator-only` block is still never run. After the guide run, a second phase of the same test
    runs named substitutes for some of them (a headless server, the 2D client's `--drive=walk`, the recorded agent
    session through the real MCP adapter), each reported under its own name and never as the page's block. No
    substitute starts a language model.
12. **Mutations.** A run may name one committed mutation (`tools/cli/tests/guide/cold_start_mutations.toml`): an
    exact text of one page and its replacement, applied in memory to the page text the runner reads, never to a
    file. An unknown name, or a text the page does not hold, fails the run. Mutations exist to show the run turns
    red on a wrong page.

---

## 5. Scratch folders and continuation

1. Each page has one scratch folder, created empty when the page starts, and removed when the run ends (DEP-29,
   `mineworld-test-support`'s `scratch!`).
2. A page may declare `continues PAGE` (§6). It then uses the scratch folder that `PAGE` left behind, as it stands
   at the end of `PAGE`. Continuation is a chain: the continued page must come earlier in the run order, and it must
   itself have been run in this run.
3. Pages in a chain run in order, so chapters 02 to 05 build the example world one step at a time.

---

## 6. Directives

A directive is an HTML comment whose content starts with `guide:`:

```text
<!-- guide: <directive> <arguments> -->
```

Directives are invisible in GitHub and in every Markdown renderer. The runner reads them. A directive the runner
does not know fails the page, naming it.

| Directive | Scope | Effect |
| --- | --- | --- |
| `continues PAGE` | page; must appear before the first block | Reuse `PAGE`'s scratch folder (§5). `PAGE` is a file name in the guide root, without `.md`. |
| `requires FEATURE` | the next block (§8) | The block depends on `FEATURE`. If `FEATURE` is `false` in `features.toml`, the block is pending. |
| `operator-only` | the next block | The block needs a live model, a display or a running server. It is never run in CI; it is listed in every run. |
| `equals DIR PATH` | the next block; the block must be a command block, a shell block or a file block | After the block, the scratch folder's `DIR` equals the committed folder `PATH` file by file, byte for byte (§6.1). `DIR` is relative to the scratch folder; `PATH` is relative to the repository root. |
| `packs DIR` | the next command block | Each command in the next block receives `--packs DIR` appended after its arguments. `DIR` is relative to the scratch folder and confined as §3.2. The page does not show the flag. |
| `cold-start` | the next shell block only | The block installs software a reader needs (Git LFS, Rust). It runs only in cold-start mode (§4.7); in the default run it is listed with the reason `cold-start` and does not stop the blocks after it. On a `console` block or a file block it fails the page. |

There is no `copy` directive and no `example` directive (PR 25e). They stood in for the per-OS copy commands a page
showed; since the operator's ruling of 2026-10-18 those commands are shell blocks and run themselves (§4.6). A
comparison page copies the committed example world from the reader's clone (`$HOME/MineWorld/docs/guide/examples/…`,
made in chapter 01) with its own shell blocks, and an `equals` on each of them checks the copy against the committed
folder. A page that writes `copy` or `example` fails, naming it.

Rules:

1. A directive names one target. A directive that is followed by no block where its scope needs one fails the page.
2. Two directives of the same kind on one block fail the page.
3. `equals` compares the scratch folder's `DIR` with the committed `PATH` file by file, byte for byte. It checks both
   the set of files and their contents; an extra file in either folder is a difference. A difference fails the block
   and names the first differing file.

### 6.1 The example equality

`equals corner-shop docs/guide/examples/corner-shop` (the form the real guide uses) means: the scratch folder's
`corner-shop` folder, as it stands after the block, equals the committed folder. A change to a chapter that is not
mirrored in the example, or the reverse, is red.

---

## 7. Mirror parity

For each English page `P` with mirror `P.zh-CN.md`, the runner checks, and fails naming the page and the first
difference:

1. **Steps.** The step headings match in count and in order. A step heading is a level-3 heading of the form
   `### Step N.M — title` (the dash is an em dash, U+2014). The sequence of `N.M` values in the mirror equals the
   sequence in the English page.
2. **Blocks.** The fenced blocks match in count and in order, and each block matches byte for byte: the same info
   string and the same content, including its line endings.
3. **Directives.** The directives match in count, in order and in text.
4. **Links.** Every relative link in the mirror resolves to an existing file (or, for a `#` anchor, to an existing
   heading in the target file). The same rule as §8's link check applies to English pages.

Prose may differ only by translation. A mirror cannot add, remove or change a block, a directive or a step, so it
cannot relax or amend a requirement (`CLAUDE.md` §2.1).

---

## 8. Requirements, pending blocks and links

### 8.1 Requirements

`requires FEATURE` names a key of `features.toml` (§9). An unknown name fails the page.

1. A block under `requires X` with `X = true` is run and must pass.
2. A block under `requires X` with `X = false` is **pending**. It is listed by page, step and feature in the run's
   output and counted in the pending total. It is not run and is never reported as passed.
3. **A pending block makes the rest of its chain pending.** Every later executed block on the same page, and every
   page that continues the same scratch folder, is pending with the same feature, because it depends on the state the
   pending block would have written. The report names the first feature.
4. `operator-only` blocks are listed as pending with the reason `operator-only` in every run. They are not counted as
   passed, and the operator runs them at milestone checks.

### 8.2 Reference links

A link in an English page or a mirror whose destination, resolved against the page's own folder, points into the
reference directory must name an anchor. The anchor is a `#slug`. A slug is the heading text lowercased, with
characters other than letters, digits, hyphens and spaces removed, and each space turned into a hyphen. The anchor
must match a heading slug in the target file. A missing target file or a missing anchor fails the run, naming the
page, the link and the target.

Until the reference directory exists, the runner is given no reference directory, and the link check reports
`reference links: not checked` as a pending item. From PR 25a onwards the real test always passes the directory, and
the check is mandatory.

### 8.3 Other links

A relative link in an English page must resolve to an existing file. `http` and `https` links are not checked by the
runner (no network in tests).

### 8.4 No stray commands

A `console` command whose first word is not `mineworld` fails the page (§4.2). This is the rule that keeps every page
free of shell dependence.

---

## 9. Feature flags: `features.toml`

```toml
[features]
interaction-list = true
calendar = true
weather = true
decisions = true
motivated = true
lm-controller = true       # P6b
relationship-decay = true
memory-policies = false    # no probe (§9.1)
happenings = true          # WE-a
```

1. The file is TOML, read with the `toml` crate (`DEP-50`). Its only table is `[features]`. Every entry is a key
   of lowercase letters, digits and hyphens, with a boolean value. A trailing comment after `#` is allowed. Any other
   table, key or value type fails the run, naming the line.
2. A feature the page names with `requires` must be present in this file (§8.1).
3. **Presence check.** A feature whose flag is `false` must not be present in the build. The runner asks the binary,
   and the probe named in this file is the only check. A feature flagged `false` that the build does have fails the
   run, naming the feature and the probe's evidence. So a flag cannot be forgotten when the feature lands.
   The probe is recorded in §9.1 when PR S25c C3 lands.
4. `true` means the feature is merged and its blocks must pass.

### 9.1 The presence probe

The runner asks the binary once per run, in a scratch folder of its own, for three pieces of evidence: the output of
`mineworld packs list` (its second column is each pack's name); the decision models the build installs, read from the
refusal `mineworld decisions` prints for a `--seat-model` naming a model no build installs (`it installs: rule,
motivated`), in a world it makes with `mineworld create probe`; and the reference `mineworld reference --out` writes.
A feature has a probe when one of these shows it (PR 25e generalised the probe from packs only):

| Feature | Probe | Note |
| --- | --- | --- |
| `calendar` | pack `mineworld-calendar` | TW-b |
| `weather` | pack `mineworld-weather` | TW-a |
| `happenings` | pack `mineworld-happenings` | WE-a (PR #189) |
| `interaction-list` | the text `## The shape every section shares` in `interaction-list.md` of the reference | IL-b, IL-e |
| `decisions` | the text ``## `decisions.yaml` `` in `decisions.md` of the reference | DL-a |
| `motivated` | the decision model `motivated` | DL-b |
| `lm-controller` | the decision model `lm` | P6b; installed. No page requires it yet: its chapter and comparison wait for a page that can show a model's decision without a live model |
| `relationship-decay` | the text `` `familiarity_decay` `` in `interaction-list.md` of the reference | FG-a |

A feature with no probe (`memory-policies`) is checked for presence as `INCONCLUSIVE`, which never passes and never
fails. Its flag is still binding on every block that names it. `memory-policies` has none because a memory policy acts
only inside a cognition process that hosts a seat, which the guide cannot run before P6; its flag stays `false` until a
page can show a policy at work. A probe is added in the same PR that merges the feature it stands for, so the flag
cannot be left wrong without the run turning red. A probe whose evidence the binary cannot give (a command that fails)
is `FAIL`, because the run then cannot say the flag is right.

Verdicts: a `false` flag whose probe the build shows is `FAIL`; a `true` flag whose probe the build does not show is
`FAIL`; a `true` or `false` flag that agrees with the build is `PASS`.

---

## 10. Page rules

These are the author's rules for every page. The runner enforces the parts marked ✓ and no others. A **step** is
the part of a page from a `### Step …` heading to the next heading of level 3 or above; text before the first step
belongs to none. The page reader refuses a page that breaks rule 1 or rule 3, naming the step and its line.

1. **One action per step.** A step that needs two files is two steps. ✓ (at most one `file=` block per step).
2. **Whole files.** Every "Do this" that changes a file shows the whole file, never "add these lines". A file block
   replaces the file. ✓
3. **Every step ends with a command and its expected output**, given as "You should see". ✓ (every step has a
   `console` block, or a block marked `operator-only`, whose check is the operator's).
4. **Output is quoted exactly**, with `...` for lines a reader need not compare and `[..]` inside a line for a value
   that legitimately changes (a version). ✓ (snapbox matching, §4.4).
5. **Executed commands use only `mineworld …`**, forward-slash relative paths and no shell syntax, so one block runs on
   all three operating systems. ✓ (§4.2).
6. **When an operating system differs** (installing, copying a folder), the page shows a `sh` block for macOS and
   Linux and a `powershell` block for Windows, and each runs on its own systems (§4.6). ✓ (shell blocks run).
7. **Plain language.** Sentences of about 25 words at most. A defined term (`World Pack`, `System Pack`, `Place`,
   `seat`, and the others in `CORE_CONCEPTS.md`) is explained in plain words at first use on each page, linked to
   `CORE_CONCEPTS.md`, and then used exactly. No decision ids, plan names or internal history in the body; a "Why it
   works this way" footer per chapter may link specifications. Not checked by the runner.
8. **A rule is never stated as the guide's own.** A guide says "a doorway must name a declared place" and links the
   reference entry that says so. It never states a field, a bound or a default as its own rule. Not checked by the
   runner; reviewed in every guide PR.

---

## 11. Reporting

For each run the runner prints, in order:

0. A failed block does not stop its page. Later blocks still run, each with its own outcome, so one run shows every
   defect a writer must fix. A pending block does stop the blocks after it (§8.1), because they depend on it.
1. Each page: blocks run, blocks passed, blocks pending (with the page, the step and the feature), blocks for
   another system's shell (`OTHER OS`, by page and step), blocks failed.
2. Each failure: the page, the step heading it sits under, the block's first line, and the expected and actual
   output (or the refusal reason). A writer must be able to find and fix the defect from the message alone.
3. The pending total and the list of pending features by name.
4. The result of each guard (mirror parity, `equals`, links, features versus build), each as `PASS`, `FAIL` or
   `INCONCLUSIVE`, derived from what was actually checked.
5. One line of timings: each page's wall time, in run order. A cold-start run also writes its report as a file
   (each page's time and verdict, each block's time for page 01, each substitute), which the workflow renders as a
   Markdown table in the job summary (§4.7).

### 11.1 The real guide's committed run

The repository's own guide run (`the_guide_in_this_repository_runs_green`) is also held to a committed file,
`tools/cli/tests/guide/expected_run.toml`, so no block stops running without a reviewed change to it:

1. `not_run` lists every executed block that is not run, as `page | step | reason` (the reason is the feature a
   pending block waits for, or `operator-only`). The run's list must equal it, in any order. An `operator-only`
   mark that stops a chain, a new pending block, or a page that no longer reads is a difference, and red.
2. `minimum_passed` is the fewest blocks that must run and pass, on every system. A shell block runs only on its own
   shell's systems, so a system may pass more.
3. The run's counts and every block that did not run are written to the test's standard error past the test
   harness's capture, so every CI log shows them, also when the test passes.

A run fails when any block failed or any check is `FAIL`. A run whose only open items are `PENDING` blocks or
`INCONCLUSIVE` checks passes, and reports each of them by name, with its reason. Pending and inconclusive items are
never counted as passed. (Recorded as a bounded correction in PR S25c C3: §8.2 requires the reference-link check to
stay pending until PR 25a merges, which a rule of "every guard PASS" would turn into a permanent red.)

### 11.2 Re-recording expected output (write mode)

A change to what a command prints makes the console blocks that quote it stale. A pull request that changes such
output re-records the guide with write mode instead of editing the blocks by hand:

```text
MINEWORLD_WRITE_GUIDE=1 cargo test -p mineworld-cli --test guide the_guide_in_this_repository_runs_green
```

1. Write mode is on only when the environment variable `MINEWORLD_WRITE_GUIDE` is exactly `1`, and only the real
   guide's test (`the_guide_in_this_repository_runs_green`) reads it. Every other test of the runner checks, so a
   write-mode run of the whole test file still holds the runner's own red cases red.
2. The run is the ordinary run (§§4–10) with one difference: when a command of a console block prints output that
   does not match (§4.4), the block is not failed, except as item 3 says. Its expected output is re-recorded, the
   block counts as passed, and the summary lists it as `REWROTE page <name> line <line>`.
3. A re-recorded command's expected lines are aligned with the lines it printed so that the most expected lines
   still match:
   - an expected line that still matches its printed line is kept as written, so a `[..]` that still matches stays;
   - a `...` that still has a place in the alignment is kept, and stands for the printed lines it covers;
   - an expected line that no longer matches is replaced by the printed line that stands for it, written literally;
   - a printed line no expected line stands for is written literally, and an expected line with no printed line
     left is dropped.
   In a block with no `...`, the printed line in an expected line's place stands for it. In a block with a `...`,
   place alone does not identify a line, so a changed line is replaced only by:
   - the printed line of the same kind. For a line without `[..]`, that is a line that differs from it only in its
     numbers, or, where there is none, a line with the same text before its first number (text that holds a letter).
     For a line with `[..]`, it is the line that holds the most of its literal parts in order, their numbers
     included, when it misses at most one of them and holds more than half. Several expected lines of one kind are
     paired in order. The command must have printed exactly as many lines of the kind as the block expects;
   - for a line with neither a number nor a `[..]`, where no `...` lies between it and the block's first or last
     line: the printed line at the same distance from that end, when it begins with the same word.
   When neither exists for a changed line, nothing is guessed: the block is left as it was in the page and in its
   mirror, and it fails naming the line, for a person to edit. For a block whose lines are `...`, one line, `...`
   (the last case: `...`, one line):

   | The block shows | The command prints | Result |
   | --- | --- | --- |
   | `requests   talk accepted 360` | `requests   talk accepted 324`, `wall       0.2 s` | recorded: `requests   talk accepted 324` |
   | `requests   buy accepted 4` | `requests   talk accepted 324`, `wall       0.2 s` | refused: no line of its kind |
   | `seaside is not valid.` | `seats      ana`, `seaside is a valid World Pack.` | recorded by its place, the last line |

   Limits, for the review of item 6: a number that names something is taken for a number that changed (`Day 3: 5
   sold` becomes `Day 2: 7 sold` when that is the only such line printed), and a line with `[..]` may be replaced by
   one that differs in one literal part, such as the event type.
   The recorded lines are checked against the output with the rules of §4.4 before they are written. If they would
   not match, a block with a `...` is left and fails in the same way; for any other block, snapbox's own overwrite
   record is written instead (its wildcards kept only up to the first line that differs). A wildcard a writer wants
   for text that varies between runs (a duration, a version) and that was written literally must be put back by
   hand; the next check run shows it, because the literal text then fails.
4. Only the lines between the fences of a re-recorded console block are written: its commands stay as they were,
   and prose, headings, directives, file blocks, shell blocks, shown-only blocks and the info string are never
   touched. A block whose exit code differs from its `exit=` still fails (§4.3); write mode never edits an info
   string. Pending, operator-only and other-system blocks are not run, so they are not re-recorded.
   Before either the page or its mirror is written, the proposed content must preserve the original command
   lines exactly and parse as the intended fenced blocks (the same info strings and the intended contents).
   Output that would introduce a `$ ` command line or close a fence is refused as `unrepresentable recorded
   output`, naming the original block line. Neither file is written on this refusal. A matching wildcard that
   already represents such output may remain; write mode does not invent escaping or widen wildcards to hide it.
5. The page's mirror (§7) receives the new block at the same position only where the mirror's block was the English
   block byte for byte before the rewrite (info string and content). Where it was not, the mirror is left as it was,
   the summary marks the block `not mirrored`, and the mirror guard fails for a person to fix. The mirror's prose is
   never touched. Line endings of each file are kept.
6. Write mode is a writer's tool, not a gate: CI never sets the variable. After a write-mode run the writer reviews
   the diff of `docs/guide/` and runs the test again without the variable, which must pass.
