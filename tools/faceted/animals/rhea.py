"""Greater rhea, traced from refs/rhea_sheet.jpg (the user's four-view sheet, 2576x1449).

Started from the gallimimus (gallimimus.py): the same rig shape (body, neck,
head and two-bone legs), with no tail bone and no arms. The rump's plumes
belong to the body.

Traced from the side panel at 1.55 m from the bill tip to the rump, which
puts it 1.57 m to the crown (the voxel rhea is 1.50 m long and 1.64 m to the
crown). The tables are in the voxel model's frame: the bill tip at z -0.74,
where the voxel one's is, so nothing is shifted. The side panel is cut with
`--bg fit` and a floor cut at 608 (the soft shadow joins the toes). The top
panel's lower half is lost in the cast shadow and toes: `refs/rhea_top_mask.png`
is its upper half cut by `--bg rows`, the toes taken out, filled down to the
midline and mirrored. The top panel lays the neck out flat, so it is scaled
by the front panel's body width (0.77 m across) and only its widths are used.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "rhea"
TITLE = "Greater rhea"
GAME_CREATURE = "rhea"
REFS = {
    "side": dict(image="refs/rhea_sheet.jpg", crop=(1540, 80, 2230, 750), nose_px=21, rump_px=667,
                 ground_px=663, nose_z=-0.74, length=1.55, bg="fit", floor_cut=608, build=dict(pose="sheet")),
    # widths only: the neck lies flat ahead of the body here
    "top": dict(image="refs/rhea_sheet.jpg", crop=(200, 890, 1130, 1320), nose_px=24, rump_px=907,
                mid_px=210, nose_z=0.81 - 1.82, length=1.82, mask="refs/rhea_top_mask.png",
                build=dict(pose="flat")),
}
SCALE = 1.0
HEAD_FOCUS = (0.0, 1.47, -0.52)
ORGANIC = 1.0


# From the side panel: a patchwork of grey-brown feathers, lighter and darker;
# the neck a pale buff grey, dark at its base; a grey head with a dark crown
# and a pale stripe over the eye; a grey flat bill; the bare thighs pale grey,
# the scaled shanks and toes a darker grey-brown.
COAT = rgb(130, 116, 102)
COAT_LIGHT = rgb(188, 176, 158)
COAT_DARK = rgb(84, 74, 66)
DARK = rgb(72, 62, 54)
NECK = rgb(174, 162, 144)
NECK_SHADE = rgb(146, 132, 114)
FACE = rgb(162, 150, 134)
CROWN = rgb(96, 84, 72)
STRIPE = rgb(214, 206, 190)
BILL = rgb(168, 158, 148)
BILL_TIP = rgb(96, 86, 78)
THIGH = rgb(176, 166, 152)
SHIN = rgb(134, 118, 102)
SHIN_FAR = rgb(112, 98, 86)
CLAW = rgb(52, 44, 38)
LID = rgb(84, 72, 62)
EYE = rgb(26, 18, 12)
ACCENTS = [LID, EYE, CLAW]


def mottle(c, base, k=1.0):
    """The sheet's overlapping feathers: some faces lighter, some darker."""
    h = hash3(np.asarray(c) * 3.1 + 1.7)
    if h > 0.35:
        return mix(base, COAT_LIGHT, 0.6 * k)
    if h < -0.40:
        return mix(base, COAT_DARK, 0.7 * k)
    return base


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side columns between the legs, widths from the top panel
    (-0.42, 0.98, 0.80, 0.13, 0.60),  # the breast's front, inside the neck's base
    (-0.32, 1.06, 0.71, 0.23, 0.62),
    (-0.18, 1.14, 0.64, 0.31, 0.64),
    (-0.06, 1.195, 0.61, 0.345, 0.66),
    (0.08, 1.225, 0.595, 0.37, 0.66),
    (0.20, 1.24, 0.59, 0.385, 0.66),
    (0.33, 1.22, 0.59, 0.36, 0.66),
    (0.45, 1.175, 0.59, 0.325, 0.66),
    (0.56, 1.10, 0.59, 0.27, 0.66),
    (0.66, 1.02, 0.58, 0.19, 0.64),
    (0.76, 0.92, 0.60, 0.11, 0.60),  # the rump's plumes
]
FAR_BODY = (0, 2, 4, 6, 8, 10)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.22 * d), (w, top - 0.48 * d),
           (0.93 * w, top - 0.72 * d), (keel * w, top - 0.93 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    # darker over the back and at the breast's front, the base of the neck
    back = smooth(1.02, 1.20, c[1]) * 0.45
    breast = (1.0 - smooth(-0.38, -0.20, c[2])) * smooth(0.72, 0.88, c[1])
    base = mix(COAT, COAT_DARK, back)
    base = mix(base, DARK, 0.9 * breast)
    return mottle(c, base, 1.0 - 0.8 * breast)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.90, -0.47), end=(0, 0.74, 0.82), jitter=0.006 if level == 0 else 0.004,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

