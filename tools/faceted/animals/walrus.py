"""Walrus, traced from refs/walrus_sheet.jpg (the user's four-view sheet).

Started from the coyote (coyote.py): the same body rings, head rows and leg
tables, the tables traced from the side and top panels at 3.15 m from the nose
to the back of the rump, the voxel walrus's own length. A pinniped instead of
a canid: one great body from the crown of the neck to the rump, banded by skin
folds behind the head; a broad blunt muzzle with long tusks; fore flippers
that stand the chest up and lie on the ground pointing out and forward; hind
flippers turned forward under the rump, as a walrus holds them on land.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "walrus"
TITLE = "Walrus"
GAME_CREATURE = "walrus"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.30, -1.25)  # where views.py and compare.py aim their head shots (after SCALE)
# Traced at a big Pacific walrus's size, 3.15 m nose to the back of the rump
# and 1.65 m at the crown propped up, which is the voxel walrus's size too.
SCALE = 1.0
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/walrus_sheet.jpg", crop=(1005, 30, 1995, 555), nose_px=80, rump_px=885,
                 ground_px=492, nose_z=-1.55, length=3.15, floor_cut=452, bg="rows"),
    "top": dict(image="refs/walrus_sheet.jpg", crop=(20, 575, 995, 1115), nose_px=116, rump_px=855,
                mid_px=262, nose_z=-1.55, length=3.15, bg="rows"),
}


HIDE = rgb(178, 116, 84)       # cinnamon hide
HIDE_TOP = rgb(190, 130, 96)   # the back, a little lighter where the light falls
FOLD = rgb(138, 88, 64)        # the creases between the neck folds
BELLY = rgb(150, 98, 74)
MUZZLE = rgb(170, 122, 100)    # the whisker pad, greyer
NOSE = rgb(80, 64, 58)
FLIPPER = rgb(126, 86, 70)
SOLE = rgb(104, 72, 60)
TUSK_BASE = rgb(212, 196, 158)
TUSK = rgb(230, 218, 186)
TUSK_TIP = rgb(242, 234, 210)
LID = rgb(48, 36, 32)
EYE = rgb(14, 12, 11)


# ------------------------------------------------------------------ body
# One mass from the throat under the chin to the rump: the crown of the neck
# behind the head, the chest the fore flippers prop up, the long back falling
# to the rump. Rings (z, top, bottom, half-width, keel, fold): top and bottom
# from the side view's columns, half-widths from the top view. fold < 1 is a
# crease between two of the skin folds that band the neck.


BODY = [
    (-1.18, 1.50, 0.92, 0.25, 0.60, 1.0),  # the throat under the chin
    (-1.10, 1.60, 0.72, 0.31, 0.60, 1.0),
    (-1.02, 1.645, 0.57, 0.36, 0.62, 1.0),
    (-0.93, 1.655, 0.42, 0.41, 0.62, 1.0),  # crown of the neck
    (-0.86, 1.645, 0.28, 0.46, 0.64, 0.97),
    (-0.78, 1.625, 0.13, 0.51, 0.66, 1.0),
    (-0.70, 1.585, 0.06, 0.54, 0.70, 0.97),
    (-0.62, 1.54, 0.04, 0.56, 0.72, 1.0),
    (-0.54, 1.495, 0.035, 0.575, 0.74, 0.97),
    (-0.46, 1.45, 0.03, 0.60, 0.75, 1.0),
    (-0.38, 1.405, 0.03, 0.595, 0.75, 0.975),
    (-0.28, 1.36, 0.03, 0.615, 0.76, 1.0),
    (-0.10, 1.27, 0.03, 0.61, 0.78, 1.0),
    (0.12, 1.16, 0.03, 0.60, 0.78, 1.0),
    (0.36, 1.085, 0.03, 0.585, 0.78, 1.0),
    (0.62, 0.985, 0.035, 0.535, 0.77, 1.0),
    (0.86, 0.93, 0.04, 0.45, 0.74, 1.0),
    (1.03, 0.86, 0.05, 0.39, 0.72, 1.0),
    (1.18, 0.78, 0.05, 0.33, 0.70, 1.0),
    (1.31, 0.67, 0.06, 0.27, 0.68, 1.0),
    (1.42, 0.535, 0.08, 0.20, 0.66, 1.0),
    (1.51, 0.39, 0.12, 0.12, 0.60, 1.0),
]
BODY_END = (0.0, 0.25, 1.575)
CREASES = [z for z, *_, f in BODY if f < 1]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a rounded back, the sides widest low down
    where the weight settles, a broad flat belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.62 * w, top - 0.06 * d), (0.94 * w, top - 0.30 * d), (w, top - 0.62 * d),
                (0.92 * w, top - 0.86 * d), (keel * w, top - 0.97 * d), (0, bot)]
    return [(0, top), (0.75 * w, top - 0.10 * d), (w, top - 0.55 * d), (0.92 * w, top - 0.85 * d),
            (keel * w, top - 0.98 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    top = np.interp(z, [r[0] for r in BODY], [r[1] for r in BODY])
    f = y / max(top, 0.2)
    col = mix(BELLY, HIDE, smooth(0.10, 0.30, f))
    col = mix(col, HIDE_TOP, smooth(0.70, 0.95, f))
    crease = max((smooth(0.06, 0.0, abs(z - cz)) for cz in CREASES), default=0.0)
    return mix(col, FOLD, 0.40 * crease * smooth(0.15, 0.35, f))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11, 13, 14, 15, 17, 19, 21)]
    rings = []
    for z, top, bot, w, k, fold in rows:
        half = section(top, bot, w, k, level)
        if fold < 1:  # a crease: the ring drawn in toward the middle of the neck
            cy = (top + bot) / 2
            half = [(x * fold, cy + (y - cy) * fold) if 0 < q < len(half) - 1 else (x, y)
                    for q, (x, y) in enumerate(half)]
            half[0] = (0, cy + (top - cy) * fold)
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    skin(m, rings, body_colour, start=(0, 1.22, -1.21), end=BODY_END, jitter=0.006 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ head
# The head's axis runs level from the back of the skull, buried in the crown
# of the neck, to the front of the muzzle. Rows along it: half-width, height
# above the axis, below it, brow, jaw. A round skull with the eyes high on its
# sides, then the broad whisker pad, square in front.


HEAD_BACK = np.array([0.0, 1.28, -0.85])


HEAD_NOSE = np.array([0.0, 1.27, -1.555])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.70 * w, 0.96 * a), (brow * w, 0.72 * a), (w, 0.20 * a), (0.98 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.80 * jaw * w, -0.90 * b), (0.36 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # in metres, from the side view's columns, the top and front views' half-widths
    (0.04, (0.27, 0.26, 0.26, 0.94, 0.98)),
    (0.25, (0.305, 0.325, 0.26, 0.96, 0.97)),
    (0.45, (0.29, 0.30, 0.225, 1.02, 0.94)),   # the eyes
    (0.57, (0.265, 0.275, 0.21, 0.98, 0.94)),
    (0.71, (0.255, 0.22, 0.195, 0.96, 0.98)),  # the whisker pad, full
    (0.86, (0.235, 0.15, 0.17, 0.94, 0.96)),
    (0.93, (0.20, 0.10, 0.15, 0.92, 0.94)),
    (0.98, (0.13, 0.06, 0.10, 0.90, 0.92)),
]


EYE_S = 0.45


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 5, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs under the pad along it

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        s = ss[min(max(i, 0), len(ss) - 1)]
        if i >= len(rows) - 1:
            return mix(MUZZLE, NOSE, 0.35)  # the front of the pad
        pad = smooth(0.58, 0.70, s)
        base = mix(HIDE, HIDE_TOP, 0.5) if side_j <= 1 else HIDE
        base = mix(base, MUZZLE, pad * (1.0 if side_j >= 2 else 0.5))
        if s >= 0.6 and side_j in (lip, lip + 1) and j < half + 3:
            return mix(base, FOLD, 0.7)  # the mouth line under the pad
        return base

    skin(m, rings, col, start=head_at(-0.08), end=head_at(1.0) + fr[-1][2] * 0.02, jitter=0.004 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: small, high on the sides of the skull, looking out and a little up;
    # a dark lid around a black domed eye, cast onto the head as on the coyote.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.9 - t * 0.25 + v * 0.2)
        c0 = head_at(EYE_S) + v * (0.55 * a)
        c, n = surface_hit(HV, HT, c0 + look * 0.6, -look)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.024, y * 0.015 - 0.004 * max(0.0, x)))

        def on_face(x, y, lift):
            q = c + tt * x + vv * y
            hit, _ = surface_hit(HV, HT, q + o * 0.2, -o)
            return (q if hit is None else hit) + o * lift

        outer = np.array([on_face(x, y, -0.001) for x, y in ring])
        rim = np.array([on_face(x * 0.86, y * 0.82, 0.003) for x, y in ring])
        iris = np.array([on_face(x * 0.76, y * 0.70, 0.002) for x, y in ring])
        skin(m, [outer, rim, iris], lambda *_: LID)
        skin(m, [iris], lambda *_: EYE, end=c + o * 0.007)

    # Nostrils: two slits high on the front of the whisker pad.
    tn, un, vn = path_frames([head_at(0.93), head_at(0.99)])[0]
    for side in (-1, 1):
        o = unit(un * side * 0.25 + tn * 0.8 + vn * 0.45)
        c, _ = surface_hit(HV, HT, head_at(0.96) + un * side * 0.055 + vn * 0.035 + o * 0.2, -o)
        along = unit(vn * 0.3 + un * side * 0.8)
        across = unit(np.cross(o, along))
        sl = [c + along * 0.024 * math.cos(q * 2 * math.pi / 5) + across * 0.009 * math.sin(q * 2 * math.pi / 5)
              for q in range(5)]
        sl = [(h if h is not None else q) + o * 0.002 for q in sl for h in [surface_hit(HV, HT, q + o * 0.1, -o)[0]]]
        skin(m, [np.array(sl)], lambda *_: NOSE * 0.5, end=c + o * 0.0005)
    return t, u, v


TUSK_PATH = [(0.15, 1.15, -1.40), (0.158, 0.86, -1.395), (0.165, 0.62, -1.33)]


def tusks(m, level):
    """Long ivory tusks, from under the whisker pad nearly to the chest's foot,
    curving back a little at the tips."""
    for side in (-1, 1):
        pts = [np.array([x * side, y, z]) for x, y, z in TUSK_PATH]
        horn(m, pts, 0.042, 0.026, 5 if level == 0 else 4, 0.07, TUSK_BASE, tip_from=0.6, mid_col=TUSK, tip_col=TUSK_TIP)


# ------------------------------------------------------------------ flippers
# Fore limbs traced from the side and front views: x, z, y, lateral
# half-width, front reach, back reach. The shoulder mass stands proud of the
# body; the forearm comes down short and thick to the wrist, and the hand lies
# on the ground (paddle()).


FORE = [
    (0.36, -0.60, 0.98, 0.10, 0.18, 0.18),  # top of the shoulder mass, inside the body
    (0.52, -0.66, 0.74, 0.17, 0.21, 0.20),  # shoulder mass
    (0.60, -0.72, 0.54, 0.175, 0.18, 0.17),  # elbow
    (0.645, -0.78, 0.36, 0.16, 0.155, 0.14),  # forearm
    (0.67, -0.82, 0.21, 0.145, 0.135, 0.12),
    (0.685, -0.85, 0.10, 0.13, 0.12, 0.11),  # wrist
]


def fore_limb(m, level, side):
    rows = FORE if level == 0 else [FORE[i] for i in (0, 1, 3, 5)]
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
        body_c = body_colour(np.array([c[0], max(c[1], 0.45), c[2]]))
        return mix(FLIPPER, body_c, smooth(0.30, 0.55, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end=path[-1] - UP * 0.06, jitter=0.004 if level == 0 else 0.0,
         seed=3 + side, organic=0.8 * ORGANIC)


def paddle(m, level, side, base, direction, length, rows, digits, seed, sole_y=0.0):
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
        return mix(SOLE, FLIPPER, smooth(sole_y + 0.005, sole_y + 0.03, c[1]))

    def mirror(r):
        return np.array([[p[0] * side, p[1], p[2]] for p in r])

    end_c = np.array(base, float) + d * length * rows[-1][0]
    end_c[1] = rows[-1][3]
    if level:  # no digits far off: the paddle runs on to a point at their length
        tip = end_c + d * max(digits) * 0.6
        skin(m, [mirror(r) for r in rings], col, start="flat", end=mirror([tip])[0], seed=seed)
        return
    skin(m, [mirror(r) for r in rings], col, start="flat", end="flat", jitter=0.003, seed=seed, organic=0.8 * ORGANIC)
    hw_end, ht_end = rows[-1][1], rows[-1][2]
    n = len(digits)
    for q, L in enumerate(digits):
        f = -1 + 2 * q / (n - 1)
        start = end_c + across * f * hw_end * 0.82 - d * 0.04
        dd = unit(d + across * f * 0.22 - up * 0.10)
        r0 = hw_end * 0.42  # wide enough to touch: webbed, scalloped at the end
        ring0 = place(start, across, up, [(r0, 0), (0, ht_end * 0.9), (-r0, 0), (0, -ht_end * 0.9)])
        tip = start + dd * L
        tip[1] = max(tip[1], sole_y + 0.006)
        skin(m, [mirror(ring0)], col, end=mirror([tip])[0])


def fore_flipper(m, level, side):
    fore_limb(m, level, side)
    # the hand: out and forward from the wrist, sloping from it to the ground
    rows = [(0.0, 0.125, 0.065, 0.08), (0.30, 0.145, 0.05, 0.055), (0.65, 0.175, 0.035, 0.036), (0.92, 0.19, 0.025, 0.026)]
    paddle(m, level, side, (0.685, 0.0, -0.86), (0.45, 0.0, -0.40), 0.47, rows, (0.08, 0.10, 0.11, 0.10, 0.08), 11 + side)


def hind_flipper(m, level, side):
    # from the ankle under the rump, turned forward and out along the ground
    rows = [(0.0, 0.12, 0.11, 0.15), (0.22, 0.14, 0.08, 0.09), (0.55, 0.18, 0.05, 0.055),
            (0.85, 0.21, 0.03, 0.032)]
    paddle(m, level, side, (0.24, 0.0, 1.40), (0.46, 0.0, -0.52), 0.56, rows, (0.15, 0.11, 0.10, 0.11, 0.15), 21 + side)


# ------------------------------------------------------------------ build


def turn_head(V, start, end, deg):
    """Turn the head (and its tusks) about its joint, so it looks at something."""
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

# The game's rig (library/creatures/walrus.json "rig", the sprawler plan):
# bone, parent, joint in metres on the rest pose, and how far past the joint
# the surface blends from the parent's turn into the bone's own. The rig has
# no neck and no hind legs: the head turns from the crown of the neck, and
# both hind flippers hang off the tail bone, as the voxel walrus's do.
BONES = [
    ("body", None, (0.0, 0.60, 0.0), 0.0),
    ("head", "body", (0.0, 1.26, -0.90), 0.16),
    ("leg_fl", "body", (-0.46, 0.80, -0.64), 0.16),
    ("leg_fr", "body", (0.46, 0.80, -0.64), 0.16),
    ("tail", "body", (0.0, 0.14, 1.30), 0.10),
]


def build(level=0, head_turn=12.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ()), ("head", "head", head, ()), ("tusks", "head:rigid", tusks, ()),
             ("fore_l", "leg_fl", fore_flipper, (-1,)), ("fore_r", "leg_fr", fore_flipper, (1,)),
             ("hind_l", "tail", hind_flipper, (-1,)), ("hind_r", "tail", hind_flipper, (1,))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["head"][0], RANGES["tusks"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
