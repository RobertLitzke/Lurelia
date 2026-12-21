"""Moon jellyfish, traced from refs/moon_jelly_sheet.jpeg (the user's four-view
sheet, 2576x1449: side top-left, swimming top-right, top bottom-left, 3/4
bottom-right).

The first jelly, and the first creature on a one-bone rig: library
moon_jelly.json has `"rig": {"plan": "fish", "bones": [{"name": "body",
"role": "root"}]}`, added so that worldmodels.rs loads a mesh file for it (it
loads one only for a creature with a rig). The pulse habit (swim.rs) moves the
whole jelly, position and yaw, and never poses it, so every part is
`body:rigid`.

Built as cheaply as it reads: a sixteen-sided bell turned about y (apex, the
outer rings down to a scalloped rim, then the subumbrella back up inside to
the centre), the four horseshoe gonads as thin three-sided bands cast onto the
crown, four oral arms as twisting folded ribbons with frilled edges, and the
rim tentacles as thin lens fins (one rim ring capped by a point each side).

Traced at the voxel jelly's size: the bell 0.322 m across (2 x half_w), the
tentacle tips on the ground, the apex 0.37 m up (the voxel one 0.366), so
SCALE is 1. lions_mane_jelly.py is this builder with other tables.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "moon_jelly"
TITLE = "Moon jellyfish"
GAME_CREATURE = "moon_jelly"
SCALE = 1.0
ORGANIC = 0.5

# side panel: crop 420,100,980,720 (the bell 27..529 px across at row 193,
# the apex at row 9, the longest tentacle tips at about row 585); top panel:
# crop 420,780,980,1370 (15..541 across, midline row 314)
REFS = {
    "side": dict(image="refs/moon_jelly_sheet.jpeg", crop=(420, 100, 980, 720), nose_px=27, rump_px=529,
                 ground_px=585, nose_z=-0.161, length=0.322),
    "top": dict(image="refs/moon_jelly_sheet.jpeg", crop=(420, 780, 980, 1370), nose_px=15, rump_px=541,
                mid_px=314, nose_z=-0.161, length=0.322),
}

# ------------------------------------------------------------------ colours
# The sheet's bell is a pale blue-lilac, lighter and whiter toward the rim on
# the side panel; the library's bell (222,206,236) leans pinker. Between.
TOP = rgb(180, 178, 222)        # the crown
SIDE = rgb(194, 196, 230)       # the bell's flanks, lighter toward the rim
RIM = rgb(226, 228, 244)        # the scalloped margin
UNDER = rgb(178, 166, 210)      # the subumbrella, seen through the bell
RING = rgb(200, 148, 214)       # the gonads: the sheet's lavender toward the library's pink (240,182,214)
ARM = rgb(204, 194, 232)        # the oral arms
FRILL = rgb(216, 192, 230)      # their frilled edges, a little pinker
TENT = rgb(214, 208, 234)       # the rim tentacles (library 236,228,242)
ACCENTS = []

# ------------------------------------------------------------------ bell
# Outer profile, apex to rim: (radius, height), traced metres, from the side
# mask's half-widths (k = 0.000641 m/px, y = (585 - row) * k). The apex is a
# point; the last row is the margin, scalloped by LOBE.
SIDES, SIDES_FAR = 16, 10
APEX = 0.369
PROFILE = [
    (0.040, 0.363),
    (0.078, 0.349),
    (0.112, 0.327),
    (0.140, 0.298),
    (0.157, 0.268),
    (0.161, 0.245),
    (0.150, 0.226),
    (0.138, 0.214),   # the margin
]
PROFILE_FAR = (0, 2, 4, 5, 7)
# the subumbrella: back up inside the bell from the margin to its centre
UNDER_PROFILE = [(0.124, 0.219), (0.090, 0.236), (0.045, 0.250)]
UNDER_FAR = (0, 2)
UNDER_TOP = 0.256
# the margin's scallops: every other point drops (the lappets' middles) and
# the points between rise and draw in
LOBE_DROP, LOBE_RISE, LOBE_IN = 0.006, 0.002, 0.00
# the colour by height: TOP over the crown, SIDE on the flanks, RIM at the margin
TOP_FROM, RIM_FROM = 0.30, 0.235


def ring_at(r, y, n, phase=0.0, lobe=0.0):
    """A horizontal ring of n points, the first on the midline at the front
    (-z), going round toward +x, so skin's mirroring holds."""
    pts = []
    for q in range(n):
        a = 2 * math.pi * q / n + phase
        rr, yy = r, y
        if lobe:
            if q % 2 == 0:
                yy -= LOBE_DROP * lobe
            else:
                yy += LOBE_RISE * lobe
                rr -= LOBE_IN * lobe
        pts.append((rr * math.sin(a), yy, -rr * math.cos(a)))
    return np.array(pts)


