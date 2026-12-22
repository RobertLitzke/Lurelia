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
import _cat  # noqa: E402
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
ACCENTS = [base.NOSE, base.DARK, STRIPE, base.EYE]  # WHITE is the chin's colour, already in the coat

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


HEAD_PTS = _cat.shaped(x=1.04, y=0.98, z=1.0, down=1.10, muzzle=(1.06, 1.06, 2, 0), ruff=1.16)  # deep white ruffs
EAR_PTS = _cat.ear_shaped(x=1.02, y=0.98, wide=0.95, tall=0.84)
HEAD_OVER = dict(SPOT=WHITE, UNDER=WHITE, CHEEK=WHITE, JAW=WHITE, PADS=WHITE, EAR_IN=WHITE)

BODY_STRIPES = [(-0.36, 95), (-0.27, 105), (-0.18, 90), (-0.09, 110), (0.0, 95), (0.09, 112), (0.18, 98),
                (0.27, 112), (0.36, 104), (0.44, 92)]  # (z over the spine, how far down the flank, degrees)
NECK_STRIPES = [(-0.47, 80), (-0.55, 72), (-0.62, 62)]
LEG_BARS = {True: (0.36, 0.25, 0.15), False: (0.42, 0.32, 0.22, 0.12)}
# the face's stripes in the sheet's pixels: (points, half-width), pointed at both ends.
# From the front, (x, y): a mark up the middle of the brow and bars arching over each eye.
BROW_STRIPES = [([(0, 66), (0, 84), (0, 101)], 2.2), ([(9, 73), (22, 80), (38, 80)], 2.4), ([(7, 87), (22, 94), (40, 92)], 2.6),
                ([(10, 101), (24, 106), (38, 104)], 2.4)]
# From the side, (z, y): from the eye's corner back, and down round the cheek and ruff.
CHEEK_STRIPES = [([(90, 56), (106, 58), (122, 50)], 3.4), ([(104, 40), (116, 18), (112, -8)], 4.2), ([(130, 58), (143, 22), (134, -14)], 4.8),
                 ([(152, 76), (162, 44), (158, 8)], 4.6)]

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
    PV, PT = base.part_mesh(m)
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
        at, k = np.array(base.NOSE_AT), base.HEAD_PX
        for side in (-1, 1):
            for pts, w in BROW_STRIPES:
                if pts[0][0] == 0 and side < 0:
                    continue  # the middle one, once
                along = (0.0, 1.0, 0.0) if pts[0][0] else (1.0, 0.0, 0.0)
                casts = [(at + np.array([x * side, y + 40, -120]) * k, (0.0, -0.25, 1.0)) for x, y in pts]
                pieces.append(base.stripe(PV, PT, casts, (0, w * k, 0), along, STRIPE))
            for pts, w in CHEEK_STRIPES:
                casts = [(at + np.array([220 * side, y, z]) * k, (-side, 0.0, 0.0)) for z, y in pts]
                along = (0.0, 1.0, 0.0) if abs(pts[2][1] - pts[0][1]) < 20 else (0.0, 0.0, 1.0)
                pieces.append(base.stripe(PV, PT, casts, (0, w * k, 0), along, STRIPE))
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
            TAIL_TIP=TIP, tail_colour=tail_colour, HEAD_PTS=HEAD_PTS, EAR_PTS=EAR_PTS, HEAD_OVER=HEAD_OVER, MARKS=marks)


def build(level=0, head_turn=18.0, rest=False):
    """cougar.build with the tiger's coat, build and stripes, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
