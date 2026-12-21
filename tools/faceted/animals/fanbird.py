"""Fanbird, traced from refs/fanbird_sheet.jpg (the user's four-view sheet: front
top-left, side top-right, top bottom-left, 3/4 bottom-right; no flying view).

A faerie ground bird the size of a turkey: a round cobalt and turquoise body,
a small head under a tall fanned crest, a pale gold bill, folded wings with
gold-brown flight feathers, brown legs, and a huge tail fan of 20 long
feathers (turquoise, a dark blue band, a gold chevron and a pale tip) round a
ring of shorter coverts edged gold. The sheet shows the fan raised.

From the roadrunner (roadrunner.py): the same bird rig (body, head, two-bone
wings, a tail, one-bone legs, no neck bone), folded twins, the neck as its own
skin tagged `head` rooted low in the chest.

The fan and the crest are faceted plates, not cards (`fan_plate`): one closed
thin shell per fan, a column at each feather's middle and edges, the middle
standing proud as a ridge so every feather reads as two flat panels, and rows
at the colour bands' edges so each band is its own row of faces (the chevron
rows sit further out at the middle than at the edges, which makes the V).
Notches between the tips give the scalloped rim.

Two states of the tail (feedback: a small round bird normally, a big disc when it
displays):
  - the mesh's own tail is the fan closed, a long train trailing back and a
    little down (`train`), so the standing bird is compact;
  - `build_display(level)` is the fan open as the sheet paints it, upright
    behind the body, tagged `tail`, for a mesh-file `display` twin the game
    does not read yet (see the module's report: the engine would swap it in
    for the train while a display raises the tail, as it swaps the folded
    wings). `build(fan="open")` draws it in place of the train.

Traced at 483.6 px/m on the side panel (the front panel is at the side's
scale): the fan 1.09 m across, the crest 0.92 m up, beak tip to train tip
0.90 m with the fan closed. SCALE 1.0 (no voxel creature to match).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "fanbird"
TITLE = "Fanbird"
GAME_CREATURE = "fanbird"
SCALE = 1.0
ORGANIC = 1.0
PERCH_SLOPE = 0.05  # the traced body's head-up lean: about level
FLY_TIP = PERCH_SLOPE + 0.12
# The game stands a perched bird on its rig's `floor`, the voxel model's
# lowest voxel: the voxel fanbird's feet are 1 up its grid at 0.032 m.
FLOOR = 1 * 0.032
HEAD_FOCUS = (0.0, 0.70 + FLOOR, -0.26)
FEED_HEAD = 1.20  # the head's drop about its low joint when it pecks: see FEED
FEED = {"feed_head": FEED_HEAD, "fly_tip": FLY_TIP, "fly_head": 0.1}
REFS = {
    "side": dict(image="refs/fanbird_sheet.jpg", crop=(1220, 40, 1740, 600), mask="refs/fanbird_side_mask.png",
                 nose_px=29, rump_px=492, ground_px=537, nose_z=-0.385, length=0.957,
                 build=dict(wings="folded", fan="open", grounded=True)),
    # the top panel lays the fan out nearly flat behind the bird, where the
    # side and front stand it up: the mask is the body alone, cut at the fan's root
    "top": dict(image="refs/fanbird_sheet.jpg", crop=(230, 610, 880, 1030), mask="refs/fanbird_top_mask.png",
                nose_px=29, rump_px=355, mid_px=241, nose_z=-0.350, length=0.586,
                build=dict(wings="folded", fan="none", grounded=True)),
}

# From a k-means of the panels' coloured pixels
COBALT = rgb(60, 86, 150)
BLUE_LIT = rgb(78, 112, 178)
DEEP = rgb(42, 64, 116)
NIGHT = rgb(26, 44, 84)          # the fan's dark band
PURPLE = rgb(88, 74, 158)
TEAL = rgb(50, 125, 150)
TURQ = rgb(66, 168, 188)
TURQ_PALE = rgb(110, 206, 222)
FAN_TIP = rgb(158, 232, 238)     # the fan's pale tips (glow)
GOLD = rgb(214, 172, 104)        # the fan's chevrons and covert ring (glow)
CREST_TIP = rgb(128, 222, 234)   # the crest's tips (a little glow)
FLIGHT = rgb(160, 128, 92)       # the gold-brown flight feathers
FLIGHT_DARK = rgb(118, 90, 66)
UNDERWING = rgb(96, 120, 160)
BILL = rgb(222, 196, 140)
BILL_DARK = rgb(176, 148, 100)
LEGS = rgb(132, 98, 70)
LEGS_DARK = rgb(96, 70, 52)
EYE = rgb(14, 12, 16)
ACCENTS = [EYE, BILL, GOLD, FAN_TIP, CREST_TIP]

GLOWS = {"FAN_TIP": 0.6, "GOLD": 0.45, "CREST_TIP": 0.35}  # subtle: the fae horse's mane is 1.4


def glow(c):
    """export.py: each palette colour's glow, that of the nearest named colour."""
    names = {"FAN_TIP": FAN_TIP, "GOLD": GOLD, "CREST_TIP": CREST_TIP, "BILL": BILL, "TURQ_PALE": TURQ_PALE,
             "TURQ": TURQ, "FLIGHT": FLIGHT, "COBALT": COBALT, "LEGS": LEGS, "EYE": EYE, "BILL_DARK": BILL_DARK}
    c = np.asarray(c, float)
    best = min(names, key=lambda n: float(np.abs(np.asarray(names[n]) - c).sum()))
    if float(np.abs(np.asarray(names[best]) - c).sum()) > 0.06:
        return 0.0
    return GLOWS.get(best, 0.0)


