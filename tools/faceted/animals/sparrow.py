"""The game's sparrow, built as a spotted towhee from refs/towhee_sheet.jpeg
(the user's four-view sheet of a standing towhee: front, side, top and 3/4; no
flying views). The user decided the towhee is the game's `sparrow`: the library
entry is `like` starling at 0.85, so this is the starling's bird rig (body,
head, two-bone wings, a tail and two one-bone legs, no neck bone).

From the starling (starling.py): the wings, tilt and folded twins, the heron's
legs, the round standing body twin. From the raven (raven.py): FLY_TIP set to
the perched body's own slope in FEED, FLOOR divided by SCALE, fingered
primaries on the spread wing. From the roadrunner (roadrunner.py): with no
neck bone the head joint sits low in the chest and a neck skin tagged `head`
runs from there up into the head, so the graze motor's head pitch swings neck
and head down together and the bill reaches the ground when it pecks.

Traced at 0.40 m bill tip to tail tip as the side view stands, the faceted
starling's length; SCALE 0.85 (the entry's scale) makes it 0.34 m, the voxel
sparrow's length. A towhee stands taller than the voxel sparrow (0.23 m to the
crown in game against its 0.13 m), as the faceted starling does against its
voxel one. The sheet has no flying view: the wing is a towhee's short rounded
wing, 0.60 m across traced (0.51 m in game, the voxel sparrow's 0.54 m), four
short fingered primaries at each tip.

The side mask (refs/towhee_side_mask.png) is the `edges` cut with the pink legs
picked out below the thighs; the top mask (refs/towhee_ptop_mask.png) is the
`rows` cut's clean upper half mirrored about the midline (row 198).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "sparrow"
TITLE = "Sparrow (spotted towhee)"
GAME_CREATURE = "sparrow"
SCALE = 0.85
ORGANIC = 1.0
FLY_TIP = 0.52  # the perched body's own slope (0.40) and 0.12 more, so it flies a little nose-down
FEED_HEAD = 1.48  # the head's drop about its low joint when it pecks; the bill touches at FEED_HEAD + 0.08
# In flight the head turns back up by only this share of FLY_TIP, so it leads
# with the body instead of standing upright over it (2026-12-17).
FLY_HEAD = 0.1
FEED = {"fly_tip": FLY_TIP, "feed_head": FEED_HEAD, "fly_head": FLY_HEAD}
# The traced wing read short and thin in flight (2026-12-17): span and
# chord grown about the shoulder and the root's leading edge.
SPAN_K = 1.22
CHORD_K = 1.35
# flight.rs stands a perched bird on its rig's `floor`, the voxel model's lowest
# voxel: 11 voxels of 7.5 mm up the starling's grid, times the entry's 0.85.
# Built feet on y = 0 and lifted by that, divided by SCALE since the lift
# comes before it.
FLOOR = 11 * 0.0075 * 0.85 / SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.245 + FLOOR, -0.10]) * SCALE)  # in game metres, as views.py frames it
REFS = {
    "side": dict(image="refs/towhee_sheet.jpeg", crop=(1480, 100, 2440, 760), mask="refs/towhee_side_mask.png",
                 nose_px=33, rump_px=927, ground_px=637, nose_z=-0.165, length=0.40,
                 build=dict(wings="folded", grounded=True)),
    "ptop": dict(image="refs/towhee_sheet.jpeg", crop=(200, 900, 1300, 1290), mask="refs/towhee_ptop_mask.png",
                 nose_px=40, rump_px=1050, mid_px=178, nose_z=-0.165, length=0.40,
                 build=dict(wings="folded", grounded=True)),
}

# Black hood and back with slate facets, rufous flanks, a white belly, buff
# under the tail, white spots on the wings and back, white tail corners.
INK = rgb(28, 27, 31)
SLATE = rgb(74, 74, 84)
RUFOUS = rgb(196, 104, 52)
RUF_LIGHT = rgb(222, 146, 86)
RUF_DARK = rgb(152, 74, 38)
WHITE = rgb(236, 233, 226)
WHITE_SHADE = rgb(204, 200, 194)
BUFF = rgb(206, 166, 116)
WING_EDGE = rgb(120, 88, 64)    # the brown edges of the tertials
SPOT = rgb(238, 236, 230)
UNDERWING = rgb(98, 96, 102)
TAIL_COL = rgb(32, 31, 36)
BILL = rgb(52, 53, 60)
BILL_RIDGE = rgb(118, 122, 134)
LEGS = rgb(204, 152, 146)
CLAW = rgb(72, 60, 60)
IRIS = rgb(168, 30, 32)
EYE = rgb(10, 8, 8)
ACCENTS = [EYE, IRIS]


def hood(c, seed=23.0, bright=0.0):
    """A facet of the black hood and back: near black to slate by hash."""
    h = hash3(c * seed) * 0.5 + 0.5
    if h < 0.40:
        col = INK
    elif h < 0.72:
        col = mix(INK, SLATE, 0.30)
    elif h < 0.92:
        col = mix(INK, SLATE, 0.60)
    else:
        col = mix(INK, SLATE, 0.90)
    return mix(col, SLATE, bright) if bright else col


def rufous(c, seed=31.0):
    h = hash3(c * seed) * 0.5 + 0.5
    if h < 0.30:
        return mix(RUFOUS, RUF_DARK, 0.5)
    if h > 0.78:
        return mix(RUFOUS, RUF_LIGHT, 0.6)
    return mix(RUFOUS, RUF_LIGHT, 0.2 * h)


def white(c, seed=37.0):
    return mix(WHITE, WHITE_SHADE, 0.6 * (hash3(c * seed) * 0.5 + 0.5))


# ---------------------------------------------------------------- body
# Vertical sections, standing: z, top, bottom, half-width. Tops from the side
# view less the folded wing's lift; bottoms from its belly line; widths from
# the top view (the front view, at the side panel's scale, agrees with the
# wings taken off). The front rings stay low on top: the neck skin makes the
# throat and nape, and the body's front is a rounded shoulder when the head
# swings down to peck. This is the round standing body (the folded twin); in
# flight the body is SLEEK of it.
BODY = [
    (-0.128, 0.200, 0.168, 0.022),  # the throat, inside the neck
    (-0.118, 0.214, 0.140, 0.034),
    (-0.105, 0.224, 0.113, 0.044),
    (-0.088, 0.232, 0.094, 0.054),
    (-0.068, 0.234, 0.080, 0.060),
    (-0.045, 0.230, 0.069, 0.064),
    (-0.020, 0.208, 0.062, 0.064),
    (0.010, 0.189, 0.061, 0.061),
    (0.040, 0.167, 0.071, 0.054),
    (0.065, 0.148, 0.080, 0.045),
    (0.090, 0.124, 0.086, 0.032),
]
BODY_START = (0.0, 0.184, -0.134)
BODY_END = (0.0, 0.105, 0.110)
FAR_BODY = (0, 2, 4, 6, 8, 10)
SLEEK = (0.84, 0.86)  # half-width, depth of the flight body


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.50 * d),
           (0.90 * w, top - 0.76 * d), (0.52 * w, top - 0.96 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_width(z):
    return float(np.interp(z, [r[0] for r in BODY], [r[3] for r in BODY]))


def hood_y(z):
    """The black hood's lower edge on the breast and flank, from the side and front views."""
    return float(np.interp(z, [-0.14, -0.105, -0.080, 0.20], [0.160, 0.168, 0.192, 0.192]))


