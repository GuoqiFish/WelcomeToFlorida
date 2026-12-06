# SPDX-License-Identifier: Unlicense
"""Regenerate wtfvi.ico from the repository's wtfvi_logo.png.

The launcher embeds the result as its executable, window and taskbar icon.
Sizes are the ones Windows requests across the common scaling factors; 256px
is stored as PNG, everything smaller as 32-bit DIB with an AND mask.
"""

import io
import struct
from pathlib import Path

from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[3] / "wtfvi_logo.png"
TARGET = HERE / "wtfvi.ico"
SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)


def scale(source: Image.Image, size: int) -> Image.Image:
    """Lanczos resize in premultiplied alpha so edges do not pick up a fringe."""
    alpha = source.getchannel("A")
    premultiplied = ImageChops.multiply(source.convert("RGB"), Image.merge("RGB", (alpha,) * 3))
    color = premultiplied.resize((size, size), Image.LANCZOS)
    coverage = alpha.resize((size, size), Image.LANCZOS).load()
    pixels = color.load()
    result = Image.new("RGBA", (size, size))
    out = result.load()
    for y in range(size):
        for x in range(size):
            a = coverage[x, y]
            if a == 0:
                out[x, y] = (0, 0, 0, 0)
                continue
            r, g, b = pixels[x, y]
            out[x, y] = (
                min(255, round(r * 255 / a)),
                min(255, round(g * 255 / a)),
                min(255, round(b * 255 / a)),
                a,
            )
    return result


def dib(image: Image.Image) -> bytes:
    width, height = image.size
    header = struct.pack("<IiiHHIIiiII", 40, width, height * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    pixels = image.load()
    body = bytearray()
    for y in reversed(range(height)):
        for x in range(width):
            r, g, b, a = pixels[x, y]
            body += bytes((b, g, r, a))
    mask_row = ((width + 31) // 32) * 4
    return header + bytes(body) + bytes(mask_row * height)


def png(image: Image.Image) -> bytes:
    buffer = io.BytesIO()
    image.save(buffer, "PNG", optimize=True)
    return buffer.getvalue()


def main() -> None:
    source = Image.open(SOURCE).convert("RGBA")
    frames = []
    for size in SIZES:
        image = scale(source, size)
        frames.append((size, image, png(image) if size >= 256 else dib(image)))

    offset = 6 + 16 * len(frames)
    directory = bytearray(struct.pack("<HHH", 0, 1, len(frames)))
    blob = bytearray()
    for size, _, data in frames:
        dimension = 0 if size >= 256 else size
        directory += struct.pack(
            "<BBBBHHII", dimension, dimension, 0, 0, 1, 32, len(data), offset
        )
        blob += data
        offset += len(data)
    TARGET.write_bytes(directory + blob)

    with Image.open(TARGET) as check:
        sizes = sorted(check.ico.sizes())
    print(f"{TARGET} {TARGET.stat().st_size} bytes sizes={sizes}")


if __name__ == "__main__":
    main()
