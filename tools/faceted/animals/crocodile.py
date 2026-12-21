"""Crocodile, traced from refs/crocodile_sheet.jpeg (the user's four-view sheet, 2720x1530).

The first reptile. Its code borrows the stegosaurus's long tail and leg
rings and the otter's and skunk's low body on short legs with no neck bone.
Traced at 4.0 m from the nose to the tail tip (a typical adult Nile or
saltwater crocodile), which puts the back at 0.86 m and the belly at 0.17 m:
the sheet's crocodile is in the high walk, deeper in the body than the voxel
one. Widths from the top panel; the front panel is drawn in perspective and
paints the body a fifth wider, so the body takes a little of that.

The game's rig (library/creatures/crocodile.json, plan `sprawler`) has a
body, a head with no neck bone, `tail` and `tail_tip`, and four one-bone
legs. So the short neck is its own skin tagged `head`, whose blend runs back
from the head joint so its back half stays with the body (see the otter and
red squirrel notes in the skill). The legs sprawl out to the sides: each leg's
rings are laid square to its own path with the lateral reference along z,
since the upper arm runs along x.

Scutes are the body's and tail's ridge rows, ring points pushed up and
painted dark, not separate meshes; the teeth are pale facets along the lip
band of the head, not cones.

Every panel is cut with `--bg sat`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "crocodile"
TITLE = "Crocodile"
GAME_CREATURE = "crocodile"
REFS = {
    "side": dict(image="refs/crocodile_sheet.jpeg", crop=(1340, 320, 2640, 650), nose_px=19, rump_px=1279,
                 ground_px=315, nose_z=-2.0, length=4.0, bg="sat"),
    "top": dict(image="refs/crocodile_sheet.jpeg", crop=(180, 930, 1400, 1390), nose_px=11, rump_px=1199,
                mid_px=226, nose_z=-2.0, length=4.0, bg="sat", build=dict(rest=True)),  # the top panel's legs are square
}
# The voxel crocodile is 4.08 m long and 0.62 m over the back (0.68 over its
# ridge); the sheet's is 0.86 m over the back at 4.0 m long. One scale can't
# match both: 0.9 splits the difference (3.6 m long, 0.77 m high).
SCALE = 0.90
HEAD_FOCUS = (0.0, 0.72 * SCALE, -1.55 * SCALE)
ORGANIC = 1.0


# From the side panel: a sandy tan hide, lighter over the back, scattered
# olive facets, a dark ridge of scutes, a pale buff jaw and belly.
HIDE = rgb(176, 137, 91)
HIDE_BACK = rgb(188, 150, 104)
OLIVE = rgb(148, 138, 92)      # the sheet's scattered greenish facets
RIDGE = rgb(128, 94, 66)       # the scute rows down the back and the tail's crests
TAIL_DARK = rgb(140, 104, 74)  # the tail darkens toward the tip
BELLY = rgb(212, 192, 146)
JAW = rgb(206, 184, 136)
LEG = rgb(168, 130, 88)
CLAW = rgb(222, 206, 170)
TOOTH = rgb(238, 230, 204)
MOUTH = rgb(78, 56, 40)
NOSTRIL = rgb(70, 50, 36)
LID = rgb(96, 70, 46)
EYE = rgb(18, 14, 10)
ACCENTS = [EYE, LID, TOOTH, MOUTH]
OLIVE_SHARE = 0.30  # how many hide faces take the olive tint


def hide(c, base):
    """The hide with the sheet's olive facets scattered through it."""
    h = hash3(np.asarray(c) * 17.1 + 4.0)
    return mix(base, OLIVE, 0.75) if h > 1 - 2 * OLIVE_SHARE else base


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns between the legs, widths from the top view
    (-0.88, 0.80, 0.30, 0.30, 0.65),  # chest front, inside the neck
    (-0.66, 0.82, 0.21, 0.37, 0.70),  # over the shoulders
    (-0.40, 0.85, 0.19, 0.405, 0.72),
    (-0.12, 0.86, 0.17, 0.42, 0.72),
    (0.12, 0.83, 0.18, 0.39, 0.70),
    (0.32, 0.77, 0.21, 0.34, 0.66),   # the hips
    (0.50, 0.70, 0.25, 0.27, 0.60),   # into the tail
]
FAR_BODY = (0, 2, 3, 5, 6)


