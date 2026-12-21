"""Harbour seal, traced from refs/harbor_seal_sheet.jpeg (the user's four-view sheet).

Started from the walrus (walrus.py), on the same sprawler rig: body, head,
two fore flippers and both hind flippers on the `tail` bone. Traced at 1.6 m
from the nose to the tips of the hind flippers, about the voxel seal's length.
Against the walrus: no tusks or neck folds; a round head with big dark eyes
set forward, a short muzzle and a dark nose, carried high on a thick neck; a
spindle body that runs down to the hind flippers, held back and together;
fore flippers propping the chest, lying on the ground out and forward. Grey
back, buff flanks, a cream face and throat, and dark and pale spots painted
as single facets.
"""
import math
import os
import random
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "harbor_seal"
TITLE = "Harbour seal"
GAME_CREATURE = "harbor_seal"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 0.56, -0.55)  # where views.py and compare.py aim their head shots (after SCALE)
SCALE = 1.0
ORGANIC = 1.0
# The side panel: `edges` cut it cleanly (`sat` and `corner` lost the grey back).
# The top panel's lower half runs into its cast shadow, so its mask is the upper
# half (cut with `rows`) mirrored about the midline, kept with the shots.
REFS = {
    "side": dict(image="refs/harbor_seal_sheet.jpeg", crop=(1440, 160, 2580, 680), nose_px=55, rump_px=1118,
                 ground_px=495, nose_z=-0.70, length=1.6, floor_cut=493, bg="edges"),
    "top": dict(image="refs/harbor_seal_sheet.jpeg", mask="../../shots/faceted/harbor_seal/top_mask_mirror.png",
                crop=(180, 800, 1300, 1420), nose_px=42, rump_px=1071, mid_px=345, nose_z=-0.70, length=1.6),
}


BACK = rgb(138, 136, 134)       # blue-grey back
BACK_LIGHT = rgb(160, 158, 154)
FLANK = rgb(176, 160, 132)      # buff flank
LOW = rgb(156, 142, 118)        # the shaded underside of the flank
CREAM = rgb(204, 190, 160)      # face, throat, chest
SPOT = rgb(98, 92, 86)
PALE_SPOT = rgb(222, 212, 188)
FLIPPER = rgb(146, 134, 116)
FLIPPER_DARK = rgb(116, 104, 90)
SOLE = rgb(104, 94, 82)
NOSE = rgb(42, 36, 34)
LID = rgb(40, 34, 32)
EYE = rgb(14, 12, 12)
ACCENTS = [NOSE, LID, EYE, SPOT, PALE_SPOT]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body
# One mass from the throat under the chin to the root of the hind flippers:
# the thick neck behind the head, the chest the fore flippers prop up, the
# back falling in a long curve. Rings (z, top, bottom, half-width, keel): top
# and bottom from the side view's columns, half-widths from the top view (and
# the front panel, which paints the lower body a little wider).


BODY = [
    (-0.60, 0.58, 0.36, 0.12, 0.60),  # the throat under the chin
    (-0.55, 0.645, 0.24, 0.15, 0.62),
    (-0.50, 0.675, 0.15, 0.18, 0.66),
    (-0.44, 0.695, 0.06, 0.20, 0.70),  # the crown of the neck behind the head
    (-0.38, 0.685, 0.02, 0.22, 0.74),
    (-0.30, 0.625, 0.0, 0.235, 0.78),
    (-0.20, 0.55, 0.0, 0.245, 0.80),
    (-0.05, 0.52, 0.0, 0.25, 0.80),
    (0.10, 0.49, 0.0, 0.245, 0.80),
    (0.22, 0.445, 0.005, 0.225, 0.78),
    (0.34, 0.38, 0.01, 0.195, 0.76),
    (0.44, 0.32, 0.02, 0.16, 0.72),
    (0.52, 0.26, 0.025, 0.125, 0.68),
    (0.58, 0.20, 0.03, 0.10, 0.64),
]
BODY_END = (0.0, 0.11, 0.645)


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a rounded back, the sides widest low down
    where the weight settles, a broad flat belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.62 * w, top - 0.07 * d), (0.94 * w, top - 0.32 * d), (w, top - 0.62 * d),
                (0.92 * w, top - 0.86 * d), (keel * w, top - 0.97 * d), (0, bot)]
    return [(0, top), (0.75 * w, top - 0.10 * d), (w, top - 0.55 * d), (0.92 * w, top - 0.85 * d),
            (keel * w, top - 0.98 * d), (0, bot)]


