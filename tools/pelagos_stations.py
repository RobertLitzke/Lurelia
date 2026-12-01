"""Write Pelagos Outpost's four stations (Bonebight) into library/structures.

    python tools/pelagos_stations.py

The four share one plan worked out from a hull radius, so they are generated
together; edit this file, never the JSON. Units are voxels (0.25 m), y = 0 is
one metre under the sea (base "sea"), x and z below are measured from the
hull's centre, and the front is -Z.

The plan, from the bottom up:
- nine storeys of 3 m, their floors at y = 10, 22, ... 106, and a roof deck at
  118. y = 10 is the dive deck (1.5 m over the sea, the top of the tide), and
  y = 22 the walkway deck (4.5 m), where the walkways between stations arrive.
- a hall through the middle of every storey with a passage between two
  straight stairs. Both run the height of the hull, the north one (-Z)
  climbing toward +X and the south one toward -X, so a way up by one and
  across to the other never doubles back. The north one goes on to the roof.
- rooms round the hall: one at each end (+X and -X) and one or two along each
  side, with doors to the hall and to each other. The wide decks keep each
  side as one room, since the outer doors open into its middle.
- galleries round the outside at the walkway deck and higher up, with doors
  in all four directions and gaps in the rail where walkways arrive.
"""
import math
import os
import random
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "tools"))
import libfmt  # noqa: E402

STOREYS = 9
FIRST = 10  # the lowest floor's walking surface
RISE = 12  # a storey
DIVE, WALK = 0, 1  # storeys
GALLERIES = {WALK: 10, 5: 7}  # storey: how far it stands out
ROOF = FIRST + STOREYS * RISE
HALL_X, HALL_Z = 20, 12  # half the hall's length and width
STAIR_X = 12  # half a flight's length: 24 voxels run for 12 of rise
DIRS = {"+x": (1, 0), "-x": (-1, 0), "+z": (0, 1), "-z": (0, -1)}


def top(k):
    """The walking surface of storey k (STOREYS is the roof)."""
    return FIRST + k * RISE


