# PR ON-c1b — The plain drawing's ground ends at the far field's reach

**Lifecycle:** `DESIGN FROZEN 2026-11-29 (operator ruling on Q-OC-6, relayed by the coordinator: "远景 可以缩")`.
A bounded follow-up of ON-c1 (#619), separate from it so #619 merges on its own.
**Parent:** [`pr-01c-setting-far-fields.md`](pr-01c-setting-far-fields.md) §4.5, finding F-OC1-1 and the ruling recorded
in its §5 C5. **Branch:** `onboarding/pr-on-c1b-plain-ground`. **Base:** `origin/main @ 07aa2306`.

## 1. Requirement

ON-c1's review stills showed that in 3D a plain-drawn world (one the client has no depiction for: the guide's Corner
Shop, `bodies-yard`) hides the far field's water. The operator ruled: cut the plain drawing's 400 m ground back to the
setting's reach, so the bay and the lake show in 3D, and accepted that `bodies-yard`'s picture changes.

## 2. Audit

| Fact | Where |
| --- | --- |
| The plain depiction lays a 400 m square of flat ground (`GROUND_SIZE`) 0.02 m below the floors, with a collider | `clients/3d-spike/scripts/depictions/plain_depiction.gd` `build` |
| The far-field view already draws a near-ground disc of radius `boundary.reach_m` at `GROUND_Y` (−0.14 m) with a collider, then the foreground falling from the reach outward, and the water from `shore_m` | `clients/3d-spike/scripts/slice/far_field_view.gd` `_near_ground`, `_build_foreground` |
| `boundary.reach_m` contains every reachable point and every near construction; every far-field element lies beyond it | `docs/MODULE_SPEC.md` §6.1.1 |
| So the square, 200 m from the origin at its edges and 283 m at its corners, stands over the foreground and the water between `reach_m` and 200–283 m, at the datum: water below the datum within that band is hidden, and beyond it is seen only past the square's edge as a sliver. Lake Cuyamaca (shore 81 m, 1 m below) disappears; San Diego Bay (shore 1 km, 18 m below) is a line | ON-c1 stills, `visual/evidence-20261129/on-c1/` |
| No other code reads `GROUND_SIZE` | `git grep` |

## 3. Change

The plain ground becomes a disc of radius `boundary.reach_m` of the world's far field, at the same height (0.02 m
below the floors), the same paint, with a collider covering it. Inside the reach nothing changes: everything reachable
stands on the same ground at the same height. Past the reach the far field's own foreground and water show, as they do
around a depicted world. Nothing else changes: the protected eye, the shot set, the far-field file and the depictions.

Not chosen: removing the plain ground and walking on the far field's near disc, which stands 0.12 m lower and would
move every plain-drawn body and floor relation; a square of side 2 × `reach_m`, whose corners would still cover water
on the diagonals.

## 4. Commits

### C1 — The disc, the ledger, the stills

- [x] Implementation (commit `1368b9bd`): `plain_depiction.gd` `build` draws the disc (`_plain_ground`: a
      96-segment fan of radius `reach_m`, wound like the far-field view's near disc, same paint, a box collider of
      2 × `reach_m`); `GROUND_SIZE` removed.
- [x] Validation (local macOS, slot, script `_scratch/on-c1/ground.sh`):
  - **PASS** `client_far_field -- --ignored`, 12/12 in 712 s, on #619 (`214a45a6`) plus this patch applied
    (`git apply`, scratch tree `_scratch/on-c1b-merge`) — the 9 existing cases and #619's 3 (log
    `logs/ground-godot.log`). This branch alone (on main) was not run in Godot: main has no `--farfield-shots=plain`
    and no Corner Shop far field; the patch is the same file change.
  - Stills: before (#619's tree) and after (#619 + patch), all six runs exit 0; 15 side-by-side sheets on the
    progress page (`visual/evidence-20261129/on-c1b/`). Lake Cuyamaca now shows south; San Diego Bay shows as the
    band its geometry allows from a 1.66 m eye (1 km away, 18 m below); from above, the far field's foreground
    reaches the massing ring around `bodies-yard` and the Corner Shop.
  - CI `fast`: see the PR.
- Frozen validation list:
  - `client_far_field` Godot cases (local, macOS, slot): every case unchanged, in particular
    `a_world_without_a_depiction_is_refused_by_name`;
  - before/after stills with `--farfield-shots=plain --sun=fixed`: `bodies-yard` (on this branch, and on its base),
    and the Corner Shop with `coast` and `lake-hills` (this change on top of #619 in a scratch merge, against #619);
  - CI `fast` (gdparse).
- [x] Review: the disc's radius is the far field's `reach_m`; nothing walkable lies outside it by the far-field
      contract; no other depiction is touched.

## 5. Acceptance

- **AC-OC1b-1** In 3D, plain-drawn, the coast's bay and the lake-hills' lake are visible beyond the reach (stills).
- **AC-OC1b-2** The existing far-field checks pass unchanged.
- **AC-OC1b-3** The operator sees before/after stills for `bodies-yard` and the Corner Shop on the progress page.

## 6. Evidence ledger

Filled during implementation.
