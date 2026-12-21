"""Jabiru, traced from refs/jabiru_sheet.jpg (the user's four-view sheet of a
standing jabiru: front, side, top and 3/4; no flying views).

The heron's code (animals/heron.py, the template for birds with a neck and
folded twins) by way of the great egret (great_egret.py), which cut it to a
budget: a huge white stork with a bare black head and neck, a scarlet collar
at the neck's base and a massive black bill, slightly upturned. The rig is the
library jabiru's own: body, neck, head, two-bone wings, tail and two one-bone
legs; movement `wade`, so on the ground it is posed by the walkers' motors
(the graze motor drops the neck 1.3 rad and the head by FEED's feed_head) and
in the air by anim/flight.rs.

- The rest pose is the standing bird with its wings spread; the mesh's own
  body is the sleek flight one and `build_folded` gives the round standing
  body and the folded wings on the flanks, which the game swaps in as the
  wings fold (as on the heron).
- The sheet has no flying views. The wing is the heron's broad planform with
  its slotted primaries, scaled to a jabiru's 2.6 m span and made deeper
  (CHORD_K): a soaring stork's wing, all white.
- The collar is bare red skin: the neck's faces are cut along its top and
  bottom edges (kit.split_at) so it reads as a clean ring.
- In flight the neck reaches straight out ahead (FLY_NECK) and the head, drawn
  with the bill pointing 33 degrees down, turns back up by FLY_HEAD of FLY_TIP
  plus the neck's reach, so the bill points a little below level.

Traced at 1.40 m bill tip to tail tip (1.41 m to the crown), a big jabiru.
The voxel jabiru stands 1.68 m; SCALE 1.10 is about halfway (1.55 m).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "jabiru"
TITLE = "Jabiru"
GAME_CREATURE = "jabiru"
SCALE = 1.10
HEAD_FOCUS = tuple(np.array([0.0, 1.25, -0.45]) * SCALE)
ORGANIC = 1.0
# The standing spine slopes 0.35 rad down to the tail; 0.12 more flies it a
# little nose-down (2026-12-17).
FLY_TIP = 0.47
# A stork flies with its neck straight out ahead: the neck, near upright
# standing, leans out by FLY_NECK on top of the body's tip.
FLY_NECK = 0.45
# The head is drawn with its bill 33 degrees down; turned back up by FLY_HEAD
# of FLY_TIP (plus the neck's reach) the bill points about 10 degrees below level.
FLY_HEAD = 2.0
# The graze motor drops the neck 1.3 rad about its joint low in the chest; the
# head then lifts by -FEED_HEAD so the bill hangs to the water (feed_check()).
FEED_HEAD = -0.18
FEED = {"fly_neck": FLY_NECK, "fly_tip": FLY_TIP, "fly_head": FLY_HEAD, "feed_head": FEED_HEAD}
REFS = {
    # white on a grey backdrop with near-black legs: the corner cut for the
    # body, darker-than-backdrop pixels for the legs, holes filled above the
    # legs and small ones between (refs/jabiru_side_mask.png)
    "side": dict(image="refs/jabiru_sheet.jpg", crop=(1480, 60, 2200, 760), mask="refs/jabiru_side_mask.png",
                 nose_px=32, rump_px=678, ground_px=672, nose_z=-0.83, length=1.40, build=dict(wings="folded")),
    # the standing top view; its own scale (824 px for the 1.40 m)
    "top": dict(image="refs/jabiru_sheet.jpg", crop=(220, 950, 1070, 1250), bg="rows",
                nose_px=11, rump_px=835, mid_px=148, nose_z=-0.83, length=1.40, build=dict(wings="folded")),
}

WHITE = rgb(240, 236, 228)
WHITE_SHADE = rgb(214, 208, 198)
CREAM = rgb(230, 224, 210)       # the folded wing's coverts, warm
FEATHER = rgb(226, 226, 222)     # flight feathers, a cooler white
UNDERWING = rgb(212, 210, 204)
BLACK = rgb(46, 44, 48)          # the bare head and neck
BLACK_LIGHT = rgb(92, 92, 98)    # their lit facets
RED = rgb(198, 42, 36)           # the collar
RED_DARK = rgb(160, 30, 28)
BILL = rgb(58, 57, 62)
BILL_RIDGE = rgb(104, 104, 112)
LEG_COL = rgb(52, 47, 48)
CLAW = rgb(26, 23, 22)
EYE = rgb(12, 10, 10)
IRIS = rgb(150, 70, 40)
ACCENTS = [EYE, CLAW, RED, IRIS]
TAIL_COL = None


def with_mids(rows, after):
    """rows with a catmull midpoint slice after each index in `after`."""
    flat = [np.array([r[0], *r[1]], float) if isinstance(r[1], tuple) else np.array(r, float) for r in rows]
    P = [2 * flat[0] - flat[1]] + flat + [2 * flat[-1] - flat[-2]]
    out = []
    for i, r in enumerate(rows):
        out.append(r)
        if i in after:
            p0, p1, p2, p3 = P[i], P[i + 1], P[i + 2], P[i + 3]
            q = 0.5 * p1 + 0.5 * p2 + 0.125 * ((p1 - p0) - (p3 - p2))
            out.append((float(q[0]), tuple(float(v) for v in q[1:])) if isinstance(r[1], tuple) else tuple(float(v) for v in q))
    return out


# ---------------------------------------------------------------- body
# The spine from the breast down to the folded wing tips, standing; at each
# point the outline's height above (up) and below (down) it, measured upright
# on the side view less the folded wing's lift, and turned square to the spine
# in body(). Half-widths from the top panel (0.215 m with the wings folded).
BODY = [  # z, y, up, down, half-width
    (-0.420, 0.885, 0.045, 0.045, 0.060),
    (-0.370, 0.895, 0.115, 0.110, 0.105),
    (-0.290, 0.908, 0.175, 0.165, 0.150),
    (-0.190, 0.890, 0.228, 0.215, 0.188),
    (-0.080, 0.840, 0.252, 0.243, 0.208),
    (0.040, 0.798, 0.240, 0.233, 0.210),
    (0.160, 0.766, 0.212, 0.208, 0.195),
    (0.270, 0.718, 0.187, 0.185, 0.162),
    (0.370, 0.660, 0.160, 0.162, 0.120),
    (0.450, 0.600, 0.125, 0.125, 0.070),
]
BODY_FAR = (0, 2, 4, 6, 8, 9)


def body_half(up, down, w, level=0):
    if level == 0:
        return [(0, up), (0.86 * w, 0.64 * up), (w, 0.04 * up), (0.76 * w, -0.70 * down), (0, -down)]
    return [(0, up), (w, 0.0), (0, -down)]


def wing_front(y):
    """z of the folded wing's front edge at height y: from the shoulder at the
    neck's base down and back over the breast."""
    return -0.260 + (1.00 - y) * 0.55


