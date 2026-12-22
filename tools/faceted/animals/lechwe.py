"""Red lechwe ram: the whitetail buck (deer.py) reshaped and recoloured, with no sheet.

Built through `_form.swapped` on deer.py. The hindquarters stand higher than the
shoulders: the body's rings are lifted toward the rump (`LIFT` at the haunch), the
hind legs lengthened above the hock by as much, and the tail and the hind leg joints
moved with them. Chestnut coat, white belly, throat and chin, black down the front
of each foreleg (faces of the fore leg skins facing forward below the elbow,
repainted after each leg is built). The antlers are swapped for long ridged lyre
horns: from the crown back and up, out and in again, the tips turned up and
forward, every other ring fatter and darker over the lower two thirds (as on the
saiga and steppe sheep).

The ewe (lechwe_female.py) runs the same swaps over deer_female.py, hornless.

Size: library/creatures/lechwe.json is `like: deer` at `scale` 0.95, so the ram is
built at 0.95 of the faceted deer's final size (deer.SCALE times its sizes.json
1.1824).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _whitetail as wt  # noqa: E402
import deer as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, catmull, mix, path_frames, place, poly, rgb, skin, smooth, transport  # noqa: E402

NAME = "lechwe"
TITLE = "Red lechwe ram"
GAME_CREATURE = "lechwe"
K = 1.1824 * 0.95
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
HEAD_BACK, HEAD_NOSE, head_at, SHAPE = base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.SHAPE

COLOURS = dict(
    COAT=rgb(176, 118, 68),
    COAT_TOP=rgb(164, 106, 60),
    HIND_LEG=rgb(168, 112, 66),
    COAT_DARK=rgb(190, 138, 90),  # the lower flanks are paler on a lechwe
    MANE=rgb(162, 106, 62),
    FACE=rgb(158, 104, 62),
    MUZZLE=rgb(146, 98, 62),
    NOSE_PAD=rgb(34, 28, 26),
    NOSE=rgb(22, 18, 17),
    LEG=rgb(164, 110, 64),
    HOOF=rgb(40, 34, 30),
    RUMP=rgb(162, 106, 60),
    WHITE=rgb(240, 236, 228),
    EAR_IN=rgb(236, 230, 220),
    EAR_RIM=rgb(60, 42, 30),
)
LEG_BLACK = rgb(34, 28, 25)
EYE_RING = rgb(232, 214, 186)
HORN = rgb(70, 58, 46)
HORN_RIDGE = rgb(52, 43, 35)
HORN_TIP = rgb(196, 182, 156)
ACCENTS = [COLOURS["NOSE"], COLOURS["NOSE_PAD"], LEG_BLACK]

LIFT = 0.12  # how much higher the haunch stands, in deer.py's traced metres


def lift_z(z):
    """The body's lift at z: none at the shoulders, LIFT over the haunch."""
    return LIFT * smooth(-0.25, 0.65, z)


def lift_leg(y):
    """A hind leg row's lift at height y: none at the hoof, LIFT at the hip."""
    return LIFT * smooth(0.25, 1.40, y)