def body_colour(c, i, j):
    z, y, x = c[2], c[1], abs(c[0])
    rel = x / max(body_width(z), 1e-3)
    if y > hood_y(z) + (0.012 if rel < 0.4 and z < -0.09 else 0.0):  # the hood's bib comes to a point lower in the middle
        return hood(c, 23.0)
    if z > -0.080 and y > spine_at(z)[1] + 0.008:  # the black back and rump above the flanks
        return hood(c, 23.0)
    if z > 0.050 and y < 0.105:  # the buff undertail coverts
        return mix(BUFF, RUF_LIGHT, 0.4 * (hash3(c * 17.0) * 0.5 + 0.5))
    if z < -0.095 or rel < 0.50 + (0.15 - y) * 3.0:  # the white belly, between the rufous flanks
        return white(c)
    return rufous(c)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.0012 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- neck
# Horizontal slices from inside the chest up into the head: y, the slice's
# middle z, how far the front (throat) and back (nape) stand off it, and the
# half-width. The towhee shows no neck; this skin is the throat and nape at
# rest, inside the hood's outline, and stretches out of the chest when the
# head swings down on its low joint.
NECK = [  # y, middle z, front, back, half-width
    (0.140, -0.066, 0.026, 0.024, 0.026),
    (0.185, -0.084, 0.034, 0.032, 0.045),
    (0.215, -0.089, 0.039, 0.038, 0.046),
    (0.240, -0.084, 0.033, 0.040, 0.036),
]
FAR_NECK = (0, 2, 3)


