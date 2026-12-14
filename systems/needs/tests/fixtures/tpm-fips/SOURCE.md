# FIPS reference curves for the three-process tiredness model (PS-1)

These CSV files are **program output (data)**, produced once, offline, by FIPS acting as an oracle. They are read by
`systems/needs/src/three_process.rs` tests T-1 (`matches_fips_reference`) and T-2 (`recovery_breakpoint`), and by the
needs integration tests in `systems/consumption/tests/needs_sleepiness.rs` (T-3, crossing minutes). Design:
`.structured-coding/plans/research-use/pr-ps1-sleep-pressure.md` D-PS1-1 "Provenance"; decision record DEP (FIPS as an
offline oracle).

## Provenance

1. MineWorld's integer implementation (`three_process.rs`) is written from the equations of the primary papers
   (below). **No FIPS code is ported, translated or linked.**
2. FIPS — M. D. Wilson, L. Strickland & T. Ballard (2020), "FIPS: An R Package for Biomathematical Modelling of Human
   Fatigue Related Impairment", *Journal of Open Source Software* 5(51):2340; licence AGPL-3 — is used only to produce
   these files.
3. The files are regenerable by anyone with FIPS: `Rscript generate.R <out-dir>` (`generate.R` here is MineWorld's own
   script; it only calls FIPS's public functions and one internal sleep function, `FIPS:::TPM_Spfun`).
4. FIPS is never a build, test-time or runtime dependency; CI reads only these CSV files.

| Item | Value |
| --- | --- |
| FIPS | 0.2.1, `https://github.com/humanfactors/FIPS`, commit `040e6f3f73a659c93223551576a7157f26198fcb` (2023-08-07) |
| R | 4.6.2 (2026-10-29), Homebrew bottle `r--4.6.2.arm64_tahoe`; FIPS's dependencies from CRAN (cloud.r-project.org) on 2026-12-13 |
| Machine | Apple silicon (arm64), macOS (Darwin 25.2.0) |
| Date | 2026-12-13 (UTC 21:01) |
| Model call | `FIPS_simulate(parse_sleeptimes(…, roundvalue = 1, …), modeltype = "TPM", pvec = TPM_make_pvec())` |
| Parameters | `TPM_make_pvec()` defaults: la 2.4, ha 14.3, d −0.0353, g = ln((14.3 − 14)/(14.3 − 7.96))/8 = −0.381356, bl 12.2, Cm 0, Ca 2.5, p 16.8, Um −0.5, Ua 0.5, Wc −5.72, Wd −1.51, S0 7.96, KSS intercept 10.6, slope −0.6 |

## Files

| File | Schedule | Rows |
| --- | --- | --- |
| `continuous-wake-72h.csv` | awake from 07:00 day 0 at S0 = 7.96 for 72 h (FIPS needs one sleep after; it is not sampled) | every 15 min |
| `nights-then-wake.csv` | awake from 07:00 day 0 at S0; asleep 23:00–07:00 for 7 nights; awake from day 7 07:00 for 48 h | every 15 min |
| `crossings-after-day-8-wake.csv` | the second schedule after the day-7 07:00 waking, 1-minute resolution: the first minute (after the first 2 h, past sleep inertia) at which 10·KSS rounded half up reaches 55, 65, 75, 85, 95; row `-1` is T at that waking | 6 |
| `recovery-804-to-150.csv` | asleep from T = 804: the first minute at which T ≤ 150, by `TPM_Spfun`, 1-minute resolution; T at 60 and 600 min | 1 |

Columns of the curves: `minute` since the series start; `awake` 1/0; `status_minutes` in the current state (FIPS's
`status_duration`); `s c u w` the processes; `tiredness` = 1 000·(ha − s)/(ha − la); `kss` = 10.6 − 0.6·(s + c + u + w)
(FIPS's KSS vector, which includes W).

## Where each parameter is from

The equations (S awake and asleep with the break point, C, U, W, the KSS transformation) are those of Folkard &
Åkerstedt (1992), Åkerstedt & Folkard (1995, 1997) and Åkerstedt, Folkard & Portin (2004), as cited in `three_process.rs`.
The parameter values were checked on 2026-12-13 against the open-access primary text of M. Ingre et al. (2014),
"Validating and Extending the Three Process Model of Alertness in Airline Operations", *PLoS ONE* 9(10):e108679
(PMC4203690), Methods, "The model equations", eqs. 1.1–1.9, which states every default and attributes the main ones to
Åkerstedt & Folkard (1990) and their publication to Åkerstedt et al. (2004, 2007):

| Parameter | Value | Ingre et al. 2014 |
| --- | --- | --- |
| la, ha, d | 2.4, 14.3, −0.0353 | eq. 1.1 |
| g | ≈ −0.3813 (FIPS: ln(0.3/6.34)/8 = −0.381356) | eqs. 1.2–1.5 |
| bl | 12.2 | eqs. 1.3–1.5 ("brake", Åkerstedt et al. 2008) |
| Wc, Wd | −5.72, −1.51 | eq. 1.6 |
| Cm, Ca, p | 0, 2.5, 16.8 h | eq. 1.7 |
| Um, Ua | −0.5, 0.5 (12 h period, phase p + 3) | eq. 1.8 |
| KSS a, b | 10.6, −0.6 | eq. 1.9 |

No value differs between that text and FIPS. The page-level location in Åkerstedt, Folkard & Portin (2004) itself was
not checked (the paper is not open access): recorded as a limitation in the PR ledger (§6 F-PS1-1).
