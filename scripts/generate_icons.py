"""Generate CodeAtlas icons with the Python standard library only.

The mark is an original, abstract node graph — no third-party artwork.
Run: python scripts/generate_icons.py
"""

from __future__ import annotations

import math
import struct
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"


def _chunk(tag: bytes, data: bytes) -> bytes:
    return (
        struct.pack(">I", len(data))
        + tag
        + data
        + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
    )


def _distance_to_segment(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    vx, vy = bx - ax, by - ay
    wx, wy = px - ax, py - ay
    length_sq = vx * vx + vy * vy
    t = 0.0 if length_sq == 0 else max(0.0, min(1.0, (wx * vx + wy * vy) / length_sq))
    return math.hypot(px - (ax + t * vx), py - (ay + t * vy))


def _png(size: int) -> bytes:
    nodes = [(size * 0.28, size * 0.30), (size * 0.72, size * 0.30), (size * 0.50, size * 0.72)]
    edges = [(nodes[0], nodes[1]), (nodes[0], nodes[2]), (nodes[1], nodes[2])]
    line_width = max(1.0, size / 128.0)
    radius = size * 0.075
    ring = size * 0.10

    rows: list[bytes] = []
    for y in range(size):
        row = bytearray()
        shade = int(6 * (1 - y / size))
        r0, g0, b0 = 11 + shade, 15 + shade, 20 + shade
        for x in range(size):
            r, g, b = r0, g0, b0
            for (a, c), (d, e) in edges:
                if _distance_to_segment(x, y, a, c, d, e) < line_width:
                    r, g, b = 38, 96, 158
                    break
            for nx, ny in nodes:
                distance = math.hypot(x - nx, y - ny)
                if distance < radius:
                    r, g, b = 77, 163, 255
                elif distance < ring:
                    r, g, b = 30, 62, 100
            row.extend((r, g, b, 255))
        rows.append(bytes(row))

    raw = b"".join(b"\x00" + row for row in rows)
    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + _chunk(b"IHDR", header) + _chunk(b"IDAT", zlib.compress(raw, 9)) + _chunk(b"IEND", b"")


def _ico(entries: list[tuple[int, bytes]]) -> bytes:
    header = struct.pack("<HHH", 0, 1, len(entries))
    offset = 6 + 16 * len(entries)
    directory = bytearray()
    payload = bytearray()
    for size, data in entries:
        dimension = 0 if size >= 256 else size
        directory.extend(struct.pack("<BBBBHHII", dimension, dimension, 0, 0, 1, 32, len(data), offset))
        payload.extend(data)
        offset += len(data)
    return header + bytes(directory) + bytes(payload)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    sizes = [16, 32, 48, 128, 256]
    images = {size: _png(size) for size in sizes}
    for size in sizes:
        (OUT / f"{size}x{size}.png").write_bytes(images[size])
    (OUT / "128x128@2x.png").write_bytes(images[256])
    (OUT / "icon.ico").write_bytes(
        _ico([(size, images[size]) for size in (16, 32, 48, 256)])
    )
    favicon = OUT.parent.parent / "public" / "favicon.png"
    favicon.parent.mkdir(parents=True, exist_ok=True)
    favicon.write_bytes(images[32])
    print(f"Wrote {len(sizes) + 3} icon files ({OUT} and {favicon})")


if __name__ == "__main__":
    main()
