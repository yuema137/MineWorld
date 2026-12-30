# systems/archive/

**`mineworld-archive`**: records kept at a place, that anybody there can look up.

```text
a ballot closes                     the pack that owns ballots files one entry about it
three days later, at the town hall  Erin looks up "Ballots" and reads how it ended, and when it was filed
the rule changes again              the same entry gets a new version; Erin still remembers what she read
```

An entry says what was filed, not what is so. The archive knows no topic: each pack files its own facts, and the
world decides in `configure/archive.yaml` which of them are kept, where, and under which headings.

To make another pack's facts readable, start with [`filing/src/lib.rs`](filing/src/lib.rs).

```sh
cargo test -p mineworld-archive
```

Decisions: [`ARC-410`](../../docs/decisions/ARC-410.md), [`ARC-411`](../../docs/decisions/ARC-411.md).
