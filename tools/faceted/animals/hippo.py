"""Common hippopotamus, traced from refs/hippo_sheet.jpg (the user's second four-view sheet, 2026-12-18;
the first, refs/hippo_sheet.jpeg, drew a taller back and head).

Built on the tapir's code (tapir.py, from the boar) with the capybara's barrel and
the bison's two-bone legs: a deep grey barrel on short stumpy legs with four toes, a
short thick neck, a huge squared muzzle with nostril knobs on top, bulging eye knobs
on the top corners of the head and tiny round ears behind them, so eyes, ears and
nostrils clear the water first. The skin is pinkish grey, pink round the eyes and
ears, down the cheeks and jaw and in the folds of the neck. A flat tail ends in a
bristle tuft. Traced at 3.5 m nose to rump, 1.86 m at the back.

The hippo's rig (library/creatures/hippo.json) has a neck, a head, two ear bones,
two-bone legs and a tail.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "hippo"
TITLE = "Hippopotamus"
GAME_CREATURE = "hippo"
REFS = {
    "side": dict(image="refs/hippo_sheet.jpg", crop=(980, 130, 1870, 590), nose_px=18, rump_px=824,
                 ground_px=440, nose_z=-2.17, length=3.5, floor_cut=405),
    # widths only. The body's colour is the backdrop's, so the mask is the panel's upper outline
    # (its first dark stroke from the top) mirrored about the dorsal line, row 212
    "top": dict(image="refs/hippo_sheet.jpg", crop=(120, 640, 980, 1000), nose_px=23, rump_px=800, mid_px=212,
                nose_z=-2.17, length=3.5, mask="refs/hippo_top_mask.png"),
}
# The voxel hippo is 3.84 m nose to rump and 1.95 m at the back; the sheet's is shorter
# for its height (3.5 m long, 1.86 m at the back). 1.05 makes it 3.68 m long and 1.95 m at the
# back, the voxel's height.
SCALE = 1.05
HEAD_FOCUS = (0.0, 1.38 * SCALE, -1.70 * SCALE)

ORGANIC = 1.0

COAT = rgb(124, 108, 102)      # the grey-brown of the back and flanks
COAT_TOP = rgb(140, 128, 124)
COAT_LOW = rgb(124, 92, 82)    # the coppery lower flank
BELLY = rgb(128, 92, 82)
PINK = rgb(166, 116, 98)       # eyes, ears, cheeks, jaw and folds
FOLD = rgb(152, 100, 86)       # the deep pink in a crease
FACE = rgb(128, 110, 104)
CROWN = rgb(114, 101, 98)
MUZZLE = rgb(132, 116, 110)
SNOUT = rgb(112, 94, 90)       # the front of the muzzle
NOSTRIL = rgb(58, 44, 40)
JAW = rgb(142, 108, 94)
EYE = rgb(18, 13, 11)
LEG = rgb(108, 88, 82)
TOE = rgb(142, 116, 106)       # the pale toes, rounded at the front of each foot
EAR_IN = rgb(118, 68, 58)
TAIL = rgb(110, 94, 88)
TUFT = rgb(78, 63, 59)
ACCENTS = [EYE, NOSTRIL, TOE, TUFT]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side columns between the legs, widths from the top and front panels
    (-0.90, 1.52, 0.95, 0.40, 0.50),    # inside the neck: the front kept low, so the neck skin makes the withers
    (-0.80, 1.65, 0.62, 0.50, 0.55),    # chest front, over the fore legs
    (-0.62, 1.77, 0.52, 0.60, 0.62),
    (-0.15, 1.78, 0.49, 0.635, 0.70),   # the crease behind the shoulder
    (0.12, 1.82, 0.46, 0.685, 0.72),    # ribs
    (0.58, 1.82, 0.52, 0.60, 0.70),     # flank, before the haunch
    (0.82, 1.78, 0.60, 0.58, 0.66),     # haunch, over the hind legs
    (1.02, 1.69, 0.72, 0.52, 0.60),
    (1.17, 1.60, 0.84, 0.43, 0.56),
    (1.28, 1.49, 0.94, 0.32, 0.52),
    (1.35, 1.37, 1.04, 0.17, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad rounded back, a deep barrel widest low, a round belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.46 * w, top - 0.03 * d), (0.84 * w, top - 0.17 * d), (w, top - 0.47 * d),
                (0.93 * w, top - 0.74 * d), (keel * w, top - 0.95 * d), (0, bot)]
    return [(0, top), (0.76 * w, top - 0.10 * d), (w, top - 0.47 * d), (keel * w, top - 0.92 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.55, 1.80, c[1]))
    col = mix(col, COAT_LOW, 0.85 * smooth(1.15, 0.85, c[1]))
    col = mix(col, BELLY, smooth(0.80, 0.62, c[1]))
    # a pink fold behind the neck, where the sheet paints one down the shoulder
    col = mix(col, FOLD, 0.55 * smooth(0.10, 0.0, abs(c[2] + 0.70)) * smooth(1.70, 1.40, c[1]))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 2, 3, 4, 6, 8, 9, 10)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))])
             for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.22, -0.95), end=(0, 1.21, 1.38),
         jitter=0.007 if level == 0 else 0.004, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head
    (-0.48, 1.74, 0.88, 0.50),          # inside the withers, under the body's skin
    (-0.78, 1.78, 0.74, 0.49),
    (-0.96, 1.79, 0.72, 0.45),
    (-1.12, 1.78, 0.78, 0.41),
]


def neck_half(top, bot, w):
    """A broad rounded crest, full sides, folds of throat."""
    d = top - bot
    return [(0.0, top), (w * 0.70, top - 0.06 * d), (w, top - 0.42 * d), (w * 0.92, top - 0.75 * d),
            (w * 0.50, top - 0.96 * d), (0.0, bot)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 1, 3)]
    rings = [np.array([(x, y, z) for x, y in full_ring(neck_half(top, bot, w))]) for z, top, bot, w in rows]

    def col(c, *_):
        col = mix(COAT, COAT_TOP, smooth(1.55, 1.80, c[1]))
        col = mix(col, PINK, 0.75 * smooth(1.40, 1.10, c[1]))  # the pink folds of the throat
        return col

    skin(m, rings, col, start="flat", end=(0, 1.32, -1.16), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


# The head's rows are upright slices along z, as the side columns are: (z, top, bottom,
# half-width, brow, jaw). Heights from the side view's outline, widths from the top and
# front panels (the front panel is 4% larger than the side).
HEAD = [
    (-1.02, 1.76, 0.76, 0.40, 0.80, 0.80),   # inside the neck
    (-1.22, 1.79, 0.82, 0.42, 0.72, 0.86),   # jowls, under the ears
    (-1.42, 1.77, 0.90, 0.42, 0.84, 0.88),   # cheeks; the eye knobs rise in front
    (-1.60, 1.69, 0.89, 0.35, 1.00, 0.90),   # the eyes on their knobs
    (-1.76, 1.59, 0.82, 0.30, 0.92, 0.90),   # the bridge narrows before the eyes
    (-1.90, 1.41, 0.82, 0.33, 0.96, 0.94),   # the muzzle, square
    (-2.03, 1.30, 0.86, 0.335, 0.97, 0.94),  # the nostril knobs on top
    (-2.13, 1.24, 0.94, 0.29, 0.94, 0.92),   # the blunt front
]
NOSE_TIP = np.array([0.0, 1.10, -2.185])
KNOB_Z = -1.60     # the eye knobs stand above the crown's corners here
NARIS = (0.14, -2.07)  # the nostrils: x either side, z


def head_half(top, bot, w, brow, jaw, knob):
    """Top, bridge, brow corner (the eye knob), eye line, cheek, jaw, chin: a flat broad top over a
    deep square face."""
    h = top - bot
    return [(0, top), (0.55 * w, top + knob * 0.6 - 0.01 * h), (brow * w, top + knob - 0.10 * h),
            (w, top - 0.36 * h), (0.98 * w, top - 0.66 * h), (jaw * w, top - 0.92 * h), (0, bot)]


def head_half_far(top, bot, w, brow, jaw, knob):
    h = top - bot
    return [(0, top), (brow * w, top + knob - 0.08 * h), (w, top - 0.40 * h), (jaw * w, top - 0.90 * h), (0, bot)]


EYE_AT = (-1.56, 1.51)  # z, y: the side view's eye
EYE_X = 0.27  # the front panel's eye, at the side panel's scale
# views.py's eye.png reads the eye off a head axis: a level one at the eye's height
HEAD_BACK = np.array([0.0, 1.51, -1.02])
HEAD_NOSE = np.array([0.0, 1.51, -2.17])
EYE_S = (EYE_AT[0] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_colour(c, *_):
    x, y, z = abs(c[0]), c[1], c[2]
    col = mix(CROWN, FACE, smooth(1.72, 1.55, y))
    col = mix(col, MUZZLE, smooth(-1.70, -1.82, z))
    # pink cheeks from below the eye down to the jowls, and the jaw
    cheek = smooth(-1.62, -1.48, z) * smooth(-1.0, -1.15, z) * smooth(1.46, 1.32, y) * smooth(0.86, 0.96, y)
    col = mix(col, PINK, 0.7 * cheek)
    col = mix(col, JAW, smooth(0.98, 0.90, y) * smooth(-1.30, -1.45, z))
    # pink round the eye knob
    d = math.hypot(z - EYE_AT[0], y - EYE_AT[1])
    col = mix(col, PINK, 0.8 * smooth(0.13, 0.06, d) * smooth(0.22, 0.30, x))
    if z < -2.09:
        col = mix(col, SNOUT, 0.8)
    return col


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 4, 5, 7)]
    half = head_half if level == 0 else head_half_far
    rings = []
    for z, top, bot, w, brow, jaw in rows:
        knob = 0.085 * smooth(0.16, 0.0, abs(z - KNOB_Z))
        rings.append(np.array([(x, y, z) for x, y in full_ring(half(top, bot, w, brow, jaw, knob))]))
    skin(m, rings, head_colour, start=(0, 1.30, -0.96), end=NOSE_TIP, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    n_lid = 6 if level == 0 else 4
    fwd = np.array([0.0, 0.0, -1.0])
    for sx in (-1.0, 1.0):
        out = np.array([sx, 0.0, 0.0])
        # on the face's corner under the knob, where the front panel shows them: cast in from
        # out, ahead and a little above
        c0 = np.array([sx * EYE_X, EYE_AT[1], EYE_AT[0]])
        d = unit(out * 0.75 + fwd * 0.55 + UP * 0.2)
        c, nn = surface_hit(HV, HT, c0 + d * 1.0, -d)
        look = unit(out * 0.7 + fwd * 0.55 + UP * 0.25)
        o = unit(nn * 0.5 + look * 0.5)
        tt = unit(fwd - o * (fwd @ o))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.050, y * 0.031 - 0.004 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.003, depth=0.005)
        # one closed shell: the skirt from under the face up to the lid, then the eye sunk inside it
        skin(m, [outer, lid], lambda c, i, j: PINK * 0.8 if i <= 0 else EYE, start="flat", end=ball)

    # the nostril knobs on top of the muzzle's front, each a raised rim round a dark slit
    n_n = 5 if level == 0 else 4
    for sx in (-1.0, 1.0):
        c0 = np.array([sx * NARIS[0], 1.1, NARIS[1]])
        c, nn = surface_hit(HV, HT, c0 + UP * 1.0, -UP)
        o = unit(UP * 0.75 + fwd * 0.65)
        tt = unit(np.array([sx, 0.0, 0.0]) - o * o[0] * sx)
        vv = unit(np.cross(o, tt))
        if vv @ fwd < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_n) * 0.050, math.sin(2 * math.pi * q / n_n) * 0.034) for q in range(n_n)]
        outer, lid, hole = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.022, sink=0.004, depth=0.018)
        skin(m, [outer, lid], lambda c, i, j: SNOUT if i <= 0 else NOSTRIL, start="flat", end=hole)


EAR_BASE = np.array([0.27, 1.73, -1.28])
EAR_TIP = np.array([0.35, 1.86, -1.25])  # front panel: tips at +-0.37, 1.86 up; side: over the jowls


def ear(m, level, side):
    """Tiny and round, out from the back corners of the crown, the hollow forward and out, pink inside."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.6 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.45, 0.035, 0.025), (0.15, 0.065, 0.034), (0.60, 0.072, 0.030), (0.92, 0.046, 0.018)]
    rows = [rows[i] for i in (0, 2, 3)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j in (0, 1, 2) and 0.08 < f < 0.95 else mix(CROWN, PINK, 0.4)

    skin(m, rings, col, start="flat", end=base + axis * L * 1.04)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.34, -0.62, 1.20, 0.16, 0.20, 0.20),    # top of the shoulder, inside the body
    (0.38, -0.63, 0.88, 0.18, 0.24, 0.22),    # shoulder mass
    (0.36, -0.64, 0.58, 0.17, 0.22, 0.20),    # elbow, under the belly line
    (0.33, -0.64, 0.40, 0.16, 0.21, 0.20),    # forearm
    (0.32, -0.65, 0.22, 0.15, 0.20, 0.19),    # knee (the wrist)
    (0.32, -0.66, 0.08, 0.17, 0.23, 0.19),    # foot, the toes spread
    (0.32, -0.67, 0.0, 0.17, 0.23, 0.18),     # sole
]


