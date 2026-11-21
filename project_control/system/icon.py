"""The app icon, drawn in code: a rounded-square key with a green dot top-right
(docs/brand.md, "Logo"). Writes a Windows .ico for the tray and the build, with no
image library: plain arithmetic and the ICO/BMP file layout.
"""

import struct
from pathlib import Path

INK = (0x0E, 0x0E, 0x0F)
GRAPHITE = (0x1C, 0x1C, 0x1E)
SNOW = (0xF2, 0xF2, 0xF7)
GREEN = (0x30, 0xD1, 0x58)
SIZES = (16, 24, 32, 48, 64, 256)
SAMPLES = 4  # per pixel side, for smooth edges


def _inside_rounded(x: float, y: float, left: float, right: float, radius: float) -> bool:
    if not (left <= x <= right and left <= y <= right):
        return False
    cx = min(max(x, left + radius), right - radius)
    cy = min(max(y, left + radius), right - radius)
    return (x - cx) ** 2 + (y - cy) ** 2 <= radius**2


def _colour_at(x: float, y: float) -> tuple[int, int, int] | None:
    """The logo on a 64-unit square, as in ui/phone/logo.svg."""
    if (x - 46) ** 2 + (y - 18) ** 2 <= 7**2:
        return GREEN
    if _inside_rounded(x, y, 8, 56, 12):
        return GRAPHITE
    if _inside_rounded(x, y, 4, 60, 16):
        return SNOW  # the key's light edge
    return None


def render(size: int) -> list[list[tuple[int, int, int, int]]]:
    """Rows of (red, green, blue, alpha), top row first."""
    rows = []
    scale = 64 / size
    for py in range(size):
        row = []
        for px in range(size):
            totals = [0, 0, 0]
            hits = 0
            for sy in range(SAMPLES):
                for sx in range(SAMPLES):
                    colour = _colour_at(
                        (px + (sx + 0.5) / SAMPLES) * scale, (py + (sy + 0.5) / SAMPLES) * scale
                    )
                    if colour is not None:
                        hits += 1
                        for i in range(3):
                            totals[i] += colour[i]
            if hits:
                r, g, b = (t // hits for t in totals)
                row.append((r, g, b, round(255 * hits / SAMPLES**2)))
            else:
                row.append((0, 0, 0, 0))
        rows.append(row)
    return rows


def _bmp(size: int) -> bytes:
    """One icon image as a 32-bit bottom-up BMP without its file header, as ICO wants."""
    rows = render(size)
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    pixels = b"".join(bytes((b, g, r, a)) for row in reversed(rows) for r, g, b, a in row)
    mask_row = ((size + 31) // 32) * 4
    return header + pixels + bytes(mask_row * size)


def ico_bytes(sizes: tuple[int, ...] = SIZES) -> bytes:
    images = [_bmp(size) for size in sizes]
    out = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    for size, image in zip(sizes, images, strict=True):
        side = 0 if size >= 256 else size
        out += struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(image), offset)
        offset += len(image)
    return out + b"".join(images)


def png_bytes(size: int) -> bytes:
    """The icon as a PNG, for the website and the phone page's home-screen icon."""
    import zlib

    rows = render(size)
    raw = b"".join(b"\x00" + bytes(v for pixel in row for v in pixel) for row in rows)

    def chunk(kind: bytes, body: bytes) -> bytes:
        return (
            struct.pack(">I", len(body))
            + kind
            + body
            + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def write_ico(path: Path, sizes: tuple[int, ...] = SIZES) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(ico_bytes(sizes))
    return path
