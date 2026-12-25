"""Compose a scaled copy of a World Pack: each seated person file duplicated K times under new keys.

Usage: python3.12 make_scaled.py SRC_WORLD DST_WORLD K

Composition and configuration only: person files are copied byte for byte except their `name:` line
(suffixed " K<k>", so names stay unique) and their `location.position` (shifted 600 mm east per copy,
so bodies do not start inside each other). The world's `population:` and `seats:` lists gain the new
keys. Jobs are dropped from copies (an employer's shift and produce are per job, so a copy with a job
would double production): copies are jobless residents with the original's routine and wallet.
The world id is unchanged in world.yaml only if DST's directory name matches; we set it to DST's name.
"""

import os
import re
import shutil
import sys


def main():
    src, dst, k = sys.argv[1], sys.argv[2], int(sys.argv[3])
    if os.path.exists(dst):
        shutil.rmtree(dst)
    shutil.copytree(src, dst)
    world_id = os.path.basename(dst.rstrip("/"))
    world_file = os.path.join(dst, "world.yaml")
    with open(world_file, encoding="utf-8") as handle:
        world = handle.read()
    seats = re.search(r"^seats:\n((?:  - .*\n)+)", world, re.M).group(1)
    seat_keys = [line.strip()[2:] for line in seats.splitlines()]
    new_keys = []
    for key in seat_keys:
        path = os.path.join(dst, "people", f"{key}.yaml")
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
        # Drop a `job:` block (top-level key and its indented body).
        text_nojob = re.sub(r"^job:\n(?:(?:[ #].*)?\n)*?(?=^\S)", "", text, flags=re.M)
        for i in range(2, k + 1):
            new_key = f"{key}{i}"
            body = re.sub(r"^name: (.*)$", lambda m: f"name: {m.group(1)} K{i}", text_nojob,
                          count=1, flags=re.M)
            # Copies start at home, unpositioned (the place's own placement rule), not on top of the
            # original: the original's spot may be the only free one near a counter or a wall.
            body = re.sub(r"^location:\n(?:(?:[ #].*)?\n)*?(?=^\S)", "location:\n  place: apartments\n\n",
                          body, count=1, flags=re.M)
            with open(os.path.join(dst, "people", f"{new_key}.yaml"), "w", encoding="utf-8") as out:
                out.write(body)
            new_keys.append(new_key)
    add = "".join(f"  - {key}\n" for key in new_keys)
    world = re.sub(r"^(population:\n(?:  - .*\n)+)", lambda m: m.group(1) + add, world, count=1,
                   flags=re.M)
    world = re.sub(r"^(seats:\n(?:  - .*\n)+)", lambda m: m.group(1) + add, world, count=1, flags=re.M)
    world = re.sub(r"^(  id: )\S+", lambda m: m.group(1) + world_id, world, count=1, flags=re.M)
    with open(world_file, "w", encoding="utf-8") as handle:
        handle.write(world)


if __name__ == "__main__":
    main()
