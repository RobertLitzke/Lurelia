"""Black oystercatcher, traced from refs/oystercatcher_sheet.jpeg (the user's four-view
sheet of a standing oystercatcher: front, side, top and three-quarter; no
flying views).

From the snowy plover (snowy_plover.py): the same folded twins and plover
wings on the library oystercatcher's rig (library/creatures/black_oystercatcher.json:
body, a neck bone, head, two-bone wings, a tail and two one-bone legs), with a
short thick neck skin as the goose's (tagged `neck+head`). A stocky dark bird
on pale pink legs: the head, neck and breast slate black, the back, wings and
belly dark brown, a long straight orange-red bill, and a yellow eye in a red
eye-ring.

The rest pose is the bird standing, feet on y = 0 (the voxel oystercatcher's
lowest voxel is on its grid's floor, so no `FLOOR` lift). The side view's body
axis slopes about 0.12 rad down to the tail, so FLY_TIP is that, written into
the mesh file (`FEED`), and the body flies level; the rig's 0.3 would fly it
nose-down. The wings are built level in their own frame and tilted head-up by
FLY_TIP about the shoulder.

Traced at 0.41 m bill tip to tail tip: the voxel oystercatcher is 0.42 m long
and 0.26 m to the crown; the sheet's bird is taller for its length (0.29 m at
0.41), so 0.41 splits the difference. The sheet has no flying view: the wing is
the plover's long pointed wing at an oystercatcher's span (1.75 lengths, 0.72 m).

The top view's lower half is lost in its cast shadow, so its mask
(refs/oystercatcher_top_mask.png) is the clean upper half mirrored.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "black_oystercatcher"
TITLE = "Black oystercatcher"
GAME_CREATURE = "black_oystercatcher"
HEAD_FOCUS = (0.0, 0.245, -0.10)
SCALE = 1.0
ORGANIC = 1.0
FLY_TIP = 0.24  # 0.12 more than the standing body's own slope: its rings' midline falls 0.12 rad to the tail
FLY_NECK = 0.25  # the head reaches a little ahead of the breast in flight
FEED = {"fly_tip": FLY_TIP, "fly_neck": FLY_NECK, "feed_head": -0.50, "fly_head": 0.5}
# export.py carries the body's front with the neck; the head joint sits under
# the skull, so the neck's last slice already runs into the head.
CARRY = ["neck"]
REFS = {
    # --bg fit, the floor cut above the toes (the shadow joins them)
    "side": dict(image="refs/oystercatcher_sheet.jpeg", crop=(1400, 100, 2320, 745), bg="fit", nose_px=25, rump_px=882,
                 ground_px=635, floor_cut=598, nose_z=-0.21, length=0.41, build=dict(wings="folded")),
    # the top view, its clean upper half mirrored (the shadow joins the lower)
    "top": dict(image="refs/oystercatcher_sheet.jpeg", crop=(170, 900, 1160, 1290), mask="refs/oystercatcher_top_mask.png",
                nose_px=25, rump_px=952, mid_px=180, nose_z=-0.21, length=0.41, build=dict(wings="folded")),
}

# Slate black on the head, neck and breast; dark brown on the back, wings and
# belly; a faint sheen in the lighter facets. Medians from the side panel, the
# slate and brown taken about an eighth darker toward the bird's black-brown.
SLATE = rgb(54, 53, 60)
SLATE_SHEEN = rgb(80, 80, 92)
BROWN = rgb(62, 49, 42)
BROWN_DARK = rgb(42, 34, 30)
WING_COV = rgb(88, 70, 60)
WING_EDGE = rgb(118, 96, 82)     # the paler feather edges
WING_MID = rgb(60, 48, 41)
PRIMARY = rgb(46, 39, 34)
UNDERWING = rgb(52, 44, 40)
TAIL_COL = rgb(52, 44, 38)
BILL = rgb(222, 84, 54)
BILL_TIP = rgb(236, 128, 92)
LEGS = rgb(206, 156, 148)
LEGS_SHADE = rgb(172, 122, 116)
IRIS = rgb(232, 192, 48)
EYE_RING = rgb(206, 52, 36)
PUPIL = rgb(14, 12, 12)
ACCENTS = [IRIS, EYE_RING, PUPIL, BILL]


def tone(col, c, seed, amount=0.10, dark=None):
    """A facet's tone: col mixed a little toward `dark` (or a darker col) by hash."""
    d = dark if dark is not None else np.asarray(col) * 0.82
    return mix(col, d, amount * (hash3(c * seed) * 0.5 + 0.5))


def slate(c, seed=17.0):
    return tone(SLATE, c, seed, 0.6, SLATE_SHEEN)


