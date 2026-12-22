"""Pose an exported animal the way the game does, to check its rig.

    python -I tools/faceted/posed.py NAME [OUT.png]

Reads library/meshes/NAME.json (export.py) and draws it in a few poses with
the engine's own sums (anim/mod.rs `forward`, common.wgsl
`entity_local_seam`): every bone turns about its joint in its parent's frame,
and a vertex turns with its own bone, its parent's, or a mix by its weight.
Look for faces that tear open or fold through each other at the joints.
"""
import json
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import raster  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
FONT = ImageFont.truetype(r"C:\Windows\Fonts\arial.ttf", 20)


def quat(axis, a):
    s = math.sin(a / 2)
    return np.array([axis[0] * s, axis[1] * s, axis[2] * s, math.cos(a / 2)])


def qmul(a, b):
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return np.array([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz])


def qrot(q, v):
    u, w = q[:3], q[3]
    return v + 2 * np.cross(u, np.cross(u, v) + w * v)


def bone_rot(e):
    """Yaw, then pitch, then roll (glam EulerRot::YXZ)."""
    return qmul(qmul(quat((0, 1, 0), e[1]), quat((1, 0, 0), e[0])), quat((0, 0, 1), e[2]))


def pose_mesh(data, level, pose, parents):
    J = {b: np.array(j) for b, j in data["joints"].items()}
    fk = {}
    for b in data["joints"]:
        r = bone_rot(pose.get(b, (0, 0, 0)))  # "_root_y" (the root's drop, metres) is not a bone
        p = parents[b]
        if p is None:
            fk[b] = (J[b], r)
        else:
            pp, pq = fk[p]
            fk[b] = (pp + qrot(pq, J[b] - J[p]), qmul(pq, r))
    pal = np.array([c[:3] for c in data["colours"]]) / 255.0  # a fourth value is glow
    Vs, Ts, Cs, n = [], [], [], 0
    # a wing with a folded twin swaps to it as the fold closes (anim/mod.rs
    # `push_parts_at`): each scaled about the wing's joint, the twin turning
    # with the body
    folded = (data.get("folded") or {}).get(level, {})
    f = float(pose.get("_fold", 0.0))
    grow = lambda a, b: (lambda t: t * t * (3 - 2 * t))(min(max((f - a) / (b - a), 0.0), 1.0))  # noqa: E731
    # a tip on a wing with a twin shrinks with it, toward the shoulder
    # (any other twin, the body's, swaps at once mid-fold)
    wing = lambda b: b.startswith(("wing_", "panel_"))  # noqa: E731
    swap = 1.0 if f >= 0.6 else 0.0

    def keep(b):
        if wing(b) and (b in folded or parents.get(b) in folded):
            return 1.0 - grow(0.45, 0.9)
        return 1.0 - swap if b in folded else 1.0
    items = [(b, part, keep(b), False) for b, part in data[level].items()]
    items += [(b, part, grow(0.3, 0.8) if wing(b) else swap, True) for b, part in folded.items()]
    for b, part, k, twin in items:
        if k <= 0.01:
            continue
        v = (np.array(part["v"]).reshape(-1, 3) - J[b]) * k
        w = np.array(part["w"])[:, None]
        jp, q = fk[b]
        pq = fk[parents[b]][1] if parents[b] else q
        if not twin and wing(b) and parents.get(b) in folded:
            jp = fk[parents[b]][0] + (jp - fk[parents[b]][0]) * k
        if twin and parents[b]:
            q = pq
        out = jp + (1 - w) * np.array([qrot(q, x) for x in v]) + w * np.array([qrot(pq, x) for x in v])
        Vs.append(out + np.array([0.0, pose.get("_root_y", 0.0), 0.0]))
        Ts.append(np.array(part["t"]).reshape(-1, 3) + n)
        Cs.append(pal[part["c"]])
        n += len(out)
    return np.vstack(Vs), np.vstack(Ts), np.vstack(Cs)


