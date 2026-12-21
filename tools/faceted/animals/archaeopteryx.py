"""Archaeopteryx, traced from refs/archaeopteryx_sheet.jpg (the user's four-view
sheet of a perched archaeopteryx on a log: front, side, top and three-quarter;
no flying views).

From the roadrunner (roadrunner.py), the ground runner on the same bird rig
(the library archaeopteryx is `like: roadrunner` with its own rig: body, head,
two-bone wings, a tail and two one-bone legs, no neck bone): folded twins, the
neck its own skin tagged `head` rooted low in the chest, the wings built level
and tilted head-up by FLY_TIP about the shoulder, the roadrunner's fold angles.

What differs: a long toothed snout (the teeth painted as a pale band along the
mouth line, too small for geometry), a slender S neck, three clawed fingers
standing free at each wing's wrist, and a long bony tail with a feather vane
each side, all faceted geometry, so they fold, spread and fly through
flight.rs. Sprite feather cards (utahraptor.py) only for the body's contour
feathers, the nape and the short crest (`FEATHERS`).

The folded wing (the folded twin) is a big flat paddle on each flank, as the
sheet draws it: from the shoulder back along the back and down past the belly,
the dark primaries hanging almost to the feet. Where the paddle is beside the
body it lies on the round body (cast in from the side); below the belly it
hangs straight down. The forearm and the clawed hand stand at its front.

The sheet has no flying view: the spread wing is a broad rounded wing with a
straight leading edge, 0.58 m across (a real archaeopteryx spans 0.5-0.6 m; the
voxel one 0.54 m), the flight feathers orange with dark grey-black ends and a
teal-tinged dark band across the coverts, as on the folded wing.

Traced at 0.50 m snout to tail tip (a real archaeopteryx's length, and the
voxel one's 0.51 m), so SCALE is 1.0. The perched body leans head-up about
0.23 rad; FLY_TIP is 0.12 more (it flies a little nose-down, the user 2026-12-17).

The side mask (refs/archaeopteryx_side_mask.png) is the `rows` cut with the
log taken out below the toes and the log's stub cleared by hand; the top view
is the `rows` cut of the top panel.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "archaeopteryx"
TITLE = "Archaeopteryx"
GAME_CREATURE = "archaeopteryx"
SCALE = 1.0
ORGANIC = 1.0
PERCH_SLOPE = 0.23  # the traced body's head-up lean
FLY_TIP = PERCH_SLOPE + 0.12
# The game stands a perched bird on its rig's `floor`, the voxel model's
# lowest voxel: the voxel archaeopteryx's is at 0.
FLOOR = 0.0
HEAD_FOCUS = (0.0, 0.23, -0.19)
FEED_HEAD = 1.32  # the head's drop about its low joint when it pecks: the snout touches at the nibble's top (+0.08)
FEED = {"feed_head": FEED_HEAD, "fly_tip": FLY_TIP, "fly_head": 0.1}
SPAN_K = 1.0
CHORD_K = 1.2  # the chord grown back from the leading edge (birds' wings were a little thin)
REFS = {
    "side": dict(image="refs/archaeopteryx_sheet.jpg", crop=(1400, 100, 2480, 760),
                 mask="refs/archaeopteryx_side_mask.png", nose_px=18, rump_px=1053, ground_px=568, nose_z=-0.25,
                 length=0.50, build=dict(wings="folded", grounded=True)),
    "top": dict(image="refs/archaeopteryx_sheet.jpg", crop=(180, 830, 1300, 1400),
                mask="refs/archaeopteryx_top_mask.png", nose_px=23, rump_px=1068, mid_px=264, nose_z=-0.25,
                length=0.50, build=dict(wings="folded", grounded=True)),
}

# Medians of patches on the side panel
ORANGE = rgb(196, 112, 58)       # the body's orange-brown
ORANGE_LIGHT = rgb(222, 146, 82)
BROWN = rgb(124, 72, 46)         # the darker back
DARK = rgb(78, 56, 48)           # the dark feathering on the back and nape
CREAM = rgb(232, 204, 152)       # throat, chest and belly
CREAM_SHADE = rgb(204, 170, 120)
CREST = rgb(70, 52, 46)
FACE = rgb(200, 112, 56)
MASK = rgb(150, 80, 50)          # the dark band through the eye
SNOUT = rgb(110, 84, 74)         # the dark snout tip
TOOTH = rgb(236, 228, 208)
MOUTH = rgb(90, 50, 42)
COVERT = rgb(190, 104, 54)       # the wing's orange coverts
BAND = rgb(58, 60, 66)           # the dark band across the coverts
TEAL = rgb(52, 92, 100)          # its teal sheen
FLIGHT = rgb(200, 108, 52)       # the orange flight feathers
PRIMARY = rgb(46, 46, 50)        # their grey-black ends, the primaries
UNDERWING = rgb(120, 96, 80)
TAIL_COL = rgb(196, 104, 52)
LEGS = rgb(126, 72, 50)
LEGS_DARK = rgb(90, 54, 42)
CLAW = rgb(36, 32, 32)
EYE = rgb(16, 12, 12)
ACCENTS = [EYE, CLAW, TOOTH]


def tone(col, c, seed, amount=0.10, dark=None):
    """A facet's tone: col mixed a little toward `dark` (or a darker col) by hash."""
    d = dark if dark is not None else np.asarray(col) * 0.82
    return mix(col, d, amount * (hash3(np.asarray(c) * seed) * 0.5 + 0.5))


