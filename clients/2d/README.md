# MineWorld 2D client

**Play a MineWorld world from above, in a clean isometric style.** You join the world as one person,
walk around town, and talk, trade and spend time with everyone else. The others are played by rules,
by AI, or by friends.

## How it fits

The client draws and asks; it never decides. It joins a [MineWorld server](../../server/README.md),
draws what your person can perceive, and offers the actions the server says are possible. When you
pick one it sends a request, and the server answers. Market Town in 2D and in the
[3D client](../3d-spike/README.md) is therefore the same world, with the same rules. The art and the
wording come from a separate Presentation Pack, [`presentation/mineworld-default/2D`](../../presentation/mineworld-default/README.md).

## One example: buy a coffee

Install [Godot 4.7](https://godotengine.org) and [Rust](https://rustup.rs). From the repository root:

```sh
./mineworld-2d
```

This hosts Market Town on your machine, with its town alive, and shows a join screen. Pick a person
and press Join. Click to walk out of the apartments, along the street and into the café. Click Alice
for her menu and choose *Talk*. Click yourself (or press Q) and choose *Buy* for a coffee; your money line goes down.
A greyed menu entry says why the world would refuse it. Close the window and open it again: you are
where the world left you.

Press Esc for settings, including English or 简体中文.

**On Windows**, the launcher is a bash script: run it from Git Bash. Clone with
`git config core.symlinks true` (this needs Windows Developer Mode), because the client shares code
with the 3D client through symbolic links. This route is not tested yet.

## Read next

- [`CLIENT.md`](CLIENT.md): every launcher mode, the controls, the scripted checks, and where the code
  and wording live.
- [`PRESENTATION.md`](PRESENTATION.md): what a 2D Presentation Pack contains.
- [Guide chapter 06](../../docs/guide/06-play-it.md): play a world you built, including on Windows.
