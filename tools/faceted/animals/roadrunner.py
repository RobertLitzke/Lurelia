"""Greater roadrunner, traced from refs/roadrunner_sheet.jpeg (the user's four-view
sheet of a standing roadrunner: front, side, top and three-quarter; no flying
views).

From the snowy plover (snowy_plover.py), the ground runner on the same bird rig
(library/creatures/roadrunner.json: body, head, two-bone wings, a tail and two
one-bone legs, no neck bone): folded twins, `FLOOR` lift and plover-style
wings, with the raven's heavier bill. A long tail cocked up at the sheet's
angle, a shaggy dark crest of spikes, a long stout bill, long legs and
zygodactyl feet (two toes forward, two back). The streaked back is faceted by
hash in three tones; the blue and orange bare skin behind the eye is two small
painted patches seated on the head.

The rig has no neck bone, so the neck is its own skin tagged `head`, rooted low
in the chest where the head joint is (the raccoon's and rabbit's way): the
graze motor's head pitch then swings neck and head down together and FEED's
`feed_head` brings the bill to the ground.

The rest pose is the bird standing, feet on y = 0, traced from the side view,
whose body leans head-up by about the rig's `fly_tip` (0.2), so the rig's
number is kept. The wings are built level in their own frame and tilted
head-up by FLY_TIP about the shoulder, so they come level in a glide.

Traced at 0.51 m bill tip to tail tip as the side view stands, which puts the
crest 0.32 m up, the voxel roadrunner's height (its 0.54 m length lays the tail
out nearly level). SCALE 1.0. The sheet has no flying view: the wing is a
roadrunner's short rounded wing, 0.50 m across (the voxel one's 0.45 m; a real
bird spans about 0.5-0.6 m).

The side mask (refs/roadrunner_side_mask.png) is the `edges` cut with the feet
picked out below the shadow line; the top mask (refs/roadrunner_top_mask.png)
is the `rows` cut's clean upper half mirrored.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "roadrunner"
TITLE = "Greater roadrunner"
GAME_CREATURE = "roadrunner"
SCALE = 1.0
ORGANIC = 1.0
FLY_TIP = 0.2  # the roadrunner rig's fly_tip, and about the traced body's slope
# The game stands a perched bird on its rig's `floor` (the voxel model's
# lowest voxel, 1 up its grid at 0.017 m), so the mesh is lifted by that.
FLOOR = 1 * 0.017
HEAD_FOCUS = (0.0, 0.27 + FLOOR, -0.18)
FEED_HEAD = 1.42  # the head's drop (about its low joint) when it pecks at the ground: see FEED
FEED = {"feed_head": FEED_HEAD}
REFS = {
    "side": dict(image="refs/roadrunner_sheet.jpeg", crop=(1380, 60, 2480, 750), mask="refs/roadrunner_side_mask.png",
                 nose_px=45, rump_px=1051, ground_px=672, nose_z=-0.255, length=0.51,
                 build=dict(wings="folded", grounded=True)),
    "top": dict(image="refs/roadrunner_sheet.jpeg", crop=(150, 940, 1290, 1250), mask="refs/roadrunner_top_mask.png",
                nose_px=38, rump_px=1103, mid_px=141, nose_z=-0.255, length=0.51,
                build=dict(wings="folded", grounded=True)),
}

# Medians of patches on the side panel
DARK = rgb(70, 55, 42)           # the dark centres of the back's feathers
BROWN = rgb(112, 88, 64)
CREAM = rgb(214, 196, 168)       # the pale feather edges
BUFF = rgb(188, 150, 108)        # the neck and breast
BUFF_DARK = rgb(132, 104, 80)    # their streaks
BELLY = rgb(206, 190, 158)
BELLY_SHADE = rgb(176, 158, 128)
CREST = rgb(44, 40, 40)
CREST_LIT = rgb(76, 68, 60)
CROWN = rgb(140, 100, 70)        # the rufous-streaked forecrown
WING_DARK = rgb(64, 54, 44)
WING_PALE = rgb(200, 186, 164)
PRIMARY = rgb(56, 48, 42)
UNDERWING = rgb(176, 166, 150)
TAIL_COL = rgb(96, 84, 70)
TAIL_BRONZE = rgb(140, 108, 80)
TAIL_TIP = rgb(222, 218, 208)
BILL = rgb(70, 66, 62)
BILL_PALE = rgb(150, 148, 140)
LEGS = rgb(120, 112, 106)
LEGS_DARK = rgb(84, 76, 70)
SKIN_BLUE = rgb(150, 205, 215)
SKIN_ORANGE = rgb(212, 96, 46)
EYE = rgb(14, 12, 12)
ACCENTS = [EYE, SKIN_BLUE, SKIN_ORANGE]


def tone(col, c, seed, amount=0.10, dark=None):
    """A facet's tone: col mixed a little toward `dark` (or a darker col) by hash."""
    d = dark if dark is not None else np.asarray(col) * 0.82
    return mix(col, d, amount * (hash3(c * seed) * 0.5 + 0.5))


