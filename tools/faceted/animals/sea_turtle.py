"""Green sea turtle, traced from refs/sea_turtle_sheet.jpeg (the user's four-view sheet, 2720x1530).

From the land tortoise (tortoise.py): the same carapace, a height field of
scute fans over a traced plan, here low and streamlined, wider than the
tortoise's and pointed at the back. What changed:

- the plan is a table of half-widths along z from the top panel (widest
  behind the middle, a broad nuchal in front, a point over the tail), not a
  superellipse;
- the head does not retract into the shell: a big blunt head on a short thick
  neck, a hooked yellow beak, the face a mosaic of pale and dark scales;
- the fore legs are long flat flippers, each an airfoil section carried along
  a path from inside the body (as the manta's wings, manta_ray.py), narrow at
  the arm, broad past the wrist, swept back to a point; the hind legs are
  short broad paddles;
- a short pointed tail.

Traced at a large green turtle's size, a carapace 1.0 m long (1.37 m from the
beak to the tail's tip), then built at SCALE to the voxel sea turtle's size.

The rest pose is the turtle hauled out: plastron 3 cm off the sand, the fore
flippers swept back and drooping to the sand, the hind paddles flat behind.
The sheet draws it swimming, with the fore flippers down and back; its side
REFS entry passes that stroke to build() (`fore=`).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
from tortoise import orient  # noqa: E402

NAME = "sea_turtle"
TITLE = "Green sea turtle"
GAME_CREATURE = "sea_turtle"
# The voxel sea turtle is 1.50 m from the head to the tail's tip, 1.81 m across
# the flippers and 0.60 m tall (its shell about 0.96 m long and 0.77 m wide, a
# tall ellipsoid). The trace is 1.37 m long with a 1.0 m carapace: 1.09 matches
# the length (1.50 m) and leaves the shell 1.09 m long and 0.56 m to its top,
# the sheet's lower, streamlined dome against the voxel one's 0.60.
SCALE = 1.09
HEAD_FOCUS = tuple(np.array([0.0, 0.32, -0.56]) * SCALE)
ORGANIC = 1.0

# The sheet's panels cut cleanly with --bg sat. Side: nose at x 27, the tail's
# tip at 975 (1.374 m, 1.449 mm a pixel), the plastron at row 346 put 3 cm up.
# Top: drawn at 2.04 mm a pixel with the head further out; its landmarks are
# the carapace's front and back (x 255 and 745), and only widths come from it.
FORE_SHEET = (26.0, 37.0, 0.0)  # the side panel's stroke: swept 26 deg back, 37 down
HIND_SHEET = (20.0, 10.0, 60.0)  # its hind paddles turned to show their faces
REFS = {
    "side": dict(image="refs/sea_turtle_sheet.jpeg", crop=(1500, 230, 2530, 740), nose_px=27, rump_px=975,
                 ground_px=367, nose_z=-0.70, length=1.374, bg="sat", build=dict(fore=FORE_SHEET, hind=HIND_SHEET)),
    "top": dict(image="refs/sea_turtle_sheet.jpeg", crop=(300, 820, 1140, 1480), nose_px=255, rump_px=745,
                mid_px=330, nose_z=-0.355, length=1.0, bg="sat", build=dict(fore=(-14.0, 12.0, 0.0))),
}

# ------------------------------------------------------------------ colours
# Medians over patches of the side and front panels.
LIGHT = rgb(136, 144, 86)      # the sunlit scutes
SHELL = rgb(112, 122, 70)      # the general olive
GOLD = rgb(128, 136, 74)       # yellow-green scutes
DEEP = rgb(88, 102, 62)        # the shaded, darker ones
TEAL = rgb(80, 96, 70)         # the blue-green ones down the back
MARGIN = rgb(104, 114, 70)     # the marginals round the rim
RIM_UNDER = rgb(72, 78, 50)    # under the rim
BRIDGE = rgb(160, 150, 94)     # the bridge, the plastron's side
PLASTRON = rgb(196, 182, 118)  # the pale yellow belly plates
SKIN = rgb(126, 134, 90)       # neck and flippers, green-grey
SKIN_PALE = rgb(190, 186, 132)  # the pale lines between the scales
SKIN_DARK = rgb(92, 104, 70)   # the dark scales on head and flippers
THROAT = rgb(168, 160, 106)    # under the jaw and neck
BEAK = rgb(204, 184, 106)      # the hooked yellow beak
EYE = rgb(22, 18, 14)
ACCENTS = [EYE]

SCUTE_TONES = ["LIGHT", "SHELL", "GOLD", "DEEP", "SHELL", "TEAL", "LIGHT", "DEEP"]
# how far the scale mosaic on head and flippers leans pale (0 none, 1 half the faces)
MOSAIC = 1.0


# ------------------------------------------------------------------ shell
# A height field over the plan, as the tortoise's. The plan (the marginals'
# top) is a table of half-widths along z from the top panel; the ridge and
# the rim's lower edge come from the side panel.

PLAN_Z = [-0.36, -0.35, -0.32, -0.27, -0.18, -0.10, -0.02, 0.06, 0.14, 0.22, 0.30, 0.38, 0.46, 0.53, 0.59, 0.645]
PLAN_HW = [0.0, 0.10, 0.20, 0.29, 0.347, 0.381, 0.404, 0.412, 0.414, 0.402, 0.380, 0.340, 0.283, 0.21, 0.12, 0.0]
FLARE = 1.035       # the rim's lower edge stands out this much past the marginals' top
DOME = 1.0          # the dome's height over the rim, a share (the pond turtle's is lower)
NARROW = 1.0        # the plan's width, a share
ZC = 0.14           # the plan's centre along z, which the flare spreads from

# the rim's lower edge along z (side panel): high over the neck, low along the flanks
RIM_Z = [-0.37, -0.34, -0.26, -0.07, 0.13, 0.36, 0.54, 0.62, 0.68]
RIM_Y = [0.36, 0.33, 0.24, 0.205, 0.19, 0.19, 0.205, 0.225, 0.23]
BAND_Z = [-0.37, -0.30, 0.0, 0.50, 0.66]
BAND_H = [0.035, 0.040, 0.045, 0.040, 0.020]
# the ridge, the side panel's top line, less the scutes' lift
TOP_Z = [-0.36, -0.30, -0.25, -0.16, -0.07, 0.04, 0.13, 0.25, 0.36, 0.48, 0.565, 0.645]
TOP_Y = [0.395, 0.42, 0.45, 0.48, 0.49, 0.50, 0.49, 0.455, 0.395, 0.315, 0.255, 0.235]
LIFT = 0.020  # how far a scute's centre stands off the dome

# The vertebral strip, right side, front to back (x, z): the corners between
# scutes and the scutes' lateral points, from the top panel (the tortoise's
# layout stretched to this plan; the first and last entries are the
# marginals' top on the midline).
STRIP = [(0.0, -0.33), (0.115, -0.25), (0.125, -0.14), (0.165, -0.04), (0.135, 0.06), (0.170, 0.155),
         (0.135, 0.25), (0.160, 0.34), (0.115, 0.43), (0.085, 0.52), (0.0, 0.60)]


def rim_y(z):
    return float(np.interp(z, RIM_Z, RIM_Y))


def band_h(z):
    return float(np.interp(z, BAND_Z, BAND_H))


def plan_hw(z):
    return float(np.interp(z, PLAN_Z, PLAN_HW)) * NARROW


def arch(u):
    """The dome's cross-section, 1 on the ridge, 0 at the marginals' top:
    flatter than the tortoise's, a low broad back falling to the rim."""
    u = min(max(u, 0.0), 1.0)
    return (1.0 - u ** 2.0) ** 0.62


