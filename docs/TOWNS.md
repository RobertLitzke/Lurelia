# Towns

Towns and cities grown from a few inputs: where, how big, which roads come
in from the country, and what kind of place each part is. The generator is
`crates/lur_world/src/world/town/` and knows nothing of voxels or the library; the `town`
chronicle event (`world/chronicle/events/town.rs`) turns its plan into a
world. Buildings are drawn from their footprints by the same code as an
imported city (`world/city.rs`), so a town costs only its polygons.

## How a town grows

The steps run in the order a town grows in.

1. **Main roads.** Each gate (a point out in the country) is joined to the
   centre by A* over the land (`grow::main_roads`): it climbs as little as it
   can, crosses water where it is narrowest, and joins a road already found
   rather than running beside it, so the roads gather before they reach the
   middle. Inside the town's ragged edge they are high streets, outside it
   country roads. With no gates given, three or four come in from wherever
   the land allows. A centre in water or on a slope moves to the nearest dry,
   level ground.
2. **Where the town reaches** (`extent.rs`). Not a circle: every patch of
   ground is scored, distance from the centre counting against it and
   nearness to water and to the main roads counting for it, and the town is
   the best-scoring ground joined to the centre, as much of it as a circle of
   the radius would cover. A town by the sea stretches along the shore, and
   every town strings out along its roads. A town with wide water (a sea, a
   lake, an estuary) within reach has its market moved to the waterfront
   first. Everything after asks how far inside or outside this shape a point
   is, so the core, the districts, the thinning plots and the farmland all
   follow it. `waterfront` and `ribbon` (both default 1, 0 for none) set how
   hard water and roads pull.
3. **Districts.** The sectors between the main roads, where they cross the
   middle of the town, are the districts; the core is where the score is
   lowest, out along the water and the roads like the town itself. A big
   town (over 200 m) or a walled one has a ring road round its core; a small
   town's edge is its back lanes. Each district has a style (below).
4. **A bridge street** from the market over the shortest crossing nearby,
   when no main road already crosses near the middle.
5. **Quays**: a street at the water's edge where the town faces wide water
   (or anywhere water runs through a town over 250 m), with a handful of
   jetties near the market.
6. **Each district's streets**, in its style. Streets that grow stop 15 to
   45 m short of the town's edge, each its own distance (most near 15), so
   their plots fit inside it and their ends don't line up along one contour.
7. **Clean-up.** Dead ends shorter than 26 m go; a dead end with a street
   within 60 m ahead is carried on to meet it; dead ends out at the edge are
   joined in pairs by a lane along the edge, and any left out there go. A
   high street becomes a country road at its last junction, not partway
   along an open road.
8. **Squares, plots and buildings** (`lots.rs`), then **fields**
   (`country.rs`).

The street graph (`graph.rs`) stays planar throughout: a crossing is always a
junction. A line either cuts through what it crosses (`insert_line`, for a
surveyed grid) or stops at the first street it meets (`grow_one`, for a lane
that grew). A line that would run alongside an existing street within a few
metres is dropped there (`uncrowded`), so two streets never lie on top of
each other and junctions never have fences or kerbs across them.

## District styles

| Style | Streets | Building |
|---|---|---|
| `grid` | lines every 80-120 m one way and 45-58 m the other, square to the nearest main road, cut to the district, each end out at the town's edge cut back a little further by its own amount; a back alley down most long blocks | closed blocks of terraces |
| `radial` | rings round the centre crossed by spokes; in an outer sector, arcs of the same circles | closed blocks, taller |
| `maze` | lanes laid one at a time through the emptiest point left, each leaving a street at a right angle and running on until it meets another, bending to climb as little as it can; passages through the bigger blocks; in a small town, back lanes 42 m behind the main streets first, for long narrow plots | closed blocks of narrow plots |
| `suburb` | curving collectors, closes 70-90 m apart with turning circles, loops | detached houses in hedged gardens, set back, most with a garage and a drive and a tree on the lawn |
| `village` | a few lanes off the through road | rows of cottages along them |
| `ribbon` | none of its own | cottages strung along the roads already there, as a town grows out of its gates |

Ground within 40 m of water is built up as closed blocks whatever its
district, so the waterfront is the densest part of a port.

A town that grew thins toward its edge: near the edge, away from the roads
in and the water, more and more plots are left empty, so building clusters
on the roads out and fades into the fields (`gradient`, default true). A
suburb is built out to its edge. In a town under 170 m radius the houses of
the closed blocks stand a little apart (`gaps`, default 1.6 m there, else 0)
and are mostly two storeys.

## Plots

Every metre of the town is given to the street whose kerb is nearest it, on
one side or the other, and remembers how far along that street it lies.

In the dense districts the band along every frontage, a plot's depth deep, is
cut into strips square to the street, a plot's width apart; a strip is the
cells whose nearest street is that one and whose foot falls in that stretch.
Plots therefore meet their neighbours exactly and fill a block of any shape
all round, leaving a yard in the middle; a deep yard may have a workshop or
coach house at its back. The two part-strips that meet at a
corner join into one corner building, which fills its corner whatever its
shape (`"irregular": false` cuts it back to a rectangle square to its
street). Each footprint is the hull of its strip. A row keeps near one height,
its ridges run along the street, and its roofs are pitched low with short
eaves so neighbours' roofs line up. The edges of a square count as frontage,
so a square is lined with buildings facing it.

Elsewhere (suburbs, villages, ribbons) a house stands detached in a plot cut
along the frontage, set back, with a gap each side. In a suburb the garden
runs back to the plot behind, hedged along the side and the back (one hedge
for two back-to-back gardens), and a garage stands beside most houses with a
drive to the street.

## Notable places

Each is the caller's choice:

- `market` (default true): a square at the centre, long along the main road.
- `squares`: more, at the busiest junctions of the dense districts.
- `churches` (default 1): the first on the market, the rest on the squares.
- `parks` (default none under 180 m radius, one to 280 m, two beyond).
- `wall`: a crenellated wall a plot's depth outside the ring, following the
  hill's contour, with towers along it and a pair at every gate. Houses back
  onto it; the ring inside it is a lane.
- `alleys` (default true) and `yards` (default true, fences between back
  yards).
- `landmarks`: library structures, each `{"structure": ..., "near": ...}`
  with `near` one of `market`, `square`, `edge`, `water`, `high` (the
  highest ground, for a church or a castle on its hill), `anywhere`. A
  landmark on the market may stand in the square. One near the edge or
  anywhere stands on a street and faces it, on a street that runs near a
  compass line if there is one (structures turn only by quarter turns).
  `"poi"` names it on the map.