# ---------------------------------------------------------------- body
# Sections square to the length: z, top, bottom, half-width. From the side
# view's columns and the top view's half-widths. The front stays low under
# the neck skin, which makes the throat and the breast's front. This is the
# round standing body (the folded twin); in flight the body is SLEEK of it.
BODY = [
    (-0.098, 0.198, 0.150, 0.034),
    (-0.076, 0.222, 0.124, 0.050),
    (-0.046, 0.236, 0.103, 0.062),
    (-0.010, 0.236, 0.092, 0.068),
    (0.030, 0.224, 0.094, 0.066),
    (0.072, 0.204, 0.103, 0.057),
    (0.112, 0.185, 0.114, 0.043),
]
BODY_START = (0.0, 0.176, -0.114)
BODY_END = (0.0, 0.150, 0.150)
FAR_BODY = (0, 2, 3, 5, 6)
SLEEK = (0.86, 0.88)  # half-width, depth of the flight body


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.68 * w, top - 0.12 * d), (w, top - 0.45 * d), (0.84 * w, top - 0.76 * d),
           (0.42 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def wing_low(z):
    """y of the folded wing's lower edge at z, from the side view."""
    return float(np.interp(z, [-0.060, -0.040, -0.020, 0.020, 0.090, 0.160], [0.175, 0.150, 0.135, 0.127, 0.129, 0.134]))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if z < -0.060 or (z < -0.035 and y > 0.150):  # the slate breast, as the neck
        return slate(c)
    if y < wing_low(z) - 0.004:  # the belly
        return tone(BROWN_DARK, c, 19.0, 0.5, BROWN)
    return tone(BROWN, c, 19.0, 0.6, BROWN_DARK)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END,
         jitter=0.0012 if level == 0 else 0.0, seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- neck
# Short and thick: slices square to its middle line, from inside the chest up
# into the head. Its front is the throat and the breast's front, its back the
# nape running down onto the back.
NECK_ROWS = [  # z, y, half-width, front, back
    (-0.068, 0.168, 0.042, 0.046, 0.030),
    (-0.078, 0.204, 0.034, 0.039, 0.036),
    (-0.080, 0.230, 0.029, 0.034, 0.038),  # the nape, as wide as the head's back so no waist shows
    (-0.082, 0.252, 0.024, 0.026, 0.030),  # on into the head
]
NECK_FAR = (0, 1, 2, 3)  # the same slices at both levels round the head joint


def neck_half(w, f, b, level=0):
    if level == 0:
        return [(0, f), (w, 0.15 * f), (0.70 * w, -0.70 * b), (0, -b)]
    return [(0, f), (w, 0.0), (0, -b)]


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in NECK_FAR]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path, flip_up=False)  # v ahead of the line
    rings = [place(p, u, v, full_ring(neck_half(w, f, b, level))) for p, (t, u, v), (_, _, w, f, b) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: slate(c, 23.0), start=path[0] - fr[0][0] * 0.012, end=path[-1] + fr[-1][0] * 0.012,
         jitter=0.0008 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.255, -0.042])
HEAD_NOSE = np.array([0.0, 0.241, -0.122])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.62 * w, 0.93 * a), (brow * w, 0.55 * a), (w, 0.02 * a), (0.84 * w, -0.45 * b),
           (0.50 * w, -0.86 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A round crown, a steep forehead
    (0.00, (0.019, 0.010, 0.020, 0.90)),
    (0.22, (0.026, 0.026, 0.026, 0.94)),
    (0.52, (0.029, 0.041, 0.031, 0.98)),
    (0.82, (0.025, 0.045, 0.027, 1.00)),
    (1.00, (0.016, 0.036, 0.018, 1.00)),
]
FAR_HEAD = (0, 2, 3, 4)
EYE_S = 0.695
EYE_UP = 0.020
EYE_R = 0.0080   # the red eye-ring's outer edge
IRIS_K = 0.72    # the iris's edge, of EYE_R
PUPIL_K = 0.30


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: slate(c, 29.0), start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.001,
         jitter=0.0005 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a red ring round a yellow iris with a small black pupil, turned a
    # little forward (prey: a small share), seated by a ray in from the side
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5
    for side in (-1, 1):
        look = unit(u * side * 0.88 + t * 0.34 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid + 0.3) * EYE_R, math.sin(2 * math.pi * q / n_lid + 0.3) * EYE_R)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0006, sink=0.0005)
        mid = lid.mean(0)
        if level == 0:
            iris = np.array([mid + (p - mid) * (IRIS_K / 0.78) + o * 0.0004 for p in lid])
            pupil = np.array([mid + (p - mid) * (PUPIL_K / 0.78) + o * 0.0010 for p in lid])
            # span 0 the ring, 1 the iris, the end cap the pupil (the hidden start cap -1)
            cols = {0: EYE_RING, 1: IRIS, 2: PUPIL, -1: PUPIL}
            skin(m, [outer, iris, pupil], lambda cc, i, j: cols[i], start="flat", end=mid + o * 0.0013)
        else:
            skin(m, [outer], lambda *_: IRIS, start="flat", end=mid + o * 0.0010)
    return t, u, v


