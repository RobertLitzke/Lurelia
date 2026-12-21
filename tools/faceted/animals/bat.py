"""Small brown bat, traced from refs/bat_flying.jpg (the user's flight sheet: front,
side, top and three-quarter views of a bat on the wing).

The rig is the library bat's (library/creatures/bat.json), a bird's: body,
head, two-bone wings (the arm to the wrist on wing_*, the hand from the wrist
on wing_*_tip), a tail and one-bone legs, posed by anim/flight.rs (movement
"flutter", flight "flap"). From the gull (gull.py) it takes the head, eyes,
folding and tilt; the wing is a bat's own: slim dark-tan bones (arm, thumb
and four fingers) standing just proud of thin closed membrane panels, one
panel between each pair of fingers, the trailing edge scalloped between the
finger tips and running back to the ankle. The tail membrane spans the legs
to the tail tip and is tagged `tail`.

The rest pose is the bat level as the sheet's side view flies it, wings
spread, legs hanging: flight.rs swings the legs back 1.4 rad in flight
(Role::Leg), so the legs are traced trailing as the sheet has them and turned
forward by that much for the rest pose. In a glide they come back to the
membranes' corners at the ankles.

The membranes near the body stay with it: export.py weights a wing vertex to
the body (the bone's parent) behind the shoulder's plane square to the arm,
blending to the wing over WING_BLEND, so the inner membrane stretches between
flank and arm through the strokes and its corner at the ankle stays put.

Traced at a real big brown bat's size: 0.128 m nose to tail tip, 0.27 m span.
The voxel bat is about 1.3x that (0.35 m span, 0.17 m long); SCALE is halfway.
"""
import math
import os
import sys

import numpy as np
from scipy.spatial import Delaunay

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bat"
TITLE = "Bat"
GAME_CREATURE = "bat"
HEAD_FOCUS = (0.0, 0.112, -0.068)
SCALE = 1.15
ORGANIC = 1.0
# Flight attitude (2026-12-17): traced level from the flying side view,
# it flies a little nose-down (as the gull); the head turns back up by only
# FLY_HEAD of that. The outer wing is built tilted head-up by FLY_TIP, so it
# comes level in a glide; the membrane by the body isn't, so it meets the legs.
FLY_TIP = 0.12
FLY_HEAD = 0.1
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
LEG_SWING = 1.4  # flight.rs: legs pitch -1.4 rad in flight

REFS = {
    "side": dict(image="refs/bat_flying.jpg", crop=(1580, 100, 2260, 580), nose_px=27, rump_px=656, ground_px=847,
                 nose_z=-0.075, length=0.128, build=dict(wings="sheet")),
    "top": dict(image="refs/bat_flying.jpg", crop=(540, 690, 900, 1410), nose_px=19, rump_px=349, mid_px=357,
                nose_z=-0.075, length=0.128, build=dict(wings="glide")),
}

# Golden-brown fur, a buff chest, a small dark face, dark brown membranes on
# slim dark-tan bones.
FUR = rgb(150, 102, 56)
FUR_LIGHT = rgb(186, 140, 84)
FUR_DARK = rgb(108, 72, 42)
CHEST = rgb(196, 162, 110)
COLLAR = None                     # the fruit bat's rust collar
FACE = rgb(88, 58, 46)
MUZZLE = rgb(74, 50, 42)
NOSE = rgb(122, 88, 76)
EAR_OUT = rgb(92, 64, 52)
EAR_IN = rgb(160, 120, 104)
MEMB = rgb(98, 78, 70)
MEMB_DARK = rgb(76, 60, 56)
MEMB_LIGHT = rgb(122, 98, 86)
MEMB_UNDER = rgb(84, 68, 62)
BONE = rgb(150, 106, 84)
CLAW = rgb(40, 30, 28)
FOOT = rgb(120, 86, 70)
EYE = rgb(10, 8, 8)
ACCENTS = [EYE]


def fur(c, seed=23.0, light=0.0):
    """A facet of the coat: golden, lighter or darker by hash."""
    h = hash3(c * seed * 40.0) * 0.5 + 0.5
    if h < 0.30 - 0.2 * light:
        return mix(FUR, FUR_DARK, 0.6)
    if h > 0.72 - 0.3 * light:
        return mix(FUR, FUR_LIGHT, 0.75)
    return mix(FUR, FUR_LIGHT, 0.2)


