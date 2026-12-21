"""Look at an animal from every side.

    python -I tools/faceted/views.py ANIMAL [OUTDIR]

Writes OUTDIR/four.png (front, side, top and isometric, the layout of the user's
model sheets), OUTDIR/close.png (side, head 3/4, front 3/4 and rear 3/4,
near enough to judge joins: head to neck, tail to rump, ears, hooves) and
OUTDIR/eye.png (the eye from three sides, for the lid's seat on the face).
OUTDIR defaults to shots/faceted/ANIMAL.
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import raster  # noqa: E402
from overlay import load  # noqa: E402

FONT = ImageFont.truetype(r"C:\Windows\Fonts\arial.ttf", 22)


def shot(mesh, tgt, az, el, W, H, span, d=60.0):
    a, e = math.radians(az), math.radians(el)
    eye = np.array(tgt) + d * np.array([math.sin(a) * math.cos(e), math.sin(e), -math.cos(a) * math.cos(e)])
    fov = math.degrees(2 * math.atan(span / 2 / d))
    return Image.fromarray(raster.render(mesh, eye, np.array(tgt, float), W, H, fov=fov, ss=2))


def main(name, outdir=None):
    mod = load(name)
    outdir = outdir or os.path.join(HERE, "..", "..", "shots", "faceted", mod.NAME)
    os.makedirs(outdir, exist_ok=True)
    V, T, C = mod.build(0, head_turn=0.0)
    mesh = raster.flat(V, T, C)
    lo, hi = V.min(0), V.max(0)
    size = max(hi[1], hi[2] - lo[2])
    tgt = (0.0, hi[1] / 2, (lo[2] + hi[2]) / 2)

    W, H = 1000, 560
    four = Image.new("RGB", (2 * W, 2 * H))
    four.paste(shot(mesh, tgt, 0, 4, W, H, size * 1.45), (0, 0))
    four.paste(shot(mesh, tgt, -90, 3, W, H, size * 1.45), (W, 0))
    four.paste(shot(mesh, tgt, -90, 88, W, H, size * 1.45), (0, H))
    four.paste(shot(mesh, tgt, -50, 28, W, H, size * 1.55), (W, H))
    d = ImageDraw.Draw(four)
    for (x, y), t in zip(((0, 0), (W, 0), (0, H), (W, H)), ("front", "side", "top", "isometric")):
        d.text((x + 14, y + 10), t, fill=(235, 235, 235), font=FONT)
    d.text((14, 2 * H - 34), f"{len(T):,} triangles, flat-shaded", fill=(235, 235, 235), font=FONT)
    four.save(os.path.join(outdir, "four.png"))

    head = getattr(mod, "HEAD_FOCUS", (0.0, hi[1] * 0.75, lo[2] + 0.3))
    W, H = 900, 640
    close = Image.new("RGB", (2 * W, 2 * H))
    close.paste(shot(mesh, tgt, -90, 3, W, H, size * 1.05, d=40), (0, 0))
    close.paste(shot(mesh, head, -40, 10, W, H, size * 0.3, d=40), (W, 0))
    close.paste(shot(mesh, tgt, -55, 12, W, H, size * 1.15, d=40), (0, H))
    close.paste(shot(mesh, tgt, -140, 18, W, H, size * 1.15, d=40), (W, H))
    close.save(os.path.join(outdir, "close.png"))

    # The eye from three sides, close enough to see the lid seated on the face
    # (a flat lid sank into the cow's small head at one end, and close.png
    # was too far out to show it).
    wrote = "four.png close.png"
    if hasattr(mod, "EYE_S") and hasattr(mod, "head_at"):
        e = eye_point(mod)
        hb, hn = np.array(mod.HEAD_BACK, float), np.array(mod.HEAD_NOSE, float)
        span = 0.65 * np.linalg.norm(hn - hb) * getattr(mod, "SHAPE", {}).get("head", 1.0) * getattr(mod, "SCALE", 1.0)
        r = 0.12 * span / 0.35
        # the cameras below sit on the -x side: aim at that eye
        near = V[(np.abs(V[:, 1] - e[1]) < r) & (np.abs(V[:, 2] - e[2]) < r) & (V[:, 0] < 0)]
        tgt = (near[:, 0].min() if len(near) else 0.0, e[1], e[2])
        W = H = 420
        eye = Image.new("RGB", (3 * W, H))
        for k, az in enumerate((-90, -55, -15)):
            eye.paste(shot(mesh, tgt, az, 8, W, H, span, d=20), (k * W, 0))
        eye.save(os.path.join(outdir, "eye.png"))
        wrote += " eye.png"
    print("wrote", os.path.abspath(outdir), wrote)


def eye_point(mod):
    """The eye's centre on the head's axis, after the head's own scaling
    (SHAPE on the elks) and the module's SCALE."""
    e = np.array(mod.head_at(mod.EYE_S), float)
    e[1] += getattr(mod, "EYE_UP", 0.0)  # a module that sets the eye's height above the axis (the wolf)
    sh = getattr(mod, "SHAPE", None)
    if sh:
        hb = np.array(mod.HEAD_BACK, float)
        e = hb + (e - hb) * sh.get("head", 1.0)
        e[1] = hb[1] + (e[1] - hb[1]) * sh.get("hdep", 1.0)
        e = e + np.array([0.0, sh.get("hy", 0.0), sh.get("hz", 0.0)])
    return e * getattr(mod, "SCALE", 1.0)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
