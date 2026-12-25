"""Study 1 (Mastroianni et al. 2021): mean 13.97, SD 11.51, median 10.00 min. Fit gamma (moments) and lognormal (median+mean); print quantiles."""
import math
mean, sd, med = 13.97, 11.51, 10.0
k = (mean / sd) ** 2; th = sd * sd / mean
def gcdf(x, k, th, n=200000):
    # regularized lower gamma by series
    x = x / th; s = 0.0; term = 1.0 / k; s = term; i = 1
    while term > 1e-15 * s and i < 10000:
        term *= x / (k + i); s += term; i += 1
    return math.exp(-x + k * math.log(x) - math.lgamma(k)) * s
def q(p, f):
    lo, hi = 0.0, 1000.0
    for _ in range(200):
        m = (lo + hi) / 2
        lo, hi = (m, hi) if f(m) < p else (lo, m)
    return lo
mu = math.log(med); sig = math.sqrt(2 * math.log(mean / med))
ln_q = lambda z: math.exp(mu + z * sig)
print(f"gamma k={k:.3f} theta={th:.3f} median={q(0.5, lambda x: gcdf(x,k,th)):.2f} p95={q(0.95, lambda x: gcdf(x,k,th)):.1f} p99={q(0.99, lambda x: gcdf(x,k,th)):.1f}")
print(f"lognormal mu={mu:.3f} sigma={sig:.3f} sd={mean*math.sqrt(math.exp(sig*sig)-1):.2f} p95={ln_q(1.6449):.1f} p99={ln_q(2.3263):.1f}")