# The bill: long, straight, deeper than wide, orange-red, the tip paler.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.116, 0.2440, 0.0120, 0.0190),  # inside the head
    (-0.134, 0.2370, 0.0096, 0.0140),
    (-0.165, 0.2210, 0.0072, 0.0112),
    (-0.195, 0.2040, 0.0045, 0.0074),
]
BILL_END = np.array([0.0, 0.1962, -0.2105])


def bill_half(w, d, level=0):
    if level == 0:
        return [(0, d), (w, 0.35 * d), (0.9 * w, -0.45 * d), (0, -d)]
    return [(0, d), (w, 0.0), (0, -d)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 1, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[2] < -0.188:
            return BILL_TIP
        return BILL

    skin(m, rings, col, start="flat", end=BILL_END)


# ---------------------------------------------------------------- tail
# Short and square, under the primaries.
TAIL = [  # z, y, half-width, half-thickness
    (0.105, 0.142, 0.020, 0.010),
    (0.150, 0.131, 0.025, 0.006),
    (0.186, 0.124, 0.024, 0.004),
]


def tail_half(w, h, level=0):
    return [(0, h), (w, 0.0), (0, -h)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: a squared end."""
    return 0.018 - 0.004 * min(1.0, abs(p[0]) / max(w, 1e-6))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, lambda c, *_: tone(TAIL_COL, c, 29.0, 0.4, PRIMARY), start=path[0] - fr[0][0] * 0.012, end="flat",
         organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly, a short bare pink tibia to the heel,
# then the tarsus a little forward and down to the foot: three long toes
# forward, no hind toe.
HIP = np.array([0.030, 0.108, 0.014])
LEG = [  # y, x, z, radius
    (0.108, 0.030, 0.014, 0.0110),
    (0.064, 0.031, 0.023, 0.0064),  # the heel
    (0.006, 0.031, 0.012, 0.0045),
]
TOES = [(-0.42, 0.028), (0.0, 0.036), (0.42, 0.028)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 4 if level == 0 else 3
    rings = [place(p, u, v, poly(n, r, r, math.pi / 4)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > 0.094:
            return tone(BROWN_DARK, c, 41.0, 0.3, BROWN)
        return tone(LEGS, c, 41.0, 0.5, LEGS_SHADE)

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.008, end=foot - UP * 0.004)
    for ang, ln in TOES if level == 0 else TOES[1:2]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.0030, foot[2]])
        tipp = base + d * ln - UP * 0.0028
        fr2 = path_frames([base, tipp], lateral=UP)
        r = 0.0030
        ring = place(base + d * 0.002, fr2[0][1], fr2[0][2], poly(3, r, r, math.pi / 2))
        skin(m, [ring], lambda c, i, j: tone(LEGS, c, 43.0, 0.4, LEGS_SHADE), start=base - d * 0.004, end=tipp)


# ---------------------------------------------------------------- wings
# No flying view on the sheet: the plover's long, pointed wing at an
# oystercatcher's span. For each station its distance out from the shoulder,
# the leading and trailing edges (z from the shoulder's) and the thickness.
SHOULDER = np.array([0.030, 0.205, -0.040])  # the right wing's joint, inside the body
WING_PLAN = [  # out, lead, trail, thickness
    (0.000, -0.012, 0.086, 0.0120),
    (0.055, -0.018, 0.086, 0.0100),  # the inner wing's own band: past it every corner is on the hand's side
    (0.105, -0.024, 0.082, 0.0085),  # the wrist
    (0.190, -0.014, 0.058, 0.0060),
    (0.262, 0.004, 0.052, 0.0040),
    (0.310, 0.024, 0.056, 0.0028),
]
WING_TIP_PLAN = (0.338, 0.052)
# The wing read thin and short in flight (2026-12-17): longer, and the
# chord grown back from the leading edge.
SPAN_K = 1.15
CHORD_K = 1.5
WING = [(SHOULDER[0] + x * SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + lead + (trail - lead) * CHORD_K, t) for x, lead, trail, t in WING_PLAN]
WRIST = 2
WRIST_X = WING[WRIST][0]
WRIST_LEAD = WING[WRIST][1]
HAND_X = SHOULDER[0] + 0.150 * SPAN_K  # the coverts end, the dark primaries begin
FAR_WING = (0, 1, 2, 4, 5)  # the same stations round the wrist as the near level


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([x - SHOULDER[0], y, z - SHOULDER[2]]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.30 * c, 0.60 * t), (lead + 0.55 * c, 0.45 * t), (trail, 0.03 * t),
           (lead + 0.40 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 4)]


def upper_colour(c, j):
    """Upper wing faces: the coverts brown with pale edges, the flight feathers darker."""
    x = abs(c[0])
    if x < HAND_X:
        return tone(WING_COV, c, 13.0, 0.5, WING_MID) if j == 0 else tone(WING_MID, c, 13.0, 0.5, PRIMARY)
    return tone(PRIMARY, c, 13.0, 0.4, rgb(70, 60, 52))


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)])
             for x, lead, trail, t in rows]
    top_n = 3 if level == 0 else 2  # faces j < top_n are the upper surface

    def col(c, i, j):
        if j >= top_n:
            return tone(UNDERWING, c, 13.0, 0.3, PRIMARY)
        return upper_colour(c, j)

    tx, tz = WING_TIP_PLAN
    tip = wing_point(side, SHOULDER[0] + tx * SPAN_K, 0.0, SHOULDER[2] + tz)
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the standing bird shows of its wings: a big brown shell over the flank
# and back, the coverts' pale edges, and the dark primaries crossed over the
# tail. Swapped in for the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.050, -0.022, 0.012, 0.050, 0.090, 0.128]
FOLD_TIP = np.array([0.010, 0.148, 0.200])
LIFT = 0.0025
THICK = 0.004
PRIMARY_Z = 0.095  # the primaries show behind here, along the wing's lower edge


def folded_colour(c, outer, j, n):
    if not outer:
        return WING_MID
    z = c[2]
    if z > PRIMARY_Z and (j >= n - 2 or z > 0.125):  # the dark primaries over the tail
        return tone(PRIMARY, c, 11.0, 0.4, rgb(70, 60, 52))
    if j == n - 1 and z > -0.020:  # the pale edges of the tertials and coverts
        return tone(WING_EDGE, c, 11.0, 0.4, WING_COV)
    return tone(WING_COV, c, 11.0, 0.6, WING_MID)


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 5)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.215 - (z + 0.062) * 5.0  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(8.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(8.0)  # the two shells all but meet over the spine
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
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library oystercatcher's rig. Bone, parent, joint, blend (game metres).
# The graze motor drops the neck 1.3 rad and the head by feed_head. The neck
# joint sits low and well back in the chest and the head joint forward under
# the skull, so the drop carries the head joint down ahead of the breast and
# the bill reaches the ground: searched by script (bill tip 3 mm up, 2 mm
# into the sand at the deepest bob, the bill 83 degrees down). With the joint
# higher or further forward the tip stopped 1-2 cm short whatever feed_head.
NECK_JOINT = (0.0, 0.150, -0.025)
HEAD_JOINT = (0.0, 0.222, -0.088)
BONES = [
    ("body", None, (0.0, 0.165, 0.000), 0.0),
    ("neck", "body", NECK_JOINT, 0.035),
    ("head", "neck", HEAD_JOINT, 0.020),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.014),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.020),
    ("wing_r", "body", tuple(SHOULDER), 0.014),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.020),
    ("tail", "body", (0.0, 0.140, 0.105), 0.015),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.012),
    ("leg_r", "body", tuple(HIP), 0.012),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the
# plover's: with folded twins it only steers the spread wing while it shrinks.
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
    return [("body", "body", body, ()), ("neck", "neck+head", neck, ()), ("head", "head", head, ()),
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
        # as the game draws it standing: the spread wings gone into the
        # shoulders, the folded ones on the flanks, the round body for the sleek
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
    """The wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in a glide ('flight'): legs trailed,
    the neck leaned out by FLY_NECK, the head turned back up, the body tipped
    forward by FLY_TIP."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        ax = unit(J["head"] - J["neck"])
        neckish = (tags == "neck+head") & ((V - J["neck"]) @ ax > 0)
        headish = (tags == "head") | ((tags == "neck+head") & ((V - J["head"]) @ ax > 0))
        Rn = euler_yxz(-FLY_NECK, 0.0, 0.0)
        _turn(V, neckish | headish, J["neck"], Rn)
        Jh = J["neck"] + Rn @ (J["head"] - J["neck"])
        _turn(V, headish, Jh, euler_yxz(FLY_TIP + FLY_NECK, 0.0, 0.0))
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
        cnt = {}
        for k, (a, b) in RANGES.items():
            cnt[k] = int(((T >= a) & (T < b)).all(1).sum())
        print("  tris: " + ", ".join(f"{k} {v}" for k, v in cnt.items()))
        FV, FT, FC, _ = build_folded(lv)
        Vf, Tf, _ = build(lv, wings="folded")
        print(f"  folded twins: {len(FT)} tris; perched bird {len(Tf)} tris")
        Vf, _, _ = build(lv, wings="flight")
        print(f"  flight: bill tip z {Vf[:, 2].min():.3f}")
