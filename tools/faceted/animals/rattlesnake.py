"""Western rattlesnake, no sheet: tan with dark pale-edged diamonds down the back, a broad viper's head with a dark stripe back
from each eye, black and white bands before a pale rattle (the entry's colours).

Built by _snake.py (read it for the rig, the rings and the frame) at the entry's scale of
1 of the rattlesnake, so it lies where the voxel rattlesnake lies.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="rattlesnake", title="Western rattlesnake", creature="rattlesnake", scale=1.0,
               head="viper", pattern="diamond", eye_r=0.42, rattle=True,
               colours=dict(skin=(140, 118, 96),
             dark=(74, 58, 44),
             pale=(210, 196, 176),
             eye=(200, 164, 64),
             edge=(196, 182, 150)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