def dome_y(x, z):
    r2 = rim_y(z) + band_h(z)
    hw = max(plan_hw(z), 1e-4)
    top = float(np.interp(z, TOP_Z, TOP_Y))
    top = r2 + (top - r2) * DOME
    return r2 + (top - r2) * arch(abs(x) / hw)


def dome_pt(x, z, lift=0.0):
    p = np.array([x, dome_y(x, z), z])
    if lift:
        e = 0.004
        gx = (dome_y(x + e, z) - dome_y(x - e, z)) / (2 * e)
        gz = (dome_y(x, z + e) - dome_y(x, z - e)) / (2 * e)
        p = p + unit(np.array([-gx, 1.0, -gz])) * lift
    return p


def plan_ring(n):
    """n points round the plan at equal steps along it: 0 at the front on the
    midline, down the right side (+x) to n/2 at the back, then the left."""
    z = np.linspace(PLAN_Z[0], PLAN_Z[-1], 2001)
    x = np.array([plan_hw(q) for q in z])
    arc = np.concatenate([[0.0], np.cumsum(np.hypot(np.diff(x), np.diff(z)))])
    want = np.linspace(0.0, arc[-1], n // 2 + 1)
    right = list(zip(np.interp(want, arc, x), np.interp(want, arc, z)))
    left = [(-a, b) for a, b in reversed(right[1:-1])]
    return right + left


def scute_tone(key):
    names = SCUTE_TONES
    h = hash3(np.array([0.0, 1.7 * key + 0.3, 0.9 * key - 2.1]))
    return globals()[names[int((h + 1) * 0.5 * len(names)) % len(names)]]


def carapace(m, level):
    """Marginals round the rim, four costals a side and five vertebrals, each
    a low pyramid from a raised centre; under the rim, closed inside."""
    n = 16
    plan = plan_ring(n)
    V, T, C = [], [], []

    def add(p):
        V.append(np.asarray(p, float))
        return len(V) - 1

    r2 = [add(dome_pt(x, z)) for x, z in plan]
    r1 = []
    for x, z in plan:
        fx, fz = x * FLARE, ZC + (z - ZC) * FLARE
        r1.append(add((fx, rim_y(fz), fz)))
    if level == 0:
        r0 = []
        for x, z in plan:
            fx, fz = x * FLARE * 0.93, ZC + (z - ZC) * FLARE * 0.95
            r0.append(add((fx, rim_y(fz) + 0.025, fz)))
        under = r0
    else:
        under = r1
    centre = add((0.0, 0.26, ZC))
    sr = [add(dome_pt(x, z)) for x, z in STRIP[1:-1]]
    sl = [add(dome_pt(-x, z)) for x, z in STRIP[1:-1]]
    tip_f, tip_r = r2[0], r2[n // 2]
    m1, b1, m2, b2, m3, b3, m4, b4, m5 = range(9)

    def poly_fan(poly, col, lift):
        P = np.array([V[i] for i in poly])
        if level == 0:
            c = add(dome_pt(P[:, 0].mean(), P[:, 2].mean(), lift))
            for k in range(len(poly)):
                T.append((c, poly[k], poly[(k + 1) % len(poly)]))
                C.append(col)
        else:
            for k in range(1, len(poly) - 1):
                T.append((poly[0], poly[k], poly[k + 1]))
                C.append(col)

    for side, s in ((1, sr), (-1, sl)):
        ring = r2 if side > 0 else [r2[0]] + r2[:0:-1]
        costals = [
            [ring[0], ring[1], ring[2], s[m2], s[b1], s[m1]],
            [ring[2], ring[3], ring[4], s[m3], s[b2], s[m2]],
            [ring[4], ring[5], ring[6], s[m4], s[b3], s[m3]],
            [ring[6], ring[7], ring[8], s[m5], s[b4], s[m4]],
        ]
        for k, poly in enumerate(costals):
            poly_fan(poly, scute_tone(10 + k), LIFT)
    vertebrals = [
        [tip_f, sr[m1], sr[b1], sl[b1], sl[m1]],
        [sr[b1], sr[m2], sr[b2], sl[b2], sl[m2], sl[b1]],
        [sr[b2], sr[m3], sr[b3], sl[b3], sl[m3], sl[b2]],
        [sr[b3], sr[m4], sr[b4], sl[b4], sl[m4], sl[b3]],
        [sr[b4], sr[m5], tip_r, sl[m5], sl[b4]],
    ]
    for k, poly in enumerate(vertebrals):
        poly_fan(poly, scute_tone(20 + k), LIFT * 0.45)
    for j in range(n):
        q = (j + 1) % n
        mid = 0.5 * (V[r1[j]] + V[r1[q]])
        col = mix(MARGIN, DEEP, 0.30 + 0.35 * hash3(mid * 5.1))
        T += [(r1[j], r1[q], r2[q]), (r1[j], r2[q], r2[j])]
        C += [col, col]
        if level == 0:
            T += [(r0[j], r0[q], r1[q]), (r0[j], r1[q], r1[j])]
            C += [RIM_UNDER, RIM_UNDER]
        T.append((centre, under[j], under[q]))
        C.append(RIM_UNDER)
    V = np.array(V)
    T = orient(T)
    C = [np.clip(c * (1 + 0.10 * hash3(V[t].mean(0) * 3.3)), 0, 1) for c, t in zip(C, T)]
    m.add(V, T, C)


# ------------------------------------------------------------------ body under the shell
# (z, top inside the dome, plastron, half-width). The side panel's yellow
# bridge runs from the rim's lower edge down to the plastron 3 cm off the
# ground; the front panel's plastron is 0.47 m across near its bottom.

BODY = [
    (-0.34, 0.33, 0.15, 0.20),
    (-0.24, 0.38, 0.055, 0.31),
    (0.18, 0.40, 0.030, 0.355),
    (0.44, 0.30, 0.070, 0.27),
    (0.58, 0.23, 0.140, 0.12),
]


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4)]
    rings = []
    for z, top, bot, w in rows:
        side = rim_y(z) - 0.03
        top = min(top, dome_y(0.0, z) - 0.05, dome_y(0.75 * w, z) + 0.0)  # kept under a lower dome (the pond turtle's)
        if level == 0:
            half = [(0.0, top), (0.75 * w, top - 0.03), (w, side), (0.78 * w, bot + 0.012), (0.0, bot)]
        else:
            half = [(0.0, top), (w, side), (0.0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))

    def col(c, i, j):
        x, y, z = c
        if y < 0.10 and abs(x) < 0.30:
            return PLASTRON * (1 + 0.06 * hash3(c * 9.1))
        if -0.26 < z < 0.46:
            return BRIDGE
        return SKIN

    skin(m, rings, col, start="flat", end="flat", jitter=0.0, seed=4, organic=0.5 * ORGANIC)