class Station:
    def __init__(self, radius, paint, gates, boat, stage=0, east=0):
        self.r = radius
        self.ri = radius - 2
        self.paint = paint
        self.gates = gates  # where walkways arrive
        self.boat = boat  # where the dive deck opens onto steps to the water
        self.stage = stage  # how far a ferry stage reaches on that side
        self.half = radius + 20
        self.cx = self.cz = self.half
        self.size = [2 * self.half + east, ROOF + 32, 2 * self.half]
        self.ops = []

    # ---- drawing, about the hull's centre ----

    def op(self, op, mat, part=None, **at):
        o = {"op": op, **at, "mat": mat}
        if part:
            o["part"] = part
        self.ops.append(o)

    def box(self, x0, y0, z0, x1, y1, z1, mat, part=None):
        x0, x1 = sorted((x0, x1))
        z0, z1 = sorted((z0, z1))
        self.op("box", mat, part, **{"from": [self.cx + x0, y0, self.cz + z0], "to": [self.cx + x1, y1, self.cz + z1]})

    def cyl(self, r, y, h, mat, part=None, x=0.0, z=0.0):
        self.op("cylinder", mat, part, base=[self.cx + x, y, self.cz + z], radius=r, height=h)

    def blob(self, x, y, z, r, mat, part="floor"):
        self.op("ellipsoid", mat, part, centre=[round(self.cx + x, 2), round(y, 2), round(self.cz + z, 2)], radius=[round(v, 2) for v in r])

    def rod(self, pts, radius, mat, part="metal"):
        self.op("segment", mat, part, points=[[round(self.cx + x, 2), round(y, 2), round(self.cz + z, 2)] for x, y, z in pts], radius=radius)

    def out(self, side, near, far, half, y0, y1, mat, part=None):
        """A box from `near` to `far` out along a side, `half` either way."""
        dx, dz = DIRS[side]
        if dx:
            self.box(dx * near, y0, -half, dx * far, y1, half, mat, part)
        else:
            self.box(-half, y0, dz * near, half, y1, dz * far, mat, part)

    # ---- the parts ----

    def hull(self):
        r = self.r
        # Galleries first: their rails are rings cut from a disc, and the hull
        # drawn after fills what that cut away.
        for k, wide in GALLERIES.items():
            y, g = top(k), r + wide
            self.cyl(g, y + 4, 1, "rust_iron", "metal")
            self.cyl(g - 1, y + 4, 1, "air")
            self.cyl(g, y + 2, 1, "rust_iron", "metal")
            self.cyl(g - 1, y + 2, 1, "air")
            posts = int(2 * math.pi * g / 8)
            for i in range(posts):
                a = 2 * math.pi * i / posts
                x, z = round((g - 1) * math.cos(a)), round((g - 1) * math.sin(a))
                self.box(x, y, z, x + 1, y + 5, z + 1, "rust_iron", "metal")
            self.cyl(g, y - 2, 2, "rust_iron", "floor")
        # The painted hull on its weeded foot.
        self.cyl(r + 2.5, 0, 2, "drowned_bone", "wall")
        self.cyl(r + 2, 2, 3, "mussel_black", "wall")
        self.cyl(r + 1, 5, 2, "drowned_bone", "wall")
        self.cyl(r, 0, ROOF + 4, self.paint, "wall")
        for k in range(1, STOREYS):
            if k not in GALLERIES:
                self.cyl(r + 1, top(k) - 2, 1, "rust_iron", "wall")
        self.cyl(r + 1, ROOF - 2, 2, "rust_iron", "wall")
        self.cyl(r + 1, ROOF + 4, 1, "rust_iron", "metal")
        # A ribbon window round the top storey, the control room's.
        last = top(STOREYS - 1)
        self.cyl(r, last + 3, 5, "window_dark", "glass")
        for i in range(24):
            a = 2 * math.pi * (i + 0.5) / 24
            x, z = round((r - 1) * math.cos(a)), round((r - 1) * math.sin(a))
            self.box(x - 1, last + 2, z - 1, x + 1, last + 9, z + 1, "pg_gold", "wall")
        for k in range(STOREYS - 1):
            if k in GALLERIES:
                continue
            for i in range(16):
                a = 2 * math.pi * (i + 0.5) / 16
                yaw = math.degrees(a)
                c = [self.cx + (r - 0.8) * math.cos(a), top(k) + 5.0, self.cz + (r - 0.8) * math.sin(a)]
                at = [round(v, 2) for v in c]
                self.op("disc", "rust_iron", "wall", centre=at, radius=3.4, thick=3, axis="x", yaw=round(yaw, 2))
                self.op("disc", "pg_porthole", "glass", centre=at, radius=2.4, thick=4, axis="x", yaw=round(yaw, 2))
        # Hollow it, storey by storey, and the roof deck's well.
        for k in range(STOREYS):
            self.cyl(self.ri, top(k), RISE - 2, "air")
        self.cyl(self.ri, ROOF, 5, "air")
        for k in range(STOREYS + 1):
            self.cyl(self.ri, top(k) - 2, 2, "pg_concrete", "floor")

    def braces(self):
        for k, wide in GALLERIES.items():
            for i in range(16):
                a = 2 * math.pi * i / 16
                c, s = math.cos(a), math.sin(a)
                g = self.r + wide - 2
                self.rod([((self.r + 0.5) * c, top(k) - 8, (self.r + 0.5) * s), (g * c, top(k) - 2.5, g * s)], 0.6, "rust_iron")

    def door(self, side, k, mat="pg_gold"):
        """An open doorway through the hull, 2.5 m high with a painted frame."""
        y = top(k)
        self.out(side, self.ri - 2, self.r + 1, 5, y, y + 10, mat, "wall")
        self.out(side, self.ri - 3, self.r + 2, 3, y, y + 9, "air")

    def hall(self, k):
        y, h = top(k), top(k) + RISE - 2
        wall = "pg_gold" if k % 3 == 0 else "pg_teal" if k % 3 == 1 else "pg_brown"
        for z in (-HALL_Z, HALL_Z - 1):
            self.box(-HALL_X, y, z, HALL_X, h, z + 1, wall, "wall")
        for x in (-HALL_X, HALL_X - 1):
            self.box(x, y, -HALL_Z, x + 1, h, HALL_Z, wall, "wall")
        # Doors at the four corners into the side rooms and one at each end.
        for s in (-1, 1):
            for t in (-1, 1):
                x0, x1 = sorted((s * 13, s * 18))
                z0 = -HALL_Z if t < 0 else HALL_Z - 1
                self.box(x0, y, z0, x1, y + 9, z0 + 1, "air")
        for x in (-HALL_X, HALL_X - 1):
            self.box(x, y, -2, x + 1, y + 9, 3, "air")
        # The end rooms' side walls, out to the hull, each with a door.
        for s in (-1, 1):
            for z in (-HALL_Z, HALL_Z - 1):
                far = math.floor(math.sqrt(self.ri**2 - (HALL_Z + 1) ** 2))
                self.box(s * HALL_X, y, z, s * far, h, z + 1, "pg_concrete", "wall")
                mid = (HALL_X + far) // 2
                self.box(s * (mid - 2), y, z, s * (mid + 3), y + 9, z + 1, "air")
        # Each side is two rooms on the decks no outer door opens onto, and
        # every third of those is left as one long room.
        if k not in (DIVE, *GALLERIES, STOREYS - 1) and k % 3:
            for s in (-1, 1):
                self.box(-1, y, s * HALL_Z, 0, h, s * self.ri, "pg_concrete", "wall")
                mid = (HALL_Z + self.ri) // 2
                self.box(-1, y, s * (mid + 1), 0, y + 9, s * (mid + 6), "air")

    def stairs(self):
        for lane, way in (((-11, -6), 1), ((6, 11), -1)):
            north = way > 0
            flights = STOREYS if north else STOREYS - 1
            z0, z1 = lane
            # The wells first, so a later cut can't take the flight below it.
            for k in range(flights):
                y = top(k + 1)
                self.box(-STAIR_X, y - 2, z0, STAIR_X, y, z1, "air")
            for k in range(STOREYS):
                # The wall between the flight and the passage.
                z = z1 if north else z0 - 1
                self.box(-STAIR_X, top(k), z, STAIR_X, top(k) + RISE, z + 1, "pg_concrete", "wall")
            for k in range(flights):
                for i in range(RISE):
                    a, b = -STAIR_X + 2 * i, -STAIR_X + 2 * i + 2
                    y = top(k) + i
                    self.box(way * a, max(y - 1, top(k)), z0, way * b, y + 1, z1, "rust_iron", "floor")
            # Where no flight goes on up, a rail guards the open well's foot.
            x = -way * STAIR_X
            y = top(flights)
            self.box(x, y, z0, x + way, y + 5, z1, "rust_iron", "floor")

    def roof(self):
        """The stairhouse over the north stair, with its door at the landing."""
        y = ROOF
        self.box(-14, y, -13, 20, y + 11, -4, "pg_concrete", "wall")
        self.box(-13, y, -12, 19, y + 10, -5, "air")
        self.box(-14, y + 11, -14, 21, y + 12, -3, self.paint, "roof")
        self.box(14, y, -5, 18, y + 9, -4, "air")
        self.box(-13, y, -6, 12, y + 5, -5, "rust_iron", "floor")
        self.box(-13, y, -11, -12, y + 5, -6, "rust_iron", "floor")

    def fit_out(self):
        """Benches, tanks, bunks and consoles, against the walls clear of the
        doors and in the middle of the rooms. A storey's use goes by its
        number: dive deck, lounge, labs, stores, bunks, plant, control."""
        uses = ["tanks", "tables", "lab", "stores", "bunks", "tables", "lab", "bunks", "control"]
        for k in range(STOREYS):
            y, use = top(k), uses[k]
            for s in (-1, 1):
                for t in (-1, 1):
                    x0, z0 = s * 6, t * 22
                    if use == "tanks":
                        self.cyl(2.5, y, 7, "pg_teal", "wall", x=s * 8.0, z=t * 16.0)
                        self.box(s * 15, y, t * 25, s * 21, y + 3, t * 28, "pg_brown", "timber")
                    elif use == "tables":
                        self.box(x0, y + 2, z0, x0 + s * 8, y + 3, z0 + t * 4, "pg_gold", "timber")
                        self.box(x0 + s * 3, y, z0 + t, x0 + s * 5, y + 2, z0 + t * 3, "rust_iron", "metal")
                        self.box(x0, y, z0 + t * 5, x0 + s * 8, y + 2, z0 + t * 7, "pg_teal", "timber")
                    elif use == "lab":
                        self.box(s * 2, y, t * 12, s * 11, y + 4, t * 15, "pg_concrete", "timber")
                        self.box(s * 4, y + 4, t * 13, s * 6, y + 6, t * 15, "pg_porthole", "glass")
                        self.cyl(2.0, y, 6, "pg_porthole", "glass", x=s * 17.0, z=t * 23.0)
                        self.cyl(2.0, y + 6, 1, "rust_iron", "metal", x=s * 17.0, z=t * 23.0)
                    elif use == "stores":
                        self.box(s * 2, y, t * 12, s * 11, y + 8, t * 14, "pg_brown", "timber")
                        self.box(s * 12, y, t * 23, s * 17, y + 4, t * 27, "weathered_planks", "timber")
                        self.box(s * 13, y + 4, t * 24, s * 16, y + 7, t * 26, "weathered_planks", "timber")
                    elif use == "bunks":
                        for level in (1, 6):
                            self.box(s * 3, y + level, t * 12, s * 11, y + level + 1, t * 16, "pg_gold", "timber")
                            self.box(s * 3, y + level + 1, t * 12, s * 5, y + level + 2, t * 16, "pg_concrete", "cloth")
                        self.box(s * 11, y, t * 12, s * 12, y + 9, t * 16, "rust_iron", "metal")
                    elif use == "control":
                        self.box(s * 3, y, t * 24, s * 14, y + 3, t * 27, "pg_brown", "timber")
                        for i in range(3):
                            self.box(s * (4 + 3 * i), y + 3, t * 25, s * (6 + 3 * i), y + 5, t * 26, "pg_radar", "glass")
            # The plant that keeps it all running, in the end rooms.
            if k in (DIVE, 3, 6):
                for s in (-1, 1):
                    self.cyl(2.0, y, 8, "pg_teal", "wall", x=s * 24.0, z=-6.0)
                    self.box(s * 21, y, 5, s * 23, y + 5, 9, "rust_iron", "metal")
            # Screens left on, the only light in the hall.
            self.box(-HALL_X + 1, y + 7, -5, -HALL_X + 2, y + 9, -3, "pg_radar", "glass")
            self.box(HALL_X - 2, y + 7, 3, HALL_X - 1, y + 9, 5, "pg_radar", "glass")

    def outside(self):
        for k in GALLERIES:
            for side in DIRS:
                self.door(side, k)
        # Landings: a gap in the walkway gallery's rail and a stub of deck.
        y = top(WALK)
        edge = self.r + GALLERIES[WALK]
        for side in self.gates:
            self.out(side, edge - 2, edge + 3, 6, y, y + 5, "air")
            self.out(side, edge - 2, edge + 3, 6, y - 2, y, "rust_iron", "floor")
        # The dive deck's door and the way down to the water from it: eight
        # steps from 1.5 m over the sea to half a metre under, or a ferry
        # stage with the same steps along its outer edge, where the ferry
        # finds one level with it at any tide.
        self.door(self.boat, DIVE)
        y = FIRST
        if self.stage:
            sx = DIRS[self.boat][0]
            x1 = self.stage
            self.out(self.boat, self.r, x1, 10, y - 2, y, "weathered_planks", "floor")
            for x in range(self.r + 8, x1, 12):
                for z in (-9, 8):
                    self.box(sx * x, 0, z, sx * (x + 2), y - 2, z + 2, "pg_concrete", "floor")
            # The steps go down along the edge toward +Z.
            self.box(sx * (x1 - 8), y - 2, -10, sx * x1, y, 22, "air")
            self.box(sx * (x1 - 8), y - 2, -10, sx * x1, y, 2, "weathered_planks", "floor")
            # They stop short of y = 0, whose voxels are carried down to the bed.
            for i in range(8):
                z = 2 + 2 * i
                self.box(sx * (x1 - 8), min(max(1, y - 4 - i), y - 2 - i), z, sx * x1, y - 1 - i, z + 2, "pg_concrete", "floor")
        else:
            self.out(self.boat, self.r, self.r + 4, 5, 0, y, "pg_concrete", "floor")
            for i in range(8):
                self.out(self.boat, self.r + 4 + 2 * i, self.r + 6 + 2 * i, 5, 0, y - 1 - i, "pg_concrete", "floor")

    def build(self):
        self.hull()
        for k in range(STOREYS):
            self.hall(k)
        self.stairs()
        self.fit_out()
        self.outside()
        self.roof()
        self.braces()

    # ---- what tells them apart ----

    def crane(self, snapped=False):
        y = ROOF
        self.cyl(3, y, 4, "pg_concrete", "wall", x=0.0, z=18.0)
        self.box(-1, y + 4, 17, 1, y + 24, 19, "pg_gold", "metal")
        if snapped:
            self.rod([(0, y + 23, 18), (10, y + 12, 24), (14, y + 3, 26)], 1.0, "pg_gold")
        else:
            self.rod([(-10, y + 22, 12), (0, y + 23, 18), (26, y + 25, 34)], 1.0, "pg_gold")
            self.rod([(0, y + 28, 18), (26, y + 25, 34)], 0.5, "rust_iron")
            self.box(-1, y + 24, 17, 1, y + 28, 19, "pg_gold", "metal")
        self.cyl(4, y, 8, "pg_teal", "wall", x=-18.0, z=12.0)
        self.op("ellipsoid", "pg_teal", "wall", centre=[self.cx - 18.0, y + 8, self.cz + 12.0], radius=[4, 2, 4])

    def dome(self):
        """The dive dome, a room on the roof deck behind the stairhouse. Its
        lower half falls inside the hull: what it drew and cut there is put
        back, before the rooms are drawn."""
        y, r, z = ROOF, 18, 18.0
        c = [self.cx + 0.0, y, self.cz + z]
        self.op("ellipsoid", "pg_dome", "roof", centre=c, radius=[r, r, r])
        self.op("ellipsoid", "air", None, centre=c, radius=[r - 2, r - 2, r - 2])
        for k in (STOREYS - 2, STOREYS - 1):
            self.cyl(self.ri, top(k), RISE - 2, "air")
            self.cyl(self.ri, top(k + 1) - 2, 2, "pg_concrete", "floor")

    def radar(self):
        """The radar room on the roof, its screens, dish and mast."""
        y, z = ROOF, 20.0
        self.cyl(15, y, 13, self.paint, "wall", z=z)
        self.cyl(15, y + 4, 5, "window_dark", "glass", z=z)
        self.cyl(13, y, 11, "air", z=z)
        self.cyl(16, y + 12, 1, "rust_iron", "roof", z=z)
        self.box(-3, y, 4, 3, y + 9, 9, "air")
        self.box(-8, y, 26, 8, y + 3, 29, "pg_brown", "timber")
        for x in range(-7, 7, 4):
            self.box(x, y + 3, 27, x + 2, y + 5, 28, "pg_radar", "glass")
        self.op("dish", "pg_concrete", "metal", vertex=[self.cx + 8.0, y + 17, self.cz + 24.0], radius=9, depth=3.5, thick=1.5, tilt=55, yaw=45)
        self.box(7, y + 13, 23, 9, y + 18, 25, "rust_iron", "metal")
        for x, zz in ((-9, 14), (-9, 22), (-2, 18)):
            self.rod([(x, y + 13, zz), (-6.5, y + 30, 18)], 0.6, "rust_iron")

    def pale(self):
        """The pale over Calypso: a white crust round the waterline and up the
        +X and -Z sides, spikes out of it, and crystal grown through the
        storeys behind it."""
        rng = random.Random(1984)
        r = self.r
        for i in range(70):
            a = 2 * math.pi * i / 70
            if not self.gates and math.cos(a) < 0 and abs(r * math.sin(a)) < 10:
                continue  # and the steps down to the water
            for _ in range(2):
                q = r + rng.uniform(0.5, 2.5)
                self.blob(q * math.cos(a), rng.uniform(1, 9), q * math.sin(a), [rng.uniform(2, 4) for _ in range(3)], "coral_white")
        for _ in range(110):
            # -100 to +20 degrees: the sides toward +X and -Z.
            a = math.radians(rng.triangular(-115, 35, -45))
            y = min(rng.expovariate(1 / 38), ROOF - 4) + 4
            s = 1.6 - 0.8 * y / ROOF
            x, z = r * math.cos(a), r * math.sin(a)
            if any(abs(y - top(k) - 4) < 11 for k in GALLERIES) and (abs(x) < 8 or abs(z) < 8):
                continue  # keep the doors open
            mat = rng.choice(["coral_white", "coral_white", "coral_white", "glass_coral"])
            self.blob(x, y, z, [s * rng.uniform(2, 3), s * rng.uniform(3, 6), s * rng.uniform(2, 3)], mat)
            if rng.random() < 0.45:
                n = rng.uniform(5, 10)
                self.rod([(x, y, z), (x + n * math.cos(a), y + n * 0.8, z + n * math.sin(a))], rng.uniform(0.7, 1.2), "glass_spike", "floor")
        # Inside, in the corner room behind the crust, on every storey.
        for k in range(STOREYS):
            for _ in range(5):
                x, z = rng.uniform(14, 22), -rng.uniform(19, 25)
                n = rng.uniform(4, 8)
                self.rod([(x, top(k), z), (x + rng.uniform(-2, 2), top(k) + n, z + rng.uniform(-2, 2))], rng.uniform(0.8, 1.4), "glass_spike", "floor")
            self.blob(20, top(k), -24, [4, 2, 3], "coral_white")
        for _ in range(16):
            x, z = rng.uniform(8, 24), -rng.uniform(16, 26)
            self.rod([(x, ROOF, z), (x + rng.uniform(-3, 5), ROOF + rng.uniform(6, 16), z - rng.uniform(-3, 5))], rng.uniform(0.9, 1.5), "skyglass", "floor")
            self.blob(x, ROOF, z, [3, 1.8, 3], "coral_white")


