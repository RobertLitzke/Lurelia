"""Peregrine falcon: the red-tailed hawk (hawk.py) recoloured for the library's
`peregrine` ("slate-blue back, barred pale breast, a dark hood and moustache";
body 92,100,118, belly and band 230,224,212, bars 72,78,94, head 36,40,50,
cheek 234,230,220, wing 80,88,104, wing tip 48,54,68, tail 74,80,96, cere and
legs 226,200,70, scale 0.8; its extra ops lay dark bars across the belly).

Painted by position: a near-black hood over the crown and nape and down
through the eye into a broad moustache, pale cheeks behind it and a pale
throat, a slate back and upper wing darkening to the hand, an unbarred cream
upper breast and dark bars across the lower breast, belly and thighs, a
finely barred grey underwing, a slate tail, yellow cere and feet.

The shape changes are swapped in too: the hawk's broad, fingered wing (WING,
FINGERS, the wrist) becomes a falcon's long, narrow, pointed one with no
slotted primaries, swept back from a forward wrist; the tail is shorter and
narrower; the wrist joint moves with the wing (BONES). The lower breast is
plain cream with eight bold dark chevrons laid on it (near level only), where
barring by height alone came out as mottling on faces wider than the bars.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import hawk as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import Model, hash3, mix, rgb, smooth  # noqa: E402

NAME = "peregrine"
TITLE = "Peregrine falcon"
GAME_CREATURE = "peregrine"
K = 0.8  # the entry's scale against the hawk
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS

# ---------------------------------------------------------------- shape
# A falcon's wing in the hawk's wing frame (traced metres, before SCALE): out
# from the midline, leading and trailing edges back from the hawk's root
# leading edge, thickness. Long and narrow, the wrist a little forward of the
# root, the hand swept back to a sharp tip; the span about 2.35 times the
# glide length (the hawk's is 2.0), the root chord 0.29 of it (the hawk's 0.41).
WING = [
    (0.050, 0.000, 0.190, 0.028),
    (0.130, -0.008, 0.186, 0.024),
    (0.220, -0.016, 0.176, 0.020),
    (0.300, -0.020, 0.166, 0.016),  # the wrist
    (0.400, -0.006, 0.160, 0.012),
    (0.500, 0.024, 0.164, 0.010),
    (0.600, 0.068, 0.178, 0.008),
    (0.690, 0.124, 0.198, 0.006),
    (0.765, 0.192, 0.222, 0.004),
]
WRIST_I = 3
WRIST_X = WING[WRIST_I][0]
WRIST_LEAD = WING[WRIST_I][1]
HAND_X = 0.33  # the coverts end, the hand's flight feathers begin
FAR_WING = (0, 2, 3, 5, 7, 8)
NOTCH = 0.004
FINGERS = []
# a shorter, narrower tail, square-ended: the hawk's rows drawn in toward the
# root by 0.85, the fan narrowed
TAIL = [(base.TAIL[0][0] + (z - base.TAIL[0][0]) * 0.85, base.TAIL[0][1] + (y - base.TAIL[0][1]) * 0.85, w, h, dr)
        for (z, y, _, h, dr), w in zip(base.TAIL, (0.032, 0.044, 0.054, 0.060, 0.062))]


def _wrist(side):
    return base.wing_point(side, WRIST_X, 0.0, WRIST_LEAD)


TRACED_BONES = [(b, p, tuple(_wrist(-1 if b.endswith("_l_tip") else 1)) if b.endswith("_tip") else j, L)
                for b, p, j, L in base.BONES]
BONES = [(b, p, j, L * K) for b, p, j, L in TRACED_BONES]  # blends are game metres
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
WING_FOLD = base.WING_FOLD
# for views.py's eye.png
EYE_S, EYE_UP = base.EYE_S, base.EYE_UP
HEAD_BACK = base.HEAD_BACK + np.array([0.0, base.FLOOR, 0.0])
HEAD_NOSE = base.HEAD_NOSE + np.array([0.0, base.FLOOR, 0.0])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def tone(c, seed):
    return hash3(c * seed) * 0.5 + 0.5


def head_s_dy(c):
    s = (c[2] - base.HEAD_BACK[2]) / (base.HEAD_NOSE[2] - base.HEAD_BACK[2])
    return s, c[1] - base.head_at(s)[1]

SLATE = rgb(92, 100, 118)
SLATE_DARK = rgb(70, 78, 96)
HOOD = rgb(36, 40, 50)
CREAM = rgb(234, 228, 216)
CREAM_SHADE = rgb(210, 204, 192)
BARS = rgb(72, 78, 94)
YELLOW = rgb(226, 200, 70)
EYE = base.EYE
ACCENTS = [EYE, YELLOW, base.TALON]


# A few bold dark chevrons on a plain cream lower breast and belly, each a
# thin V laid on the body and lifted 3 mm (4 triangles, near level only).
# Barring by height alone came out as mottling on faces wider than the bars,
# and cutting bars into the faces (`kit.split_at`) cost 500 triangles.
# (x, y) of each chevron's point at the midline side, rest frame.
CHEVRONS = [(-0.024, 0.262), (0.024, 0.262),
            (-0.050, 0.222), (0.0, 0.222), (0.050, 0.222),
            (-0.030, 0.182), (0.030, 0.182),
            (0.0, 0.145)]
CHEV_A, CHEV_H, CHEV_T = 0.022, 0.012, 0.012  # half-width, rise of the arms, arm depth
CHEV_LIFT = 0.003


def barred(c):
    return mix(CREAM, CREAM_SHADE, 0.5 * tone(c, 23.0))


_body = base.body


def body(m, level, round_=False):
    """The hawk's body with the chevrons laid on it, in one part."""
    tmp = Model()
    _body(tmp, level, round_)
    V, T, C = tmp.arrays()
    V, T, C = np.asarray(V, float), np.asarray(T, int), [np.asarray(c, float) for c in C]
    if level == 0:
        BV, BT = V.copy(), T.copy()
        dz = np.array([0.0, 0.0, 1.0])
        for x, y in CHEVRONS:
            p, n = base.surface_hit(BV, BT, np.array([x, y, -0.6]), dz)
            if p is None:
                continue
            # n faces back along the ray: out of the breast
            up = np.array([0.0, 1.0, 0.0])
            v = up - n * (up @ n)
            v /= np.linalg.norm(v)
            u = np.cross(v, n)
            pts2 = [(-CHEV_A, CHEV_H), (0.0, 0.0), (CHEV_A, CHEV_H),
                    (-CHEV_A, CHEV_H + CHEV_T), (0.0, CHEV_T), (CHEV_A, CHEV_H + CHEV_T)]
            q = []
            for a2, b2 in pts2:
                g = p + u * a2 + v * b2
                h, hn = base.surface_hit(BV, BT, g + n * 0.05, -n)
                q.append((h if h is not None else g) + n * CHEV_LIFT)
            q = np.array(q)
            tri = np.array([(0, 1, 4), (0, 4, 3), (1, 2, 5), (1, 5, 4)])
            f = np.cross(q[tri[0, 1]] - q[tri[0, 0]], q[tri[0, 2]] - q[tri[0, 0]])
            if f @ n < 0:
                tri = tri[:, ::-1]
            k = len(V)
            V = np.vstack([V, q])
            T = np.vstack([T, tri + k])
            C += [np.asarray(mix(BARS, SLATE_DARK, 0.3 * tone(q[t].mean(0), 23.0)), float) for t in tri]
    m.add(V, T, C)


