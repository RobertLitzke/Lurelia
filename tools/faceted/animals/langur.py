"""Grey (Hanuman) langur, traced from refs/langur_sheet.jpg (the user's four-view sheet).

The first primate. Started from the red fox (fox.py): the same parts and a
rig with a neck bone and two-bone legs (the monkey's, which langur.json takes
through `like`). Against the fox: a long, level back on long legs, the hind
legs folded at the knee and the heel, long black hands and feet laid flat on
the ground, a short neck under a round head with a black face, a pale ruff
of fur round it and a crest on the crown, small dark ears in the ruff, and a
tail longer than the body hanging in an S.

The side panel's coat is the backdrop's colour, so no backdrop cut works; its
mask (refs/langur_side_mask.png) is cut from the drawn outline: the dark line,
closed by dilation, and the outside flood-filled from the border. The tables
are written in that panel's pixels and turned into metres by Z(), Y() and K
(0.70 m nose to rump, 493 px). The top panel gives the widths; the front panel
paints the head and shoulders far wider than the top view (a near camera), so
only its proportions are used (eye spacing, the face mask's width).

The kinkajou (kinkajou.py) builds on the limb, tail, ear and eye code here.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "langur"
TITLE = "Grey langur"
GAME_CREATURE = "langur"  # the library creature compare.py sets it against
# Traced at a real grey langur's size (0.70 m nose to rump, 0.54 m at the
# shoulder). The voxel langur (the monkey at scale 1.0) is the same size to a
# few cm, so it is built at the traced size.
SCALE = 1.0
ORGANIC = 1.0

# the side panel's pixels -> metres
K = 0.70 / 493.0
NOSE_PX, GROUND_PX, NOSE_Z = 35.0, 472.0, -0.40


def Z(px):
    return NOSE_Z + (px - NOSE_PX) * K


def Y(py):
    return (GROUND_PX - py) * K


HEAD_FOCUS = tuple(np.array([0.0, Y(110), Z(110)]) * SCALE)

REFS = {
    "side": dict(image="refs/langur_sheet.jpg", crop=(1140, 100, 1900, 590), nose_px=35, rump_px=528,
                 ground_px=472, nose_z=NOSE_Z, length=0.70, mask="refs/langur_side_mask.png"),
    "top": dict(image="refs/langur_sheet.jpg", crop=(200, 700, 1060, 960), nose_px=25, rump_px=530,
                mid_px=147, nose_z=NOSE_Z, length=0.70 * 505 / 493, mask="refs/langur_top_mask.png"),
}

COAT = rgb(176, 171, 163)       # the pale silver-beige back and flanks
COAT_TOP = rgb(192, 187, 177)   # the sunlit back
SHADE = rgb(146, 138, 128)      # low on the flanks and under the belly
LEG = rgb(134, 131, 127)        # the greyer lower legs
HAND = rgb(66, 62, 60)          # black hands and feet
RUFF = rgb(216, 208, 190)       # the cream ruff round the face and the crown
FACE = rgb(46, 43, 41)          # the black face
MUZZLE = rgb(62, 58, 55)        # the muzzle, a touch lighter than the face
EAR = rgb(48, 44, 40)
TAIL_COL = rgb(164, 158, 148)
LID = rgb(26, 22, 20)
EYE = rgb(150, 84, 34)          # the sheet paints the eyes amber-brown in the black face; darker, they vanished in it
ACCENTS = [FACE, HAND, LID, EYE]


# ------------------------------------------------------------------ body

BODY_PX = [  # x, top, bottom (side panel), half-width (top panel px), keel
    (152, 126, 232, 40, 0.50),  # chest front, under the neck
    (192, 102, 262, 58, 0.45),
    (245, 97, 276, 68, 0.45),  # chest, deepest behind the elbow
    (305, 95, 266, 72, 0.50),
    (410, 92, 228, 60, 0.60),  # the waist, the belly tucked up
    (460, 94, 220, 62, 0.62),
    (505, 102, 222, 56, 0.64),  # rump
    (532, 124, 220, 40, 0.64),
]
BODY_END = (0.0, Y(165), Z(546))


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.70 * w, top - 0.08 * d), (w, top - 0.40 * d), (0.86 * w, top - 0.72 * d),
                (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top), (0.85 * w, top - 0.18 * d), (w, top - 0.55 * d), (keel * w, top - 0.92 * d), (0, bot)]


def body_colour(c, *_):
    y = c[1]
    col = mix(SHADE, COAT, smooth(0.25, 0.34, y))
    return mix(col, COAT_TOP, smooth(0.46, 0.53, y))


def body(m, level):
    rows = BODY_PX if level == 0 else [BODY_PX[i] for i in (0, 2, 4, 6, 7)]
    rings = [np.array([(x, y, Z(zp)) for x, y in full_ring(section(Y(t), Y(b), w * K, k, level))])
             for zp, t, b, w, k in rows]
    skin(m, rings, body_colour, start=(0.0, Y(178), Z(140)), end=BODY_END, jitter=0.0, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

NECK_PX = [  # x, crest, throat, half-width (px): a short thick neck from inside the shoulders to the skull
    (246, 110, 236, 50),
    (208, 102, 222, 52),
    (164, 80, 186, 46),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.75, a * 0.70), (w, -b * 0.05), (w * 0.75, -b * 0.75), (0.0, -b)]


def neck(m, level):
    rings = []
    for zp, t, b, w in NECK_PX:
        top, bot = Y(t), Y(b)
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, Z(zp)) for x, y in full_ring(neck_half(a, w * K, a))]))

    def col(c, *_):
        return mix(SHADE, RUFF, smooth(0.36, 0.48, c[1]))

    skin(m, rings, col, start="flat", end=(0.0, Y(125), Z(150)), seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, Y(110), Z(168)])
HEAD_NOSE = np.array([0.0, Y(136), Z(36)])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, level=0):
    """Top, crown edge, brow, side (eye line), cheek, jaw, chin. ruff flares the
    cheek fur out round the face."""
    pts = [(0, a), (0.80 * brow * w + 0.4 * ruff, 0.70 * a), (w + ruff, 0.05 * a),
           (0.94 * w + 0.8 * ruff, -0.50 * b), (jaw * w + 0.3 * ruff, -0.88 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 2, 4, 5)]


# s along the head (back of the skull 0, nose 1): half-width, above, below (px),
# brow, jaw, ruff (px). A round skull under the crown fur, the cheek ruff
# flaring beside the eyes, a black face set flat in front under a heavy brow,
# a short muzzle.
HEAD_PX = [  # s, (half-width, above, below, brow, jaw, ruff, crest) in px
    (-0.04, (42, 50, 56, 0.96, 0.86, 3, 0)),
    (0.40, (54, 72, 64, 1.00, 0.92, 11, 8)),    # the crown, its peak; the tufts make the crest
    (0.57, (50, 62, 58, 1.00, 0.92, 11, 4)),   # the ruff's rim round the face, the crest sloping to the brow
    (0.68, (36, 56, 50, 1.04, 0.92, 0, 0)),    # the face plane, stepped in from the ruff
    (0.80, (31, 44, 46, 1.06, 0.90, 0, 0)),    # brow and eyes
    (0.92, (23, 28, 36, 0.96, 0.88, 0, 0)),    # muzzle
    (1.00, (15, 13, 17, 0.92, 0.84, 0, 0)),
]
FACE_PX = 100  # the black face runs forward of this column (side panel)


def head_row(h, level):
    w, a, b, brow, jaw, ruff, crest = h
    pts = head_half(w * K, a * K, b * K, brow, jaw, ruff * K, level)
    # the crest raises the crown's midline into a peak: part of the head's outline, a gable from
    # the front and a ridge from the side, as the sheet paints the crown's fur. kit's ring refit
    # keeps it (a point more than kit.FIT_KEEP off the smooth curve stays as traced).
    # A point between the top and the crown's edge, a little under the straight line from the
    # raised midline, so the crest's flanks dip and it rises as a tuft of fur (the front panel's
    # peaked crown) rather than lifting the whole crown into a roof. Rows with no crest keep
    # the straight line (the face's rows).
    round_ = -0.5 if crest > 12 else 0.0  # the peak row only: a dip on the face's rim row let the black face up it
    top = pts[0][1] + crest * K
    shoulder = (0.45 * pts[1][0], top * (0.55 + 0.38 * round_) + pts[1][1] * (0.45 - 0.38 * round_))
    return [(0.0, top), shoulder] + pts[1:]


def head_colour(c):
    """Black face forward of FACE_PX between the brow and the beard, inside the
    front panel's mask (about 0.53 of the ruff's width); the cream ruff round it."""
    s = float((c - HEAD_BACK) @ (HEAD_NOSE - HEAD_BACK) / np.sum((HEAD_NOSE - HEAD_BACK) ** 2))
    face = smooth(Z(FACE_PX) + 0.004, Z(FACE_PX) - 0.004, c[2]) * smooth(Y(170), Y(164), c[1]) \
        * smooth(Y(66), Y(68), c[1] + 0.6 * abs(c[0])) * smooth(0.066, 0.058, abs(c[0]))
    base = mix(RUFF, COAT_TOP, 0.25 * smooth(0.5, 0.0, s))
    return mix(base, mix(FACE, MUZZLE, smooth(0.86, 0.95, s)), face)


def head(m, level):
    rows = HEAD_PX if level == 0 else [HEAD_PX[i] for i in (0, 1, 2, 4, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_row(h, level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, lambda c, *_: head_colour(c), start=head_at(-0.16), end=head_at(1.0) + fr[-1][0] * 0.004,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    eyes(m, level, HV, HT, head_at, EYE_S, EYE_UP, EYE_W, LID, EYE, fwd=0.8, out=EYE_OUT, front=True)
    if level == 0:
        tufts(m, level, HV, HT)


EYE_S = 0.72
EYE_UP = 33 * K  # the eye above the head axis (33 px)
EYE_OUT = 0.021  # the eyes' centres either side of the midline (front panel: a quarter of the ruff's width)
EYE_W = 0.0125


def eyes(m, level, HV, HT, at, s_eye, up, size, lid_col, eye_col, fwd=0.6, out=0.0, front=False):
    """An almond lid levelled on the face (kit.seat_eye) round a domed eye,
    seated by a ray straight in from the side (or, front=True, from ahead onto
    a flat face, out either side of the midline), then turned forward by fwd."""
    t, u, v = path_frames([at(s_eye - 0.02), at(s_eye + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * (1.0 - fwd) + t * fwd + v * 0.05)
        c0 = at(s_eye) + v * up + u * side * out
        if front:
            c, n = surface_hit(HV, HT, at(s_eye) + v * up + u * side * out + t * 0.3, -t)
        else:
            c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        if c is None:
            c, n = c0, u * side
        o = unit(n * 0.45 + look * 0.55)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * size, y * size * 0.72))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0005, depth=0.003)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: lid_col, start="flat", end="flat")
        skin(m, [lid], lambda *_: eye_col, end=mid + o * 0.0016)


EAR_BASE = np.array([0.070, Y(98), Z(138)])
EAR_TIP = np.array([0.104, Y(66), Z(142)])


def round_ear(m, level, side, base, tip, size, col_in, col_back, face_out=0.8):
    """A small round ear, sunk at the root into the skull, its hollow facing
    out and forward."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = base * s3, tip * s3
    axis = unit(tip - base)
    face = unit(np.array([face_out * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.45, 0.45, 0.30), (0.20, 1.0, 0.36), (0.72, 0.80, 0.30)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        w, th = w * size, th * size
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.4, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        return col_in if j == 1 else col_back

    skin(m, rings, col, start="flat", end=tip)


# The mane: tufts of fur round the face, each a wedge standing off the ruff and
# swept back. Angle from straight up (radians, one side; the first is the crest's,
# on the midline), length, half-width.
TUFTS = [(0.0, 0.026, 0.018), (0.55, 0.024, 0.018), (1.05, 0.016, 0.015), (1.95, 0.030, 0.017), (2.35, 0.036, 0.017),
         (2.75, 0.038, 0.016)]
TUFT_S = 0.50


def tufts(m, level, HV, HT):
    t, u, v = path_frames([head_at(TUFT_S - 0.02), head_at(TUFT_S + 0.02)])[0]
    for k, (a, ln, w) in enumerate(TUFTS):
        for side in ((1,) if a == 0.0 else (-1, 1)):
            out = u * side * math.sin(a) + v * math.cos(a)
            c, _ = surface_hit(HV, HT, head_at(TUFT_S) + out * 0.3, -out)
            if c is None:
                continue
            across = unit(np.cross(out, t))
            root = c - out * 0.010
            tri = np.array([root + t * 0.012, root + across * w - t * 0.012, root - across * w - t * 0.012])
            skin(m, [tri], lambda *_: RUFF if k % 2 else mix(RUFF, COAT_TOP, 0.5), start=root - out * 0.008,
                 end=c + out * ln - t * 0.6 * ln)


def ear(m, level, side):
    round_ear(m, level, side, EAR_BASE, EAR_TIP, 0.024, EAR, mix(EAR, SHADE, 0.5), face_out=0.5)


# ------------------------------------------------------------------ legs
# Near legs from the side panel, rows of: side-panel x, y (centre), front and
# back reach (px), lateral half-width and lateral position (m). A leg runs
# down to the wrist or heel, then lies forward along the ground as a hand or
# foot. The far legs stand forward of the near ones (stride), as painted.

FORE_PX = [
    (238, 128, 26, 24, 0.026, 0.066),  # top of the shoulder blade, inside the body
    (230, 192, 52, 34, 0.030, 0.072),  # shoulder, the chest's front
    (228, 250, 44, 36, 0.029, 0.084),  # upper arm
    (236, 300, 28, 36, 0.027, 0.098),  # elbow
    (226, 418, 19, 19, 0.023, 0.112),  # wrist
    (205, 451, 10, 11, 0.029, 0.118),  # palm
    (160, 463, 5, 5, 0.032, 0.124),    # finger tips
]
HIND_PX = [
    (472, 132, 28, 28, 0.030, 0.060),  # hip, inside the body
    (470, 200, 56, 52, 0.036, 0.068),  # haunch
    (464, 262, 50, 44, 0.033, 0.078),  # thigh
    (470, 322, 32, 34, 0.029, 0.088),  # knee
    (538, 404, 18, 18, 0.023, 0.104),  # heel
    (505, 450, 10, 12, 0.029, 0.110),  # sole
    (455, 462, 5, 5, 0.032, 0.116),    # toes
]
STRIDE = {True: -0.050, False: -0.075}  # the far legs' hands and feet stand this far ahead


def limb(m, level, side, rows, keep, stride, rest, colour, seed, top_px=None, sides=None):
    """A leg from rows (z, y, front, back, lateral half-width, lateral) in
    metres: rings square to the leg, five-sided, the last two the hand."""
    if level:
        rows = [rows[i] for i in keep]
    if rest:
        stride = 0.0
    top_y = rows[1][1] if top_px is None else top_px
    path = [np.array([lx * side, y, z + stride * max(0.0, 1.0 - y / top_y)]) for z, y, f, b, w, lx in rows]
    sides = sides or 5
    rings = []
    for p, (t, u, v), (z, y, f, b, w, lx) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + math.pi / 2
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))
    n = len(rows)
    skin(m, rings, lambda c, i, j: colour(c, i, n), start=path[0] + UP * 0.003, end=path[-1] + unit(path[-1] - path[-2]) * 0.006,
         seed=seed, organic=0.8 * ORGANIC)


