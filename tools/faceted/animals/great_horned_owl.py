"""Great horned owl, traced from refs/great_horned_owl_perched.jpeg and
refs/great_horned_owl_flying_sheet.jpeg (the user's two four-view sheets: perched,
and flying with the wings spread).

Started from the eagle (animals/eagle.py): a bird drawn perched upright on
two-bone wings, with folded twins as the heron's. Its rig is the library
owl's (library/creatures/great_horned_owl.json): body, head, two-bone wings,
tail and one-bone legs, with no neck bone, so the head sits on the body and
the neck is the body's top.

- The rest pose is the perched owl with its wings spread. In flight the body
  tips forward by FLY_TIP and the head turns back up by as much
  (anim/flight.rs). The rig's 0.6 left the upright owl leaning back in the
  air; the mesh file's own `fly_tip` (FEED) is FLY_TIP. The wings are built
  level in their own frame and tilted head-up by FLY_TIP about the shoulder.
- The mesh's body is the sleek flying one; the round perched body and the
  folded wings are its twins (build_folded), which the game swaps in as the
  wings fold.
- Its colours are named after the library entry's materials (BODY, HEAD,
  WING, TAIL, LEGS, TALONS, DISC, RING, EYE, PUPIL, TUFTS, BIB, MOTTLE, BARS,
  BEAK): the barn and tawny owls (barn_owl.py, tawny_owl.py) are this module
  with those swapped, TUFTED off and, for the barn owl, HEART on.

Traced at 0.56 m bill tip to tail tip on the perched side view (0.59 m to the
crown, 0.63 m to the tufts); the flying top view at that body length gives a
1.2 m span.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "great_horned_owl"
TITLE = "Great horned owl"
GAME_CREATURE = "great_horned_owl"
HEAD_FOCUS = (0.0, 0.50, -0.12)
SCALE = 1.0
ORGANIC = 1.0
# The rig's fly_tip is 0.6, which left the upright owl leaning back in a
# glide; at 0.7 the body flies about 25 degrees head-up and the tail near
# level, as the flying side view draws it. FEED writes it into the mesh file.
# Feedback, 2026-12-17: bodies and heads flew too upright. At 0.90 the body still
# flew 12 degrees head-up; 1.15 flies it a little nose-down. The face is drawn
# looking ahead on an upright bird, so the head turns back up by most of that
# (FLY_HEAD), the bill a little down.
FLY_TIP = 1.15
FLY_HEAD = 0.75
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
# The span is short against the body in a glide (1.6 lengths, the sheet's 2.1)
# and the wings thin: the wing past the shoulder and its chord, grown.
SPAN_K = 1.2
TAIL_DROOP = 0.15  # the tail hangs this much steeper, so it flies near level (the full 0.25 put its tip on the ground perched)
TOP_IMAGE = "../../shots/faceted/great_horned_owl/flying_top.png"  # the sheet's top view turned so the head points left
REFS = {
    "side": dict(image="refs/great_horned_owl_perched.jpeg", crop=(1700, 80, 2360, 800), floor_cut=680, nose_px=31,
                 rump_px=637, ground_px=700, nose_z=-0.22, length=0.56, build=dict(wings="folded")),
    # the flying top view (from behind and above), turned a quarter left, at
    # the body's length (0.56 m over 562 px); the model posed as in a glide
    "top": dict(image=TOP_IMAGE, bg="rows", nose_px=25, rump_px=587, mid_px=629, nose_z=-0.305, length=0.5614,
                build=dict(wings="flight")),
}

# The library entry's materials, coloured after the sheet.
BODY = rgb(176, 144, 108)    # the buff breast and belly
HEAD = rgb(116, 94, 74)      # crown, nape and back
WING = rgb(112, 88, 66)      # coverts
TAIL = rgb(110, 84, 62)
LEGS = rgb(206, 170, 128)    # feathered legs and toes
TALONS = rgb(36, 31, 28)
DISC = rgb(194, 140, 88)     # the tawny facial disc
RING = rgb(44, 34, 28)       # its thin dark rim
EYE = rgb(236, 186, 42)
PUPIL = rgb(12, 10, 10)
TUFTS = rgb(62, 48, 38)
BIB = rgb(232, 222, 202)     # the white throat
MOTTLE = rgb(140, 112, 84)   # the breast's broken barring, a shade darker
BARS = rgb(62, 46, 36)       # the bars across the flight feathers and tail
FEATHER_BODY = 0.35          # how much of BODY lightens the upper flight feathers (a hook for forms)
BEAK = rgb(70, 66, 64)
ACCENTS = [EYE, PUPIL, TALONS, RING, BEAK]
TUFTED = True   # the barn and tawny owls have none
HEART = False   # the barn owl's heart-shaped face: a rim dipping to the bill
EYE_R = 0.026   # the eye's radius


def shade(c, k):
    return np.clip(c * k, 0, 1)


# ---------------------------------------------------------------- body
# A spine from under the head down to the vent, perched, nearly upright; at
# each point the depth to the back (up) and to the breast (down) square to it,
# cast onto the side view's outline (the back less the folded wing's lift),
# and the half-width from the front panel less the folded wings. This is the
# round perched body; the flying one is SLEEK of it.
BODY_ROWS = [  # z, y, up, down, half-width
    (-0.080, 0.470, 0.098, 0.120, 0.092),
    (-0.078, 0.430, 0.130, 0.128, 0.122),
    (-0.070, 0.385, 0.162, 0.138, 0.142),
    (-0.055, 0.335, 0.184, 0.136, 0.152),
    (-0.035, 0.285, 0.190, 0.132, 0.156),
    (0.020, 0.190, 0.160, 0.102, 0.142),
    (0.044, 0.150, 0.128, 0.092, 0.126),
    (0.062, 0.112, 0.088, 0.072, 0.096),
]
SLEEK = (0.74, 0.72)  # half-width, depth: the flying sheet's body against the fluffed perched one


def body_half(up, down, w, level=0):
    pts = [(0, up), (0.52 * w, 0.94 * up), (0.86 * w, 0.64 * up), (w, 0.14 * up), (0.97 * w, -0.32 * down),
           (0.80 * w, -0.68 * down), (0.44 * w, -0.93 * down), (0, -down)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def spine_z(y):
    ys = [r[1] for r in BODY_ROWS][::-1]
    return float(np.interp(y, ys, [r[0] for r in BODY_ROWS][::-1]))


def breast_colour(c):
    """The front: the white bib under the face, then buff barred with short
    broken dashes of MOTTLE."""
    y = c[1]
    if y > 0.372 + 0.018 * hash3(c * 41.0) and abs(c[0]) < 0.075:
        return mix(BIB, BODY, 0.15 * (1 + hash3(c * 29.0)))
    if hash3(c * 53.0) > 0.15 or math.floor(y / 0.028) % 2 == 0 and hash3(c * 31.0) > -0.3:
        return mix(MOTTLE, BODY, 0.25 * (1 + hash3(c * 17.0)))
    return mix(BODY, BIB, 0.12 * (1 + hash3(c * 13.0)))


def back_colour(c):
    tone = 0.5 + 0.3 * math.sin(math.floor((c[2] * 0.6 + c[1] * 0.8) / 0.035) * 2.4) + 0.2 * hash3(c * 13.0)
    return mix(HEAD, WING, tone)


def body_colour(c, i, j):
    z, y = c[2], c[1]
    back = z - spine_z(y)
    if back > 0.035 or (back > -0.01 and abs(c[0]) < 0.05 and y > 0.40):
        return back_colour(c)
    side = abs(c[0]) > 0.11 and back > -0.03
    if side:  # the flanks, toward the back: darker buff
        return mix(breast_colour(c), HEAD, 0.35)
    return breast_colour(c)


def body(m, level, round_=False):
    rows = BODY_ROWS if level == 0 else [BODY_ROWS[i] for i in (0, 2, 4, 5, 7)]
    if not round_:
        kw, kd = SLEEK
        # the top ring is under the head and stays as it is
        g = [0.4] + [1.0] * (len(rows) - 1)
        rows = [(z, y, up * (1 + (kd - 1) * f), dn * (1 + (kd - 1) * f), w * (1 + (kw - 1) * f))
                for (z, y, up, dn, w), f in zip(rows, g)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(body_half(up, dn, w, level))) for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows)]
    skin(m, rings, body_colour, start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * 0.035,
         jitter=0.003 if level == 0 else 0.0, seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- head
# A round head wider than it is deep, on a level axis from the nape to the
# facial disc, whose front is a shallow dish rimmed in RING.
HEAD_BACK = np.array([0.0, 0.502, 0.012])
HEAD_NOSE = np.array([0.0, 0.505, -0.200])  # the disc's rim


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow, cheek, jaw, chin."""
    pts = [(0, a), (0.56 * w, 0.93 * a), (brow * w, 0.58 * a), (w, 0.10 * a), (0.96 * w, -0.36 * b),
           (0.76 * w, -0.74 * b), (0.38 * w, -0.95 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD_ROWS = [  # s along the head: half-width, above the axis, below it, brow
    (0.00, (0.070, 0.052, 0.062, 0.90)),
    (0.18, (0.104, 0.080, 0.086, 0.92)),
    (0.40, (0.120, 0.091, 0.094, 0.95)),
    (0.62, (0.122, 0.091, 0.094, 0.97)),
    (1.00, (0.104, 0.074, 0.082, 0.98)),
]
DISH = 0.016  # how far the middle of the disc sits behind its rim
EYE_AT = (0.060, 0.528)  # x, y on the disc


def disc_parts(c):
    """Where a face of the head lies: 'disc', 'ring' (its rim), 'bib' or
    'head'. The disc wraps round the front of the head to a rim a little
    ahead of the head's middle, as the side view paints it; the crown comes
    down between the eyes in a V. The barn owl's (HEART) V reaches down to
    the bill, so the rim draws a heart."""
    ax, dy, z = abs(c[0]), c[1] - HEAD_NOSE[1], c[2]
    z_rim = -0.112 - 3.5 * dy * dy
    v_top = (0.004 + 0.55 * ax) if HEART else (0.036 + 0.60 * ax)
    if dy < -0.058 and ax < 0.065 and z < -0.12:
        return "bib"
    if z < z_rim and dy < v_top:
        return "disc"
    if z < z_rim + 0.016 and dy < v_top:
        return "ring"
    if z < z_rim and dy < v_top + 0.016:
        return "brow"
    return "head"


def head_colour(c, i, j):
    part = disc_parts(c)
    if part == "bib":
        return mix(BIB, DISC, 0.12 * (1 + hash3(c * 29.0)))
    if part == "ring":
        return RING
    if part == "brow":  # the pale edge of the crown's V over the eyes
        return mix(DISC, BIB, 0.45) if not HEART else RING
    if part == "disc":
        ax, dy = abs(c[0]), c[1] - EYE_AT[1]
        if not HEART and (ax < 0.026 and dy > -0.02 or dy < -0.030 and ax < 0.050):
            return mix(DISC, BIB, 0.5)  # pale brows between the eyes and whiskers beside the bill
        return mix(DISC, shade(DISC, 0.9), 0.5 * (1 + hash3(c * 23.0)))
    tone = 0.5 + 0.25 * hash3(c * 37.0)
    return mix(HEAD, mix(HEAD, BODY, 0.45), tone)


def head(m, level):
    rows = HEAD_ROWS if level == 0 else [HEAD_ROWS[i] for i in (0, 2, 4)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    # the dish: a ring inside the rim, set back, then the middle set back further
    t, u, v = fr[-1]
    rim = rings[-1]
    mid = path[-1]
    rings.append(np.array([mid + (p - mid) * 0.58 - t * (DISH * 0.6) for p in rim]))
    end = mid - t * DISH
    skin(m, rings, head_colour, start=head_at(-0.12), end=end, jitter=0.001 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: big and round, looking forward out of the disc, a little apart
    n_lid = 6 if level == 0 else 5
    for side in (-1, 1):
        o = unit(np.array([side * 0.26, 0.04, -1.0]))
        c0 = np.array([side * EYE_AT[0], EYE_AT[1], HEAD_NOSE[2] - 0.2])
        c, _ = surface_hit(HV, HT, c0, np.array([0.0, 0.0, 1.0]))
        vv = unit(UP - o * (UP @ o))
        tt = unit(np.cross(vv, o))
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.96) for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0015, sink=0.001)
        mid_ = lid.mean(0)
        iris = mid_ + (lid - mid_) * 0.90
        skin(m, [outer, lid, iris], lambda *_: RING, start="flat", end="flat")
        skin(m, [iris], lambda *_: EYE, end=mid_ + o * 0.0025)
        pupil = mid_ + (iris - mid_) * 0.50 + o * 0.0022
        skin(m, [pupil], lambda *_: PUPIL, start="flat", end=mid_ + o * 0.0042)
    return fr[-1]


# The short hooked bill, from inside the disc down to the hook.
BEAK_PATH = [  # z, y, half-width, half-depth
    (-0.172, 0.498, 0.015, 0.018),
    (-0.196, 0.492, 0.013, 0.016),
    (-0.210, 0.481, 0.010, 0.012),
    (-0.218, 0.468, 0.006, 0.008),
]
BEAK_HOOK = np.array([0.0, 0.452, -0.218])


def beak(m, level):
    rows = BEAK_PATH if level == 0 else [BEAK_PATH[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4 if level else 5, w, d, math.pi / 2)) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    skin(m, rings, lambda c, i, j: mix(BEAK, shade(BEAK, 0.7), 0.3 * i), start="flat", end=BEAK_HOOK)


# The ear tufts: a flattened plume from each top corner of the head, angled
# out, up and a little forward.
TUFT = [  # x, y, z, half-width (across the plume), half-thickness
    (0.050, 0.556, -0.090, 0.030, 0.011),
    (0.078, 0.590, -0.104, 0.028, 0.009),
    (0.102, 0.614, -0.116, 0.018, 0.006),
]
TUFT_TIP = (0.128, 0.638, -0.128)


def tufts(m, level):
    if not TUFTED:
        return
    rows = TUFT if level == 0 else [TUFT[0], TUFT[2]]
    for side in (-1, 1):
        path = [np.array([x * side, y, z]) for x, y, z, _, _ in rows]
        fr = path_frames(path, lateral=np.array([0.0, 0.0, 1.0]), flip_up=False)
        rings = [place(p, u, v, poly(4, w, d)) for p, (t, u, v), (_, _, _, w, d) in zip(path, fr, rows)]
        tip = np.array([TUFT_TIP[0] * side, TUFT_TIP[1], TUFT_TIP[2]])
        skin(m, rings, lambda c, i, j: mix(TUFTS, HEAD, 0.25 if j % 2 else 0.0), start="flat", end=tip)


# ---------------------------------------------------------------- tail
# A short rounded fan from inside the rump, down and back under the folded
# primaries, barred across. It hangs steeper than the sheet's (38 degrees
# below level), so it flies near level once the body tips by FLY_TIP.
TAIL_ROWS = [  # z, y, half-width, half-thickness, droop
    (0.085, 0.210, 0.045, 0.030, 0.000),
    (0.148, 0.161, 0.068, 0.020, 0.006),
    (0.211, 0.111, 0.090, 0.014, 0.010),
    (0.258, 0.075, 0.108, 0.010, 0.012),
    (0.282, 0.056, 0.116, 0.008, 0.012),
]


def tail_half(w, h, droop, level=0):
    pts = [(0, h), (0.6 * w, 0.8 * h - 0.45 * droop), (w, -droop), (0.6 * w, -0.8 * h - 0.45 * droop), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    rows = TAIL_ROWS if level == 0 else [TAIL_ROWS[i] for i in (0, 2, 4)]
    z0, y0 = rows[0][0], rows[0][1]
    cd, sd = math.cos(TAIL_DROOP), math.sin(TAIL_DROOP)
    path = [np.array([0.0, y0 + (y - y0) * cd - (z - z0) * sd, z0 + (z - z0) * cd + (y - y0) * sd]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, dr, level))) for p, (t, u, v), (_, _, w, h, dr) in zip(path, fr, rows)]
    last = rings[-1]
    rings.append(np.array([p + fr[-1][0] * (0.022 * (1.0 - abs(p[0]) / 0.125)) for p in last]))
    n = len(rings)

    def col(c, i, j):
        if i == 0:
            return back_colour(c)
        if (i % 2 == 1) == (level == 0):
            return mix(BARS, TAIL, 0.25 + 0.15 * hash3(c * 29.0))
        return mix(TAIL, BODY, 0.25 + 0.2 * hash3(c * 29.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.4 * ORGANIC, seed=5)


# ---------------------------------------------------------------- wings
# The planform from the flying top view at its 1.2 m span: for each station
# its distance out from the midline (x), the leading and trailing edges (z,
# back from the root's leading edge) and the thickness. Broad and rounded,
# the leading edge running a little forward to the wrist, with five fingered
# primaries. Built level in the wing's own frame, then tilted head-up by
# FLY_TIP about the shoulder.
SHOULDER = np.array([0.062, 0.410, -0.010])  # the right wing's joint, inside the body
WRIST_X = 0.30
WING_ROWS = [  # x, lead, trail, thickness
    (0.040, 0.010, 0.220, 0.030),
    (0.100, 0.004, 0.238, 0.026),
    (0.170, -0.004, 0.246, 0.021),
    (0.240, -0.030, 0.240, 0.017),
    (WRIST_X, -0.052, 0.222, 0.014),
    (0.420, -0.066, 0.160, 0.009),
    (0.480, -0.080, 0.126, 0.007),
    (0.505, -0.088, 0.106, 0.006),
]
FINGERS = [  # root (x, z), tip (x, z), root width
    ((0.490, -0.068), (0.556, -0.088), 0.052),
    ((0.497, -0.020), (0.590, -0.026), 0.056),
    ((0.497, 0.030), (0.592, 0.044), 0.056),
    ((0.488, 0.076), (0.560, 0.104), 0.050),
]
CHORD = 1.1  # a little broader than the sheet's (2026-12-17: wings thin)
# The flying top view puts the root's leading edge just behind the head, 0.11
# m ahead of where the shoulder joint lies in a glide: the wing frame starts
# WING_FWD ahead of the joint.
WING_FWD = 0.105


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    """A point of the right-hand wing frame (x from the midline, y up from the
    shoulder, z back from its leading edge) in the rest frame, on `side`."""
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, z - WING_FWD]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    trail = lead + (trail - lead) * CHORD
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.10 * c, 0.50 * t), (lead + 0.34 * c, 0.62 * t), (lead + 0.68 * c, 0.38 * t),
           (trail, 0.03 * t), (lead + 0.66 * c, -0.12 * t), (lead + 0.30 * c, -0.28 * t), (lead + 0.08 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def wing(m, level, side):
    rows = WING_ROWS if level == 0 else [WING_ROWS[i] for i in (0, 2, 4, 5, 7)]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.1:
            trail += 0.012  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        under = j >= top_n - 1
        f = (j if not under else (len(rings[0]) - j)) / max(top_n - 1, 1)  # 0 leading edge, 1 trailing edge
        bar = math.floor(x / 0.045) % 2 == 0
        if under:  # the pale barred underwing
            base = mix(BODY, BIB, 0.3)
            return mix(base, BARS, 0.35) if bar and f > 0.45 else base
        if f < 0.45:  # coverts
            return mix(WING, HEAD, 0.5 * (1 + hash3(c * 17.0)) * 0.6)
        feather = mix(WING, BODY, FEATHER_BODY)
        return mix(BARS, feather, 0.2) if bar else feather

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    for q, ((rx, rz), (tx, tz), wd) in enumerate(FINGERS if level == 0 else FINGERS[::2]):
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd / 2
        pts = []
        for s, wscale in ((0.0, 1.0), (0.6, 0.8)):
            cx, cz = rx + d[0] * s, rz + d[1] * s
            th = 0.005 * (1.0 - 0.5 * s)
            pts.append([wing_point(side, cx + a * n2[0] * wscale, yy, cz + a * n2[1] * wscale) for a, yy in
                        ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        skin(m, [np.array(p) for p in pts],
             lambda c, i, j: (mix(BARS, WING, 0.3) if i == 0 else mix(WING, BODY, 0.3)) if j < 2 else mix(BODY, BIB, 0.3),
             start="flat", end=tipp)


# ---------------------------------------------------------------- folded wings
# What the perched owl shows of its wings: a thin shell over each flank, laid
# out in the side view along the wing's long axis, from the bend below the
# head back to the primaries crossing over the tail, and cast across onto the
# round body. Past the body the primaries hang free, narrowing to FOLD_TIP.
FOLD_BEND = np.array([-0.080, 0.410])  # z, y: the wing's front, where the wrist folds
FOLD_TIP = np.array([0.034, 0.100, 0.330])  # x, y, z
FOLD_S = [0.0, 0.10, 0.22, 0.36, 0.50, 0.64, 0.78, 0.90, 1.0]
LIFT = 0.010
THICK = 0.008


def fold_width(s):
    """The folded wing's extent across its long axis at s (0 the bend, 1 the
    tip): toward the back (+) and toward the belly (-), metres, from the
    side view."""
    hi = float(np.interp(s, [0.0, 0.15, 0.4, 0.7, 0.9, 1.0], [0.040, 0.100, 0.120, 0.080, 0.036, 0.0]))
    lo = float(np.interp(s, [0.0, 0.15, 0.4, 0.7, 0.9, 1.0], [0.020, 0.060, 0.060, 0.040, 0.020, 0.0]))
    return hi, lo


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 5 if level == 0 else 3
    rows = FOLD_S if level == 0 else [FOLD_S[i] for i in (0, 2, 4, 6, 8)]
    tip2 = FOLD_TIP[[2, 1]]
    ax = tip2 - FOLD_BEND
    L = float(np.linalg.norm(ax))
    ax = ax / L
    across = np.array([ax[1], -ax[0]])  # in (z, y): up and back
    if across[1] < 0:
        across = -across
    outer_rings, inner_rings = [], []
    last_x = None
    for s in rows[:-1]:
        hi, lo = fold_width(s)
        o, i_ = [], []
        xs = []
        for q in range(n):
            w = -lo + (hi + lo) * q / (n - 1)
            z, y = FOLD_BEND + ax * L * s + across * w
            p, nrm = surface_hit(BV, BT, np.array([side * 0.5, y, z]), np.array([-side, 0.0, 0.0]))
            if p is None:
                xs.append(None)
                o.append(np.array([0.0, y, z]))
                i_.append(np.array([0.0, y, z]))
                continue
            nrm = -nrm
            xs.append(1)
            o.append(p + nrm * LIFT)
            i_.append(p + nrm * (LIFT - THICK))
        # where the body has fallen away behind, the shell hangs free: carry
        # the x of the last ring that lay on the body in toward the tip
        for q in range(n):
            if xs[q] is None:
                xo = (last_x[q] if last_x is not None else side * 0.06) * (1.0 - 0.35 * s)
                xo = side * max(abs(xo), abs(FOLD_TIP[0]) + 0.01)
                o[q] = np.array([xo, o[q][1], o[q][2]])
                i_[q] = np.array([xo - side * THICK, o[q][1], o[q][2]])
        last_x = [p[0] for p in o]
        outer_rings.append(o)
        inner_rings.append(i_)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.010])
    tip = FOLD_TIP[[0, 1, 2]] * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    nr = len(rings)

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face
            return shade(WING, 0.8)
        f = (i + 0.5) / nr
        if f > 0.55:  # the primaries, barred
            return mix(BARS, WING, 0.3) if i % 2 == 0 else mix(WING, BODY, 0.3)
        tone = 0.5 + 0.3 * math.sin(math.floor((c[2] * 0.8 - c[1] * 0.6) / 0.035) * 2.4) + 0.2 * hash3(c * 13.0)
        return mix(WING, mix(WING, BODY, 0.45), tone)

    skin(m, rings, col, start=front, end=tip, organic=0.0)


def build_folded(level=0):
    """The round body and the folded wings, in the rest frame, each tagged
    with its bone: (V, T, C, tags), for export.py's `folded`."""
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
# Short legs feathered to the toes, from inside the belly; three toes forward,
# one back, each with a dark curved talon.
HIP = np.array([0.050, 0.165, 0.000])
LEG_ROWS = [  # x, y, z, radius
    (0.050, 0.165, 0.000, 0.040),
    (0.056, 0.100, -0.012, 0.036),
    (0.060, 0.050, -0.022, 0.028),
    (0.062, 0.022, -0.026, 0.020),
]
TOES = [(-0.40, 0.074), (0.0, 0.086), (0.42, 0.070), (math.pi, 0.050)]


def leg(m, level, side):
    rows = LEG_ROWS if level == 0 else [LEG_ROWS[i] for i in (0, 2, 3)]
    path = [np.array([x * side, y, z]) for x, y, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r * 1.08, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    foot = path[-1]
    skin(m, rings, lambda c, i, j: mix(LEGS, BODY, 0.2 + 0.2 * hash3(c * 19.0)), start=path[0] + UP * 0.02,
         end=foot - UP * 0.012, organic=0.0)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        p0 = np.array([foot[0], 0.014, foot[2]]) + d * 0.008
        p2 = np.array([foot[0], 0.010, foot[2]]) + d * ln
        fr2 = path_frames([p0, p2], lateral=UP) if abs(d[2]) > 0.3 else path_frames([p0, p2])
        r = 0.014 if level == 0 else 0.015
        k_ = 3
        rings = [place(p, u, v, poly(k_, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p2), fr2, (r, r * 0.8))]
        claw = p2 + d * 0.024 - UP * 0.014
        if level == 1:
            skin(m, rings, lambda c, i, j: LEGS, start="flat", end=claw)
            continue
        skin(m, rings, lambda c, i, j: LEGS, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: TALONS, end=claw)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, -0.052)


# The library owl's rig (library/creatures/great_horned_owl.json): no neck
# bone, the head turning on the top of the body. Bone, parent, joint, blend.
BONES = [
    ("body", None, (0.0, 0.300, 0.000), 0.0),
    ("head", "body", (0.0, 0.440, -0.065), 0.05),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.05),
    ("wing_r", "body", tuple(SHOULDER), 0.04),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.05),
    ("tail", "body", (0.0, 0.205, 0.100), 0.04),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("leg_r", "body", tuple(HIP), 0.03),
]