def wing_low(z):
    """y of the folded wing's lower edge at z, sloping down to the tips."""
    return 0.650 - (z + 0.05) * 0.34


def feather_tone(c, step=0.07):
    return 0.5 + 0.35 * math.sin(math.floor((c[2] * 0.8 - c[1] * 0.6) / step) * 2.4) + 0.2 * hash3(c * 13.0)


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < wing_front(y):  # the breast
        return mix(WHITE, WHITE_SHADE, 0.10 + 0.25 * hash3(c * 21.0))
    if y < wing_low(z):  # under the wing
        return mix(WHITE_SHADE, WHITE, 0.3 + 0.3 * hash3(c * 17.0))
    return mix(WHITE, CREAM, 0.6 * feather_tone(c))


SLEEK = (0.80, 0.84)  # flight body against the standing one: half-width, depth


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    if not round_:
        kw, kd = SLEEK
        rows = [(z, y, up * kd, dn * kd, w * kw) for z, y, up, dn, w in rows]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = []
    for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows):
        sq = math.sqrt(max(0.2, 1.0 - t[1] ** 2))  # upright heights -> square to the spine
        rings.append(place(p, u, v, full_ring(body_half(up * sq, dn * sq, w, level))))
    skin(m, rings, body_colour, start=path[0] - fr[0][0] * 0.04, end=path[-1] + fr[-1][0] * 0.05,
         jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY])), z])


