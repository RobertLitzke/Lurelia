"""The computed parts of Glassfall Crater (tools/course/maps/glassfall.track):
writes the lines between `# GENERATED` and `# END GENERATED` in the track
file. They are the old flow's bench over the lava tube, the crater's glass
floor, and the tube itself, carved round the skylight's ribbon: a shaft
down through each hole in the roof, and a vault along the tube under the
roof the ribbon runs on.

    python -I tools/course/glassfall_crater.py
    python -I tools/course/track_file.py tools/course/maps/glassfall.track
"""

import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import numpy as np  # noqa: E402
import ribbons  # noqa: E402
import track_file as tf  # noqa: E402

TRACK = HERE / "maps" / "glassfall.track"

# The bench the tube is in: along the line over it from A0, the way U.
A0 = (545.0, 285.0)
U = (0.966, -0.259)
N = (0.259, 0.966)                 # right of U
BENCH_TOP = 50.0
# (metres along from A0, half width) down the bench, west to east.
BENCH = [(-40, 18), (0, 17), (60, 16), (130, 15), (200, 14)]
# The crater: its centre, and the glass floor's radius and height.
CRATER = (622.0, 452.0)
FLOOR_R = 20.0
FLOOR_Y = 26.0
FLOOR_EDGE = 14.0
# The tube's vault under the roof the ribbon runs on: (metres under the
# roof, half width) from the roof down, and how far past the holes it runs.
VAULT = [(0.0, 6.2), (1.5, 7.4), (3.5, 7.8), (5.5, 7.2), (7.0, 5.8), (8.0, 4.0)]
PAST = 14.0
STEP = 5.0
# A shaft's radius round the twist down each hole (its middle a metre on
# from the twist, so the lip the ribbon goes over is left), and how far
# over the bench it is cut.
SHAFT = 5.5
# Glass-ears on the tube's walls, a cluster every so many metres.
GLOW_EVERY = 7.0
# The glass-ears (library/structures/bb_glass_ear*), small to large, and how
# far into the wall a shelf's middle is set.
EARS = ("bb_glass_ear_s", "bb_glass_ear", "bb_glass_ear_l")
EAR_IN = 0.8
# Metres from each hole's lip kept clear of them, past where the ribbon curls
# under onto the roof.
EAR_CLEAR = 40.0
OVER = 4.0


def wobble(k, m):
    return math.sin(k * 2.3 + m * 1.7) * 0.5 + math.sin(k * 0.9 + m * 3.1) * 0.35


def at(t, off=0.0):
    return (A0[0] + U[0] * t + N[0] * off, A0[1] + U[1] * t + N[1] * off)


def ring(cx, cz, rad, k=24, rough=0.0):
    out = []
    for i in range(k):
        a = 2 * math.pi * i / k
        rr = rad * (1.0 + rough * wobble(i, 3))
        out.append((cx + rr * math.sin(a), cz - rr * math.cos(a)))
    return out


def fmt(pts):
    return " ".join(f"{x:.1f},{z:.1f}" for x, z in pts)