def tone(col, c, seed, amount=0.10, dark=None):
    d = dark if dark is not None else np.asarray(col) * 0.82
    return mix(col, d, amount * (hash3(c * seed) * 0.5 + 0.5))


def plumage(c, seed, lit=0.25, turq=0.18, purple=0.08):
    """The faceted cobalt of the body: most facets cobalt, some lit, some
    turquoise, a few purple, by hash."""
    h = hash3(c * seed) * 0.5 + 0.5
    if h < purple:
        return tone(PURPLE, c, seed + 3.0, 0.3, DEEP)
    if h < purple + turq:
        return tone(TURQ, c, seed + 5.0, 0.4, TEAL)
    if h > 1.0 - lit:
        return tone(BLUE_LIT, c, seed + 7.0, 0.3, COBALT)
    return tone(COBALT, c, seed + 9.0, 0.4, DEEP)


# ---------------------------------------------------------------- body
# Vertical sections: z, top, bottom, half-width. Top and bottom from the side
# view (the folded wing's top taken off the back), widths from the top view
# less the folded wings. The round standing body; in flight SLEEK of it.
BODY = [
    (-0.300, 0.530, 0.390, 0.050),  # inside the neck's root
    (-0.265, 0.585, 0.320, 0.080),
    (-0.215, 0.600, 0.262, 0.115),
    (-0.150, 0.580, 0.222, 0.145),
    (-0.080, 0.565, 0.198, 0.165),
    (0.000, 0.565, 0.190, 0.180),
    (0.070, 0.565, 0.198, 0.184),
    (0.140, 0.556, 0.228, 0.172),
    (0.195, 0.540, 0.285, 0.138),
]
BODY_START = (0.0, 0.460, -0.315)
BODY_END = (0.0, 0.430, 0.228)
FAR_BODY = (0, 2, 4, 6, 8)
SLEEK = (0.84, 0.86)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.70 * w, top - 0.10 * d), (w, top - 0.45 * d), (0.84 * w, top - 0.78 * d),
           (0.42 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def wing_low(z):
    """y of the folded wing's lower edge at z, from the side view."""
    return float(np.interp(z, [-0.170, -0.100, 0.000, 0.080, 0.160], [0.400, 0.300, 0.240, 0.215, 0.205]))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if y < 0.30 and z > -0.20:  # the darker belly
        return tone(DEEP, c, 17.0, 0.4, NIGHT) if hash3(c * 17.0) < 0.4 else tone(COBALT, c, 19.0, 0.4, DEEP)
    if z > 0.12 and y > 0.40:  # the rump under the fan: turquoise scaled coverts
        return tone(TURQ, c, 21.0, 0.5, TEAL)
    return plumage(c, 23.0)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.0015 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- neck
# Slices square to the neck's slope (near upright), from inside the head down
# into the chest: centre (y, z), throat and nape off it, half-width.
NECK = [
    (0.690, -0.205, 0.040, 0.034, 0.036),
    (0.640, -0.200, 0.054, 0.066, 0.052),
    (0.585, -0.202, 0.064, 0.080, 0.066),
    (0.505, -0.205, 0.078, 0.078, 0.092),
]
FAR_NECK = (0, 2, 3)


def neck_half(front, back, w, level=0):
    pts = [(0, back), (0.72 * w, 0.62 * back), (w, 0.0), (0.72 * w, -0.62 * front), (0, -front)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    if c[2] < -0.235:  # the throat and breast front, lit blue
        return plumage(c, 27.0, lit=0.45, turq=0.10)
    return plumage(c, 25.0, lit=0.20, turq=0.35)


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    rings = []
    for k, (y, z, front, back, w) in enumerate(rows):
        a = np.array(rows[max(k - 1, 0)][:2])
        b = np.array(rows[min(k + 1, len(rows) - 1)][:2])
        t = (b - a) / np.linalg.norm(b - a)
        n = np.array([t[1], -t[0]])
        if n[1] > 0:
            n = -n
        v = np.array([0.0, -n[0], -n[1]])
        rings.append(place(np.array([0.0, y, z]), X, v, full_ring(neck_half(front, back, w, level))))
    skin(m, rings, neck_colour, start="flat", end="flat", jitter=0.001 if level == 0 else 0.0, seed=6,
         organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.688, -0.172])
HEAD_NOSE = np.array([0.0, 0.670, -0.282])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (brow * w, 0.55 * a), (w, -0.05 * a), (0.62 * w, -0.70 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A flat crown under the crest
    (0.00, (0.044, 0.048, 0.046, 0.90)),
    (0.35, (0.058, 0.058, 0.056, 0.96)),
    (0.70, (0.048, 0.046, 0.042, 1.00)),
    (1.00, (0.022, 0.022, 0.022, 1.00)),
]
FAR_HEAD = (0, 2, 3)
EYE_S = 0.66
EYE_UP = 0.010
EYE_R = 0.0115


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    ry = c[1] - head_at(s)[1]
    if ry > 0.020:  # the crown, turquoise
        return tone(TURQ, c, 29.0, 0.5, TEAL)
    if ry < -0.016:
        return plumage(c, 31.0, lit=0.40, turq=0.15, purple=0.0)
    return tone(TEAL, c, 33.0, 0.5, COBALT)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.18), end=head_at(1.0) + fr[-1][0] * 0.002,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark almond turned a little forward (prey: less than a hunter)
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.88 + t * 0.32 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid + 0.3) * EYE_R * 1.15, math.sin(2 * math.pi * q / n_lid + 0.3) * EYE_R)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.001, sink=0.001)
        skin(m, [outer], lambda *_: EYE, start="flat", end=lid.mean(0) + o * 0.003)
    return t, u, v


