"""Common raven, traced from refs/raven_sheet.jpeg (perched: front, side, top,
3/4) and refs/raven_flying_sheet.jpeg (spread: front, side in flight, top, 3/4).

From the starling (starling.py): the same wings, tilt and folded twins on the
starling's bird rig (the library raven is `like` starling at 2.1): body, head,
two-bone wings, a tail and two one-bone legs, no neck bone. The rest pose is
the bird perched, feet on y = 0, traced from the perched side view, whose body
leans head-up about 0.40 rad. FEED sets `fly_tip` to that slope (the rig's is
0.3), so in flight the body tips forward to level and the head turns back up
by as much, out ahead as the flying side view draws it (feedback: a bird traced
level flies level, not nose-down). The wings are built level in their own
frame and tilted head-up by FLY_TIP about the shoulder.

Traced at 0.60 m bill tip to tail tip as the perched side view stands (a real
raven is about 0.63 m along the body). SCALE 1.4 makes it 0.84 m, the voxel
raven's 0.85 m (the voxel starling, at the faceted starling's length, times
the entry's 2.1). The flying top view spans 1.22 m at the traced size, 1.71 m
in game against the voxel raven's 1.32 m: the sheet's full span, with four
fingered primaries at each tip.

The flying top view is the sheet's panel turned a quarter left so the bill
points left (refs/raven_flying_top.png). The perched top view's lower half is
lost in its cast shadow, so its mask (refs/raven_ptop_mask.png) is the clean
upper half mirrored about the line from bill tip to tail tip; the side mask
(refs/raven_side_mask.png) is the default cut with the gap between the legs
kept open.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "raven"
TITLE = "Raven"
GAME_CREATURE = "raven"
SCALE = 1.4
ORGANIC = 1.0
FLY_TIP = 0.52  # the perched body's own slope (0.40) and 0.12 more, so it flies a little nose-down
# The head turns back up by only this share of FLY_TIP in flight, so it leads
# with the body (2026-12-17: birds flew too upright).
FEED = {"fly_tip": FLY_TIP, "fly_head": 0.1}
SPAN_K = 1.0
CHORD_K = 1.2  # the chord grown back from the leading edge (2026-12-17: wings a little thin)
# flight.rs stands a perched bird on its rig's `floor`, the voxel model's
# lowest voxel: 11 voxels of 7.5 mm up the starling's grid, times the entry's
# 2.1 (the voxel raven's feet are 0.173 m up). Built feet on y = 0 and lifted
# by that, divided by SCALE since the lift comes before it.
FLOOR = 11 * 0.0075 * 2.1 / SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.40 + FLOOR, -0.17]) * SCALE)  # in game metres, as views.py frames it
REFS = {
    "side": dict(image="refs/raven_sheet.jpeg", crop=(1440, 90, 2360, 740), mask="refs/raven_side_mask.png",
                 nose_px=32, rump_px=881, ground_px=647, floor_cut=626, nose_z=-0.30, length=0.60,
                 build=dict(wings="folded", grounded=True)),
    "ptop": dict(image="refs/raven_sheet.jpeg", crop=(180, 880, 1200, 1300), mask="refs/raven_ptop_mask.png",
                 nose_px=26, rump_px=992, mid_px=205, nose_z=-0.30, length=0.60,
                 build=dict(wings="folded", grounded=True)),
    "top": dict(image="refs/raven_flying_top.png", nose_px=21, rump_px=613, mid_px=620, nose_z=-0.330,
                length=0.61, build=dict(wings="flight", grounded=True)),
}

# Near black with a blue-violet sheen. The faces run from near black to a
# slate blue so the shape still reads (starling: keep a near-black bird dark,
# but not one flat tone).
NIGHT = rgb(22, 22, 30)
INK = rgb(30, 30, 40)
BLUE = rgb(52, 60, 92)
VIOLET = rgb(62, 50, 86)
SLATE = rgb(78, 86, 112)
FLIGHT = rgb(32, 34, 44)        # the flight feathers, flatter than the coverts
FLIGHT_EDGE = rgb(70, 76, 98)   # their lit edges
UNDERWING = rgb(40, 40, 48)
TAIL_COL = rgb(30, 31, 42)
BILL = rgb(30, 30, 36)
BILL_RIDGE = rgb(64, 66, 78)
LEGS = rgb(36, 36, 42)
CLAW = rgb(20, 20, 24)
LID = rgb(26, 24, 30)
EYE = rgb(8, 7, 8)
ACCENTS = [EYE]
GLOSS = 1.0  # how much of the sheen the coat shows (the crow is flatter)


def coat(c, seed=23.0, bright=0.0):
    """A facet of the coat: near black, ink, blue, violet or a lit slate by hash."""
    h = hash3(c * seed) * 0.5 + 0.5
    if h < 0.30:
        col = NIGHT
    elif h < 0.55:
        col = mix(INK, BLUE, 0.25 * GLOSS)
    elif h < 0.75:
        col = mix(INK, BLUE, 0.65 * GLOSS)
    elif h < 0.90:
        col = mix(INK, VIOLET, 0.70 * GLOSS)
    else:
        col = mix(INK, SLATE, 0.80 * GLOSS)
    return mix(col, SLATE, bright * GLOSS) if bright else col


# ---------------------------------------------------------------- body
# Vertical sections, perched: z, top, bottom, half-width. Top and bottom from
# the perched side view less the folded wing's lift; widths from the front
# view (at the side panel's scale) less the wing over the flank. The first
# rings are the shaggy throat under the head, its hackles hanging to the
# breast. This is the round standing body (the folded twin); in flight the
# body is SLEEK of it.
BODY = [
    (-0.205, 0.385, 0.300, 0.026),  # the throat, inside the head
    (-0.180, 0.392, 0.228, 0.044),
    (-0.150, 0.396, 0.184, 0.062),
    (-0.115, 0.388, 0.155, 0.080),
    (-0.075, 0.360, 0.128, 0.093),
    (-0.035, 0.330, 0.112, 0.097),
    (0.010, 0.305, 0.106, 0.094),
    (0.055, 0.276, 0.110, 0.086),
    (0.100, 0.248, 0.112, 0.070),
    (0.140, 0.222, 0.106, 0.052),
    (0.172, 0.198, 0.098, 0.036),
]
BODY_END = (0.0, 0.150, 0.200)
FAR_BODY = (0, 2, 4, 6, 8, 10)
SLEEK = (0.84, 0.86)  # half-width, depth of the flight body
SHAG = 0.009  # how far the throat hackles stand in and out
HACKLE_Z = -0.095  # the hackles run from the bill to here


def section(top, bot, w, level=0, shag=0.0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.50 * d),
           (0.90 * w, top - 0.76 * d), (0.52 * w, top - 0.96 * d), (0, bot)]
    if shag:  # the throat hackles: the lower points pushed out and in, the keel hanging lower
        pts[4] = (pts[4][0] + shag * 0.6, pts[4][1] - shag * 0.3)
        pts[5] = (pts[5][0] - shag * 0.5, pts[5][1] - shag * 0.9)
        pts[6] = (0, bot - shag)
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < HACKLE_Z and y < 0.33:  # the throat hackles, lit blue-grey on their points
        return coat(c, 31.0, bright=0.25)
    if y > 0.25 and z < 0.0:  # the nape and mantle, the strongest sheen
        return coat(c, 19.0, bright=0.15)
    return coat(c, 23.0)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for k, (z, top, bot, w) in enumerate(rows):
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        shag = SHAG * (1 if k % 2 else -0.6) if z < HACKLE_Z else 0.0
        pts = section(mid + half, mid - half, w * kw, level, shag)
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start=(0.0, 0.345, -0.214), end=BODY_END, jitter=0.002 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.392, -0.100])
HEAD_NOSE = np.array([0.0, 0.388, -0.225])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.62 * w, 0.95 * a), (brow * w, 0.55 * a), (w, 0.02 * a), (0.92 * w, -0.42 * b),
           (0.60 * w, -0.82 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A flat crown, a steep brow to the bill
    (0.00, (0.040, 0.016, 0.044, 0.90)),
    (0.26, (0.045, 0.041, 0.050, 0.94)),
    (0.52, (0.045, 0.052, 0.046, 0.98)),
    (0.74, (0.039, 0.043, 0.040, 1.00)),
    (1.00, (0.027, 0.031, 0.032, 0.96)),
]
FAR_HEAD = (0, 2, 3, 4)
EYE_S = 0.68
EYE_UP = 0.013
EYE_R = 0.0072


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    if s > 0.85 and c[1] > HEAD_NOSE[1] - 0.006:  # the nasal bristles over the bill's base
        return coat(c, 37.0, bright=0.35)
    if c[1] < head_at(s)[1] - 0.025:  # the chin's shaggy feathers
        return coat(c, 31.0, bright=0.2)
    return coat(c, 29.0, bright=0.1)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.14), end=head_at(1.0) + fr[-1][0] * 0.004,
         jitter=0.0012 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark almond in a lid band, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.40 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R * 1.15, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.85)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0008, sink=0.0006)
        mid = lid.mean(0)
        if level == 0:
            skin(m, [outer, lid], lambda *_: LID, start="flat")
            skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0016)
        else:
            skin(m, [outer], lambda *_: EYE, end=mid + o * 0.0012)
    return t, u, v


# The bill: heavy and deep, the culmen arched down to a hooked tip.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.216, 0.388, 0.017, 0.031),
    (-0.240, 0.389, 0.014, 0.024),
    (-0.262, 0.386, 0.010, 0.017),
    (-0.282, 0.380, 0.0065, 0.011),
]
BILL_TIP = np.array([0.0, 0.367, -0.301])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.55 * w, 0.72 * d), (w, -0.05 * d), (0.62 * w, -0.78 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys = [-p[0] for p in BILL_PATH], [p[1] for p in BILL_PATH]

    def col(c, i, j):
        if c[1] > float(np.interp(-c[2], zs, ys)) + 0.004 and abs(c[0]) < 0.008:  # the culmen catches the light
            return BILL_RIDGE
        return mix(BILL, BILL_RIDGE, 0.15 + 0.2 * (hash3(c * 31.0) * 0.5 + 0.5))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Long and wedge-shaped, angled down from the rump as the perched sheet holds
# it, the middle feathers longest.
TAIL = [  # z, y, half-width, half-thickness
    (0.130, 0.142, 0.030, 0.018),
    (0.180, 0.120, 0.042, 0.010),
    (0.230, 0.100, 0.050, 0.006),
    (0.262, 0.088, 0.058, 0.005),
]
TAIL_WEDGE = 0.024  # how much further the middle reaches than the corners


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a wedge, the
    middle feathers longest."""
    return 0.006 + TAIL_WEDGE * (1.0 - min(1.0, abs(p[0]) / max(w, 1e-6)))


