# asset_generation

**A tool that drafts 2D art for MineWorld's default look**: buildings, props and character sprites.
It sends a written prompt together with the project's own style reference images to an image
model, and saves each result as a *candidate*, with a record of how it was made.

## How it fits

It is production tooling, run by hand on an operator's machine. Nothing in a running world uses it:
the server, the clients, the kernel and the System Packs never import it, and no contract mentions
it. A candidate becomes part of a Presentation Pack such as
[`presentation/mineworld-default`](../../presentation/mineworld-default/README.md) only after a
person reviews and accepts it. The tool never marks anything as accepted.

## One example

A recipe file lists what to draw as reviewable data. A dry run shows what it would generate, at no
cost:

```bash
python -m mineworld_gen.batch recipes/2d_default.yaml \
  --out ../../presentation/mineworld-default/2D/candidates --dry-run
```

Without `--dry-run` each image is a paid call, roughly US$0.08 at 1024 × 1024. Every output gets a
provenance sidecar recording the model, the prompt, the references and the cost.

## Read next

- [`GENERATION.md`](GENERATION.md): install, credentials, the backend and why it is an API, the
  interface, normalization, costs and the spending rule.
- [`docs/DECISIONS.md`](../../docs/DECISIONS.md) `ARC-9`: how generated output becomes an asset.
- [`docs/REUSE_POLICY.md`](../../docs/REUSE_POLICY.md) §6: why this stays outside the runtime.