# The bill: short, stout and down-curved at the tip, pale gold.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.274, 0.668, 0.017, 0.020),
    (-0.298, 0.665, 0.012, 0.014),
    (-0.320, 0.656, 0.007, 0.008),
]
BILL_TIP = np.array([0.0, 0.640, -0.336])


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring([(0, d), (w, 0.1 * d), (0, -d)])) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys = [-p[0] for p in BILL_PATH], [p[1] for p in BILL_PATH]

    def col(c, i, j):
        if c[1] < float(np.interp(-c[2], zs, ys)) - 0.003:  # the lower mandible a shade darker
            return BILL_DARK
        return BILL

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- fan plates
def fan_plate(m, hub, dirs, normals, radii, rows, offsets, notch, thick, colour, back="flat"):
    """A fan of feathers as one closed thin shell.

    dirs[c], normals[c]: each column's unit direction out from `hub` and the
    face's front normal; columns run edge, middle, edge, middle, ... edge
    (2N+1 for N feathers). radii[c]: the column's full length. rows[j]:
    fractions of it (the first and last rows are the shell's rim), offsets[j]:
    how much further out the middle columns' row lies (the chevrons' V). The
    last row is the tip: middles at 1.0, edges at `notch`. thick = (middle,
    edge): how far the front stands off the plate. back: "flat" closes the
    back with one row of faces from the inner rim to the tips, "mirror"
    builds it as the front. colour(span, column, middle_heavy, front)."""
    C, J = len(dirs), len(rows)
    mid = [c % 2 == 1 for c in range(C)]

    def plate(j, c):
        f = rows[j] + (offsets[j] if mid[c] else 0.0)
        if j == J - 1:
            f = 1.0 if mid[c] else notch
        return hub + dirs[c] * radii[c] * f

    V, T, Cc = [], [], []
    rim = {}

    def vid(j, c, side):
        on_rim = j in (0, J - 1) or c in (0, C - 1)
        key = (j, c, 0 if on_rim else side)
        if key not in rim:
            p = plate(j, c)
            if not on_rim:
                p = p + normals[c] * side * (thick[0] if mid[c] else thick[1])
            rim[key] = len(V)
            V.append(p)
        return rim[key]

    sides = (1, -1) if back == "mirror" else (1,)
    for side in sides:
        for j in range(J - 1):
            for c in range(C - 1):
                a, b = vid(j, c, side), vid(j, c + 1, side)
                d, e = vid(j + 1, c, side), vid(j + 1, c + 1, side)
                # split so one face takes two middle-column corners
                if mid[c + 1]:
                    tris = [((a, b, e), True), ((a, e, d), False)]
                else:
                    tris = [((a, b, d), True), ((b, e, d), False)]
                for tri, heavy in tris:
                    T.append(tri if side > 0 else tri[::-1])
                    cen = np.mean([V[i] for i in tri], 0)
                    Cc.append(colour(j, c, heavy, side > 0, cen))
    if back == "flat":
        for c in range(C - 1):
            a, b = vid(0, c, 1), vid(0, c + 1, 1)
            d, e = vid(J - 1, c, 1), vid(J - 1, c + 1, 1)
            for tri in ((a, e, b), (a, d, e)):
                T.append(tri)
                Cc.append(colour(-1, c, False, False, np.mean([V[i] for i in tri], 0)))
    m.add(np.array(V), np.array(T), Cc)


