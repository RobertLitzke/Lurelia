"""Garter snake, no sheet: olive with dark checks between a pale stripe down the back and one low on each side, as a
real garter snake; the entry says olive and dark bands, and has no stripe colour, so the
stripe is a yellowed pale. No rattle.

Built by _snake.py (read it for the rig, the rings and the patterns), in metres.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _snake  # noqa: E402

_snake.install(globals(), name="garter_snake", title="Garter snake", creature="garter_snake",
               length=0.9, half_w=0.018, pattern="garter", eye_r=0.2,
               colours=dict(skin=(98, 104, 70),
                            dark=(46, 48, 36),
                            pale=(206, 204, 160),
                            eye=(200, 150, 64),
                            stripe=(214, 200, 112)))

if __name__ == "__main__":
    import numpy as np
    for lv in (0, 1):
        V, T, C = build(lv)  # noqa: F821
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