def body_colour(c, i, j):
    z, y = c[2], c[1]
    d = y - base.spine_frame(z)[1]
    if z < -0.055 and y > 0.33:  # the hood down the nape
        return mix(HOOD, SLATE_DARK, 0.3 * tone(c, 23.0))
    if d > -0.01:  # the slate back, darker barred
        return mix(SLATE, SLATE_DARK, 0.6 * tone(c, 23.0))
    if y > 0.31:  # the unbarred upper breast
        return mix(CREAM, CREAM_SHADE, 0.5 * tone(c, 23.0))
    return barred(c)


def head_colour(c, i, j):
    s, dy = head_s_dy(c)
    if dy > -0.004:  # the hood
        return mix(HOOD, SLATE_DARK, 0.25 * tone(c, 29.0))
    if abs(c[0]) < 0.018 and s > 0.15:  # the pale throat between the moustaches
        return mix(CREAM, CREAM_SHADE, 0.3 * tone(c, 29.0))
    if s > 0.48:  # the moustache, down from the eye
        return mix(HOOD, SLATE_DARK, 0.25 * tone(c, 29.0))
    return mix(CREAM, CREAM_SHADE, 0.3 * tone(c, 29.0))  # the pale cheek behind it


COLOURS = dict(
    CROWN=HOOD, HEAD_COL=HOOD, BACK=SLATE, COVERT=SLATE, COVERT_LIGHT=rgb(108, 116, 134), REMIGES=rgb(80, 88, 104),
    PRIMARY=rgb(48, 54, 68), UNDERWING=rgb(196, 194, 192), BREAST_SHADE=rgb(150, 154, 164), BAR=rgb(120, 124, 136),
    TAIL_COL=rgb(74, 80, 96), TAIL_LIGHT=rgb(58, 64, 80), TAIL_UNDER=rgb(170, 170, 172), THIGH=CREAM,
    BREAST=CREAM, STREAK=BARS, FOOT=YELLOW, CERE=YELLOW, BEAK=rgb(96, 100, 108), BEAK_TIP=rgb(44, 46, 52),
    LID=YELLOW,
)
SWAPS = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, head_colour=head_colour, body=body,
             WING=WING, WRIST_X=WRIST_X, WRIST_LEAD=WRIST_LEAD, HAND_X=HAND_X, FAR_WING=FAR_WING,
             NOTCH=NOTCH, FINGERS=FINGERS, TAIL=TAIL, BONES=TRACED_BONES)

def build(*a, **k):
    return swapped(base, SWAPS, base.build, *a, **k)


def build_folded(*a, **k):
    return swapped(base, SWAPS, base.build_folded, *a, **k)


def pose_wings(*a, **k):
    return swapped(base, SWAPS, base.pose_wings, *a, **k)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
