"""Anna's hummingbird, a male, traced from refs/annas_hummingbird_sheet.jpg
(the user's four-view sheet of one perched on a twig: front, side, top and 3/4; no
flying views).

From the sparrow (sparrow.py, the small perching bird with folded twins): the
body as upright sections, the round standing twin and the sleek flight body,
the folded wing shell cast onto the flank, the neck skin tagged `head` under a
low head joint, the FLOOR lift. The rig is the library entry's own: body,
head, two-bone wings, tail, two one-bone legs, no neck bone; movement `hum`, so
anim/flight.rs poses it with `upright` set: hovering, the body hangs tipped up
by 0.75 rad less FLY_TIP (about 13 degrees past its perched slope) and the
head turns down by 0.3 of that against the body, so the bill stays about
level at a flower.

- The sheet has no flight view. A hummingbird's wing is all hand: a short arm
  inside the shoulder feathers, a wrist close to the body and a long narrow
  blade with a straight leading edge, no slotted primaries. Built at 0.065 m
  from the midline traced, a little over a real Anna's (SPAN_K).
- Rose-magenta crown and gorget, the gorget flaring back under the ear, a
  white breast, green-bronze flanks, green back and coverts, brown-grey
  primaries, a dark tail. The library entry's gorget flashes (a fourth colour
  value below zero, iridescence); export.py writes only glows above zero, so
  the mesh's gorget is plain rose.
- The forms rufous, black-chinned and Costa's are recolours over this module
  (rufous_hummingbird.py and the rest), through the colour names and
  `gorget_shape`.

Traced at 0.100 m bill tip to tail tip (a real Anna's); the side panel's twig
is cut from the mask (refs/annas_hummingbird_side_mask.png), and the top
mask is the top panel's clean upper half mirrored about the midline. The
voxel hummingbird is 0.117 m long; SCALE 1.09 is halfway.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "annas_hummingbird"
TITLE = "Anna's hummingbird"
GAME_CREATURE = "annas_hummingbird"
SCALE = 1.09
ORGANIC = 1.0
FLY_TIP = 0.52  # the perched body's own slope (0.40) and 0.12 more
FLY_HEAD = 0.1  # the head turns back up by this share of FLY_TIP in flight (2026-12-17)
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
SPAN_K = 1.10
CHORD_K = 1.15
# flight.rs stands a perched bird on its rig's `floor`, the voxel model's
# lowest voxel: 13 voxels of 3 mm up the hummingbird's grid. Built feet on
# y = 0 and lifted by that, divided by SCALE since the lift comes before it.
# A form's voxels and SCALE both carry its entry's scale, so FLOOR is the same.
FLOOR = 13 * 0.003 / SCALE
HEAD_FOCUS = tuple(np.array([0.0, 0.046 + FLOOR, -0.016]) * SCALE)
REFS = {
    "side": dict(image="refs/annas_hummingbird_sheet.jpg", crop=(1380, 120, 2300, 740),
                 mask="refs/annas_hummingbird_side_mask.png",
                 nose_px=18, rump_px=905, ground_px=528, nose_z=-0.0509, length=0.100,
                 build=dict(wings="folded", grounded=True)),
    "top": dict(image="refs/annas_hummingbird_sheet.jpg", crop=(190, 860, 1190, 1360),
                mask="refs/annas_hummingbird_top_mask.png",
                nose_px=10, rump_px=976, mid_px=236, nose_z=-0.0509, length=0.100,
                build=dict(wings="folded", grounded=True, lift=0.93)),
}

CROWN = rgb(172, 48, 112)        # rose-magenta, the crown and the gorget's upper part
GORGET = rgb(186, 46, 80)        # the gorget, redder
FLARE = rgb(214, 104, 176)       # its pink sheen at the flare
CHEEK = rgb(138, 122, 104)       # the grey-brown face behind the eye
BREAST = rgb(222, 220, 212)
BELLY = rgb(178, 170, 158)
FLANK = rgb(128, 146, 72)        # green-bronze flanks
BACK = rgb(78, 136, 96)          # the green back
BACK_LIGHT = rgb(120, 168, 90)
COVERT = rgb(140, 176, 80)       # the bright green coverts
PRIMARY = rgb(92, 76, 70)        # brown-grey flight feathers
PRIMARY_DARK = rgb(64, 52, 50)
UNDERWING = rgb(112, 100, 94)
TAIL_COL = rgb(48, 44, 48)
BILL = rgb(34, 32, 34)
LEGS = rgb(66, 56, 52)
EYE = rgb(10, 9, 10)
WHITE = rgb(236, 234, 228)       # the spot behind the eye
ACCENTS = [EYE, BILL]
DARK_CHIN = None                 # the black-chinned form's chin
GORGET_KIND = "anna"             # "anna" (crown and gorget), "costa" (long flares, violet crown), "throat" (gorget only)


def tone(c, seed, amount):
    return amount * (hash3(c * seed) * 0.5 + 0.5)


# ---------------------------------------------------------------- body
# Upright sections: z, top, bottom, half-width; the round standing body (the
# folded twin). Tops from the side view's back line, bottoms from the belly,
# widths under the top view's 0.0145 m (the folded wings add the rest). The
# front sections stay low on top: the neck skin makes the throat and nape.
BODY = [
    (-0.0215, 0.0355, 0.0270, 0.0045),
    (-0.0195, 0.0390, 0.0205, 0.0085),
    (-0.0160, 0.0415, 0.0160, 0.0108),
    (-0.0115, 0.0425, 0.0120, 0.0120),
    (-0.0060, 0.0425, 0.0085, 0.0125),
    (0.0000, 0.0415, 0.0062, 0.0125),
    (0.0060, 0.0390, 0.0052, 0.0118),
    (0.0120, 0.0350, 0.0055, 0.0105),
    (0.0180, 0.0305, 0.0068, 0.0088),
    (0.0240, 0.0250, 0.0090, 0.0066),
    (0.0290, 0.0200, 0.0110, 0.0042),
]
BODY_START = (0.0, 0.0305, -0.0225)
BODY_END = (0.0, 0.0150, 0.0320)
FAR_BODY = (0, 2, 4, 6, 8, 10)
SLEEK = (0.84, 0.86)


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.58 * w, top - 0.05 * d), (0.94 * w, top - 0.26 * d), (w, top - 0.50 * d),
           (0.90 * w, top - 0.76 * d), (0.52 * w, top - 0.96 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_width(z):
    return float(np.interp(z, [r[0] for r in BODY], [r[3] for r in BODY]))


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


def gorget_low(z):
    """The gorget's lower edge on the throat and breast."""
    return float(np.interp(z, [-0.026, -0.020, -0.012, -0.004, 0.0], [0.040, 0.0335, 0.0340, 0.0360, 0.0400]))


