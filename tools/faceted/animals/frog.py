"""Green frog, traced from refs/frog_sheet.jpeg (the user's four-view sheet: front
top-left, side top-right, top bottom-left, 3/4 bottom-right).

No module was a frog: the skeleton is the rabbit's (rabbit.py, the hopper
template, one bone a leg and no neck bone), with the legs rebuilt as tubes
along paths. A squat body pitched up at the front under a broad flat head,
gold eyes on bulges, a tympanum disc behind each eye, a pale dorsolateral
ridge, dark blotches painted by position, a cream throat and belly, splayed
fore toes and webbed hind feet (cheap fans: one outline closed as a thin
lens). The hind legs fold Z-shaped at rest, thigh forward to the knee, shin
back to the ankle, foot forward on the ground, all on the one leg bone, so
the hop turns the whole folded leg about the hip.

Traced at 0.15 m from the nose to the back of the folded hind legs: the
voxel frog is 0.166 m long, 0.084 m high and 0.13 m across the legs, and the
sheet's frog sits taller (0.65 high per length against the voxel one's
0.51), so this splits it: 10% shorter, 16% taller, about as wide.

Forms (bullfrog, toad, desert_toad, fae_toad, poison_frog) build through
`_form.swapped` with this module's colour names and tables.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "frog"
TITLE = "Green frog"
GAME_CREATURE = "frog"
HEAD_FOCUS = (0.0, 0.078, -0.045)  # after SCALE
SCALE = 1.0
ORGANIC = 1.0
# side panel: 5,500 px a metre (nose 1457 to the back of the hind legs 2282 on
# the sheet is 0.15 m); the front panel is at the same scale. The top panel is
# drawn smaller, 4,530 px a metre (its eyes and head width agree with the
# front panel's at that scale), so it gives widths only.
REFS = {
    "side": dict(image="refs/frog_sheet.jpeg", crop=(1440, 140, 2310, 715), nose_px=17, rump_px=842,
                 ground_px=558, nose_z=-0.07, length=0.15, bg="sat"),
    "top": dict(image="refs/frog_sheet.jpeg", crop=(300, 780, 1060, 1420), nose_px=32, rump_px=712,
                mid_px=280, nose_z=-0.07, length=0.15, bg="sat"),  # 314 on the mask, less the 0.5 degree tilt (34 px)
}


COAT = rgb(110, 142, 60)        # the back
COAT_LIGHT = rgb(150, 164, 74)  # the yellow-green sides
COAT_DARK = rgb(88, 116, 50)    # along the spine
BLOTCH = rgb(62, 66, 34)        # dark blotches and leg bands
RIDGE = rgb(206, 192, 116)      # the pale dorsolateral ridge
BELLY = rgb(226, 214, 178)
THROAT = rgb(234, 224, 190)
LIP = rgb(226, 208, 150)        # the pale upper lip
LEG = rgb(134, 154, 66)
TOE = rgb(162, 158, 96)
TYMP = rgb(150, 116, 64)        # the tympanum's brown centre
TYMP_RIM = rgb(200, 176, 108)
IRIS = rgb(210, 152, 40)        # gold
PUPIL = rgb(16, 12, 10)
LID = rgb(54, 60, 30)           # the dark edge round the eye
ACCENTS = [IRIS, PUPIL, LID, TYMP]

RIDGE_ON = 1.0     # 0: no dorsolateral ridge (the bullfrog and toads)
TYMP_R = 0.0056    # tympanum radius
BULGE = 1.0        # eye bulge size
WARTS = []         # (x, z, r) raised warts on the back (the toads)
WART = None        # their colour (None: BLOTCH)


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side view columns, widths from the top and front panels
    (-0.034, 0.083, 0.036, 0.029, 0.60),  # inside the head
    (-0.022, 0.089, 0.028, 0.032, 0.62),
    (-0.008, 0.089, 0.019, 0.035, 0.64),
    (0.006, 0.086, 0.016, 0.036, 0.66),
    (0.020, 0.082, 0.014, 0.037, 0.66),
    (0.034, 0.075, 0.015, 0.035, 0.64),
    (0.047, 0.066, 0.018, 0.031, 0.62),
    (0.058, 0.057, 0.022, 0.025, 0.60),
    (0.067, 0.051, 0.028, 0.018, 0.60),
    (0.073, 0.047, 0.034, 0.010, 0.60),
]
BODY_END = (0.0, 0.041, 0.077)

# Blotches on the back and flanks: (x, y, z, radius), painted on the faces whose
# centre falls within. Placed after the side and top panels, not mirrored.
BLOTCHES = [
    (0.012, 0.082, -0.004, 0.006), (-0.010, 0.083, 0.010, 0.006), (0.004, 0.078, 0.030, 0.007),
    (-0.016, 0.072, 0.040, 0.006), (0.018, 0.070, 0.048, 0.006), (-0.006, 0.062, 0.060, 0.006),
    (0.030, 0.066, 0.012, 0.006), (-0.031, 0.064, 0.020, 0.006), (0.032, 0.056, 0.032, 0.007),
    (-0.030, 0.052, 0.040, 0.006), (0.034, 0.044, 0.012, 0.006), (-0.033, 0.042, 0.002, 0.005),
    (0.026, 0.074, -0.016, 0.005), (-0.024, 0.076, -0.012, 0.005),
]


def body_at(z):
    zs = [r[0] for r in BODY]
    return [float(np.interp(z, zs, [r[k] for r in BODY])) for k in (1, 2, 3)]


def blotch(c, scale=1.0):
    for x, y, z, r in BLOTCHES:
        if (c[0] - x) ** 2 + (c[1] - y) ** 2 + (c[2] - z) ** 2 < (r * scale) ** 2:
            return True
    return False


def section(top, bot, w, keel, level):
    d = top - bot
    rg = 0.012 * d * RIDGE_ON
    if level == 0:
        return [(0, top), (0.40 * w, top - 0.02 * d), (0.66 * w, top - 0.06 * d + rg), (0.88 * w, top - 0.20 * d),
                (w, top - 0.45 * d), (0.93 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.66 * w, top - 0.06 * d), (w, top - 0.45 * d), (keel * w, top - 0.92 * d), (0, bot)]


def body_colour(c, *_):
    top, bot, w = body_at(c[2])
    h = (c[1] - bot) / max(top - bot, 1e-6)
    f = abs(c[0]) / max(w, 1e-6)
    col = mix(BELLY, COAT_LIGHT, smooth(0.30, 0.42, h))
    col = mix(col, COAT, smooth(0.62, 0.80, h))
    col = mix(col, COAT_DARK, 0.6 * smooth(0.40, 0.15, f) * smooth(0.85, 0.95, h))
    if c[2] < -0.024:  # the chest under the throat
        col = mix(col, THROAT, smooth(0.55, 0.35, h))
    if h > 0.35 and blotch(c):
        return BLOTCH
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 2, 4, 6, 8, 9)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.064, -0.040), end=BODY_END, jitter=0.0006 if level == 0 else 0.0004,
         organic=ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 0.064, -0.016])
HEAD_NOSE = np.array([0.0, 0.0765, -0.0705])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, cheek, lip, jaw, chin: a broad flat head."""
    pts = [(0, a), (0.62 * w, 0.94 * a), (brow * w, 0.62 * a), (w, 0.10 * a), (0.97 * w, -0.20 * b),
           (jaw * w, -0.62 * b), (0.40 * w, -0.97 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw
    (-0.15, (0.030, 0.024, 0.026, 0.92, 0.92)),  # into the body
    (0.00, (0.033, 0.0255, 0.029, 0.94, 0.94)),
    (0.20, (0.0335, 0.0245, 0.031, 0.94, 0.94)),  # the jaw's corner, under the tympanum
    (0.40, (0.0295, 0.0210, 0.027, 0.94, 0.92)),  # the eyes
    (0.58, (0.0235, 0.0177, 0.0195, 0.93, 0.90)),
    (0.74, (0.0185, 0.0147, 0.0130, 0.92, 0.88)),
    (0.88, (0.0120, 0.0095, 0.0075, 0.90, 0.86)),
    (0.97, (0.0065, 0.0050, 0.0040, 0.90, 0.86)),
]


EYE_S = 0.38
EYE_UP = 0.0160        # the eye's centre above the head axis there (views.py)
EYE_X = 0.0215


def head_colour(c, i, j):
    s = float((c - HEAD_BACK) @ (HEAD_NOSE - HEAD_BACK) / np.sum((HEAD_NOSE - HEAD_BACK) ** 2))
    ay = head_at(s)[1]
    rel = c[1] - ay
    if rel < -0.0015:
        return THROAT
    if rel < 0.0035 and abs(c[0]) > 0.004:
        return LIP
    w = HEAD[min(range(len(HEAD)), key=lambda k: abs(HEAD[k][0] - s))][1][0]
    f = abs(c[0]) / max(w, 1e-6)
    col = mix(COAT, COAT_LIGHT, smooth(0.55, 0.85, f))
    if s < 0.25 and blotch(c):
        return BLOTCH
    return col


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3, 5, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.22), end=head_at(1.0), jitter=0.0004 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    for side in (-1, 1):
        eye(m, level, side, HV, HT)
        tympanum(m, level, side, HV, HT)


