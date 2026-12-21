"""Red fox, traced from refs/fox_sheet.jpg (the user's four-view sheet).

Started from the grey wolf (wolf.py): the same parts and rig, the tables
traced again from the side, top and front panels at 0.70 m nose to rump.
Against the wolf: a low body on short legs with black socks, a slim pointed
muzzle, big ears black at the back, white cheeks, chest and throat, and a
long brush hanging to the hocks with a white tip. No claw cones or nostril
slits (the coyote-v3 notes): the paws and nose pad are plain dark shells.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "fox"
TITLE = "Red fox"
GAME_CREATURE = "fox"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 0.50, -0.43)  # where views.py and compare.py aim their head shots (after SCALE)
# The tables are traced at a real red fox's size (0.70 m nose to rump, 0.42 m
# at the withers). The voxel fox is about 1.45 times that; built two thirds
# of the way to it (2026-12-13). overlay.py undoes it.
SCALE = 1.30
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/fox_sheet.jpg", crop=(1080, 60, 1900, 556), nose_px=24, rump_px=615,
                 ground_px=493, nose_z=-0.44, length=0.70, floor_cut=478, bg="fit"),
    "top": dict(image="refs/fox_sheet.jpg", crop=(140, 750, 1010, 975), nose_px=16, rump_px=660,
                mid_px=104, nose_z=-0.44, length=0.70, bg="rows"),
}


COAT = rgb(204, 132, 70)       # orange sides
COAT_TOP = rgb(210, 150, 98)   # the paler, sunlit back
SHADE = rgb(166, 96, 52)       # the deeper red-brown low on the flanks and the upper legs
CREAM = rgb(226, 218, 204)     # cheeks, lips, throat, chest, the tail tip
THROAT = rgb(196, 188, 176)    # the greyer white down the throat and belly
FACE = rgb(200, 126, 66)       # forehead and crown
MUZZLE = rgb(220, 160, 100)    # the bridge of the muzzle, pale orange
EYE_LINE = rgb(96, 62, 40)     # the dark line from the eye's front corner to the muzzle
EAR_BACK = rgb(74, 50, 36)     # black backs of the ears
EAR_IN = rgb(92, 68, 54)       # dark inside the ear, pale fur at its root
SOCK = rgb(54, 40, 32)         # black socks
PAW = rgb(62, 48, 38)
TAIL_DARK = rgb(120, 80, 52)   # the dark streak along the top of the brush
NOSE = rgb(36, 30, 26)
LID = rgb(40, 32, 26)
EYE = rgb(14, 12, 11)
ACCENTS = [NOSE, LID, EYE, SOCK, EAR_BACK]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (0.70 m nose to rump), widths from the top view; they carve the muscle groups:
    (-0.255, 0.33, 0.245, 0.045, 0.45),  # brisket
    (-0.225, 0.365, 0.225, 0.066, 0.32),
    (-0.19, 0.405, 0.200, 0.077, 0.30),  # under the shoulder mass
    (-0.145, 0.428, 0.192, 0.080, 0.32),
    (-0.10, 0.418, 0.190, 0.076, 0.38),  # the crease behind the shoulder
    (-0.04, 0.410, 0.192, 0.087, 0.48),  # ribcage, full
    (0.01, 0.410, 0.198, 0.088, 0.50),
    (0.06, 0.410, 0.212, 0.076, 0.48),  # flank hollow, the belly tucked up
    (0.11, 0.414, 0.222, 0.078, 0.45),  # under the haunch mass
    (0.16, 0.408, 0.232, 0.084, 0.45),
    (0.21, 0.390, 0.245, 0.072, 0.45),
    (0.25, 0.358, 0.262, 0.042, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a narrow back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.50 * w, top - 0.05 * d), (0.90 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(THROAT, SHADE, smooth(0.20, 0.25, y))  # pale belly under red-brown low flanks
    col = mix(col, COAT, smooth(0.25, 0.32, y))
    col = mix(col, COAT_TOP, smooth(0.36, 0.42, y))
    # the chest front is white, running up into the throat
    return mix(col, CREAM, smooth(-0.19, -0.235, z) * smooth(0.37, 0.30, y))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.31, -0.255), end=(0, 0.33, 0.265), jitter=0.0018 if level == 0 else 0.0012,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view, the white
    # throat ruff hanging under the jaw
    (-0.155, 0.43, 0.24, 0.070),
    (-0.205, 0.452, 0.240, 0.084),
    (-0.24, 0.462, 0.262, 0.086),
    (-0.265, 0.462, 0.272, 0.082),
    (-0.29, 0.452, 0.298, 0.072),
    (-0.312, 0.438, 0.335, 0.056),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate(NECK):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:
            # the ruff (not on the first slice, inside the shoulders): side points
            # pushed out and in, the pattern shifting each slice
            half = [(x * (1 + 0.06 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    zs = [z for z, *_ in NECK][::-1]
    crest = [t for _, t, _, _ in NECK][::-1]
    throat = [b for _, _, b, _ in NECK][::-1]

    def col(c, *_):
        # orange over the top and sides, the white throat ruff below
        hi, lo = np.interp(c[2], zs, crest), np.interp(c[2], zs, throat)
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        return mix(mix(CREAM, THROAT, 0.4), mix(COAT, FACE, 0.5), smooth(0.30, 0.44, f))

    skin(m, rings, col, start="flat", end=(0, 0.405, -0.325), jitter=0.004 if level == 0 else 0.002, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.415, -0.27])


HEAD_NOSE = np.array([0.0, 0.362, -0.44])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, top=0.74, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge;
    ruff flares the cheek fur out behind the eyes; top is how wide the flat
    top runs (the skull's broad, the muzzle's bridge narrow)."""
    pts = [(0, a), (top * w, 0.98 * a), (brow * w + 0.5 * ruff, 0.82 * a), (w + 1.1 * ruff, 0.22 * a), (0.98 * w + 0.9 * ruff, -0.25 * b),
           (jaw * w + 0.5 * ruff, -0.60 * b), (0.78 * jaw * w + 0.2 * ruff, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw, ruff, top.
# A broad skull with the white cheek tufts flaring to 0.096 m a side under the
# eyes (front panel), a flat forehead rising from the stop to the ears inside
# the painted outline (the far ear is drawn over the forehead), then a long,
# slim muzzle, shallower than the wolf's, to a small nose pad. Eyes 3.4 cm
# either side of the midline (front panel), on a tented bridge.


HEAD = [  # in metres, from the side view's columns, widths from the front and top views
    (0.04, (0.054, 0.056, 0.074, 0.92, 1.05, 0.024)),
    (0.14, (0.057, 0.064, 0.074, 0.94, 1.04, 0.036)),
    (0.24, (0.056, 0.068, 0.068, 0.98, 1.02, 0.036)),
    (0.34, (0.052, 0.066, 0.060, 1.04, 0.97, 0.026)),
    (0.42, (0.040, 0.060, 0.054, 1.06, 0.92, 0.008, 0.60)),
    (0.50, (0.031, 0.052, 0.049, 1.00, 1.04, 0.002, 0.40)),
    (0.58, (0.027, 0.044, 0.044, 0.94, 1.00, 0.0, 0.30)),
    (0.68, (0.023, 0.032, 0.038, 0.90, 0.94, 0.0, 0.30)),
    (0.78, (0.020, 0.024, 0.032, 0.90, 0.90, 0.0, 0.32)),
    (0.88, (0.017, 0.020, 0.023, 0.90, 0.84, 0.0, 0.36)),
    (0.93, (0.015, 0.017, 0.017, 0.92, 0.80, 0.0, 0.45)),
]


EYE_S = 0.48
EYE_UP = 0.030  # the eye's centre above the head axis: 0.42 m up, as on the sheet


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8, 10)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs along it

    def col(c, i, j):
        return col_face(c, i, j, min(j, k - 1 - j))

    def col_face(c, i, j, side_j):
        if i >= len(rows) - 1:
            return NOSE if side_j <= 3 else mix(CREAM, NOSE, 0.45)  # nose pad over the lip
        s = ss[max(i, 0)]
        if s >= 0.88 and side_j <= 2:
            return NOSE  # the top of the nose pad
        low = (4 <= side_j <= half) if level == 0 else (3 <= side_j <= half)
        if low:
            # white lips, chin and the cheek tufts under the eyes
            return mix(CREAM, THROAT, 0.3 * smooth(0.5, 0.1, s))
        top = side_j <= 1
        base = mix(FACE, MUZZLE, smooth(0.50, 0.70, s) if top else smooth(0.56, 0.72, s))
        # side_j 3 is the cheek from the eye line down: white from under the eye forward
        if side_j == 3:
            base = mix(base, CREAM, smooth(0.12, 0.26, s))
        if side_j == 2 and 0.50 <= s < 0.80:
            base = mix(base, EYE_LINE, 0.55 * smooth(0.50, 0.58, s))  # the dark tear line from the eye down the muzzle
        if s >= 0.66 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.6)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.004, jitter=0.0012 if level == 0 else 0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: a thin dark lid line flush with the face around a black domed eye,
    # under the brow (an amber iris read oddly at this size; the user asked for black). Every point is cast onto the head's
    # surface (kit.surface_hit), as on the elk.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.72 + t * 0.55 + v * 0.1)  # looking forward as on the sheet
        c0 = head_at(EYE_S) + v * EYE_UP
        # found by a ray straight in from the side: one along `look` entered the
        # muzzle 6 cm ahead of EYE_S, and one from behind hit the ruff
        c, n = surface_hit(HV, HT, c0 + u * side * 0.2, -u * side)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            # almond: pointed toward the nose, the front corner dropped, slanted
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.0145, y * 0.0085 - 0.0030 * max(0.0, x)))

        # kit.seat_eye levels the lid over the stop's facet ridges: laid point
        # by point on the face, the lid crumpled over them
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0005, depth=0.004)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0016)  # a black domed eye

    return t, u, v