def gorget_top(z):
    """Its upper edge on the face: under the eye from the bill back to the flare."""
    if GORGET_KIND == "costa":  # the flares run further back and down the neck's side
        return float(np.interp(z, [-0.026, -0.016, -0.008, 0.003], [0.0478, 0.0455, 0.0435, 0.0420]))
    return float(np.interp(z, [-0.026, -0.016, -0.008, -0.003], [0.0478, 0.0455, 0.0430, 0.0395]))


def gorget_back(y):
    """How far back the gorget reaches at height y: the flare."""
    if GORGET_KIND == "costa":
        return float(np.interp(y, [0.030, 0.036, 0.042, 0.046], [-0.010, 0.004, 0.004, -0.004]))
    return float(np.interp(y, [0.033, 0.0365, 0.040, 0.044], [-0.012, -0.0035, -0.004, -0.010]))


def throat_colour(c):
    """The gorget's colour at c, or None outside it."""
    z, y, x = c[2], c[1], abs(c[0])
    if z > gorget_back(y) or y < gorget_low(z) or y > gorget_top(z):
        return None
    if DARK_CHIN is not None and y > gorget_low(z) + 0.0035:  # the black chin over a thin violet band
        return mix(DARK_CHIN, GORGET, 0.12 * (hash3(c * 41.0) * 0.5 + 0.5))
    if z > -0.009 and x > 0.004:  # the flare's sheen
        return mix(FLARE, GORGET, tone(c, 41.0, 0.5))
    return mix(GORGET, CROWN, tone(c, 41.0, 0.6))


