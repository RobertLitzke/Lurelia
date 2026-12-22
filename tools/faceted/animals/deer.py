"""Whitetail buck, traced from refs/deer_sheet.jpg (the user's four-view sheet).

Started from the cow elk (cow_elk.py), whose shape it shares to within a few
cm once both are the same length: the tables are traced at the cow's 2.9 m
nose to rump, so the cow's colour heights, joins and rig carry over, and
SCALE brings it to the game deer's 1.8 m. White belly, throat, muzzle band,
eye ring and tail underside; whitetail antlers. The face, ears and tail are
_whitetail.py's, shared with the doe.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import _whitetail as wt  # noqa: E402

NAME = "deer"
TITLE = "Whitetail buck"
GAME_CREATURE = "deer"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.29, -0.88)  # where views.py and compare.py aim their head shots (after SCALE)
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/deer_sheet.jpg", crop=(1100, 50, 1700, 620), nose_px=48, rump_px=530,
                 ground_px=513, nose_z=-1.80, length=2.9, floor_cut=486, bg="edges"),
}
# Traced at the cow elk's size; the game deer is 1.8 m nose to rump.
SCALE = 1.8 / 2.9

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(190, 136, 86)
COAT_TOP = rgb(200, 150, 100)
HIND_LEG = rgb(172, 122, 78)
COAT_DARK = rgb(160, 106, 63)
MANE = rgb(166, 114, 72)  # the neck, a little darker than the body
FACE = rgb(176, 120, 76)
MUZZLE = rgb(150, 100, 64)
NOSE_PAD = rgb(34, 29, 27)
NOSE = rgb(22, 18, 17)
LEG = rgb(172, 122, 78)
HOOF = rgb(44, 37, 33)
RUMP = rgb(167, 116, 72)  # the top of the tail
WHITE = rgb(236, 228, 214)
ANT_BASE = rgb(150, 126, 92)
ANT_MID = rgb(206, 188, 152)
ANT_TIP = rgb(236, 228, 206)
EAR_IN = rgb(222, 206, 190)
EAR_RIM = rgb(96, 70, 52)


# ------------------------------------------------------------------ helpers


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (2.9 m nose to rump), widths from the top view; they carve the muscle groups:
    (-0.95, 1.58, 1.15, 0.13, 0.45),  # brisket
    (-0.86, 1.72, 1.02, 0.21, 0.30),
    (-0.72, 1.76, 0.93, 0.265, 0.28),  # under the shoulder mass
    (-0.52, 1.77, 0.91, 0.295, 0.34),
    (-0.30, 1.75, 0.91, 0.305, 0.42),  # the crease behind the shoulder
    (-0.08, 1.71, 0.90, 0.345, 0.52),  # ribcage, full
    (0.14, 1.73, 0.90, 0.36, 0.55),
    (0.38, 1.75, 0.96, 0.29, 0.50),   # flank hollow
    (0.60, 1.76, 1.02, 0.29, 0.45),   # under the haunch mass
    (0.82, 1.69, 1.10, 0.27, 0.42),
    (0.98, 1.61, 1.20, 0.225, 0.42),
    (1.08, 1.51, 1.33, 0.12, 0.50),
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
    col = mix(COAT, COAT_TOP, smooth(1.52, 1.78, c[1]))
    col = mix(col, COAT_DARK, 0.8 * smooth(1.18, 0.94, c[1]))
    zb = -0.70 - (1.80 - c[1]) * 0.20
    col = mix(col, MANE, smooth(zb + 0.07, zb - 0.07, c[2]))
    # the white belly, between the legs
    belly = smooth(1.02, 0.95, c[1]) * smooth(-0.62, -0.45, c[2]) * smooth(0.85, 0.70, c[2])
    return mix(col, WHITE, belly)


def body(m, level):
    # the full body near (the user kept it when the rest went to the ~1,000-triangle budget)
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.38, -1.00), end=(0, 1.46, 1.12), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view
    (-0.78, 1.77, 0.97, 0.23),
    (-0.92, 1.88, 1.12, 0.205),
    (-1.03, 1.97, 1.22, 0.185),
    (-1.20, 2.12, 1.40, 0.16),
    (-1.29, 2.12, 1.68, 0.15),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 2, 3, 4) if level == 0 else (0, 2, 4))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(MANE, mix(MANE, COAT_DARK, 0.3), smooth(1.85, 2.15, c[1]))
        col = mix(col, mix(MANE, FACE, 0.5), smooth(-1.16, -1.30, c[2]))
        # the white throat patch under the jaw: the front of the neck's top
        front = np.interp(c[2], [-1.29, -1.20, -1.03, -0.92], [1.68, 1.40, 1.22, 1.12])
        throat = smooth(0.22, 0.12, c[1] - front) * smooth(1.44, 1.52, c[1]) * smooth(0.16, 0.11, abs(c[0]))
        return mix(col, WHITE, throat)

    skin(m, rings, col, start="flat", end=(0, 1.93, -1.37), jitter=0.018 if level == 0 else 0.01, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 2.00, -1.24])


HEAD_NOSE = np.array([0.0, 1.78, -1.80])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge."""
    pts = [(0, a), (0.45 * w, 0.97 * a), (brow * w, 0.72 * a), (w, 0.22 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# Upright slices of the face from the poll to the nose pad, read off the sheet:
# z, top, bottom, then (x, y) of the crown's corner, the side, the cheek and the jaw.
FACE_ROWS = [
    (-1.14, 2.07, 1.80, (0.07, 2.06), (0.13, 1.99), (0.14, 1.90), (0.08, 1.82)),
    (-1.27, 2.14, 1.725, (0.105, 2.13), (0.165, 2.01), (0.165, 1.86), (0.085, 1.74)),
    (-1.40, 2.09, 1.71, (0.105, 2.075), (0.180, 1.95), (0.150, 1.82), (0.075, 1.725)),
    (-1.53, 1.995, 1.71, (0.068, 1.985), (0.118, 1.90), (0.118, 1.80), (0.062, 1.72)),
    (-1.655, 1.90, 1.70, (0.052, 1.892), (0.088, 1.84), (0.092, 1.77), (0.052, 1.71)),
    (-1.745, 1.855, 1.695, (0.045, 1.85), (0.076, 1.81), (0.072, 1.755), (0.042, 1.705)),
    (-1.79, 1.835, 1.725, (0.036, 1.83), (0.056, 1.80), (0.048, 1.765), (0.026, 1.735)),
]


def head(m, level):
    wt.head(m, level, FACE_ROWS, (0.0, 1.79, -1.81), (0.15, 1.985, -1.405), 0.047, (0.80, 0.12, -0.60),
            FACE, MUZZLE, WHITE, NOSE_PAD, (0, 1, 2, 4, 5, 6))


def ear(m, level, side):
    return wt.ear(m, level, side * -1, (0.135, 2.03, -1.20), (0.44, 2.22, -1.02), 0.105, FACE, EAR_IN, EAR_RIM)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.13, -0.55, 1.62, 0.05, 0.09, 0.09),   # top of the shoulder blade
    (0.215, -0.66, 1.38, 0.105, 0.20, 0.19),  # shoulder mass
    (0.225, -0.72, 1.14, 0.095, 0.15, 0.20),   # point of the shoulder, upper arm
    (0.2, -0.57, 0.92, 0.085, 0.12, 0.13),  # elbow
    (0.19, -0.56, 0.75, 0.07, 0.09, 0.085),   # forearm
    (0.18, -0.585, 0.44, 0.065, 0.06, 0.06),  # knee
    (0.18, -0.59, 0.32, 0.048, 0.055, 0.05),  # cannon
    (0.18, -0.62, 0.11, 0.05, 0.065, 0.055),  # fetlock
    (0.18, -0.64, 0.05, 0.045, 0.06, 0.045),  # pastern
    (0.18, -0.67, 0.0, 0.05, 0.075, 0.06),    # hoof
]


