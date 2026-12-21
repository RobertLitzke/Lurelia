"""Rock hyrax, traced from refs/rock_hyrax_sheet.jpeg (the user's four-view sheet).

Its own module on the marmot's rig (library rock_hyrax is `like` marmot at
0.8): one bone a leg, no neck or ear bones; the rig's tail bone carries
nothing, since a hyrax has no tail to speak of. Traced at 0.50 m nose to
rump: a round barrel of a body carried low on short stout legs, a big blunt
head set straight onto the shoulders with no neck showing, small round ears
low at the back of the skull, a large black eye under a pale brow patch, a
grey face with a pale chin, a warm grizzled brown-grey coat with a paler
chest and belly, and the dark dorsal gland streak in the middle of the back
that the sheet's top view paints.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "rock_hyrax"
TITLE = "Rock hyrax"
GAME_CREATURE = "rock_hyrax"
# Traced at a real hyrax's size (0.50 m nose to rump). The voxel hyrax (the
# marmot at 0.8) is longer and lower: 0.54 m nose to rump, 0.24 m at the back.
# The sheet's hyrax at 0.94 is 0.47 m long and 0.26 m at the back, between.
SCALE = 0.94
HEAD_FOCUS = (0.0, 0.215 * SCALE, -0.18 * SCALE)  # after SCALE
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/rock_hyrax_sheet.jpeg", crop=(1340, 180, 2320, 745), nose_px=44, rump_px=925,
                 ground_px=554, nose_z=-0.25, length=0.50, bg="sat"),
}


GREY = 0.2  # the brief's grizzled grey-brown: each coat colour a fifth of the way to its own grey


def greyed(c):
    return mix(c, np.full(3, float(np.mean(c))), GREY)


COAT = rgb(166, 133, 99)       # the flank's warm grizzled brown
COAT_TOP = rgb(146, 118, 91)   # the back, greyer
COAT_DARK = rgb(118, 93, 72)   # creases
DORSAL = rgb(92, 64, 46)       # the dorsal gland streak
BELLY = rgb(188, 163, 128)     # pale chest and belly
FACE = rgb(134, 116, 98)       # the grey face
FACE_TOP = rgb(140, 116, 92)   # crown
BROW = rgb(204, 186, 156)      # the pale patch over the eye
MUZZLE = rgb(162, 146, 126)    # grey muzzle
CHIN = rgb(190, 174, 150)      # pale lips and chin
PAW = rgb(136, 112, 90)
NAIL = rgb(70, 58, 50)
EAR_IN = rgb(78, 62, 52)
EAR_RIM = rgb(196, 176, 146)
NOSE = rgb(52, 45, 42)
LID = rgb(40, 32, 27)
EYE = rgb(14, 11, 9)
COAT, COAT_TOP, COAT_DARK, DORSAL, BELLY, PAW = (greyed(c) for c in (COAT, COAT_TOP, COAT_DARK, DORSAL, BELLY, PAW))
ACCENTS = [LID, EYE, NOSE, NAIL]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the front panel
    (-0.140, 0.222, 0.140, 0.045, 0.55),  # chest front, under the head
    (-0.112, 0.244, 0.114, 0.062, 0.55),
    (-0.078, 0.262, 0.080, 0.088, 0.58),  # the shoulder
    (-0.020, 0.266, 0.069, 0.099, 0.63),
    (0.070, 0.280, 0.063, 0.104, 0.68),
    (0.140, 0.278, 0.067, 0.102, 0.68),   # the haunch, full
    (0.185, 0.257, 0.079, 0.094, 0.66),
    (0.215, 0.228, 0.090, 0.078, 0.62),
    (0.237, 0.195, 0.106, 0.054, 0.60),
    (0.250, 0.160, 0.128, 0.026, 0.60),
]


def section(top, bot, w, keel, level):
    """Widest low down, as the front panel paints it: a barrel that sags to the sides."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.58 * w, top - 0.05 * d), (0.90 * w, top - 0.28 * d), (w, top - 0.60 * d),
                (0.86 * w, top - 0.86 * d), (keel * w, top - 0.98 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.16 * d), (w, top - 0.60 * d), (keel * w, top - 0.95 * d), (0, bot)]