def streaked(c, seed, light=0.22, dark=0.45):
    """The streaked brown-and-cream of the back: each facet dark, brown or a
    pale edge by hash."""
    h = hash3(c * seed) * 0.5 + 0.5
    if h < dark:
        return tone(DARK, c, seed + 3.0, 0.3, BROWN)
    if h > 1.0 - light:
        return tone(CREAM, c, seed + 5.0, 0.3, BUFF)
    return tone(BROWN, c, seed + 7.0, 0.4, DARK)


def breast(c, seed):
    """Buff, streaked dark down the neck and breast."""
    h = hash3(c * seed) * 0.5 + 0.5
    if h < 0.30:
        return tone(BUFF_DARK, c, seed + 3.0, 0.3, DARK)
    if h > 0.82:
        return tone(CREAM, c, seed + 5.0, 0.2)
    return tone(BUFF, c, seed + 7.0, 0.3)


# ---------------------------------------------------------------- body
# Vertical sections, standing: z, top, bottom, half-width. Top and bottom from
# the side view's columns (the folded wing's lift taken off the back), widths
# from the top view (folded wings and all). The front rings stay low inside the
# neck, which makes the breast. This is the round standing body (the folded
# twin); in flight the body is SLEEK of it.
BODY = [
    (-0.136, 0.180, 0.136, 0.022),  # inside the neck's root
    (-0.118, 0.203, 0.110, 0.044),
    (-0.092, 0.211, 0.094, 0.055),
    (-0.060, 0.206, 0.085, 0.058),
    (-0.026, 0.195, 0.090, 0.057),
    (0.004, 0.185, 0.102, 0.051),
    (0.032, 0.177, 0.114, 0.038),
]
BODY_START = (0.0, 0.160, -0.146)
BODY_END = (0.0, 0.150, 0.058)
FAR_BODY = (0, 2, 3, 5, 6)
SLEEK = (0.86, 0.88)  # half-width, depth of the flight body


def section(top, bot, w, level=0):
    d = top - bot
    pts = [(0, top), (0.70 * w, top - 0.10 * d), (w, top - 0.45 * d), (0.82 * w, top - 0.78 * d),
           (0.40 * w, top - 0.97 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 5)]


def wing_low(z):
    """y of the folded wing's lower edge at z, from the side view."""
    return float(np.interp(z, [-0.120, -0.090, -0.065, -0.014, 0.030, 0.060],
                           [0.150, 0.131, 0.123, 0.115, 0.113, 0.113]))


def body_colour(c, i, j):
    z, y = c[2], c[1]
    if y < wing_low(z) - 0.004 and z > -0.105:  # the pale belly and flanks
        return tone(BELLY, c, 17.0, 0.4, BELLY_SHADE)
    if y < 0.180 and z < -0.090:  # the breast, streaked
        return breast(c, 19.0)
    if z > 0.020 and y > 0.150:  # the dark rump under the tail
        return tone(DARK, c, 21.0, 0.3, BROWN)
    return streaked(c, 23.0)


