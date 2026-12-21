"""Alpine ibex: the bighorn ram (bighorn.py) recoloured for the library's
`ibex` ("a stocky grey-brown wild goat of the cliffs"; coat 120,108,92, light
180,170,154, horn 150,132,104, scale 1.1).

The bighorn's colour constants carry it: a grey-brown coat, a darker band
along the lower flank (the bighorn's shade row) over a pale belly, a muted
pale rump in place of the bighorn's white patch, dark brown legs, a grey-brown
face with a paler muzzle and chin, and horns in the entry's dull horn colour.
The bighorn's horns curl a full turn round the ears; an ibex's rise from the
crown and sweep back over the back in one long scimitar (0.93 m along the
curve at the entry's scale), dark grey-brown, with knobbed ridges across the
front. They replace the bighorn's through its `HORN_PATH` and `horns` globals
(`ibex_horns` here), which also hangs a short dark beard under the chin.

Built through `_form.swapped` (2026-12-17: alternate colours for the
animals made that day).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bighorn as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import catmull, mix, path_frames, rgb, skin, transport, unit  # noqa: E402

NAME = "ibex"
TITLE = "Alpine ibex"
GAME_CREATURE = "ibex"
K = 1.1  # the entry's scale against the bighorn
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(v * K for v in base.HEAD_FOCUS)
ORGANIC = base.ORGANIC
REFS = base.REFS
BONES = [(b, p, j, L * K) for b, p, j, L in base.BONES]  # blends are game metres
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = base.FEED
HEAD_BACK, HEAD_NOSE, EYE_S, EYE_UP, head_at = base.HEAD_BACK, base.HEAD_NOSE, base.EYE_S, base.EYE_UP, base.head_at

COLOURS = dict(
    COAT=rgb(124, 112, 96), COAT_TOP=rgb(138, 126, 108), COAT_SHADE=rgb(92, 82, 70), BELLY=rgb(180, 170, 154),
    WHITE=rgb(164, 154, 138), FACE=rgb(116, 104, 88), FACE_SHADE=rgb(94, 84, 72), MUZZLE=rgb(156, 146, 130),
    CHIN=rgb(176, 166, 150), LEG=rgb(86, 74, 62), LEG_SHADE=rgb(76, 66, 56), EAR_IN=rgb(150, 136, 118),
    TAIL=rgb(70, 60, 50), HORN=rgb(82, 73, 62), HORN_RIDGE=rgb(96, 86, 73), HORN_TIP=rgb(70, 63, 54),
)
BEARD = rgb(64, 56, 48)
ACCENTS = [base.NOSE, base.HOOF, base.EYE]  # not the horn ridge: within 0.06 of the coat

# The ibex's horn centreline (one side, +x) and radius, in the bighorn's traced
# metres: from inside the skull up out of the crown just behind the eyes, then
# back in one arc over the neck, the tips above the withers and a little apart.
HORN_PATH = [
    (0.028, 1.17, -0.770, 0.040),  # rooted inside the skull
    (0.036, 1.25, -0.760, 0.046),  # the crown
    (0.048, 1.33, -0.725, 0.045),
    (0.062, 1.40, -0.670, 0.043),
    (0.078, 1.455, -0.600, 0.040),
    (0.095, 1.49, -0.520, 0.036),
    (0.113, 1.505, -0.435, 0.032),
    (0.132, 1.500, -0.350, 0.027),
    (0.150, 1.475, -0.270, 0.022),
    (0.166, 1.44, -0.200, 0.016),
    (0.180, 1.395, -0.140, 0.009),
]
# The section in (front, out) shares of the radius: a broad flat front, where
# the knobs are, rounding to a narrow back. Every other ring's front stands
# further forward and wider: the knob.
HORN_SECTION = [(0.75, 0.85), (0.75, -0.85), (-0.45, -0.70), (-1.05, 0.0), (-0.45, 0.70)]
KNOB = (1.35, 1.12)  # a knob ring's front and width, against a plain ring


def ibex_horns(m, level, side):
    """A scimitar horn swept back over the neck, its front the outside of the
    curve; at the near level every other ring is a knob (a darker groove
    between). At the far level four sides and no knobs. On the second side, the beard."""
    s = np.array([side, 1.0, 1.0])
    P = np.array([s * np.array(p[:3]) for p in base.HORN_PATH])
    R = np.array([p[3] for p in base.HORN_PATH])
    pts = catmull(P, 2 if level == 0 else 1)
    rad = np.interp(np.linspace(0, len(R) - 1, len(pts)), np.arange(len(R)), R)
    nr = len(pts)
    fr = transport(pts)
    rings, cols = [], []
    for i, (p, (t, _, _)) in enumerate(zip(pts, fr)):
        # the front: away from the curve's centre (the outside of the sweep)
        k = pts[min(i + 1, nr - 1)] - 2 * p + pts[max(i - 1, 0)] if 0 < i < nr - 1 else None
        if k is None or np.linalg.norm(k - t * (k @ t)) < 1e-6:
            k = (pts[1] - 2 * pts[0] + pts[2]) if i == 0 else (pts[-1] - 2 * pts[-2] + pts[-3])
        f = -unit(k - t * (k @ t))
        o = unit(np.cross(t, f))
        g = i / (nr - 1)
        knob = level == 0 and 0.08 < g < 0.86 and i % 2 == 1
        sec = HORN_SECTION if level == 0 else [(1.0, 0.0), (0.0, -0.85), (-1.0, 0.0), (0.0, 0.85)]
        r = rad[i]
        ring = []
        for a, b in sec:
            if knob and a > 0:
                a, b = a * KNOB[0], b * KNOB[1]
            ring.append(p + f * a * r + o * b * r)
        rings.append(np.array(ring))
        cols.append(base.HORN_TIP if g > 0.86 else (base.HORN_RIDGE if knob else base.HORN))
    skin(m, rings, lambda c, i, j: cols[min(max(i, 0), nr - 1)], start=pts[0] - fr[0][0] * 0.02,
         end=pts[-1] + fr[-1][0] * 0.02)
    if side == 1:
        beard(m, level)


def beard(m, level):
    """A short dark wedge hanging from under the chin, sloping back into the
    throat at its root so it reads as hair on the jaw, not a peg."""
    ss = [s for s, _ in base.HEAD]
    t, u, v = path_frames([base.head_at(0.70), base.head_at(0.74)])[0]
    below = lambda s: float(np.interp(s, ss, [h[2] for _, h in base.HEAD]))  # noqa: E731
    root = base.head_at(0.70) - v * (below(0.70) * 0.55)  # sunk in the jaw, so no light gap shows over it
    mid = base.head_at(0.70) - v * (below(0.70) * 1.0 + 0.022) - t * 0.012
    tip = base.head_at(0.68) - v * (below(0.68) + 0.080) - t * 0.035
    path = [root, mid, tip]
    rows = [(0.026, 0.040), (0.020, 0.032), (0.008, 0.014)] if level == 0 else [(0.022, 0.034), (0.016, 0.024)]
    if level:
        path = [root, mid]
    fr = path_frames(path, lateral=np.array([1.0, 0, 0]), flip_up=False)
    rings = []
    for p, (tt, uu, vv), (w, d) in zip(path, fr, rows):
        # a lens: narrow across, deeper fore and aft (vv lies along the head's axis here)
        ring = [(0.0, d), (w, 0.0), (0.0, -d), (-w, 0.0)] if level else \
            [(0.0, d), (w * 0.8, d * 0.5), (w * 0.8, -d * 0.5), (0.0, -d), (-w * 0.8, -d * 0.5), (-w * 0.8, d * 0.5)]
        rings.append(np.array([p + uu * x + vv * y for x, y in ring]))
    skin(m, rings, lambda c, i, j: BEARD if i >= 1 else mix(BEARD, base.FACE_SHADE, 0.4), start="flat",
         end=tip + (tip - mid) * 0.25)


def build(level=0, head_turn=18.0, shape=None, rest=False, scale=None):
    names = dict(COLOURS, HORN_PATH=HORN_PATH, horns=ibex_horns)
    return swapped(base, names, base.build, level, head_turn, shape, rest, SCALE if scale is None else scale)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