# ---------------------------------------------------------------- neck
# The thick bare neck: slices square to its middle line, from inside the chest
# up into the head, each with its half-width (the front panel's 0.085-0.09)
# and its depth ahead of the line and behind it, from the side view.
NECK_ROWS = [  # z, y, half-width, front, back
    (-0.195, 0.740, 0.070, 0.070, 0.070),  # at the joint, deep in the chest: stretches as the neck drops
    (-0.275, 0.850, 0.082, 0.085, 0.082),
    (-0.350, 0.950, 0.088, 0.120, 0.090),
    (-0.385, 1.050, 0.088, 0.100, 0.100),
    (-0.372, 1.170, 0.074, 0.072, 0.072),
    (-0.330, 1.285, 0.062, 0.052, 0.048),  # on into the head
]
NECK_FAR = (0, 1, 3, 5)


def neck_half(w, f, b, level=0):
    if level == 0:
        return [(0, f), (0.72 * w, 0.74 * f), (w, 0.05 * f), (0.72 * w, -0.72 * b), (0, -b)]
    return [(0, f), (w, 0.0), (0, -b)]


def collar_top(z):
    """The red collar's upper edge: high at the nape, lower at the throat."""
    return 1.088 + (z + 0.27) * 0.257


def collar_low(z):
    return 1.000 + (z + 0.27) * 0.200


def neck_colour(c):
    y, z = c[1], c[2]
    if y > collar_top(z):
        return mix(BLACK, BLACK_LIGHT, 0.35 * (hash3(c * 19.0) * 0.5 + 0.5) ** 2)
    if y > collar_low(z):
        return mix(RED, RED_DARK, 0.3 * (hash3(c * 23.0) * 0.5 + 0.5))
    return mix(WHITE, WHITE_SHADE, 0.2 + 0.3 * hash3(c * 19.0))


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in NECK_FAR]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    tmp = Model()
    skin(tmp, rings, lambda *_: WHITE, start=path[0] - fr[0][0] * 0.02, end=path[-1] + fr[-1][0] * 0.02,
         jitter=0.002 if level == 0 else 0.0, seed=7, organic=ORGANIC)
    V, T, _ = tmp.arrays()
    # the collar's faces would run into the black and the white: cut them
    # along both edges first, where the collar shows (outside the body)
    show = lambda P: P[1] > 0.90  # noqa: E731
    V, T = split_at(V, T, lambda P: P[1] - collar_top(P[2]), 0.0, show)
    V, T = split_at(V, T, lambda P: P[1] - collar_low(P[2]), 0.0, show)
    V, T = np.asarray(V), np.asarray(T)
    tone = 0.03 + 0.06 * ORGANIC
    C = []
    for t in T:
        cen = V[t].mean(0)
        C.append(np.clip(neck_colour(cen) * (1 + tone * hash3(cen * 3.3)), 0, 1))
    m.add(V, T, C)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 1.320, -0.272])
