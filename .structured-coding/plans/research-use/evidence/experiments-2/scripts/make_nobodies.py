"""Compose a copy of a World Pack without the `bodies` and `posture` System Packs.

Usage: python3.12 make_nobodies.py SRC_WORLD DST_WORLD

Composition only (L4, research-use overall §2.2): removes `bodies` and `posture` from `systems:`,
every top-level `body:` and `sit-points:` section from place files, and the loose objects (item files
whose only content is a `body:`) from `items:`. People then occupy no floor area, so a place's capacity
no longer bounds the population. Physics differs from the shipped world, so a scaled arm is compared
with this composition at its original population, never with the shipped world.
"""

import os
import re
import shutil
import sys

SECTION = r"^{name}:\n(?:(?:[ #].*)?\n)*?(?=^\S|\Z)"


def strip(text, name):
    return re.sub(SECTION.format(name=re.escape(name)), "", text, flags=re.M)


def main():
    src, dst = sys.argv[1], sys.argv[2]
    if os.path.exists(dst):
        shutil.rmtree(dst)
    shutil.copytree(src, dst)
    world_file = os.path.join(dst, "world.yaml")
    with open(world_file, encoding="utf-8") as handle:
        world = handle.read()
    world = re.sub(r"^  - (bodies|posture)\n", "", world, flags=re.M)
    loose = []
    items_dir = os.path.join(dst, "items")
    for name in sorted(os.listdir(items_dir)) if os.path.isdir(items_dir) else []:
        path = os.path.join(items_dir, name)
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
        if re.search(r"^body:", text, re.M) and not re.search(r"^item:", text, re.M):
            loose.append(name[:-5])
            os.remove(path)
    for key in loose:
        world = re.sub(rf"^  - {re.escape(key)}\n", "", world, flags=re.M)
    world_id = os.path.basename(dst.rstrip("/"))
    world = re.sub(r"^(  id: )\S+", lambda m: m.group(1) + world_id, world, count=1, flags=re.M)
    with open(world_file, "w", encoding="utf-8") as handle:
        handle.write(world)
    places = os.path.join(dst, "places")
    for name in os.listdir(places):
        path = os.path.join(places, name)
        with open(path, encoding="utf-8") as handle:
            text = handle.read()
        text = strip(strip(text, "body"), "sit-points")
        with open(path, "w", encoding="utf-8") as handle:
            handle.write(text)


if __name__ == "__main__":
    main()