EAR_BASE = np.array([0.062, 0.462, -0.285])


EAR_TIP = np.array([0.094, 0.548, -0.288])


def ear(m, level, side):
    """A pointed ear, broad at the root, cupped open to the front; shorter
    than the coyote's for the head."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.38 * side, 0.0, -1.0]))  # the opening looks forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs narrow and deep into the skull: a wide root at the
    # skull's edge left the ear's outer corner hanging in the air beside it
    rows = [(-0.34, 0.022, 0.015), (-0.04, 0.044, 0.025), (0.30, 0.040, 0.022), (0.62, 0.026, 0.015), (0.86, 0.011, 0.007)]  # broad at the root, as on the sheet
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # front edge, the hollow, the other front edge, the back
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j in (0, 1):  # inside: pale fur at the root, dark up the hollow
            return mix(CREAM, EAR_IN, smooth(-0.10, 0.25, f)) if i >= 0 else FACE
        return mix(mix(FACE, EAR_BACK, 0.5), EAR_BACK, smooth(0.15, 0.45, f))  # black backs

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps forward and the far hind further (leg()).


FORE = [
    (0.040, -0.115, 0.370, 0.014, 0.028, 0.028),  # top of the shoulder blade
    (0.056, -0.155, 0.310, 0.028, 0.056, 0.050),  # shoulder mass
    (0.064, -0.172, 0.250, 0.028, 0.040, 0.044),  # point of the shoulder, upper arm
    (0.060, -0.140, 0.190, 0.024, 0.032, 0.032),  # elbow
    (0.056, -0.133, 0.140, 0.020, 0.024, 0.024),  # forearm
    (0.053, -0.130, 0.090, 0.016, 0.019, 0.019),
    (0.052, -0.130, 0.055, 0.017, 0.021, 0.020),  # wrist
    (0.052, -0.135, 0.030, 0.017, 0.021, 0.019),  # pastern
    (0.052, -0.146, 0.014, 0.022, 0.034, 0.022),  # paw
    (0.052, -0.150, 0.0, 0.022, 0.040, 0.022),    # sole
]


HIND = [
    (0.036, 0.150, 0.345, 0.018, 0.045, 0.045),   # hip
    (0.052, 0.170, 0.300, 0.032, 0.085, 0.080),   # haunch
    (0.060, 0.175, 0.235, 0.031, 0.072, 0.068),   # thigh
    (0.058, 0.190, 0.185, 0.026, 0.045, 0.050),   # stifle
    (0.056, 0.220, 0.150, 0.021, 0.032, 0.036),   # gaskin, running down and back
    (0.054, 0.250, 0.115, 0.018, 0.024, 0.030),   # hock, pointed behind
    (0.052, 0.250, 0.075, 0.016, 0.019, 0.019),   # hind cannon
    (0.052, 0.245, 0.038, 0.017, 0.020, 0.019),
    (0.052, 0.236, 0.016, 0.021, 0.032, 0.022),   # paw
    (0.052, 0.232, 0.0, 0.021, 0.038, 0.022),     # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 6, 8, 9) if fore else (0, 1, 2, 4, 5, 7, 8, 9)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand a little forward of the near ones, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (-0.045, 0.40)) if fore else ((0.0, 1.0) if side < 0 else (-0.095, 0.38))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        # v points back along the leg; the front of the leg is -v
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.26), c[2]]))
        # black socks up to the elbow in front and the hock behind, red-brown above
        sock = 0.17 if fore else 0.12
        return mix(SOCK, mix(SHADE, body_c, smooth(0.22, 0.32, c[1])), smooth(sock - 0.03, sock + 0.03, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.003, end="flat", jitter=0.0012 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line, from inside the rump down and back to the tip; side view centre, top view half-width
    ((0.0, 0.355, 0.225), 0.028),
    ((0.0, 0.305, 0.275), 0.042),
    ((0.0, 0.245, 0.315), 0.052),
    ((0.0, 0.190, 0.355), 0.056),
    ((0.0, 0.145, 0.395), 0.054),
    ((0.0, 0.112, 0.430), 0.044),
    ((0.0, 0.095, 0.455), 0.028),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3, 5, 6)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.30, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]
    tip = (0.0, 0.086, 0.478)

    def col(c, *_):
        # orange, a dark streak along the top half, the last 7 cm white
        col = mix(COAT, TAIL_DARK, 0.65 * smooth(0.0, 0.03, c[1] - (0.80 * (0.40 - c[2]) + 0.17)) * smooth(0.25, 0.30, c[2]))
        return mix(col, CREAM, smooth(0.395, 0.415, c[2]))

    skin(m, rings, col, start="flat", end=tip, jitter=0.0025 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.35, -0.16])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.35, 0.47, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/fox.json "rig", which arctic_fox and
# rime_fox are `like`): bone, parent, joint in metres on the rest pose
# (standing square, head straight) at the traced size (build() applies SCALE),
# and how far past the joint the surface blends from the parent's turn into
# the bone's own. The neck joint sits low in the chest so the neck rises
# steeply from it and the head swings out ahead of the paws when it feeds.
# Feeding at a kill (docs/CREATURES.md): the coyote's head lift, but a smaller
# crouch, since 0.08 pushed the elbows out as shards.
FEED = {"feed_head": -0.25, "feed_crouch": 0.03}

BONES = [
    ("body", None, (0.0, 0.33, 0.0), 0.0),
    ("neck", "body", (0.0, 0.33, -0.175), 0.08),
    ("head", "neck", (0.0, 0.405, -0.26), 0.045),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.062, 0.28, -0.165), 0.07),
    ("leg_fl_low", "leg_fl", (-0.056, 0.15, -0.134), 0.035),
    ("leg_hl", "body", (-0.060, 0.33, 0.16), 0.07),
    ("leg_hl_low", "leg_hl", (-0.054, 0.115, 0.25), 0.035),
    ("leg_fr", "body", (0.062, 0.28, -0.165), 0.07),
    ("leg_fr_low", "leg_fr", (0.056, 0.15, -0.134), 0.035),
    ("leg_hr", "body", (0.060, 0.33, 0.16), 0.07),
    ("leg_hr_low", "leg_hr", (0.054, 0.115, 0.25), 0.035),
    ("tail", "body", (0.0, 0.35, 0.235), 0.035),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "body+neck+head", neck, ()), ("head", "head", head, ()),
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
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
