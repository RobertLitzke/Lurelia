"""Capybara, traced from refs/capybara_sheet.jpeg (the user's four-view sheet).

Built on the boar's code (boar.py): a round barrel on short legs, a short thick
neck, a big blunt head with a deep square muzzle, small round ears high on the
crown, no visible tail. The coat is coarse: the barrel's flank and belly points
are pushed alternately in and out (`SHAG`), kept small. Traced at 1.2 m nose to
rump, 0.72 m at the back.

The capybara's rig (library/creatures/capybara.json) has a neck, a head, two
ear bones and one bone a leg, and no tail bone.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "capybara"
TITLE = "Capybara"
GAME_CREATURE = "capybara"
REFS = {
    "side": dict(image="refs/capybara_sheet.jpeg", crop=(1460, 130, 2420, 790), nose_px=36, rump_px=918,
                 ground_px=645, nose_z=-0.74, length=1.2, bg="sat"),
    # widths only: the feet stick out of it
    "top": dict(image="refs/capybara_sheet.jpeg", crop=(200, 940, 1160, 1360), nose_px=49, rump_px=924, mid_px=214,
                nose_z=-0.74, length=1.2, bg="sat"),
}
# The voxel capybara is a long low barrel: 1.25 m nose to rump and 0.59 m at the back. The sheet's is
# leggier (0.72 m at the back on 1.2 m), so no one scale matches both: 0.93 splits the ratios
# (1.12 m long, 0.67 m at the back).
SCALE = 0.93
HEAD_FOCUS = (0.0, 0.68 * SCALE, -0.60 * SCALE)

ORGANIC = 1.0
SHAG = 0.010  # the coarse coat: flank and belly points in and out alternately

COAT = rgb(176, 118, 74)  # between the sheet's tan and the voxel's russet
COAT_TOP = rgb(192, 140, 92)
COAT_LOW = rgb(146, 96, 62)
BELLY = rgb(120, 86, 62)
FACE = rgb(182, 128, 82)
BROW = rgb(176, 126, 84)
CHEEK = rgb(188, 136, 88)
MUZZLE = rgb(136, 108, 88)     # the grey-brown front of the muzzle
NOSE = rgb(52, 42, 36)         # the nostrils and the dark nose's front
JAW = rgb(118, 88, 64)
EYE = rgb(20, 14, 10)
LEG = rgb(106, 86, 72)
FOOT = rgb(122, 100, 84)
CLAW = rgb(58, 46, 38)
EAR_IN = rgb(92, 62, 48)
EAR_OUT = rgb(150, 104, 70)
ACCENTS = [NOSE, EYE, CLAW]


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side columns between the legs, widths from the top panel
    (-0.40, 0.76, 0.38, 0.13, 0.45),    # inside the neck
    (-0.34, 0.76, 0.29, 0.185, 0.45),   # brisket
    (-0.26, 0.72, 0.25, 0.20, 0.50),    # over the fore legs
    (-0.16, 0.69, 0.235, 0.195, 0.55),
    (-0.05, 0.70, 0.235, 0.205, 0.60),  # ribs
    (0.06, 0.72, 0.23, 0.212, 0.62),
    (0.16, 0.72, 0.24, 0.215, 0.60),
    (0.25, 0.70, 0.27, 0.21, 0.55),     # haunch
    (0.32, 0.665, 0.31, 0.195, 0.55),
    (0.38, 0.62, 0.35, 0.165, 0.55),
    (0.43, 0.555, 0.385, 0.12, 0.55),
    (0.455, 0.50, 0.41, 0.07, 0.55),
]


def section(top, bot, w, keel, level, ring=0):
    """Half-profile, spine to belly: a broad flat back, a round barrel, a full belly."""
    d = top - bot
    if level == 0:
        pts = [(0, top), (0.40 * w, top - 0.02 * d), (0.82 * w, top - 0.14 * d), (w, top - 0.42 * d),
               (0.94 * w, top - 0.70 * d), (keel * w, top - 0.94 * d), (0, bot)]
        shag = SHAG * min(1.0, w / 0.15)
        for j in (3, 4, 5):
            s = 1 if (ring + j) % 2 else -1
            x, y = pts[j]
            pts[j] = (x + s * shag, y - (s * shag * 0.6 if j == 5 else 0.0))
        return pts
    return [(0, top), (0.70 * w, top - 0.08 * d), (w, top - 0.42 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    col = mix(COAT, COAT_TOP, smooth(0.60, 0.72, c[1]))
    col = mix(col, COAT_LOW, 0.8 * smooth(0.42, 0.32, c[1]))
    col = mix(col, BELLY, smooth(0.32, 0.25, c[1]))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 2, 4, 6, 8, 10, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level, i))])
             for i, (z, top, bot, w, k) in enumerate(rows)]
    skin(m, rings, body_colour, start=(0, 0.58, -0.44), end=(0, 0.455, 0.465),
         jitter=0.007 if level == 0 else 0.004, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head
    (-0.32, 0.75, 0.30, 0.16),
    (-0.39, 0.785, 0.36, 0.13),
    (-0.47, 0.775, 0.47, 0.11),
]


def neck_half(a, w, b):
    """A rounded crest, full sides, the throat; a little shag down the sides."""
    return [(0.0, a), (w * 0.55, a * 0.88), (w + SHAG, a * 0.15), (w * 0.88 - SHAG, -b * 0.45), (w * 0.45, -b * 0.88),
            (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2) if level == 0 else (0, 2))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        return mix(COAT_LOW, COAT, smooth(0.42, 0.62, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.64, -0.50), jitter=0.006 if level == 0 else 0.004, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.68, -0.46])
HEAD_NOSE = np.array([0.0, 0.632, -0.74])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, chin: a flat broad crown over a deep square face."""
    return [(0, a), (0.70 * w, 0.97 * a), (brow * w, 0.66 * a), (w, 0.05 * a), (0.98 * w, -0.45 * b),
            (jaw * w, -0.88 * b), (0, -b)]