def neck_half(front, back, w, level=0):
    pts = [(0, front), (0.72 * w, 0.66 * front), (w, 0.0), (0.72 * w, -0.66 * back), (0, -back)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    return hood(c, 27.0)


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    rings = [place(np.array([0.0, y, z]), X, np.array([0.0, 0.0, -1.0]), full_ring(neck_half(f, b, w, level))) for y, z, f, b, w in rows]
    skin(m, rings, neck_colour, start="flat", end="flat", jitter=0.0006 if level == 0 else 0.0, seed=6,
         organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.238, -0.060])
HEAD_NOSE = np.array([0.0, 0.239, -0.134])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    # the widest point is low on the cheek and the crown narrows above it, so the
    # eyes sit on the slope, inside the outline from the top and the front
    pts = [(0, a), (0.62 * w, 0.95 * a), (brow * w, 0.50 * a), (w, -0.15 * b), (0.90 * w, -0.52 * b),
           (0.58 * w, -0.86 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A round crown, a steep forehead to the bill
    (-0.12, (0.030, 0.014, 0.030, 0.88)),  # the nape, sloping down to the back
    (0.00, (0.036, 0.024, 0.034, 0.84)),
    (0.20, (0.041, 0.030, 0.037, 0.80)),
    (0.42, (0.041, 0.036, 0.037, 0.80)),
    (0.62, (0.037, 0.036, 0.034, 0.80)),
    (0.82, (0.028, 0.030, 0.027, 0.84)),
    (1.00, (0.016, 0.017, 0.015, 0.96)),
]
FAR_HEAD = (0, 1, 3, 4, 6)
EYE_S = 0.45
EYE_AHEAD = 0.55  # the cast ray's forward share
EYE_UP = 0.0075
EYE_R = 0.0094


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    if c[1] > head_at(s)[1] + 0.022:  # the crown, a little more slate
        return hood(c, 29.0, bright=0.12)
    return hood(c, 29.0)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.24), end=head_at(1.0) + fr[-1][0] * 0.004,
         jitter=0.0008 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: the towhee's red iris round a black pupil, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.50 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        # cast in from the side and a little ahead, so the eye lands on the
        # face's forward slope, where the sheet's front view puts it
        ray = unit(u * side + t * EYE_AHEAD)
        c, n = surface_hit(HV, HT, c0 + ray * 0.3, -ray)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.95)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0006, sink=0.0005)
        mid = lid.mean(0)
        if level == 0:
            pupil = mid + (lid - mid) * 0.5
            skin(m, [outer, lid, pupil], lambda *_: IRIS, start="flat", end="flat")
            skin(m, [pupil], lambda *_: EYE, end=mid + o * 0.0010)
        else:
            skin(m, [outer], lambda *_: IRIS, end=mid + o * 0.0010)
    return t, u, v


# The bill: a sparrow's short, deep cone, dark grey with a lit ridge.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.131, 0.2390, 0.0120, 0.0160),
    (-0.141, 0.2385, 0.0090, 0.0125),
    (-0.150, 0.2375, 0.0062, 0.0088),
    (-0.158, 0.2365, 0.0036, 0.0052),
]
BILL_TIP = np.array([0.0, 0.2355, -0.166])