def crouch(data, pose, share):
    """motors.rs `crouch`: the root drops `share` of the hip height and each
    two-bone leg bends to keep its foot where it stood, in its side view."""
    J = {b: np.array(j) for b, j in data["joints"].items()}
    uppers = [b for b in J if b.startswith("leg_") and not b.endswith("_low") and b + "_low" in J]
    if not uppers:  # no two-bone legs (a walrus's flippers): nothing to bend
        return
    hip = np.mean([J[b][1] for b in uppers])
    drop = share * hip
    ang = lambda v: math.atan2(-v[2], -v[1])  # pitch from straight down, + toward -z
    for up in uppers:
        lo = up + "_low"
        j1, j2 = J[up], J[lo]
        foot = np.array([j2[0], 0.0, j2[2]])
        l1, l2 = math.hypot(j2[1] - j1[1], j2[2] - j1[2]), j2[1]
        top = j1 - np.array([0, drop, 0])
        d = math.hypot(foot[1] - top[1], foot[2] - top[2])
        if d >= l1 + l2:
            continue
        a = math.acos(np.clip((l1 * l1 + d * d - l2 * l2) / (2 * l1 * d), -1, 1))
        bend = ang(j2 - j1) - ang(foot - j1)
        sign = math.copysign(1, bend) if abs(bend) > 0.02 else (1 if up.startswith("leg_f") else -1)
        t1 = ang(foot - top) + sign * a
        mid = top + l1 * np.array([0, -math.cos(t1), -math.sin(t1)])
        d1, d2 = t1 - ang(j2 - j1), ang(foot - mid) - ang(foot - j2)
        pose[up] = (pose.get(up, (0, 0, 0))[0] + d1, 0, 0)
        pose[lo] = (pose.get(lo, (0, 0, 0))[0] + d2 - d1, 0, 0)
    pose["_root_y"] = pose.get("_root_y", 0.0) - drop
    return pose


# Poses to try: (label, {bone: (pitch, yaw, roll) radians}). Positive pitch
# lifts the head (turns -z toward +y); negative drops it.
POSES = [
    ("rest", {}),
    ("stride", {"leg_fl": (0.45, 0, 0), "leg_fl_low": (-0.9, 0, 0), "leg_fr": (-0.35, 0, 0),
                "leg_hl": (-0.4, 0, 0), "leg_hl_low": (0.6, 0, 0), "leg_hr": (0.35, 0, 0), "leg_hr_low": (0.3, 0, 0),
                # a biped's two legs (the gallimimus)
                "leg_l": (-0.4, 0, 0), "leg_l_low": (0.6, 0, 0), "leg_r": (0.35, 0, 0), "leg_r_low": (0.3, 0, 0)}),
    # motors.rs `graze`, which is also how a carnivore feeds at a kill: the
    # neck down 1.3 and the head 0.55 more, or the head 1.1 with no neck bone.
    # The rig's feed_head and feed_crouch (library/creatures) change both.
    ("grazing / feeding", {"neck": (-1.3, 0, 0), "head": (-0.55, 0, 0)}),
    ("alert", {"neck": (-0.35, 0.35, 0), "head": (-0.15, 0.3, 0), "ear_l": (0, 0, 0.5), "ear_r": (0, 0, -0.5), "tail": (-0.6, 0, 0)}),
]


# A bird (a rig with `wing` bones) is posed as anim/flight.rs `compose` poses
# it: (label, fold 0 spread to 1 folded, inner wing's and tip's lift in
# radians, legs tucked 0..1). The wings' fold is the mesh file's `wing_fold`
# if it has one, or flight.rs's own.
BIRD_POSES = [
    ("rest (perched attitude, wings spread)", None, 0.0, 0.0, 0.0),
    ("gliding", 0.0, 0.22, 0.05, 1.0),
    ("downstroke", 0.0, -0.17, -0.18, 1.0),
    ("upstroke", 0.0, 0.53, 0.28, 1.0),
    ("folding (half)", 0.5, 0.22, 0.05, 0.5),
    ("perched", 1.0, 0.0, 0.0, 0.0),
]
FOLD = ((0.0, -1.45, -0.25), (0.0, -2.8, 0.0))  # flight.rs: (pitch, yaw, up) of the inner wing and the tip, side +1


