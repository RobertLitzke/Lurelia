"""Woolly rhinoceros, traced from refs/woolly_rhino_sheet.jpg (the user's four-view sheet, 2026-12-18).

A form of the white rhino (rhino.py), as lion_female is of lion: it swaps rhino's tables,
part functions and colours through `_form.swapped` for the length of `build()`. The side
panel was retraced (cut with `--bg sat`), the top panel's upper half mirrored about the
dorsal line for widths (`refs/woolly_rhino_top_mask.png`). Traced at the rhino's 3.5 m nose
to rump and its nose place, so most of the rig carries over.

Against the rhino: a heavier hump standing over the shoulders rather than the neck, a back
that falls from it to a lower rump, the head a little higher and shorter in the jaw, a very
long front horn sweeping forward and up to 2 m off the ground and a taller second horn, small
ears, the fore legs set 0.14 m further back under the hump, rich brown-ginger, paler on the
hump and along the back. The coat is sprite hair cards (hair.py): a dense short under-layer
over the whole body and neck, long locks over the hump, neck ruff and shoulders, a skirt from
the flanks and belly, hair down the legs to the feet and a tufted tail. The head's wool is short.

The voxel woolly rhino is the rhino's model in these colours (library entry `like: rhino`).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import rhino as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "woolly_rhino"
TITLE = "Woolly rhinoceros"
GAME_CREATURE = "woolly_rhino"
REFS = {
    "side": dict(image="refs/woolly_rhino_sheet.jpg", crop=(960, 100, 1880, 590), nose_px=119, rump_px=857,
                 ground_px=472, nose_z=-2.15, length=3.5, bg="sat"),
    # widths only: the panel's shadow joins its lower edge, so the mask is the upper half
    # (cut by saturation) mirrored about the dorsal line, row 150. The panel's head is drawn
    # foreshortened, so the head and horn don't match it
    "top": dict(image="refs/woolly_rhino_sheet.jpg", crop=(80, 700, 1010, 980), nose_px=145, rump_px=820, mid_px=150,
                nose_z=-2.15, length=3.5, mask="refs/woolly_rhino_top_mask.png"),
}
SCALE = 1.0
HEAD_FOCUS = (0.0, 1.25 * SCALE, -1.80 * SCALE)
ORGANIC = base.ORGANIC

COLOURS = dict(
    COAT=rgb(132, 88, 58),        # the ginger-brown of the flanks
    COAT_TOP=rgb(152, 110, 74),   # lighter along the back
    COAT_LOW=rgb(112, 72, 46),
    BELLY=rgb(84, 54, 36),
    FOLD=rgb(98, 64, 42),
    PLATE=rgb(160, 112, 72),
    FACE=rgb(128, 88, 62),
    CROWN=rgb(140, 98, 66),
    MUZZLE=rgb(122, 88, 66),
    LIP=rgb(76, 52, 40),
    NOSTRIL=rgb(38, 26, 20),
    EYE=rgb(16, 12, 10),
    LID=rgb(90, 60, 44),
    LEG=rgb(118, 80, 54),
    LEG_LOW=rgb(98, 66, 46),
    TOE=rgb(156, 124, 92),
    EAR_IN=rgb(58, 38, 28),
    EAR_RIM=rgb(126, 86, 58),
    TAIL=rgb(116, 76, 50),
    TUFT=rgb(70, 44, 30),
    HORN_BASE=rgb(128, 104, 76),
    HORN_MID=rgb(194, 168, 126),
    HORN_TIP=rgb(222, 206, 172),
)
HUMP = rgb(172, 134, 94)  # the pale hump and shoulders
ACCENTS = [COLOURS["EYE"], COLOURS["NOSTRIL"], COLOURS["TUFT"], COLOURS["EAR_IN"]]


# ------------------------------------------------------------------ tables (trace metres)

BODY = [  # (z, top, bottom, half-width, keel): the side columns inside the painted hair, widths from the top panel
    (-0.98, 1.72, 0.86, 0.42, 0.50),    # inside the neck
    (-0.88, 1.98, 0.68, 0.56, 0.55),    # chest front
    (-0.70, 2.05, 0.62, 0.62, 0.60),    # the hump, over the fore legs
    (-0.55, 2.05, 0.63, 0.63, 0.62),
    (-0.42, 2.00, 0.65, 0.61, 0.64),
    (-0.18, 1.91, 0.64, 0.61, 0.70),
    (0.15, 1.84, 0.63, 0.64, 0.72),     # ribs, widest
    (0.42, 1.84, 0.67, 0.60, 0.70),
    (0.60, 1.83, 0.70, 0.57, 0.68),
    (0.80, 1.80, 0.74, 0.57, 0.66),     # haunch, over the hind legs
    (1.00, 1.71, 0.82, 0.52, 0.60),
    (1.15, 1.60, 0.92, 0.45, 0.56),
    (1.27, 1.47, 1.02, 0.34, 0.52),
    (1.34, 1.34, 1.10, 0.18, 0.50),
]

NECK = [  # z, crest, throat, half-width: from inside the hump into the head
    (-0.72, 2.00, 0.82, 0.50),
    (-0.95, 2.01, 0.76, 0.50),
    (-1.12, 1.95, 0.78, 0.44),
    (-1.27, 1.86, 0.82, 0.37),
    (-1.40, 1.77, 0.88, 0.31),
]

# The head a few cm higher than the rhino's (the eye at 1.19 m against 1.11), the jaw not so
# deep, narrower toward the muzzle (the front panel's muzzle is 0.21 m either side).
HEAD = [
    (-1.36, 1.79, 0.92, 0.31, 0.80, 0.82),
    (-1.46, 1.69, 0.85, 0.31, 0.82, 0.86),
    (-1.58, 1.57, 0.79, 0.30, 0.84, 0.88),
    (-1.70, 1.45, 0.74, 0.29, 0.84, 0.90),   # the eyes
    (-1.82, 1.34, 0.71, 0.275, 0.80, 0.92),  # the second horn
    (-1.94, 1.22, 0.70, 0.255, 0.76, 0.94),
    (-2.05, 1.10, 0.71, 0.235, 0.74, 0.97),  # the front horn, on the nose
    (-2.13, 1.01, 0.76, 0.215, 0.76, 0.97),  # the square lips
]
NOSE_TIP = np.array([0.0, 0.88, -2.165])
EYE_AT = (-1.68, 1.19)
EYE_X = 0.25
NARIS = (0.105, 0.87, -2.13)  # on the front corners of the muzzle, as the front panel paints them
MOUTH_Y = 0.78
HEAD_BACK = np.array([0.0, 1.19, -1.36])
HEAD_NOSE = np.array([0.0, 1.19, -2.15])
EYE_S = (EYE_AT[0] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s

# The front horn: from inside the nose up and forward, the front edge reaching 2.54 m ahead of
# the body's middle at 1.7 m, the tip turning back a little at 2.0 m (side panel's midline).
HORN1 = [(0, 0.98, -2.03), (0, 1.07, -2.09), (0, 1.21, -2.23), (0, 1.37, -2.35), (0, 1.55, -2.45),
         (0, 1.76, -2.50), (0, 1.98, -2.49)]
HORN1_R = (0.13, 0.022, 0.04)
HORN2 = [(0, 1.20, -1.86), (0, 1.31, -1.90), (0, 1.43, -1.95), (0, 1.53, -1.995), (0, 1.59, -2.025)]
HORN2_R = (0.10, 0.024, 0.03)

EAR_BASE = np.array([0.23, 1.62, -1.43])
EAR_TIP = np.array([0.39, 1.86, -1.48])  # front panel: tips at +-0.42, 1.80 up; small

# legs: the rhino's, the fore legs under the hump 0.14 m further back, the hind a little lower at the top
FORE = [(x, z + 0.14, y, w, f, b) for x, z, y, w, f, b in base.FORE]
HIND = [(x, z, y - (0.03 if y > 0.9 else 0.0), w, f, b) for x, z, y, w, f, b in base.HIND]
# the sheet's far legs: the fore a step ahead, the hind a long step ahead
STRIDE = (-0.20, -0.45)

TAIL_PATH = [(0, 1.50, 1.22), (0, 1.48, 1.32), (0, 1.30, 1.39), (0, 1.05, 1.42), (0, 0.88, 1.44)]
TUFT_FROM = 0.98


def section(top, bot, w, keel, level):
    """The rhino's, a little fuller over the top for the hump."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.46 * w, top - 0.04 * d), (0.85 * w, top - 0.18 * d), (w, top - 0.45 * d),
                (0.94 * w, top - 0.73 * d), (keel * w, top - 0.95 * d), (0, bot)]
    return [(0, top), (0.78 * w, top - 0.10 * d), (w, top - 0.46 * d), (keel * w, top - 0.92 * d), (0, bot)]