def body_colour(c, i, j):
    z, y, x = c[2], c[1], abs(c[0])
    g = throat_colour(c)
    if g is not None:
        return g
    rel = x / max(body_width(z), 1e-4)
    top = spine_at(z)[1]
    if y > top + 0.003 and rel < 0.8:  # the green back
        return mix(BACK, BACK_LIGHT, tone(c, 23.0, 0.5))
    front = -0.010 + (0.036 - y) * 0.55  # the white breast's back edge, running back as it drops
    if z < front and y > 0.021:
        return mix(BREAST, BELLY, tone(c, 37.0, 0.35))
    if y < 0.021 or (rel < 0.5 and y < 0.026):  # the grey-buff belly, flecked green
        return mix(BELLY, FLANK, tone(c, 17.0, 0.45))
    return mix(FLANK, BACK_LIGHT, tone(c, 31.0, 0.55))


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, seed=1, organic=ORGANIC)


# ---------------------------------------------------------------- neck
# Horizontal slices from inside the chest up into the head: y, the slice's
# middle z, front (throat) and back (nape) off it, half-width. The gorget
# lies on its front.
NECK = [  # y, middle z, front, back, half-width
    (0.0300, -0.0100, 0.0090, 0.0090, 0.0090),
    (0.0370, -0.0100, 0.0112, 0.0102, 0.0122),  # the gorget flares out past the head
    (0.0430, -0.0100, 0.0110, 0.0105, 0.0118),
    (0.0480, -0.0110, 0.0090, 0.0090, 0.0090),
]
FAR_NECK = (0, 2, 3)


def neck_half(front, back, w, level=0):
    pts = [(0, front), (0.72 * w, 0.66 * front), (w, 0.0), (0.72 * w, -0.66 * back), (0, -back)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    g = throat_colour(c)
    if g is not None:
        return g
    if c[2] < -0.012:
        return mix(BREAST, CHEEK, 0.3)
    return mix(BACK, CHEEK, 0.3 + tone(c, 27.0, 0.3))


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    rings = [place(np.array([0.0, y, z]), X, np.array([0.0, 0.0, -1.0]), full_ring(neck_half(f, b, w, level))) for y, z, f, b, w in rows]
    skin(m, rings, neck_colour, start="flat", end="flat", seed=6, organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.0460, -0.0010])
HEAD_NOSE = np.array([0.0, 0.0497, -0.0260])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (0.62 * w, 0.95 * a), (brow * w, 0.50 * a), (w, -0.15 * b), (0.88 * w, -0.55 * b),
           (0.50 * w, -0.90 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow
    (0.10, (0.0095, 0.0085, 0.0095, 0.84)),
    (0.34, (0.0105, 0.0098, 0.0098, 0.82)),
    (0.58, (0.0100, 0.0088, 0.0088, 0.84)),
    (0.80, (0.0078, 0.0062, 0.0068, 0.88)),
    (1.00, (0.0036, 0.0030, 0.0030, 0.96)),
]
FAR_HEAD = (0, 1, 3, 4)
EYE_S = 0.57
EYE_UP = 0.0008
EYE_R = 0.0022
EYE_AHEAD = 0.35


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    g = throat_colour(c)
    if g is not None:
        return g
    ax = head_at(s)[1]
    if GORGET_KIND != "throat" and c[1] > ax + 0.0045 and s > 0.30:  # the crown
        return mix(CROWN, GORGET, tone(c, 29.0, 0.35))
    if c[1] > ax + 0.0045 or s < 0.15:  # the nape, green
        return mix(BACK, BACK_LIGHT, tone(c, 29.0, 0.4))
    if 0.22 < s < 0.42 and ax + 0.0005 < c[1] < ax + 0.004 and abs(c[0]) > 0.006:  # the white spot behind the eye
        return WHITE
    return mix(CHEEK, BACK, tone(c, 29.0, 0.35))


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.10), end=head_at(1.0) + fr[-1][0] * 0.0008,
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: big and black, a little forward
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.40 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        ray = unit(u * side + t * EYE_AHEAD)
        c, n = surface_hit(HV, HT, c0 + ray * 0.05, -ray)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid) * EYE_R, math.sin(2 * math.pi * q / n_lid) * EYE_R * 0.95)
                for q in range(n_lid)]
        _, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.00012, sink=0.0001, depth=0.0006)
        skin(m, [lid], lambda *_: EYE, end=lid.mean(0) + o * 0.0008)
    return t, u, v


