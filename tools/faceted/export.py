"""Bind a faceted animal to its game rig and write it for the engine.

    python -I tools/faceted/export.py ANIMAL [--out PATH] [--colours 160]

Writes library/meshes/NAME.json (NAME is the module's GAME_CREATURE), which
the game draws in place of that creature's voxel parts
(crates/lur_play/src/anim/facets.rs). The animal module gives:

  BONES   [(bone, parent, joint in metres or None, blend metres), ...], the
          bone names of the game creature's rig (its library entry's "rig");
  JOINTS  filled by build(): every bone's joint, the None ones worked out;
  TAGS    filled by build(): each vertex's tag (kit.Model.tag).

build(level, rest=True) must give the rest pose: standing square, head straight.

Each triangle goes to one bone. A tag naming one bone gives it all of them;
a chain ("leg_fl+leg_fl_low") splits at each joint along the chain. Each
vertex also gets a weight, 1 where it should turn with the bone's parent and
0 where it turns with the bone: 1 behind the joint (the muscle shells over a
leg's top, the neck's root inside the body), falling to 0 the blend distance
past it. That keeps the surface whole where a joint bends. ":rigid" pieces
(antlers) get 0 throughout. Round the neck (and a head on a neck) the other
skins there are handed to that bone by place too (`carry`), or the grazing
neck opens a gap behind it.

Colours are cut to --colours by k-means: a creature's palette block holds 192,
shared with its library entry's own colours. A module's ACCENTS (eye, nose
pad, dark tips) are kept exact and left out of the k-means, and entries that
round to the same rgb are merged. Vertices below the ground are lifted to y = 0.
"""
import argparse
import json
import os
import sys

import numpy as np
from scipy.cluster.vq import kmeans2
from scipy.spatial import cKDTree

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from overlay import load  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))


def unit(v):
    return v / max(np.linalg.norm(v), 1e-9)


def bind(mod, V, T):
    """Each triangle's bone, and each (bone, vertex) pair's weight."""
    tags = np.array(mod.TAGS)
    parent = {b: p for b, p, _, _ in mod.BONES}
    blend = {b: L for b, _, _, L in mod.BONES}
    J = {b: np.asarray(j, float) for b, j in mod.JOINTS.items()}
    missing = [b for b in parent if b not in J]
    if missing:
        raise SystemExit(f"no joint for {missing}: give it in BONES or fill JOINTS in build()")
    # every tag's chain and the axis of each bone in it: toward the next joint,
    # or, for the last, toward the middle of the tag's vertices past its joint
    axis = {}
    chains = {}
    for tag in sorted(set(tags)):
        name, _, how = tag.partition(":")
        chain = name.split("+")
        for b in chain:
            if b not in parent:
                raise SystemExit(f"tag {tag}: no bone {b} in BONES")
        chains[tag] = (chain, how == "rigid")
        P = V[tags == tag]
        for k, b in enumerate(chain):
            if b in axis:
                continue
            if k + 1 < len(chain):
                axis[b] = unit(J[chain[k + 1]] - J[b])
            else:
                past = P if k == 0 else P[(P - J[b]) @ axis[chain[k - 1]] > 0]
                axis[b] = unit(past.mean(0) - J[b])
    # A triangle goes to the furthest bone along its chain that any corner
    # lies past, not the one its centroid lies past: then every corner a
    # bone's part shares with the next bone's part lies behind that joint,
    # where the next bone's weight is 1 (the parent outright), and the two
    # copies of the corner pose to one place. By centroid, organic merges
    # (triangles spanning two ring rows) left corners past the joint in the
    # parent's part, and chain-tagged skins cracked open at the knee and
    # along sauropod necks (seams.py measures it).
    tri_bone = []
    for t in T:
        tag = tags[t[0]]
        chain, _ = chains[tag]
        b = chain[0]
        for nb in chain[1:]:
            if ((V[t] - J[nb]) @ axis[nb] > 0).any():
                b = nb
        tri_bone.append(b)

    def weight(b, i):
        chain, rigid = chains[tags[i]]
        if rigid or parent[b] is None or blend[b] <= 0:
            return 0.0
        d = (V[i] - J[b]) @ axis[b]
        return float(np.clip(1.0 - d / blend[b], 0.0, 1.0))

    carried = {}

    def weight_any(b, i):
        if (b, i) in carried:
            return carried[(b, i)]
        return weight(b, i)

    want = getattr(mod, "CARRY", None)
    if want is None:
        want = default_carry(parent)
    rigid_tri = np.array([chains[tags[t[0]]][1] for t in T])
    carry([b for b, _, _, _ in mod.BONES], want, V, T, rigid_tri, parent, blend, J, axis, tri_bone, weight_any, carried)
    # A corner shared by a bone's part and its child's part in one chain poses
    # with the bone outright in the child's part (weight 1, behind the joint),
    # so it must in the bone's own part too: weight 0 there. This matters only
    # where the bone's blend runs on past the child's joint (long neck blends).
    seen = {}
    for t, b, rig in zip(T, tri_bone, rigid_tri):
        if not rig:
            for i in t:
                seen.setdefault(int(i), set()).add(b)
    for i, bs in seen.items():
        if len(bs) < 2:
            continue
        for b in bs:
            if parent.get(b) in bs and chains[tags[i]][0].count(parent[b]):
                carried.setdefault((parent[b], i), 0.0)
                carried.setdefault((b, i), 1.0)
    return tri_bone, weight_any


