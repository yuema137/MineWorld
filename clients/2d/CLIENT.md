# The 2D reference client: operational reference

**Audience:** coding agents and contributors working on `clients/2d`. The human introduction is
[`README.md`](README.md). The format of a 2D Presentation Pack is [`PRESENTATION.md`](PRESENTATION.md).
This file holds the operational detail the README carried before its 2026-12-08 rewrite for humans
(CLAUDE.md §2.1). Nothing in it is new policy.

## 1. Launcher modes

`./mineworld-2d` (repository root) is a bash script. Its header comment is the complete, current list of
modes. The ones a contributor uses most:

```sh
./mineworld-2d                  # host worlds/market-town locally, with its town alive (--town); pick a person
./mineworld-2d --world worlds/lakeside   # another world: its own people are listed
./mineworld-2d --join-local     # a second window: join the world the first one hosts
./mineworld-2d --seat visitor   # skip the join screen and play as the visitor
./mineworld-2d --no-town        # nobody else moves (a quiet world, for debugging)
./mineworld-2d --server 127.0.0.1:7878 --invite TOKEN   # join a world someone else is hosting,
                                                         # with the invite its server printed
./mineworld-2d --drive[=scenario]   # the scripted checks, headless, on a fresh world; non-zero on failure
./mineworld-2d --drive=walk --capture   # the same, windowed, writing stills
./mineworld-2d --variant=full   # another binding set: town (default), full, people, procedural
./mineworld-2d --presentation=<dir>|none   # another Presentation Pack, or plain drawing
./mineworld-2d --world worlds/bodies-yard --seat ada   # loose boxes and balls: kick, throw, aim a throw
```

Two windows exercise multiplayer: `./mineworld-2d --seat visitor` (in the café: talk to Alice, buy a coffee,
give Bob the scarf), then `./mineworld-2d --seat bob` (accept the visitor's invitation).

## 2. Tests and checks

- Demo A, the whole story played by the scripted client on two worlds (S12 13f):
  `cargo test -p mineworld-cli --test demo_a -- --ignored --test-threads=1`.
- `scripts/check_client_rules.py` holds the client to deciding no rule: not distance, not whether a door
  can be used.
- The design and its acceptance: `.structured-coding/plans/mvp0/step-13-client-2d.md` §14 (walking) and
  §15 (interactions).

## 3. Where things live

- Art and wording come from a Presentation Pack, `presentation/mineworld-default/2D`, read from disk at
  runtime: `i18n/en.po` and `i18n/zh_Hans.po`. Wording both clients share is in
  `clients/shared/settings/locale/`. Panel words for needs and sleep ("How you feel", "Asleep") are the
  packs' disclosures, not the client's.
- Settings are stored per machine and shared with the 3D client (`clients/shared/settings`).
- `mineworld` and `mineworld_settings` in this folder are symlinks to the shared modules. On Windows,
  clone with `git config core.symlinks true` (Developer Mode). The launchers are bash scripts, so Windows
  needs Git Bash (guide chapter 06).
- Preview stills: `shots/preview/` (a preview, not an accepted look).

## 4. What the player sees

- The join screen lists the people the world offers. If somebody else is playing that person, the player
  is told so and may press **Take over**; the other player is told who took it and returns to their own
  join screen. After a dropped connection the player comes back as the same person.
- A line spoken nearby appears as a bubble over the speaker, for as long as the line takes to say at the
  world's clock (never less than the pack's `bubble_min_seconds`; `PRESENTATION.md` §4.1); an activity
  starting nearby appears as a short notice. A sleeper shows "Zz".
- Menus list only what the world offered. A greyed entry carries the world's reason and may still be tried.
- A line typed to someone while the world says talking to them is `busy` (they, or you, are still saying a
  line: PR CC-d, `ARC-393`) is held and shown as waiting ("Waiting to say to Pia: Pia is still speaking until
  7:42 PM"); it is sent exactly as typed when an observation offers talking to them again, and the server's
  answer is shown as usual. `scripts/held_talk.gd` with the shared `clients/shared/hud/held_line.gd`; it
  compares no time. A dropped connection forgets a held line and says so.
- Where people trade, a panel opens beside the menu: on a person, what they sell, with *Buy*; on yourself,
  what the shop here sells, and your stall (put something up for sale, change a price, withdraw it).
  Prices are in the world's own money; the money line sits under the status. Sellers wear a price tag, and
  a shop's board shows its prices at the door.
- The notice board (N) shows current notices on followed topics, with a "new" count on the status line.
- Loose balls and boxes are drawn where the world says and move as it says.

## 5. Controls

Click to walk, or WASD / the arrow keys; while a menu is open the arrow keys move through its entries, and WASD still
walks. E over a person (or a click) opens their menu; Q (or a click on
yourself) opens yours. I shows your things, H your conversations, N the notice board. Esc opens the
settings menu (language, 12/24-hour clock, window and display, the read-only key map, Quit). On a ball or
a box: kick, throw, or "Throw the ball at…" then click the floor (Esc or a right click cancels).