def bird_pose(data, rig, fold, inner_up, tip_up, tuck):
    """flight.rs `compose` for a perched-attitude bird: the body tips forward
    by fly_tip as the wings open and the head turns back up by as much; a
    wing's pose is (pitch, side * yaw, side * up) blended from spread to folded."""
    pose = {}
    if fold is None:
        return pose
    pose["_fold"] = fold
    open_ = 1.0 - fold
    tip = rig.get("fly_tip", 0.0) * open_
    folds = data.get("wing_fold", FOLD)
    for b in data["joints"]:
        side = -1.0 if b.endswith(("_l", "_l_tip")) else 1.0
        if b.startswith("wing_"):
            k = 1 if b.endswith("_tip") else 0
            fp, fy, fu = folds[k]
            up = (tip_up if k else inner_up) * open_ + fu * fold
            pose[b] = (fp * fold, side * fy * fold, side * up)
        elif b.startswith("leg_"):
            pose[b] = (-1.4 * tuck, 0.0, 0.0)
    # a neck drawn upright leans out ahead by fly_neck and the head turns back
    reach = rig.get("fly_neck", 0.0) * open_ if "neck" in data["joints"] else 0.0
    pose["body"] = (-tip, 0.0, 0.0)
    if reach:
        pose["neck"] = (-reach, 0.0, 0.0)
    pose["head"] = (tip * rig.get("fly_head", 1.0) + reach, 0.0, 0.0)
    return pose


def mat(q):
    return np.stack([qrot(q, np.eye(3)[k]) for k in range(3)], 1)


def euler_of(q):
    """(pitch, yaw, roll) of a turn, as `bone_rot` takes them."""
    R = mat(q)
    return (math.asin(max(-1.0, min(1.0, -R[1, 2]))), math.atan2(R[0, 2], R[2, 2]), math.atan2(R[1, 0], R[1, 1]))


def part_way(q, t):
    """`t` of the way from no turn to `q`, the short way round (glam's slerp)."""
    q = q if q[3] >= 0 else -q
    a = 2 * math.acos(min(1.0, q[3]))
    n = np.linalg.norm(q[:3])
    return quat(q[:3] / n, a * t) if n > 1e-9 else np.array([0.0, 0.0, 0.0, 1.0])


def spreads(rig):
    """Whether this rig stands at rest and flies by its bones' `spread` angles (a pterosaur)."""
    return any(b.get("spread") for b in rig.get("bones", []))


def spread_pose(rig, open_=1.0, inner_up=0.04, tip_up=0.05, flex=0.0):
    """flight.rs `compose_spread`: every bone `open_` of the way to its spread;
    the limb that carries the wing beats by `inner_up`, the finger by
    `tip_up` on top, `flex` of its way folded again on the upstroke, and the
    membrane on the finger's bone keeps with the forearm."""
    bones = {b["name"]: b for b in rig["bones"]}
    Z = lambda a: quat((0, 0, 1), a)  # noqa: E731
    inv = lambda q: np.array([-q[0], -q[1], -q[2], q[3]])  # noqa: E731
    turn = {n: part_way(bone_rot(b.get("spread") or (0, 0, 0)), open_) for n, b in bones.items()}
    for n, b in bones.items():
        up = bones.get(b.get("parent"))
        if b["role"] != "wing" or up is None or up["role"] == "wing":
            continue
        side = -1.0 if b.get("side") == "l" else 1.0
        chain, q = [], up
        while q["role"] == "leg":
            chain.insert(0, q["name"])
            q = bones[q["parent"]]
        arm = np.array([0.0, 0.0, 0.0, 1.0])
        for c in chain:
            arm = qmul(arm, turn[c])
        turn[n] = part_way(bone_rot(b["spread"]), open_ * (1.0 - flex))
        turn[n] = qmul(qmul(inv(arm), qmul(Z(side * tip_up * open_), arm)), turn[n])
        turn[chain[0]] = qmul(Z(side * inner_up * open_), turn[chain[0]])
        for c in bones.values():
            if c.get("parent") == n and c["role"] == "wing":
                turn[c["name"]] = inv(turn[n])
    pose = {n: euler_of(q) for n, q in turn.items()}
    pose["_fold"] = 1.0 - open_
    return pose


SPREAD_POSES = [  # (label, open, inner wing's and tip's lift, flex)
    ("standing", 0.0, 0.0, 0.0, 0.0),
    ("half open", 0.5, 0.0, 0.0, 0.0),
    ("gliding", 1.0, 0.04, 0.05, 0.0),
    ("top of the stroke", 1.0, 0.42, 0.20, 0.0),
    ("upstroke", 1.0, 0.10, -0.12, 0.08),
    ("bottom of the stroke", 1.0, -0.26, -0.10, 0.0),
]