# How flight.rs steers the wings while they shrink into the shoulders as the
# folded twins grow (pitch, yaw, up for the right wing, as the eagle's).
FOLD_INNER = dict(back=27.0, lean=33.4, turn=0.0)
FOLD_HAND = dict(back=90.0, lean=36.4, turn=1.9)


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


def fold_angles():
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0])), tilt(np.array([0.0, 0.0, 1.0]))], 1)  # span, normal, chord
    R0 = np.stack(fold_frame(**FOLD_INNER), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**FOLD_HAND), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    m = Model()
    marks = [("body", "body", body, ()), ("head", "head", head, ()), ("beak", "head", beak, ()),
             ("tufts", "head", tufts, ()), ("tail", "tail", tail, ()),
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
    if head_turn and not rest:
        J = np.array(BONES[1][2])
        sel = np.array(TAGS) == "head"
        V[sel] = J + (V[sel] - J) @ euler_yxz(0.0, math.radians(head_turn), 0.0).T
    if wings == "folded":
        # as the game draws it perched: the spread wings gone into the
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


def pose_wings(V, how):
    """The wings taken out ('none'), as the game draws a perched bird under
    its folded twins, or the whole bird posed in a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":  # the body tipped by FLY_TIP, the head turned back up, the legs tucked
        R = euler_yxz(-FLY_TIP, 0.0, 0.0)
        for nm in ("leg_l", "leg_r"):
            sel = tags == nm
            V[sel] = J[nm] + (V[sel] - J[nm]) @ euler_yxz(-1.4, 0.0, 0.0).T
        head = tags == "head"
        V[head] = J["head"] + (V[head] - J["head"]) @ euler_yxz(FLY_TIP * FLY_HEAD, 0.0, 0.0).T
        return J["body"] + (V - J["body"]) @ R.T
    for sd, nm in ((-1, "l"), (1, "r")):
        sel = (tags == f"wing_{nm}+wing_{nm}_tip") | (tags == f"wing_{nm}_tip")
        V[sel] = SHOULDER * np.array([sd, 1.0, 1.0])
    return V


WING_FOLD = fold_angles()


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        FV, FT, FC, _ = build_folded(lv)
        print(f"   folded: {len(FT)} tris")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a)