# ---------------------------------------------------------------- the tail fan, open
# The front panel: 20 long feathers from about 125 degrees either side of up,
# round a hub behind the rump's top. The side and top panels sweep each
# feather back off the fan's plane (a shallow cone opening backward), more at
# the sides than at the top.
FAN_N = 20
FAN_SPREAD = math.radians(125.0)
FAN_HUB = np.array([0.0, 0.505, 0.135])
FAN_R = 0.72
FAN_SWEEP = (math.radians(22.0), math.radians(40.0))  # at the top, at the sides
FAN_ROWS = [0.12, 0.36, 0.41, 0.63, 0.70, 0.85, 1.0]
FAN_OFFS = [0.0, 0.035, 0.035, 0.055, 0.055, 0.03, 0.0]
FAR_FAN = (0, 2, 3, 4, 6)
FAN_NOTCH = 0.90
FAN_TOP = 0.83  # the top feathers' length, of FAN_R (the sides')
FAN_THICK = (0.012, 0.004)


def fan_dir(a):
    sweep = FAN_SWEEP[0] + (FAN_SWEEP[1] - FAN_SWEEP[0]) * min(1.0, abs(a) / (math.pi / 2))
    r = np.array([math.sin(a), math.cos(a), 0.0])
    return unit(r * math.cos(sweep) + np.array([0.0, 0.0, 1.0]) * math.sin(sweep))


def fan_normal(a, d):
    t = np.array([math.cos(a), -math.sin(a), 0.0])
    n = unit(np.cross(t, d))
    return n if n[2] < 0 else -n  # the front faces the bird's head


def fan_colour(j, c, heavy, front, cen):
    """By row: coverts, the gold ring, the feather's blue body (dark down its
    middle), the gold chevron, the dark band, the pale tip."""
    h = hash3(cen * 41.0)
    if not front:
        return tone(DEEP, cen, 43.0, 0.4, NIGHT)
    if j == 0:
        return tone(TEAL if heavy else TURQ, cen, 45.0, 0.4, COBALT)
    if j == 1:
        return GOLD
    if j == 2:
        return tone(DEEP, cen, 47.0, 0.3, NIGHT) if heavy else tone(TURQ, cen, 47.0, 0.3 + 0.2 * h, TEAL)
    if j == 3:
        return GOLD
    if j == 4:
        return tone(NIGHT, cen, 49.0, 0.3, DEEP) if heavy else tone(DEEP, cen, 49.0, 0.3, NIGHT)
    return FAN_TIP if heavy else tone(TURQ_PALE, cen, 51.0, 0.3, TURQ)


