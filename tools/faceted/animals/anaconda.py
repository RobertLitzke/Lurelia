"""Anaconda, no sheet: olive-dark with big blackish blotches staggered down the back and spots low on the sides,
heavy, the water snake's form at 2.8 (2.94 of the rattlesnake).

Built by _snake.py (read it for the rig, the rings and the frame) at the entry's scale of
2.94 of the rattlesnake, so it lies where the voxel anaconda lies.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="anaconda", title="Anaconda", creature="anaconda", scale=2.94,
               head="colubrid", pattern="blotch", eye_r=0.3, girth=1.12, head_k=1.05,
               colours=dict(skin=(72, 80, 54),
             dark=(30, 32, 26),
             pale=(210, 196, 176),
             eye=(200, 164, 64)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