def body_colour(c, *_):
    x, y, z = c
    col = mix(COAT, COAT_TOP, smooth(0.22, 0.27, y))
    # the pale belly and chest
    under = smooth(0.125, 0.095, y)
    chest = smooth(-0.085, -0.120, z) * smooth(0.200, 0.160, y)
    col = mix(col, BELLY, max(under, 0.6 * chest))
    crease = smooth(0.02, 0.0, abs(z - 0.115)) * smooth(0.13, 0.18, y) * smooth(0.26, 0.22, y)
    col = mix(col, COAT_DARK, 0.3 * crease)
    # the dorsal gland: a dark streak along the spine in the middle of the back
    gland = smooth(1.0, 0.7, math.hypot(x / 0.030, (z - 0.035) / 0.050)) * smooth(0.255, 0.268, y)
    return mix(col, DORSAL, 0.75 * gland)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 3, 5, 7, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.20, -0.148), end=(0, 0.148, 0.256), jitter=0.0012 if level == 0 else 0.0008,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the shoulders forward into the back of the head
    (-0.075, 0.264, 0.092, 0.082),
    (-0.105, 0.268, 0.106, 0.076),
    (-0.130, 0.266, 0.124, 0.066),
    (-0.155, 0.255, 0.148, 0.048),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        return mix(mix(BELLY, COAT, 0.35), COAT, smooth(0.15, 0.21, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.212, -0.172), jitter=0.0, seed=1,
         organic=0.25 * ORGANIC)  # mostly hidden; more slid it into shards between head and body


HEAD_BACK = np.array([0.0, 0.212, -0.100])


HEAD_NOSE = np.array([0.0, 0.210, -0.252])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.64 * w, 0.95 * a), (brow * w, 0.66 * a), (0.95 * w, 0.15 * a), (w, -0.30 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw: a rounded blunt head, full cheeks, a short muzzle
    (-0.10, (0.068, 0.058, 0.062, 0.94, 1.00)),
    (0.10, (0.070, 0.063, 0.064, 0.92, 1.02)),   # the cheeks, widest, behind the eye
    (0.36, (0.058, 0.062, 0.055, 0.84, 1.00)),
    (0.55, (0.047, 0.051, 0.048, 0.72, 0.98)),   # the eye: a narrow brow over full cheeks
    (0.72, (0.037, 0.037, 0.042, 0.76, 0.90)),
    (0.86, (0.027, 0.023, 0.034, 0.88, 0.82)),
    (0.97, (0.016, 0.011, 0.020, 0.88, 0.80)),
]


EYE_S = 0.55
EYE_C = np.array([0.0, 0.232, -0.181])