def sit_up_pose(data, rig):
    """motors.rs `sit_up` (sitting bolt upright on the haunches, the rig's
    `sit_up` radians back), with the sentinel display's own `rear` on top
    (display/mod.rs: the body tips that much more, the head back down by
    0.8 of it, the hind legs planted and the body lifted to keep their hips'
    height)."""
    tip = rig["sit_up"]
    rear = 0.0
    for disp in rig.get("_displays", []):
        if disp.get("kind") == "sentinel":
            rear = disp.get("params", {}).get("rear", 0.3)
    J = data["joints"]
    uppers = [b for b in J if b.startswith("leg_") and not b.endswith("_low")]
    hip = np.mean([J[b][1] for b in uppers]) if uppers else 0.0
    pose = {"body": (tip + rear, 0, 0), "_root_y": -0.45 * hip}
    hind = [b for b in uppers if b.startswith("leg_h")]
    if hind:
        # standing on the hind feet: the body lifted to keep the hips' height
        h = np.mean([np.array(J[b]) - np.array(J["body"]) for b in hind], 0)
        a = tip + rear
        pose["_root_y"] = -(h[1] * (math.cos(a) - 1.0) - h[2] * math.sin(a))
    neck = "neck" in J
    for b in J:
        if b in uppers:
            fore = b.startswith("leg_f")
            pose[b] = ((-tip * 0.75) if fore else (-tip - rear), 0, 0)
        elif b.endswith("_low"):
            pose[b] = ((1.1 if b.startswith("leg_f") else -1.9), 0, 0)
        elif b == "neck":
            pose[b] = (-tip * 0.4, 0, 0)
        elif b == "head":
            pose[b] = (-tip * (0.6 if neck else 1.0) - 0.8 * rear, 0, 0)
        elif b == "tail":
            pose[b] = (-tip - 0.15, 0, 0)
    return pose