# ---------------------------------------------------------------- body
# Sections square to the length: z, top, bottom, half-width. Top and bottom
# from the side view (the back under the wing drawn as a smooth line), widths
# from the top view's fur.
BODY = [
    (-0.052, 0.104, 0.086, 0.0095),  # the neck, inside the head
    (-0.042, 0.110, 0.083, 0.0150),
    (-0.030, 0.111, 0.081, 0.0180),
    (-0.017, 0.109, 0.080, 0.0185),
    (0.008, 0.103, 0.082, 0.0150),
    (0.017, 0.098, 0.085, 0.0140),
    (0.024, 0.096, 0.088, 0.0100),
]
BODY_END = (0.0, 0.092, 0.030)
FAR_BODY = (0, 2, 4, 6)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.52 * d),
           (0.86 * w, top - 0.80 * d), (0.48 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if COLLAR is not None and -0.050 < z < -0.030:
        return mix(COLLAR, FUR_DARK, 0.25 * (hash3(c * 900.0) * 0.5 + 0.5))
    if y < 0.090 and z < 0.012:  # the buff chest and belly
        return mix(CHEST, FUR_LIGHT, 0.35 * (hash3(c * 900.0) * 0.5 + 0.5))
    return fur(c, 23.0, light=0.5 if y > 0.100 else 0.0)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, level))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=(0.0, 0.095, -0.056), end=BODY_END, jitter=0.0004 if level == 0 else 0.0,
         seed=1, organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.0975, -0.047])
HEAD_NOSE = np.array([0.0, 0.0962, -0.0708])  # the nose pad's front
HEAD_JOINT = (0.0, 0.0965, -0.046)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.62 * w, 0.92 * a), (brow * w, 0.50 * a), (w, 0.0), (0.90 * w, -0.45 * b),
           (0.58 * w, -0.85 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A round skull, a short blunt muzzle
    (0.00, (0.0100, 0.0090, 0.0088, 0.92)),
    (0.24, (0.0120, 0.0110, 0.0098, 0.94)),
    (0.48, (0.0112, 0.0100, 0.0092, 0.96)),
    (0.70, (0.0080, 0.0068, 0.0074, 1.00)),
    (1.00, (0.0044, 0.0040, 0.0046, 0.96)),
]
FAR_HEAD = (0, 2, 3, 4)
EYE_S = 0.58
EYE_UP = 0.0036
EYE_R = 0.0019
EYE_YAW = 0.55       # how much of the eye's facing is forward: the sheet's front view shows both
MUZZLE_S = 0.70      # the dark face begins here
EAR_BASE = (0.0060, 0.1045, -0.0545)    # the right ear's base on the crown (x, y, z)
EAR_TIP = (0.0160, 0.1205, -0.0535)
EAR_W = 0.0068       # half the ear's width at its base


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    a = head_at(min(s, 1.0))
    if s > 0.95 and c[1] > a[1] - 0.0008:
        return NOSE
    if s > MUZZLE_S:
        return MUZZLE if c[1] < a[1] else FACE
    e = head_at(EYE_S)
    if s > 0.42 and abs(c[1] - e[1] - EYE_UP) < 0.0040 and abs(c[0]) < 0.0105:  # the dark mask round the eyes
        return FACE
    if s > 0.50 and abs(c[0]) < 0.0045 and c[1] > a[1]:  # the dark bridge between them
        return FACE
    if c[1] < a[1] - 0.004:
        return mix(CHEST, FUR_LIGHT, 0.4)
    return fur(c, 29.0, light=0.6)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.15), end=head_at(1.0) + fr[-1][0] * 0.0012,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: small, black, set forward on the face as the front view shows
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * (1.0 - EYE_YAW) + t * EYE_YAW + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.1, -u * side)
        o = unit(n * 0.4 + look * 0.6)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.95)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0003, sink=0.0003)
        mid = lid.mean(0)
        skin(m, [outer, lid], lambda *_: EYE, start="flat", end=mid + o * 0.0006)
    for side in (-1, 1):
        ear(m, level, side, HV, HT)
    return t, u, v


