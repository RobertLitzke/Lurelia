"""Sea otter: a form of the river otter (otter.py), with no sheet of its own.

library/creatures/sea_otter.json is `like: otter` at `scale` 1.3 with the
otter's colours and rig, and its notes have it lying on its back in the kelp.
So this is the otter's code and rig at 1.3, with its tables changed only as
far as a sea otter differs from a river otter:

- a heavier, rounder body: a tenth wider, the belly a little lower, no dip
  behind the shoulders, a fuller keel;
- a neck and head a tenth wider, with a blunter, slightly shorter muzzle;
- a tail two thirds as long and flattened, wider than it is deep;
- big webbed hind feet, about half as wide again and longer, all dark;
- a pale grizzled head and neck that fade into the otter's brown at the
  shoulders.

Everything else (legs, ears, eyes, joints, the float pose) is the otter's.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import otter as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, rgb, skin, smooth  # noqa: E402

NAME = "sea_otter"
TITLE = "Sea otter"
GAME_CREATURE = "sea_otter"
K = 1.3  # the library entry's scale over the otter
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS  # the river otter's sheet: overlay.py shows how far this one departs from it
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
BACK_POSE = base.BACK_POSE

# The voxel entry keeps the otter's colours, whose coat (96, 72, 52) is darker
# than the faceted otter's sheet brown: the coat goes a tenth of the way down
# toward it, and the belly takes the coat's brown, as a sea otter's does.
DARK = 0.9
COLOURS = {n: getattr(base, n) * DARK for n in ("COAT", "COAT_LIGHT", "COAT_DARK", "LEG", "PAW")}
COLOURS["BELLY"] = mix(base.BELLY, base.COAT, 0.5) * DARK
# the grizzled head: pale buff-grey faces with darker ones scattered through
HEAD_PALE = rgb(160, 146, 124)
HEAD_GRIZ = rgb(110, 90, 72)
WEB = rgb(78, 56, 44)  # the hind flippers' toes, dark where the otter's claws are pale
ACCENTS = base.ACCENTS

W = 1.10  # neck and head, wider

BODY = [(z, top, bot, w * 1.12, keel) for z, top, bot, w, keel in [
    (-0.200, 0.360, 0.148, 0.080, 0.50),
    (-0.160, 0.392, 0.124, 0.094, 0.52),
    (-0.120, 0.398, 0.110, 0.100, 0.58),  # the otter's dip behind the shoulders filled in
    (-0.070, 0.398, 0.106, 0.101, 0.62),
    (-0.020, 0.402, 0.112, 0.102, 0.64),
    (0.040, 0.410, 0.114, 0.104, 0.64),
    (0.090, 0.410, 0.108, 0.104, 0.60),
    (0.140, 0.402, 0.106, 0.100, 0.56),
    (0.190, 0.388, 0.122, 0.090, 0.52),
    (0.235, 0.360, 0.148, 0.074, 0.50),
    (0.270, 0.330, 0.180, 0.054, 0.50),
]]

NECK = [(z, crest, throat, w * W) for z, crest, throat, w in base.NECK]

HEAD_NOSE = np.array([0.0, 0.392, -0.440])  # a little shorter than the otter's -0.452
HEAD = [
    (0.05, (0.078 * W, 0.070, 0.086, 0.92, 1.00, 0.004, 0.80)),
    (0.20, (0.082 * W, 0.078, 0.087, 0.94, 1.02, 0.004, 0.80)),
    (0.35, (0.078 * W, 0.075, 0.084, 0.96, 1.02, 0.002, 0.78)),
    (0.50, (0.072 * W, 0.071, 0.078, 1.00, 1.00, 0.0, 0.74)),
    (0.63, (0.067 * W, 0.064, 0.073, 0.98, 1.00, 0.0, 0.70)),
    (0.76, (0.061 * W, 0.052, 0.068, 0.96, 0.98, 0.0, 0.66)),  # a blunt, deep muzzle
    (0.88, (0.050 * W, 0.030, 0.054, 0.94, 0.94, 0.0, 0.62)),
    # the tip no wider than the otter's: a wide one made a flat front that read as a gaping mouth
    (0.96, (0.030 * W, 0.012, 0.030, 0.92, 0.86, 0.0, 0.60)),
]

EAR_BASE = base.EAR_BASE * np.array([W, 1.0, 1.0])
EAR_TIP = base.EAR_TIP * np.array([W, 1.0, 1.0])

# big webbed hind feet: the foot rows wider and longer, reaching further forward
HIND = list(base.HIND)
HIND[5] = (0.090, 0.214, 0.008, 0.052, 0.098, 0.042)
HIND[6] = (0.090, 0.214, 0.0, 0.052, 0.104, 0.042)  # sole: toes at 0.110, heel at 0.256

TAIL = [  # shorter and flat: half-depth well under the half-width past the root
    ((0.0, 0.255, 0.250), 0.072, 0.080),
    ((0.0, 0.220, 0.290), 0.056, 0.072),
    ((0.0, 0.186, 0.322), 0.044, 0.064),
    ((0.0, 0.154, 0.350), 0.034, 0.056),
    ((0.0, 0.128, 0.377), 0.027, 0.048),
    ((0.0, 0.108, 0.402), 0.021, 0.039),
    ((0.0, 0.094, 0.425), 0.015, 0.028),
    ((0.0, 0.087, 0.444), 0.009, 0.015),
]


def grizzle(c, pale):
    """The pale head's grizzle, `pale` 0 to 1: buff with darker faces scattered through."""
    dark = 0.5 + 0.5 * hash3(np.asarray(c) * 41.3)
    griz = mix(HEAD_PALE, HEAD_GRIZ, 0.85 * dark * dark)
    return mix(base.COAT, griz, pale)


