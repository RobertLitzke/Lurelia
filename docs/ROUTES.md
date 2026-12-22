# Routes

Lines through a world — roads, lanes, fences, boardwalks, guardrails,
elevated bridges, skywalks, cave passages — and the settlements that grow
along them.

All of them are a polyline and a cross-section, so one engine builds them. A
road can run at any angle, a fence can follow a diagonal, a bridge is as long
as the gap it crosses, and a village's houses front onto its streets.

## The three pieces

**Kits** (`library/kits/*.json`) describe a cross-section and what repeats
along it: a surface width and material, continuous rails, posts every so many
metres, a deck with piers, pavements, headroom. One kit is a fence, another a
highway with steel guards, another a rope span. Kits are library content, like
structures and plants, so a world adds its own.

**Ribbons** (`world/route/ribbon.rs`) are the geometry. A ribbon is a 3D
polyline plus a kit; its voxels are decided per column at chunk time, exactly
as `world/city.rs` decides street surfaces and bridge decks. That is
what lets a ribbon run at any angle and any elevation — the quarter-turn
limit on placed structures does not apply. Where a kit only grades the land
(a dirt road), the work happens at chronicle time on the height field
instead, through `grade_strip`.

A graded line is cut and painted by each cell's nearest line point, and its
`smooth` window counts points as metres, so `route::lay` first fills in any
line whose points are more than a metre apart (a `ribbon` with
`"curve": false`). Without that, sparse points left a row of discs and a
grade smoothed over hundreds of metres.

**Networks** (the `network` event, routed by `world/route/cost.rs`) are
nodes and links. A link is routed across the terrain by A\* over a cost field
(slope, water, cliff, taken ground), so the world builder drops two points and
the road finds the pass.
A node where exactly two links of the same kit meet is a bend in one road:
the two are laid as one line, rounded through the node, so the grade runs on
unbroken. Where three or more meet (or two of different kits), the links are
trimmed back and the junction is aproned after they are laid, the apron
tilted to a plane through the graded ends so no road steps onto it; crossings
look built rather than overlaid. Two links that cross away from
any node get an apron too, at the grade of the one laid second, which
otherwise cut a step across the first; the event's summary lists where. Links carry a rank — highway,
street, lane, path — and a rank change is where one kit hands over to
another: a road meets a lane, a lane meets a footpath at a door.

A link that crosses a gap wider than it can grade becomes a span: the deck
stays on the smoothed grade line, piers go down to the ground where the drop
is deep enough, and the kit's `span` names what to build instead across the
hole.

The deck is there for a gap, a cutting or a wash. Where the smoothed line
leaves a steep hillside (a switchback, the foot of a cliff) it is brought
back down onto the land instead of being decked, and a short slight dip is
filled. `GAP` (`chronicle/geom.rs`) is how far the ground may lie under the
line before it counts as a gap.

### Over water

Left alone, a graded route stops at one bank and goes on at the other: a
ford. A kit with `over_water` bridges instead. Each stretch of the line in
water deeper than the kit's `ford` is carried straight from bank to bank on
the `span` kit, its deck no lower than the banks and its underside at least
`over_water` metres over the water, with the road ramped up to both ends and
the ends walled in the span's `abutment`. An islet under 16 m long is
bridged over with the water either side. Where the line only grazes the
water and there is dry ground round it close by, no bridge is built.
Crossings longer than `max_span` stay as they were. `over_water` changes
what is built, not where the line runs. `dirt_lane`, `cattle_track`,
`chalk_trail`, `lantern_way`, `shell_road`, `shell_path` and `highway_guard`
have it; `footpath` and `bottom_trail` don't, so their crossings are fords.

A kit's `max_span` holds over water: the search knows how far each wet cell
is from the nearest shore, and a crossing through a cell that far out is at
least twice as long whichever banks it joins, so a cell more than half the
span from land is refused. Before 2026-11-20 only the grid step was checked
against it, and a footbridge kit would cross a lake.

A deck standing more than 6 m over the ground (`route::HIGH_DECK`) leaves
the ground under it to grow: plants that stay under the planks still grow
there, and a tree whose crown would stand round the deck grows elsewhere.
A lower deck (a boardwalk, a jetty) takes its ground, as it always did.
Headroom a kit clears (`clear`) is kept from the trees, which are drawn
after the ribbons: the ribbon writes `KEEP_AIR` there and the generator
turns it back into air once the trees are in.

## The kit file

```json
{
  "name": "highway_guard",
  "ground": "grade",
  "width": 9.0,
  "mat": "road_asphalt",
  "shoulder": "road_gravel",
  "margin": 6.0,
  "rails": [{"side": "both", "out": 0.3, "from": 0.45, "to": 0.75, "thick": 0.2, "mat": "bridge_steel"}],
  "posts": [{"side": "both", "out": 0.3, "every": 4.0, "size": [0.25, 0.75, 0.25], "mat": "rust_iron"}],
  "span": "steel_span"
}
```

