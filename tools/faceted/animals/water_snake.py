"""Water snake, no sheet: dark olive crossed by darker bands, a heavy body, a narrow head and no rattle.

Built by _snake.py (read it for the rig, the rings and the frame) at the entry's scale of
1.05 of the rattlesnake, so it lies where the voxel water snake lies.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="water_snake", title="Water snake", creature="water_snake", scale=1.05,
               head="colubrid", pattern="bands", eye_r=0.36, girth=1.0,
               colours=dict(skin=(86, 96, 66),
             dark=(74, 58, 44),
             pale=(210, 196, 176),
             eye=(200, 164, 64)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