def ear(m, level, side, HV, HT):
    """A big pointed ear: a spoon section, its hollow facing forward and out,
    pale inside and brown outside, rooted inside the skull."""
    base = np.array(EAR_BASE) * np.array([side, 1.0, 1.0])
    tip = np.array(EAR_TIP) * np.array([side, 1.0, 1.0])
    ax = unit(tip - base)
    face = unit(np.array([0.50 * side, 0.0, -0.87]))
    face = unit(face - ax * (face @ ax))
    across = unit(np.cross(ax, face))
    ln = np.linalg.norm(tip - base)
    rows = [(-0.30, 0.55), (0.0, 1.0), (0.40, 0.92), (0.74, 0.55)]
    if level:
        rows = [rows[i] for i in (0, 1, 2)]
    th = 0.0011

    def sec(w):
        # front rim, hollow (two points sunk back), back rim, then the rounded back
        return [(w, 0.0), (0.45 * w, -0.35 * th), (-0.45 * w, -0.35 * th), (-w, 0.0), (-0.5 * w, -1.6 * th),
                (0.5 * w, -1.6 * th)]

    rings = [place(base + ax * ln * s, across, face, sec(EAR_W * k)) for s, k in rows]

    def col(c, i, j):
        if i <= 0:
            return EAR_OUT
        return mix(EAR_IN, EAR_OUT, 0.25 * (hash3(c * 700.0) * 0.5 + 0.5)) if j < 3 else EAR_OUT

    skin(m, rings, col, start="flat", end=tip + ax * 0.001)


# ---------------------------------------------------------------- tail
# The tail bone on top of the tail membrane, from the rump to the membrane's tip.
TAIL_BONE = [(0.0, 0.0905, 0.016), (0.0, 0.0885, 0.051)]
# The tail membrane's outline, right half, from the rump round to the tail tip (x, z), in its plane
TAIL_MEMB = [(0.0, 0.010), (0.0085, 0.012), (0.0150, 0.020), (0.0194, 0.0262), (0.0185, 0.034), (0.0165, 0.040),
             (0.0120, 0.0455), (0.0060, 0.0505), (0.0, 0.0530)]
TAIL_Y = (0.0890, 0.0875)  # the membrane's height at the rump and at the tail tip


# ---------------------------------------------------------------- legs
# In flight, as the sheet draws them: thigh out and back from the hip, shin to
# the ankle at the membranes' corner, a small clawed foot. Built so, then
# turned forward LEG_SWING about the hip for the rest pose.
HIP = np.array([0.0085, 0.0885, 0.012])
LEG = [  # x, y, z, radius
    (0.0085, 0.0885, 0.012, 0.0026),
    (0.0150, 0.0875, 0.020, 0.0018),
    (0.0194, 0.0866, 0.0262, 0.0013),
]
FOOT_TIP = np.array([0.0245, 0.0862, 0.0360])
ANKLE = np.array(LEG[-1][:3])


def leg(m, level, side):
    path = [np.array([x * side, y, z]) for x, y, z, _ in LEG]
    fr = path_frames(path, lateral=UP, flip_up=False)
    rings = [place(p, u, v, poly(3, r, r, math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, LEG)]
    toe = FOOT_TIP * np.array([side, 1.0, 1.0])
    fp = [path[-1], path[-1] * 0.4 + toe * 0.6]
    fr2 = path_frames(fp, lateral=UP, flip_up=False)
    rings += [place(fp[1], fr2[1][1], fr2[1][2], poly(3, 0.0012, 0.0026, math.pi / 2))]

    def col(c, i, j):
        if i == 0:
            return fur(c, 41.0)
        if i >= len(rings) - 2 and c[2] > 0.031:
            return CLAW
        return FOOT

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.004, end=toe)


def swing_legs(V, tags, angle):
    """Turn the legs about their hips by `angle` (flight.rs pitch)."""
    R = euler_yxz(angle, 0.0, 0.0)
    for sd, nm in ((-1, "leg_l"), (1, "leg_r")):
        J = HIP * np.array([sd, 1.0, 1.0])
        sel = tags == nm
        V[sel] = J + (V[sel] - J) @ R.T


