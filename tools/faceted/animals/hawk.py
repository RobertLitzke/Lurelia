"""Red-tailed hawk, traced from refs/hawk_perched.jpg (perched on a stump:
front, side, top, 3/4) and refs/hawk_flying.jpg (spread: front, side in
flight, top, 3/4).

On the hawk's own rig (library/creatures/hawk.json): body, head, two-bone wings
(inner, then the tip from the wrist), tail and two one-bone legs, no neck bone.
The eagle (eagle.py) is the hawk's `like` child; this module takes its body,
head, beak and tail shapes and the raven's (raven.py) newer wings, folded twins
and flight attitude, since the raven's rig has no neck bone either.

The rest pose is the bird perched, feet on y = 0, traced from the perched side
view, whose body leans head-up about 0.62 rad along its spine. FEED sets
`fly_tip` 0.12 past that, so in flight it flies a little nose-down, and
`fly_head` 0.1, so the head turns back up by only a tenth of it and leads with
the body (2026-12-17: flying birds read too upward). The wings are built
level in their own frame and tilted head-up by FLY_TIP about the shoulder.

Traced at 0.54 m bill tip to tail tip as the perched side view stands (a real
red-tail is about 0.55 m long). SCALE 1.3 makes it about 0.80 m along the body
in a glide, the voxel hawk's 0.78 m. The flying top view gives a span of 1.58
times the glide length; the voxel hawk spans 1.58 m (twice its length), so the
hand is stretched out by SPAN_K to that span.

The stump is left out of the masks: the side and front panels are cropped at
the soles.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "hawk"
TITLE = "Red-tailed hawk"
GAME_CREATURE = "hawk"
SCALE = 1.18
ORGANIC = 1.0
BODY_SLOPE = 0.62  # the perched spine's lean, head-up
FLY_TIP = BODY_SLOPE + 0.12  # so it flies a little nose-down
FLY_HEAD = 0.1
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
SPAN_K = 1.24  # the hand stretched out to the voxel hawk's span
CHORD_K = 1.2  # the chord grown back from the leading edge (2026-12-17: wings a little thin)
FLOOR = 0.0  # the voxel hawk's feet are on its grid's floor
HEAD_FOCUS = tuple(np.array([0.0, 0.40, -0.11]) * SCALE)
REFS = {
    "side": dict(image="refs/hawk_perched.jpg", crop=(1210, 60, 1740, 505), bg="fit",
                 nose_px=20, rump_px=520, ground_px=438, nose_z=-0.20, length=0.54,
                 build=dict(wings="folded", grounded=True)),
    "front": None,
    # the flying top view at the glide's length; bill tip to tail tip
    "top": dict(image="refs/hawk_flying.jpg", crop=(400, 530, 760, 1030), bg="sat",
                nose_px=18, rump_px=337, mid_px=284, nose_z=-0.266, length=0.663,
                build=dict(wings="flight", grounded=True)),
}
del REFS["front"]

# ---------------------------------------------------------------- colours
CROWN = rgb(112, 72, 46)
HEAD_COL = rgb(150, 100, 64)
CHEEK = rgb(204, 182, 150)
THROAT = rgb(228, 214, 188)
BREAST = rgb(234, 220, 190)
BREAST_SHADE = rgb(208, 188, 152)
STREAK = rgb(136, 92, 60)        # the belly band's streaks
BACK = rgb(122, 82, 56)
COVERT = rgb(140, 96, 64)
COVERT_LIGHT = rgb(168, 120, 80)
REMIGES = rgb(100, 76, 58)
PRIMARY = rgb(66, 50, 40)
UNDERWING = rgb(214, 196, 164)
BAR = rgb(112, 74, 50)           # the underwing's dark leading-edge bar
TAIL_COL = rgb(186, 84, 52)
TAIL_LIGHT = rgb(208, 108, 68)
TAIL_UNDER = rgb(204, 124, 90)
THIGH = rgb(214, 192, 154)
FOOT = rgb(230, 186, 66)
TALON = rgb(30, 26, 24)
CERE = rgb(238, 204, 80)
BEAK = rgb(78, 76, 80)
BEAK_TIP = rgb(40, 38, 42)
LID = rgb(98, 70, 46)
EYE = rgb(14, 12, 11)
ACCENTS = [EYE, CERE, FOOT, TALON]


# ---------------------------------------------------------------- body
# A spine from inside the head down through the breast to the rump, in the
# perched attitude, traced from the side view along its normals: point, then
# the depth to the back (up) and to the breast (down), and the half-width from
# the front panel less the folded wings. This is the round perched body (the
# folded twin); in flight the body is SLEEK of it.
BODY = [  # z, y, up, down, half-width
    (-0.088, 0.408, 0.042, 0.034, 0.036),  # the neck, inside the head
    (-0.080, 0.372, 0.086, 0.062, 0.060),
    (-0.062, 0.322, 0.100, 0.090, 0.080),
    (-0.036, 0.276, 0.120, 0.106, 0.092),
    (0.000, 0.236, 0.128, 0.112, 0.098),
    (0.042, 0.204, 0.128, 0.115, 0.096),
    (0.086, 0.180, 0.118, 0.115, 0.088),
    (0.128, 0.160, 0.108, 0.104, 0.074),
    (0.166, 0.146, 0.080, 0.084, 0.058),
    (0.200, 0.134, 0.052, 0.060, 0.040),
]
FAR_BODY = (0, 1, 3, 5, 7, 9)
SLEEK = (0.80, 0.62)  # half-width, depth of the flight body


def body_half(up, down, w, level=0):
    pts = [(0, up), (0.52 * w, 0.94 * up), (0.88 * w, 0.62 * up), (w, 0.12 * up), (0.96 * w, -0.32 * down),
           (0.78 * w, -0.68 * down), (0.44 * w, -0.93 * down), (0, -down)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def spine_frame(z):
    """The spine's point and up (dorsal) normal at z."""
    zs = [r[0] for r in BODY[1:]]
    p = np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY[1:]])), z])
    return p


