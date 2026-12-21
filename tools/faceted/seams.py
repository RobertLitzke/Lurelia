"""Find cracks at the joints of a mesh file: vertices that coincide at rest
but come apart when the creature is posed.

export.py splits a skin into one part per bone, each triangle going to the
bone its centroid lies past. A vertex shared by triangles on two bones is
written into both parts, and if the two copies get different weights they
pose to different places: a crack. Organic merges make triangles that span
two ring rows, so a chain-tagged skin (`leg_fl+leg_fl_low`, `neck_1+neck_2`)
can open by tens of centimetres at a joint (found on the brachiosaurus).

    python -I tools/faceted/seams.py NAME [NAME ...]   (or --all)

Poses each mesh in a stride, grazing (every neck-role bone dropping its share
of 1.3 rad, as motors.rs `graze`), alert and a tail swing, welds vertices by
rest position (1 mm) and prints the widest gap per pose with the bones on
either side. Exit status 1 if any gap is over --limit (default 2 cm).
"""
import argparse
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from posed import pose_mesh  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))


def rig_of(name):
    entry = name
    for _ in range(5):
        try:
            lib = json.load(open(os.path.join(ROOT, "library", "creatures", f"{entry}.json")))
        except OSError:
            return {}
        if "rig" in lib:
            return lib["rig"]
        entry = lib.get("like")
        if not entry:
            return {}
    return {}


def parents_of(name, data):
    sys.path.insert(0, os.path.join(HERE, "animals"))
    import importlib
    for f in os.listdir(os.path.join(HERE, "animals")):
        if f.endswith(".py") and not f.startswith("_"):
            try:
                mod = importlib.import_module(f[:-3])
            except Exception:
                continue
            if getattr(mod, "GAME_CREATURE", None) == name and hasattr(mod, "BONES"):
                return {b: p for b, p, _, _ in mod.BONES}
    rig = rig_of(name)
    parents = {b["name"]: b.get("parent") for b in rig.get("bones", [])}
    for b in data["joints"]:
        parents.setdefault(b, "head" if b.startswith("ear") else None)
    return parents


def poses(joints):
    necks = [b for b in joints if b == "neck" or b.startswith("neck_")]
    tails = [b for b in joints if b == "tail" or b.startswith("tail_")]
    graze = {b: (-1.3 / len(necks), 0, 0) for b in necks}
    graze["head"] = (-0.55 if necks else -1.1, 0, 0)
    alert = {b: (-0.35 / max(len(necks), 1), 0.35 / max(len(necks), 1), 0) for b in necks}
    alert["head"] = (-0.15, 0.3, 0)
    swing = {b: (0.2, 0.5 / max(len(tails), 1), 0) for b in tails}
    stride = {"leg_fl": (0.45, 0, 0), "leg_fl_low": (-0.9, 0, 0), "leg_fr": (-0.35, 0, 0),
              "leg_hl": (-0.4, 0, 0), "leg_hl_low": (0.6, 0, 0), "leg_hr": (0.35, 0, 0), "leg_hr_low": (0.3, 0, 0)}
    wings = {b: (0.0, 0.0, (0.5 if b.endswith(("_l", "_l_tip", "_l_mid")) else -0.5)) for b in joints if b.startswith(("wing_", "fin_"))}
    out = [("stride", stride), ("grazing", graze), ("alert", alert), ("tail swing", swing)]
    if wings:
        out.append(("wings", wings))
    return out


def check(name, limit):
    if name.endswith(".json"):  # a mesh file outside the library (export.py --out)
        data = json.load(open(name))
        name = data["name"]
    else:
        data = json.load(open(os.path.join(ROOT, "library", "meshes", f"{name}.json")))
    parents = parents_of(name, data)
    worst_all = 0.0
    for level in ("near", "far"):
        parts = list(data[level].items())
        rest, owner = [], []
        for b, part in parts:
            v = np.array(part["v"]).reshape(-1, 3)
            rest.append(v)
            owner += [b] * len(v)
        rest = np.vstack(rest)
        owner = np.array(owner)
        key = np.round(rest * 1000).astype(np.int64)
        _, group = np.unique(key, axis=0, return_inverse=True)
        group = group.ravel()
        for label, pose in poses(data["joints"]):
            posed = []
            for b, part in parts:
                one = dict(data, **{level: {b: part}})
                one.pop("folded", None)
                V, _, _ = pose_mesh(one, level, pose, parents)
                posed.append(V)
            P = np.vstack(posed)
            # spread of each welded group: distance of each copy from its group's mean
            n = group.max() + 1
            cnt = np.bincount(group, minlength=n)
            mean = np.stack([np.bincount(group, P[:, k], n) for k in range(3)], 1) / np.maximum(cnt, 1)[:, None]
            d = np.linalg.norm(P - mean[group], axis=1) * 2
            d[cnt[group] < 2] = 0
            i = int(np.argmax(d))
            worst = float(d[i])
            worst_all = max(worst_all, worst)
            bones = sorted(set(owner[group == group[i]]))
            flag = "  CRACK" if worst > limit else ""
            print(f"{name:22s} {level:4s} {label:11s} widest gap {worst * 100:6.1f} cm  ({'/'.join(bones)}){flag}")
    return worst_all


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("names", nargs="*")
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--limit", type=float, default=0.02)
    a = ap.parse_args()
    names = a.names
    if a.all:
        names = sorted(f[:-5] for f in os.listdir(os.path.join(ROOT, "library", "meshes")) if f.endswith(".json"))
    bad = [n for n in names if check(n, a.limit) > a.limit]
    if bad:
        print("over the limit:", ", ".join(bad))
        sys.exit(1)


if __name__ == "__main__":
    main()