def coat_colour(c, top=1.85):
    y, z = c[1], c[2]
    C = base  # the swapped colours are on the base module while building
    col = mix(C.COAT, C.COAT_TOP, smooth(1.50, top, y))
    col = mix(col, HUMP, smooth(1.78, 2.00, y) * smooth(0.25, -0.30, z))
    col = mix(col, C.COAT_LOW, 0.8 * smooth(1.15, 0.85, y))
    return mix(col, C.BELLY, smooth(0.82, 0.66, y))


def body_colour(c, *_):
    return coat_colour(c)


def neck_colour(c, *_):
    return coat_colour(c, top=1.90)


def head_colour(c, *_):
    C = base
    x, y, z = abs(c[0]), c[1], c[2]
    col = mix(C.CROWN, C.FACE, smooth(1.60, 1.40, y))
    col = mix(col, C.MUZZLE, smooth(-1.92, -2.06, z))
    col = mix(col, C.LIP, smooth(0.035, 0.0, abs(y - MOUTH_Y)) * smooth(-1.80, -1.88, z))
    col = mix(col, C.LIP, 0.6 * smooth(-2.10, -2.15, z) * smooth(0.92, 0.86, y))
    d = math.hypot(x - NARIS[0], y - NARIS[1], z - NARIS[2])
    col = mix(col, C.NOSTRIL, smooth(0.066, 0.042, d))
    d = math.hypot(z - EYE_AT[0], y - EYE_AT[1] + 0.06)
    return mix(col, C.LID, 0.4 * smooth(0.09, 0.04, d) * smooth(0.19, 0.25, x))


