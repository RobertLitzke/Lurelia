"""Irish elk (Megaloceros), traced from refs/irish_elk_sheet.jpg (the user's four-view sheet).

Started from the cow elk (cow_elk.py: organic facets, seated eyes, the newer
ears) with the bull's rig. Tables traced at 3.7 m nose to rump, SCALE 1. It is
more upright than the sheet and very large, a little larger than the moose:
the head and neck are carried LIFT higher, and sizes.json scales it 1.135 (about
4.1 m nose to rump, 2.55 m at the withers).

The side panel's far legs are grey on a grey backdrop: no --bg cut kept them,
so the side mask (refs/irish_elk_side_mask.png) is the backdrop flooded from
the crop's edges with the sheet's dark outline as the wall.

The antlers are a palm on a short beam: a brow and a bez tine forward off the
beam, three tines rising off the palm's rim, one back off its rear edge, the
palm ending in a point. The front panel spans about 1.55 m a side; the top
panel shows less (1.25 m), foreshortened, and the front view was followed.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "irish_elk"
TITLE = "Irish elk"
GAME_CREATURE = "irish_elk"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 2.55, -1.55)  # where views.py and compare.py aim their head shots
SCALE = 1.0
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/irish_elk_sheet.jpg", crop=(1080, 30, 1760, 580), mask="refs/irish_elk_side_mask.png",
                 nose_px=12, rump_px=642, ground_px=538, nose_z=-2.30, length=3.7),
    "top": dict(image="refs/irish_elk_sheet.jpg", crop=(160, 620, 880, 980), bg="sat", nose_px=18, rump_px=680,
                mid_px=232, nose_z=-2.30, length=3.7),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(140, 96, 68)


COAT_TOP = rgb(166, 124, 94)


HIND_LEG = rgb(160, 136, 106)


COAT_DARK = rgb(96, 64, 46)


MANE = rgb(72, 50, 37)


CREST = rgb(128, 94, 70)


FACE = rgb(124, 90, 66)


MUZZLE = rgb(132, 102, 78)


NOSE_PAD = rgb(50, 42, 36)


NOSE = rgb(26, 21, 19)


LEG = rgb(168, 142, 110)


HOOF = rgb(58, 48, 42)


RUMP = rgb(150, 112, 84)


ANT_BASE = rgb(140, 112, 80)


ANT_MID = rgb(184, 158, 120)


ANT_TIP = rgb(214, 196, 162)


EAR_IN = rgb(84, 60, 44)


ACCENTS = [NOSE, NOSE_PAD, HOOF]


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (3.7 m nose to rump), widths from the top view; they carve the muscle groups:
    (-1.02, 1.82, 1.18, 0.22, 0.45),  # brisket
    (-0.92, 2.02, 1.08, 0.32, 0.30),
    (-0.78, 2.18, 1.04, 0.39, 0.28),  # under the shoulder mass
    (-0.55, 2.27, 1.03, 0.42, 0.34),  # withers
    (-0.32, 2.22, 1.03, 0.43, 0.42),  # the crease behind the shoulder
    (-0.08, 2.13, 1.03, 0.48, 0.52),  # ribcage, full
    (0.17, 2.10, 1.02, 0.50, 0.55),
    (0.42, 2.12, 1.04, 0.46, 0.50),   # flank hollow
    (0.66, 2.14, 1.12, 0.42, 0.45),   # under the haunch mass
    (0.90, 2.12, 1.22, 0.44, 0.42),
    (1.10, 2.04, 1.32, 0.41, 0.42),
    (1.26, 1.94, 1.44, 0.33, 0.45),
    (1.38, 1.78, 1.60, 0.18, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: flat back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(1.85, 2.15, c[1]))
    col = mix(col, COAT_DARK, 0.8 * smooth(1.40, 1.08, c[1]))
    zb = -0.82 - (2.20 - c[1]) * 0.22
    return mix(col, MANE, smooth(zb + 0.08, zb - 0.08, c[2]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 10, 12)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.50, -1.08), end=(0, 1.68, 1.43), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # along the neck's line from the chest to the back of the head: (share along it, half-depth
    # square to the line, half-width). It stands upright: the line rises about 52 degrees
    # from the chest and the head is carried LIFT higher and further back than the sheet's.
    (0.0, 0.58, 0.36),
    (0.2, 0.50, 0.33),
    (0.4, 0.42, 0.30),
    (0.6, 0.34, 0.26),
    (0.8, 0.27, 0.21),
    (1.0, 0.20, 0.16),
]
NECK_FROM = np.array([0.0, 1.68, -0.70])  # in the chest
NECK_TO = np.array([0.0, 2.40, -1.27])    # just inside the back of the head


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


SHAG = 0.035  # the throat mane's locks: ring points pushed out and in along the fringe


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3, 4, 5)]
    path = [NECK_FROM + (NECK_TO - NECK_FROM) * f for f, _, _ in rows]
    rings = []
    for i, (p, (t, u, v), (f, a, w)) in enumerate(zip(path, path_frames(path), rows)):
        half = neck_half(a, w, a)
        if level == 0 and 0 < i < len(rows) - 1:  # shaggy under the throat
            sg = SHAG * (1 if i % 2 else -1)
            half = [(x, y) if y > -0.3 * a else (x + sg * 0.5, y - abs(sg) * (1 if i % 2 else 0)) for x, y in half]
        rings.append(place(p, u, v, full_ring(half)))
    line = unit(NECK_TO - NECK_FROM)
    side = unit(np.cross(line, X))  # toward the crest, back and up
    if side @ UP < 0:
        side = -side

    def col(c, *_):
        d = (c - NECK_FROM) @ side
        f = (c - NECK_FROM) @ line / np.linalg.norm(NECK_TO - NECK_FROM)
        col = mix(MANE, CREST, smooth(-0.05, 0.20, d))
        return mix(col, mix(MANE, FACE, 0.5), smooth(0.80, 1.0, f) * smooth(-0.1, 0.1, d))

    skin(m, rings, col, start="flat", end=NECK_TO + line * 0.10, jitter=0.018 if level == 0 else 0.01, seed=1,
         organic=ORGANIC)


LIFT = np.array([0.0, 0.56, 0.35])  # the head carried higher than the sheet's, more upright


HEAD_BACK = np.array([0.0, 1.88, -1.60]) + LIFT


HEAD_NOSE = np.array([0.0, 1.71, -2.31]) + LIFT


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw. Measured on the
# side panel square to the axis (forehead from the painted brow, not the antler bases).


HEAD = [  # in metres
    (0.04, (0.17, 0.24, 0.29, 0.80, 0.75)),
    (0.18, (0.21, 0.28, 0.28, 0.92, 1.06)),
    (0.34, (0.215, 0.27, 0.23, 1.04, 0.92)),
    (0.46, (0.19, 0.245, 0.215, 0.88, 0.88)),
    (0.60, (0.16, 0.195, 0.18, 0.84, 0.82)),
    (0.74, (0.135, 0.135, 0.17, 0.83, 0.77)),
    (0.88, (0.12, 0.08, 0.12, 0.86, 0.72)),
    (0.97, (0.085, 0.045, 0.05, 0.88, 0.70)),
]


EYE_S = 0.34


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs along it

    def col(c, i, j):
        if i >= len(rows) - 1:
            return NOSE_PAD
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)
        if s >= 0.88 and side_j <= 1:
            return NOSE_PAD  # the top of the nose pad
        low = 4 <= side_j <= half - 1 if level == 0 else 3 <= side_j <= half - 1
        base = mix(mix(MANE, FACE, 0.5), FACE, smooth(0.04, 0.16, s) if low else smooth(0.08, 0.30, s))
        base = mix(base, MUZZLE, smooth(0.62, 0.86, s))
        if s >= 0.74 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.55)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: an almond lid set proud of the face, the eyeball sunk inside it, seated
    # with kit.seat_eye so no facet ridge pokes through.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.15 + v * 0.1)  # the eye looks a little forward
        c0 = head_at(EYE_S) + v * (0.46 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)  # in from the side, then turned
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            # almond: pointed toward the nose, the front corner dropped
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.052, y * 0.032 - 0.008 * max(0.0, x)))

        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        lid_col = FACE * 0.62
        # one closed skin: the lid's skirt, then the eyeball as its end cone
        skin(m, [outer, lid], lambda c, i, j: NOSE * 0.8 if i >= 1 else lid_col, start="flat", end=ball)
    return t, u, v


def ear(m, level, side):
    t, u, v = path_frames([head_at(0.10), head_at(0.2)])[0]
    base = head_at(-0.04) + u * side * 0.11 + v * 0.13
    # in world terms, traced: out (front panel), up and back (side panel)
    axis = unit(u * side * 0.68 + UP * 0.42 + np.array([0.0, 0.0, 0.55]))
    across = unit(np.cross(axis, unit(t + v * 0.3)))  # the ear's broad direction
    face = unit(np.cross(across, axis))  # its opening faces forward-out
    if face @ (-t) < 0:
        face = -face
    L = 0.34
    # the first ring is narrow and sunk inside the skull, so the ear grows out of it
    rows = [(-0.30, 0.03, 0.025), (0.0, 0.06, 0.045), (0.30, 0.13, 0.05), (0.60, 0.12, 0.04), (0.86, 0.055, 0.025)]
    if level:
        rows = [rows[0], rows[2], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        pts = [c + across * w, c - face * th * 0.2, c - across * w, c - face * th]
        rings.append(np.array(pts))

    def col(c, i, j):
        return EAR_IN if j in (0, 1) and i >= 2 else FACE

    skin(m, rings, col, start="flat", end=base + axis * L)
    return base


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.28, -0.62, 1.96, 0.05, 0.12, 0.12),    # top of the shoulder blade
    (0.33, -0.76, 1.65, 0.13, 0.28, 0.24),    # shoulder mass
    (0.32, -0.82, 1.30, 0.12, 0.18, 0.24),    # point of the shoulder, upper arm
    (0.31, -0.71, 1.02, 0.11, 0.14, 0.15),    # elbow
    (0.30, -0.71, 0.82, 0.10, 0.12, 0.11),    # forearm
    (0.30, -0.70, 0.52, 0.085, 0.09, 0.088),  # knee
    (0.30, -0.71, 0.33, 0.065, 0.072, 0.066), # cannon
    (0.30, -0.73, 0.14, 0.068, 0.08, 0.07),   # fetlock
    (0.30, -0.77, 0.06, 0.062, 0.08, 0.06),   # pastern
    (0.30, -0.80, 0.0, 0.072, 0.13, 0.07),    # hoof
]


HIND = [
    (0.26, 0.85, 1.97, 0.06, 0.18, 0.18),     # hip
    (0.31, 0.98, 1.72, 0.14, 0.36, 0.37),     # haunch
    (0.31, 1.02, 1.36, 0.13, 0.31, 0.28),     # thigh
    (0.29, 1.18, 1.08, 0.105, 0.15, 0.16),    # stifle
    (0.28, 1.26, 0.92, 0.085, 0.11, 0.12),    # gaskin
    (0.27, 1.30, 0.76, 0.065, 0.10, 0.115),   # hock, pointed behind
    (0.27, 1.32, 0.40, 0.06, 0.075, 0.08),    # cannon
    (0.27, 1.33, 0.16, 0.065, 0.085, 0.085),  # fetlock
    (0.27, 1.30, 0.06, 0.06, 0.08, 0.07),
    (0.27, 1.28, 0.0, 0.07, 0.13, 0.10),      # hoof
]


LEG_SIDES = 6  # sides of a near leg ring


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 5, 6, 7, 9) if fore else (0, 1, 2, 4, 5, 6, 7, 9)
        rows = [rows[i] for i in keep]
    # stride from the hip, as in the painting: the far fore a little back, the far hind well forward
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.22, 1.9)) if fore else ((0.0, 1.0) if side < 0 else (-0.58, 1.9))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        # v points back along the leg; the front of the leg is -v
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # hoof sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            return HOOF
        body_c = body_colour(np.array([c[0], max(c[1], 1.45), c[2]]))
        top = 0.72 if fore else 0.92  # pale from the knee and the hock down
        lower = LEG if fore else HIND_LEG
        return mix(lower, body_c, smooth(top - 0.12, top + 0.12, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.008 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    path = [np.array(p) for p in [(0, 1.92, 1.26), (0, 1.86, 1.38), (0, 1.72, 1.44)]]  # rooted inside the rump
    fr = path_frames(path)
    rings = [place(p, u, v, poly(5, w, w * 0.8, math.pi / 2)) for p, (t, u, v), w in zip(path, fr, (0.08, 0.075, 0.055))]
    skin(m, rings, lambda *_: RUMP, start="flat", end=(0, 1.58, 1.45), organic=ORGANIC)


# ------------------------------------------------------------------ antlers
# Built in world terms (x out to the side, y up, -z forward), from all three panels.
# Points for the +x antler; side -1 mirrors x.

BEAM = [tuple(np.array(p) + LIFT) for p in [(0.12, 2.12, -1.66), (0.32, 2.22, -1.64), (0.55, 2.27, -1.57)]]
PALM_END = np.array([1.45, 2.72, -0.98]) + LIFT
# along the palm (0 at the beam, 1 at the tip): half-width across, offset of the middle
# toward the rear edge (the front edge stays near the axis)
PALM = [(0.0, 0.07, 0.0), (0.22, 0.17, 0.12), (0.48, 0.24, 0.18), (0.74, 0.19, 0.14), (0.92, 0.10, 0.07), (1.0, 0.04, 0.03)]
PALM_TH = 0.035
# tines: where they leave (on the beam: ("beam", f); on the palm: (t, edge) with edge 1 the rear
# rim and -1 the front), the tip in metres, base radius
TINES = [
    (("beam", 0.15), (0.30, 2.40, -2.15), 0.048),  # brow, forward over the face
    (("beam", 0.55), (0.72, 2.55, -2.00), 0.046),  # bez, forward and out
    ((0.30, 0.8), (0.86, 3.16, -1.40), 0.046),
    ((0.56, 0.9), (1.16, 3.22, -1.10), 0.045),
    ((0.82, 0.8), (1.50, 3.10, -0.84), 0.042),
    ((0.45, 0.9), (0.98, 2.98, -0.62), 0.042),     # back off the rear edge
]


def palm_frame():
    b = np.array(BEAM[-1])
    A = unit(PALM_END - b)
    W = np.array([-0.25, 1.0, 0.30])
    W = unit(W - A * (W @ A))  # across: up from the axis, the palm standing out and back
    N = unit(np.cross(A, W))
    return b, A, W, N


def palm_point(t, edge):
    b, A, W, N = palm_frame()
    hw = np.interp(t, [p[0] for p in PALM], [p[1] for p in PALM])
    off = np.interp(t, [p[0] for p in PALM], [p[2] for p in PALM])
    c = b + (PALM_END - b) * t
    return c + W * (off + hw * edge * 0.92)


def antler(m, level, side):
    s = np.array([side, 1.0, 1.0])
    beam = np.array(BEAM)
    horn(m, [p * s for p in beam], 0.075, 0.06, 6 if level == 0 else 5, 0.0, ANT_BASE, tip_from=0.9,
         mid_col=mix(ANT_BASE, ANT_MID, 0.6), tip_col=ANT_MID)
    # the palm: lens sections along its axis
    b, A, W, N = palm_frame()
    rows = PALM if level == 0 else [PALM[i] for i in (0, 2, 3, 5)]
    rings = []
    for t, hw, off in rows:
        c = b + (PALM_END - b) * t
        th = PALM_TH * (1.0 - 0.4 * t)
        pts = [c + W * (off + hw), c + W * (off + hw * 0.4) + N * th, c + W * (off - hw * 0.4) + N * th,
               c + W * (off - hw), c + W * (off - hw * 0.4) - N * th, c + W * (off + hw * 0.4) - N * th]
        rings.append(np.array([p * s for p in pts]))

    def col(c, i, j):
        f = (i + 0.5) / len(rows)
        return mix(mix(ANT_BASE, ANT_MID, 0.7), ANT_TIP, smooth(0.5, 1.0, f) * 0.7)

    skin(m, rings, col, start=(b - A * 0.04) * s, end=(PALM_END + A * 0.10) * s)
    cum = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(beam, axis=0), axis=1))])
    for at, tip, r in TINES:
        if at[0] == "beam":
            p0 = np.array([np.interp(at[1] * cum[-1], cum, beam[:, k]) for k in range(3)])
        else:
            p0 = palm_point(*at)
        tip = np.array(tip) + LIFT
        d = unit(tip - p0)
        L = np.linalg.norm(tip - p0)
        up = unit(UP - d * (UP @ d)) if abs(d @ UP) < 0.95 else unit(np.cross(d, X))
        n = 3 if level == 0 else 2
        # a slight upward curve; the base sunk into the beam or palm
        pts = [p0 - d * r * 0.6 + d * L * 0.85 * (q / n) - up * L * 0.10 * (q / n) * (1 - q / n) * 2 for q in range(n + 1)]
        horn(m, [p * s for p in pts], r * 1.15, r * 0.5, 4 if level == 0 else 3, L * 0.16, mix(ANT_BASE, ANT_MID, 0.6),
             tip_from=0.45, mid_col=ANT_MID, tip_col=ANT_TIP)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and antlers) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.90, -0.85])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.9, 2.5, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=1.0, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/deer.json; irish_elk is `like: elk`, elk `like: deer`):
# bone, parent, joint in metres on the rest pose (standing square, head forward), and how far
# past the joint the surface blends from the parent's turn into the bone's own. Ear joints are
# worked out in build(). The neck joint sits low in the chest so the graze turn brings the
# nose to the grass.
BONES = [
    ("body", None, (0.0, 1.62, 0.15), 0.0),
    ("neck", "body", (0.0, 1.45, -0.62), 0.7),
    ("head", "neck", (0.0, 2.62, -1.23), 0.12),
    ("ear_l", "head", None, 0.07),
    ("ear_r", "head", None, 0.07),
    ("leg_fl", "body", (-0.32, 1.52, -0.78), 0.23),
    ("leg_fl_low", "leg_fl", (-0.30, 0.52, -0.70), 0.11),
    ("leg_fr", "body", (0.32, 1.52, -0.78), 0.23),
    ("leg_fr_low", "leg_fr", (0.30, 0.52, -0.70), 0.11),
    ("leg_hl", "body", (-0.31, 1.50, 0.98), 0.23),
    ("leg_hl_low", "leg_hl", (-0.27, 0.76, 1.30), 0.11),
    ("leg_hr", "body", (0.31, 1.50, 0.98), 0.23),
    ("leg_hr_low", "leg_hr", (0.27, 0.76, 1.30), 0.11),
    ("tail", "body", (0.0, 1.90, 1.27), 0.06),
]
FEED = {"feed_head": -0.3, "feed_crouch": 0.06, "feed_neck": 1.52}  # nose on the grass, the neck in one line from the withers (measured on the export)


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    sh = dict(SHAPE, **(shape or {}))
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    bases = {}
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # the head frame mirrors x: side 1 is the left (-x)
        bases[m.tag] = ear(m, level, side)
    ne = m.nv
    m.tag = "head:rigid"
    if antlers:
        for side in (-1, 1):
            antler(m, level, side)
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
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, ne), antler=(ne, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) for b, _, j, _ in BONES if j is not None})
    JOINTS.update({k: np.array(b) for k, b in bases.items()})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    V[:, 2] *= sh["blen"]
    V[:, 0] *= sh["width"]
    V = stretch_legs(V, sh["leg"])
    return V * sh["scale"] * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
