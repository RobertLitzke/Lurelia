"""Land tortoise, traced from refs/tortoise_sheet.jpeg (the user's four-view sheet).

The first animal with a shell. Module plumbing from the skunk (skunk.py);
everything else is new. Traced at a large land tortoise's size, 1.40 m from
the nose of the outstretched head to the back of the carapace (a carapace a
metre long and 0.77 m to the top of the dome), then built at SCALE to the
voxel tortoise's size.

Parts, each its own skin:

- the carapace (`body`, rigid with the body): a dome laid over a height
  field traced from the side and top panels, its rim a ring of marginal
  scutes with a flared lower edge, and inside the rim five vertebral and
  four costal scutes a side, each a low pyramid from a raised centre, so the
  scutes read as painted facets, as on the sheet;
- the body under it (`body`): plastron, bridge and the skin that fills the
  front and back openings;
- head and neck, one skin tagged `head` with a long blend, the joint at the
  neck's root in the shell's front opening, so the neck bends out of the
  shell when it grazes;
- four stumpy, elephantine legs splayed from under the rim, scaly in front;
- a short tail.

The game's tortoise is a `sprawler` with no neck bone: body, head, four
one-bone legs and a tail. When it hides (motors.rs `retract`) the head's
joint is pulled 0.75 of the way to the body's joint, the legs' 0.6 and the
tail's 0.5, every bone straightened and the root let down 0.4 of the hip
height. The body's joint is put low and back in the shell so that pull draws
the whole raised head and neck in under the dome (see BONES).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "tortoise"
TITLE = "Land tortoise"
GAME_CREATURE = "tortoise"  # the library creature compare.py sets it against
# Traced at a giant tortoise's size (a 1.0 m carapace). The voxel tortoise
# is 0.70 m nose to tail and 0.31 m tall, its shell about 0.48 m long and
# 0.39 m wide. 0.48 matches the length and the shell's length (0.69 m and
# 0.48 m); the sheet's longer legs and raised head make it 0.37 m to the
# top of the shell and 0.39 m to the head, against 0.31.
SCALE = 0.48
HEAD_FOCUS = tuple(np.array([0.0, 0.70, -0.75]) * SCALE)  # where views.py and compare.py aim their head shots
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
# The sheet is 2720x1530; its backdrop is grey and the animal saturated, so
# --bg sat cuts every panel. The top panel is drawn at 0.88 of the side
# panel's scale with a longer neck, so its landmarks are the shell's front
# and back, and only the shell's widths are taken from it.
REFS = {
    "side": dict(image="refs/tortoise_sheet.jpeg", crop=(1440, 150, 2540, 800), nose_px=40, rump_px=1030,
                 ground_px=622, nose_z=-0.898, length=1.40, bg="sat"),
    "top": dict(image="refs/tortoise_sheet.jpeg", crop=(180, 880, 1220, 1440), nose_px=322, rump_px=945,
                mid_px=281, nose_z=-0.502, length=1.004, bg="sat"),
}

# Medians over patches of the side panel
SHELL = rgb(156, 121, 80)       # the scutes' general tan
GOLD = rgb(178, 142, 90)        # the light, gold scutes
OLIVE = rgb(136, 118, 80)       # the olive-tinted ones
UMBER = rgb(118, 88, 62)       # the darker ones
MARGIN = rgb(116, 85, 58)       # the marginals round the rim
RIM_UNDER = rgb(92, 75, 62)     # under the rim, in shadow
BRIDGE = rgb(112, 92, 68)       # the bridge between the legs
PLASTRON = rgb(178, 150, 106)   # the belly plate
SKIN = rgb(168, 132, 86)        # neck and legs
SKIN_LIGHT = rgb(200, 166, 118)  # the face and the top of the head
SKIN_DARK = rgb(124, 94, 66)    # inner legs, the openings
SCALE_COL = rgb(176, 140, 96)   # the big scales down the front of the fore legs
FOOT = rgb(136, 102, 72)
CLAW = rgb(88, 70, 56)
BEAK = rgb(146, 118, 84)
EYE = rgb(26, 18, 14)
ACCENTS = [EYE, CLAW]  # export.py keeps these exact, out of the coat's k-means

# the scutes' colours, picked by a hash per scute
SCUTE_TONES = ["GOLD", "SHELL", "OLIVE", "UMBER", "GOLD", "SHELL"]


# ------------------------------------------------------------------ shell
# The carapace is a height field over its plan. The plan (the top of the
# marginals) is a superellipse from the top panel; the ridge, the rim's
# lower edge and the marginals' height come from the side panel.

PLAN_W = 0.372      # half-width of the marginals' top
PLAN_FRONT = -0.50  # z of the marginals' top at the front and back
PLAN_REAR = 0.49
PLAN_N = 2.6        # superellipse exponent behind the widest point: fuller than an ellipse
PLAN_NF = 2.2       # and ahead of it, where the top panel's shell is rounder
FLARE = 1.045       # the rim's lower edge stands out this much past the marginals' top
DOME = 1.0          # the dome's height over the rim, a share (desert tortoise: taller)
NARROW = 1.0        # the plan's width, a share (desert tortoise: narrower)

# the rim's lower edge along z (side panel): high over the neck, low at the flanks
RIM_Z = [-0.56, -0.50, -0.42, -0.32, -0.10, 0.18, 0.32, 0.43, 0.54]
RIM_Y = [0.455, 0.45, 0.37, 0.275, 0.235, 0.24, 0.29, 0.335, 0.36]
# the marginals' height (rim's lower edge to their top)
BAND_Z = [-0.56, -0.46, -0.36, 0.0, 0.40, 0.54]
BAND_H = [0.125, 0.11, 0.08, 0.075, 0.08, 0.08]
# the ridge, the side panel's top line, less the scutes' lift
TOP_Z = [-0.52, -0.46, -0.42, -0.38, -0.34, -0.28, -0.22, -0.17, -0.10, 0.0, 0.05, 0.10, 0.15, 0.20,
         0.25, 0.29, 0.33, 0.37, 0.41, 0.45, 0.51]
TOP_Y = [0.565, 0.585, 0.60, 0.63, 0.66, 0.69, 0.73, 0.752, 0.756, 0.762, 0.76, 0.742, 0.719, 0.704,
         0.674, 0.637, 0.60, 0.565, 0.51, 0.445, 0.44]
LIFT = 0.028  # how far a scute's centre stands off the dome
INNER = 0.70  # near level: a scute's plate, this share of the way from its centre to its seams
SEAM_K = 0.62  # the growth ring round the plate, this much of the scute's colour

# The vertebral scutes' strip, right side, front to back (x, z): the
# corners between scutes (b) and the scutes' lateral points (m) where the
# costals' seams meet them. Its ends are the marginals' top on the midline
# (the first and last entries are only for reference).
STRIP = [(0.0, -0.425), (0.120, -0.350), (0.140, -0.255), (0.180, -0.160), (0.148, -0.070), (0.184, 0.015),
         (0.148, 0.100), (0.180, 0.185), (0.138, 0.270), (0.112, 0.350), (0.0, 0.420)]


def rim_y(z):
    return float(np.interp(z, RIM_Z, RIM_Y))


def band_h(z):
    return float(np.interp(z, BAND_Z, BAND_H))


def plan_hw(z):
    """The plan's half-width at z (the marginals' top)."""
    a = -PLAN_FRONT if z < 0 else PLAN_REAR
    t = min(abs(z) / a, 1.0)
    e = PLAN_NF if z < 0 else PLAN_N
    return PLAN_W * NARROW * max(1.0 - t ** e, 0.0) ** (1.0 / e)


def arch(u):
    """The dome's cross-section, 1 on the ridge, 0 at the marginals' top."""
    u = min(max(u, 0.0), 1.0)
    return (1.0 - u ** 2.4) ** 0.55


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
    """n points round the plan, at equal steps along it: 0 at the front on
    the midline, then down the right side (+x) to n/2 at the back."""
    t = np.linspace(0.0, math.pi, 2001)
    c, s = np.cos(t), np.sin(t)
    e = np.where(c >= 0, PLAN_NF, PLAN_N)
    x = PLAN_W * NARROW * np.abs(s) ** (2 / e)
    z = np.where(c >= 0, -abs(PLAN_FRONT) * np.abs(c) ** (2 / e), PLAN_REAR * np.abs(c) ** (2 / e))
    seg = np.hypot(np.diff(x), np.diff(z))
    arc = np.concatenate([[0.0], np.cumsum(seg)])
    want = np.linspace(0.0, arc[-1], n // 2 + 1)
    xs, zs = np.interp(want, arc, x), np.interp(want, arc, z)
    right = list(zip(xs, zs))
    left = [(-x, z) for x, z in reversed(right[1:-1])]
    return right + left


def orient(T):
    """Wind every triangle of a closed mesh the same way as its neighbours
    (Model.add then turns the whole outward)."""
    T = [list(t) for t in T]
    edges = {}
    for i, t in enumerate(T):
        for k in range(3):
            a, b = t[k], t[(k + 1) % 3]
            edges.setdefault((min(a, b), max(a, b)), []).append(i)
    done = [False] * len(T)
    for s in range(len(T)):
        if done[s]:
            continue
        done[s] = True
        stack = [s]
        while stack:
            i = stack.pop()
            t = T[i]
            for k in range(3):
                a, b = t[k], t[(k + 1) % 3]
                for j in edges[(min(a, b), max(a, b))]:
                    if done[j]:
                        continue
                    u = T[j]
                    # a neighbour wound alike runs the shared edge the other way
                    same = any(u[q] == a and u[(q + 1) % 3] == b for q in range(3))
                    if same:
                        T[j] = [u[0], u[2], u[1]]
                    done[j] = True
                    stack.append(j)
    return np.array(T, int)


def scute_tone(key):
    names = SCUTE_TONES
    h = hash3(np.array([0.0, 1.7 * key + 0.3, 0.9 * key - 2.1]))
    return globals()[names[int((h + 1) * 0.5 * len(names)) % len(names)]]


def carapace(m, level):
    """The domed shell: marginals round the rim, four costals a side and five
    vertebrals, each a low pyramid; then under the rim, closed inside."""
    n = 16
    plan = plan_ring(n)
    zc = -0.005
    V, T, C = [], [], []

    def add(p):
        V.append(np.asarray(p, float))
        return len(V) - 1

    r2 = [add(dome_pt(x, z)) for x, z in plan]
    r1 = []
    for x, z in plan:
        fx, fz = x * FLARE, zc + (z - zc) * FLARE
        r1.append(add((fx, rim_y(fz), fz)))
    if level == 0:
        r0 = []
        for x, z in plan:
            fx, fz = x * FLARE * 0.92, zc + (z - zc) * FLARE * 0.92
            r0.append(add((fx, rim_y(fz) + 0.035, fz)))
        under = r0
    else:
        under = r1
    centre = add((0.0, 0.34, zc))
    # the strip: right side, then its mirror; the tips shared
    sr = [add(dome_pt(x, z)) for x, z in STRIP[1:-1]]
    sl = [add(dome_pt(-x, z)) for x, z in STRIP[1:-1]]
    tip_f, tip_r = r2[0], r2[n // 2]  # the vertebrals run out to the marginals, front and back
    m1, b1, m2, b2, m3, b3, m4, b4, m5 = range(9)

    def poly_fan(poly, col, lift, inner=False):
        P = np.array([V[i] for i in poly])
        if level == 0:
            cx, cz = P[:, 0].mean(), P[:, 2].mean()
            c = add(dome_pt(cx, cz, lift))
            k_ = len(poly)
            if inner:
                # a ring inside the seams, near the centre's height: the scute
                # rounds over from a bevelled rim instead of rising to a point
                ins = [add(dome_pt(cx + (P[k, 0] - cx) * INNER, cz + (P[k, 2] - cz) * INNER, lift * 0.66))
                       for k in range(k_)]
                for k in range(k_):
                    q = (k + 1) % k_
                    # the rim's quad split on its shorter diagonal, or a seam nearly in line
                    # with the centre leaves a sliver
                    if np.linalg.norm(V[ins[k]] - V[poly[q]]) <= np.linalg.norm(V[poly[k]] - V[ins[q]]):
                        T.extend([(c, ins[k], ins[q]), (ins[k], poly[k], poly[q]), (ins[k], poly[q], ins[q])])
                    else:
                        T.extend([(c, ins[k], ins[q]), (ins[k], poly[k], ins[q]), (poly[k], poly[q], ins[q])])
                    C.extend([col, col * SEAM_K, col * SEAM_K])
                return
            for k in range(k_):
                T.append((c, poly[k], poly[(k + 1) % k_]))
                C.append(col)
        else:  # far: a flat fan from the first corner
            for k in range(1, len(poly) - 1):
                T.append((poly[0], poly[k], poly[k + 1]))
                C.append(col)

    for side, s in ((1, sr), (-1, sl)):
        ring = r2 if side > 0 else [r2[0]] + r2[:0:-1]  # left side runs front to back too
        costals = [
            [ring[0], ring[1], ring[2], s[m2], s[b1], s[m1]],
            [ring[2], ring[3], ring[4], s[m3], s[b2], s[m2]],
            [ring[4], ring[5], ring[6], s[m4], s[b3], s[m3]],
            [ring[6], ring[7], ring[8], s[m5], s[b4], s[m4]],
        ]
        for k, poly in enumerate(costals):
            poly_fan(poly, scute_tone(10 + k), LIFT, inner=True)
    vertebrals = [
        [tip_f, sr[m1], sr[b1], sl[b1], sl[m1]],
        [sr[b1], sr[m2], sr[b2], sl[b2], sl[m2], sl[b1]],
        [sr[b2], sr[m3], sr[b3], sl[b3], sl[m3], sl[b2]],
        [sr[b3], sr[m4], sr[b4], sl[b4], sl[m4], sl[b3]],
        [sr[b4], sr[m5], tip_r, sl[m5], sl[b4]],
    ]
    for k, poly in enumerate(vertebrals):
        poly_fan(poly, scute_tone(20 + k), LIFT * 0.45, inner=True)  # lower: higher, they spiked the ridge
    # the marginals, alternating a little in tone, and under the rim
    for j in range(n):
        q = (j + 1) % n
        mid = 0.5 * (V[r1[j]] + V[r1[q]])
        col = mix(MARGIN, UMBER, 0.35 + 0.35 * hash3(mid * 5.1))
        T += [(r1[j], r1[q], r2[q]), (r1[j], r2[q], r2[j])]
        C += [col, col]
        if level == 0:
            T += [(r0[j], r0[q], r1[q]), (r0[j], r1[q], r1[j])]
            C += [RIM_UNDER, RIM_UNDER]
        T.append((centre, under[j], under[q]))
        C.append(RIM_UNDER)
    V = np.array(V)
    T = orient(T)
    tone = 0.10
    C = [np.clip(c * (1 + tone * hash3(V[t].mean(0) * 3.3)), 0, 1) for c, t in zip(C, T)]
    m.add(V, T, C)


# ------------------------------------------------------------------ body under the shell

BODY = [  # z, top (inside the dome), plastron, half-width
    (-0.455, 0.47, 0.28, 0.20),
    (-0.30, 0.50, 0.205, 0.30),
    (0.20, 0.50, 0.195, 0.30),
    (0.415, 0.44, 0.25, 0.20),
]


def body(m, level):
    rows = BODY
    rings = []
    for z, top, bot, w in rows:
        if level == 0:
            half = [(0.0, top), (0.75 * w, top - 0.02), (w, bot + 0.085), (0.80 * w, bot + 0.005), (0.0, bot)]
        else:
            half = [(0.0, top), (w, bot + 0.085), (0.0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))

    def col(c, i, j):
        x, y, z = c
        if y < 0.215 and abs(x) < 0.26:
            return PLASTRON
        if -0.28 < z < 0.20:
            return BRIDGE
        return SKIN_DARK

    skin(m, rings, col, start="flat", end="flat", jitter=0.0, seed=4)


# ------------------------------------------------------------------ head and neck
# One skin from inside the shell's front opening up the neck to the nose:
# rings square to the neck's slope (about 55 degrees up), then level along
# the head. Each row: centre, half-width, height above and below the line.

NECK_HEAD = [
    ((0.0, 0.385, -0.400), 0.074, 0.070, 0.074),  # the neck's root, inside the opening
    ((0.0, 0.490, -0.540), 0.086, 0.078, 0.098),  # leaving the shell: folds of loose skin
    ((0.0, 0.620, -0.625), 0.074, 0.068, 0.078),
    ((0.0, 0.735, -0.700), 0.080, 0.070, 0.086),  # the back of the head
    ((0.0, 0.752, -0.769), 0.092, 0.068, 0.088),  # cheeks, the widest
    ((0.0, 0.758, -0.829), 0.074, 0.052, 0.072),
    ((0.0, 0.763, -0.874), 0.050, 0.033, 0.048),  # the blunt snout
]
NOSE_TIP = np.array([0.0, 0.752, -0.905])
FIRST_HEAD_ROW = 3  # rows from here on are the head proper
EYE_Z = -0.806
EYE_Y = 0.775
# the head's line, for views.py's eye.png
HEAD_BACK = np.array([0.0, 0.735, -0.700])
HEAD_NOSE = np.array([0.0, 0.752, -0.905])
EYE_S = (HEAD_BACK[2] - EYE_Z) / (HEAD_BACK[2] - HEAD_NOSE[2])
EYE_UP = EYE_Y - (HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * EYE_S)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s



def head_half(w, a, b, level):
    if level == 0:  # six points a side: a rounder skull and jaw than the far level's three
        return [(0.0, a), (0.62 * w, 0.90 * a), (0.96 * w, 0.42 * a), (0.94 * w, -0.32 * b), (0.58 * w, -0.88 * b),
                (0.0, -b)]
    return [(0.0, a), (w, 0.0), (0.0, -b)]


def head_colour(c):
    x, y, z = c
    if z < -0.70:  # the head
        if z < -0.866:
            return BEAK
        if y < 0.700:  # the jaw and throat, under the mouth line
            return SKIN
        return SKIN_LIGHT
    # the neck: lighter along the top, darker underneath
    return mix(SKIN, SKIN_DARK, 0.55 * smooth(0.0, -0.06, y - (0.385 + (z + 0.40) * -0.78)))


def neck_head(m, level):
    rows = NECK_HEAD if level == 0 else [NECK_HEAD[i] for i in (0, 1, 3, 4, 6)]
    path = [np.array(p) for p, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(w, a, b, level))) for p, (t, u, v), (_, w, a, b) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda c, *_: head_colour(c), start="flat", end=NOSE_TIP, jitter=0.002 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    V, T, C = tmp.arrays()
    m.add(V, T, C)

    # Eyes: a small dark faceted dome, seated by a ray straight in from the
    # side, looking a little forward
    HV, HT = V, T
    for side in (-1, 1):
        c, n = surface_hit(HV, HT, np.array([0.3 * side, EYE_Y, EYE_Z]), np.array([-1.0 * side, 0.0, 0.0]))
        if c is None:
            continue
        look = unit(n * 0.8 + np.array([0.0, 0.08, -0.45]))
        tt = unit(np.array([0.0, 0.0, -1.0]) - look * (-look[2]))
        vv = unit(np.cross(look, tt) * side)
        if vv[1] < 0:
            vv = -vv
        k = 5 if level == 0 else 4
        r = 0.020
        ring = []
        for q in range(k):
            a = 2 * math.pi * q / k + math.pi / 2
            ring.append(c + tt * r * 1.15 * math.cos(a) + vv * r * 0.85 * math.sin(a) + look * 0.002)
        skin(m, [np.array(ring)], lambda *_: EYE, start=c - look * 0.006, end=c + look * 0.009)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach,
# back reach. Columns splayed out from under the rim, the feet wide.

FORE = [
    (0.190, -0.380, 0.470, 0.080, 0.090, 0.090),  # inside the shell
    (0.262, -0.405, 0.330, 0.118, 0.130, 0.120),  # under the rim: the big scaly forearm
    (0.300, -0.415, 0.195, 0.108, 0.118, 0.106),  # the elbow, bowed out
    (0.292, -0.425, 0.080, 0.080, 0.084, 0.080),  # the wrist
    (0.294, -0.445, 0.022, 0.100, 0.108, 0.086),  # the foot, spreading
    (0.294, -0.445, 0.0, 0.096, 0.100, 0.082),    # the sole
]
HIND = [
    (0.190, 0.300, 0.430, 0.080, 0.080, 0.080),
    (0.252, 0.292, 0.290, 0.120, 0.135, 0.118),   # the thigh under the rim
    (0.282, 0.305, 0.170, 0.098, 0.106, 0.104),
    (0.276, 0.328, 0.072, 0.074, 0.076, 0.078),   # the ankle
    (0.280, 0.312, 0.022, 0.092, 0.106, 0.076),
    (0.280, 0.312, 0.0, 0.088, 0.098, 0.072),
]
FAR_LEG = (0, 1, 2, 3, 5)
CLAWS = (-0.62, -0.20, 0.22, 0.64)  # each claw's place round the foot's front, radians off straight ahead
CLAW_LEN = 0.052
FORE_STRIDE = 0.05   # the far fore stands this far back of the near one (side panel)
HIND_STRIDE = 0.16   # and the far hind this far forward of the near one


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in FAR_LEG]
    if rest:
        shift = 0.0
    elif fore:
        shift = 0.0 if side < 0 else FORE_STRIDE
    else:
        shift = 0.065 if side < 0 else 0.065 - HIND_STRIDE
    path = [np.array([x * side, y, z + shift * (1.0 - y / rows[0][2])]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + (math.pi / 2 if sides == 4 else 0.0)
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # the sole, flat on the ground
            ring = np.array([p + np.array([xx, 0.0, yy]) for xx, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        x, y, z = c
        if i >= n - 2 or y < 0.05:
            return FOOT
        if fore and z < path[1][2] - 0.02 and y < 0.34:
            # the big scales down the fore leg's front, in two tones
            return mix(SCALE_COL, SKIN, 0.5 + 0.5 * hash3(c * 21.0))
        return mix(SKIN_DARK, SKIN, smooth(0.15, 0.24, abs(x)))

    skin(m, rings, col, start=path[0] + UP * 0.01, end="flat", jitter=0.002 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    if level:
        return
    claws(m, side, path[-2], rows[-2])


def claws(m, side, foot, row):
    """Blunt claws round the front of a foot: its row and that row's point on the path."""
    _, _, _, w, f, _ = row
    for a in CLAWS:
        d = np.array([math.sin(a) * side, 0.0, -math.cos(a)])
        across = np.array([d[2], 0.0, -d[0]])
        root = foot + np.array([d[0] * w, 0.0, d[2] * f]) * 0.80
        tri = [root + UP * 0.016, root + across * 0.021 - UP * 0.021, root - across * 0.021 - UP * 0.021]
        skin(m, [np.array(tri)], lambda *_: CLAW, start=root - d * 0.03, end=root + d * CLAW_LEN - UP * 0.019)


