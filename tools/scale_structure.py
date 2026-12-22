"""Make a structure twice the size, voxel by voxel, rounding its stair steps.

    python tools/scale_structure.py library/structures/NAME.json

Reads an entry built only of plain boxes, draws them into a grid, doubles the
grid and smooths each slice across the entry (x, y) with the EPX rule, so a
heeled hull's one-voxel steps stay one voxel instead of becoming two. Writes
the boxes back in place, merged; size, anchor and foundation double. Edit the
notes and version by hand.
"""
import json, re, sys
import numpy as np

path = sys.argv[1]
text = open(path, encoding="utf-8", newline="").read()
d = json.loads(text)
extra = {k for o in d["ops"] for k in o} - {"op", "from", "to", "mat", "part"}
assert all(o["op"] == "box" for o in d["ops"]) and not extra, extra

kinds = [None]
g = np.zeros(d["size"], np.int32)
for o in d["ops"]:
    key = (o["mat"], o.get("part"))
    if key not in kinds:
        kinds.append(key)
    (x0, y0, z0), (x1, y1, z1) = o["from"], o["to"]
    g[x0:x1, y0:y1, z0:z1] = 0 if key[0] == "air" else kinds.index(key)

p = np.pad(g, ((1, 1), (1, 1), (0, 0)))
c = p[1:-1, 1:-1]
lf, rt, dn, up = p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]
big = np.zeros([n * 2 for n in g.shape], np.int32)


def corner(side, vert, side2, vert2):
    return np.where((side == vert) & (side != vert2) & (vert != side2), side, c)


for i, (s, s2) in enumerate(((lf, rt), (rt, lf))):
    for j, (v, v2) in enumerate(((dn, up), (up, dn))):
        q = corner(s, v, s2, v2)
        big[i::2, j::2, 0::2] = q
        big[i::2, j::2, 1::2] = q

left = big.copy()
boxes = []
for x, y, z in np.argwhere(big):
    m = left[x, y, z]
    if not m:
        continue
    z1 = z
    while z1 < big.shape[2] and left[x, y, z1] == m:
        z1 += 1
    y1 = y + 1
    while y1 < big.shape[1] and (left[x, y1, z:z1] == m).all():
        y1 += 1
    x1 = x + 1
    while x1 < big.shape[0] and (left[x1, y:y1, z:z1] == m).all():
        x1 += 1
    left[x:x1, y:y1, z:z1] = 0
    boxes.append((kinds[m], (x, y, z), (x1, y1, z1)))


def line(k, a, b):
    o = {"op": "box", "from": [int(v) for v in a], "to": [int(v) for v in b], "mat": k[0]}
    if k[1]:
        o["part"] = k[1]
    return "    " + json.dumps(o)


nl = "\r\n" if "\r\n" in text else "\n"
head = text[: text.index('"ops"')]
for k in ("size", "anchor"):
    head = re.sub(rf'"{k}": \[[^\]]*\]', f'"{k}": {json.dumps([v * 2 for v in d[k]])}', head)
if "foundation" in d:
    head = re.sub(r'"foundation": \d+', f'"foundation": {d["foundation"] * 2}', head)
out = head + '"ops": [' + nl + ("," + nl).join(line(*b) for b in boxes) + nl + "  ]" + nl + "}" + nl
json.loads(out)
assert list(d)[-1] == "ops"
open(path, "w", encoding="utf-8", newline="").write(out)
print(f"{path}: {len(d['ops'])} boxes -> {len(boxes)}, {np.count_nonzero(g)} voxels -> {np.count_nonzero(big)}")
