"""Mule deer buck: the whitetail buck (deer.py) in a mule deer's coat, with no sheet.

Built through `_form.swapped` on deer.py: the colours go grey-brown, the ears
are swapped for very large mule ears held out to the sides, the tail for a thin
white rope with a black tip hanging over a big white rump patch (painted on the
body and haunch faces by place), the head is repainted after it is built (dark
forehead between the eyes and the burrs, a pale grey face, white muzzle and a
dark band over the chin), and the antlers fork twice (bifurcating), in place of
the whitetail's tines off one beam.

The doe (mule_deer_female.py) runs the same swaps over deer_female.py through
`swaps(base, ...)`; the fawn (mule_deer_juvenile.py) adds the whitetail fawn's
spots to her.

Size: library/creatures/mule_deer.json is `like: deer` with no `scale`, so the
buck is built at the faceted deer's final size (deer.SCALE times its sizes.json
1.1824), there being no sizes.json entry for this one.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import deer as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, horn, mix, path_frames, rgb, skin, smooth, unit, place, poly  # noqa: E402

NAME = "mule_deer"
TITLE = "Mule deer buck"
GAME_CREATURE = "mule_deer"
K = 1.1824  # deer's sizes.json factor, built in here
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
# for views.py's eye.png
EYE_S, HEAD_BACK, HEAD_NOSE, head_at, SHAPE = base.EYE_S, base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.SHAPE
# export.py reads blends as game metres on the scaled model
# The whitetail buck grazes with its nose half a metre up: the neck joint goes low in
# the chest, as on the doe, so the 1.3 rad turn brings the head down to the grass.
NECK_J = (0.0, 1.10, -0.58)
NECK_BLEND = 0.60
BONES = [(b, p, NECK_J if b == "neck" else j, (NECK_BLEND if b == "neck" else L) * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = {"feed_head": 0.15, "feed_crouch": 0.05}

COLOURS = dict(
    COAT=rgb(160, 142, 120),
    COAT_TOP=rgb(150, 134, 114),
    HIND_LEG=rgb(150, 132, 112),
    COAT_DARK=rgb(132, 116, 98),
    MANE=rgb(146, 130, 112),
    FACE=rgb(172, 160, 146),
    MUZZLE=rgb(190, 182, 170),
    NOSE_PAD=rgb(34, 30, 28),
    NOSE=rgb(22, 18, 17),
    LEG=rgb(152, 134, 112),
    HOOF=rgb(46, 40, 36),
    RUMP=rgb(236, 232, 222),
    WHITE=rgb(236, 232, 222),
    ANT_BASE=rgb(122, 104, 82),
    ANT_MID=rgb(190, 174, 146),
    ANT_TIP=rgb(232, 224, 204),
    EAR_IN=rgb(214, 204, 192),
    EAR_RIM=rgb(46, 40, 36),
)
FOREHEAD = rgb(84, 70, 58)
CHIN_BAND = rgb(56, 48, 42)
TAIL_TIP = rgb(26, 22, 20)
ACCENTS = [COLOURS["NOSE"], COLOURS["NOSE_PAD"], TAIL_TIP]


def swaps(mod, colours, ear_base, ear_len, ear_w, rump, tail_path, with_antlers):
    """The names to set on `mod` (deer or deer_female) for a mule deer.
    ear_base: (s along the head, out, up) of the ear's root; rump: (z where the
    white patch starts, its top, its bottom) in the module's traced metres;
    tail_path: the tail's centre line, root inside the rump first."""
    W = colours["WHITE"]
    plain_body_colour = mod.body_colour
    plain_head = mod.head

    def body_colour(c, *a):
        col = plain_body_colour(c, *a)
        z0, top, bot = rump
        # the white rump patch round the tail, a little wider low down
        half = 0.13 + 0.08 * smooth(top, bot, c[1])
        on = smooth(z0, z0 + 0.06, c[2]) * smooth(top + 0.02, top - 0.04, c[1]) * smooth(bot - 0.04, bot + 0.04, c[1])
        on *= smooth(half + 0.03, half - 0.03, abs(c[0]))
        return mix(col, W, on)

    def head(m, level):
        k0, c0 = len(m.V), len(m.C)
        out = plain_head(m, level)
        # repaint the head skin (the first part head() adds) by place
        HV, HT = m.V[k0], m.T[k0] - sum(len(v) for v in m.V[:k0])
        back, nose = mod.head_at(0.0), mod.head_at(1.0)
        ax = nose - back
        L = np.linalg.norm(ax)
        ax = ax / L
        up = unit(UP - ax * (UP @ ax))
        for f, tri in enumerate(HT):
            c = HV[tri].mean(0)
            s = (c - back) @ ax / L
            h = (c - back) @ up
            x = abs(c[0])
            col = m.C[c0 + f]
            if s < 0.88 and h > -0.02:  # above the eye line: the pale grey face
                col = mix(col, colours["FACE"], 0.6)
            # the dark forehead: a wedge from the poll down between the eyes
            fw = 0.11 - 0.09 * smooth(0.10, 0.56, s)
            if -0.08 < s < 0.56 and h > 0.05 and x < fw:
                col = FOREHEAD
            if 0.62 < s < 0.86 and h < -0.06 and x < 0.07:
                col = CHIN_BAND  # the dark band over the chin behind the white lips
            m.C[c0 + f] = col
        return out

    def ear(m, level, side):
        t, u, v = path_frames([mod.head_at(0.10), mod.head_at(0.2)])[0]
        s0, out, up = ear_base
        root = mod.head_at(s0) + u * side * out + v * up
        # very large ears held out to the sides in a wide V, tipped back a little
        axis = unit(u * side * 0.86 + UP * 0.46 + np.array([0.0, 0.0, 0.22]))
        across = unit(np.cross(axis, unit(t + v * 0.3)))
        face = unit(np.cross(across, axis))
        if face @ (-t) < 0:
            face = -face
        rows = [(-0.20, 0.035, 0.03), (0.08, 0.10, 0.045), (0.40, 1.00, 0.05), (0.72, 0.78, 0.04), (0.93, 0.22, 0.02)]
        if level:
            rows = [rows[0], rows[2], rows[4]]
        rings = []
        for s, w, th in rows:
            c = root + axis * ear_len * s
            w = w * ear_w if w > 0.2 else w
            rings.append(np.array([c + across * w, c - face * th * 0.2, c - across * w, c - face * th]))
        n = len(rows)

        def col(c, i, j):
            if i >= n - 2 and (j in (0, 2) or i >= n - 1):
                return colours["EAR_RIM"]  # the dark edge and tip
            if j in (0, 1) and i >= 1:
                return colours["EAR_IN"]
            return colours["FACE"]

        skin(m, rings, col, start="flat", end=root + axis * ear_len)
        return root

    def tail(m, level):
        """A thin rope of a tail, white with a black tip, hanging down the rump patch."""
        path = [np.array(p) for p in tail_path]
        fr = path_frames(path, flip_up=False)
        ws = (0.05, 0.055, 0.05, 0.04)
        rings = [place(p, u, v, poly(5, w, w * 0.7, np.pi / 2)) for p, (t, u, v), w in zip(path, fr, ws)]
        tip_y = path[-2][1] - 0.02

        def col(c, i, j):
            return TAIL_TIP if c[1] < tip_y else W

        skin(m, rings, col, start="flat", end=path[-1] + fr[-1][0] * 0.05, organic=base.ORGANIC)

    out = dict(colours, body_colour=body_colour, head=head, ear=ear, tail=tail)
    if with_antlers:
        out["antler"] = antler
    return out