def default_carry(parent):
    """The bones carry() works on unless a module says otherwise."""
    return [b for b, p in parent.items() if b == "neck" or (b == "head" and p == "neck")]


def carry(bones, want, V, T, rigid_tri, parent, blend, J, axis, tri_bone, weight, out):
    """Hand the skin round a joint to the child bone, by place.

    Skinning moves a vertex by its bone and its weight, and the weight is a
    function of where the vertex is; but only the child's own skin used it.
    Every other shell there (the body's front over the withers, the leg's
    shoulder cap inside it, the neck's last slice run on into the head) kept
    still while the child's skin beside it turned, and where the shells had
    overlapped at rest the grazing neck opened a gap at its back: the neck
    hung from under a wall of shoulder, as though the head lay on the ground.

    Here every triangle that moves purely with the child's parent (the
    parent's own skin, or a sibling's skin behind the sibling's joint, as a
    shoulder cap is) and has a corner past the child's joint, within its girth
    and ahead of it, turns with the child by the weight the child's own skin
    has there. Shells that touched at rest then keep touching in any pose.

    - Girth: the child's own skin's widest point within its blend past the
      joint; the weight eases back to the parent from there to GIRTH_EASE
      times as far out.
    - Ahead: measured along the ground the way the child points, eased in
      over the blend. A steep neck's plane runs back through the top of the
      body, and a point above and behind the joint rises when the neck drops
      (the sheep's back stood up in spikes).
    - A corner a carried triangle shares with one left behind is pinned to
      weight 1 (the parent), so no shell cracks along the seam.

    Bones carried: the neck, and a head that hangs off a neck. Not legs (the
    belly lies past a shoulder joint, square to a leg that points down, and
    would swing with the stride), ears (they would drag the skull) or a head
    with no neck bone (the rabbit's joint sits deep in the chest and took half
    its body, creasing the flank). A module's CARRY lists its own bones;
    CARRY = [] turns it off. carry_mesh() does the same to a finished mesh
    file (retouch.py --carry, for a mesh with no module behind it).
    Writes tri_bone and out ({(bone, vertex): weight}) in place."""
    GIRTH_EASE = 1.4
    T = np.asarray(T)
    for c in [b for b in bones if b in want]:  # parents first: body -> neck -> head
        p = parent[c]
        if c not in axis or blend[c] <= 0:
            continue
        own = np.array([b == c for b in tri_bone]) & ~rigid_tri
        if not own.any():
            continue
        P = V[np.unique(T[own])]
        d = (P - J[c]) @ axis[c]
        band = (d >= -0.02) & (d <= max(blend[c], 0.05))
        if not band.any():
            continue
        radial = lambda X: np.linalg.norm((X - J[c]) - np.outer((X - J[c]) @ axis[c], axis[c]), axis=1)  # noqa: E731
        r0 = float(radial(P[band]).max())
        r1 = r0 * GIRTH_EASE
        dv = (V - J[c]) @ axis[c]
        w = np.clip(1.0 - dv / blend[c], 0.0, 1.0)
        s = np.clip((r1 - radial(V)) / max(r1 - r0, 1e-6), 0.0, 1.0)
        ahead = np.array([axis[c][0], 0.0, axis[c][2]])
        if np.linalg.norm(ahead) > 0.3:
            f = np.clip(((V - J[c]) @ unit(ahead)) / max(blend[c], 0.05), 0.0, 1.0)
        else:  # a child that points up or down: no ahead to speak of
            f = np.ones(len(V))
        wc = 1.0 - (1.0 - w) * s * f  # 1 behind the joint, outside the girth, behind it along the ground
        # a sibling's shell inside the parent's skin (a shoulder cap under a
        # sheep's wool) takes the weight of the skin over it, the mean of the
        # three nearest of the parent's own corners, or that skin sinks with
        # the neck and the cap's edge shows through it
        mine = np.array([b == p for b in tri_bone]) & ~rigid_tri
        sib = np.array([b != c and parent.get(b) == p for b in tri_bone]) & ~rigid_tri
        if mine.any() and sib.any():
            outer = np.unique(T[mine])
            inner = np.unique(T[sib])
            _, near = cKDTree(V[outer]).query(V[inner], k=min(3, len(outer)))
            near = np.asarray(near).reshape(len(inner), -1)
            wc[inner] = np.minimum(wc[inner], wc[outer][near].mean(1))

        def pure_parent(k):
            b = tri_bone[k]
            if b == p:
                return all(weight(b, int(i)) <= 1e-6 or parent[b] is None for i in T[k])
            if b != c and parent.get(b) == p:
                return all(weight(b, int(i)) >= 1.0 - 1e-6 for i in T[k])
            return False

        take = [k for k, t in enumerate(T)
                if not rigid_tri[k] and wc[t].min() < 1.0 - 1e-6 and pure_parent(k)]
        if not take:
            continue
        taken = set(take)
        stay = set()
        for k, t in enumerate(T):
            if k not in taken:
                stay.update(int(i) for i in t)
        was = {}
        for k in take:
            was.setdefault(tri_bone[k], 0)
            was[tri_bone[k]] += 1
            tri_bone[k] = c
            for i in T[k]:
                i = int(i)
                out[(c, i)] = 1.0 if i in stay else float(wc[i])
        print(f"  {c} (girth {r0:.2f} m) takes " + ", ".join(f"{n} of {b}'s" for b, n in was.items()) + " triangles")