# ---------------------------------------------------------------- wings
# From the top view, right wing (x out from the midline, z), traced metres:
# the arm, the thumb and the finger bones, and the membrane panels between
# them. The arm folds back at the elbow and forward to the wrist.
SHOULDER = np.array([0.0120, 0.0960, -0.0280])  # the right wing's joint, inside the body
ELBOW = (0.0365, -0.0230)
WRIST = (0.0636, -0.0447)
FINGERS = {  # bone: points from the wrist out (x, z), radius at the wrist and the tip
    "thumb": ([WRIST, (0.0675, -0.0544)], 0.0010, 0.0006),
    "d2": ([WRIST, (0.0790, -0.0440), (0.0930, -0.0420)], 0.0009, 0.0005),
    "d3": ([WRIST, (0.1190, -0.0345), (0.1346, -0.0156)], 0.0010, 0.0004),
    "d4": ([WRIST, (0.0993, -0.0176), (0.1106, 0.0003)], 0.0009, 0.0004),
    "d5": ([WRIST, (0.0726, -0.0075), (0.0706, 0.0146)], 0.0009, 0.0004),
}
ARM = ([(SHOULDER[0], SHOULDER[2]), ELBOW, WRIST], 0.0019, 0.0013)
# The membranes' outlines (x, z). The arm's: from the neck round the leading
# edge to the wrist, down the fifth finger, along the trailing edge scalloped
# to the ankle and up the flank. The hand's: from the wrist out the leading
# edge to the wing tip, scalloped between the finger tips back to the fifth
# finger. Each is one closed panel with the fingers' points inside it, so its
# facets meet along the bones; the two share the fifth finger.
ARM_OUTLINE = [(0.0110, -0.0410), (0.0300, -0.0425), (0.0460, -0.0415), WRIST, (0.0726, -0.0075), (0.0706, 0.0146),
               (0.0600, 0.0108), (0.0481, 0.0098), (0.0350, 0.0148), (0.0270, 0.0205), (0.0194, 0.0262),
               (0.0150, 0.0200), (0.0110, 0.0100), (0.0120, -0.0100), (0.0110, -0.0300)]
HAND_OUTLINE = [WRIST, (0.0790, -0.0440), (0.0950, -0.0400), (0.1190, -0.0345), (0.1346, -0.0156), (0.1230, -0.0105),
                (0.1150, -0.0060), (0.1106, 0.0003), (0.0990, 0.0035), (0.0892, 0.0062), (0.0790, 0.0120),
                (0.0706, 0.0146), (0.0726, -0.0075)]
FAR_ARM = (0, 2, 3, 4, 5, 7, 9, 10, 12, 14)
FAR_HAND = (0, 2, 3, 4, 6, 7, 9, 11, 12)
ARM_INNER = [ELBOW, (0.0450, -0.0060), (0.0260, 0.0020), (0.0580, -0.0220)]
HAND_INNER = [(0.0993, -0.0176), (0.1120, -0.0250)]
FAR_ARM_INNER = (0, 1)
FAR_HAND_INNER = (0,)
HAND_BONES = ("d3", "d4")   # on wing_*_tip; the arm, thumb, d2 and d5 go with the arm's chain
THICK = 0.0008     # membrane thickness
BULGE = 0.0010     # how far a panel's middle billows up
SEG = (0.030, 0.060)  # longest membrane edge along an outline, near and far
WING_BLEND = 0.034  # export.py: wing_* weights fall from the body to the wing over this, past the shoulder
TIP_BLEND = 0.018


def tilt_share(x, z):
    """How much of FLY_TIP's head-up tilt a wing point takes: none by the
    body and the legs, all of it out on the hand."""
    return smooth(0.024, 0.058, x)


def drop(x, z):
    """The membrane's height off the shoulder's plane: it runs down to the
    ankle at the back, by the body."""
    yb = ANKLE[1] - SHOULDER[1] + 0.0004
    back = smooth(-0.012, 0.024, z)
    near = 1.0 - smooth(0.020, 0.055, x)
    return yb * back * near


