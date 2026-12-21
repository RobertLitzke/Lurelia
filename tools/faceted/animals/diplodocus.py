"""Diplodocus, traced from refs/diplodocus_sheet.jpeg (the user's four-view sheet, 2720x1530).

Started from the stegosaurus (stegosaurus.py): its body, head and two-bone
leg code, with the crocodile's scattered olive facets. The sheet paints a
deep-bodied sauropod with the neck raised about 45 degrees and curving level
into the head, the back falling from the shoulders to the hips, and a long
tapering tail. Traced at 17.0 m from the nose to the tail tip (horizontally),
then `SCALE` 0.91 so the back over the hips is the voxel diplodocus's 4.5 m.

The voxel one holds its neck level and is 25.7 m long; the sheet's raised
neck and shorter tail can't match that length at any scale that keeps the
body's height, so the body's height wins (15.5 m long in game, the head's
crown at 7.5 m).

The game's rig (library/creatures/diplodocus.json) has a body, three neck
bones, a head, four tail bones and two-bone legs. The neck is one skin along
a path through the side view's centres, its rings square to the path (a neck
this steep makes tall thin rings from vertical slices), tagged
`neck_1+neck_2+neck_3+head` so its last stretch inside the head rides the
head. The tail is one skin tagged `tail_1+tail_2+tail_3+tail_4`.

Every panel is cut with `--bg sat`. The front panel is at the side panel's
scale (1.22 cm a pixel).

Budget: the voxel diplodocus's near bake, 874 triangles.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "diplodocus"
TITLE = "Diplodocus"
GAME_CREATURE = "diplodocus"
REFS = {
    "side": dict(image="refs/diplodocus_sheet.jpeg", crop=(1200, 60, 2680, 790), nose_px=40, rump_px=1432,
                 ground_px=712, nose_z=-7.45, length=17.0, bg="sat"),
    "top": dict(image="refs/diplodocus_sheet.jpeg", crop=(80, 1010, 1490, 1300), nose_px=26, rump_px=1385,
                mid_px=142, nose_z=-7.45, length=17.0, bg="sat", build=dict(rest=True)),
}
SCALE = 0.91
HEAD_FOCUS = (0.0, 7.6 * SCALE, -6.6 * SCALE)
ORGANIC = 1.0


# From the side panel: an ochre-tan hide with scattered olive facets, greyer
# olive bands down the tail, a buff underside (the painting shades it dark).
HIDE = rgb(166, 145, 104)
HIDE_TOP = rgb(152, 136, 100)
OLIVE = rgb(138, 136, 100)
BAND = rgb(124, 118, 92)
BELLY = rgb(196, 180, 140)
FACE = rgb(170, 150, 108)
JAW = rgb(188, 170, 128)
MOUTH = rgb(96, 76, 56)
LEG = rgb(148, 128, 92)
NAIL = rgb(92, 80, 62)
SPINE = rgb(122, 104, 78)
EYE = rgb(18, 16, 14)
ACCENTS = [EYE, NAIL, SPINE]
OLIVE_SHARE = 0.30


def hide(c, base):
    """The hide with the sheet's olive facets scattered through it."""
    h = hash3(np.asarray(c) * 3.1 + 4.0)
    return mix(base, OLIVE, 0.7) if h > 1 - 2 * OLIVE_SHARE else base


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side columns between the legs, widths from the top view
    (-2.30, 5.05, 3.30, 0.72, 0.50),  # inside the neck's root
    (-2.00, 5.24, 2.55, 1.05, 0.45),  # chest front
    (-1.55, 5.26, 2.12, 1.32, 0.50),  # over the shoulders
    (-0.95, 5.26, 1.97, 1.36, 0.55),
    (-0.20, 5.30, 1.93, 1.36, 0.60),
    (0.50, 5.16, 1.94, 1.42, 0.60),
    (1.10, 5.00, 2.00, 1.30, 0.55),
    (1.65, 4.86, 2.12, 1.40, 0.50),   # the haunch
    (2.20, 4.66, 2.30, 1.20, 0.50),
    (2.70, 4.42, 2.48, 0.80, 0.50),   # into the tail
]
FAR_BODY = (0, 1, 2, 4, 5, 7, 9)


def section(top, bot, w, keel):
    d = top - bot
    return [(0, top), (0.90 * w, top - 0.20 * d), (w, top - 0.50 * d), (keel * w, top - 0.90 * d), (0, bot)]


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, HIDE, smooth(2.4, 3.1, y - 0.12 * max(0.0, c[2] - 2.5)))
    col = mix(col, HIDE_TOP, smooth(4.6, 5.2, y))
    return hide(c, col)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 4.20, -2.45), end=(0, 3.50, 2.85), jitter=0.02 if level == 0 else 0.01,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip
    (2.50, 4.55, 2.50, 0.90),
    (3.20, 4.30, 2.60, 0.66),
    (4.00, 3.90, 2.60, 0.56),
    (4.90, 3.58, 2.58, 0.45),
    (5.90, 3.38, 2.70, 0.32),
    (6.90, 3.35, 2.88, 0.23),
    (7.90, 3.30, 2.98, 0.16),
    (8.80, 3.05, 2.82, 0.10),
]
TAIL_TIP = (0.0, 2.62, 9.55)
FAR_TAIL = (0, 1, 2, 3, 4, 5, 6, 7)  # every ring, as the neck


