"""Water buffalo cow, from refs/water_buffalo_female_sheet.jpg: a form of the bull
(water_buffalo.py).

Her side panel, cut the same way as the bull's and traced at his length and nose
position, matches his outline at IoU 0.91: the back up to 5 cm lower, a shallower dewlap,
an udder, and the horns. So she builds through the bull's code (`_form.swapped`)
with her own body and neck tables, horns and udder. Her horns have no boss: they
leave the sides of the crown, run out level and turn up and in to a crescent,
ridged (front panel: out to +-0.54 at 1.73 m, tips at +-0.43 and 1.91 m).
The library's water_buffalo_female is the bull at 0.9, so SCALE is his times 0.9.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import water_buffalo as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, mix, poly, place, path_frames, rgb, skin  # noqa: E402

NAME = "water_buffalo_female"
TITLE = "Water buffalo cow"
GAME_CREATURE = "water_buffalo_female"
_MASKS = "refs/water_buffalo_female_"
REFS = {
    "side": dict(base.REFS["side"], image="refs/water_buffalo_female_sheet.jpg", nose_px=21, ground_px=468,
                 mask=_MASKS + "side_mask.png"),
    # the top panel is drawn 2% smaller than the bull's; its mask is the upper half mirrored
    "top": dict(base.REFS["top"], image="refs/water_buffalo_female_sheet.jpg", nose_px=20, rump_px=685, mid_px=173,
                mask=_MASKS + "top_mask.png"),
}
SCALE = base.SCALE * 0.9
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) / base.SCALE * SCALE)
ACCENTS = base.ACCENTS
# the head's axis, for views.py's eye.png
EYE_S, HEAD_BACK, HEAD_NOSE, head_at = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at
FEED = base.FEED
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
# export.py reads blends as game metres on the scaled model
BONES = [(b, p, j, bl * SCALE / base.SCALE) for b, p, j, bl in base.BONES]

UDDER = rgb(140, 108, 94)

# the bull's back lower: 5 cm at the withers, 1.5 cm at the rump (her side panel's back line)
# and 6% narrower (her top panel)
BODY = [(z, top - float(np.interp(z, [-0.9, -0.3, 0.3, 0.9], [0.05, 0.05, 0.03, 0.015])), bot, w * 0.94, k)
        for z, top, bot, w, k in base.BODY]
NECK = [  # z, crest, throat, half-width: a lower crest and a shallower dewlap than the bull's
    (-0.90, 1.58, 0.90, 0.33),
    (-1.00, 1.56, 0.96, 0.30),
    (-1.10, 1.55, 1.03, 0.26),
    (-1.20, 1.51, 1.09, 0.21),
]
# her jaw sits 4-5 cm higher than his (side panel), the face line the same
_LESS = {-0.08: 0.04, 0.10: 0.045, 0.30: 0.045, 0.48: 0.04, 0.68: 0.03, 0.84: 0.015, 0.97: 0.005}
HEAD = [(s_, (w, a, b - _LESS[s_], br, j)) for s_, (w, a, b, br, j) in base.HEAD]
# Her own horns, from her front panel at the side panel's scale: out from the sides of
# the crown nearly level (centre 1.645 m, 0.13 m deep at +-0.40), turning up at +-0.50
# (outer edge +-0.54 at 1.72-1.75 m), the tips curling in to +-0.43 at 1.91 m; about
# her shoulder width across. Swept back a little in her side and top panels.
HORN_PATH = [(0.10, 1.65, -1.22), (0.24, 1.645, -1.20), (0.36, 1.645, -1.16), (0.45, 1.68, -1.11),
             (0.495, 1.745, -1.06), (0.49, 1.815, -1.01), (0.455, 1.87, -0.98), (0.43, 1.905, -0.96)]
HORN_SIZE = [(0.05, 0.055), (0.05, 0.06), (0.045, 0.06), (0.04, 0.05), (0.035, 0.04), (0.028, 0.032),
             (0.02, 0.022), (0.01, 0.01)]
HORN_FAR = (0, 2, 4, 5, 7)


def udder(m, level):
    """Hanging under the belly ahead of the hind legs (side panel: z 0.56, down to 0.70 m)."""
    rows = [(0.42, 0.80, 0.05), (0.48, 0.74, 0.085), (0.56, 0.705, 0.10), (0.64, 0.72, 0.085), (0.69, 0.78, 0.05)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for z, y, r in rows:
        ring = [(x, y + 0.85 * r + yy) for x, yy in [(0.0, -0.85 * r), (0.8 * r, -0.55 * r), (r, 0.1 * r),
                                                    (0.7 * r, 0.75 * r), (0.0, 0.9 * r)][::-1]]
        rings.append(np.array([(x, yy, z) for x, yy in full_ring(ring)]))
    skin(m, rings, lambda c, i, j: mix(UDDER, base.COAT_LOW, 0.5 if c[1] > 0.80 else 0.0),
         start=(0, 0.84, 0.38), end=(0, 0.83, 0.73), organic=0.5 * base.ORGANIC, seed=9)


def build(level=0, head_turn=15.0, shape=None, rest=False):
    return swapped(base, dict(BODY=BODY, NECK=NECK, HEAD=HEAD, HORN_PATH=HORN_PATH, HORN_SIZE=HORN_SIZE, HORN_FAR=HORN_FAR,
                              HORN_RIDGE=0.12, HORN_SIDES=6, extras=udder),
                   base.build, level, head_turn, shape, rest, SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