def wing_point(side, x, y, z):
    """Wing frame (x out, y up off the membrane plane, z) -> rest frame."""
    a = FLY_TIP * tilt_share(x, z)
    c, s = math.cos(a), math.sin(a)
    dy, dz = y + drop(x, z), z - SHOULDER[2]
    return np.array([side * x, SHOULDER[1] + dy * c - dz * s, SHOULDER[2] + dy * s + dz * c])


def wrist(side):
    return wing_point(side, WRIST[0], 0.0, WRIST[1])


def densify(poly2d, seg):
    out = []
    n = len(poly2d)
    for i in range(n):
        a, b = np.array(poly2d[i]), np.array(poly2d[(i + 1) % n])
        k = max(1, int(math.ceil(np.linalg.norm(b - a) / seg)))
        for q in range(k):
            out.append(a + (b - a) * q / k)
    return np.array(out)


def inside(p, poly2d):
    x, z = p
    c = False
    n = len(poly2d)
    for i in range(n):
        x0, z0 = poly2d[i]
        x1, z1 = poly2d[(i + 1) % n]
        if (z0 > z) != (z1 > z) and x < x0 + (z - z0) * (x1 - x0) / (z1 - z0):
            c = not c
    return c


def edge_dist(p, poly2d):
    n = len(poly2d)
    best = 1e9
    for i in range(n):
        a, b = np.array(poly2d[i]), np.array(poly2d[(i + 1) % n])
        t = np.clip((p - a) @ (b - a) / max((b - a) @ (b - a), 1e-12), 0, 1)
        best = min(best, np.linalg.norm(p - (a + (b - a) * t)))
    return best


def shell(m, outline, interior, lift, col_top, col_bot, thick=THICK, bulge=BULGE):
    """A thin closed membrane: the 2D outline and interior points (x, z)
    triangulated, a top and a bottom face `thick` apart and a wall round the
    edge. lift(x, z, y) -> rest-frame point. Both sides show."""
    P = np.vstack([outline] + ([np.array(interior)] if len(interior) else []))
    nb = len(outline)
    tri = Delaunay(P).simplices
    def fits(t):
        c = P[t].mean(0)
        return inside(c, outline) and all(inside(c + ((P[t[i]] + P[t[(i + 1) % 3]]) / 2 - c) * 0.9, outline)
                                          for i in range(3))
    keep = [t for t in tri if fits(t)]
    h = np.array([bulge * min(1.0, edge_dist(p, outline) / 0.010) if i >= nb else 0.0 for i, p in enumerate(P)])
    top = np.array([lift(x, z, thick / 2 + hh) for (x, z), hh in zip(P, h)])
    bot = np.array([lift(x, z, -thick / 2 + hh) for (x, z), hh in zip(P, h)])
    n = len(P)
    V = np.vstack([top, bot])
    T, C = [], []
    up = UP
    for t in keep:
        a, b, c = t
        nrm = np.cross(top[b] - top[a], top[c] - top[a])
        if nrm @ up < 0:
            b, c = c, b
        cen = top[[a, b, c]].mean(0)
        T.append((a, b, c))
        C.append(col_top(cen))
        T.append((a + n, c + n, b + n))
        C.append(col_bot(cen))
    # the wall faces out of the outline: the outline's own winding says which way
    area = sum(P[i][0] * P[(i + 1) % nb][1] - P[(i + 1) % nb][0] * P[i][1] for i in range(nb))
    mirror = 1.0 if lift(1.0, 0.0, 0.0)[0] > lift(0.0, 0.0, 0.0)[0] else -1.0
    for i in range(nb):
        a, b = i, (i + 1) % nb
        e = P[b] - P[a]
        out2 = np.array([e[1], -e[0]]) * (1.0 if area > 0 else -1.0)  # right of a CCW edge is outside
        o3 = np.array([out2[0] * mirror, 0.0, out2[1]])
        q = [(a, b, b + n), (a, b + n, a + n)]
        nrm = np.cross(V[q[0][1]] - V[q[0][0]], V[q[0][2]] - V[q[0][0]])
        if nrm @ o3 < 0:
            q = [(a, b + n, b), (a, a + n, b + n)]
        for f in q:
            T.append(f)
            C.append(col_bot(V[list(f)].mean(0)))
    m.add(V, T, C)