def body_colour(c, i, j):
    z, y = c[2], c[1]
    h = hash3(c * 23.0) * 0.5 + 0.5
    d = y - spine_frame(z)[1]  # above the spine: the back; below: the breast
    if z < -0.055 and y > 0.33:  # the nape: brown, under the head
        return mix(HEAD_COL, CROWN, 0.4 * h)
    if d > -0.01:
        if z > 0.15:  # the pale uppertail coverts
            return mix(BREAST_SHADE, COVERT_LIGHT, 0.6 * h)
        return mix(BACK, COVERT, 0.45 * h)
    # the pale breast, with the belly band's streaks across the lower breast
    if 0.15 < y < 0.25 and z < 0.06 and h > 0.5:
        return mix(STREAK, BREAST_SHADE, 0.3 * h)
    if y < 0.15:
        return mix(THIGH, BREAST_SHADE, 0.4 * h)
    return mix(BREAST, BREAST_SHADE, 0.55 * h)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(body_half(up * kd, dn * kd, w * kw, level)))
             for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows)]
    end = path[-1] + fr[-1][0] * 0.03
    skin(m, rings, body_colour, start=path[0] + fr[0][0] * -0.015, end=end, jitter=0.003 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.420, -0.046])
HEAD_NOSE = np.array([0.0, 0.410, -0.158])  # the front of the cere, where the beak starts


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow ridge over the eye, cheek, jaw, throat. A flat crown and
    a brow that juts out over the eye (a hawk's scowl)."""
    pts = [(0, a), (0.60 * w, 0.96 * a), (brow * w, 0.58 * a), (w, 0.10 * a), (0.92 * w, -0.36 * b),
           (0.68 * w, -0.76 * b), (0.30 * w, -0.97 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.040, 0.026, 0.040, 0.90)),
    (0.20, (0.050, 0.034, 0.046, 0.92)),
    (0.45, (0.056, 0.038, 0.046, 0.96)),
    (0.65, (0.051, 0.033, 0.040, 1.10)),
    (1.00, (0.021, 0.015, 0.019, 0.96)),
]
FAR_HEAD = (0, 2, 3, 4)
EYE_S = 0.66
EYE_UP = 0.006
EYE_W, EYE_H = 0.011, 0.0088


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    ax = head_at(s)
    h = hash3(c * 29.0) * 0.5 + 0.5
    dy = c[1] - ax[1]
    if dy < -0.022 and s > 0.15:  # the pale throat and chin
        return mix(THROAT, CHEEK, 0.4 * h)
    if s > 0.80 and -0.006 < dy < 0.010 and abs(c[0]) > 0.010:  # the pale lores between the eye and the cere
        return mix(CHEEK, HEAD_COL, 0.25 * h)
    if s > 0.45 and -0.022 <= dy < 0.0:  # the dark cheek stripe back from the gape
        return mix(HEAD_COL, CROWN, 0.6 * h)
    if dy > 0.02:
        return mix(CROWN, HEAD_COL, 0.5 * h)
    return mix(HEAD_COL, CROWN, 0.3 * h)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.14), end=head_at(1.0) + fr[-1][0] * 0.004,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark almond in a lid band under the brow, turned forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.45 + v * 0.02)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_W, math.sin(2 * math.pi * q / n_lid) * EYE_H
                 - 0.0015 * max(0.0, math.cos(2 * math.pi * q / n_lid))) for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0009, sink=0.0006)
        mid = lid.mean(0)
        if level == 0:
            skin(m, [outer, lid], lambda *_: LID, start="flat")
            skin(m, [lid], lambda *_: EYE, end=mid + o * 0.0018)
        else:
            skin(m, [outer], lambda *_: EYE, end=mid + o * 0.0014)
    return t, u, v


