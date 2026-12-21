"""Gopher snake, no sheet: cream with dark saddles over the back and small blotches low on the sides, slimmer than
the rattlesnake, a narrow head and no rattle.

Built by _snake.py (read it for the rig, the rings and the frame) at the entry's scale of
1.12 of the rattlesnake, so it lies where the voxel gopher snake lies.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="gopher_snake", title="Gopher snake", creature="gopher_snake", scale=1.12,
               head="colubrid", pattern="saddles", eye_r=0.36, girth=0.88,
               colours=dict(skin=(186, 164, 124),
             dark=(74, 58, 44),
             pale=(210, 196, 176),
             eye=(200, 164, 64)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