def ring_about(c, o, r, n, phase=0.0, squash=1.0):
    a = unit(np.cross(o, UP if abs(o @ UP) < 0.9 else X))
    b = np.cross(o, a)
    if b @ UP < 0:
        b = -b
    return np.array([c + a * r * math.cos(2 * math.pi * q / n + phase) + b * r * squash * math.sin(2 * math.pi * q / n + phase)
                     for q in range(n)])


def eye(m, level, side, HV, HT):
    """A coat bulge on the head's top corner holding a gold dome with a
    black slot of a pupil. Seated by a ray straight in from the side, then
    turned out, up and a little forward, as the front panel shows them."""
    e = head_at(EYE_S) + np.array([EYE_X * side, EYE_UP, 0.0])
    hit, n = surface_hit(HV, HT, np.array([0.2 * side, e[1] - 0.004, e[2]]), np.array([-side, 0.0, 0.0]))
    if hit is None:
        hit = e
    o = unit(np.array([0.85 * side, 0.28, -0.34]))
    c = np.array([e[0], e[1], e[2]])
    # sink the bulge's root into the head, below the surface hit
    k = BULGE
    nb = 7 if level == 0 else 5
    cb = c + UP * 0.0022 * k  # the bulge rides a little above the eye, a brow over it
    base = ring_about(cb - o * 0.0080 * k, o, 0.0070 * k, nb)
    mid = ring_about(cb - o * 0.0010 * k, o, 0.0100 * k, nb, 0.3)
    rim = ring_about(cb + o * 0.0040 * k, o, 0.0088 * k, nb, 0.6)
    skin(m, [base, mid, rim], lambda cc, i, j: LID if i >= 2 else mix(COAT, COAT_LIGHT, 0.4 * i), start="flat",
         end="flat")
    # the eyeball: gold, its pupil a horizontal slot
    ne = 8 if level == 0 else 6
    r0 = ring_about(c + o * 0.0005 * k, o, 0.0076 * k, ne)
    r1 = ring_about(c + o * 0.0064 * k, o, 0.0064 * k, ne, 0.2)
    rings = [r0, r1]
    if level == 0:
        rings.append(ring_about(c + o * 0.0088 * k, o, 0.0036 * k, ne, 0.2, squash=0.55))

    def col(cc, i, j):
        return PUPIL if i >= len(rings) - 1 else IRIS
    skin(m, rings, col, start="flat", end=c + o * 0.0095 * k)
    return hit


