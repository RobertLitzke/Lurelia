"""Rhesus macaque, traced from refs/macaque_sheet.jpg (the user's four-view sheet).

Started from the grey langur (langur.py): the same parts and the monkey's rig
(library/creatures/monkey.json; macaque.json is `like: monkey` at 1.05). Against
the langur: a heavier, shorter-legged body on all fours, a big round head with
cheek fur, a bare pink face under a brow ridge (its own small skin), pink ears
set flat on the sides of the skull, dark grey hands and feet laid flat with the
fingers painted as facets, and a long tail hanging in a curve to a dark tip.
The library entry's notes call the macaque's tail a stub; the sheet draws a
long one, and this follows the sheet.

No backdrop cut separates the grey hands from the grey backdrop, and every cut
but saturation fills the gap under the belly, so the side and top masks are cut
from saturation plus the sheet's dark outline, closed and filled
(refs/macaque_side_mask.png, macaque_top_mask.png). The tables are
in the side panel's pixels, turned into metres by Z(), Y() and K (traced at
0.60 m nose to rump, 533 px).

monkey.py is this mesh recoloured for the plain monkey.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "macaque"
TITLE = "Rhesus macaque"
GAME_CREATURE = "macaque"
# Traced at 0.60 m nose to rump (a big rhesus). SCALE brings it to the voxel
# macaque's height (the monkey at 1.05).
SCALE = 1.22
ORGANIC = 1.0

K = 0.60 / 533.0
NOSE_PX, GROUND_PX, NOSE_Z = 27.0, 470.0, -0.36


def Z(px):
    return NOSE_Z + (px - NOSE_PX) * K


def Y(py):
    return (GROUND_PX - py) * K


HEAD_FOCUS = tuple(np.array([0.0, Y(90), Z(100)]) * SCALE)

_MASKS = "refs/macaque_"
REFS = {
    "side": dict(image="refs/macaque_sheet.jpg", crop=(1130, 100, 1870, 590), nose_px=27, rump_px=560,
                 ground_px=470, nose_z=NOSE_Z, length=0.60, mask=_MASKS + "side_mask.png"),
    "top": dict(image="refs/macaque_sheet.jpg", crop=(190, 700, 980, 940), nose_px=27, rump_px=574,
                mid_px=152, nose_z=NOSE_Z, length=0.60, mask=_MASKS + "top_mask.png"),
}

COAT = rgb(156, 116, 78)        # the golden-brown flanks
COAT_TOP = rgb(178, 146, 106)   # the sunlit back
SHADE = rgb(136, 114, 92)       # the greyer belly and the shade under it
CHEST = rgb(170, 154, 128)      # the pale grey-cream chest and throat
LEG = rgb(128, 100, 72)         # the lower legs, darker and greyer
HAND = rgb(104, 92, 84)         # grey-brown hands and feet
FINGER = rgb(76, 66, 60)        # the lines between fingers and toes
CROWN = rgb(170, 128, 80)       # the golden crown
CHEEK = rgb(182, 160, 128)      # the cream fur round the face
FACE = rgb(208, 152, 130)       # the bare pink face
MUZZLE = rgb(214, 160, 140)
BROW = rgb(196, 172, 140)       # the pale brow ridge
SOCKET = rgb(176, 116, 100)     # the shaded pink round the eyes
NOSE = rgb(132, 78, 70)         # nostrils and the mouth line
EAR = rgb(196, 134, 116)
EAR_IN = rgb(168, 100, 86)
TAIL_COL = rgb(128, 100, 74)
TAIL_TIP = rgb(64, 54, 48)
LID = rgb(40, 24, 18)
EYE = rgb(70, 38, 22)           # the sheet paints the eyes amber-brown
ACCENTS = [LID, EYE]


def px(c):
    """A point's side-panel pixels (x, y) back from metres."""
    return NOSE_PX + (c[2] - NOSE_Z) / K, GROUND_PX - c[1] / K


# ------------------------------------------------------------------ body

