# systems/movement/

**`mineworld-movement`** — whether a person may walk where they ask, and which places open onto
which.

```text
owns        Passages          which places a place opens onto, and where the doorway is
            Walking, Gait     a walk in progress; a person's own walking speed
            Reach             how far a person's own steps may still carry them now
            Barred            who or what a walker could not get past, until it moves
provides    move              a stride within a place, or through a doorway into the next
            walk-to           go somewhere: the world plans the route and walks it
emits       passage-opened    the genesis fact that gives places their passages
            arrived           presence's fact, built by presence's own constructor
            way-cleared       to a walker: what was in their way is gone
discloses   Passages          on the place a person stands in: each doorway, and the tags of the place it
                              leads to (`DECISIONS.md` `ARC-82`, a door sign; nothing else of that place)
            Ways              to a person about themself: the doorway count and length of the way to
                              each place they can reach — a lower bound, never a duration (`ARC-281`)
depends on  presence          which owns where people are
```

The server decides every move, against where the world says the person is. Within a place a move
may carry a person at most **2 m** (`MAX_STRIDE`); into another place only through a doorway, within
2 m of it on both sides. Anything else is refused `too_far_away`. Nobody's steps keep up more than 2.25 times
their walking speed unless `configure/movement.yaml` says otherwise: beyond it a move is refused
`too-fast` (`ARC-431`). A client walks its own body and
reports `move` before it has gone 2 m since its last accepted position.

This pack decides; presence records. Disabling it removes `move` and changes nothing else.

A walk (`walk-to`) takes world time: from the next second the world strides every walker once a
second at their walking speed — **1.34 m/s** unless `configure/movement.yaml` or a person's `gait:`
says otherwise — in the order their walks started (`DECISIONS.md` `ARC-391`, `ARC-333`). Nobody asks
for a stride. A stride stopped short by a walker whose walk started earlier waits rather than stalls,
for up to 20 seconds unless `waits_max` in `configure/movement.yaml` says otherwise. So does one held
while somebody makes room (`ARC-427`).

A place may refuse an entry — a full shop, say. A `move` into it is refused with the refusing pack's own
code (`place-full`), and a walk whose next stride enters it ends `turned-away` at the door, nobody moved;
what to do next is the controller's decision (`DECISIONS.md` `ARC-394`).

Whoever could not get past knows who or what is in the way until it moves, and nobody else is told
(`barred`, `ARC-432`). They may still try.

```sh
cargo test -p mineworld-movement
cargo doc -p mineworld-movement --open      # the crate docs are the reference
```

Read [`src/lib.rs`](src/lib.rs) first, then [`src/system.rs`](src/system.rs). The decision is
[`DECISIONS.md` `ARC-26`](../../docs/DECISIONS.md); the wire rule is
[`server/PROTOCOL.md`](../../server/PROTOCOL.md) §6.2.
