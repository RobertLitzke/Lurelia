"""Whitetail doe, traced from refs/deer_female_sheet.jpg (the user's four-view sheet).

The buck's module (deer.py) with every table traced again from the doe's sheet, in
the buck's units (2.9 m nose to rump, the cow elk's), so the colours, joins and rig
carry over. She carries her head higher on a longer, more upright neck, stands
taller for her length, has big ears and no antlers. SCALE puts her at 0.9 of the
buck, as the voxel doe is. The fawn (deer_juvenile.py) is this mesh with spots.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import _whitetail as wt  # noqa: E402

NAME = "deer_female"
TITLE = "Whitetail doe"
GAME_CREATURE = "deer_female"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.30, -0.92)  # where views.py and compare.py aim their head shots (after SCALE)
# Pixel landmarks of each reference, and what they are in metres: the nose tip
# and the back of the rump along the body, the ground line under the hooves.
REFS = {
    "side": dict(image="refs/deer_female_sheet.jpg", crop=(1110, 70, 1700, 580), nose_px=35, rump_px=534,
                 ground_px=505, nose_z=-1.80, length=2.9, floor_cut=480, bg="edges"),
}
# Traced at the cow elk's size; the game deer is 1.8 m nose to rump and the doe 0.9 of him.
SCALE = 0.9 * 1.8 / 2.9

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0


COAT = rgb(195, 141, 90)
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


BODY = [  # traced from the side view (2.9 m nose to rump), widths the buck's a little slimmer:
    (-0.95, 1.80, 1.28, 0.12, 0.45),  # brisket, inside the neck
    (-0.86, 1.92, 1.18, 0.19, 0.30),
    (-0.72, 1.96, 1.09, 0.245, 0.28),  # under the shoulder mass
    (-0.52, 1.98, 1.07, 0.27, 0.34),
    (-0.30, 1.96, 1.08, 0.28, 0.42),  # the crease behind the shoulder
    (-0.08, 1.94, 1.07, 0.315, 0.52),  # ribcage, full
    (0.14, 1.96, 1.08, 0.33, 0.55),
    (0.38, 1.99, 1.14, 0.27, 0.50),   # flank hollow
    (0.60, 2.01, 1.20, 0.27, 0.45),   # under the haunch mass
    (0.82, 1.93, 1.28, 0.25, 0.42),
    (0.98, 1.83, 1.37, 0.21, 0.42),
    (1.08, 1.72, 1.47, 0.11, 0.50),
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
    col = mix(COAT, COAT_TOP, smooth(1.70, 1.96, c[1]))
    col = mix(col, COAT_DARK, 0.8 * smooth(1.36, 1.12, c[1]))
    zb = -0.70 - (1.98 - c[1]) * 0.20
    col = mix(col, MANE, smooth(zb + 0.07, zb - 0.07, c[2]))
    # the white belly, between the legs
    belly = smooth(1.20, 1.13, c[1]) * smooth(-0.62, -0.45, c[2]) * smooth(0.85, 0.70, c[2])
    return mix(col, WHITE, belly)


def body(m, level):
    # the full body near (the user kept it when the rest went to the ~1,000-triangle budget)
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.56, -1.00), end=(0, 1.64, 1.12), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view; long and upright
    (-0.78, 1.99, 1.12, 0.20),   # inside the withers
    (-0.88, 2.08, 1.19, 0.18),
    (-0.97, 2.25, 1.36, 0.16),
    (-1.06, 2.42, 1.49, 0.145),
    (-1.15, 2.49, 1.62, 0.135),
    (-1.24, 2.46, 1.90, 0.12),   # into the head, inside it
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2, 3, 4, 5) if level == 0 else (0, 2, 4, 5))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        col = mix(MANE, mix(MANE, COAT_DARK, 0.3), smooth(2.05, 2.40, c[1]))
        col = mix(col, mix(MANE, FACE, 0.5), smooth(-1.16, -1.30, c[2]))
        # the white throat patch under the jaw: the front of the neck's top
        front = np.interp(c[2], [-1.24, -1.15, -1.06, -0.97], [1.90, 1.62, 1.49, 1.36])
        throat = smooth(0.24, 0.14, c[1] - front) * smooth(1.66, 1.74, c[1]) * smooth(0.15, 0.10, abs(c[0]))
        return mix(col, WHITE, throat)

    skin(m, rings, col, start="flat", end=(0, 2.30, -1.30), jitter=0.018 if level == 0 else 0.01, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 2.32, -1.22])


HEAD_NOSE = np.array([0.0, 2.15, -1.80])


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
    (-1.14, 2.50, 2.16, (0.07, 2.49), (0.150, 2.41), (0.150, 2.28), (0.080, 2.18)),
    (-1.26, 2.558, 2.09, (0.11, 2.545), (0.195, 2.43), (0.190, 2.26), (0.090, 2.105)),
    (-1.385, 2.52, 2.07, (0.11, 2.505), (0.208, 2.34), (0.175, 2.21), (0.080, 2.085)),
    (-1.53, 2.385, 2.065, (0.072, 2.375), (0.138, 2.28), (0.132, 2.17), (0.065, 2.075)),
    (-1.665, 2.29, 2.055, (0.058, 2.28), (0.100, 2.22), (0.102, 2.14), (0.058, 2.065)),
    (-1.745, 2.23, 2.055, (0.050, 2.225), (0.085, 2.18), (0.080, 2.12), (0.046, 2.065)),
    (-1.785, 2.205, 2.09, (0.040, 2.20), (0.062, 2.17), (0.052, 2.13), (0.028, 2.10)),
]
EYE_K = 1.0
EAR_K = 1.0  # the fawn sets both larger


def head(m, level):
    wt.head(m, level, FACE_ROWS, (0.0, 2.16, -1.805), (0.17, 2.375, -1.385), 0.056 * EYE_K, (0.80, 0.12, -0.60),
            FACE, MUZZLE, WHITE, NOSE_PAD, (0, 1, 2, 4, 5, 6), sides=8)


def ear(m, level, side):
    base, tip = np.array((0.165, 2.47, -1.17)), np.array((0.50, 2.79, -0.97))
    return wt.ear(m, level, side * -1, base, base + (tip - base) * EAR_K, 0.125 * EAR_K, FACE, EAR_IN, EAR_RIM)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps back and the far hind forward (leg()).


FORE = [
    (0.12, -0.55, 1.80, 0.05, 0.09, 0.09),   # top of the shoulder blade
    (0.19, -0.68, 1.58, 0.09, 0.15, 0.17),    # shoulder mass, 4-5 cm proud of the ribs
    (0.19, -0.69, 1.30, 0.08, 0.10, 0.16),    # point of the shoulder, upper arm
    (0.19, -0.61, 1.05, 0.08, 0.11, 0.12),    # elbow
    (0.18, -0.62, 0.80, 0.065, 0.085, 0.08),  # forearm
    (0.17, -0.63, 0.46, 0.06, 0.06, 0.055),   # knee
    (0.17, -0.635, 0.32, 0.045, 0.065, 0.065),  # cannon
    (0.17, -0.65, 0.12, 0.048, 0.07, 0.06),   # fetlock
    (0.17, -0.66, 0.05, 0.043, 0.06, 0.045),  # pastern
    (0.17, -0.68, 0.0, 0.048, 0.09, 0.06),    # hoof
]


HIND = [
    (0.15, 0.74, 1.80, 0.05, 0.13, 0.13),     # hip
    (0.20, 0.80, 1.60, 0.10, 0.27, 0.29),     # haunch
    (0.195, 0.86, 1.30, 0.09, 0.25, 0.19),    # thigh
    (0.195, 0.93, 1.08, 0.08, 0.15, 0.12),    # stifle
    (0.185, 0.98, 0.88, 0.07, 0.13, 0.13),    # gaskin
    (0.17, 1.05, 0.66, 0.05, 0.07, 0.065),    # hock, pointed behind
    (0.17, 1.065, 0.30, 0.045, 0.06, 0.065),  # cannon
    (0.17, 1.05, 0.12, 0.048, 0.07, 0.06),    # fetlock
    (0.17, 1.04, 0.05, 0.043, 0.06, 0.05),
    (0.17, 1.03, 0.0, 0.048, 0.085, 0.065),   # hoof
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
    stride, top = ((0.0, 1.0) if side < 0 else (0.26, 2.0)) if fore else ((0.0, 1.0) if side < 0 else (-0.59, 1.9))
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
        body_c = body_colour(np.array([c[0], max(c[1], 1.43), c[2]]))
        top = 1.08
        lower = LEG if fore else HIND_LEG
        # white down the inside of the leg
        inner = abs(c[0]) < rows[min(i, n - 1)][0] - 0.25 * rows[min(i, n - 1)][3]
        lower = mix(lower, WHITE, 0.35 if inner else 0.0)  # the sheet's inner legs are pale, not white
        return mix(lower, body_c, smooth(top - 0.12, top + 0.10, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.008 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    wt.tail(m, level, [(0, 1.74, 0.98), (0, 1.69, 1.10), (0, 1.44, 1.145)], (0.06, 0.09, 0.085), RUMP, WHITE)


# ------------------------------------------------------------------ antlers


def antler(m, level, side):
    """Whitetail: the beam leaves the burr out, up and back, then sweeps out
    and forward in a wide arc with its tip turned in over the face; the tines
    stand straight up off its top, a short brow tine near the base. Traced in
    the side and top panels (cow-elk metres)."""
    sx = np.array([side, 1.0, 1.0])
    t, u, v = path_frames([head_at(0.2), head_at(0.3)])[0]
    # u points to -x and the beam's offsets go to +x * side: the burr goes on
    # the beam's side (on u * side the two beams crossed over the forehead)
    ped = head_at(0.10) - u * side * 0.13 + v * 0.17
    # x out from the burr; the beam's back, outer front and tip from the top
    # panel, heights from the side (the tip 0.47 above the burr)
    ctrl = [ped + sx * np.array(p) for p in [
        (0.00, 0.00, 0.00),
        (0.13, 0.16, 0.14),
        (0.30, 0.25, 0.25),
        (0.44, 0.30, 0.18),
        (0.51, 0.34, -0.04),
        (0.46, 0.40, -0.25),
        (0.31, 0.48, -0.40),
    ]]
    beam = np.array([ctrl[i] for i in ((0, 2, 3, 4, 5, 6) if level == 0 else (0, 2, 4, 6))])
    sides_b = 4 if level == 0 else 3
    # plain geometric pieces: a square beam whose thick base is the burr
    horn(m, beam, 0.062, 0.022, sides_b, 0.08, ANT_BASE, tip_from=0.6, mid_col=ANT_MID, tip_col=ANT_TIP)
    cum = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(beam, axis=0), axis=1))])
    tines = [  # along the beam, direction (x out), length, base radius
        (0.10, (0.05, 1.0, -0.25), 0.17, 0.026),   # brow tine
        (0.30, (-0.10, 1.0, 0.10), 0.54, 0.034),   # the tallest, over the ears
        (0.50, (-0.12, 1.0, 0.0), 0.48, 0.031),
        (0.70, (-0.14, 1.0, -0.10), 0.34, 0.026),
    ]
    if level:
        tines = tines[1:]
    for f, d, L, r in tines:
        at = np.array([np.interp(f * cum[-1], cum, beam[:, k]) for k in range(3)])
        d = unit(np.array([d[0] * side, d[1], d[2]]))
        n = 2
        out = unit(np.array([side, 0.0, 0.0]))
        pts = [at - d * r * 0.5, at + d * L * 0.55 - out * L * 0.04]
        horn(m, pts, r, r * 0.55, 3, L * 0.45, ANT_MID * 0.9, tip_from=0.45,
             mid_col=ANT_MID, tip_col=ANT_TIP)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears and antlers) about the top of the neck, and
    the neck by a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 1.85, -0.75])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.85, 2.45, p[1])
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
    ("body", None, (0.0, 1.58, 0.05), 0.0),
    ("neck", "body", (0.0, 1.00, -0.58), 0.60),
    ("head", "neck", (0.0, 2.30, -1.16), 0.20),
    ("ear_l", "head", None, 0.06),
    ("ear_r", "head", None, 0.06),
    ("leg_fl", "body", (-0.21, 1.48, -0.68), 0.18),
    ("leg_fl_low", "leg_fl", (-0.17, 0.46, -0.63), 0.09),
    ("leg_fr", "body", (0.21, 1.48, -0.68), 0.18),
    ("leg_fr_low", "leg_fr", (0.17, 0.46, -0.63), 0.09),
    ("leg_hl", "body", (-0.205, 1.48, 0.83), 0.18),
    ("leg_hl_low", "leg_hl", (-0.17, 0.66, 1.05), 0.09),
    ("leg_hr", "body", (0.205, 1.48, 0.83), 0.18),
    ("leg_hr_low", "leg_hr", (0.17, 0.66, 1.05), 0.09),
    ("tail", "body", (0.0, 1.80, 1.00), 0.05),
]

FEED = {"feed_head": 0.15, "feed_crouch": 0.05}  # her long upright neck needs a low neck pivot to reach the grass


def build(level=0, head_turn=22.0, antlers=False, shape=None, rest=False):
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
    V[:n0, 1] = 1.6 + (V[:n0, 1] - 1.6) * sh["bdepth"]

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
        V[i] += off * smooth(1.85, 2.45, V[i, 1])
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
