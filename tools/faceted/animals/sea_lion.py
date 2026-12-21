"""Sea lion, traced from refs/sea_lion_sheet.jpg (the user's four-view sheet).

Started from the harbour seal (harbor_seal.py, the walrus's code), on the sea
lion's own sprawler rig: body, head, two fore flippers, both hind flippers on
the `tail` bone. Traced at 2.0 m from the nose to the tips of the hind
flippers, then scaled to the voxel sea lion's length (SCALE).

Against the seal: the sheet's sea lion sits up on long fore flippers, so the
body is one skin along a curved spine, rings square to it, rising from the
hind end through the chest into a thick upright neck. The neck is its own skin
on the head bone, joint low at its base, so a look or a call bends the whole
neck. A pointed muzzle and small ear flaps; fore arms hang straight down the
chest's sides to hands lying out and a little forward; hind flippers turned
forward under the hind end, as the walrus holds them. One tawny brown, lighter
on the neck and face, darker down the flanks and belly; the whiskers are left
out.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "sea_lion"
TITLE = "Sea lion"
GAME_CREATURE = "sea_lion"  # the library creature compare.py sets it against
# The voxel sea lion is 1.69 m nose to flipper tips (its own `voxel` keeps the
# entry's `scale` off it); this one is traced at 2.0 m and scaled to its length.
SCALE = 0.85
HEAD_FOCUS = tuple(np.array((0.0, 1.27, -0.62)) * SCALE)  # where views.py and compare.py aim their head shots
ORGANIC = 1.0
# `sat` cut the side panel cleanly, the gap under the belly open. The top
# panel draws the sea lion lying flat with its flippers spread, so only its
# widths were used; the front panel (at the side panel's scale) gave the chest.
REFS = {
    "side": dict(image="refs/sea_lion_sheet.jpg", crop=(1100, 80, 1850, 600), nose_px=33, rump_px=701,
                 ground_px=498, nose_z=-0.85, length=2.0, bg="sat"),
    "top": dict(image="refs/sea_lion_sheet.jpg", crop=(190, 630, 890, 1050), nose_px=15, rump_px=680,
                mid_px=220, nose_z=-0.85, length=2.41, bg="sat"),
}


TAN = rgb(192, 150, 104)        # the lit neck and face
PALE = rgb(206, 178, 140)       # the muzzle
TAWNY = rgb(166, 124, 86)       # the coat
BROWN = rgb(140, 96, 64)        # the flanks
DARK = rgb(116, 76, 50)         # the belly and the shaded low flank
GREYBACK = rgb(166, 140, 112)   # the sheen along the back
FLIPPER = rgb(120, 88, 62)
FLIPPER_DARK = rgb(88, 70, 58)
SOLE = rgb(74, 60, 50)
NOSE = rgb(34, 28, 26)
LID = rgb(44, 34, 28)
EYE = rgb(12, 10, 10)
ACCENTS = [NOSE, LID, EYE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body
# The spine, traced square to itself on the side panel: (z, y) of its middle
# and the half-depth across it, with the half-width from the front panel (the
# upright neck and chest) and the top panel (the back half). Rings run from
# the base of the neck, under the head, down the chest and along the body to
# the hind end.

SPINE = [  # z, y, half-depth, half-width, keel
    (-0.475, 1.225, 0.225, 0.170, 0.70),  # the nape behind the skull (in the neck skin only)
    (-0.435, 1.13, 0.228, 0.195, 0.70),
    (-0.40, 1.035, 0.238, 0.22, 0.70),
    (-0.36, 0.92, 0.276, 0.245, 0.72),
    (-0.31, 0.80, 0.31, 0.28, 0.74),
    (-0.25, 0.69, 0.335, 0.31, 0.76),   # the neck joins the chest
    (-0.17, 0.60, 0.37, 0.335, 0.80),
    (-0.06, 0.525, 0.385, 0.345, 0.82),  # the chest, over the fore arms
    (0.07, 0.48, 0.355, 0.335, 0.82),
    (0.21, 0.455, 0.33, 0.315, 0.80),
    (0.36, 0.435, 0.305, 0.285, 0.80),
    (0.50, 0.41, 0.28, 0.265, 0.78),
    (0.64, 0.38, 0.245, 0.24, 0.76),
    (0.77, 0.34, 0.205, 0.205, 0.72),
    (0.88, 0.285, 0.165, 0.165, 0.68),
    (0.98, 0.235, 0.12, 0.12, 0.64),
    (1.06, 0.205, 0.07, 0.075, 0.62),
]
SPLIT = 5  # the ring the neck skin (on the head bone) and the body skin share, just below the head joint
RINGS = ((0, 2, 4, 5, 7, 9, 11, 13, 15, 16), (0, 3, 5, 8, 11, 14, 16))  # each level's rings: near, far
BODY_END = np.array([0.0, 0.19, 1.12])


def section(top, bot, w, keel, level):
    """Half-profile, back to belly (or, up the neck, nape to throat): a rounded
    back, the sides widest a little below the middle, a broad belly."""
    d = top - bot
    return [(0, top), (0.75 * w, top - 0.10 * d), (w, top - 0.52 * d), (0.90 * w, top - 0.84 * d),
            (keel * w, top - 0.98 * d), (0, bot)]


def spine_rings(rows, level, k=1.0):
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    rings = []
    for p, (t, u, v), (z, y, d, w, keel) in zip(path, path_frames(path), rows):
        rings.append(place(p, u, v, full_ring(section(d * k, -d * k, w * k, keel, level))))
    return path, rings


def coat(c):
    """Tan on the neck and face, tawny over the body, browner down the flanks,
    dark on the belly; a greyish sheen along the back."""
    x, y, z = c
    # how far round from the back: 0 on the spine, 1 under the belly
    mid = float(np.interp(z, [r[0] for r in SPINE], [r[1] for r in SPINE]))
    dep = float(np.interp(z, [r[0] for r in SPINE], [r[2] for r in SPINE]))
    low = smooth(0.2, -1.0, (y - mid) / max(dep, 0.05))
    col = mix(TAWNY, BROWN, smooth(0.0, 0.7, low))
    col = mix(col, DARK, smooth(0.6, 1.0, low))
    col = mix(col, GREYBACK, smooth(0.6, 0.0, low) * smooth(-0.1, 0.3, z) * 0.6)
    up = smooth(0.62, 1.0, y) * smooth(0.1, -0.2, z)  # the neck
    col = mix(col, TAN, up * 0.8 * (1 - 0.6 * smooth(0.5, 1.0, low)))
    # the sheet's facets vary more than kit.skin's tone does: a mirrored
    # random shade per face, lighter or darker
    return col * (1.0 + 0.10 * hash3(np.array([abs(x), y, z]) * 4.1 + 9.0))


def body_colour(c, *_):
    return coat(c)


def spine(level):
    """Both skins' rings, from frames along the whole spine, so the ring
    they share is the same in each. Same seed and jitter for both: kit.skin
    slides an end ring only round itself, by its own points, so the shared
    ring stays one ring."""
    idx = RINGS[level]
    rows = [SPINE[i] for i in idx]
    path, rings = spine_rings(rows, level)
    cut = list(idx).index(SPLIT)
    return path, rings, cut


def body(m, level):
    path, rings, cut = spine(level)
    skin(m, rings[cut:], body_colour, end=BODY_END, jitter=0.003 if level == 0 else 0.0, organic=ORGANIC, seed=1)


def neck(m, level):
    """From the back of the skull down to the shared ring under the head joint."""
    path, rings, cut = spine(level)
    top = np.array([0.0, 1.27, -0.50])  # into the skull
    skin(m, rings[:cut + 1], body_colour, start=top, jitter=0.003 if level == 0 else 0.0, organic=ORGANIC, seed=1)


# ------------------------------------------------------------------ head
# The axis runs level from the back of the skull to the nose. Rows along it:
# half-width, height above the axis, below it, brow, jaw. A rounded crown, the
# eyes high and forward, a long tapering muzzle with the nose at its tip.


HEAD_BACK = np.array([0.0, 1.24, -0.36])
HEAD_NOSE = np.array([0.0, 1.245, -0.857])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.62 * w, 0.94 * a), (brow * w, 0.66 * a), (w, 0.18 * a), (0.97 * w, -0.25 * b),
           (jaw * w, -0.60 * b), (0.78 * jaw * w, -0.90 * b), (0.34 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s along the axis: (half-width, above, below, brow, jaw)
    (-0.10, (0.135, 0.085, 0.105, 0.95, 0.95)),  # the nape, sinking into the neck
    (0.0, (0.180, 0.140, 0.150, 0.95, 0.95)),
    (0.15, (0.198, 0.165, 0.165, 0.96, 0.95)),
    (0.32, (0.192, 0.168, 0.175, 0.95, 0.93)),
    (0.48, (0.166, 0.155, 0.17, 0.90, 0.90)),   # the eyes
    (0.60, (0.135, 0.130, 0.16, 0.90, 0.90)),   # the stop
    (0.72, (0.108, 0.095, 0.130, 0.92, 0.94)),  # the whisker pads
    (0.84, (0.088, 0.072, 0.105, 0.92, 0.94)),
    (0.93, (0.065, 0.058, 0.075, 0.90, 0.90)),
    (0.99, (0.040, 0.040, 0.042, 0.90, 0.90)),
]


EYE_S = 0.49
EYE_UP = 0.052  # the eye's height above the axis


def head_colour(c, s, side_j):
    """Tan face and crown, a little darker under the jaw and toward the nape."""
    col = mix(TAWNY, TAN, smooth(0.0, 0.35, s))
    if side_j >= 6:  # under the jaw
        col = mix(col, TAWNY, 0.5)
    return col


def head(m, level):
    rows = [HEAD[i] for i in ((0, 2, 3, 4, 6, 7, 9), (0, 2, 4, 6, 9))[level]]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        if i >= len(rows) - 1:  # the front of the muzzle: a dark nose over a tan mouth
            d = c - HEAD_NOSE
            return NOSE if (d[1] > 0.0 and abs(d[0]) < 0.024) else PALE
        s = ss[min(max(i, 0), len(ss) - 1)]
        return head_colour(c, s, side_j)

    skin(m, rings, col, start=head_at(-0.14), end=head_at(1.0) + fr[-1][0] * 0.008,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: dark almonds high on the skull, looking forward and out, as the
    # front panel paints them; seated as on the seal.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.70 + t * 0.66 + v * 0.08)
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
            ring.append((x * 0.030, y * 0.023))
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.001, depth=0.004)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: LID, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=mid + o * 0.006)
    return t, u, v


def ear(m, level, side):
    """A small rolled flap at the back of the skull, pointing back, out and a
    little down; its first ring sunk in the skull."""
    base = np.array([0.150 * side, 1.275, -0.400])
    d = unit(np.array([0.50 * side, -0.20, 1.0]))
    rows = [(-0.035, 0.014, 0.012), (0.0, 0.022, 0.016), (0.045, 0.016, 0.010)]
    path = [base + d * s for s, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, h, math.pi / 4)) for p, (t, u, v), (_, w, h) in zip(path, fr, rows)]
    rings = rings[:2] if level == 0 else rings[1:2]
    tip = base + d * 0.085 + np.array([0.0, -0.015, 0.0])
    skin(m, rings, lambda *_: BROWN, start="flat", end=tip)


# ------------------------------------------------------------------ flippers
# Fore limbs from the side and front panels: x, z, y, lateral half-width,
# front reach, back reach. The arm leaves the chest's side high up and hangs
# nearly straight down it to the wrist; the hand lies on the ground (paddle()).


FORE = [
    (0.19, -0.19, 0.56, 0.062, 0.13, 0.15),   # inside the chest
    (0.295, -0.20, 0.44, 0.060, 0.125, 0.14),  # the arm leaving the chest
    (0.335, -0.205, 0.31, 0.052, 0.105, 0.115),
    (0.355, -0.205, 0.18, 0.044, 0.085, 0.090),
    (0.365, -0.20, 0.075, 0.036, 0.072, 0.074),  # wrist
]


def fore_limb(m, level, side):
    rows = [FORE[i] for i in ((0, 1, 3, 4), (0, 2, 4))[level]]
    path = [np.array([x * side, y, z]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))

    def col(c, *_):
        return mix(FLIPPER, coat(np.array([c[0], max(c[1], 0.3), c[2]])), smooth(0.20, 0.42, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.03, end=path[-1] - UP * 0.04, jitter=0.002 if level == 0 else 0.0,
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
    if level or len(rows) > 4:
        rows = [rows[0], rows[len(rows) // 2], rows[-1]] if level else [rows[0], rows[1], rows[2], rows[-1]]
    sides = 4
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
    if level or not digits:  # no digits far off: the paddle runs on to a point at their length
        tip = end_c + d * (max(digits) * 0.6 if digits else 0.04)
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
    # the hand: a long blade out and a little forward from the wrist, lying
    # on the ground, as the front panel spreads them
    rows = [(0.0, 0.070, 0.034, 0.040), (0.25, 0.078, 0.022, 0.026), (0.55, 0.074, 0.015, 0.016),
            (0.80, 0.062, 0.011, 0.011), (1.0, 0.040, 0.008, 0.008)]
    paddle(m, level, side, (0.365, 0.0, -0.20), (0.88, 0.0, -0.48), 0.40, rows, (), 11 + side, top=FLIPPER)


def hind_flipper(m, level, side):
    # from the ankle under the hind end, turned forward and out along the
    # ground, fanning into digits at the front
    rows = [(0.0, 0.055, 0.060, 0.11), (0.25, 0.062, 0.042, 0.070), (0.60, 0.075, 0.026, 0.040),
            (0.88, 0.088, 0.016, 0.022)]
    paddle(m, level, side, (0.07, 0.0, 1.02), (0.40, 0.0, -0.92), 0.36, rows, (0.07, 0.05, 0.045, 0.05, 0.07),
           21 + side, top=FLIPPER_DARK)


# ------------------------------------------------------------------ build


def turn_head(V, start, end, deg):
    """Turn the head about the head joint, the neck by more the higher up it
    is, as the export's blend does."""
    pivot = np.array(BONES[1][2])
    out = V.copy()
    for i in range(start, end):
        d = V[i] - pivot
        a = math.radians(deg) * smooth(0.0, BONES[1][3] / SCALE, d[1])
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/sea_lion.json "rig", the sprawler plan):
# bone, parent, joint in traced metres on the rest pose, and how far past the
# joint the surface blends from the parent's turn into the bone's own (game
# metres, so times SCALE). The head joint is low in the neck, so a look turns
# the whole neck; the tail joint is at the hips, so a swim's tail beat bends
# the hind end with the hind flippers.
BONES = [
    ("body", None, (0.0, 0.45, 0.10), 0.0),
    ("head", "body", (0.0, 0.80, -0.30), 0.40 * SCALE),
    ("leg_fl", "body", (-0.22, 0.54, -0.20), 0.08 * SCALE),
    ("leg_fr", "body", (0.22, 0.54, -0.20), 0.08 * SCALE),
    ("tail", "body", (0.0, 0.34, 0.74), 0.16 * SCALE),
]


def build(level=0, head_turn=12.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body+tail", body, ()), ("neck", "head", neck, ()), ("head", "head", head, ()),
             ("ear_l", "head", ear, (-1,)), ("ear_r", "head", ear, (1,)),
             ("fore_l", "leg_fl", fore_flipper, (-1,)), ("fore_r", "leg_fr", fore_flipper, (1,)),
             ("hind_l", "tail:rigid", hind_flipper, (-1,)), ("hind_r", "tail:rigid", hind_flipper, (1,))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