def px_rows(rows):
    return [(Z(x), Y(y), f * K, b * K, w, lx) for x, y, f, b, w, lx in rows]


def leg_colour(c, i, n):
    if c[1] < Y(432) or i >= n - 3:
        return HAND
    return mix(LEG, body_colour(c), smooth(0.24, 0.36, c[1]))


def leg(m, level, side, fore, rest=False):
    rows = px_rows(FORE_PX if fore else HIND_PX)
    keep = (0, 1, 3, 4, 5, 6) if fore else (0, 1, 3, 4, 5, 6)
    stride = STRIDE[fore] if side > 0 else 0.0
    limb(m, level, side, rows, keep, stride, rest, leg_colour, 3 + side + (0 if fore else 4))


# ------------------------------------------------------------------ tail

TAIL_PX = [  # centre (side panel x, y) and radius (px): from inside the rump, down in an S, the tip turned up
    (500, 122, 12), (532, 136, 12.5), (574, 178, 11.5), (603, 236, 10.5), (618, 320, 9.5),
    (648, 406, 8.5), (690, 425, 8), (724, 412, 7), (740, 392, 6),
]
TAIL_TIP_PX = (747, 378)


def tail_skin(m, level, path, radii, keep, colour, tip, seed=7, sides=5):
    if level:
        path = [path[i] for i in keep]
        radii = [radii[i] for i in keep]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(sides, r, r, math.pi / 2)) for p, (t, u, v), r in zip(path, fr, radii)]
    skin(m, rings, colour, start="flat", end=tip, seed=seed, organic=ORGANIC)