BODY_PX = [  # x, top, bottom (side panel), half-width (px), keel
    (168, 60, 266, 56, 0.50),   # chest front, under the neck
    (265, 74, 282, 88, 0.45),   # chest, deepest behind the elbow
    (330, 82, 272, 84, 0.52),
    (390, 79, 256, 78, 0.60),   # the waist, the belly tucked up
    (450, 80, 254, 88, 0.62),
    (500, 88, 256, 96, 0.66),   # haunch
    (535, 100, 252, 88, 0.66),
    (556, 128, 236, 60, 0.62),  # rump
]
BODY_END = (0.0, Y(185), Z(566))


def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.70 * w, top - 0.08 * d), (w, top - 0.40 * d), (0.86 * w, top - 0.72 * d),
                (keel * w, top - 0.94 * d), (0, bot)]
    return [(0, top), (0.85 * w, top - 0.18 * d), (w, top - 0.55 * d), (keel * w, top - 0.92 * d), (0, bot)]


def body_colour(c, *_):
    x, y = px(c)
    col = mix(SHADE, COAT, smooth(258, 228, y))
    col = mix(col, COAT_TOP, smooth(125, 95, y))
    return mix(col, CHEST, smooth(225, 195, x) * smooth(150, 210, y))


def body(m, level):
    rows = BODY_PX if level == 0 else [BODY_PX[i] for i in (0, 1, 2, 4, 5, 7)]
    rings = [np.array([(x, y, Z(zp)) for x, y in full_ring(section(Y(t), Y(b), w * K, k, level))])
             for zp, t, b, w, k in rows]
    skin(m, rings, body_colour, start=(0.0, Y(170), Z(158)), end=BODY_END, jitter=0.0, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

NECK_PX = [  # x, crest, throat, half-width (px): short and thick, from inside the shoulders into the skull
    (250, 80, 236, 72),
    (212, 68, 206, 66),
    (178, 46, 170, 58),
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
        x, y = px(c)
        return mix(CHEST, mix(COAT, COAT_TOP, smooth(110, 70, y)), smooth(150, 110, y))

    skin(m, rings, col, start="flat", end=(0.0, Y(110), Z(160)), seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, Y(95), Z(190)])
HEAD_NOSE = np.array([0.0, Y(138), Z(27)])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, level=0):
    """Top, crown edge, temple (eye line), cheek, jaw, chin. ruff flares the
    cheek fur out."""
    pts = [(0, a), (0.80 * brow * w + 0.4 * ruff, 0.70 * a), (w + ruff, 0.05 * a),
           (0.94 * w + 0.8 * ruff, -0.50 * b), (jaw * w + 0.3 * ruff, -0.88 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 2, 4, 5)]


# Vertical slices at side-panel columns: top and bottom rows of the outline,
# half-width (px, from the top and front panels), brow, jaw, ruff (px). A
# round skull with cheek fur, the face plane set back under the brow ridge,
# a short muzzle sloping forward to the nose.
HEAD_PX = [
    (192, 40, 142, 60, 0.90, 0.72, 0),
    (165, 14, 160, 80, 0.95, 0.70, 0),
    (128, 4, 176, 82, 1.00, 0.66, 4),    # the ears' line, the cheek fur at its widest; the jaw narrows to the chin
    (86, 9, 171, 68, 1.00, 0.62, 3),
    (62, 30, 171, 50, 1.04, 0.66, 0),    # the face plane round the eyes
    (48, 80, 168, 31, 0.90, 0.80, 0),    # the muzzle under the eyes
    (36, 104, 160, 20, 0.86, 0.82, 0),
]
HEAD_KEEP_FAR = (0, 1, 2, 4, 5, 6)


def head_ring(row, level):
    x, t, b, w, brow, jaw, ruff = row
    a = (b - t) / 2 * K
    cy = Y((t + b) / 2)
    pts = head_half(w * K, a, a, brow, jaw, ruff * K, level)
    # vertical slices, so brow to nose stays one plane (rings square to a tipped axis lean the face)
    return np.array([(px_, cy + py_, Z(x)) for px_, py_ in full_ring(pts)])