def bell_colour(c, i, j):
    x, y, z = c
    r = math.hypot(x, z)
    outer = i < len(_ROWS[0])
    if not outer:
        return UNDER
    col = mix(SIDE, TOP, smooth(TOP_FROM - 0.03, TOP_FROM + 0.04, y))
    col = mix(col, RIM, smooth(RIM_FROM + 0.012, RIM_FROM - 0.008, y))
    if CROWN is not None:
        col = mix(col, CROWN, smooth(CROWN_R, CROWN_R * 0.5, r) * (y > TOP_FROM))
    return col


CROWN = None     # the lion's mane's darker crown
CROWN_R = 0.06
_ROWS = [None]


def bell(m, level):
    n = SIDES if level == 0 else SIDES_FAR
    outer = PROFILE if level == 0 else [PROFILE[i] for i in PROFILE_FAR]
    under = UNDER_PROFILE if level == 0 else [UNDER_PROFILE[i] for i in UNDER_FAR]
    _ROWS[0] = outer
    rings = [ring_at(r, y, n) for r, y in outer[:-1]]
    rings.append(ring_at(outer[-1][0], outer[-1][1], n, lobe=1.0 if n % 2 == 0 else 0.0))
    rings += [ring_at(r, y, n) for r, y in under]
    skin(m, rings, bell_colour, start=(0.0, APEX, 0.0), end=(0.0, UNDER_TOP, 0.0), seed=3,
         organic=ORGANIC if level == 0 else 0.0)


# ------------------------------------------------------------------ gonads
# Four horseshoes on the crown, open toward the middle (the top panel): each
# centred GONAD_D out on a diagonal, an arc of GONAD_R about it leaving a gap
# of GONAD_GAP facing the centre, a band GONAD_W wide. Cast down onto the bell
# and lifted a little: three-sided bands, flat-capped.
GONADS = True
GONAD_D, GONAD_R, GONAD_W = 0.054, 0.025, 0.0105
GONAD_GAP = math.radians(95)
GONAD_N, GONAD_N_FAR = 6, 4


def gonads(m, level, BV, BT):
    n = GONAD_N if level == 0 else GONAD_N_FAR
    for g in range(4):
        th = math.radians(45 + 90 * g)
        cen = np.array([GONAD_D * math.sin(th), 0.0, -GONAD_D * math.cos(th)])
        inward = math.atan2(-cen[0], -cen[2])  # the angle (in x, z) toward the middle
        a0, a1 = inward + GONAD_GAP / 2, inward + 2 * math.pi - GONAD_GAP / 2
        rings = []
        for s in range(n):
            a = a0 + (a1 - a0) * s / (n - 1)
            rad = np.array([math.sin(a), 0.0, math.cos(a)])
            p = cen + rad * GONAD_R
            h, nrm = surface_hit(BV, BT, p + UP * 0.5, -UP)
            if h is None:
                continue
            w = GONAD_W * 0.5
            rings.append(np.array([h + rad * w - nrm * 0.0008, h + nrm * 0.0030, h - rad * w - nrm * 0.0008]))
        skin(m, rings, lambda c, *_: RING, start="flat", end="flat")


# ------------------------------------------------------------------ oral arms
# Four folded ribbons from under the middle, turned 15 degrees off the
# gonads so each shows beside them from the side, drifting out as they hang, twisting, their
# edges frilled. Each section is a chevron: two edges, a fold either side.
ARMS = [30, 120, 210, 300]        # degrees round from the front
ARM_TOP, ARM_BOTTOM = 0.245, 0.018
ARM_R0, ARM_R1 = 0.018, 0.062     # out from the middle at the top and the bottom
ARM_W0, ARM_W1 = 0.014, 0.021     # half-widths
ARM_FRILL = 0.28
ARM_TWIST = 0.9                   # radians over the length
ARM_SWAY = 0.012
ARM_N, ARM_N_FAR = 7, 4
ARM_COL = [ARM]                   # colours by arm, round the list