def panel_interior(outline, level, seed):
    """A few interior points, jittered, so the panel breaks into uneven facets."""
    if level:
        return []
    lo, hi = np.min(outline, 0), np.max(outline, 0)
    step = 0.018
    pts = []
    for gx in np.arange(lo[0] + step / 2, hi[0], step):
        for gz in np.arange(lo[1] + step / 2, hi[1], step):
            p = np.array([gx, gz])
            p = p + step * 0.35 * np.array([hash3(np.array([gx, gz, seed]) * 77.0), hash3(np.array([gz, gx, seed]) * 53.0)])
            if inside(p, outline) and edge_dist(p, outline) > 0.0045:
                pts.append(p)
    return pts


def memb_top(c):
    h = hash3(c * 517.0) * 0.5 + 0.5
    if h < 0.33:
        return MEMB_DARK
    if h > 0.78:
        return MEMB_LIGHT
    return MEMB


def memb_bot(c):
    return mix(MEMB_UNDER, MEMB_DARK, 0.5 * (hash3(c * 433.0) * 0.5 + 0.5))


def rod(m, side, pts, r0, r1, level, cone=None, cone_col=None):
    """A slim bone along wing-frame points, a three-sided prism with its edge
    up, standing just proud of the membrane's top."""
    if level and len(pts) > 2:
        pts = [pts[0], pts[-1]]
    n = len(pts)
    rs = [r0 + (r1 - r0) * i / max(n - 1, 1) for i in range(n)]
    P = [wing_point(side, x, THICK / 2 + r * 0.45, z) for (x, z), r in zip(pts, rs)]
    upv = [unit(wing_point(side, x, 1.0, z) - wing_point(side, x, 0.0, z)) for x, z in pts]
    rings = []
    for i, (p, r) in enumerate(zip(P, rs)):
        t = unit(P[min(i + 1, n - 1)] - P[max(i - 1, 0)])
        u = unit(upv[i] - t * (upv[i] @ t))
        v = np.cross(t, u)
        rings.append(place(p, u, v, poly(3, r, r * 1.1, 0.0)))
    t0 = unit(P[1] - P[0])
    tn = unit(P[-1] - P[-2])

    def col(c, i, j):
        if cone_col is not None and i >= n - 1:
            return cone_col
        return mix(BONE, MEMB_LIGHT, 0.25 * (hash3(c * 911.0) * 0.5 + 0.5))

    skin(m, rings, col, start=P[0] - t0 * r0 * 0.5, end=P[-1] + tn * (cone if cone else rs[-1] * 1.2))


def wing(m, level, side):
    """The arm's membrane and bones on the wing's chain (the tag build() set),
    the hand's on its tip bone alone. export.py takes the tip's axis from the
    chain's points past the wrist (the thumb and d2, pointing out along the
    leading edge), so the tip's plane runs back along the fifth finger and the
    membrane by the body never binds to the hand."""
    chain = m.tag
    tip = chain.split("+")[1]
    lift = lambda x, z, y: wing_point(side, x, y, z)  # noqa: E731
    pick = lambda rows, keep: rows if level == 0 else [rows[i] for i in keep]  # noqa: E731
    shell(m, densify(pick(ARM_OUTLINE, FAR_ARM), SEG[level]), [np.array(p) for p in pick(ARM_INNER, FAR_ARM_INNER)],
          lift, memb_top, memb_bot)
    pts, r0, r1 = ARM
    rod(m, side, pts, r0, r1, level)
    for nm, (pts, r0, r1) in FINGERS.items():
        if nm in HAND_BONES or (level and nm == "d2"):
            continue
        if nm == "thumb":
            rod(m, side, pts, r0, r1, 1, cone=0.0018, cone_col=CLAW)
        else:
            rod(m, side, pts, r0, r1, level)
    m.tag = tip
    shell(m, densify(pick(HAND_OUTLINE, FAR_HAND), SEG[level]), [np.array(p) for p in pick(HAND_INNER, FAR_HAND_INNER)],
          lift, memb_top, memb_bot)
    for nm in HAND_BONES:
        pts, r0, r1 = FINGERS[nm]
        rod(m, side, pts, r0, r1, level)
    m.tag = chain