- `houses`: library structures for the detached houses of the village,
  ribbon and suburb plots, picked in turn: a world's own cottages instead of
  footprint houses. Each stands on its plot facing the street, where the
  street runs within 20 degrees of a compass line; plots on other streets
  get footprint houses, so give the kit materials that match.
- `green`: the market is a village green, left as grass on the lie of the
  land with the lanes running across it, not a levelled, paved square.
- `infill`: up to this many more of `houses` on the ground the street plots
  leave (back plots, corners), nearest the streets first, each turned to
  face its street, kept 2.5 m in from the town's edge, and only where a
  footpath can reach it. For a small top where few streets run square to the
  compass (Kitehold).
- `paths`: a footpath 1.4 m wide (the kit's `path` street, else its `lane`)
  from the door of every library structure to the nearest street, square or
  path, routed round the buildings and sharing the paths already laid.
  Later infill houses keep these paths clear.
- `footprints` (default true): false leaves the plots a library house can't
  take empty, so the town is all library structures; with `infill`, those
  plots are free ground for it. The town's structures
  are registered under its `name` like a `settlement`'s, so an `abandon`
  event can age them (Glassfall's village).
- `walkways`: a town on stilts over shallow water. Every street is laid with
  this route kit (a boardwalk such as `bayou_walk`) instead of being paved;
  water up to `stilt_depth` m deep (default 2) counts as ground for streets
  and plots, deeper channels stay open and the walks span them. Nothing is
  graded or paved, only library structures are built (use stilt houses for
  `houses`), and each gets a gangway from its door to the nearest walk.
  Put the gates due north, south, east and west of the centre so the walks
  run on compass lines and the houses can face them (Lowmouth).

## Fields

`fields` metres of farmland go round the town, out to a ragged limit. They
are laid out from the roads the way strip fields were: each side of every
road out of town is cut into strips square to the road's general line
(bends smaller than a quarter field are straightened out first, so a lane
that zigzags down to a ford doesn't fan the walls out), a field's width
apart, in rows whose backs run parallel to it, and further back the fields
widen (every other cut, then every third) so the cuts behind still meet the
ones in front. Each patch of ground belongs to the road whose verge is
nearest it, as each plot in town belongs to its street, so where two roads'
fields meet they meet along a line. A boundary is found once for each pair
of neighbouring fields: two fields never each build a wall along the same
line, every field is closed, and boundaries stop short of the roads. Near the
town and on high ground the boundaries are heaped stone walls, further out
and lower down hedges with an oak here and there, and the odd paddock has
rails. A farmhouse and barn stand by the road every 250 m or so. `crops`
names regions painted on the fields, for biomes with `"crisp": true` so the
crop stops at the wall.

`farmland`, an outline, replaces the ragged limit: the fields fill it
(outside the town) and nothing past it, for a town whose farms have to stay
where an older map had them.

Roads the world already has count too. Every road the routing engine lays
with a surface wider than a fence goes on a list (`route::RoadLines`), and a
town adds its own roads out; a later town or `fields` event hangs fields off
all of them and keeps its walls clear of them. Ground something already holds
(a building, a yard, a path) is left alone by streets, plots and crops.

### Fields on their own

The `fields` event lays the same farmland in an outline away from any town,
off whatever roads run near it:

```json
{"year": 1790, "event": "fields", "area": [[930, 520], [1078, 401], ...],
 "crops": ["pasture", "hay", "pasture"], "kit": "harbor_town",
 "field_size": 70, "farmsteads": true}
```

It needs a road near the area to start from, and comes after the events
that lay those roads.

### Field sheds

Each field big enough (about 0.1 ha) has a corner away from the road, and by
the event's `shacks` rate a shed stands there, its back to the corner and
its door to the field, stepped further in where the corner is narrow and
left out where the ground is taken or steep. `shacks` is one chance for
every field (`0.2`), or a chance by crop region with a `default`
(`{"default": 0.15, "pasture": 0.3, "orchard": 0}`); 0 is none. Left out it
is 0.15. A `town` takes the same `shacks` for its own fields. The kit's
`shacks` list names the structures (`field_shed` and `field_shack` where it
names none; Kitehold's uses `field_bothy`). The summary says how many stood
and how many corners were crowded or steep.

## The kit

What a town is made of comes from the `town` section of a city kit
(`library/cities/`, named by `"kit"`): wall and roof materials by district
style, trims, street surfaces by rank (`main`, `street`, `lane`, `quay`, ...,
or `<style>_<rank>`), the plaza, flat roofs, the church, street and park
trees, route kits for field walls, rail fences, hedges, garden fences and
the town wall, the sheds for field corners (`shacks`), and what stands in
the middle of a court (`court`, plan 2 only). `old_town` is a European town, `harbor_town` a New England
one, `cotswold_village` a limestone village with dry-stone walls (made for a
town that stands its world's own cottages on its plots), `settler_village` a
frontier settlement of dirt lanes, `cane_town` a Gulf-coast cane town of dirt
streets, white siding and tin roofs.

`court` lists what may stand in a court: `"tree"` is one of the kit's
`trees` in an unpaved bed 1.5 to 2 m across, and any other name is a library
structure set in the middle, facing back down the lane. Each court picks one
by a hash of where it is, so the pick doesn't change between builds; a
suburb court takes the tree first. A structure has to fit with 2 m to spare
on each side (a 9 m court takes one up to 5 m across). Left out, the list is
`["tree"]` for a kit with trees and `["well"]` for one without. `like`
replaces the whole `town` object, so a kit that defines its own `town` needs
its own `court`.

`steps` names the stone for the treads of a plan 2 stepped lane (below);
left out, the lane's own surface.

### Rooms

Behind every window of a generated building is a shallow furnished room, 1.5 m
deep (2.25 m behind a shopfront), one or two window bays wide. The rest of the
building is solid (`city.rs` `room_voxel`). A home may have curtains, a blind,
a table, a shelf, a bed or a picture; a shop has a display in the window and
stocked shelves. Levels coarser than 0.25 m draw only the room's back wall
straight behind the glass, so windows keep their colour and light far off.

About two rooms in three are lit after dark. Their walls are one of four lamp
materials, each with its own time to come on and go out (the material key
`lamp`: `dusk` 0 to 1, `until` an hour from 21 to 26), so a street lights up
and goes to bed window by window.

A city kit may change the materials with `rooms`: `wall` (an unlit room),
`lamps` (four, earliest to bed first), `floors`, `wood`, `cloth` and `goods`
(six). Left out, each has a default. A kit whose `glass` is not `see_through`
(`window_dark`) hides its rooms and shows no light; `window_old` is the same
dull pane made clear.

### Building types and walk-in rooms

On plan 2 each plot has a type (`town/massing.rs`): cottage, row house, shop,
merchant, inn, smithy, warehouse, house, barn, shed, church, belfry or wall
tower, from its district, its place and its size. A type decides the building's
parts (a wing, a lean-to, a cross-wing, a church's tower and chancel) and its
front (`dwelling.rs`). The city kit's `look` sets the style: `gables`, `pitch`,
`shutters`, `shuttered`, `dormers`, `jetties`, `parapets` and `chimneys`. The
gazetteer gives a place to stand to see one of each type.

Inns, smithies, churches and bell towers have one real room on the ground
floor and a door that stands open (`city.rs` `hall_voxel`): a bar, a hearth
and tables; a forge, an anvil and a bench; pews and an altar; a winding stair
to the bell. Their lamps (`rooms.hall_lamp`) burn at every hour.

E does something in a town while the camera is away (`src/game/town.rs`): the
notice board opens the logbook, an innkeeper takes a find for word of where
the nearest other one lies, and the shop nearest the notice board gives a roll
of film for two finds.

### Street furniture

`dress` in a city kit puts lamps, cafes, shop signs and window boxes on its
towns (`events/town_dress.rs`). A kit inherits the whole `dress` of the kit it
is `like`; one of its own replaces it whole, and `{}` leaves the town bare.
Towns with `walkways` get none.

- `lamp`, `lamp_gap`: a structure and the metres between two along a street.
  They stand at the kerb, and at the corners of a square.
- `cafes`, `cafe_cloth`: table structures and the materials for their `cloth`
  slot. A cafe is up to three tables by a shopfront; every square without one
  gets one. Never use a `door_*` material in a table: it becomes a sliding door.
- `fascia`, `hanging`, `board`: sign styles for the name over a shopfront, a
  board on a bracket, and the slate by the tables.
- `shop_names`, `cafe_names`: dealt out in turn; `|` starts a new line.
- `boxes`, `box_mat`, `flowers`: the share of houses with window boxes, what
  the boxes are made of, and the flowers, one kind to a house.


The rest of `dress` applies on plan 2 only:

- `clutter`, `cluttered`: structures put against the front of each type of
  building (by `Type::key`: `cottage`, `row_house`, `shop`, `inn`, `smithy`
  and so on), and the share of buildings that have any.
- `yard`, `yards`: structures for the yard behind a house, and the share
  with one.
- `centre`, `stalls`: what stands in the middle of a square, and the market's
  stalls: three to five in a ring on the first square, never within 4 m of a
  front door.
- `fronts`: the small things on a house's front (`city.rs` `fit_fronts`):
  `stoops`, `mats`, `lanterns`, `mail`, `pots` and `ivied` are the share of
  houses with each (0 for none), and `step_mats`, `mat_mats`, `lantern_mat`,
  `bracket`, `mail_mats`, `pot_mats`, `plants` and `ivy_mat` what they are
  made of. Left out, a kit has a little of everything. The lanterns throw
  light after dark. A lantern and a mailbox go on clear wall only, so a house
  whose windows crowd its door has none.

Every plan 2 town gets a `notice_board`, in the kit's `centre` or else at the
edge of the first square or by a door.

The town's line in the build log ends with the counts.

A paved square owns its ground: the streets into it are cut square at its
edge, so no rounded street end or pavement ring shows on it. Its lots still
face the streets on paper that cross it.

## Town life

A town whose kit has a `folk` block has people in it, with dogs, cats and hens,
while you explore. A race or a match has the streets to itself.

The people are off by default: TOWNSPEOPLE in SETTINGS (`Settings::townspeople`)
or `--people` on the command line brings them out, with no reload, and
the church bell strikes the hours only while they are on. The animals, the smithy
and the chimney smoke are there either way.

When the town is built it records where people can go (`town/life.rs`,
`World::towns`): the middle of each street and its width, the squares, each door
with what the building is, cafe seats, stalls, chimneys, the church tower and the
smithy. In a plan 2 town the building's type says what it is. In an older town
its style does, and a library building's name (`use_of`). A `village` event
records the same if its `folk` names a city kit.

```json
"folk": {
  "per_house": 1.2, "most": 160,
  "bodies": {"man": 3, "woman": 3, "child": 1.6, "elder": 1, "elder_woman": 1},
  "wears": {"man": [["hair_short", "hat_flat_cap"], ["hair_long", "beard"]]},
  "colours": {"coat": [[63, 84, 104], [110, 74, 56]]},
  "animals": {"town_dog": 3, "town_cat": 5, "town_hen": 12, "town_cock": 2}
}
```

- `per_house` is people for each house door, up to `most` in the town.
- `bodies` weighs the five shapes.
- `wears` lists outfits for each shape, by the part names in
  `library/meshes/town_<shape>.json` under `extras`.
- `colours` lists sRGB colours to draw from for `skin`, `hair`, `coat`, `trim`,
  `vest`, `shirt`, `trousers`, `boot`, `skirt`, `apron`, `hat`, `band` and `shawl`.
- `animals` is how many of each creature a town of forty doors has. A bigger town
  has more. The names must contain `dog`, `cat`, `hen` or `cock`.

A kit inherits the whole block from the kit it is `like`. `{}` empties the town, and
so does an `abandon` event that names it.

Each person has a home door and a day (`lur_play/src/folk/day.rs`), worked out from
the town, the date and the clock: out after dawn, then shops, church, a knot of
talkers on a square, a cafe seat, a stall or the quay, and home by dusk, leaving in time to walk it. A few stay
out by the inn. One in seven stays in. Everyone within 120 m of you is where their
day has them, and the nearest 40 are simulated and drawn (`folk/mod.rs`). They keep
to the right, step round each other and out of the way of a car, wait for a seat to
come free, stop to talk, and look at you when you are close. `Folk::scare` sends
them running to a door facing away from the noise. Nothing calls it yet, because
there are no guns or explosions while exploring.

The people are meshes made by `tools/faceted/folk.py`. A kit gets about 14 looks
(`folk/looks.rs`), and many people share each one.

The church bell strikes the hours from 6 to 22. A smithy's hammer, talk near
groups, dogs, hens and the cock are heard near by. Up to 14 chimneys within 130 m
smoke, mostly in the morning and evening and more in the cold.

`VG_FOLK_LOG=1` prints where everybody is every ten seconds. `VG_NO_FOLK=1` leaves
out the animals, sounds and smoke as well, to time a frame without them.

## The event

```json
{"year": 1200, "event": "town", "name": "Lynford", "at": "market", "radius": 190,
 "core": "maze", "core_frac": 0.4, "districts": ["maze", "grid", "village", "maze"],
 "gates": ["a_north", "a_west", "fork", "hill_west"], "fields": 150,
 "crops": ["pasture", "hay", "barley"], "kit": "old_town", "region": "town",
 "squares": 1, "landmarks": [{"structure": "market_cross", "near": "market"}]}
```

Other keys: `known_for`, structures the town is known for, each in the
smallest square it fits (plan 2); `bounds`, an outline the town stays inside (the ground an older
settlement held); `jetties` (default true), false where the world has its
own wharves; `waterfront` and `ribbon` (0 to 1, default 1), how hard the town
is drawn to water and how far it strings out along the roads in; `gaps`,
metres between the houses of the closed blocks and at least this between
library houses; `gradient` (default true),
plots thinning toward the edge except along the roads in; `irregular`
(default true), corner buildings filling odd corners; `plan` (default 1),
which generator grows the town. The explore worlds' towns are all on 2, but
for Lowmouth's stilt town; the kart worlds are on 1. Use 2 for a new town
(see below).

### Plan 2

Plan 2 tidies the street graph before plots are cut, and these differ from
plan 1:

- A lane that ends in a dead end is a court. Its end widens into a circle
  paved with the lane's own surface, about 14 m across in suburbs and 9 to
  11 m elsewhere, levelled flat. The circle shrinks to keep off water, other
  streets, parks and the town wall, and needs dry ground that falls no more
  than 2 m across; under 7 m across there is no circle. Something always
  stands in the middle (from the kit's `court`), and a building is set
  across the far side facing back down the lane, with more round the circle
  facing its middle where there is room. A court with no circle still gets
  the building across its end, or else a tree just past the lane's end.
  Plan 1's turning circles are not drawn on plan 2.
- No building is narrower than 5 m on its short side: strips that would be
  are joined to a neighbour or left out.
- Where two streets meet at under 50 degrees, the wedge between them is left
  unbuilt until it is 6 m wide, and paved with the kit's `plaza` where it is
  small (under about 60 m2).
- The fixed `streets` are never moved, merged or pruned.
- Nothing is built within 4 m of a bridge's end on the bank, across the
  deck's width and a metre more each side (a culvert has no such head).
- Streets have shapes where they meet and where their width changes
  (`town/junction.rs`):
  - Where a street carries on into a narrower one (a high street into a
    country road, a street into a lane), the wider is tapered to the
    narrower over 12 to 25 m (longer for a bigger step), on its own side of
    the node, finishing at least 6 m short of a junction's kerbs. Its
    pavement narrows to nothing over the taper and never wraps round an end.
    Where the two differ in rank or style the surface changes at the taper's
    narrow end, on a line square across the road.
  - A node of three or more arms is a junction with a pad that the street
    code reads before the strips. The road that carries on through it (the
    two most important arms within 35 degrees of a straight line) runs
    through unbroken. A side street stops at its kerb, a lane or alley
    behind its pavement (the pavement runs on across the lane's mouth), and
    each corner's kerbs are joined by an arc of about 1.5 m for lanes,
    alleys and closes, 3 m for streets and 5 m for main roads, smaller where
    the arm is short or a building stands on the corner. A street's own
    pavement runs round the arc. With no road carried through, the arms
    just meet, the most important on top.
  - A town street that meets a fixed street gets the arcs too, outside the
    fixed street's width; the fixed street itself is never narrowed or
    surfaced.
  - Grading: each junction is a plane fitted through its arms' ground out
    to the pad's reach and 4 m on, the through road counting three times,
    falling no more than 12% along the through road and 3.5% across it.
    Each street is then smoothed along its line with its ends held to the
    planes of the junctions it meets (and to a shared height where it
    carries on into another), and each pad laid flat on its plane last.
  - No junction is drawn on a paved square: the streets stop at its edge.
  - The sketch draws the streets as the game will lay them, and
    `<name>_junctions.png` beside it shows four junctions at 4 px a metre
    (hand-overs first, then crossings, then the biggest), listed with every
    junction's arms, plane and ground slope in `<name>_junctions.txt`.
    `discs` in the measures counts nodes where a wider street's round end
    shows past the kerbs of the streets it meets (0 on plan 2), and the
    width step is taken at each way's end at the node, so a taper is no step.
- A lane, close or alley (never a street, main road, country road or fixed
  street) that climbs more than 1 in 6 over 8 m is laid as steps, with the
  layout route stairs use (`route/stair.rs`, see `docs/ROUTES.md`): risers
  of 0.25 m, one going of 0.5 to 0.75 m, flights of 6 to 14 risers and level
  landings of at least 1.5 m between them, at bends and where a building's
  door opens onto the lane (within 1 m of it, when the flights still fit).
  The steps stop short of each junction's pad, and a stair keeps going until
  the lane falls under 1 in 8. They take the lane's full width, pavement
  included, in the kit's `steps` stone or the lane's surface, and the
  lane's grading is held to the treads, so no tread stands proud of or sunk
  into the ground beside it. The gentle stretches between stay graded lane.
  The sketch draws flights purple with a line at each riser and landings
  pale, and marks in brown each steep lane left a ramp.
- Where a street is graded more than 1 m under the ground at its edge, the
  cut is walled: a wall 1 m thick stands just outside the pavement, solid
  from the street up to the ground as it was, in the stone of the kit's
  `town_wall` or `field_wall` route kit (else the street's own surface), and
  the ground behind it is left as it was. Runs shorter than three stations
  (about 6 m) are not walled, nor stretches by a junction's pad, beside
  another street or against a building.
- The measures add `stepped` (metres of lane on steps) and `steep` (metres
  of lane, close or alley steeper than 1 in 6 over 8 m and not on steps).

#### Exits and joins

On plan 2 a town's roads in and the world's roads are joined
(`town/exits.rs`). What they join is `route::Ways`: every way laid so far,
of any width (a route or network link of any kit, a ribbon, a `road`, a
`path`, another town's roads out). `route::RoadLines` stays as it was for
the events that read it.

- The town is laid out first as if no other way existed: its roads in
  are found from the gates as typed (`grow::main_roads`) and fitted to
  their crossings (`cross::fit_mains`), and its extent, districts and
  graph come from those lines. Inside the outline (its bounds, else its
  radius) every road in stays point for point that line. Each road is then
  fitted to its join outside the town only (`roads_out` in
  `town/mod.rs`), from where it last leaves the outline going out.
- A gate within 40 m of the world's edge, with no way to join, carries its
  road on to the edge.
- A gate within 40 m of a way joins it. Within 40 m of the way's end the
  gate becomes that end, and the road in leaves it straight along the
  way's line; it narrows to the way's width over 12 to 28 m (no more than
  0.5 m of whole width in 4 m), stops square at the join, and its height
  and grade start at the way's surface there and ease into its own over
  20 m. Of two ends there, it takes the one whose line carried on points
  most nearly at the town. Another town's road out is joined the same way.
  Otherwise the gate meets the way on its side, at its edge, square to it,
  at its height; no surface is laid along the way. Not joined end to end:
  an end a bridge lands on, a deck's end (a wharf), an end another way
  reaches within 1.5 m plus its half width of (a junction, or one road
  laid in two pieces), an end whose line carried on points away from the
  town, an end the road in would turn back from (its heading over the
  first 25 m more than 90 degrees off the end's, `exits::turns_back`), an
  end whose gate lies on another way's carriageway, and a join that is in
  the water or whose first 6 m would be. A side join at the end of a way
  that others meet there leaves from the joint along the road's own line.
  A gate with no way within 40 m stays.
- Where the gate is more than 30 m outside the outline, the stretch from
  the join to 12 m outside the outline is found again by the town's search
  (`grow::road_to`), with the ways outside the town counted as roads
  found (decks excepted), and comes in straight along the town's line for
  its last 12 m, so there is no kink at the outline. A road that rides a
  way for 12 m or more starts where it last leaves it (`exits::ride`),
  meeting it square on its side there: the stretch on the way is not the
  town's, and is not drawn or graded again. It leaves its join along the
  join's line and curves into its line (`route::lead_line`); where that
  bends tighter than 26 m within 45 m of the join it turns off round a 26
  m radius instead (`exits::turn_off`), and its bends are eased to 12 m
  (`exits::ease_bends`) up to the straight into the town. With no join
  and no edge the road keeps the line it was found on.
- Where the gate is inside the outline or within 30 m outside it, the road
  in is kept whole, point for point as the town was laid out: no join is
  shaped. The exit is recorded as it is, a way laid before the town meets
  it as it was laid, and the check reports the turn. Where the road's end
  lies on a way's carriageway its end is cut square and its pavements stop
  at that way's edge.
- The crossings on a stretch found again are sited again; those on the
  part kept stay.
- The gate end of a road fitted outside the town is kept: no pruning of
  short stubs takes it off, and it is not moved off a bank. A road kept
  whole is pruned and tidied as it was before there were joins, so a town
  with no gate more than 30 m outside its outline is laid out exactly as it
  would be with no way near it. Where pruning takes such a road back from
  its gate, the exit is where the road now ends, and the check reports how
  far short of the way it is.
- The town then registers its exits: for each gate, where its road in ends,
  the heading out there, the width and surface there and the height it was
  graded to, with the town's outline.
- A `route`, `network` or `path` laid later whose end lies inside the
  town, within 6 m of an exit, or within 40 m of one and not on another
  way and its other end is not behind the exit (more than 100 degrees
  off its heading), starts from an exit: the one there, else the one
  nearest its other end. A `route` or `path` end within 40 m of an exit it
  lies behind ends on the town's road in instead, at the road's edge
  nearest it. It leaves straight along the exit's heading for 6
  m and turns into the line it found the same way, starts at the street's
  height and eases to its own grade over 20 m, and where it is narrower an
  apron of its own surface tapers from the street's width to its own at the
  same rate as above. Where the exit's heading is more than 100 degrees off
  the bearing to the other end, a warning says the town has no road out
  that way. A `route` whose other end is within 15 m of its exit is not
  laid: the town's road already reaches it.
- After the chronicle each exit is checked against every way: joined (a
  way not the town's own within 6 m), at the edge (within 12 m of the
  world's edge), at a place (on or within 6 m of a placed structure's
  footprint, whatever way lies beyond; or within 30 m of a point of
  interest, placed structure or seat with no way within 40 m), short of a
  way (one within 40 m that it does not reach) or at nothing, which is a
  warning. A `path` laid from an exit gets the same tapered apron as a
  route. The build log
  gets one line per town, `exits NAME: N exits, J joined, E at the edge, S
  short of a way, P at a place, X at nothing; worst turn T deg, tightest
  radius R m, width step W m, height step H m, beside B m, on another way O
  m`, and a line for each fault:
  - turning more than 45 degrees within 25 m past the join: the largest
    change between the town road's heading over its last 10 m and any
    heading (over 3 m) of the way beyond within 25 m;
  - a radius under 12 m (6 m where the road or the way is a footpath)
    within 30 m either side of the join, from circles through points 6 m
    apart;
  - a step of over 1.5 m in whole width at an end join;
  - a step of over 0.3 m in height (the change in rise over 2 m across the
    join against the 2 m before it);
  - running more than 20 m within 16 m of another way without being on it;
  - lying on another way's carriageway (the two surfaces overlapping by
    more than half a metre) for longer than its own whole width, not
    counting the mouth where one of the two joins the other on its side
    (`exits::off_mouth`);
  - at a join, a pavement across the carriageway from 1 m inside the join
    to 3.5 m past it, or the street's own surface running round past its
    end where no way is (`exits::mouth`);
  - an exit at nothing with a deck within 30 m of it: a bridge on the road
    in that leads nowhere;
  - a way laid near the town (an end within 40 m of an exit, or within 25 m
    of a road in outside the town) that ends touching no way and no place:
    "a way ends N m short of the road in";
  - ending short of a way, or at nothing.

  `tools/towns/bench.sh` prints them.

### Bridges

Where a street crosses water the game walks its line in quarter metres to
find the water's edges, so a stream that runs between two points of the line
is crossed too (where it reaches across the street on both sides, not where
the street only clips a pond). Each deck starts 1.25 m up the bank and has a
square end. It rises over the span by a twentieth of its length (0.4 to
1.5 m) and clears the water by 1.5 m at mid-span. Where the banks are too low
for that, an end is raised up to 2 m on a filled ramp back along the street
(1 in 10), surfaced like the street and walled down to the ground. Piers
stand only in the water, evenly spaced, no span over 12 m; water under 8 m
needs none. Water under 4 m wide goes under the street in a culvert: the
street runs on flush with its banks, with no rail. The rail runs the whole
length on both sides and turns out 1.5 m at each end; where two half
bridges meet mid river it runs on across the joint. The fixed `streets`
are never decked by the town; whoever lays them lays their decks.

A bridge placed from the library (`place` with a bridge structure) gets
landings: each bank is cut or filled to the deck, surfaced like the road
that joins it, and a fill more than 0.3 m over the ground is walled with the
bridge's footing, as is a block under the deck's end where the bank falls
away. The road joined to it leaves the deck straight along its axis for 6 m
before it curves away to meet the road square. A bridge set on its banks
(no `height`) is reported by `--validate` when an end is left more than 5 m
off the ground, or when it is more than 20 degrees off square to the water
under it (not over a gorge 10 m or more deep). A `ribbon` with
`"bridge": true` (docs/ROUTES.md) gets the same landings and is measured the
same way, and can cross at any angle.

`streets` lays fixed high streets before anything else grows, for a road the
town didn't make, such as a race road through it:

```json
"streets": [{"line": [[300, 536], [300, 420], [300, 312]], "width": 26}]
```

`line` is the street's centreline and `width` its whole width, the road and
everything that must stay clear on both sides (a race road's kerbs and
run-off). Plots front onto its edges, nothing is built or laid inside it, and
the town's own streets branch off it. The town doesn't pave it: the caller
does. With `streets` and no `gates`, no roads come in from the country. A
world that uses `streets` needs an exe built after 2026-12-04: older ones
ignore the key and grow the town as if it weren't there.

### Settled water

Settlement is built after the water (2026-12-12: "the towns should
conform more to the landscape than the other way"). Before a settlement event
runs, if any other kind of event has run since the water last settled (or it
never has), the lakes, rivers and cenotes so far are settled for real
(`river::Settled`): they take their final shape and level and `f.inland` is
filled. The settlement events are `town`, `city`, `village`, `settlement`,
`canopy_town`, `road`, `route`, `path`, `network`, `place`, `fields`,
`stairs`, `ribbon`, `seat`, `abandon`, `sign`, `lamp`, `flags`, `kites` and
`area` (`chronicle::SETTLEMENT`). After the last event the water settles once
more, then the seam stitch runs, as before.

While a settlement event runs it reads the settled water: water is a cell
whose `f.inland` level stands 0.1 m or more over its ground
(`Fields::open_water`), or ground under the sea (`Fields::standing_water`
holds both, with the level). The flagged channel (`Water::Open`) is what the
events before the water settled carved, and every other event still reads
it. So a town's water test is the settled water, a deck's clearance and a
culvert's top are measured from the settled level under the deck (a culvert
whose bank is lower is raised on a ramp to 0.25 m over it), and routes, placed
bridges' landings and the route search's cost grid see the same water. On
settled water:

- each bank end of a deck is raised (on the same ramp, at most 2 m and as far
  as the street has room for) until the deck's underside clears the water
  there by 0.55 m, not only at mid-span;
- a deck with water under both ends (a street out on the river between two of
  its junctions) stands at its clearance or meets the decks already there,
  instead of on the bed under its far end;
- grading never sinks a bank cell under the level of the water beside it
  (`Fields::bank_floor`), in town grading, `geom::grade_strip_except` and route
  grading;
- plots keep 1.5 m off the water (`town::Ground::near_wet`), and a wall tower
  that would stand in water is left out.

A settle can run any number of times. Each one first puts back, on every cell
the last settle changed and nothing has changed since, what was there before
it, so it starts from the same ground and comes out the same. Ground another
kind of event changed since is taken as it is: a river or lake dated after a
town still cuts through it and floods it. Ground a settlement event changed
(graded, paved or took) is kept: a later settle still carves the water's own
channel, lake bed and plunge pools through it, but does not grade, raise or
surface it outside them, and reads it as it was before the town when it finds
a level, so the water keeps the level the town was built to.

`VG_SETTLE_LATE=1` builds as before this: the water settles once, after every
event, and settlement reads the flagged channel and the old level guess.

#### Crossings on settled water

On settled water a town sites its crossings before its streets
(`town/cross.rs`), on plan 1 and plan 2 alike. A crossing is a straight deck
square to the water's line (within 20 degrees, the line read as the bridge
audit reads it), from bank to bank, with 12 m of dry ground straight off each
end. Where the bank is cut steeply below its plain, the deck reaches on over
it, up to 24 m each end, to where the ground off its end rises no more than
1 in 8 over 8 m; a site whose banks stay steeper than 1 in 5 is not used.
Water up to 60 m wide is crossed (45 m for the town's own streets).

- Each main road is found across the land as before (over water the climb
  down to the bed and out again no longer counts: a bridge spans it), and
  each of its crossings is moved to the best site within 20 m along the bank,
  then within 60 m; a road already crossing within 70 m shares its deck. The
  road is re-laid straight onto the deck for 12 m each side. A road whose
  water no site can take keeps its way and the plan says so.
- The town then takes more crossings of its own, 70 m apart, where both
  approaches land well inside the town: narrowest water first, then nearest
  the centre. Each is laid as a main street from the first street straight
  off one end to the first off the other; an end that meets none is joined
  to the district's streets once they are laid.
- No other street crosses water: grid, radial and ring streets stop at it,
  lanes don't grow over it or reach across it, and the canal and plan 1
  reach-on bridges and Bridge Street are not built.
- No junction or street end is left within 2.5 m of water: an end is pulled
  back along its street, a junction moved up the slope away from the water.

Each sited crossing is sealed into the street graph once its street is laid
(`cross::seal`): four fixed nodes, the street 8 m off one end, the two deck
ends and the street 8 m off the other, joined by three segments, the deck
one of them. No later pass moves, merges or takes off these nodes or
segments (tidying, keeping off the water, pruning, plan 2's piece cutting),
nothing joins the deck ends, and nothing joins the deck. A street or quay
laid under a deck that stands 3 m or more over the ground there (read from
the ground at its ends) passes under it as one street with no junction.
One that meets a lower deck, or the 8 m of street off its end, goes through
the node at the end of that 8 m instead: from the last point it laid that
leaves that node 60 degrees or more off the way to the deck (up to 30 m
back), swinging out to a point 8 m square off the node where it has to, and
on to the first point past it that leaves it as square. So a street leaves
each deck end straight along the deck's line for 8 m before it branches. A
street the districts joined to that node less than 60 degrees off the way
to the deck swings out the same way (`cross::swing_leads`), and tidying
doesn't cut a street that meets that node as running beside another. Two
quay ends within 45 m of each other with a deck between them are joined
past it the same way. A crossing whose street was taken off over it, or one
where no street was laid over it, is not built, and the summary line says
so.

Each deck is its own way of the plan (`Plan::decks`, `Plan::deck_way`),
drawn whole from end to end as one bridge, as wide as its street and its
pavements; no deck comes from a wet run of a street, and the streets stop at
its ends. Each deck end is a fixed point of its street's grade: it stands at
the street's own smoothed grade there, or higher where the deck's underside
would come within 0.8 m of the water (a culvert's top within 0.25 m), where
grading would raise the bank beside it, or where the ground beside the
deck's last 3 m stands more than 0.4 m over it. The street is cut or filled
to it, level for 1.5 m and no steeper than 1 in 8 for 12 m off it, and so is
every other street that meets the end; those approaches are laid last, after
squares and courts, each ground cell taking the height of the nearest piece
of the approach. The deck takes the ends' heights with no ramp of its own.

Where a street the districts laid stops at a stream narrower than a
culvert's limit, with a street straight on past it within 16 m, it carries
on over the stream in a culvert sealed the same way (not within 25 m of
another crossing). Once the streets are final, crossings that lead nowhere are
taken off first, and then wherever a street ends within 6 m of water with
another street or street end within 40 m of it across water narrower than
12 m, a crossing is sited between them, square to the water's line within
30 degrees and sealed the same way (not within 25 m of a crossing still
standing); where none passes the summary line names the place. A ring or
other line laid point to point stops where it would pass over a stream
between two of its points. A street laid over a crossing that then can't
be sealed is taken off the water again.

When everything else is done (`cross::lead_joins`, `loose_stubs`,
`bank_ends`, on both plans):

- A street that joins a crossing's approach within 10 m of its lead node
  (the node 8 m off the deck's end) is moved to join at the lead node
  itself, where the move crosses no water or other street and leaves no two
  arms there within 50 degrees.
- A crossing street's end that met no street when it was laid, and still
  sticks out less than 15 m past a junction, is taken off.
- A street that ends within 6 m of inland water, other than a quay or a
  country road, is joined on to the nearest street on its own bank within
  25 m with no water between, else taken off back to its last junction. The
  summary line counts the street ends left within 6 m of inland water,
  which should be none.
- Each of the town's own crossings then takes the width of the street it
  carries (`cross::fit_width`): at each end the widest street leaving it
  beyond the lead (a line of the crossing's own rank that reaches a
  junction within 15 m of the deck's end counts as the lead, and the
  streets off that junction are measured), and the narrower end decides.
  The deck and its leads take that street's rank, a lane at the least
  (about a 3.6 m footbridge), never a wider one, so there is no step at the
  deck's end or the lead node. A road in's crossing keeps the road's
  width.

A town's decks are kept for the towns built after it, with their ends'
heights (`TownDecks`). A later town's road in that crosses water within 20 m
of one goes over that deck, at those heights, and doesn't draw its own.

The ground beside each deck's last 3.5 m is held to no more than 0.4 m over
the deck's top there once every street is graded, and no house is built on
that ground. An end also stands high enough that the deck, sloping down from
its other end, keeps within 0.3 m of the bank beside that other end's last
3.5 m. A deck on settled water is paved all along with its street's
surface between the parapets, so the paving changes only on the square line
across each end; the kit's `deck_top` is no longer laid over the water. A
whole deck's end reaches on, level, up to 2 m, until no water lies across
its full width within a metre past it, so where the water comes up beside
one corner there is no hole between the end and the bank. Just off each
end, as wide as the deck, the ground is brought up to the deck's top, so
the end's face doesn't show as a seam.

On settled water a house whose footprint has water standing on it is not
built. One beside the water has the ground under it raised to 0.3 m over
the highest water standing within 3 m, so its floor is never cut below the
water; nothing cuts or grades the plot of a house that isn't built. The
summary line gives how many houses were built of the plan's and why the
rest weren't. Junction pads are graded flat out to their reach; on settled
water two arms of a junction nearly in line, back to back, no longer claim
a long pad between them (the cosine in a side street's least claim keeps its
sign), which had graded a 25 m disc flat beside a stream and cut house-sized
pits into its banks.

A structure set down at fixed coordinates by `place` or `sign` (one with no
`base`, not a bridge, not given a `height`) whose footprint's middle the
settled water covers moves to the nearest dry ground within 8 m, and the
build log says how far ("moved 3 m out of the water"); with no dry ground
that close it stays and a build warning says so. Things meant to stand by
or in water stay where they are: those tagged `natural`, `mill` or `lake`,
and those with a water slot (a spring's pools).

The town's own crossings take street rank. A stream narrower than a
culvert's limit is crossed out to the town's edge; a bridge's approaches land
well inside it. On both plans a crossing of the town's own is built only
where 60 m of street can be reached from each end without going back over
it, or a road out, or 24 m (two houses' fronts: a village lane); otherwise it is taken off, the street off the dead side
with it, and the street on the other side stops at the bank. Once every
street is laid (and joined on), a town with crossings has its junctions
tidied once more on both plans. No plot is built on a sited deck or within
4 m of its ends. A landmark meant for a square that finds no room there
tries the other squares, in a fixed order that takes no numbers from the
town's stream. On settled water Bridge Street runs only to the bank, and
only in a town with no crossings of its own.

A main road fitted to its crossings can step over the town's edge and back
in; its country road starts where it leaves the town for the last time, so
the two meet.

### Bridge audit

Every crossing is recorded when it is built (`world/crossing.rs`): a town's
decks and culverts, a placed bridge structure, a graded route's span. After
the last event, once the water has its final shape (the last settle and the
seam stitch), each is measured against the final ground and
water. Water here is a cell whose `f.inland` level stands 0.1 m or more over
its ground, or ground under the sea (`Fields::standing_water`). An approach is the street the deck
carries (a placed bridge's: the road joined to it; a span's: its route) for
12 m off the end; where it stops sooner, at a junction, it is carried on
along the widest street there, then the straightest.

| Measure | Fault when |
|---|---|
| hairpin (spans only): the sharpest turn within 4 m, over the deck and 4 m of each approach | over 120 degrees; the end measures are then skipped, since each end would read the other leg |
| end step: the deck's end (its slope carried on) against the ground 1 and 2 m along the approach (a placed bridge with its own landing: 1 m only, since the landing eases down) | over 0.3 m |
| end sunk: ground within the deck's width plus 2 m each side of its last 3 m above the deck. A town deck or culvert faults on either side; a span or placed bridge only within the deck's width or on both sides at once, since a road on a slope has its uphill bank cut | over 0.5 m |
| end hanging: underside (top less 0.75 m) over the highest ground under the last metre, where there is no fill or abutment | over 0.5 m |
| approach bend: the approach's first 8 m against the deck's last 8 m | over 20 degrees |
| approach offset: the approach 1 m out, sideways off the deck's axis | over 0.75 m |
| approach grade: steepest rise over 8 m of the first 12 m (a placed bridge: only where a road is joined to it) | steeper than 1 in 6 |
| deck grade (spans only): the deck's rise over its length | steeper than 1 in 6 |
| no approach: nothing to walk on within 3 m off an end (a road or path cell, ground a later `path` event surfaced, a street, a road line, a graded ribbon 0.4 m or more across, another deck; for a placed bridge also dry ground 1 m off within 0.5 m of the deck) | any |
| clearance: underside over the water, lowest along the deck (a culvert: its top) | under 0.75 m (a culvert: under 0) |
| skew: the deck against the line of the water's banks within the deck's half length plus its length (at least 4 m, at most 25 m) | over 30 degrees |
| width step (town decks): the deck's half width against the widest street that leaves an end, read 1.5 m off it | deck over 1.5 times as wide, or no street at all |
| piers: a town deck's pier on dry ground; water over 14 m with no pier (town decks and spans) | any |
| dry bridge: a town deck or culvert with no water under it | any |

An end that meets another deck (half a bridge, or a chain's next bay)
or stands in the water (a chain's inner end) is not measured; a placed
bridge's ends are judged open or not from the final water 0.5 to 2.5 m off.
A placed bridge's ends face away from each other along its deck line: the
structure's anchor need not be its middle, so
the tips `place.rs` gives can face the wrong way. An end that leads into a
lava tube or `passage` tunnel, or onto a placed structure's floor at the
deck's height with 1.75 m of air over it (a gate tower's arch), is a way
on: its ground measures are skipped. A deck with the ground more than 3 m
over it along most of its length is in a cave, under the surface the
height field holds, and is listed as not measured.

Each town is measured too: metres of street centre line over water and
under no deck (and where each wet stretch starts), junctions within 1.5 m
of water, buildings over water, metres of street with water within 3 m of
its edge for more than 8 m without crossing it, and:

| Measure | Counted when |
|---|---|
| bank ends: a street end (not a quay's or a country road's) joined to nothing, not at a deck, within 6 m of inland water | any |
| facing across water: a street end with another street within 40 m whose line to it crosses one stretch of water under 12 m wide, with no deck within 25 m of that water | any |
| pits at the bank: a building's lowest ground more than 1.5 m under the ground 3 m outside it, on the side towards water within 10 m | any |

`--gazetteer` prints a line per crossing after the events (`crossing
<kind> <label> at x,z span S m: ok`, or `: FAULT` and the faults; an end
is named by its compass side, with its x,z when both ends face the same
side), a line per town with a non-zero measure, and `crossings: N ...,
with faults: M; faults by kind: ...`. These are notes. Some findings are
also `--validate` warnings (`bridge audit: ...`), switched by constants in
`crossing.rs`: a town deck or culvert with any fault, and a street end at
the bank, are on; streets, junctions and buildings on water are off,
because Glassfall's year -90 flood cut its village road by design; placed
bridges and spans stay notes, as many still fault. With
`VG_TOWN_SKETCH=dir` the same lines and each fault's numbers go to
`dir/<world>_crossings.txt`. `tools/towns/bridges.sh [PLAN]` runs every
world in `worlds/` and townlab from the scratch copy and prints each one's
faulty crossings, town lines and warnings, then a grand total by kind and
the town measures summed; a world that takes over two minutes or fails to
load is skipped and named. The thresholds are constants at the top of
`crossing.rs`.

## Replacing an older settlement

Gannet Harbor, Shad Landing, Saurischia's old town, Hemlow, Chepworth,
Glassfall's village, Lowmouth and Mire were each hand-placed buildings,
paths and walled fields (or a `village` or `settlement` event) before a town event
replaced them. The steps:

1. Back up the chronicle. List the events in and around the old settlement:
   its buildings, its lanes and paths, its regions, its field regions and
   their wall ribbons, its signs.
2. Decide what stays. Bridges, mills, wharves and anything the story names
   stay as they are, and the town grows round them: ground they hold is
   taken, so streets and plots keep off it. Put the town event after them.
3. Remove the rest, and give the town `bounds` (or a radius that matches the
   old footprint) and `farmland` (an outline round the old fields), so the
   town and its farms cover the ground the old ones did.
4. Gates: one where each road or path came in. A gate set on a steep bank or
   against a bridge sends the road round the hill to reach it; set it a
   little short, and lay the last stretch with a `path` event.
5. Civic buildings the story names become `landmarks` with a `"poi"`; a
   world's own houses become `houses`. A town that later events build
   roads out of (Chepworth's lanes at 1300) can come just after them,
   with its gates where those roads end, so it grows round them. Walled
   fields away from the town become a `fields` event after the roads.
6. A world whose world.json says `"seeds": 1` keys each event by its place
   in the sorted chronicle, so removing or adding events moves every later
   event onto a new seed and reshuffles half the world. There, mark the new
   events `"late": true`, and give each later event that has no `seed` of its
   own a `"seed"` equal to its old place. Compare `--gazetteer` before and
   after: only the replaced settlement's lines should change.
7. `--validate`, then shoot it overhead and from a low angle; overhead shots
   from high up show coarse geometry, so judge the buildings from the low
   ones.

## Looking at one

`VG_TOWN_SKETCH=dir` writes each town's plan flat, a pixel a metre, as
`dir/<name>_plan.png` while the world builds: districts tinted, streets grey,
buildings red with their fronts yellow, library structures purple, walls
brown, hedges green, a red dot on each street end that joins nothing and an
orange one on each junction with arms under 50 degrees apart; on plan 2 each
court's circle is grey with a brown tree bed, a blue dot marks what stands
in it, and paved wedges are pale. Beside it,
`<name>_metrics.txt` lists the measures of `town/metrics.rs` (free ends,
junctions too close or too sharp, small blocks, the longest straight,
`bare_courts` (courts with nothing in the middle and no building across the
end), `thin` (buildings under 5 m on their short side) and more) and where
each end, sharp junction and court circle is; the same numbers end the
event's line in `--gazetteer`. `VG_TOWN_PLAN=2` grows every town with `plan`
2 whatever its world says, and
`tools/towns/bench.sh [PLAN]` prints those lines for Bonebight, Gannet,
Saurischia and townlab from a scratch copy of the data. Townlab is a test
world of three towns for comparing changes, kept in `local/worlds/townlab`
and not in the repository; the scripts need one there.
`tools/towns/shots.sh DIR` takes an overhead and a low-angle shot of each;
`tools/towns/JUDGE.md` is the fixed brief a reviewer scores them against.