def carry_mesh(data, parent, want=None):
    """carry() on a mesh file's levels in place, for a mesh with no module
    (the coyote, from refs/coyote-v3.json). The file keeps no blend
    distances, so each bone's is read back off its own weights, which fall
    from 1 at the joint to 0 one blend along its axis. No piece is taken as
    rigid: a file has no tags."""
    J = {b: np.asarray(j, float) for b, j in data["joints"].items()}
    want = default_carry(parent) if want is None else want
    depth = lambda b: 0 if parent.get(b) is None else 1 + depth(parent[b])  # noqa: E731
    bones = sorted(data["joints"], key=depth)  # parents first
    for level in ("near", "far"):
        parts = data[level]
        V, W, T, B, C = [], [], [], [], []
        for b, p in parts.items():
            n = len(W)
            V += [p["v"][3 * i:3 * i + 3] for i in range(len(p["w"]))]
            W += p["w"]
            t = np.asarray(p["t"]).reshape(-1, 3) + n
            T += t.tolist()
            B += [b] * len(t)
            C += p["c"]
        V, W, T = np.asarray(V, float), np.asarray(W, float), np.asarray(T)
        # each bone's axis: toward its child joint in `want` or its one child,
        # or the middle of its own corners past the joint
        axis, blend = {}, {}
        for b in parts:
            kids = [k for k, q in parent.items() if q == b and k in J and not k.startswith(("ear", "leg_"))]
            if len(kids) == 1:
                axis[b] = unit(J[kids[0]] - J[b])
            else:
                P = V[np.unique(T[np.array(B) == b])]
                axis[b] = unit(P.mean(0) - J[b])
            own = np.unique(T[np.array(B) == b])
            d = (V[own] - J[b]) @ axis[b]
            mid = (W[own] > 0.05) & (W[own] < 0.95) & (d > 1e-3)
            blend[b] = float(np.median(d[mid] / (1.0 - W[own][mid]))) if mid.sum() >= 3 else 0.0
        tri_bone = list(B)
        out = {}
        # a file's vertex belongs to one part, so its own weight is for that
        # part's bone, which is the bone carry() asks about until it moves it
        weight = lambda b, i: out.get((b, i), float(W[i]))  # noqa: E731
        print(level + ": blends " + ", ".join(f"{b} {blend[b]:.2f}" for b in want if b in blend))
        carry(bones, want, V, T, np.zeros(len(T), bool), parent, blend, J, axis, tri_bone, weight, out)
        new = {}
        for k, (t, b) in enumerate(zip(T, tri_bone)):
            p = new.setdefault(b, {"map": {}, "v": [], "w": [], "t": [], "c": []})
            for i in t:
                i = int(i)
                if i not in p["map"]:
                    p["map"][i] = len(p["w"])
                    p["v"].extend(round(float(x), 4) for x in V[i])
                    p["w"].append(round(out[(b, i)] if (b, i) in out else float(W[i]), 3))
                p["t"].append(p["map"][i])
            p["c"].append(C[k])
        for p in new.values():
            del p["map"]
        data[level] = {b: new[b] for b in parts if b in new}