HIND = [
    (0.13, 0.72, 1.62, 0.05, 0.13, 0.13),     # hip
    (0.225, 0.78, 1.42, 0.115, 0.28, 0.30),    # haunch
    (0.215, 0.84, 1.12, 0.10, 0.26, 0.20),    # thigh
    (0.205, 0.94, 0.90, 0.08, 0.15, 0.11),     # stifle
    (0.195, 1.03, 0.74, 0.075, 0.14, 0.15),    # gaskin
    (0.18, 1.10, 0.56, 0.05, 0.08, 0.085),    # hock, pointed behind
    (0.18, 1.145, 0.22, 0.045, 0.06, 0.06),   # cannon
    (0.18, 1.12, 0.11, 0.05, 0.07, 0.065),    # fetlock
    (0.18, 1.11, 0.05, 0.045, 0.06, 0.05),
    (0.18, 1.10, 0.0, 0.05, 0.075, 0.07),     # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = (0, 1, 3, 4, 5, 6, 7, 9) if fore else (0, 1, 2, 4, 5, 6, 7, 9)
    else:
        keep = (0, 1, 4, 5, 7, 9) if fore else (0, 1, 2, 5, 7, 9)
    rows = [rows[i] for i in keep]
    # stride from the hip, as in the painting: the near hind leg forward, the far one back
    # side -1 is the near side in the side view
    stride, top = ((0.0, 1.0) if side < 0 else (0.30, 1.8)) if fore else ((0.0, 1.0) if side < 0 else (-0.63, 1.7))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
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
        body_c = body_colour(np.array([c[0], max(c[1], 1.25), c[2]]))
        top = 0.90
        lower = LEG if fore else HIND_LEG
        # white down the inside of the leg
        inner = abs(c[0]) < rows[min(i, n - 1)][0] - 0.25 * rows[min(i, n - 1)][3]
        lower = mix(lower, WHITE, 0.45 * smooth(0.45, 0.65, c[1]) if inner else 0.0)
        return mix(lower, body_c, smooth(top - 0.12, top + 0.10, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.008 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    wt.tail(m, level, [(0, 1.52, 0.98), (0, 1.47, 1.10), (0, 1.27, 1.16)], (0.06, 0.09, 0.085), RUMP, WHITE)


# ------------------------------------------------------------------ antlers


def antler(m, level, side):
    """Whitetail: the beam leaves the crown's corner out, up and back, turns over
    above the ear and runs forward to a tip turned in over the face, with a brow tine
    and three more standing off its top, each shorter than the one behind. Points read off the
    front (x, y) and side (z, y) panels."""
    s3 = np.array([side, 1.0, 1.0])
    beam = np.array([(0.085, 2.09, -1.29), (0.19, 2.21, -1.21), (0.38, 2.315, -1.10), (0.56, 2.41, -1.03),
                     (0.64, 2.52, -1.12), (0.59, 2.575, -1.31)]) * s3
    if level:
        beam = beam[[0, 2, 3, 5]]
    horn(m, beam, 0.052, 0.030, 4 if level == 0 else 3, 1.0, ANT_BASE, tip_from=0.6, mid_col=ANT_MID, tip_col=ANT_TIP)
    # the beam's own tip turns in and up over the brow
    v, k = m.V[-1], len(m.V[-1])
    v[k - 1] = np.array([0.37, 2.70, -1.56]) * s3
    tines = [  # root, tip, radius
        ((0.175, 2.18, -1.22), (0.165, 2.46, -1.27), 0.030),  # brow tine
        ((0.55, 2.39, -1.03), (0.62, 2.86, -0.92), 0.040),
        ((0.63, 2.50, -1.12), (0.50, 2.95, -1.20), 0.042),
        ((0.595, 2.56, -1.29), (0.52, 2.84, -1.38), 0.034),
    ]
    if level:
        tines = tines[1:]
    for a, b, r in tines:
        a, b = np.array(a) * s3, np.array(b) * s3
        d = b - a
        L = np.linalg.norm(d)
        bow = np.array([0.05 * side, 0, 0.03]) * L  # a slight curve
        horn(m, [a - d * 0.04, a + d * 0.55 + bow], r, r * 0.66, 3, L * 0.45, ANT_MID * 0.92, tip_from=0.45, mid_col=ANT_MID, tip_col=ANT_TIP)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and antlers) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.65, -0.75])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.65, 2.1, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