HEAD_NOSE = np.array([0.0, 1.262, -0.470])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, throat."""
    if level == 0:
        return [(0, a), (0.62 * w, 0.88 * a), (brow * w, 0.40 * a), (0.88 * w, -0.45 * b), (0, -b)]
    return [(0, a), (w, 0.0), (0, -b)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.055, 0.030, 0.050, 0.90)),
    (0.22, (0.080, 0.085, 0.075, 0.94)),
    (0.48, (0.088, 0.105, 0.082, 0.98)),
    (0.74, (0.080, 0.108, 0.078, 1.00)),
    (1.00, (0.054, 0.100, 0.070, 0.96)),
]
HEAD_FAR = (0, 2, 4)
EYE_S = 0.74
EYE_UP = 0.054
EYE_AHEAD = 0.45  # the cast ray's forward share: the front panel sets the eyes inside the head's outline


def head_colour(c, i, j):
    return mix(BLACK, BLACK_LIGHT, 0.45 * (hash3(c * 23.0) * 0.5 + 0.5) ** 2)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.010,
         jitter=0.0 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a black cone in a ring levelled on the face, turned a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.45 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        ray = unit(u * side + t * EYE_AHEAD)
        c, n = surface_hit(HV, HT, c0 + ray * 0.3, -ray)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.20 * max(0.0, x)
            ring.append((x * 0.0150, y * 0.0138))
        _, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0010, sink=0.0008)
        mid = lid.mean(0)
        if level == 0:
            # a black eye on a black head vanished: a ring of the sheet's
            # red-brown iris round it
            pupil = mid + (lid - mid) * 0.62 + o * 0.0012
            skin(m, [lid, pupil], lambda *_: IRIS, start="flat", end=None)
            skin(m, [pupil], lambda *_: EYE, end=mid + o * 0.0040)
        else:
            skin(m, [lid], lambda *_: IRIS, end=mid + o * 0.0035)
    return t, u, v


# The bill: a deep blade along its middle line from inside the face to the
# tip, the lower edge bowed so the tip turns a little up.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.440, 1.262, 0.046, 0.085),
    (-0.509, 1.233, 0.041, 0.082),
    (-0.587, 1.170, 0.029, 0.069),
    (-0.743, 1.057, 0.014, 0.036),
]
BILL_TIP = np.array([0.0, 1.008, -0.830])
BILL_FAR = (0, 2, 3)


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in BILL_FAR]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    if level == 0:  # a ridge falling to the cutting edge, a rounder underside
        half = lambda w, d: [(0, d), (0.80 * w, 0.55 * d), (w, -0.10 * d), (0.62 * w, -0.72 * d), (0, -d)]  # noqa: E731
    else:
        half = lambda w, d: [(0, d), (w, 0.0), (0, -d)]  # noqa: E731
    rings = [place(p, u, v, full_ring(half(w, d))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys = [-r[0] for r in BILL_PATH], [r[1] for r in BILL_PATH]

    def col(c, i, j):
        if c[1] > float(np.interp(-c[2], zs, ys)) + 0.012:  # the culmen catches the light
            return mix(BILL, BILL_RIDGE, 0.45 + 0.3 * (hash3(c * 31.0) * 0.5 + 0.5))
        return mix(BILL, BILL_RIDGE, 0.15 * (hash3(c * 31.0) * 0.5 + 0.5))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# A short white fan under the folded wing tips.
TAIL = [  # z, y, half-width, half-thickness
    (0.300, 0.600, 0.060, 0.032),
    (0.400, 0.545, 0.078, 0.018),
    (0.480, 0.505, 0.082, 0.009),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring([(0, h), (w, 0.0), (0, -h)])) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: TAIL_COL if TAIL_COL is not None else mix(FEATHER, WHITE, 0.3 + 0.3 * hash3(c * 29.0)),
         start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * 0.035, seed=5)


# ---------------------------------------------------------------- wings
# The heron's planform (heron.py) scaled by WING_K to a jabiru's 2.6 m span:
# for each station its distance out from the midline (x), the leading and
# trailing edges (z, back from the root's leading edge) and the thickness;
# then the slotted primaries as separate fingers on the tip bone. A soaring
# stork's wing is broad: the chord grown by CHORD_K about the leading edge.
# Built level in the wing's own frame, then tilted head-up by FLY_TIP about
# the shoulder.
WING_K = 1.40
SPAN_K = 1.0  # the span is 1.86 body lengths already
CHORD_K = 1.30
SHOULDER = np.array([0.100, 1.000, -0.220])  # the right wing's joint, inside the body, rest frame
WRIST_X = 0.48 * WING_K
WRIST_LEAD = -0.056 * WING_K
WING = [(x * WING_K, lead * WING_K, (lead + (trail - lead) * CHORD_K) * WING_K, t) for x, lead, trail, t in [
    (0.060, 0.010, 0.260, 0.044),
    (0.220, 0.008, 0.330, 0.026),
    (0.330, -0.025, 0.305, 0.021),
    (0.480, -0.056, 0.267, 0.017),
    (0.650, -0.030, 0.240, 0.011),
    (0.770, -0.012, 0.205, 0.007),
]]
WING_FAR = (0, 1, 3, 5)
FINGERS = [  # root (x, z), tip (x, z), root width, in the heron's units
    ((0.750, 0.006), (0.912, 0.024), 0.056),
    ((0.754, 0.074), (0.926, 0.096), 0.060),
    ((0.748, 0.140), (0.888, 0.170), 0.054),
    ((0.745, 0.152), (0.878, 0.180), 0.044),  # far level only
]


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, z]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    if level == 0:
        return [(lead, 0.0), (lead + 0.14 * c, 0.52 * t), (lead + 0.42 * c, 0.58 * t), (trail, 0.03 * t),
                (lead + 0.30 * c, -0.28 * t)]
    return [(lead, 0.0), (lead + 0.32 * c, 0.62 * t), (trail, 0.03 * t), (lead + 0.30 * c, -0.28 * t)]


def wing_colour(c, top):
    if not top:
        return mix(UNDERWING, WHITE, 0.3 + 0.3 * hash3(c * 11.0))
    return mix(WHITE, FEATHER, 0.3 + 0.4 * hash3(c * 11.0))


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in WING_FAR]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and 0 < k < len(rows) - 1:
            trail += 0.020  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 4 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface
    up = tilt(np.array([0.0, 1.0, 0.0]))

    def col(c, i, j):
        return wing_colour(c, j < top_n - 1)

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    for q, ((rx, rz), (tx, tz), wd) in enumerate(FINGERS[:3] if level == 0 else FINGERS[::2]):
        rx, rz, tx, tz, wd = rx * WING_K, rz * WING_K * CHORD_K, tx * WING_K, tz * WING_K * CHORD_K, wd * WING_K
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd / 2
        th = 0.006
        ring = np.array([wing_point(side, rx + a * n2[0], yy, rz + a * n2[1]) for a, yy in
                         ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        mid = ring.mean(0)

        def fcol(c, i, j, mid=mid):
            return wing_colour(c, (np.asarray(c) - mid) @ up > 0)

        skin(m, [ring], fcol, start=mid - (tipp - mid) * 0.12, end=tipp)


# ---------------------------------------------------------------- folded wings
# What the standing jabiru shows of its wings: a thin shell over each flank,
# from the bend at the neck's base back to the tips past the tail, cast from
# the spine onto the round body and lifted off it by LIFT.
FOLD_Z = [-0.250, -0.120, 0.020, 0.160, 0.300, 0.400]
FOLD_FAR = (0, 2, 4, 5)
FOLD_TIP = np.array([0.040, 0.490, 0.560])
LIFT = 0.014
THICK = 0.010


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in FOLD_FAR]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 1.00 - (z + 0.260) / 0.55  # above this the wing's front edge passes
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(22.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(22.0)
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.016])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face, against the body
            return WHITE_SHADE
        z, y = c[2], c[1]
        if z > 0.28 + (y - 0.50) * 0.35:  # the flight feathers past the tail
            return mix(FEATHER, WHITE_SHADE, 0.3 * hash3(c * 13.0) + 0.3)
        return mix(WHITE, CREAM, 0.7 * feather_tone(c))

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0):
    """The folded wings and the round standing body, in the rest frame, each
    tagged with its bone: (V, T, C, tags), for export.py's `folded`."""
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
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- legs
# Long black legs: a white thigh inside the belly, the bare tibia, the ankle a
# little thicker, the tarsus to the foot; long toes, three forward, one back.
HIP = np.array([0.090, 0.640, -0.010])
LEG = [  # y, x, z, radius
    (0.640, 0.090, -0.010, 0.040),
    (0.540, 0.098, -0.010, 0.018),
    (0.370, 0.105, -0.012, 0.022),
    (0.300, 0.108, -0.012, 0.0165),
    (0.025, 0.118, -0.014, 0.0155),
]
LEG_FAR = (0, 1, 2, 4)
TOES = [(-0.40, 0.135), (0.0, 0.155), (0.40, 0.125), (math.pi, 0.060)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in LEG_FAR]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 4 if level == 0 else 3
    rings = [place(p, u, v, poly(n, r, r, math.pi / 4 if n == 4 else math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    if side < 0:
        rings = [r[::-1] for r in rings]

    def col(c, i, j):
        if c[1] > 0.62:
            return WHITE_SHADE
        return mix(LEG_COL, BLACK_LIGHT, 0.25 * (hash3(c * 41.0) * 0.5 + 0.5))

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.03, end=foot - UP * 0.015)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.009, foot[2]])
        tipp = base + d * ln - UP * 0.006
        t, u, v = path_frames([base, tipp], lateral=UP)[0]
        ring = place(base, u, v, poly(3, 0.008, 0.007, math.pi / 2))
        if side < 0:
            ring = ring[::-1]
        skin(m, [ring], lambda c, i, j: LEG_COL if np.linalg.norm(c - tipp) > 0.04 else CLAW, start="flat", end=tipp)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library jabiru's rig. The neck bone turns low in the chest, so the
