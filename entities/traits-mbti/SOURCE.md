# traits-mbti — sources

Specification: `.structured-coding/plans/research-use/pr-mt1-traits-social.md` D-MT1-1, D-MT1-2, C5, N2, N3.

## Status: `verify` (AC-MT1-5)

The MBTI Manual (Myers, McCaulley, Quenk & Hammer 1998, 3rd ed., CPP) is a paid, print-only publication. It was
not available to the MT-1 implementation session, so its type-distribution table for the 1996 US national
representative sample was **not read** and no page is pinned. The shares below are the widely reproduced
figures for that sample (the red team of #849 found them matching the CAPT reproductions). Every distribution
carries a `verify` mark, and the source `status: verify`; a reference world must not use these profiles until
the table is read and its page written here.

| Axis | + pole share used | Note |
| --- | --- | --- |
| E–I | E 49.3 % | |
| S–N | N 26.7 % | |
| T–F | F 75.5 % (women), 43.5 % (men); 59.8 % pooled | pooled used by `us-adults-mbti-pooled` |
| J–P | P 45.9 % | |

Bess & Harvey 2002 (*J Pers Assess* 78(1):176–186: MBTI preference scores are unimodal) motivates continuous
scores; not re-read for MT-1.

## Generator (`scripts/traits_mbti_means.py`)

`mean = σ · Φ⁻¹(share)` with the authored σ = 0.400, `p5/p95 = mean ∓ z₀.₉₅ σ`, written at scale 3. The generator
lives at the repository root's `scripts/`, not in this pack: an Entity Pack may hold only the directories the pack
loader knows (`ARC-121` item 1), so a `tools/` directory here refused every world that required the pack. Output of
`python3 scripts/traits_mbti_means.py` (2026-12-14; unchanged when re-run from its new place, 2026-12-22):

```text
ei (E)           share 0.493  mean -0.007  p5 -0.665  p95 +0.651
sn (N)           share 0.267  mean -0.249  p5 -0.907  p95 +0.409
tf (F) female    share 0.755  mean +0.276  p5 -0.382  p95 +0.934
tf (F) male      share 0.435  mean -0.065  p5 -0.723  p95 +0.592
tf (F) pooled    share 0.598  mean +0.099  p5 -0.559  p95 +0.757
jp (P)           share 0.459  mean -0.041  p5 -0.699  p95 +0.617
```

The design's illustrative T–F male row (−0.066, −0.724, +0.592) differed by one thousandth from the generator;
the profile uses the generator's figures.

## Sampler behaviour relied on (C5, audited)

- `normal` is resolved by stratified quantiles (`authoring/attributes/src/sample/resolve.rs`, `numeric_group`),
  so each stratum's share of positive scores is within one person of its target.
- A draw beyond the declaration's `min`/`max` is clamped (`sample/values.rs`, `numeric_value`, `clamp_to`).
- A member whose `given:` parent has no value is skipped for that attribute (`sample/resolve.rs`, `sample`), so a
  `by:` fallback row cannot stand in for an unsampled sex: hence the second, pooled profile (N3).