def antler(m, level, side):
    """Bifurcating: the beam leaves the burr out, up and a little back and forks
    into a front and a rear branch, each forking again into two tines. Traced
    by eye in deer.py's metres (a mule deer's rack is about as wide as the
    whitetail's, taller and more upright)."""
    C = COLOURS
    sx = np.array([side, 1.0, 1.0])
    t, u, v = path_frames([base.head_at(0.2), base.head_at(0.3)])[0]
    ped = base.head_at(0.10) - u * side * 0.13 + v * 0.17
    P = lambda x, y, z: ped + sx * np.array([x, y, z])  # noqa: E731
    A = P(0.24, 0.22, 0.10)  # the first fork
    B = P(0.38, 0.42, -0.02)  # the front branch's fork
    Cr = P(0.40, 0.40, 0.20)  # the rear branch's fork
    beam = [P(0.0, 0.0, 0.0), P(0.12, 0.12, 0.08), A]
    s4 = 4 if level == 0 else 3
    horn(m, beam, 0.060, 0.040, s4, 0.0001, C["ANT_BASE"], tip_from=0.9, mid_col=C["ANT_MID"], tip_col=C["ANT_MID"])
    pieces = [  # (points, base radius, tip radius)
        ([A - (A - beam[1]) * 0.15, B, P(0.40, 0.66, -0.14)], 0.040, 0.018),  # front branch on to its upper tine
        ([B, P(0.54, 0.60, -0.02)], 0.026, 0.014),                              # its outer tine
        ([A - (A - beam[1]) * 0.15, Cr, P(0.44, 0.70, 0.12)], 0.040, 0.018),    # rear branch on to its upper tine
        ([Cr, P(0.58, 0.60, 0.28)], 0.026, 0.014),                              # its back tine
    ]
    for pts, r0, r1 in pieces:
        if level and len(pts) == 3:
            pts = [pts[0], pts[2]]
        horn(m, pts, r0, r1, 3, 0.10, C["ANT_MID"] * 0.92, tip_from=0.5, mid_col=C["ANT_MID"], tip_col=C["ANT_TIP"])


TAIL_PATH = [(0, 1.58, 0.98), (0, 1.54, 1.10), (0, 1.42, 1.15), (0, 1.30, 1.155)]
SWAP = swaps(base, COLOURS, ear_base=(-0.04, 0.12, 0.13), ear_len=0.55, ear_w=0.16,
             rump=(0.86, 1.66, 1.22), tail_path=TAIL_PATH, with_antlers=True)


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    """deer.build with the mule deer's swaps; the deer's module is put back afterwards."""
    sh = dict(shape or {}, scale=SCALE)
    return swapped(base, dict(SWAP, BONES=BONES), base.build, level, head_turn, antlers, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