FACE_X = 84   # the pink face runs forward of this column at the eyes
FACE_HALF = 0.060  # and inside this half-width (front panel)


def head_colour(c):
    x, y = px(c)
    lat = abs(c[0])
    edge = FACE_X - 0.30 * max(0.0, y - 110) + 0.25 * max(0.0, 70 - y)
    half = FACE_HALF - 0.012 * smooth(95, 150, y)  # the muzzle narrower than the face round the eyes
    face = smooth(edge + 3, edge - 3, x) * smooth(48, 56, y) * smooth(half + 0.004, half - 0.004, lat)
    fur = mix(CROWN, CHEEK, smooth(60, 100, y) * smooth(150, 110, x))
    fur = mix(fur, CHEEK, smooth(FACE_X + 30, FACE_X + 5, x) * smooth(40, 60, y))
    pink = mix(FACE, MUZZLE, smooth(100, 125, y))
    # a darker pink round each eye, the socket the sheet shades under the brow
    sock = smooth(1.0, 0.6, math.hypot((lat - EYE_OUT) / 0.020, (y - EYE_Y - 2) / 15.0)) * face
    pink = mix(pink, SOCKET, sock)
    mouth = smooth(4, 1, abs(y - 152)) * smooth(40, 34, x)
    return mix(mix(fur, pink, face), NOSE, 0.7 * mouth)


def head(m, level):
    rows = HEAD_PX if level == 0 else [HEAD_PX[i] for i in HEAD_KEEP_FAR]
    rings = [head_ring(r, level) for r in rows]
    skin(m, rings, lambda c, *_: head_colour(c), start=np.array([0.0, Y(98), Z(205)]),
         end=np.array([0.0, Y(138), Z(26)]), seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    brow(m, level)
    eyes(m, level, HV, HT, EYE_X, EYE_Y, EYE_W, LID, EYE)


# The brow ridge: a bar across the forehead over the eyes, curving back at the
# ends with the face, a lens in section, its ends sunk into the temples.
BROW_PTS = [(0.0, 60, 42), (0.024, 58, 45), (0.042, 61, 53), (0.052, 66, 66)]  # lateral m, y px, x px


def brow(m, level):
    pts = BROW_PTS if level == 0 else [BROW_PTS[i] for i in (0, 2, 3)]
    path = [np.array([-lx, Y(y), Z(x)]) for lx, y, x in reversed(pts[1:])] + \
           [np.array([lx, Y(y), Z(x)]) for lx, y, x in pts]
    rings = []
    for i, p in enumerate(path):
        t = unit(path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)])
        fwd = unit(np.array([0.0, 0.0, -1.0]) - t * t[2] * -1.0)
        up = unit(np.cross(fwd, t))
        if up[1] < 0:
            up = -up
        h, d = 8 * K, 12 * K
        back = p - fwd * d * 0.9
        rings.append(np.array([back + up * h, p + up * h * 0.4, p + fwd * d * 0.15, p - up * h * 0.6,
                               back - up * h * 0.8]))
    skin(m, rings, lambda *_: BROW, start=path[0] - fwd * 0.0 + np.array([-0.004, 0, 0.004]),
         end=path[-1] + np.array([0.004, 0, 0.004]))


EYE_X = 66       # the side panel's column of the eye
EYE_Y = 78       # and its row
EYE_OUT = 0.029  # the eyes' centres either side of the midline (front panel: 26 px)
EYE_W = 0.014
EYE_S = (190 - EYE_X) / (190 - 27)  # for views.py's eye.png: the eye along the head axis
EYE_UP = (95 + 43 * EYE_S - EYE_Y) * K  # and above it