def tail(m, level):
    path = [np.array([0.0, Y(y), Z(x)]) for x, y, _ in TAIL_PX]
    radii = [r * K for _, _, r in TAIL_PX]
    tip = np.array([0.0, Y(TAIL_TIP_PX[1]), Z(TAIL_TIP_PX[0])])
    tail_skin(m, level, path, radii, (0, 1, 3, 4, 6, 8), lambda *_: TAIL_COL, tip)


def turn_head(V, start_neck, start_head, end_head, deg, pivot, lo, hi):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(lo, hi, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The monkey's rig (library/creatures/monkey.json, which langur.json is
# `like`): bone, parent, joint in metres on the rest pose, blend distance.
FEED = {"feed_head": 0.0, "feed_crouch": 0.04}

BONES = [
    ("body", None, (0.0, Y(180), Z(330)), 0.0),
    ("neck", "body", (0.0, Y(245), Z(240)), 0.12),
    ("head", "neck", (0.0, Y(112), Z(170)), 0.04),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.080, Y(175), Z(236)), 0.06),
    ("leg_fl_low", "leg_fl", (-0.098, Y(308), Z(236)), 0.035),
    ("leg_hl", "body", (-0.072, Y(170), Z(475)), 0.06),
    ("leg_hl_low", "leg_hl", (-0.090, Y(330), Z(472)), 0.035),
    ("leg_fr", "body", (0.080, Y(175), Z(236)), 0.06),
    ("leg_fr_low", "leg_fr", (0.098, Y(308), Z(236)), 0.035),
    ("leg_hr", "body", (0.072, Y(170), Z(475)), 0.06),
    ("leg_hr_low", "leg_hr", (0.090, Y(330), Z(472)), 0.035),
    ("tail", "body", (0.0, Y(132), Z(522)), 0.03),
]


def build(level=0, head_turn=20.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
              ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn,
                      np.array([0.0, Y(150), Z(215)]), Y(140), Y(95))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