def top_at(z):
    return float(np.interp(z, [r[0] for r in BODY], [r[1] for r in BODY]))


def coat(c):
    """Grey over the back, buff down the flanks, cream on the throat and chest."""
    y, z = c[1], c[2]
    f = y / max(top_at(z), 0.15)
    col = mix(LOW, FLANK, smooth(0.08, 0.30, f))
    col = mix(col, BACK, smooth(0.42, 0.64, f))
    col = mix(col, BACK_LIGHT, smooth(0.88, 1.0, f) * 0.5)
    front = smooth(-0.30, -0.45, z)  # the throat and chest, under the head
    return mix(col, CREAM, front * smooth(0.80, 0.55, f))


def body_colour(c, *_):
    return coat(c)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 3, 5, 7, 9, 11, 13)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))])
             for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.47, -0.63), end=BODY_END, jitter=0.004 if level == 0 else 0.002,
         organic=ORGANIC)


# ------------------------------------------------------------------ head
# The axis runs from the back of the skull, buried in the crown of the neck,
# down a little to the nose. Rows along it: half-width, height above the axis,
# below it, brow, jaw. A round skull, the eyes big and forward on it, then a
# short muzzle with a dark nose on its front.


HEAD_BACK = np.array([0.0, 0.56, -0.38])
HEAD_NOSE = np.array([0.0, 0.48, -0.705])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.70 * w, 0.95 * a), (brow * w, 0.70 * a), (w, 0.20 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.80 * jaw * w, -0.90 * b), (0.36 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # in metres, from the side view's columns, the top and front views' half-widths
    (0.10, (0.135, 0.15, 0.12, 0.96, 0.96)),
    (0.28, (0.145, 0.17, 0.14, 0.97, 0.95)),
    (0.45, (0.145, 0.18, 0.15, 0.96, 0.93)),   # the eyes
    (0.60, (0.13, 0.17, 0.14, 0.92, 0.92)),
    (0.72, (0.11, 0.15, 0.12, 0.90, 0.94)),    # the stop
    (0.84, (0.092, 0.115, 0.085, 0.92, 0.96)),  # the whisker pads
    (0.93, (0.078, 0.085, 0.055, 0.92, 0.94)),
    (0.99, (0.048, 0.055, 0.035, 0.90, 0.90)),
]


EYE_S = 0.47
EYE_UP = 0.055  # the eye's height above the axis


def head_colour(c, s, side_j):
    """Grey crown and nape, cream face; a grey bridge down to the muzzle."""
    base = coat(c)
    face = smooth(0.30, 0.55, s) * (0.4 if side_j == 0 else 1.0)
    if side_j <= 1 and s < 0.62:
        face *= 0.15
    return mix(base, CREAM, face)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 5, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= len(rows) - 1:  # the front of the muzzle: a dark nose over a cream mouth
            d = c - HEAD_NOSE
            return NOSE if (d[1] > 0.0 and abs(d[0]) < 0.024) else CREAM
        s = ss[min(max(i, 0), len(ss) - 1)]
        return head_colour(c, s, side_j)

    skin(m, rings, col, start=head_at(-0.06), end=head_at(1.0) + fr[-1][0] * 0.008,
         jitter=0.002 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: big dark almonds high on the skull, looking forward and out, as the
    # front panel paints them; seated as on the otter.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.65 + t * 0.70 + v * 0.10)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.12 * max(0.0, x)
            ring.append((x * 0.034, y * 0.030))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.001, depth=0.004)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.006)
    return t, u, v


