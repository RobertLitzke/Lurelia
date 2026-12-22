"""Anaconda, no sheet: olive-dark with big blackish blotches staggered down the back and spots low on the sides,
heavy, the water snake's form at 2.8 (2.94 of the rattlesnake).

Built by _snake.py (read it for the rig, the rings and the patterns), in metres.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="anaconda", title="Anaconda", creature="anaconda",
               length=4.6, half_w=0.135, pattern="blotch", eye_r=0.12, head_k=0.78, neck=0.5,
               colours=dict(skin=(98, 102, 58),
                            dark=(32, 34, 26),
                            pale=(204, 186, 120),
                            eye=(190, 150, 60),
                            edge=(178, 152, 70)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