# ------------------------------------------------------------------ head and neck
# One skin from inside the shell's front opening along the neck to the beak,
# rows square to a near-level line (side panel's columns, top and front
# panels' widths). Each row: centre, half-width, height above and below.

NECK_HEAD = [
    ((0.0, 0.265, -0.27), 0.105, 0.085, 0.095),  # the neck's root inside the opening
    ((0.0, 0.285, -0.37), 0.112, 0.095, 0.110),  # leaving the shell
    ((0.0, 0.300, -0.44), 0.118, 0.104, 0.104),  # the back of the head
    ((0.0, 0.307, -0.47), 0.122, 0.106, 0.105),
    ((0.0, 0.312, -0.51), 0.124, 0.107, 0.104),  # the cheeks, widest
    ((0.0, 0.316, -0.555), 0.117, 0.101, 0.100),  # the eyes
    ((0.0, 0.314, -0.595), 0.106, 0.095, 0.090),
    ((0.0, 0.310, -0.632), 0.090, 0.084, 0.076),
    ((0.0, 0.300, -0.665), 0.068, 0.066, 0.056),  # the beak
]
NOSE_TIP = np.array([0.0, 0.288, -0.702])  # the hook of the upper beak
HEAD_FAR = (0, 1, 4, 6, 8)
EYE_Z = -0.585
EYE_Y = 0.352
EYE_R = (0.030, 0.020)  # the almond's half-length and half-height
HEAD_BACK = np.array([0.0, 0.300, -0.44])
HEAD_NOSE = np.array([0.0, 0.288, -0.702])
EYE_S = (HEAD_BACK[2] - EYE_Z) / (HEAD_BACK[2] - HEAD_NOSE[2])
EYE_UP = EYE_Y - (HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * EYE_S)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, level):
    if level == 0:
        return [(0.0, a), (0.48 * w, 0.95 * a), (0.86 * w, 0.62 * a), (w, 0.0), (0.80 * w, -0.62 * b),
                (0.42 * w, -0.94 * b), (0.0, -b)]
    return [(0.0, a), (w, 0.0), (0.0, -b)]


