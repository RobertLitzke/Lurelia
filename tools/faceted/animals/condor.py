"""California condor, traced from refs/condor_flying.jpg (the user's flight-only
sheet: front, side in flight, top, 3/4).

On the condor's own rig (library/creatures/condor.json): body, a neck bone,
head, two-bone wings, tail and two one-bone legs. The code is the hawk's
(hawk.py) with a bare neck and a ruff on the neck bone.

The sheet is flight only, so the body is traced level from the flying side
view, as the gull's: the rest pose is that body standing on its legs, feet on
y = 0, and the perched bird is the round folded twin (build_folded). Its
perched slope is 0, so FEED sets `fly_tip` 0.12 (it flies a little nose-down)
and `fly_head` 0.1 (2026-12-17), and `fly_neck` 0: the bare neck is
already drawn reaching forward and down as it flies. The wings are built level
in their own frame and tilted head-up by FLY_TIP about the shoulder.

Traced at 1.10 m bill tip to tail tip (a real condor is 1.1-1.3 m); SCALE 1.3
makes it 1.43 m against the voxel condor's 1.62 m. The sheet spans 2.23 times
its length; SPAN_K 1.03 gives 3.28 m, the voxel condor's span (the voxel bird
is the hawk's shape, twice its length across). The user's sheet paints it dark
brown with caramel coverts and no white underwing bands, which the voxel
condor has.

The flying top view is the sheet's panel turned a quarter left so the bill
points left (refs/condor_flying_top.png). The side view's mask
(refs/condor_side_mask.png) is the saturation cut with the wings above the back
taken out.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from _form import Perch  # noqa: E402
from kit import *  # noqa: E402,F401,F403

NAME = "condor"
TITLE = "California condor"
GAME_CREATURE = "condor"
SCALE = 1.3
ORGANIC = 1.0
# Traced level, from the flying side view, and stood up for the perch: see PERCH
# below the rig. Level, it stood as a slab on two sticks.
BODY_SLOPE = 0.55
NECK_BEND = 0.50
FLY_TIP = BODY_SLOPE + 0.12  # so it flies a little nose-down
FLY_HEAD = 1.0 - 0.12 * 0.9 / FLY_TIP  # _form.Perch.fly_head(0.12, 0.1)
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD, "fly_neck": NECK_BEND}
SPAN_K = 1.03  # the hand stretched out to the voxel condor's span
CHORD_K = 1.1  # the sheet's chord, grown a little back from the leading edge (2026-12-17)
FLOOR = 0.0
HEAD_FOCUS = tuple(np.array([0.0, 0.46, -0.44]) * SCALE)
SIDE_PX = 1.10 / 530  # the flying side view: bill tip x 1205 to tail tip x 1735
REFS = {
    # the flying side view, the model as traced (no tip) with its legs trailed
    # and wings out; the belly at y 0.30 is the sheet's row 450
    "side": dict(image="refs/condor_flying.jpg", crop=(1180, 240, 1760, 480), mask="refs/condor_side_mask.png",
                 nose_px=25, rump_px=555, ground_px=210 + 0.30 / SIDE_PX, nose_z=-0.55, length=1.10,
                 build=dict(wings="sheet", grounded=True)),
    "top": dict(image="refs/condor_flying_top.png", bg="sat",
                nose_px=33, rump_px=442, mid_px=494, nose_z=-0.55, length=1.10,
                build=dict(wings="flight", grounded=True)),
}

# ---------------------------------------------------------------- colours
SKIN = rgb(206, 136, 118)        # the bare head
SKIN_DARK = rgb(170, 98, 86)
SKIN_LIGHT = rgb(222, 160, 140)
NECK_COL = rgb(178, 104, 90)     # the wrinkled neck, darker
RUFF = rgb(236, 226, 206)
RUFF_SHADE = rgb(206, 192, 168)
BODY_COL = rgb(96, 64, 46)
BODY_DARK = rgb(70, 48, 36)
BACK = rgb(112, 76, 52)
COVERT = rgb(150, 106, 72)
COVERT_LIGHT = rgb(180, 132, 90)  # the caramel bar across the coverts
REMIGES = rgb(82, 64, 54)
PRIMARY = rgb(64, 52, 46)
UNDERWING = rgb(92, 70, 58)
BAR = rgb(76, 56, 46)
TAIL_COL = rgb(70, 54, 46)
TAIL_LIGHT = rgb(92, 72, 60)
TAIL_UNDER = rgb(62, 48, 42)
THIGH = rgb(78, 54, 40)
FOOT = rgb(150, 126, 100)
TALON = rgb(40, 36, 34)
BEAK = rgb(228, 214, 178)
BEAK_TIP = rgb(196, 178, 140)
LID = rgb(150, 82, 72)
EYE = rgb(14, 12, 11)
ACCENTS = [EYE, SKIN, COVERT, COVERT_LIGHT]  # the head and the coverts, which k-means ran together into a pink
BREAST_SHADE = BODY_DARK


# ---------------------------------------------------------------- body
# A level spine from inside the ruff back to the rump, from the flying side
# view: point, the depth to the back (up) and to the belly (down), and the
# half-width from the top view. This is the sleek flying body; perched, the
# round twin is ROUND of it.
BODY = [  # z, y, up, down, half-width
    (-0.250, 0.440, 0.080, 0.090, 0.080),  # inside the ruff
    (-0.200, 0.430, 0.105, 0.118, 0.108),
    (-0.120, 0.420, 0.100, 0.130, 0.124),
    (-0.030, 0.415, 0.088, 0.126, 0.128),
    (0.060, 0.410, 0.070, 0.120, 0.122),
    (0.140, 0.405, 0.060, 0.110, 0.108),
    (0.210, 0.400, 0.050, 0.090, 0.088),
    (0.260, 0.396, 0.036, 0.064, 0.060),
]
FAR_BODY = (0, 1, 3, 5, 7)
ROUND = (1.12, 1.15)  # half-width, depth of the perched body against the flying one


def body_half(up, down, w, level=0):
    pts = [(0, up), (0.52 * w, 0.94 * up), (0.88 * w, 0.62 * up), (w, 0.12 * up), (0.96 * w, -0.32 * down),
           (0.78 * w, -0.68 * down), (0.44 * w, -0.93 * down), (0, -down)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def spine_frame(z):
    """The spine's point at z."""
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [r[1] for r in BODY])), z])


