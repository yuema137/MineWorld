"""Front and top view of two seated neighbours, before and after; what is inside the other body is red. Grey bodies from the measured meshes."""
import json, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from mwcast import contact
import p2
PX = 420            # pixels per metre
def samples(n=7): return np.array([(i / n, j / n) for i in range(n + 1) for j in range(n + 1 - i)])
UV = samples()
def view(parts, top):
    w, h = int(1.75 * PX), int((1.05 if top else 1.6) * PX); depth = np.full(w * h, -9.0); img = np.full((w * h, 3), 246.0)
    for F, P, col, red in parts:
        T = P[F]; n = np.cross(T[:, 1] - T[:, 0], T[:, 2] - T[:, 0]); n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]
        light = n @ (np.array([.35, .8, .5]) / np.linalg.norm([.35, .8, .5])); shade = np.clip(.62 + .38 * light, .3, 1)
        longest = np.linalg.norm(T - np.roll(T, 1, axis=1), axis=2).max(1) * PX; T0, F0, shade0 = T, F, shade
        jobs = [(uv, sel) for lo, hi, n_ in ((0, 6, 7), (6, 20, 22), (20, 1e9, 70)) for sel in [np.flatnonzero((longest >= lo) & (longest < hi))] if len(sel) for uv in samples(n_)]
        for (u, v), sel in jobs:
            T, F, shade = T0[sel], F0[sel], shade0[sel]
            p = T[:, 0] * (1 - u - v) + T[:, 1] * u + T[:, 2] * v
            x = ((p[:, 0] + .575) * PX).astype(int); y = ((p[:, 2] + .4) * PX if top else h - 1 - (p[:, 1] + .03) * PX).astype(int); z = p[:, 1] if top else p[:, 2]
            ok = (x >= 0) & (x < w) & (y >= 0) & (y < h); k = (y * w + x)[ok]; o = np.argsort(z[ok]); k = k[o]; zz = z[ok][o]
            c = np.where(red[F].any(1)[:, None], np.array([215., 40., 35.]), np.array(col, float)) * shade[:, None]; c = c[ok][o]
            better = zz > depth[k]; depth[k[better]] = zz[better]; img[k[better]] = c[better]      # sorted: the nearest is written last
    return Image.fromarray(np.clip(img.reshape(h, w, 3), 0, 255).astype(np.uint8))
def inside(Fa, A, Fb, B):
    r = np.zeros(len(A), bool); lo, hi = B.min(0) - .01, B.max(0) + .01; q = np.flatnonzero(((A > lo) & (A < hi)).all(1))
    if len(q): r[q[contact.inside(contact.TriMesh(B, Fb), A[q], confirm_sign=True).indices]] = True
    return r
def sheet(rows, path):
    f = ImageFont.load_default(21); out = []
    for a, b, txt in rows:
        A, B = p2.B(a), p2.B(b); cells = []
        for v, name in (("game", "today"), ("thigh", "after")):
            pa, pb = p2.P(A, v), p2.P(B, v) + p2.G(600); ra, rb = inside(A["F"], pa, B["F"], pb), inside(B["F"], pb, A["F"], pa)
            parts = [(A["F"], pa, (168, 182, 200), ra), (B["F"], pb, (206, 190, 160), rb)]
            fr, tp = view(parts, False), view(parts, True); im = Image.new("RGB", (fr.width, fr.height + tp.height + 34), "white"); im.paste(fr, (0, 34)); im.paste(tp, (0, 34 + fr.height)); ImageDraw.Draw(im).text((8, 6), f"{txt}: {name}", fill=(20, 20, 20), font=f); cells.append(im)
        out.append(cells)
    W = sum(c.width for r in out for c in r) + 10 * (2 * len(out) - 1); S = Image.new("RGB", (W, out[0][0].height), "white"); x = 0
    for r in out:
        for c in r: S.paste(c, (x, 0)); x += c.width + 10
    S.save(path)
def overview(pairs, path, per=4):
    f = ImageFont.load_default(20); cells = []
    for a, b in pairs:
        A, B = p2.B(a), p2.B(b); im = None
        for r, v in enumerate(("game", "thigh")):
            pa, pb = p2.P(A, v), p2.P(B, v) + p2.G(600); g = view([(A["F"], pa, (168, 182, 200), inside(A["F"], pa, B["F"], pb)), (B["F"], pb, (206, 190, 160), inside(B["F"], pb, A["F"], pa))], False)
            g = g.crop((0, 0, g.width, int(1.12 * PX))); im = im or Image.new("RGB", (g.width, 2 * (g.height + 30)), "white"); im.paste(g, (0, r * (g.height + 30) + 30))
            ImageDraw.Draw(im).text((8, r * (g.height + 30) + 4), f"{a.split('-')[0].title()} and {b.split('-')[0].title()}, {'today' if not r else 'after'}", fill=(20, 20, 20), font=f)
        cells.append(im); print(a, b, flush=True)
    w, h = cells[0].size; rows = -(-len(cells) // per); S = Image.new("RGB", (per * (w + 12), rows * (h + 26)), "white")
    for i, c in enumerate(cells): S.paste(c, ((i % per) * (w + 12), (i // per) * (h + 26)))
    S.save(path)
if __name__ == "__main__" and sys.argv[1] == "all": overview([tuple(x.split(":")) for x in sys.argv[3:]], sys.argv[2])
elif __name__ == "__main__":
    sheet([tuple(r.split(":")) for r in sys.argv[2:]], sys.argv[1])
