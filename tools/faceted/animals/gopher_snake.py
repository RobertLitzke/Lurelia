"""Gopher snake, no sheet: cream with dark saddles over the back and small blotches low on the sides, slimmer than
the rattlesnake, a narrow head and no rattle.

Built by _snake.py (read it for the rig, the rings and the patterns), in metres.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="gopher_snake", title="Gopher snake", creature="gopher_snake",
               length=1.65, half_w=0.033, pattern="saddles",
               colours=dict(skin=(198, 172, 122),
                            dark=(94, 62, 38),
                            pale=(222, 208, 176),
                            eye=(196, 140, 60)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