def ear(m, level, side):
    """The rhino's ear four fifths as wide: small, rounded at the tip."""
    sx = -side
    b = base.EAR_BASE * np.array([sx, 1, 1])
    tip = base.EAR_TIP * np.array([sx, 1, 1])
    axis = unit(tip - b)
    face = unit(np.array([0.55 * sx, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - b)
    rows = [(-0.45, 0.042, 0.034), (0.10, 0.072, 0.055), (0.50, 0.074, 0.052), (0.84, 0.042, 0.032)]
    if level:
        rows = [rows[i] for i in (0, 2, 3)]
    rings = []
    for s, w, th in rows:
        c = b + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.55, c + across * 0.40 * w - face * th * 0.10,
                               c - across * 0.40 * w - face * th * 0.10, c - across * w + face * th * 0.55,
                               c - across * 0.65 * w - face * th, c + across * 0.65 * w - face * th]))

    def col(c, i, j):
        f = (c - b) @ axis / L
        return base.EAR_IN if j in (0, 1, 2) and 0.10 < f < 0.95 else base.EAR_RIM

    skin(m, rings, col, start="flat", end=b + axis * L * 1.05)
    return b


LOW_Y = base.LOW_Y
# The rhino's rig; the fore legs' joints follow the legs back, the head's the higher head.
BONES = [{"head": ("head", "neck", (0.0, 1.48, -1.36), 0.12),
          "ear_l": ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
          "ear_r": ("ear_r", "head", tuple(EAR_BASE), 0.03),
          "leg_fl": ("leg_fl", "body", (-0.37, 1.05, -0.66), 0.22),
          "leg_fl_low": ("leg_fl_low", "leg_fl", (-0.36, LOW_Y[0], -0.67), 0.08),
          "leg_fr": ("leg_fr", "body", (0.37, 1.05, -0.66), 0.22),
          "leg_fr_low": ("leg_fr_low", "leg_fr", (0.36, LOW_Y[0], -0.67), 0.08),
          "leg_hl": ("leg_hl", "body", (-0.35, 1.07, 1.02), 0.22),
          "leg_hr": ("leg_hr", "body", (0.35, 1.07, 1.02), 0.22),
          "tail": ("tail", "body", (0.0, 1.48, 1.26), 0.05)}.get(b[0], b) for b in base.BONES]
