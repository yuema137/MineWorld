## ARC-93 — A character is data: one manifest per character, authored at true stature

**Date** 2026-10-14 (decided), 2026-10-20 (in use, #306) · **Written down** 2026-12-28 (#705), from the documents cited here; the id was assigned then and its record was never written · **Status** accepted; built in part (Consequences) · **Approved by** the operator's freeze of step-26, 2026-10-14; no ruling of the operator names the manifest by itself · **Relates to** `ARC-91`, `ARC-92`, `ARC-94`, `DEP-141` · **Design** [`step-26-cast.md`](../../.structured-coding/plans/mvp0/step-26-cast.md) §§4.5, 15; [`pr-s26c1-cast-client.md`](../../.structured-coding/plans/mvp0/pr-s26c1-cast-client.md) §§1–3

**Problem.** The 3D client held what it knew of its one detailed character in code: an enum (`Human.Body`) and constants for its scene, posture, grip and gaze. Every further character would have needed more code.

**Choice.**

1. A character is one file, `character.yaml`, written by the pipeline and checked by the gates. The client builds the body from it and holds nothing per person.
2. A body is authored at its true stature and drawn at instance scale 1. A request for another height is a defect to report, not a reason to stretch the body.
3. The file lives in the Presentation Pack, `characters/cast/<id>/character.yaml` (S26-c1, D-1), so that a second 3D client reads the same one. Its fields are specified in [`PRESENTATION.md`](../../clients/3d-spike/PRESENTATION.md) §2.1.

**Options considered.** The plan names no rejected alternative for the manifest itself. For its place, S26-c1 rejected the client's own index: the index says which bodies this client has imported, the manifest how the pack draws a character.

**Consequences.** `Human.build_character` builds every cast body from its manifest, and `scripts/check_cast.py` checks the manifest. **Not built:** the plan also removes `Human.Body` and moves the protagonist's constants into a manifest of her own. S26-c1 left that out (§1), and the enum and her constants are still in `human.gd`.

**Revisit** when the protagonist gets a manifest, or when a character needs a field that only one client can read.