def body_colour(c, i, j):
    z, y = c[2], c[1]
    h = hash3(c * 23.0) * 0.5 + 0.5
    d = y - spine_frame(z)[1]
    if d > 0.0:
        return mix(BACK, COVERT, 0.4 * h)
    return mix(BODY_COL, BODY_DARK, 0.6 * h)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = ROUND if round_ else (1.0, 1.0)
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(body_half(up * kd, dn * kd, w * kw, level)))
             for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows)]
    end = path[-1] + fr[-1][0] * 0.05
    skin(m, rings, body_colour, start=path[0] + fr[0][0] * -0.03, end=end, jitter=0.004 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- neck and ruff
# The bare neck from inside the body out to inside the head, and the white
# ruff round its base: shaggy rings, points pushed in and out by turns.
NECK = [  # z, y, radius
    (-0.230, 0.436, 0.064),
    (-0.290, 0.430, 0.060),
    (-0.340, 0.438, 0.058),
    (-0.385, 0.450, 0.056),  # inside the head
]
RUFF_RINGS = [  # z, y, radius
    (-0.325, 0.452, 0.058),
    (-0.300, 0.445, 0.088),
    (-0.258, 0.438, 0.098),
    (-0.205, 0.432, 0.084),  # inside the body
]
RUFF_SHAG = 0.020
RUFF_LEAN = -0.40


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _ in rows]
    fr = path_frames(path)
    n = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(n, r, r * 1.08, math.pi / 2)) for p, (t, u, v), (_, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        # wrinkles: darker and lighter bands along the neck
        k = int((c[2] + 0.5) / 0.018)
        return mix(NECK_COL, SKIN_DARK if k % 2 else SKIN, 0.4)

    skin(m, rings, col, start=path[0] + fr[0][0] * -0.02, end=path[-1] + fr[-1][0] * 0.02, organic=0.5 * ORGANIC, seed=7)


def ruff(m, level):
    rows = RUFF_RINGS if level == 0 else [RUFF_RINGS[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _ in rows]
    fr = path_frames(path)
    n = 10 if level == 0 else 6
    rings = []
    for k, (p, (t, u, v), (_, _, r)) in enumerate(zip(path, fr, rows)):
        pts = []
        for q in range(n):
            a = 2 * math.pi * q / n + (0.3 if k % 2 else 0.0)
            rr = r + (RUFF_SHAG if q % 2 else -RUFF_SHAG * 0.5) * (1 if 0 < k < len(rows) - 1 else 0.3)
            pts.append((math.cos(a) * rr, math.sin(a) * rr * 1.04))
        ring = place(p, u, v, pts)
        ring[:, 2] += (ring[:, 1] - p[1]) * RUFF_LEAN  # the collar leans forward, its top ahead of its bottom
        rings.append(ring)

    def col(c, i, j):
        return mix(RUFF, RUFF_SHADE, 0.6 * (hash3(c * 19.0) * 0.5 + 0.5))

    skin(m, rings, col, start=path[0] + fr[0][0] * -0.012, end=path[-1] + fr[-1][0] * 0.02, organic=0.0)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.460, -0.360])
