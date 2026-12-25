# mineworld-default

**The default look of MineWorld's worlds**: a calm, ordinary, warm town you can walk through. It is
one style made of two **Presentation Packs**, one for each reference client:

| Pack | Look | Used by |
| --- | --- | --- |
| [`2D/`](2D/) | clean illustrated isometric | the [2D client](../../clients/2d/README.md) |
| [`3D/`](3D/) | grounded semi-realistic, cozy | the [3D client](../../clients/3d-spike/README.md) |

## How it fits

A Presentation Pack decides only how a world *looks*: sprites and models, how each place and person
is drawn, the distant view (the far field), and the wording on screen in English and Chinese. It
never decides what is allowed. A `talk` is the same request whether the player clicked a sprite in 2D
or walked up to someone in 3D, and the server answers it the same way. Swap the pack and the world
looks different but behaves identically. `presentation/mineworld-greybox` is a plain 3D alternative.

There are two packs rather than one because one style manifest cannot honestly describe both: the 3D
art uses realistic human proportions, the 2D art is stylized.

## One example

Alice's person file in a World Pack says only that her look is `alice-moreau`. The 2D pack binds that
key to her sprite (`2D/assets/asset_bindings.yaml`); the 3D pack binds it to her character model
(`3D/characters/cast.yaml`). Neither the world
nor the server knows what either file is.

## Read next

- [`2D/ART_DIRECTION.md`](2D/ART_DIRECTION.md) and [`3D/ART_DIRECTION.md`](3D/ART_DIRECTION.md): each
  pack's style.
- [`clients/2d/PRESENTATION.md`](../../clients/2d/PRESENTATION.md) and
  [`clients/3d-spike/PRESENTATION.md`](../../clients/3d-spike/PRESENTATION.md): exactly which files a
  pack contains and how each client reads them.
- [`docs/ART_DIRECTION.md`](../../docs/ART_DIRECTION.md): the default look, and how any style is defined.
- [`LICENSES/`](LICENSES/) and [`NOTICE`](../../NOTICE): where each asset came from.
- [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `ARC-3`: why there are two packs.