def open_fan(m, level):
    rows = FAN_ROWS if level == 0 else [FAN_ROWS[i] for i in FAR_FAN]
    offs = FAN_OFFS if level == 0 else [FAN_OFFS[i] for i in FAR_FAN]
    step = 2 * FAN_SPREAD / (FAN_N - 1)
    angs = []
    for k in range(FAN_N):
        a = -FAN_SPREAD + k * step
        angs += [a - step / 2, a]
    angs.append(FAN_SPREAD + step / 2)
    dirs = [fan_dir(a) for a in angs]
    nrm = [fan_normal(a, d) for a, d in zip(angs, dirs)]
    # the lowest feathers a little shorter, as the front panel draws them
    radii = [FAN_R * (FAN_TOP + (1.0 - FAN_TOP) * min(1.0, abs(a) / (math.pi / 2)))
             * (1.0 - 0.08 * max(0.0, abs(a) - math.radians(90)) / math.radians(35)) for a in angs]
    cmap = {0: 0, 1: 2, 2: 3, 3: 5} if level != 0 else {}  # far rows: coverts, feather, chevron, tip

    def col(j, c, heavy, front, cen):
        return fan_colour(cmap.get(j, j), c, heavy, front, cen)

    fan_plate(m, FAN_HUB, dirs, nrm, radii, rows, offs, FAN_NOTCH, FAN_THICK, col, back="flat")


# ---------------------------------------------------------------- the tail fan, closed
# The rest pose: the fan shut into a long train behind the bird, trailing a
# little down, its top painted with the bands of the feathers stacked in it
# (graduated: the middle feathers longest).
TRAIN = [  # t (0 root .. 1 the middle feathers' tip), z, y, half-width, half-thickness
    (0.00, 0.100, 0.505, 0.075, 0.050),
    (0.30, 0.240, 0.475, 0.095, 0.036),
    (0.58, 0.370, 0.425, 0.118, 0.024),
    (0.66, 0.405, 0.410, 0.122, 0.021),
    (0.84, 0.480, 0.375, 0.124, 0.016),
]
FAR_TRAIN = (0, 2, 4)
TRAIN_TIP_K = 0.055  # how much further the middle feathers reach than the outer ones
TRAIN_END = 0.06     # the pale tips past the last ring


def train_colour(c, i, j):
    zs = [t[1] for t in TRAIN]
    z = c[2]
    under = c[1] < float(np.interp(z, zs, [t[2] for t in TRAIN])) - 0.004
    if under:
        return tone(DEEP, c, 53.0, 0.4, NIGHT)
    if z < 0.17:
        return tone(TURQ, c, 55.0, 0.5, TEAL)
    if z > zs[-1] + 0.004:
        return FAN_TIP if abs(c[0]) < 0.05 else tone(TURQ_PALE, c, 57.0, 0.3, TURQ)
    # the chevrons: V-shaped bands, further back at the middle than the edges
    zz = z - 0.025 * (1.0 - min(1.0, abs(c[0]) / 0.11))
    if 0.360 < zz < 0.392:
        return GOLD
    if zz > 0.392:
        return tone(NIGHT, c, 59.0, 0.3, DEEP)
    if abs(c[0]) < 0.035:
        return tone(DEEP, c, 61.0, 0.3, NIGHT)
    return tone(TURQ, c, 63.0, 0.4, TEAL)


