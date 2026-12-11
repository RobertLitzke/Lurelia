# Kart course briefs

One file per course: what an agent designing a new course needs to learn from
the existing ones, in a few kilobytes each. Each brief has the course's
numbers (`report.txt`), its whole layout (`.track`, with long generated runs
of shapes folded into one line), and a digest of the world round it, where
every entry carries its `cause`: why that thing is there.

Made by `python -I tools/course/export_briefs.py`; run it again after a
course changes. The briefs are read by people and agents, never by the
engine.

## How to use them

Give a designing agent this README, two or three briefs that show the
techniques you want, and `tools/course/FORMAT.md`, which is the full format
and the reference for every line in a `.track`. Tell it the world the new
course belongs to and the personality you want.

Learn from them; don't copy them. Take how a course gets its effect (a
holloway, a ramp round a tower, a crossing, a flood that rises by lap), not
its coordinates. A new course should have a shape on the map and a
personality no other course has.

Each brief's "world round it" section is the other half of the design. A
course reads as full because of what stands beside the road, and each thing
there has a reason in the place. Write a `cause` for everything you add.

## Which brief shows what

| Brief | Personality | Look here for |
|---|---|---|
| thornpan | stacked vertically | a ramp spiralling up round a rock tower; a trestle bridge over the gorge floor and a gallery (7 crossings); a big jump off a step with pads; a flood that rises by lap; herds; trestle bents generated under the deck |
| hemlow | flattish, depth all round | a holloway sunk between banks under two bridges; a figure-eight crossing; a rock cutting built from irregular `add prism` beds; woods layered into mist |
| vermilion | red rock, figure-eight | a tunnel under its own road; natural arches (`tools/course/natural_arches.py`) |
| kaldvik | big drop | switchbacks down a fjord wall; a landing hill for a long jump |
| gannet | town and harbour | a tunnel bored under a knoll with a lighthouse on top; plank piers over the water |
| lowmouth | bayou, serpentine | a jump over a levee breach; railless boardwalks over swamp (`walls FROM TO -1`) with a jump where they've fallen in; smashable cane on blind bends |
| saltmirror | salt pan | a steep banked bowl (`bank FROM TO deg A`) |
| kitehold | high grassland | glides and wind |
| ribstrand | flattish shore | jumps over dune crests; dunes and sea stacks close to the road; a beach run (kept flat on purpose) |
| cinderhorn | the most vertical | a 215 m volcano always on the right; basalt necks 30-46 m beside the road; a lava tube behind a waterfall, vaulted with `carve prism` bands (`tools/course/cinderhorn_tube.py`); a loop (`loop`); sauropod herds |
| glassfall | ribbons off the ground | a skylight (`skylight`): down a hole in a lava tube's roof and along the roof upside down, the tube carved round it by `tools/course/glassfall_crater.py`; a wall ride (`roll`); a loop and a corkscrew; glass spires beside the road |
| peregrine | rolling downs | hills under the road; a hairpin kept gentle so its inside edge isn't lumpy |

## Rules for every course

- **Full screen:** something always rises near the road, with depth behind:
  buildings, banks, rock or trees within about 10-25 m. Avoid flat field
  meeting empty sky. Steep all the time is not the aim.
- **Ground beside the road:** level with it or rising. No divots or dips.
- **Edges:** a flat run-off a kart can run wide onto and come back from
  (`verge`), not walls. Walls or rails only where the edge is a real drop;
  decks get parapets anyway.
- **Off the course:** a kart loses speed by material, and nothing snags,
  spins or traps it. A missed jump into water costs very little.
- **Grades:** at most 15%, except jump ramps and landing hills.
- **Jumps:** a straight run-up, a lip that really kicks, full-width pads,
  landing going downhill. Lowmouth's (about 1 s, 35 m) are the benchmark.
- **Reasons:** every bridge, tunnel, cutting, arch and tower needs a reason
  in the place. No arbitrary built arches. Settlements are `town` events,
  never hand-placed houses.
- **Size:** a lap of 1.3-1.8 km, a race of about 2.5-3 minutes.

## What the engine can't do yet

Work round these; they came up building Thornpan and Hemlow:

- **Cuttings:** a `.track` `carve` doesn't cut the world's ground, and ground
  within about 12 m of the run-off is eased back to a slope. A sheer cutting
  is built from `add prism` shapes, and it needs irregular beds and lumps, or
  it reads as striped concrete.
- **Banking:** `bank FROM TO` is ignored between points that both have `at`
  heights, and decks are laid level across.
- **Decks:** trees grow up through them unless the biome under them is
  treeless. A deck can't hang from cables, so there's no true suspension
  bridge.
- **Structures:** placed structures turn only in quarter turns, so make
  variants for in-between angles.
- **Crossings:** the land fitted round a road on the ground can fill land
  under another stretch of road. A rock stack or `tower` too near a road can
  grow up through it. Check every crossing in a headless race.

## Checking a new course

1. `python -I tools/course/track_file.py tools/course/maps/NAME.track --check`,
   then build it without `--check`. The first build writes a starter world.
2. `lurelia --validate --world NAME` should report no problems.
3. Take headless shots along the road, from about 3 m up and looking along
   it, plus wide oblique views:
   `lurelia --headless --world NAME --mode explore --pos X,Y,Z --look YAW,PITCH --no-hud --screenshot FILE`.
   Yaw 0 looks north (-z), 90 west.
4. Run a headless race. Every kart should finish, with no stops and no run
   of resets.
5. Add the course to its cup in `library/cups/`.
