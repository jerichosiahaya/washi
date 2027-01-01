"""Draws the paper card that the Blood note shows: assets/card.rgba, 600 x 660 pixels (twice 300 x 330)."""
import math
import pathlib

import numpy as np
from PIL import Image, ImageDraw

S = 8  # drawn at 8 times, kept at 2
W, H = 300, 330
INK = (74, 51, 70)
ROSE = (194, 71, 106)
RULE = (239, 179, 193)
TINT = (224, 96, 127, 140)
ROOT = pathlib.Path(__file__).resolve().parent.parent


def layer():
    return Image.new("RGBA", (W * S, H * S), (0, 0, 0, 0))


def box(x, y, w, h):
    return [x * S, y * S, (x + w) * S - 1, (y + h) * S - 1]


def paper():
    sheet = layer()
    d = ImageDraw.Draw(sheet)
    d.rounded_rectangle(box(28, 28, 244, 272), 9 * S, fill=(255, 250, 240, 255))
    d.rectangle(box(28, 88, 244, 2), fill=ROSE + (255,))
    for i in range(7):
        d.rectangle(box(28, 90 + 25 + 26 * i, 244, 1), fill=RULE + (255,))
    # Soft fibres, two sizes of noise.
    rng = np.random.default_rng(7)
    a = np.asarray(sheet).astype(np.float32).copy()
    grain = np.zeros((H * 2, W * 2), np.float32)
    for cell, amount in ((1, 0.5), (3, 0.5)):
        n = rng.normal(size=(H * 2 // cell + 2, W * 2 // cell + 2)).astype(np.float32)
        im = Image.fromarray(n).resize((n.shape[1] * cell, n.shape[0] * cell), Image.BICUBIC)
        grain += amount * np.asarray(im)[: H * 2, : W * 2]
    k = np.clip(0.045 + 0.03 * grain, 0, 0.14).repeat(S // 2, 0).repeat(S // 2, 1)[..., None]
    a[..., :3] = a[..., :3] * (1 - k) + np.array([140, 102, 77], np.float32) * k
    return Image.fromarray(a.astype(np.uint8), "RGBA")


def tape():
    w, h = 94, 30
    t = Image.new("RGBA", (w * S, h * S), (255, 255, 255, 255))
    for vertical in (False, True):
        s = Image.new("RGBA", t.size, (0, 0, 0, 0))
        d = ImageDraw.Draw(s)
        for i in range(0, w if vertical else h, 14):
            d.rectangle(box(i, 0, 7, h) if vertical else box(0, i, w, 7), fill=TINT)
        t = Image.alpha_composite(t, s)
    left = [(0.0 if i % 2 == 0 else 0.04, i / 8) for i in range(9)]
    edge = left + [(1 - x, y) for x, y in reversed(left)]
    mask = Image.new("L", t.size, 0)
    ImageDraw.Draw(mask).polygon([(x * w * S, y * h * S) for x, y in edge], fill=237)
    t.putalpha(mask)
    out = layer()
    out.paste(t, (round((150 - w / 2) * S), 13 * S))
    return out.rotate(3, Image.BICUBIC, center=(150 * S, 28 * S))


def quad(a, b, c, n=40):
    return [tuple((1 - t) ** 2 * p + 2 * (1 - t) * t * q + t * t * r for p, q, r in zip(a, b, c)) for t in (i / n for i in range(n + 1))]


def flower():
    out = layer()
    k = 78 / 100
    at = lambda x, y: ((212 + x * k) * S, (240 + y * k) * S)

    def stroke(points, width, colour):
        d = ImageDraw.Draw(out)
        pts = [at(*p) for p in points]
        r = width * k * S / 2
        d.line(pts, fill=colour, width=round(2 * r), joint="curve")
        for x, y in (pts[0], pts[-1]):
            d.ellipse([x - r, y - r, x + r, y + r], fill=colour)

    stroke(quad((54, 42), (56, 70), (44, 97)), 2.4, (111, 129, 82, 255))
    stroke(quad((50, 74), (62, 66), (74, 56)), 1.8, (127, 145, 96, 255))
    stroke(quad((50, 74), (38, 68), (30, 58)), 1.8, (127, 145, 96, 255))
    for turn in range(0, 360, 45):
        petal = layer()
        d = ImageDraw.Draw(petal)
        d.ellipse([*at(54 - 8.8, 20.75 - 15), *at(54 + 8.8, 20.75 + 15)], fill=(221, 127, 155, 255))
        d.line([at(54, 30.5), at(54, 9.5)], fill=(190, 95, 126, 255), width=round(0.7 * k * S))
        out.alpha_composite(petal.rotate(-turn, Image.BICUBIC, center=at(54, 38)))
    d = ImageDraw.Draw(out)
    d.ellipse([*at(47.5, 31.5), *at(60.5, 44.5)], fill=(138, 74, 42, 255))
    d.ellipse([*at(49.5, 33.9), *at(55.5, 39.1)], fill=(224, 168, 62, 255))
    return out


card = layer()
ImageDraw.Draw(card).rounded_rectangle(box(32, 34, 244, 272), 9 * S, fill=INK + (66,))
for part in (paper(), tape(), flower()):
    card.alpha_composite(part)
# Shrink with alpha applied, so no dark edge shows.
p = np.asarray(card).astype(np.float32) / 255
p[..., :3] *= p[..., 3:]
f = S // 2
p = p.reshape(H * 2, f, W * 2, f, 4).mean((1, 3))
rgb = np.where(p[..., 3:] > 0, p[..., :3] / np.maximum(p[..., 3:], 1e-6), 1.0)
small = (np.concatenate([rgb, p[..., 3:]], -1) * 255 + 0.5).astype(np.uint8)
(ROOT / "assets/card.rgba").write_bytes(small.tobytes())
Image.fromarray(small, "RGBA").save(ROOT / "art/card.png")