# The hooked beak: deep and narrow, the culmen arched down to the hook, with
# the yellow cere at its base. A path along its middle from inside the head.
BEAK_PATH = [  # z, y, half-width, half-depth (upper mandible)
    (-0.148, 0.410, 0.017, 0.019),
    (-0.164, 0.410, 0.014, 0.017),
    (-0.189, 0.395, 0.007, 0.010),
    (-0.195, 0.383, 0.0045, 0.0065),
]
BEAK_HOOK = np.array([0.0, 0.367, -0.193])
JAW = [  # the lower mandible, under the upper's front
    (-0.146, 0.394, 0.014, 0.007),
    (-0.162, 0.393, 0.011, 0.005),
]
JAW_TIP = np.array([0.0, 0.392, -0.176])
CERE_Z = -0.163  # the cere ends here


def beak_half(w, d, level=0):
    pts = [(0, d), (0.55 * w, 0.72 * d), (w, 0.05 * d), (0.80 * w, -0.70 * d), (0, -d)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def beak(m, level):
    for table, end in ((BEAK_PATH, BEAK_HOOK), (JAW, JAW_TIP)):
        rows = table if level == 0 or len(table) < 4 else [table[i] for i in (0, 2, 3)]
        path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
        fr = path_frames(path)
        rings = [place(p, u, v, full_ring(beak_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]

        def col(c, i, j):
            if c[2] > CERE_Z or (c[2] > CERE_Z - 0.006 and c[1] > 0.418):
                return CERE
            return mix(BEAK, BEAK_TIP, smooth(-0.175, -0.192, c[2]))

        skin(m, rings, col, start="flat", end=end, organic=0.0)


# ---------------------------------------------------------------- tail
# The brick-red fan, from inside the rump down and back along the body's
# slope, as the perched sheet holds it; spread a little wider than perched so
# it reads as a fan in flight.
TAIL = [  # z, y, half-width, half-thickness, droop (how far the fan's edges hang below its middle)
    (0.168, 0.150, 0.034, 0.022, 0.000),
    (0.210, 0.116, 0.056, 0.011, 0.004),
    (0.252, 0.082, 0.078, 0.008, 0.008),
    (0.292, 0.048, 0.096, 0.006, 0.010),
    (0.322, 0.020, 0.108, 0.005, 0.010),
]
FAR_TAIL = (0, 2, 4)


def tail_half(w, h, droop, level=0):
    pts = [(0, h), (0.6 * w, 0.8 * h - 0.45 * droop), (w, -droop), (0.6 * w, -0.8 * h - 0.45 * droop), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, dr, level))) for p, (t, u, v), (_, _, w, h, dr) in zip(path, fr, rows)]
    # the fan's end: rounded, the middle feathers longest
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * (0.004 + 0.014 * (1.0 - (abs(p[0]) / w_last) ** 2)) for p in rings[-1]]))
    zs, ys = [t[0] for t in TAIL], [t[1] for t in TAIL]

    def col(c, i, j):
        if i == 0:
            return BACK
        h = hash3(c * 29.0) * 0.5 + 0.5
        # the upper side: brick red; the underside paler
        p_y = float(np.interp(c[2], zs, ys))
        below = (c[1] - p_y) * math.cos(BODY_SLOPE) + 0.0 < -0.001
        if below:
            return mix(TAIL_UNDER, TAIL_COL, 0.3 * h)
        return mix(TAIL_COL, TAIL_LIGHT, 0.5 * h)

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A pale feathered thigh inside the belly, the yellow tarsus angled forward to
# the foot, three toes forward and one back, each with a black talon.
HIP = np.array([0.044, 0.150, 0.038])
LEG = [  # y, x, z, radius
    (0.165, 0.042, 0.036, 0.040),
    (0.105, 0.046, 0.034, 0.031),
    (0.070, 0.047, 0.030, 0.020),
    (0.058, 0.047, 0.026, 0.010),
    (0.018, 0.048, 0.004, 0.010),
]
FAR_LEG = (0, 1, 3, 4)
LEG_FEATHER = 0.062  # the feathered thigh ends here
TOES = [(-0.42, 0.052), (0.0, 0.060), (0.40, 0.050), (math.pi, 0.040)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in FAR_LEG]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > LEG_FEATHER:
            return mix(THIGH, BREAST_SHADE, 0.4 * (hash3(c * 41.0) * 0.5 + 0.5))
        return FOOT

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.02, end=foot - UP * 0.010)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.009, foot[2]])
        p0 = base + d * 0.004
        p1 = base + d * ln * 0.75 - UP * 0.002
        tipp = base + d * ln - UP * 0.008
        fr2 = path_frames([p0, p1], lateral=UP)
        r = 0.0068
        rings = [place(p, u, v, poly(3, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p1), fr2, (r, r * 0.75))]
        skin(m, rings, lambda c, i, j: FOOT, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: TALON, end=tipp)


