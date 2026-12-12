# Social Café

**A small town around a café, where people walk, sit, talk and get to know each other.** It is
MineWorld's base world. The 3D client opens it by default, and
[Market Town](../market-town/README.md) is this same town plus more packs.

## What is in it

- **Places:** the café, a street every other place opens onto, apartments, a park, a convenience store
  (drawn in 3D as The Flower Room), an office, and a station with a ticket office and a platform.
- **People:** twelve, from Alice behind the counter and Bob at it to two visitors. Each has a name and
  a daily routine. Everyone except Otto is a *seat*: a person that a player, an agent or a rule
  controller can drive. Ten live at The Flats and the visitor lodges there; the wanderer has no home
  here.
- **Things:** a box and a ball in the café, and another pair on the pavement outside. People can kick
  and throw them, and walls, furniture and other people stop anyone walking through them.

It is content, not code. No rule is written here. What happens comes from the System Packs listed in
[`world.yaml`](world.yaml): `presence`, `movement`, `conversation`, `group-activity`, `relationships`,
`naming`, `schedule`, `bodies`, `persona`, `appearance`, `calendar`, `posture` and `home`. There is no money and
no shop till; those packs make it Market Town.

## One example: run it, then read Alice's day

```sh
mineworld run worlds/social-cafe --headless --seed 7 --days 3 --save cafe-save
mineworld biography worlds/social-cafe --save cafe-save --person alice
```

The first command runs three days with every seat driven by seeded rules and no graphics. The second
reads Alice's life out of the saved log: who she met, when, and where:

```text
t29700      day 1    08:15:00  #681      group-activity-started   at cafe       with grace "Grace Liu"
t29700      day 1    08:15:00  #682      became-acquainted        at cafe       with grace "Grace Liu"
```

To walk around in it, run `./mineworld-slice --world` (3D) or `./mineworld-2d --world worlds/social-cafe`
(2D) from the repository root.

## Worth knowing

- The café is laid out to the 3D client's own geometry, so standing at the drawn counter puts you
  within talking range of Alice.
- Every part of a person's day lasts at least four hours, and none starts between 00:00 and 05:00;
  [`people/alice.yaml`](people/alice.yaml) explains why.

## Read next

- [`docs/MODULE_SPEC.md`](../../docs/MODULE_SPEC.md) §4: what a World Pack may say.
- [`docs/reference/`](../../docs/reference/README.md): every field these files use.
- [The guide](../../docs/guide/README.md): build a world like this yourself.
