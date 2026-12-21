"""Holstein calf: the cow (cow.py) under the calf's name.

The user wanted one model for the cow and the calf, the calf only smaller. The game
draws a juvenile at 0.62 of its model (docs/CREATURES.md, `juvenile` in the ages
table), so the mesh is the cow's at her size, as the elk calf's is.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import cow as base  # noqa: E402

NAME = "cow_juvenile"
TITLE = "Cow calf"
GAME_CREATURE = "cow_juvenile"
SCALE = base.SCALE
HEAD_FOCUS = base.HEAD_FOCUS
REFS = base.REFS
BONES = base.BONES
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
ACCENTS = base.ACCENTS
FEED = base.FEED
build = base.build
