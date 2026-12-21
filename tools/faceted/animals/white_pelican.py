"""White pelican (the sheets paint a white pelican), traced from refs/pelican_perched.jpg and refs/pelican_flying.jpg
(the user's four-view sheets: perched on a stump, and flying), with
refs/pelican_swimming.jpg as the reference for how it floats.

The sheets paint a white pelican (cream body, pale coverts, black flight
feathers, a pink bill over a yellow pouch). The shape follows them; so do the
colours, though the library entry is a brown pelican.

On the library brown pelican's rig (library/creatures/brown_pelican.json):
body, a neck bone and the head, two-bone wings and a tail, no legs, so the
orange feet are tagged `body` as the gull's are. The code is the heron's
(heron.py: an S neck, folded twins) with the goose's body sections and a
pelican's head: the long bill and its throat pouch are skins of their own,
rigid on the head bone.

Every table is in the perched side panel's pixels (crop 1120,60: x along the
bird, rows down), turned into metres by `P` at 1.25 m bill tip to tail tip, a
real brown pelican (the sheet's bird is a white pelican, about 1.6 m). That is
the perched frame, with the standing bird's feet at y = 0. The rest pose is
that bird turned REST_TILT nose up about the body, so its back lies about as
level as the swimming sheet's, and lowered so the waterline (0.26 m in game
above the model's floor, where circle.rs floats a gull-like bird) crosses the
body just above the belly. flight.rs poses a bird afloat in its rest pose, so
this is how it floats. `build(perched=True)` leaves the turn out, for the
perched side overlay.

SCALE: the voxel pelican is 1.98 m bill to tail and 2.9 m across, 1.58 times a
real one; halfway is 1.29, which gives 1.61 m and a span close to the voxel one.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "white_pelican"
TITLE = "White pelican"
GAME_CREATURE = "white_pelican"  # the library brown_pelican is its brown form (brown_pelican.py)
SCALE = 1.29
ORGANIC = 1.0

K = 1.25 / 549  # metres a pixel on the perched side panel (bill tip x 32 to tail tip x 581)


def P(x, row):
    """Perched side panel pixel -> (z, y) in the perched frame."""
    return (x - 330) * K, (442 - row) * K


def Pv(x, row, xx=0.0):
    z, y = P(x, row)
    return np.array([xx, y, z])


# The rest pose is the bird afloat, as the swimming sheet holds it: the perched
# bird turned nose down by REST_TILT about PIVOT, so the back lies nearly
# level, the neck and head turned back up by NECK_LIFT about the neck joint
# (the swimming bird's bill points 0.57 rad down where the perched one's
# points 0.75), then lowered onto the waterline.
REST_TILT = 0.20
NECK_LIFT = 0.43
PIVOT = Pv(350, 290)
WATERLINE = 0.26 / SCALE  # circle.rs floats a gull-like bird 0.26 m (game) over its floor
SINK = 0.045              # how far the belly sits below the waterline
# The perched body's middle line slopes 0.25 rad tail down; turned down by
# REST_TILT, 0.05 at rest. Flight tips it 0.12 further (2026-12-17).
BODY_SLOPE = 0.25 - REST_TILT
FLY_TIP = BODY_SLOPE + 0.12
FLY_HEAD = 1.2  # the head turns back up by more than the tip, so the glide's bill points about 24 degrees
# down as refs/pelican_flying.jpg draws it (at 0.1 it pointed 36 down); the floating rest pose is unchanged
FLY_NECK = 0.0  # the sheet flies with the neck folded back on the shoulders, as it floats
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD, "fly_neck": FLY_NECK}
CARRY = ["neck"]
SPAN_K = 1.15   # the sheet's span is 1.55 of the bird's length; a real pelican's is about 1.75
CHORD_K = 1.2   # the trailing edge moved back from the leading edge (2026-12-17)


def tilt_by(p, a):
    """Pitch nose up by a (turns -z toward +y) about the origin."""
    c, s = math.cos(a), math.sin(a)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def _rest_raw(V):
    return PIVOT + tilt_by(np.asarray(V, float) - PIVOT, -REST_TILT)


# ---------------------------------------------------------------- colours
WHITE = rgb(238, 230, 214)
WHITE_SHADE = rgb(216, 206, 188)
CREAM = rgb(240, 224, 184)       # the yellowish breast patch
CREAM_SHADE = rgb(220, 202, 160)
WING_TAN = rgb(190, 164, 136)    # folded coverts
WING_EDGE = rgb(222, 206, 184)   # their pale edges
WING_BROWN = rgb(150, 120, 94)
WING_DARK = rgb(108, 86, 70)
PRIMARY = rgb(70, 58, 52)        # flight feathers
COVERT = rgb(226, 214, 190)      # the spread wing's pale coverts
SECONDARY = rgb(118, 100, 86)
UNDER = rgb(222, 210, 186)       # pale under-coverts
UNDER_DARK = rgb(96, 84, 76)
BILL = rgb(234, 194, 158)        # pink-orange upper mandible
BILL_DARK = rgb(204, 152, 116)
HOOK = rgb(226, 184, 74)
POUCH = rgb(234, 196, 112)
POUCH_DARK = rgb(196, 146, 86)
FACE = rgb(150, 142, 140)        # bare grey skin round the bill's base
FEET = rgb(228, 160, 98)
LID = rgb(178, 120, 66)
EYE = rgb(16, 12, 10)
ACCENTS = [EYE, LID, HOOK]



# ---------------------------------------------------------------- body
# Sections at constant z (the perched side panel's columns): x, back row,
# belly row, half-width (px), the widths from the perched top panel (drawn
# 1.3 times the side's scale) and the front panel. The perched body is round
# and fluffed; in flight it is sleek (SLEEK of the round width and depth).
BODY = [
    (176, 218, 240, 30),
    (186, 196, 262, 44),
    (200, 188, 284, 58),
    (222, 184, 306, 70),
    (252, 180, 333, 78),
    (282, 174, 347, 86),
    (312, 170, 361, 92),
    (352, 173, 375, 94),
    (392, 184, 380, 88),
    (432, 199, 379, 76),
    (472, 226, 385, 60),
    (506, 262, 390, 44),
    (530, 304, 394, 26),
]
BODY_END = (548, 362)
FAR_BODY = (0, 2, 4, 6, 8, 10, 12)
SLEEK = (0.70, 0.66)  # half-width, depth: the flying sheet's body is about this of the perched one's


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.92 * w, top - 0.25 * d), (w, top - 0.50 * d),
           (0.90 * w, top - 0.76 * d), (0.52 * w, top - 0.96 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def wing_low_row(x):
    """Row of the folded wing's lower edge at column x (the dark band)."""
    return float(np.interp(x, [290, 350, 400, 450, 500, 545], [275, 315, 340, 356, 372, 392]))


