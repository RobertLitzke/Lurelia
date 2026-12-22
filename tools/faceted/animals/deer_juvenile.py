"""Whitetail fawn: the doe (deer_female.py) with white spots, bigger eyes and a
touch bigger ears.

The user's fawn sheet (refs/deer_juvenile_sheet.jpg) has the doe's outline (the two
side panels overlap at IoU 0.94), so this is her mesh, which the game draws at
its 0.62 juvenile scale. The spots are small diamond caps seated on the body with
surface_hit, each a closed cone sunk into it: coloured body faces were too big
to make spots, which run together where they are smaller than the faces under
them. Two rows down the back and a scatter over the flanks, as the side and top
panels paint them; fewer on the far level.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import deer_female as base  # noqa: E402
from kit import UP, rgb, skin, surface_hit, unit  # noqa: E402

NAME = "deer_juvenile"
TITLE = "Whitetail fawn"
GAME_CREATURE = "deer_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = {"side": dict(base.REFS["side"], image="refs/deer_juvenile_sheet.jpg")}
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED

SPOT = rgb(240, 232, 218)
EYE_K = 1.26  # juveniles get bigger, rounder eyes (the elk calf)
EAR_K = 1.08


def spots(level):
    """(kind, a, z): 'top' spots at x = a either side of the spine, 'side' at height a."""
    rng = np.random.default_rng(11)
    out = []
    for z in np.arange(-0.48, 0.92, 0.15 if level == 0 else 0.28):
        out.append(("top", 0.085 + rng.uniform(-0.01, 0.01), z + rng.uniform(-0.03, 0.03)))
    for z in np.arange(-0.42, 0.90, 0.19 if level == 0 else 0.36):
        for y in (1.55, 1.70, 1.84):
            if rng.random() < (0.75 if level == 0 else 0.5):
                out.append(("side", y + rng.uniform(-0.04, 0.04), z + rng.uniform(-0.05, 0.05)))
    return out


def add_spots(m, level):
    BV = m.V[-1]
    BT = m.T[-1] - (m.nv - len(BV))
    for kind, a, z in spots(level):
        for side in (-1, 1):
            if kind == "top":
                hit = surface_hit(BV, BT, np.array([side * a, 4.0, z]), -UP)
            else:
                hit = surface_hit(BV, BT, np.array([side * 2.0, a, z]), np.array([-side * 1.0, 0.0, 0.0]))
            if hit is None or hit[0] is None:
                continue
            c, n = hit
            t1 = unit(np.array([0.0, 0.0, 1.0]) - n * n[2])
            t2 = unit(np.cross(n, t1))
            ring = np.array([c + n * 0.006 + t1 * 0.042 * math.cos(q) + t2 * 0.030 * math.sin(q)
                             for q in np.arange(4) * math.pi / 2])
            skin(m, [ring], lambda *_: SPOT, start=c - n * 0.02, end="flat")


def build(level=0, head_turn=22.0, rest=False):
    """deer_female.build with the spots added to the body and bigger eyes and ears;
    the doe's module is put back afterwards."""
    keep = {k: getattr(base, k) for k in ("body", "EYE_K", "EAR_K")}
    plain = base.body

    def body(m, lv):
        plain(m, lv)
        add_spots(m, lv)

    try:
        base.body, base.EYE_K, base.EAR_K = body, EYE_K, EAR_K
        return base.build(level, head_turn, rest=rest)
    finally:
        for k, v in keep.items():
            setattr(base, k, v)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
