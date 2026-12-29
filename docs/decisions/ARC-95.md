## ARC-95 — `ARC-22` amended: the default cast's range follows each person's brief, gated by the operator at casting

**Date** 2026-10-14 (ruled); item 3 and item 4, 2026-10-15 · **Written down** 2026-12-28 (#705), from the documents cited here; the id was assigned then and its record was never written · **Status** accepted; in use since #233 (2026-10-19) · **Approved by** the operator: Q-S26-7 (2026-10-14, relayed by the coordinator session) and F-CAST-5 (2026-10-15, directly in the primary session) · **Relates to** `ARC-22` (amended), `ARC-94`, `ARC-123`, `DEP-68` · **Design** [`step-26-cast.md`](../../.structured-coding/plans/mvp0/step-26-cast.md) §§6.1, 7.2, 7.4a, 15, 16.1

**Problem.** `ARC-22` kept the default cast's skin and hair inside the range that one shared albedo can carry, and left any widening to the operator. Characters generated one by one each have their own texture, so that limit no longer applies to them (F-S26-9).

**Choice.**

1. The range is widened. Each person's skin, hair and features are chosen in that person's brief, from their biography, and never inferred mechanically from a surname. What the biography does not fix, a seeded sampler assigns from the population profile, and the brief records which attributes came from which (step-26 §7.4a item 5, 2026-10-15).
2. The operator reviews every brief at the casting gate, with its 2 to 4 generated reference images, before any mesh is generated.
3. Features are diverse in the way of the real world's distributions, in one art style, precision and method (the operator, 2026-10-15; step-26 §7.4a, which governs where it is stricter than §7.2). The population profile's authored casting conventions, for example its skin tones, cite this record and are never presented as data.
4. Gate G-4 checks a brief's stature against the profile's band for that sex and age, mean ± 2 SD. The fixed windows of step-26 §7.2 remain the default only where no profile is named (F-CAST-5).

**Options considered.** Keeping `ARC-22`'s range for every character, whose reason was the one shared albedo. The plan names no other.

**Consequences.** The casting verdicts of 2026-10-15 are recorded in `characters/cast/PICKS.yaml` of the default 3D pack. `ARC-22` still holds for bodies that are tinted from the one shared albedo.

**Revisit** when a cast is drawn without a casting gate.