def section(top, bot, w, keel, level, i=0):
    """A broad, flat-topped back with two scute rows, full sides and a flat belly.
    The scute rows stand a little higher on every other ring, so they read as a row of plates."""
    d = top - bot
    up = 0.018 if i % 2 else 0.0
    pts = [(0, top - 0.02), (0.24 * w, top + up), (0.62 * w, top - 0.07 * d), (0.93 * w, top - 0.30 * d),
           (w, top - 0.56 * d), (0.86 * w, top - 0.84 * d), (keel * 0.62 * w, bot), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 4, 6, 7)]


def body_colour(c, *_):
    x, y, z = c
    # the belly line follows the body down into the tail
    belly_y = 0.30 if z < 0.4 else 0.30 - 0.12 * smooth(0.4, 1.6, z)
    top = float(np.interp(z, [b[0] for b in BODY] + [t[0] for t in TAIL[1:]], [b[1] for b in BODY] + [t[1] for t in TAIL[1:]]))
    col = mix(BELLY, hide(c, HIDE), smooth(belly_y - 0.03, belly_y + 0.06, y))
    col = mix(col, hide(c, HIDE_BACK), smooth(top - 0.20, top - 0.08, y))
    col = mix(col, TAIL_DARK, 0.6 * smooth(0.6, 1.9, z))
    # the scute rows: a dark band each side of the spine, on the body and the tail
    if y > top - 0.06 and 0.04 < abs(x) < 0.16 + 0.10 * smooth(1.2, 0.0, z):
        col = mix(col, RIDGE, 0.85)
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level, i))])
             for i, (z, top, bot, w, k) in enumerate(rows)]
    skin(m, rings, body_colour, start=(0, 0.56, -0.95), end=(0, 0.47, 0.56), jitter=0.007 if level == 0 else 0.004,
         seed=4, organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip. Tall and flat-sided, crested
    (0.44, 0.73, 0.24, 0.29),
    (0.68, 0.64, 0.21, 0.225),
    (0.95, 0.54, 0.16, 0.17),
    (1.25, 0.46, 0.14, 0.115),
    (1.55, 0.39, 0.14, 0.075),
    (1.82, 0.28, 0.14, 0.042),
]
TAIL_TIP = (0.0, 0.17, 2.0)
FAR_TAIL = (0, 2, 3, 5)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    rings = []
    for i, (z, top, bot, w) in enumerate(rows):
        d = top - bot
        # two crests over the root merging into one toward the tip: the crest
        # point moves in to the spine along the tail
        cx = w * 0.40 * smooth(1.6, 0.6, z)
        up = 0.02 if i % 2 else 0.0
        pts = [(0, top - 0.025 * smooth(1.6, 0.6, z)), (max(cx, 0.012), top + up), (0.85 * w, top - 0.22 * d),
               (w, top - 0.55 * d), (0.65 * w, top - 0.90 * d), (0, bot)]
        if level:
            pts = [pts[k] for k in (0, 1, 3, 4, 5)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.006 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, top, bottom, half-width: a short thick neck, from inside the chest into the back of the head
    (-0.72, 0.80, 0.30, 0.30),
    (-0.95, 0.835, 0.34, 0.30),
    (-1.14, 0.82, 0.40, 0.25),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.30, a * 1.02), (w * 0.85, a * 0.55), (w, -b * 0.05), (w * 0.80, -b * 0.75), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate(NECK):
        a = (top - bot) / 2
        c = (top + bot) / 2
        pts = neck_half(a, w, a)
        if level:
            pts = [pts[k] for k in (0, 1, 3, 5)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(pts)]))

    def col(c, *_):
        if c[1] < 0.44:
            return JAW  # the pale throat
        return body_colour(c)

    skin(m, rings, col, start="flat", end="flat", jitter=0.006 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.60, -1.10])  # the axis runs along the mouth line