def body(m, level, round_=False):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    kw, kd = (1.0, 1.0) if round_ else SLEEK
    rings = []
    for z, top, bot, w in rows:
        mid, half = (top + bot) / 2, (top - bot) / 2 * kd
        rings.append(np.array([(x, y, z) for x, y in full_ring(section(mid + half, mid - half, w * kw, level))]))
    skin(m, rings, body_colour, start=BODY_START, end=BODY_END, jitter=0.0008 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


def spine_at(z):
    zs = [r[0] for r in BODY]
    return np.array([0.0, float(np.interp(z, zs, [(r[1] + r[2]) / 2 for r in BODY])), z])


# ---------------------------------------------------------------- neck
# Slices square to the neck's slope, from inside the head down into the chest:
# the centre (y, z), how far the front (throat, breast) and the back (nape)
# stand off it along the slice, and the half-width. Measured by casting along
# each slice's normal onto the traced outline; the back of the lower slices is
# inside the mantle.
NECK = [
    (0.256, -0.168, 0.022, 0.022, 0.017),
    (0.229, -0.155, 0.029, 0.029, 0.021),
    (0.204, -0.142, 0.036, 0.032, 0.026),
    (0.150, -0.107, 0.040, 0.034, 0.032),
]
FAR_NECK = (0, 2, 3)


def neck_half(front, back, w, level=0):
    pts = [(0, back), (0.72 * w, 0.62 * back), (w, 0.0), (0.72 * w, -0.62 * front), (0, -front)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def neck_colour(c, i, j):
    # the front of the neck (toward -z of the slice's middle) buff and streaked, the back dark
    zs, ys = [n[1] for n in NECK], [n[0] for n in NECK]
    zc = float(np.interp(c[1], ys[::-1], zs[::-1]))
    if c[2] < zc - 0.004:
        return breast(c, 27.0)
    return streaked(c, 25.0, light=0.25, dark=0.40)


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
    skin(m, rings, neck_colour, start="flat", end="flat", jitter=0.0006 if level == 0 else 0.0, seed=6,
         organic=ORGANIC)


# ---------------------------------------------------------------- head
HEAD_BACK = np.array([0.0, 0.264, -0.138])
HEAD_NOSE = np.array([0.0, 0.259, -0.202])  # the bill's base


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0):
    """Crown, the brow over the eye, cheek, jaw, throat."""
    pts = [(0, a), (brow * w, 0.55 * a), (w, -0.05 * a), (0.62 * w, -0.70 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


HEAD = [  # s along the head: half-width, above the axis, below it, brow. A flat crown under the crest
    (0.00, (0.017, 0.014, 0.016, 0.90)),
    (0.30, (0.023, 0.020, 0.021, 0.96)),
    (0.66, (0.021, 0.017, 0.017, 1.00)),
    (1.00, (0.010, 0.010, 0.009, 1.00)),
]
FAR_HEAD = (0, 2, 3)
EYE_S = 0.62
EYE_UP = 0.006
EYE_R = 0.0062


def head_colour(c, i, j):
    s = (c[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])
    ry = c[1] - head_at(s)[1]
    if ry < -0.006:  # the pale throat and cheeks
        return tone(CREAM, c, 29.0, 0.4, BUFF)
    if ry > EYE_UP + 0.004:  # the forecrown, rufous and dark
        return tone(CROWN, c, 29.0, 0.6, DARK)
    if s < 0.45:  # behind the eye: dark with pale streaks
        return streaked(c, 31.0, light=0.3, dark=0.5)
    return tone(BUFF, c, 33.0, 0.5, BUFF_DARK)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.18), end=head_at(1.0) + fr[-1][0] * 0.002,
         jitter=0.0004 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: a dark dome, turned a little forward (it hunts by sight)
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 5 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.40 + v * 0.05)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = [(math.cos(2 * math.pi * q / n_lid + 0.3) * EYE_R, math.sin(2 * math.pi * q / n_lid + 0.3) * EYE_R)
                for q in range(n_lid)]
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0005, sink=0.0004)
        skin(m, [outer], lambda *_: EYE, start="flat", end=lid.mean(0) + o * 0.0012)

    # The bare skin behind the eye: blue, then orange, each a small diamond
    # cast in from the side and lifted 1.5 mm (near level only)
    if level == 0:
        for side in (-1, 1):
            for (s, up, a, b), col in (((0.37, 0.0055, 0.0065, 0.0040), SKIN_BLUE),
                                       ((0.16, 0.0005, 0.0060, 0.0050), SKIN_ORANGE)):
                ctr = head_at(s) + v * up
                out = u * side
                rim = []
                for q in range(4):
                    ang = q * math.pi / 2
                    p0 = ctr + t * (math.cos(ang) * a) + v * (math.sin(ang) * b)
                    p, _ = surface_hit(HV, HT, p0 + out * 0.3, -out)
                    rim.append(p + out * 0.0008)
                pc, _ = surface_hit(HV, HT, ctr + out * 0.3, -out)
                # a flat bipyramid: the rim on the face, a point just proud of it, one sunk inside
                skin(m, [np.array(rim)], lambda *_, col=col: col, start=pc - out * 0.003, end=pc + out * 0.0011)
    return t, u, v


