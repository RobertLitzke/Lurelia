"""Salt tortoise: a giant form of the land tortoise (tortoise.py), with no sheet of its own.

library/creatures/salt_tortoise.json is the Mirror's giant (saltmirror): a
shell 7.4 m long and 4.8 m high, bleached grey-white, its scutes showing
growth rings, the rim worn and nicked, salt crusted on the back and low down
where it lies in the brine; a heavy wrinkled head on a thick neck and pillar
legs with big scales down the front. It has its own sprawler rig: the
tortoise's bones plus three rigid shell quarters (shell_fr, shell_bl,
shell_br) the voxel model splits its shell into. The mesh's carapace is one
piece on `body`; the quarter bones get joints and no faces.

So this is the tortoise's code through `_form.swapped`:

- every colour from the entry's materials (shell, scute, rim, belly, skin,
  scale, wrinkle, dark, eye);
- a dome a little lower over the rim than the tortoise's, as the voxel
  shell is (4.65 m to the top on a 10.6 m animal), and a thicker neck and
  head (`NECK_HEAD` rows widened);
- after the build, each scute's raised centre painted lighter than its
  bevelled edge (the growth rings: the near level's inner ring), salt
  crust by place on the ridge and low on the marginals and the feet, and a
  few marginals darkened as nicks.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import tortoise as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, hash3, mix, path_frames, place, rgb, skin, smooth  # noqa: E402

NAME = "salt_tortoise"
TITLE = "Salt tortoise"
GAME_CREATURE = "salt_tortoise"
SCALE = 7.15  # traced metres (the tortoise's tables) to the voxel salt tortoise's length
K = SCALE / base.SCALE
REFS = base.REFS
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = dict(base.FEED, feed_head=0.86)  # its neck is slung low already: at the tortoise's 1.3 the head went 1.4 m underground

# The voxel salt tortoise lies low, its rim near the brine and its head
# carried low and forward on a thick neck, where the tortoise's sheet stands
# tall with the head raised. So every height is let down by LOW (traced
# metres), the legs' rows by a share that runs out at the sole.
LOW = 0.10


def low(y):
    return y - LOW * min(max(y / 0.30, 0.0), 1.0)


# the tortoise's bones (blends in game metres, so scaled), plus the voxel
# rig's three rigid shell quarters, joints at their rim corners (traced
# metres, from the entry's voxel joints over this SCALE); no faces bind to them
BONES = [(b, p, (j[0], low(j[1]), j[2]), L * K) for b, p, j, L in base.BONES] + [
    ("shell_fr", "body", (0.32, 0.18, -0.48), 0.0),
    ("shell_bl", "body", (-0.32, 0.18, 0.33), 0.0),
    ("shell_br", "body", (0.32, 0.18, 0.33), 0.0),
]

# library/creatures/salt_tortoise.json
SHELL_C = rgb(176, 170, 156)
SCUTE = rgb(118, 112, 100)
RIM = rgb(150, 144, 132)
BELLY = rgb(196, 186, 166)
SKIN = rgb(134, 128, 116)
DARK = rgb(40, 36, 34)
SALT = rgb(226, 224, 216)
RING = rgb(152, 146, 134)
SCALE_C = rgb(112, 106, 94)
WRINKLE = rgb(104, 98, 88)
EYE = rgb(24, 20, 18)

COLOURS = dict(
    SHELL=SHELL_C, GOLD=mix(SHELL_C, SALT, 0.25), OLIVE=mix(SHELL_C, RING, 0.5), UMBER=mix(SHELL_C, SCUTE, 0.35),
    MARGIN=RIM, RIM_UNDER=mix(RIM, SCUTE, 0.6), BRIDGE=mix(BELLY, SKIN, 0.5), PLASTRON=BELLY,
    SKIN=SKIN, SKIN_LIGHT=mix(SKIN, RING, 0.5), SKIN_DARK=WRINKLE, SCALE_COL=mix(SCALE_C, RING, 0.35),
    FOOT=WRINKLE, CLAW=DARK, BEAK=mix(SCALE_C, DARK, 0.25), EYE=EYE,
)
ACCENTS = [EYE, DARK]

# the neck and head, low and forward, thick, with folds of wrinkled skin
# (rows alternately fuller and tighter); centre, half-width, above, below
NECK_HEAD = [
    ((0.0, 0.385, -0.400), 0.098, 0.090, 0.094),  # the root, inside the opening
    ((0.0, 0.440, -0.500), 0.112, 0.100, 0.118),  # folds of loose skin leaving the shell
    ((0.0, 0.480, -0.575), 0.098, 0.086, 0.100),
    ((0.0, 0.520, -0.645), 0.106, 0.092, 0.108),
    ((0.0, 0.550, -0.705), 0.094, 0.082, 0.096),
    ((0.0, 0.580, -0.765), 0.098, 0.080, 0.094),  # the back of the head
    ((0.0, 0.592, -0.830), 0.104, 0.076, 0.092),  # cheeks, the widest
    ((0.0, 0.598, -0.893), 0.082, 0.058, 0.074),
    ((0.0, 0.600, -0.940), 0.054, 0.037, 0.050),  # the blunt snout
]
NECK_HEAD = [((x, low(y), z), w, a, b) for (x, y, z), w, a, b in NECK_HEAD]
NOSE_TIP = np.array([0.0, low(0.590), -0.972])
EYE_Z, EYE_Y = -0.868, low(0.618)
HEAD_BACK = np.array([0.0, low(0.580), -0.765])
HEAD_NOSE = np.array([0.0, low(0.600), -0.972])
EYE_S = (HEAD_BACK[2] - EYE_Z) / (HEAD_BACK[2] - HEAD_NOSE[2])
EYE_UP = EYE_Y - (HEAD_BACK[1] + (HEAD_NOSE[1] - HEAD_BACK[1]) * EYE_S)
HEAD_FOCUS = tuple(np.array([0.0, low(0.60), -0.84]) * SCALE)


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_colour(c):
    x, y, z = c
    if z < -0.765:  # the head
        if z < -0.925:
            return base.BEAK
        if y < low(0.565):  # the jaw and throat
            return base.SKIN
        return base.SKIN_LIGHT
    # the neck: wrinkled, in bands across it, darker underneath
    fold = 0.5 + 0.5 * np.sin(z * 95.0 + 0.6 * hash3(c * 11.0))
    under = smooth(0.0, -0.07, y - (low(0.385) + (z + 0.40) * -0.55))
    return mix(mix(base.SKIN, base.SKIN_DARK, 0.45 * fold), base.SKIN_DARK, 0.5 * under)


def legrows(rows, k=1.10):
    return [(x, z, low(y) if y > 0 else 0.0, w * k, f * k, b * k) for x, z, y, w, f, b in rows]


def leg(m, level, side, fore, rest=False):
    """The tortoise's leg with seven sides near (pillars this big want more
    than five) and its big front scales in two tones."""
    rows = base.FORE if fore else base.HIND
    if level:
        rows = [rows[i] for i in base.FAR_LEG]
    else:  # a row between the forearm and the elbow: the pillar's knee
        mid = tuple(0.5 * (a + b) for a, b in zip(rows[1], rows[2]))
        mid = mid[:3] + tuple(q * 1.04 for q in mid[3:])
        rows = rows[:2] + [mid] + rows[2:]
    if rest:
        shift = 0.0
    elif fore:
        shift = 0.0 if side < 0 else base.FORE_STRIDE
    else:
        shift = 0.065 if side < 0 else 0.065 - base.HIND_STRIDE
    path = [np.array([x * side, y, z + shift * (1.0 - y / rows[0][2])]) for x, z, y, *_ in rows]
    sides = 7 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + (math.pi / 2 if sides == 4 else 0.0)
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            rings.append(np.array([p + np.array([xx, 0.0, yy]) for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        x, y, z = c
        if i >= n - 2 or y < 0.05:
            return base.FOOT
        if z < path[1][2] - 0.02 and y < low(0.34):
            return mix(base.SCALE_COL, base.SKIN, 0.5 + 0.5 * hash3(c * 21.0))
        return mix(base.SKIN_DARK, base.SKIN, smooth(0.15, 0.24, abs(x)))

    skin(m, rings, col, start=path[0] + UP * 0.01, end="flat", jitter=0.002 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * base.ORGANIC)
    if level == 0:
        base.claws(m, side, path[-2], rows[-2])


HEAD_JOINT = (0.0, low(0.32), -0.46)
SHAPE = dict(
    DOME=0.92, NARROW=1.08, NECK_HEAD=NECK_HEAD, NOSE_TIP=NOSE_TIP, EYE_Z=EYE_Z, EYE_Y=EYE_Y, HEAD_JOINT=HEAD_JOINT,
    head_colour=head_colour, BONES=BONES, leg=leg,
    RIM_Y=[low(y) for y in base.RIM_Y], TOP_Y=[low(y) for y in base.TOP_Y],
    BODY=[(z, low(t), low(b), w * 1.08) for z, t, b, w in base.BODY],
    FORE=legrows(base.FORE), HIND=legrows(base.HIND),
    TAIL=[((x, low(y), z), w) for (x, y, z), w in base.TAIL],
)


def salt(c):
    """1 where the crust lies (traced metres): the ridge's top and the low rim."""
    x, y, z = c
    rim = base.rim_y(z) + base.band_h(z)
    top = base.dome_y(0.0, z)
    up = (y - rim) / max(top - rim, 1e-3)
    h = hash3(np.array([1.3, 2.1 * x, 2.9 * z]) * 2.2)
    if up > 0.80 + 0.12 * h:  # on the back, in patches
        return True
    return y < 0.30 + 0.05 * h and abs(x) > 0.18  # the rim's foot and the feet, where it lies in the brine