def mosaic(c, dark, pale, share=0.32):
    """The scale pattern: pale lines between dark plates, by place, so a face
    takes one or the other (the sheet paints a net of pale lines)."""
    h = hash3(np.asarray(c) * 23.0 + 1.3)
    if h > 1.0 - 2.0 * share * MOSAIC:
        return mix(pale, dark, 0.25 + 0.2 * h)
    return dark * (1 + 0.07 * h)


def head_colour(c):
    x, y, z = c
    if z < -0.645 or (z < -0.60 and y < 0.265):  # the beak, upper and lower
        return BEAK
    if z < -0.40:
        if y < 0.245:  # under the jaw
            return THROAT
        return mosaic(c, SKIN_DARK, SKIN_PALE, 0.36)
    # the neck: pale underneath, grey-green above
    return mix(SKIN, THROAT, smooth(0.30, 0.22, y))


def neck_head(m, level):
    rows = NECK_HEAD if level == 0 else [NECK_HEAD[i] for i in HEAD_FAR]
    path = [np.array(p) for p, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(w, a, b, level))) for p, (t, u, v), (_, w, a, b) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: head_colour(c), start="flat", end=NOSE_TIP, jitter=0.002 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    V, T, C = tmp.arrays()
    m.add(V, T, C)

    # Eyes: a dark faceted almond seated by a ray straight in from the side,
    # then turned a little forward and up, so they show from the front as the
    # sheet's front panel paints them
    for side in (-1, 1):
        c, n = surface_hit(V, T, np.array([0.4 * side, EYE_Y, EYE_Z]), np.array([-1.0 * side, 0.0, 0.0]))
        if c is None:
            continue
        look = unit(n * 0.8 + np.array([0.0, 0.10, -0.40]))
        tt = unit(np.array([0.0, 0.0, -1.0]) - look * (-look[2]))
        vv = unit(np.cross(look, tt))
        if vv[1] < 0:
            vv = -vv
        k = 6 if level == 0 else 4
        ring = []
        for q in range(k):
            a = 2 * math.pi * q / k
            p = c + tt * EYE_R[0] * math.cos(a) + vv * EYE_R[1] * math.sin(a)
            h, _ = surface_hit(V, T, p + look * 0.1, -look)
            ring.append((p if h is None else h) + look * 0.003)
        skin(m, [np.array(ring)], lambda *_: EYE, start=c - look * 0.012, end=c + look * 0.008)