def tympanum(m, level, side, HV, HT):
    """A brown disc with a pale rim behind the eye, a few tenths of a mm proud."""
    p = head_at(0.10)
    q = np.array([0.2 * side, 0.0724, -0.0213])
    hit, n = surface_hit(HV, HT, q, np.array([-side, 0.0, 0.0]))
    if hit is None:
        return
    r = TYMP_R
    nt = 7 if level == 0 else 5
    outer = ring_about(hit + n * 0.0003, n, r, nt)
    if level == 0:
        inner = ring_about(hit + n * 0.0009, n, r * 0.62, nt, 0.4)
        skin(m, [outer, inner], lambda c, i, j: TYMP if i >= 1 else TYMP_RIM, start=hit - n * 0.002,
             end=hit + n * 0.0012)
    else:
        skin(m, [outer], lambda *_: TYMP, start=hit - n * 0.002, end=hit + n * 0.0011)
    del p


# ------------------------------------------------------------------ legs


def tube(m, pts, radii, sides, colour, start, end, seed, organic=0.8, squash=1.0, level=0):
    path = [np.asarray(p, float) for p in pts]
    fr = path_frames(path, flip_up=False)
    rings = []
    for p, (t, u, v), r in zip(path, fr, radii):
        rings.append(place(p, u, v, poly(sides, r, r * squash, math.pi / 2)))
    skin(m, rings, colour, start=start, end=end, seed=seed, organic=organic * ORGANIC if len(rings) >= 4 else 0.0)
    return path


