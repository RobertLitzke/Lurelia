"""Southern stingray: a form of the manta ray (manta_ray.py), with no sheet of its own.

library/creatures/stingray.json is `like: manta_ray` at `scale` 0.3 in sandy
colours, "a sandy diamond a metre and a bit across, lying half buried on the
sand". The manta's code builds it, its tables swapped for the length of
`build()` as far as a stingray differs:

- no cephalic lobes and no dorsal fin;
- a flat disc: the body a little over half the manta's depth, the wings level
  and thin, a diamond planform (a straight leading edge from the snout to a
  tip at mid-disc, a straight trailing edge back to the tail's root);
- a small mouth at a narrower snout;
- the eyes on top of the head, cast from above;
- a long whip tail, half as long again as the manta's.

It lies lower than the manta: its belly sits just above the ground at the voxel
stingray's lowest voxel, as it rests on the sand. Rig, joints on the same wing
stations (0.70, 1.30, 1.90 of the traced size) and the spots' absence are the
manta's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import manta_ray as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "stingray"
TITLE = "Southern stingray"
GAME_CREATURE = "stingray"
_COLS, K = base.entry("stingray")
SCALE = base.SCALE * K
DROP = 0.23  # traced metres: the belly from 0.55 to 0.32 up, the voxel stingray's lowest voxel (0.28 x 0.3 in game)
HEAD_FOCUS = tuple((np.array(base.HEAD_FOCUS) / base.SCALE - [0.0, DROP + 0.1, -0.2]) * SCALE)
REFS = base.REFS  # the manta's sheet: overlay.py shows how far this one departs from it
RANGES, TAGS, JOINTS = base.RANGES, base.TAGS, base.JOINTS
COLOURS = base.paint(_COLS)
ACCENTS = [COLOURS.get("EYE", base.EYE), COLOURS["DARK"]]

MOUTH = (-1.93, 0.76, 0.69, 0.16, 0.725)
BODY = [
    (-1.99, 0.80, 0.66, 0.30, 0.72),  # the snout
    (-1.82, 0.86, 0.62, 0.42, 0.73),
    (-1.45, 0.94, 0.58, 0.52, 0.75),
    (-0.95, 0.99, 0.55, 0.56, 0.76),
    (-0.40, 1.00, 0.55, 0.56, 0.77),
    (0.10, 0.97, 0.57, 0.52, 0.77),
    (0.42, 0.90, 0.62, 0.40, 0.76),
    (0.66, 0.84, 0.66, 0.22, 0.75),
]
BODY_END = (0.0, 0.75, 0.80)

# a diamond: leading edge from the snout (0.30, -1.99) to the tip (2.0, -0.55),
# trailing edge from the tip to the tail's root (0.30, 0.70); thin and level
WING = [
    (0.40, -1.75, 0.45, 0.92, 0.60, 0.74, 0.76),
    (0.70, -1.65, 0.41, 0.86, 0.70, 0.74, 0.77),
    (1.00, -1.40, 0.19, 0.83, 0.72, 0.75, 0.77),
    (1.30, -1.14, -0.04, 0.81, 0.73, 0.76, 0.77),
    (1.60, -0.89, -0.26, 0.79, 0.745, 0.76, 0.77),
    (1.90, -0.63, -0.48, 0.78, 0.755, 0.765, 0.77),
]
THICK_AT = (0.36, 0.40, 0.34, 0.40, 0.36, 0.40)
WING_TIP = (2.0, 0.77, -0.55)

TAIL = [
    (0.55, 0.74, 0.09, 0.08),
    (0.85, 0.72, 0.06, 0.05),
    (1.60, 0.71, 0.035, 0.03),
    (2.60, 0.70, 0.02, 0.015),
]
TAIL_TIP = (0.0, 0.70, 3.60)

EYE_AT = (0.26, 0.92, -1.55)
EYE_FROM = (0.0, 1.0, 0.0)  # on top of the head
EYE_LOOK = (0.45, 0.85, -0.25)
EYE_R = (0.055, 0.040)

BONES = [
    ("body", None, (0.0, 0.76, -0.60), 0.0),
    ("wing_l", "body", (-0.70, 0.78, -0.62), 0.30),
    ("wing_l_mid", "wing_l", (-1.30, 0.77, -0.59), 0.30),
    ("wing_l_tip", "wing_l_mid", (-1.90, 0.77, -0.55), 0.22),
    ("wing_r", "body", (0.70, 0.78, -0.62), 0.30),
    ("wing_r_mid", "wing_r", (1.30, 0.77, -0.59), 0.30),
    ("wing_r_tip", "wing_r_mid", (1.90, 0.77, -0.55), 0.22),
    ("tail", "body", (0.0, 0.73, 0.74), 0.25),
]

# export.py reads a blend in game metres, on the model after SCALE
BONES = [(b, p, j, L * SCALE) for b, p, j, L in BONES]

HEAD_BACK = np.array([0.0, EYE_AT[1], -1.20])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -2.00])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return (HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s) - np.array([0.0, DROP, 0.0])


def nothing(m, level, *args):
    pass


SWAP = dict(SCALE=SCALE, **COLOURS, MOUTH=MOUTH, BODY=BODY, BODY_END=BODY_END, WING=WING, THICK_AT=THICK_AT,
            WING_FAR=(0, 1, 3, 5), WING_TIP=WING_TIP, TAIL=TAIL, TAIL_TIP=TAIL_TIP, EYE_AT=EYE_AT, EYE_FROM=EYE_FROM,
            EYE_LOOK=EYE_LOOK, EYE_R=EYE_R, BONES=BONES, lobe=nothing, fin=nothing)


def build(level=0, head_turn=0.0, rest=False):
    """manta_ray.build with this module's tables, colours and size, lowered onto the sand."""
    V, T, C = swapped(base, SWAP, base.build, level, head_turn, rest)
    drop = np.array([0.0, DROP * SCALE, 0.0])
    for b in JOINTS:
        JOINTS[b] = JOINTS[b] - drop
    return V - drop, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