# ------------------------------------------------------------------ flippers
# Each a skin of airfoil sections carried out along its span, as the manta's
# wings. Built in the flipper's own frame (s out along the span, c toward the
# leading edge, t through the blade), then laid in place by a sweep back, a
# droop and a twist about the span, from a root inside the body.
# Stations: (s, leading edge, trailing edge, thickness, curve back of the
# span line). Fore from the top panel's planform (narrow at the arm, broad
# past the wrist, tapering to a point swept back), hind from its paddles.

FORE = [
    (0.00, 0.050, 0.050, 0.075, 0.0),
    (0.14, 0.058, 0.058, 0.060, -0.03),
    (0.30, 0.065, 0.090, 0.040, -0.035),
    (0.48, 0.062, 0.098, 0.030, 0.025),
    (0.57, 0.056, 0.092, 0.026, 0.055),
    (0.66, 0.046, 0.076, 0.021, 0.095),
    (0.73, 0.034, 0.055, 0.016, 0.135),
]
FORE_TIP = (0.79, 0.18)  # span and how far back of the span line the point is
FORE_FAR = (0, 2, 3, 5)
FORE_ROOT = (0.19, 0.22, -0.27)
FORE_REST = (31.0, 15.0, -8.0)  # sweep back, droop, twist (leading edge up), degrees

HIND = [
    (0.00, 0.045, 0.045, 0.060, 0.0),
    (0.10, 0.050, 0.050, 0.045, 0.0),
    (0.20, 0.080, 0.085, 0.024, 0.0),
    (0.31, 0.092, 0.080, 0.016, 0.01),
]
HIND_TIP = (0.37, 0.0)
HIND_FAR = (0, 2, 3)
HIND_ROOT = (0.15, 0.14, 0.40)
HIND_REST = (52.0, 16.0, 0.0)


def flipper_frame(sweep, droop, twist):
    """The span, chord and thickness directions of a right-side flipper
    (+x): out, swept back `sweep` and down `droop`, turned `twist` about
    the span (leading edge up)."""
    w, d, tw = (math.radians(a) for a in (sweep, droop, twist))
    es = np.array([math.cos(d) * math.cos(w), -math.sin(d), math.cos(d) * math.sin(w)])
    ec = unit(np.array([math.sin(w), 0.0, -math.cos(w)]))  # toward the leading edge, level
    et = unit(np.cross(ec, es))
    if et[1] < 0:
        et = -et
    ec2 = ec * math.cos(tw) + et * math.sin(tw)
    et2 = et * math.cos(tw) - ec * math.sin(tw)
    return es, ec2, et2