def fan(m, base, tips, notch, thick, colour):
    """A flat foot on the ground: its outline (heel corners, toe tips, the web
    or the gaps between toes) closed as a thin lens: one ring, two points."""
    ring = [base[0]]
    for k, t in enumerate(tips):
        ring.append(t)
        if k + 1 < len(tips):
            ring.append(notch[k])
    ring.append(base[1])
    ring = np.array(ring)
    c = ring.mean(0)
    skin(m, [ring], colour, start=c - np.array([0, thick * 0.5, 0]), end=c + np.array([0, thick, 0]))


LEG_BANDS = True  # dark bands across the thigh and shin
FORE_MIX = 0.3    # how much of the side colour the fore legs take (0: LEG alone)


def leg_col(bands):
    def col(c, i, j):
        if LEG_BANDS and any(abs(i - b) < 0.6 for b in bands):
            return BLOTCH
        return mix(LEG, BELLY, 0.0)
    return col


# Fore leg: x, y, z and radius along the arm, shoulder inside the body to the wrist
FORE = [
    ((0.022, 0.048, -0.018), 0.0070),
    ((0.032, 0.038, -0.007), 0.0076),
    ((0.040, 0.026, 0.002), 0.0068),   # elbow, behind the wrist
    ((0.037, 0.014, -0.009), 0.0060),
    ((0.034, 0.005, -0.018), 0.0048),  # wrist
]
HAND = (0.034, 0.0012, -0.024)
FINGERS = [(-0.95, 0.020), (-0.38, 0.029), (0.16, 0.031), (0.72, 0.022)]  # angle from straight ahead (+ outward), length


def fore_leg(m, level, side, rest=False):
    rows = FORE if level == 0 else [FORE[i] for i in (0, 2, 4)]
    pts = [np.array([x * side, y, z]) for (x, y, z), _ in rows]
    rad = [r for _, r in rows]
    sides = 6 if level == 0 else 5
    tube(m, pts, rad, sides, lambda c, i, j: mix(LEG, COAT_LIGHT, FORE_MIX) if not (LEG_BANDS and i == 1) else BLOTCH,
         start=pts[0] + np.array([0, 0.004, -0.002]), end=pts[-1] + np.array([0, -0.004, -0.003]), seed=3 + side,
         level=level)
    hx, hy, hz = HAND
    base_c = np.array([hx * side, hy, hz])
    base = [base_c + np.array([-0.0035 * side, 0, 0.003]), base_c + np.array([0.0035 * side, 0, 0.003])]
    fingers = FINGERS if level == 0 else [FINGERS[i] for i in (0, 1, 3)]
    tips = [base_c + np.array([math.sin(a) * side * L, 0.0, -math.cos(a) * L]) for a, L in fingers]
    tips = sorted(tips, key=lambda p: p[0] * side)  # inner first, as the heel corner before them
    notch = [base_c + (tips[k] + tips[k + 1] - 2 * base_c) * 0.16 for k in range(len(tips) - 1)]
    fan(m, base, tips, notch, 0.0018, lambda *_: TOE)