HEAD_NOSE = np.array([0.0, 0.63, -2.00])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Top, the skull table (raised over the eyes), its edge, the upper lip, the
    lower lip, the jaw's side, the jaw's underside, chin. The mouth line is at 0."""
    pts = [(0, a), (0.50 * w, brow * a), (0.92 * w, 0.70 * a), (w, 0.06 * a), (0.97 * w, -0.16 * b),
           (0.82 * w, -0.62 * b), (0.42 * w, -0.96 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 4, 6, 7)]


LIP = (3, 4)  # the lip band between these profile points carries the teeth

HEAD = [  # s: half-width, above the axis, below it, brow (the skull table's height at the eyes)
    (-0.04, (0.27, 0.22, 0.24, 1.00)),  # inside the neck's end
    (0.15, (0.27, 0.27, 0.21, 1.02)),
    (0.30, (0.24, 0.24, 0.16, 1.16)),   # the eyes stand up off the skull
    (0.48, (0.20, 0.20, 0.12, 1.00)),
    (0.66, (0.16, 0.145, 0.115, 0.98)),
    (0.84, (0.13, 0.135, 0.09, 1.00)),
    (0.95, (0.095, 0.11, 0.05, 1.02)),  # the nose's bulb
]
FAR_HEAD = (0, 2, 3, 5, 6)
EYE_S = 0.32
NOSE_TIP = np.array([0.0, 0.665, -2.0])


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(8)) if level == 0 else [0, 1, 3, 4, 6, 7]
    lip = [pick.index(LIP[0]), pick.index(LIP[1])]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        jj = min(j, k - j)  # the profile point this face starts at, mirrored
        if i >= len(rows) - 1 and c[1] > NOSE_TIP[1] + 0.04 and abs(c[0]) < 0.06:
            return NOSTRIL  # the nostrils on the nose's bulb
        if jj == lip[0]:
            return mix(JAW, MOUTH, 0.5)  # the lip band; teeth() paints it after the cut
        if jj >= lip[1]:
            return JAW
        if jj <= 1 and s < 0.20:
            return hide(c, HIDE_BACK)
        return hide(c, mix(HIDE, JAW, 0.25 * smooth(0.5, 0.95, s)))

    skin(m, rings, col, start=head_at(-0.10) + np.array([0, 0.02, 0.0]), end=NOSE_TIP,
         jitter=0.004 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond on top of each raised socket, looking out and up, a
    # little forward. Seated with a ray straight in from the side, then turned.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a = dict(HEAD)[0.30][0], dict(HEAD)[0.30][1]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.65 + v * 0.55 - t * 0.35)
        c0 = head_at(EYE_S) + v * (0.78 * a) + u * side * 0.55 * w
        c, n = surface_hit(HV, HT, c0 + u * side * 1.0, -u * side)
        if c is None:
            c, n = c0, u * side
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            ring.append((x * 0.042, y * 0.026))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.006, sink=0.004, depth=0.004)
        # one closed skin: the skirt down to the face, and the eye a shallow
        # cone sunk inside the lid (a flat cap over it would hide the eye)
        skin(m, [outer, lid], lambda c_, i, j: EYE if i >= 1 else LID, start="flat", end=ball)
    teeth(m, HV, HT, level)
    return t, u, v


# ------------------------------------------------------------------ legs
# Sprawling: each leg runs out from the flank to the elbow or knee, then down
# to a flat foot whose toes point forward. Rows: point (x, y, z) on the near
# (x < 0) side, then the ring's half-width across the path, and its reach
# forward and back. The last two rows are the foot, laid flat.

FORE = [
    ((0.20, 0.50, -0.66), 0.12, 0.13, 0.13),  # inside the shoulder
    ((0.36, 0.39, -0.66), 0.125, 0.13, 0.13),  # upper arm
    ((0.51, 0.25, -0.64), 0.095, 0.10, 0.10),  # elbow
    ((0.56, 0.09, -0.78), 0.070, 0.075, 0.075),  # wrist
    ((0.57, 0.035, -0.87), 0.085, 0.150, 0.070),  # foot
    ((0.57, 0.0, -0.87), 0.090, 0.165, 0.075),   # sole
]
FAR_FORE = (0, 1, 2, 3, 5)
HIND = [
    ((0.20, 0.52, 0.22), 0.15, 0.15, 0.15),   # inside the hip
    ((0.38, 0.40, 0.28), 0.155, 0.16, 0.16),  # thigh
    ((0.52, 0.26, 0.37), 0.11, 0.115, 0.115),  # knee
    ((0.57, 0.09, 0.32), 0.075, 0.080, 0.080),  # ankle
    ((0.59, 0.035, 0.22), 0.095, 0.170, 0.080),  # foot
    ((0.59, 0.0, 0.22), 0.100, 0.185, 0.085),   # sole
]
FAR_HIND = (0, 1, 2, 3, 5)
ZB = np.array([0.0, 0.0, 1.0])


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # side -1 is the near side in the side view; the far legs step forward, as painted
    stride = 0.0 if (rest or side < 0) else (-0.22 if fore else -0.30)
    path = [np.array([x * side, y, z + stride * smooth(0.40, 0.0, y)]) for (x, y, z), *_ in rows]
    sides = 5
    rings = []
    n = len(rows)
    for i, (p, ((x, y, z), w, f, b)) in enumerate(zip(path, rows)):
        if y <= 0.05:  # the foot, flat
            e1, e2 = ZB, np.array([1.0, 0.0, 0.0])
        else:
            t = unit(path[min(i + 1, n - 1)] - path[max(i - 1, 0)])
            e1 = unit(ZB - t * (ZB @ t))
            e2 = np.cross(t, e1)
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides + 0.3
            ca, sa = math.cos(ang), math.sin(ang)
            pts.append(p + e1 * (ca * (b if ca > 0 else f)) + e2 * (sa * w))
        rings.append(np.array(pts))
    foot_z = path[-1][2]

    def col(c, i, j):
        if c[1] < 0.06:  # the foot: pale claws at the toes' front
            return CLAW if c[2] < foot_z - 0.10 else LEG
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 0.36), c[2]])), smooth(0.30, 0.48, c[1]))

    skin(m, rings, col, start=path[0] + np.array([-0.05 * side, 0.03, 0.0]), end="flat",
         jitter=0.006 if level == 0 else 0.0, seed=3 + side + (0 if fore else 7), organic=0.8 * ORGANIC)


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

HEAD_JOINT = (0.0, 0.60, -0.98)
# The rig has no neck bone, so feeding tips the head alone about its joint:
# 0.5 rad brings the chin down to the ground ahead of the fore feet. One-bone
# legs can't bend, so no crouch.
FEED = {"feed_head": 0.5, "feed_crouch": 0.0}

BONES = [
    ("body", None, (0.0, 0.50, -0.20), 0.0),
    ("head", "body", HEAD_JOINT, 0.30),
    ("tail", "body", (0.0, 0.52, 0.48), 0.30),
    ("tail_tip", "tail", (0.0, 0.38, 1.15), 0.30),
    ("leg_fl", "body", (-0.30, 0.42, -0.66), 0.12),
    ("leg_fr", "body", (0.30, 0.42, -0.66), 0.12),
    ("leg_hl", "body", (-0.30, 0.45, 0.25), 0.12),
    ("leg_hr", "body", (0.30, 0.45, 0.25), 0.12),
]


TOOTH_P = 0.075         # the teeth's spacing along the jaw, metres (traced size)
TOOTH_S = (0.18, 0.92)  # where along the head they show
TOOTH_A = 0.018         # half the zigzag's height


def lip_mid(z):
    """The mouth line's height at z, where the teeth's zigzag runs."""
    s = (z - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    return float(head_at(s)[1]) - 0.008


def zigzag(z):
    q = (z - HEAD_NOSE[2]) / TOOTH_P
    return 4 * abs(q - math.floor(q) - 0.5) - 1  # -1..1, a tip every TOOTH_P


def teeth(m, HV, HT, level):
    """The teeth: a zigzag strip laid on each side of the head along the
    mouth line, 3 mm proud. Pale triangles hang from the upper lip, the dark
    ones between them are the mouth. Two triangles a tooth."""
    z0 = float(head_at(TOOTH_S[0])[2])
    z1 = float(head_at(TOOTH_S[1])[2])
    p = TOOTH_P * (1.0 if level == 0 else 1.6)
    n = max(2, int(round((z0 - z1) / p)))
    for side in (-1, 1):
        def seat(z, dy):
            y = lip_mid(z) + dy
            hit, nrm = surface_hit(HV, HT, np.array([side * 1.0, y, z]), np.array([-side * 1.0, 0.0, 0.0]))
            return hit + nrm * 0.003
        top = [seat(z1 + (z0 - z1) * k / n, TOOTH_A) for k in range(n + 1)]
        bot = [seat(z1 + (z0 - z1) * (k + 0.5) / n, -TOOTH_A) for k in range(n)]
        V = np.array(top + bot)
        T, C = [], []
        for k in range(n):
            T.append((k, k + 1, n + 1 + k))
            C.append(TOOTH)
            if k + 1 < n:
                T.append((n + 1 + k, k + 1, n + 2 + k))
                C.append(MOUTH)
        T = np.array(T)
        # wind each face to look out from the head's side
        P = V[T]
        out = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])[:, 0] * side < 0
        T[out] = T[out][:, ::-1]
        m.V.append(V)
        m.T.append(T + m.nv)
        m.C.extend(C)
        m.tags.extend([m.tag] * len(V))
        m.nv += len(V)


def turn_head(V, start, end, deg):
    """Turn the neck and head about the head joint, the neck by a share."""
    pivot = np.array(HEAD_JOINT) + np.array([0.0, 0.0, 0.25])
    out = V.copy()
    for i in range(start, end):
        p = V[i]
        share = smooth(-0.75, -1.10, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail+tail_tip", tail, ()),
             ("neck", "head", neck, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}", leg, (side, False, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    tags = m.tags
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][1], head_turn)
    TAGS[:] = tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            pass
