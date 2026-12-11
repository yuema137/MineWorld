# MineWorld 3D client

**Walk through a MineWorld world in 3D, at human scale.** You play one person. You can walk into the
café, look at someone and talk to them, buy something at the counter, and watch the town's people
go about their day on the street.

(The folder is still called `3d-spike` because it began as a walking-and-camera experiment. It is now
the real 3D reference client.)

## How it fits

Like the [2D client](../2d/README.md), it draws and asks but never decides. It joins a
[MineWorld server](../../server/README.md), builds the scene from what the world discloses (places,
doors, furniture, people), and sends a request for each action. The server answers, and the answer is
the same one a 2D player or an AI agent would get. The look comes from a separate Presentation Pack,
[`presentation/mineworld-default/3D`](../../presentation/mineworld-default/README.md).

There are two launchers at the repository root. `./mineworld-slice` is this client. `./mineworld-3d` is
the original camera experiment, kept for its scripted tests; it no longer opens for walking.

## One example: talk to Alice

Install [Godot 4.7](https://godotengine.org), [Rust](https://rustup.rs) and [Git LFS](https://git-lfs.com)
(`git lfs pull` fetches the character models). From the repository root:

```sh
./mineworld-slice --world               # Social Café, hosted on your machine
./mineworld-slice --world=market-town   # the same town with shops: buy, hand over, eat, drink
```

Walk in through the café door with WASD and the mouse. Look at Alice so she is under the dot in the
middle of the screen, press **E**, type a line and press Enter. Say it from the door and the world refuses because you are too
far away; walk up to the counter and it accepts. **Tab** opens her menu, **B** yours (buy, eat, drink),
**N** the notice board, and **Esc** the settings, including English or 简体中文.

To join a world someone else is hosting, use the address and invite its server printed:
`./mineworld-slice --server ADDRESS --invite TOKEN --world-key=market-town --seat visitor`.

## Status

Walking, entering buildings, talking, trading and bodies that do not pass through each other work. Sitting
down and standing up are being finished. Lakeside can be walked (`--world=lakeside`), but its 3D art is
still in progress.

## Read next

- [`CLIENT.md`](CLIENT.md): every key and launcher mode, the scripted checks, the cameras, the renderer on
  macOS, and the code map.
- [`PRESENTATION.md`](PRESENTATION.md): what a 3D Presentation Pack contains.
- [`docs/VISUAL_SLICE.md`](../../docs/VISUAL_SLICE.md) and [`docs/ART_DIRECTION.md`](../../docs/ART_DIRECTION.md):
  the visual standard the client is built to.