def arms(m, level):
    n = ARM_N if level == 0 else ARM_N_FAR
    for k, deg in enumerate(ARMS):
        th = math.radians(deg)
        out = np.array([math.sin(th), 0.0, -math.cos(th)])
        tan = np.array([math.cos(th), 0.0, math.sin(th)])
        rings = []
        for s in range(n):
            t = s / (n - 1)
            y = ARM_TOP + (ARM_BOTTOM - ARM_TOP) * t
            r = ARM_R0 + (ARM_R1 - ARM_R0) * t ** 0.8
            c = out * r + tan * ARM_SWAY * math.sin(t * 5.0 + k) + UP * y
            w = (ARM_W0 + (ARM_W1 - ARM_W0) * t) * (1.0 + ARM_FRILL * (1 if s % 2 else -1) * (0.3 + t))
            if s == n - 1:
                w *= 0.5
            tw = ARM_TWIST * t + k * 0.7
            side = tan * math.cos(tw) + out * math.sin(tw)
            fold = np.cross(UP, side)
            d = 0.006 + 0.005 * (s % 2)
            rings.append(np.array([c - side * w + fold * d, c + fold * 0.0015,
                                   c + side * w + fold * d, c - fold * 0.0015]))
        base = ARM_COL[k % len(ARM_COL)]

        def colour(c, i, j, base=base):
            return mix(base, FRILL, 0.55) if j in (0, 1) else base
        skin(m, rings, colour, start=UP * (ARM_TOP + 0.01) + out * ARM_R0 * 0.6, end="flat")


# ------------------------------------------------------------------ tentacles
# Fine tentacles from just inside the margin: each a thin lens fin hanging in
# a slow S, its plane turned 45 degrees off the radius so none is seen only
# edge-on. TENTS: (angle in degrees, length, phase).
TENT_R = 0.130
TENT_TOP = 0.220
TENT_W, TENT_TH = 0.0028, 0.0011
TENT_SWAY = 0.014
TENT_OUT = 0.026                  # drift outward over the length
TENT_N, TENT_N_FAR = 4, 3
TENTS = [(11.25 + 22.5 * q, (0.165, 0.212, 0.186, 0.218)[q % 4], q * 1.7) for q in range(16)]
TENTS_FAR = 2                     # every second one at the far level
TENT_COLS = [TENT]


def tentacles(m, level):
    n = TENT_N if level == 0 else TENT_N_FAR
    tents = TENTS if level == 0 else TENTS[::TENTS_FAR]
    for k, (deg, length, ph) in enumerate(tents):
        th = math.radians(deg)
        out = np.array([math.sin(th), 0.0, -math.cos(th)])
        tan = np.array([math.cos(th), 0.0, math.sin(th)])
        side = unit(out + tan)
        path = []
        for s in range(n + 1):
            t = s / n
            p = out * (TENT_R + TENT_OUT * t) + UP * (TENT_TOP - length * t)
            p = p + tan * TENT_SWAY * math.sin(ph + t * 4.0) * t
            path.append(p)
        left = [path[s] - side * TENT_W * (1 - 0.6 * s / n) for s in range(n)]
        right = [path[s] + side * TENT_W * (1 - 0.6 * s / n) for s in range(n)]
        rim = np.array(left + [path[n]] + right[::-1])
        nrm = unit(np.cross(side, UP))
        mid = np.mean(rim, axis=0)
        col = TENT_COLS[k % len(TENT_COLS)]
        skin(m, [rim], lambda c, *_, col=col: col, start=mid - nrm * TENT_TH, end=mid + nrm * TENT_TH)


# ------------------------------------------------------------------ rig
# One bone: the library rig's root. The joint is the bell's middle.
BONES = [("body", None, (0.0, 0.25, 0.0), 0.0)]
HEAD_FOCUS = (0.0, 0.25, 0.0)    # compare.py's close view: the bell, after SCALE

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The jelly at rest. No head, so head_turn does nothing."""
    m = Model()
    parts = {}

    def add(name, fn, *args):
        a, t0 = m.nv, len(m.T)
        m.tag = "body:rigid"
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        if len(m.T) > t0:
            parts[name] = (np.vstack(m.V[t0:]), np.vstack([t - a for t in m.T[t0:]]))

    add("bell", bell)
    if GONADS:
        add("gonads", gonads, *parts["bell"])
    add("arms", arms)
    add("tentacles", tentacles)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