def train(m, level):
    rows = TRAIN if level == 0 else [TRAIN[i] for i in FAR_TRAIN]
    path = [np.array([0.0, y, z]) for _, z, y, _, _ in rows]
    fr = path_frames(path)
    half = lambda w, h: [(0, h), (0.55 * w, 0.75 * h), (w, 0.0), (0.55 * w, -0.6 * h), (0, -h)]
    rings = [place(p, u, v, full_ring(half(w, h))) for p, (t, u, v), (_, _, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][3]
    tip = np.array([p + fr[-1][0] * (TRAIN_END * 0.5 + TRAIN_TIP_K * (1.0 - min(1.0, abs((p - path[-1])[0]) / w_last)))
                    for p in rings[-1]])
    tip = path[-1] + (tip - path[-1]) * np.array([0.8, 0.3, 1.0])  # the tips thin and narrow a little
    rings.append(tip + fr[-1][0] * 0.0)
    skin(m, rings, train_colour, start=path[0] - fr[0][0] * 0.03, end="flat", organic=0.4 * ORGANIC, seed=5)


# ---------------------------------------------------------------- the crest
# A fan of nine feathers standing in the midplane on the crown, from raked
# forward over the bill to laid back over the nape, the back ones shorter.
CREST_HUB = np.array([0.0, 0.728, -0.196])
CREST_N = 9
CREST_ANG = (math.radians(-46.0), math.radians(100.0))  # off up, toward the bill (-) and back (+)
CREST_R = (0.205, 0.175)
CREST_ROWS = [0.12, 0.66, 0.82, 1.0]
CREST_OFFS = [0.0, 0.04, 0.04, 0.0]
FAR_CREST = (0, 3)


def crest_colour(j, c, heavy, front, cen):
    if j == 0:
        return tone(TEAL, cen, 65.0, 0.4, COBALT)
    if j == 1:
        return tone(DEEP, cen, 67.0, 0.3, COBALT) if heavy else tone(TURQ, cen, 67.0, 0.4, TEAL)
    if j == 2:
        return tone(NIGHT, cen, 69.0, 0.3, DEEP) if heavy else tone(COBALT, cen, 69.0, 0.3, DEEP)
    return CREST_TIP if heavy else tone(TURQ_PALE, cen, 71.0, 0.3, TURQ)


def crest(m, level):
    rows = CREST_ROWS if level == 0 else [CREST_ROWS[i] for i in FAR_CREST]
    offs = CREST_OFFS if level == 0 else [CREST_OFFS[i] for i in FAR_CREST]
    a0, a1 = CREST_ANG
    step = (a1 - a0) / (CREST_N - 1)
    angs = []
    for k in range(CREST_N):
        a = a0 + k * step
        angs += [a - step / 2, a]
    angs.append(a1 + step / 2)
    dirs = [np.array([0.0, math.cos(a), math.sin(a)]) for a in angs]
    nrm = [X.copy() for _ in angs]
    radii = [float(np.interp(a, [a0, 0.0, a1], [CREST_R[0], CREST_R[0], CREST_R[1]])) for a in angs]
    # near: the feather (blue ridge on turquoise), the dark band, the pale tip; far: the feather alone
    cmap = {0: 1} if level != 0 else {0: 1, 1: 2, 2: 3}

    def col(j, c, heavy, front, cen):
        return crest_colour(cmap.get(j, j), c, heavy, front, cen)

    fan_plate(m, CREST_HUB, dirs, nrm, radii, rows, offs, 0.86, (0.020, 0.007), col, back="mirror")


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly, then the stout brown tarsus to the foot:
# three toes forward, one back.
HIP = np.array([0.072, 0.300, -0.010])
LEG = [  # y, x, z, radius
    (0.300, 0.072, -0.010, 0.050),
    (0.215, 0.074, 0.008, 0.034),
    (0.165, 0.076, 0.012, 0.022),
    (0.022, 0.080, -0.004, 0.019),
]
FAR_LEG = (0, 2, 3)
LEG_FEATHER = 0.190
TOES = [(-0.30, 0.080), (0.0, 0.092), (0.32, 0.078), (math.pi, 0.046)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in FAR_LEG]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4 if level == 0 else 3, r, r, math.pi / 4)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > LEG_FEATHER:
            return plumage(c, 41.0, lit=0.1, turq=0.1)
        return tone(LEGS, c, 41.0, 0.4, LEGS_DARK)

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.02, end=foot - UP * 0.010)
    for ang, ln in TOES if level == 0 else (TOES[1], TOES[3]):
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.008, foot[2]])
        tipp = base + d * ln - UP * 0.006
        fr2 = path_frames([base, tipp], lateral=UP)
        r = 0.0065
        ring = place(base + d * 0.010, fr2[0][1], fr2[0][2], poly(3, r, r, math.pi / 2))
        skin(m, [ring], lambda c, i, j: tone(LEGS_DARK, c, 43.0, 0.3, LEGS), start=base - d * 0.008, end=tipp)