# ---------------------------------------------------------------- wings
# The planform from the flying top view, measured row by row on its mask (a
# saturation cut, refs/hawk_flying.jpg cropped 400,530,760,1030): for each
# station its distance out from the midline and the leading and trailing
# edges, in pixels from the bill tip, the bill to the tail tip 319 px. A broad
# arm, nearly straight-edged, then five fingered primaries.
SHEET_PX = 0.663 / 319  # metres a pixel at the glide's length
SHOULDER = np.array([0.050, 0.290, -0.058])  # the right wing's joint, inside the body, perched
SHOULDER_SHEET = (28 * SHEET_PX, 96 * SHEET_PX)  # that joint on the flying top view (x, z from the bill tip)
WING_SHEET = [(d * SHEET_PX, a * SHEET_PX, b * SHEET_PX, t) for d, a, b, t in [  # out, lead, trail (px), thickness (m)
    (28, 96, 206, 0.030),
    (60, 96, 214, 0.026),
    (100, 90, 213, 0.021),
    (130, 86, 206, 0.017),
    (155, 88, 198, 0.013),
    (178, 92, 196, 0.010),
]]
NOTCH = 0.010  # how far the trailing edge cuts in between the secondaries' tips
FINGER_D = 168  # px out where the fingers leave the hand
FINGERS = [((zb * SHEET_PX), (tx * SHEET_PX, tz * SHEET_PX), hc * SHEET_PX) for zb, (tx, tz), hc in [
    # base z at FINGER_D, tip (out, z), half-chord (px)
    (98, (238, 104), 10),
    (118, (262, 126), 11),
    (139, (268, 150), 11),
    (160, (254, 172), 11),
    (180, (232, 190), 10),
]]
FINGER_X = FINGER_D * SHEET_PX


