"""Garter snake, no sheet: olive with dark checks between a pale stripe down the back and one low on each side, as a
real garter snake; the entry says olive and dark bands, and has no stripe colour, so the
stripe is a yellowed pale. No rattle.

Built by _snake.py (read it for the rig, the rings and the frame) at the entry's scale of
0.56 of the rattlesnake, so it lies where the voxel garter snake lies.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="garter_snake", title="Garter snake", creature="garter_snake", scale=0.56,
               head="colubrid", pattern="garter", spine_pts=True, eye_r=0.4, girth=0.9,
               colours=dict(skin=(98, 104, 70),
             dark=(74, 58, 44),
             pale=(210, 196, 176),
             eye=(200, 164, 64),
             stripe=(206, 196, 120)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
