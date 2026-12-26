# MineWorld

English | [简体中文](README.zh-CN.md)

[![CI](https://github.com/yuema137/MineWorld/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/yuema137/MineWorld/actions/workflows/ci.yml)
[![License: MITNC-1.0](https://img.shields.io/badge/license-MITNC--1.0-b8792b?style=flat-square)](LICENSE)
![Platforms: macOS, Linux, Windows](https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-5b6470?style=flat-square)
![Status: pre-alpha](https://img.shields.io/badge/status-pre--alpha-a46a00?style=flat-square)

**MineWorld is a source-available framework for building persistent, living worlds out of installable
parts.** A town where people work, eat, talk, remember and sleep is not written as one program. It is
put together from packs: one pack for conversation, one for money, one for jobs, one for food, and so on.
Change the packs and you get a different world, while the engine underneath stays the same.

The same world can be used in two ways:

- **Play it.** Walk through it in a 2D or a 3D client, alone, with friends, or next to AI agents that
  follow exactly the same rules you do.
- **Study it.** Run it headless (with no graphics at all) as a social simulation: fixed random seeds, a
  complete record of every fact, and tools to read what each person did and saw.

Both uses run the same rules on the same server. And a world never depends on a language model: unplug
every model and the town still lives, run by simple rules.

<p align="center">
  <img src="docs/assets/readme/one-world-three-players.webp" alt="One small town, three players at the same moment: Bob in the 2D client, Vera walking into the café in the 3D client, and a scripted agent reading the same world over MCP" width="100%">
  <br><sub>One town, three players at once: one in 2D, one in 3D, and an AI agent.
  <a href="https://github.com/yuema137/MineWorld/releases/download/promo-v2.2/mineworld-intro-v2.2.mp4">▶ Watch the 3-minute intro</a>.</sub>
</p>

## The basic idea

MineWorld splits a world into three jobs:

```text
Simulation creates reality.     The server and its rules decide what is true.
Controllers propose actions.    Whatever drives a person only asks to do things.
Presentation observes reality.  The 2D and 3D clients only show what is true.
```

A few words used below:

- A **Person** is someone in the world, such as Alice the barista.
- A **controller** decides what a Person tries to do next. It can be a human at the keyboard, simple
  rules, a "motivated" controller that weighs the Person's needs, a language model, or an outside AI agent.
- A **System** owns one area of the rules, such as conversation, money or sleep. It is shipped as a
  **System Pack** that a world installs.
- A **World Pack** is a world's own content: its places, its people, and the list of System Packs it uses.
- The **kernel** is the small engine underneath. It knows about time, space, events and saving, but not
  what money or a job is.

**One action, end to end.** Vera stands at the café door and asks to talk to Alice. Her client does not
decide anything; it sends a request (an *action intent*) to the server. The conversation System checks its
rule and refuses: `too_far_away`. Vera walks to the counter and asks again. This time the System accepts,
records the fact (an *event*) in the world's log, and every client, 2D or 3D, then shows the same
conversation. If the server crashes, the log is still there, and the world resumes from it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/action-life-en-dark.svg">
  <img src="docs/assets/readme/action-life-en-light.svg" alt="The life of one action: intent, resolved by the owning System, event, persisted to the event log, observed. A refused intent changes nothing and returns its reason." width="100%">
</picture>

**One world, different packs.** Because rules live in packs, new worlds are made by composing packs, not by
editing the engine:

- **Social Café**: a small town where people walk, sit and chat.
- **Market Town**: the same people and places, plus packs for items, money, shops, jobs and food. Now the
  café sells coffee and people earn wages. The kernel changed by zero lines.
- **Lakeside**: a lake village built only from existing packs, including a fishing pack written in a
  separate repository.

<p align="center">
  <img src="docs/assets/readme/compose-packs.webp" alt="Your own menu in Social Café (walk, sit) beside Market Town with the economy packs (buy coffee, cake and more); then Lakeside, where a third-party fishing pack adds fish to Nils's menu" width="100%">
</p>

The same holds for controllers: switching Alice from rules to a language model is one line in a
decisions file (the world's list saying which controller drives each Person). Alice stays the same Person with the same history; only what drives her changes.

## Try it

### 1. Run a world headless (needs only Rust)

Install [Rust](https://rustup.rs); the right version installs itself. Then:

```sh
git clone https://github.com/yuema137/MineWorld && cd MineWorld
cargo run -p mineworld-cli -- run worlds/market-town --headless --seed 7 --days 3 --save ../market-town-run
```

This builds the `mineworld` command and runs Market Town for three days of game time, with no graphics, no
network and no language model. It prints one line per simulated day, then what people asked to do, how
often each person moved and talked, and `faults 0` (the exact numbers change as the world's content
changes):

```text
[mineworld] run Market Town (market-town): seats alice, bob, carol, …; seed 7; to day 3; …
day 1  revision 2661  facts 3842
day 2  revision 5300  facts 7359
day 3  revision 8021  facts 11021
requests   buy accepted 47
requests   eat accepted 109
requests   sleep accepted 34
requests   talk accepted 396
…
activity   days 1-3  alice move 558 talk 27  bob move 619 talk 30  carol move 441 talk 42  …
faults     0
```

Run it again with the same seed and you get the same world. Then read what happened:

```sh
cargo run -p mineworld-cli -- inspect ../market-town-run --last 5     # the newest facts, each with its cause
cargo run -p mineworld-cli -- biography worlds/market-town --save ../market-town-run --person alice
```

Only want simulation? A sparse clone (a Git checkout of only the folders you need) of about 33 MB skips the art and the 3D tools:
[`docs/HEADLESS_INSTALL.md`](docs/HEADLESS_INSTALL.md).

### 2. Walk around in it (needs Godot and Git LFS)

Also install [Godot 4.7](https://godotengine.org) (on your `PATH`) and [Git LFS](https://git-lfs.com), which
stores the 3D character models. In your clone:

```sh
git lfs install && git lfs pull
./mineworld-2d               # Market Town in 2D: click to walk, click a person for a menu
./mineworld-slice --world    # the café in 3D: walk in, press E at the counter to talk to Alice
```

Both commands are for macOS and Linux. On Windows, follow
[guide chapter 06](docs/guide/06-play-it.md).

### 3. Build your own world

The [guide](docs/guide/README.md) builds a small world step by step: two rooms, three people and a shop.
Every command in it is run by CI on macOS, Linux and Windows. Or describe a world in a few sentences and
let your own coding agent build it: [`docs/onboarding/`](docs/onboarding/README.md).

## What works today

✅ works on `main` and is tested · 🚧 being built

| Area | Status |
| --- | --- |
| **Headless simulation** | ✅ Market Town lives for months of game time with rule controllers only: people sleep, work, are paid, buy and eat food (counted in kcal), and talk. Same seed, same result. Saves resume after a crash; `inspect`, `biography`, `perceived` and `replay` read a save. |
| **Research tooling** | 🚧 An experiment runner (sweeps, repeated runs) and data export come after the social-simulation milestone. |
| **2D client** | ✅ Market Town: walk, talk, invite, buy, give and eat, all through menus the server provides. |
| **3D client** | ✅ Social Café and Market Town: walk, run, jump, enter buildings, talk, buy. 🚧 Sitting down and standing up; the 3D launcher opens Social Café until Market Town passes a start-time check; Lakeside in 3D. |
| **Controllers** | ✅ Rules, motivated, a language model (local or online), a human, or an outside agent, per Person. |
| **Agents as players** | ✅ A Python library and an MCP server (MCP, the Model Context Protocol, is how AI agents call outside tools), so Claude Code and other agents play under the same rules as humans ([`clients/agent`](clients/agent/README.md)). |
| **Playing together** | ✅ Invite codes, reconnects, and a hosted town that keeps living while nobody is online. |
| **Packs** | ✅ System Packs for conversation, relationships, items, shops, jobs, food, sleep, weather and more, including one from another repository; each world's rules are set as data in its Interaction List, a set of files saying who may do what to whom, and where. |
| **Downloads** | 🚧 Ready-to-run builds for macOS, Windows and Linux arrive with the first release. |
| **First milestone** | 🚧 Split in two: MVP-0A, the headless social simulation, and MVP-0B, the playable town ([`docs/MVP.md`](docs/MVP.md) §13). |

What each milestone must show is listed in [`docs/MVP.md`](docs/MVP.md) §13, and the historical evidence log
per capability (October 2026) is [`docs/MVP_STATUS.md`](docs/MVP_STATUS.md). The roadmap after the
first town, from regions linked by train to markets and institutions, is in
[`docs/VISION.md`](docs/VISION.md) §5.

## Where to go next

| I want to… | Read |
| --- | --- |
| understand why MineWorld exists and what it is not | [`docs/VISION.md`](docs/VISION.md) |
| learn the words (Person, Place, System, Controller, …) | [`docs/CORE_CONCEPTS.md`](docs/CORE_CONCEPTS.md) |
| see how the parts fit together | [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) |
| build a world by hand | [the guide](docs/guide/README.md) |
| let an agent build a world from a brief | [`docs/onboarding/`](docs/onboarding/README.md) |
| run simulations without graphics | [`docs/HEADLESS_INSTALL.md`](docs/HEADLESS_INSTALL.md) |
| write a pack | [`docs/MODULE_SPEC.md`](docs/MODULE_SPEC.md) |
| look up every setting and command | [the generated reference](docs/reference/README.md) |
| give people a language model | [`cognition/lm-controller`](cognition/lm-controller/README.md) |
| play from a program or an AI agent | [`clients/agent`](clients/agent/README.md) |
| browse every document | [`docs/`](docs/README.md) |

## Contributing

Read [`CLAUDE.md`](CLAUDE.md) and [`docs/ENGINEERING_RULES.md`](docs/ENGINEERING_RULES.md) first; they
describe how changes are planned, reviewed and checked. Built with Rust, Godot 4.7, Python, SQLite and the
Model Context Protocol. If you want worlds like this to exist, a ⭐ helps others find the project.

## License

MITNC-1.0, except the Blender scripts in `clients/3d-spike/tools/blender/`, which are GPL-2.0-or-later because
they use Blender's GPL interface. Two bundled files keep their own terms, which MITNC-1.0 does not cover: the
Noto Sans SC font, under the SIL Open Font License 1.1, and the 3D sitting clips, made from CMU motion-capture
data, which may be used in research and commercial products but may not be resold directly. Other
third-party art is CC0. Where every piece of art came from,
including the parts made with AI tools, is listed in [`NOTICE`](NOTICE). The screenshots, clips and diagrams
in `docs/images/readme/` and `docs/assets/readme/` were made for this project; the clips are cut from the
[intro video](https://github.com/yuema137/MineWorld/releases/tag/promo-v2.2), whose narration is an
AI-generated voice.