def wing_front_x(row):
    """Column of the folded wing's front edge (the bend) at a row."""
    return 255 + (row - 195) * 0.45


def px_of(c):
    """Perched-frame point -> (column, row) on the side panel."""
    return c[2] / K + 330, 442 - c[1] / K


def body_colour_for(round_):
    def col(c, i, j):
        x, row = px_of(c)
        tone = hash3(c * 23.0)
        if row < 300 and x < 300 and c[1] > 0:  # the breast's yellow patch, under the neck
            if x < 240 or row > 230:
                return mix(CREAM, CREAM_SHADE, 0.2 + 0.4 * tone)
        if round_ and row < wing_low_row(x) and x > wing_front_x(row):
            return mix(WING_TAN, WING_BROWN, 0.3 + 0.4 * tone)  # under the folded wing's edge
        if row > 360:
            return mix(WHITE_SHADE, CREAM_SHADE, 0.3 * tone)
        return mix(WHITE, WHITE_SHADE, 0.2 + 0.5 * tone)
    return col


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for x, top, bot, w in rows:
        z, yt = P(x, top)
        _, yb = P(x, bot)
        mid, half = (yt + yb) / 2, (yt - yb) / 2 * kd
        rings.append(np.array([(xx, y, z) for xx, y in full_ring(section(mid + half, mid - half, w * K * kw, level))]))
    z0, y0 = P(170, 229)
    z1, y1 = P(*BODY_END)
    if not round_:
        _, ym = P(530, 349)
        y1 = ym + (y1 - ym) * kd
    skin(m, rings, body_colour_for(round_), start=(0.0, y0, z0), end=(0.0, y1, z1),
         jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [P(r[0], 0)[0] for r in BODY]
    mids = [(P(0, r[1])[1] + P(0, r[2])[1]) / 2 for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, mids)), z])


