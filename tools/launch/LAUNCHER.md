# `mineworld-launch` — the bundle's supervisor

Specification of the launcher that starts a downloadable bundle's local server and client(s)
(`docs/DECISIONS.md` `ARC-78`; design `.structured-coding/plans/mvp0/step-23-release.md` §6 and §19). The
human introduction is [`README.md`](README.md).

## 1. What it is

A process supervisor for one machine. It finds the bundle it belongs to, starts `mineworld server` on a
world with a save in the per-user `MineWorld` folder, reads the server's join line, starts an exported client
with the join arguments, waits for the client(s) to exit, stops the server, and reports
a failure.

It never reads world state; the only thing it reads from the server is the join line
(`server/PROTOCOL.md` §4.1). It holds no world rule, opens no window of its own, makes no network connection,
and stops only the processes it started. The launcher itself invokes no model provider. The bundled
default towns have no decision list and use in-process rule controllers without model or network
services; a separately configured World Pack retains its own authored decision policy.

## 2. Entry points

One crate, `tools/launch` (`mineworld-launch`), using the standard library and the workspace
`getrandom` dependency for a private local host capability (ARC-78 amendment, 2026-11-23).
Three binaries, each a one-line
`main` naming its mode:

| Binary | Mode | Default world | Seats |
| --- | --- | --- | --- |
| `mineworld-2d-launch` | `2d` | `market-town` | 2D client as `visitor` |
| `mineworld-3d-launch` | `3d` | `social-cafe` (until the Q-LS7 gate, below) | 3D client as `visitor` |
| `mineworld-both-launch` | `both` | `social-cafe` (until the Q-LS7 gate, below) | 2D client as `visitor`, 3D client as `wanderer` (`AC-15`'s two players) |

**The Q-LS7 gate** (`pr-launcher-solo.md`). 3D and Both move to `market-town` only when the packaged 3D Market
Town timing gate passes. The gate's measurement is the median of 3 interleaved warm runs per world, against the
bound stated in Q-LS7. The switch is one line, `WORLD_3D` in `tools/launch/src/config.rs`, which the gate's PR
sets to `PLAYED_WORLD` and records here.

Every played mode starts `--town`: unoccupied seats use the world's resolved decision models
(default in-process paced rule controllers for the bundled towns), without pinning Alice to a
reactive-only controller. Scripted smoke retains `--agent alice`, without `--town`. Smoke verifies
its scripted fixture, not living-town behavior. The bundle presents them as "MineWorld 2D", "MineWorld 3D" and "MineWorld 2D + 3D": macOS
`.app` wrappers, Windows `.exe` files, Linux executables with `.desktop` files (the assembling script's
concern, `scripts/package.py`).

On Windows the binaries use the GUI subsystem (`#![windows_subsystem = "windows"]`), so a double-click opens
no console; the server is started with `CREATE_NO_WINDOW`.

## 3. Arguments

All optional. A double-click passes none.

```text
--fresh               delete this mode's world save (saves/<world>/) before starting: the world starts over
--smoke=2d|3d|both    a scripted, headless check of the bundle (§7); never a player's mode
--no-dialog           report failures only in the log and on stderr, never in a dialog
--bundle=<dir>        the bundle root, instead of the one found from the executable's path (§4)
--user-dir=<dir>      the per-user folder, instead of the platform's (§5)
```

An argument not listed here is an error. `--smoke` replaces the mode's play run; its value need not equal the
binary's mode.

## 4. The bundle it reads

**Root.** The folder that holds the executable; or, when the executable is
`<name>.app/Contents/MacOS/<exe>`, the folder that holds `<name>.app`. `--bundle=<dir>` replaces it.

**Files under `<root>/runtime/`:**

| Path | What |
| --- | --- |
| `mineworld` (`mineworld.exe` on Windows) | the server binary |
| `worlds/<world>/` | a World Pack |
| `entities/<pack>/` | the Entity Packs a shipped world requires (`scripts/package.py` `entity_packs`; Lakeside's `modern-goods`) |
| `presentation/mineworld-default/{2D,3D}/` | the Presentation Pack the clients read, and the pack root a world's `requires:` resolves against |
| `clients/mineworld-client.exe` (Windows), `clients/mineworld-client` (Linux) | the bundle's one Godot runtime, which starts either client |
| `clients/MineWorld.app` (macOS) | the same runtime; the launcher starts the one executable in `Contents/MacOS/`, whatever the export named it |
| `clients/mineworld-2d.pck`, `clients/mineworld-3d.pck` and their `.settings.json` | the clients' packs and run-time settings, which the runtime loads |
| `launch.toml` | optional overrides (§6) |

Official Godot release templates are built with `disable_path_overrides` and refuse `--main-pack` (step-23
§18, probe P-3). So the bundle carries one exported runtime (`clients/runtime/`) that mounts the client's pack
itself, chosen by `--client=<2d|3d>` (step-23 PR S23-RT, amending D-Ra-1 and D-RC-4; the bundle layout is
`ARC-80`'s). The launcher checks the runtime, not the packs: the runtime names a missing pack. A missing file — or a macOS `Contents/MacOS/` holding other than exactly one file — is an error
naming its path. The server is checked when the bundle is found; a client when its mode needs it. These paths
are defined in one place, `src/bundle.rs`.

**Renderer on macOS.** The runtime renders through Vulkan (MoltenVK) on macOS, not Godot's Metal driver
(`DEP-164`: on a cold shader cache the Metal driver kept the first launch at about 164 s to the first view;
Vulkan, about 47 s). The choice is the runtime's project setting `rendering_device/driver.macos`; the launcher
passes no engine argument, so the way back to Metal is that one line changed back and a re-export.

## 5. Per-user folder

The folder the clients' settings already use (`clients/shared/SETTINGS.md` §4):

| OS | Folder |
| --- | --- |
| Windows | `%APPDATA%\MineWorld\` |
| macOS | `~/Library/Application Support/MineWorld/` |
| Linux | `$XDG_DATA_HOME/MineWorld/` when `XDG_DATA_HOME` is set and absolute, else `~/.local/share/MineWorld/` |

`--user-dir=<dir>` replaces it. Nothing is ever written beside the executable: the bundle's folder may be
read-only (step-23 F-R8).

- **Saves:** `saves/<world>/`, passed to the server as `--save`. A play run resumes it; `--fresh` deletes it
  first.
- **Logs:** `logs/`, one set of files per run, named `<run>-launch.log`, `<run>-server.log`,
  `<run>-client-2d.log`, `<run>-client-3d.log`, where `<run>` is the run's start time in Unix seconds and
  the launcher's process id, `<seconds>-<pid>`. After writing its own, the launcher keeps the files of the
  five most recent runs and deletes the rest; a file whose name is not of that form is never touched.
- **Smoke scratch:** `scratch/<run>/`, used as the save of a smoke run and removed when the run ends, pass or
  fail.

## 6. `runtime/launch.toml`

Optional. When present it overrides a mode's world and seats. Its grammar is a strict subset of TOML, read
without a TOML library:

```text
file     = { line }
line     = blank | comment | section | pair
section  = "[" ( "2d" | "3d" | "both" ) "]"
pair     = key ws? "=" ws? '"' text '"'          (no escapes; text holds no '"')
comment  = "#" anything
keys     [2d] and [3d]: world, seat        [both]: world, seat-2d, seat-3d
```

Blank lines, comments and surrounding whitespace are ignored; a comment is a whole line (a `#` after a value
is refused, not read as a comment). A pair before any section, an unknown section
or key, a key given twice in one section, or any other line is an error naming the file, the line number and
what was expected. A `world` is one folder name under `runtime/worlds/` (no separator, not `.` or `..`). A
seat is not checked by the launcher: the server refuses an unknown seat to the client that asks for it.

Before 2026-11-27 the 2D launcher played `carol`. A `saves/market-town/` from then resumes with the player as
`visitor`; Carol keeps her wallet, holdings and place and is driven by the town like every resident. To
keep playing her, add `[2d]` with `seat = "carol"`. A Social Café save is untouched by the change; a 2D
player reaches it with `world = "social-cafe"`.

## 7. A run

```text
1  find the bundle (§4), the per-user folder (§5); play: read launch.toml (§6); smoke: its fixture
2  play: saves/<world>/ (deleted first with --fresh); smoke: scratch/<run>/
3  start the server:
     runtime/mineworld server runtime/worlds/<world> --listen 127.0.0.1:0 --save <save>
                      [play: --town, and --solo when one client plays alone (2d, 3d);
                       smoke: --agent alice] --stop-on-stdin-eof
                      --packs runtime/entities --packs runtime/presentation/mineworld-default
                      (each root only when the bundle has it; `ARC-54`: a world finds its data packs only
                       through the roots named, and a world that requires none is unaffected)
     standard input: a pipe the launcher holds
     standard output and error: logs/<run>-server.log
     environment: the launcher's without MINEWORLD_INVITE; private played-run
                  MINEWORLD_ADMIN_TOKEN, or no admin token in smoke
4  read the join line from the server's log, every 100 ms for up to 60 s:
     [mineworld] invite <token> — join with: <address> seat=<seat> invite=<token>
   the token follows "invite " up to the next space; the address follows " join with: " up to the next
   space. The server exiting first, or no line within 60 s, is an error naming the server's log.
5  start each client of the mode:
     <the runtime> [--headless]
              -- --client=<2d|3d> --root=<root>/runtime --server=<address> --seat=<seat> --invite=<token>
                 --world-key=<world> [probe]
     (--world-key names the world the client draws; a joining client refuses to enter without it, RL-e0)
     standard output and error: logs/<run>-client-<2d|3d>.log
     environment: the same private played-run MINEWORLD_ADMIN_TOKEN; removed in smoke
6  wait until every client has exited
7  stop the server (§8)
```

**Smoke (`--smoke=<mode>`)** runs the clients with `--headless` and a probe, on a scratch save. Its world and
seats are a fixed fixture, never `launch.toml` (`pr-launcher-solo.md` Q-LS5): `2d` Market Town as `carol`;
`3d` Social Café as `visitor`; `both` Social Café as `visitor` and `wanderer` — the fixtures the probes'
verdicts were recorded against.

| Client | Probe arguments |
| --- | --- |
| 2D | `--drive --settings=none` (the scripted checks; the client exits non-zero on failure) |
| 3D | `--slice-link --settings=none` (the slice's round trip; its verdict line is read by `package.py smoke`, not by the launcher) |

The invite is passed to the client on its command line, as the root launchers do; it is never written to the
launcher's own log. The server's log holds it, once, in the join line, as `server/PROTOCOL.md` §4.1 allows.

### 7.1 Local host capability

Before starting a played server, the launcher generates 16 bytes using the operating system
random source through `getrandom`, encoding them as 32 hex characters. Failure to obtain randomness
fails the run before a child starts. The capability is independent of the server-generated invite.
Only the owned server and clients receive it, in their environment; it is never put in an argument,
log, file or parent environment. Inherited admin capabilities are replaced in played runs and
removed from both child types in smoke runs. The server mounts its existing loopback admin
surface; the client's existing World tab controls pause/resume and day length (4/2/1 hours).
The server remains the clock authority. No world schema or saved composition changes.

A 2D or 3D play run — one player alone — starts the server `--solo`, the single-player
declaration of `ARC-69` item 5, as the source shell launchers do (`pr-launcher-solo.md` Q-LS2;
ARC-78 note of 2026-11-27). `--solo` restricts no admission: a second client or an agent holding
the invite still joins. It permits what only a single-player world may do: scales above 24×,
and, once nightlife N2 lands, the sleep advance. The shipped World tab still offers only 4/2/1
hours (6×/12×/24×), and the capability reaches only the launcher's own children, so the product
ceiling stays 24× (Q-LS3). Both mode seats two players and never passes `--solo`; nor does smoke.
The supervisor passes no `--hosted-here`, so a bundled client exposes clock controls but not the
shell launcher's Keep Running preference. Closing one client leaves the other connected;
all clients must exit before the supervisor stops the server. The shutdown contract below
continues to use stdin EOF, independently of the admin surface.

## 8. Stopping

When every client has exited, the launcher closes the server's standard input. With
`--stop-on-stdin-eof` (`docs/MODULE_SPEC.md`, `mineworld server`) the server takes its graceful path —
stops accepting connections, checkpoints the save, prints its statistics — and exits. The launcher waits up to
10 s; a server still running then is killed (that child only) and the run is reported as failed.

If the launcher itself ends early — killed, crashed, logged out — the operating system closes the pipe and
the server stops the same graceful way. The launcher never looks for a process by name.

## 9. Failures and exit status

A failure is one message naming the step that failed and the log to read. It is written to
`<run>-launch.log` and to standard error and, unless `--no-dialog` or `--smoke` is given, shown in a dialog:

| OS | Dialog |
| --- | --- |
| macOS | `osascript` `display alert`, the message passed as an argument, never interpolated into the script |
| Windows | `MessageBoxW` (one `user32` declaration; no `windows-sys` feature) |
| Linux | `zenity --error --no-markup`, else `kdialog --error`, when either is installed; otherwise none |

Exit status: in a smoke run, the clients' — the first non-zero, else 0; in a play run, 0 when the clients
exited and the server stopped gracefully. Any failure of the launcher itself, including a server that had to
be killed, is 1.