def tail_colour(c, *_):
    col = body_colour(c)
    # greyer olive bands across the tail, as the sheet paints it
    band = math.sin((c[2] - 3.4) * 2 * math.pi / 1.5)
    if c[2] > 3.6 and band > 0.35 and c[1] > 2.75:
        col = mix(col, BAND, 0.75)
    return col


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.85 * w, top - 0.22 * d), (0.80 * w, top - 0.75 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, tail_colour, start="flat", end=TAIL_TIP, jitter=0.015 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical side columns, cut square to the neck's slope
    (-1.70, 5.00, 3.70, 0.80),  # inside the chest
    (-2.30, 5.42, 3.68, 0.72),
    (-3.00, 5.82, 4.06, 0.57),
    (-3.70, 6.40, 4.66, 0.50),
    (-4.40, 7.09, 5.48, 0.42),
    (-5.10, 7.70, 6.45, 0.37),
    (-5.95, 8.02, 7.30, 0.31),  # into the head, past its joint
]
FAR_NECK = (0, 1, 2, 3, 4, 5, 6)  # every ring: fewer let a far triangle span a whole neck bone


def neck_path(rows):
    """The neck's centre line and each ring's depth square to it."""
    C = [np.array([0.0, (t + b) / 2, z]) for z, t, b, _ in rows]
    out = []
    for i, (z, t, b, w) in enumerate(rows):
        a, c = C[max(i - 1, 0)], C[min(i + 1, len(C) - 1)]
        slope = math.atan2(c[1] - a[1], abs(c[2] - a[2]))
        out.append((C[i], (t - b) * math.cos(slope) / 2, w))
    return out


def neck_half(a, w):
    return [(0.0, a), (w, a * 0.35), (w * 0.85, -a * 0.50), (0.0, -a)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    P = neck_path(rows)
    fr = path_frames([p for p, _, _ in P])
    rings = [place(p, u, v, full_ring(neck_half(a, w))) for (p, a, w), (_, u, v) in zip(P, fr)]

    def col(c, *_):
        # pale under the throat, the hide above
        p = np.array([0.0, c[1], c[2]])
        q = min(P, key=lambda r: np.linalg.norm(r[0] - p))
        under = float((c - q[0]) @ np.array([0.0, 0.7, -0.7]))
        return hide(c, mix(BELLY, HIDE, smooth(-0.45, -0.05, under)))

    skin(m, rings, col, start="flat", end=HEAD_BACK + np.array([0.0, 0.0, -0.20]),
         jitter=0.015 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 7.65, -5.80])
