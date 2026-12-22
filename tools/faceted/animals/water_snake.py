"""Water snake, no sheet: dark olive crossed by darker bands, a heavy body, a narrow head and no rattle.

Built by _snake.py (read it for the rig, the rings and the patterns), in metres.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="water_snake", title="Water snake", creature="water_snake",
               length=1.3, half_w=0.038, pattern="bands",
               colours=dict(skin=(122, 104, 76),
                            dark=(62, 46, 36),
                            pale=(206, 190, 156),
                            eye=(170, 110, 50)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