HEAD_NOSE = np.array([0.0, 0.434, -0.500])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.64 * w, 0.97 * a), (brow * w, 0.62 * a), (w, 0.10 * a), (0.90 * w, -0.40 * b),
           (0.62 * w, -0.80 * b), (0.26 * w, -0.98 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.044, 0.054, 0.062, 0.92)),
    (0.28, (0.050, 0.076, 0.078, 0.96)),
    (0.55, (0.048, 0.078, 0.072, 1.06)),
    (0.78, (0.038, 0.060, 0.056, 1.06)),
    (1.00, (0.028, 0.042, 0.038, 0.96)),
]
FAR_HEAD = (0, 2, 3, 4)
EYE_S = 0.60
EYE_UP = 0.020
EYE_W, EYE_H = 0.012, 0.0095


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    dy = c[1] - head_at(s)[1]
    h = hash3(c * 29.0) * 0.5 + 0.5
    if dy > 0.045 and 0.3 < s < 0.9:  # the fleshy crest over the forehead
        return mix(SKIN_DARK, SKIN, 0.4 * h)
    if dy < -0.02:  # the throat, darker and wrinkled
        return mix(NECK_COL, SKIN, 0.4 * h)
    return mix(SKIN, SKIN_LIGHT, 0.5 * h)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.14), end=head_at(1.0) + fr[-1][0] * 0.006,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark almond in a red lid band, turned forward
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
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_W, math.sin(2 * math.pi * q / n_lid) * EYE_H)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0012, sink=0.0008)
        mid = lid.mean(0)
        if level == 0:
            skin(m, [outer, lid], lambda *_: LID, start="flat")
            skin(m, [lid], lambda *_: EYE, end=mid + o * 0.002)
        else:
            skin(m, [outer], lambda *_: EYE, end=mid + o * 0.0016)
    return t, u, v


# The ivory bill: deep at the base, hooked at the tip.
BEAK_PATH = [  # z, y, half-width, half-depth (upper mandible)
    (-0.492, 0.447, 0.022, 0.030),
    (-0.515, 0.447, 0.018, 0.027),
    (-0.534, 0.439, 0.013, 0.021),
    (-0.547, 0.422, 0.008, 0.013),
]
BEAK_HOOK = np.array([0.0, 0.390, -0.551])
JAW = [  # the lower mandible, under the upper's front
    (-0.492, 0.420, 0.018, 0.010),
    (-0.516, 0.417, 0.013, 0.007),
]
JAW_TIP = np.array([0.0, 0.416, -0.532])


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
            return mix(BEAK, BEAK_TIP, smooth(-0.52, -0.55, c[2]))

        skin(m, rings, col, start="flat", end=end, organic=0.0)