SHAPE = dict(leg=1.0, blen=1.0, bdepth=1.0, head=1.0, width=1.0, scale=SCALE, hdep=1.0, hwid=1.0, hy=0.0, hz=0.0, rack_w=1.0, rack_h=1.0)


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/deer.json): bone, parent, joint in cow-elk
# metres (build() applies SCALE) on the rest pose (standing square,
# head forward), and how far past the joint the surface blends from the
# parent's turn into the bone's own. Ear joints are worked out in build().
BONES = [
    ("body", None, (0.0, 1.40, 0.05), 0.0),
    ("neck", "body", (0.0, 1.10, -0.58), 0.60),
    ("head", "neck", (0.0, 1.96, -1.20), 0.09),
    ("ear_l", "head", None, 0.06),
    ("ear_r", "head", None, 0.06),
    ("leg_fl", "body", (-0.23, 1.30, -0.70), 0.18),
    ("leg_fl_low", "leg_fl", (-0.18, 0.46, -0.585), 0.09),
    ("leg_fr", "body", (0.23, 1.30, -0.70), 0.18),
    ("leg_fr_low", "leg_fr", (0.18, 0.46, -0.585), 0.09),
    ("leg_hl", "body", (-0.227, 1.28, 0.81), 0.18),
    ("leg_hl_low", "leg_hl", (-0.18, 0.56, 1.10), 0.09),
    ("leg_hr", "body", (0.227, 1.28, 0.81), 0.18),
    ("leg_hr_low", "leg_hr", (0.18, 0.56, 1.10), 0.09),
    ("tail", "body", (0.0, 1.62, 1.00), 0.05),
]