def swaps(mod, colours, with_horns, tail_root, black_top=0.86):
    """The names to set on `mod` (deer or deer_female) for a lechwe; tail_root is the
    deer tail's root inside the rump, before the lift."""
    plain_body_colour, plain_leg, plain_body = mod.body_colour, mod.leg, mod.body
    body_rows = [(z, top + lift_z(z), bot + lift_z(z) * 0.8, w, k) for z, top, bot, w, k in mod.BODY]
    hind = [(x, z, y + lift_leg(y), w, f, b) for x, z, y, w, f, b in mod.HIND]

    def body_colour(c, *a):
        # the deer's colours, looked up where the point was before the lift
        return plain_body_colour(np.array([c[0], c[1] - lift_z(c[2]), c[2]]), *a)

    def leg(m, level, side, fore, rest=False):
        k0, c0 = len(m.V), len(m.C)
        plain_leg(m, level, side, fore, rest)
        if not fore:
            return
        V = m.V[k0]
        T = m.T[k0] - sum(len(v) for v in m.V[:k0])
        for f, tri in enumerate(T):
            c = V[tri].mean(0)
            a, b, d = V[tri]
            n = np.cross(b - a, d - a)
            n = n / (np.linalg.norm(n) + 1e-12)
            if 0.09 < c[1] < black_top and -n[2] > 0.45:  # faces turned forward
                m.C[c0 + f] = LEG_BLACK  # the black front of the foreleg

    def body(m, level):
        k0 = len(m.V)
        plain_body(m, level)
        V = m.V[k0].copy()
        V[np.argmax(V[:, 2]), 1] += lift_z(1.12)  # the end cap's point, behind the lifted rump
        m.V[k0] = V

    def tail(m, level):
        """A slim tail in the coat's colour with a dark tuft, rooted in the lifted rump."""
        root = np.array(tail_root, float) + UP * LIFT
        path = [root, root + np.array([0, -0.04, 0.12]), root + np.array([0, -0.18, 0.18]),
                root + np.array([0, -0.34, 0.20])]
        fr = path_frames(path, flip_up=False)
        rings = [place(p, u, v, poly(5, w, w * 0.75, np.pi / 2)) for p, (t, u, v), w in zip(path, fr, (0.05, 0.05, 0.042, 0.045))]
        tip_y = path[2][1] - 0.04
        under_c = colours["WHITE"]

        def col(c, i, j):
            if c[1] < tip_y:
                return LEG_BLACK
            return under_c if c[2] > np.interp(-c[1], [-p[1] for p in path], [p[2] for p in path]) + 0.02 else colours["RUMP"]

        skin(m, rings, col, start="flat", end=path[-1] + fr[-1][0] * 0.06, organic=base.ORGANIC)

    head = wt.coat(mod.head, colours["MANE"], colours["MUZZLE"], EYE_RING)
    out = dict(colours, head=head, BODY=body_rows, HIND=hind, body_colour=body_colour, body=body, leg=leg, tail=tail)
    if with_horns:
        out["antler"] = horn
    return out


def bones(mod, k, neck_j=None, neck_blend=None):
    """mod.BONES with the hind legs and tail lifted, the neck joint moved if given,
    and every blend scaled by k (export.py reads them as game metres)."""
    out = []
    for b, p, j, L in mod.BONES:
        if j is not None and (b.startswith("leg_h") or b == "tail"):
            j = (j[0], j[1] + (LIFT if b == "tail" else lift_leg(j[1])), j[2])
        if b == "neck" and neck_j is not None:
            j, L = neck_j, neck_blend
        out.append((b, p, j, L * k))
    return out


def horn(m, level, side):
    """A long lyre horn, ridged, rising from the crown: back and up along the line
    of the face, out, then in, the tips turned up and a little forward."""
    sx = np.array([side, 1.0, 1.0])
    t, u, v = path_frames([base.head_at(0.2), base.head_at(0.3)])[0]
    ped = base.head_at(0.12) - u * side * 0.065 + v * 0.13
    path = [(0.0, 0.0, 0.0), (0.04, 0.13, 0.13), (0.12, 0.28, 0.27), (0.19, 0.46, 0.33),
            (0.19, 0.63, 0.29), (0.16, 0.77, 0.19), (0.19, 0.86, 0.06)]
    pts = np.array(catmull([ped + sx * np.array(p) for p in path], 2 if level == 0 else 1))
    nr = len(pts)
    fr = transport(pts)
    rings, cols = [], []
    for i, (p, (tt, uu, vv)) in enumerate(zip(pts, fr)):
        f = i / (nr - 1)
        r = 0.050 * (1 - f) + 0.010 * f
        ridged = f < 0.66
        if ridged and level == 0 and i % 2 == 1:
            r *= 1.14  # a ridge
        rings.append(place(p, uu, vv, poly(5 if level == 0 else 4, r, r, 0.0)))
        cols.append(HORN_TIP if f > 0.86 else (HORN_RIDGE if ridged and i % 2 == 1 else HORN))
    skin(m, rings, lambda c, i, j: cols[min(max(i, 0), nr - 1)], start=pts[0] - fr[0][0] * 0.04,
         end=pts[-1] + fr[-1][0] * 0.03)


# The deer buck's neck joint leaves its nose half a metre up when it grazes; low in
# the chest, as on the doe, the 1.3 rad turn brings the head to the grass.
NECK_J = (0.0, 1.10, -0.58)
BONES = bones(base, K, NECK_J, 0.60)
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = {"feed_head": 0.15, "feed_crouch": 0.05}
SWAP = swaps(base, COLOURS, True, tail_root=(0.0, 1.56, 0.98))


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    """deer.build with the lechwe's swaps; the deer's module is put back afterwards."""
    sh = dict(shape or {}, scale=SCALE)
    return swapped(base, dict(SWAP, BONES=BONES), base.build, level, head_turn, antlers, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