# Hind leg, folded in a Z: the thigh forward and out from the hip to the knee,
# the shin back under it to the ankle, the foot forward along the ground.
THIGH = [
    ((0.018, 0.040, 0.066), 0.0105),  # inside the rump
    ((0.034, 0.035, 0.062), 0.0120),
    ((0.045, 0.032, 0.048), 0.0115),
    ((0.051, 0.029, 0.034), 0.0094),
    ((0.054, 0.027, 0.025), 0.0072),  # knee
]
SHIN = [
    ((0.053, 0.022, 0.024), 0.0062),  # knee, inside the thigh's end
    ((0.058, 0.018, 0.040), 0.0074),
    ((0.060, 0.014, 0.058), 0.0068),
    ((0.058, 0.011, 0.073), 0.0052),  # ankle
]
FOOT = [
    ((0.057, 0.0085, 0.072), 0.0040),  # heel, inside the ankle
    ((0.059, 0.0045, 0.058), 0.0034),
    ((0.060, 0.0035, 0.046), 0.0030),
]
TOES = [(-0.55, 0.024), (-0.28, 0.033), (0.0, 0.040), (0.26, 0.032), (0.50, 0.023)]


def hind_leg(m, level, side, rest=False):
    sides = 6 if level == 0 else 5
    s3 = np.array([side, 1.0, 1.0])
    rows = THIGH if level == 0 else [THIGH[i] for i in (0, 2, 4)]
    pts = [np.array(p) * s3 for p, _ in rows]
    tube(m, pts, [r for _, r in rows], sides, leg_col([2] if level == 0 else [1]),
         start=np.array([0.024 * side, 0.036, 0.079]), end=pts[-1] + np.array([0.0005 * side, 0, -0.005]),
         seed=5 + side, level=level)
    rows = SHIN if level == 0 else [SHIN[i] for i in (0, 1, 3)]
    pts = [np.array(p) * s3 for p, _ in rows]
    tube(m, pts, [r for _, r in rows], sides, leg_col([1] if level == 0 else [1]), start="flat",
         end=pts[-1] + np.array([0, 0, 0.005]), seed=7 + side, level=level)
    rows = FOOT
    pts = [np.array(p) * s3 for p, _ in rows]
    tube(m, pts, [r for _, r in rows], 5 if level == 0 else 4, lambda *_: mix(TOE, LEG, 0.5), start="flat",
         end=pts[-1] + np.array([0, -0.001, -0.004]), seed=9 + side, squash=0.7, level=level)
    base_c = np.array([0.060 * side, 0.0012, 0.046])
    base = [base_c + np.array([-0.004 * side, 0, 0.002]), base_c + np.array([0.004 * side, 0, 0.002])]
    toes = TOES if level == 0 else [TOES[i] for i in (0, 2, 4)]
    tips = [base_c + np.array([math.sin(a) * side * L, 0.0, -math.cos(a) * L]) for a, L in toes]
    tips = sorted(tips, key=lambda p: p[0] * side)
    # webbed: the notches between the toes come most of the way out
    notch = [base_c + (tips[k] + tips[k + 1] - 2 * base_c) * 0.34 for k in range(len(tips) - 1)]
    fan(m, base, tips, notch, 0.0018, lambda c, *_: TOE)


# ------------------------------------------------------------------ the dorsolateral ridge


RIDGE_Z = [-0.024, -0.012, 0.002, 0.018, 0.034, 0.048, 0.058]
RIDGE_F = 0.60   # out from the spine, as a share of the body's half-width