def entry(name, s, notes, tags, foundation):
    return {
        "name": name,
        "version": 3,
        "introduced_by": "bonebight",
        "_generated_by": "tools/pelagos_stations.py",
        "notes": notes,
        "size": s.size,
        "anchor": [s.cx, 0, s.cz],
        "foundation": foundation,
        "level": True,
        "decays": True,
        "base": "sea",
        "tags": tags,
        "ops": s.ops,
    }


PLAN = (
    "nine storeys of 3 m round a hall with two stairs, up to eight rooms a storey, "
    "galleries outside at 4.5 m over the sea and higher up, and a roof deck."
)


def stations():
    s = Station(46, "pg_orange", ["+z"], "+x", stage=92, east=32)
    s.build()
    s.radar()
    yield entry("pg_station_main", s, f"Base station: an orange steel hull 23 m across, {PLAN} A radar room, dish and mast stand on the roof. The walkway lands on the +Z side; the ferry stage runs out on the +X side with steps down its edge.", ["station", "landmark"], 120)

    s = Station(40, "pg_avocado", ["-z", "+x", "-x"], "+z")
    s.hull()
    s.dome()
    for k in range(STOREYS):
        s.hall(k)
    s.stairs()
    s.fit_out()
    s.outside()
    s.roof()
    s.box(-3, ROOF, -1, 3, ROOF + 9, 6, "air")
    s.braces()
    yield entry("pg_station_dome", s, f"Dive station: an avocado steel hull 20 m across, {PLAN} An orange geodesic dome 9 m across stands on the roof, a room inside. Walkways land on the -Z, +X and -X sides; steps go down to the water on +Z.", ["station"], 48)

    s = Station(38, "pg_brown", ["+z"], "-z")
    s.build()
    s.crane()
    yield entry("pg_station", s, f"Rim station: a maroon-brown steel hull 19 m across, {PLAN} A jib crane and tank stand on the roof. The walkway lands on the +Z side; steps go down to the water on -Z.", ["station"], 48)

    s = Station(38, "pg_brown", [], "-x")
    s.build()
    s.crane(snapped=True)
    s.pale()
    yield entry("pg_calypso", s, f"Station Calypso: the maroon rim station 19 m across, {PLAN} A white crust covers its foot and climbs its +X and -Z sides with glass spikes, crystal has grown up through the rooms behind, and the roof crane is snapped. No walkway reaches it; steps go down to the water on -X.", ["station", "anomaly"], 48)


def main():
    for e in stations():
        path = os.path.join(ROOT, "library", "structures", e["name"] + ".json")
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            f.write(libfmt.render(e, "structures"))
        print(f"{e['name']}: {len(e['ops'])} ops, {e['size']}")


if __name__ == "__main__":
    main()