# ---------------------------------------------------------------- neck
# The S of the neck: slices square to its middle line from inside the breast
# up into the back of the head: centre (x, row), half-width, depth ahead of
# the line and behind it (px). Its front above the third slice is behind the
# pouch.
NECK_ROWS = [
    (216, 246, 32, 34, 34),
    (210, 196, 30, 36, 30),
    (218, 160, 27, 34, 31),
    (234, 131, 25, 32, 31),
    (252, 106, 24, 29, 31),
    (266, 82, 23, 25, 30),
    (274, 64, 21, 19, 25),  # into the head
]
FAR_NECK = (0, 2, 4, 6)


def neck_half(w, f, b, level=0):
    pts = [(0, f), (0.66 * w, 0.80 * f), (w, 0.05 * f), (0.70 * w, -0.74 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in FAR_NECK]
    path = [Pv(x, r) for x, r, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(neck_half(w * K, f * K, b * K, level)))
             for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]

    def col(c, i, j):
        x, row = px_of(c)
        tone = hash3(c * 19.0)
        if row > 200 and x < 232:
            return mix(CREAM, WHITE, 0.4 + 0.3 * tone)
        return mix(WHITE, WHITE_SHADE, 0.15 + 0.45 * tone)

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * 0.02,
         jitter=0.002 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = Pv(298, 50)
HEAD_NOSE = Pv(192, 58)  # where the bill leaves the face


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.55 * w, 0.94 * a), (brow * w, 0.56 * a), (w, 0.10 * a), (0.92 * w, -0.36 * b),
           (0.66 * w, -0.76 * b), (0.30 * w, -0.97 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD = [  # s along the head: half-width, above the axis, below it (px), brow
    (0.00, (22, 24, 40, 0.90)),
    (0.20, (30, 34, 40, 0.92)),
    (0.45, (36, 41, 31, 0.95)),
    (0.70, (35, 38, 18, 1.00)),
    (0.88, (27, 28, 11, 1.00)),
    (1.00, (16, 19, 8, 0.96)),
]
FAR_HEAD = (0, 2, 4, 5)
EYE_S = 0.80
EYE_UP = 8 * K


def head_colour(c, i, j):
    x, row = px_of(c)
    if x < 232 and row > 52:  # the bare grey skin round the bill's base, under the eye
        return mix(FACE, WHITE_SHADE, 0.15 * hash3(c * 23.0))
    return mix(WHITE, WHITE_SHADE, 0.15 + 0.35 * hash3(c * 23.0))


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(w * K, a * K, b * K, br, level=level)))
             for p, (t, u, v), (_, (w, a, b, br)) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.10), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: black in an orange-brown ring, on the side of the head turned a
    # little forward down the bill
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.75 + t * 0.60 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.2 * max(0.0, x)
            ring.append((x * 0.0210, y * 0.0180))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0012, sink=0.0006)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.62
        if level == 0:
            skin(m, [outer, lid, iris], lambda *_: LID, start="flat", end="flat")
        else:
            skin(m, [outer, iris], lambda *_: LID, start="flat", end="flat")
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0030)
    return t, u, v


# The upper mandible: a long flat blade from inside the face to the hook,
# along its middle line: (x, row), half-width, half-depth (px).
BILL_PATH = [
    (212, 60, 18, 15),
    (180, 78, 17, 14),
    (150, 101, 16, 12),
    (125, 118, 15, 10),
    (100, 140, 13, 9),
    (75, 161, 12, 8),
    (54, 180, 10, 8),
]
BILL_TIP = Pv(38, 207)  # the hook, turned down


