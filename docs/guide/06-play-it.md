# 06 Play it

In this chapter you host Corner Shop and walk around in it as Ben, in the 2D client. The world
keeps running while you play: Ana and Cai keep their day, and Ben's is yours.

<!-- guide: continues 05-one-shop -->

You keep working with the `corner-shop` folder from [chapter 05](05-one-shop.md).

The test that runs this guide checks steps 6.1 and 6.2. Steps 6.3 and 6.4 need a running server, a
window and a person at the keyboard, so you check them yourself.

### Step 6.1 — See who you can play

A **seat** is a person a player may control. Corner Shop offers three: `ana`, `ben` and `cai`.

**Do this.**

```console
$ mineworld validate corner-shop
...
  seats      ana, ben, cai
  settlement none
...
corner-shop is a valid World Pack.
```

**You should see** the three seats.

### Step 6.2 — Give your world a distant view

A world is always drawn with a **distant view**: the hills, the water and the town on the horizon, past
the places you can walk to. The clients never invent one, so a world you made has none until you choose it.
You choose which real place surrounds yours from a small set of **settings**, each a real place already
drawn and checked. Corner Shop sits by the sea, so choose `coast`: San Diego Bay, like the sample town.

**Do this.** In the same folder as `corner-shop`:

```console
$ mineworld far-field corner-shop --setting coast --into corner-shop-look
wrote [..]/corner-shop-look/2D and [..]/corner-shop-look/3D: the coast setting (San Diego Bay) around world key corner-shop; open the clients with --world-key=corner-shop --far-field=[..]/corner-shop-look/2D (2D) or [..]/corner-shop-look/3D (3D)
  reach      2D 60 m, 3D 100 m from the origin; the source world's extent is in SETTING.md (not checked against the world: judge its extremes in the clients)
```

**You should see** that it wrote two folders, one for each client. Each is a small **Presentation Pack**
that holds only your world's distant view; `SETTING.md` in it says which place it is.
`mineworld far-field --list` shows every setting.

Check the 2D one as you would any pack:

```console
$ mineworld packs validate corner-shop-look/2D
...
corner-shop-look/2D is a valid presentation-pack.
```

### Step 6.3 — Host the world

**Do this.** Start a **server**: the program that keeps the world running and lets players join.
`--town` lets the simple rule drive every seat that no player holds, as `run` does.

<!-- guide: operator-only -->

```console
$ mineworld server corner-shop --town
[mineworld] Corner Shop (corner-shop) — 11 system(s), 3 seat(s)
[world] time scale 1 (by default)
[mineworld] listening on http://127.0.0.1:7878 (ws://127.0.0.1:7878/ws), protocol [..]
[mineworld] 8 entities, 11 system(s), seats: ana, ben, cai
[mineworld] world instance [..]
[mineworld] invite [..] — join with: 127.0.0.1:7878 seat=ana invite=[..]
...
[mineworld] hold 30 s, time scale 1, request budget 10/s burst 20 per seat, 3 seat(s) driven in-server (town: seed 0, cadence 5 wall s)
```

**You should see** a line starting `[mineworld] invite`. The long code after `invite` is the
**invite**: a player needs it to join. The last line says the rule drives all three seats until a
player takes one. Time in the world now passes as fast as real time.

The server keeps running until you press Ctrl+C. Leave it running, and open a second terminal in the
same folder for the next step.

Without `--save`, the world starts again from the beginning each time. To keep it between runs, add
`--save saves/play`, as in [chapter 04](04-three-people.md#step-45--run-a-day-and-keep-it).

### Step 6.4 — Walk around as Ben

The 2D client is in the MineWorld source folder from [chapter 01](01-get-mineworld.md). It needs
[Godot 4.7](https://godotengine.org) on your `PATH`.

**Do this.** In the second terminal, still in the same folder, join the world as Ben. Use the invite your
server printed instead of `INVITE`:

<!-- guide: operator-only -->

```sh
"$HOME/MineWorld/mineworld-2d" --server 127.0.0.1:7878 --invite INVITE --seat ben --world-key=corner-shop --far-field=corner-shop-look/2D
```

`--world-key` names the world you joined, and `--far-field` the distant view you chose for it. The path is
read from the folder you are in. `$HOME/MineWorld` is where chapter 01 put MineWorld; change it if you put it
somewhere else.

Both client launchers are `bash` scripts. On Windows they need Git Bash, as the 2D client's own page,
[`clients/2d/README.md`](../../clients/2d/README.md), says; that route is not tested yet. If you downloaded the
ready-made program instead of building it (chapter 01, step 1.5), `mineworld far-field` works there too, but its
launcher cannot pass a distant view to the clients yet
([#617](https://github.com/yuema137/MineWorld/issues/617)).

**You should see** a window with Ben's home drawn from above, at an angle, with Ben and Cai in it and
a door. You are Ben now; the rule lets go of him while you hold his seat. Click somewhere to walk.
Walk through the door into the shop. Click Ana for what you can do with her, such as talk. Click
yourself, or press Q, for what you can do on your own, such as buy bread.

Everything you do is a request to the world. The world says yes or no, and the client draws the
answer. A greyed entry in a menu says why the world would say no.

**In 3D.** Close the 2D window, then join as Ben with the 3D client the same way, from the same folder,
with the 3D pack you wrote:

<!-- guide: operator-only -->

```sh
"$HOME/MineWorld/mineworld-slice" --server=127.0.0.1:7878 --invite=INVITE --seat=ben --world-key=corner-shop --far-field=corner-shop-look/3D
```

The 3D client has no drawing made for Corner Shop, so it draws each place plainly from what the world says:
a floor, walls with a gap at each doorway, and the coast all around
([`clients/3d-spike/PRESENTATION.md`](../../clients/3d-spike/PRESENTATION.md) §6).

## Why it works this way

A player, a rule and a program all control a person the same way: through a seat, by asking the
world. That is why Ben could be driven by a rule in chapter 05 and by you here, with no change to the
world. The rules are in [`CORE_CONCEPTS.md`](../CORE_CONCEPTS.md#14-controller) and
[`NETWORKING.md`](../NETWORKING.md).

Next: [07 Rules of the world](07-rules-of-the-world.md).