# s along the head: half-width, above the axis, below it, brow, jaw; heights cast onto the side
# view's outline, widths from the top and front panels.
HEAD = [
    (-0.12, (0.122, 0.115, 0.18, 0.94, 0.82)),  # inside the neck
    (0.05, (0.125, 0.12, 0.21, 0.95, 0.82)),   # jowls under the ears
    (0.27, (0.12, 0.13, 0.145, 0.97, 0.86)),   # the eyes
    (0.46, (0.105, 0.125, 0.12, 0.97, 0.90)),
    (0.66, (0.088, 0.106, 0.117, 0.97, 0.92)),
    (0.83, (0.074, 0.082, 0.09, 0.98, 0.94)),
    (0.96, (0.058, 0.056, 0.05, 0.98, 0.95)),  # the blunt front of the muzzle
]


EYE_S = 0.275


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 1, 2, 4, 6)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        s = ss[max(i, 0)]
        side_j = min(j, k - 1 - j)  # 0 top, 3 eye line, 6 chin
        if i >= len(rows) - 1:
            # the muzzle's blunt front: grey, the nostrils dark up on either side
            return NOSE if side_j in (1, 2) else mix(MUZZLE, NOSE, 0.25)
        if s >= 0.80:
            return JAW if side_j >= 5 else MUZZLE
        if side_j >= 5:
            return JAW if s > 0.3 else mix(JAW, COAT_LOW, 0.5)
        if s >= 0.62 and side_j <= 2:
            return mix(MUZZLE, FACE, 0.5)  # the grey bridge runs back toward the eyes
        if side_j == 4:
            return CHEEK
        if side_j <= 1:
            return BROW
        return FACE

    skin(m, rings, col, start=head_at(-0.25), end=head_at(1.0) + fr[-1][0] * 0.004, jitter=0.003 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, high on the head, then turned a little forward (prey)
        c0 = head_at(EYE_S) + v * 0.066
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        look = unit(u * side * 0.8 - t * 0.3 + v * 0.08)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.019, y * 0.013 - 0.002 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.003, sink=0.002, depth=0.004)
        # one closed shell: the skirt from under the face up to the lid, then the eye sunk inside it
        skin(m, [outer, lid], lambda c, i, j: FACE * 0.6 if i <= 0 else EYE, start="flat", end=ball)