def paint(V, T, C):
    """Growth rings, nicks and salt over the built mesh (inside the swap, so
    the shell's tables are this animal's)."""
    C = np.array(C, float)
    a0, a1 = RANGES["carapace"]
    for i in np.flatnonzero(np.all((T >= a0) & (T < a1), axis=1)):
        c = V[T[i]].mean(0) / SCALE
        x, y, z = c
        rim = base.rim_y(z) + base.band_h(z)
        if y > rim + 0.01 and abs(x) < base.plan_hw(z):
            # growth rings: the scute's bevelled edge darker than its raised centre
            if y - base.dome_y(x, z) < 0.45 * base.LIFT:
                C[i] = mix(C[i], SCUTE, 0.30)
        elif y > base.rim_y(z) - 0.02 and hash3(c * 9.7) > 0.55:
            C[i] = mix(C[i], SCUTE, 0.6)  # a nick in the worn rim
        if salt(c):
            C[i] = mix(SALT, C[i], 0.15 + 0.1 * hash3(c * 5.3))
    for part in ("fore_l", "fore_r", "hind_l", "hind_r"):
        a0, a1 = RANGES[part]
        for i in np.flatnonzero(np.all((T >= a0) & (T < a1), axis=1)):
            c = V[T[i]].mean(0) / SCALE
            if c[1] < 0.07 + 0.03 * hash3(c * 7.1):
                C[i] = mix(SALT, C[i], 0.3)  # brine dried on the feet
    return C


def build(level=0, head_turn=20.0, rest=False):
    names = dict(COLOURS, **SHAPE, SCALE=SCALE)
    V, T, C = swapped(base, names, base.build, level, head_turn, rest)
    return V, T, swapped(base, names, paint, V, T, C)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
