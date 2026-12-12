# server

**`mineworld-server` hosts one world so that players, agents and controllers can join it over the
network.** The server is the only place where rules are applied. A client says what it would like to
happen; the server lets the world decide and tells each client what its own person now perceives.

## How it fits

This crate is a library. The `mineworld` command in [`tools/cli`](../tools/cli/README.md) is the
binary that loads a World Pack and hands the assembled world to the server. That keeps the
dependency one-way: the transport never depends on System Packs. The same path serves single-player
and multiplayer, the 2D client, the 3D client and AI agents.

```text
2D client ─┐                          ┌─ observations (what this person perceives)
3D client ─┼─► requests ─► server ─► world (System Packs decide)
agent     ─┘                          └─ facts written to the save before the answer
```

## One example: host a town, then join it

```sh
mineworld server worlds/market-town --town --save saves/town
```

The server prints an invite line. A client joins with that address, a seat (which person to play) and
the invite, for example `./mineworld-2d --server ADDRESS --invite TOKEN`. With `--town`, the people nobody
plays are driven by in-server controllers, so the town keeps living while nobody is connected. A
player who joins one of those seats takes it over, and gives it back on leaving. With `--save`, every
request is written to disk before it is answered, so a crash loses nothing.

What a person perceived can also be read later from the save, offline:

```sh
mineworld perceived worlds/market-town --save saves/town --person visitor
```

## Read next

- [`PROTOCOL.md`](PROTOCOL.md): the frames in full, plus invites, grants, request budgets, seat
  holding, admin controls and time scale. Write a client against it.
- [`docs/reference/cli.md`](../docs/reference/cli.md): every `mineworld server` flag, generated from the
  code.
- [`docs/NETWORKING.md`](../docs/NETWORKING.md): why the server is authoritative, and why there is one
  binary.
