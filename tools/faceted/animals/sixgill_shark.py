"""Bluntnose sixgill shark: the reef shark's module with its tables swapped
(_form.swapped), no sheet of its own.

library/creatures/sixgill_shark.json is `like` reef_shark at scale 3.0: four
and a half metres of dark brown-grey, one low dorsal fin set far back, no
second dorsal, six gill slits, a blunt snout and pale green eyes that glow
(the entry's eye colour has a fourth value, 0.6). What changes from the reef
shark:

- the snout's two front rings, rounder and blunter, the nose lower;
- one low dorsal fin over the pelvics, its tip 0.09 m above the back at the
  traced size; no second dorsal;
- a long, low upper tail lobe and a small lower one;
- shorter, rounder pectorals;
- six gill slits, longer, running further back;
- the entry's colours, dark brown-grey over a paler grey-brown belly, with no
  dark fin margins.

SCALE is the reef shark's times 3.0, as the entry's `scale` (the voxel
sixgill, 4.56 m long, is 3.08 of the voxel reef shark), and every blend is
the reef shark's times 3.0 (export.py reads blends in game metres).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import reef_shark as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402

NAME = "sixgill_shark"
TITLE = "Sixgill shark"
GAME_CREATURE = "sixgill_shark"
K = 3.0
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array((0.0, 0.31, -0.55)) * K)
REFS = {}   # no sheet: the reef shark's outline with the changes above

# ------------------------------------------------------------------ colours
# The entry's shark (70, 68, 64), belly (118, 114, 106), dark (26, 24, 22)
# and eye (120, 200, 150, glow 0.6).
BACK = rgb(60, 58, 54)
SHARK = rgb(70, 68, 64)
FLANK = rgb(80, 77, 72)
BELLY = rgb(118, 114, 106)
FIN = rgb(66, 63, 59)
FIN_DARK = rgb(48, 46, 43)
SLIT = rgb(26, 24, 22)
EYE = rgb(120, 200, 150)
ACCENTS = [EYE]
glow = nearest_glow(dict(BACK=BACK, SHARK=SHARK, FLANK=FLANK, BELLY=BELLY, FIN=FIN, FIN_DARK=FIN_DARK,
                         SLIT=SLIT, EYE=EYE), dict(EYE=0.6))

# ------------------------------------------------------------------ body
# The reef shark's rings with a blunt, rounded snout: the front two rings
# deeper and wider, the nose point lower and further back.
BODY = [
    (-0.705, 0.330, 0.258, 0.074, 0.282),
    (-0.650, 0.354, 0.232, 0.098, 0.262),
] + base.BODY[2:]
NOSE = (0.0, 0.292, -0.738)

# ------------------------------------------------------------------ fins
DORSAL1 = [(0.100, 0.388), (0.150, 0.418), (0.200, 0.446), (0.235, 0.463), (0.252, 0.448), (0.270, 0.405),
           (0.305, 0.368), (0.220, 0.362)]
DORSAL1_FAR = (0, 2, 3, 5, 6, 7)
DORSAL1_TH = 0.008
DORSAL1_DARK = ()
DORSAL2 = None
ANAL_DARK = ()
CAUDAL = [(0.425, 0.326), (0.520, 0.352), (0.620, 0.392), (0.700, 0.430), (0.740, 0.452), (0.712, 0.410),
          (0.680, 0.398), (0.640, 0.368), (0.580, 0.322), (0.530, 0.286), (0.522, 0.248), (0.512, 0.200),
          (0.488, 0.214), (0.460, 0.244), (0.440, 0.262), (0.425, 0.272)]
CAUDAL_FAR = (0, 2, 4, 6, 8, 9, 11, 13, 15)
CAUDAL_MID = (0.500, 0.300)
CAUDAL_DARK = ()
PECTORAL = dict(root=(0.085, 0.192, -0.290), tip=(0.300, 0.080, -0.195), chord=0.165, th=0.008,
                lead=0.50, trail=0.22, dark=())
PELVIC = dict(base.PELVIC, dark=())

# six slits, longer than the reef shark's, from behind the eye's line back
GILLS = [((-0.470 + 0.028 * i, 0.330 - 0.002 * i), (-0.478 + 0.026 * i, 0.236)) for i in range(6)]
GILL_W = 0.0070
EYE_R = 0.0180

# ------------------------------------------------------------------ rig
# The reef shark's joints; blends in game metres, so times K.
BONES = [(b, p, j, blend * K) for b, p, j, blend in base.BONES]

RANGES = {}
TAGS = []
JOINTS = {}

SWAP = dict(
    SCALE=SCALE, BACK=BACK, SHARK=SHARK, FLANK=FLANK, BELLY=BELLY, FIN=FIN, FIN_DARK=FIN_DARK, SLIT=SLIT,
    EYE=EYE, BODY=BODY, NOSE=NOSE, DORSAL1=DORSAL1, DORSAL1_FAR=DORSAL1_FAR, DORSAL1_TH=DORSAL1_TH,
    DORSAL1_DARK=DORSAL1_DARK, DORSAL2=DORSAL2, ANAL_DARK=ANAL_DARK, CAUDAL=CAUDAL, CAUDAL_FAR=CAUDAL_FAR,
    CAUDAL_MID=CAUDAL_MID, CAUDAL_DARK=CAUDAL_DARK, PECTORAL=PECTORAL, PELVIC=PELVIC, GILLS=GILLS,
    GILL_W=GILL_W, EYE_R=EYE_R, BONES=BONES,
)


def build(level=0, head_turn=0.0, rest=False):
    V, T, C = swapped(base, SWAP, base.build, level, head_turn, rest)
    TAGS[:] = base.TAGS
    RANGES.clear()
    RANGES.update(base.RANGES)
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V, T, C


HEAD_BACK = base.HEAD_BACK
HEAD_NOSE = np.array([0.0, base.EYE_AT[1], NOSE[2]])
EYE_S = (base.EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
