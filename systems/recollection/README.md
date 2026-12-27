# systems/recollection/

**`mineworld-recollection`**: what each person perceived, and when. A small long-term memory for everybody,
whoever controls them.

```text
Ann buys bread at the mart          she holds: bread cost 2.67 there, day 1; I bought bread, day 1
Ben stands beside her               he holds: bread cost 2.67 there, day 1
the price changes while she is out  her row still says 2.67: it is what she saw
thirty days later                   gone, unless she met it again; her vote is still there
```

It keeps no opinions and no sentences. The pack that owns a fact says what the fact teaches: `economy`
teaches prices and purchases, `consumption` what I ate, `governance` my vote. To teach something new, start
with [`presence/src/lesson.rs`](../presence/src/lesson.rs) and the short `lesson.rs` of one of those packs.

How long people remember, and how much, is set in `configure/recollection.yaml`.

```sh
mineworld recollection <world> --save DIR --person ann --at 86400
cargo test -p mineworld-recollection
```

Design and decision: [`ARC-405`](../../docs/decisions/ARC-405.md).