HIND = [
    (0.32, 1.00, 1.25, 0.15, 0.22, 0.22),     # hip, inside the body
    (0.36, 1.04, 0.92, 0.17, 0.27, 0.24),     # haunch
    (0.35, 1.12, 0.60, 0.16, 0.22, 0.20),     # stifle
    (0.33, 1.15, 0.42, 0.15, 0.18, 0.18),     # gaskin
    (0.32, 1.13, 0.24, 0.13, 0.13, 0.13),     # hock
    (0.32, 1.10, 0.08, 0.15, 0.17, 0.15),     # foot
    (0.32, 1.10, 0.0, 0.15, 0.17, 0.14),      # sole
]
LOW_Y = (0.31, 0.33)  # the lower leg bones' joints (fore, hind): between the forearm and the knee, gaskin and hock


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    # the same rows either side of the lower joint at both levels
    keep = range(len(rows)) if level == 0 else (0, 2, 3, 4, 5, 6)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward, as the sheet draws them
    stride, top = ((0.0, 1.0) if side < 0 else (-0.14, 1.2)) if fore else ((0.0, 1.0) if side < 0 else (-0.38, 1.2))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    zf = path[-1][2]

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.07 and c[2] < zf - 0.05:
            return TOE  # the toes, rounded at the front of the foot
        col = mix(LEG, body_colour(c), smooth(0.55, 0.85, c[1]))
        # pink creases at the knee and over the toes
        return mix(col, PINK, 0.45 * smooth(0.05, 0.0, abs(c[1] - (0.24 if fore else 0.26))))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Flat from side to side, rooted inside the rump, hanging close behind it, a bristle tuft at the end."""
    path = [(0, 1.50, 1.24), (0, 1.46, 1.35), (0, 1.32, 1.42), (0, 1.12, 1.46), (0, 1.00, 1.475)]
    deep = (0.06, 0.05, 0.04, 0.032, 0.05)   # side view: the paddle's depth, the tuft flaring
    thick = (0.035, 0.026, 0.018, 0.014, 0.016)
    keep = (0, 2, 4)
    path, deep, thick = [path[i] for i in keep], [deep[i] for i in keep], [thick[i] for i in keep]
    path = [np.array(p, float) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = []
    for p, (t, u, v), d, th in zip(path, fr, deep, thick):
        rings.append(place(p, u, v, [(0, d), (th, 0), (0, -d), (-th, 0)]))
    n = len(rings)

    def col(c, i, j):
        return TUFT if c[1] < 1.10 else TAIL

    skin(m, rings, col, start="flat", end=(0, 0.86, 1.485), organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.30, -0.80])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.80, -1.05, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The hippo's rig (library/creatures/hippo.json): neck, head, two ear bones, two-bone legs
# and a tail. Joints in metres on the rest pose (traced size); blends in game metres.
BONES = [
    ("body", None, (0.0, 1.20, 0.10), 0.0),
    ("neck", "body", (0.0, 1.32, -0.72), 0.60),
    ("head", "neck", (0.0, 1.40, -1.12), 0.12),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.36, 1.05, -0.63), 0.22),
    ("leg_fl_low", "leg_fl", (-0.33, LOW_Y[0], -0.645), 0.08),
    ("leg_fr", "body", (0.36, 1.05, -0.63), 0.22),
    ("leg_fr_low", "leg_fr", (0.33, LOW_Y[0], -0.645), 0.08),
    ("leg_hl", "body", (-0.34, 1.08, 1.03), 0.22),
    ("leg_hl_low", "leg_hl", (-0.33, LOW_Y[1], 1.14), 0.08),
    ("leg_hr", "body", (0.34, 1.08, 1.03), 0.22),
    ("leg_hr_low", "leg_hr", (0.33, LOW_Y[1], 1.14), 0.08),
    ("tail", "body", (0.0, 1.48, 1.30), 0.05),
]

FEED = {"feed_head": -0.8, "feed_crouch": 0.0}  # chin just off the grass, touching at the bottom of the nibble (-0.72); a crouch dug the big toes in


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    # "neck+head", never "body+neck" or "body+neck+head" (see the boar)
    m.tag = "neck+head"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # side 1 puts the ear at -x, the left
        ear(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}+leg_f{s}_low"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}+leg_h{s}_low"
        leg(m, level, side, False, rest)
    m.tag = "tail"
    tail(m, level)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * sc for b, _, j, _ in BONES if j is not None})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * sc, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
