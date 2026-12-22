"""A town's other cat: the tabby (town_cat.py) in ginger, with a white bib and feet."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import town_cat as form  # noqa: E402
from _form import swapped  # noqa: E402
from kit import mix, rgb  # noqa: E402

base = form.base
NAME = "town_cat_ginger"
TITLE = "Town cat (ginger)"
GAME_CREATURE = "town_cat_ginger"
MAX_TRIS = (1154, 630)  # (near, far) after export: no more than the model it replaced
K, SCALE, HEAD_FOCUS, BONES, FEED = form.K, form.SCALE, form.HEAD_FOCUS, form.BONES, form.FEED
REFS, RANGES, TAGS, JOINTS = form.REFS, form.RANGES, form.TAGS, form.JOINTS
head_at, EYE_S, EYE_UP, HEAD_BACK, HEAD_NOSE = form.head_at, form.EYE_S, form.EYE_UP, form.HEAD_BACK, form.HEAD_NOSE
COAT, DARK, WHITE = rgb(208, 138, 74), rgb(168, 92, 44), rgb(238, 230, 216)
COLOURS = dict(COAT=COAT, COAT_TOP=mix(COAT, DARK, 0.6), BELLY=mix(COAT, WHITE, 0.7), CREAM=WHITE, PAW=WHITE, FACE=COAT, BROW=mix(COAT, DARK, 0.6),
               MUZZLE=WHITE, CHIN=WHITE, EAR_BACK=mix(COAT, DARK, 0.5), TUFT=DARK, IRIS=rgb(196, 150, 54))
ACCENTS = [form.COLOURS["NOSE"], base.DARK, base.LID, base.EYE, COLOURS["IRIS"]]


def build(level=0, head_turn=18.0, rest=False):
    return swapped(base, dict(form.SWAP, **COLOURS), base.build, level, head_turn, rest)