def patch(c, seed):
    """The body's painted patchwork: orange, lighter and darker facets."""
    h = hash3(np.asarray(c) * seed) * 0.5 + 0.5
    if h > 0.78:
        return tone(ORANGE_LIGHT, c, seed + 3.0, 0.3)
    if h < 0.22:
        return tone(BROWN, c, seed + 5.0, 0.3)
    return tone(ORANGE, c, seed + 7.0, 0.4, BROWN)


# ---------------------------------------------------------------- body
# Vertical sections, perched: z, top, bottom, half-width. Top and bottom from
# the side view's columns (the contour feathers' cards stand over the top),
# widths from the top view. The round standing body (the folded twin); in
# flight the body is SLEEK of it.
BODY = [
    (-0.140, 0.166, 0.130, 0.018),  # inside the neck's root
    (-0.125, 0.178, 0.117, 0.028),
    (-0.100, 0.182, 0.107, 0.034),
    (-0.070, 0.176, 0.103, 0.036),
    (-0.040, 0.167, 0.103, 0.034),
    (-0.010, 0.157, 0.108, 0.028),
    (0.015, 0.149, 0.118, 0.020),
]
BODY_START = (0.0, 0.150, -0.150)
BODY_END = (0.0, 0.135, 0.026)
FAR_BODY = (0, 2, 3, 5, 6)
SLEEK = (0.86, 0.88)  # half-width, depth of the flight body


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.70 * w, top - 0.10 * d), (w, top - 0.45 * d), (0.82 * w, top - 0.78 * d),
           (0.40 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


def body_colour(c, i, j):
    z, y = c[2], c[1]
    mid = float(spine_at(z)[1])
    if y < mid - 0.012 or (z < -0.105 and y < mid + 0.004):  # the cream chest and belly
        return tone(CREAM, c, 17.0, 0.4, CREAM_SHADE)
    if y > mid + 0.020:  # the darker back
        return tone(DARK, c, 19.0, 0.4, BROWN) if hash3(np.asarray(c) * 23.0) > 0.0 else patch(c, 21.0)
    return patch(c, 23.0)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.0006 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


# ---------------------------------------------------------------- neck
# A slender S neck: slices square to its slope, from inside the head down into
# the chest. The centre (y, z), how far the front (throat) and the back (nape)
# stand off it along the slice, and the half-width.
NECK = [
    (0.233, -0.160, 0.016, 0.012, 0.014),
    (0.205, -0.158, 0.017, 0.014, 0.016),
    (0.180, -0.153, 0.019, 0.016, 0.018),
    (0.152, -0.137, 0.025, 0.020, 0.021),
    (0.122, -0.112, 0.020, 0.018, 0.017),  # deep in the chest, under the head joint, so the neck bends out of it
]
FAR_NECK = (0, 2, 4)


def neck_half(front, back, w, level=0):
    pts = [(0, back), (0.72 * w, 0.62 * back), (w, 0.0), (0.72 * w, -0.62 * front), (0, -front)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    zs, ys = [n[1] for n in NECK], [n[0] for n in NECK]
    zc = float(np.interp(c[1], ys[::-1], zs[::-1]))
    if c[2] < zc - 0.004:  # the cream throat
        return tone(CREAM, c, 27.0, 0.3, CREAM_SHADE)
    if c[2] > zc + 0.004:  # the dark nape
        return tone(DARK, c, 25.0, 0.4, BROWN)
    return patch(c, 29.0)


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    rings = []
    for k, (y, z, front, back, w) in enumerate(rows):
        a = np.array(rows[max(k - 1, 0)][:2])
        b = np.array(rows[min(k + 1, len(rows) - 1)][:2])
        t = (b - a) / np.linalg.norm(b - a)  # (y, z) down the neck
        n = np.array([t[1], -t[0]])
        if n[1] > 0:
            n = -n  # toward the throat
        v = np.array([0.0, -n[0], -n[1]])  # toward the nape
        rings.append(place(np.array([0.0, y, z]), X, v, full_ring(neck_half(front, back, w, level))))
    skin(m, rings, neck_colour, start="flat", end="flat", jitter=0.0004 if level == 0 else 0.0, seed=6,
         organic=ORGANIC)


# ---------------------------------------------------------------- head
# A long, low, toothed snout. The head axis from the back of the skull to the
# snout's tip; rows of half-width, height above and below the axis, brow.
HEAD_BACK = np.array([0.0, 0.240, -0.155])
HEAD_NOSE = np.array([0.0, 0.222, -0.247])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, the mouth line, the jaw, throat."""
    pts = [(0, a), (brow * w, 0.60 * a), (w, -0.05 * a), (0.92 * w, -0.40 * b), (0.66 * w, -0.80 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.014, 0.012, 0.018, 0.90)),
    (0.20, (0.0200, 0.019, 0.031, 0.96)),  # widths from the front panel: the top view's are a third less
    (0.45, (0.0175, 0.016, 0.027, 1.00)),
    (0.75, (0.0105, 0.010, 0.018, 1.00)),
    (0.97, (0.0045, 0.004, 0.008, 1.00)),
]
FAR_HEAD = (0, 2, 4)
EYE_S = 0.50
EYE_UP = 0.007
EYE_R = 0.0055
MOUTH_S = 0.30  # the mouth line runs forward of here


def head_colour(c, i, j):
    s = float((c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2]))
    ry = c[1] - head_at(s)[1]
    lip = -0.40 * float(np.interp(s, [h[0] for h in HEAD], [h[1][2] for h in HEAD]))
    if s > 0.85 and ry > lip:  # the dark snout tip
        return tone(SNOUT, c, 31.0, 0.3)
    if s > MOUTH_S and 0.0 <= ry - lip < 0.0022:  # the mouth line
        return MOUTH
    if s > MOUTH_S and 0.0 < lip - ry < 0.0030:  # the teeth under it
        return TOOTH
    if ry < lip:  # the cream jaw and throat
        return tone(CREAM, c, 29.0, 0.3, CREAM_SHADE)
    if ry > 0.012 and s < 0.35:  # the dark crown under the crest
        return tone(CREST, c, 33.0, 0.4, DARK)
    if 0.25 < s < 0.70 and 0.0 < ry < 0.011:  # the dark band through the eye
        return tone(MASK, c, 33.0, 0.3)
    return tone(FACE, c, 35.0, 0.4, BROWN)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.12), end=head_at(1.0) + fr[-1][0] * 0.0015,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark dome, turned a little forward (it hunts by sight)
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.80 + t * 0.55 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid + 0.3) * EYE_R, math.sin(2 * math.pi * q / n_lid + 0.3) * EYE_R * 0.85)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0004, sink=0.0003)
        skin(m, [outer], lambda *_: EYE, start="flat", end=lid.mean(0) + o * 0.0010)

    # The mouth: a thin ribbon along the mouth line each side, laid on the face,
    # dark above (the line) and pale below (the row of teeth), which the head's
    # faces are too big to paint (near level only).
    if level == 0:
        ss = [h[0] for h in HEAD]
        for side in (-1, 1):
            rings = []
            for s in (0.30, 0.50, 0.70, 0.88, 0.97):
                p, (tq, uq, vq) = head_at(s), path_frames([head_at(s - 0.02), head_at(s + 0.02)])[0]
                lip = -0.40 * float(np.interp(s, ss, [h[1][2] for h in HEAD]))
                k = 1.0 if s < 0.9 else 0.6
                pts = []
                for dy in (0.0018 * k, -0.0030 * k):
                    q, _ = surface_hit(HV, HT, p + vq * (lip + dy) + uq * side * 0.3, -uq * side)
                    pts.append(q + uq * side * 0.0004)
                mid, _ = surface_hit(HV, HT, p + vq * lip + uq * side * 0.3, -uq * side)
                rings.append(np.array([pts[0], mid + uq * side * 0.0009, pts[1], mid - uq * side * 0.0010]))
            # faces j 0 (the top point out to the ridge) dark, j 1 (the ridge down) the teeth
            skin(m, rings, lambda c_, i, j: MOUTH if j == 0 else TOOTH, start="flat", end="flat")
    return t, u, v


# ---------------------------------------------------------------- tail
# The long bony tail with a feather vane each side: a rod down the middle and
# a thin vane out to its edge, drooping a little, the feathers longest at the
# end. z, y, rod half-width, rod half-thickness, vane half-width.
TAIL = [
    (0.008, 0.141, 0.013, 0.012, 0.013),
    (0.060, 0.131, 0.007, 0.006, 0.022),
    (0.130, 0.116, 0.005, 0.004, 0.030),
    (0.195, 0.102, 0.0035, 0.0030, 0.034),
    (0.232, 0.094, 0.0030, 0.0025, 0.034),
]
FAR_TAIL = (0, 2, 4)
TAIL_TIP_K = 0.020  # how much further the middle feathers reach than the outer ones


def tail_half(w, h, W, level=0):
    droop = 0.34 * W
    pts = [(0, h), (w, 0.45 * h), (0.55 * W, -0.45 * droop + 0.0012), (W, -droop), (0.55 * W, -0.45 * droop - 0.0012),
           (w, -0.6 * h), (0, -h)]
    return [pts[i] for i in (0, 1, 3, 5, 6)] if level == 0 else [pts[i] for i in (0, 3, 6)]


def tail_colour(c, i, j):
    z = c[2]
    W = float(np.interp(z, [t[0] for t in TAIL], [t[4] for t in TAIL]))
    r = abs(c[0]) / max(W, 1e-6)
    if z > 0.215 or r > 0.62:  # the grey-black outer vanes and the fan's end
        return tone(PRIMARY, c, 37.0, 0.3, BAND)
    if r > 0.30:
        return tone(FLIGHT, c, 39.0, 0.4, BROWN)
    return tone(TAIL_COL, c, 41.0, 0.4, BROWN)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, W, level))) for p, (t, u, v), (_, _, w, h, W) in zip(path, fr, rows)]
    W_last = rows[-1][4]
    # the fan's rounded end: the middle feathers longest
    rings.append(np.array([q + fr[-1][0] * (0.004 + TAIL_TIP_K * (1.0 - min(1.0, abs((q - path[-1]) @ fr[-1][1]) / W_last)))
                           for q in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.012, end="flat", organic=0.4 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly and a feathered shin (the sheet's
# trousers), then the bare tarsus down to the foot: three toes forward and the
# hallux back.
HIP = np.array([0.018, 0.106, -0.055])
LEG = [  # y, x, z, radius
    (0.106, 0.018, -0.055, 0.016),
    (0.076, 0.020, -0.056, 0.011),
    (0.054, 0.021, -0.062, 0.0055),
    (0.009, 0.022, -0.070, 0.0045),
]
FAR_LEG = (0, 2, 3)
LEG_FEATHER = 0.058  # the feathered shin ends here
TOES = [(-0.30, 0.020), (0.0, 0.025), (0.28, 0.020), (math.pi + 0.15, 0.013)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in FAR_LEG]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(3, r, r, math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > LEG_FEATHER:
            return patch(c, 41.0)
        return tone(LEGS, c, 41.0, 0.4, LEGS_DARK)

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.012, end=foot - UP * 0.004)
    for ang, ln in TOES if level == 0 else (TOES[1], TOES[3]):
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.0030, foot[2]])
        tipp = base + d * ln - UP * 0.0028
        fr2 = path_frames([base, tipp], lateral=UP)
        r = 0.0024
        ring = place(base + d * 0.004, fr2[0][1], fr2[0][2], poly(3, r, r, math.pi / 2))
        skin(m, [ring], lambda c, i, j: CLAW if (c - base) @ d > 0.7 * ln else tone(LEGS_DARK, c, 43.0, 0.3, LEGS),
             start=base - d * 0.004, end=tipp)


# ---------------------------------------------------------------- wings
# No flying view on the sheet: a broad, rounded wing with a straight leading
# edge. For each station its distance out from the shoulder, the leading and
# trailing edges (z from the shoulder's, before CHORD_K) and the thickness.
SHOULDER = np.array([0.022, 0.160, -0.112])  # the right wing's joint, inside the body
WING_PLAN = [  # out, lead, trail, thickness
    (0.000, -0.018, 0.075, 0.012),
    (0.060, -0.024, 0.088, 0.009),
    (0.110, -0.028, 0.088, 0.007),  # the wrist
    (0.170, -0.022, 0.078, 0.005),
    (0.225, -0.006, 0.056, 0.003),
]
WING_TIP_PLAN = (0.262, 0.024)
WING = [(SHOULDER[0] + x * SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + lead + (trail - lead) * CHORD_K, t)
        for x, lead, trail, t in WING_PLAN]
WRIST = 2
WRIST_X = WING[WRIST][0]
WRIST_LEAD = WING[WRIST][1]
HAND_X = SHOULDER[0] + 0.115 * SPAN_K  # the primaries begin
FAR_WING = (0, 2, 4)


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
    pts = [(lead, 0.0), (lead + 0.18 * c, 0.55 * t), (lead + 0.38 * c, 0.60 * t), (lead + 0.66 * c, 0.40 * t),
           (trail, 0.03 * t), (lead + 0.40 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def upper_colour(c, j, level):
    """Upper wing faces, j from the leading edge back: the coverts, the dark
    band across them, then the flight feathers, their ends grey-black."""
    x = abs(c[0])
    if level == 0:
        if j == 0:
            return tone(COVERT, c, 13.0, 0.3, BROWN)
        if j == 1:
            return tone(TEAL if hash3(np.asarray(c) * 17.0) > 0.2 else BAND, c, 13.0, 0.3)
        if j == 2 and x < HAND_X:
            return tone(FLIGHT, c, 13.0, 0.4, BROWN)
        return tone(PRIMARY, c, 13.0, 0.3, BAND)
    if j == 0:
        return tone(COVERT, c, 13.0, 0.3, BROWN)
    return tone(FLIGHT if x < HAND_X else PRIMARY, c, 13.0, 0.3, BROWN)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)])
             for x, lead, trail, t in rows]
    top_n = 4 if level == 0 else 2  # faces j < top_n are the upper surface

    def col(c, i, j):
        if j >= top_n:
            return tone(UNDERWING, c, 13.0, 0.3, PRIMARY)
        return upper_colour(c, j, level)

    tx, tz = WING_TIP_PLAN
    tip = wing_point(side, SHOULDER[0] + tx * SPAN_K, 0.0, SHOULDER[2] + tz)
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3)


# Three clawed fingers free at the wrist's leading edge: each a short orange
# digit and a dark hooked claw, pointing forward and a little out and down
# from the leading edge (wing frame: out, up, forward).
FINGERS = [(-0.010, 0.0, 0.016), (0.000, 0.001, 0.020), (0.010, 0.0, 0.017)]


def fingers(m, level, side):
    for k, (dx, dy, ln) in enumerate(FINGERS if level == 0 else FINGERS[1:2]):
        x = WRIST_X + dx
        lead = float(np.interp(x, [w[0] for w in WING], [w[1] for w in WING]))
        base = wing_point(side, x, 0.0, lead + 0.006)
        knuckle = wing_point(side, x + 0.002, dy - 0.001, lead - ln * 0.55)
        tip = wing_point(side, x + 0.003, dy - 0.006, lead - ln)
        fpath = [base, knuckle]
        fr = path_frames(fpath, flip_up=False)
        r = 0.0022
        rings = [place(q, u, v, poly(3, r * s, r * s, math.pi / 2)) for q, (t, u, v), s in zip(fpath, fr, (1.0, 0.8))]
        skin(m, rings, lambda c, i, j: CLAW if i >= 1 else tone(COVERT, c, 47.0, 0.3), start="flat", end=tip)


# ---------------------------------------------------------------- folded wings
# The folded wing as the sheet draws it: a big flat paddle on the flank from
# the shoulder back to the tail's root, hanging down past the belly with the
# dark primaries almost at the feet. Each station is a thin lens from the
# paddle's top edge down to its bottom edge, laid on the round body where it
# is beside it and hanging straight below the belly.
FOLD = [  # z, top y, bottom y: the paddle's outline in the side view; the bottom
    # edge notched between the flight feathers' tips
    (-0.128, 0.162, 0.118),
    (-0.110, 0.171, 0.088),
    (-0.090, 0.170, 0.068),
    (-0.070, 0.168, 0.062),
    (-0.050, 0.163, 0.048),
    (-0.032, 0.157, 0.046),
    (-0.014, 0.150, 0.036),
    (0.000, 0.141, 0.040),
]
FAR_FOLD = (0, 2, 4, 6, 7)
FOLD_TIP = np.array([0.030, 0.050, 0.010])
FOLD_LIFT = 0.0018
FOLD_THICK = 0.0030
FOLD_N = 4  # points down each face


def folded_colour(c, outer, k, n):
    """k: 0 at the paddle's top edge to n - 1 at its bottom."""
    if not outer:
        return tone(UNDERWING, c, 11.0, 0.3)
    z = c[2]
    f = k / max(n - 1, 1) + 1.0 * (z + 0.11)  # the bands slope down toward the back, as the feathers lie
    if f < 0.22:  # the orange coverts along the top
        return patch(c, 11.0)
    if f < 0.42:  # the dark band, teal-tinged
        return tone(TEAL if hash3(np.asarray(c) * 19.0) > 0.0 else BAND, c, 11.0, 0.3)
    if f < 0.76 and z < -0.01:  # the orange flight feathers
        return tone(FLIGHT, c, 11.0, 0.4, BROWN)
    return tone(PRIMARY, c, 11.0, 0.3, BAND)  # their grey-black ends


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    rows = FOLD if level == 0 else [FOLD[i] for i in FAR_FOLD]
    n = FOLD_N if level == 0 else 4
    rings = []
    for z, top, bot in rows:
        outer, inner = [], []
        last_x = None
        for q in range(n):
            y = top + (bot - top) * q / (n - 1)
            p, nrm = surface_hit(BV, BT, np.array([side * 0.3, y, z]), np.array([-side, 0.0, 0.0]))
            if p is not None:
                x = abs(p[0])
                last_x = x
            else:  # below the belly: hang straight down, tucked in a little
                x = (last_x if last_x is not None else 0.025) - 0.002 * q
            outer.append(np.array([side * (x + FOLD_LIFT), y, z]))
            inner.append(np.array([side * (x + FOLD_LIFT - FOLD_THICK), y, z]))
        rings.append(np.array(outer + inner[::-1]))
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.006])
    tip = FOLD_TIP * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    skin(m, rings, lambda c, i, j: folded_colour(c, j < n - 1, min(j, k - 1 - j), n), start=front, end=tip, organic=0.0)


