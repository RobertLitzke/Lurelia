"""White rhinoceros, traced from refs/rhino_sheet.jpg (the user's four-view sheet, 2026-12-18).

Built on the hippo's code (hippo.py): a heavy barrel on pillar legs with two-bone legs, a
neck bone and ear bones. Pale grey-beige, with a long front horn curving up off the nose and
a short second horn behind it, a long head carried low to a square, wide mouth, pointed
tubular ears, a hump over the neck, raised skin folds behind the shoulder and before the
haunch (plate rings in the body table), three-toed feet and a thin tail with a tuft.

Traced at 3.5 m nose to rump, which puts the back at 1.86 m and the neck hump at 1.99 m: The user
asked for about 3.8 m and 1.8 m at the shoulder, and the sheet's rhino is too tall for both,
so the length gives way.

The woolly rhino is meant to be a form of this module (as lion_female is of lion): every
table and part function is a module global that `build()` looks up when it runs, so a form
can swap BODY, NECK, HEAD, FORE, HIND, the horn paths, the colours, or `section`,
`head_half`, `ear`, `tail` and the colour functions through `_form.swapped`.

The rhino's rig (library/creatures/rhino.json) has a neck, a head, two ear bones, two-bone
legs and a tail, laid out as the hippo's.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "rhino"
TITLE = "White rhinoceros"
GAME_CREATURE = "rhino"
REFS = {
    "side": dict(image="refs/rhino_sheet.jpg", crop=(970, 100, 1890, 580), nose_px=96, rump_px=868,
                 ground_px=472, nose_z=-2.15, length=3.5, floor_cut=430, bg="edges"),
    # widths only. The body's colour is the backdrop's, so the mask is the panel's upper outline
    # (its first dark stroke from the top) mirrored about the dorsal line, row 197. The panel's
    # head is lowered and seen from one side, so the head and horn don't match it
    "top": dict(image="refs/rhino_sheet.jpg", crop=(60, 640, 1000, 960), nose_px=275, rump_px=830, mid_px=197,
                nose_z=-1.60, length=2.95, mask="refs/rhino_top_mask.png"),
}
# No voxel rhino to compare with: the library entry's voxel model is built at this size.
SCALE = 1.0
HEAD_FOCUS = (0.0, 1.20 * SCALE, -1.80 * SCALE)

ORGANIC = 1.0

COAT = rgb(160, 147, 128)      # the pale grey-beige of the flanks
COAT_TOP = rgb(184, 170, 148)  # lighter along the back
COAT_LOW = rgb(132, 120, 104)  # the lower flank, in shade
BELLY = rgb(122, 110, 98)
FOLD = rgb(112, 100, 88)       # the dark line of a skin fold
PLATE = rgb(176, 160, 136)     # the lit edge of a fold's plate
FACE = rgb(156, 143, 125)
CROWN = rgb(168, 155, 135)
MUZZLE = rgb(146, 133, 117)
LIP = rgb(104, 92, 82)         # the mouth line and the square lips' edge
NOSTRIL = rgb(52, 42, 36)
EYE = rgb(18, 14, 11)
LID = rgb(118, 106, 94)
LEG = rgb(140, 128, 112)
LEG_LOW = rgb(124, 112, 100)
TOE = rgb(164, 150, 124)       # the three pale nails at the front of each foot
EAR_IN = rgb(74, 62, 54)
EAR_RIM = rgb(150, 138, 120)
TAIL = rgb(130, 118, 104)
TUFT = rgb(60, 50, 44)
HORN_BASE = rgb(150, 134, 110)
HORN_MID = rgb(196, 178, 146)
HORN_TIP = rgb(222, 208, 182)
ACCENTS = [EYE, NOSTRIL, TUFT, EAR_IN]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side columns between the legs, widths from the top and front panels
    (-0.98, 1.62, 0.80, 0.42, 0.50),    # inside the neck: the front kept low, so the neck skin makes the hump
    (-0.88, 1.86, 0.57, 0.55, 0.55),    # chest front, over the fore legs
    (-0.70, 1.97, 0.54, 0.64, 0.62),    # the shoulder's plate
    (-0.53, 1.94, 0.58, 0.63, 0.64),    # the plate's back edge, standing proud of ...
    (-0.45, 1.90, 0.61, 0.565, 0.66),   # ... the crease behind it
    (-0.15, 1.85, 0.57, 0.60, 0.72),
    (0.19, 1.90, 0.58, 0.64, 0.72),     # ribs, widest
    (0.49, 1.88, 0.70, 0.555, 0.70),    # the crease before the haunch ...
    (0.57, 1.87, 0.67, 0.60, 0.68),     # ... and the haunch plate's front edge
    (0.80, 1.84, 0.72, 0.585, 0.66),    # haunch, over the hind legs
    (1.00, 1.77, 0.80, 0.51, 0.60),
    (1.15, 1.66, 0.92, 0.44, 0.56),
    (1.27, 1.52, 1.02, 0.33, 0.52),
    (1.34, 1.38, 1.10, 0.18, 0.50),
]
BODY_FAR = (0, 1, 2, 4, 6, 7, 9, 11, 12, 13)
FOLDS = (-0.49, 0.53)  # z of the shoulder and haunch creases, for the colour


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad back with a low ridge, a deep barrel widest low, a round belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.42 * w, top - 0.04 * d), (0.82 * w, top - 0.17 * d), (w, top - 0.45 * d),
                (0.94 * w, top - 0.73 * d), (keel * w, top - 0.95 * d), (0, bot)]
    return [(0, top), (0.76 * w, top - 0.10 * d), (w, top - 0.46 * d), (keel * w, top - 0.92 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.55, 1.85, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(1.15, 0.85, c[1]))
    col = mix(col, BELLY, smooth(0.80, 0.64, c[1]))
    for zf in FOLDS:
        # the crease itself dark, the plate's edge ahead of (shoulder) or behind (haunch) it lit
        col = mix(col, FOLD, 0.7 * smooth(0.05, 0.0, abs(c[2] - zf)) * smooth(1.80, 1.55, c[1]))
        edge = zf - 0.06 if zf < 0 else zf + 0.06
        col = mix(col, PLATE, 0.45 * smooth(0.05, 0.0, abs(c[2] - edge)) * smooth(1.80, 1.55, c[1]))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))])
             for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.22, -1.03), end=(0, 1.24, 1.37),
         jitter=0.007 if level == 0 else 0.004, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head
    (-0.72, 1.90, 0.82, 0.50),          # inside the withers, under the body's skin
    (-0.95, 1.99, 0.72, 0.50),          # the hump
    (-1.12, 1.96, 0.76, 0.44),
    (-1.27, 1.86, 0.82, 0.36),
    (-1.40, 1.72, 0.86, 0.30),          # into the head, behind the ears
]
NECK_FAR = (0, 1, 3, 4)


def neck_half(top, bot, w):
    """A rounded crest, full sides with the skin hanging in folds, a narrow throat."""
    d = top - bot
    return [(0.0, top), (w * 0.62, top - 0.06 * d), (w, top - 0.40 * d), (w * 0.94, top - 0.72 * d),
            (w * 0.52, top - 0.95 * d), (0.0, bot)]


def neck_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.60, 1.90, c[1]))
    col = mix(col, COAT_LOW, 0.7 * smooth(1.15, 0.90, c[1]))
    # folds of skin round the neck behind the head
    for zf in (-1.20, -1.32):
        col = mix(col, FOLD, 0.5 * smooth(0.03, 0.0, abs(c[2] - zf)) * smooth(1.70, 1.40, c[1]))
    return col


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in NECK_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(neck_half(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, neck_colour, start="flat", end=(0, 1.30, -1.44), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


# The head's rows are upright slices along z, as the side columns are: (z, top, bottom,
# half-width, brow, jaw). The head hangs low and slopes 45 degrees from the poll to the nose;
# the ears hide the forehead in the side panel's outline, so the top line is the painted one.
# Widths from the front panel (5% larger than the side; scaled down).
HEAD = [
    (-1.36, 1.72, 0.86, 0.30, 0.80, 0.82),   # inside the neck
    (-1.46, 1.62, 0.78, 0.30, 0.82, 0.86),   # under the ears
    (-1.58, 1.50, 0.71, 0.29, 0.84, 0.88),
    (-1.70, 1.38, 0.64, 0.28, 0.84, 0.90),   # the eyes, low on the side of the face
    (-1.82, 1.27, 0.60, 0.27, 0.80, 0.92),   # the second horn
    (-1.94, 1.16, 0.59, 0.26, 0.76, 0.94),
    (-2.05, 1.05, 0.61, 0.255, 0.74, 0.97),  # the front horn, on the nose
    (-2.13, 0.96, 0.68, 0.24, 0.76, 0.97),   # the square lips
]
HEAD_FAR = (0, 1, 3, 5, 6, 7)
NOSE_TIP = np.array([0.0, 0.80, -2.165])
EYE_AT = (-1.71, 1.11)  # z, y: the side view's eye
EYE_X = 0.24  # the front panel's eye, at the side panel's scale
NARIS = (0.15, 0.80, -2.06)  # the nostrils: x either side, y, z
MOUTH_Y = 0.70  # the mouth line along the lips
# views.py's eye.png reads the eye off a head axis: a level one at the eye's height
HEAD_BACK = np.array([0.0, 1.11, -1.36])
HEAD_NOSE = np.array([0.0, 1.11, -2.15])
EYE_S = (EYE_AT[0] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(top, bot, w, brow, jaw):
    """Top (a tented bridge), brow corner, cheek, jaw, chin: a long face with flat sides."""
    h = top - bot
    return [(0, top), (0.40 * w, top - 0.03 * h), (brow * w, top - 0.13 * h),
            (w, top - 0.40 * h), (0.98 * w, top - 0.68 * h), (jaw * w, top - 0.92 * h), (0, bot)]


def head_half_far(top, bot, w, brow, jaw):
    h = top - bot
    return [(0, top), (brow * w, top - 0.12 * h), (w, top - 0.45 * h), (jaw * w, top - 0.90 * h), (0, bot)]


def head_colour(c, *_):
    x, y, z = abs(c[0]), c[1], c[2]
    col = mix(CROWN, FACE, smooth(1.55, 1.35, y))
    col = mix(col, MUZZLE, smooth(-1.90, -2.05, z))
    # the lips' edge and the mouth line, back to the corner of the mouth
    col = mix(col, LIP, smooth(0.035, 0.0, abs(y - MOUTH_Y)) * smooth(-1.76, -1.84, z))
    col = mix(col, LIP, 0.6 * smooth(-2.10, -2.15, z) * smooth(0.86, 0.80, y))
    # nostrils, painted on the front corners of the muzzle
    d = math.hypot(x - NARIS[0], y - NARIS[1], z - NARIS[2])
    col = mix(col, NOSTRIL, smooth(0.055, 0.03, d))
    # wrinkles under the eye
    d = math.hypot(z - EYE_AT[0], y - EYE_AT[1] + 0.06)
    col = mix(col, LID, 0.4 * smooth(0.09, 0.04, d) * smooth(0.18, 0.24, x))
    return col


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    half = head_half if level == 0 else head_half_far
    rings = [np.array([(x, y, z) for x, y in full_ring(half(top, bot, w, brow, jaw))])
             for z, top, bot, w, brow, jaw in rows]
    skin(m, rings, head_colour, start=(0, 1.28, -1.30), end=NOSE_TIP, jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    n_lid = 6 if level == 0 else 4
    fwd = np.array([0.0, 0.0, -1.0])
    for sx in (-1.0, 1.0):
        out = np.array([sx, 0.0, 0.0])
        # a ray straight in from the side, then turned a little forward (prey: eyes on the side)
        c0 = np.array([sx * EYE_X, EYE_AT[1], EYE_AT[0]])
        c, nn = surface_hit(HV, HT, c0 + out * 1.0, -out)
        look = unit(out * 0.85 + fwd * 0.40 + UP * 0.10)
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
            ring.append((x * 0.042, y * 0.026 - 0.003 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.003, depth=0.005)
        skin(m, [outer, lid], lambda c, i, j: LID if i <= 0 else EYE, start="flat", end=ball)

    # the horns follow the head outright
    tag, m.tag = m.tag, "head:rigid"
    sides = 6 if level == 0 else 5
    per = 3 if level == 0 else 1
    rhino_horn(m, catmull(HORN1, per), HORN1_R[0], HORN1_R[1], sides, HORN1_R[2])
    rhino_horn(m, catmull(HORN2, 1), HORN2_R[0], HORN2_R[1], sides, HORN2_R[2], taper=1.3, tip_from=0.5)
    m.tag = tag


def rhino_horn(m, pts, r0, r1, sides, tip_len, taper=1.7, tip_from=0.45):
    """kit.horn with a slower taper: a rhino's horn stays broad well up from its base."""
    pts = np.array(pts, float)
    fr = transport(pts)
    n = len(pts)
    rings = [place(p, u, v, poly(sides, r0 + (r1 - r0) * (i / (n - 1)) ** taper, r0 + (r1 - r0) * (i / (n - 1)) ** taper, 0.3))
             for i, (p, (t, u, v)) in enumerate(zip(pts, fr))]

    def col(c, i, j):
        f = (i + 0.5) / n
        return mix(mix(HORN_BASE, HORN_MID, smooth(0.0, 0.5, f)), HORN_TIP, smooth(tip_from, 1.0, f))

    skin(m, rings, col, start=pts[0] - fr[0][0] * r0 * 0.5, end=pts[-1] + fr[-1][0] * tip_len)