def bill_half(w, d, level=0):
    pts = [(0, d), (0.62 * w, 0.70 * d), (w, -0.05 * d), (0.62 * w, -0.78 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys = [-p[0] for p in BILL_PATH], [p[1] for p in BILL_PATH]

    def col(c, i, j):
        if c[1] > float(np.interp(-c[2], zs, ys)) + 0.003:  # the culmen catches the light
            return mix(BILL, BILL_RIDGE, 0.55 + 0.3 * (hash3(c * 31.0) * 0.5 + 0.5))
        return mix(BILL, BILL_RIDGE, 0.1 * (hash3(c * 31.0) * 0.5 + 0.5))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Long, sloping down from the rump as the side view holds it, a little wider
# toward the rounded end, black with white corners.
TAIL = [  # z, y, half-width, half-thickness
    (0.085, 0.108, 0.020, 0.012),
    (0.125, 0.094, 0.023, 0.006),
    (0.170, 0.080, 0.027, 0.0045),
    (0.212, 0.068, 0.031, 0.0035),
]
TAIL_ROUND = 0.008  # how much further the middle feathers reach than the corners


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a rounded end."""
    r = min(1.0, abs(p[0]) / max(w, 1e-6))
    return 0.012 + TAIL_ROUND * (1.0 - r * r)


def tail_colour(c, *_):
    zs = [t[0] for t in TAIL]
    w = float(np.interp(c[2], zs, [t[2] for t in TAIL]))
    y0 = float(np.interp(c[2], zs, [t[1] for t in TAIL]))
    below = c[1] < y0 - 0.001
    rel = abs(c[0]) / w
    if c[2] > 0.185 and rel > 0.55 or below and c[2] > 0.150 and rel > 0.45:  # the white corners
        return mix(WHITE, WHITE_SHADE, 0.3 * (hash3(c * 29.0) * 0.5 + 0.5))
    if below and c[2] < 0.110:
        return mix(BUFF, TAIL_COL, 0.3)
    return mix(TAIL_COL, SLATE, 0.35 * (hash3(c * 29.0) * 0.5 + 0.5))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.015, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A buff feathered thigh inside the belly, the pink tarsus angled forward and
# out to the foot (the front view sets the feet wider than the thighs), three
# long toes forward and one back for scratching, each clawed.
HIP = np.array([0.018, 0.088, 0.010])
LEG = [  # y, x, z, radius
    (0.088, 0.018, 0.010, 0.013),
    (0.060, 0.022, 0.012, 0.0055),
    (0.038, 0.026, 0.000, 0.0044),
    (0.012, 0.031, -0.012, 0.0044),
]
LEG_FEATHER = 0.064  # the feathered thigh ends here
TOES = [(-0.40, 0.042), (0.0, 0.050), (0.38, 0.040), (math.pi, 0.034)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in (0, 1, 3)]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        return mix(BUFF, RUF_DARK, 0.3) if c[1] > LEG_FEATHER else LEGS

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.012, end=foot - UP * 0.006)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.005, foot[2]])
        p0 = base + d * 0.004
        p1 = base + d * ln * 0.75 - UP * 0.002
        tipp = base + d * ln - UP * 0.004
        fr2 = path_frames([p0, p1], lateral=UP)
        r = 0.0036
        rings = [place(p, u, v, poly(3, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p1), fr2, (r, r * 0.7))]
        skin(m, rings, lambda c, i, j: LEGS, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: CLAW, end=tipp)


# ---------------------------------------------------------------- wings
# The sheet has no flying view. A towhee's wing is short and rounded: per
# station its distance out from the midline (x), the leading and trailing
# edges (z from the shoulder, in the wing's own level frame) and the
# thickness; the arm to the wrist at 0.12 m out, then the hand, which ends in
# four short fingered primaries (FINGERS) round the tip. 0.60 m across traced.
SHOULDER = np.array([0.030, 0.205, -0.065])  # the right wing's joint, inside the body, perched
WING = [  # x, lead z, trail z, thickness
    (0.030, -0.022, 0.085, 0.014),
    (0.060, -0.026, 0.090, 0.012),
    (0.090, -0.030, 0.093, 0.010),
    (0.120, -0.034, 0.092, 0.009),  # the wrist
    (0.150, -0.031, 0.089, 0.008),
    (0.180, -0.025, 0.083, 0.007),
    (0.210, -0.017, 0.075, 0.006),
    (0.236, -0.009, 0.066, 0.005),
    (0.252, -0.004, 0.058, 0.004),
]
NOTCH = 0.008  # how far the trailing edge cuts in between the secondaries' tips
FINGER_X = 0.240
FINGERS = [  # base z at FINGER_X, tip (x, z), half-chord
    (0.003, (0.292, 0.010), 0.0105),
    (0.020, (0.292, 0.028), 0.0110),
    (0.036, (0.283, 0.044), 0.0105),
    (0.050, (0.268, 0.057), 0.0095),
]
WRIST_X = WING[3][0]
WRIST_LEAD = WING[3][1]
HAND_X = 0.150  # the coverts end, the flight feathers begin
FAR_WING = (0, 2, 3, 5, 8)  # the wrist row at both levels


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, WING[0][1] + (z - WING[0][1]) * CHORD_K]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.12 * c, 0.55 * t), (lead + 0.40 * c, 0.60 * t), (lead + 0.70 * c, 0.34 * t),
           (trail, 0.03 * t), (lead + 0.50 * c, -0.20 * t), (lead + 0.10 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def upper_colour(c, f):
    """The upper wing at |x|, f 0 at the leading edge to 1 at the trailing edge."""
    x = abs(c[0])
    h = hash3(c * 13.0) * 0.5 + 0.5
    if x < HAND_X and f < 0.5:  # the black coverts, spotted white
        return SPOT if h > 0.72 else hood(c, 17.0)
    if 0.160 < x < 0.190 and f < 0.30:  # the white flash at the primaries' base
        return mix(SPOT, WHITE_SHADE, 0.4)
    if f > 0.95 and x < 0.20:  # the brown edges of the secondaries
        return mix(INK, WING_EDGE, 0.35)
    return mix(INK, SLATE, 0.35 * h)


def lower_colour(c):
    return mix(UNDERWING, INK, 0.45 * (hash3(c * 13.0) * 0.5 + 0.5))


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and 1 <= k < len(rows) - 1:
            trail -= NOTCH  # the notches between the secondaries' tips
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        if j >= top_n - 1:  # face top_n - 1 runs from the trailing edge under the wing
            return lower_colour(c)
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    up = tilt(np.array([0.0, 1.0, 0.0]))
    for k, (zb, (tx, tz), hc) in enumerate(FINGERS if level == 0 else FINGERS[::2]):
        th = 0.004
        d = np.array([tx - FINGER_X, tz - zb])
        d = d / np.linalg.norm(d)
        nrm = np.array([-d[1], d[0]])  # across the feather, in the wing's plane
        hc = hc * CHORD_K
        pts = [(FINGER_X - nrm[0] * hc, 0.0, zb - nrm[1] * hc), (FINGER_X, th, zb),
               (FINGER_X + nrm[0] * hc, 0.0, zb + nrm[1] * hc), (FINGER_X, -th * 0.5, zb)]
        ring = np.array([wing_point(side, *p) for p in pts])
        tip = wing_point(side, tx, 0.0, tz)
        ctr = ring.mean(0)

        def fcol(c, i, j, k=k, ctr=ctr):
            if (np.asarray(c) - ctr) @ up > 0:
                return mix(INK, SLATE, 0.15 + 0.1 * k)
            return lower_colour(c)

        skin(m, [ring], fcol, start=ctr - (tip - ctr) * 0.15, end=tip)


# ---------------------------------------------------------------- folded wings
# What the perched towhee shows of its wings: a shell over the upper flank and
# back, black coverts and scapulars spotted white in rows, the tertials
# edged brown, the primaries over the base of the tail with a white edge.
# Swapped in for the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.072, -0.050, -0.025, 0.005, 0.035, 0.062, 0.085]
FOLD_TIP = np.array([0.014, 0.110, 0.130])
LIFT = 0.004
THICK = 0.004
# The white spots, (z, y) on the side view in rows along the feather tracts.
SPOTS = [
    (-0.052, 0.207), (-0.034, 0.201), (-0.016, 0.194), (0.002, 0.187),               # scapulars
    (-0.058, 0.186), (-0.042, 0.180), (-0.026, 0.174), (-0.010, 0.168), (0.006, 0.162),  # median coverts
    (-0.022, 0.155), (-0.006, 0.150), (0.010, 0.145),                                  # greater coverts
]
FAR_SPOTS = (4, 6, 8)
SPOT_SIZE = (0.0090, 0.0042)  # half-length along the row, half-width


def wing_low(z):
    """y of the folded wing's lower edge at z, from the side view."""
    return float(np.interp(z, [-0.075, -0.050, -0.020, 0.030, 0.080, 0.120],
                           [0.195, 0.165, 0.150, 0.135, 0.122, 0.112]))


def folded_colour(c, outer, j, n):
    if not outer:
        return INK
    z = c[2]
    if j == n - 1 and z > 0.030:  # the white outer edges of the primaries
        return mix(SPOT, WHITE_SHADE, 0.5)
    if j >= n - 2 and -0.010 < z < 0.060:  # the brown-edged tertials
        return mix(INK, WING_EDGE, 0.6)
    return hood(c, 11.0)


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
        front = 0.205 - (z + 0.072) * 1.4  # the front edge rounds down behind the breast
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.008])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    skin(m, rings, lambda c, i, j: folded_colour(c, j < n or j == k - 1, j, n), start=front, end=tip, organic=0.0)
    SV, ST = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # The white spots: flat bipyramids cast in from the side onto the shell
    out = np.array([side, 0.0, 0.0])
    along = unit(np.array([0.0, -0.35, 1.0]))
    for q, (z, y) in enumerate(SPOTS):
        if level and q not in FAR_SPOTS:
            continue
        ctr = np.array([0.0, y, z])
        a, b = SPOT_SIZE
        rim = []
        for r in range(4):
            ang = r * math.pi / 2
            p0 = ctr + along * (math.cos(ang) * a) + np.cross(out, along) * side * (math.sin(ang) * b)
            p, nrm = surface_hit(SV, ST, p0 + out * 0.3, -out)
            if p is None:
                break
            rim.append(p + nrm * 0.0008)
        pc, nrm = surface_hit(SV, ST, ctr + out * 0.3, -out)
        if len(rim) < 4 or pc is None:
            continue
        skin(m, [np.array(rim)], lambda *_: SPOT, start=pc - nrm * 0.002, end=pc + nrm * 0.0013)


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