def smooth_colours(V, T, C):
    """Faceting v2: each face's colour moves halfway to the mean of its edge
    neighbours that are already within 0.12 of it, so the per-face tone noise
    evens out while markings and accents keep their edges."""
    key = {}
    vid = np.array([key.setdefault(tuple(np.round(v, 4)), len(key)) for v in V])
    by = {}
    for ti, t in enumerate(T):
        for x, y in ((0, 1), (1, 2), (2, 0)):
            by.setdefault(tuple(sorted((vid[t[x]], vid[t[y]]))), []).append(ti)
    nb = [[] for _ in range(len(T))]
    for ts in by.values():
        for x in ts:
            nb[x] += [y for y in ts if y != x]
    out = C.copy()
    for ti in range(len(T)):
        near = [y for y in nb[ti] if np.abs(C[y] - C[ti]).max() < 0.12]
        if near:
            out[ti] = 0.5 * C[ti] + 0.5 * C[near].mean(0)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("animal")
    ap.add_argument("--out")
    ap.add_argument("--colours", type=int, default=24,
                    help="palette size (faceting v2: 24, after smoothing each face toward like neighbours; --legacy: 160)")
    ap.add_argument("--legacy", action="store_true",
                    help="the faceting before 2026-12-17: random diagonals, no ring refit, no tidy steps, 160 colours")
    ap.add_argument("--force", action="store_true", help="overwrite a library file another tool made")
    a = ap.parse_args()
    import kit
    if a.legacy:
        kit.RING_FIT = kit.CHECKER = False
        if a.colours == 24:
            a.colours = 160
    mod = load(a.animal)
    # The game draws only the parts its rig names (worldmodels.rs): a bone in
    # BONES that the library rig lacks is silently dropped in game, as the
    # bison's ears were. Its pieces should ride on a bone the rig has.
    entry, rig, rig_def = mod.GAME_CREATURE, None, {}
    for _ in range(4):
        try:
            lib = json.load(open(os.path.join(ROOT, "library", "creatures", f"{entry}.json"), encoding="utf-8"))
        except OSError:
            break
        if "rig" in lib:
            rig = {b["name"] for b in lib["rig"]["bones"]}
            rig_def = lib["rig"]
            break
        entry = lib.get("like")
        if not entry:
            break
    if rig is not None:
        lost = [b for b, _, _, _ in mod.BONES if b not in rig]
        if lost:
            print(f"WARNING: the game rig ({entry}) has no {', '.join(lost)}: those parts will not be drawn in game")
    levels = []
    for lv in (0, 1):
        V, T, C = mod.build(lv, rest=True)
        V = np.array(V, float)
        # soles stand on the ground: the coyote's paws dipped to -2.2 mm
        V[:, 1] = np.maximum(V[:, 1], 0.0)
        C = np.asarray(C, float)
        if not a.legacy:
            C = smooth_colours(V, T, C)
        levels.append((V, T, C, list(mod.TAGS), dict(mod.JOINTS)))
    # one palette for both levels. A module's ACCENTS (rgb 0-1: pupils, nose
    # pad, dark tips) keep their exact colour: a face within 0.06 of one (per-face
    # tone moves them that far) takes it, and k-means runs on the coat alone,
    # so it can't average an accent into a nearby coat shade.
    # a bird's folded wings (the heron): build_folded(level) gives them in the
    # rest frame, each tagged with its wing bone; the game draws them, turning
    # with the body, in place of the spread wings as it folds them
    folded = []
    if hasattr(mod, "build_folded"):
        for lv in (0, 1):
            FV, FT, FC, ftags = mod.build_folded(lv)
            FV = np.array(FV, float)
            FV[:, 1] = np.maximum(FV[:, 1], 0.0)
            folded.append((FV, np.asarray(FT), np.asarray(FC, float), ftags))
    allc = np.vstack([c for _, _, c, _, _ in levels] + [c for _, _, c, _ in folded])
    acc = np.array(getattr(mod, "ACCENTS", []), float).reshape(-1, 3)
    is_acc = np.zeros(len(allc), bool)
    acc_lab = np.zeros(len(allc), int)
    for i, rgb in enumerate(acc):
        hit = (np.abs(allc - rgb).max(1) < 0.06) & ~is_acc
        is_acc |= hit
        acc_lab[hit] = i
    coat = allc[~is_acc]
    k = min(a.colours - len(acc), len(np.unique(np.round(coat, 4), axis=0)))
    rng = np.random.default_rng(1)
    cpal, clab = kmeans2(coat, coat[rng.choice(len(coat), k, replace=False)], iter=40, minit="matrix", seed=1)
    pal = np.vstack([acc, cpal])
    lab = np.where(is_acc, acc_lab, 0)
    lab[~is_acc] = clab + len(acc)
    # drop clusters no face uses and merge entries that round to one rgb
    # (the coyote's 160 held 8 exact duplicates)
    used = np.unique(lab)
    keys, first, inv = np.unique(np.round(np.clip(pal[used], 0, 1) * 255).astype(int), axis=0, return_index=True, return_inverse=True)
    remap = -np.ones(len(pal), int)
    remap[used] = inv.ravel()
    pal = pal[used][first]
    lab = remap[lab]
    err = np.abs(allc - pal[lab]).max(1)
    print(f"{len(pal)} colours ({len(acc)} accents locked); worst face off by {err.max() * 255:.1f}/255, mean {err.mean() * 255:.2f}/255")

    out = {
        "_generated_by": f"tools/faceted/export.py {a.animal}",
        "notes": f"{mod.TITLE}, faceted. Metres in the creature's frame (x right, y up, facing -z, origin on the ground at the model's pivot). "
                 "Joints replace the rig's; each level holds each bone's triangles, a weight per vertex (1: turns with the parent bone) and a colour per triangle.",
        "name": mod.GAME_CREATURE,
        "joints": {b: [round(float(x), 4) for x in levels[0][4][b]] for b, _, _, _ in mod.BONES},
        "colours": [[int(round(x)) for x in np.clip(c, 0, 1) * 255] for c in pal],
    }
    # a module's FEED overrides the rig's feed_head and feed_crouch for this
    # body alone (the bison, whose voxel like-children share its rig)
    out.update(getattr(mod, "FEED", {}))
    # a bird's WING_FOLD: how anim/flight.rs folds its wings when it perches,
    # (pitch, yaw, up) of the inner wing and of the tip on it (the eagle)
    # a module's BACK_POSE: how the body lies on its back afloat, per bone
    # (pitch, yaw, roll), in place of swim.rs's pose by role (the otter)
    if getattr(mod, "BACK_POSE", None):
        out["back_pose"] = {b: [round(float(x), 4) for x in v] for b, v in mod.BACK_POSE.items()}
    # MERGED: rig bones the mesh draws with their parent (the swordbill's bill)
    if getattr(mod, "MERGED", None):
        out["merged"] = list(mod.MERGED)
    if getattr(mod, "WING_FOLD", None):
        out["wing_fold"] = [[float(x) for x in f] for f in mod.WING_FOLD]
    # a module's glow(rgb) gives each colour a fourth value, as in a library
    # entry's `colors` (the rime wolf)
    if hasattr(mod, "glow"):
        for c, rgb in zip(out["colours"], pal):
            g = round(float(mod.glow(np.clip(rgb, 0, 1))), 2)
            if g > 0:
                c.append(g)
    at = 0
    for name, (V, T, C, tags, joints) in zip(("near", "far"), levels):
        mod.TAGS[:] = tags
        mod.JOINTS.clear()
        mod.JOINTS.update(joints)
        tri_bone, weight = bind(mod, V, T)
        cols = lab[at:at + len(T)]
        at += len(T)
        parts = {}
        for (t, b, c) in zip(T, tri_bone, cols):
            p = parts.setdefault(b, {"map": {}, "v": [], "w": [], "t": [], "c": []})
            for i in t:
                if i not in p["map"]:
                    p["map"][i] = len(p["w"])
                    p["v"].extend(round(float(x), 4) for x in V[i])
                    p["w"].append(round(weight(b, i), 3))
                p["t"].append(p["map"][i])
            p["c"].append(int(c))
        for p in parts.values():
            del p["map"]
        out[name] = {b: parts[b] for b, _, _, _ in mod.BONES if b in parts}
        print(name + ": " + ", ".join(f"{b} {len(p['c'])}" for b, p in out[name].items()) + f" ({len(T)} triangles)")
    if not a.legacy:
        import tidy
        parents = {b: p for b, p, _, _ in mod.BONES}
        print("faceting v2: mirrored " + (", ".join(tidy.mirror_limbs(out)) or "nothing")
              + "; hidden " + ", ".join(tidy.drop_hidden(out, parents, rig_def))
              + "; far budget " + (", ".join(tidy.far_budget(out)) or "already met"))
        tidy.mirror_limbs(out)  # again: the hidden test and the budget can treat the two sides apart
        print("over a bone: " + (", ".join(tidy.close_skips(out, parents)) or "none"))
        if getattr(mod, "MAX_TRIS", None):
            print("budget: " + (", ".join(tidy.fit_budget(out, mod.MAX_TRIS)) or "already met"))
        for name in ("near", "far"):
            print(name + ": " + ", ".join(f"{b} {len(p['c'])}" for b, p in out[name].items())
                  + f" ({sum(len(p['c']) for p in out[name].values())} triangles)")
    if folded:
        out["folded"] = {}
        for name, (V, T, C, tags) in zip(("near", "far"), folded):
            cols = lab[at:at + len(T)]
            at += len(T)
            parts = {}
            for t, c in zip(T, cols):
                b = tags[t[0]]
                if b not in mod.JOINTS:
                    raise SystemExit(f"folded wing tagged {b}: not a bone")
                p = parts.setdefault(b, {"map": {}, "v": [], "w": [], "t": [], "c": []})
                for i in t:
                    if i not in p["map"]:
                        p["map"][i] = len(p["w"])
                        p["v"].extend(round(float(x), 4) for x in V[i])
                        p["w"].append(0.0)  # rigid on the body
                    p["t"].append(p["map"][i])
                p["c"].append(int(c))
            for p in parts.values():
                del p["map"]
            out["folded"][name] = parts
            print(f"folded {name}: " + ", ".join(f"{b} {len(p['c'])}" for b, p in parts.items()))
    # a module's FEATHERS: sprite feather cards on its bones (the utahraptor),
    # drawn by the engine as alpha-cut quads up close (anim/facets.rs `Card`).
    # Each card's side (across its vane) comes from the module's
    # feather_quads(), which settles how each kind turns about its run.
    if getattr(mod, "FEATHERS", None):
        shift = np.array([0.0, 0.0, float(getattr(mod, "Z0", 0.0))])
        scale = float(getattr(mod, "SCALE", 1.0))
        cards = {}
        for (bone, base, d, ln, w, col, kind), (q, _, _) in zip(mod.FEATHERS, mod.feather_quads()):
            if bone not in mod.JOINTS:
                raise SystemExit(f"feather on {bone}: not a bone")
            side = unit(np.asarray(q[1], float) - np.asarray(q[0], float))
            cards.setdefault(bone, []).append({
                "p": [round(float(x), 4) for x in (np.asarray(base, float) - shift) * scale],
                "d": [round(float(x), 4) for x in unit(np.asarray(d, float))],
                "s": [round(float(x), 4) for x in side],
                "l": round(float(ln) * scale, 4),
                "w": round(float(w) * scale, 4),
                "rgb": [int(v) for v in col],
                "k": kind,
            })
        out["feathers"] = cards
        print("feathers: " + ", ".join(f"{b} {len(c)}" for b, c in cards.items()) + f" ({sum(len(c) for c in cards.values())} cards)")
    path = a.out or os.path.join(ROOT, "library", "meshes", f"{mod.GAME_CREATURE}.json")
    # a library file made another way (retouch.py from another model's mesh,
    # as the coyote is now) is not this module's to overwrite
    if not a.out and os.path.exists(path):
        made = json.load(open(path, encoding="utf-8")).get("_generated_by", "")
        if not made.startswith(f"tools/faceted/export.py {a.animal}") and not a.force:
            raise SystemExit(f"{path} was made by `{made}`, not this module: --out elsewhere, or --force to replace it")
    # the animal's final size (sizes.json), so a size set there survives re-exports
    from thicken import thicken
    thicken(out)  # a bird's spread wings, given some depth
    from size import resize
    resize(out)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="") as f:
        json.dump(out, f, separators=(",", ":"))
        f.write("\n")
    print(f"wrote {path} ({os.path.getsize(path) // 1024} KB)")


if __name__ == "__main__":
    main()
