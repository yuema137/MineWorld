# launch

**`mineworld-launch` is what a player double-clicks in a downloaded MineWorld bundle.** It comes as
three apps: **MineWorld 2D**, **MineWorld 3D** and **MineWorld 2D + 3D**. Each starts a local server
on a world, opens the client already joined to it, and stops the server when you close the game.
Saves and logs go to your per-user `MineWorld` folder.

## How it fits

The launcher only supervises processes. It starts the [`mineworld` server](../../server/README.md)
and one or two exported clients, passes the client the server's join line, and waits. It never reads
world state or applies a rule, and it calls no language model. The worlds run exactly as they do
from a repository checkout.

## One example

A player opens **MineWorld 2D**. The launcher starts `mineworld server` on Market Town with a save
in the player's `MineWorld` folder, opens the 2D client seated as the visitor, and shuts the server
down when the window closes. Opening it again continues the same world.

From a repository checkout you do not need this: use `./mineworld-2d` or `./mineworld-slice --world`.

## Read next

- [`LAUNCHER.md`](LAUNCHER.md): the full behaviour, including the default world of each mode, bundle
  layout, arguments, `launch.toml`, stopping and errors.
- [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `ARC-78`: why the launcher exists and what it may not do.