# The bill: long, straight and fine, black.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.0245, 0.0497, 0.0016, 0.0019),
    (-0.0330, 0.0496, 0.0010, 0.0012),
    (-0.0430, 0.0495, 0.0007, 0.0008),
]
BILL_TIP = np.array([0.0, 0.0493, -0.0509])


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring([(0, d), (w, 0.0), (0, -d)])) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    skin(m, rings, lambda *_: BILL, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Long and dark under the wing tips, sloping down from the rump.
TAIL = [  # z, y, half-width, half-thickness
    (0.0220, 0.0125, 0.0040, 0.0022),
    (0.0320, 0.0068, 0.0055, 0.0012),
    (0.0410, 0.0012, 0.0064, 0.0008),
]
TAIL_NOTCH = 0.0015  # the outer feathers reach past the middle ones


def tail_half(w, h, level=0):
    pts = [(0, h), (0.6 * w, 0.7 * h), (w, 0.0), (0.6 * w, -0.7 * h), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail_colour(c, *_):
    if c[2] < 0.026 and c[1] < 0.010:
        return mix(BELLY, TAIL_COL, 0.5)
    return mix(TAIL_COL, BACK, tone(c, 29.0, 0.35))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * (0.0065 + TAIL_NOTCH * min(1.0, abs(p[0] - path[-1][0]) / w_last))
                           for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.003, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# Tiny legs from the belly to the twig, three toes forward and one back.
HIP = np.array([0.0030, 0.0080, 0.0000])
LEG = [  # y, x, z, radius
    (0.0080, 0.0030, 0.0000, 0.0016),
    (0.0008, 0.0052, -0.0014, 0.0006),
]
TOES = [(-0.35, 0.0040), (0.0, 0.0046), (0.35, 0.0038), (math.pi, 0.0034)]


def leg(m, level, side):
    rows = LEG
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(3, r, r, math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    if side < 0:
        rings = [r[::-1] for r in rings]
    foot = path[-1]
    skin(m, rings, lambda c, i, j: mix(BELLY, LEGS, 0.4) if c[1] > 0.0055 else LEGS,
         start=path[0] + UP * 0.002, end=foot - UP * 0.0006)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.0005, foot[2]])
        tipp = base + d * ln - UP * 0.0004
        t, u, v = path_frames([base, tipp], lateral=UP)[0]
        ring = place(base, u, v, poly(3, 0.0005, 0.0005, math.pi / 2))
        if side < 0:
            ring = ring[::-1]
        skin(m, [ring], lambda *_: LEGS, start="flat", end=tipp)


# ---------------------------------------------------------------- wings
# A hummingbird's wing is all hand: per station its distance out from the
# midline (x), the leading and trailing edges (z from the shoulder, in the
# wing's own level frame) and the thickness. The arm ends at the wrist
# 0.020 m out, outside the flank; past it a narrow blade with a straight leading edge, swept a
# little back, rounding to the tip.
SHOULDER = np.array([0.0060, 0.0370, -0.0060])  # the right wing's joint, inside the body, perched
WING = [  # x, lead z, trail z, thickness
    (0.0060, -0.0020, 0.0085, 0.0022),
    (0.0130, -0.0026, 0.0112, 0.0018),
    (0.0200, -0.0030, 0.0124, 0.0015),  # the wrist
    (0.0280, -0.0030, 0.0128, 0.0012),
    (0.0420, -0.0015, 0.0118, 0.0009),
    (0.0540, 0.0010, 0.0098, 0.0007),
    (0.0620, 0.0040, 0.0076, 0.0005),
]
WING_TIP = (0.0655, 0.0062)  # x, z of the blade's point
FAR_WING = (0, 1, 2, 4, 6)
WRIST_X = WING[2][0]
WRIST_LEAD = WING[2][1]
HAND_X = 0.020  # the green coverts end, the brown flight feathers begin


def tilt(p):
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, WING[0][1] + (z - WING[0][1]) * CHORD_K]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.15 * c, 0.55 * t), (lead + 0.45 * c, 0.55 * t), (trail, 0.03 * t),
           (lead + 0.40 * c, -0.25 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4)]


def upper_colour(c, f):
    x = abs(c[0])
    if x < SHOULDER[0] + (HAND_X - SHOULDER[0]) * SPAN_K and f < 0.75:  # the coverts
        return mix(COVERT, BACK, tone(c, 13.0, 0.5))
    return mix(PRIMARY, PRIMARY_DARK, tone(c, 13.0, 0.5) + 0.3 * f)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]) for x, lead, trail, t in rows]
    top_n = 4 if level == 0 else 3

    def col(c, i, j):
        if j >= top_n - 1:
            return mix(UNDERWING, PRIMARY_DARK, tone(c, 13.0, 0.4))
        return upper_colour(c, (j + 0.5) / (top_n - 1))

    skin(m, rings, col, start="flat", end=wing_point(side, WING_TIP[0], 0.0, WING_TIP[1]),
         organic=0.4 * ORGANIC, seed=3 + side)


