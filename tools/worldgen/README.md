# World generators

## Town generator

`town.py` builds a connected town World Pack from a short spec and cited data tables: households from the Census,
homes from ACS and RECS, jobs and wages from BLS, names from Census name lists, days from ATUS, and a first day or two of food for every
household from the town's own shop. Every system,
item and configuration comes from the spec's `base` pack (Market Town for Larkfield).

```sh
uv run --locked python tools/worldgen/town.py --spec worlds/_specs/larkfield.yaml --residents 30 \
    --out worlds/larkfield-30
```

It prints a report (allocation against each table, jobs per employer, the longest walk, every place's floor) and
runs `mineworld validate` on what it wrote. 🚧 Until per-place occupancy (LT-a) merges, `bodies` refuses a connected
town of more than about 13 people (`ARC-340`), so `--residents 30` and `100` stop at that check. The tables and their sources are in [`data/`](data/); `data/derive.py`
re-derives the large ones from the raw files `data/sources.yaml` names. The design is
[`pr-large-towns.md`](../../.structured-coding/plans/research-use/pr-large-towns.md) §5 (LT-c).

## World tiler

`tile.py` copies a World Pack several times to make a bigger one. Each copy is a separate "block" of the same
town, and the blocks are not connected to each other. In block *b*, every place, person and item gets the key
`<key>-<bb>`, and every reference inside the block points to that block's own copy. The nightly memory scale gate
uses it to build a 100-person town from `social-cafe`.

```sh
uv run --locked python tools/worldgen/tile.py --source worlds/social-cafe --people 100 --id town-100 \
    --out /tmp/town-100 --unique name --drop settlement
```

- `--unique name` adds ` <b>` to each person's `name:` in blocks 2 and later, so no two people share a name.
- `--drop settlement` leaves out the café's single station hall, because people in other blocks cannot reach it.

The tiler does not keep a list of which fields are references. It reads them from the generated schemas in
`docs/reference/schema/`. It refuses, by name, any pack it cannot copy faithfully: organizations, a decision
list, a section that has no schema, a configure file that contains a reference, or a reference to a key that is
not defined.

The design and its rules are in
[`pr-s28g-scale-gates.md`](../../.structured-coding/plans/mvp0/pr-s28g-scale-gates.md) §5.2.