def tail_colour(c, *_):
    if c[1] < float(np.interp(c[2], [t[0] for t in TAIL], [t[1] for t in TAIL])) - 0.003:
        return mix(TAIL_COL, UNDERWING, 0.4)
    return mix(TAIL_COL, BLUE, 0.35 * GLOSS * (hash3(c * 29.0) * 0.5 + 0.5))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly, the black scaled tarsus angled forward
# to the foot, three toes forward and one back, each clawed.
HIP = np.array([0.034, 0.128, -0.008])
LEG = [  # y, x, z, radius
    (0.128, 0.034, -0.008, 0.021),
    (0.092, 0.038, -0.018, 0.012),
    (0.060, 0.042, -0.032, 0.0075),
    (0.014, 0.048, -0.050, 0.0075),
]
LEG_FEATHER = 0.090  # the feathered thigh ends here
TOES = [(-0.40, 0.080), (0.0, 0.092), (0.38, 0.076), (math.pi, 0.058)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in (0, 1, 3)]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        return coat(c, 41.0) if c[1] > LEG_FEATHER else LEGS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.02, end=foot - UP * 0.010)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.008, foot[2]])
        p0 = base + d * 0.004
        p1 = base + d * ln * 0.78 - UP * 0.003
        tipp = base + d * ln - UP * 0.008
        fr2 = path_frames([p0, p1], lateral=UP)
        r = 0.0058
        rings = [place(p, u, v, poly(3, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p1), fr2, (r, r * 0.7))]
        skin(m, rings, lambda c, i, j: LEGS, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: CLAW, end=tipp)


