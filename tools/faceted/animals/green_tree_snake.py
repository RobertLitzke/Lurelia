"""Green tree snake, no sheet: plain leaf green above and yellow-cream below, slender, with big eyes; the gopher snake's
form at 0.78 (1.12 x 0.78 of the rattlesnake).

Built by _snake.py (read it for the rig, the rings and the patterns), in metres.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="green_tree_snake", title="Green tree snake", creature="green_tree_snake",
               length=1.4, half_w=0.019, pattern="plain", eye_r=0.24, neck=0.5, tail_w=0.08,
               colours=dict(skin=(92, 150, 70),
                            dark=(60, 104, 50),
                            pale=(206, 212, 140),
                            eye=(230, 190, 70)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