`ground` is `grade` (cut and fill the land to the line), `deck` (a free-standing
deck at `lift` m over whatever is below, for boardwalks and skywalks),
`follow` (leave the land alone and sit members on it, for fences) or `none`.
A graded kit with `steps` (metres) is a stair, with risers that high, and an
optional `going` (metres of tread a riser; left out, 0.5 for risers up to
0.3 m and up to 0.75 for taller). Its line is not the 60 m smoothed grade a
road takes: it follows the ground, smoothed over 6 m and held to at most
0.5 m over the ground at its middle and 0.25 m over the lower of its two
edges, so across a steep hillside the whole tread is cut in and the uphill
side stands as a wall. `route/stair.rs` then lays it out before anything is
drawn. Where the line climbs at least 0.3 m a metre over 4 m it starts a
stair and keeps it until the climb falls under 0.2; a steep stretch too
short for 6 risers is a ramp if it is gentler than 1 in 3 and otherwise
joins the stair beside it. Each stair is straight flights of 6 to 14 whole
risers at one going, the same for every flight of that stair (shortened to
as little as 0.3 m where the ground is too steep for the kit's own), with a
level landing of at least 1.5 m between flights, at each end and wherever
the line bends more than about 10 degrees, so a turn is a landing and never a
wedge of treads. The risers meet the stair's rise exactly; the half riser
left over is taken up by the ramp after it, or by its top landing. An end
within 6 m of another route's deck or treads, a city street or a city deck,
and within 1.5 m of its height, takes that height so the stair meets it.
`ribbon::draw` builds the treads as voxels in the kit's `deck` material,
level across the line, and fills under them, solid through the ground and
up to 4 m through air (the top voxel deck, the rest the deck's underside
stone). It clears 2.5 m of headroom over the treads, but only through air
and ground within 0.25 m of the field height, so a building or bridge deck
already standing over the line is not cut; a kit that cuts deep
(`carved_steps`, or any kit with tunnel `clear`) still notches into cliffs
the height field doesn't describe. A stair more than 3 m under or over the
ground (`stair::CUT_LIMIT`, `FILL_LIMIT`) warns with the route, the event,
the year and the place, except for kits that cut deep, and except within
2 m of where the route's own line already leaves the ground by over a metre
or within 6 m of where it climbs steeper than 1 in 1 (a gully it crosses).
Where two flights meet, each column belongs to the nearest. Give the treads
a `deck` of a stone the mesher doesn't smooth: a `smooth` surface such as
path dirt rounds the risers back into a ramp. `footpath` (0.25 m, fieldstone
treads) and Jokulgil's `carved_steps` (0.5 m) are stair kits; `stone_steps`
is the `stairs` event's default. A route given its heights (`lay_heights`)
with a stair kit is laid out the same way.

Keys for bridges and roadsides, all optional:

| Key | What it does |
|---|---|
| `over_water`, `ford` | bridges over water, above |
| `wades` | a trail that goes down into water and comes out on the far side, with nothing built in between |
| `guard_drop` | a graded road's rails and posts stand only where the land within 8 m of its edge lies this far below it |
| `sag_rate` | sag as a share of the span, when that is more than `sag` |
| `square` | the line's two ends are cut square across it |
| `abutment` | the stone under and beside a bridge's ends |
| `ends` | a piece of another kit across each end (`kit`, `long`, `inset`): a rope bridge's gate |
| `deck.boards` | `[board, gap]`: separate boards with the `under` showing between; needs a `thick` of 0.5 or more |
| `arches` | masonry arches and piers (`every`, `pier`, `rise`, `crown`, `nose`, `mat`, `ring`); the bays are stretched so a whole number fits |
| `stands` | structures along the line (`structure`, `side`, `out`, `every`, `up`): statues over a bridge's piers |

A graded kit with no `piers` of its own uses its span kit's under its decks,
evenly spaced.

`braces` are struts repeated along the line on a slant across it, each from
one [across, up] point to another (up measured from the deck surface): a
platform's knee braces from under the deck's edge in to the trunk.

`side` is `left`, `right`, `both` or `centre`. `out` is metres outward from
the surface edge, negative pulling in. `from` and `to` are heights above the
surface. Posts repeat by arc length along the whole route, not per segment,
so a fence's posts stay evenly spaced across a corner.

## Events

| Event | What it does |
|---|---|
| `ribbon` | one polyline, one kit — a fence line, a skywalk, a guardrail |
| `ribbon` with `bridge` | a level deck kit laid between two banks: seated on them, or at `height`, with a graded and walled landing at each end and the nearest road joined to it |
| `route` | A\* from one place to another with a kit; builds spans where it must |
| `stairs` | a `route` for a stair kit (default `stone_steps`) at grade 0.9: climbs straight where it can, switches back where the ground is steeper, laid out as flights and landings as above with a landing at top and bottom; sits on gentle ground and is cut into steep ground |
| `network` | named nodes and links, routed together, junctions resolved |
| `village` | a layout (grid, radial, organic, linear) as a network, with buildings on its frontages and footpaths to their doors |
| `town` | a whole town grown from its roads in: districts in their own styles, closed blocks, squares, quays, fields (docs/TOWNS.md) |
| `watercourse` | a channel that finds its own way down, and the distributaries that leave it |
| `canopy_town` | host trees grown at chronicle time, a ring platform round each trunk, walkways picked between them and stairs up a few trunks |

A `network` link with a `line`, a list of points, is drawn through them as a
curve instead of searched for (`[]` for straight), and still gets the
network's junctions: Lowmouth's cane trails go where they were trodden.

A `ribbon` also takes:

- `to_rock` (metres), with a `height`: the path runs from inside one cliff or
  rock tower to inside another and is trimmed to the open run between them,
  each end this far into the rock. Jadewater's rope bridges are laid this way.
- `level`, for a graded kit: a list of stretches held at a height,
  `{"at", "length", "height", "ease"}`, the road easing to it over `ease`
  metres either side. `"open": true` says something else carries that stretch
  (Redrock's arch bridge), so no deck, pier or ground is made under it.

## In the trees

`canopy_town` builds a network whose nodes are platforms instead of points
on the ground. It grows its host trees itself, from the seed flora will use
(`Growth::seed`), so it knows each trunk's girth at platform height
(`stamp::trunk_reach`) and where every limb is. Each platform is a closed
`ring` ribbon at a height from a smooth field across the town, held under the
crown, with its `rail` laid in arcs that leave a gap wherever something
joins. Every pair of platforms close enough (`max_link`, rim to rim), level
enough (`max_grade`) and with a clear straight line between them is a
candidate walkway: clear of other trunks by 1.2 m past its edge, of other
platforms within 4.5 m of its height, and of limbs by its headroom. The
shortest set that joins them all is built first (a spanning tree, so one
refused candidate only means another is taken), then up to `loops` times the
platform count of shortcuts, each only where the way round over the built
walkways is more than two and a half times the way across. Two walkways may
cross in plan only when one passes 4.5 m over the other, and no two things
join a platform within 34 degrees of each other. A town that still falls
into separate groups says so in its summary and as a warning.

Stairs go up the trunks spread furthest apart, starting with the lowest
platform: a helix just outside the deck's edge, its radius following the
trunk out over its buttresses, and a flat landing in onto the deck. It
arrives at the far end of the longest stretch of rail, so its last turn,
which passes close under the deck's edge, has no walkway over it.

With a `cabin` kit, a share `cabins` of the platforms take the wide ring
`cabin_ring` and carry a cabin bent round the trunk: an arc of the kit, with
its end walls from `<cabin>_wall`, `<cabin>_gable` and `<cabin>_lintel`.
`lookouts` is how many of the others get a second, smaller platform 6.5 m up,
with a stair of its own.

Walkways and platforms are laid with `route::lay_heights`, which takes the
surface height point by point; `lay_at` is the same with one height for the
whole line. `VG_CANOPY_DEBUG=1` prints every platform and walkway, for
framing screenshots.

## Water

A channel is a route with a different idea of cost. `watercourse` turns the
search round: only the rise of a step is paid for, falling is free, and a step
that climbs more than a few tens of centimetres is refused, so the line that
comes back is one water could take. `via` points keep the geography a world is
built round — the bend a village stands on, the gap the river comes through —
while the line between them is found rather than drawn.

Branches are what make a delta. Each leaves the trunk a fraction of the way
along it and goes to its own mouth, paying three times over for ground the
trunk already took, so it diverges instead of falling straight back in. A
channel stops when it reaches water deeper than itself, and its last quarter
is cut in two shallower, narrower steps: a distributary runs out rather than
ending in a blunt trench.

The carving and the water are the `river` event's own — `watercourse`
registers what it cut under its name, so `settle_water` fills it, an
`avulsion` can break it out later, and everything that works on a `river`
works on it.

## Validating a change

Overhead first, then the ground. `--map` draws the whole world from above,
which is where a network's shape shows; `--headless --ground X,Z --look` puts
the camera at a junction. A layout change that reads well from above and
badly at a crossing is not done.
