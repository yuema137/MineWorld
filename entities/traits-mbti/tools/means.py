"""Means and 5th/95th percentiles of the MBTI axes in populations/ (pr-mt1-traits-social.md D-MT1-2).

Each axis is a normal with an authored sigma of 0.400, placed so that the share of positive draws equals the
cited share of the + pole: mean = sigma * PhiInv(share). p5 and p95 = mean -/+ 1.6449 sigma (the sampler's
`normal { mean, p5, p95 }` form). Written at the declarations' scale, 3 decimals.

Run: python3 entities/traits-mbti/tools/means.py
"""

from statistics import NormalDist

SIGMA = 0.400
Z95 = NormalDist().inv_cdf(0.95)

# Share of the + pole (E, N, F, P), MBTI Manual 3rd ed. (1998), US national representative sample; `verify`
# until the table is read with its page (SOURCE.md).
SHARES = {
    "ei (E)": 0.493,
    "sn (N)": 0.267,
    "tf (F) female": 0.755,
    "tf (F) male": 0.435,
    "tf (F) pooled": 0.598,
    "jp (P)": 0.459,
}

for axis, share in SHARES.items():
    mean = SIGMA * NormalDist().inv_cdf(share)
    print(f"{axis:16} share {share:.3f}  mean {mean:+.3f}  p5 {mean - Z95 * SIGMA:+.3f}  p95 {mean + Z95 * SIGMA:+.3f}")
