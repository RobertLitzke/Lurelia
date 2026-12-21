"""Each faceted animal's final size (sizes.json), put on a mesh file as it is written.

export.py and retouch.py call `resize` just before they write library/meshes/NAME.json, so a
size set in sizes.json survives every re-export. The file records the size it carries
(`size`), and `resize` takes that out first, so a file read back in and written again
(retouch.py on a library file) is not scaled twice. The game ignores the key.

A uniform scale of the finished file is the same as building the model larger: the weights,
which go by place along each bone, don't change.
"""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))


def size_of(name):
    table = json.load(open(os.path.join(HERE, "sizes.json"), encoding="utf-8"))
    return float(table.get(name, 1.0))


def _scale(xs, k):
    return [round(float(x) * k, 4) for x in xs]


def _parts(parts, k):
    for p in parts.values():
        p["v"] = _scale(p["v"], k)


def resize(d, name=None):
    """Scale mesh file `d` (as export.py and retouch.py build it) to its entry's size."""
    name = name or d["name"]
    want = size_of(name)
    k = want / float(d.get("size", 1.0))
    if abs(k - 1.0) > 1e-6:
        _parts(d["near"], k)
        _parts(d["far"], k)
        if d.get("folded"):
            _parts(d["folded"]["near"], k)
            _parts(d["folded"]["far"], k)
        d["joints"] = {b: _scale(j, k) for b, j in d["joints"].items()}
        for cards in (d.get("feathers") or {}).values():
            for c in cards:
                c["p"] = _scale(c["p"], k)
                c["l"] = round(c["l"] * k, 4)
                c["w"] = round(c["w"] * k, 4)
    if want != 1.0:
        d["size"] = want
    else:
        d.pop("size", None)
    if want != 1.0:
        print(f"size: {name} x{want} (tools/faceted/sizes.json)")
    return d