# The crest: a shaggy fin of dark spikes along the crown, raked back. Each
# ring is a triangle: the spike's tip and the crown either side of it.
CREST_ROWS = [  # z, crown y, tip y, half-width: tall and short spikes in turn
    (-0.199, 0.268, 0.288, 0.007),
    (-0.188, 0.278, 0.285, 0.011),
    (-0.177, 0.284, 0.314, 0.014),
    (-0.167, 0.285, 0.296, 0.016),
    (-0.157, 0.285, 0.319, 0.016),
    (-0.147, 0.282, 0.293, 0.015),
    (-0.137, 0.277, 0.300, 0.012),
    (-0.128, 0.271, 0.279, 0.008),
]
FAR_CREST = (0, 2, 4, 6, 7)
CREST_RAKE = 0.006  # how far back each tip leans past its root


def crest(m, level):
    rows = CREST_ROWS if level == 0 else [CREST_ROWS[i] for i in FAR_CREST]
    rings = []
    for z, base, tip, w in rows:
        rings.append(np.array([(0.0, tip, z + CREST_RAKE), (w, base - 0.006, z), (-w, base - 0.006, z)]))

    def col(c, i, j):
        if c[1] < 0.284 and c[2] < -0.170:  # the forecrown's rufous streaks under the crest's front
            return tone(CROWN, c, 37.0, 0.6, DARK)
        return tone(CREST, c, 37.0, 0.6, CREST_LIT)

    z0, b0 = rows[0][0], rows[0][1]
    z1, b1 = rows[-1][0], rows[-1][1]
    skin(m, rings, col, start=(0.0, b0 - 0.006, z0 - 0.008), end=(0.0, b1 - 0.004, z1 + 0.014))


# The bill: long, straight and stout, the culmen drooping a little to the tip.
BILL_PATH = [  # z, y, half-width, half-depth
    (-0.196, 0.2595, 0.0078, 0.0098),
    (-0.220, 0.2585, 0.0052, 0.0066),
    (-0.243, 0.2562, 0.0029, 0.0036),
]
BILL_TIP = np.array([0.0, 0.2530, -0.2545])


def bill_half(w, d, level=0):
    return [(0, d), (w, 0.1 * d), (0, -d)]


def bill(m, level):
    rows = BILL_PATH if level == 0 else [BILL_PATH[i] for i in (0, 2)]
    path = [np.array([0.0, y, z]) for z, y, _, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(bill_half(w, d, level))) for p, (t, u, v), (_, _, w, d) in zip(path, fr, rows)]
    zs, ys = [-p[0] for p in BILL_PATH], [p[1] for p in BILL_PATH]

    def col(c, i, j):
        if c[1] < float(np.interp(-c[2], zs, ys)) - 0.002 and c[2] > -0.230:  # the paler base of the lower mandible
            return tone(BILL_PALE, c, 31.0, 0.3, BILL)
        return tone(BILL, c, 31.0, 0.3, rgb(44, 40, 38))

    skin(m, rings, col, start="flat", end=BILL_TIP)


# ---------------------------------------------------------------- tail
# Long, graduated and cocked up at the sheet's angle, from inside the rump.
TAIL = [  # z, y, half-width, half-thickness
    (0.028, 0.160, 0.022, 0.020),
    (0.090, 0.186, 0.023, 0.016),
    (0.170, 0.218, 0.029, 0.013),
    (0.226, 0.239, 0.026, 0.009),
]
TAIL_TIP_K = 0.030  # how much further the middle feathers reach than the outer ones
TAIL_WHITE = 0.55  # the outer feathers' white tips, from this share of the half-width out


def tail_half(w, h, level=0):
    return [(0, h), (w, 0.15 * h), (0, -h)]