def flipper(m, level, side, fore, pose=None):
    rows = FORE if fore else HIND
    keep = FORE_FAR if fore else HIND_FAR
    if level:
        rows = [rows[i] for i in keep]
    tip_s, tip_back = FORE_TIP if fore else HIND_TIP
    root = np.array(FORE_ROOT if fore else HIND_ROOT)
    es, ec, et = flipper_frame(*(pose or (FORE_REST if fore else HIND_REST)))
    mir = np.array([side, 1.0, 1.0])

    def at(s, c, t):
        return (root + es * s + ec * c + et * t) * mir

    rings = []
    for s, le, te, th, back in rows:
        c0 = -back
        mid = c0 + (le - te) * 0.5 + 0.1 * (le + te)  # thickest ahead of the chord's middle
        if level == 0:
            pts = [(c0 + le, 0.0), (mid + 0.35 * le, 0.5 * th), (mid - 0.45 * te, 0.42 * th), (c0 - te, 0.0),
                   (mid - 0.45 * te, -0.40 * th), (mid + 0.35 * le, -0.45 * th)]
        else:
            pts = [(c0 + le, 0.0), (mid, 0.5 * th), (c0 - te, 0.0), (mid, -0.5 * th)]
        rings.append(np.array([at(s, c, t) for c, t in pts]))
    tip = at(tip_s, -tip_back, 0.0)
    n = len(rows)

    def col(c, i, j):
        if i == 0:
            return SKIN
        under = (j >= 4) if level == 0 else (j >= 2)
        base = mosaic(c, SKIN, SKIN_PALE, 0.30)
        if under:
            base = mix(base, THROAT, 0.35)
        if i >= n - 1:  # the tip, darker, as the sheet's
            base = base * 0.9
        return base * (1 + 0.05 * hash3(c * 4.1))

    skin(m, rings, col, start="flat", end=tip, jitter=0.0, seed=3 + side)


# ------------------------------------------------------------------ tail

TAIL = [((0.0, 0.17, 0.52), 0.045, 0.035), ((0.0, 0.17, 0.60), 0.032, 0.022)]
TAIL_TIP = (0.0, 0.165, 0.69)


def tail(m, level):
    path = [np.array(p) for p, *_ in TAIL]
    fr = path_frames(path + [np.array(TAIL_TIP)], flip_up=False)
    rings = [place(p, u, v, poly(4, w, h, math.pi / 4)) for p, (t, u, v), (_, w, h) in zip(path, fr, TAIL)]
    skin(m, rings, lambda c, *_: SKIN, start="flat", end=TAIL_TIP)


# ------------------------------------------------------------------ rig
# The sea turtle's rig (library/creatures/sea_turtle.json "rig", a sprawler):
# body, head, four one-bone legs, tail. Joints at the traced size (build()
# applies SCALE); blends in the game's metres, scaled here (export.py reads
# them on the scaled model).
# swim.rs swims it: each fore flipper turns about its joint, yaw +-0.35 and
# roll +-0.6 rad, the hind pair yaw back 0.5. The joints sit at the shoulder
# and hip, where the flipper's arm leaves the body under the rim.
# Hiding (motors.rs `retract`) pulls the head 0.75 of the way to the body's
# joint and folds the flippers back under the rim: the body's joint low and
# back draws the beak in under the shell's front.

BODY_JOINT = (0.0, 0.12, 0.25)
HEAD_JOINT = (0.0, 0.27, -0.31)
BONES = [
    ("body", None, BODY_JOINT, 0.0),
    ("head", "body", HEAD_JOINT, 0.14),
    ("leg_fl", "body", (-0.235, 0.215, -0.25), 0.07),
    ("leg_fr", "body", (0.235, 0.215, -0.25), 0.07),
    ("leg_hl", "body", (-0.20, 0.14, 0.41), 0.05),
    ("leg_hr", "body", (0.20, 0.14, 0.41), 0.05),
    ("tail", "body", (0.0, 0.17, 0.53), 0.03),
]
BONES = [(b, p, j, L * SCALE) for b, p, j, L in BONES]
# hiding and swimming need no graze numbers; it feeds by tipping its head
FEED = {"feed_head": 0.65, "feed_crouch": 0.0}

RANGES = {}
TAGS = []
JOINTS = {}


def turn_head(V, a0, a1, deg):
    pivot = np.array(HEAD_JOINT)
    out = V.copy()
    for i in range(a0, a1):
        p = V[i]
        share = smooth(0.0, 0.20, np.linalg.norm((p - pivot)[1:]))
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=20.0, rest=False, fore=None, hind=None):
    """fore / hind: (sweep, droop, twist) in degrees for the flippers, the
    rest pose's when None (the REFS pass the sheet's stroke)."""
    if rest:
        head_turn, fore, hind = 0.0, None, None
    m = Model()
    marks = [("carapace", "body", carapace, ()), ("body", "body", body, ()), ("head", "head", neck_head, ())]
    marks += [("fore_l", "leg_fl", flipper, (-1, True, fore)), ("fore_r", "leg_fr", flipper, (1, True, fore)),
              ("hind_l", "leg_hl", flipper, (-1, False, hind)), ("hind_r", "leg_hr", flipper, (1, False, hind)),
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
