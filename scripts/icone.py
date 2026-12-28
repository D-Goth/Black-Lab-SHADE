import io
import struct
import sys

from PIL import Image, ImageDraw

src = Image.open(sys.argv[1]).convert("RGBA").crop((92, 92, 932, 932))


def small(n):
    im = src.resize((n * 8, n * 8), Image.LANCZOS)
    if n <= 32:
        k = n * 8 / 840
        d = ImageDraw.Draw(im)
        d.line([(248 * k, 110 * k), (596 * k, 760 * k)], fill=(255, 42, 84, 255), width=round(8 * (1.5 if n < 24 else 1.8)))
    return im.resize((n, n), Image.LANCZOS)


out = []
for n in (16, 20, 24, 32, 40, 48, 64, 128, 256):
    b = io.BytesIO()
    small(n).save(b, "PNG")
    out.append((n, b.getvalue()))
at = 6 + 16 * len(out)
with open("assets/img/shade.ico", "wb") as f:
    f.write(struct.pack("<HHH", 0, 1, len(out)))
    for n, b in out:
        f.write(struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(b), at))
        at += len(b)
    for _, b in out:
        f.write(b)
src.resize((256, 256), Image.LANCZOS).save("assets/img/shade.png")
