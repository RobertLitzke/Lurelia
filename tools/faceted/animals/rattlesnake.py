"""Western rattlesnake, no sheet: tan with dark pale-edged diamonds down the back, a broad viper's head with a dark stripe back
from each eye, black and white bands before a pale rattle (the entry's colours).

Built by _snake.py (read it for the rig, the rings and the patterns), in metres.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="rattlesnake", title="Western rattlesnake", creature="rattlesnake",
               length=1.35, half_w=0.04, head="viper", pattern="diamond", rattle=True, tail_w=0.34, neck=0.5,
               colours=dict(skin=(158, 132, 102),
                            dark=(82, 60, 42),
                            pale=(212, 198, 176),
                            eye=(214, 170, 60),
                            edge=(194, 172, 134)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