# The neck joint sits low in the chest so the graze turn (1.3 rad) carries the head to the grass;
# high at the withers it left the nose 54 cm up.
FEED = {"feed_head": 0.3, "feed_crouch": 0.05}


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    sh = dict(SHAPE, **(shape or {}))
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck"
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
    # body depth about the middle of the barrel
    V[:n0, 1] = 1.5 + (V[:n0, 1] - 1.5) * sh["bdepth"]

    def head_xf(P):
        P = HEAD_BACK + (P - HEAD_BACK) * sh["head"]
        P = P.copy()
        P[..., 0] *= sh["hwid"]
        P[..., 1] = HEAD_BACK[1] + (P[..., 1] - HEAD_BACK[1]) * sh["hdep"]
        return P

    anchor = head_at(0.18) + np.array([0, 0.24, 0])
    V[n1:ne] = head_xf(V[n1:ne])
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) for b, _, j, _ in BONES if j is not None})
    JOINTS.update({k: head_xf(b) for k, b in bases.items()})
    a2 = head_xf(anchor)
    V[ne:n2] = a2 + (V[ne:n2] - anchor) * np.array([sh["rack_w"], sh["rack_h"], sh["rack_h"]])
    # move the head, the neck following by height
    off = np.array([0.0, sh["hy"], sh["hz"]])
    V[n1:n2] += off
    for i in range(n0, n1):
        V[i] += off * smooth(1.65, 2.1, V[i, 1])
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    V[:, 2] *= sh["blen"]
    V[:, 0] *= sh["width"]
    V = stretch_legs(V, sh["leg"])
    for k in JOINTS:
        JOINTS[k] = JOINTS[k] * sh["scale"]
    return V * sh["scale"], T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
