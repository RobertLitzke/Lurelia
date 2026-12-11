# Jadewater Caves

A kart course on the pilgrim way of the Order of the Lantern, round a bay of
Jadewater's limestone towers. Where the Hemlow course is low country seen in
depth and the Thornpan course is stacked up and down a gorge, this one
threads: close walls, bamboo meeting overhead, two cenotes either side of the
road, and a causeway that goes straight through the towers in its way.

## Why the road goes where it does

The Order came to Jadewater by sea and landed on the beach on the west side of
this bay, under a line of shore towers. Their temple stood on the Lantern Rock,
the flat-topped tower at the south end of the lagoon, and the way they made
from the landing to the temple is the lap.

**The shore road** runs north from the landing along the top of the beach,
the shore towers close on the left and the lagoon on the right. The start line
is here.

**The bamboo holloway.** The way turns inland up a joint in the limestone the
rain opened, and pilgrims' feet and the rain together wore it down below the
ground either side. The Order's bamboo cutters kept the golden bamboo along it
and bowed the culms in over the way, tying them until they set, so the
holloway is a green tunnel the sun only reaches in shafts. Towers stand in the
bamboo on both sides, twenty to forty metres off.

**The Lantern Eye.** Where the holloway comes out, a cave roof fell in long ago
and left two cenotes side by side: the Lantern Eye, fifteen metres across, and
its smaller twin. All that parts them is a sill of rock a road wide, and the
way crosses it. The living film that lights Jadewater's caves grows on the
overhangs at the waterline, seven metres down, and the moss on the rims glows
with it. The road has a low stone rail along the sill, and the pads before it
put a kart in the air over it: for a second the drop and the light are under
the wheels on both sides.

**Tern Flat.** The way comes down to the north shore and out across the lagoon
on a bar of white lime sand to Tern Islet. Pilgrims crossed it at low water.
Reef grows either side of the bar, and the rays come in over it. During a race
the tide comes in: the bar is dry on the first lap, wet on the second and
ankle deep with spray on the third.

**The channel.** Past Tern Islet the tide has scoured a channel the bar never
closed. The Order never bridged it; the road jumps it, off a lip on the islet,
landing on the far bank as it falls away to the causeway islet.

**The Pilgrims' Causeway.** From the causeway islet the Order built a stone
causeway on piers across the shallows to the Lantern Rock, with coral-red
lacquered rails like the bridges of the Red Way. A great torii stands where it
leaves the islet. Two towers, Lin and Shu, stood in the line, and the Order did
not go round them: each had an old water passage through it near sea level,
and they widened those into bores for the causeway. The film grows on the
bores' roofs as it does in every passage near enough to the Well, so the lap
goes bright sky, a dark bore lit cyan with the film's threads hanging, bright
sky over the water, and again. At night the bores glow out over the
shallows and their light lies on the water under the causeway.

**The gate and the terrace.** The causeway ends at the Lantern Rock's western
fin, and the Order cut their gate through it. Out of the gate the road comes
onto a terrace the Order levelled on the Rock's side: stone lanterns that the
film has grown into and still glow, prayer flags strung across the road, a row
of little stone figures, a torii and steps up a cleft to the hall, the pagoda
and the bell house on the top.

**The switchback.** To bring stone and water up from the shore, the Order cut a
ramp into the Rock's south face. The road takes it east along the cut face,
the beds of the limestone stepping in and out beside the rail, round one
hairpin, and back west along the shore with the lagoon, the causeway and the
glowing bores in view across the water, to the landing.

## The world

The towers are drawn as `tower` events: three the road goes through (Lin, Shu
and the Lantern Rock with its fin), a rank along each side of the road, a
second rank behind them, a field of them in the lagoon and the big ones round
the edge of the bay. The cenotes are `cenote` events with a lined `passage` at
the waterline for the glowing overhang; the film in the bores is the tunnels'
lining (`lantern_film`), with lamps for its light on the road and the water.
The bamboo arcade, the cut face of the switchback, the torii and the steps are
shapes in the track file. `gen/world.py` writes `chronicle.json` from the
built track, and `gen/bamboo.py`, `gen/cut.py` and `gen/torii.py` write those
shapes into the track file between their marker comments; rerun them after
moving the road.

The track is built from tools/course/maps/jadewater.track by
tools/course/track_file.py; the world round it is this folder's chronicle.