def tail_end(p, w):
    """How far each point of the last ring reaches past it: graduated, the middle longest."""
    return 0.004 + TAIL_TIP_K * (1.0 - min(1.0, abs(p[0]) / max(w, 1e-6)))


def tail_colour(c, i, j):
    z = c[2]
    if z > 0.205 and abs(c[0]) > TAIL_WHITE * 0.026:  # the white tips of the outer feathers
        return tone(TAIL_TIP, c, 29.0, 0.2)
    if c[1] < float(np.interp(z, [t[0] for t in TAIL], [t[1] for t in TAIL])) - 0.003:
        return tone(TAIL_COL, c, 29.0, 0.3, DARK)  # the underside
    h = hash3(c * 29.0) * 0.5 + 0.5
    return tone(TAIL_BRONZE if h > 0.75 else TAIL_COL, c, 31.0, 0.5, DARK)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, level))) for p, (t, u, v), (_, _, w, h) in zip(path, fr, rows)]
    w_last = rows[-1][2]
    rings.append(np.array([p + fr[-1][0] * tail_end(p - path[-1], w_last) for p in rings[-1]]))
    skin(m, rings, tail_colour, start=path[0] - fr[0][0] * 0.012, end="flat", organic=0.5 * ORGANIC, seed=5)


# ---------------------------------------------------------------- legs
# A feathered thigh inside the belly, a short buff tibia to the heel, then the
# long grey tarsus forward and down to the foot. Zygodactyl: two toes
# forward, two back.
HIP = np.array([0.020, 0.104, -0.058])
LEG = [  # y, x, z, radius
    (0.104, 0.020, -0.058, 0.019),
    (0.076, 0.021, -0.052, 0.013),
    (0.060, 0.022, -0.050, 0.0075),
    (0.011, 0.024, -0.072, 0.0060),
]
FAR_LEG = (0, 2, 3)
LEG_FEATHER = 0.068  # the feathered tibia ends here
TOES = [(-0.18, 0.044), (0.16, 0.048), (math.pi - 0.50, 0.032), (math.pi + 0.40, 0.026)]  # angle off forward (outward +), length


def leg(m, level, side):
    rows = LEG if level == 0 else [LEG[i] for i in FAR_LEG]
    path = [np.array([x * side, y, z]) for y, x, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(3, r, r, math.pi / 2)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]

    def col(c, i, j):
        if c[1] > LEG_FEATHER:
            return tone(BELLY, c, 41.0, 0.4, BUFF)
        return tone(LEGS, c, 41.0, 0.4, LEGS_DARK)

    foot = path[-1]
    skin(m, rings, col, start=path[0] + UP * 0.012, end=foot - UP * 0.005)
    for ang, ln in TOES if level == 0 else (TOES[1], TOES[2]):
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        base = np.array([foot[0], 0.0035, foot[2]])
        tipp = base + d * ln - UP * 0.0030
        fr2 = path_frames([base, tipp], lateral=UP)
        r = 0.0028
        ring = place(base + d * 0.004, fr2[0][1], fr2[0][2], poly(3, r, r, math.pi / 2))
        skin(m, [ring], lambda c, i, j: tone(LEGS_DARK, c, 43.0, 0.3, LEGS), start=base - d * 0.004, end=tipp)


# ---------------------------------------------------------------- wings
# No flying view on the sheet: a roadrunner's short, rounded wing. For each
# station its distance out from the shoulder, the leading and trailing edges
# (z from the shoulder's) and the thickness.
SHOULDER = np.array([0.030, 0.190, -0.085])  # the right wing's joint, inside the body
WING_PLAN = [  # out, lead, trail, thickness
    (0.000, -0.020, 0.080, 0.016),
    (0.050, -0.028, 0.090, 0.012),
    (0.095, -0.032, 0.088, 0.009),  # the wrist
    (0.150, -0.026, 0.076, 0.006),
    (0.192, -0.012, 0.060, 0.004),
]
WING_TIP_PLAN = (0.214, 0.022)
SPAN_K = 1.0
WING = [(SHOULDER[0] + x * SPAN_K, SHOULDER[2] + lead, SHOULDER[2] + trail, t) for x, lead, trail, t in WING_PLAN]
WRIST = 2
WRIST_X = WING[WRIST][0]
WRIST_LEAD = WING[WRIST][1]
HAND_X = SHOULDER[0] + 0.100 * SPAN_K  # the coverts end, the dark primaries begin
PATCH_X = (SHOULDER[0] + 0.120 * SPAN_K, SHOULDER[0] + 0.175 * SPAN_K)  # the white crescent across the primaries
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
    pts = [(lead, 0.0), (lead + 0.30 * c, 0.60 * t), (lead + 0.60 * c, 0.45 * t), (trail, 0.03 * t),
           (lead + 0.40 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 4)]


