"""Grey squirrel: the red squirrel (red_squirrel.py) in a grey coat, no sheet.

The game's red squirrel is `like` squirrel at 0.9 and the Douglas at 0.85, so
the grey squirrel, their parent, is the red squirrel's mesh at 1/0.9 of it,
with the same rig, joints and graze numbers. What changes: a grey coat
(library/creatures/squirrel.json coat 150,150,146) with a faint brown cast
along the back, crown and the outsides of the legs, as on a real grey
squirrel; a pale cream-white front from the chin down the chest and belly
(belly 240,236,228), broader than the red's; short rounded ears with no
tufts; a grey plume, silvery outside and darker in the curl.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import red_squirrel as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import full_ring, hash3, mix, rgb, skin, smooth, unit  # noqa: E402

NAME = "squirrel"
TITLE = "Grey squirrel"
GAME_CREATURE = "squirrel"
K = 1.0 / 0.9                 # the voxel red squirrel is this one at 0.9
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS              # no sheet of its own: the red squirrel's, for overlay.py's scale only
# export.py reads blends as game metres on the scaled model, so they grow with SCALE
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
# views.py aims eye.png along the head axis (traced metres, as the base's)
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.head_at

COLOURS = dict(
    # An eastern grey squirrel's coat (the user found the library's 150,150,146 too
    # pale): a mid grey on the flanks, washed brown-tan along the back, crown
    # and the outsides of the legs. No paler than the voxel squirrel in hero.png.
    COAT=rgb(118, 116, 112),
    COAT_TOP=rgb(122, 110, 94),    # the brown-tan wash along the back
    COAT_DARK=rgb(86, 82, 78),     # creases, the haunch's shade
    CREAM=rgb(226, 214, 192),      # the front, warmer than the library's belly
    FACE=rgb(120, 110, 98),        # the crown and face, brown-tan
    MUZZLE=rgb(206, 194, 172),
    PAW=rgb(128, 112, 94),         # tan feet and outsides of the legs
    TAIL=rgb(255, 255, 255),       # placeholders: tail() repaints the plume
    TAIL_DARK=rgb(0, 0, 0),
    EAR_IN=rgb(160, 136, 116),
    NOSE=rgb(36, 28, 24),          # the library dark
)
EAR_BACK = rgb(150, 140, 126)      # a paler edge behind the ear
GRIZZLE = rgb(98, 94, 88)          # the plume's dark grizzled body
FRINGE = rgb(178, 174, 166)        # its pale fringe, on the outside of the curl


def body_colour(c, *_):
    """The red squirrel's, with a narrower cream front: a strip under the
    belly and a bib on the chest that stop short of the flanks."""
    x, y, z = c
    B = base
    col = mix(B.COAT, B.COAT_TOP, smooth(0.095, 0.118, y))
    under = smooth(0.052, 0.046, y) * smooth(0.022, 0.012, abs(x))
    chest = smooth(-0.045, -0.065, z) * smooth(0.098, 0.084, y) * smooth(0.020, 0.011, abs(x))
    col = mix(col, B.CREAM, max(under, chest))
    crease = smooth(0.006, 0.0, abs(z - 0.030)) * smooth(0.06, 0.08, y) * smooth(0.11, 0.09, y)
    shade = smooth(0.04, 0.08, z) * smooth(0.09, 0.06, y) * smooth(0.02, 0.04, abs(x))
    return mix(col, B.COAT_DARK, max(0.3 * crease, 0.4 * shade))


# Short round ears at the back of the skull, no tufts (as the Douglas's)
EAR_TIP = np.array([0.021, 0.146, -0.067])


def ear(m, level, side):
    s3 = np.array([side, 1.0, 1.0])
    base_p, tip = base.EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base_p)
    face = unit(np.array([0.45 * side, 0.0, -1.0]))  # the hollow opens forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base_p)
    rows = [(-0.55, 0.006, 0.003), (0.05, 0.011, 0.0035), (0.45, 0.012, 0.0035), (0.82, 0.009, 0.003)]
    if level:
        rows = [rows[0], rows[2], rows[3]]
    rings = []
    for s, w, th in rows:
        c = base_p + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c - face * th * 0.2, c - across * w + face * th * 0.45,
                               c - across * 0.6 * w - face * th, c + across * 0.6 * w - face * th]))

    def col(c, i, j):
        f = (c - base_p) @ axis / L
        if j == 1 and 0.0 < f < 0.85:
            return base.EAR_IN
        return EAR_BACK if j >= 3 else base.FACE

    skin(m, rings, col, start="flat", end=base_p + axis * L * 1.04)


ACCENTS = [base.LID, base.EYE, COLOURS["NOSE"], base.CLAW]


# ------------------------------------------------------------------ budget
# The voxel grey squirrel bakes to 764 triangles near; the red squirrel's near
# level is 1,092. At the near level this keeps the red squirrel's seven-point
# body section and nine-point head profile with its six-point eye, and the
# plume's six shaggy sides, on fewer rings and rows, and takes the neck, ears
# and legs at the far level's rows (the leg rows are the same at both levels,
# so the joints match). The far level is the red squirrel's far level.

_body, _neck, _head, _leg, _tail = base.body, base.neck, base.head, base.leg, base.tail
BODY_NEAR = (0, 2, 5, 7, 10)
# six head rows; the fourth stays the eye row, which head() reads as HEAD[3]
HEAD_NEAR = [base.HEAD[i] for i in (0, 1, 2, 3, 5, 7)]


def body(m, level):
    if level:
        return _body(m, level)
    rows = [base.BODY[i] for i in BODY_NEAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(base.section(top, bot, w, k, 0))]) for z, top, bot, w, k in rows]
    skin(m, rings, base.body_colour, start=(0, 0.092, -0.078), end=(0, 0.062, 0.095), jitter=0.0005,
         organic=base.ORGANIC)


def head(m, level):
    if level:
        return _head(m, level)
    keep = base.HEAD
    base.HEAD = HEAD_NEAR
    try:
        return _head(m, 0)
    finally:
        base.HEAD = keep


def neck(m, level):
    return _neck(m, 1)


def leg(m, level, *a):
    return _leg(m, 1, *a)


# the plume keeps the near level's six shaggy sides on seven of its ten rings
TAIL_NEAR = [base.TAIL_PATH[i] for i in (0, 1, 2, 4, 6, 8, 9)]


def tail(m, level):
    """The red squirrel's plume, repainted: the base paints it from TAIL (the
    outside of the curl) to TAIL_DARK (the inside and the stem), which COLOURS
    sets to white and black, so each face's lightness says where it lies. That
    becomes the dark grizzled body with a pale fringe on the outside."""
    c0 = len(m.C)
    if level:
        _tail(m, level)
    else:
        keep = base.TAIL_PATH
        base.TAIL_PATH = TAIL_NEAR
        try:
            _tail(m, 0)
        finally:
            base.TAIL_PATH = keep
    V, T = np.vstack(m.V), np.vstack(m.T)[c0:]
    for k, tri in zip(range(c0, len(m.C)), T):
        t = float(np.mean(m.C[k]))
        col = mix(GRIZZLE, FRINGE, smooth(0.80, 0.98, t))
        grizzle = 1.0 + 0.10 * hash3(V[tri].mean(0) * 91.0)  # a face's own tone, mirrored
        m.C[k] = np.clip(col * grizzle, 0, 1)


def ear_part(m, level, side):
    return ear(m, 1, side)


def build(level=0, head_turn=22.0, rest=False):
    """red_squirrel.build with this module's colours, ears and size, put back
    afterwards so the red squirrel in the same process keeps its own."""
    swaps = dict(COLOURS, SCALE=SCALE, body_colour=body_colour, ear=ear_part, body=body, head=head, neck=neck,
                 leg=leg, tail=tail)
    return swapped(base, swaps, base.build, level, head_turn, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