# The forearm and hand in front of the folded wing: down from the shoulder to
# the wrist, then the hand with its three claws hanging forward (x, y, z of the
# right side; radius).
ARM_FOLD = [(0.030, 0.150, -0.122, 0.0065), (0.031, 0.118, -0.128, 0.0050), (0.031, 0.096, -0.126, 0.0035)]
HAND_CLAWS = [(-0.003, (0.080, -0.132)), (0.0, (0.074, -0.122)), (0.003, (0.081, -0.118))]


def folded_hand(m, level, side):
    rows = ARM_FOLD if level == 0 else [ARM_FOLD[0], ARM_FOLD[2]]
    path = [np.array([x * side, y, z]) for x, y, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, r, r)) for p, (t, u, v), (*_, r) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: patch(c, 51.0), start=path[0] + UP * 0.006, end="flat")
    if level:
        return
    hand = path[-1]
    for dx, (cy, cz) in HAND_CLAWS:
        a = hand + np.array([dx * side, 0.0, 0.0])
        tip = np.array([(rows[-1][0] + dx) * side, cy, cz])
        mid = a + (tip - a) * 0.5 + np.array([0.0, 0.0, -0.003])
        fpath = [a, mid]
        f2 = path_frames(fpath, flip_up=False)
        r = 0.0018
        frings = [place(q, u, v, poly(3, r * s, r * s, math.pi / 2)) for q, (t, u, v), s in zip(fpath, f2, (1.0, 0.8))]
        skin(m, frings, lambda c, i, j: CLAW if i >= 1 else tone(COVERT, c, 53.0, 0.3), start="flat", end=tip)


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
        folded_hand(m, level, side)
    V, T, C = m.arrays()
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    """At mid-chord, a little outside the wrist's row: with the joint on the
    leading edge, export.py's plane through it (square to the hand's axis,
    which leans back with the broad chord) put the inner wing's trailing edge
    on the hand bone."""
    mid = (WING[WRIST][1] + WING[WRIST][2]) / 2
    return wing_point(side, WRIST_X + 0.004, 0.0, mid)