def sheet_x(x):
    """Distance out on the sheet -> out from the midline on the model, the
    part past the shoulder stretched by SPAN_K."""
    return SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K


WING = [(sheet_x(x), lead - SHOULDER_SHEET[1], lead + (trail - lead) * CHORD_K - SHOULDER_SHEET[1], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_I = 3
WRIST_X = WING[WRIST_I][0]
WRIST_LEAD = WING[WRIST_I][1]
HAND_X = sheet_x(130 * SHEET_PX)  # the coverts end, the hand's flight feathers begin
FAR_WING = (0, 2, 3, 5)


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
    return wing_point(side, sheet_x(x), y, z - SHOULDER_SHEET[1])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.12 * c, 0.55 * t), (lead + 0.40 * c, 0.60 * t), (lead + 0.70 * c, 0.34 * t),
           (trail, 0.03 * t), (lead + 0.50 * c, -0.20 * t), (lead + 0.10 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def upper_colour(c, f):
    """The upper wing at |x|, f 0 at the leading edge to 1 at the trailing edge."""
    x = abs(c[0])
    tone = hash3(c * 13.0) * 0.5 + 0.5
    if x < HAND_X and f < 0.5:  # the coverts, mottled lighter
        return mix(COVERT, COVERT_LIGHT, tone)
    if f > 0.8:  # the flight feathers' dark tips
        return mix(PRIMARY, REMIGES, 0.4 * tone)
    return mix(REMIGES, COVERT, 0.35 * tone)


def lower_colour(c, f):
    """The pale underwing with its dark bar along the leading edge and a dark
    trailing edge."""
    x = abs(c[0])
    tone = hash3(c * 11.0) * 0.5 + 0.5
    if f < 0.2 and x < WRIST_X + 0.02:
        return mix(BAR, COVERT, 0.3 * tone)
    if f > 0.8:
        return mix(REMIGES, UNDERWING, 0.45 * tone)
    return mix(UNDERWING, BREAST_SHADE, 0.5 * tone)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and 2 <= k < len(rows) - 1:
            trail -= NOTCH  # the notches between the secondaries' tips
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface
    nr = len(rings[0])

    def col(c, i, j):
        # face j joins ring points j and j + 1: points 0..top_n-1 run over the
        # upper surface from the leading edge to the trailing edge
        if j >= top_n - 1:
            return lower_colour(c, 1.0 - (j - top_n + 1.5) / (nr - top_n + 1))
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    # the fingered primaries: thin lenses from inside the hand out to the tips
    fingers = FINGERS if level == 0 else FINGERS[::2]
    for k, (zb, (tx, tz), hc) in enumerate(fingers):
        t = 0.006
        d = np.array([tx - FINGER_X, tz - zb])
        d = d / np.linalg.norm(d)
        nrm = np.array([-d[1], d[0]])
        if level == 1:
            hc *= 1.4
        stations = [((FINGER_X, zb), hc, t)]
        if level == 0:
            for f, k in ((0.70, 0.85),):
                stations.append(((FINGER_X + (tx - FINGER_X) * f, zb + (tz - zb) * f), hc * k, t * (1.0 - 0.5 * f)))
        frs = []
        for (px, pz), w, th in stations:
            pts = [(px - nrm[0] * w, 0.0, pz - nrm[1] * w), (px, th, pz), (px + nrm[0] * w, 0.0, pz + nrm[1] * w),
                   (px, -th * 0.5, pz)]
            frs.append(np.array([sheet_point(side, *p) for p in pts]))
        tip = sheet_point(side, tx, 0.0, tz)
        tilt_up = tilt(np.array([0.0, 1.0, 0.0]))

        def fcol(c, i, j, ring=frs[-1]):
            ctr = ring.mean(0)
            upper = (np.asarray(c) - ctr) @ tilt_up > 0
            tone = hash3(np.asarray(c) * 17.0) * 0.5 + 0.5
            return mix(PRIMARY, REMIGES, 0.3 * tone) if upper else mix(REMIGES, PRIMARY, 0.5 * tone)

        skin(m, frs, fcol, start="flat", end=tip)


# ---------------------------------------------------------------- folded wings
# What the perched hawk shows of its wings: a big shell over the flank and
# back, mottled coverts in front, the dark flight feathers behind, the
# primaries crossing down over the tail. Swapped in for the spread wing as the
# bird folds (heron.py).
FOLD_Z = [-0.066, -0.040, -0.005, 0.035, 0.075, 0.115, 0.150, 0.180]
BLADE = (0.40, 0.75)  # rings of the primaries past the rump, part way to the tip
FOLD_TIP = np.array([0.028, 0.062, 0.312])
LIFT = 0.006
THICK = 0.007
FOLD_TOP = math.radians(14.0)


def wing_low(z):
    """y of the folded wing's lower edge at z, from the perched side view."""
    return float(np.interp(z, [-0.08, -0.04, 0.0, 0.05, 0.10, 0.15, 0.20], [0.290, 0.200, 0.140, 0.118, 0.105, 0.098, 0.090]))


def folded_colour(c, outer, j, n):
    if not outer:
        return REMIGES
    z, y = c[2], c[1]
    tone = hash3(c * 13.0) * 0.5 + 0.5
    if z > 0.17 + (y - 0.15) * 0.4:  # the primaries, crossed over the tail
        return mix(PRIMARY, REMIGES, 0.3 * tone)
    if z < 0.06 + (0.30 - y) * 0.5:  # the coverts' line slants back toward the wing's lower edge
        return mix(COVERT, COVERT_LIGHT, tone) if (j + int(tone * 3)) % 2 else mix(BACK, COVERT, tone)
    return mix(REMIGES, COVERT, 0.35 * tone)


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4, 7)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.330 - (z + 0.066) * 2.4  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_frame(z)
        lo_y = lower_y(z)
        a, b = math.radians(18.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = FOLD_TOP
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
    front = np.mean(rings[0], 0) - np.array([0.0, -0.006, 0.012])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    last = rings[-1]
    mid = last.mean(0)
    for t in (BLADE if level == 0 else BLADE[:1]):
        rings.append(mid + (tip - mid) * t + (last - mid) * (1.0 - 0.7 * t))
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


# The library hawk's rig. Bone, parent, joint (traced metres), blend (game
# metres on the scaled model).
HEAD_JOINT = (0.0, 0.372, -0.070)
BONES = [
    ("body", None, (0.0, 0.230, 0.000), 0.0),
    ("head", "body", HEAD_JOINT, 0.055),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.040),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.050),
    ("wing_r", "body", tuple(SHOULDER), 0.040),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.050),
    ("tail", "body", (0.0, 0.150, 0.165), 0.040),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.035),
    ("leg_r", "body", tuple(HIP), 0.035),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`), as the raven's:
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
    return [("body", "body", body, ()), ("head", "head", head, ()), ("beak", "head", beak, ()),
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
    the head turned back up by FLY_HEAD of FLY_TIP, the body tipped forward by
    FLY_TIP."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP * FLY_HEAD, 0.0, 0.0))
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
        sp = Vf[:, 0].max() - Vf[:, 0].min()
        L = Vf[:, 2].max() - Vf[:, 2].min()
        print(f"  flight (game m): span {sp:.3f}, bill tip z {Vf[:, 2].min() / SCALE:.3f}, tail z {Vf[:, 2].max() / SCALE:.3f}, "
              f"length {L:.3f} (traced {L / SCALE:.3f}), span/length {sp / L:.2f}")