# The library starling's rig (the sparrow's through `like`). Bone, parent,
# joint (traced metres), blend (game metres on the scaled model). The head
# joint sits low in the chest at the neck's root, so the head bone swings
# neck and head together and FEED_HEAD brings the bill to the ground.
HEAD_JOINT = (0.0, 0.120, -0.045)
BONES = [
    ("body", None, (0.0, 0.150, -0.010), 0.0),
    ("head", "body", HEAD_JOINT, 0.030),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.013),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.017),
    ("wing_r", "body", tuple(SHOULDER), 0.013),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.017),
    ("tail", "body", (0.0, 0.110, 0.085), 0.013),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.013),
    ("leg_r", "body", tuple(HIP), 0.013),
]
CARRY = []  # no neck bone; the neck is the head's own skin

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the
# starling's: with folded twins it only steers the spread wing while it shrinks.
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
    return [("body", "body", body, ()), ("neck", "head", neck, ()), ("head", "head", head, ()),
            ("bill", "head", bill, ()), ("tail", "tail", tail, ()),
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
        Vf, _, _ = build(lv, wings="flight", grounded=True)
        print(f"  flight: bill tip z {Vf[:, 2].min() / SCALE:.3f}, bill tip y {Vf[Vf[:, 2].argmin(), 1] / SCALE:.3f}")