# The library archaeopteryx's rig. Bone, parent, joint, blend (game metres).
# The head joint sits low in the chest at the neck's root, so the head bone
# swings neck and head together.
HEAD_JOINT = (0.0, 0.118, -0.112)
BONES = [
    ("body", None, (0.0, 0.140, -0.050), 0.0),
    ("head", "body", HEAD_JOINT, 0.060),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.012),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.016),
    ("wing_r", "body", tuple(SHOULDER), 0.012),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.016),
    ("tail", "body", (0.0, 0.141, 0.012), 0.016),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.014),
    ("leg_r", "body", tuple(HIP), 0.014),
]
CARRY = []  # no neck bone; the neck is the head's own skin

# How flight.rs folds the wings (the mesh file's `wing_fold`), the
# roadrunner's: with folded twins it only steers the spread wing while it shrinks.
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
            ("tail", "tail", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("fingers_l", "wing_l_tip", fingers, (-1,)), ("fingers_r", "wing_r_tip", fingers, (1,)),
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
    the head turned back up by a tenth of FLY_TIP, the body tipped forward by it."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP * FEED["fly_head"], 0.0, 0.0))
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


# ---------------------------------------------------------------- feathers
# Sprite feather cards (utahraptor.py) for the body's contour feathers, the
# dark nape and the short crest; the wings and tail are geometry. Each base is
# cast onto the round (perched) body, head and neck.

def _bare():
    m = Model()
    body(m, 0, round_=True)
    neck(m, 0)
    head(m, 0)
    V, T, _ = m.arrays()
    return V, np.asarray(T)


def _feathers():
    out = []
    V, T = _bare()

    def add(bone, base, d, ln, w, col, kind):
        out.append((bone, tuple(round(float(v), 4) for v in base), tuple(round(float(v), 3) for v in unit(np.array(d))),
                    round(ln, 4), round(w, 4), tuple(int(round(v * 255)) for v in col), kind))

    def along(n, d):
        d = np.asarray(d, float)
        return unit(unit(d - n * (d @ n)) + n * 0.12)

    # the crest: short spiky feathers up and back along the crown and the back of the skull
    for k, (s, up, ln) in enumerate([(0.42, 0.9, 0.010), (0.32, 0.8, 0.014), (0.22, 0.7, 0.016), (0.12, 0.6, 0.016),
                                     (0.02, 0.45, 0.015)]):
        for xf in ((0.0,) if k % 2 == 0 else (-0.004, 0.004)):
            q = head_at(s)
            p, n = surface_hit(V, T, np.array([xf, 0.5, q[2]]), -UP)
            if p is None:
                continue
            add("head", p - n * 0.001, (xf * 2.0, up, 1.0), ln, 0.0045, CREST, "crest")
    # the dark nape: contour feathers lying down the back of the neck
    for (y, z, front, back, w) in NECK[1:4]:
        for xf in (-0.6, 0.0, 0.6):
            dirn = unit(np.array([math.sin(xf), 0.25, math.cos(xf)]))
            p, n = surface_hit(V, T, np.array([0.0, y, z]) + dirn * 0.2, -dirn)
            if p is None:
                continue
            add("head", p + n * 0.001, along(n, (xf * 0.3, -1.0, 0.6)), 0.022, 0.010, DARK, "contour")
    # the back and flanks: rows of contour feathers from the shoulders to the rump
    for z in np.linspace(-0.120, 0.005, 6):
        hw = float(np.interp(z, [b[0] for b in BODY], [b[3] for b in BODY]))
        for f in (-0.72, -0.42, -0.14, 0.14, 0.42, 0.72):
            p, n = surface_hit(V, T, np.array([f * 0.75 * hw, 0.5, z]), -UP)
            if p is None:
                continue
            col = DARK if abs(f) < 0.3 else (BROWN if abs(f) < 0.6 else ORANGE)
            add("body", p + n * 0.0012, along(n, (f * 0.4, -0.15, 1.0)), 0.026, 0.012, col, "contour")
    # the chest's cream contour feathers, lying down
    for y in (0.150, 0.135, 0.122):
        for xf in (-0.5, 0.0, 0.5):
            dirn = unit(np.array([math.sin(xf), 0.0, -math.cos(xf)]))
            p, n = surface_hit(V, T, np.array([0.0, y, -0.11]) + dirn * 0.3, -dirn)
            if p is None:
                continue
            add("body", p + n * 0.0010, along(n, (0.0, -1.0, 0.45)), 0.018, 0.011, CREAM, "contour")
    return out


FEATHERS = _feathers()
FEATHER_DENSITY = 1

CARD_AXIS = {
    "head": tuple(unit(HEAD_NOSE - HEAD_BACK)),
    "body": (0.0, 0.0, 1.0),
}


def feather_quads():
    """Each card as four corners (base left, base right, tip right, tip left) in the
    trace's frame, with its rgb 0-255 and kind, for previews."""
    out = []
    for bone, base, d, ln, w, col, kind in FEATHERS:
        b, d = np.array(base, float), np.array(d, float)
        ax = np.array(CARD_AXIS[bone], float)
        if kind == "contour":
            n = unit(np.array([b[0], 1.0, 0.0]) - d * (d @ np.array([b[0], 1.0, 0.0])))
            side = unit(np.cross(d, n))
        else:
            side = unit(np.cross(d, np.cross(ax, d))) if abs(ax @ d) < 0.98 else unit(np.cross(d, X))
        tipw = w * (0.55 if kind == "crest" else 0.85)
        out.append((np.array([b - side * w / 2, b + side * w / 2, b + d * ln + side * tipw / 2,
                              b + d * ln - side * tipw / 2]), col, kind))
    return out


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        FV, FT, FC, _ = build_folded(lv)
        Vf, Tf, _ = build(lv, wings="folded")
        print(f"  folded twins: {len(FT)} tris; perched bird {len(Tf)} tris")
    print(len(FEATHERS), "feather cards")
