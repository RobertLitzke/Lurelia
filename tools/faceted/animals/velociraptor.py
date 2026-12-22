"""Velociraptor: the utahraptor's code (utahraptor.py) cut down to a small raptor, with no sheet.

library/creatures/velociraptor.json: a raptor the size of a big turkey, 2 m
long and half a metre at the hips, slim and long-legged for its size, with a
long low snout, feathered arms and tail fan and the sickle claw on each foot;
sandy buff spotted with brown, the wing feathers dark with pale tips. Its rig
has the utahraptor's bones, names and parents.

Built through `_form.swapped` on the utahraptor's tables, in its traced frame:

- slimmer: body, tail, neck, arms and thighs narrower;
- the neck less upright and the head carried lower and further forward, the
  skull longer and lower, narrowing to a long snout;
- every colour from the entry's materials; the spots are the utahraptor's
  mottle, its darker faces brown;
- then a warp in height (`warp`): everything above WARP_Y comes down by DROP,
  and below it the legs are squeezed to fit, so the hips stand at the
  entry's half metre (the utahraptor stands 1.95 m at 6 m long; a
  velociraptor stands lower for its length), and the whole is scaled to the
  voxel velociraptor's 2.07 m;
- the utahraptor's sprite feathers at its first density (about half the
  cards), in the entry's colours: contour feathers on the neck and back, dark
  fans with pale tips on the forearms and tail; no crest.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _raptor  # noqa: E402
import utahraptor as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb, unit  # noqa: E402

NAME = "velociraptor"
TITLE = "Velociraptor"
GAME_CREATURE = "velociraptor"
MAX_TRIS = (923, 509)  # (near, far) after export: no more than the model it replaced
SCALE = 0.335  # the utahraptor's traced metres to the voxel velociraptor's length
Z0 = base.Z0
REFS = {}
ORGANIC = base.ORGANIC
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS

# the height warp, in the utahraptor's traced metres
WARP_Y = 1.60
DROP = 0.50


def warp_y(y):
    y = np.asarray(y, float)
    return np.where(y < WARP_Y, y * (WARP_Y - DROP) / WARP_Y, y - DROP)


def warp(V):
    V = np.array(V, float)
    V[..., 1] = warp_y(V[..., 1])
    return V


# library/creatures/velociraptor.json
COAT = rgb(166, 132, 90)
DARK = rgb(84, 62, 40)
BELLY = rgb(222, 210, 182)
RUFF = rgb(178, 146, 104)
HEADC = rgb(152, 120, 84)
WING = rgb(70, 58, 46)
TIP = rgb(232, 226, 212)
SCALEC = rgb(120, 108, 88)
CLAW = rgb(40, 34, 30)
MOUTH = rgb(74, 42, 34)
EYE = rgb(22, 16, 12)  # black, as the skill asks (the entry's amber read as googly on the coyote)
LID = mix(HEADC, DARK, 0.6)
COLOURS = dict(
    HIDE=COAT, HIDE_LIGHT=mix(COAT, BELLY, 0.45), HIDE_DARK=mix(COAT, DARK, 0.95),
    MANTLE=mix(RUFF, DARK, 0.60), MANTLE_DARK=mix(RUFF, DARK, 0.85), CREST=mix(HEADC, DARK, 0.75),
    CREAM=BELLY, FEATHER_TIP=TIP, PALE=mix(BELLY, COAT, 0.45), FACE=HEADC, MASK=mix(HEADC, DARK, 0.4),
    LEG=mix(COAT, SCALEC, 0.5), SHIN=SCALEC, SHIN_FAR=mix(SCALEC, DARK, 0.3), FOOT=mix(SCALEC, BELLY, 0.15),
    CLAW=CLAW, MOUTH=MOUTH, LID=LID, EYE=EYE,
)
ACCENTS = [EYE, CLAW]

# ------------------------------------------------------------------ shape, in the utahraptor's frame
SLIM = 0.82
BODY = [(z, t, b, w * SLIM, k) for z, t, b, w, k in base.BODY]
TAIL = [(z, t, b, w * 0.85) for z, t, b, w in base.TAIL]
NECK = [  # less upright than the utahraptor's, carrying the head low and forward
    ((-1.30, 1.90), 0.21, 0.26, 0.28),
    ((-1.58, 2.00), 0.19, 0.22, 0.25),
    ((-1.80, 2.13), 0.17, 0.21, 0.21),
    ((-1.99, 2.28), 0.155, 0.20, 0.20),
    ((-2.17, 2.41), 0.145, 0.21, 0.19),  # inside the head's back
]
# a long, low skull narrowing to a long snout
HEAD_PTS = _raptor.shaped(x=0.80, y=0.80, snout=1.32, thin=0.78, eyes=1.08)
HEAD_AXIS = (0.0, 0.16, 1.12)
HEAD_BACK = np.array([0.0, 2.42, -2.13])
HEAD_NOSE = HEAD_BACK - unit(np.array(HEAD_AXIS)) * 180 * base.HEAD_PX
NOSE_AT = tuple(HEAD_NOSE)
HEAD_KW = dict(teeth=(2, 2, 2, 1, 0), cap=(248, 112))
EYE_S = base.EYE_S
EYE_UP = base.EYE_UP * 0.80
ARM = [(x * 0.85, z, y, w * 0.85, d * 0.85) for x, z, y, w, d in base.ARM]
HIND = [(x * 0.86, z, y, w * k, f * k, b * k) for (x, z, y, w, f, b), k in
        zip(base.HIND, (0.82, 0.82, 0.85, 0.88, 0.9, 0.9, 0.9, 0.9))]

# the library rig's bones, in the utahraptor's frame before the warp; blends in
# game metres on the final model
BONES = [
    ("body", None, (0.0, 1.95, -0.60), 0.0),
    ("neck", "body", (0.0, 2.05, -1.50), 0.45),
    ("head", "neck", (0.0, 2.20, -1.88), 0.40),
    ("arm_l", "body", (-0.27, 1.72, -1.42), 0.14),
    ("arm_r", "body", (0.27, 1.72, -1.42), 0.14),
    ("tail_1", "body", (0.0, 1.90, 0.35), 0.35),
    ("tail_2", "tail_1", (0.0, 1.98, 1.50), 0.40),
    ("leg_l", "body", (-0.34, 1.80, -0.30), 0.25),
    ("leg_l_low", "leg_l", (-0.39, 1.03, -0.20), 0.15),
    ("leg_r", "body", (0.34, 1.80, -0.30), 0.25),
    ("leg_r_low", "leg_r", (0.39, 1.03, -0.20), 0.15),
]
BONES = [(b, p, j, L * SCALE) for b, p, j, L in BONES]
# feeding at a kill: the neck joint high and forward in the neck root, so the
# 1.3 rad drop lays the head down without driving the snout into the ground;
# measured by script (shots/faceted/velociraptor/nose.py), the snout touches
# at the nibble's top (feed_head + 0.08). No crouch, as the utahraptor.
FEED = {"feed_head": -0.22, "feed_crouch": 0.0}

SHAPE = dict(BODY=BODY, TAIL=TAIL, NECK=NECK, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, NOSE_AT=NOSE_AT, HEAD_AXIS=HEAD_AXIS, HEAD_PTS=HEAD_PTS,
             HEAD_KW=HEAD_KW, IRIS=rgb(206, 150, 52), SNOUT_TIP=mix(HEADC, SCALEC, 0.6), HEAD_OVER=dict(SOCKET=mix(DARK, HEADC, 0.15)), EYE_S=EYE_S,
             EYE_UP=EYE_UP, ARM=ARM, HIND=HIND, BONES=BONES)
NAMES = dict(COLOURS, **SHAPE)


def head_at(s):
    """For views.py's eye.png, in the built model's frame."""
    p = HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s - np.array([0.0, 0.0, Z0])
    return warp(p) * SCALE


HEAD_FOCUS = tuple(head_at(0.45))


# ------------------------------------------------------------------ feathers
def _feathers():
    """The utahraptor's cards at its first density, in this animal's tables and
    colours, without the crest; warped as the mesh is (export.py scales)."""
    cards = swapped(base, NAMES, base._feathers, 1)
    out = []
    for bone, b, d, ln, w, col, kind in cards:
        if kind == "crest":
            continue
        b = np.array(b, float)
        f = np.array(col, float) / 255
        if bone.startswith("arm"):
            b[0] *= 0.85  # the slimmer arm
            t = float(np.clip((f - WING) @ (TIP - WING) / ((TIP - WING) @ (TIP - WING)), 0, 1))
            col = mix(WING, TIP, 0.15 + 0.5 * t)
        elif bone == "tail_2":
            t = float(np.clip((b[2] - 1.6) / 1.4, 0, 1))
            col = mix(WING, TIP, 0.2 + 0.6 * t)
        else:
            col = mix(RUFF, DARK, 0.3 + 0.2 * ((hash(tuple(np.round(b, 2))) % 3) / 2))
        b = warp(b)
        out.append((bone, tuple(round(float(v), 3) for v in b), d, ln * 0.9, w * 0.9,
                    tuple(int(round(v * 255)) for v in col), kind))
    return out


FEATHERS = _feathers()
CARD_AXIS = dict(base.CARD_AXIS, head=tuple(unit(HEAD_NOSE - HEAD_BACK)),
                 neck=tuple(unit(np.array([0.0, NECK[3][0][1] - NECK[1][0][1], NECK[3][0][0] - NECK[1][0][0]]))))


def feather_quads():
    return swapped(base, dict(FEATHERS=FEATHERS, CARD_AXIS=CARD_AXIS), base.feather_quads)


def build(level=0, head_turn=0.0, rest=False, pose="rest"):
    V, T, C = swapped(base, dict(NAMES, SCALE=1.0), base.build, level, head_turn, rest, pose)
    for b in list(JOINTS):
        JOINTS[b] = warp(JOINTS[b]) * SCALE
    # the forearm's trailing edge in the wing feathers' dark, where the
    # utahraptor paints it cream (the cards stand there only up close)
    C = np.array(C, float)
    edge = mix(BELLY, COLOURS["PALE"], 0.3)
    for part in ("arm_l", "arm_r"):
        a0, a1 = RANGES[part]
        hit = np.all((T >= a0) & (T < a1), axis=1) & (np.abs(C - edge).sum(1) < 0.02)
        C[hit] = WING * 1.15
    return warp(V) * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    print(len(FEATHERS), "feather cards")