TAIL = [((0.0, 0.300, 0.400), 0.050), ((0.0, 0.285, 0.475), 0.034), ((0.0, 0.255, 0.548), 0.0)]


def tail(m, level):
    path = [np.array(p) for p, _ in TAIL]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), (_, w) in zip(path[:-1], fr, TAIL)]
    skin(m, rings, lambda *_: SKIN, start="flat", end=tuple(path[-1]))


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

# The graze motor drops the head (no neck bone) by feed_head about its joint
# at the neck's root: 1.3 rad swings the raised neck down to put the beak on
# the grass well ahead of the fore feet.
FEED = {"feed_head": 1.3, "feed_crouch": 0.0}

# The game's rig (library/creatures/tortoise.json "rig"): body, head, four
# one-bone legs, tail; sea_turtle and hedgehog take it through `like`.
# Joints in metres at the traced size (build() applies SCALE), and the blend
# past each joint in the game's metres (export.py measures it on the scaled
# model; a form at another scale scales its blends itself).
# The body's joint sits low and back in the shell: hiding pulls the head 0.75
# of the way to it, so from here the outstretched head ends under the dome
# and the neck's root below the plastron (on the ground once the shell is let
# down), where a joint at the shell's middle left the nose out in front.
BODY_JOINT = (0.0, 0.08, 0.22)
HEAD_JOINT = (0.0, 0.32, -0.46)
BONES = [
    ("body", None, BODY_JOINT, 0.0),
    ("head", "body", HEAD_JOINT, 0.24),  # the long blend stretches the neck out of the shell
    ("leg_fl", "body", (-0.215, 0.40, -0.39), 0.06),
    ("leg_fr", "body", (0.215, 0.40, -0.39), 0.06),
    ("leg_hl", "body", (-0.215, 0.37, 0.30), 0.06),
    ("leg_hr", "body", (0.215, 0.37, 0.30), 0.06),
    ("tail", "body", (0.0, 0.29, 0.41), 0.03),
]


def turn_head(V, a0, a1, deg):
    """Turn the head about the neck's root, the neck by a share that grows
    along it, so it looks at something."""
    pivot = np.array(HEAD_JOINT)
    out = V.copy()
    for i in range(a0, a1):
        p = V[i]
        share = smooth(0.0, 0.32, np.linalg.norm((p - pivot)[1:]))
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=20.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("carapace", "body", carapace, ()), ("body", "body", body, ()), ("head", "head", neck_head, ())]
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