def upper_colour(c, j, level):
    """Upper wing faces: j 0 the coverts, then the flight feathers."""
    x = abs(c[0])
    if PATCH_X[0] < x < PATCH_X[1] and j >= 1:
        return tone(WING_PALE, c, 13.0, 0.2)
    if x < HAND_X:
        return streaked(c, 13.0, light=0.30, dark=0.40)
    return tone(PRIMARY, c, 13.0, 0.4, WING_DARK)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in FAR_WING]
    rings = [np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)])
             for x, lead, trail, t in rows]
    top_n = 3 if level == 0 else 2  # faces j < top_n are the upper surface

    def col(c, i, j):
        if j >= top_n:
            return tone(UNDERWING, c, 13.0, 0.3, BUFF_DARK)
        return upper_colour(c, j, level)

    tx, tz = WING_TIP_PLAN
    tip = wing_point(side, SHOULDER[0] + tx * SPAN_K, 0.0, SHOULDER[2] + tz)
    skin(m, rings, col, start="flat", end=tip, organic=0.4 * ORGANIC, seed=3)


# ---------------------------------------------------------------- folded wings
# What the standing roadrunner shows of its wings: a big streaked shell over
# the flank and back, dark coverts with pale edges, and the dark primaries
# crossing over the tail's base. Swapped in for the spread wing as the bird
# folds (heron.py).
FOLD_Z = [-0.112, -0.085, -0.050, -0.015, 0.008, 0.026]
FOLD_TIP = np.array([0.014, 0.118, 0.064])
LIFT = 0.0025
THICK = 0.003
PRIMARY_Z = 0.010  # the primaries show behind here, along the wing's lower edge


def folded_colour(c, outer, j, n):
    if not outer:
        return WING_DARK
    z = c[2]
    if z > PRIMARY_Z and (j >= n - 2 or z > 0.035):  # the dark primaries
        return tone(PRIMARY, c, 11.0, 0.4, WING_DARK)
    return streaked(c, 11.0, light=0.32, dark=0.42)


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
        front = 0.200 - (z + 0.112) * 1.4  # the front edge rounds down behind the breast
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
        top = math.radians(10.0)  # the two shells all but meet over the spine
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
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.006])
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


# The library roadrunner's rig. Bone, parent, joint, blend (game metres). The
# head joint sits low in the chest at the neck's root, so the head bone swings
# neck and head together.
HEAD_JOINT = (0.0, 0.132, -0.098)
BONES = [
    ("body", None, (0.0, 0.150, -0.030), 0.0),
    ("head", "body", HEAD_JOINT, 0.040),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.012),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.016),
    ("wing_r", "body", tuple(SHOULDER), 0.012),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.016),
    ("tail", "body", (0.0, 0.165, 0.036), 0.016),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.014),
    ("leg_r", "body", tuple(HIP), 0.014),
]
CARRY = []  # no neck bone; the neck is the head's own skin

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
    return [("body", "body", body, ()), ("neck", "head", neck, ()), ("head", "head", head, ()),
            ("crest", "head", crest, ()), ("bill", "head", bill, ()),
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
        # as the game draws it standing: the spread wings gone into the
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
    the head turned back up by FLY_TIP, the body tipped forward by it."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":
        for nm in ("leg_l", "leg_r"):
            _turn(V, tags == nm, J[nm], euler_yxz(-1.4, 0.0, 0.0))
        _turn(V, tags == "head", J["head"], euler_yxz(FLY_TIP, 0.0, 0.0))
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
        Vf, Tf, _ = build(lv, wings="folded")
        print(f"  folded twins: {len(FT)} tris; standing bird {len(Tf)} tris")
