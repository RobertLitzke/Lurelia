"""Brachiosaurus, traced from refs/brachiosaurus_sheet.jpeg (the user's four-view sheet).

Started from the stegosaurus (stegosaurus.py: body, tail, two-bone legs,
the eye) with a head built the triceratops's way. Traced from the side panel
at 21.2 m from the snout to the tail tip, which puts the top of the head at
13.9 m and the shoulders at 8.1 m: the size of the voxel brachiosaurus
(22.4 m long, 13.2 m tall; the sheet's animal is taller for its length, so
the length is split between the two). SCALE stays 1.

The sheet is 2720x1530; every panel is cut with `--bg sat`. The front panel
is at the side panel's scale (2.006 cm a pixel); the top panel at its own
(1.91 cm), and its lower edge is lost in the leg shadows, so its widths are
measured from the upper edge (`--edge top`, midline row 143).

The neck rises steeply and curves over into the head, so its slices are cut
square to a traced centre line (`NECK`: centre, depth across, half-width),
each slice's across direction from the line's own slope, not vertical ones.
The rig (library/creatures/brachiosaurus.json) has three neck bones and
three tail bones: neck and tail are each one skin tagged as a chain.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "brachiosaurus"
TITLE = "Brachiosaurus"
GAME_CREATURE = "brachiosaurus"
HEAD_FOCUS = (0.0, 12.9, -9.4)  # after SCALE
REFS = {
    "side": dict(image="refs/brachiosaurus_sheet.jpeg", crop=(1460, 50, 2580, 800), nose_px=34, rump_px=1091,
                 ground_px=724, nose_z=-10.6, length=21.2, bg="sat"),
    "top": dict(image="refs/brachiosaurus_sheet.jpeg", crop=(170, 1010, 1330, 1320), nose_px=24, rump_px=1134,
                mid_px=143, nose_z=-10.6, length=21.2, bg="sat"),
}
SCALE = 1.0
ORGANIC = 1.0


# From the sheet: a warm khaki hide with grey facets through it, greyer along
# the back, a paler buff underside and throat, pale nails.
HIDE = rgb(168, 142, 102)
HIDE_TOP = rgb(146, 132, 110)   # the grey of the back
MOTTLE = rgb(140, 128, 108)     # grey facets through the khaki
BELLY = rgb(190, 170, 130)
FACE = rgb(172, 146, 104)
JAW = rgb(188, 166, 126)
MOUTH = rgb(78, 58, 44)
NOSTRIL = rgb(70, 54, 42)
LEG = rgb(152, 128, 90)
CLAW = rgb(196, 182, 150)
LID = rgb(110, 88, 64)
EYE = rgb(18, 14, 12)
ACCENTS = [LID, EYE, MOUTH, NOSTRIL]


def mottle(col, c, k=0.55):
    """Grey facets scattered through the khaki, as the sheet paints them."""
    h = hash3(np.round(c * 1.3, 1) + 11.0)
    return mix(col, MOTTLE, k * smooth(0.25, 0.55, h))


def chain_skin(m, rings, colour, cuts, start, end, **kw):
    """One chain-tagged part built as several skins that share a ring at
    each cut, closed flat there. export.py gives each triangle of a chain
    tag the bone its centroid lies past, and organic merges make triangles
    that span two rows: across a joint plane they left corners shared by two
    bones with different weights, and the neck, tail and legs cracked open
    when they bent. A joint set just past a shared ring has no triangle
    across it. Same seed, so the shared rings slide and jitter alike."""
    edges = [0] + sorted(cuts) + [len(rings) - 1]
    for q in range(len(edges) - 1):
        a, b = edges[q], edges[q + 1]
        skin(m, rings[a:b + 1], lambda c, i, j, a=a: colour(c, i + a, j), start=start if q == 0 else "flat",
             end=end if q == len(edges) - 2 else "flat", **kw)


def cut_at(rows, values):
    """Indices of the rows whose first value is one of `values`."""
    return [k for k, r in enumerate(rows) if any(abs(r[0] - v) < 1e-6 for v in values)]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns between the legs, widths from the top and front views
    (-4.20, 8.05, 4.60, 1.20, 0.50),  # chest front, inside the neck
    (-3.70, 8.20, 3.80, 1.62, 0.45),
    (-3.00, 8.12, 3.45, 1.86, 0.45),  # over the shoulders
    (-2.20, 8.12, 3.30, 1.94, 0.50),
    (-1.30, 7.96, 3.06, 2.00, 0.55),
    (-0.40, 7.62, 2.86, 2.05, 0.58),
    (0.50, 7.16, 2.84, 2.00, 0.58),
    (1.30, 6.86, 2.96, 1.94, 0.55),   # the haunch
    (2.10, 6.56, 3.12, 1.80, 0.50),
    (2.80, 6.18, 3.18, 1.52, 0.50),
    (3.40, 5.86, 3.26, 1.18, 0.55),   # into the tail
]
FAR_BODY = (0, 2, 4, 6, 8, 10)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.05 * d), (0.93 * w, top - 0.24 * d), (w, top - 0.48 * d),
           (0.92 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    y = c[1] + 0.18 * max(0.0, c[2] - 2.5)  # the tail runs lower: its belly line too
    col = mix(BELLY, HIDE, smooth(3.6, 4.8, y))
    col = mix(col, HIDE_TOP, smooth(6.6, 7.8, y))
    return mottle(col, c)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 6.2, -4.45), end=(0, 4.6, 3.6), jitter=0.04 if level == 0 else 0.025,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip
    (3.00, 6.06, 3.20, 1.38),
    (4.00, 5.45, 3.40, 0.92),
    (5.00, 4.86, 3.24, 0.74),
    (6.00, 4.27, 2.97, 0.56),
    (7.00, 3.73, 2.76, 0.46),
    (8.00, 3.36, 2.66, 0.35),
    (9.00, 3.14, 2.65, 0.26),
    (10.00, 3.03, 2.72, 0.17),
]
TAIL_TIP = (0.0, 2.88, 10.62)
TAIL_CUTS = (5.00, 7.00)  # tail_2 and tail_3 sit just past these rings


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6, 7)]
    rings = []
    zs = np.array([r[0] for r in TAIL])
    slope = np.gradient(np.array([(r[1] + r[2]) / 2 for r in TAIL]), zs)
    for z, top, bot, w in rows:
        d = top - bot
        yc = (top + bot) / 2
        # each ring square to the tail's centre line, not upright: the joint
        # planes are square to the bones, and upright rings crossed them
        ang = math.atan(float(np.interp(z, zs, slope)))
        pts = [(0, top), (0.75 * w, top - 0.15 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.88 * d), (0, bot)]
        rings.append(np.array([(x, yc + (y - yc) * math.cos(ang), z - (y - yc) * math.sin(ang)) for x, y in full_ring(pts)]))
    chain_skin(m, rings, body_colour, cut_at(rows, TAIL_CUTS), "flat", TAIL_TIP,
               jitter=0.03 if level == 0 else 0.0, seed=5, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # centre (z, y), depth across (throat to crest) and half-width, square to the neck's centre line
    (-3.55, 6.75, 2.90, 1.12),   # inside the chest
    (-4.19, 7.13, 2.58, 0.98),
    (-4.94, 7.66, 2.26, 0.88),
    (-5.54, 8.47, 2.00, 0.80),
    (-6.03, 9.28, 1.74, 0.75),
    (-6.46, 10.22, 1.56, 0.71),
    (-6.83, 11.04, 1.44, 0.68),
    (-7.26, 11.73, 1.42, 0.66),
    (-7.65, 12.24, 1.38, 0.64),
    (-8.11, 12.59, 1.40, 0.62),
    (-8.62, 12.80, 1.26, 0.55),  # on into the back of the head
]
FAR_NECK = (0, 2, 3, 5, 6, 8, 10)
NECK_CUTS = (-5.54, -6.83)  # neck_2 and neck_3 sit just past these slices
NECK_END = np.array([0.0, 12.86, -9.00])


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck_frames(rows):
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    return path, path_frames(path)


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    path, fr = neck_frames(rows)
    # a cut slice lies square to the bone that starts just past it, so the
    # bone's joint plane runs along it and no corner of it lies past the plane
    J = {n: np.array(j) for n, _, j, _ in BONES}
    for k, bone, nxt in zip(cut_at(rows, NECK_CUTS), ("neck_2", "neck_3"), ("neck_3", "head")):
        t = unit(J[nxt] - J[bone])
        u = unit(X - t * (X @ t))
        v = np.cross(t, u)
        if v @ UP < 0:
            v, u = -v, -u
        fr[k] = (t, u, v)
    rings = []
    for p, (t, u, v), (z, y, d, w) in zip(path, fr, rows):
        rings.append(place(p, u, v, full_ring(neck_half(d / 2, w, d / 2))))
    across = {round(float(p[2]), 3): (p, v) for p, (_, _, v) in zip(path, fr)}
    ps = np.array([p for p, _ in across.values()])
    vs = np.array([v for _, v in across.values()])

    def col(c, *_):
        k = int(np.argmin(np.linalg.norm(ps - c, axis=1)))
        f = float((c - ps[k]) @ vs[k])  # metres toward the crest from the centre line
        col = mix(BELLY, HIDE, smooth(-0.55, -0.10, f))
        col = mix(col, HIDE_TOP, smooth(0.35, 0.75, f) * smooth(6.0, 8.0, c[1]) * 0.7)
        return mottle(col, c)

    chain_skin(m, rings, col, cut_at(rows, NECK_CUTS), "flat", NECK_END, jitter=0.03 if level == 0 else 0.0, seed=1,
               organic=ORGANIC)


HEAD_BACK = np.array([0.0, 12.95, -8.55])
HEAD_NOSE = np.array([0.0, 12.55, -10.64])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.48 * w, 0.90 * a), (brow * w, 0.62 * a), (w, 0.18 * a), (0.99 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.72 * jaw * w, -0.90 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A short deep skull with the
    # high arch over the nostrils above the eyes, a blunt snout and a long smiling mouth
    (-0.05, (0.50, 0.58, 0.80, 0.90, 0.90)),  # inside the neck's end
    (0.15, (0.66, 0.76, 0.82, 0.92, 0.95)),
    (0.35, (0.68, 1.00, 0.66, 0.90, 0.95)),   # the eyes
    (0.52, (0.63, 1.16, 0.55, 0.80, 0.92)),   # the top of the arch
    (0.68, (0.56, 1.02, 0.52, 0.80, 0.90)),
    (0.80, (0.50, 0.50, 0.52, 0.90, 0.90)),   # the snout below the arch
    (0.92, (0.44, 0.34, 0.42, 0.92, 0.88)),
    (1.00, (0.30, 0.10, 0.20, 0.92, 0.85)),   # the blunt front
]
FAR_HEAD = (0, 1, 3, 5, 7)
EYE_S = 0.40


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= 0.92 and p == 3:
            return NOSTRIL
        if p == 5 and s >= 0.45:
            return mix(JAW, MOUTH, 0.65)  # the mouth line back to under the eye
        if p >= 5:
            return JAW
        if p >= 4 and s >= 0.68:
            return JAW
        return mix(FACE, HIDE_TOP, 0.35 * smooth(0.25, 0.0, s)) if p <= 1 else FACE

    skin(m, rings, col, start=head_at(-0.12) + np.array([0, 0.05, 0.0]), end=head_at(1.03),
         jitter=0.02 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under the arch, seated by a ray straight in from the
    # side, then turned a little forward (prey: less than a predator's).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = 1.05
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.40 + v * 0.10)
        c0 = head_at(EYE_S) + v * (0.42 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 3.0, -u * side)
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
            ring.append((x * 0.15, y * 0.10 - 0.02 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.012, sink=0.01, depth=0.02)
        skin(m, [outer, lid], lambda c_, i, j: LID if i <= 0 else EYE, start="flat", end=ball + o * 0.01)
    return t, u, v


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs, as
# painted; the far ones step forward (leg()). Fore legs longer than hind:
# the shoulders stand 1.5 m above the hips.


FORE = [
    (0.95, -2.95, 6.40, 0.70, 0.78, 0.82),  # inside the shoulder
    (1.30, -3.00, 5.20, 0.68, 0.90, 0.86),  # shoulder mass
    (1.60, -3.06, 3.80, 0.74, 0.80, 0.75),  # upper arm
    (1.66, -3.12, 2.70, 0.71, 0.70, 0.68),  # elbow
    (1.64, -3.30, 1.60, 0.60, 0.62, 0.60),  # forearm
    (1.66, -3.45, 0.75, 0.66, 0.64, 0.60),  # wrist
    (1.68, -3.56, 0.30, 0.80, 0.76, 0.64),  # foot
    (1.68, -3.58, 0.0, 0.74, 0.74, 0.62),   # sole
]
FAR_FORE = (0, 1, 3, 4, 6, 7)


HIND = [
    (0.95, 1.60, 5.70, 0.80, 1.10, 1.00),  # inside the hip
    (1.25, 1.70, 4.60, 0.75, 1.15, 1.00),  # haunch mass
    (1.55, 1.85, 3.50, 0.80, 0.95, 0.85),  # thigh
    (1.58, 1.95, 2.65, 0.72, 0.78, 0.75),  # knee
    (1.58, 2.30, 1.60, 0.60, 0.60, 0.58),  # shin
    (1.58, 2.55, 0.85, 0.58, 0.58, 0.56),  # ankle
    (1.58, 2.48, 0.32, 0.72, 0.82, 0.64),  # foot
    (1.58, 2.44, 0.0, 0.66, 0.80, 0.60),   # sole
]
FAR_HIND = (0, 1, 3, 4, 6, 7)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # side -1 is the near side in the side view; the far legs stand ahead, as painted
    stride, top = ((0.0, 6.0) if side < 0 else (-0.60, 6.0)) if fore else ((0.0, 5.5) if side < 0 else (-1.10, 5.5))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * (k + 0.5) / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:  # the sole flat on the ground
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:  # the toes, pale nails painted at the front
            return CLAW if c[2] < path[-1][2] - 0.45 and c[1] < 0.35 else mix(LEG, CLAW, 0.15)
        return mottle(mix(LEG, body_colour(np.array([c[0], max(c[1], 4.0), c[2]])), smooth(3.0, 5.5, c[1])), c, 0.4)

    knee = [k for k, r in enumerate(rows) if abs(r[2] - (2.70 if fore else 2.65)) < 1e-6]  # the low bone starts just below
    chain_skin(m, rings, col, knee, path[0] + UP * 0.2, "flat", jitter=0.03 if level == 0 else 0.0, seed=3 + side,
               organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 7.0, -4.0])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(7.0, 12.8, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The graze motor drops each of the three neck bones 1.3/3 rad, 1.3 in all,
# and the head feed_head more. From a neck this steep that bends it into an
# arch reaching forward, the head out past the chest at about 6.5 m: browsing
# a tree's lower crown, not the grass. feed_head -0.9 lifts the head back to
# about 30 degrees nose down (the nose at 6.4 m, 9 m ahead of the fore feet);
# at the default 0.55 the snout tucked back toward the chest, and moving the
# neck_1 joint up the neck raised the head only 0.3-0.5 m (searched by script).
FEED = {"feed_head": -0.9}
CARRY = ["neck_1", "head"]

BONES = [
    ("body", None, (0.0, 6.40, -0.50), 0.0),
    ("neck_1", "body", (0.0, 7.13, -4.19), 1.2),
    ("neck_2", "neck_1", (0.0, 8.57, -5.61), 1.2),
    ("neck_3", "neck_2", (0.0, 11.15, -6.89), 1.2),
    ("head", "neck_3", (0.0, 12.72, -8.30), 0.4),
    ("tail_1", "body", (0.0, 5.00, 2.70), 0.9),
    ("tail_2", "tail_1", (0.0, 4.01, 5.09), 0.8),
    ("tail_3", "tail_2", (0.0, 3.22, 7.10), 0.7),
    ("leg_fl", "body", (-1.62, 6.00, -3.00), 0.7),
    ("leg_fl_low", "leg_fl", (-1.66, 2.48, -3.16), 0.45),
    ("leg_fr", "body", (1.62, 6.00, -3.00), 0.7),
    ("leg_fr_low", "leg_fr", (1.66, 2.48, -3.16), 0.45),
    ("leg_hl", "body", (-1.50, 5.40, 1.70), 0.7),
    ("leg_hl_low", "leg_hl", (-1.58, 2.45, 2.00), 0.45),
    ("leg_hr", "body", (1.50, 5.40, 1.70), 0.7),
    ("leg_hr_low", "leg_hr", (1.58, 2.45, 2.00), 0.45),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail_1+tail_2+tail_3", tail, ()),
             ("neck", "neck_1+neck_2+neck_3", neck, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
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