def head_colour(c, ss, rows, k, i, j):
    side_j = min(j, k - 1 - j)
    x, y, z = c
    s = (HEAD_BACK[2] - z) / (HEAD_BACK[2] - HEAD_NOSE[2])
    h = y - head_at(s)[1]
    if i >= len(rows) - 1 and h > -0.017:
        return NOSE  # the nose pad, the head's front
    if s > 0.90 and -0.017 < h < 0.012 and abs(x) < 0.015:
        return NOSE
    # the pale brow patch over the eye
    if abs(x) > 0.022 and math.hypot((z - EYE_C[2] + 0.003) / 0.020, (y - 0.250) / 0.010) < 1.0:
        return BROW
    if h < -0.030 and s > 0.45:
        return CHIN  # pale lips and chin
    col = mix(FACE_TOP, FACE, smooth(0.05, 0.40, s))
    col = mix(col, COAT, smooth(0.40, 0.15, s) * smooth(0.0, -0.025, h))  # the warm cheeks behind the jaw
    col = mix(col, mix(COAT_TOP, COAT, smooth(0.02, -0.02, h)), smooth(0.22, -0.05, s))  # into the coat, no edge
    if h < 0:
        col = mix(col, MUZZLE, smooth(0.55, 0.80, s))
    return col


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 3, 5, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        return head_colour(c, ss, rows, k, i, j)

    skin(m, rings, col, start=head_at(-0.20), end=head_at(1.0) + fr[-1][2] * 0.002, jitter=0.0010 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: big and black, high on the side of the head under the pale brow,
    # looking out with a forward share so they show head-on (the front panel
    # puts them well in from the cheeks).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.32 + v * 0.10)
        c0 = np.array([0.0, EYE_C[1], EYE_C[2]])
        c, n = surface_hit(HV, HT, c0 + u * side * 0.4, -u * side)  # seated from straight out, then turned
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.20 * max(0.0, x)  # round, a little pointed toward the nose
            ring.append((x * 0.0130, y * 0.0112 - 0.0008 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0007, sink=0.0010, depth=0.0018)
        # one closed shell: the skirt from under the face up to the lid, then the eye sunk inside it
        skin(m, [outer, lid], lambda c, i, j: LID if i <= 0 else EYE, start="flat", end=ball + o * 0.0028)
    return t, u, v


# Small round ears low at the back of the skull, opening forward and out
EAR_BASE = np.array([0.044, 0.248, -0.122])
EAR_TIP = np.array([0.060, 0.291, -0.116])


def ear(m, level, side):
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([1.0 * side, 0.0, -0.9]))  # the hollow opens forward and out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.40, 0.011, 0.006), (0.20, 0.023, 0.007), (0.62, 0.025, 0.007), (0.88, 0.018, 0.005)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c - face * th * 0.2, c - across * w + face * th * 0.45,
                               c - across * 0.6 * w - face * th, c + across * 0.6 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j == 1 and 0.05 < f < 0.9:
            return EAR_IN
        return EAR_RIM if j in (0, 2) and f > 0.3 else FACE_TOP

    skin(m, rings, col, start="flat", end=base + axis * L * 1.0)


# ------------------------------------------------------------------ legs
# From the side view: x, z, y, lateral half-width, front reach, back reach.
# The near legs; the far fore and far hind stand forward of them.


FORE = [
    (0.046, -0.050, 0.180, 0.030, 0.036, 0.036),  # inside the shoulder
    (0.048, -0.042, 0.108, 0.025, 0.031, 0.029),  # elbow, under the chest fur
    (0.046, -0.039, 0.058, 0.021, 0.022, 0.021),  # forearm
    (0.044, -0.039, 0.024, 0.019, 0.019, 0.019),  # wrist
    (0.044, -0.042, 0.010, 0.022, 0.032, 0.020),  # paw, the toes in front
    (0.044, -0.043, 0.0, 0.022, 0.034, 0.020),    # sole
]


HIND = [
    (0.048, 0.140, 0.185, 0.036, 0.052, 0.050),  # the haunch mass, inside the body's outline
    (0.060, 0.165, 0.118, 0.034, 0.044, 0.040),  # thigh, knee
    (0.068, 0.195, 0.062, 0.026, 0.029, 0.029),  # shank
    (0.070, 0.204, 0.028, 0.020, 0.020, 0.020),  # above the heel
    (0.070, 0.198, 0.011, 0.022, 0.040, 0.018),  # foot
    (0.070, 0.197, 0.0, 0.022, 0.041, 0.018),    # sole: heel at z 0.215, toes at 0.156
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (0, 1, 3, 4, 5)]
    stride, top = ((0.0, 1.0) if side < 0 else (-0.040, 0.15)) if fore else ((0.0, 1.0) if side < 0 else (-0.065, 0.17))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:
            # the nails: dark facets on the front of the toes
            return NAIL if c[2] < path[-1][2] - 0.7 * rows[-1][4] and c[1] < 0.008 else PAW
        return mix(PAW, body_colour(np.array([c[0], max(c[1], 0.13), c[2]])), smooth(0.05, 0.13, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.005, end="flat", jitter=0.0, seed=3 + side + (0 if fore else 4),
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head and ears about the back of the skull, the neck by a share
    growing toward the head."""
    pivot = np.array([0.0, 0.21, -0.08])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.08, -0.13, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Grazing: no neck bone, so the head pitches alone about a joint low in the
# chest (the raccoon's way), and the crouch does nothing on one-bone legs.
# With the joint at the back of the skull the nose stopped 7 cm up at 1.0
# and 6 cm at 1.3; from the chest 1.35 puts it on the grass (measured on the
# posed export).
FEED = {"feed_head": 1.35}


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/marmot.json "rig", plan "quadruped"),
# which rock_hyrax takes through `like`: one bone a leg, no neck or ear
# bones. The body joint sits at the hips, where `sit_up` tips the body onto
# the haunches. The tail bone carries nothing. Joints in metres at the
# traced size (build() applies SCALE), and the blend past each.
BONES = [
    ("body", None, (0.0, 0.110, 0.190), 0.0),
    ("head", "body", (0.0, 0.130, -0.110), 0.050),  # low in the chest, so the nose reaches the grass
    ("leg_fl", "body", (-0.046, 0.150, -0.048), 0.034),
    ("leg_fr", "body", (0.046, 0.150, -0.048), 0.034),
    ("leg_hl", "body", (-0.062, 0.140, 0.160), 0.040),
    ("leg_hr", "body", (0.062, 0.140, 0.160), 0.040),
    ("tail", "body", (0.0, 0.170, 0.245), 0.015),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "head", ear, (-1,)), ("ear_r", "head", ear, (1,))]
    marks += [("fore_l", "leg_fl", leg, (-1, True, rest)), ("fore_r", "leg_fr", leg, (1, True, rest)),
              ("hind_l", "leg_hl", leg, (-1, False, rest)), ("hind_r", "leg_hr", leg, (1, False, rest))]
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