def face_colour(c):
    x, y, z = c
    s = base.head_s(z)
    ay = base.HEAD_BACK[1] + (base.HEAD_NOSE[1] - base.HEAD_BACK[1]) * s
    if s >= 0.91 and y > ay - 0.012 and abs(x) < 0.026:
        return base.NOSE
    if s > 0.70 and y < ay + 0.010:
        return mix(HEAD_PALE, base.CREAM, 0.4)  # the paler whiskered muzzle and chin
    return grizzle(c, 1.0)


def neck_pale(c):
    """How pale the neck and chest front are: full at the head, gone by the shoulders."""
    return smooth(-0.17, -0.26, c[2])


def neck(m, level):
    rows = base.NECK if level == 0 else [base.NECK[k] for k in (0, 2, 3)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(base.neck_half(a, w, a))]))

    def col(c, *_):
        if base.throat(c):
            return grizzle(c, 1.0) * 1.06  # the throat a shade lighter than the nape
        return grizzle(c, neck_pale(c))

    skin(m, rings, col, start="flat", end="flat", jitter=0.0015 if level == 0 else 0.0008, seed=1, organic=base.ORGANIC)


base_body_colour = base.body_colour


def body_colour(c, *_):
    """The otter's coat without its cream bib: a sea otter's chest is brown, and
    the pale of the head runs only a little way onto the chest's front."""
    x, y, z = c
    if z < -0.10 and base.throat(c):
        c = np.array([x, max(y, base.throat_line(z) + 0.001), z])  # colour it as the coat just above the bib
    col = base_body_colour(c)
    return mix(col, grizzle(c, 1.0), 0.6 * smooth(-0.16, -0.21, z) * smooth(0.18, 0.28, y))


base_leg = base.leg


def leg(m, level, side, fore, rest=False):
    if fore:
        return base_leg(m, level, side, fore, rest)
    return swapped(base, {"CLAW": WEB}, base_leg, m, level, side, fore, rest)


BONES = [{"ear_l": ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.01),
          "ear_r": ("ear_r", "head", tuple(EAR_BASE), 0.01)}.get(b[0], b) for b in base.BONES]

SWAP = dict(SCALE=SCALE, BODY=BODY, NECK=NECK, HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP,
            HIND=HIND, TAIL=TAIL, BONES=BONES, **COLOURS, face_colour=face_colour, neck=neck, body_colour=body_colour, leg=leg)


def build(level=0, head_turn=18.0, rest=False):
    """otter.build with this module's tables, colours and size, put back afterwards."""
    return swapped(base, SWAP, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