EAR_BASE = np.array([0.072, 0.775, -0.445])
EAR_TIP = np.array([0.105, 0.848, -0.425])  # front panel: tips at +-0.10, 0.85 up; side: over the back of the crown


def ear(m, level, side):
    """Small and round, high on the crown, the hollow forward and out."""
    sx = -side
    base = EAR_BASE * np.array([sx, 1, 1])
    tip = EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - base)
    face = unit(np.array([0.6 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.45, 0.016, 0.016), (0.15, 0.036, 0.022), (0.60, 0.040, 0.020), (0.92, 0.026, 0.012)]
    if level:
        rows = [rows[i] for i in (0, 1, 3)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j in (0, 1, 2) and 0.08 < f < 0.95 else EAR_OUT

    skin(m, rings, col, start="flat", end=base + axis * L * 1.04)
    return base


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.12, -0.25, 0.60, 0.06, 0.08, 0.08),     # top of the shoulder, inside the body
    (0.13, -0.25, 0.44, 0.07, 0.095, 0.095),  # shoulder mass
    (0.13, -0.245, 0.27, 0.062, 0.085, 0.08),  # elbow
    (0.13, -0.245, 0.14, 0.05, 0.062, 0.06),   # forearm
    (0.125, -0.25, 0.06, 0.045, 0.055, 0.05),  # wrist
    (0.125, -0.27, 0.025, 0.052, 0.075, 0.05),  # foot
    (0.125, -0.295, 0.0, 0.056, 0.075, 0.055),  # sole, the toes forward
]


HIND = [
    (0.12, 0.30, 0.60, 0.07, 0.10, 0.10),      # hip, inside the body
    (0.13, 0.30, 0.42, 0.072, 0.125, 0.115),    # haunch, thigh
    (0.135, 0.34, 0.25, 0.066, 0.085, 0.07),    # stifle, gaskin
    (0.13, 0.37, 0.13, 0.048, 0.045, 0.042),   # hock
    (0.125, 0.355, 0.055, 0.045, 0.045, 0.04),  # heel
    (0.125, 0.335, 0.022, 0.052, 0.07, 0.045),  # foot
    (0.125, 0.32, 0.0, 0.056, 0.075, 0.055),   # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level == 0:
        keep = range(len(rows))
    else:
        keep = (0, 1, 3, 5, 6)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far hind leg steps forward
    stride, top = ((0.0, 1.0) if side < 0 else (0.0, 1.4)) if fore else ((0.0, 1.0) if side < 0 else (-0.12, 1.0))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    zf = path[-1][2]

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.03:
            # the claws: the front of the foot
            return CLAW if c[2] < zf - 0.03 else FOOT
        if c[1] < 0.07:
            return FOOT
        return mix(LEG, body_colour(c), smooth(0.24, 0.38, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.66, -0.36])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.36, -0.48, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The capybara's rig (library/creatures/capybara.json): neck, head, two ear bones and one
# bone a leg, no tail. Joints in metres on the rest pose; blends in game metres.
BONES = [
    ("body", None, (0.0, 0.50, 0.0), 0.0),
    ("neck", "body", (0.0, 0.41, -0.29), 0.20),
    ("head", "neck", (0.0, 0.69, -0.46), 0.07),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.14, 0.50, -0.25), 0.10),
    ("leg_fr", "body", (0.14, 0.50, -0.25), 0.10),
    ("leg_hl", "body", (-0.14, 0.52, 0.30), 0.10),
    ("leg_hr", "body", (0.14, 0.52, 0.30), 0.10),
]

FEED = {"feed_head": -0.2}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    # "neck+head", never "body+neck" or "body+neck+head" (see the boar)
    m.tag = "neck+head"
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        m.tag = "ear_l" if side > 0 else "ear_r"  # side 1 puts the ear at -x, the left
        ear(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}"
        leg(m, level, side, False, rest)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * sc for b, _, j, _ in BONES if j is not None})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * sc, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