# The S neck along a path from inside the breast to inside the head: centre
# (z, y), then half-width, the crest side and the throat side, square to the
# path. From the side mask's front and back edges.
NECK_ROWS = [
    ((-0.38, 0.80), 0.11, 0.12, 0.12),  # deep in the breast
    ((-0.47, 0.96), 0.090, 0.090, 0.100),  # the dark base, running into the breast
    ((-0.50, 1.10), 0.068, 0.075, 0.075),
    ((-0.46, 1.32), 0.058, 0.062, 0.062),
    ((-0.42, 1.43), 0.048, 0.052, 0.052),  # inside the head's back
]
FAR_NECK = (0, 1, 2, 4)


def neck_half(w, a, b):
    return [(0.0, a), (w * 0.72, a * 0.72), (w, a * 0.05), (w * 0.86, -b * 0.55), (w * 0.48, -b * 0.90), (0.0, -b)]


def neck_colour(c, *_):
    # pale buff grey, darkening into the base of the neck; the back of the
    # neck a shade darker than the throat
    base = mix(NECK, NECK_SHADE, smooth(-0.50, -0.40, c[2]) * 0.6)
    dark = 1.0 - smooth(0.98, 1.14, c[1])
    base = mix(base, DARK, 0.92 * dark)
    return mottle(c, base, 0.25 - 0.15 * dark)


def neck(m, level):
    rows = NECK_ROWS if level == 0 else [NECK_ROWS[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for (z, y), *_ in rows]
    rings = [place(p, u, v, full_ring(neck_half(w, a, b)))
             for p, (t, u, v), (_, w, a, b) in zip(path, path_frames(path, flip_up=False), rows)]
    skin(m, rings, neck_colour, start=np.array([0.0, 0.72, -0.34]), end="flat",
         jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.47, -0.37])
HEAD_NOSE = np.array([0.0, 1.425, -0.745])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.50 * w, 0.95 * a), (brow * w, 0.64 * a), (w, 0.18 * a), (0.96 * w, -0.14 * b),
           (jaw * w, -0.34 * b), (0.74 * jaw * w, -0.86 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A round skull, then the flat bill,
    # wider than it is deep
    (0.00, (0.045, 0.040, 0.045, 0.90, 0.92)),  # inside the neck's end
    (0.08, (0.060, 0.085, 0.075, 0.90, 0.88)),
    (0.25, (0.066, 0.108, 0.085, 0.90, 0.84)),  # the crown
    (0.40, (0.058, 0.090, 0.066, 0.90, 0.84)),  # the eyes
    (0.53, (0.042, 0.052, 0.040, 0.92, 0.92)),  # the bill's base
    (0.76, (0.031, 0.019, 0.020, 0.96, 0.96)),
    (0.98, (0.014, 0.007, 0.007, 0.96, 0.96)),
]
FAR_HEAD = (0, 2, 3, 4, 6)
EYE_S = 0.40
EYE_UP = 0.028  # the eye's height above the axis, for views.py
BILL_S = 0.52


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 8]
    ss = [s for s, _ in rows]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= BILL_S:
            if s >= 0.9:
                return BILL_TIP
            return mix(BILL, BILL_TIP, 0.5) if p == 4 else BILL  # the gape along the bill's side
        if p <= 1:
            return CROWN
        if p == 2 and s >= 0.15:
            return STRIPE  # the pale stripe over the eye
        if p >= 6:
            return mix(FACE, NECK, 0.6)
        return mottle(c, FACE, 0.25)

    skin(m, rings, col, start=head_at(-0.06) + np.array([0, 0.01, 0.0]),
         end=head_at(1.005), jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond on the side of the skull, looking out and a little
    # forward (prey).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4  # far: a dark diamond, no lid
    for side in (-1, 1):
        look = unit(u * side * 0.80 - t * 0.45 + v * 0.10)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.017, y * 0.013 - 0.0015 * max(0.0, x)))
        big = [(x * 1.45, y * 1.45) for x, y in ring]
        if level:
            inner = np.array([c + o * 0.002 + tt * x + vv * y for x, y in ring])
            skin(m, [inner], lambda *_: EYE, end=c + o * 0.003)
            continue
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, big, lift=0.002, sink=0.0015, depth=0.0)
        level_ = float((ball - c) @ o)
        rim = np.array([r + o * (0.003 * max(0.0, float((r - c) @ vv)) / 0.013) for r in rim])
        inner = np.array([c + tt * x + vv * y + o * (level_ - 0.005) for x, y in ring])
        skin(m, [outer, rim, inner], lambda c_, i, j: mix(FACE, LID, 0.4) if i == 0 else LID,
             start="flat", end="flat")
        skin(m, [inner], lambda *_: EYE, end=c + o * (level_ - 0.003))
    return t, u, v


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the feathered thigh
# inside the body, the bare drumstick out of the plumes to the ankle, the long
# scaled shank down to the ball of the foot. Square under the body at rest.

