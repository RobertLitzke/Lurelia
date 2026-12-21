"""Aurora eel in the sea (library aurora_eel_sea, `like` aurora_eel): the same mesh
under its own name, since the game draws a mesh only for its exact library entry."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from aurora_eel import *  # noqa: E402,F401,F403

NAME = "aurora_eel_sea"
GAME_CREATURE = "aurora_eel_sea"