FEED = dict(base.FEED)

SWAP = dict(BODY=BODY, NECK=NECK, HEAD=HEAD, NOSE_TIP=NOSE_TIP, EYE_AT=EYE_AT, EYE_X=EYE_X, NARIS=NARIS,
            MOUTH_Y=MOUTH_Y, HEAD_BACK=HEAD_BACK, HEAD_NOSE=HEAD_NOSE, EYE_S=EYE_S, HORN1=HORN1, HORN1_R=HORN1_R,
            HORN2=HORN2, HORN2_R=HORN2_R, EAR_BASE=EAR_BASE, EAR_TIP=EAR_TIP, FORE=FORE, HIND=HIND, STRIDE=STRIDE,
            TAIL_PATH=TAIL_PATH, TUFT_FROM=TUFT_FROM, section=section, body_colour=body_colour,
            neck_colour=neck_colour, head_colour=head_colour, ear=ear, BONES=BONES, SCALE=SCALE, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    out = swapped(base, SWAP, base.build, level, head_turn=head_turn, rest=rest, scale=scale)
    RANGES.clear()
    RANGES.update(base.RANGES)
    TAGS[:] = base.TAGS
    JOINTS.clear()
    JOINTS.update(base.JOINTS)
    return out


# ------------------------------------------------------------------ hair cards
# Sprite hair (hair.py), as on the bison, cave bear and mammoth. A full coat: a short dense
# under-layer laid along the skin over the body and neck, longer locks over the hump, the neck
# ruff and the shoulders, a skirt hanging from the flanks and belly, shorter hair over the back
# and rump, hair down each leg to just above the feet, short wool on the crown and cheeks clear of the eyes and
# horns, and a tuft at the tail.

HAIR_ROOT = (rgb(86, 54, 34), rgb(102, 66, 42), rgb(74, 48, 32))
HAIR_TIP = (rgb(146, 100, 62), rgb(162, 114, 72), rgb(132, 88, 54), mix(rgb(146, 100, 62), HUMP, 0.5))
HEAD_HAIR = (rgb(124, 86, 58), rgb(142, 100, 66), rgb(110, 74, 50))
HAIR_PALE = (HUMP, rgb(186, 150, 106), mix(HUMP, rgb(146, 100, 62), 0.5))


def horn_near(p, r):
    """Within r of either horn's path (trace metres)."""
    for path, (r0, *_) in ((HORN1, HORN1_R), (HORN2, HORN2_R)):
        P = np.array(path, float)
        if float(np.min(np.linalg.norm(P - p, axis=1))) < r + r0:
            return True
    return False


def woolly_hair(seed=23):
    import hair
    mod = sys.modules[__name__]
    coat = hair.Coat(mod, seed=seed)
    J = coat.J
    rows = sorted([(z, t, b) for z, t, b, *_ in BODY] + [(z, t, b) for z, t, b, _ in NECK if z < BODY[0][0]])
    zs, tops, bots = (np.array(c) for c in zip(*rows))
    mid = lambda z: float((np.interp(z, zs, tops) + np.interp(z, zs, bots)) / 2)  # noqa: E731
    shoulder = J["leg_fl"][2] + 0.30  # behind this the hump's locks give way to the flank's
    trunk = {"body", "neck"}
    hz = J["head"][2]

    def under(p, n, bone):
        if bone not in trunk and not (bone == "head" and p[2] > hz - 0.10):
            return None
        pale = p[1] > 1.80 and p[2] < 0.2
        col = HAIR_PALE if pale and n[1] > 0.3 else HAIR_TIP if n[1] > 0.2 else HAIR_ROOT
        return dict(ln=0.19, w=0.24, col=col, lean=(0.0, -1.0, 0.6), out_k=0.3, twist=0.15, flat=True, sink=0.012)

    def over(p, n, bone):
        if bone not in trunk and not (bone == "head" and p[2] > hz - 0.06):
            return None
        hump = p[2] < shoulder + coat.r(-0.06, 0.06)
        if n[1] < -0.4:  # the belly and chest: hanging straight down
            return dict(ln=0.30, w=0.22, col=HAIR_ROOT, lean=(0.0, -1.0, 0.1), out_k=0.0, twist=1.0, sink=0.025)
        if n[1] > 0.55:  # the back: lying back, long and pale on the hump
            if hump:
                return dict(ln=0.32, w=0.26, col=HAIR_PALE, lean=(n[0] * 0.8, -0.3, 1.0), out_k=0.22, flat=True,
                            sink=0.02)
            return dict(ln=0.17, w=0.24, col=HAIR_TIP, lean=(n[0], -0.3, 1.0), out_k=0.2, flat=True, sink=0.015)
        if hump:  # the ruff over the neck and the shoulders: lying back and down, standing off
            return dict(ln=0.38, w=0.26, col=HAIR_TIP if p[1] > 1.3 else HAIR_ROOT, lean=(n[0] * 0.2, -1.0, 0.6),
                        out_k=0.32, sink=0.02)
        low = p[1] < 1.05  # the flank: the skirt hangs long from the lower half
        return dict(ln=0.40 if low else 0.22, w=0.25, col=HAIR_ROOT if low else HAIR_TIP,
                    lean=(n[0] * 0.1, -1.0, 0.15), out_k=0.12 if low else 0.18, sink=0.02)

    zall = np.arange(min(zs) - 0.02, max(zs) - 0.04, 0.11)
    coat.sweep([(0.0, mid(z), z) for z in zall], np.arange(-168.0, 168.1, 17.0), under, jit=0.03)
    coat.sweep([(0.0, mid(z), z) for z in np.arange(min(zs) + 0.02, max(zs) - 0.04, 0.14)], np.arange(-170.0, 170.1, 20.0),
               over, jit=0.04)
    # the rump and the front of the hump, which rays round the body meet edge-on
    for d, c in (((0.0, -0.45, -1.0), (0.0, 1.30, 1.10)), ((0.0, -0.55, 1.0), (0.0, 1.80, -1.00))):
        coat.grid(d, c, 0.45, 0.40, 0.11, under)
        coat.grid(d, c, 0.45, 0.40, 0.16, over)
    # the withers under the neck's skin, which a grazing neck uncovers
    coat.hide("neck", "head")
    coat.sweep([(0.0, mid(z), z) for z in np.arange(BODY[0][0], -0.50, 0.08)], np.arange(-100.0, 100.1, 15.0), under,
               jit=0.02)
    # and the front of the hump itself, which faces ahead once the neck is down
    coat.grid((0.0, -0.35, 1.0), (0.0, 1.70, -0.95), 0.50, 0.35, 0.08, under)
    coat.hide()
    # the crest of the neck, which stretches when it grazes: a closer row
    coat.sweep([(0.0, mid(z), z) for z in np.arange(NECK[-1][0], -0.70, 0.07)], np.arange(-70.0, 70.1, 17.5), under,
               jit=0.015)

    # the head's coat (feedback: short, but a coat): dense short hair laid along the skin over the
    # forehead and bridge up to the rear horn, the sides of the face and cheeks from behind the
    # nostrils back to the neck, the jaw and chin, and round the ears. Bare: the muzzle tip and
    # nostrils, the horns, a small ring round each eye. Lifted off the skin more than the body's
    # under-layer (sink 4 mm, a steeper rise), or cards this short lie under the facets.
    eyes = [np.array([sx * EYE_X, EYE_AT[1], EYE_AT[0]]) for sx in (-1.0, 1.0)]

    def head_coat(p, n, bone):
        if bone not in ("head", "neck") or p[2] < -2.06 or horn_near(p, 0.04):
            return None
        if min(float(np.linalg.norm(p - e)) for e in eyes) < 0.075:
            return None
        if not coat.clear(p, 0.05):  # the nostrils and mouth corners
            return None
        low = n[1] < 0.15  # the cheeks, jaw and chin: longer
        face = p[2] < -1.70  # ahead of the eyes: shortest
        ln = 0.11 if low else 0.065 if face else 0.085
        col = HEAD_HAIR if n[1] > -0.2 else HAIR_ROOT
        return dict(ln=ln, w=0.085, col=col, lean=(n[0] * 0.3, -0.5, 1.0), out_k=0.45, twist=0.35, flat=True,
                    sink=0.004)
    head_rows = sorted([(z, (t + b_) / 2) for z, t, b_, *_ in HEAD] + [(z, (t + b_) / 2) for z, t, b_, _ in NECK if z > HEAD[0][0]], reverse=True)
    hz_, hy_ = (np.array(c) for c in zip(*head_rows))
    for z in np.arange(-1.26, -2.07, -0.038):
        y = float(np.interp(-z, -hz_, hy_))
        coat.sweep([(0.0, y, z)], np.arange(-171.0, 171.1, 14.5), head_coat, jit=0.012, ajit=5.0)
    # the forehead and bridge slope 45 degrees: rays from ahead and above as well
    coat.grid((0.0, -0.7, 0.7), (0.0, 1.35, -1.80), 0.26, 0.36, 0.06, head_coat)

    # the beard under the throat and jaw: hanging down
    def beard(p, n, bone):
        if bone not in ("head", "neck") or p[2] < EYE_AT[0] or n[1] > -0.3:
            return None
        return dict(ln=0.12, w=0.14, col=HAIR_ROOT, lean=(p[0] * 0.5, -1.0, 0.15), out_k=0.0, twist=1.0, sink=0.015)
    for x in (-0.16, -0.08, 0.0, 0.08, 0.16):
        for z in np.arange(EYE_AT[0] + 0.02, -1.05, 0.05):
            coat.add((x + coat.r(-0.02, 0.02), -1.0, z), UP, beard)

    # the legs, down to just above the feet: a short under-layer laid along the skin all
    # round but the inside, and longer shaggy locks over it that hang down, shorter toward the
    # ankle. Cards below the knee and hock go on the lower leg bones, as the skin under them does
    for b in ("leg_fl", "leg_fr", "leg_hl", "leg_hr"):
        c = J[b]
        lo = b + "_low"
        sx = 1.0 if c[0] > 0 else -1.0
        top = c[1] - 0.12

        def leg_under(p, n, bone, b=b, lo=lo):
            if bone not in (b, lo) or p[1] < 0.13:
                return None
            f = (p[1] - 0.13) / (top - 0.13)
            return dict(ln=0.08 + 0.08 * f, w=0.13, col=HAIR_ROOT, lean=(0.0, -1.0, 0.25), out_k=0.25, twist=0.2,
                        flat=True, sink=0.01)

        def leg_over(p, n, bone, b=b, lo=lo):
            if bone not in (b, lo) or p[1] < 0.20:
                return None
            f = (p[1] - 0.20) / (top - 0.20)
            ln = min(0.08 + 0.20 * f, 0.6 * (p[1] - 0.10))  # thinning to the ankle, the tips clear of the hoof
            return dict(ln=ln, w=0.15, col=HAIR_ROOT if f < 0.6 else HAIR_TIP, lean=(0.0, -1.0, 0.15), out_k=0.22,
                        twist=0.4, sink=0.015)
        ang = [a for a in np.arange(-180.0, 180.0, 28.0) if math.sin(math.radians(a)) * sx > -0.45]
        coat.sweep([(c[0], y, J[lo][2]) for y in np.arange(0.14, top, 0.085)], ang, leg_under, axis="y", reach=1.0,
                   jit=0.015)
        ang = [a for a in np.arange(-168.0, 180.0, 34.0) if math.sin(math.radians(a)) * sx > -0.45]
        coat.sweep([(c[0], y, J[lo][2]) for y in np.arange(0.22, top + 0.04, 0.10)], ang, leg_over, axis="y", reach=1.0,
                   jit=0.02)

    # the tail's tuft, from its last rings
    tv = coat.V[[i for i, t in enumerate(coat.tags) if t.split(":")[0] == "tail"]]
    tipv = tv[np.argsort(tv[:, 1])[:6]].mean(0)
    for q in range(8):
        a = 2 * math.pi * q / 8
        o = np.array([math.cos(a), 0.0, math.sin(a)])
        coat.card(tipv + UP * 0.16 + o * 0.02, o, "tail", 0.26, 0.10, HAIR_ROOT, lean=(0.0, -1.0, 0.0), out_k=0.2,
                  twist=0.0, sink=0.0)
    return coat.result()


FEATHERS, _SIDES = woolly_hair()


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    import hair
    print(len(FEATHERS), "hair cards:", hair.counts(FEATHERS))