HIND = [
    (0.10, 0.10, 0.90, 0.085, 0.11, 0.11),  # inside the hip
    (0.125, 0.13, 0.72, 0.085, 0.11, 0.10),  # the thigh's mass, under the plumes
    (0.125, 0.18, 0.62, 0.058, 0.072, 0.060),  # the bare drumstick
    (0.12, 0.20, 0.555, 0.044, 0.050, 0.042),  # above the ankle: the drumstick's faces end here
    (0.12, 0.21, 0.48, 0.030, 0.036, 0.032),  # the ankle
    (0.12, 0.20, 0.30, 0.022, 0.026, 0.024),
    (0.12, 0.19, 0.10, 0.023, 0.027, 0.025),
    (0.12, 0.18, 0.035, 0.030, 0.040, 0.030),  # ball of the foot
]
FAR_HIND = (0, 1, 2, 3, 4, 6, 7)
# three toes from the ball: yaw out from straight ahead, length
TOES = [(-0.42, 0.10), (0.0, 0.14), (0.40, 0.10)]


def leg(m, level, side, pose="rest"):
    keep = list(range(len(HIND))) if level == 0 else list(FAR_HIND)
    rows = [HIND[i] for i in keep]
    # the sheet steps the near leg forward and the far one back
    stride = {"sheet": (-0.17 if side > 0 else 0.11)}.get(pose, 0.0)
    path = [np.array([x * side, y, z + stride * min(1.0, max(0.0, 1.0 - y / 0.85))]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))
    lower = SHIN if side < 0 else SHIN_FAR

    def col(c, i, j):
        top = mix(THIGH, body_colour(c), smooth(0.60, 0.68, c[1]))
        return mix(lower, top, smooth(0.47, 0.53, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.05, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    ball = path[-1]
    for k, (yaw, ln) in enumerate(TOES):
        yaw = yaw * side * -1.0  # the outer toe turns out
        d = np.array([math.sin(yaw), 0.0, -math.cos(yaw)])
        a = ball + np.array([0.0, -0.012, 0.0]) - d * 0.02
        end = ball + d * ln + np.array([0.0, -0.018, 0.0])
        tip = end + d * 0.025 + np.array([0.0, -0.008, 0.0])
        tpath = [a, end]
        fr = path_frames(tpath, flip_up=False)
        w0 = 0.017 if yaw == 0 else 0.014
        trings = []
        for q, (t, u, v), s in zip(tpath, fr, (1.0, 0.6)):
            trings.append(place(q, u, v, [(0.0, w0 * s), (w0 * s, -0.5 * w0 * s), (-w0 * s, -0.5 * w0 * s)]))
        skin(m, trings, lambda c, i, j: CLAW if i >= 1 else lower, start="flat", end=tip)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 0.9, -0.35])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.95, 1.40, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops the neck by feed_neck and the head by
# feed_head more. Set by script from the posed bill tip's height (see the
# report); the neck joint low in the breast, the head joint part way up the
# neck so the head bone bends the upper neck down too (the gallimimus's way).
FEED = {"feed_neck": 1.9, "feed_head": 0.7, "feed_crouch": 0.0}

# The library rig's bones and parents (library/creatures/rhea.json).
BONES = [
    ("body", None, (0.0, 0.95, 0.15), 0.0),
    ("neck", "body", (0.0, 0.74, -0.30), 0.22),
    ("head", "neck", (0.0, 1.08, -0.50), 0.20),
    ("leg_l", "body", (-0.11, 0.86, 0.11), 0.12),
    ("leg_l_low", "leg_l", (-0.12, 0.50, 0.21), 0.07),
    ("leg_r", "body", (0.11, 0.86, 0.11), 0.12),
    ("leg_r_low", "leg_r", (0.12, 0.50, 0.21), 0.07),
]


def build(level=0, head_turn=0.0, rest=False, pose="rest"):
    if rest:
        head_turn, pose = 0.0, "rest"
    m = Model()
    marks = [("body", "body", body, ()), ("neck", "neck+head", neck, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"leg_{s}", f"leg_{s}+leg_{s}_low", leg, (side, pose))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


HEAD_FOCUS = tuple(np.array(HEAD_FOCUS) * SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