# graze motor's fixed 1.3 rad swings the head down near the water; the head
# bone at the top of the neck, under the back of the skull. Bone, parent,
# joint (traced metres), blend (game metres).
NECK_JOINT = (0.0, 0.720, -0.190)
HEAD_JOINT = (0.0, 1.170, -0.400)
BONES = [
    ("body", None, (0.0, 0.780, 0.020), 0.0),
    ("neck", "body", NECK_JOINT, 0.26),
    ("head", "neck", HEAD_JOINT, 0.06),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.06),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.07),
    ("wing_r", "body", tuple(SHOULDER), 0.06),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.07),
    ("tail", "body", (0.0, 0.610, 0.300), 0.05),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.05),
    ("leg_r", "body", tuple(HIP), 0.05),
]

# How flight.rs folds the wings while the twins swap in (the heron's angles).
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


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    m = Model()
    # the neck is one skin over the neck and head bones (neck+head, not
    # body+neck+head: export.py takes tags in sorted order, and the body's
    # chain gave the head an axis pointing up, which left the bill on the neck)
    marks = [("body", "body", body, ()), ("neck", "neck+head", neck, ()),
             ("head", "head", head, ()), ("bill", "head", bill, ()),
             ("tail", "tail", tail, ()),
             ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
             ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]
    for name, tag, fn, args in marks:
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
        FV, FT, FC, ftags = build_folded(level)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    return V * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    """The spread wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        ax = unit(J["head"] - J["neck"])
        neckish = np.isin(tags, ["neck+head"]) & ((V - J["neck"]) @ ax > 0)
        headish = (tags == "head") | ((tags == "neck+head") & ((V - J["head"]) @ ax > 0))
        Rn = euler_yxz(-FLY_NECK, 0.0, 0.0)
        _turn(V, neckish | headish, J["neck"], Rn)
        Jh = J["neck"] + Rn @ (J["head"] - J["neck"])
        _turn(V, headish, Jh, euler_yxz(FLY_TIP * FLY_HEAD + FLY_NECK, 0.0, 0.0))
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            print("  ", k, int(((T >= a) & (T < b)).all(1).sum()))
        FV, FT, FC, _ = build_folded(lv)
        print("  folded twins", len(FT))
