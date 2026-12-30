# systems

**This folder holds the System Packs: the rules of MineWorld's worlds.** Each pack owns one area of
life, such as where people are, conversation, money, jobs, food or sleep. A world is mostly the list
of packs it installs. Install a pack and the world can do something new; remove it and that ability
disappears, with no edit anywhere else.

## How it fits

The [kernel](../kernel/README.md) underneath knows nothing about any of these areas. A World Pack
(for example [`worlds/market-town`](../worlds/market-town/README.md)) names the packs it uses, and
[`worldpack`](../worldpack/README.md) installs them. Clients and controllers never apply a rule
themselves. They ask, and the owning pack decides.

## One example: buying a croissant

Vera asks to `buy` a croissant in the café. Five packs take part, and each one changes only its own
state:

- `presence` knows Vera is in the café, so the offer is available to her.
- `economy` checks the shop and her money, moves the money, and records the sale.
- `inventory` records that the croissant is now hers. It is the only pack that writes what people hold.
- `consumption` later offers her `eat`.
- `needs` hears that she ate it, and her hunger eases by the croissant's food energy (in kcal).

Remove `economy` from the world and `buy` disappears, while everything else keeps working. This is
how Social Café becomes Market Town: same people and places, more packs.

## What is here

| Area | Packs |
| --- | --- |
| Being somewhere | `presence`, `movement`, `bodies` (walls, furniture, pushing), `posture` (sitting) |
| People | `naming`, `persona`, `appearance`, `attributes`, `schedule`, `needs`, `sleep`, `home` (where each person lives), `motivation` (wanting company or solitude, and urges on one scale), `recollection` (what each person perceived, and when) |
| Social life | `conversation`, `relationships`, `group-activity`, `notices`, `messages` (letters to a home mailbox), `governance` (rules put to a vote), `archive` (records anybody can look up where they are kept) |
| Things and money | `item`, `inventory`, `item-transfer`, `economy`, `employment`, `consumption`, `price-survey` |
| The world around | `calendar`, `weather`, `happenings` (market days, festivals) |

Each folder's README says what its pack owns and what it offers. [`installed/`](installed/README.md)
is the one list of packs this build provides. One more pack, `fishing`, lives in its own repository
and is installed by the same list. That shows a pack does not have to live here.

## The rules every pack follows

1. It writes only its own state. To affect another area, it emits an event and the owner decides.
2. It depends only on packs it declares. A world missing one is refused by name.
3. It knows nothing about renderers, networks or language-model providers.
4. Removing it removes its actions and its state, and nothing else.

## Read next

- To read a pack's code, start with `presence`, `movement` and `conversation`, the worked examples the
  others copy: `src/lib.rs` first, `src/system.rs` last.
- To write or install a pack: [`docs/MODULE_SPEC.md`](../docs/MODULE_SPEC.md) §3 (what a pack declares,
  installing it, packs from other repositories) and §4.2 (a pack's section of a world's Interaction List).
- For the spatial and interaction rules a pack must declare: [`docs/ENGINEERING_RULES.md`](../docs/ENGINEERING_RULES.md) §§4–9.
- For how presence turns each pack's offers into what a player may attempt:
  [`presence/src/interaction.rs`](presence/src/interaction.rs).
