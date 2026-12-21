"""Kite ray: a recoloured manta ray (manta_ray.py), from library/creatures/kite_ray.json.

`like` sky_ray (manta_ray): the manta's shape at the entry's size (0.34 x 1.5 = 0.51 of the manta,
each `scale` up the chain multiplied), in the entry's colours as the game
resolves them (key by key up the chain).

The spots of sky_ray's extra_ops (three on each wing's upper surface, one near
the tail's tip) are small seated triangles in the entry's `glow` colour, glowing at 1.6.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import manta_ray as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402

NAME = "kite_ray"
TITLE = "Kite ray"
GAME_CREATURE = "kite_ray"
_COLS, K = base.entry("kite_ray")
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the manta's sheet: overlay.py shows the shape is the manta's
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]  # blends are game metres (export.py): the manta's times K
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

COLOURS = base.paint(_COLS)
SWAP = dict(SCALE=SCALE, **COLOURS)
SWAP.update(SPOTS=base.SKY_SPOTS, TAIL_SPOT=2.15)
_all = {n: SWAP.get(n, getattr(base, n)) for n in ("BACK", "BACK_LIGHT", "CHEVRON", "BELLY", "BELLY_SHADE", "DARK", "EYE", "TAIL_COL", "GLOW")}
ACCENTS = [_all["EYE"], _all["DARK"]] + [_all["GLOW"]]
glow = nearest_glow(_all, {"GLOW": 1.6})  # export.py: the spots glow, nothing else


def build(level=0, head_turn=0.0, rest=False):
    """manta_ray.build in this entry's colours and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