def eyes(m, level, HV, HT, ex, ey, size, lid_col, eye_col, fwd=0.85):
    """An almond lid levelled on the face (kit.seat_eye) round a domed eye,
    seated by a ray from straight ahead onto the face behind the brow, then
    turned to look forward: a primate's eyes face straight ahead."""
    t = np.array([0.0, 0.0, -1.0])
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        out = np.array([side * 1.0, 0.0, 0.0])
        look = unit(out * (1.0 - fwd) + t * fwd + UP * 0.03)
        c0 = np.array([side * EYE_OUT, Y(ey), Z(ex)])
        c, n = surface_hit(HV, HT, c0 + t * 0.3, -t)
        if c is None:
            c, n = c0, t
        o = unit(n * 0.35 + look * 0.65)
        tt = unit(-out - o * (-out @ o))  # toward the nose bridge
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * size, y * size * 0.74))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0005, depth=0.003)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: lid_col, start="flat", end="flat")
        skin(m, [lid], lambda *_: eye_col, end=mid + o * 0.0018)


# pink ears set flat on the sides of the skull, behind the eyes, their tops level with the crown's side
EAR_BASE = np.array([0.078, Y(84), Z(150)])
EAR_TIP = np.array([0.104, Y(34), Z(156)])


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
    rows = [(-0.45, 0.45, 0.30), (0.10, 0.95, 0.34), (0.55, 1.0, 0.32), (0.88, 0.70, 0.26)]
    if level:
        rows = [rows[i] for i in (0, 2, 3)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        w, th = w * size, th * size
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.4, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        return col_in if j == 1 else col_back

    skin(m, rings, col, start="flat", end=tip)


def ear(m, level, side):
    round_ear(m, level, side, EAR_BASE, EAR_TIP, 0.029, EAR_IN, EAR, face_out=1.3)


# ------------------------------------------------------------------ legs
# Near legs from the side panel, rows of: side-panel x, y (centre), front and
# back reach (px), lateral half-width and lateral position (m). A leg runs
# down to the wrist or heel, then lies forward along the ground as a hand or
# foot. The far legs stand forward of the near ones (stride), as painted.

FORE_PX = [
    (250, 116, 28, 28, 0.026, 0.048),  # top of the shoulder blade, inside the body
    (246, 190, 40, 44, 0.036, 0.060),  # shoulder
    (252, 250, 44, 46, 0.036, 0.076),  # upper arm
    (252, 300, 40, 42, 0.035, 0.084),  # elbow
    (240, 362, 32, 33, 0.032, 0.080),  # forearm
    (228, 426, 22, 22, 0.028, 0.076),  # wrist
    (200, 452, 10, 12, 0.034, 0.084),  # palm
    (150, 466, 4, 4, 0.040, 0.092),    # finger tips
]
HIND_PX = [
    (488, 134, 30, 30, 0.032, 0.048),  # hip, inside the body
    (495, 215, 62, 62, 0.046, 0.068),  # haunch
    (484, 288, 52, 54, 0.042, 0.078),  # lower thigh
    (484, 326, 44, 44, 0.037, 0.082),  # knee
    (518, 370, 36, 37, 0.033, 0.082),  # shin
    (542, 412, 24, 26, 0.028, 0.080),  # heel, raised
    (515, 455, 10, 14, 0.034, 0.086),  # sole
    (450, 466, 4, 4, 0.040, 0.092),    # toes
]
STRIDE = {True: -0.054, False: -0.085}  # the far legs' hands and feet stand this far ahead
LEG_SIDES = 5


def limb(m, level, side, rows, keep, stride, rest, colour, seed, top_px=None, sides=None):
    """A leg from rows (z, y, front, back, lateral half-width, lateral) in
    metres: rings square to the leg, the last two the hand."""
    if level:
        rows = [rows[i] for i in keep]
    if rest:
        stride = 0.0
    top_y = rows[1][1] if top_px is None else top_px
    path = [np.array([lx * side, y, z + stride * max(0.0, 1.0 - y / top_y)]) for z, y, f, b, w, lx in rows]
    sides = sides or LEG_SIDES
    rings = []
    for p, (t, u, v), (z, y, f, b, w, lx) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + math.pi / 2
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))
    n = len(rows)
    skin(m, rings, lambda c, i, j: colour(c, i, j, n, side), start=path[0] + UP * 0.003,
         end="flat", seed=seed, organic=0.8 * ORGANIC)