# ---------------------------------------------------------------- tail
# A broad dark fan, level from the rump.
TAIL = [  # z, y, half-width, half-thickness, droop
    (0.200, 0.404, 0.060, 0.026, 0.000),
    (0.280, 0.392, 0.105, 0.016, 0.006),
    (0.360, 0.378, 0.138, 0.013, 0.012),
    (0.440, 0.364, 0.160, 0.011, 0.016),
    (0.515, 0.352, 0.170, 0.010, 0.018),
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
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * (0.008 + 0.030 * (1.0 - (abs(p[0]) / w_last) ** 2)) for p in rings[-1]]))
    zs, ys = [t[0] for t in TAIL], [t[1] for t in TAIL]

    def col(c, i, j):
        if i == 0:
            return BODY_COL
        h = hash3(c * 29.0) * 0.5 + 0.5
        if c[1] < float(np.interp(c[2], zs, ys)) - 0.002:
            return mix(TAIL_UNDER, TAIL_COL, 0.4 * h)
        return mix(TAIL_COL, TAIL_LIGHT, 0.6 * h)

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.03, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A dark feathered thigh inside the belly, then a bare grey-pink tarsus
# straight down to the foot; blunt toes, a vulture's.
HIP = np.array([0.060, 0.330, 0.020])
LEG = [  # y, x, z, radius
    (0.330, 0.060, 0.020, 0.060),
    (0.240, 0.066, 0.016, 0.054),  # shaggy trousers
    (0.150, 0.068, 0.018, 0.030),
    (0.085, 0.067, 0.008, 0.019),
    (0.025, 0.068, -0.010, 0.021),
]
FAR_LEG = (0, 1, 2, 4)
LEG_FEATHER = 0.125
TOES = [(-0.40, 0.090), (0.0, 0.105), (0.38, 0.088), (math.pi, 0.050)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in FAR_LEG]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > LEG_FEATHER:
            return mix(THIGH, BODY_DARK, 0.5 * (hash3(c * 41.0) * 0.5 + 0.5))
        return FOOT

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.03, end=foot - UP * 0.016)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.012, foot[2]])
        p0 = base + d * 0.006
        p1 = base + d * ln * 0.78 - UP * 0.003
        tipp = base + d * ln - UP * 0.010
        fr2 = path_frames([p0, p1], lateral=UP)
        r = 0.011
        rings = [place(p, u, v, poly(3, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p1), fr2, (r, r * 0.75))]
        skin(m, rings, lambda c, i, j: FOOT, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: TALON, end=tipp)


# ---------------------------------------------------------------- wings
# The planform from the flying top view (refs/condor_flying_top.png, the bill
# to the tail tip 409 px), measured row by row on its saturation mask: for
# each station its distance out from the midline and the leading and trailing
# edges, in pixels from the bill tip. A long, broad arm and hand, then five
# long fingered primaries.
SHEET_PX = 1.10 / 409
SHOULDER = np.array([0.075, 0.470, -0.230])  # the right wing's joint, inside the body
SHOULDER_SHEET = (25 * SHEET_PX, 150 * SHEET_PX)  # that joint on the flying top view (x, z from the bill tip)
WING_SHEET = [(d * SHEET_PX, a * SHEET_PX, b * SHEET_PX, t) for d, a, b, t in [  # out, lead, trail (px), thickness (m)
    (25, 147, 299, 0.056),
    (65, 149, 306, 0.050),
    (110, 151, 316, 0.044),
    (160, 141, 314, 0.036),
    (200, 132, 307, 0.030),
    (250, 140, 287, 0.022),
    (295, 146, 285, 0.017),
    (335, 152, 287, 0.012),
]]
NOTCH = 0.018  # how far the trailing edge cuts in between the secondaries' tips
FINGER_D = 325  # px out where the fingers leave the hand
FINGERS = [((zb * SHEET_PX), (tx * SHEET_PX, tz * SHEET_PX), hc * SHEET_PX) for zb, (tx, tz), hc in [
    # base z at FINGER_D, tip (out, z), half-chord (px)
    (166, (430, 180), 13),
    (194, (458, 216), 14),
    (222, (442, 253), 14),
    (250, (408, 280), 13),
    (274, (372, 291), 11),
]]
FINGER_X = FINGER_D * SHEET_PX