def bill_half(w, d, level=0):
    pts = [(0, d), (0.70 * w, 0.75 * d), (w, 0.0), (0.80 * w, -0.70 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 4, 6)]
    path = [Pv(x, r) for x, r, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w * K, d * K, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    k = len(rings[0])
    n = len(rings)

    def col(c, i, j):
        if i >= n - 1:
            return HOOK
        if i == 0 and j not in (0, k - 1):
            return FACE
        if j in (0, k - 1):  # the ridge
            return BILL_DARK
        return mix(BILL, BILL_DARK, 0.15 + 0.25 * hash3(c * 31.0))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# The lower mandible and its pouch, slung under the upper one: middle (x,
# row), half-width, half-depth square to its line (px), from under the head
# to near the hook.
POUCH_PATH = [
    (252, 86, 20, 11),
    (225, 99, 19, 14),
    (200, 112, 18, 16),
    (175, 126, 17, 17),
    (150, 142, 16, 17),
    (125, 155, 14, 18),
    (100, 172, 13, 14),
    (80, 183, 11, 9),
    (62, 194, 8, 5),
]
POUCH_TIP = Pv(46, 201)
FAR_POUCH = (0, 2, 4, 6, 8)


def pouch_half(w, d, level=0):
    pts = [(0, d), (0.80 * w, 0.80 * d), (w, 0.1 * d), (0.84 * w, -0.55 * d), (0.45 * w, -0.92 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def pouch(m, level):
    rows = POUCH_PATH if level == 0 else [POUCH_PATH[i] for i in FAR_POUCH]
    path = [Pv(x, r) for x, r, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(pouch_half(w * K, d * K, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    k = len(rings[0])

    def col(c, i, j):
        x, row = px_of(c)
        if j in (0, k - 1):  # the lower mandible's edge along the top
            return BILL_DARK
        if x > 215:  # the darker skin at the pouch's back
            return mix(POUCH_DARK, POUCH, 0.3 * hash3(c * 37.0))
        return mix(POUCH, POUCH_DARK, 0.15 + 0.3 * hash3(c * 37.0))

    skin(m, rings, col, start=path[0] + fr[0][0] * 0.02, end=POUCH_TIP, organic=0.0)


# The shaggy crest at the nape: a few short plumes laid back off the crown.
CREST = [((292, 22), (314, 24)), ((298, 36), (318, 46)), ((300, 52), (314, 66))]


def crest(m, level):
    for q, ((x0, r0), (x1, r1)) in enumerate(CREST if level == 0 else CREST[1:2]):
        a, b = Pv(x0, r0), Pv(x1, r1)
        fr = path_frames([a, b])
        ring = place(a, fr[0][1], fr[0][2], poly(3, 0.012, 0.007, math.pi / 2))
        skin(m, [ring], lambda c, *_: mix(WHITE, WHITE_SHADE, 0.4 * hash3(c * 11.0)), start=a - fr[0][0] * 0.02, end=b)


# ---------------------------------------------------------------- tail
# A short fan under the folded primaries: (x, row), half-width, half-thickness (px).
TAIL = [
    (488, 350, 26, 10),
    (528, 372, 38, 6),
    (566, 392, 56, 3),
]


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    path = [Pv(x, r) for x, r, *_ in TAIL]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w * K, h * K, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, TAIL)]
    wl = TAIL[-1][2] * K
    rings.append(np.array([p + fr[-1][0] * (0.030 * (1.0 - 0.6 * abs(p[0]) / wl)) for p in rings[-1]]))
    n = len(rings)
    skin(m, rings, lambda c, i, j: mix(WHITE_SHADE, WING_TAN, 0.5) if i == n - 2 else mix(WHITE, WHITE_SHADE, 0.3 + 0.3 * hash3(c * 29.0)),
         start=path[0] - fr[0][0] * 0.03, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- feet
# No leg bones: the orange feet are tagged `body` and tucked back under the
# tail, as the flying sheet draws them; afloat they are under the water.
FOOT = [(410, 352, 0.050), (452, 372, 0.056), (490, 382, 0.060)]


def foot(m, level, side):
    path = [Pv(x, r, xx * side) for x, r, xx in FOOT]
    fr = path_frames(path, flip_up=False)
    rr = [0.016, 0.012, 0.010]
    rings = [place(p, u, v, poly(4, r, r, 0.3)) for p, (t, u, v), r in zip(path, fr, rr)]
    skin(m, rings, lambda c, *_: FEET, start=path[0] - fr[0][0] * 0.01, end=None)
    # the folded web trailing back from the last ring: a flat lens
    tipp = path[-1] + fr[-1][0] * 0.11 + fr[-1][1] * 0.0 - UP * 0.004
    last = rings[-1]
    web = np.array([last[0], last[1] + fr[-1][1] * 0.02 * side, last[2], last[3] - fr[-1][1] * 0.02 * side])
    skin(m, [last, web], lambda c, *_: FEET, start=None, end=tipp)


# ---------------------------------------------------------------- wings
# The planform from the flying top view (crop 330,530,720,1075; bill tip x 16,
# tail tip x 368, midline row 282), at KT metres a pixel, the span past the
# root stretched by SPAN_K and the chord by CHORD_K: per station its distance
# out from the midline (px), leading and trailing edges (column, px) and the
# thickness (m). Built level in the wing's own frame (z back from the root's
# leading edge), then tilted head up by FLY_TIP in the rest frame.
KT = 0.003795  # set so the glide's bill tip to tail tip is the sheet's 352 px
SHOULDER = Pv(284, 222, 0.085)  # the right wing's joint, inside the body (perched frame)
ROOT_LEAD = 167
WING_SHEET = [  # d, lead, trail, thickness
    (24, 167, 284, 0.046),
    (40, 167, 284, 0.042),
    (60, 179, 283, 0.036),
    (80, 178, 286, 0.030),
    (100, 172, 284, 0.025),
    (120, 164, 278, 0.020),
    (136, 161, 270, 0.017),
    (160, 167, 259, 0.013),
    (184, 172, 257, 0.010),
    (208, 178, 254, 0.008),
    (232, 184, 247, 0.006),
]
FAR_WING = (0, 2, 4, 6, 8, 10)
WRIST_D = 136


def span_x(d):
    return SHOULDER[0] + (d - 24) * KT * SPAN_K


WING = [(span_x(d), (lead - ROOT_LEAD) * KT, (lead - ROOT_LEAD + (trail - lead) * CHORD_K) * KT, t)
        for d, lead, trail, t in WING_SHEET]
WRIST_X = span_x(WRIST_D)
WRIST_LEAD = (161 - ROOT_LEAD) * KT
FINGERS = [  # root (d, column), tip (d, column), root width (px)
    ((228, 186), (254, 190), 11),
    ((230, 200), (272, 212), 14),
    ((230, 216), (266, 228), 13),
    ((228, 232), (254, 244), 11),
]


def wing_tilt(p):
    """Wing frame -> perched frame about the shoulder: in the rest frame the
    wing is tilted head up by FLY_TIP, and the perched frame is the rest one
    turned nose up by REST_TILT."""
    return tilt_by(p, FLY_TIP + REST_TILT)


def wing_point(side, x, y, z):
    q = wing_tilt(np.array([x - SHOULDER[0], y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.10 * c, 0.50 * t), (lead + 0.34 * c, 0.62 * t), (lead + 0.66 * c, 0.38 * t),
           (trail, 0.03 * t), (lead + 0.62 * c, -0.14 * t), (lead + 0.28 * c, -0.28 * t), (lead + 0.08 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and k > 1:
            trail += 0.014  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        hand = x > WRIST_X - 0.02
        tone = hash3(c * 13.0)
        if j >= top_n - 1:  # the underside: pale coverts, dark flight feathers behind
            f = (j - top_n + 1) / max(len(rings[0]) - top_n, 1)  # 0 trailing edge .. 1 leading edge
            if hand or f < 0.45:
                return mix(UNDER_DARK, PRIMARY, 0.4 * tone)
            return mix(UNDER, WHITE_SHADE, 0.4 * tone)
        f = j / max(top_n - 2, 1)  # 0 leading edge, 1 trailing edge
        if hand:
            return mix(PRIMARY, WING_DARK, 0.35 * tone)
        if f < 0.55:
            return mix(COVERT, WING_TAN, 0.2 + 0.4 * tone + 0.3 * f)
        return mix(SECONDARY, WING_DARK, 0.3 + 0.4 * tone)

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    for (rd, rc), (td, tc), wd in FINGERS if level == 0 else FINGERS[1:3]:
        rx, rz = span_x(rd), (rc - ROOT_LEAD) * KT
        tx, tz = span_x(td), (tc - ROOT_LEAD) * KT
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd * KT / 2
        pts = []
        for s, ws in ((0.0, 1.0), (0.6, 0.8)):
            cx, cz = rx + d[0] * s, rz + d[1] * s
            th = 0.006 * (1.0 - 0.5 * s)
            pts.append([wing_point(side, cx + a * n2[0] * ws, yy, cz + a * n2[1] * ws) for a, yy in
                        ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        skin(m, [np.array(p) for p in pts], lambda c, i, j: PRIMARY if j < 2 else UNDER_DARK, start="flat", end=tipp)


# ---------------------------------------------------------------- folded wings
# What the floating or perched pelican shows of its wings: a thin shell over
# the flank from the bend at the foot of the neck back to the dark primaries
# over the tail, cast from the spine onto the round body and lifted by LIFT
# (heron.py). Columns of the perched side panel.
FOLD_X = [262, 290, 330, 380, 430, 476, 506, 524]
FOLD_TIP = Pv(576, 404, 0.030)
LIFT = 0.012
THICK = 0.009


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 5 if level == 0 else 3
    xs = FOLD_X if level == 0 else [FOLD_X[i] for i in (0, 2, 4, 6, 7)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(x):
        row = wing_low_row(x)
        # ahead of the bend's line the wing's front edge rounds up toward the shoulder
        row = min(row, 195 + (x - 255) / 0.45)
        return P(x, row)[1]

    outer_rings, inner_rings = [], []
    for x in xs:
        z = P(x, 0)[0]
        c = spine_at(z)
        lo_y = lower_y(x)
        a, b = math.radians(14.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(14.0)
        bot = max(a, top + 0.05)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face, against the body
            return WING_DARK
        x, row = px_of(c)
        tone = hash3(c * 13.0)
        if x > 495 + (row - 330) * 0.5:  # the primaries, crossed over the tail
            return mix(PRIMARY, WING_DARK, 0.3 * tone)
        if j == n - 2:  # the dark band along the lower edge
            return mix(WING_DARK, WING_BROWN, 0.4 * tone)
        band = 0.5 + 0.5 * math.sin(math.floor((x * 0.8 - row * 0.6) / 18.0) * 2.4)
        return mix(mix(WING_TAN, WING_EDGE, 0.5 * band), WING_BROWN, 0.35 * tone)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0, perched=False):
    """The folded wings and the round body, in the rest frame, each tagged
    with its bone: (V, T, C, tags), for export.py's `folded`."""
    mb = Model()
    body(mb, 0, round_=True)
    bm = (mb.V[0], mb.T[0])
    m = Model()
    m.tag = "body"
    body(m, level, round_=True)
    for side, nm in ((-1, "wing_l"), (1, "wing_r")):
        m.tag = nm
        folded_wing(m, level, side, bm)
    V, T, C = m.arrays()
    if not perched:
        V = to_rest(V)
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rest frame
def _lowest_belly():
    m = Model()
    body(m, 0, round_=True)
    V = _rest_raw(m.V[0])
    return V[:, 1].min()


DY = (WATERLINE - SINK) - _lowest_belly()
NECK_JOINT = Pv(214, 205)   # at the foot of the S, in the breast's top
HEAD_JOINT = Pv(262, 88)    # where the neck meets the back of the skull
LIFTED = ("head:rigid", "neck")  # the parts NECK_LIFT turns


def to_rest(V, lift=None):
    """Perched frame -> rest frame; `lift` selects the rows NECK_LIFT turns
    (True: all of them)."""
    V = _rest_raw(V)
    if lift is not None:
        nj = _rest_raw(NECK_JOINT)
        if lift is True:
            V = nj + tilt_by(V - nj, NECK_LIFT)
        else:
            V[lift] = nj + tilt_by(V[lift] - nj, NECK_LIFT)
    return V + np.array([0.0, DY, 0.0])


def from_rest(V, lift):
    V = np.asarray(V, float) - np.array([0.0, DY, 0.0])
    nj = _rest_raw(NECK_JOINT)
    V[lift] = nj + tilt_by(V[lift] - nj, -NECK_LIFT)
    return PIVOT + tilt_by(V - PIVOT, REST_TILT)


HEAD_FOCUS = tuple(to_rest(Pv(220, 80), lift=True) * SCALE)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library pelican's rig. Bone, parent, joint (rest frame), blend (game m).
_PERCHED_BONES = [
    ("body", None, Pv(350, 290), 0.0),
    ("neck", "body", NECK_JOINT, 0.10),
    ("head", "neck", HEAD_JOINT, 0.07),
    ("wing_l", "body", SHOULDER * np.array([-1.0, 1.0, 1.0]), 0.05),
    ("wing_l_tip", "wing_l", wrist(-1), 0.06),
    ("wing_r", "body", SHOULDER, 0.05),
    ("wing_r_tip", "wing_r", wrist(1), 0.06),
    ("tail", "body", Pv(488, 350), 0.05),
]
BONES = [(b, p, tuple(float(v) for v in to_rest(j, lift=True if b == "head" else None)), bl)
         for b, p, j, bl in _PERCHED_BONES]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the heron's:
# with folded twins it only steers the spread wing while it shrinks.
# Swept back and a little down with the chord lying nearly flat, so the shrinking
# spread wing tucks along the flanks as it folds. At back 100 / 108 it pointed up
# and back over the back at half fold. Found by scoring how far the wing stands
# above the back or under the belly at fold 0.2-0.8.
FOLD_INNER = dict(back=70.0, lean=85.0, turn=-10.0)
FOLD_HAND = dict(back=80.0, lean=70.0, turn=0.0)


def fold_frame(back, lean, turn):
    p, b, y = map(math.radians, (back, lean, turn))
    d = np.array([-math.sin(y) * math.sin(p), -math.cos(p), math.cos(y) * math.sin(p)])
    up = np.array([0.0, math.sin(p), math.cos(p)])
    up = unit(up - d * (up @ d))
    out = unit(np.cross(up, d))
    c = unit(up * math.cos(b) - out * math.sin(b))
    return d, np.cross(c, d), c


def to_euler(R):
    """R = Ry(yaw) Rx(pitch) Rz(roll) (glam EulerRot::YXZ), the smaller of the two solutions."""
    b = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    a = math.atan2(R[0, 2], R[2, 2])
    c = math.atan2(R[1, 0], R[1, 1])
    alt = (a - math.copysign(math.pi, a), math.copysign(math.pi, b) - b, c - math.copysign(math.pi, c))
    one = (b, a, c)
    two = (alt[1], alt[0], alt[2])
    return min((one, two), key=lambda e: sum(abs(x) for x in e))


def euler_yxz(pitch, yaw, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


def fold_angles(inner=None, hand=None):
    # the spread wing's span, normal and chord in the rest frame
    rest_ax = np.stack([X, tilt_by(np.array([0.0, 1.0, 0.0]), FLY_TIP), tilt_by(np.array([0.0, 0.0, 1.0]), FLY_TIP)], 1)
    R0 = np.stack(fold_frame(**(inner or FOLD_INNER)), 1) @ rest_ax.T
    R1 = R0.T @ np.stack(fold_frame(**(hand or FOLD_HAND)), 1) @ rest_ax.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


def marks():
    return [("body", "body", body, ()), ("neck", "neck", neck, ()),
            ("head", "head:rigid", head, ()), ("bill", "head:rigid", bill, ()), ("pouch", "head:rigid", pouch, ()),
            ("crest", "head:rigid", crest, ()),
            ("tail", "tail", tail, ()), ("foot_l", "body", foot, (-1,)), ("foot_r", "body", foot, (1,)),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread", perched=False):
    """The rest pose (afloat, wings spread), or with `perched` the bird as the
    perched side panel stands it. wings: 'spread', 'folded' (the twins swapped
    in, as the game draws it afloat), 'flight' (a glide) or 'none'."""
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    V = to_rest(V, lift=np.isin(np.array(TAGS), LIFTED))
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        V = pose_wings(V, "none")
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    if perched:
        V = from_rest(V, np.isin(np.array(TAGS), LIFTED))
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None, fly_head=None):
    """In the rest frame: the wings taken out ('none'), folded as flight.rs
    folds them ('folded'), or the whole bird in a glide ('flight': the head
    turned back up by fly_head of FLY_TIP, the body tipped forward by
    FLY_TIP)."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        fh = FLY_HEAD if fly_head is None else fly_head
        ax = unit(J["head"] - J["neck"])
        headish = tags == "head:rigid"
        _turn(V, headish, J["head"], euler_yxz(FLY_TIP * fh, 0.0, 0.0))
        _turn(V, np.ones(len(V), bool), J["body"], euler_yxz(-FLY_TIP, 0.0, 0.0))
        return V
    for sd, nm in ((-1, "l"), (1, "r")):
        inner = (tags == f"wing_{nm}+wing_{nm}_tip")
        tip = (tags == f"wing_{nm}_tip")
        if how == "none":
            V[inner | tip] = J[f"wing_{nm}"]
            continue
        J0, J1 = J[f"wing_{nm}"], J[f"wing_{nm}_tip"]
        (p0, y0, u0), (p1, y1, u1) = fold or WING_FOLD
        R0 = euler_yxz(p0, sd * y0, sd * u0)
        R1 = euler_yxz(p1, sd * y1, sd * u1)
        ax = unit(J1 - J0)
        for i in np.flatnonzero(inner | tip):
            p = V[i]
            if tip[i] or (p - J1) @ ax > 0:
                V[i] = J0 + R0 @ (J1 - J0 + R1 @ (p - J1))
            else:
                V[i] = J0 + R0 @ (p - J0)
    return V


WING_FOLD = fold_angles()

REFS = {
    # the perched side panel with the legs cut out of the mask (the rig has
    # none: the feet are tucked), the model as it stands there, wings folded
    "side": dict(image="refs/pelican_perched.jpg", crop=(1120, 60, 1720, 505), mask="refs/pelican_side_mask.png",
                 nose_px=32, rump_px=581, ground_px=442, nose_z=(32 - 330) * K, length=549 * K,
                 build=dict(wings="folded", perched=True)),
    # the flying top view (bill already to the left), the model in a glide
    "top": dict(image="refs/pelican_flying.jpg", crop=(330, 530, 720, 1075), bg="fit",
                nose_px=16, rump_px=368, mid_px=282, nose_z=-0.717, length=352 * KT,
                build=dict(wings="flight")),
}


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")
        Vf, _, _ = build(lv, wings="flight")
        Vf = Vf / SCALE
        sp = Vf[:, 0].max() - Vf[:, 0].min()
        L = Vf[:, 2].max() - Vf[:, 2].min()
        print(f"  glide (traced m): span {sp:.3f}, bill tip z {Vf[:, 2].min():.3f}, tail z {Vf[:, 2].max():.3f}, "
              f"length {L:.3f}, span/length {sp / L:.2f}")