# ---------------------------------------------------------------- wings
# No flying view: a broad rounded wing for short bursts, as a pheasant's or a
# turkey's, 1.4 m across. Per station: out from the shoulder, leading and
# trailing edges (z from the shoulder's) and thickness.
SHOULDER = np.array([0.065, 0.490, -0.140])
WING_PLAN = [  # out, lead, trail, thickness
    (0.000, -0.050, 0.200, 0.030),
    (0.130, -0.070, 0.230, 0.022),
    (0.245, -0.080, 0.226, 0.016),  # the wrist
    (0.385, -0.064, 0.196, 0.010),
    (0.495, -0.030, 0.154, 0.006),
]
WING_TIP_PLAN = (0.555, 0.060)
SPAN_K = 1.15  # the flight-attitude rule: span under 1.75x the body's length grown
CHORD_K = 1.2
WING = [(SHOULDER[0] + x * SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + lead + (trail - lead) * CHORD_K, t)
        for x, lead, trail, t in WING_PLAN]
WRIST = 2
WRIST_X = WING[WRIST][0]
WRIST_LEAD = WING[WRIST][1]
HAND_X = SHOULDER[0] + 0.30 * SPAN_K  # the coverts end, the gold-brown primaries begin
FAR_WING = (0, 2, 4)


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up by FLY_TIP."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([x - SHOULDER[0], y, z - SHOULDER[2]]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.30 * c, 0.60 * t), (lead + 0.60 * c, 0.45 * t), (trail, 0.03 * t),
           (lead + 0.40 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 4)]


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)])
             for x, lead, trail, t in rows]
    top_n = 3 if level == 0 else 2

    def col(c, i, j):
        if j >= top_n:
            return tone(UNDERWING, c, 13.0, 0.3, DEEP)
        x = abs(c[0])
        back = (c[2] - SHOULDER[2])
        if x > HAND_X or (j >= 2 and back > 0.10):  # the primaries, and the secondaries along the trailing edge
            return tone(FLIGHT, c, 13.0, 0.4, FLIGHT_DARK)
        return plumage(c, 13.0, lit=0.2, turq=0.40)

    tx, tz = WING_TIP_PLAN
    tip = wing_point(side, SHOULDER[0] + tx * SPAN_K, 0.0, SHOULDER[2] + tz)
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3)


# ---------------------------------------------------------------- folded wings
# The standing bird's wing: a turquoise and cobalt shield over the flank, the
# gold-brown flight feathers along its lower back edge and past the body,
# swapped in for the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.170, -0.120, -0.060, 0.000, 0.060, 0.120, 0.170]
FOLD_TIP = np.array([0.120, 0.200, 0.285])
LIFT = 0.022
THICK = 0.012
PRIMARY_Z = 0.000


def folded_colour(c, outer, j, n):
    if not outer:
        return FLIGHT_DARK
    z = c[2]
    if z > PRIMARY_Z and (j >= n - 2 or z > 0.13):
        return tone(FLIGHT, c, 11.0, 0.4, FLIGHT_DARK)
    if j == 0:
        return plumage(c, 11.0, lit=0.2, turq=0.2)
    return tone(TURQ, c, 11.0, 0.5, TEAL) if hash3(c * 11.0) > -0.3 else tone(BLUE_LIT, c, 12.0, 0.3, COBALT)


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 5 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 6)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.470 - (z + 0.170) * 1.6  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(8.0), math.radians(175.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(16.0)
        bot = max(a, top + 0.05)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    skin(m, rings, lambda c, i, j: folded_colour(c, j < n or j == k - 1, j, n), start=front, end=tip, organic=0.0)


def build_folded(level=0, grounded=False):
    """The folded wings and the round body, in the rest frame, each tagged with
    its bone: (V, T, C, tags), for export.py's `folded`."""
    mb = Model()
    body(mb, 0, round_=True)
    bm = (mb.V[0], mb.T[0])
    m = Model()
    m.tag = "body"
    body(m, level, round_=True)
    for side, nm in ((-1, "wing_l"), (1, "wing_r")):
        m.tag = nm
        folded_wing(m, level, side, bm)
    V, T, C = m.arrays()
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


def build_display(level=0, grounded=False):
    """The fan open, as the sheet paints it, tagged `tail`: (V, T, C, tags),
    for a mesh-file `display` twin swapped in for the closed train (`train`)
    while the bird displays. The game doesn't read one yet."""
    m = Model()
    m.tag = "tail"
    open_fan(m, level)
    V, T, C = m.arrays()
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library fanbird's rig, the roadrunner's bones. The head joint sits low
# and back in the chest so the head bone swings neck and head together to the
# ground (the bill's reach from it is more than its height).
HEAD_JOINT = (0.0, 0.360, 0.020)
BONES = [
    ("body", None, (0.0, 0.400, 0.000), 0.0),
    ("head", "body", HEAD_JOINT, 0.22),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.04),
    ("wing_r", "body", tuple(SHOULDER), 0.03),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.04),
    ("tail", "body", (0.0, 0.500, 0.110), 0.04),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("leg_r", "body", tuple(HIP), 0.03),
]
CARRY = []  # no neck bone; the neck is the head's own skin

