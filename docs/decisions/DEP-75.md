## DEP-75 — The wardrobe's runtime is Godot's own: one skeleton, parts bound by bone name, no addon

**Date** 2026-10-15 (decided) · **Written down** 2026-12-28 (#705), from the documents cited here; the id was assigned then and its record was never written · **Status** chosen with the step plan; **not built** · **Approved by** the operator's approval of step-32, 2026-10-15; none of the operator's rulings on it (§20.1) names the runtime by itself · **Relates to** `DEP-72`, `DEP-73`, `DEP-74`, `ARC-138`, `ARC-140`, [`REUSE_POLICY.md`](../REUSE_POLICY.md) §§11–12 · **Design** [`step-32-wardrobe.md`](../../.structured-coding/plans/mvp0/step-32-wardrobe.md) §§4.1, 4.5, 5.1 (P-6), 19.1

**Problem.** A dressed person is a body and several garments that move together, and a garment must be changeable while the client runs.

**Options considered** (step-32 §4.1).

| Option | Verdict |
| --- | --- |
| Godot alone (engine, MIT): one `Skeleton3D`, one skinned `MeshInstance3D` per part, binds resolved by bone name | **Chosen**: prototype P-6 changed a garment at run time |
| Modular-character addons for Godot | None adopted: unmaintained since 2020, a paid beta, or static meshes only |
| `RetargetModifier3D` | Not needed: every garment is on the same skeleton |
| `SpringBoneSimulator3D` | Deferred: the later route for loose hair and hems |

**Choice.** The first row, with garments fitted to the body when they are loaded.

**Limitation accepted.** Every part must have the same joint names and rest poses. Godot renames `mixamorig:` to `mixamorig_` at import, so every lookup uses the imported names.

**Consequences.** S32-c was to build it. `ARC-138` rejected the character route it was for, as built, on 2026-10-19, and says that S32-c waits. No client code uses it today. The pilot S32-p did commit a prototype, `tools/character_pipeline/godot/wardrobe/fit_at_load.gd`, and it differs from the choice above: it fits a garment at load, and each part reuses the body's own `Skin`, so no bone name is resolved at all (D-p-2 in [`pr-s32p-wardrobe-pilot.md`](../../.structured-coding/plans/mvp0/pr-s32p-wardrobe-pilot.md)). Whoever builds S32-c should choose between the two on purpose.

**Revisit** when `ARC-138` has a new verdict.
