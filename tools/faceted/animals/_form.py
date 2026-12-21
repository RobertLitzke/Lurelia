"""Shared by the recoloured forms (arctic_fox.py, mountain_hare.py, ice_elk.py, ...):
swap a base module's names for the length of one call, and glow by colour.

A form module imports its base, lists the base's colour names (and any
functions) it changes, and builds through `swapped`, which puts the base's
own values back afterwards, so the base in the same process keeps its colours.
`build()` and the part functions look their colours up as globals when they
run, which is why setting them on the module works.
"""
import numpy as np


def swapped(base, names, fn, *a, **k):
    keep = {n: getattr(base, n) for n in names}
    try:
        for n, v in names.items():
            setattr(base, n, v)
        return fn(*a, **k)
    finally:
        for n, v in keep.items():
            setattr(base, n, v)


def nearest_glow(colours, glows):
    """glow(rgb) for export.py: the glow of the nearest named colour, so a
    palette entry k-means made between two shades takes the closer one's.
    `glows` maps some of the names in `colours` to a glow; the rest give 0."""
    names = list(colours)
    table = np.array([colours[n] for n in names], float)
    g = np.array([glows.get(n, 0.0) for n in names], float)

    def glow(c):
        return float(g[np.abs(table - np.asarray(c, float)).sum(1).argmin()])

    return glow