def sheet_x(x):
    """Distance out on the sheet -> out from the midline on the model, the
    part past the shoulder stretched by SPAN_K."""
    return SHOULDER[0] + (x - SHOULDER_SHEET[0]) * SPAN_K


WING = [(sheet_x(x), lead - SHOULDER_SHEET[1], lead + (trail - lead) * CHORD_K - SHOULDER_SHEET[1], t)
        for x, lead, trail, t in WING_SHEET]
WRIST_I = 4
WRIST_X = WING[WRIST_I][0]
WRIST_LEAD = WING[WRIST_I][1]
HAND_X = sheet_x(230 * SHEET_PX)  # the coverts end, the hand's flight feathers begin
FAR_WING = (0, 2, 4, 5, 7)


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
    fingers = FINGERS if level == 0 else [FINGERS[i] for i in (1, 2, 4)]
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
# The perched condor's wings, which the sheet doesn't show: a big shell over
# the flank and back of the round body, caramel coverts in front, the dark
# flight feathers behind, the primaries crossed past the tail. Swapped in for
# the spread wing as the bird folds (heron.py).
FOLD_Z = [-0.220, -0.170, -0.100, -0.020, 0.060, 0.140, 0.200, 0.250]
BLADE = (0.40, 0.75)  # rings of the primaries past the rump, part way to the tip
FOLD_TIP = np.array([0.045, 0.400, 0.540])
LIFT = 0.010
THICK = 0.012
FOLD_TOP = math.radians(14.0)


def wing_low(z):
    """y of the folded wing's lower edge at z."""
    return float(np.interp(z, [-0.22, -0.12, 0.0, 0.12, 0.25], [0.420, 0.355, 0.345, 0.350, 0.370]))


def folded_colour(c, outer, j, n):
    if not outer:
        return REMIGES
    z, y = c[2], c[1]
    tone = hash3(c * 13.0) * 0.5 + 0.5
    if z > 0.16:  # the primaries, crossed over the tail
        return mix(PRIMARY, REMIGES, 0.3 * tone)
    if z < -0.03 + (y - 0.36) * 1.2:  # the coverts, the caramel bar along their back edge
        return mix(COVERT, COVERT_LIGHT, tone)
    return mix(REMIGES, COVERT, 0.3 * tone)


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
        front = 0.470 - (z + 0.220) * 1.4  # the front edge rounds down behind the ruff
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
    if PERCH is not None:
        V = PERCH.move(V, m.tags, folded=True)
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library condor's rig. Bone, parent, joint (traced metres), blend (game
# metres on the scaled model).
BONES = [
    ("body", None, (0.0, 0.410, 0.000), 0.0),
    ("neck", "body", (0.0, 0.448, -0.265), 0.08),
    ("head", "neck", (0.0, 0.458, -0.370), 0.07),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.08),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.10),
    ("wing_r", "body", tuple(SHOULDER), 0.08),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.10),
    ("tail", "body", (0.0, 0.404, 0.200), 0.07),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.06),
    ("leg_r", "body", tuple(HIP), 0.06),
]
PERCH = Perch(BONES, BODY_SLOPE, (0.0, 0.400, 0.060), bend=NECK_BEND)
BONES = PERCH.bones(BONES)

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
    return [("body", "body", body, ()), ("neck", "neck", neck, ()), ("ruff", "neck", ruff, ()),
            ("head", "head", head, ()), ("beak", "head", beak, ()),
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
    if PERCH is not None:
        V = PERCH.move(V, TAGS)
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
    ('folded'), the whole bird posed in a glide ('flight': legs trailed, the
    head turned back up by FLY_HEAD of FLY_TIP, the body tipped forward by
    FLY_TIP), or as the flying side view draws it ('sheet')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "sheet":  # the flying side view as traced: wings out of the way, legs trailed
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.5, 0.0, 0.0))
        for sd, nm in ((-1, "l"), (1, "r")):
            V[(tags == f"wing_{nm}+wing_{nm}_tip") | (tags == f"wing_{nm}_tip")] = SHOULDER * np.array([sd, 1.0, 1.0])
        return V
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