# ---------------------------------------------------------------- folded wings
# What the perched bird shows of its wings: a shell over the upper flank, the
# green coverts at the shoulder, then the long brown primaries down the flank
# to their tips at the end of the tail, as the sheet paints them.
FOLD_Z = [-0.0045, 0.0015, 0.0085, 0.0155, 0.0225, 0.0280]
FOLD_FAR = (0, 2, 4, 5)
FOLD_TIP = np.array([0.0030, -0.0030, 0.0465])
LIFT = 0.0013
THICK = 0.0013


def wing_low(z):
    """y of the folded wing's lower edge at z, from the side view."""
    return float(np.interp(z, [-0.005, 0.000, 0.010, 0.026, 0.040], [0.0225, 0.0130, 0.0070, 0.0012, -0.002]))


def folded_colour(c, outer, j, n):
    if not outer:
        return PRIMARY_DARK
    z, y = c[2], c[1]
    if z < 0.011 + (y - 0.022) * 0.6 and j < n - 1:  # the green coverts at the shoulder
        return mix(COVERT, FLANK, tone(c, 11.0, 0.5))
    return mix(PRIMARY, PRIMARY_DARK, tone(c, 11.0, 0.6))


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 4 if level == 0 else 3
    rows = FOLD_Z if level == 0 else [FOLD_Z[i] for i in FOLD_FAR]

    def cast(c, phi):
        d = np.array([math.sin(phi) * side, math.cos(phi), 0.0])
        p, nrm = surface_hit(BV, BT, c, d)
        if p is None:
            return None, None
        return p, -nrm

    def lower_y(z):
        front = 0.036 - (z + 0.0045) * 2.2  # the front edge rounds down behind the breast
        return max(wing_low(z), front)

    outer_rings, inner_rings = [], []
    for z in rows:
        c = spine_at(z)
        lo_y = lower_y(z)
        a, b = math.radians(20.0), math.radians(170.0)
        for _ in range(30):
            mid = (a + b) / 2
            p, _ = cast(c, mid)
            if p is not None and p[1] > lo_y:
                a = mid
            else:
                b = mid
        top = math.radians(20.0)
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.0012])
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
    if not grounded:
        V = V + np.array([0.0, FLOOR, 0.0])
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


# The library hummingbird's rig. Bone, parent, joint (traced metres), blend
# (game metres on the scaled model). The head joint sits low in the throat at
# the neck skin's root, as on the sparrow.
HEAD_JOINT = (0.0, 0.0330, -0.0090)
BONES = [
    ("body", None, (0.0, 0.0250, 0.0000), 0.0),
    ("head", "body", HEAD_JOINT, 0.0060),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.0030),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.0040),
    ("wing_r", "body", tuple(SHOULDER), 0.0030),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.0040),
    ("tail", "body", (0.0, 0.0130, 0.0220), 0.0035),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.0025),
    ("leg_r", "body", tuple(HIP), 0.0025),
]
CARRY = []  # no neck bone; the neck is the head's own skin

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


def marks():
    return [("body", "body", body, ()), ("neck", "head", neck, ()), ("head", "head", head, ()),
            ("bill", "head", bill, ()), ("tail", "tail", tail, ()),
            ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
            ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]


def build(level=0, head_turn=0.0, rest=False, wings="spread", grounded=False, lift=0.0):
    """`lift` raises the model for overlay.py's top camera, which aims at y = 1 m from
    half a degree off overhead: 0.9 m below that, a 10 cm bird shows 8 mm aside."""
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
    return (V + np.array([0.0, lift, 0.0])) * SCALE, T, C


def _turn(V, sel, J, R):
    V[sel] = J + (V[sel] - J) @ R.T


def pose_wings(V, how, fold=None):
    """The wings taken out ('none'), folded as flight.rs folds them
    ('folded'), or the whole bird posed in flight ('flight')."""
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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")
        print("  " + ", ".join(f"{k} {int(((T >= a) & (T < b)).all(1).sum())}" for k, (a, b) in RANGES.items()))
        FV, FT, FC, _ = build_folded(lv)
        print(f"  folded twins: {len(FT)} tris")