def ridge(m, level, V, T):
    """A pale raised fold each side of the back, behind the eye to the hip:
    a thin three-sided strip cast down onto the body and half sunk into it."""
    zs = RIDGE_Z if level == 0 else RIDGE_Z[::2]
    for side in (-1, 1):
        pts, ns = [], []
        for z in zs:
            w = body_at(z)[2]
            hit, n = surface_hit(V, T, np.array([RIDGE_F * w * side, 0.2, z]), np.array([0.0, -1.0, 0.0]))
            if hit is not None:
                pts.append(hit)
                ns.append(n)
        rings = []
        for i, (p, n) in enumerate(zip(pts, ns)):
            t = unit(pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)])
            a = unit(np.cross(n, t))
            h = 0.0016 * (1.0 if 0 < i < len(pts) - 1 else 0.6)
            rings.append(np.array([p - n * 0.0006 + a * 0.0019, p + n * h, p - n * 0.0006 - a * 0.0019]))
        skin(m, rings, lambda *_: RIDGE, start=pts[0] - (pts[1] - pts[0]) * 0.3, end=pts[-1] + (pts[-1] - pts[-2]) * 0.3)


# ------------------------------------------------------------------ warts (the toads)


def warts(m, level, V, T):
    for x, z, r in WARTS:
        hit, n = surface_hit(V, T, np.array([x, 0.2, z]), np.array([0.0, -1.0, 0.0]))
        if hit is None:
            continue
        o = unit(n * 0.7 + UP * 0.3)
        ring = ring_about(hit + o * 0.0004, o, r, 5 if level == 0 else 4, 0.3)
        skin(m, [ring], lambda *_: WART if WART is not None else BLOTCH, start=hit - o * 0.002,
             end=hit + o * r * 0.75)


# ------------------------------------------------------------------ rig


def turn_head(V, a, b, deg):
    """Turn the head (and its eyes) about the head joint."""
    if not deg:
        return V
    pivot = np.array(BONES[1][2])
    out = V.copy()
    t = math.radians(deg)
    ca, sa = math.cos(t), math.sin(t)
    d = V[a:b] - pivot
    out[a:b] = pivot + np.column_stack([d[:, 0] * ca + d[:, 2] * sa, d[:, 1], -d[:, 0] * sa + d[:, 2] * ca])
    return out


# A frog doesn't graze; a hopper feeding tips its head alone (1.1 rad), which
# buried the snout in the chest. A small nod, as at an insect on the ground.
FEED = {"feed_head": 0.25, "feed_crouch": 0.0}

RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/frog.json "rig", plan "hopper"): body,
# head, one bone a leg. Joints in metres at the traced size (build() applies
# SCALE); blends in game metres (a form multiplies them by its SCALE over this).
BONES = [
    ("body", None, (0.0, 0.045, 0.020), 0.0),
    ("head", "body", (0.0, 0.062, -0.020), 0.014),
    ("leg_fl", "body", (-0.024, 0.046, -0.014), 0.008),
    ("leg_fr", "body", (0.024, 0.046, -0.014), 0.008),
    ("leg_hl", "body", (-0.024, 0.036, 0.064), 0.010),
    ("leg_hr", "body", (0.024, 0.036, 0.064), 0.010),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("head", "head", head, ()),
             ("fore_l", "leg_fl", fore_leg, (-1, rest)), ("fore_r", "leg_fr", fore_leg, (1, rest)),
             ("hind_l", "leg_hl", hind_leg, (-1, rest)), ("hind_r", "leg_hr", hind_leg, (1, rest))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    if RIDGE_ON:
        a = m.nv
        m.tag = "body"
        BV = np.vstack([m.V[0], m.V[1]])
        BT = np.vstack([m.T[0], m.T[1]])
        ridge(m, level, BV, BT)
        RANGES["ridge"] = (a, m.nv)
    if WARTS:
        a = m.nv
        BV, BT = m.V[0], m.T[0]
        m.tag = "body"
        warts(m, level, BV, BT)
        RANGES["warts"] = (a, m.nv)
    V, T, C = m.arrays()
    V = turn_head(V, RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
