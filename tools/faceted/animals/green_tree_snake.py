"""Green tree snake, no sheet: plain leaf green above and yellow-cream below, slender, with big eyes; the gopher snake's
form at 0.78 (1.12 x 0.78 of the rattlesnake).

Built by _snake.py (read it for the rig, the rings and the frame) at the entry's scale of
0.8736 of the rattlesnake, so it lies where the voxel green tree snake lies.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="green_tree_snake", title="Green tree snake", creature="green_tree_snake", scale=0.8736000000000002,
               head="colubrid", pattern="plain", eye_r=0.42, girth=0.8,
               colours=dict(skin=(92, 146, 74),
             dark=(74, 58, 44),
             pale=(206, 212, 152),
             eye=(200, 164, 64)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