HEAD_NOSE = np.array([0.0, 7.40, -7.45])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, brow corner, eye line, jaw, chin."""
    return [(0, a), (brow * w, 0.72 * a), (w, 0.0), (jaw * w, -0.62 * b), (0, -b)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A tall crown over the eyes, a
    # long snout and a shallow jaw
    (0.00, (0.32, 0.48, 0.40, 0.80, 0.90)),  # inside the neck's end
    (0.15, (0.36, 0.57, 0.42, 0.80, 0.92)),
    (0.45, (0.41, 0.64, 0.32, 0.78, 0.90)),  # the eyes
    (0.68, (0.33, 0.55, 0.25, 0.80, 0.88)),
    (0.86, (0.27, 0.33, 0.26, 0.82, 0.85)),
    (0.98, (0.17, 0.15, 0.16, 0.80, 0.75)),  # the snout's front
]
FAR_HEAD = (0, 2, 3, 5)
EYE_S = 0.50


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = min(j, 8 - j) if j else 0
        if p >= 3:
            return mix(JAW, MOUTH, 0.35) if p == 3 and s >= 0.45 else JAW
        return FACE if p >= 1 else mix(FACE, HIDE_TOP, 0.4)

    skin(m, rings, col, start=head_at(-0.08) + np.array([0, 0.02, 0.0]), end=head_at(1.0),
         jitter=0.010 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: a dark faceted almond on the side of the crown, looking out and a
    # little forward, seated by a ray straight in from the side
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = dict(HEAD)[0.45][1]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        c0 = head_at(EYE_S) + v * (0.62 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 3.0, -u * side)
        look = unit(u * side * 0.85 - t * 0.35)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            ring.append(c + tt * x * 0.090 + vv * y * 0.060 + o * 0.012)
        skin(m, [np.array(ring)], lambda *_: EYE, start=c - o * 0.04, end=c + o * 0.030)
    return t, u, v


# ------------------------------------------------------------------ spines

# z of each of the small spines along the crest, as the side panel paints them
SPINES = [-5.55, -5.15, -4.75, -0.85, -0.45, -0.05, 0.35, 1.55, 1.95, 2.35, 2.75, 3.15]


def crest(z):
    """The top of the neck, back and tail at z, for seating the spines."""
    pts = [(r[0], r[1]) for r in NECK[1:]] + [(r[0], r[1]) for r in BODY[1:]] + [(r[0], r[1]) for r in TAIL[1:]]
    pts.sort()
    return float(np.interp(z, [p[0] for p in pts], [p[1] for p in pts]))


def spine(m, z, level):
    h = 0.20 if z < -2 else (0.16 if z < 1 else 0.14)
    base = np.array([0.0, crest(z) - 0.06, z])
    tip = base + np.array([0.0, h + 0.06, 0.08])
    r = 0.09
    ring = np.array([base + np.array([r * math.sin(a), 0.0, -r * math.cos(a)]) for a in
                     (2 * math.pi * k / 3 for k in range(3))])
    skin(m, [ring], lambda *_: SPINE, start=base - np.array([0, 0.05, 0]), end=tip)


def spine_bone(z):
    if z <= -4.2:
        return "neck_3"
    if z >= 4.4:
        return "tail_2"
    if z >= 2.70:
        return "tail_1"
    return "body"


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: columns, as an
# elephant's. The near legs as painted; the far ones step the other way.

FORE = [
    (0.70, -1.15, 3.70, 0.40, 0.45, 0.45),  # inside the shoulder
    (0.95, -1.15, 2.85, 0.44, 0.46, 0.42),  # the shoulder mass
    (1.02, -1.12, 1.75, 0.42, 0.38, 0.38),  # elbow
    (1.06, -1.12, 0.40, 0.39, 0.35, 0.33),  # ankle
    (1.10, -1.16, 0.0, 0.46, 0.42, 0.32),   # the foot's flare
]
HIND = [
    (0.72, 1.62, 3.80, 0.45, 0.55, 0.55),   # inside the hip
    (0.98, 1.62, 2.90, 0.50, 0.56, 0.50),   # the haunch
    (1.05, 1.66, 1.75, 0.45, 0.45, 0.42),   # knee
    (1.08, 1.66, 0.40, 0.41, 0.38, 0.35),   # ankle
    (1.12, 1.62, 0.0, 0.48, 0.46, 0.36),    # the foot's flare
]
STRIDE = {"fore": (-0.42, 0.45), "hind": (0.72, -0.52)}  # near, far: as the side panel stands them


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    near, far = STRIDE["fore" if fore else "hind"]
    stride = 0.0 if rest else (near if side < 0 else far)
    top = 3.6
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + (0.0 if sides == 5 else math.pi / 4)
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:  # the sole flat on the ground
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.35 and c[2] < path[-1][2] - 0.15:
            return NAIL  # the toenails, dark at the front of the foot
        return hide(c, mix(LEG, body_colour(np.array([c[0], max(c[1], 3.0), c[2]])), smooth(2.6, 3.4, c[1])))

    skin(m, rings, col, start=path[0] + UP * 0.10, end="flat", jitter=0.015 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 4.4, -2.0])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-2.0, -5.8, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) turns each of the three neck bones 1.3/3 rad down
# and the head feed_head more; set by search (see the report).
FEED = {"feed_head": 0.20, "feed_crouch": 0.03}
# carry() works on bones named `neck`; this rig's neck root is neck_1
CARRY = ["neck_1", "head"]

BONES = [
    ("body", None, (0.0, 3.60, 0.20), 0.0),
    ("neck_1", "body", (0.0, 4.10, -1.80), 0.60),
    ("neck_2", "neck_1", (0.0, 4.55, -2.45), 0.60),
    ("neck_3", "neck_2", (0.0, 5.00, -3.10), 0.80),
    ("head", "neck_3", (0.0, 7.62, -5.80), 0.25),
    ("tail_1", "body", (0.0, 3.55, 2.70), 0.50),
    ("tail_2", "tail_1", (0.0, 3.15, 4.40), 0.50),
    ("tail_3", "tail_2", (0.0, 3.03, 6.00), 0.50),
    ("tail_4", "tail_3", (0.0, 3.12, 7.60), 0.40),
    ("leg_fl", "body", (-0.95, 3.30, -1.15), 0.40),
    ("leg_fl_low", "leg_fl", (-1.03, 1.75, -1.12), 0.40),
    ("leg_fr", "body", (0.95, 3.30, -1.15), 0.40),
    ("leg_fr_low", "leg_fr", (1.03, 1.75, -1.12), 0.40),
    ("leg_hl", "body", (-0.98, 3.40, 1.62), 0.45),
    ("leg_hl_low", "leg_hl", (-1.05, 1.75, 1.66), 0.40),
    ("leg_hr", "body", (0.98, 3.40, 1.62), 0.45),
    ("leg_hr_low", "leg_hr", (1.05, 1.75, 1.66), 0.40),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail_1+tail_2+tail_3+tail_4", tail, ()),
             ("neck", "neck_1+neck_2+neck_3+head", neck, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    a = m.nv
    for z in (SPINES if level == 0 else SPINES[::2]):
        m.tag = spine_bone(z) + ":rigid"
        spine(m, z, level)
    RANGES["spines"] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