# ------------------------------------------------------------------ flippers
# Fore limbs from the side and front views: x, z, y, lateral half-width,
# front reach, back reach. The arm leaves the chest low on its side and comes
# down short to the wrist; the hand lies on the ground (paddle()).


FORE = [
    (0.11, -0.40, 0.33, 0.045, 0.08, 0.08),   # inside the body
    (0.19, -0.43, 0.24, 0.042, 0.08, 0.075),  # the arm leaving the chest, flat across
    (0.265, -0.45, 0.14, 0.036, 0.07, 0.065),
    (0.315, -0.47, 0.055, 0.030, 0.06, 0.055),  # wrist
]


def fore_limb(m, level, side):
    rows = FORE if level == 0 else [FORE[i] for i in (0, 1, 3)]
    path = [np.array([x * side, y, z]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))

    def col(c, *_):
        return mix(FLIPPER, coat(np.array([c[0], max(c[1], 0.2), c[2]])), smooth(0.14, 0.26, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end=path[-1] - UP * 0.03, jitter=0.002 if level == 0 else 0.0,
         seed=3 + side, organic=0.8 * ORGANIC)


def paddle(m, level, side, base, direction, length, rows, digits, seed, sole_y=0.0, top=FLIPPER):
    """A flipper's flat paddle lying on the ground and its digits at the end.
    rows: (s along it, half-width across, half-thickness, height of its middle).
    digits: the length of each digit, from the outer edge in."""
    d = unit(np.array(direction, float))
    across = unit(np.cross(UP, d))  # horizontal, across the paddle
    up = unit(np.cross(d, across))
    if up @ UP < 0:
        up = -up
    if level:
        rows = [rows[0], rows[len(rows) // 2], rows[-1]]
    sides = 6 if level == 0 else 4
    rings = []
    for s, hw, ht, y in rows:
        c = np.array(base, float) + d * length * s
        c[1] = y
        rings.append(place(c, across, up, poly(sides, hw, ht, 0.0)))

    def col(c, *_):
        return mix(SOLE, top, smooth(sole_y + 0.004, sole_y + 0.02, c[1]))

    def mirror(r):
        return np.array([[p[0] * side, p[1], p[2]] for p in r])

    end_c = np.array(base, float) + d * length * rows[-1][0]
    end_c[1] = rows[-1][3]
    if level:  # no digits far off: the paddle runs on to a point at their length
        tip = end_c + d * max(digits) * 0.6
        skin(m, [mirror(r) for r in rings], col, start="flat", end=mirror([tip])[0], seed=seed)
        return
    skin(m, [mirror(r) for r in rings], col, start="flat", end="flat", jitter=0.0015, seed=seed,
         organic=0.8 * ORGANIC)
    hw_end, ht_end = rows[-1][1], rows[-1][2]
    n = len(digits)
    for q, L in enumerate(digits):
        f = -1 + 2 * q / (n - 1)
        start = end_c + across * f * hw_end * 0.82 - d * 0.02
        dd = unit(d + across * f * 0.22 - up * 0.10)
        r0 = hw_end * 0.42  # wide enough to touch: webbed, scalloped at the end
        ring0 = place(start, across, up, [(r0, 0), (0, ht_end * 0.9), (-r0, 0), (0, -ht_end * 0.9)])
        tip = start + dd * L
        tip[1] = max(tip[1], sole_y + 0.004)
        skin(m, [mirror(ring0)], col, end=mirror([tip])[0])


def fore_flipper(m, level, side):
    fore_limb(m, level, side)
    # the hand: out and forward from the wrist, lying on the ground
    rows = [(0.0, 0.055, 0.026, 0.036), (0.30, 0.060, 0.020, 0.024), (0.65, 0.062, 0.014, 0.015),
            (0.92, 0.060, 0.010, 0.010)]
    paddle(m, level, side, (0.315, 0.0, -0.47), (0.62, 0.0, -0.42), 0.25, rows, (0.035, 0.04, 0.04, 0.04, 0.035),
           11 + side)


def hind_flipper(m, level, side):
    # held back and together behind the body, fanning at the end; the outer
    # digits longest, as the top panel's notched fans show
    rows = [(0.0, 0.050, 0.065, 0.12), (0.30, 0.056, 0.050, 0.105), (0.65, 0.066, 0.034, 0.080),
            (0.92, 0.074, 0.020, 0.060)]
    paddle(m, level, side, (0.045, 0.0, 0.56), (0.14, 0.0, 1.0), 0.30, rows, (0.055, 0.035, 0.02, 0.035, 0.055),
           21 + side, top=FLIPPER_DARK)


# ------------------------------------------------------------------ spots


def spots(m, level, seed=7):
    """Dark spots and a few pale ones over the back and flanks: small flat
    polygons seated on the body's surface (as the fawn's), since the body's
    faces are larger than the sheet's spots and a spot coloured by face reads
    as a blotch. Each is closed underneath, 8 triangles near, 6 far."""
    BV, BT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    rng = random.Random(seed)
    want = 32 if level == 0 else 12
    sides = 4 if level == 0 else 3
    taken = []
    tries = 0
    while len(taken) < want and tries < 4000:
        tries += 1
        z = rng.uniform(-0.40, 0.54)
        ang = rng.uniform(-1.0, 1.0) * 1.9  # round from the spine, down to the low flank
        top = top_at(z)
        d = np.array([math.sin(ang), math.cos(ang) * 0.9 + 0.1, 0.0])
        origin = np.array([0.0, top * 0.5, z])
        hit, n = surface_hit(BV, BT, origin + d * 0.6, -d)
        if hit is None or hit[1] < 0.10:
            continue
        f = hit[1] / max(top, 0.15)
        if f < 0.25 or any(np.linalg.norm(hit - q) < 0.10 for q in taken):
            continue
        taken.append(hit)
        n = unit(n)
        e1 = unit(np.cross(n, np.array([0.0, 0.0, 1.0])) if abs(n[2]) < 0.9 else np.cross(n, UP))
        e2 = np.cross(n, e1)
        r = rng.uniform(0.028, 0.046)
        turn = rng.uniform(0, math.pi)
        rim = []
        for q in range(sides):
            a = turn + 2 * math.pi * q / sides + rng.uniform(-0.3, 0.3)
            rr = r * rng.uniform(0.7, 1.15)
            p = hit + (e1 * math.cos(a) + e2 * math.sin(a) * 0.8) * rr
            h, _ = surface_hit(BV, BT, p + n * 0.1, -n)
            rim.append((p if h is None else h) + n * 0.002)
        col = PALE_SPOT if (f > 0.55 and rng.random() < 0.2) else SPOT
        skin(m, [np.array(rim)], lambda *_, c=col: c, start=hit - n * 0.012, end=hit + n * 0.003)


# ------------------------------------------------------------------ build


def turn_head(V, start, end, deg):
    """Turn the head about its joint, so it looks at something."""
    pivot = np.array(BONES[1][2])
    out = V.copy()
    a = math.radians(deg)
    ca, sa = math.cos(a), math.sin(a)
    for i in range(start, end):
        d = V[i] - pivot
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/harbor_seal.json "rig", the sprawler plan):
# bone, parent, joint in metres on the rest pose, and how far past the joint
# the surface blends from the parent's turn into the bone's own. No neck and
# no hind legs: the head turns from the crown of the neck, and both hind
# flippers hang off the tail bone, as on the walrus.
BONES = [
    ("body", None, (0.0, 0.30, 0.0), 0.0),
    ("head", "body", (0.0, 0.54, -0.36), 0.12),
    ("leg_fl", "body", (-0.17, 0.27, -0.42), 0.08),
    ("leg_fr", "body", (0.17, 0.27, -0.42), 0.08),
    ("tail", "body", (0.0, 0.10, 0.52), 0.10),
]


def build(level=0, head_turn=12.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ()), ("spots", "body", spots, ()), ("head", "head", head, ()),
             ("fore_l", "leg_fl", fore_flipper, (-1,)), ("fore_r", "leg_fr", fore_flipper, (1,)),
             ("hind_l", "tail", hind_flipper, (-1,)), ("hind_r", "tail", hind_flipper, (1,))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
