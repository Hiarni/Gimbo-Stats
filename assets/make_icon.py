"""Generate assets/winstats.ico: a rounded square in a violet-to-indigo gradient with three rising
white bars and a trend line with a dot above them.

Needs Pillow (python -m pip install Pillow). Every size is rendered from a 1024 px master with
Lanczos filtering and stored as a PNG entry (supported by Windows Vista and later).

usage: python assets/make_icon.py [out.ico] [preview.png]
"""
import io, struct, sys
from PIL import Image, ImageDraw

S = 1024
SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
TOP_LEFT = (0x9B, 0x5C, 0xF6)
BOTTOM_RIGHT = (0x4F, 0x2B, 0xC9)
WHITE = (255, 255, 255, 255)
# bar heights as a share of the icon, bottom edge, trend line points
BARS = [0.22, 0.34, 0.47]
BOTTOM = 0.80


def master():
    grad = Image.new("RGBA", (S, S))
    px = grad.load()
    for y in range(S):
        for x in range(S):
            t = (x + y) / (2 * S)
            px[x, y] = tuple(int(TOP_LEFT[i] + (BOTTOM_RIGHT[i] - TOP_LEFT[i]) * t) for i in range(3)) + (255,)
    mask = Image.new("L", (S, S), 0)
    ImageDraw.Draw(mask).rounded_rectangle([0, 0, S - 1, S - 1], int(S * 0.23), fill=255)
    img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    img.paste(grad, (0, 0), mask)

    ov = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(ov)
    bw, gap = S * 0.15, S * 0.065
    x0 = (S - (3 * bw + 2 * gap)) / 2
    for i, h in enumerate(BARS):
        x = x0 + i * (bw + gap)
        d.rounded_rectangle([x, (BOTTOM - h) * S, x + bw, BOTTOM * S], int(bw * 0.28), fill=WHITE)
    line = [(x0, S * 0.45), (x0 + bw * 1.5 + gap, S * 0.33), (x0 + 3 * bw + 2 * gap - bw * 0.5, S * 0.205)]
    d.line(line, fill=WHITE, width=int(S * 0.06), joint="curve")
    for (x, y), r in ((line[0], S * 0.03), (line[-1], S * 0.055)):
        d.ellipse([x - r, y - r, x + r, y + r], fill=WHITE)
    return Image.alpha_composite(img, ov)


def ico(images):
    """ICO with one PNG entry per image"""
    blobs = []
    for im in images:
        b = io.BytesIO()
        im.save(b, "PNG", optimize=True)
        blobs.append(b.getvalue())
    out = struct.pack("<HHH", 0, 1, len(images))
    offset = 6 + 16 * len(images)
    for im, blob in zip(images, blobs):
        w = im.width if im.width < 256 else 0
        out += struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(blob), offset)
        offset += len(blob)
    return out + b"".join(blobs)


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/winstats.ico"
    m = master()
    images = [m.resize((s, s), Image.LANCZOS) for s in SIZES]
    with open(out, "wb") as f:
        f.write(ico(images))
    if len(sys.argv) > 2:
        m.resize((256, 256), Image.LANCZOS).save(sys.argv[2])
    print(f"{out}: {', '.join(map(str, SIZES))} px")


if __name__ == "__main__":
    main()
