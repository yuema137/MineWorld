"""Validation support (PIPELINE.md §15.3, Validation): draw a height grid over `ortho_neck.py`'s renders
(every 5 mm, labelled every 10 mm, glTF millimetres), the estimator's tragion and cervicale heights (red,
dashed) and, once read, the mesh's own tragion and C7 (green), so the readings in `neck_landmarks.json` can
be checked.

    python3 neck_grid.py <render_dir> <body> <tragion_est_m> <cervicale_est_m> \
        [<tragion_read_mm> <c7_read_mm>]

Pillow only. Writes `<render_dir>/<body>_<side|back>_grid.png`.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw


def row(y_m: float, mapping: dict[str, float]) -> float:
    return (0.5 - (y_m - mapping["centre_height_m"]) / mapping["span_m"]) * mapping["res"]


def draw(render_dir: Path, body: str, estimates: dict[str, float], reads: dict[str, float]) -> None:
    mapping = json.loads((render_dir / f"{body}_mapping.json").read_text())
    res, span, cy = int(mapping["res"]), mapping["span_m"], mapping["centre_height_m"]
    for view in ("side", "back"):
        image = Image.open(render_dir / f"{body}_{view}.png").convert("RGB")
        d = ImageDraw.Draw(image)
        mm = int((cy - span / 2) * 1000) // 5 * 5
        while mm <= (cy + span / 2) * 1000:
            v = row(mm / 1000, mapping)
            d.line([(0, v), (res if mm % 10 == 0 else 60, v)], fill=(0, 90, 200), width=1)
            if mm % 10 == 0:
                d.text((4, v - 12), f"{mm}", fill=(0, 60, 160))
            mm += 5
        for label, y in estimates.items():
            v = row(y, mapping)
            for x in range(0, res, 16):
                d.line([(x, v), (x + 8, v)], fill=(220, 30, 30), width=2)
            d.text((res - 220, v - 14), f"{label} {y * 1000:.0f}", fill=(200, 0, 0))
        for label, y_mm in reads.items():
            v = row(y_mm / 1000, mapping)
            d.line([(0, v), (res, v)], fill=(0, 160, 0), width=3)
            d.text((res - 420, v + 4), f"mesh {label} {y_mm:.0f} (read)", fill=(0, 120, 0))
        image.save(render_dir / f"{body}_{view}_grid.png")


def main(argv: list[str]) -> int:
    render_dir, body = Path(argv[0]), argv[1]
    estimates = {"tragion_est": float(argv[2]), "cervicale_est": float(argv[3])}
    reads = {"tragion": float(argv[4]), "c7": float(argv[5])} if len(argv) >= 6 else {}
    draw(render_dir, body, estimates, reads)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