def main():
    text = TRACK.read_text(encoding="utf-8")
    head, rest = text.split("# GENERATED", 1)
    _, tail = rest.split("# END GENERATED", 1)
    lines = ["# GENERATED: by tools/course/glassfall_crater.py; edit that, not these lines."]

    lines.append("# The old flow's bench on the cone's east flank, the tube inside it.")
    left = [at(t, -w) for t, w in BENCH]
    right = [at(t, w) for t, w in reversed(BENCH)]
    lines.append(f"plateau {BENCH_TOP:g} 5 " + fmt(left + right))
    lines.append("# The crater's floor of glass.")
    lines.append(f"plateau {FLOOR_Y:g} {FLOOR_EDGE:g} " + fmt(ring(*CRATER, FLOOR_R, rough=0.06)))

    # The tube, round the skylight's ribbon: written only once the track
    # has one (its lap distance comes from the line).
    c = tf.parse(TRACK)
    spec = next((s for s in c.get("ribbons", []) if s["kind"] == "skylight"), None)
    if spec:
        r = tf.resolve(c)
        _, _, _, depth = ribbons.skylight(r, spec["s"], spec["gap"], spec["depth"], spec["side"])
        (x0, z0, y0), _ = ribbons.frame(r, spec["s"])
        # How far along the bench from A0 the first hole's lip is.
        t1 = (x0 - A0[0]) * U[0] + (z0 - A0[1]) * U[1]
        t2 = t1 + spec["gap"]
        roof = y0 - depth
        lines.append(f"# The tube: its roof {depth:g} m under the bench, where the ribbon runs upside down.")
        t = t1 - PAST
        k = 0
        while t < t2 + PAST:
            ta, tb = t, min(t + STEP + 0.8, t2 + PAST)
            prev = 0.0
            for m, (down, w) in enumerate(VAULT):
                nxt = VAULT[m + 1][0] if m + 1 < len(VAULT) else down + 1.2
                wl = w + 0.4 * wobble(k, m)
                wr = w + 0.4 * wobble(k + 5, m)
                poly = [at(ta, wr), at(tb, wr), at(tb, -wl), at(ta, -wl)]
                # The bands go down from just over the roof (the ribbon's
                # slab fills the rest) to the floor.
                top = roof + 0.4 if m == 0 else roof - prev
                lines.append(f"carve prism {roof - nxt:.2f} {top:.2f} {fmt(poly)}")
                prev = down
            t += STEP
            k += 1
        lines.append("# Glass-ears high on the tube's walls, just under its roof: the glowing")
        lines.append("# shelf fungus of Bonebight's ribs, each with its middle just inside the")
        lines.append("# rock so half stands out. None near the holes, where the ribbon twists")
        lines.append("# down the shaft.")
        t = t1 + EAR_CLEAR
        k = 0
        while t < t2 - EAR_CLEAR:
            side = 1 if k % 2 else -1
            for j, down in enumerate((0.9, 1.6)):
                if (k + j) % 3 == 2:
                    continue
                y = roof - down - 0.25 * wobble(k, j)
                w = float(np.interp(down, [v[0] for v in VAULT], [v[1] for v in VAULT]))
                # A big shelf and a smaller one beside it, a little along.
                big = EARS[(k + j) % 2 + 1]
                for m, (name, along, drop) in enumerate(((big, 0.0, 0.0), (EARS[0], 1.2, 0.5))):
                    cx, cz = at(t + 3.0 * j + along, side * (w + EAR_IN))
                    lines.append(f"structure {name} {cx:.1f} {cz:.1f} {(97 * k + 41 * j + 13 * m) % 360} at {y - drop:.2f}")
            t += GLOW_EVERY
            k += 1
        lines.append("# Blocks fallen from the tube's roof on its floor:")
        lines.append("# overhead to a kart running along the roof upside down.")
        floor = roof - VAULT[-1][0] - 1.2
        t = t1 + 4.0
        k = 0
        while t < t2 - 4.0:
            off = 3.8 * wobble(k, 7)
            size = 0.9 + 0.5 * (wobble(k, 9) + 0.85)
            high = 0.8 + 0.6 * (wobble(k, 11) + 0.85)
            cx, cz = at(t, off)
            lines.append(f"add box {cx - size:.1f} {cz - size:.1f} {cx + size:.1f} {cz + size:.1f} {floor - 0.5:.2f} {floor + high:.2f} mat basalt")
            t += 6.0 + 2.0 * (wobble(k, 13) + 0.85)
            k += 1
        lines.append("# The two holes in the roof, a shaft round each twist down to the tube.")
        for j, lip in enumerate((t1, t2)):
            # The twist is CURL on from the first lip, CURL back from the second.
            mid = lip + (ribbons.CURL + 1.0 if j == 0 else -ribbons.CURL - 1.0)
            cx, cz = at(mid)
            lines.append(f"carve prism {roof - 1.0:.2f} {BENCH_TOP + OVER:.2f} {fmt(ring(cx, cz, SHAFT, 16, rough=0.05))}")
    TRACK.write_text(head + "\n".join(lines) + "\n# END GENERATED" + tail, encoding="utf-8", newline="")
    print(f"wrote {len(lines) - 1} lines into {TRACK.name}")


if __name__ == "__main__":
    main()