def main(name, out=None):
    if name.endswith(".json"):  # a mesh file not yet in the library (export.py --out)
        data = json.load(open(name))
        name = data["name"]
    else:
        data = json.load(open(os.path.join(ROOT, "library", "meshes", f"{name}.json")))
    import importlib
    sys.path.insert(0, os.path.join(HERE, "animals"))
    parents = None
    for f in os.listdir(os.path.join(HERE, "animals")):
        if f.endswith(".py"):
            mod = importlib.import_module(f[:-3])
            if getattr(mod, "GAME_CREATURE", None) == name:
                parents = {b: p for b, p, _, _ in mod.BONES}
    rig, entry = {}, name
    for _ in range(4):  # a `like` child (the wolves) takes its parent's rig
        try:
            lib = json.load(open(os.path.join(ROOT, "library", "creatures", f"{entry}.json")))
        except OSError:
            break
        if "rig" in lib:
            rig = dict(lib["rig"], _displays=lib.get("behaviour", {}).get("displays", []),
                       _back_float=lib.get("behaviour", {}).get("back_float", False))
            break
        entry = lib.get("like")
        if not entry:
            break
    if parents is None and rig.get("bones"):
        # a mesh with no module behind it (an imported cow): the library rig's tree
        parents = {b["name"]: b.get("parent") for b in rig["bones"]}
        for b in data["joints"]:
            parents.setdefault(b, "head" if b.startswith("ear") else None)
    W, H = 760, 560
    sheet = Image.new("RGB", (2 * W, len(POSES) * H))
    d = ImageDraw.Draw(sheet)
    # frame on the animal at rest, whatever its size
    V0, _, _ = pose_mesh(data, "near", {}, parents)
    lo, hi = V0.min(0), V0.max(0)
    tgt = np.array([0.0, hi[1] * 0.5, (lo[2] + hi[2]) / 2])
    span = max(hi[1], hi[2] - lo[2]) * 1.2
    # the game draws only the parts its rig names (worldmodels.rs): drop the rest here too
    if rig.get("bones"):
        names = {b["name"] for b in rig["bones"]}
        for level in ("near", "far"):
            lost = [b for b in data.get(level, {}) if b not in names]
            for b in lost:
                del data[level][b]
            if lost and level == "near":
                print(f"WARNING: the game rig has no {', '.join(lost)}: not drawn in game, left out here")
    # the mesh file's own graze numbers win over the rig's, as in facets.rs
    rig = dict(rig, **{k: data[k] for k in ("feed_head", "feed_crouch", "feed_neck", "fly_neck", "fly_tip", "fly_head") if k in data})
    poses = POSES
    if (rig.get("sit_up") or 0) > 0.45:
        poses = poses + [("sit up (sentinel)", sit_up_pose(data, rig))]
        sheet = Image.new("RGB", (2 * W, len(poses) * H))
        d = ImageDraw.Draw(sheet)
    if (rig.get("_back_float") or data.get("back_pose")) and "body" in data["joints"]:
        # a `back_float` swimmer afloat on its back (swim.rs `back_pose`): rolled
        # over, each bone as the mesh file's back_pose has it; lifted onto the ground
        back = {b: tuple(v) for b, v in (data.get("back_pose") or {}).items()}
        back["body"] = (0.0, 0.0, math.pi)
        Vb, _, _ = pose_mesh(data, "near", back, parents)
        back["_root_y"] = -Vb[:, 1].min()
        poses = poses + [("on its back (afloat)", back)]
        sheet = Image.new("RGB", (2 * W, len(poses) * H))
        d = ImageDraw.Draw(sheet)
    if any(b.startswith("wing_") for b in data["joints"]):
        poses = [(lb, bird_pose(data, rig, *a)) for lb, *a in BIRD_POSES]
        sheet = Image.new("RGB", (2 * W, len(poses) * H))
        d = ImageDraw.Draw(sheet)
        span = (hi[0] - lo[0]) * 0.40  # half the frame's height: the spread wings fill its width
        tgt = np.array([0.0, hi[1] * 0.5, (lo[2] + hi[2]) / 2])
    for r, (label, pose) in enumerate(poses):
        if "neck" not in parents and "neck" in pose:
            # a rig without a neck bone turns the head alone: `graze` pitches it
            # 1.1, `look` gives it the neck's share
            pose = dict(pose)
            n, h = pose.pop("neck"), pose.get("head", (0, 0, 0))
            pose["head"] = (-1.1, 0, 0) if label.startswith("grazing") else tuple(a + b for a, b in zip(n, h))
        if label.startswith("grazing"):
            pose = dict(pose)
            if rig.get("feed_head") is not None:
                pose["head"] = (-rig["feed_head"], 0, 0)
            # feed_neck: the neck's bend in place of 1.3 (the flamingo)
            neck = rig.get("feed_neck") or 1.3
            if "neck" in pose:
                pose["neck"] = (-neck, 0, 0)
            # graze tips the ears back against most of the head's drop
            drop = -pose["head"][0] + (neck if "neck" in parents else 0.0)
            for e in ("ear_l", "ear_r"):
                pose[e] = (min(max(0.7 * drop, 0.0), 1.0), 0, 0)
            crouch(data, pose, rig.get("feed_crouch") or 0.0)
        for c, (az, el) in enumerate(((-90, 4), (-40, 18))):
            V, T, C = pose_mesh(data, "near", pose, parents)
            a, e = math.radians(az), math.radians(el)
            eye = tgt + 40 * np.array([math.sin(a) * math.cos(e), math.sin(e), -math.cos(a) * math.cos(e)])
            # the game culls back faces: drop the faces turned from the eye, so
            # an inside-out piece shows as the hole it is in game
            A, B, D = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]
            front = (np.cross(B - A, D - A) * (np.asarray(eye, float) - (A + B + D) / 3)).sum(1) > 0
            im = raster.render(raster.flat(V, T[front], np.asarray(C)[front]), eye, tgt, W, H, fov=math.degrees(2 * math.atan(span / 40)), ss=2)
            sheet.paste(Image.fromarray(im), (c * W, r * H))
        d.text((12, r * H + 10), label, fill=(240, 240, 240), font=FONT)
    out = out or os.path.join(ROOT, "shots", "faceted", name, "posed.png")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    sheet.save(out)
    print("wrote", out)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