# ---------------------------------------------------------------- wings
# The planform from the flying top view, measured row by row on its mask: for
# each station its distance out from the midline (x), the leading and
# trailing edges (z from the bill tip) and the thickness. A long, broad arm,
# the wrist forward at 0.27 m out, then a hand that ends in four fingered
# primaries (FINGERS) out to the full span.
# The numbers are read off the flying top view at 0.61 m bill to tail. The
# perched bird levelled out in a glide is 0.683 m, 12% longer, and SHEET_K
# 0.683 / 0.61 would keep the sheet's wing-to-body proportion (a 1.92 m span
# in game). The user's call: 1.0, a 1.71 m span, about twice the raven's length,
# so the wings are a little short of the sheet's against the body.
SHEET_K = 1.0
SHOULDER = np.array([0.050, 0.305, -0.081])  # the right wing's joint, inside the body, perched
SHOULDER_SHEET = (0.050 * SHEET_K, 0.215 * SHEET_K)  # that joint on the flying top view (x, z from the bill tip)
WING_SHEET = [(x * SHEET_K, a * SHEET_K, b * SHEET_K, t) for x, a, b, t in [  # x, lead z, trail z, thickness
    (0.050, 0.188, 0.405, 0.030),
    (0.110, 0.195, 0.412, 0.026),
    (0.170, 0.194, 0.416, 0.022),
    (0.230, 0.178, 0.404, 0.018),
    (0.270, 0.170, 0.391, 0.015),
    (0.330, 0.178, 0.374, 0.012),
    (0.390, 0.189, 0.376, 0.010),
    (0.440, 0.198, 0.366, 0.008),
    (0.480, 0.206, 0.340, 0.007),
]]
NOTCH = 0.014  # how far the trailing edge cuts in between the secondaries' tips
FINGERS = [(zb * SHEET_K, (tx * SHEET_K, tz * SHEET_K), hc * SHEET_K) for zb, (tx, tz), hc in [
    # base z (from the bill tip) at FINGER_X, tip (x, z), half-chord
    (0.218, (0.603, 0.231), 0.012),
    (0.252, (0.611, 0.276), 0.013),
    (0.287, (0.578, 0.311), 0.012),
    (0.318, (0.542, 0.342), 0.011),
]]
FINGER_X = 0.455 * SHEET_K
WING = [(SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K, lead - SHOULDER_SHEET[1], lead + (trail - lead) * CHORD_K - SHOULDER_SHEET[1], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_X = WING[4][0]
WRIST_LEAD = WING[4][1]
HAND_X = SHOULDER[0] + (0.250 * SHEET_K - SHOULDER_SHEET[0]) * SPAN_K  # the coverts end, the flight feathers begin
FAR_WING = (0, 2, 4, 6, 8)


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([x - SHOULDER[0], y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def sheet_point(side, x, y, z):
    """A point given on the flying top view (x out, z from the bill tip)."""
    return wing_point(side, SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K, y, z - SHOULDER_SHEET[1])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.12 * c, 0.55 * t), (lead + 0.40 * c, 0.60 * t), (lead + 0.70 * c, 0.34 * t),
           (trail, 0.03 * t), (lead + 0.50 * c, -0.20 * t), (lead + 0.10 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def upper_colour(c, f):
    """The upper wing at |x|, f 0 at the leading edge to 1 at the trailing edge."""
    x = abs(c[0])
    tone = hash3(c * 13.0) * 0.5 + 0.5
    if x < HAND_X and f < 0.45:  # the glossy coverts
        return coat(c, 17.0, bright=0.1)
    if f > 0.72:  # the flight feathers' lit edges
        return mix(FLIGHT, FLIGHT_EDGE, 0.25 + 0.3 * tone * GLOSS)
    return mix(FLIGHT, BLUE, 0.35 * tone * GLOSS)


def lower_colour(c):
    return mix(UNDERWING, NIGHT, 0.5 * (hash3(c * 13.0) * 0.5 + 0.5))


def finger_colour(c, k, upper):
    if upper:
        return mix(FLIGHT, FLIGHT_EDGE, (0.15 + 0.12 * k) * GLOSS)
    return lower_colour(c)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and 3 <= k < len(rows) - 1:
            trail -= NOTCH  # the notches between the secondaries' tips
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        if j >= top_n - 1:  # face top_n - 1 runs from the trailing edge under the wing
            return lower_colour(c)
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    # the fingered primaries: thin lenses from inside the hand out to the tips
    for k, (zb, (tx, tz), hc) in enumerate(FINGERS):
        t = 0.006
        d = np.array([tx - FINGER_X, tz - zb])
        d = d / np.linalg.norm(d)
        nrm = np.array([-d[1], d[0]])  # across the feather, in the wing's plane
        stations = [((FINGER_X, zb), hc, t)]
        if level == 0:
            stations.append(((FINGER_X + (tx - FINGER_X) * 0.62, zb + (tz - zb) * 0.62), hc * 0.9, t * 0.7))
        frs = []
        for (px, pz), w, th in stations:
            pts = [(px - nrm[0] * w, 0.0, pz - nrm[1] * w), (px, th, pz), (px + nrm[0] * w, 0.0, pz + nrm[1] * w),
                   (px, -th * 0.5, pz)]
            frs.append(np.array([sheet_point(side, *p) for p in pts]))
        tip = sheet_point(side, tx, 0.0, tz)
        up = np.array([0.0, 1.0, 0.0])
        tilt_up = tilt(up)

        def fcol(c, i, j, k=k, ring=frs[-1]):
            # upper if the face's centroid is above the feather's mid-plane
            ctr = ring.mean(0)
            return finger_colour(c, k, (np.asarray(c) - ctr) @ tilt_up > 0)

        skin(m, frs, fcol, start="flat", end=tip)


# ---------------------------------------------------------------- folded wings
# What the perched raven shows of its wings: a big shell over the flank and
# back, glossy coverts in front, the long dark flight feathers behind, the
# primaries crossed over the tail. Swapped in for the spread wing as the bird
# folds (heron.py).
FOLD_Z = [-0.095, -0.055, -0.010, 0.035, 0.080, 0.120, 0.150]
FOLD_TIP = np.array([0.022, 0.150, 0.240])
LIFT = 0.005
THICK = 0.006
COVERT_Z = -0.030  # the coverts end here along the wing's top, further back lower down


def wing_low(z):
    """y of the folded wing's lower edge at z, from the perched side view."""
    return float(np.interp(z, [-0.13, -0.05, 0.04, 0.10, 0.16, 0.22], [0.250, 0.170, 0.124, 0.118, 0.114, 0.130]))


def folded_colour(c, outer, j, n):
    if not outer:
        return FLIGHT
    z, y = c[2], c[1]
    if z < COVERT_Z + (0.33 - y) * 0.45:  # the coverts' line slants back toward the wing's lower edge
        return coat(c, 17.0, bright=0.15)
    if j == n - 1:  # the lit edges of the tertials and secondaries
        return mix(FLIGHT, FLIGHT_EDGE, 0.55 * GLOSS)
    return mix(FLIGHT, BLUE, (0.1 + 0.35 * (hash3(c * 11.0) * 0.5 + 0.5)) * GLOSS)


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 6)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.330 - (z + 0.095) * 2.0  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(18.0), math.radians(170.0)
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


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library starling's rig (the raven's through `like`). Bone, parent, joint
# (traced metres), blend (game metres on the scaled model: the starling's
# times the raven's 2.1).
HEAD_JOINT = (0.0, 0.360, -0.095)
BONES = [
    ("body", None, (0.0, 0.220, 0.000), 0.0),
    ("head", "body", HEAD_JOINT, 0.050),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.032),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.042),
    ("wing_r", "body", tuple(SHOULDER), 0.032),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.042),
    ("tail", "body", (0.0, 0.148, 0.125), 0.032),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.032),
    ("leg_r", "body", tuple(HIP), 0.032),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the gull's:
# with folded twins it only steers the spread wing while it shrinks.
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
    """R = Ry(yaw) Rx(pitch) Rz(roll) (glam EulerRot::YXZ), the smaller of the two solutions."""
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


def marks():
    return [("body", "body", body, ()), ("head", "head", head, ()), ("bill", "head", bill, ()),
            ("tail", "tail", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread", grounded=False):
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings == "folded":
        # as the game draws it perched: the spread wings gone into the
        # shoulders, the folded ones on the flanks, the round body for the sleek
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
    ('folded'), or the whole bird posed in a glide ('flight'): legs trailed,
    the head turned back up by FLY_TIP, the body tipped forward by it."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP, 0.0, 0.0))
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
        print(f"  folded twins: {len(FT)} tris")
        Vf, Tf, _ = build(lv, wings="folded")
        print(f"  folded pose: {len(Tf)} tris")
        Vf, _, _ = build(lv, wings="flight", grounded=True)
        print(f"  flight: bill tip z {Vf[:, 2].min() / SCALE:.3f}, tail z {Vf[:, 2].max() / SCALE:.3f}, "
              f"bill tip y {Vf[Vf[:, 2].argmin(), 1] / SCALE:.3f}")