def tail(m, level):
    """The tail membrane between the legs, the tail bone along its middle."""
    half = TAIL_MEMB
    outline = [(x, z) for x, z in half] + [(-x, z) for x, z in reversed(half[1:-1])]
    outline = outline[::-1]
    o = densify(outline, SEG[level])
    z0, z1 = TAIL_MEMB[0][1], TAIL_MEMB[-1][1]

    def lift(x, z, y):
        k = (z - z0) / (z1 - z0)
        yy = TAIL_Y[0] + (TAIL_Y[1] - TAIL_Y[0]) * k
        # by the ankles the membrane meets the legs
        a = smooth(0.006, 0.0194, abs(x)) * (1.0 - smooth(0.030, 0.040, z))
        yy = yy * (1 - a) + (ANKLE[1] + 0.0002) * a
        return np.array([x, yy + y, z])

    interior = []
    shell(m, o, interior, lift, memb_top, memb_bot)
    path = [np.array(p) for p in TAIL_BONE]
    if level:
        path = [path[0], path[-1]]
    fr = path_frames(path, lateral=UP, flip_up=False)
    rings = [place(p, u, v, poly(3, 0.0011, 0.0011, 0.0)) for p, (t, u, v) in zip(path, fr)]
    skin(m, rings, lambda c, *_: mix(BONE, MEMB_LIGHT, 0.3), start="flat", end=path[-1] + fr[-1][0] * 0.002)


# ---------------------------------------------------------------- folded wings
# Folded, a bat's forearm lies along its upper flank, the wrist forward by the
# shoulder with the thumb claw out ahead, the fingers folded back beside it
# and the membrane bunched over the flank below them. Swapped in for the
# spread wing as the game folds it (heron.py).
FOLD_Z = [-0.040, -0.026, -0.010, 0.006, 0.018]
LIFT = 0.0008
FOLD_THICK = 0.0012
FOLD_TOP = 0.102     # the folded arm's line along the flank
FOLD_LOW = 0.087     # the bunched membrane's lower edge


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in (0, 2, 4)]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def angle_at(c, y_want):
        a, b = math.radians(10.0), math.radians(175.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > y_want:
                a = mid
            else:
                b = mid
        return a

    outer_rings, inner_rings, arm = [], [], []
    for z in rows:
        c = spine_at(z)
        top = angle_at(c, FOLD_TOP - 0.002 * (z + 0.04) / 0.06)
        bot = max(angle_at(c, FOLD_LOW + 0.004 * max(0.0, z) / 0.02), top + 0.05)
        outer, inner = [], []
        for q in range(n):
            phi = top + (bot - top) * q / (n - 1)
            p, nrm = cast(c, phi)
            outer.append(p + nrm * LIFT)
            inner.append(p + nrm * (LIFT - FOLD_THICK))
        outer_rings.append(outer)
        inner_rings.append(inner)
        p, nrm = cast(c, top)
        arm.append(p + nrm * (LIFT + 0.0009))
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.004])
    back = np.mean(rings[-1], 0) + np.array([0.0, -0.001, 0.006])

    def col(c, i, j):
        return memb_top(c) if j < n else MEMB_DARK

    skin(m, rings, col, start=front, end=back, organic=0.0)
    # the forearm along the top, the thumb claw ahead of the wrist
    path = [arm[0] - np.array([0.0, 0.0, 0.003])] + arm
    if level:
        path = [path[0], path[-1]]
    fr = path_frames(path, lateral=UP, flip_up=False)
    rings = [place(p, u, v, poly(3, 0.0016, 0.0016, 0.0)) for p, (t, u, v) in zip(path, fr)]
    skin(m, rings, lambda c, *_: BONE, start=path[0] - fr[0][0] * 0.0045, end=path[-1] + fr[-1][0] * 0.002)
    # rendered thumb: a dark claw at the very front
    tipp = path[0] - fr[0][0] * 0.0045
    cl = [place(tipp + fr[0][0] * 0.0012, fr[0][1], fr[0][2], poly(3, 0.0009, 0.0009, 0.0))]
    skin(m, cl, lambda *_: CLAW, start="flat", end=tipp - fr[0][0] * 0.0018 - UP * 0.0006)


