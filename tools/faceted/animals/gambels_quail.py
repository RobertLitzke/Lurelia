"""Gambel's quail, a cock: the sparrow's bird (sparrow.py, the spotted towhee)
reshaped and recoloured for the library's `gambels_quail`, with no sheet (the
user's call, 2026-12-18: proceed without studies, adapting existing models).

The towhee is the nearest module by rig and habit: a ground bird on the
starling's bird rig (body, head, two-bone wings, tail, two one-bone legs, no
neck bone), with the neck skin tagged `head` under a low head joint so it
pecks the ground. Its tables are swapped for a quail's through
`_form.swapped`: a plump, round body wider and deeper than the towhee's, a
small round head on a short neck, a short stubby bill, a short drooping tail,
short legs, and short rounded wings. The forward-drooping topknot is a thin
faceted teardrop on a stalk from the forehead (`plume`), tagged `head`.

Colours after the entry: blue-grey breast and back, chestnut crown and flanks
streaked white, a black face and throat edged white, a black patch on a buff
belly, a black plume. The forms (gambels_quail_female, california_quail,
grey_partridge, ptarmigan) swap this module's colour names and flags.

Built in the towhee's traced frame (0.40 m bill tip to tail tip there) and
scaled to the voxel quail's length.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import sparrow as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, Model, full_ring, hash3, mix, path_frames, place, rgb, seat_eye, skin, surface_hit, unit  # noqa: E402,F401

NAME = "gambels_quail"
TITLE = "Gambel's quail"
GAME_CREATURE = "gambels_quail"
SCALE = 0.52  # 0.385 m traced -> 0.200 m, the voxel quail's 0.193
VOX_FLOOR = 3 * 0.0075  # the voxel quail's lowest voxel, game metres
FLY_TIP = 0.30  # the standing body's slope (about 0.18) and 0.12 more
FLY_HEAD = 0.1
FEED_HEAD = 1.50
SPAN_K = 1.0
CHORD_K = 1.30

# ---------------------------------------------------------------- colours
GREY = rgb(128, 132, 140)
GREY_DARK = rgb(98, 100, 108)
GREY_LIGHT = rgb(152, 156, 164)
BACK = rgb(120, 118, 116)       # the back and rump, a browner grey
BUFF = rgb(222, 206, 160)
BUFF_DARK = rgb(196, 176, 130)
CHESTNUT = rgb(146, 72, 44)
CHESTNUT_DARK = rgb(116, 56, 36)
WHITE = rgb(236, 234, 228)
BLACK = rgb(24, 22, 22)
CROWN = rgb(150, 74, 42)
WING_COL = rgb(120, 112, 104)
WING_DARK = rgb(92, 86, 80)
WING_EDGE = rgb(196, 180, 140)  # the buff edges of the tertials
UNDER = rgb(170, 168, 164)
TAIL_COL = rgb(110, 112, 118)
BILL = rgb(26, 24, 24)
BILL_RIDGE = rgb(64, 60, 58)
LEGS = rgb(120, 116, 112)
CLAW = rgb(60, 56, 54)
PLUME_COL = rgb(22, 20, 20)
EYE = rgb(10, 8, 8)
IRIS = rgb(40, 28, 24)
ACCENTS = [EYE]

# the cock's markings; the forms turn them off or swap them
FACE = "black"        # "black" (the cock's black face edged white) or "plain"
PATCH = BLACK         # the belly patch's colour, or None
SCALED = False        # the California's scaled belly
FLANK_STREAKS = True  # white streaks down the chestnut flanks
FACE_COL = None       # a plain face's colour (None: the head's grey)
THROAT = None         # a plain throat's colour (the partridge's orange), None for the breast's
PATCH_Y = 0.100       # the belly patch's top
CHEST = None          # a colour for the breast below the throat (the partridge's grey), None for GREY


def tone(c, seed):
    return hash3(np.asarray(c) * seed) * 0.5 + 0.5


# ---------------------------------------------------------------- shape (towhee frame)
# A round, plump body, wider and deeper than the towhee's; low on top at the
# front, where the neck skin makes the throat and nape.
BODY = [
    (-0.126, 0.210, 0.168, 0.026),
    (-0.114, 0.230, 0.130, 0.044),
    (-0.096, 0.244, 0.100, 0.060),
    (-0.068, 0.252, 0.075, 0.073),
    (-0.032, 0.254, 0.062, 0.079),
    (0.010, 0.244, 0.061, 0.078),
    (0.052, 0.220, 0.074, 0.066),
    (0.092, 0.186, 0.098, 0.042),
]
BODY_START = (0.0, 0.190, -0.132)
BODY_END = (0.0, 0.150, 0.108)
FAR_BODY = (0, 2, 4, 5, 7)

NECK = [  # y, middle z, front, back, half-width
    (0.160, -0.080, 0.030, 0.028, 0.032),
    (0.205, -0.098, 0.040, 0.036, 0.050),
    (0.238, -0.104, 0.040, 0.037, 0.048),
    (0.262, -0.100, 0.032, 0.040, 0.036),
]
FAR_NECK = (0, 2, 3)

HEAD_BACK = np.array([0.0, 0.264, -0.076])
HEAD_NOSE = np.array([0.0, 0.262, -0.142])  # the bill's base
HEAD = [  # s: half-width, above the axis, below it, brow. A small round head.
    (-0.12, (0.027, 0.013, 0.027, 0.88)),
    (0.04, (0.034, 0.024, 0.032, 0.84)),
    (0.34, (0.037, 0.032, 0.033, 0.80)),
    (0.68, (0.031, 0.029, 0.027, 0.82)),
    (1.00, (0.015, 0.016, 0.014, 0.96)),
]
FAR_HEAD = (0, 1, 2, 4)
EYE_S = 0.46
EYE_UP = 0.007
EYE_R = 0.0085

# A short, deep, down-curved bill.
BILL_PATH = [
    (-0.139, 0.2620, 0.0115, 0.0150),
    (-0.148, 0.2605, 0.0088, 0.0115),
    (-0.156, 0.2575, 0.0058, 0.0078),
    (-0.161, 0.2550, 0.0036, 0.0048),
]
BILL_TIP = np.array([0.0, 0.2515, -0.1645])

# A short tail, drooping from the rump.
TAIL = [
    (0.086, 0.160, 0.022, 0.012),
    (0.118, 0.148, 0.028, 0.006),
    (0.150, 0.134, 0.031, 0.004),
    (0.172, 0.124, 0.030, 0.003),
]
TAIL_ROUND = 0.010

# Short legs from the low belly.
HIP = np.array([0.026, 0.096, 0.012])
LEG = [
    (0.096, 0.026, 0.012, 0.015),
    (0.062, 0.030, 0.014, 0.0068),
    (0.034, 0.032, 0.002, 0.0054),
    (0.012, 0.034, -0.008, 0.0052),
]
LEG_FEATHER = 0.066
TOES = [(-0.40, 0.036), (0.0, 0.042), (0.38, 0.034)]

# Short, rounded wings: the towhee's planform, a little broader.
SHOULDER = np.array([0.040, 0.226, -0.070])
WING = [
    (0.040, -0.024, 0.088, 0.016),
    (0.080, -0.030, 0.094, 0.013),
    (0.120, -0.034, 0.094, 0.010),  # the wrist
    (0.178, -0.027, 0.085, 0.007),
    (0.226, -0.012, 0.068, 0.005),
    (0.252, -0.003, 0.056, 0.004),
]
FAR_WING = (0, 2, 3, 5)
FINGER_X = 0.240
FINGERS = [
    (0.004, (0.282, 0.014), 0.0110),
    (0.024, (0.282, 0.034), 0.0115),
    (0.044, (0.270, 0.052), 0.0105),
]
WRIST_X = WING[2][0]
WRIST_LEAD = WING[2][1]
HAND_X = 0.150

# The folded wing over the upper flank, the primaries ending on the rump.
FOLD_Z = [-0.068, -0.044, -0.018, 0.010, 0.040, 0.068, 0.092]
FOLD_TIP = np.array([0.020, 0.172, 0.126])


def wing_low(z):
    return float(np.interp(z, [-0.075, -0.050, -0.020, 0.030, 0.080, 0.120],
                           [0.220, 0.186, 0.168, 0.158, 0.158, 0.160]))


# A forward-drooping teardrop on a thin stalk from the forehead: (z, y) along
# its middle, and its half-depth there; thin across (PLUME_W).
PLUME = [
    (-0.104, 0.286, 0.0040),
    (-0.110, 0.306, 0.0042),
    (-0.120, 0.322, 0.0080),
    (-0.134, 0.330, 0.0135),
    (-0.150, 0.328, 0.0145),
    (-0.163, 0.318, 0.0100),
]
PLUME_TIP = (-0.170, 0.305)
PLUME_W = 0.0045


# ---------------------------------------------------------------- colour functions
def head_s_dy(c):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    return s, c[1] - (HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s)[1]


def neck_front(c):
    ys = [r[0] for r in NECK]
    return c[2] < float(np.interp(c[1], ys, [r[1] for r in NECK]))


def grey(c, seed):
    t = tone(c, seed)
    return mix(GREY, GREY_LIGHT if t > 0.7 else GREY_DARK, 0.35 * t)


def chest(c, seed):
    col = CHEST if CHEST is not None else GREY
    return mix(col, GREY_LIGHT if CHEST is None else col, 0.3 * tone(c, seed))


def flank(c):
    """Chestnut, streaked white along the feathers, the streaks slanting back."""
    z, y = c[2], c[1]
    if FLANK_STREAKS and ((z * 0.55 - y) * 34.0) % 1.0 < 0.30:
        return mix(WHITE, BUFF, 0.3)
    return mix(CHESTNUT, CHESTNUT_DARK, 0.4 * tone(c, 31.0))


def belly(c):
    z, y, x = c[2], c[1], abs(c[0])
    if PATCH is not None and -0.070 < z < 0.030 and y < PATCH_Y and x < 0.040 + (PATCH_Y - 0.100):
        return mix(PATCH, BLACK, 0.2 * tone(c, 17.0))
    if SCALED and tone(c, 41.0) > 0.55:  # the California's scaled belly: dark-edged buff
        return mix(BUFF, CHESTNUT_DARK, 0.55)
    return mix(BUFF, BUFF_DARK, 0.4 * tone(c, 17.0))


def body_colour(c, i, j):
    z, y, x = c[2], c[1], abs(c[0])
    spine = base.spine_at(z)[1]
    rel = x / max(base.body_width(z), 1e-3)
    if y > spine + 0.010:  # the back and rump
        return mix(BACK, GREY_DARK, 0.4 * tone(c, 23.0))
    if z < -0.064 and y > 0.110:  # the breast
        return chest(c, 23.0)
    if z > 0.060 and y < 0.130:  # the undertail coverts
        return mix(BUFF, CHESTNUT, 0.35 * tone(c, 19.0))
    if PATCH is not None and PATCH_Y > 0.100 and -0.070 < z < 0.030 and y < PATCH_Y and rel < 0.75:
        return belly(c)
    if rel < 0.62 + (0.15 - y) * 3.0 or y < 0.090:  # the belly between the flanks
        return belly(c)
    return flank(c)


def neck_colour(c, i, j):
    if neck_front(c):
        if FACE == "black" and c[1] > 0.232:  # the black throat
            return BLACK
        if FACE == "black" and c[1] > 0.218:  # the white band under it
            return WHITE
        if THROAT is not None and c[1] > 0.226:
            return mix(THROAT, FACE_COL or THROAT, 0.3 * tone(c, 27.0))
        return chest(c, 27.0)
    return mix(GREY, BACK, 0.5 * tone(c, 27.0))  # the nape


def head_colour(c, i, j):
    s, dy = head_s_dy(c)
    if FACE != "black":
        if dy > 0.018 and s > 0.05:  # a plain crown
            return mix(CROWN, BACK, 0.4 * tone(c, 29.0))
        col = FACE_COL if FACE_COL is not None else GREY
        return mix(col, GREY_LIGHT if FACE_COL is None else col, 0.3 * tone(c, 29.0))
    if dy > 0.020 and s < 0.70:  # the chestnut crown
        return mix(CROWN, CHESTNUT_DARK, 0.3 * tone(c, 29.0))
    if dy > 0.020:  # the black forehead
        return BLACK
    if dy > 0.011 and s > 0.10:  # the white line over the eye, round the crown
        return WHITE
    if s < 0.18 and dy > -0.020:  # the white edge behind the face, then the grey nape
        return WHITE if s > 0.06 else grey(c, 29.0)
    if s < 0.06:
        return grey(c, 29.0)
    return BLACK  # the black face and throat


def tail_colour(c, *_):
    return mix(TAIL_COL, GREY_DARK, 0.4 * tone(c, 29.0))


def upper_colour(c, f):
    x = abs(c[0])
    if x < HAND_X and f < 0.6:  # the coverts
        return mix(WING_COL, BACK, 0.4 * tone(c, 13.0))
    return mix(WING_COL, WING_DARK, 0.3 + 0.4 * tone(c, 13.0))


def lower_colour(c):
    return mix(UNDER, WING_COL, 0.4 * tone(c, 13.0))


def folded_colour(c, outer, j, n):
    if not outer:
        return WING_DARK
    if j == n - 1 and -0.010 < c[2] < 0.080:  # the buff-edged tertials
        return mix(WING_EDGE, WING_COL, 0.3)
    if c[2] > 0.080:  # the primaries' tips
        return WING_DARK
    return mix(WING_COL, BACK, 0.5 * tone(c, 11.0))


def head(m, level):
    """The towhee's head with a plain dark eye: a six-point almond seated on the
    face and fanned to its middle (no iris ring), as the coyote-v3 rules ask."""
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    hat = base.head_at
    path = [hat(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(base.head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, base.head_colour, start=hat(-0.24), end=hat(1.0) + fr[-1][0] * 0.004,
         jitter=0.0, seed=2, organic=0.6 * base.ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([hat(EYE_S - 0.02), hat(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.50 + v * 0.05)
        c0 = hat(EYE_S) + v * EYE_UP
        ray = unit(u * side + t * 0.45)
        c, n = surface_hit(HV, HT, c0 + ray * 0.3, -ray)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R * 1.1, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.9)
                for q in range(n_lid)]
        _, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0006)
        skin(m, [lid], lambda *_: EYE, end=lid.mean(0) + o * 0.0015)
    return t, u, v


def leg(m, level, side):
    """A feathered thigh in the belly and a short grey tarsus, three toes forward:
    four-sided rings and plain three-sided toes, clawed by colour."""
    rows = [LEG[i] for i in (0, 1, 3)]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, base.poly(4, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        return mix(BUFF, BACK, 0.3) if c[1] > LEG_FEATHER else LEGS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.012, end=foot - UP * 0.005)
    for ang, ln in TOES if level == 0 else TOES[1:2]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        b0 = np.array([foot[0], 0.005, foot[2]])
        p0 = b0 + d * 0.004
        tipp = b0 + d * ln - UP * 0.004
        fr2 = path_frames([p0, tipp], lateral=UP)
        ring = place(p0, fr2[0][1], fr2[0][2], base.poly(3, 0.0036, 0.0036, math.pi / 2))
        skin(m, [ring], lambda c, i, j: CLAW if (np.asarray(c) - b0) @ d > ln * 0.7 else LEGS, start="flat", end=tipp)


def plume_colour(c, *_):
    return mix(PLUME_COL, BLACK, 0.3 * tone(c, 7.0))


def plume(m, level):
    if not PLUME:
        return
    rows = PLUME if level == 0 else [PLUME[i] for i in (0, 2, 4)]
    path = [np.array([0.0, y, z]) for z, y, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring([(0, h), (PLUME_W, 0.0), (0, -h)]))
             for p, (t, u, v), (_, _, h) in zip(path, fr, rows)]
    skin(m, rings, plume_colour, start="flat", end=np.array([0.0, PLUME_TIP[1], PLUME_TIP[0]]))


_BASE_MARKS = base.marks


def marks():
    return _BASE_MARKS() + [("plume", "head", plume, ())]


# ---------------------------------------------------------------- the swap
TABLES = ("BODY", "BODY_START", "BODY_END", "FAR_BODY", "NECK", "FAR_NECK", "HEAD_BACK", "HEAD_NOSE",
          "HEAD", "FAR_HEAD", "EYE_S", "EYE_UP", "EYE_R", "BILL_PATH", "BILL_TIP", "TAIL", "TAIL_ROUND", "HIP",
          "LEG", "LEG_FEATHER", "TOES", "SHOULDER", "WING", "FAR_WING", "FINGER_X", "FINGERS", "WRIST_X",
          "WRIST_LEAD", "HAND_X", "FOLD_Z", "FOLD_TIP", "wing_low", "FLY_TIP", "SPAN_K", "CHORD_K", "SCALE")
COLOURS = ("BILL", "BILL_RIDGE", "LEGS", "CLAW", "IRIS", "EYE")
FUNCS = ("head", "leg", "body_colour", "neck_colour", "head_colour", "tail_colour", "upper_colour", "lower_colour",
         "folded_colour", "marks")

HEAD_JOINT = (0.0, 0.112, -0.058)


def _shape(g):
    """The shape swaps from the module `g` (this one or a form's), as it stands now."""
    d = {n: getattr(g, n) for n in TABLES}
    d["FLOOR"] = g.VOX_FLOOR / g.SCALE
    d["SPOTS"] = []
    d["INK"] = g.WING_DARK  # the spread wing's finger tops
    d["SLATE"] = g.WING_COL
    d["BUFF"] = g.BUFF
    d["RUF_DARK"] = g.BACK  # the feathered thigh's colour mixes BUFF with this
    return d


def wrist(side):
    """At mid-chord a little outside the wrist's row (pileated_woodpecker.py): on
    the leading edge, the inner wing's faces went to the tip bone."""
    k = [r[0] for r in base.WING].index(base.WRIST_X)
    lead, trail = base.WING[k][1], base.WING[k][2]
    return base.wing_point(side, base.WRIST_X + 0.004, 0.0, (lead + trail) / 2)


def _rig(g, d):
    """BONES and WING_FOLD for the shape `d`: wrist() and fold_angles() read the swapped tables."""
    def make():
        return [
            ("body", None, (0.0, 0.168, -0.010), 0.0),
            ("head", "body", g.HEAD_JOINT, 0.030 * g.SCALE / 0.85),
            ("wing_l", "body", tuple(g.SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.013 * g.SCALE / 0.85),
            ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.017 * g.SCALE / 0.85),
            ("wing_r", "body", tuple(g.SHOULDER), 0.013 * g.SCALE / 0.85),
            ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.017 * g.SCALE / 0.85),
            ("tail", "body", (0.0, 0.160, 0.084), 0.013 * g.SCALE / 0.85),
            ("leg_l", "body", tuple(g.HIP * np.array([-1.0, 1.0, 1.0])), 0.013 * g.SCALE / 0.85),
            ("leg_r", "body", tuple(g.HIP), 0.013 * g.SCALE / 0.85),
        ], base.fold_angles()
    return swapped(base, d, make)


def swaps(g=None):
    g = g or sys.modules[__name__]
    d = _shape(g)
    d.update({n: getattr(g, n) for n in COLOURS})
    d.update({n: getattr(g, n) for n in FUNCS})
    bones, fold = _rig(g, d)
    d["BONES"], d["WING_FOLD"] = bones, fold
    return d


BONES, WING_FOLD = _rig(sys.modules[__name__], _shape(sys.modules[__name__]))
FEED = {"fly_tip": FLY_TIP, "feed_head": FEED_HEAD, "fly_head": FLY_HEAD}
CARRY = []
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FLOOR = VOX_FLOOR / SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.262 + FLOOR, -0.110]) * SCALE)
# for views.py's eye.png: the eye as built, the floor lift included
HEAD_BACK_V = HEAD_BACK + np.array([0.0, FLOOR, 0.0])


def build(*a, **k):
    return swapped(base, swaps(), base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, swaps(), base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, swaps(), base.pose_wings, *a, **k)


def head_at(s):
    """views.py's eye.png: the head axis as built, lifted by the floor."""
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s + np.array([0.0, VOX_FLOOR / SCALE, 0.0])


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
