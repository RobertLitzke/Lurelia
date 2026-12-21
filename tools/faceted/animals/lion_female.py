"""Lioness, traced from refs/lioness_sheet.jpg (the user's four-view sheet).

The lion's female form (library lion_female). Traced at 2.0 m nose to rump,
her body and legs came out within a few centimetres of the lion's (back
1.20-1.24 m against 1.24-1.27, belly 0.57, legs in the same places), so she
takes the lion's body, legs and tail, a little lower and sleeker, with her
own parts: a plain neck where he has the mane, cream down the throat and
chest, a smaller head with a shorter muzzle, bigger round ears, and a
shorter tail. Like the recoloured forms she swaps the lion module's tables
and colours for the length of build().
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import lion as base  # noqa: E402

NAME = "lion_female"
TITLE = "Lioness"
GAME_CREATURE = "lion_female"
# The same SCALE as the lion: she is 1.84 m nose to rump against his 2.0,
# as the voxel forms are (1.24 against 1.35).
SCALE = base.SCALE
HEAD_FOCUS = tuple(np.array([0.0, 1.28, -0.95]) * SCALE)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/lioness_sheet.jpg", crop=(1080, 80, 1860, 580), nose_px=43, rump_px=656,
                 ground_px=488, nose_z=-1.15, length=2.0, floor_cut=470),
    "top": dict(image="refs/lioness_sheet.jpg", crop=(150, 740, 960, 1000), nose_px=21, rump_px=636,
                mid_px=110, nose_z=-1.15, length=2.0, bg="rows"),
}

COLOURS = dict(
    COAT=rgb(208, 166, 108),
    COAT_TOP=rgb(198, 154, 98),
    BELLY=rgb(230, 210, 170),
    PAW=rgb(224, 198, 152),
    FACE=rgb(206, 160, 102),
    BROW=rgb(192, 146, 90),
    MUZZLE=rgb(232, 210, 168),
    CHIN=rgb(240, 232, 214),
    NOSE=rgb(122, 78, 68),
    DARK=rgb(60, 42, 30),
    TUFT=rgb(70, 50, 34),
)
CREAM = rgb(232, 216, 184)  # throat and chest
ACCENTS = [COLOURS["NOSE"], COLOURS["DARK"], COLOURS["TUFT"], base.LID, base.EYE]

# her body: the lion's rings, the back 3 cm lower behind the shoulders, a
# little narrower
BODY = [(z, top - (0.03 if z > -0.40 else 0.0), bot, w * 0.95, k) for z, top, bot, w, k in base.BODY]
# (the shoulder rows tucked in: without the mane over them they stood out as a plank)
# (the top rows lowered with her back, or they stood above it as plates)
FORE = [(x * (0.86 if y > 0.8 else 0.95), z + 0.01, y - (0.04 if y > 1.1 else 0.0), w * 0.92, f * 0.92, b * 0.92)
        for x, z, y, w, f, b in base.FORE]
HIND = [(x * 0.97, z - 0.02, y - (0.06 if y > 1.1 else 0.04 if y > 0.9 else 0.0), w * 0.92, f * 0.92, b * 0.92)
        for x, z, y, w, f, b in base.HIND]
# the tail: the same root, a shorter hang to the tuft at z 1.16
TAIL = [  # rooted deep in the rump and turning down in a smooth curve: a ring on the
    # rump's surface, then a sharp bend, read as a separate stub
    ((0.0, 1.00, 0.70), 0.050),
    ((0.0, 0.975, 0.80), 0.044),
    ((0.0, 0.930, 0.852), 0.038),
    ((0.0, 0.860, 0.875), 0.034),
]
TAIL += [((0.0, y, 0.85 + (z - 0.85) * 0.72 if z > 0.85 else z), w * 0.92) for (_, y, z), w in base.TAIL[3:]]
TAIL_TIP = (0.0, 0.29, 1.17)

HEAD_BACK = np.array([0.0, 1.30, -0.74])
HEAD_NOSE = np.array([0.0, 1.16, -1.15])
HEAD = [  # s: half-width, above the axis, below it, brow, jaw, flat top: from the side columns and the front panel.
    # Narrower than his; flat across the top with a corner at the brow, a
    # straight line from the ears to the nose, a deep square jaw and chin
    (0.00, (0.088, 0.125, 0.130, 0.95, 1.00, 0.90)),
    (0.14, (0.104, 0.150, 0.158, 0.98, 1.02, 0.90)),
    (0.28, (0.110, 0.160, 0.175, 1.02, 1.04, 0.90)),   # the cheeks
    (0.42, (0.108, 0.164, 0.182, 1.06, 1.04, 0.90)),
    (0.55, (0.098, 0.158, 0.185, 1.08, 1.02, 0.86)),   # the brow over the eyes
    (0.65, (0.086, 0.138, 0.182, 1.00, 1.02, 0.70)),
    (0.75, (0.080, 0.112, 0.176, 0.95, 1.02, 0.60)),   # the square muzzle, a long straight bridge
    (0.85, (0.075, 0.085, 0.166, 0.92, 1.00, 0.58)),
    (0.93, (0.066, 0.062, 0.140, 0.90, 0.98, 0.60)),   # the chin, deep and square
    (1.00, (0.046, 0.036, 0.095, 0.90, 0.95, 0.60)),
]
EAR_BASE = np.array([0.080, 1.39, -0.83])
EAR_TIP = np.array([0.118, 1.515, -0.85])

NECK = [  # z, crest, throat, half-width: from the side columns; the top view's 0.17-0.18
    (-0.40, 1.30, 0.62, 0.20),   # inside the shoulders
    (-0.52, 1.35, 0.60, 0.185),
    (-0.62, 1.40, 0.74, 0.165),
    (-0.70, 1.44, 0.90, 0.145),
    (-0.77, 1.45, 0.99, 0.125),  # into the back of the head
]
NECK_END = np.array([0.0, 1.27, -0.82])


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        half = base.mane_half(a, w, a)
        if level:
            half = [half[q] for q in (0, 2, 4, 6, 7)]
        rings.append(np.array([(x, (top + bot) / 2 + y, z) for x, y in full_ring(half)]))
    zs = [z for z, *_ in NECK][::-1]

    def col(c, *_):
        lo = np.interp(c[2], zs, [b for _, _, b, _ in NECK][::-1])
        hi = np.interp(c[2], zs, [t for _, t, _, _ in NECK][::-1])
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        col = mix(CREAM, base.COAT, smooth(0.18, 0.40, f))  # cream down the throat and chest
        return mix(col, base.COAT_TOP, smooth(0.75, 0.95, f))

    skin(m, rings, col, start="flat", end=NECK_END, jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


def body_colour(c, *_):
    col = base_body_colour(c)
    # her cream chest, between the fore legs
    return mix(col, CREAM, smooth(-0.40, -0.58, c[2]) * smooth(1.00, 0.85, c[1]))


base_body_colour = base.body_colour
SWAP = dict(BODY=BODY, FORE=FORE, HIND=HIND, TAIL=TAIL, TAIL_TIP=TAIL_TIP, HEAD_BACK=HEAD_BACK,
            HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, EYE_SIZE=(0.032, 0.021), EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP, SCALE=SCALE, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}
# The lion's rig (the cougar's bones). With no mane she feeds like the
# coyote and the bear: the neck joint low at the withers, the head joint at
# the back of the skull.
BONES = [(b, p, j, L) for b, p, j, L in base.BONES]
BONES = [{"neck": ("neck", "body", (0.0, 1.04, -0.46), 0.18),
          "head": ("head", "neck", (0.0, 1.28, -0.76), 0.08),
          "ear_l": ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
          "ear_r": ("ear_r", "head", tuple(EAR_BASE), 0.03)}.get(b[0], b) for b in BONES]
FEED = {"feed_head": -0.25, "feed_crouch": 0.08}


def build(level=0, head_turn=18.0, rest=False):
    if rest:
        head_turn = 0.0
    keep = {k: getattr(base, k) for k in SWAP}
    keep_bc = base.body_colour
    for k, v in SWAP.items():
        setattr(base, k, v)
    base.body_colour = body_colour
    try:
        m = Model()
        marks = [("body", "body", base.body, ())]
        marks += [("neck", "neck+head", neck, ()), ("head", "head", base.head, ()),
                  ("ear_l", "ear_l", base.ear, (-1,)), ("ear_r", "ear_r", base.ear, (1,))]
        marks += [("fore_l", "leg_fl+leg_fl_low", base.leg, (-1, True, rest)),
                  ("fore_r", "leg_fr+leg_fr_low", base.leg, (1, True, rest)),
                  ("hind_l", "leg_hl+leg_hl_low", base.leg, (-1, False, rest)),
                  ("hind_r", "leg_hr+leg_hr_low", base.leg, (1, False, rest)),
                  ("tail", "tail", base.tail, ())]
        for name, tag, fn, args in marks:
            a = m.nv
            m.tag = tag
            fn(m, level, *args)
            RANGES[name] = (a, m.nv)
        V, T, C = m.arrays()
        if head_turn:
            V = base.turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    finally:
        for k, v in keep.items():
            setattr(base, k, v)
        base.body_colour = keep_bc
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