def build_folded(level=0):
    """The folded wings in the rest frame, each tagged with its bone:
    (V, T, C, tags), for export.py's `folded`."""
    mb = Model()
    body(mb, 0)
    bm = (mb.V[0], mb.T[0])
    m = Model()
    for side, nm in ((-1, "wing_l"), (1, "wing_r")):
        m.tag = nm
        folded_wing(m, level, side, bm)
    V, T, C = m.arrays()
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}

# The library bat's rig. Bone, parent, joint, blend (traced metres; export.py
# reads blends as game metres, so they are scaled with the model below).
BONES = [
    ("body", None, (0.0, 0.0920, 0.000), 0.0),
    ("head", "body", HEAD_JOINT, 0.008 * SCALE),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), WING_BLEND * SCALE),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), TIP_BLEND * SCALE),
    ("wing_r", "body", tuple(SHOULDER), WING_BLEND * SCALE),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), TIP_BLEND * SCALE),
    ("tail", "body", (0.0, 0.0900, 0.014), 0.030 * SCALE),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.004 * SCALE),
    ("leg_r", "body", tuple(HIP), 0.004 * SCALE),
]

# How flight.rs folds the wings (the mesh file's `wing_fold`): with folded
# twins it only steers the spread wing while it shrinks into the shoulder.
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
    def tl(p):
        c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
        return np.array([p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c])
    rest = np.stack([X, tl(np.array([0.0, 1.0, 0.0])), tl(np.array([0.0, 0.0, 1.0]))], 1)
    R0 = np.stack(fold_frame(**(inner or FOLD_INNER)), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**(hand or FOLD_HAND)), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


def marks():
    return [("body", "body", body, ()), ("head", "head", head, ()), ("tail", "tail", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    """The rest pose (wings spread, legs hanging), or for the REFS: "glide"
    (legs trailed as in flight) and "sheet" (the side view's upstroke),
    "folded" (the twins in, as the game draws it folded)."""
    m = Model()
    for name, tag, fn, args in marks():
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    tags = np.array(TAGS)
    swing_legs(V, tags, LEG_SWING)  # built trailing as in flight; the rest pose hangs them
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if wings in ("glide", "sheet"):
        swing_legs(V, tags, -LEG_SWING)
        if wings == "sheet":
            V = raise_wings(V, tags, 1.15, 0.25, 0.25, 0.9)
    elif wings == "folded":
        sel = np.zeros(len(V), bool)
        for nm in ("wing_l+wing_l_tip", "wing_r+wing_r_tip", "wing_l_tip", "wing_r_tip"):
            sel |= tags == nm
        keep = ~sel[T].any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    return V * SCALE, T, C


def raise_wings(V, tags, inner, tip, sweep=0.0, tip_sweep=0.0):
    """The side view's stroke: each wing rolled up about the shoulder (z
    axis), the hand further about the wrist, with the body's share kept as
    export.py's weights keep it."""
    V = V.copy()
    for sd, nm in ((-1, "l"), (1, "r")):
        sel = np.flatnonzero((tags == f"wing_{nm}+wing_{nm}_tip") | (tags == f"wing_{nm}_tip"))
        J0 = SHOULDER * np.array([sd, 1.0, 1.0])
        J1 = wrist(sd)
        ax0 = unit(np.array([J1[0] - J0[0], 0.0, J1[2] - J0[2]]))
        R0 = euler_yxz(0.0, -sd * sweep, sd * inner)
        R1 = euler_yxz(0.0, -sd * tip_sweep, sd * tip)
        for i in sel:
            p = V[i]
            w0 = float(np.clip(((p - J0) @ ax0) / WING_BLEND, 0, 1))
            d1 = (p - J1) @ ax0
            w1 = float(np.clip(d1 / TIP_BLEND, 0, 1))
            q = J1 + R1 @ (p - J1) if w1 > 0 else p
            q = p * (1 - w1) + q * w1
            r = J0 + R0 @ (q - J0)
            V[i] = q * (1 - w0) + r * w0
    return V


WING_FOLD = fold_angles()


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        tris = {}
        for k, (a, b) in RANGES.items():
            tris[k] = int(((T >= a) & (T < b)).all(1).sum())
        print("  " + ", ".join(f"{k} {v}" for k, v in tris.items()))
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")