def px_rows(rows):
    return [(Z(x), Y(y), f * K, b * K, w, lx) for x, y, f, b, w, lx in rows]


def leg_colour(c, i, j, n, side):
    if i >= n - 3 or c[1] < Y(436):
        # the hand: faces on top past the knuckles take the darker lines between the fingers in turn
        if i == n - 2 and c[1] > 0.006 and j % 2 == 1:
            return FINGER
        return HAND
    x, y = px(c)
    return mix(LEG, body_colour(c), smooth(330, 260, y))


def leg(m, level, side, fore, rest=False):
    rows = px_rows(FORE_PX if fore else HIND_PX)
    keep = (0, 1, 3, 4, 5, 6, 7)
    stride = STRIDE[fore] if side > 0 else 0.0
    limb(m, level, side, rows, keep, stride, rest, leg_colour, 3 + side + (0 if fore else 4))


# ------------------------------------------------------------------ tail

TAIL_PX = [  # centre (side panel x, y) and radius (px): from inside the rump, back and down in a curve
    (530, 118, 16), (556, 130, 17), (584, 175, 16), (608, 244, 14.5),
    (632, 304, 12.5), (662, 345, 10.5), (700, 364, 8),
]
TAIL_TIP_PX = (722, 370)
TAIL_DARK = 655  # the tail darkens past this column


def tail_skin(m, level, path, radii, keep, colour, tip, seed=7, sides=5):
    if level:
        path = [path[i] for i in keep]
        radii = [radii[i] for i in keep]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(sides, r, r, math.pi / 2)) for p, (t, u, v), r in zip(path, fr, radii)]
    skin(m, rings, colour, start="flat", end=tip, seed=seed, organic=ORGANIC)


def tail_colour(c, *_):
    x, y = px(c)
    return mix(mix(COAT, TAIL_COL, smooth(560, 620, x)), TAIL_TIP, smooth(TAIL_DARK - 15, TAIL_DARK + 15, x))


def tail(m, level):
    path = [np.array([0.0, Y(y), Z(x)]) for x, y, _ in TAIL_PX]
    radii = [r * K for _, _, r in TAIL_PX]
    tip = np.array([0.0, Y(TAIL_TIP_PX[1]), Z(TAIL_TIP_PX[0])])
    tail_skin(m, level, path, radii, (0, 2, 4, 5, 6), tail_colour, tip)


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

# The monkey's rig (library/creatures/monkey.json, which macaque.json is
# `like`): bone, parent, joint in metres on the rest pose (traced size), blend
# distance in game metres.
FEED = {"feed_head": -0.15, "feed_crouch": 0.04}

BONES = [
    ("body", None, (0.0, Y(180), Z(360)), 0.0),
    ("neck", "body", (0.0, Y(200), Z(245)), 0.12),
    ("head", "neck", (0.0, Y(110), Z(178)), 0.05),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.015),
    ("ear_r", "head", tuple(EAR_BASE), 0.015),
    ("leg_fl", "body", (-0.074, Y(180), Z(246)), 0.06),
    ("leg_fl_low", "leg_fl", (-0.088, Y(302), Z(250)), 0.04),
    ("leg_hl", "body", (-0.066, Y(175), Z(492)), 0.06),
    ("leg_hl_low", "leg_hl", (-0.082, Y(326), Z(480)), 0.04),
    ("leg_fr", "body", (0.074, Y(180), Z(246)), 0.06),
    ("leg_fr_low", "leg_fr", (0.088, Y(302), Z(250)), 0.04),
    ("leg_hr", "body", (0.066, Y(175), Z(492)), 0.06),
    ("leg_hr_low", "leg_hr", (0.082, Y(326), Z(480)), 0.04),
    ("tail", "body", (0.0, Y(120), Z(540)), 0.04),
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
                      np.array([0.0, Y(140), Z(215)]), Y(150), Y(90))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
