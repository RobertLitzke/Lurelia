"""European hedgehog, traced from refs/hedgehog_sheet.jpeg (the user's four-view sheet).

Its own module on the tortoise's rig: library/creatures/hedgehog.json is
`like: tortoise` at `scale` 0.6, so it takes the tortoise's bones (body, head,
four one-bone legs, tail, no neck bone) and its `sprawler` plan. The parts
follow tortoise.py's split:

- the spine mantle (`body`, the tortoise's carapace): a dome of rings along
  the body whose vertices form a checkerboard, every other one lifted out and
  raked back, so each lifted vertex is the point of a four-faced pyramid. Two
  triangles a cell give a jagged, spiny surface and a toothed outline. The
  forward faces of each spine take the pale band, the back ones the dark
  base. Its front is a hood over the forehead that runs down behind the ears;
- the body under it (`body`): the cream belly fur between the mantle's edge
  and the ground;
- the head (`head`): a pointed face, cream with a tan muzzle and a dark wet
  nose painted on its last row and tip, small round ears and black eyes;
- four short legs, one bone each, and a stub of a tail.

Traced at a real hedgehog's size, 0.27 m from the nose to the tail's tip,
then built at SCALE toward the voxel hedgehog's size (see SCALE).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "hedgehog"
TITLE = "European hedgehog"
GAME_CREATURE = "hedgehog"
# The voxel hedgehog (the tortoise's model at 0.6) is 0.42 m long, 0.185 m
# tall and 0.27 m wide: longer and flatter than the sheet's animal (0.27 m
# long, 0.167 m tall, 0.155 m wide at the traced size). 1.33 splits the
# difference: 0.36 m long, 0.22 m tall, 0.21 m wide.
SCALE = 1.33
HEAD_FOCUS = tuple(np.array([0.0, 0.090, -0.100]) * SCALE)
ORGANIC = 1.0
# The user's sheet is 2576x1449: front top-left, side top-right, top bottom-left,
# 3/4 bottom-right. The backdrop is a grey gradient and every panel cuts
# cleanly by saturation (--bg sat). The top panel is drawn at the side
# panel's scale (898 px nose to tail against 908).
REFS = {
    "side": dict(image="refs/hedgehog_sheet.jpeg", crop=(1380, 120, 2340, 715), nose_px=27, rump_px=935,
                 ground_px=588, nose_z=-0.14, length=0.27, bg="sat"),
    "top": dict(image="refs/hedgehog_sheet.jpeg", crop=(220, 820, 1150, 1345), nose_px=18, rump_px=916,
                mid_px=256, nose_z=-0.14, length=0.27, bg="sat"),
}

# Medians over patches of the side panel
SPINE_DARK = rgb(58, 41, 30)     # the spines' dark bases
SPINE_BROWN = rgb(92, 68, 50)
SPINE_MID = rgb(128, 98, 72)
SPINE_TIP = rgb(192, 166, 128)   # the pale bands near the tips
UNDER = rgb(88, 66, 50)          # under the mantle's edge: the spines' roots
FACE = rgb(228, 214, 186)        # the cream face
FACE_SHADE = rgb(214, 198, 168)
MUZZLE = rgb(152, 120, 100)      # the tan, pinkish muzzle
NOSE = rgb(34, 26, 24)           # the wet nose
BELLY = rgb(192, 170, 140)       # the cream belly fur
BELLY_SHADE = rgb(160, 136, 110)
LEG = rgb(150, 118, 100)
FOOT = rgb(184, 152, 134)
EAR = rgb(136, 108, 92)
EAR_IN = rgb(72, 48, 40)
TAIL_COL = rgb(130, 104, 92)
EYE = rgb(16, 12, 10)
ACCENTS = [EYE, NOSE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ mantle
# Per z: the top of the mantle's surface (the side panel's outline less the
# spines), its half-width (the top panel's), the height of its widest point,
# and the height of its lower edge (high at the hood over the forehead, down
# behind the ears, low along the flanks).

M_Z = [-0.098, -0.087, -0.076, -0.065, -0.054, -0.040, -0.020, 0.000, 0.025, 0.050, 0.070, 0.088, 0.103, 0.118]
M_TOP = [0.133, 0.141, 0.145, 0.148, 0.151, 0.154, 0.158, 0.159, 0.158, 0.155, 0.147, 0.137, 0.124, 0.100]
M_W = [0.024, 0.033, 0.037, 0.041, 0.048, 0.060, 0.068, 0.071, 0.072, 0.070, 0.064, 0.054, 0.042, 0.024]
M_C = [0.108, 0.100, 0.094, 0.088, 0.084, 0.080, 0.078, 0.077, 0.076, 0.075, 0.074, 0.073, 0.072, 0.070]
M_E = [0.122, 0.118, 0.113, 0.106, 0.095, 0.082, 0.070, 0.062, 0.055, 0.049, 0.045, 0.042, 0.041, 0.042]
M_BOT = 0.012     # the bottom of the ellipse each ring's arc follows below its widest point
M_P = 2.4         # superellipse exponent: fuller than an ellipse
SPIKE = 0.011    # how far a spine's point stands off the surface
RAKE = 0.011     # and how far back it leans
SPINE_FRONT = -0.109  # the hood's point over the forehead
SPINE_BACK = 0.126


def m_at(z, table):
    return float(np.interp(z, M_Z, table))


def belly_y(z):
    return float(np.interp(z, [-0.070, -0.050, -0.030, 0.000, 0.060, 0.090, 0.110, 0.122],
                           [0.046, 0.040, 0.032, 0.024, 0.021, 0.025, 0.031, 0.036]))


def arc_pt(z, phi):
    """A point on the ring at z, phi from 0 on top round to pi underneath, right side."""
    top, w, c = m_at(z, M_TOP), m_at(z, M_W), m_at(z, M_C)
    s, co = math.sin(phi), math.cos(phi)
    x = w * abs(s) ** (2 / M_P)
    if co >= 0:
        y = c + (top - c) * co ** (2 / M_P)
    else:
        y = c - (c - M_BOT) * (-co) ** (2 / M_P)
    return x, y


def edge_phi(z):
    top, c, e = m_at(z, M_TOP), m_at(z, M_C), m_at(z, M_E)
    if e >= c:
        return math.acos(((e - c) / (top - c)) ** (M_P / 2))
    return math.pi - math.acos(min(((c - e) / (c - M_BOT)) ** (M_P / 2), 1.0))


def mantle(m, level):
    nr, arcn = (11, 6) if level == 0 else (6, 4)
    zs = np.linspace(M_Z[0], M_Z[-1], nr)
    rings = []  # per ring: list of (point, visible)
    for z in zs:
        pe = edge_phi(z)
        half = []
        for j in range(arcn + 1):
            x, y = arc_pt(z, pe * j / arcn)
            half.append((x, y))
        inner = max(belly_y(z) + 0.015, min(m_at(z, M_E), m_at(z, M_C)) - 0.03)
        half.append((0.0, inner))
        pts = full_ring(half)
        vis = [True] * len(pts)
        vis[arcn + 1] = False  # the point inside the body
        rings.append([(np.array([x, y, z]), v) for (x, y), v in zip(pts, vis)])
    k = len(rings[0])
    V, T = [], []
    idx = []
    tips = set()
    for i, ring in enumerate(rings):
        row = []
        z = zs[i]
        cy = m_at(z, M_C)
        for j, (p, vis) in enumerate(ring):
            q = p.copy()
            if vis and (i + j) % 2 == 1:
                # the spine's point: out from the ring's centre, leaning back
                out = unit(np.array([q[0], (q[1] - cy) * 1.3, 0.0]) + np.array([0.0, 0.05, 0.0]))
                vary = 1.0 + 0.25 * hash3(q * 37.0)  # uneven, so the rows don't read as a quilt
                q = q + out * SPIKE * vary + np.array([0.0, 0.0, RAKE * (2.0 - vary)])
                tips.add(len(V))
            row.append(len(V))
            V.append(q)
        idx.append(row)

    for i in range(nr - 1):
        for j in range(k):
            a, b = idx[i][j], idx[i][(j + 1) % k]
            c, d = idx[i + 1][j], idx[i + 1][(j + 1) % k]
            if (i + j) % 2 == 1:  # a and d are points: cut along the bases b-c
                T += [(a, b, c), (b, d, c)]
            else:
                T += [(a, b, d), (a, d, c)]
    front = len(V)
    V.append(np.array([0.0, m_at(M_Z[0], M_TOP) - 0.006, SPINE_FRONT]))
    back = len(V)
    V.append(np.array([0.0, 0.078, SPINE_BACK]))
    for j in range(k):
        T.append((idx[0][(j + 1) % k], idx[0][j], front))
        T.append((idx[-1][j], idx[-1][(j + 1) % k], back))
    V = np.array(V)
    ring_of = {}
    for i, row in enumerate(idx):
        for v in row:
            ring_of[v] = i
    ring_of[front], ring_of[back] = -1, nr
    cols = []
    for t in T:
        tip = [v for v in t if v in tips]
        cen = V[list(t)].mean(0)
        hv = hash3(cen * 41.0)
        if not tip:
            if all(V[v][1] < m_at(V[v][2], M_E) + 0.006 for v in t) and ring_of[t[0]] >= 0:
                # under the hood's front the forehead's cream runs up to the spines
                cols.append(FACE_SHADE if cen[2] < -0.07 else UNDER)
            else:
                cols.append(mix(SPINE_BROWN, SPINE_DARK, 0.5 + 0.5 * hv))
            continue
        # a spine's forward faces are its lit length: about half take the
        # pale band, the rest mid brown; its back faces are the dark base
        tp = tip[0]
        others = [v for v in t if v != tp]
        fwd = any(ring_of[v] < ring_of[tp] for v in others)
        if fwd and hv > 0.15:
            cols.append(mix(SPINE_MID, SPINE_TIP, 0.45 + 0.55 * (0.5 + 0.5 * hash3(cen * 13.0))))
        elif fwd:
            cols.append(mix(SPINE_BROWN, SPINE_MID, 0.5 + 0.5 * hash3(cen * 13.0)))
        else:
            cols.append(mix(SPINE_DARK, SPINE_BROWN, 0.25 + 0.5 * (0.5 + 0.5 * hv)))
    cols = [np.clip(c * (1 + 0.06 * hash3(V[list(t)].mean(0) * 3.3)), 0, 1) for c, t in zip(cols, T)]
    m.add(V, T, cols)


# ------------------------------------------------------------------ body under the mantle
# The cream belly fur: rings along z, its top inside the mantle, its sides
# just inside the mantle's edge, its bottom the belly line.

BODY_Z = [-0.068, -0.035, 0.020, 0.080, 0.116]


def body(m, level):
    zs = BODY_Z if level == 0 else [BODY_Z[i] for i in (0, 2, 4)]
    rings = []
    for z in zs:
        w = m_at(z, M_W) * 0.93
        e = m_at(z, M_E)
        bot = belly_y(z)
        top = m_at(z, M_TOP) - 0.035
        if level == 0:
            half = [(0.0, top), (w * 0.97, max(e, bot + 0.03)), (w * 0.72, bot + 0.008), (0.0, bot)]
        else:
            half = [(0.0, top), (w * 0.97, max(e, bot + 0.03)), (0.0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))

    def col(c, i, j):
        x, y, z = c
        base = mix(FACE_SHADE, BELLY, smooth(-0.06, -0.02, z))  # the throat and chest are the face's cream
        return mix(base, BELLY_SHADE, smooth(0.035, 0.022, y) * 0.6)

    skin(m, rings, col, start="flat", end="flat", jitter=0.0, seed=4, organic=ORGANIC if level == 0 else 0.0)


# ------------------------------------------------------------------ head
# Rows square to z: z, half-width, then the half-profile's heights: top,
# upper side, widest, lower side, bottom. From the side panel's outline and
# the front panel's widths (the front panel is at the side panel's scale).

HEAD = [
    (-0.040, 0.040, 0.118, 0.100, 0.078, 0.054, 0.046),  # the root, inside the body and mantle
    (-0.068, 0.041, 0.126, 0.108, 0.076, 0.054, 0.047),  # cheeks, behind the eye
    (-0.090, 0.028, 0.121, 0.104, 0.078, 0.061, 0.054),  # the eye row
    (-0.108, 0.018, 0.104, 0.095, 0.080, 0.064, 0.059),
    (-0.124, 0.012, 0.090, 0.085, 0.076, 0.066, 0.062),
    (-0.134, 0.0095, 0.082, 0.079, 0.073, 0.067, 0.065),  # the nose pad
]
NOSE_TIP = np.array([0.0, 0.0735, -0.1415])
EYE_Z = -0.0945
EYE_Y = 0.0895
HEAD_BACK = np.array([0.0, 0.088, -0.060])
HEAD_NOSE = NOSE_TIP.copy()
EYE_S = (HEAD_BACK[2] - EYE_Z) / (HEAD_BACK[2] - HEAD_NOSE[2])
EYE_UP = EYE_Y - (HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * EYE_S)


def head_colour(c):
    x, y, z = c
    if z < -0.131 and y > 0.0655:
        return NOSE
    if z < -0.118:
        return MUZZLE if y < 0.082 else mix(MUZZLE, FACE, 0.35)  # the bridge lighter, as the front panel has it
    if z < -0.100 and y < 0.083:
        return mix(MUZZLE, FACE, 0.3)
    if y < 0.060:
        return FACE_SHADE
    return FACE


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4)]
    rings = []
    for z, w, top, up, mid, low, bot in rows:
        if level == 0:
            half = [(0.0, top), (0.72 * w, up), (w, mid), (0.72 * w, low), (0.0, bot)]
        else:
            half = [(0.0, top), (w, mid), (0.0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    tmp = Model()
    skin(tmp, rings, lambda c, *_: head_colour(c), start="flat", end=NOSE_TIP, jitter=0.0, seed=2,
         organic=0.6 * ORGANIC if level == 0 else 0.0)
    V, T, C = tmp.arrays()
    m.add(V, T, C)

    # Eyes: a small black faceted dome, seated by a ray straight in from the
    # side, then turned a little forward (prey: about 25 degrees)
    for side in (-1, 1):
        c, n = surface_hit(V, T, np.array([0.2 * side, EYE_Y, EYE_Z]), np.array([-1.0 * side, 0.0, 0.0]))
        if c is None:
            continue
        look = unit(np.array([side * 1.0, 0.10, -0.65]))
        tt = unit(np.array([0.0, 0.0, -1.0]) - look * (-look[2]))
        vv = unit(np.cross(look, tt) * side)
        if vv[1] < 0:
            vv = -vv
        k = 5
        r = 0.0070
        ring = []
        for q in range(k):
            a = 2 * math.pi * q / k + math.pi / 2
            ring.append(c + tt * r * 1.1 * math.cos(a) + vv * r * 0.95 * math.sin(a) + look * 0.0015)
        skin(m, [np.array(ring)], lambda *_: EYE, start=c - look * 0.004, end=c + look * 0.0042)


# Ears: small round cups at the hood's front edge, on the body bone: tagged
# with the head they swung out of the spines as flaps when it dropped to
# feed (its joint is low, so the ears sit 4 cm from it). On the hood they stay
# put while the snout goes down or turns under it.
# They are turned 50 degrees out from
# forward (the front panel shows them 0.019 m wide, the side 0.024 m): a rim
# ring, a smaller ring set back inside it, the dark hollow fanned behind
# that, and a cone behind the rim. The base is sunk into the head.
EAR_C = (0.046, 0.114, -0.069)
EAR_R = (0.0148, 0.0168)  # half-width and half-height


def ear(m, level, side):
    c = np.array([EAR_C[0] * side, EAR_C[1], EAR_C[2]])
    face = unit(np.array([0.77 * side, 0.10, -0.64]))
    up = unit(UP - face * (face @ UP))
    lat = np.cross(up, face)
    n = 5 if level == 0 else 4
    rim = []
    for q in range(n):
        a = math.pi / 2 + 2 * math.pi * q / n  # the first point at the top
        p = c + up * EAR_R[1] * math.sin(a) + lat * EAR_R[0] * math.cos(a)
        if math.sin(a) < -0.2:
            p = p - face * 0.007  # the base, sunk
        rim.append(p)
    rim = np.array(rim)
    back = c - face * 0.008
    if level == 0:
        inner = c + (rim - c) * 0.62 - face * 0.002
        hollow = c - face * 0.0045

        def col(cen, i, j):
            return EAR if i <= 0 else EAR_IN

        skin(m, [rim, inner], col, start=back, end=hollow)
    else:
        skin(m, [rim], lambda cen, i, j: EAR_IN if i >= 0 else EAR, start=back, end=c + face * 0.001)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; short legs from
# inside the body to a paw reaching forward.

FORE = [
    (0.040, -0.040, 0.052, 0.015, 0.015, 0.014),
    (0.046, -0.040, 0.012, 0.0100, 0.0100, 0.0095),
    (0.048, -0.047, 0.0, 0.0115, 0.0160, 0.0085),
]
HIND = [
    (0.040, 0.066, 0.048, 0.015, 0.015, 0.016),
    (0.046, 0.066, 0.012, 0.0105, 0.0100, 0.0100),
    (0.048, 0.060, 0.0, 0.0115, 0.0165, 0.0090),
]
# the side panel's stride: near (left) fore back of the far one, near hind back of the far one
STRIDE = {(-1, True): 0.006, (1, True): -0.014, (-1, False): 0.012, (1, False): -0.018}


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    shift = 0.0 if rest else STRIDE[(side, fore)]
    top_y = rows[0][2]
    path = [np.array([x * side, y, z + shift * (1.0 - y / top_y)]) for x, z, y, *_ in rows]
    sides = 4 if level == 0 else 3
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + (math.pi / 4 if sides == 4 else math.pi / 2)
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:
            ring = np.array([p + np.array([xx, 0.0, yy]) for xx, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)

    def col(c, i, j):
        return FOOT if c[1] < 0.010 else LEG

    skin(m, rings, col, start=path[0] + UP * 0.006, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC if level == 0 else 0.0)


TAIL = [((0.0, 0.042, 0.108), 0.0075), ((0.0, 0.030, 0.133), 0.0)]


def tail(m, level):
    a, b = np.array(TAIL[0][0]), np.array(TAIL[1][0])
    path = [a, a + (b - a) * 0.45, b]
    fr = path_frames(path, flip_up=False)
    t, u, v = fr[1]
    ring = place(path[1], u, v, poly(4, 0.006, 0.0045, math.pi / 4))
    skin(m, [ring], lambda *_: TAIL_COL, start=tuple(a), end=tuple(b))


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

# The tortoise rig has no neck bone: feeding tips the head alone about its
# joint (feed_head). Searched with a script for the nose on the grass.
FEED = {"feed_head": 1.0, "feed_crouch": 0.0}

# The game's rig (library/creatures/tortoise.json "rig", through `like`):
# body, head, four one-bone legs, tail. Joints in traced metres (build()
# applies SCALE); blends in the game's metres. The body's joint sits low and
# back, as the tortoise's does, so hiding and curling (both pull the head
# and legs toward it) draw the face in under the hood.
BODY_JOINT = (0.0, 0.030, 0.030)
HEAD_JOINT = (0.0, 0.074, -0.056)
BONES = [
    ("body", None, BODY_JOINT, 0.0),
    ("head", "body", HEAD_JOINT, 0.035),
    ("leg_fl", "body", (-0.040, 0.046, -0.040), 0.012),
    ("leg_fr", "body", (0.040, 0.046, -0.040), 0.012),
    ("leg_hl", "body", (-0.040, 0.042, 0.066), 0.012),
    ("leg_hr", "body", (0.040, 0.042, 0.066), 0.012),
    ("tail", "body", (0.0, 0.040, 0.106), 0.006),
]


def turn_head(V, a0, a1, deg):
    """Turn the head about its joint, by a share that grows toward the nose."""
    pivot = np.array(HEAD_JOINT)
    out = V.copy()
    for i in range(a0, a1):
        p = V[i]
        share = smooth(0.0, 0.03, -(p - pivot)[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=20.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    marks = [("mantle", "body", mantle, ()), ("body", "body", body, ()), ("head", "head", head, ()),
             ("ear_l", "body", ear, (-1,)), ("ear_r", "body", ear, (1,))]
    marks += [("fore_l", "leg_fl", leg, (-1, True, rest)), ("fore_r", "leg_fr", leg, (1, True, rest)),
              ("hind_l", "leg_hl", leg, (-1, False, rest)), ("hind_r", "leg_hr", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, *RANGES["head"], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
