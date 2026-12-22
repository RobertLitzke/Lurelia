"""Lion cub, traced from refs/lion_cub_sheet.jpeg (the user's four-view sheet).

The lion's juvenile form (library lion_juvenile, `like` lion_female, so the
cougar's rig). The voxel cub is the voxel lioness's size and the game draws
it at its juvenile scale (0.62), so the cub is traced at the lioness's 2.0 m
nose to rump, from the same nose position, at her SCALE: the sheet's cub
then stands with its back at her height (1.18-1.22 m against 1.20-1.24) on
shorter legs (belly 0.48 m against 0.57) under a much bigger, rounder head.

Built the way the lioness is: it imports the lion module and swaps its
tables and colours for the length of build(). Its own parts are a short
neck, a big round head with a short muzzle, big round eyes and big round
ears, thick legs on big paws, a thick tail with a small dark tip, and faint
brown spots on the flanks, belly and legs, painted by position.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import _cat  # noqa: E402
import lion as base  # noqa: E402
import lion_female as mother  # noqa: E402

NAME = "lion_juvenile"
TITLE = "Lion cub"
GAME_CREATURE = "lion_juvenile"
# The lioness's SCALE, so the rig's blends carry over unscaled (export.py
# reads them as game metres on the scaled model).
SCALE = mother.SCALE
HEAD_FOCUS = tuple(np.array([0.0, 1.25, -0.95]) * SCALE)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/lion_cub_sheet.jpeg", crop=(1500, 100, 2540, 785), nose_px=23, rump_px=820,
                 ground_px=670, nose_z=-1.15, length=2.0, floor_cut=630, bg="rows"),
    "top": dict(image="refs/lion_cub_sheet.jpeg", crop=(200, 960, 1260, 1340), nose_px=29, rump_px=875,
                mid_px=194, nose_z=-1.15, length=2.0, bg="rows"),
}

COLOURS = dict(
    COAT=rgb(210, 166, 108),
    COAT_TOP=rgb(198, 152, 94),
    BELLY=rgb(230, 210, 172),
    PAW=rgb(222, 190, 140),
    FACE=rgb(204, 154, 94),
    BROW=rgb(188, 138, 80),
    MUZZLE=rgb(234, 218, 184),
    CHIN=rgb(240, 230, 210),
    NOSE=rgb(86, 58, 48),
    DARK=rgb(62, 42, 30),
    TUFT=rgb(84, 62, 44),
)
CREAM = rgb(234, 218, 186)   # throat and chest
SPOT = rgb(158, 108, 62)     # the faint brown spots
SPOT_K = 0.8                 # how far a spot pulls the coat to SPOT
EAR_IN = rgb(96, 64, 44)     # the ear's dark inside, as the sheet paints it
ACCENTS = [COLOURS["NOSE"], COLOURS["DARK"], COLOURS["TUFT"], base.LID, base.EYE]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: the side columns, widths from the top view (a chubby cub)
    (-0.62, 1.12, 0.78, 0.16, 0.45),   # brisket, inside the neck
    (-0.55, 1.30, 0.63, 0.22, 0.36),
    (-0.46, 1.35, 0.56, 0.245, 0.30),  # under the shoulder mass
    (-0.36, 1.31, 0.51, 0.255, 0.32),
    (-0.24, 1.265, 0.495, 0.250, 0.38),  # the crease behind the shoulder
    (-0.10, 1.20, 0.50, 0.268, 0.48),  # ribs, full
    (0.04, 1.18, 0.49, 0.272, 0.50),
    (0.18, 1.195, 0.48, 0.255, 0.48),  # flank
    (0.32, 1.21, 0.52, 0.255, 0.45),
    (0.48, 1.22, 0.58, 0.285, 0.45),   # the haunch, as wide as the top view
    (0.64, 1.20, 0.64, 0.280, 0.45),
    (0.76, 1.15, 0.70, 0.235, 0.50),
    (0.85, 1.07, 0.75, 0.140, 0.55),
]

# faint spots, (z, y, radius) on the flank (mirrored), from the side panel's blotches
_rs = np.random.RandomState(11)
SPOTS = []
for _ in range(400):  # as many as fit with room between them
    z, y = _rs.uniform(-0.45, 0.78), _rs.uniform(0.58, 1.10)
    if all((z - a) ** 2 + (y - b) ** 2 > 0.13 ** 2 for a, b, _ in SPOTS):
        SPOTS.append((z, y, _rs.uniform(0.050, 0.065)))
BELLY_SPOTS = [(z, x, 0.055) for z in (-0.25, -0.05, 0.15, 0.35) for x in (0.08, 0.17)]
LEG_SPOTS = [(y, dz, 0.05) for y, dz in ((0.82, -0.05), (0.70, 0.06), (0.58, -0.04), (0.47, 0.05), (0.37, -0.03),
                                          (0.27, 0.05), (0.62, 0.10), (0.92, 0.06))]


def spot_at(pts):
    """How strongly a set of 2D spots covers a point: (a, b, radius) against (pa, pb)."""
    def f(pa, pb):
        best = 0.0
        for a, b, r in pts:
            d = math.hypot(pa - a, pb - b)
            best = max(best, smooth(r, r * 0.55, d))
        return best
    return f


flank_spot = spot_at(SPOTS)
belly_spot = spot_at(BELLY_SPOTS)
leg_spot = spot_at(LEG_SPOTS)


def body_colour(c, *_):
    y = c[1]
    col = mix(base.BELLY, base.COAT, smooth(0.56, 0.74, y))  # pale belly
    col = mix(col, base.COAT_TOP, smooth(1.08, 1.20, y))
    col = mix(col, CREAM, smooth(-0.40, -0.58, c[2]) * smooth(1.00, 0.85, y))  # the cream chest
    s = flank_spot(c[2], y) * smooth(0.06, 0.14, abs(c[0]))
    s = max(s, belly_spot(c[2], abs(c[0])) * smooth(0.62, 0.55, y) * 0.8)
    return mix(col, SPOT, SPOT_K * s)


# ------------------------------------------------------------------ neck


NECK = [  # z, crest, throat, half-width: the side columns; the top view's 0.21 behind the ears
    (-0.38, 1.30, 0.68, 0.22),   # inside the shoulders
    (-0.48, 1.40, 0.64, 0.215),
    (-0.57, 1.46, 0.70, 0.20),
    (-0.64, 1.50, 0.82, 0.185),
    (-0.72, 1.48, 1.00, 0.16),   # into the back of the head, inside its back ring
]
NECK_END = np.array([0.0, 1.27, -0.80])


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
        col = mix(CREAM, base.COAT, smooth(0.20, 0.45, f))  # cream down the throat and chest
        return mix(col, base.COAT_TOP, smooth(0.75, 0.95, f))

    skin(m, rings, col, start="flat", end=NECK_END, jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


# ------------------------------------------------------------------ head


# _cat.py's head in the cub's own proportions (its sheet): a tall round skull over a
# short muzzle, big eyes, big round ears
NOSE_AT = (0.0, 1.09, -1.15)
HEAD_PX = 0.00251
HEAD_PTS = _cat.shaped(x=1.36, y=1.72, z=1.20, down=1.10, muzzle=(0.92, 0.95, -4, 0), eyes=1.18, ruff=1.0)
EAR_PTS = _cat.ear_shaped(x=1.36, y=1.72, z=1.20, wide=1.30, tall=0.92)
EAR_BASE = _cat.ear_root(EAR_PTS, NOSE_AT, HEAD_PX)
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP = _cat.axis(NOSE_AT, HEAD_PX)
HEAD_OVER = dict(EAR_DEEP=EAR_IN, IRIS=rgb(116, 84, 48))
EYE_KW = dict(at=(0.05, 0.05), iris=0.80, pupil=0.50)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the near legs; the far ones stride (leg()).
# Thick legs on big paws (the front panel: forearm 0.24 m across, paws 0.26).


FORE = [
    (0.12, -0.36, 1.20, 0.06, 0.09, 0.09),     # top of the shoulder blade
    (0.195, -0.40, 1.00, 0.098, 0.16, 0.15),   # the shoulder mass
    (0.205, -0.44, 0.80, 0.100, 0.15, 0.14),   # point of the shoulder, upper arm
    (0.205, -0.33, 0.60, 0.100, 0.14, 0.15),   # elbow
    (0.200, -0.30, 0.43, 0.100, 0.125, 0.125),  # forearm
    (0.190, -0.30, 0.15, 0.088, 0.078, 0.072),  # wrist
    (0.190, -0.31, 0.085, 0.098, 0.095, 0.078),  # pastern
    (0.190, -0.33, 0.040, 0.118, 0.190, 0.090),  # the big paw
    (0.190, -0.34, 0.0, 0.114, 0.190, 0.088),    # sole
]

HIND = [
    (0.12, 0.50, 1.12, 0.06, 0.10, 0.10),      # hip
    (0.180, 0.58, 0.95, 0.100, 0.24, 0.22),    # the haunch, inside the rump's outline
    (0.190, 0.62, 0.76, 0.100, 0.22, 0.20),    # thigh
    (0.190, 0.67, 0.57, 0.090, 0.16, 0.15),    # stifle
    (0.185, 0.76, 0.44, 0.082, 0.13, 0.15),    # gaskin
    (0.180, 0.78, 0.31, 0.076, 0.11, 0.12),    # hock, pointed behind
    (0.180, 0.775, 0.13, 0.074, 0.10, 0.10),   # cannon
    (0.180, 0.77, 0.042, 0.100, 0.125, 0.110),  # paw
    (0.180, 0.77, 0.0, 0.098, 0.125, 0.108),    # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 2, 3, 4, 5, 7, 8) if fore else (0, 1, 2, 4, 5, 6, 7, 8)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand as painted: the fore forward, the hind further forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.16, 0.85)) if fore else ((0.0, 1.0) if side < 0 else (-0.29, 0.85))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides
            ca, sa = math.cos(ang), math.sin(ang)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)
    ys = [p[1] for p in path][::-1]
    zs = [p[2] for p in path][::-1]

    def col(c, i, j):
        if i >= n - 3:
            # pale paws, toe lines painted on the front
            front = (c[2] - path[-1][2]) < -0.12
            return mix(base.PAW, base.DARK, 0.35) if front and c[1] < 0.02 and j % 2 else base.PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.62), c[2]]))
        col = mix(mix(base.COAT, base.BELLY, 0.3), body_c, smooth(0.6, 0.9, c[1]))
        # faint spots down the outside of the leg, placed along its own centre line
        dz = c[2] - np.interp(c[1], ys, zs)
        out = smooth(0.0, 0.03, (abs(c[0]) - abs(np.interp(c[1], ys, [p[0] for p in path][::-1]))))
        return mix(col, SPOT, SPOT_K * 0.9 * leg_spot(c[1], dz) * out)

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.005 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line from inside the rump, hanging down and back to the tip; thick, as a cub's
    ((0.0, 1.07, 0.76), 0.056),
    ((0.0, 1.02, 0.86), 0.052),
    ((0.0, 0.87, 0.925), 0.047),
    ((0.0, 0.68, 0.955), 0.044),
    ((0.0, 0.53, 1.005), 0.043),
    ((0.0, 0.43, 1.085), 0.044),
    ((0.0, 0.375, 1.170), 0.048),
    ((0.0, 0.355, 1.235), 0.050),   # the small dark tip
]
TAIL_TIP = (0.0, 0.33, 1.31)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6, 7)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]

    def col(c, *_):
        return mix(base.COAT, base.TUFT, smooth(1.18, 1.24, c[2]))

    skin(m, rings, col, start="flat", end=TAIL_TIP, jitter=0.004 if level == 0 else 0.0, seed=7, organic=ORGANIC)


SWAP = dict(BODY=BODY, SCALE=SCALE, NOSE_AT=NOSE_AT, HEAD_PX=HEAD_PX, HEAD_PTS=HEAD_PTS, EAR_PTS=EAR_PTS, HEAD_OVER=HEAD_OVER, EYE_KW=EYE_KW, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}
# The lion's rig (the cougar's bones), the lioness's blends. Joints moved to
# the cub's tables: the neck joint low in the chest (a 1.3 rad drop then puts the nose 8 cm off the grass ahead of the paws), the head joint at the
# back of the skull, the elbows and hocks at the cub's.
BONES = [
    ("body", None, (0.0, 0.95, 0.0), 0.0),
    ("neck", "body", (0.0, 0.72, -0.44), 0.18),
    ("head", "neck", (0.0, 1.20, -0.72), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.20, 1.00, -0.40), 0.16),
    ("leg_fl_low", "leg_fl", (-0.205, 0.57, -0.32), 0.08),
    ("leg_hl", "body", (-0.18, 1.00, 0.56), 0.16),
    ("leg_hl_low", "leg_hl", (-0.18, 0.33, 0.80), 0.07),
    ("leg_fr", "body", (0.20, 1.00, -0.40), 0.16),
    ("leg_fr_low", "leg_fr", (0.205, 0.57, -0.32), 0.08),
    ("leg_hr", "body", (0.18, 1.00, 0.56), 0.16),
    ("leg_hr_low", "leg_hr", (0.18, 0.33, 0.80), 0.07),
    ("tail", "body", (0.0, 1.06, 0.80), 0.06),
]
FEED = {"feed_head": -0.30, "feed_crouch": 0.08}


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
        marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)),
                  ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
                  ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)),
                  ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
                  ("tail", "tail", tail, ())]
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