FOLD_INNER = dict(back=37.3, lean=57.3, turn=-7.0)
FOLD_HAND = dict(back=184.9, lean=50.5, turn=-19.1)


def fold_frame(back, lean, turn):
    p, b, y = map(math.radians, (back, lean, turn))
    d = np.array([-math.sin(y) * math.sin(p), -math.cos(p), math.cos(y) * math.sin(p)])
    up = np.array([0.0, math.sin(p), math.cos(p)])
    up = unit(up - d * (up @ d))
    out = unit(np.cross(up, d))
    c = unit(up * math.cos(b) - out * math.sin(b))
    return d, np.cross(c, d), c


def to_euler(R):
    b = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    a = math.atan2(R[0, 2], R[2, 2])
    c = math.atan2(R[1, 0], R[1, 1])
    alt = (a - math.copysign(math.pi, a), math.copysign(math.pi, b) - b, c - math.copysign(math.pi, c))
    one = (b, a, c)
    two = (alt[1], alt[0], alt[2])
    return min((one, two), key=lambda e: sum(abs(x) for x in e))


def euler_yxz(pitch, yaw, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


def fold_angles(inner=None, hand=None):
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0])), tilt(np.array([0.0, 0.0, 1.0]))], 1)
    R0 = np.stack(fold_frame(**(inner or FOLD_INNER)), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**(hand or FOLD_HAND)), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


def marks(fan="folded"):
    tail = [("tail", "tail", train, ())] if fan == "folded" else \
        [("tail", "tail", open_fan, ())] if fan == "open" else []
    return [("body", "body", body, ()), ("neck", "head", neck, ()), ("head", "head", head, ()),
            ("crest", "head", crest, ()), ("bill", "head", bill, ())] + tail + [
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread", grounded=False, fan="folded"):
    m = Model()
    RANGES.clear()
    for name, tag, fn, args in marks(fan):
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        V = pose_wings(V, "none")
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level, grounded=True)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
        for b in JOINTS:
            JOINTS[b] = JOINTS[b] + np.array([0.0, FLOOR, 0.0]) * SCALE
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    """The wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP * FEED["fly_head"], 0.0, 0.0))
        _turn(V, np.ones(len(V), bool), J["body"], euler_yxz(-FLY_TIP, 0.0, 0.0))
        return V
    for sd, nm in ((-1, "l"), (1, "r")):
        inner = (tags == f"wing_{nm}+wing_{nm}_tip")
        tip = (tags == f"wing_{nm}_tip")
        if how == "none":
            V[inner | tip] = SHOULDER * np.array([sd, 1.0, 1.0])
            continue
        J0, J1 = J[f"wing_{nm}"], J[f"wing_{nm}_tip"]
        (p0, y0, u0), (p1, y1, u1) = fold or WING_FOLD
        R0 = euler_yxz(p0, sd * y0, sd * u0)
        R1 = euler_yxz(p1, sd * y1, sd * u1)
        ax = unit(J1 - J0)
        for i in np.flatnonzero(inner | tip):
            p = V[i]
            if tip[i] or (p - J1) @ ax > 0:
                V[i] = J0 + R0 @ (J1 - J0 + R1 @ (p - J1))
            else:
                V[i] = J0 + R0 @ (p - J0)
    return V


WING_FOLD = fold_angles()


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {(b - a)}" for k, (a, b) in RANGES.items()))
        FV, FT, FC, _ = build_folded(lv)
        DV, DT, DC, _ = build_display(lv)
        print(f"  folded twins: {len(FT)} tris; display fan: {len(DT)} tris, extent {np.round(DV.min(0), 3)} .. {np.round(DV.max(0), 3)}")