# Horns: catmull control points from inside the face out to the tip (the side panel's
# midline between the horn's front and back edges), then (base radius, tip radius, point).
HORN1 = [(0, 0.95, -2.03), (0, 1.04, -2.087), (0, 1.243, -2.222), (0, 1.436, -2.347), (0, 1.60, -2.455)]
HORN1_R = (0.125, 0.026, 0.045)
HORN2 = [(0, 1.12, -1.89), (0, 1.21, -1.925), (0, 1.31, -1.975), (0, 1.375, -2.005)]
HORN2_R = (0.095, 0.028, 0.035)


EAR_BASE = np.array([0.24, 1.56, -1.47])
EAR_TIP = np.array([0.43, 1.87, -1.45])  # front panel: tips at +-0.42, 1.85 up; side: over the jaw's angle


def ear(m, level, side):
    """Pointed and tubular, a cone rolled round a hollow that opens forward and out, dark inside."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.55 * sx, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.40, 0.050, 0.040), (0.10, 0.085, 0.065), (0.50, 0.088, 0.062), (0.82, 0.050, 0.036)]
    if level:
        rows = [rows[i] for i in (0, 2, 3)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.55,
                               c + across * 0.40 * w - face * th * 0.10,
                               c - across * 0.40 * w - face * th * 0.10,
                               c - across * w + face * th * 0.55,
                               c - across * 0.65 * w - face * th,
                               c + across * 0.65 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j in (0, 1, 2) and 0.10 < f < 0.95 else EAR_RIM

    skin(m, rings, col, start="flat", end=base + axis * L * 1.06)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.34, -0.78, 1.25, 0.17, 0.22, 0.22),    # top of the shoulder, inside the body
    (0.41, -0.80, 0.90, 0.20, 0.26, 0.24),    # shoulder mass, under the plate
    (0.39, -0.81, 0.60, 0.18, 0.24, 0.22),    # elbow, under the belly line
    (0.36, -0.81, 0.42, 0.16, 0.21, 0.20),    # forearm
    (0.34, -0.82, 0.24, 0.15, 0.19, 0.18),    # knee (the wrist)
    (0.34, -0.83, 0.08, 0.17, 0.23, 0.19),    # foot, the toes spread
    (0.34, -0.83, 0.0, 0.17, 0.23, 0.18),     # sole
]


HIND = [
    (0.32, 0.98, 1.28, 0.16, 0.24, 0.24),     # hip, inside the body
    (0.38, 1.02, 0.95, 0.19, 0.30, 0.25),     # haunch
    (0.36, 1.08, 0.62, 0.17, 0.19, 0.18),     # stifle
    (0.34, 1.16, 0.44, 0.15, 0.16, 0.18),     # gaskin
    (0.33, 1.16, 0.27, 0.13, 0.12, 0.13),     # hock
    (0.33, 1.15, 0.08, 0.15, 0.15, 0.14),     # foot
    (0.33, 1.15, 0.0, 0.15, 0.15, 0.13),      # sole
]
LEG_FAR = (0, 2, 3, 4, 5, 6)
LOW_Y = (0.33, 0.36)  # the lower leg bones' joints (fore, hind): between the forearm and the knee, gaskin and hock
# the far legs as the sheet draws them: the fore a step back, the hind a long step forward
STRIDE = (0.10, -0.40)


def leg_colour(c, fore):
    col = mix(LEG_LOW, LEG, smooth(0.25, 0.55, c[1]))
    col = mix(col, body_colour(c), smooth(0.55, 0.85, c[1]))
    # creases at the knee and the hock
    return mix(col, FOLD, 0.2 * smooth(0.04, 0.0, abs(c[1] - (0.26 if fore else 0.29))))


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    # the same rows either side of the lower joint at both levels
    keep = range(len(rows)) if level == 0 else LEG_FAR
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view
    stride, top = (0.0, 1.0) if side < 0 else (STRIDE[0] if fore else STRIDE[1], 1.2)
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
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
        if i >= n - 2 and c[1] < 0.08 and c[2] < zf - 0.06:
            return TOE  # the three nails, rounded at the front of the foot
        return leg_colour(c, fore)

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL_PATH = [(0, 1.50, 1.24), (0, 1.47, 1.34), (0, 1.30, 1.40), (0, 1.05, 1.425), (0, 0.86, 1.44)]
TAIL_R = (0.045, 0.035, 0.026, 0.022, 0.045)  # round, the tuft flaring at the end
TAIL_END = (0, 0.70, 1.45)
TUFT_FROM = 0.95  # below this height the tail is the dark tuft


def tail(m, level):
    """Thin and round, rooted inside the rump, hanging close behind it, a dark tuft at the end."""
    keep = range(len(TAIL_PATH)) if level == 0 else (0, 2, 4)
    path = [np.array(TAIL_PATH[i], float) for i in keep]
    rad = [TAIL_R[i] for i in keep]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, r, r, 0.4)) for p, (t, u, v), r in zip(path, fr, rad)]

    def col(c, i, j):
        return TUFT if c[1] < TUFT_FROM else TAIL

    skin(m, rings, col, start="flat", end=TAIL_END, organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.40, -0.85])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.85, -1.30, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The rhino's rig (library/creatures/rhino.json): neck, head, two ear bones, two-bone legs
# and a tail. Joints in metres on the rest pose (traced size); blends in game metres.
BONES = [
    ("body", None, (0.0, 1.25, 0.10), 0.0),
    ("neck", "body", (0.0, 1.45, -0.95), 0.55),  # the 1.3 rad graze turn drops the head joint to 0.95 m over the fore feet
    ("head", "neck", (0.0, 1.42, -1.36), 0.12),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.37, 1.05, -0.80), 0.22),
    ("leg_fl_low", "leg_fl", (-0.36, LOW_Y[0], -0.81), 0.08),
    ("leg_fr", "body", (0.37, 1.05, -0.80), 0.22),
    ("leg_fr_low", "leg_fr", (0.36, LOW_Y[0], -0.81), 0.08),
    ("leg_hl", "body", (-0.35, 1.10, 1.02), 0.22),
    ("leg_hl_low", "leg_hl", (-0.34, LOW_Y[1], 1.16), 0.08),
    ("leg_hr", "body", (0.35, 1.10, 1.02), 0.22),
    ("leg_hr_low", "leg_hr", (0.34, LOW_Y[1], 1.16), 0.08),
    ("tail", "body", (0.0, 1.48, 1.28), 0.05),
]

FEED = {"feed_head": -0.88, "feed_crouch": 0.0}  # the lips a centimetre off the grass, touching at the bottom of the nibble; the horn points ahead over it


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
