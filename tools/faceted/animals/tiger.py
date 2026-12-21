"""Tiger: the cougar (cougar.py) in orange over white, barred head to tail, at 1.35 of it.

library/creatures/tiger.json is `like` cougar at `scale` 1.35: "the cougar's
frame half again as big, orange over a white belly and barred head to tail".
No sheet, so the cougar's shape, a little heavier in the body and legs, with
white cheeks, a white spot over each eye, white muzzle and chin, and black
ear backs. The stripes are thin strips cast onto the body and neck from
outside, over the back and down each flank to below the middle, pointed at
both ends, waving a little and leaning back as they go down (14 triangles
each); the legs have short bars across their outsides, the crown short
marks. The tail's rings are faces of the tail, its rows set on their edges.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import cougar as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import hash3, mix, rgb, smooth  # noqa: E402

NAME = "tiger"
TITLE = "Tiger"
GAME_CREATURE = "tiger"
K = 1.35  # the entry's scale on the cougar
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
head_at, EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE = base.head_at, base.EYE_S, base.EYE_UP, base.HEAD_BACK, base.HEAD_NOSE  # views.py
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]  # blends are game metres on the scaled model

COLOURS = dict(  # the entry's coat 218,128,44, belly and muzzle 240,236,228
    COAT=rgb(218, 126, 44),
    COAT_TOP=rgb(204, 112, 36),
    BELLY=rgb(240, 236, 228),
    CREAM=rgb(242, 238, 230),
    PAW=rgb(230, 190, 150),
    FACE=rgb(220, 128, 46),
    BROW=rgb(206, 116, 40),
    MUZZLE=rgb(242, 238, 230),
    CHIN=rgb(244, 240, 234),
    EAR_BACK=rgb(36, 28, 24),
    TUFT=rgb(36, 28, 24),
)
STRIPE = rgb(36, 28, 24)  # the entry's stripe colour
WHITE = COLOURS["CHIN"]
ACCENTS = [base.NOSE, base.DARK, STRIPE, base.LID, base.EYE, base.IRIS]  # WHITE is the chin's colour, already in the coat

BODY = [(z, top, bot - 0.008, w * 1.05, k) for z, top, bot, w, k in base.BODY]
FORE = [(x * 1.02, z, y, w * 1.06, f * 1.06, b * 1.06) for x, z, y, w, f, b in base.FORE]
HIND = [(x * 1.02, z, y, w * 1.05, f * 1.05, b * 1.05) for x, z, y, w, f, b in base.HIND]

# the tail's rows on the edges of its rings: dark rings down its outer half, a black tip
RINGS = [(0.40, 0.45), (0.53, 0.58), (0.66, 0.71), (0.78, 0.83), (0.90, 1.01)]
_fr = [0.0, 0.12, 0.26] + [f for r in RINGS[:4] for f in r] + [0.90, 0.95]
TAIL = base.tail_path_at(_fr)
TAIL_FAR = (0, 2, 3, 4, 6, 8, 10, 11, 12)
TIP = base.tail_path_at([1.0])[0][0]


def tail_colour(c, *_):
    f = base.tail_frac(np.asarray(c))
    return STRIPE if any(a <= f < b for a, b in RINGS) else base.COAT


def face_colour(s, f, level):
    """The cougar's face (cougar.face_colour, f the profile's span from the top) with a tiger's
    white cheeks, eye spots and jaw."""
    if f >= 5 and s >= 0.30:
        return WHITE  # the white jaw, chin and lower lip
    if f in (3, 4) and s >= 0.30:
        return WHITE  # the white cheeks and whisker pads
    return mix(base.FACE, base.BROW, 0.5 * (f <= 1) * smooth(0.75, 0.55, s))


BODY_STRIPES = [(-0.36, 95), (-0.27, 105), (-0.18, 90), (-0.09, 110), (0.0, 95), (0.09, 112), (0.18, 98),
                (0.27, 112), (0.36, 104), (0.44, 92)]  # (z over the spine, how far down the flank, degrees)
NECK_STRIPES = [(-0.47, 80), (-0.55, 72), (-0.62, 62)]
LEG_BARS = {True: (0.36, 0.25, 0.15), False: (0.42, 0.32, 0.22, 0.12)}
HEAD_MARKS = [(0.0, 0.20, 0.016), (0.0, 0.32, 0.014), (0.045, 0.26, 0.011), (-0.045, 0.26, 0.011)]  # (x, s, length): the crown
CHEEK_MARKS = [(0.20, 0.0), (0.30, -0.4)]  # (s, height below the axis as a share of b)


def band(PV, PT, z0, yc, deg, w, i):
    """One stripe over the spine at z0, round to `deg` from the top on each side."""
    n = 9
    casts, ws = [], []
    for q in range(n):
        phi = math.radians(deg) * (2 * q / (n - 1) - 1)
        wave = 0.018 * math.sin(3.1 * abs(phi) + 1.7 * i) + 0.035 * abs(phi) / math.radians(110)
        d = np.array([math.sin(phi), math.cos(phi), 0.0])
        casts.append((np.array([0.0, yc, z0 + wave]) + d * 0.6, -d))
        e = abs(2 * q / (n - 1) - 1)
        ws.append(0.0 if q in (0, n - 1) else w * math.sqrt(max(0.0, 1 - e ** 3)))
    return base.stripe(PV, PT, casts, ws, (0, 0, 1.0), STRIPE, lift=0.009)  # lifted clear of the facets' ridges between casts


def marks(m, level, name, args, rest):
    PV, PT = base.part_mesh(m, 2 if name == "head" else 1)
    pieces = []
    if name == "body":
        for i, (z, deg) in enumerate(BODY_STRIPES):
            _, yc = base.body_point(z, 0.5)
            pieces.append(band(PV, PT, z, yc, deg, 0.020, i))
    elif name == "neck":
        zs = [r[0] for r in base.NECK][::-1]
        for i, (z, deg) in enumerate(NECK_STRIPES):
            yc = np.interp(z, zs, [(r[1] + r[2]) / 2 for r in base.NECK][::-1])
            pieces.append(band(PV, PT, z, yc, deg, 0.017, i + 3))
    elif name == "head":
        casts = []
        for x, s, L in HEAD_MARKS:
            p = base.head_at(s)
            casts.append(((x, p[1] + 0.4, p[2]), (0, -1.0, 0), L, 0.006, 0.0, 0, STRIPE))
        if level == 0:
            for s, k in CHEEK_MARKS:
                p = base.head_at(s)
                b = np.interp(s, [r[0] for r in base.HEAD], [r[1][2] for r in base.HEAD])
                for side in (-1, 1):
                    casts.append(((0.5 * side, p[1] + k * b, p[2]), (-side, 0, 0), 0.022, 0.006, 1.2, 0, STRIPE))  # one angle both sides is the mirror
        pieces.append(base.spot_shapes(PV, PT, casts))
    elif name.startswith(("fore", "hind")):
        side, fore = args[0], args[1]
        path, rows = base.leg_path(side, fore, rest, level)
        ys = [p[1] for p in path][::-1]
        zs = [p[2] for p in path][::-1]
        reach = [(r[4] + r[5]) / 2 for r in rows][::-1]
        for k, y in enumerate(LEG_BARS[fore]):
            zc, r = np.interp(y, ys, zs), np.interp(y, ys, reach) * 0.85
            tilt = 0.02 * (1 if k % 2 else -1)
            casts = [((0.6 * side, y + tilt * t, zc + r * t), (-side, 0, 0)) for t in (-1, -0.5, 0, 0.5, 1)]
            pieces.append(base.stripe(PV, PT, casts, (0, 0.013, 0.015, 0.013, 0), (0, 1.0, 0), STRIPE))
    base.add_pieces(m, [p for p in pieces if p is not None])


SWAP = dict(COLOURS, SCALE=SCALE, BONES=BONES, BODY=BODY, FORE=FORE, HIND=HIND, TAIL=TAIL, TAIL_FAR=TAIL_FAR,
            TAIL_TIP=TIP, tail_colour=tail_colour, face_colour=face_colour, MARKS=marks)


def build(level=0, head_turn=18.0, rest=False):
    """cougar.build with the tiger's coat, build and stripes, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
