#!/usr/bin/env -S uv run --script
# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow==13.0.0"]
# ///
"""Fetch the props that `assets/models/glb_sources.json` names and unpack each into the library's own form.

Most props come from Poly Haven as a `.gltf` with its maps beside it (`fetch_slice_assets.sh`). A source that
gives one `.glb` with 4k maps inside needs three steps first: check that the file is the one that was looked at (its
SHA-256), put its maps beside it under the names `slice_imports.py` knows, and reduce them to the size the library uses.
The geometry and the material are left as they are. A prop already on disk is left alone.

The unpacked files are committed; another version of Pillow may write other JPEG bytes for the same picture.

Usage: uv run --script clients/3d-spike/tools/fetch_glb_models.py [--models DIR]
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import struct
import sys
import urllib.request
from pathlib import Path
from typing import Any

from PIL import Image

MODELS = Path(__file__).resolve().parent.parent / "assets" / "models"
UA = "MineWorld-fetch_glb_models (https://github.com/yuema137/MineWorld)"
JPEG_QUALITY = 92
# The binary glTF container (glTF 2.0 §4.4): 12 bytes of header, then chunks of length, type and data.
HEADER = 12
CHUNK_HEADER = 8

Json = dict[str, Any]


def download(url: str, sha256: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(request, timeout=300) as answer:
        data: bytes = answer.read()
    found = hashlib.sha256(data).hexdigest()
    if found != sha256:
        raise ValueError(f"{url}: SHA-256 is {found}, expected {sha256}")
    return data


def chunks(glb: bytes) -> tuple[Json, bytes]:
    """The document and the binary buffer of a `.glb`."""
    if glb[:4] != b"glTF":
        raise ValueError("not a binary glTF file")
    (length,) = struct.unpack_from("<I", glb, HEADER)
    start = HEADER + CHUNK_HEADER
    document: Json = json.loads(glb[start : start + length])
    after = start + length
    (size,) = struct.unpack_from("<I", glb, after)
    return document, glb[after + CHUNK_HEADER : after + CHUNK_HEADER + size]


def view_bytes(view: Json, buffer: bytes) -> bytes:
    start = view.get("byteOffset", 0)
    return buffer[start : start + view["byteLength"]]


def unpack(slug: str, source: Json, glb: bytes, into: Path) -> None:
    document, buffer = chunks(glb)
    views: list[Json] = document["bufferViews"]
    images: list[Json] = document.get("images", [])
    if len(images) != len(source["maps"]):
        raise ValueError(f"{slug}: the file has {len(images)} images, {len(source['maps'])} maps are named")
    textures = into / "textures"
    textures.mkdir(parents=True, exist_ok=True)
    pictures: set[int] = set()
    side: int = source["max_px"]
    for image, name in zip(images, source["maps"], strict=True):
        at: int = image["bufferView"]
        pictures.add(at)
        picture = Image.open(io.BytesIO(view_bytes(views[at], buffer))).convert("RGB")
        picture.thumbnail((side, side), Image.Resampling.LANCZOS)
        relative = f"textures/{slug}_{name}_{side // 1024}k.jpg"
        picture.save(into / relative, quality=JPEG_QUALITY)
        image.clear()
        image.update({"mimeType": "image/jpeg", "uri": relative})
    # what is left of the buffer without the pictures, each view on a multiple of four bytes (glTF 2.0 §3.6.2.4)
    packed = bytearray()
    moved: dict[int, int] = {}
    kept: list[Json] = []
    for index, view in enumerate(views):
        if index in pictures:
            continue
        packed.extend(b"\0" * (-len(packed) % 4))
        moved[index] = len(kept)
        kept.append({**view, "byteOffset": len(packed)})
        packed += view_bytes(view, buffer)
    for accessor in document["accessors"]:
        if "bufferView" in accessor:
            accessor["bufferView"] = moved[accessor["bufferView"]]
    document["bufferViews"] = kept
    document["buffers"] = [{"byteLength": len(packed), "uri": f"{slug}.bin"}]
    document["asset"]["copyright"] = source["copyright"]
    (into / f"{slug}.bin").write_bytes(packed)
    # last: a .gltf on disk is what marks a prop complete
    (into / f"{slug}.gltf").write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8", newline="\n")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0] if __doc__ else None)
    parser.add_argument("--models", type=Path, default=MODELS)
    models: Path = parser.parse_args().models
    table: Json = json.loads((MODELS / "glb_sources.json").read_text(encoding="utf-8"))
    failed = 0
    for slug, source in table["models"].items():
        if (models / slug / f"{slug}.gltf").is_file():
            continue
        try:
            unpack(slug, source, download(source["url"], source["sha256"]), models / slug)
            print(f"model {slug}")
        except (OSError, ValueError, KeyError) as error:
            print(f"FAILED {slug}: {error}", file=sys.stderr)
            failed += 1
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
