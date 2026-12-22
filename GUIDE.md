# Lurelia guide

The detailed guide: every control, mode, world and tool, with the numbers
behind them. [README.md](README.md) is the short introduction and
[ARCHITECTURE.md](ARCHITECTURE.md) says where the code for each part lives.

Lurelia is a voxel engine and exploration game written from scratch in
Rust and wgpu. Voxels are 0.25 m on an edge. Worlds are
built from a short story and a chronicle of events: a 1 km volcanic island, a
red-rock desert and a tower-karst lagoon.
They have synthesized textures, cascaded shadows, a moving sun, water,
creatures with their own behaviour, things to collect, a bike, a glider,
climbing and a rope, a camera with photo tasks, and digging and building.
Every world is deterministic from its files.

## Build and run

Needs Rust (installed with rustup). Then:

```bash
cargo run --release
```

The first build takes about two and a half minutes, and later ones a bit over
a minute. For trying out edits, build with the `quick` profile instead:

```bash
cargo run --profile quick
```

After an edit it builds in 10 to 30 seconds. The game runs about 5% slower,
makes worlds about 16% slower, and leaves line numbers out of crash traces, so
use `--release` to play, time things or find a crash. Each profile keeps its
own files under `target/` (about 2 GB for `quick`).

For a long session of play or a long bot tournament, the `play` profile is
2-5% faster than `--release`, but every build after an edit takes 70 to 115
seconds:

```bash
cargo run --profile play
```

`tools\package_release.ps1` builds a copy to give to other people, in
`dist/release/lurelia`, and zips it. It takes only files git tracks, adds the
licences of the crates and fonts, and stops if an imported map or a path on
your machine would be in it.

Everything but the app is a crate in `crates/` (ARCHITECTURE.md, "Layers").

To play on a TV through Sunshine and Moonlight, see docs/STREAMING.md.

The game opens on the title screen (borderless fullscreen, or a maximized
window with fullscreen off): CONTINUE (the world you were last in, as you left
it), PLAY, settings, controls, or quit. PLAY is the one screen
that sets a run up: the game and the world are dropdowns, the lines under them
are what this game and this world put on offer, and GO and BACK stand at the
foot of the screen. The game comes first, and the world list is then the
worlds that offer it: each world lists its games in world.json `"games"`, by
their names in `library/games/` (a world with no list is one to explore).
Picking a game the world on the line does not offer moves to the world that
game was last played in. A list longer than the window scrolls (the wheel, the
arrow keys, or the bar beside it) rather than running under the buttons. EXPLORE is the game as it has always been;
DEATHMATCH is the arena, on a world whose world.json has `"shooter"` rules
(Porch); TEAM DEATHMATCH is the same arena in two sides, CAPTURE THE
FLAG needs those rules to have a `ctf` block (Sluice, Megalith), and INSTAGIB
is a variant of deathmatch with rules of its own (`library/games/instagib.json`). The
options are src/launch.rs: the animals, the day and night and each way of
travelling the world allows, then the match's difficulty, bots and target
score, and in a team match your side (and for capture the flag the captures
and time limit in place of a target). MUTATORS opens a checklist of
`library/mutators/` (low gravity, vampire, the relic and the rest, in
docs/SHOOTER.md "Mutators"); with THE RELIC ticked the target becomes
MINUTES. `--mutators relic,vampire` and `--minutes N` pick them from the
command line, and `--show-menu mutators` shoots the checklist. A line that could change nothing is
left out: ANIMALS where no biome of the world has any, the clock and the
weather on a map in space, WEATHER where the climate has one kind of day.
What you pick is kept per world and per game, so each world comes back as you
last played it; a small star before a value says it is not the world's own,
and DEFAULTS puts them all back.

The world list holds the worlds that offer the game, in groups: the last three worlds opened (once there are
two), then places to explore, arenas, and the workshop (`local/worlds/` that
is not an arena). Home, End, Page Up and Page Down move through it. Under the
list the screen says what the highlighted world is: its world.json `blurb`
(or the first sentence of its story.md) and a line of facts counted from its
files (size, biomes, species, seasons). A world's `title` is the name it is
shown by where the folder name is not it, and `"listed": false` keeps a bench
or a test off the list while `--world` still opens it. An atlas, a folder with
an `atlas.json` such as `worlds/uberworld` (eight worlds joined at their edges), is
first of the places to explore and is what a fresh
launch screen opens on; it offers EXPLORE only, its seasons are every season
its tiles have, and the rest of its options are its start tile's. Behind the menu it cycles through the
pictures in `screenshots/` and `photos/` (yours) and each world's `pictures/`
folder (bundled, any file name), cropped to 16:9 and cross-faded. The title
screen shows every world's; once a world is on the line, PLAY shows only
that world's, crossfading as you step through them, and falls back to all of
them for a world with none of its own. A world loads behind a loading screen
showing that world's pictures: first the land is built on a worker thread, then the
view around the player streams in (at most 30 s) before play starts.
`--world NAME` (or `--bench`) skips the title screen and loads that world with
the world's own defaults -- the game it is built for, everything in it;
`--mode explore|fps` overrides the game.

Esc in a world opens the pause menu: resume, save, settings, controls, back to
the main menu (saves and unloads the world), exit game (saves). The window
losing focus opens it too. H (controls) and L (worlds) pressed in the game
close straight back to the game; opened from the pause menu, they go back to
it. Menus take W/S or the arrows, Enter, Esc, and the
mouse; left and right (or right click) step a setting back and forth.

The settings are the player's, not a world's, and live in
`saves/settings.json`: fullscreen, style, shadows, sloped ground,
antialiasing, view distance (64 to 256 m, applied at the next world load),
vsync, the performance stats overlay (F3), the debug minimap (F6), sound on
or off with its levels (VOLUME, AMBIENCE, EFFECTS, WILDLIFE and MUSIC LEVEL,
0 to 100 in tens; see "Sound"), music on or off (off by default), and the last world played. Antialiasing is off or 4x; the renderer reads it when
it is made, so a change waits for the next start, and the line says so.
On an RTX 3060 at 1080p, 4x costs about 1.0 ms of frame time over off. 2x is
not offered: it measured no cheaper than 4x on a 3060 and looks worse, and a
settings file that says 2 shows as 4. `--msaa 2` still takes it,
for comparing. The in-game
keys G, T, B, F3, F6, F11 and \ change the same settings. Flags such as `--style`,
`--no-shadows`, `--blocky`, `--view`, `--msaa` and `--vsync` override them for the run
(and are saved if a setting changes). Headless, `--show-menu` with
`title|settings|juice|worlds|loading|pause|race-courses|race-karts|race` draws a menu screen into `--screenshot`
(`--rivals N` and `--laps N` set a race's field for a headless `--ride race`),
`--edit NAME` draws the EDIT page over its studio (see "The EDIT page"),
and `--show-menu look`, `look-light`,
`look-ramp`, `look-tint`, `look-map`, `look-grade` or `look-pick` draws the
LOOK page and its colour picker over the world.

On Windows with Rust's GNU toolchain, three crates in `Cargo.lock` are held
one patch release back (`libloading` 0.8.8, `parking_lot` 0.12.3 with
`parking_lot_core` 0.9.10, `winapi-util` 0.1.9): their newer releases link
Windows DLLs by name, which on the GNU toolchain needs an assembler Rust
doesn't ship. A plain `cargo update` will undo the pins and break that build.
The MSVC toolchain doesn't need them. wgpu is pinned at 25.0.2, and cpal (the
sound device) at 0.16.0 for the same reason: 0.17 and later depend on
`windows` 0.62, which links by name, and fail on the GNU toolchain with
`error calling dlltool`.

## Controls

| Key | Action |
|---|---|
| WASD, mouse | Move and look |
| Space | Jump; in water, swim up or climb out onto a bank; in a deathmatch, up to three times in one airtime |
| WASD tapped twice (deathmatch) | Dodge that way; Space straight after it is a dodge-jump |
| Ctrl (swimming) | Dive; let go to float back up |
| Ctrl (bike) | Tuck: less drag and a harder pull downhill, and it stores a charge the next jump spends |
| Shift | Sprint; a sprint burst on the bike; boost while gliding; in a deathmatch, the boost over the running pace |
| X | Get on or off the mountain bike |
| K | Get into the kayak at the water's edge (or in the shallows), or out of it onto the nearest footing |
| U | Get into the world's vehicle (Ribshore's sand rail), or out of it; far from the parked one, bring it over; held while driving, put it back on its wheels |
| C | Glide: spring about 3.7 m up from the ground and open the wings, open them in the air, fold them in flight |
| Space in a long fall | Open the wings (needs 6 m of air below) |
| Walk into a wall | Climb it |
| Z or a mouse side button | Get the rope out (it is out anyway while climbing); again to throw it at the mark, let go, or throw at the next anchor; at nothing, put it away |
| A D (gliding) | Roll; both together throws a barrel roll |
| Alt (gliding) | Look around without steering |
| V | First person or chase camera while riding, gliding, climbing or on the rope |
| F4 | Free camera (no-clip; Space and Ctrl for up and down) |
| F | Take the camera out or put it away (see "The camera") |
| J | Logbook (the photo tasks) and, a page on, the scrapbook; A and D turn pages |
| Tab | With the camera out, the next frame shape. In an arena match, the stats sheet on or off; on the final board, every fighter's numbers |
| R | Load a new roll of film when the roll is finished |
| F2 | Screenshot mode on or off (Esc also leaves it) |
| Enter, F12 | Save a screenshot: in screenshot mode, or F12 at any time for the view without the HUD. With a camera photo waiting, Enter keeps it in the scrapbook |
| Left mouse | Dig (hold to keep digging) |
| Right mouse | Build with the selected block |
| 1 to 9, wheel | Pick a block; change the brush size (1, 2 or 4 voxels) |
| L | Open world: world, game and its settings |
| G | Shadows on or off |
| T | Switch between the classic and calm styles |
| N | Jump to the next time of day: dawn, morning, midday, afternoon, golden hour, sunset, dusk, twilight, night |
| M | The next kind of weather: sun, heat, clouds, rain, snow, fog. It also pins the weather there (see "Weather") |
| Y | The next season this world has. It also pins the year there (see "Seasons") |
| B | Sloped ground on or off |
| F7 | The LOOK page: the light, the colour ramps and the grade (see "The LOOK page") |
| F8 | The EDIT page: a creature or plant in a studio, with its library entry beside it (see "The EDIT page") |
| H or F1 / F3 | Help / stats overlay. Its last line names what the crosshair is on: a creature or find, else the material, its id, distance and voxel, and `IN <name>` when that voxel belongs to a library structure |
| ' | The lantern on or off. It is on to begin with and lights only where it is dark: in a cave, or at night, as bright as it is dark there (docs/CAVES.md) |
| \ | Juice (announcements, effects and feedback) on or off for the game you are playing; SETTINGS, JUICE has a level for each kind (docs/JUICE.md) |
| F6 | Debug minimap: the ground 320 m round you in the map colours, north up |
| ; | Map: the whole world, or every tile of an atlas, north up, with the names of tiles, areas and places and where you are. The wheel zooms about the mouse, a left drag pans, a right click shows all of it again |
| ` (backquote) | Animal debug view on or off. P, I, O, `.` and `,` below work only while it is on; off closes the map, lets the pinned animal go and lets the animals run again |
| P | Ecology map: the whole world with every animal as a dot coloured by what it is doing (calm, alert, fleeing, hunting, display), the spawn and drop rings round you, and a legend |
| I | Pin the animal under the crosshair: a panel with its mood, alarm, the pressure on it by sense, its herd and its last 20 decisions with their reasons, and lines in the world for its heading and probes, its kin, its flee radius and your scent cone. I again lets it go |
| O / . / , | Freeze the animals / run one think of them (a quarter second) / run them at ten times speed |
| F5 | Save (also saved on exit and every 30 s after edits) |
| F9 | Sound readout: what the ambience round you is made of, and why (see "Sound") |
| F11 | Fullscreen (saved in the settings) |
| Esc | Pause menu |

### Xbox controller

Any XInput controller (an Xbox One or Series pad, wired or over the
wireless adapter or Bluetooth) works without setup; plug it in at any time.
The game reads the first one connected. Pressing a key or mouse button hands
control back to the keyboard, and touching the pad takes it again.

| Button | Action |
|---|---|
| Left stick | Move; in the car, steer (finer near the centre); in the air, pitch and roll |
| Right stick | Look |
| RT / LT | Throttle / brake, then reverse. On foot: dig and build, or fire and the other fire mode |
| A, RB | Jump; in the car, hop, and held through a turn, drift. A also races again after a finish |
| B | Crouch; handbrake in the car |
| LB, left stick click | Sprint; boost in the car |
| X | Get in or out of the vehicle; held, put it back on its wheels |
| Y | First person or chase camera |
| D-pad up / down / left / right | Glide / kayak / bike / take the camera out |
| Right stick click | Look around without steering while gliding |
| Start / Back | Pause menu / help |

In the menus the d-pad or left stick moves, A picks, B or Start goes back,
and LB and RB page through a long list. The pad shakes when the car lands
hard or hits something.

Saves go to `saves/<world>/`: `edits.bin` (every voxel you changed) and
`progress.json` (position, finds, film and tasks, the chosen style and whether
slopes are on). `--fresh` starts without edits or progress, and `--save DIR`
uses another folder. An atlas (`--world uberworld`) keeps each tile's edits and herds
in `saves/uberworld/<tile>/` and one `progress.json`. A headless run never touches saves;
to test them, `--save-game` saves at the end of the run and `--load-game` reads the folder at
the start, always with `--save` naming a test folder. The random island (`--world random`) keeps its
parameters in `saves/random/world.json`, written with a new seed the first
time it is played; delete it to roll another island, or edit it to shape one.

## Riding, gliding and climbing

`crates/lur_play/src/ride.rs` holds the bike and the parts all the modes share; gliding is in
`crates/lur_play/src/ride/glide.rs` and climbing and the rope in `crates/lur_play/src/ride/climb.rs`. Every
mode widens the view with speed, leans the camera into turns and blurs the
edges of the screen. Every mode starts in first person; V swaps to a chase
camera with a rider model, which follows a point that trails the rider a
little, more up and down than across, so jumps and swings read as arcs. In
first person you see your gear: the bike's bar, gloves and sleeves at the
bottom of the view, the wing sleeves running out to the lower corners (they
bank with you), your hands on the rock while climbing, and a glove on the
rope. The line above the bottom of the screen names the mode: speed on the
bike, GLIDING with speed, height and climb rate, CLIMBING with height, ROPE
with how much is out. On foot, sprinting is 8.3 m/s, and momentum carried
into a jump (off the rope, a wall or the bike) is kept rather than braked by
the keys. A deathmatch moves on its own terms -- see below.

The mountain bike (X) follows the drawn ground and leaves it wherever the
ground falls away faster than gravity can follow, so any lip or crest taken at
speed is a jump. It rolls along on its own at about 9.4 m/s (34 km/h); W
pedals it to 12.2 m/s and S brakes. On the flat that is its top speed: the
speed worth having comes from a hill or a tuck. It turns toward where you look as fast as
its grip allows (A and D turn the view too, winding up to 2 rad/s over about
a tenth of a second and back down on release, so a tap nudges the view); look
far to the side and it keeps going straight. Shift is a sprint out of the saddle: a burst of about 1.4 s
that takes it toward 90 km/h and refills in 4 s, shown by the bar under the
speed. Downhill it speeds up gently and levels off near 70 km/h on steep
ground. Holding Space loads the suspension (the view sinks) and letting go
pops the bike up; let go just after the wheels leave a lip and the pop adds
to the jump. In the air the bike hangs a moment over the top of the arc and
comes down a little harder. Landing on a downslope after half a second of
air is a clean landing and gives a little speed; landing flat bleeds it.
Bushes slow the bike but don't stop it; trunks and walls do.

Ctrl tucks. Tucked, the bike holds less air drag and the slope pulls about
40% harder, but there is little pedalling in that position, so it is a
downhill move. A tuck down a real descent at speed fills a charge (the HUD
shows TUCK and the percentage) in a couple of seconds, and the charge bleeds
away in five once you sit up. The next time the wheels leave the ground, off
a lip or off a pop, the whole charge is spent at once: a kick up and about a
third less gravity for the length of that jump, which is a noticeably longer,
floatier arc. Landing clears it.

Going fast enough (upwards of 13 m/s, and more so sprinting), thin streaks run outward at the rim of the view (post.wgsl, driven by
`Juice::ease`, docs/JUICE.md), on top of the radial blur. They
lighten a dark view and darken a bright one, relative to the pixel under them
and blended between the two, so they show against sky as well as ground
without laying a navy smudge over bright sunset cloud at the rim.

Gliding is the one way to fly. C on the ground springs you about 3.7 m up:
the legs push for a third of a second rather than firing you off in one
frame, and the wings open near the top and swing the climb round into forward
flight over half a second, at just over stall speed;
from the bike, you land back on it. For real height, launch off a cliff or
ride a thermal. C or Space in the air opens the wings and C folds them. The mouse aims the
nose and A and D roll the body: the lift tilts with the roll and the turn
comes out of the bank, at g tan(roll) across the path, so the same bank turns
more slowly the faster you are going and a turn has to be rolled into rather
than snapped. Swinging the aim across with the mouse banks the body as well,
about half as far as a key holds it, so an aimed turn leans into itself.
The roll has mass. The keys push it over against a weak pull
back to level, so it takes about 0.8 s to reach full bank, and letting go
holds the bank for a beat, comes back through level after about a second,
swings 8 degrees past and settles over another second and a half. Rolling the
other way is far quicker than letting go (about a third of a second from full
bank to level), so flying it is responsive while hands off is lazy. Hard over, the wings have little left for pulling up, so a hard
bank and a hard climb are a choice. A and D together throw a barrel roll.
Hold Alt to look around while the aim holds. The flight model is an energy glider: lift (which
grows with the square of airspeed, up to about 5.5 g) cancels gravity's pull
across the path and turns the path toward the aim, while gravity along the
path and drag (parasitic plus induced) set the speed. The best glide is about
7:1 at 47 km/h; aimed lower it goes faster and steeper (about 5.5:1 at
65 km/h, 130+ km/h in a dive, 175 km/h at the very most), and aimed level it slows, stalls near 34 km/h
and drops its nose. Diving and pulling up zooms you back up. W tucks (fast,
steep), S flares (slow, floaty, tighter turns). Shift is a short boost (about
1.4 s, refilling in 4.4 s, a tenth slower than the bike's).

In first person you see only the wing sleeves, so the shadow is cast by the
whole chase-camera flyer drawn into the shadow map alone (`Ride::stand_in`,
`Instance::shift[3]`); the sleeves themselves cast nothing. The bike and the
kayak do the same, so the rider's shadow is there too.

The air rises in thermals: round columns 35-65 m across at 3.5-6.5 m/s,
scattered over about half of each 90 m square of land, from a few metres up
to about 200 m above the ground. Circle slowly in one (S held) to climb. Wind
blows toward the east, and along a slope that faces it there is ridge lift.
The HUD shows speed, height above the ground, climb or sink rate, and THERMAL
or RIDGE LIFT. Close to the ground the wings work less hard (ground effect).

What you collide with while flying is a prone body round your eye, about
0.44 m across and 0.7 m deep, not the standing box you walk around in, so
what clips is about what the viewport shows. Leaves are flown through, at the
cost of a little speed. A contact no more than about 25 degrees into the
surface, at over 8 m/s and without S held, is a graze: the speed into the
surface is gone, what is left slides along it, and the flight carries on.
A graze costs 30% of the remaining speed per second against a wall and much
more against a floor, so a wall can be ridden but a flat belly slide drags to
a halt. Anything squarer, slower, or with S held ends the flight: touching
the ground lands you, flying slowly into a cliff grabs it (a cliff, not a
step: there has to be something to hold at the chest and over the head), and
anything faster knocks you out of the air.

## Scoring a glide

`crates/lur_play/src/ride/soar.rs` scores flying close to things. A run opens when the wings open and banks on touchdown. Twelve
rays round the flyer find the nearest surface each step; distance flown earns
in proportion to how close that is (full value inside 1 m, nothing past 12 m),
so cruising the open sky on boosts earns nothing however long it lasts. A
multiplier charges to 8x over about six seconds of flying within 8 m, bleeds
back out in the open with a two-second half-life, and resets after three
seconds with nothing within 25 m. Crashing halves it.

Most of a score comes from the lump sums, which pay at the multiplier they
were earned at and then bump it: CLOSE (anything inside 2.5 m), ROLL (a barrel
roll), GRAZE, THREAD (walls within 4 m on both sides), SKIM (a second under
1.5 m of ground above 70 km/h), UNDER (surfaces within 3 m above and below: an
arch, a tunnel, an overhang) and NEEDLE (walls within 2 m on both sides, worth
4,000 before the multiplier). Each has its own cooldown, and firing one holds
every lesser one off for a second and a half, so one tight gap pays once
rather than three times. The HUD carries the running score and the multiplier
over the gliding line, with the multiplier as a second bar under the boost
meter and the call-out across the middle of the view. The best run in each
world is kept in that world's `progress.json`.

To climb, walk into rock (or a trunk) at least head-high. Once your feet have
stopped against it for a quarter of a second you take hold (rock that flares
out at its base, like a hoodoo's, counts); in the air or gliding slowly you
take hold at once. W and S climb up (3.6 m/s) and down, A and D move across,
Space with W lunges up, Space alone pushes off (and Space again opens the
wings), and at the top you pull over the edge on your own. There is no
stamina. The climber follows round, bulging rock and leans out under bulges.

The rope (Z, or a mouse side button): the first press gets it out (while
climbing it is out already), and yellow corner marks then show where it would
catch, on rock or wood up to 48 m away. The marks sit on the crosshair and
only move off it when the aim assist has found a spot a few degrees away. Z
again throws the rope; Z with nothing in reach puts it away, and so does a
moment on the ground on foot after using it, or getting on the bike. On it
you swing as a pendulum, with a nudge at the bottom of each arc that keeps a
swing going. W climbs the rope fast enough to zip up a cliff (climbing into
the rock takes hold of it, and at the top you pull over the edge); S lets it
out to rappel; A and D swing you sideways; Space lets go with a hop; Z again
throws at the next anchor or lets go; C lets go and opens the wings. Leaves
hold no rope, and digging out the anchor drops you.

The kayak (K, `crates/lur_play/src/ride/kayak.rs`) floats on any water deep enough, the
sea, a river or a lake. K at the water's edge puts you in it on the nearest
water within 3 m that floats it; K again steps you out onto the nearest ground
no deeper than your knees, or over the side into deep water. Like the bike it
goes where you look (A and D turn the view, sweeping the boat round even when
it is still), and it glides on between strokes: W paddles in alternate strokes
at about 8.3 m/s (30 km/h), Shift sprints (about 11 m/s) and S back-paddles
and brakes. It carries its way: from a cruise it takes about 13 s to lose half
its speed. The current carries it. It runs aground where the bed comes within
18 cm of the surface: the HUD says AGROUND for as long as it sits on the bar,
and a note comes up when it first grounds and again every few seconds while
you keep paddling at it. It stops against posts, roots and banks. Your head has to clear whatever
you pass under: anything lower than about a metre over the water stops the
boat, so Lowmouth's boardwalks (1.5 m up) and footbridges (2.5 m in the
middle) are made to be paddled under. In first person you see the bow deck
and the paddle turning over stroke by stroke; the chase camera shows the
paddler.

X in the kayak swaps it for a foil board (`crates/lur_play/src/ride/foil.rs`), and
X again swaps back; K leaves either. The board wallows until about 20 km/h, where
the wing under it lifts it clear of the water, the drag falls away and it runs at
about 53 km/h (Shift about 64), banking into its turns. It follows the swell,
and running down the face of a wave pushes it. Off the back of a steep wave, or
with Space once it is up, the wing leaves the water and it flies until it lands. In
water too shallow for the mast (about 1.4 m) it stays down on the board.
`--ride foil` rides it headless.

## Driving

A world can be driven wherever its `modes` allow `drive`. Its `world.json`
names the vehicles in `"vehicles"` (`library/vehicles/`): Ribshore and Gannet
have a sand rail and an older beach buggy, Redrock has the buggy for the
desert floor, and the kart circuits have karts. A world that names none has
the ATV, and `"vehicles": []` turns driving off. The launch screen picks which
one U brings, and its DRIVE switch takes driving out.

The ATV is a quad bike on the kart's handling, tuned from the heavy kart: A
and D steer, Space hops and drifts as on a kart. It is bigger and rides on
long soft travel, so it rolls up voxel steps and over rough ground a kart
can't take. It gets more air than a kart, and in the air its nose is held
about 8 degrees up over the ground below so the rear wheels land first. Its rider
leans into turns, back as it pulls away and forward under the brakes.

U gets in. The first time it sets the car down at your feet, facing the way
you look; after that it is wherever you left it, and U within 5 m of it gets
back in, while U further off brings it over. U again gets out on the
driver's side and leaves it parked; held for most of a second it puts the car
back on its wheels where it last had all four down. The parked car is saved
with the world.

W is the throttle, S brakes and then reverses, Ctrl is the handbrake (the
rear wheels lock and slide), Shift boosts while the wheels are down, and
Space held squats the car on its springs and letting go hops it. In the chase
camera the front wheels turn toward where the view points and A and D turn the
view, as on the bike. In the driver's seat the view is fixed to the car and
turns as it turns, reversing included; A and D steer and the mouse looks round
the cab. In the air W and S pitch the nose and A and D roll; four wheels down at
once off a jump of half a second or more is a clean landing, which gives back
a little speed and some boost. Space (RB on the pad) pressed again in the air
does a trick: a front flip, a backflip with S held, or a barrel roll with A or
D held, each a whole turn in about 0.6 s, and the key held starts the next as
one ends. A key held since leaving the ground does nothing, so a drift carried
off a lip doesn't start one. A trick counts when it is finished and the car
lands clean on it: each adds half again to the landing's kick, up to three,
and a kart holds its boosted top speed half a second longer for each. One
still turning when the car lands puts it down on its nose, side or roof, and
one that strikes the ground with the body ends there. The landing note names
them (BARREL ROLL   CLEAN LANDING   1.1 S AIR), and in a race the name is
lettered a tier up (`vehicle/trick.rs`). Bots don't do tricks. Every landing after half a second in the air
squashes the car down on its springs by how hard it hit (every kart and car,
not in the driver's seat) and throws a ring of dust from each wheel in the
colour of what it landed on. In a race the player's kart letters its air time
from 0.9 s, BIG AIR from 1.6 s and HUGE AIR from 2.6 s; a bad one is lettered
small as LANDED FLAT, or HARD LANDING when it struck hard (docs/JUICE.md); `--race-until landed:N` stops a
headless race just after a landing from N seconds of air, for a shot of it. A car on its side or roof and nearly stopped
rights itself after a second. The chase camera is the default (V for the
driver's seat, hands on the wheel). The ATV and the beach buggy each keep the
view you last drove them in, from one run to the next (settings.json).

On Ribshore the wet beach below the tide line is the fast line, and the dune
ridges behind it are 40 to 54 m apart, so at 70 km/h each crest is a jump. Most animals bolt from an engine long before
it arrives; one that doesn't is pushed aside unharmed and the car loses some
speed for it, more for a big one.
Shrubs under 1.8 m (sagebrush, rabbitbrush, small cacti) are flattened as the car
reaches them and cost it a little speed. That isn't saved: the shrub is back
once its ground streams in again. Anything taller, a juniper or an ocotillo,
stops the car or turns it aside.

The surface matters: the wet beach is firm and fast, dune sand bogs a slow
car and planes a fast one, grass and mud have less grip. A material says
which it is with `"surface"` in its JSON (`hardpack`, `rock`, `sand_wet`,
`sand_soft`, `grass`, `mud`, `snow`), else it is guessed from the name
(`crates/lur_world/src/world/surface.rs`). Water slows the car; past the hubs the engine
stalls, and deeper than that it floats.

The tune is the JSON in `library/vehicles/`: mass, springs, grip, power,
steering lock and every assist. The game reads it again whenever a file
there changes, so you can edit it while driving. F3 shows each wheel's load,
slip and compression at the bottom left, and on the right a tuning panel
with every number in the tune: PageUp and PageDown pick a line, `[` and `]`
step it, `-` and `=` step it ten times as far, Backspace puts it back to the
file's value, and P writes the changed lines into the vehicle's file. Pause
(Esc) and the panel shows every line for the mouse: drag a line left or
right, roll the wheel over it to step it, right-click it for the file's
value, and click the bottom line to save. Edits
not yet saved are lost when any vehicle file changes on disk. To measure a
change without a window:

    lurelia --world ribshore --headless --ride drive --ride-secs 8 --chase --screenshot out.png

prints the position and speed every half second and how rough the ride was.
`--ride-jolts 0.5` also prints every jolt over 0.5 m/s per tick with where it
was, to find the bumps in a road (`--ride race` drives a course's lap).
For numbers to tune against, `TUNE=beach_buggy cargo test --release
vehicle_report -- --ignored --nocapture` reads the vehicle's file and prints
its pace, how far one voxel-high bump pitches and rolls it, how it copes
with rough ground, and whether a handbrake drift holds or spins. It reads
the file at run time, so edit and run again without building.
`vehicle_laps` (same form) puts the bot from `crates/lur_play/src/vehicle/bot.rs` at the wheel
for three laps of a test circuit, part of it bumpy, and prints the lap times,
how closely it held the line, how far it fell short of the speed the bot
asked for, and any time off the road, spins, flips and resets. The bot's
style stays fixed, so a change in the numbers is the tune's doing. With
`DUMP=file` it also writes the track and the path driven as CSV.

`vehicle_tournament` races three bots in three cars for 20 rounds of three
races, each bot driving each car once a round from each grid slot, with the
cars bumping each other and the bots pulling out to pass. Odd rounds replace
the car with fewest points by a variation on the best one (two numbers moved
up to 15%, kept only if it passes a bump, rough-ground and drift check);
even rounds do the same for the bots' styles. `SEED=` and `ROUNDS=` vary it.
It prints each round's points and what changed, then the final tunes as JSON
lines to paste into a vehicle file and the final bot styles.
The physics is in `crates/lur_play/src/vehicle/`.

## Kart racing

Fourteen worlds are kart courses, and
RACE is their mode on the launch screen (`--world peregrine` opens one that
way). The first three built were these. Peregrine Ridge (`worlds/peregrine`)
is 1.4 km across the chalk downs with open verges: a long straight, a banked
climb up Falcon Crest, a ridge hairpin, a drop into the Chalk Bowl and
S-bends over West Knoll. Vermilion Mesa (`worlds/vermilion`) is a 1.9 km
figure-eight in red rock country: along a canyon floor, up switchbacks
through aspens, across the mesa top through pines, down through fallen
boulders and back through a long tunnel under the road it has just driven.
Ribstrand (`worlds/ribstrand`) is 1.65 km on Ribshore's grey coast: south
down the wet beach at the water's edge with sea stacks offshore, a tangle of
small bends through the dunes past a giant's calf, north over three jumps
laid along the dune crests at a slant, and back down the beach through the
middle of a titan's ribcage to the line.
You start at the back of a grid of four karts: three bots, blue, green and
yellow, and you in red, under a chequered gantry with the grid boxes painted
on the road. W drives, S brakes, A and D steer. Space hops; held with the
steering over at speed it drifts, and every 0.8 s of drift charges a tier
of boost, up to three, that fires when you let go. Let off the throttle and
the kart slows about half again as quick as drag alone would (`coast` in
`kart.json`). Past the kerb it is dragged down toward 60% of its top speed
(`verge` in `crates/lur_modes/src/race/laps.rs`). Karts that touch push each other apart by
mass, rub off a little speed side by side, and turn without spinning
(`crates/lur_play/src/vehicle/touch.rs`).

The HUD has your place top right, with the lap (FINAL LAP on the last), the
race clock, and your last and best laps under it, then the running order
with each kart's gap to the one ahead, timed at checkpoints about every
100 m round the course (ticks on the minimap), so a gap changes as the
checkpoints are passed rather than with every twitch of speed. The circuit
is drawn small in the bottom right corner with every kart on it in its
colour, the boost pads in orange and each row of pickups as a cyan bar
across the road; where the course runs under itself the lower road breaks
off either side of the upper one. Your speed and the
drift's charge are bottom centre, each lap's time shows as you cross the
line, and WRONG WAY flashes after a second going backwards. The F3 stats
stay in the top left, but the wheel readout and the tuning panel are off in
a race. Past the kerb the HUD says OFF TRACK; a kart only goes back on the
track when it is far out of bounds (15 m past the kerb, or 6 m below the
road), after a three-second RETURN TO TRACK countdown, set down where it
left the road. A kart on its side rights itself where it is, and a bot that
is stuck backs out. The countdown beeps, each lap ends with a chime, and the
time to a third and two thirds of the lap shows against your best. Hold the
throttle from when "1" shows for a rocket start at GO (4 m/s); hold it from
before "2" and the engine bogs for half a second. The count says when: 3 is
red, 2 amber, and 1 green, bigger and throbbing. A meter under the controls
shows the window over the last three seconds, red, amber and green, with a
marker for now, and says how your start went. A second within 16 m behind
another kart and 2 m of its line puts you in its slipstream, worth up to 6%
over top speed. It pushes in full up to 8 m back and eases off to a quarter
at 16 m. Behind a kart that is itself in a slipstream or on a rail, the
slipstream reaches 3 m either side and pushes a quarter harder, so a line
of karts pulls together. Pull out of a slipstream and the push lingers,
fading over 0.75 s, so you can finish the pass instead of stalling
alongside (`crates/lur_modes/src/race/feel.rs`). Four pale blue ribbons of
air trace the slipstream you are in, as wide and as long as its reach, and
brighten and flow faster as it charges; a wind rises and tightens with
them, and pulling out of a caught slipstream is a SLINGSHOT. A drift
squeals a step higher at each tier, leans the kart out of the turn and
puffs exhaust in the tier's colour, and every boost (a drift, a pad, an
item, a clean landing, a rocket start, a bounty) shoots a flame from the
exhaust sized by its strength and throws the driver back in the seat.

Arrows along the foot of the screen, in each kart's colour, show the karts
up to 50 m behind you along the road, placed across the screen by where
they are across the road and growing and brightening as they close. One
about to pass (within 5 m, or closing to it in under 1.5 s) pulses with a
white chevron over it. Karts that are out, wrecked, home or a lap down
ahead of you have none, and the row flips under MIRROR
(`crates/lur_modes/src/race/behind.rs`).

Before the first start of a race the camera walks the grid: it glides along
the side from the front row back in one eased move, looking down the middle
of the grid, past each rival with its name and kart on
the screen, and settles behind you as the lamps begin. Space skips it. A
restart, a time trial and a headless run go straight to the countdown
(`KART_WALK=on` forces the walk, `off` stops it;
`crates/lur_modes/src/race/intro.rs`). When you finish, a gold burst goes up,
your own driver's brain takes the wheel for a lap of honour at a cruise, and
the camera swings round the kart, from behind to its front and on round
slowly, while the results come in as the others do (`orbit_camera` in
`crates/lur_play/src/ride.rs`); Enter races again.

Once everybody playing is home the results board comes in
(`crates/lur_modes/src/race/board.rs`): the winner's name, then the rows
from last place up, each with its time counting up, its best lap and which
lap it was, and the places it gained or lost from the grid; then three
awards, each named to a kart (the first three earned of FASTEST LAP,
CHARGER, SHARPSHOOTER, DRIFT KING, HIGH FLYER and BULLDOZER); then your own
race: each lap's time, top speed, longest drift, biggest air, slams given
and taken, items used, hits landed and taken, places gained, time in the
lead, hull lost and wrecks, and time off the road. A gun's burst is one
item used, and a burst that strikes a kart is one hit however many rounds
land; a kart that is out scores nothing more. Space or an item button
skips to the end, Enter does what the line at the foot says at any time,
and Tab turns to a second page with every kart's numbers. In a cup the
table stands beside the rows, its rows coming in and the new points
counting up, and your own race is a third page. A time trial keeps its own results: each lap, the run, and the
best lap and trial against the ghost. Finished rivals cruise on
too, drawn faint, touching nobody and shedding glitter, so none is mistaken
for a kart still racing. Crossing the line within 0.3 s of a rival is a photo
finish (docs/JUICE.md).

Every kart has a driver: one of the five bot builds (racer, screen, armour,
courier, hardsuit), yours as you choose it and the rivals' drawn at random
from the others, its uniform in the kart's colour. It sits leaning back with its hands on the wheel, which they
follow round, its feet on the pedals and its head turned a little into the
bend. The pose is worked out from the seat, wheel and pedal points on the
kart and each build's own bones, so every build sits the same seat
(`crates/lur_play/src/vehicle/seat.rs`). In first person the driver isn't
drawn, and the kart is a cut-down body with no cowl or steering column and
a low nose, so the road shows over it.

Each driver is good at one thing and bad at another, on top of the kart's
handling (`crates/lur_modes/src/race/drivers.rs`, `Perk`); the driver cards
show both, and the foot and the PLAY screen's DRIVER line say them in full.

| Driver | Good at | Bad at |
|---|---|---|
| Racer | Drift boosts charge faster and kick harder | Hits do more damage |
| Screen | Carries two items, the second moving up when the first is used; grabs boxes from further away, and a box taken with both slots empty fills both | No ram dash: either button mends |
| Armour | Hits do less damage and never spin it (it staggers, losing half a spin's speed; a wreck still wrecks it); its ram dash shoves harder and hurts more | Mends (dash, wrench, rail, regen) at half the rate |
| Courier | Slipstream from further back, caught sooner, pushing harder and faster, with a longer slingshot | Its dash is slow to come back |
| Hardsuit | Goo, wells, ripples, blocks, shoves and spins barely move it, its spins are short, and grass, sand, mud and water off the road drag at it less than half as much | Drift boosts charge slowly and kick weakly |

Rivals have their driver's perk and drive to it: racers drift more of the
bends and hardsuits fewer, couriers sit in every slipstream they can,
armours reach further for rams and ram even while chasing, and screens go
out of their way for item boxes until both slots are full. The HUD shows a
screen's second item beside the first. The numbers are in `Perk::of`, not
the library, so older builds still read the library.

KART RACE on the title screen opens a card for each course
(`src/racemenu.rs`): the circuit drawn, its length, laps, rivals and
crossings, how much it climbs in a lap, your best race and best lap on it with the kart you set them in
(`records.json` in the save folder; a race the autopilot drives sets none),
and what the course is. Arrows either side of the row say how many more
courses are off it. Every race, a cup included, then goes through the driver
and the kart. Enter (or CHOOSE A DRIVER) goes on to a tall card for each
driver, close up in the kart; Enter again to a card for each kart, with the
driver you picked in it and bars for speed, pick-up, grip and weight against
the other two. Enter on a kart (or RACE) races. Tab (or OPTIONS) goes on to
the race's own list instead, with the course's card beside it and GO picked.
What the driver or kart picked is goes along the foot. Esc steps back, and
the step names along the top can be clicked, back to any step or on to the
next. The card pictures are drawn by `tools/kart_cards.py` into
`library/kart_cards/`; run it again after changing a driver's or a kart's
model. The pause menu in a race has RESTART
RACE and CHANGE COURSE. The PLAY screen still offers the
same choices as lines of its list: the course (every world that offers
RACE), your DRIVER, your KART (the plain kart; a heavy one, fastest on the straights and
the winner of any shove; a quick one, first off the line), how many RIVALS (1
to 7, so eight on the grid), LAPS, DIFFICULTY (how hard the rivals drive: Easy, Medium, the default, or
Hard, each a rival brain, `Brain::level` in `crates/lur_modes/src/race/brain.rs`;
nothing slows the leaders to wait for you), CONDITIONS (the weather, held for
the race: rain and then snow make the road slippery for everyone), and the
TIME of day. RIVALS, LAPS, CONDITIONS and TIME start on Default, the course's
own, with what that comes to written under it. At night, and by day in rain, snow, fog or a storm, every kart has headlights and tail lights, its lamps
glowing on the model; the tail lights brighten while it brakes, by day too (`crates/lur_play/src/vehicle/lights.rs`). A
course with `lights` has lamps on posts along the road. Rivals drive all three karts,
each driver fitted to its kart's grip (`Style::for_kart`). `KART_ARMS=off`
races with no item boxes, for timing.

The gantry over the line carries four countdown lamps: red at 3, 2 and 1,
all green at GO. A cup is its courses in turn (`library/cups/`), with 10,
8, 6, 5, 4, 3, 2 and 1 points for the places and the table beside each
race's results; Enter there goes on to the next course, and after the last
to the podium (`crates/lur_modes/src/cup.rs`, which the arena's cups share:
docs/SHOOTER.md, "Cups and rotations").

The Opal Cup races four courses from the other cups through one day, dawn
to a snowy night, and each lap of each has its own weather and hour. When
the middle kart of those still running crosses the line to start a lap,
the weather blends to that lap's over about four seconds, and every kart's
grip with it (rain and thunder 0.85 of the dry, snow 0.72; the rivals
brake and corner by it too). A loud line says so (LAP 2 - DRY STORM, NIGHT
FALLS, THE FOG LIFTS). The hour moves with how far round the field is,
through each lap's hour at the middle of that lap, so the sun, the sky, the
shadows and the lamps go with the race and never back. The plan is
`library/cup_plans/opal.json`: for each course a list of laps, each a
`weather` and as wanted an `hour`, a `season` (the first lap's, set as the
course loads), a `say` and a `blend_s`. The cup's card shows each course's
weather by the lap, and the HUD shows the next lap's in the last third of a
lap. A single race and a time trial never change their weather this way.
A race in the Opal Cup sets no course or lap records, since its laps are
not raced in one weather.

MIRROR, on the list before a single race, a time trial or a cup (and kept
like the rest), draws the world, the karts and every effect left for right.
The HUD and the menus stay the right way round, the steering, the mouse and
the stick turn over so left turns left on the screen, and the sound's left
and right swap with the picture. The minimap turns over too. Nothing the
race does changes, so mirrored laps count for the course's records and
ghosts as any other. The results say MIRROR. Headless, `--mirror` draws a
race mirrored.

MUTATORS, on the list before a single race or a cup (never a time trial),
opens a checklist of race mutators, kept like the other options. They are
files in `library/mutators/` like the arena's, with `"games": ["race"]`;
their hooks are `race/mutators.rs` (one `Hook` type each, one line in
`build`), with every number in the file's hook settings. The card before
the start names each one and what it does here, and the results board, the
podium and the cup table name them. A race with any of them on sets no lap
or course records, as in the Opal Cup; a cup's trophy is still won with
them on. Headless, `--mutators elimination,bounty` turns them on.

- ELIMINATION: the field less two go out before the final lap, spread
  evenly: on the start line of laps spread over the race when there are
  laps enough, else evenly round the lap, moved onto a sector line where one
  is near. At each point the last kart still running is out once every other
  has passed it, in a wreck's burst, and takes the last place still open. The
  next point is a red bar on the minimap, the HUD gives the metres and
  seconds to it and who is last, and the last kart carries LAST over it. The
  player in last hears a warning at 250, 120 and 50 m, each higher. A player
  who is out sees their place and watches the leader; Enter goes to the
  results. Rivals in last near a point spend what they carry at once.
- BOUNTY ON THE LEADER: after the first 10 s, the kart that has led 3 s
  without a break carries the bounty, marked over it for everyone and named
  on the HUD. It takes nothing from the boxes and keeps what it carries. A
  hit on it by an item, a slam or a dash pays the hitter 1.5 s of boost, at
  most every 2 s each. Rivals go for it first.
- REVERSE GRID: in a cup every race after the first starts in the reverse of
  the cup table. It is faint in a single race, which already puts the player
  at the back. The card lists the grid, front first.
- LOW GRAVITY (`kart_low_gravity.json`): a kart with every wheel off the
  ground and not on a loop, corkscrew or wall ride falls at 0.6 of its
  gravity. The ground is untouched, so grip and braking stay the same. It is
  offered only on the courses in the file's list, faint with the reason elsewhere; in a cup it is on for those
  courses and off for the rest, and the card says which.

A build from before these reads the race mutators' files, finds `race` in
`games` and never lists them for a match; it prints one line each at start
for the hook names it does not know. Headless, `--race-until WHAT` stops a
race for a shot (`card`, `danger`, `out`, `me-out`, `final-two`, `bounty`,
`air:S` for seat 0 S seconds in the air, `landed:S[:AFTER]` for AFTER seconds
(0.12) after seat 0 lands from S seconds or more of air, `behind` or `behind:N` for one or N
markers, `passing`, `draft`, `slingshot`, `boost`, `boost-rival`, `drift:N`
for seat 0 drifting at tier N, `drift-rival:N` for a rival ahead doing so),
and `--kart-flat A,B` holds the
autopilot flat out from A to B metres round the lap, as a player over a
jump.

    lurelia --world bonebight_bay --cup opal --race-cup --headless --ride race --ride-secs 400 --chase

races the whole Opal Cup with a bot in every kart, printing each change of
sky (`SKY` lines), each kart's laps with their weather (`LAPS`) and the cup
table after each course (`CUP`). `--board-at S` with `--race-linger` stops S
seconds into the results board for a shot of it (with `--race-cup`, S
seconds after the last course is scored), and `--board-page 1` or `2` shows
its other pages. `--sky-at LAP,S` stops S seconds into the change of sky for
lap LAP, and `--frame-trace` prints each rendered frame's time with the hour
and the sky, for a trace through a change (`--sky-at 2,0 --frames 420`).

The racing line polishes in. The road is cut into metre tiles, and every
kart whose wheels pass over a tile makes it 0.5% faster for whoever comes
after, for the rest of the race: seven karts on one line make it 3.5%
quicker for the seventh, and three laps of it 10.5% by the end. A kart's
top speed and drive are scaled by the polish under its wheels (POLISH on
the HUD under your speed), and polished tiles darken in four steps as they
wear in, at 1, 3, 5 and 8 passes, so you can see the line. Nothing about it
is random (`crates/lur_modes/src/race/polish.rs`), and rivals out of sight, carried round
where the world isn't loaded, polish the line as much as those you can see.
The darkening is never written into the world: it is a map of the world the
terrain shader reads (`crates/lur_world/src/world/polish.rs`), so a race full of polish
costs no voxel edits and no remeshing. A new race clears it, and wipes what
the last one did to the world (goo, blocks) the way an arena is mended
between matches (`wants_world_clean`).

Rows of pickups stand across the road on the straights, each one you can
see before you reach it: the shooter's ammunition for a weapon, the blue
breastplate for a shield, a green cross for a wrench, an orange diamond for a
boost, three yellow ones stacked for overdrive. Steer for the one you want.
What stands where is dealt from a pool, a shuffled deck holding every item
a set number of times, so every item turns up each time round the deck and
no row holds the same item twice. A box is filled as it comes back (2.4 s
after it is taken) from the next few cards, weighted by the race place of
the kart that will reach it next: rockets, boosts and overdrive are likelier
for karts further back, but any item can come up for anyone. A box no kart
can see for a second is put back in the deck and filled again for whoever is
coming, so a good item left out of sight goes to the karts behind rather
than waiting for the leader (`crates/lur_modes/src/race/arms.rs`). With nothing carried you
take it into the slot bottom left; carrying something, you drive through and
leave it for the next kart, though a wrench is taken by any dented kart and
gives back 35 hull at once; it is rare for the leader. The
left mouse button uses what you carry. The weapons are the shooter's, retuned for karts: a machine gun
along the nose that bends onto a kart near its line, a guided rocket that
follows where you look or locks onto a kart near where it is aimed, goo and a
block (in your kart's colour) dropped behind, and a disc up the road that bounces off the edge of the track
wall or no wall. A heavy hit (a rocket or goo) spins a kart out for a
second, a disc never does (unless it wrecks the kart); machine-gun rounds slow it and a burst spins it; a block slows it.
Blocks drop in a row of three across the kart, each half a block's slowdown,
and they catch the kart right behind while still falling; the rest of a row
goes 0.05 s after one of it is hit.
Hits take hull: every kart starts with 100 (HULL and four segments under
the slot), a rocket takes 25, a disc 15, a row of blocks 24, a landed ram
dash 8 and a round of the gun about one. A hit on a kart further round the
race than you does a tenth more. Each hit you land shows its number over
the kart, ticks, and knocks chips off it. The hull lost costs top speed and
drive on a curve: under 4% while more than half is left, rising to 15%
with it all gone. A kart under half crackles with blue-white arcs and is
drawn dented, more at each quarter; one in its last quarter drops bits
(CRIPPLED, HULL CRITICAL). A kart whose hull runs out is WRECKED: a
1.6 s spin at a third of its speed, then patched up to 50. Karts behind the
leader mend slowly, up to 2 hull a second 8 s or more back, none in the
lead, so damage piles up on the leader. Goo goes off in a green puff when a kart
touches it. The rest: a boost (a big kick and 1.8 seconds faster), a shield (a blue bubble round the kart,
flickering as it runs out) that turns every hit for eleven seconds and lets you
run into animals without slowing, and
overdrive, four and a half seconds a little faster with nothing able to spin you, and any kart
you touch spun out; a kart in it turns to polished chrome. Three more move karts without hurting them
(`crates/lur_modes/src/race/traps.rs`): a gravity well (a purple blob),
lobbed 20 to 40 m up the road or dropped behind, which lands, and half a
second later pulls every kart but the one that threw it within 18 m toward
its middle for four seconds, dragging them off their line, into walls or onto goo; a ripple (a
little wave of blocks), a crest of raised road running up your lane at
65 m/s over hills and round corners that throws a kart it catches 2 to 3 m
into the air and ends its drift (a shield or overdrive turns it); and a
rail (RAIL on the HUD, a little train), the racing line lit in your colour for seven
seconds, 90 m ahead of you and 60 m behind, which raises the top speed of
anyone riding it by 22%, mends 6 hull a second and lets them
smash blocks unharmed, so karts close behind can ride your wake. With
nothing carried, Shift is a short boost that takes eight seconds to come
back, and the item button is a ram dash: a kick sideways the way you are steering,
or a short lunge forward with no steering, every five seconds. A kart you
meet in the moment after is shoved the same way, into a wall or a hazard,
and loses 8 hull; it also sidesteps a disc or a rocket. With your hull
dented, the right button instead mends 8 hull, on the same five seconds.
Rivals dash too, mend once they have lost 30, put their shield up sooner
and drive out of their way for a wrench once they have lost 25; never into a
kart in overdrive: Easy ones about once a race, Medium and Hard ones into a
kart alongside (Hard only one within 7 m of the road's edge) and forward
for speed on a straight with nobody near. A rival more than 3 s behind
the leader stops fighting the karts round it and chases (`Brain::chase`):
it fires and throws only forward, drops goo, blocks and wells only with
nobody within 40 m behind, rams nobody sideways, and looks half as far
again up the road for a slipstream to tuck into and a kart to pass.
`KART_ARMS=all` gives every
kart every weapon, refilled, with 1 to 5 picking yours, for trying them out
(`crates/lur_modes/src/race/arms.rs`), and `KART_ARMS=well` (or any item's
name) gives every kart that one; `KART_WEAR=1` to `3` draws every kart
battered to that stage. S held as you use an item fires it behind (the gun and
rocket out of the back, the disc back down the road), and Alt held looks
behind, and fires behind too. The right mouse button uses the item as the
left does, except that goo and a block are thrown ahead rather than dropped
behind (W is the throttle, so the keys can't say ahead). Carrying a rocket,
amber brackets mark the kart it would lock onto if you fired now (within 12
degrees of its aim and 90 m); once fired they turn red until it lands. Every
number the items go by, such as how long a shield lasts, is in the `items`
block of `library/games/race.json`, except how often each pickup comes up
(`Item::odds`). A boost, a boost pad and a drift's boost also raise your top
speed by 5% on top of the usual boost (`vehicle/mod.rs` `FAST_TOP`). On a jump of more than 1.2
seconds, a kart turns its nose to the slope it will land on, whatever keys are
held, and sticks to it when it lands (`Vehicle::nose_for`, `stick_to`). Karts are drawn 1.3 times the size of their
physics, and are that much bigger to hit; they handle as before.

Running into someone costs little (`crates/lur_play/src/vehicle/touch.rs`). A spun-out kart
slides, since its tyres hardly grip. Drive into it, or into any kart going
much slower than you, and it is pushed off to one side while you keep most
of your speed. It gets little speed from it, so ramming a kart
you have shot doesn't undo the hit. In other hits from behind, the kart
behind loses less than the one in front gains. How big a hit feels is
how fast the karts close times how square it is: straight into a tail or the
middle of a side counts in full, and a clipped corner or a rub along the side
hardly at all. Over 6 m/s of that is a slam, with a thud, sparks and (juice)
the view punching in, all growing with it. The kart that takes it is drawn
hopping, but doesn't really leave the road, and its own first-person view
stays level. A kart going
over 7 m/s sends any animal it hits tumbling through the air, unharmed, and
loses up to a tenth of its speed, once however many it hits together. Karts
behind pass under the animal while it is up. Rivals hit animals too
(`Game::shove_animals`, `crates/lur_play/src/creatures/tossed.rs`).

The rivals are a third a little faster (2% more top speed and drive), a
third a little slower (3% less), dealt afresh each race, the rest as their
kart is. They drive a racing line (wide into a bend, tight at its apex,
wide out of it; `Track::with_line` in `crates/lur_play/src/vehicle/bot.rs`),
pass a kart braking into a bend on the inside of it, drift the tighter
bends, ride a slipstream before passing, fire back at a kart close behind
and throw goo or a block ahead onto a kart's line
(`crates/lur_modes/src/race/brain.rs`, bred in bot tournaments, `tools/kart_brains/`).

On a controller a race uses the layout most kart racers share: A or RT drives, B or LT brakes, the left stick steers,
RB hops and, held into a turn, drifts; LB or X uses the item (LB, with
nothing carried, boosts), the left stick held back while using one fires
behind and held forward throws goo or a block ahead, the right stick pressed
looks behind, and A races again (see "Xbox controller"). A drifting kart smokes
off its back wheels, then sparks blue once the drift has charged its first
boost and orange for the second, so you can see when to let go.

A new track is a `.track` text file: the land, its hills, and the centreline
as a list of points, in a few dozen lines, with road heights where you want
them exact (so the road rises onto bridges and crosses itself), stretches of
other surfaces, widths and walls, pickup rows, boost pads, jumps,
checkpoints, and the arena format's `add` and `carve` shapes for tunnels,
arches and grandstands. `track_file.py` resolves it into the world's
`track.json`, which the engine stamps after the world's own chronicle, so the
world round the track (a coast, a village, a castle) can be anything and the
road stays exact. `tools/course/FORMAT.md` describes it all. The three
circuits are `tools/course/maps/peregrine.track`, `vermilion.track` and
`ribstrand.track`.

The pieces underneath, for a race built some other way:

- `library/vehicles/kart.json` is the kart. The `drift_` keys turn the hop
  into the drift; any vehicle can have them.
- The `circuit` chronicle event lays a paved loop with kerbs through a
  `path`, graded smooth, banked a little on its turns. `rise` lifts the road
  at each path point (up to about 3 m above the ground, or it leaves a gap),
  and `wall` stands walls that high along both sides. It keeps its centreline
  and heights for the race.
- world.json `race` names the circuit, the track file (`track`), the laps,
  how many rivals and the vehicle. The world's `vehicles` should list that vehicle first, since
  the wheel model is sized from it.
- `crates/lur_modes/src/race/` runs it. The rivals drive with `vehicle::bot` (`Style::for_kart`
  for karts, `Style::racer` otherwise), see crests and descents through the
  circuit's heights, pass a slower car ahead, and bump off each other and
  you. A rival out where the world isn't loaded is carried round the
  centreline until the ground is there.

To watch a whole race without a window, with a bot driving your kart:

    lurelia --world peregrine --headless --ride race --ride-secs 200 --chase --screenshot out.png

It prints the standings every second, and stops once every kart is home;
`--race-linger` runs it on to `--ride-secs`, for a shot of the finish. To tune the kart against the bots on
the test circuit, made smooth: `BUMPS=0 TUNE=kart cargo test --release
vehicle_tournament -- --ignored --nocapture`.

`--seats 2` (up to 4) puts more people at the screen, each with a view of
their own: two split the window top and bottom, three or four take quarters.
In a race each extra seat is a kart of its own, P2 and on, and in a match a
fighter on your side. There are no controls for them yet, so the race's
autopilot or a bot's brain drives them; it is a way to see the split views
working, headless or in the window.

Each kart class has its own look (`vehicle/draw.rs`, `design_of`): the kart is
the classic (tube bumper, cream side pods, roll hoop and wing), the heavy kart
the heavy (blocky bumpers, gunmetal panels, engine stacks) and the quick kart
the sleek (a long low nose, a smoked windscreen and neon trim, in a neon of
its own colour, `KART_NEON`), all in the racer's colour. All three are on a
grid of 7.5 cm voxels (`kart_grid`), since a 32-voxel grid of 6 cm clips
anything over 1 m ahead of the body origin. The vehicle
files all keep `"model": "kart"`, since older builds draw anything else as a
sand rail. To look at one, `--kart kart_heavy` picks the player's and
`--kart-look DEG,DIST,UP` holds the camera DEG round from its front (positive to
its left), DIST metres out and UP metres up, aimed at it:

    lurelia --kart-look 40,3.6,1.7 --race-linger --world peregrine --headless --ride race --ride-secs 1 --chase --kart kart_heavy --no-hud --screenshot out.png

`--kart-orbit S` instead puts the finish camera S seconds round it, and
`RACE_BUILD=N` seats every driver in bot build N (the `fighter` list of `library/bot_roles.json`, counted from 0; 3 is the
armour). `KART_DRIVERS=racer,armour,...` picks each seat's driver, the
player's first, as `KART_SEATS` does the karts; each kart's `STATS` line
names its driver.

## Under water

[docs/UNDERWATER.md](docs/UNDERWATER.md) goes deeper into how each part works; this is the
short version.

### Scuba

Ctrl while floating in water at least 1.5 m deep dives (`player/dive.rs`). Under water the body
is a swimmer lying flat, 0.7 m tall, so it fits gaps a standing body would not. W/S swim along the
view with pitch, A/D sideways, Space up, Ctrl down; letting go hangs still with the current. Shift
kicks; a kick 0.45-1.3 s after the last one chains, up to three, each stronger, and one sooner is
ignored. A breath is 60 s and refills the moment the head is out; with none left the body rises
on its own, and nobody drowns. Breaking the surface faster than 2.6 m/s leaps.

Hold E near a manta, turtle or whale (anything with a model at least 0.32 m half-width or 0.9 m
tall) to hold on: `Game::hitch_step` carries the body at the place it took hold until E is let
go, a kick, or the animal would drag it into rock. The kayak is one object: K in it over deep
water rolls you over the side and leaves it moored (`Ride::moored`, drawn by
`moored_instance`); K within 2.6 m of it, afloat, climbs back in; K at any shore launches it
there instead. The HUD shows the breath bar and the kayak's distance and bearing.

### The look

Everything under water reads the `under` uniform (x = the surface over the camera, y =
visibility, z = sunlight falloff, w = 1 in inland water). `water_top()` is that surface in a lake
or cenote and the sea level otherwise, so light under a lake above the sea is right while you
are in it. The fog colour comes from the world's `water` palette by camera depth
(`underwater_color`), red is taken out first with distance (`water_tint`), caustics are two
ridged noise layers projected along the sun (`caustics`), shafts are marched along the view
(`water_shafts`), the surface from below has Snell's window (`fs_water`), motes become marine
snow, and wet sprites sway on a surge instead of the wind. Chunks further than five
visibilities are not drawn while the camera is under. A world sets
`"underwater": {"visibility": m, "light": per_m}` in world.json (default 14 and 0.16; Jadewater
30 and 0.07, Lowmouth 4 and 0.35).

### Reefs

Three chronicle events (`chronicle/events/coral_reef.rs`, `atoll.rs`, `cenote.rs`):

- `coral_reef`: `path` is the crest; the lower side is the sea. A flat behind the crest, a fore
  reef of spurs and grooves, a wall, an apron back to the old bed; `fore` holds the seaward
  numbers and `undercut` the share of the wall cut into caves (capsules, `fields::Tube`).
- `atoll`: a ring round a lagoon with motu, passes, patch reefs and an optional blue hole, the
  same fore reef outside.
- `cenote`: a karst hill with a flooded shaft in it whose water is inland water at its own
  level, and a bell carved below. Its bed stays a metre above the sea, because the sea is one
  plane drawn everywhere and would show inside anything below it.

They paint regions the reef biomes read: `reef_flat`, `reef_crest`, `fore_reef`, `reef_groove`,
`reef_wall`, `reef_apron`, `lagoon`, `patch_reef`, `blue_hole`, `motu`, `cenote_shaft`
(-> `cenote_reef`). `glass_reef` is `fore_reef` where `strange` is 0.25 or more.

The voxel floor is y = 0, so the sea is at most `sea_level_m` deep: 24 m on Glassfall, 12 on
Jadewater. Glassfall's wall runs to 22.5 m and the fog does the rest.

### Coral

Plant forms `coral_branch`, `coral_antler`, `coral_table`, `coral_mound`, `coral_plate`,
`coral_finger`, `sea_fan` and `sponge` (`flora::coral`), grown from limbs and blobs like trees.
They take `water_depth`, measured from a lake's or cenote's own surface where there is one, and
keep their own height (kelp alone scales with the water); a coral too tall for the water over it
is shrunk to stand 0.35 m under the surface, and skipped where the water is under three
quarters of its smallest height. Coral limbs are bevelled tubes; the forms are `flora::Form` variants and the test is `form.is_coral()`. The mesher keeps corners within half a metre of
the ground square, so a colony's foot is blocky and only what stands higher rounds: keep
species tall enough to show it. `wall_plate_coral` is a `crust` with `water_depth`, which shelves
under-water faces of reef walls and cenotes.

### Fish

`school` swimmers take a `habit` (`creatures/swim.rs`): `open` (a school in open water), `cloud` (a tight
cloud over one coral head that drops into it when startled), `hover` (one or two near a home,
pausing and turning to look at a diver), `patrol` (long passes in a depth band, minding nobody),
`rest` (rays on the sand), `bait` (a ball that turns on itself and opens round the diver), `pulse`
(jellyfish), `burrow` (garden eels that sink into the sand within 3.5 m of you) and `cruise` (a
whale shark). `above_bed` or `depth` give each species its band. Every rigged creature is one
instance per part, and `flock::steer` is quadratic in school size, so a bait ball is about 150
fish.

### Currents

The sea has currents the way the air has thermals (`player/dive.rs sea_current`): scattered by
a hash over 140 m cells, a little under half of them hold one, a meandering ribbon 4-8 m across
and 90-160 m long, 2.5-7.5 m down, running 3-5.5 m/s, only where there is 5 m of water. A diver
in one is carried along (it adds to the swim's target velocity), fish ride it at 85%, pale
`current_streak` particles flow along it near the diver, and the HUD says CURRENT. The movement
tests turn them off (`Dive::currents`), or the test sea's stream carries the diver away.

### Hunters

A species with `hunts` (barracuda, jack, reef shark, grouper, cod) rests 12-30 s, then picks the
nearest school of something it eats within 35 m and rushes it for 6-11 s at its flee speed
(`School::chase`). Prey within 7 m of a hunter frights as it does from the diver (a cloud drops
into its coral), each prey fish within 4 m darts away from it (a bait ball splits round the
jack), and a rushing hunter that comes within half a metre of a fish takes it. The swim stats
count `chases` and `caught`.

### Wrecks

`base: "bed"` puts a structure on the lowest seabed under its footprint, half a metre into the
sand (`chronicle/ctx.rs place`). Anything placed with an `age` that sits under the water crusts
over in the decay pass (`gen.rs draw_structures`): reef limestone in broad patches, and one coral
colour for the whole wreck on the thickest of it, from whichever of `reef_lime`, `coral_rose`,
`coral_violet`, `coral_gold` and `coral_white` the world has. `sunken_hull`, `sunken_ribs` and
`jar_spill` are the entries; Glassfall has the surveyor's launch on its reef and a ship below its
wall, Jadewater a junk and its jars below the atoll.

### The surface

`surface_froth` in scene.wgsl draws foam lines on open water, drawn out downwind and broken into
flecks, more in wind (`g.weather.w`); from below they show as pale patches, and the mirror past
Snell's window is banded by the waves. `wave_normal` has a broad swell layer under the ripples,
so far water keeps some texture, and the calm style takes the ripple slope down to 0.7, not 0.5.

### Testing it headless

`--pos` pins the camera; `--ground` does not, and over a long `--frames` the body floats up to
the surface. Probe the bed height first (the stats JSON `player.pos` after `--ground`), or a
`--pos` guess ends up inside the reef rock. `VG_SPAWN=reef_chromis,anthias VG_SPAWN_DIST=5`
drops fish beside the camera. `--catalog DIR --only creatures --match shark,jelly` frames the
swimmers; the plants catalogue frames corals badly, so judge those in place.

## The camera

F takes the camera out; the crosshair becomes a small box at the centre of
the screen. The world keeps running. A click raises the viewfinder:
everything outside the frame greys and blurs, and a right click lowers it
again. Tab turns the frame between landscape (3:2), portrait (2:3) and
square, with the camera up or down. The wheel zooms (24 to 200 mm) and Shift
with the wheel opens or closes the aperture (f/1.8 to f/16). Focus is
automatic: it racks to whatever is under the centre box (the sky counts as
far away) and settles in a fraction of a second. Ctrl with the wheel, or
holding Q or E, focuses by hand, nearer or further, and the readout switches
from AF to MF; a middle click, or raising the viewfinder again, goes back to
autofocus. The frame shows the focus distance and the distance to whatever is
under the centre box, which turns green when that is sharp. Blur is the thin-lens circle of confusion on a
24 mm tall sensor, exaggerated four times so depth of field shows at game
distances; the post shader draws it and the photo checks use the same
numbers. A click takes the photo; a right click or Esc lowers the viewfinder.

A roll holds 12 photos. Every three finds (gems, shards, any collectible)
earn a spare roll, and R loads one once the roll in the camera is finished.
A new game starts with a full roll and one spare. Finds lie about only in an explore game on a world
that allows the camera; a race or a match has none.

Each photo is measured when the shutter fires (`camera/scene.rs`): every
creature and tree near the frame, where it sits in the frame, how tall it is
there, its distance, the angle up or down to it, whether ground, rock or
leaves hide it, whether it is sharp, what is behind it, and what the animal
was doing (eating, drinking, resting, moving, standing, flying, perched),
plus whether any water shows. The logbook holds five tasks, each a subject
(usually one animal, sometimes a tree, now and then just water) and up to
two more needs: the frame's shape, the time of day, the angle, what the
animal is doing, where it sits (on a thirds point, centred, filling the
frame, small in a wide view), sky behind it, a soft background, or how many
show. The tasks come from a seeded generator over the creatures this world's
biomes hold and the trees near the spawn, so the queue is the same for
everyone; a done task is replaced by the next. A photo that does a task goes
into the scrapbook with a ribbon, the task and its reward. Any other photo
says what the nearest task lacked, and Enter keeps it as a snapshot; Esc or
the next photo lets it go.

The scrapbook keeps its images in `saves/<world>/scrapbook/` and its list in
`saves/<world>/scrapbook.json`; film, tasks and rewards are in
`progress.json`. Rewards add up but don't unlock anything.

### In the towns

Inns, smithies, churches and bell towers stand open and can be walked into,
at any hour. On foot with the camera lowered, a line under the crosshair says
what E does where you stand:

- At a notice board, one to a town, it opens the logbook of photo tasks.
- At an inn, it trades a find for word of the nearest one not yet found. Its
  name, distance and direction then stay under the FINDS count until you
  have it.
- At the shop nearest the notice board, it trades two finds for a roll of
  film.
- At the foot of a church's bell tower, or up beside the bell, it rings it.

TOWNSPEOPLE in SETTINGS puts people in the streets and has the church bell strike
the hours; it is off by default. Dogs, cats, hens and chimney smoke are there
either way.

How the towns are grown is in docs/TOWNS.md.

## Screenshot mode

F2 pauses the game (creatures, the rider and the clock all stop) and frees a
camera from wherever the view was, with the rider model drawn even if you were
in first person. Everything paused is drawn at the blend between steps it
paused at (`Game::still_alpha`), so nothing caught mid-stride shakes. WASD,
Space and Ctrl move it (Shift faster, slower when
zoomed in), the mouse looks, the wheel zooms (shown as a full-frame focal
length, 17 mm at the normal view, up to about 115 mm), and Q and E tilt the
horizon in 5 degree steps. N, T and G still change the time of day, the style
and the shadows, so a screenshot can wait for the light. The camera stays
within 120 m of the player, because the world only streams in around them,
and it won't go into rock. A thirds grid and the keys show on screen but not
in the image.

Enter or a click saves the view as a PNG at the window's size in
`screenshots/` (next to `saves/`), named `<world>-0001.png` and up. F12 does
the same from normal play, without the HUD. `src/screenshot.rs` renders the
frame a second time into an offscreen texture with an empty HUD, reads it
back and writes the PNG on a background thread; the HUD shows the file name.

## Styles

There are two looks, switched with T or `--style saturated|classic`. Saturated
is the default on load; classic is the fallback.

- Classic: softly detailed textures with smooth filtering, slightly redder soils
  and wood and warm greys, in clear daylight (`render/texsets.rs`).
- Saturated (`--style calm` also opens it): near-flat textures, broad colour
  fields across the land (grass drifts
  between green and gold over tens of metres), a golden sun under a clear
  blue sky, deep slightly teal shadows with softer edges, thin warm haze that
  thickens near the sea, calmer water and a teal-and-gold split-tone grade.
  Steps of one or two voxels cast no shadow, so slopes read as smooth ground;
  trees, cliffs and creatures still do. It is aimed at a painted, poster-like
  landscape: a warm fog ramp by distance, haze warmer toward the sun, shadows
  tinted by the fog and a pushed golden hour (`VOXEL_GRADE=legacy` shows it
  without them).

Both read their colours from `library/looks/<style>.json`, and the LOOK page
below changes them while the game runs.

Both use the same geometry; switching re-uploads the block textures (18 small
layers) and changes the lighting constants and shader branches. Neither costs
measurably more than the other. [docs/ART_VISION.md](docs/ART_VISION.md)
describes the look the art should serve.

## The EDIT page

F8 stands one creature, plant or material in a studio in front of you -- a grey grid
platform, or the world's own ground with one key -- and puts its library entry
down the right of the screen. Stepping a field rebuilds what is standing
there: a colour repaints the model under the cursor, a speed or a wary
distance changes how it behaves on the spot, a plant's crown regrows.
REGENERATE rolls another individual, and AGE shows it as a juvenile, an adult,
an aged animal or its bones. A material stands on the platform as a block, and
its pattern, scale, contrast and colours are rebuilt into the world's textures
as you step them. Rows whose value is a name -- the entry itself, a movement
verb, a growth form, a texture pattern -- drop the whole list open on a click.

WRITE THE FILE puts the entry back in `library/<kind>/<name>.json`, changing
only the values that were edited and leaving the rest of the file's own layout
alone.

Headless, `--edit NAME` opens the page for a screenshot, `--edit NAME:3` on a
group of fields and `--edit NAME:3:world` with the platform off.
[docs/EDITOR.md](docs/EDITOR.md) covers the lot, including what it cannot
edit.

## The LOOK page

F7, or LOOK AND COLOUR in the pause menu, opens the look of the style you are
in. The page sits down the left so the world stays visible on the right, and
every change shows on the next frame. Up and down move, left and right change
a number, Enter opens a colour, Esc goes back. The mouse works too: a click
nudges a number up, a right click down.

Three of the pages are gradient strips, the 1D colour ramps the saturated
look is built on. Each is a list of stops; left and right move a stop along its
strip, Enter opens a picker (drag in the square for saturation and brightness,
on the bar for hue), and ADD A STOP puts one in the widest gap.

- **LIGHT** is the sky, the ground bounce, the ambient fill and the sun: the
  five colours the look file holds, plus sun gain, fog
  distance, the haze warmth toward the sun, the glow round it, and how much
  of the time of day's own warm and cool shift is used.
- **DISTANCE RAMP** is the strip by distance. It colours the haze, and can
  also colour the low sky and the shadowed light. Its stops read in metres,
  worked out from RAMP REACH and RAMP CURVE together. Three knobs decide
  whether ridges read as flat cards:
  - RAMP CURVE 1 is the eased shape the look was tuned on: the strip is spent
    on the first few hundred metres and everything past that crowds into its
    far end, so distant ridges all come out much the same colour. At 0 it is
    straight, so a stop sits at the distance it says and ridges a few hundred
    metres apart land on different parts of the strip. Raise RAMP REACH to
    suit the view (1000 to 1500 m for an open landscape).
  - HELD TO SKY VALUE decides how much of each stop's own brightness
    survives: at 1 only its hue is used and it follows the horizon, which is
    how the look was tuned; drop it toward 0 and the strip sets the value
    too, which is what separates one band from the next.
  - DISTANCE SLABS cuts the view into that many slabs of distance, each
    taking one colour and one thickness of haze across the whole of it. This
    is the step that actually makes cards: a stepped ramp colour under a
    smoothly thickening haze still blends away, because it is the *amount* of
    haze that has to step as well. Five or six slabs over a 1200 m reach is a
    good place to start. Off by default.

  Rows of flat colour are mostly a matter of what is in front of
  the camera: ridgeline behind ridgeline with sky between them. A forest or a
  plateau seen from above has nothing to band, whatever these knobs are set
  to.
- **TINT** is the strip by luminance, multiplied in, so each pixel keeps its
  own hue. This is the teal-shadow gold-highlight split tone, as stops.
- **GRADIENT MAP** is the same idea pushed all the way: the strip's hue
  replaces the image's at each pixel's own brightness. At 0 it does nothing;
  raise it and the picture flattens onto the strip's colours, which is the
  poster-flat grade. Only the stops' hue matters here, so they can
  be bold.
- **GRADE** is exposure, saturation, contrast and the vignette.

Out over the world, beside the list, a small box follows the cursor with the
range to whatever it is over and the colour the ramp gives there: point at a
ridge, read the metres, drag a stop to them. Opening a ramp stop adds a
distance bar to the picker with that range ticked on it.

[docs/LOOK.md](docs/LOOK.md) goes through every value on every page, including
what the distance ramp and the gradient map each do and why they are not the
same thing.

EXPORT TO THE LOOK FILE writes everything on these pages back to
`library/looks/<style>.json`, keeping its notes, so a session of tweaking
becomes the new default. READ THE LOOK FILE AGAIN throws the edits away.
Loading a world also reads the file again, so export before switching worlds.

### A world's own grading

A style is a way of drawing every world; a world may still want a colour of
its own, the way one film is graded against another. `worlds/<name>/look.json`
holds that: a patch over whichever style the world is seen in, with every
field optional, so a world can take the distance ramp and the haze and leave
the rest of the style alone.

```json
{
  "notes": "Dust and red rock: bleached gold near, salmon through the middle
            distance, the far cliffs going dusty violet.",
  "ramp": [{ "at": 0.0, "color": [1.0, 0.86, 0.58] },
           { "at": 1.0, "color": [0.62, 0.56, 0.86] }],
  "knobs": { "ramp_reach": 900.0, "haze_height": 220.0, "saturation": 1.06 }
}
```

The fields are the look file's own: `zenith`, `horizon`, `ground`, `ambient`,
`sun_tint`, `sun_gain`, `fog_distance`, the three strips `ramp`, `tint` and
`map`, and `knobs`, which names any grade knob by the name it has in
`world/grade.rs` (`ramp_reach`, `ramp_curve`, `ramp_bands`, `ramp_value`,
`haze_ramp`, `haze_density`, `haze_height`, `sky_ramp`, `sky_reach`,
`shade_ramp`, `sun_side`, `sun_glow`, `crown_shade`, `exposure`, `tone`,
`map_amount`, `saturation`, `contrast`, `vignette`, `time_tint`). A strip
given at all replaces the style's, since a ramp is a designed sequence rather
than something to average. `styles` holds a second patch for one style by
name, applied over the shared one, for a world that wants to be graded one
way in SATURATED and another in CLASSIC. A knob nothing is called, or a style
that is not a style, is reported by `--validate`.

On the LOOK page, EXPORT TO THIS WORLD writes what differs from the style
file into that world's `look.json`, and EXPORT TO THIS WORLD, THIS STYLE puts
it under the style's name alone. Grading a world back to the plain style
takes the file away again. EXPORT TO THE LOOK FILE then leaves whatever the
world owns as the file has it (on screen those values belong to the world,
not the style) and says how many it left.
`VOXEL_GRADE=legacy` turns the ramp studies off for a comparison.

## Time of day and light

The sun moves. A whole day takes 23 real minutes (`DAY_MINUTES`), but the clock's speed
depends on the sun's elevation (`RATES` in `world/clock.rs`, blended over a
degree or two at each band's edge) so each kind of light gets a set share:
night (sun below -12 degrees) 15%, deep twilight 7%, blue hour 3%, sunrise
and sunset 6.7%, golden hour 15.1%, warm early and late light 16.3%, the
tuned afternoon look 17% and midday 19.9%. The night runs at about 3.0 game
hours per minute, sunset and golden hour at about 0.38. A new game starts at 15:00, the afternoon light both
styles were tuned in. N steps through dawn, morning, midday, afternoon, golden
hour, sunset, dusk, twilight and night; `--hour H` sets the time and stops the clock, for
screenshots (it holds the weather too, which runs on the same clock). The sun rises in the east, crosses the south at
noon and sets in the west.

How high it climbs depends on the world and the season (`SunPath` in
`render/daylight.rs`). Each world has a latitude (world.json `sun`, 42 if left
out) and the season sets the sun's declination: +14 in summer, +4 in spring,
-4 in autumn, -14 in winter, sliding with the rest of the season's numbers
through a turn. At the default latitude the summer sun is 62 degrees up at
noon, the height the styles were tuned under, and the winter sun 34. The
shares above belong to a reference day (the equinox at latitude 28, sunrise
at 6, sunset at 18), and the clock maps every world's day onto it
(`SunPath::solar`/`unsolar`): a short winter day runs its hours faster and
its long night slower, so sunrise, day, sunset and night take the same real
minutes in every season and world. The N presets, the launch screen's hours
and first and last light (`clock::dawn`, `clock::dusk`) follow the same map.
A world can also lift the sun the land is lit from (`lift_deg`, 3.44 by
default) and soften its shadows (`shadow_soft`): Kaldvik's sun stands 12
degrees up at noon, but it lights the snow and throws shadows as if it were
20, and its sky, disk and colours stay those of the true low sun.

The northern lights (`world/aurora.rs`, `aurora` in `scene.wgsl`) show in a
world with world.json `aurora` above 0. Curtains are vertical sheets folded
by slow noise, solved exactly where each sky ray meets them (no marching):
green low with a sharp lower edge and a violet hem, red and magenta at the
top, fine rays shimmering along them. Each night draws its own strength, a
fifth of nights quiet and a few strong enough to arc overhead, building to a
substorm around midnight. They tint the sky's fill a faint green and show in
the water. `VG_AURORA=0..1` holds tonight's share for screenshots.

`crates/lur_voxel_render/src/render/daylight.rs` moves the light away from the style's own look by
sun elevation: blue-hour skies and a dim cool fill with the sun down, a deep
orange sun and a warm band on the horizon at sunset, and a whiter sun, deeper
blue and more fill at midday. Golden hour has a saturated gold sun, warm haze
toward the sun, warm fill in the shade, sun rays that stay on while the sun is
low, and a warmer grade. Once the sun is three degrees down the moon takes
over as the key light. It moves along the sun's path at a steady 1 game hour
per real minute whatever the clock is doing, on the sun's path with the
declination turned over (so a low winter sun means a high moon), centred on
the south halfway through the night, so it is high in the east-south-east at dusk
and fades out high in the west-south-west as the sun comes back: a cool white light that casts shadows,
a small disk, stars, and a grade that drains colour toward blue-violet. In
the night proper (sun 18 degrees down) the sky, fill and grade turn a paler
blue, about a quarter darker than the deepest twilight, the moonlight dims by
half since the moon stands high, and there is more mist. Leaves (foliage voxels, leaf billboards and big plants'
cards) take only part of the shadow on them while the sun is low, falling to
half by the time it is about 3 degrees up (`leaf_shadow` in `common.wgsl`), so
a wood at golden hour keeps its lit canopy instead of going flat and dark. The
sun's afterglow stays on the horizon on the sunset
side. Shadows are cast from at least 3.5 degrees up, so they never smear
across the land at sunset.

Aerial haze thickens with distance and picks up the sun's glow when you look
toward it, and the far distance (90 to 380 m) is lightly blurred in
`post.wgsl`. Biomes can have mist: `"mist": 0..1` in a biome's JSON (coasts,
floodplains, lake shores, conifer slopes, canyon floors). The generator turns
biome mist into a map over the world (`Generator::mist_grid`), which spills a
misty coast's fog out over the sea; the shader integrates a bank about 7 m
deep over the smoothed ground along each ray. Mist is thicker at dawn than at
dusk, and at both a thin mist lies everywhere.

Rivers and lakes are water surfaces at their own levels, one quad per metre
cell (`world/rivers.rs`, `vs_river` in scene.wgsl, the same `fs_water` as the
sea). A river stands in pools joined by short rapids; ripples and patches of
foam drift downstream with its current, and it is clear enough to see trout
and the gravel two metres down. You float with your eyes just above the
surface (Ctrl dives) and the current carries you, about a metre a second on
the rapids; wading slows you. Deer, elk, bears, boar and horses swim across
(behaviour `swims`), backs at the waterline, carried downstream; other
walkers keep out of water deeper than about 0.3 m, waders out of more than
0.6 m. Ducks and geese drift with the current and paddle back. A lake is the
same water with no current.

Where a river's water drops 2.5 m or more over a cliff it is a waterfall
(`world/falls.rs`, found in `settle_water`): a sheet of falling water that
leaves the lip at the current's speed and keeps a hand's breadth off the rock,
streaked white by noise carried down at the water's own speed. Where it lands
the pool is churned white and pushes outward, a few dozen mist puffs roll out
and droplets are thrown up (`vs_spray`, no simulation: each piece is placed
from the time, out of one `Spray` record per fall that the pool's churn reads
too), and the mist map thickens round it. `--validate` lists every
fall. Hemlow's Lantern Spout is one.

Water always stands in something. Cells whose levels are close (0.6 m, or
1.5 m where both are in a channel, down rapids) are one surface and meet at
their mean at every corner they share, so the surface never cracks
(`rivers.rs`). Further apart they are separate water: once the land is
settled, `hold_water` (river.rs) raises the ground beside any water that
would otherwise show an open side into a rim just over it, so each pool down
a cascade sits in a rock basin, and the ground past a lip either side of the
sheet becomes the lip's ledge. A stretch of 30 m or less between two falls is
one level pool, at the next lip's level. Where water still steps down with
nothing to hold it (a channel against a building's ground), a short face of
pouring water is drawn over the edge, with the falls' sheets (`step_face`,
`fs_fall`). Kitehold's run of five falls at x 1115-1143, z 415 is a good
test.

A steep bank cut by a river or lake shows the world's rock bands unless the
world sets `bank_turf` (0 to 1): then, within about 8 m of the water and up
to about 7 m above it, the face is the biome's ground over a metre of its
earth, with bare earth in scars where it is under 1 (`bank_map` and
`bank_material` in gen/column.rs). Hemlow and Kitehold use 0.9; Redrock and
Windbarrow keep their strata. `LUR_BANK_TURF=0.9` tries it on any world.
`bank_dress` plants the face (reeds, sedge, fern, osier, willow) and lays loose
stone at the foot (`flora::dress_banks`).

Water glitters: small points of sun on the ripples, each lasting a fraction of
a second, make a glitter path toward a low sun (only on real water, not the
film over low shore land). Any material whose name contains GLASS has each
texel tilted its own way, so single texels flash as you move. Sun rays come
and go over a minute or two when the sun is on screen: `post.wgsl` marches
from each pixel toward the sun and gathers the bright sky near it, which
branches break into rays. Dust motes drift in a box round the camera and show
only where they are in sun with shade on three sides, which is inside a shaft
of light under a canopy.

There are three shadow cascades round the camera, 16, 50 and 160 m. Their
texel grids are pinned to the camera as the sun turns, so shadows slide
rather than flicker. Cascade 0 is drawn every frame. Cascades 1 and 2 have
three layers each: a slice of their chunks is drawn into one every frame (4
and 12 frames to a map) while the shader blends between the other two, so
their shadows move smoothly and no frame redraws a whole cascade.

A map is shown for three slice cycles after it is drawn, and it has to be
redrawn whole once the camera strays further from its centre than the margin
its radius allows (6 and 20 m). So the outer cascades are centred not on the
camera but on where it will be in the middle of that life -- one and a half
cycles ahead at its present speed -- which halves how far it strays and
doubles the speed a flight can hold before a whole redraw. Over the 30 s
`--bench` flight there are 54 and 7 whole redraws, against 181 and 59 with
the maps centred on the camera. Standing still the lead is nothing, so
shadows near a walking player are centred on it, and the lead is capped at the margin, so a map never stops
reaching back to its own split. Headless `--stats` counts whole redraws as
`cascade_redraws`, one number per outer cascade.

The maps hold only the faces turned away from the sun (entities included: their
shadow pass culls front faces), so a sunlit face is compared against the far side
of its own solid and needs almost no depth bias. `cascade_shadow` in scene.wgsl
gives each surface its own:

- Tight, a texel and a half plus a normal offset that grows as the sun grazes:
  voxel faces turned to the sun and entities. Contact shadows stay shut: the top
  of a post under a canopy, the foot of a wall under its eaves, an animal's head
  on its neck.
- One voxel (0.24 m along the light): rounded trees and faceted rock, which cast
  from shapes that lean off the faces drawn, tubes, faces turned away that a
  smoothed normal still lights, and sloped quads where the sun grazes them (it
  striped a dome along its shadow line).
- The old bias, 0.24 m and 0.54 m in the saturated style: leaves, which cast
  from 0.5 m leaf cells and streak at less, and everything not drawn as terrain
  or entities.

The old bias everywhere left a lit band that deep under every overhang. One
thing it did on purpose is gone: in the saturated style one-voxel ledges on a
steep wall that slopes don't smooth now shade the face below them. The shadow
pass's own raster bias (`sbias`) stays: without it shadow edges move a few
pixels and leaf crowns speckle. `VOXEL_SHADOW_BIAS=legacy` puts the old bias
and two-sided entity casting back, for comparisons.

### Light past the cascades

The cascades stop at 160 m. With nothing past that, a far hillside would show
the same value on the side facing the sun and the side away from it and the
whole distance would read as flat paper. Three things fill that in. None of them costs any geometry, and none follows the SHADOWS setting:
turning the maps off costs you contact shadows, not the light in the
distance.

**Cloud shadows.** The sky's clouds are a field on a plane 900 m up,
anchored in the world rather than to the camera, so they have parallax and
keep their places as you fly. `cloud_shadow` reads the same field where the
sun's ray crosses that plane, so the shadow crossing a hillside belongs to a
cloud you can look up and see. The one deliberate difference is
`CLOUD_SHADOW_FREQ`: at the sky deck's own scale a cloud is half a kilometre
across, so a world a kilometre and a half wide lies under one of them and the
shadow reads as a flat dimming. The shadow field runs finer, as a lower broken
deck would, and breaks the land into patches you can watch travel.

**The land's own skyline.** `crates/lur_voxel_render/src/render/horizon.rs` bakes, for every cell of a
256-square grid over the world, the elevation of the skyline in each of 16
compass directions. A point is in shadow when the sun stands lower than the
skyline in the sun's own direction: one texture read, at any distance, at any
hour, out to the world's edge, and cheaper per frame than a fourth cascade
would be. It fades in as the cascades fade out, so the two never disagree, and
it fades out above the ground, since a glider well clear of the hills is in
the open whatever the valley below is doing. The bake takes about 70 ms when a
world loads.

**Sky occlusion.** The same scan gives how much sky each cell can see, which
is the large-scale ambient occlusion the per-voxel one cannot reach: hollows
and valley floors sit in less light than the ridges above them. Unlike the
shadow it holds at every distance, because a valley floor is darker whether
you stand in it or look across at it.

`VOXEL_CLOUD_SHADOW=0`, `VOXEL_HORIZON=0` and `VOXEL_SKY_OCCLUSION=0` turn
them off one at a time for comparisons.

## Tides

A world with `"tide": {"range": 2.5}` in world.json has a sea that goes out
and comes back on the game clock (`crates/lur_world/src/world/tide.rs`). `sea_level_m` is
high water: the beaches, shore plants, jetties and buildings were all placed
against it, so the tide only goes out from there and never floods dry land.
Low water is `range` metres below. One tide, high water to high water, takes
`period_h` game hours (default 18, three quarters of a day), so the sea is out
at its lowest nine hours after each high. The first high water is at `high`
on the first day (default 6). The tide runs on the day count and the hour
together, so each day's tides come six hours later than the last's, and a
given `--hour` on the first day always shows the same tide (06:00 high, 15:00
low, 24:00 high again). Leaving the block out is a still sea, which is right for a lake, an arena or
a sheltered sea.

Only the open sea moves: every cell below sea level joined to the edge of the
map through cells below it (`tide::ocean_cells`). A hollow below sea level the
sea cannot reach keeps its water at high water, drawn by a second plane over
the cells the heightmap's g channel marks (`Fields::basin_grid`, `vs_water`).
A world whose sea reaches no edge gets no tide, and `--validate` says so.

Rivers that run to the sea fall with it near their mouths. Each river cell
has an `ebb` (`Wet::ebb`): 0 for lakes, rivers that end in a lake and water
above a waterfall; for the rest, the channel's depth less 10 cm, so a river
thins over its bed at low water rather than running dry. Water at the sea's
own level falls the whole way; the fall shrinks linearly to nothing a full
range above the sea, so the river never runs uphill (`Tide::river_fall`,
`river_fall` in common.wgsl). With a tide, every river that reaches the
sea runs on to low water: its line is carried past its end, leaning downhill
across the flats (`extend_to_low` in river.rs), its channel cut a little into
them, and the water there stands at the sea's level and drains to 10 cm over
the bed as the tide goes out, so the river follows the sea down instead of
stopping at the old mouth. Those cells draw nothing while the sea covers
them (`vs_river`). Without a tide nothing past the mouth changes, and flora
ignores water at the sea's level, so worlds without one build exactly as
before. Gameplay reads the same numbers through
`Fields::wet_now` and `Fields::sea_now`; `wet` is still the high-water
level, which is what the generator builds against. Falls into the sea
reach down to it, and ground the tide has uncovered stays dark and wet up to
the high-water line (`tide_wet`). No land plant grows below high water
(`drowned` in foliage.wgsl), and seagrass the tide leaves out lies flat on
the sand, and where the water is shallower than a blade is long the rest of
it floats along under the surface. Kelp is loose strands drawn in the shader,
shaped to the sea as it stands now, so a falling tide lays more of each
strand along the surface instead of lifting it into the air (docs/UNDERWATER.md
"Kelp"). Seabirds afloat on the sea ride its level now (`Terrain::sea_at`).

The sea plane moves in 6.25 cm steps, midway between the steps the smoothed
ground is built in, so it never lies flush with a flat beach and flickers.

## Surf

A world with `"surf": {"height": 1.2}` in world.json has waves breaking on
its shores (`crates/lur_world/src/world/surf.rs`). `height` is the breaker height on a fair
day in metres; the wind scales it, and some waves come bigger than others in
sets. `length_m` (16) is the distance between crests and `period_s` (7) the
seconds between waves. Leaving it out is a sea that only laps, which suits a
lagoon world, a fjord or a bayou. Ribshore has 1.2, Glassfall 0.9, Hemlow
0.7, Jadewater 0.35 and Kaldvik 0.25.

It is drawn in the shaders, nothing moves on the CPU. At load,
`surf::shore_grid` bakes two fields into the heightmap's b and a channels:
how far each point lies seaward of the high-water coast, smoothed over about
10 m so crests bend round the coast rather than copying every notch, and how
open the sea is there, from a wide blur of the same distance, so a lagoon or
a cove behind a spit stays calm. Crests are lines of equal seaward distance
moving in toward the shore (`surf_at` in scene.wgsl). Out at sea they show
only as bands of slope in the water's normal, which steepen as the water
shoals; where the water is about as shallow as the wave is high they break
(`fs_water`): solid white on the face and crest, lace behind it, a little
churn over the inner zone. On the beach, `swash` runs a sheet of water up
the sand after each wave and slides it back, with froth along its front, and
the sand it reaches stays dark. It follows the tide, since all of it is
measured from the sea's level now. The crests' wobble is baked into the
grid too, so the CPU knows the waves exactly: the surf sound's middle train
keeps time with the wave breaking nearest the ear (`Shore::breaker`,
`Surf::run` in sound/voice.rs), its foam coming up as that wave's face goes
white, louder for a set's big ones.

### Swell

The open sea's surface itself rises and falls: three long waves (40 m by
default, `swell_length_m`, with two shorter ones at angles) rolling in from
the side the open coast faces (`swell_heading`, the average seaward slope of
the shore grid). `swell` in the surf block is crest to trough on a fair day,
half the breaker height if left out, 0 for a flat sea; the wind scales it.
It dies away in water under four metres deep, where the surf takes over, and
in sheltered water. With a swell the sea is drawn as a 192 x 192 mesh round
the camera, a metre apart beside it and coarser toward the horizon
(`vs_water`, `SEA_GRID`); a wave shorter than four mesh steps is left out of
the mesh rather than aliased, and the lighting carries every wave at every
distance. `swell` in scene.wgsl and `surf::swell` in Rust are the same
function, fed the same clock and wind (`Game::follow_swell`), so the player
swimming, the kayak, bots, seabirds, fish and whales ride the waves on
screen (`Fields::sea_at`, `game::water_over`, `Terrain::sea_at`). The kayak
also pitches and rolls with the water's slope under it (`Ride::water_slope`).
The high-water plane over a sealed hollow writes its depth, so the
reflections in post.wgsl take it as a pool at its own surface. On an RTX 3060 at 1600 x 900 the
water pass costs 0.31 ms with a still sea, 0.38 with surf and 0.58 with surf
and swell.

## Weather

One kind of day at a time, for the whole world (`crates/lur_world/src/world/weather.rs`). Eight
kinds: **sun**, **heat**, **clouds**, **rain**, **snow**, **fog**, the dry
**storm** and the **thunder**storm, the last two only in a world that names
them in its climate. Sun is
the fair afternoon everything else in the engine was tuned under, so its row
of numbers is all ones and zeroes and a sunny world draws exactly as the
styles were tuned; the others are stated as how far they lean away from it.

A kind is nothing but a row of numbers (`Sky`): how much cover to add to the
cloud deck, how flat the light is, multipliers on the haze and the wind, mist
lying everywhere, how much rain or snow is falling, how hot it is, and shifts
to the grade's warmth, saturation and exposure. Two kinds crossfade into one
row over about half a game hour, so every value is continuous and nothing
snaps. What falls is the weather; what it leaves behind -- wet ground,
puddles, frost, fog in the valleys -- is the next section's.

**What each one looks like.** Heat scours the sky clear, thickens the air
pale, pushes the colour and stops the wind dead. Clouds spread the deck to
about half cover and flatten the light. Rain closes the sky, darkens and
greys the frame, doubles the haze and blows hard. Snow is nearly as closed in
but bright rather than dark, and still enough for the flakes to fall almost
straight. Fog leaves the sky mostly alone and does its work with the haze and
the mist, which is the morning it stands for.

**Overcast** is the part that does most of the look. The key light dims by up
to 55% and its colour is drawn toward the flat grey-white of light that has
been through a cloud; the sky fill comes up to take its place, because a cloud
deck is a bright thing however dark the ground under it reads; the horizon and
the zenith come together toward one pale tone; and the warm pool of scattered
light round the sun goes out. All of it runs over whatever the hour already
decided (`weather` in `render/daylight.rs`, after `apply`), so a wet dusk is
still a dusk.

**The cloud deck** is one field (`cloud_cover` in `scene.wgsl`). The weather moves both of its thresholds down that one field
rather than adding a second deck, so the shapes you could see at noon are
still the ones overhead when it closes in; negative cover (the heat) scours
them away. A thicker deck throws a deeper shadow on the land.

**The wind** is one direction for the whole world (`world::WIND`), and its
strength is a multiplier the weather sets: 0 in the heat, 1 on a fair day,
about 1.5 in a squall. It scales the gusts and the steady lean together
(`wind_scale` in `foliage.wgsl`), so a still day is still and a gusty one
bends everything further rather than merely faster. The glider's ridge lift
does not follow it.

**Rain and snow** are drawn in the post pass (`precipitation` in
`post.wgsl`), in front of everything: four layers of falling marks, each
standing for a slab of air at its own distance, so the near ones are long,
fast and sparse and the far ones a fine drift. Rain leans downwind as a thin
pale line lit by the horizon colour; snow wanders down as a soft white dot.
The field is offset by where the camera is looking, so turning sweeps the fall
past rather than carrying it along with you, and it is held off anything
within about two metres, since streaks over your own hands give the whole
thing away. It is weather you look through rather than geometry: one pass over
the pixels, and it reaches as far as the view does.

**Rainbows** (`rainbow` in `common.wgsl`) hang in the rain while a shower
is coming or going: rain partway, so the sun still reaches it, and the sun up
but under 40 degrees, so the bow stands over the land. The primary bow sits
40.5 to 42.5 degrees from the point opposite the sun, red outside, with a
fainter secondary at 50 to 53.5 (red inside) and the sky a little lighter
under the arch. It is drawn over the sky and the clouds, and over land in
front of the camera by how much rain lies between (`apply_fog_m`), so its
feet stand in front of a near ridge. Nothing in a steady downpour, on a dry
day or at night. A headless shot holds the sky partway through a change with
`--weather rain:0.3` (that far from sun to rain).

**Animals.** Each species has a taste for the weather (`Taste` in
`weather.rs`): the share of it still abroad in a downpour, in falling snow, in
the full heat, and in a gale. Each follows from the way it moves unless the
library entry says otherwise -- birds and insects keep out of rain and wind
(insects almost entirely), walkers and snakes mind it less, fish and whales
not at all, and mammals shelter from the heat while a reptile is out in it.
The spawner multiplies that by what the clock already allowed, so a swift in
the rain at midnight is as scarce as both make it; what sleeps where it stands
thins no further than the share the hour leaves lying about. And weather beds
an animal down the way the wrong hour does, so a downpour puts grazers under
the trees in the middle of the afternoon. A library creature sets any of
`rain`, `snow`, `heat` and `wind`, 0 (gone) to 1 (doesn't notice it).

**What each world gets.** Every world states its climate, read off its own
story rather than its name:

| World | Its sky | Never |
|---|---|---|
| Glassfall | cool oceanic: cloud and rain most days, sea mist, a little snow | -- |
| Hemlow | an English valley: long fair evenings, showers that pass, river mist, a little snow in winter | -- |
| Jadewater | tropical karst: hot, wet, often shut in; rain as often as sun | snow |
| Lowmouth | the Gulf coast: heat, afternoon downpours, river fog | snow |
| Redrock | high desert going dry: glare, the short hard rain that cut the cliffs, snow on the rim in winter | -- |
| Thornpan | the flood comes in the dry season, so sun and heat with a little mist | snow, rain in quantity |
| Windbarrow | open downs with cloud driving over, rain in it, fog and winter snow | heat |
| Ribshore | the Oregon coast in the wet half of the year: sea fog, low cloud and rain most days, few clear ones | heat, snow |
| Slagdeck | a cold coast, open to the weather: grey, and wet some of the time | heat, snow, fog |
| Saltmirror | a desert pan: sun and heat, now and then a shower that floods the pan, dry storms | snow |
| Duelbox | one kind of day for ever | everything else |

Two of those are rules about play rather than about the place. Windbarrow
leaves heat out because heat is a windless day and the wind there never stops.
Slagdeck leaves fog out because a deathmatch should not be decided by how far
you can see, and Duelbox has one kind of day so a gun measured today is
measured under the same sky tomorrow. Every world opens on the sky its look
was graded under and drifts from there.

**Where it comes from.** Each spell runs for a few game hours -- fair weather
sits for 4 to 9, rain passes in 1 to 3.5 -- and then the next kind is drawn
from a table of what may follow what, weighted by how common each is in that
world. Rain never breaks straight into sun and sun never opens into rain:
both go by way of cloud, which is the hinge of the table. A world sets its own
climate with `"weather"` in `world.json`, a map of kind name to weight; a kind
left out of a block that has anything in it never happens there, so a desert
lists everything but snow. Where nothing a kind can turn into is allowed, the
weather stays as it is rather than leaving the climate, which is what holds
Duelbox's one sky. `"start_weather"` says what a new game opens on, and
without it the world opens on the commonest kind it has. `--validate` names
any kind a world asks for that nothing is called. The whole thing
runs on the game clock, so stopping the clock holds the sky as well as the
light.

**Dry storms** (`storm`) close the sky in dark and cool and bring the wind
up, but nothing falls: lightning comes out of the deck instead
(`crates/lur_world/src/world/lightning.rs`). A strike lands somewhere between a few hundred
metres and the horizon, every few seconds in the thick of it, and is one to
four return strokes over half a second. It touches no voxel. The channel is
drawn into the sky colour (`bolt_light` in `common.wgsl`), a jagged line from
the cloud base to the ground with one branch, so everything that mirrors the
sky shows it as well: a wet pan, a puddle, the sea. The flash lifts the sky
and its fill light a cold blue-white for as long as the stroke lasts, so the
whole land blinks with it. There is no thunder. A storm never turns to rain
and only follows sun, heat or cloud; a world with no climate of its own never
sees one.

**Thunderstorms** (`thunder`) are rain at its heaviest under a darker deck, a
gusting wind, and the same lightning. Each strike posts a `Thunder` sound from
where it came down; the sound code delays it by the distance and takes its top
off, so a close strike cracks and booms at once and a far one is a late, low
roll. One follows rain, cloud or heat and rains itself out; winter makes it
rare. Most wet and warm worlds name it (Lowmouth, Jadewater, Saurischia,
Gannet, the bayou and the delta courses among them), and Gannet Harbor's race
opens in one. `VG_BOLT=x,z[,flash]` holds a strike there for a headless shot.

**Looking at it.** **M** steps through the eight kinds and pins the weather
where it is put, the way N steps the hour; the stats panel (G) shows the clock
and the kind. `--weather KIND` holds one kind for a headless shot. The launch
screen has a WEATHER switch; off keeps fair weather for the whole run.

Weather reaches the player only through the animals: rain masks your
footsteps and the wind carries your scent (Stalking, below). There is no
slipping, no cold and no visibility rule in the shooter.

## What the weather leaves

The weather is what is falling now; `crates/lur_world/src/world/damp.rs` is what it has left
on the ground, so it runs on the history rather than the moment. Like lying
snow it is one state for the whole world, a few numbers stepped on the game
clock, and where on the land each shows is the shaders' business.

- **Wet.** Rain and melt water soak the ground; sun, wind and heat dry it,
  but only once the rain stops, so a shower leaves the land dark for a few
  hours after the sky clears. A clear, still night brings dew (damp, never
  soaked) and a foggy day keeps it damp. Wet ground goes darker and deeper
  in colour and takes a faint sheen of the sky; plants darken less and
  leaves take no sheen (`damp_ground` and `damp_light` in `scene.wgsl`, and
  the grass in `foliage.wgsl`). Rock faces and tree trunks wet nearly as
  much as the ground, in vertical streaks where the rain ran down, and the
  underside of an overhang stays drier. Creatures and other things out in
  the open darken too (`entity_colour`), less underneath, but not under the
  sea or under the land.
- **Puddles.** Once the ground is near soaked, standing water fills, and it
  drains within about two game hours of the rain stopping, a little sooner in
  sun and wind, while the ground stays dark for longer. They lie only on level
  bare ground -- paths, earth, rock, never grass or leaves -- and only on the
  land itself, so a roof or the top of a field wall, level in every step,
  stays wet but holds none. They are a little thicker in hollows, grow outward
  from a noise as they fill and shrink back as they drain, and have a soaked
  dark rim. A puddle is mostly the sky it
  reflects, clouds included, over the dark bed under it, and rain roughens
  it.
- **Frost.** It forms on a clear, still night in a cold season (every winter
  night can, spring and autumn half as hard, summer never, and a climate
  that never snows a quarter as much), whitening grass from the tips down
  and anything that faces up. It is two numbers, frost where the sun has
  been and frost where it has not, and each point picks between them by its
  own shadow, so after sunrise a white edge retreats behind every shadow:
  the sun takes it within the hour, shade keeps it for hours on a winter
  morning. Points of rime glitter in the sun close up.
- **Fog in the hollows.** A clear, calm night over ground with water in it
  thickens a mist that lies lowest in the valleys (it is added to the mist
  floor, which already pools below the smoothed ground); the sun burns it
  off within a couple of hours and any wind clears it.

None of it is saved: a world opens on ground that suits the sky it opens
under. `VG_DAMP=wet,pools,frost_shade,frost_sun,fog` (each 0 to 1, any left
off kept) sets it for a headless shot, for instance
`VG_DAMP=0,0,0.55,0 --hour 7.4 --season autumn` for a frosty morning.

### Window glass

A material with `"see_through": true` (`window_glass`) is meshed apart from
the rest of its chunk (`mesh_glass` in `mesh/mod.rs`): the chunk's faces
treat it as air, so the room behind a window is drawn and the sun shines in
through it, and its own faces go after the sprites in the chunk's quads.
They are drawn last of the land, far to near, blended over what is behind
(`fs_terrain_glass`: the pane's colour with the sky reflected in it, more
of the sky and less of the room edge on). Bodies, rays and digging still
treat it as solid. `window_dark` (salted, dusty glass) sets it false, and
the lamplit windows (`window_warm`, `lamplit_glass`) leave it off, so a
town still has some dark and lit panes.

### Sheet floods, reflections and the mirage

A ground material with `"floods": true` (a salt pan, a playa) does not
gather puddles. Its first standing water covers it from edge to edge, an inch
of clear water with the bed bright through it, and it stays a sheet until
the water is nearly gone, breaking into islands of crust only at the end
(`damp_ground` in `scene.wgsl`). Saltmirror's salt and brine mud flood.

Standing water reflects the world, not only the sky. The terrain writes
alpha over 1 where it holds a pool or a sheet, and the water pass adds its
coverage to the bed's alpha instead of blending it, so the post pass can
tell a mirror from everything else (opaque surfaces write exactly 1). For
each mirror pixel `mirror` in `post.wgsl` reflects the view about straight
up from the water's surface (the sea's level for open water, whose own depth
is not in the buffer) and marches it across the depth buffer in steps that
are even on the screen; what it first passes behind is what the water shows,
weighted by the Fresnel term. A ray that slips just behind an edge counts in
part and goes on, so reflections fade at their edges instead of switching on
and off. The blur gathers only what stands where the ray met something: the
sky past an edge is brighter than its reflection, and blurred in it drew a
white line round trees and masts. What is off the screen is not reflected,
and the sky the scene shader put there stays. `VOXEL_SSR=0` turns it off for
a comparison.

The sun's glints (`water_glints` in `scene.wgsl`) are cells on the water,
0.18 m across near the camera and doubling with distance; each pixel mixes
the two sizes nearest its own, and each glint fades in and out.

A world may set `mirage` in `world.json` (0 to 1, default 0). In the heat of
the day, with the sun well up and the ground dry, everything below the
horizon from about a hundred metres out shows what stands at four times the
angle above it, upside down: the far flat goes to sky-coloured water and
whatever stands on it floats over its own squeezed reflection. The air at
the horizon shimmers (`mirage` in `post.wgsl`, strength from
`Game::mirage`). Saltmirror sets 1.

The mirage is worked out from each pixel's ray in the world, so it lies
along the true horizon when the view banks. A pixel takes part only where
its ray reaches the bottom two and a half metres of air over the ground
under the camera, more than about a hundred metres out and at a grazing
angle (under about 1.7 degrees): anything nearer or taller hides it, and
from high up the band thins away past the world's edge. `VG_ROLL=degrees`
banks the camera for a headless shot.

## Seasons

The part of the year the whole world is in (`crates/lur_world/src/world/season.rs`), turning
over about once a day. Four seasons -- **spring**, **summer**, **autumn**
and **winter** -- of which a world has one or more: a world names the ones it
gets and the year goes round only those. Summer is what the looks were tuned
in, so its row of numbers is all ones and zeroes, and a world of nothing but
summer never turns at all.

Seasons and weather are the same shape and different in one way that decides
everything about how they are built. The weather is numbers read every frame,
so it can slide from one kind of day to another in half an hour. A season is
partly **voxels** -- a leaf is geometry, not a tint -- so it cannot slide. The
two halves are handled apart.

**What slides.** The palette (saturation, exposure, warmth), the colour of
every growing thing, which weather the world leans toward, and how much of
each species is abroad: all of these cross from the old season's row to the
new one's over the first half of the new season, which is a good ten minutes
of real time.

**What turns, tree by tree.** Leaf colour, bare branches and blossom are baked
into the mesh when a column is built. So each tree turns on its own: `Turn`
holds the season being left, the one arriving and how far through the change
the world is, and every tree compares its own seed against that. The change
is cut into four steps over the first half of the season, and each step has
the loaded columns built again, nearest first and swapped in place, the way
the slopes switch does. Autumn therefore walks through a wood over about
twenty-five minutes rather than crossing it in a line. A turn between two
seasons whose trees look the same -- and every turn in a one-season world --
costs no rebuilding at all.

**When a season turns.** It lasts a day on average and is not fixed: most
turns are pulled into the small hours, where the leaves can change without
being watched, and the rest are left to fall where they will, so a season can
end at any time of day. The pull picks the night before or the night after in
the proportion that leaves the average exactly one day. A world opening in
the afternoon is therefore about a quarter of the way through its season.

**Dry grass.** world.json `straw` (0 to 1, default 0) holds the grass that far
over to straw whatever the season, for a dry country; a season with more straw
of its own (autumn 0.45, winter 0.8) still takes it further. Megalith, a steppe
arena, sets 0.9: its turf is tan in summer.

**The leaves.** A plant with an `autumn` colour in its library entry is
deciduous: it wears that colour in autumn and stands bare in winter, keeping
its trunk and its limbs. Everything without one is evergreen and keeps its
leaf all year, which is how a world whose trees have no autumn colour can have
an autumn that only changes the light. Blossom comes from the library's
`flower_seasons`: a plant is grown in flower whatever the year
is doing and the blossom is taken off again out of its own season.

**The grass** goes over to straw with the year rather than changing shape: the
season carries a green multiply and a straw amount, and the shaders put them
on leaves and grass (`seasoned` and `strawed` in `common.wgsl`). A leaf takes
only the colour -- it turns or it falls, and both of those are voxels -- while
grass, meadow and the plant sprites go to hay in autumn and winter.

**Snow lies.** What makes snow fall is the weather; what makes it lie is the
season. It builds while snow falls and melts at a rate the season sets, so a
shower in autumn is gone by evening and the same shower in winter stays and
deepens. The world is built for one of three depths -- none, a covering, deep
-- with a little hysteresis, so a flurry either side of a line does not
rebuild the world twice. A covering lies in patches on anything not steep; a
deep fall lies on everything short of a rock face, over whatever that ground
is made of, but never on a street, a laid floor or a lake bed. The permanent
snow line does not move with the season. Winter sees to it that the snow starts
somewhere in its first day rather than leaving a whole winter to the dice --
unless the world's climate has no snow in it at all, which is what makes
Thornpan's winter the dry season it should be. Snow reaches the player only
through the animals, which hear a step on it less: it does not slow walking
and it is not deep enough to wade.

**Animals.** The year thins a species the way the hour does. Insects are
almost entirely gone in winter, half the birds with them (migration), and most
of the walkers are still out. A library creature states its own with
`winter`, 0 (sleeps or leaves) to 1 (out all year), and between winter and
summer the year walks from that to all of it, so one number covers hibernating
and migrating both.

**What each world gets.**

| World | Its year | Why |
|---|---|---|
| Glassfall | all four | a cool oceanic island: everything in its turn |
| Hemlow | all four | an English valley, and the one world with a proper autumn wood |
| Windbarrow | all four | open chalk downs under a northern sky |
| Redrock | all four | high desert: it freezes, and snow on red rock is worth seeing |
| Lowmouth | spring, summer, autumn | the Gulf coast has no winter to speak of |
| Jadewater | spring, summer | the tropics: a wet season and a warm one, and nothing bare |
| Thornpan | summer, winter | the delta's wet and dry; its winter is the dry season, so the trees go bare and no snow falls |
| Slagdeck | summer | a match is played under one sky |
| Duelbox | summer | a gun measured today is measured under the same sky tomorrow |

A world states its own with `"seasons"` in `world.json`, a list of names in
any order (the year always goes round spring, summer, autumn, winter, visiting
the ones it has), and `"start_season"` says which one a new game opens in.
Leaving both out gives summer alone. `--validate` names any season a world asks for that
nothing is called, and any start that is not one of its own.

**Looking at it.** **Y** steps to the next season this world has, arriving in
it at once rather than turning into it over half a season; the stats panel (G)
shows the day, the hour, the season and the weather. `--season NAME` opens a
headless shot in one. The launch screen offers SEASON (a world with more than
one) and TIME: picking either holds it there for the run. SEASON starts on
Cycle, which lets the year go round and lists the seasons it goes through;
TIME starts on Default, the world's own hour, written under it. The season and the day are kept in the
save, so coming back to a world is not always the season it opens in.

## Slopes

By default the ground is not a staircase of voxels: the mesher moves the
corners of grass, dirt, sand, gravel, snow and rock surfaces up or down to the
average height of the ground around them, so steps of up to two voxels a
column become even inclines with flat-shaded facets. Where two ground
materials meet (grass and sand, say), the border is drawn as a smooth, wavy
line rather than in voxel steps. Trees are rounded too: canopies become
faceted blobs and trunks octagons, flaring back to a square foot where they
meet the ground. Planks, brick and creatures keep their square edges, and so
do cliffs, whose risers are taller than the smoothing reaches. B or `--blocky`
switches all of it back to plain voxels; the change regenerates the loaded
world nearest first, swapping each column in place.

A world can bevel materials that are square everywhere else by naming them in
a `"round_edges"` list in its `world.json` (the library flag is
`bevel_steps`). The rule is for built things, not land: a corner where every
face meeting it runs flat for two voxels stays square, so box edges, wall
corners and the foot of a wall keep their lines, while a staggered edge of
one-voxel pieces (a stair, the stepped side of a blast hole, a stepped circle)
is bevelled like faceted rock. A corner never moves along an axis where the
shape runs straight on, so a stepped pillar rounds in plan and the floor round
its foot stays flat (`clean_axes` in `mesh.rs`). The arenas list their walls
and decks, but not pads, lamps, glass or liquids; it adds about 2% to
an arena's quads. Delete the line to turn it off for that world.

On gentle ground the corners come from the generator's true ground height,
not only the voxels: where the four columns round a corner are unedited and
within a voxel of each other, the corner sits at their mean true height
(`corner_raw` in `mesh.rs`; the generator hands each chunk's column heights
to the mesher, and `Store::ground` gives them to feet and wheels). A gentle
hill is then an even ramp instead of 0.25 m steps. The mesh keeps corners to
quarter voxels, so the drawn slope still has faint 6 cm terraces; physics
uses the exact heights. `--ride bike` prints a "ride jolt" figure (RMS change
in vertical speed per tick on the ground), and `VG_ROUND_GROUND=1` turns the
exact heights off for feet and wheels, for comparison.

Collision, digging and building still use the voxels. The eye and the
creatures are drawn on the sloped surface instead (`physics::drawn_ground_lift`),
so feet don't float or sink against it. A single dug voxel shows as a shallow
dip rather than a square hole.

Nearly every face leans a little, so face directions can't be dropped
outright when the camera is behind them. Each chunk keeps its leaning faces
sorted by how far they lean (under 15, 26, 40 and 55 degrees, then the rest),
and a class is skipped once the camera is far enough behind it for none of
them to face it; the shadow pass does the same against the sun. Rounded trees
still draw about a third more quads than square ones, and meshing a chunk with
slopes and rounding takes about 1.8 times as long as plain voxels
(`cargo test --release mesh_bench -- --ignored --nocapture`).

Sloped ground tops whose corners lie in one plane merge into one quad, as
flat faces do, when their shading is even and they carry no blended or
crisp border (`plane_merge_at` in `mesh.rs`). The merged quad draws the
same surface, and the shader grows it a few thousandths of a voxel along
its own slope to seal the seams where smaller quads meet its edge. It
drew 21-41% fewer quads on the bench routes and took 1.0-1.25 ms off the
GPU frame gliding (docs/PERFORMANCE.md). `VOXEL_PLANE_MERGE=0` turns it
off.

Leaves are drawn coarser than they are stored. Near the camera the mesher
groups leaf voxels into 0.5 m cells, takes a cell with at least five leaf
voxels of its eight as leaves, and rounds that grid into the crown's surface
(`leaf_blocks` in `mesh.rs`); in the next level out the cells are 1 m. Meshed
voxel by voxel, crowns are 85-90% of every quad drawn, and this draws about a
quarter as many for the same crown. Each leaf face is lit by the crown's smoothed shape, not its
own facet, so a crown shades as one soft volume; bark keeps its facets. The
leaf sprites around a crown make its outline, and sprites that would sit
inside the coarser surface are left out. Bark is meshed as if the leaves
weren't there, so a limb runs on inside its crown and no gap can open where
it goes in. Collision, digging and the sprites still use the 0.25 m voxels.
`VOXEL_LEAF_BLOCKS=0` meshes leaves voxel by voxel again, for comparisons.

Trees cast the shadows of their square voxels (leaf cells for leaves), not
their rounded shape: rounded shadows needed about 60% more shadow quads. The
rounded surface lies within a fraction of a cell of the square one, so it
doesn't shadow itself, but a canopy's shadow on the ground has a blocky
outline. Tube faces (mesh/lean.rs, marked by the quad's tube bit) are the
exception: their square faces are only the anchors they hang from, so they
cast from their real corners, and a leaning stem or a rope casts a smooth
shadow. Entity models (the bike, the glider, the guns) get tubes the same
way: `models::Grid::rod` records a thread, and `mesh::mesh_model_t` draws it.

## Detail sprites

Flat sprites stand beside some blocks: grass tufts and wildflowers on grass
(mostly short, tall in meadow patches set by a noise field, flowers in
drifts), sparse dune grass on sand, leaf clusters around broadleaf crowns, and
level, drooping branch sprays out of the sides of pines. Library grounds and
canopies grow them by name (anything called grass, forest floor, needles or
leaves). The wind bends them, with gusts that roll across a meadow and calm
spells between them. They are only drawn: physics never sees them, nothing is
stored, and digging a block remeshes what grew on it.

The mesher writes them as records after a chunk's six face groups
(`crates/lur_world/src/mesh/sprites.rs`); `crates/lur_voxel_render/src/render/foliage.rs` draws them after the terrain
with alpha to coverage, and `crates/lur_voxel_render/src/shaders/foliage.wgsl` places them and adds
the wind. Each grass tuft ends at its own distance between about 19 and 46 m
(fill tufts 16-42 m), so a meadow thins over twenty metres instead of along a
line; leaves and branches shrink away between 70 and 92 m, and nothing grows below sea level. Sprites cast no shadows.
`VOXEL_FOLIAGE=0` in the environment turns them off for comparisons.

A card grows out of the ground as it fades in. `GROW_CURVE` (0.4) shapes that:
nearly all of the height arrives while the card is still far off and small,
and the last of it comes in slowly, instead of the grass pushing up out of the
dirt a few metres in front of you. `VOXEL_GROW_CURVE=1` gives a straight
ramp.

Grass within about a metre of the player's feet leans away from them (`PART_M`
in `foliage.wgsl`), on foot only.

### The far cover

Past about 40 m the tufts are gone and the ground would be bare colour, which
is most of what made the distance look empty. The far cover fills it: one wide
card of grass per cell, grown in between 14 and 30 m, whole before the tufts
start to thin, and then never shrunk again. Unlike every other sprite it is scattered at
**every** level of detail, not only the full-detail ring, so it carries the
ground's cover out to the edge of the world.

Its cells and its cards are measured in the column's own voxels, so both
double in metres with each coarser level: 1 m cells and 1.6 m cards at full
detail, 2 m and 3.2 m in the next ring out, and so on. The count per ring
therefore stays about the same however far the view reaches, and a card stays
about the same size on screen. Only the height is held back (it grows as the
square root of the step), or far ridges would wear four-metre grass.

A biome can name its own card with `far_cover`: `{"card": "heath", "tint":
"heather", "height": 0.6, "share": 0.6}`, `card` one of `heath` (low
cushions), `scrub` (bushes) or `none`. `tint` is a material whose colour it
takes, the ground's own if left out. Hemlow's heath, Saltmirror's fynbos and
gravel fan, and Gannet's and Ribshore's heaths use it.

Two things it has to get right:

- The cards are **wider than their cells**, so each piece of ground lies under
  two or three of them. Spaced to tile exactly, each card reads as its own
  mark and a hillside comes out stippled with dashes.
- A card is about as wide as it is tall, and turns to face the camera (yaw
  and pitch both), so it leans back when you look down a slope at it. A card
  much wider than tall flattens into a dark stroke lying on the ground as soon
  as you stop looking straight at it, and a field of strokes all turned the
  same way combs the hillside into corduroy.

`VOXEL_GRASS_PATCHES=0` turns the far cover off, which is the quickest way to
see what it is doing.

Prairie grass (Glassfall's prairie, Redrock's high meadow) flowers a little
more than other meadows and in four colours: white, blue, yellow and scarlet
paintbrush. One colour leads in each patch of about 25 m, and here and there a
field of nearly one colour grows denser (`flower` in `crates/lur_world/src/mesh/sprites.rs`).
Forest shrubs (huckleberry, thimbleberry) are sprite-only herbs like the ferns,
so you walk through them.

### Litter

A ground can carry litter on top of what its own rule grows: fallen leaves
and twigs on a forest floor, needles and a cone under pines, pebbles and
cobbles on river gravel, shells and wrack along a beach's strand line,
rushes and horsetail at the water's edge, lichen on open rock, a straw tuft
or a thistle in dry grass. Each material lists its own in `scatter`
(`library/sprites/README.md` has the sprites and which grounds carry them).
In each 1 m square one column, picked by hash, may hold a spot of each kind,
as often as its `share` says, and a slow noise of its own tens of metres
across makes it thick in some stretches and absent in others, so a wood has
a carpet of leaves in one place and bare duff a little further on.

Flat litter (kind `LITTER` in `crates/lur_world/src/mesh/sprites.rs`) lies on the
ground's slope a few centimetres up, read from the drawn ground either side
of it, and is left out where the ground bends under it (a ridge, a step, a
hollow) or is steeper than 45 degrees, so it never floats or sinks. Standing
litter (mushrooms, rushes, a thistle) is a crossed pair of cards like a tuft;
some bend in the wind. All of it shrinks away like grass, at 19 to 46 m,
isn't seasoned once it has fallen, and only grows above the water beside it
unless it is a stone, a shell or a plant of the water's edge.
`VOXEL_LITTER=0` turns it off for comparisons.

Each piece carries the ground it lies on as its tint, and its ambient light
takes that ground's hue at the sky's brightness and a third more. The engine
has no bounce light, so shade is lit by the blue sky alone: warm sand reads
as sand in it, but grey stones and twigs went navy, and dark pebbles under a
desert bush went black. The ground's hue stands in for the light the ground
round it would throw back up. The stones are drawn mid to pale for the same
reason: a stone a few pixels across at 20 m is mostly its rim.

A canopy is lit in broad clumps of sun and shade, from a noise field in the
world about 2.5 m across (`canopy_dapple` in `crates/lur_voxel_render/src/shaders/scene.wgsl`). Leaf
cards and the voxels behind them take the same field at the same strength, so a
crown keeps its clumps as its cards shrink away and does not change character
at 92 m. It costs one noise lookup per card vertex and per leaf fragment, and
nothing per tree. `VOXEL_DAPPLE=0` turns it off for comparisons.

Neighbouring crowns also differ a little in colour: a slower field about a
crown across (`crown_tint`, same file), constant with height, makes one tree up
to 15% darker or lighter and some trees warmer (red up, blue down). It only
warms, never cools, because cooling a gold crown turned it lime. Cards and
voxels take it alike. `VOXEL_CROWN_TINT=0` turns it off. Bigger differences,
such as a maple wood's reds, oranges and golds in autumn, are plant morphs
whose coats paint the `autumn` slot (`library/plants/maple.json`), drawn per
patch of `morph_blob_m` metres; set that to a crown or two across for
tree-by-tree colour.

The images are PNGs in `library/sprites/`, which override the drawings in
`crates/lur_voxel_render/src/render/sprite_tex.rs`; that folder's README is the spec for revising them.

Wood lying along X or Z (tree limbs lower than 45 degrees, fallen logs) uses a
grain copy of its material, made at startup on an id the library leaves free
(`matlib::grained`; saves name them `<material>@x` and `@z`), and the shader
turns the texture so the grain runs along the wood and puts the end-grain
rings on the log's ends instead of its top. `VOXEL_GRAIN=0` turns it off for
comparisons.

## Particles

Short-lived bits thrown up by something happening: dust and grit off a hard
landing, dust behind the bike's back wheel, snow kicked up underfoot, a splash
where you go into the water, spray off each paddle stroke, your breath on a
cold morning or in winter, smoke and sparks at a muzzle, chips off a wall that
was shot in the wall's own colour, and the smoke and dirt of a burst. In
autumn leaves come down from trees wearing their autumn colour, in spring
petals from trees in blossom, and in summer a few seeds drift on the breeze.
Leaves, petals and grit land and lie a while before they go.

Further out the wind shows on the land (`spindrift` and `devils` in
`ambient.rs`), looked for 30 to 150 m from the camera. Once the wind is up (a
fair day's or more), snow streams off the lee lip of a snowy ridge: a spot
whose ground falls more than 0.85 m in the 6 m downwind of it and doesn't rise
much upwind starts a plume that blows in gusts for 5 to 12 s, up to six at
once (`spindrift`). It is faint on a fair day, best against a shaded slope,
and thicker in a gale. On a dry, fair day with little wind, now and then a
dust devil starts on open, flat, loose ground (sand, or bare earth that isn't
duff, a road or gravel) 50 m or more away, wanders downwind for 14 to 30 s
lifting a column of the ground's own colour (`dust_devil`,
`dust_devil_skirt`), and dies if it runs onto grass, rock or water. At most
two at once, more often in the heat, none in rain or after dark. Snow and dust
are judged by `Surface::of`, the material's driving surface or a guess from
its name. `VG_FX_TRACE=1` prints where plumes and devils start and why tries
failed, since in a still shot both are easy to miss.

Each effect is a library entry under `library/fx/` (shape, count, speed,
spread, life, size, gravity, drag, wind, colour or the material's colour), so
changing how dust looks is editing a JSON file. Code only says where and when:
`crates/lur_play/src/fx/hooks.rs` turns the player's steps into bursts by comparing the body
before and after a step, `crates/lur_play/src/fx/ambient.rs` looks down columns near the
camera for a crown to drop from, and `Combat` records cues (`combat::Cue`)
that `Game::combat_fx` turns into particles. Animals do the same: a fish
leaping, a seal diving in, a whale's blow and breach push a `fx::Cue` onto
`Entities::cues`, which `Game` throws after each step. The pool (`crates/lur_play/src/fx/mod.rs`) is on
the CPU, up to 8192 at once, stepped with the world and with its own random
stream, so it changes nothing a match, a bench or a seeded run measures.

`crates/lur_voxel_render/src/render/particles.rs` packs the pool into one storage buffer a frame and
draws it twice from `crates/lur_voxel_render/src/shaders/particles.wgsl`: chips and leaves are solid,
write depth and go in with the sign boards; puffs and streaks blend after the
water, sorted far to near, lit once per particle rather than per pixel. A
material's colour comes from the smallest mip of its texture, the way grass
tints come. Puffs fade out near the camera and never grow past half their
distance, so a landing at your feet doesn't fill the screen.
Particles, motes, waterfall spray, sign plates and the sea plane take their
quad corners from one place (`quad_corner` and `billboard` at the end of
`common.wgsl`).
`VOXEL_FX=0` in the environment turns them off for comparisons.

## Sound

Everything you hear is synthesised while it plays; the game ships no
recordings. There are four buses, each with its level in SETTINGS:
**ambience** (the place itself), **effects** (guns, rounds striking, bursts,
footsteps, pickups, the match's signals), **wildlife** (the animals' calls,
60 by default so they stay in the background) and **music** (off until MUSIC
is switched on; see "The music").
VOLUME is over all of them, and the levels
are heard on a curve, so 50 sounds like half. SOUND off lets go of the sound
device altogether. The mix ducks to a third behind the pause menu and goes
silent when the window loses focus. A machine with no output device plays
silently; headphones pulled out are picked up again within two seconds.

### The ambience

The ambience is worked out from the world round you ten times a second and is
quiet on purpose: near the edge of hearing at the default volume. Four things
make it, and the F9 readout lists each number and what set it:

- **The biome**, sampled on two rings round you (12 m and 30 m) so an edge
  crossfades: how much wind reaches the ground there, how much grass there is
  to stir, and what rain lands on. A biome's `sound` block says so where the
  defaults are wrong (`library/README.md`); without one, grass comes from the
  surface material (its `grass`, or a name holding "grass", as the sprites
  have it) and the ground from the material's name.
- **The weather**: the wind drives the gusts and every rustle, rain opens
  the rain, and fog and falling snow hush the whole mix.
- **The water**: rivers and lakes (still water barely laps), every
  waterfall, and the surf where the sea breaks in the shallows, each summed
  over rings of samples into a direction and a spread. A river 50 m off is
  narrow and to one side; standing in it, it is all round. Under water the
  whole mix goes dull and a low rumble takes over.
- **The voxels round your head**: leaf cells near and above you are the
  leaves you hear (so one tree in a meadow rustles and the meadow doesn't),
  five rays up say how much sky you can see (under a roof the near raindrops
  stop and the hiss goes dull; drips go on under leaves for a minute or two
  after the rain), and eight level rays find the walls that make the reverb
  (short and dark in a wood, long in a canyon or a cave).

The voices are filtered noise, crowds of short events (leaf slaps,
raindrops, drips; Cook's PhISEM; grass is a crowd too dense to pick out,
swelling as the sward sways, since sparse sharp ones sound like rain), bubbles for running water (van den Doel's
model: a bubble rings at about 3.26 / radius Hz with a rising pitch) and
three wave trains for the surf. All eleven measure within 4 dB of -32 dBFS at
full strength (`sound::tests::every_voice_is_about_as_loud`; a slow river is
the quiet one), so the numbers in the readout are the mix. Running water is
heard by how much river the rings round the ear find, so a creek on its bank
is about half as loud as a broad river and a lot gentler: slow water is a
few soft bubbles over a murmur, fast water a crowd of them.

### Effects

Each gun's report is worked out from its fire mode (`sound::fx::Report::of`):
a fast hitscan gun is a minigun, a heavy one a sniper rifle, a shell with a
big burst a rocket, one that bounces a disc, and so on, so a new weapon
sounds like something the day it is written. A shot is made of noise, with
no tones in it (a sine falling in pitch is how a drum is made, and the guns
sounded like drums while they had one): a crack of highpassed noise a few
milliseconds long, a broadband blast, a boom of noise lowpassed near 150 Hz,
and a tail, the sum driven through a soft clipper. The sniper rifle's crack
comes twice, the second a few milliseconds behind like an echo off the
ground. Every shot and burst starts on a pressure pulse (the Friedlander
waveform a muzzle blast actually is: a jump, a fall through zero, a shallow
negative phase), a millisecond for the sidearm, three for the rocket tube,
six for a burst; noise alone is heard as "chh" and the pulse as a pop. The
minigun's rounds are over in about 25 ms, so at 1100 rpm they are a
rat-a-tat rather than a roar, and every round is a little louder or softer
than the last. A burst is the same with a bigger boom, lower the bigger it is. A
rocket in flight roars where it is, as a held voice like a beam's, posted
each frame by the watch and pitched up coming on and down going away.
Beams hum while they are held; the bore's is a sawtooth drone at 46 Hz
over a grinding rumble. Rounds striking the world sound like what they struck, and
now and then whine off rock or metal.

A round that goes past you whizzes. `Combat::fire` posts each hitscan
round's line from the muzzle to where it stopped (`Noise::past`), and
`fx::place` finds where that line came nearest your ear: within 5 m, and
only if the round carried on past (one that stopped short of you, or hit
you, is heard as that instead) and the nearest point is not at the muzzle
(your own rounds). The whizz is narrow noise falling in pitch, the Doppler
sweep of something passing a still listener, placed at that nearest point
so it is on the side it went by. The sniper's round is taken to be
supersonic and snaps as well. A scatter gun's pellets go past as one
whizz.

Every effect is placed against you: louder near (inverse distance from
2.5 m), panned by bearing, duller through more air and from behind, and late
by the speed of sound, so a burst 200 m off is a flash and then, half a
second later, a thud.

Code posts a sound with `sound::emit(Noise)` from wherever it happens; the
window takes them once a frame. Gunfire is posted by `Combat::fire` and
`hold_beam`, bounces by the shell, impacts and bursts by `Game` from the
fight's cues, digging and placing by `Game::dig` and `place`. Everything
else is heard by watching (`src/sound/watch.rs`): footsteps by the ground
underfoot (a heel and then a toe 70 ms later, each a soft thud with the
ground's scuff, swish, crunch or slosh over it, well under the guns), jumps, landings, jump pads, teleporters, and in a match the
player hurt or killed or respawned, pickups by kind, reloads, a new weapon in
hand, the hit marker and the killing-blow marker going up, bots hit and
going down, and flags changing hands. Hurt sounds come at most every 0.3 s,
because a beam's damage lands every step. A fighter about to come back hums
from the ring on the floor where they will appear, and the hum resolves as
they do (docs/SHOOTER.md, "Where you come back"); spent cases ring where they
bounce.

### Animal calls

Calls are made by `src/sound/call.rs` and play on the wildlife bus. Which
animal calls when is the species' `behaviour.voice` in the library, read by
`crates/lur_play/src/creatures/voice.rs` (docs/CREATURES.md, "Voices"). A call is a `Cry` (40 kinds: song, caw,
hoot, howl, bugle, moo, neigh, trumpet, roar, bark, bleat, grunt, honk,
quack, screech, gull, pipe, chatter, drum, rattle, croak, trill, hiss,
bellow, buzz, growl, whoop, bray, blow, moan, groan, splash, thump, a horn clash, wing flaps
and more; see
`call::CRIES`) turned into a pattern of up to 24 syllables from the caller's size and a
seed. Bigger callers are lower and slower, and the same seed always gives the
same call, so one bird keeps its own song. Each syllable has a start, a
length, a pitch contour and one of four sources: a whistle (`Tone`), a pulse
train through three gliding formants (`Voiced`, the source-filter model of a
mammal's voice, with jitter and shimmer), the same pulse train with every
other pulse weaker and a puff of noise on each (`Rough`: roars, growls,
caws), or noise through the formants (`Hiss`). Syllables can overlap, which
is how an elk's whistle sits over its own growl and a horse's whinny has a
second, lower voice. They can also be `tie`d, which continues a pitch
without a break.

Post one with `Noise::call(at, cry, size, seed, species, key, boost_db)`.
Its loudness comes from the real animal's level at 1 m (`Cry::spl`, a
songbird about 85 dB, a lion about 114), with 30% of the real spread
squeezed out (`call::SQUEEZE`) so a lion doesn't bury a songbird. Placing a
call adds about 5 dB a kilometre of loss on top of spreading, plus a lowpass
that falls with distance (`call::air_cut`), so a distant call loses its top
first. Calls are dropped further down than other effects, which means a howl
still comes through at 1.5 km. Posting the same `key` and `seed` again moves
a call that is already sounding, so a call can follow its animal.

With PERFORMANCE STATS on, the stats panel lists HEARD: every call sounding,
loudest first, with the species, the call, its distance, its compass point
and about how loud its peak is in dBFS at the current levels.

With every level at 100, a songbird 10 m away peaks at about -26 dBFS, a few
dB over the rustle of a breezy wood (`WILDLIFE_LEVEL`). A howl peaks at -11
dBFS at 10 m, -32 at 100 m and -47 at 500 m. At default levels, subtract
about 15 dB from each.

### The music

MUSIC in SETTINGS turns it on; it is off by default, and while it is off
nothing is worked out for it. Like the rest it is synthesised as it plays, and
it is composed as it plays too, so no two pieces are the same and there are no
tracks to pick from.

`src/sound/mood.rs` turns the game into a few numbers ten times a second
(`Mood`), and `crates/lur_audio/src/score` turns those into music:

- **The scene** decides the form. Out in a world a piece lasts three or four
  minutes, then there are two to five minutes of nothing. A match, a race and
  a zombie round have music throughout, which comes in on the next beat and
  closes on a cadence when the result is known, major for a win. The main
  menu has its own quiet piece. Music with no end goes round sections (`Part`
  in the score): the world's tune, a contrasting one a fourth up, four bars
  with the drums out, the tune upside down. Over ten minutes under a fifth of
  its four-bar phrases may be ones already heard
  (`a_long_match_does_not_go_round_and_round`; they measure 0 to 7%).
- **Energy** brings the parts in one at a time: held chords, a plucked figure,
  bass, drums. In the open it comes from what you are riding and how fast; in
  a match from gunfire within 45 m; in a race from your speed and the last
  lap, which also goes up a tone; among zombies from how many are after you.
- **Tension** darkens the harmony: your wounds, the last half minute of a
  match, a storm, rapids, a cave, a predator running something down within
  50 m.
- **Brightness** picks the mode, from Phrygian at the darkest to Lydian: the
  sun's height, less for rain, cloud and mist. A strange place (Hemlow's faerie
  wood) goes to Lydian by itself.
- **The place** seeds the tune. Each world's name gives it a key, two short
  figures and the pattern of the plucked part, and everything played there is
  made from those, so a race on a world and a walk in it share a tune. The
  habitat moves the key to a near one and picks the instrument (`country` in
  mood.rs): piano in woods and fields, guitar in towns and dry country,
  kalimba in rainforest and on beaches, flute in marsh and moor, glass on
  snow, on fells and under the sea.
- **The long build** (`score/swell.rs`) is a second kind of piece out in the
  world, after post-rock. One progression goes round for 56 bars, just over
  three minutes, with the tune at half speed: bowed strings and glass, then a
  clean guitar, the tune on a bow, a bass, a guitar picked fast on one note,
  slow drums, and a wall of distorted guitar, which all drops away to the
  strings. It has its own hall, seven seconds long with an octave shimmer. A
  walk gets the edge of the wall and a glide all of it. `country`'s last
  number is how often a piece is one: 75% on a fell, 70% on moor and bog, half
  on bare rock, dunes and rocky shore, 5 to 40% elsewhere, 25 points more
  in snow and 15 more on the wing. The F9 line has it as WIDE.

Under water it goes dull with everything else, a cave loses the plucked part and
gains reverb, and a pause turns it down. The F9 readout's last line is the mood.
The score takes 1 to 4% of one core, on the audio thread.

To listen without playing, the score's example writes a WAV for each of
fifteen made-up situations, and `--music` puts the music in a
`--sound-bake`:

```bash
cargo run --release -p lur_audio --example score -- shots/music 60
cargo run --release -- --world redrock --hour 21 --music --sound-bake dusk.wav --secs 60
```

### Checking it

You cannot hear a test, so sound is checked by measuring and by listening to
files. `--sound-bake FILE --secs N` opens a world with no window, stands the
camera where `--pos`/`--ground`, `--look`, `--hour`, `--weather` and
`--season` say, runs the world (bots fight, the player stands), and renders
what would be heard into a WAV, printing the readout, the level and every
sound posted:

```bash
cargo run --release -- --world glassfall --ground 330,290 --weather rain --sound-bake rain_in_the_pines.wav --secs 30
cargo run --release -- --world slagdeck --sound-bake match.wav --secs 30
```

A `--sound-bake` also lists the calls it heard begin, by species and cry,
and the HEARD list as the bake ended.

`--call-bake DIR` renders the animal calls with no world: for each call and
seeds 1 and 2, `NAME_SEED.wav` as heard from `--call-m` metres (default 10)
straight ahead, and `NAME_SEED.png`, a spectrogram of the dry call (0 to
12 kHz, a faint line every 2 kHz, 80 dB of range). `--calls howl,roar`
renders just those calls. Compare the spectrograms with field recordings'.

```bash
cargo run --release -- --call-bake shots/calls --calls howl,bugle --call-m 200
```

## Tree crowns

Leaf voxels turn and flip their 1 m texture tile per voxel (one of eight ways
round, `fs_terrain` in scene.wgsl), so far crowns show no rows once their
leaf cards have faded.

A crown is built from four shapes (`crates/lur_world/src/world/canopy.rs`), not from spheres
alone: a ball, a filled dome (domed over, flatter underneath), a flat plate,
and a sleeve of leaves along a limb. Each measures itself as one normalised
distance, 0 at its middle and 1 at its surface, so `crates/lur_world/src/world/gen/`
rasterises all four in one loop and gives each the same ragged edge, the same
sparse gaps near the skin, and the same broad lumps: its radius swelling and
shrinking by a fifth in a few directions fixed per clump, from two dot products
on a direction the distance already gave, so a crown keeps lobes and notches at
any distance without a noise lookup on every voxel inside it.

The `branching` growth form (`crates/lur_world/src/world/flora.rs`) builds every broadleaf tree.
The trunk sheds its first limbs at staggered heights over the top quarter of
its clear length, never all from one node, and at each one the wood is shared
by area conservation (a child keeps the parent's cross-section to the power
1/2.3), so the trunk thins as it sheds limbs instead of pinching at a fork.
Each limb is traced as a chain of capsules along a curve (`curve` picks
whether it bows out and levels off, sweeps out and up, runs straight, droops,
or kinks), aimed at the box the crown is meant to fill (so far out, so far up)
and pre-bent by half the curve's turn, so the bow fits inside the crown instead
of being added to it. Its forks end in twigs, and a lobe of foliage is grown
over each limb's own twigs, just big enough to cover them: no wood is left bare
outside the leaves. `canopy` then decides how the lobes are massed: lobes with
the notches part bridged, a beech's upswept vase, an elder's flat tiers, a live
oak's one cloud, or leaves on the twigs only. `fill` sets how often a notch is
bridged, `leader` how much of the trunk carries on up through the crown. A
plant's `flower` lies in flat heads on the sunlit top of the crown, over the
green.

Conifers go through the same shapes, by a different route. A `conifer`,
`columnar` or `sapling` form builds a leader with whorls of branches up it
(`flora::conifer_crown`): a core of sleeves following the cone's profile, a
wide shallow dome at each whorl, and a sleeve of needles along each whorl arm,
with the arm's wood drawn only where the needles are thick enough to cover it.
`sweep` sets how the arms sit ("level" for a fir, the default, "droop" for a
spruce or a redwood, "up" for a pine, or "ragged", all three down one tree),
`taper` how fast the cone narrows, and `whorls` how many tiers.

The thing a conifer has to get right is clothing its own trunk. Leaves are
meshed in cells of 2x2x2 voxels and a cell counts as leaves only when five of
its eight are (see "Slopes"), so it is not enough for the needles to reach the
bark: there has to be room for a whole cell with no bark in it, which is about
0.7 m at full detail. Under that, every cell round the trunk is part wood,
none of them is leaves, and the trunk is plainly visible through a crown that
looks solid. So the trunk stops where the cone narrows past what
can clothe it, and `gen.rs` rasterises a cell of needles round the wood
directly, measured from the trunk's own centre (which is snapped to a voxel
corner, so it stands up to half a voxel off the tree's). Past the full-detail
band the cells are 1 m and 2 m across and can clothe nothing at any price, so
there the trunk simply stops at the foot of the crown: no one can see a
conifer's trunk through its own crown at that range. The whorl limbs are left
out there too: drawn as the chain of coarse voxels their centre line crosses,
they stuck out of their needle sleeves as rust-coloured blocks across every
distant spruce. And the needles run up the axis there as a spine one leaf cell
across, as high as the clumps reach it: the leader's core near the tip is
under 0.3 m solid, which coarse voxels caught in some layers and missed in
others, so the tip came apart into flecks hanging over the crown.

How much clothing is needed falls away with the trunk, and has to: what the
margin buys is room for a cell with no bark in it, so a sapling whose stem is
one voxel across needs almost none, while a redwood's fills cells three deep.
Charged the full margin, and held to the same absolute clump minimums, a
sapling barely a metre wide would come out a flat-topped slab of needles. So
the margin is capped against the bark's own width
(`flora::conifer_clothe`), the clump minimums against the crown's radius, and
the core's minimum draws in toward the tip, which is what lets a 3 m sapling
and a 40 m redwood come out of the same code as cones.

Even so, a sapling drawn that way was a lump: a 2 m tree has a crown a metre
or two across, which is a handful of leaf cells, and it came out as balls
and slabs of green on a stick. A plant with `sprite_crown` (the five
`sapling_*` entries) is instead drawn at full detail as a stem, twigs and
sprites (`flora::sprite_crown`). The stem is one leaning stick and the twigs
are sticks out of it, so both are drawn as tubes (`mesh/lean.rs`). Each whorl of
a conifer, each twig end of a broadleaf and the leader's tip is a tuft: one
leaf voxel with no other leaf voxel round it, which the mesher draws no
faces for. The sprite pass (`tuft_wood` in `mesh/sprites.rs`) grows a crown
from each tuft that has wood within reach: a conifer's whorl is a ring of
needle sprays whose length is how far the tuft stands from the stem (two
voxels out for the shortest), with a few shorter ones over it; its leader is
two crossed cards and short sprays; a broadleaf's tuft is a cluster of leaf
billboards. The leaf material is the tuft's, so a sapling's colours,
autumn and bare winter come from the same `dress` as any tree. Tuft sprites
carry the `REACH` bit and stay whole to 140 m, gone by 152 m
(`REACH_FADE`), well past the leaf sprites' 92 m: full detail ends wherever
a 16 m node's nearest point passes 128 m, so anywhere out to 151 m, and the
crown swaps for its stand-in there. Past it the sapling is
drawn as before, trunk and blob crown, without the stem and twigs. Saplings cast no shadow at full detail (sprites cast none), and
the tuft voxels still collide as foliage.

A root flare of 1.5 m or more (`buttress` on the plant, `PLANK_FLARE` in
`stamp.rs`) is drawn as plank buttresses: four to seven thin walls standing
out from the trunk, each with its own bearing, reach and height, sweeping
down from high on the trunk to far out on the ground. A smaller flare is the
old fluted cone. At rainforest sizes a cone reads as a plinth the tree stands
on.

Every trunk and crown clump is rasterised in blocks of 4x4x4 voxels before
any voxel is tested (`raster_into` in `stamp.rs`). A block wholly outside the
shape is skipped and one wholly inside its solid core is filled without a
test, both decided from one sample at the block's middle and a bound on how
fast the shape's distance can change (`Blob::max_rate`, and for a trunk its
taper and flare, which only shrink as they climb). The bounds are exact, so
the voxels come out as they did before: on a grove of 80 m trees it halved
tree drawing, and every world's quad count and a screenshot came out
identical. The ragged edge's noise is looked up only inside the band where
it can change the answer. `Lumps::least` is the subtle part: the lumps
divide by the clump's normalised distance, which is a true length only for
an unsquashed ball, so along a sleeve they can cut much deeper than their
nominal fifth.

The tip is the other end of the same problem. A conifer really does taper to a
point, and nothing at 25 cm voxels can be both that narrow and solid enough to
mesh, so the last metre or so is left thin and its outline is carried by the
leaf cards. Holding every clump wide enough to mesh would turn each tree into
a flat-sided pipe as tall as its crown is thin.

## Performance

At 2560x1440 with 4x MSAA on an RTX 3060, the GPU frame is about 5 ms in the
densest forest, 3.5 ms at the Glassfall spawn view and 2.3 ms on open ground.
What keeps it there:

- Terrain and sprites are drawn indexed: four vertices a quad sharing one
  index buffer, not six. Terrain is bound by vertex work, so this saves
  about 30%.
- Sprites are lit, shadowed and fogged per vertex (`foliage.wgsl`); the
  fragment shader only reads the texture. Past 15 m (25 m for leaves) half the
  grass and 40% of the leaves shrink away one by one, and the rest widen.
- Leaf crowns are meshed as 0.5 m blocks near and 1 m blocks further out
  (see "Slopes"). The Hemlow wood draws 2.0M quads instead of 5.0M and the Lowmouth forest
  view 3.4M instead of 4.7M (128 m detail radius).
- Chunks hidden behind nearer ones are not drawn (`lur_render/src/occlusion.rs`).
  Each frame ends by turning the depth buffer into a pyramid of farthest
  depths; the next frame tests each visible chunk's box against it, from the
  camera that drew it, and zeroes the hidden chunks' terrain and sprite draws
  on the GPU. Facing the Lowmouth forest at a 256 m view the GPU frame is
  8.9 ms with it and 13.7 ms without, with identical pixels. `VOXEL_OCCLUSION=0` turns
  it off for comparisons.
- The sky is drawn after everything opaque, only where the depth is clear.
- Sun rays are worked out at half resolution in their own pass, skipped when
  there are none.
- The outer shadow cascades are drawn in slices, centred ahead of a moving
  player (see "Time of day and light").
- Draws go to the GPU near to far, so the depth test can reject what is behind
  them before shading. They are put in that order by counting them into
  buckets four metres deep rather than sorting them (`near_to_far`): ten
  thousand draws take 0.07 ms to bucket against 0.34 ms to sort.
- Unloading frees voxel chunks on a background thread; freeing a few thousand
  32 KB chunks at once stalls the main thread for tens of milliseconds.

Underground, chunks entirely below the surface band are never stored (one
"solid" marker each). The world fields keep buried layers only for the top
3 m (`fields::BURIED_LIMIT`), and digging stops 3 m below the generated
ground ("BEDROCK"). How much a dig takes depends on what it hits
(`library/substances/`, world/substance.rs): soil comes away as far as the
blade reaches, granite a ball half as wide, and a material that is
`unbreakable` not at all ("TOO HARD TO DIG"). Blasts, bores and the arena's
drill read the same numbers at their own force. Headless stats report `memory` (full and uniform voxel
chunks, field megabytes).

`VOXEL_GPU_PROFILE=1` times each part of the frame on the GPU (shadows,
terrain, creatures, sprites, sky, motes, water, post) with timestamp queries
and prints the averages every 60 frames as `GPUPROF` lines; `VOXEL_TRACE=1`
logs frames over 16 ms with their CPU breakdown. Both work headless.
`--bench` (or `tools/timing.sh --bench`) flies a fixed route and reports frame
time percentiles; run it on an otherwise idle machine. Under vsync the
world moves by a step evened out to the display's refresh rather than by the
loop's bunched intervals (`pacing.rs`, see docs/PERFORMANCE.md).
`--bench-route field` walks a loop at eye height instead, round the spawn or
`--ground`; on Hemlow that is a field of grazing animals. On an atlas,
`--bench-route corners` glides 30 m up round every corner where four tiles meet
and along the seam between them, and `--bench-route atlas` flies at 80 m/s over
the middle of every tile and back to the spawn. Hitches in play show
on the stats panel (F3) as `HITCH`, with the part of the frame that took the
time, and `VOXEL_TRACE=1` prints each one (docs/PERFORMANCE.md, "Finding
hitches in play").

## Ages, bones and predation

Every animal is one of four ages, and which it is was decided when it
spawned. Juveniles are smaller, with a head and ears big for them, and they
come in family clusters: in a group of deer the doe chose the spot and the
others are often fawns. Old animals are greyer and lighter in the coat, walk
more slowly and move more stiffly. Both are about one animal in twenty.

About one animal in forty is already dead: a skeleton lying where it fell,
which stays for half a day of game time and then is gone. The skeleton is the
bones inside that animal, derived from its own voxels, so it is the right
shape and the right size, and each one has fallen differently. Small animals
leave nothing, because a sparrow's or a lizard's bones do not read at this
size. Look at one and the crosshair names it: `CROCODILE (DECEASED)`, as it
says `DEER (JUVENILE)` or `COYOTE (AGED)`.

Predators catch what they chase. A coyote that gets within a metre of a
rabbit has it by whatever its mouth closed on, the scruff, the back or the
rump, and the rabbit hangs limp from there and swings as it walks. Something longer than the carrier's mouth is high, a deer
in a cougar's jaws, lies along the ground behind it and is dragged. After a
dozen seconds the hunter puts the kill down and eats it, head down over the
body and tugging at it, for up to three quarters of a minute. A kill has
meat on it in proportion to its size, and any hungry animal that hunts that
kind will come and eat from one it finds lying there, alongside whoever is
already eating, so a deer feeds more than one. Your own kills count: shoot a
rabbit and leave it, and a coyote may come for it. When the meat is gone the
bones are left; a kill nobody eats is a body for a minute and bones after
that. Cats, dogs, bears, badgers, boar, monkeys and seals sleep on their
sides with their legs let down onto the ground.

The dead lie on the ground as bodies do: every part falls until something
stops it, so a skeleton in the grass lies flat with its legs where they
landed (docs/ANIMATION.md "Limp bodies").

`VG_DEAD_SHARE=0.3` makes nearly a third of the animals skeletons, which is
how to go and look at them; `VG_JUVENILE_SHARE` and `VG_AGED_SHARE` do the
same for the living stages.

## Stalking, prints and trampled grass

Animals sense the player by sight, noise, closeness and scent (CREATURES.md
"Running from the player" has the numbers). In play that means: approach
from downwind (the grass leans the way the wind blows, and your scent goes
that way); move while an animal has its head down and freeze when it comes
up, which lets its alarm settle; keep off dry leaf litter and gravel, use
moss, wet ground and the cover of rain; crouch. Spook one in a herd and the
rest go with it.

**Prints.** Walkers report a footfall each stride (`walk.rs`, within 90 m of
the player) and the player one every 0.75 m on foot; `crates/lur_world/src/creatures/sign.rs`
keeps them as marks, up to 4096, oldest going first. What the ground takes
is read from the material's name (`Tread`): snow, mud and sand always take a
print, bare earth once the rain has softened it, grass and low plants are
trampled instead, and rock, gravel, planks and leaf litter take nothing.
The print's shape follows the foot -- two-toed hooves (deer, cattle, pigs),
four toes round a pad (most mammals), a bear's five over a broad pad, a
bird's three forward and one back, the player's lugged boot -- and its size
the body. They are worn away by the weather: rain blurs mud and earth, new
snow fills snow, wind smooths sand, warmth melts it, and a fair day keeps a
snow print for a day. How worn a print is is how old it reads: crisp edges
and a deep dent fresh, soft and shallow old. `render/signs.rs` and
`shaders/signs.wgsl` draw them as flat quads that multiply into the ground
after the land is down, so a dent in snow goes blue-grey and one in mud
dark, whatever the light.

**Trampled grass.** Anything at least half a metre tall walking through
grass presses it down along its way, wider for a bigger body (a deer about
0.7 m across, a bison more); a herd on one line refreshes one trail rather
than laying patches on patches. The grass springs back over about six game
hours. A 64 m map round the camera (`render/foliage.rs` `trample_texels`)
tells the sprite shader how flat each spot is and which way it was laid, and
grass and low plants (not leaves up in a tree) are pressed down, laid over
and show their paler side.

`VG_MARKS=1` lays a short trail of each foot ahead of the player once the
world is in, for judging the prints and the trampling in a headless shot; on
ground that takes nothing it shows nothing.

## Herds

A species with a `group` block spawns in family groups, and the members of a
group steer by the three boid rules on the flat: away from anyone inside their
own `spacing`, toward the middle of the neighbours within `range`, and round
toward the way those neighbours face. `cohesion` sets how tightly they pack
(it also sets the footprint the herd holds: roughly `spacing * (1.2 + sqrt(n)
* 0.45) / cohesion` from the middle), `alignment` how strongly they face the
same way. A grazer that drifts right out of that footprint stops grazing and
walks back in, and when one bolts the rest within reach bolt the same way.
Thirty wildebeest at spacing 3 and cohesion 1.6 hold a herd about twelve
metres across.

Any walker wades to about a third of its own height, so a rabbit keeps to the
water's edge while an elephant crosses a channel; the `wade` verb goes deeper
still and `swims` goes over the head.

## Snakes

Snakes move by none of the above. A snake has no legs to swing and no
collision box; what it has is a track (`crates/lur_play/src/anim/spine.rs`). The
mover leads the head along a meander and the body lies exactly where the head has
been, let down onto whatever it crosses. The curves stand still on the ground
and the body slides through them. How much a body meanders comes from how long it
is for its girth, so a slug or a millipede on the same mover goes straight.

There are three habits, one mover (`crates/lur_play/src/creatures/snake.rs`):

- On the ground (`slither`): crawling, lying where it stopped with its curves
  still in it, or winding inward into a coil and later pouring out over its own
  loops. A rattlesnake `warns` instead of leaving: it winds up fast, raises its
  neck in an S, holds its tail up and buzzes it, and strikes short if you come
  within reach. A gopher snake or a garter snake just goes.
- In the trees (`climb`): up a trunk in a spiral, then out along a limb until the
  front of it hangs off the end and sways. Stand right underneath one and it
  lets go: it falls limp (the same code that lays out the dead), lands, and
  crawls away.
- In the water (`swim`): at the surface with its head out, ducking under when
  startled, and hauling out on a bank now and then to lie in the sun.

Rattlesnakes are on the red desert, the slickrock and the canyon floor;
gopher snakes in the pinyon-juniper, the ponderosa and the prairie; garter
snakes in meadows, forest and river banks; green tree snakes in the karst
jungle and the bamboo; water snakes in the cypress swamp and the sawgrass;
and an anaconda, rarely, in the jade shallows and the cenote.

## Shooters

A world whose `world.json` carries a `"shooter"` block is played with a gun in
hand. The gun is never put away: `Game` starts the rules as an activity as
soon as the player is on the ground, and parks them rather than dropping them
while screenshot mode borrows the slot, so a look round costs you nothing.

The left button fires, the right is the alternate fire, 1 to 9 and 0 and the
wheel pick a weapon. Health is bottom left, the weapon and its rounds bottom right,
kills and deaths top right. Dying holds the body still for `respawn_s` seconds
and then puts it back at the next spawn point in the list, whole. When a bot
killed you, the wait first replays the last few seconds through its eyes (the
kill camera; fire or jump skips it, and SETTINGS has KILL CAMERA to turn it
off). Tab puts up the stats sheet: every fighter's numbers so far and your
head-to-head with each bot. The game keeps your record against every named
bot across matches in `rivals.json` in the save folder, and the final board
shows it under YOUR MATCH, with each award and line coming in one at a time.
The pause menu has RESTART MATCH and CHANGE MAP. `docs/SHOOTER.md` ("The kill
camera", "Head to head", "The final board") has the detail.

The split is three layers, and a second kind of shooter should reuse the lower
two:

- `library/weapons/*.json` is one gun: two fire modes (`fire` and `alt`), each
  a `hitscan` ray (pellets inside a cone, damage falling off with range), a
  `shell` that flies, drops, bounces and bursts, or a `beam` held on a target
  whose damage is by the second. Ammunition, cadence, spin-up, recoil and the
  flat shape the HUD draws are all in here, and so is each gun's one trick:
  `charge_s` holds a shot back while the button is down, `stick_s` makes a
  shell cling where it lands and wait, `head_mult` pays for a hit in the top
  of a body, and `zoom` turns the right button into a sight instead of a second
  mode.
- `crates/lur_play/src/combat/` fires it and works out what it hit: rays against the world and
  the creatures, shells in flight, bursts that damage and push everything they
  can see -- the shooter included, which is the rocket jump. It knows nothing
  about why anyone is shooting.
- `crates/lur_modes/src/shooter/` is one set of rules: health, armour, dying, respawning,
  score, and the HUD. A sniper game would be a second set of rules over the
  same two layers below.

The gun is drawn in the world, not on the HUD: a voxel model held in the
camera's frame (`crates/lur_play/src/combat/viewmodel.rs`), so it takes the light of the room
it is in. It bobs with the walk, swings after a turn and settles back, drops
to the hip at a sprint, kicks back when it fires, and shows a muzzle flash;
the minigun's barrels are a model of their own and spin up with it. A weapon
file picks its shape with `"view"`, which is one of the shapes that exist in
Rust rather than something a file describes.

There are ten guns (`library/weapons/`): the Digger, sidearm, goo gun,
bore, arc gun, skipjack, minigun, scrap gun, rocket launcher and sniper
rifle, on digits 1 to 9 and 0. The Digger is a blast hammer with a spade welded
under its head: the left button both lets the blast off and bites the wall
in front of it, at the rate a shovel works out in the world, so anybody down
a borer hole can cut their own way out.

A body in a deathmatch moves faster and lighter than one out in the world,
and `crates/lur_play/src/player.rs` has all of it. The running pace with nothing held is the
8.3 m/s that is a sprint out in the world, and Shift is 15% over that out of a meter
that empties in 1.6 s and refills in 4.5 -- the bike's bargain, so the boost
is a decision rather than a key to hold. The meter is the lowest bar in the
bottom-left corner. A direction key tapped twice throws the body that way at
12.2 m/s, and Space inside a third of a second of that is a dodge-jump, which
lifts higher than a standing jump and keeps the dodge's run. There are three
jumps in one airtime rather than one, the dodge-jump standing in for the
first. The bots are the same body with the same rules (`shooter::mod`), and they
dodge too: a brain that wants one hands the key to `steer::Tapper`, which lets
go, presses, lets go and presses again over four body steps, so what reaches
the body is the keys a player's hand would be holding. How often is the bot's
own `tactics`, so a novice never dodges and a godlike one does it every other
second of a fight. It also dodges when somebody lands a shot on it, across the
line the shot came along rather than on a timer -- which is worth about a
third of the damage that would otherwise land on it.

`docs/SHOOTER.md` has the design. `--fire N`, `--alt N` and `--weapon N` drive it headless,
and `--kill-me S`, `--end-match S` and `--tab S` put up the kill camera, the final board and
the stats sheet on cue (with `--save` a scratch folder if the record should be written).
`--watch N` puts the camera over bot N's shoulder, to see what it carries.
GUN LADDER (`--mutators gun_ladder`) hands you the next gun with every kill
and wins on a kill with the digger on the last rung.

The numbers in those files are measured rather than guessed:
`lurelia --world <w> --duel 8` puts two bots in a world with one gun each,
every gun against every other, and prints what each one did and which beat
which. Run it on `worlds/duelbox` (one empty room, the gun on its own) and on
Slagdeck (the gun on a map); they disagree, and `docs/SHOOTER.md` says which
one to believe.

`--gun-sheet` lays every weapon out in a grid, one named row each, turned
through half a revolution across the columns, for one headless screenshot.
It backs the camera up against a wall and hangs the sheet in front of it, so
the backdrop is one flat surface; it wants a frame wider than it is tall,
because the grid is square and the slack either side is where the names go:

```bash
lurelia --headless --world duelbox --mode explore --gun-sheet --no-hud --size 2000x1500 --screenshot shots/guns/sheet.png
```

With `--kit realistic` it lays out that kit's guns instead, all at one scale
so a pistol is seen as small beside a rifle as it is; `--sheet-guns
pistol,shotgun` keeps only the guns named, and with `--bot-sheet` stands a bot
holding each. `--kit` also
picks the weapon kit a match is played with (docs/SHOOTER.md "Weapon kits").

## Bots

A bot is a body that presses the keys. `Player::update` takes a `MoveInput`
and knows nothing about where it came from, so a bot is a `Player` whose
input is filled in by code (`crates/lur_play/src/brain/`), and it walks, falls, collides and
jumps through exactly the code you do. It cannot take a corner you could not
take or shoot through a wall, because neither is reachable from the input
struct. That is what forces every difficulty knob to be a knob on perception
and judgement rather than on health or damage.

Four layers, of which only the last is per-game: senses (`senses.rs`),
steering (`steer.rs`), navigation (`nav.rs`) and decision (`duel.rs`). A
racing brain or a stealth guard would be a different decision layer over the
same three. Flocking (boids) is a steering behaviour, and `creatures::herd`
composes it that way.

A world adds bots in its `shooter` block:

```json
"bots": [{ "name": "Rig", "skill": "easy", "colour": [120, 196, 214],
           "bold": 0.4, "steady": -0.2 }]
```

`skill` is one of novice, easy, average, skilled, adept, masterful, godlike,
easiest first (`brain::person::LEVELS`). `bold` and `steady` make a character
of a difficulty, so two bots at one skill fight differently. `colour` is whose
side it is on, washed over its plates.

Bots are drawn as one of the library's three `bot` builds (courier, hardsuit,
walker) -- children of `humanoid`, which is the root species anything
two-legged inherits from -- carrying the same guns you do, in
its hands rather than floating beside it. It walks, jogs, runs, strafes, backs
off, crouches, jumps, takes the landing in its knees, leans into a turn, lifts
its weapon when it means to use it and drops it at a sprint, and goes down as a
ragdoll where it was killed. How much of it is left is the lamp in its chest,
amber to red: health cannot be a tint on a body that has colours of its own,
because a tint can only darken. `docs/ANIMATION.md` has the rig and the driver
(`crates/lur_play/src/anim/figure.rs`).

They also need somewhere to walk: a `nav` block of nodes and links, where each
link says whether it is a walk, a jump or a drop, and the search filters by
what the body can do. Slagdeck's is written by `worlds/slagdeck/make_arena.py`
along with the deck itself, so the two cannot drift apart. Node heights are
metres above the floor the world's own spawn stands on, found from the voxels
once the world has streamed in; `docs/BOTS.md` says why that matters.

A world whose spawn point is inside a building needs `spawn_up` (metres above
the bare ground), or the player is pushed up through the building and comes
out on its roof.

### Gravity

A world sets its own gravity in `world.json`:

```json
"gravity": { "g": 0.3, "toward": "plane" }
```

`g` is a share of the engine's own 24 m/s² (1 if left out, and 0 to 4 is
allowed), so 0.3 makes a jump go a little over three times as high and hang
that much longer. Starfall uses 0.3, and the arena builder writes it for
any map in space. It applies to the player and the bots, dead bodies and their
chunks, shells (a weapon's `gravity` is scaled by `g`, and the bots' lead and
dodge prediction with it) and particles. The bike, glider, rope and the
creatures keep their own tuned gravity.

Under 0.6 the world counts as low gravity and a body in the air is steered:
the keys turn it toward where they point at 16 m/s² however fast it is going,
without taking off speed it already has that way, and with no key held it
drifts on. At the engine's own gravity a body thrown faster than a sprint
keeps its momentum and the keys only add to it.

`toward` is what gravity pulls toward. Only `"plane"` exists, which is straight
down everywhere. A point (an asteroid you walk all the way round) or a surface
(a ringworld) would be further values; `Gravity::down` in
`crates/lur_world/src/world/gravity.rs` is where falling things would read them, but collision
and the camera also assume down is -y and would need the same change. Any
other value is refused when the world loads.

The bots' nav graph is not rebuilt for gravity: its jump and drop links are
the ones the importer found, so in low gravity the bots walk the same routes
and do not use the higher jump.

A route may finish off the graph. A pad is not on a node on any map whose
items and nodes come from different places, so a `Path` carries a `tail`: the
nodes get the bot across the map and the last couple of metres are a walk
straight at the thing. Without it a bot stops at the node, two or three metres
from what it came for, and never picks anything up.

`--headless` reports how a match went under `shooter` in its JSON: the scores,
the node count, what each bot is doing and where, what it made of the pads on
the floor (`Scouting`), and `nav_audit` -- which of the graph's nodes burn,
which cannot be reached and which cannot be left. The last is what to look at
first on a map nobody drew by hand: a one-way pocket is a bot that walks in
and spends the rest of the match asking for routes that cannot exist.

## Lamps

Every other light in this engine comes from the sky -- the sun, the
hemisphere fill, and a baked sky-openness map that darkens whatever stands
under something else. That is right for a world you walk across and useless
the moment one puts a roof on: a roofed room is pitch black.

A lamp is a point light a world places with the `lamp` chronicle event: a
position, a reach and a strength. It casts no shadow of its own and is not
touched by the sky map, so it is the only thing that lights an interior.
`Game::prepare_frame` sends the nearest 1024 to the camera with a grid of 8 m
squares listing which lamps reach each, so a pixel loops over only the few near
it (`crates/lur_scene/src/lamps.rs`, `lamp_light` in `common.wgsl`), with a half-Lambert
falloff so a wall under a lamp is dim rather than black.

A lamp is light and nothing else. The fitting it hangs from is voxels in
whatever structure holds it, and giving that fitting a material with `glow`
is what makes the lamp itself look lit.

Most night light needs no `lamp` event. A material with `casts` (candles,
lanterns, lit windows, glass-ears; library/README.md) lights its surroundings
after dark wherever a placed structure holds it: `crates/lur_world/src/world/glow.rs` finds
those voxels when the world is built and leaves one light for each cluster,
skipping any within 3 m of a `lamp` event's and any building that has stood
empty 30 years. Lights lit only after dark fade in between 210 and 150 m.
Flames waver, and the ones with a `halo` glow in the air, more in mist. A
structure with a `beacon` (`lighthouse`, `gannet_light`) turns a beam over the
land and water, seen from 3 km off; an abandoned one is dark. City-kit
buildings (Rib Town, Vila Azul) are not placed structures, so their windows
throw no light yet.

## Platforms

Nothing else in this engine moves a piece of the world. Terrain is meshed in
chunks and a chunk that changed has to be remeshed, which is fine for digging
one voxel and hopeless for a lift that climbs eleven metres in under two
seconds. So a platform is not terrain. It is a rigid box of voxels with a
position of its own, drawn as a model instance the way the kayak and the bike
are, and made solid by handing the store a slab (`world::store::Slab`).
Everything that moves asks the store what is solid, so the player, the bots,
the animals and anything shot collide with a platform without knowing
platforms exist.

### Doors

A door is a platform, a leaf whose path runs sideways on a `near` trigger,
and no world has to write one down. In a structure's shape a door is a box of
`door_*` material; the loader finds every such box in the shapes the
chronicle placed and makes a plate of it, the generator leaves those voxels out so the doorway is
an opening, and the leaf stands in it and slides aside for whoever comes.
Hemlow has 14 and Lowmouth 39, found rather than authored.

Two things in the stepping are what make a plate read as a door rather than
as a lift lying on its side. `near` measures from where the plate sits at
**home** and not from where the leaf now is. Measured from the leaf, the
body that called it would fall out of range the moment it moved, the door
would shut on them, which puts them back in range, and it would chatter in
the doorway instead of opening. And at the far end of its path a `near` plate **holds**
while it is still called, where a lift comes back whether or not its rider
got off.

A door on a ruin stays terrain, because a ruin's door does not open.

A leaf is painted as a leaf. The tread-and-rim scheme that makes a lift read
as a plate from above is about a top face, and a door is only ever seen
edge-on: on a leaf one voxel thick every cell is a rim cell, so the whole top
row would go dark and every door would wear a cap. A plate taller than it is thick gets
a frame round its face instead, which is what a door has anyway.

A world states them in `world.json` (`crates/lur_play/src/platforms.rs`):

```json
"platforms": [{
  "name": "lift_left",
  "at": [120.5, 88.0], "up": 0.0, "size": [3.0, 0.5, 3.0],
  "path": [[0, 10.5, 0]], "speed": 3.5, "wait": 2.0, "trigger": "stand",
  "material": "iron_plate", "colour": [122, 128, 136]
}]
```

`at` and `up` put its top surface at home, `up` measured from the floor the
world's own spawn point stands on -- the same datum nav nodes and pickup pads
use. `path` is where it goes from there, as offsets in metres: it travels the
list in order and comes back the same way, so one entry is the usual lift and
several are a patrol. `trigger` says what sets it off:

- `stand`: a body on it. It climbs, waits `wait` seconds at the far end,
  comes back, and then stays home until somebody stands on it again.
- `near`: a body within `near_m`. A door, or a bridge that lays itself.
- `loop`: never stops.

`material` is what it is solid as, so a pan of slag carries its `hurt`
wherever it goes; rock when left out. `colour` is how it is drawn, because a
model is flat colours rather than textures -- the top face is drawn lighter
and the rim darker, which is what makes a plate read as a plate.

A platform glides: it is drawn and collided where it really is, not where the
grid would put it. Collision is still voxels, since that is what every body
in the game asks about, so the slab handed to the store is the box rounded
*inward* -- only the cells wholly inside the plate are solid. A platform is
then never solid anywhere it is not drawn, which is the error that matters:
an invisible lip you walk into, or a rider's feet swallowed by the floor they
are standing on. The other way round costs at most a quarter metre of plate
edge, and only in flight, because waypoints sit on the grid and a platform at
rest collides exactly as it is drawn.

Riders are carried, not pushed: whoever is standing on one is moved by the
plate's own movement and set down on its surface, their previous position
moved too so they are not drawn trailing behind. A sideways carry nudges
rather than places, so a platform cannot post anybody into a wall, and a body
on its way up is moved without being set down, so a lift does not undo a
jump. The player and the bots ride. Animals do not, and nor does anything a
mode moves itself, such as the bike.

A platform does not turn, and it is at most eight metres across in each
direction, because a model is a 32-voxel grid. The bots ride one they happen
to be standing on but do not route over it.

Jadewater has one: the Choir ferry, a
raft of coral lacquer that crosses the channel between the two islands under
the sea torii, five metres by three and a metre over the water. It is a
`loop`, so it runs whether anybody is aboard or not, which is what a ferry on
a route does.

A platform can be drawn as a library structure instead of a plain plate:
`"model": "bb_ferry_skiff"` draws that structure (32 voxels each way at
most, centred over the plate, each material in its calm base colour) and
`model_drop` sets how many metres its bottom hangs below the plate, so a
hull sits under a deck. Only the plate is solid. `"floats": true` lowers the
whole path with the tide, so a ferry stated at high water stays on the water
at low; `"absolute": true` gives `up` as metres above the world's floor
instead of above the spawn floor, which is what a thing on the sea knows. The
`tide` trigger moves a plate along its path with the tide itself, home at low
water and the far end at high. Bonebight has both: the chain ferry, a
cedar-roofed skiff on a `loop` that floats, and fifteen drift-bells on
`tide`, jellies that rest on the water at low tide and lift a few feet clear
of it as the tide comes in.

The headless report has a `platforms` key -- where each one is, how far it
has travelled and how often it has been called -- because a lift that never
moved and a lift that worked perfectly look the same in a screenshot.

## Portals

A portal is a standing cylinder that does something to a body whose feet are
inside it: a teleporter that puts you somewhere else facing a new way, or a
pad that throws you. Both are the same shape of thing, so they are one list
(`crates/lur_play/src/portals.rs`):

```json
"portals": [
  {"name": "pit", "at": [110.0, 92.0], "up": 0.0, "to": "gallery", "both": true},
  {"name": "gallery", "at": [148.0, 60.0], "up": 11.0, "bearing": 180},
  {"name": "kick", "at": [96.0, 40.0], "up": 0.0, "push": [0, 6.7, 0]}
]
```

`at` and `up` place the foot of it, `up` measured from the same floor
everything else a world states a height for is measured from. `to` names the
portal a body is sent to. `bearing` is the portal's exit direction: the way
a body faces coming out of it, degrees clockwise from north, with its level
speed pointed the same way, so a teleporter you run into at full tilt puts you
out running. Leave it out and the portal faces arrivals the most open way, as
measured from the voxels round it, so nobody lands facing a wall. `push` is
metres a second: the vertical part replaces what the body had, which is what
makes a jump pad a jump pad, and the level part is added.

A portal that is only a destination needs no `to`. `both: true` on the sending
end makes the pair two-way, the far end sending back to it. A portal acts on
a body as it steps in, not while it stands there, so arriving on a two-way
pad does not bounce you back; you have to step off and on again. Bots learn a
way from the nav links, which the arena importer writes in both directions
for a two-way pair; a hand-edited world needs the return link as well. The
player and the bots both go through; the `portals` key in the headless report
counts how often each was used, since a teleporter nobody can reach looks
exactly like one that works.

## Worlds and the library

The game loads a world from `worlds/<name>/` (default `glassfall` for a run
with no `--world`, `uberworld` on a fresh launch screen; `--world
NAME` or L in the game picks another, `--world random` a noise-generated
island). It also looks in `local/worlds/<name>/`, which git ignores, for
worlds you keep to yourself; a name in both plays the one in `worlds/`. The
random island shows in the world list only when a `local/worlds/random/`
folder exists. A world that fails to build doesn't start: the game returns
to the title screen with a note, and the console has the reason (or run
`--world NAME --validate`).

`--world zoo` is not a place but a bench: every library creature in a pen of
its own, each age and sex held at one activity and each display played over
and over, for checking models, rigs and behaviour up close. PageDown and
PageUp go from pen to pen; `VG_ZOO=deer` pens only the deer family. See
docs/CREATURES.md, "The zoo".

A world is a short story (`story.md`), a chronicle of dated events
derived from it (`chronicle.json`) and a settings file (`world.json`). At
startup the events run oldest first as processes over 1 m world-wide maps
(`crates/lur_world/src/world/chronicle/`, one file per event kind in `events/`): landmass,
volcano, ash fall, impact, river and avulsion, deposits, settlements, single
structures, abandonment, fire, regions, paths, spires (sea stacks, hoodoos and
the like, one or a field of them), canyons, mesas (buttes, spires, fins),
routed lines and the settlements laid out on them (see below), and a
dirt-bike track with berms and jumps. Lakes and rivers get their final shape
and level (`settle_water`) before each settlement event (a town, road, path,
placed bridge and the like) that has other events before it, so settlement is
built on the settled water, and once more after the last event
(docs/TOWNS.md, "Settled water"). Then each cell gets the highest-priority biome whose rules match.
Where two biomes meet, each one's ground reaches a few metres across the line
(its `fringe`, 3 m by default), so the edge breaks into interlocking patches
rather than a clean boundary and the grass growing on the ground fringes with
it; a biome with `"fringe": 0` keeps a hard edge and is never mixed into its
neighbours (a ploughed field, a burn scar, a paved square, a salt pan), and
shores and river banks never feather. `VOXEL_FRINGE=0` turns it off for
comparisons. Then plants and natural features are placed by the biomes' placement rules
(`crates/lur_world/src/world/flora.rs`), and the chunk generator reads the result: terrain,
buried layers, structures (rotated, decayed by age with a gravity pass so no
piece hangs in the air, mossed, buried by later silt) and trees.

Before the plants go in, the world measures what each 4 m patch of ground
offers a plant (`crates/lur_world/src/world/site.rs`): how wet it is, its soil, warmth,
exposure, cold, rock, disturbance and shade. A world with `"plants": "v2"` in
its world.json puts each plant on the ground its `site` block says it suits,
tallest first, each layer shading the next, with border zones, stand
structure and optional fill from the world's own plant pool; without it the
biomes' lists are placed in order. The same fields make grass lusher or drier
in every world, whatever its placement. `--site-report` prints the fields by
biome and how well each plant's ground suits it. docs/PLANTS.md is the full
account, including the `VG_PLANTS`, `VG_BORDER`, `VG_FILL`, `VG_STANDS` and
`VG_LUSH` comparison switches.

Everything a world uses comes from the shared `library/`, one JSON file per
entry: materials with texture recipes, plants, structures written as shape
programs, creatures (a model program plus a behaviour), and biomes. Entries
are data that choose among behaviours written in Rust (texture patterns, tree
forms, placement rules, movement styles, processes). The worldgen skill in
`.claude/skills/worldgen/` is the procedure for making a world from a premise
with Claude Code, and its `reference.md` lists every format and behaviour.

```bash
cargo run --release -- --validate
cargo run --release -- --gazetteer
cargo run --release -- --map shots/map.png
```

`--validate` checks the library and the world; `--gazetteer` prints what each
event did, the points of interest, every built structure with its position,
peaks, a height table every 64 m and biome shares (with `VG_PROBE=x,z,step`
set it adds a close-up height grid round that point); `--map` draws biomes,
rivers, streets, buried items and the spawn from above, with the roofs of town
buildings and structures and the decks of walkways in their own shapes and
colours (`crates/lur_world/src/world/atlas.rs`). A built structure under 3 pixels across, or a
natural one under 12 m, stays a dot, and a biome that colours its water tints
the sea. `VG_MAP_PX` sets the image's width (1024); the world's size in metres
is full resolution.

Voxels are u16, so a world, or an atlas, has room for 4077 library
materials. Each world gets its own ids at load
(`Library::assign_ids`). The materials a world reaches (`worldload::reach`:
any name in its world.json and chronicle.json, then in the plants, structures
and its own biomes those name; a biome is read with its `like` parents merged
in, so a list a child replaces reaches nothing, and another world's biome
never counts) keep the id their file asks for, materials without an
`id` take free ones, the grain copies of the world's woods take what is
left, and unreached materials get none. Saves name materials, not ids, so this
is safe; the renderer re-uploads its material map when a world installs new
ids.

`library/README.md` is how to work in the library and `library/CATALOGUE.md`
(generated by `python tools/libfmt.py --catalogue`) lists every entry and the
worlds that use it. `python tools/libfmt.py` keeps the JSON in one readable
form.

### Routes, kits and settlements

A line through a world (a road, a lane, a fence, a wall, a boardwalk, an
elevated bridge, a bored passage) is a polyline plus a kit. The kit
(`library/kits/*.json`) holds the cross-section: how wide the surface is and
what it is made of, what rails run along it, what posts repeat and how often,
whether it rides on a deck, what piers hold that deck up, and what it hands
over to where the ground falls away. Lines are drawn per voxel column, so
they take any angle, any length and any height; a bridge is not a structure
cut to a fixed length. `docs/ROUTES.md` is the full account.

Four events lay them down.

```json
{"year": -300, "event": "route", "cause": "the trunk road north to the ferry",
 "from": "ferry", "to": "crossroads", "kit": "highway_guard",
 "terms": {"grade": 0.09}}
```

`route` searches for its own line: climbing past the kit's grade, open water,
a cliff and ground an earlier event took all cost it distance, so the road
finds the pass and the footpath takes the dry side without the chronicle
naming either. `terms.wade` is the deepest water it will walk through rather
than bridge: under that a crossing is a ford, which is how Thornpan's trails
get across a delta in flood. Where the land falls more than 3 m below the grade it builds
the kit's `span` across the hole and puts piers under it.

`network` routes a set of links together. Each line laid makes its own ground
dearer, so the next link joins it at a junction rather than running alongside;
links are laid widest first, and where two meet both are trimmed back and the
crossing is aproned. Links that cross away from a node are aproned too, and a
kit's `max_span` now holds over open water as well as over gaps.

`ribbon` takes the polyline as given (`closed` for a ring, `meander` for a
line that wanders, `height` to hold it at a fixed height above sea level) and
is what a fence, a wall, a skywalk or an adit uses.

`watercourse` is the same search with water's idea of cost: only climbing is
paid for, so the channel runs where water would. `via` points hold it to the
geography a world is built round, and `branches` leave it for their own
mouths, which is how a delta is written: Thornpan's Spread and Lowmouth's
passes are both one event. What it cuts is registered as a river, so the
water settles into it and an `avulsion` can still break it out.

`canopy_town` is a network in the trees: it grows giant host trees where
it puts them, rings each trunk with a platform, strings walkways between
the platforms (the shortest set that joins them all, then a few loops) and
winds stairs up a few trunks from the ground. `docs/ROUTES.md`, "In the
trees", has the rules.

```json
{"year": 1880, "event": "canopy_town", "cause": "the treehouse town",
 "at": "centre", "radius": 90, "hosts": ["giant_redwood", "giant_douglas"],
 "count": 26, "spacing": 22, "ring": "tree_ring", "rail": "tree_rail",
 "walk": "cedar_walk", "stair": "tree_stair", "stairs": 3}
```

`village` lays out streets and builds on their frontages: `grid`, `radial`,
`organic` or `linear`, turned by `bearing` (a quarter turn suits a grid,
whose buildings then sit square to their street). Plots come off the street
edge at `setback`, every `spacing` m, alternating sides, on a square of ground
`plot` m either side; each building faces the street it is on and gets a path
from its door to the kerb. A `linear` plan wants its `bearing` along whatever
it is strung out on: Thornpan's Sedge runs down the spine of a sand island,
and a few degrees out puts the houses in the water. The `settlement` event
scatters houses in a disc instead, all facing the middle.

`town` grows a whole town or city from a centre, a radius and the roads
that come in from the country (`gates`): a core and districts round it, each
`grid`, `radial`, `maze`, `suburb`, `village` or `ribbon`; closed blocks of
terraces in the dense ones and houses in gardens elsewhere, drawn from their
footprints like an imported city; squares, churches, parks, a wall,
landmarks from the library; quays and bridges where there is water; and
fields laid off the roads with walls and hedges. It can stand the world's
own cottages on its plots (`houses`) and keep its market as a village green
(`green`), or stand on stilts over a swamp with boardwalks for streets
(`walkways`). What it is made of comes from a city kit's `town` section
(`old_town`, `harbor_town`, `cotswold_village`, `settler_village`, `cane_town`). The `fields` event lays the
same farmland in an outline with no town, off the roads already there.
`docs/TOWNS.md` has the rest, including how to replace a hand-placed
village with a town.

### Names and signs

A world can name its ground and write on it (`crates/lur_world/src/world/places.rs`).

An `area` event names a stretch of land, either a ragged circle (`at` and
`radius`) or an outline (`poly`). Walk far enough into one and its name fades
up in the bottom corner of the screen, holds a few seconds and then settles to
a dim line that stays while you are in it; it fades away as you leave. How far
in is `inside`, a tenth of the way across by default, and the name holds on
that far past the edge, so walking the boundary doesn't blink it. Areas may
overlap and nest, and the smallest one you are properly inside is the one you
are in, so a green inside a village inside a valley names the green. Not every
part of a map needs a name.

```json
{"year": 0, "event": "area", "cause": "the settlers' own name for the place",
 "name": "Skystone Village", "kind": "village", "at": "village", "radius": 95}
```

A `sign` event puts a board with a line or two on it in the world. The style
(`library/signs/`) decides the board's size and colours, the lettering and the
structure that holds it up: `timber_sign` and `painted_board` on posts,
`carved_stone` cut into a waist-high stone, `street_blade` on a galvanised
pole, `highway_board` on two steel legs, `iron_plate` bolted to a post. The
board and its letters are drawn as plates in world space
(`crates/lur_world/src/world/plates.rs`), not as voxels, so a 20 cm street blade reads as
clearly as the type in the menus; only the post is voxels. Lettering is set in
the game's own face, shrinks to fit the board, and `--validate` says so when a
sign's words come out too small to read.

```json
{"year": -150, "event": "sign", "cause": "the stage the settlers built",
 "at": [818, 646], "text": ["SKYSTONE", "LANDING"], "style": "timber_sign",
 "bearing": 90, "age": 40}
```

`bearing` is the way the front of the board looks, which is the direction a
reader stands in; `face` aims it at a place instead. Both the areas and the
signs are listed by `--gazetteer`. A world whose people don't write (Windbarrow)
has names and no signs.

### Glassfall

The default world: an old volcanic island, 1 km across, where something fell
from the sky. A crater with a glass floor in the eastern hills and fragments of
skystone strewn north-east, buried, with odd moss over each; a strangeness
around them (spiral pale pines, glass shrubs and spikes, pale hares that don't
flee, violet moths) that fades with distance. A settlers' village beside a
river that a flood moved 90 years ago, now ruins with a dry mill and a silted
floor, a landing stage and cart track on the east shore, the diggers' shed on
the crater rim. Three smaller pale glades, each about the size of the tarn,
where outlying fragments landed: a collectors' shed in the north one, a
timbered adit into the fault scarp in the south one, a plank hut in the
south-east one. A small tarn fills the summit crater. A prairie with snags where the western forest burned 40 years
ago. An old fault scarp crosses the southern woods, and a lava tube with two
collapsed skylights runs under the cone's eastern flank. Small finds lie about
to pick up: seashells on the beaches, mushrooms and pine cones in the woods,
pottery shards and the odd brass coin around the village, skystone chips in
the bloom. Two things nobody explains: a stone doorway standing alone on the
prairie, and the surveyor's last camp on the north slope, his instrument aimed
out to sea.

The woods carry their dead and young: standing snags and broken ones, stumps,
fallen trunks with snapped limbs, mossy logs, maple and fir saplings, and
patches of huckleberry and thimbleberry under the ferns.

A kelp forest grows on the reef shelf 3 to 16 m down within 70 m of the
coast, kelp stipes from bed to surface with a floating canopy, herring, the
odd manta ray and sea turtle. Redwood groves stand in the lowland woods and on
the floodplain. Boar live in the woods, capybara on the river banks, feral
horses on the prairie, tortoises round the village, and sea turtles haul out
on the beaches. Herons walk, wade and fly off on slow wings. Harbour seals and
sea lions haul out on the coast (they dive and swim off when startled, and
climb back out), puffins and cormorants nest on the basalt, geese and mallards
keep to the shallows and the shore, woodpeckers to the woods, bees to the
fireweed and heather, dragonflies to the floodplain. Walkers go to the river
to drink. The story is in `worlds/glassfall/story.md`.

The warm reef (`coral_reef` at year -6000) runs along the north coast between the
volcano and the strewn field: the old volcano breathes warm water into the sea there, so coral
grows where the cold coast only grows kelp, and toward the strewn field it turns to glass
(`glass_reef`). So that it is deep enough to dive, the bed falls away from the shore to 4 m,
the crest is 4.5 m down, the drop-off 11 m and the wall's foot 23 m, a metre off the floor of
the world. The surveyor's launch lies on the reef and a trading ship below the wall. The kelp
forests have rockfish, kelp perch, sea otters, and cormorants and puffins that dive after fish.

Glassfall gained ten small works that fill in the settlers' story. At the
workings on the crater rim stand the diggers' timber derrick over its shaft
(`crater_derrick`) and, in North Glade, an open sorting shed
(`sorting_trestle`) and a ring of rope-and-stake markers round the buried
fragment (`fragment_stakes`). The surveyor left a whitewashed pillar
(`trig_pillar`) near his camp. In and around the village are the ruined
furnace house (`skystone_furnace`), a weir across the dry old river bed
(`mill_weir`), a sheep fold (`stone_fold`) and the graves (`settler_graves`)
near the chapel. A hand crane (`landing_crane`) stands inland of the landing
stage, and a line of worn flags runs through the lone doorway on the Burnt
Slope (`doorway_flags`).

### Redrock

`--world redrock`. A red-rock high desert (Utah, northern Arizona, a little of
north-east California) on an island in a falling reservoir, 1.5 km across. It
climbs north in a staircase: lake flats with banded clay badlands and
petrified logs, the sandy desert bench, the Red Cliffs, a pinyon-juniper
bench, the White Cliffs with a hoodoo amphitheatre cut into them, and a
plateau of ponderosa pine with grass parks, a burned strip gone to prairie,
and a black cinder cone with an ice-cave lava tube. The rock is laid in
formations (`strata`) whose bands pinch and swell across the map
(`strata_swell`), so every cliff, butte and canyon wall shows the same bands
at slightly different heights; the old water marks stay level
(`strata_level`). Canyon benches wander in height and width (canyon
`irregular`), and cliff tops are weathered (`erode_rims` with `joints`): a
hard lip notched along joints. Two reefs (`reef`), the Comb in the south-east
and a smaller one west of the Gathering, are tilted ridges where the beds bend
up along a fold, each with a few cracks through the crest that a walker can
climb. A coral-pink dune field (`dunes`, biome `coral_dunes`) covers the
south-west corner.

Sorrel Canyon cuts the whole country north to south, slotting through the Red
Cliffs and drowning at its mouth, with cottonwoods and a river on its floor
and the canyon people's granaries in an alcove in its west wall. A 1929 steel
arch bridge carries the highway over it. The highway runs along the foot of
the Red Cliffs a third of the way down the map, from a barricade at the lip of the
washout in the west, where a 1983 flood cut the road away, to a ferry landing
in the east; Pruitt's
filling station stands beside it (the spawn), with a dirt-bike course behind
(banked turns, rollers, a double and two tabletops). East of the canyon stand
a row of fins with a great window worn through one, Sentinel Butte and a
pair of spires, and round them arch country: more fins, each with an opening
carved through it (`window_*` structures placed across a `mesa` fin): the
Lone Arch, Needle Window, the Spectacles, low spans and high windows. In the south-west corner is Harlow, an 1880s silver camp abandoned in
1893: false-fronted main street, stone assay office, stamp mill and tailings,
a timber headframe and the uranium men's steel one, each over an open shaft, an adit into Harlow Mesa,
a cemetery. Bitterwater's stone chapel stands at the lake's edge again now
the water has dropped. Two things nobody explains: a level pale band at the
same height on every cliff high enough to carry it, and a ring of eleven
hoodoos on the open desert far from any cliff.

Prickly pear, cholla, agave, ocotillo and the odd saguaro grow on the desert
bench; some agaves and yuccas carry flower stalks (sprites that don't move in
the wind), and the junipers are low, twisted and many-trunked. The ponderosa
forest floor is brown needle duff with tan bunchgrass. Ocotillo flowers only in spring (`flower_seasons`), so in Redrock's
default summer it shows bare canes. Desert tortoises and javelina live on the
bench, condors fly over the cliffs, feral burros roam round Harlow, and
mustangs and sandhill cranes graze the high meadows. Geese, mallards and a
swan are on the reservoir, acorn woodpeckers and flickers in the pines,
dragonflies and meadowhawks in the canyon. The story is in
`worlds/redrock/story.md`; its chronicle is edited as JSON.

Ten structures were added to Redrock. At Harlow there is a decayed stone jail
(`harlow_jail`), a tram trestle running east from the adit
(`adit_tram_trestle`), a powder magazine out on the flats (`powder_magazine`)
and a claim cairn on the mesa slope (`claim_cairn`). The Pruitts' trailer
(`pruitt_trailer`) and the bike riders' ramada (`riders_ramada`) sit near the
station and the course. Down at the lake, a staff gauge (`lake_staff_gauge`)
stands in the shallows at the ferry landing and a ruined roadside zoo
(`menagerie_cages`) overlooks the water on the headland beside it. A sheep dip
(`sheep_dip_vat`) stands near the Gathering, and a kiva (`canyon_kiva`) is
sunk into the Sorrel Canyon floor near the granaries.

### Jadewater

`--world jadewater`. Tower karst after Guilin and Ha Long Bay, 1 km across,
built for gliding and climbing. The towers are volumes (`tower` event), so
they are columns (`column` 1: an outline that keeps its shape up the tower,
with slight overhangs), fluted deep top to foot, and end in domes and knobs; their tops are forested and vine curtains hang from every
lip and ledge. The north is land to the world's edge (no coast): the north-west is bamboo country (golden and giant bamboo you
push through, the culms are passable, with pandas in it) where the Old Wall
used to stand; the Lantern Well still stands in its own hill there, a raised
cenote whose stream runs to the Jade River, and the Deep Eye sends a second
stream to it. The north-east is banyan jungle round the Stair Rock (872,128),
a giant pillar 200 m across with Ladderstone on top: a `town` event in the
Order's style (`library/cities/jadewater.json`, temple-style halls and
houses, a pagoda and bell house as landmarks) climbing five terraces with
ragged eroded edges, a stair down the
face, and a tall column beside it. The Lantern Way (`network`, kit
`lantern_way`) runs from its foot south-west to the temple, with stone
lanterns along it and a wayside temple at (560,356). South of all this
is a strip of banyan jungle, then a shallow turquoise
lagoon (a 3 m shelf of white lime sand, `shelf`) with about a hundred free
towers standing in it. Between the towers the lime mud banked up until it
stood out of the water and grew over (`deposit` domes with a `depth`): low
green hills with white beaches, so the east and south of the world reads as a
bay with headlands and winding inlets rather than open sea round a field of
islands. The sheltered shallows along those shores are eelgrass meadows. The stone is one khaki-grey limestone with darker
streaks (`karst_tower`, no bands; about a quarter of the towers in
`karst_tower_dark`) with moss painted over it in patches (the material's
`moss`, drawn flat by the terrain shader), and one tower in twelve wrapped
entirely in vines. Banyans, figs and small wind-twisted pines grow on top and
banyans out of the ledges. The lagoon towers stand on sand
beaches and bars with fallen blocks round their feet, and green turtles swim
over the sand. The lagoon is jade-turquoise and the cenotes a deeper green
(world and biome `water` colours). 

The Lantern Well is an 80 m sinkhole in the biggest block of the Wall, flooded
at the bottom, with giant lily pads you can stand on and an undercut overhang
at the waterline whose ceiling glows cyan. A lit passage runs from it
(spawn-side entrance near 256,280). Four smaller cenotes sit in
limestone humps in the jungle, each with lilies and a lit overhang. More
passages go straight through lagoon towers, and half the big lagoon towers
have a sea cave cut through at the waterline.

The Order of the Lantern's temple (hall, pagoda, bell house, glowing stone
lanterns, rows of little statues) is in the jungle south of the Wall, reached
up a torii avenue from the spawn. Their coral-red rope bridges, the Red Way,
run out over the lagoon on six
towers levelled to one height (start near 560,760). About two dozen more rope
bridges hang between lagoon towers at all heights, each landing in a tunnel
that crosses the tower to a doorway on its far side. The Order also left a
pagoda, bell house and shrine
on others, two great torii standing in the sea, and ruined shrines, stone
stupas, pavilions and lanterns through the jungle, beaches and tower tops.
Kite rays, jade-backed and spotted with cyan light, fly round the towers;
serow live on the ledges, boar and deer in the jungle, mantas and turtles in
the lagoon. Three things nobody explains: the cave light, which lays down
stone; the rays that swim in air; and the Choir, seven identical towers in a
ring round a blue hole east of the temple (835,790).

The story is in `worlds/jadewater/story.md`; its chronicle is edited as
JSON.

Two reefs sit at the end of `chronicle.json`: the atoll off the spawn beach in the south-west (144 m across, four motu, one pass) and the Deep Eye, a `cenote` in a karst hill in the
bamboo country at (560, 190) with its water at 41.8 m and 29 m of it, coral on its floor.

Ten buildings and workings were added to Jadewater's story. Around the temple
stand the gate hall `avenue_gatehouse` at the avenue's foot, the
`monks_cell_range` east of the hall, and the `lacquer_works` and
`celadon_climbing_kiln` to the south-east and south-west, with a
`scripture_stele` and a tiled `avenue_rest_shelter` beside the torii avenue.
In the jungle country a `cenote_shaduf` hangs over the rim of a cenote at
(395,456) and a `bamboo_cutters_hut` stands in the bamboo east of the Wall.
Out on the water there is a stilted `choir_watch_hut` by the Choir at
(800,830) and a stone `tidal_fish_weir` in the shallows off the temple shore
at (320,775).

### Hemlow

`--world hemlow`. A Cotswold wool village on a midsummer evening, 1 km
across. It is the only world that sets `start_hour` (17.6), so it opens in low
gold light. The land is honey oolite (`strata`), ending in the east in Hemlow
Edge, a 26 m scarp with combes cut back into it and a beech hanger on its face.
The Hem rises in Hemmere, a shallow peat-bedded lake with two islets in the
west, ringed by the Wisp Moss (peat pools, reedmace, willow scrub, dead
alders, heather), and runs east down a soft grassy valley (`vale`) past
Hemlow Knap, over the Edge at Lantern Spout into a plunge pool, and across the
vale to the sea. You can walk in behind the fall (the curtain is passable)
into Lantern Hole, a branching cave of dark wet rock running back under the
wood: patches of glow-worms on the roof, two side branches each ending in a
chamber (the north one, the Lantern Room, toward the Hob Stones), and now
and then stalactites, stalagmites and a column.

The village is thirteen buildings of honey stone on the top of the Knap: a
wool church with a battlemented tower, the Hob and Lantern inn, a tithe barn
with two cart porches, a dovecote, a terrace of three cottages, houses and
cottages under stone slates or thatch round a green with a market cross, a
cobbled lane down to the mill and a three-arched packhorse bridge. Every
window has a lamp in it (`lamplit_glass` glows). The Knap and the valley are
hay meadow (`wildflower_grass`, which grows flowers thicker than prairie
grass) with dry-stone walls, elders and roses. Everything else is the
Hollins, an oak and beech wood that turns faerie toward the Hob Stones, a
ring of standing stones in a clearing to the north (470,210): gold maples,
wisteria trees, blossom vines, pale birch, glassbloom, mossback deer, faerie
horses (lilac here), moss bears, sky rays and a few giant firs. Trails lead
to a woodcutter's hut with its log pile, a wise woman's cottage with bee
skeps and herb beds, a smouldering charcoal clamp, and an empty cottage gone
to ruin. Blinking fireflies, lantern moths, barn and tawny owls (and, rarely,
a great horned owl, which also turns up in Glassfall's and Redrock's
forests), hedgehogs, kingfishers on the Hem, and marsh lights pulsing over
the bog after sunset. Hag stones (pebbles with a hole) turn up along the river and round
the stones.

The story is in `worlds/hemlow/story.md`; its library entries are
edited as JSON.

Hemlow gains ten small workings and markers. At Abbey Quarry there is a lime
kiln (`lime_kiln`) and a treadwheel crane on the lip (`treadwheel_crane`),
with the abbey's spring house up the brook (`conduit_house`) and a monks'
sluice below the fishponds (`fishpond_hatch`). The lych gate (`lych_gate`)
stands in Hemlow churchyard just east of the church. A shepherd's hut
(`shepherds_hut`) stands by the Chepworth Down dew pond, and a holed stone
(`holed_stone`) stands on the Pucklands. Hob's Door has a milk stone before it
(`milk_stone`), a stack of dried peat (`peat_stack`) sits on the Wisp Moss
shore, and the loggers' steam donkey (`donkey_engine`) stands by the Loftwood
camp.

### Lowmouth

`--world lowmouth`. A bayou delta 1.4 km across where the river changed course
a century ago and the old lobe sank. About half the map is under water, most
of it a metre or so deep: you wade the sawgrass and paddle everything else.
The land is a delta island in a shallow sound (`landmass` with a 1.4 m
`shelf`), cut by the Marrow's old course (now a silted channel, by `avulsion`)
and its new one to the south-east, with four areas let down under the sea by
`subside` (the bay over the old parish, the cypress swamp, the sawgrass flats,
the mangrove mouth) and three bayous joining them (`bayou`).

Places: Theriot's landing on the new river (the spawn), the shell levee road
past the sugar house ruin and the pump house to the crossroads, the cane and
the burned cane field north of it; Lowmouth, a stilt town where the old
channel leaves the swamp (about forty houses and camps on posts along a grid
of boardwalks, the Big Bridge, the north bridge and a little bridge over the
channel, net sheds, houseboats), every boardwalk high enough to paddle under;
the back swamp of bald cypress and tupelo standing in tea-coloured water with
knees, Spanish moss and hyacinth mats; the ghost forest of dead cypress on the
bay's north shore; St. Anne's tower, fifteen sunken houses and tombs in the bay; the
trembling prairie (Hemlow's Wisp Moss, marsh lights and all) between the
rivers; the sawgrass flats with palm and oak hammocks and the grandmother
bottle tree; the red mangroves of the new mouth on their prop roots
(`mangrove` form) with the sunk shrimp boat; and the chenier on the south
point with live oaks, the parish tombs and the light.

More places: Mire, a cane town in the middle of the cane fields (a `town`
event): two dozen board cottages on piers in rows along a crossroads of dirt
streets, a store, a chapel and a school, a filling station where its street
meets the levee road, and dirt trails out through the cane; dirt trails linking the sugar house, the landing, the mound grounds,
the woods east of the river, the east hammocks and the chenier; the sugar house's brick quarters, cistern and lone walls; the Bird Mound,
a 12 m effigy mound with spread wings on the central plain (`earthwork`), and
the low half rings east of it; Mother Ruth's camp deep in the swamp among
bottle trees; Fort St. Jean, a brick half-moon fort on the west shore; the
Bon Temps oil platform out in the Gulf; duck blinds in the sawgrass; a sunk
cane barge on the new river; fishing camps on the mangrove keys; and the
empty Broussard place on the chenier. Sawgrass, cattails, palmetto and sugar
cane are sprites (no collision, so the kayak slides through the reeds). The
sheltered shallows are eelgrass meadows, grass growing under the water the way
it grows over it (material `underwater`), and lily pads lie in patches on the
water over them and through the swamp, the drowned parish and the ghost forest
(material `floating`).

Animals: alligators in the fresh water and crocodiles in the brackish mouth,
basking on the banks (`haulout`) and lying awash in the water (`school` with
`awash` and `shallows`), and very rarely Old Pale, a white alligator half
again as long; great egrets, roseate spoonbills, anhingas, brown pelicans,
herons, cranes, nutria, deer and hogs, coyotes and, very rarely, a bear,
catfish and gar in the channels.

Its strangeness keeps to the crossroads and the drowned parish, and comes and
goes with `place` `when`: a juke joint stands on the empty corner lot from
midnight to three, chalk and candles appear at the crossing after dark, a
tall man in a hat stands there after dark but only while you are more than
70 m away, the drowned houses show lamplight at night, and the steamer lost in
the flood is out on the bay at night, seen only from more than 150 m.

The world sets `water` `still` (no shore foam, a dim reflection, murky), and
its materials leave out `id`. The story is in `worlds/lowmouth/story.md`;
its chronicle is edited as JSON, and `make_spurs.py` rebuilds the stilt
houses' walks to the boardwalks in place.

Ten structures were added to Lowmouth. Along the levee road are a whitewashed
saint's niche (`wayside_saint_niche`), a mule barn behind the sugar house
(`mule_barn`) and a hog trap in the bottomland (`hog_catch_pen`). A moonshine
still (`bootleg_still`) hides on posts in the back swamp, and
cormorant-whitened dead cypress (`cormorant_snags`) stand in the ghost forest.
The state's dig camp (`mound_dig_camp`) is at the Bird Mound. On the chenier
is an oyster shucking shed with a shell heap (`oyster_shucking_shed`), and at
the new mouth a shrimp drying floor (`shrimp_drying_floor`) and a pile beacon
(`pass_beacon`). The roofless packet landing where the Belle Marrow tied up
(`packet_landing_ruin`) stands out in the drowned parish's bay.

### Windbarrow

Neolithic chalk downland under a golden feathergrass, 1.5 km across and with
no coast: the landmass radius is far larger than the world and a world-wide
`deposit` dome lifts the whole block clear of the sea, so every cell is land
and the only water is one river and one salt lake. The Narrow rises in the
north, runs south-west down a wide shallow vale and ends in Saltmere, a lake
with no outlet ringed in salt crust. Down the east runs the Barrow Edge, a
20 m chalk scarp broken by nine dry combes so it reads as bays and noses
rather than one wall; two bands of flint make a level line along its face.
East of it is the Flint Down, thin grass over rubble, with the diggers' open
pits (short shallow `canyon`s) and a summer camp.

The people are there and the fires are lit: Durn, eleven round houses of
limewashed daub under deep conical straw roofs with a longhouse, granaries on
posts, hazel stock pens and drying racks, on the bank of the meandering Narrow, with
one enormous oak (`mother_oak`) on the rise above it; Crest,
seven houses in the lee of a ridge; barley plots behind hurdles. Trails a
foot and a half wide run between them along the ridges, with posts carrying a
horse skull where they part. Twenty-two kurgans (`deposit` domes) stand in three
loose knots along the barrow ridge with chalk kerbs and ochred oak posts, the
largest 34 m across;
the Long Barrow (an `earthwork` ridge) is older and open, its closing slab
pushed aside. On a hill west of them the Tepe: twelve carved T-pillars and two
taller ones in a chalk bench wall, raised by people the villages cannot
account for.

Trees are scarce: willow and alder along the river, small stands of birch and
alder in the damp valley bottoms, and single hawthorns and junipers elsewhere.
Exactly one great oak grows, planted by giving it a 9 m `region` of its own and
a `lone` spacing wider than that region.

Five more places hold the quarters the villages do not use: a frost hollow in
the northern downs where the grass is rimed white at any hour, the Bone Downs
east of the flint pits where the chalk gives mammoth bone instead of flint, the
Skate Pillar standing alone on the northern crest (the tallest of the Tepe's
stones, carved with a skate), a turf maze 84 m across cut to the white chalk on
the empty southern downs, and the bone house at the summer camp: eight skulls
for a footing, ribs for rafters, hides over them and five pairs of tusks arching
clear of the roof. A trail runs out to each, and each has a post to find it by.

Animals: Przewalski's horses, saiga, mammoth and wolf on the open grass, a
sabretooth now and then, eagles over the scarp, marmots in the rubble, cave
bears at the mouths of the caves, two herds of aurochs in the valley bottoms and
nowhere else, and wind skates, straw-pale rays that ride the wind over the awns
(`undulate`), with a sky manta ten times the size passing high over now and
then. After dark, corpse candles drift between the barrows on the `drift`
movement (a slower `flutter`).

Three things it does not account for: air comes steadily out of the Long
Barrow's mouth in all weathers and the grass round the forecourt is combed
flat; one kurgan is green when the field is gold and has nothing under it; the
cat and the bear carved on the Tepe's central pillars are animals nobody has
seen, and the same long-toothed cat is scratched, much more recently, on a
block at the mouth of the Gape.

A dry cave system in the chalk runs east from the head of the Gape with two
mouths and four daylight shafts; `cave_chalk` carries a low `glow` so the
passages are walkable without a light. The bone beds and the scratched block
stand at its mouths.

The story is in `worlds/windbarrow/story.md`; its chronicle is edited as
JSON.

Ten working places now fill out the country. Durn has a threshing floor on its
dry side (`threshing_floor`) and tanning pits downwind by the river
(`tanning_pits`). The Tepe has an ochre grinding floor
(`ochre_grinding_stones`), and the sledge and rollers left on the slope where
the thirteenth pillar stopped (`drag_sledge_rollers`). On the barrow ridge
stands a bier stage for laying out the dead (`bier_platform`). Out on the
Flint Down is a flint mine shaft near the pits (`flint_shaft_mouth`), with an
ivory cache on the Bone Downs (`ivory_cache`), and the salt-boilers' works
(`brine_boiling_hearth`) sits on Saltmere's north shore. A herders' lookout
(`herd_watch_stand`) crowns the White Horse hill, and a clay-and-straw yard
(`dewpond_clay_yard`) waits beside the dew pond.

### Thornpan

An inland delta in dry country, 1.5 km across: clear floodwater fanning out of
a rift trough into golden savanna, bleached salt pans and granite kopjes. The
engine has one water level, so here the sea **is** the flood: sea level 20 m,
`shelf` 2, the savanna rolling between 30 and 70 m, and the water pale and
moving rather than Lowmouth's still murk. Four fifths of the water in the world
is 35 cm deep, which is the whole look of the place -- a sheet you wade and see
the sand through.

The Thorn comes in at the north-east corner, runs south-west down a `vale` in
the trough between two short facing `escarpment`s (the Narrows), and ends in
the Spread: a `subside` that lets 585,000 m2 down to within half a metre of the
water with half of it standing as sand islands, cut by an `avulsion` and three
`bayou` channels and holding two pools deep enough for the hippo. Nothing
drains out of the world: the channels stop in the fan. South-west of it the
White Pans are the floor of a lake that is long gone -- a second `subside`,
then a `deposit` dome of salt that builds back up out of the water so you walk
on the pan with the sheet only at its rim.

The seven Stacks are granite `deposit` domes 12 to 26 m high with
`granite_stack` boulders scattered round and on them, and they are what the
long view stacks against. Lamp Kopje, the tallest, carries the Lamp: a ruined
round tower facing out over the pans.

The strangeness is one idea in three places, and the `strata` carry it: a 1.1 m
band of `barnacle_crust` at 45.4 m runs across every rock face in the country,
twenty-five metres over the highest the flood has ever reached. There are four
sea-going hulls (`wreck_ribs`, `careened_hull`) in the reeds and on the salt,
the Lamp was built to light a coast, and at the hour before sunset two more
hulls stand in open water on the pans -- `place` with
`when: {"far": 320, "hours": [16.4, 19]}`, so they are there until you walk at
them.

Three villages of daub and thatch: Sedge on the biggest island in the fan with
its mokoro drawn up and a flood post at the landing, Longwater upstream on the
open bank with the cattle, and Barnacle Camp beside the broken hull. The
baobabs are buildings as much as trees -- `hollow_baobab` (the council tree,
benches and a hearth inside), `baobab_cistern` (sealed with clay, kept full of
water, pegs up the outside) and `baobab_tomb` (closed with a slab) -- and the
Ringstone, a dry-stone enclosure on Lamp Kopje, is the work of people who were
gone before the present ones came. The carmine bee-eaters nest in a cut bank
(`bee_bank`) on a bend of the upper river.

The upper river is the world's one hard contrast: closed gallery forest of figs
and vines on the shaded north-west bank (region `green_bank`), open meadow on
the other, forty metres of water between them.

Its own library entries: materials `savanna_grass`, `granite`, `baobab_bark`,
`acacia_leaf`, `barnacle_crust`; plants `baobab`, `dead_baobab`, `acacia`,
`mopane`; creatures `hippo`, `giraffe`, `lechwe`, `wildebeest`, `warthog`,
`bee_eater`, `vulture`; structures `hollow_baobab`,
`baobab_cistern`, `baobab_tomb`, `granite_stack`, `termite_mound`, `mokoro`,
`flood_post`, `bee_bank`, `wreck_ribs`, `careened_hull`, `lamp_tower`,
`ring_wall`; biomes `golden_savanna`, `flood_meadow`, `palm_island`,
`kopje_rock`, `gallery_forest`, `pan_floor`, `delta_shallows`. It places
elephant, lion, zebra and water buffalo, and the herds are groups of up to 30.

The kopjes' bare rock is asked for by name, not by slope: the seven `region`
events all carry the name `stacks` (one mask, since `region_id` reuses the id
for a name), and `kopje_rock` has `"region": "stacks"` in its rules. Chosen by
slope alone, half the country would be granite.

Two limits of the shape ops: the `disc` op only draws in
the x and z axes (a `"y"` disc comes out as a one-voxel slab standing on edge),
and `log` is horizontal only, so a vertical trunk is a `cylinder` (a `yaw`
turns a log or a disc to any bearing in the ground plane). Anything
thin at an angle (a leaning mast, rigging, a brace, a spoke) is a `segment`:
the mesher draws it as a smooth tube along its line (`crates/lur_world/src/mesh/lean.rs`). A
flute cut into a hollow trunk goes through to the hollow and opens a window in
the back of the tree.

The story is in `worlds/thornpan/story.md`; its chronicle is edited as
JSON.

Ten new structures fill out the story. The old people's marks are the painted
shelter (`painted_shelter`) on Lamp Kopje below the Ringstone and the prow
stones (`prow_stones`) on the bench by the east kopje. The Bee Tree
(`bee_baobab`) stands south of the Spread, and the Dry Bank has a thorn kraal
(`thorn_kraal`) for Longwater's cattle. The camps gain a hull-plank net store
at Barnacle Camp (`hull_net_store`) and a mokoro cradle at Sedge's landing
(`mokoro_cradle`). A flood watch perch (`flood_watch_perch`) stands on the
trough rim near the overlook. Salt heaps (`salt_heaps`) lie by the saltmere,
three skull-topped posts (`salt_road_post`) mark the salt road across the pan,
and an elephant rubbing post (`rubbing_post`) stands in the flood meadow.

### Ribshore

A grey northern coast, 1.5 km across, with the skeleton of a giant lying along
its beach: a toothed animal like a whale, about 1.4 km from the tip of its jaw
to its tail. Sea on the west, a wide wet beach, then half a kilometre of
rhythmic dune ridges held by dunegrass, purple lupine and sea buckthorn, and
Sitka spruce at the east edge. A basalt headland with a lighthouse stands at
the north-west, with sea stacks off it and bull kelp on the reefs. The grade
is cool, grey-green and high in contrast; the climate leans on fog, and a new
game opens on a foggy autumn morning.

The skeleton is the `skeleton` event (`world/chronicle/events/skeleton.rs`),
which draws bones as volumes in `world/bones.rs` rather than as a structure:
a structure is a dense voxel grid that only turns in quarter turns, and one
rib alone would be about twenty million voxels. Each bone is a short list of
tapered capsules, flattened or cut where the bone is, with carves for the
inside of the skull, its eye sockets and blowhole. The chunk generator asks
per voxel whether a point is inside one (`Bones::draw`, after the routed
lines and before the trees), so a skeleton draws at every level of detail and
a buried bone is found by digging. The animal lies on its belly: the vertebrae
are worn flat on top and half sunk, with sand drifted level into the gaps so
the spine can be walked or ridden end to end; the ribs stand up from both
sides like tusks, each with its own height, reach, lean and wobble, a third of
them snapped off with the piece lying beside; the skull sits upright in the
surf with its jaws open and teeth in both. Broken ends show an ochre
honeycomb of marrow, bone open to the sky grows lichen, and bone near the
waterline is crusted. The same event makes a baleen whale under the headland
(plates standing in rows on an upturned snout) and a calf in the dunes.

The rest is ordinary coast built from `terrain`, `subside` (the shelf off the
coast, and a deeper hollow off the head where loose bones and teeth lie),
two `dunes` fields piled by the north-west wind, `drainage` and a
`watercourse` for the creek, `mesa`s for the headland and the stacks, and
blowout bowls let down into the dunes. Smaller sites: the whalers' try-works
at the creek mouth (1841-46), fallen teeth standing in the wet sand, drowned
spruce stumps among the seaward ribs, driftwood at the dune foot, a cabin and
a fallen giant spruce at the forest edge, and the empty lighthouse. The
driftwood keeps to the wrack's landward edge and the first metres of grass
(edge placement with `field`), lying along the shore at any bearing.

At night a faint amber light fills the titan's landward eye socket (`titan_eye`, placed with `when` `moon`, so it is there only while the moon is out; the skeleton event names each socket `<name>_eye_left` and `_eye_right` and prints its height). An old stand of giant fir and redwood stands inland in the spruce (region
`firstand`, biome `rib_oldgrowth`, round 1460,800).

Bald eagles (the library `eagle`, which hunts in every world it lives in) circle the headland, the
wrack and the spruce, sit on the tallest spruce, firs, redwoods and drowned snags, and stoop
on gulls, puffins and fish near the surface (CREATURES.md, `soar`).

New creatures: walrus, albatross (the `glide` flock verb: long low circles,
roosting together on high ground near the coast), black oystercatcher, the
bone crab (rig plan `crab`, which walks sideways), the giant octopus (verb
`creep`, rig plan `octopus`: its arms are serpent paths laid over rocks and
bones, and it pales toward sand as you close in), mola and sixgill shark. New
plants: sitka spruce, shore pine, sea buckthorn and lupine (a sprite layer of
its own). Anomalies: a harpoon twenty metres long stuck in a vertebra near
the hips, there before the whalers came, and a blowhole that spouts on a
rhythm whatever the sea is doing. Its chronicle is edited as JSON.

Ribshore now has ten built places beyond the original station and lighthouse.
The 1841 whalers' station near Try-works Creek gains a bunkhouse
(`whalers_bunkhouse`), a capstan (`whalers_capstan`), a stack of oil casks
(`oil_cask_stack`) and a lookout mast on the dune (`masthead_lookout`). On
Gannet Head, an oil house (`keepers_oil_house`), a fog-horn house
(`fog_horn_house`) and the keeper's walled garden (`keepers_garden_wall`) sit
near the keeper's house. A lifesaving boathouse (`surfboat_house`) stands on
the sand ridge east of the baleen whale's bones, a saw shelter
(`spruce_saw_trestle`) beside the woodcutter's cabin, and two brush sand
fences (`dune_brush_fence`) on the dunes north-east of the titan's hips.

### Gannet Harbor

The coast north of Ribshore, 1.5 km across, built to meet Ribshore's north
edge: its world.json names `"neighbours": {"south": {"world": "ribshore"}}`,
and the build takes a strip off Ribshore's edge and blends its own land, coast
distances and trees into it (`world/seam.rs`). Its
south edge therefore runs on into Ribshore's beach, dunes and spruce, and the
two will walk as one once worlds can be joined at runtime. It shares
Ribshore's sea level, tide, surf, sky and weather; its grade is Ribshore's
made a little greener and brighter, to suit the pasture and redwoods. `--seam out.png`
prints how each edge meets and writes a map of the world beside its
neighbours.

The coast is let into a broad shallow bight, Mercy Bay, with clam flats, salt
marsh and an eelgrass floor. A New England whaling town stands on its east
shore, kept and empty: streets laid out by `village`, timber wharves
(the `wharf` kit), two whalers at the wharves, one at anchor and one
careened on the marine railway, and a granite breakwater (an `earthwork`
laid in granite with `mat`, capped by the `breakwater` kit) with the harbour
light at its end. Gannets circle over the bay and plunge into it after fish
(`plunge` on the `circle` mover, CREATURES.md). Behind it walled
fields (Voronoi cells of the farmland, each a `region` and a closed
`fieldstone_wall` ribbon) with farmsteads, sheds and two orchards; a lane
north over the fields to the redwoods and a branch to Shad Landing, a hamlet
at the mouth of the Cold River. The river is `drainage` with two inflows over
the north and east edges and a `watercourse` for each branch. Coast redwood
along the north edge, two old groves, and the edge of a faerie wood in the
north-east corner (`gh_faewood`, like Hemlow's Hollins), for the world that will
sit north of it. A baleen whale like Ribshore's lies half in the dunes and
half in the spruce south of the bay.

Offshore, Hake Island is a granite block with tiered cliffs on its seaward
side (`mesa` with `tiers` and `dip`), a puffin colony on the cliff tops and an
abandoned 1950s-70s marine station on the low east side. Hogback Island has a
sea cave in its south side, eight metres down in the kelp, that rises into a
chamber under the island (four `passage`s: the tunnel below sea level, a pool,
a sand slope and a dry back lit by two shafts) where the whaler *Thankful*
lies half buried. Anomalies: the town's people are gone and something keeps
it; the station's last hydrophone tapes keep time with Ribshore's blowhole.

New entries: fourteen `gh_` biomes, the `fieldstone_wall` kit, the `whaler` in three states
(moored, careened on a marine railway, buried), small craft, the New England houses and
waterfront buildings, the rope walk, a covered bridge, the station ruins, and the gannet,
salmon, lobster, banana slug, razorbill, apple, lowbush blueberry and cordgrass
(the catalogue lists them all under Gannet).

Ten structures were added to Gannet Harbor and its outskirts. On the
waterfront are a granite mariners' memorial (`mariners_memorial`), a seamen's
bethel with a ship's-prow pulpit (`seamens_bethel`), a winch house at the head
of the marine railway (`railway_winch_house`), and an unlaunched whaler on the
stocks south of the breakwater (`ship_on_stocks`). A signal station
(`signal_station`) sits on the meadow south of the town. In the Uplands there
is a stray-sheep pound (`stray_pound`) and a cider press house
(`cider_press_house`), and a shell lime kiln (`shell_lime_kiln`) stands near
Shad Landing. On Hake Island the marine station gains a tide gauge pier at its
landing (`tide_gauge_house`) and a hydrophone cable hut on the south-east
shore (`hydrophone_hut`).

### Saurischia

The old high country east of Hemlow, 1.5 km across, built to meet Hemlow's
east edge (`"neighbours": {"west": {"world": "hemlow"}}`): the top of Raven
Scar, where the Grimwold carries on over the seam. Behind it the great
animals never died out, and people came and stayed to live beside them. It
shares Hemlow's sea level, height, latitude and seasons.

The land is a `terrain` upland tilted up to the east, cut by `drainage` and
crossed by the Steps: four staggered `escarpment` fault blocks (26, 17,
12 and 9 m), two overlapping at the front, with beds tilted by a `dip`,
rims weathered by `erode_rims` and two side `canyon`s cut back into the
faces (`region` `high_country` behind). The Saur comes in over the east
edge, drops over the back and middle blocks in short falls, winds along
the bench between them and goes over the front block at the Veil (22 m),
where pteranodons nest on ledges (`cliff_nest`) in the face beside the
falls, then cascades into a pool and on into Cascade Mere, a lake 510 m
across round an island. The mere spills two ways: the
Wend west through the Fernwood and the Grimwold to Hemlow, where it goes
over Raven Scar at Wend Force, and the Lessa south off the map. Cinderhorn,
a young `volcano`, stands near the south edge, its lava (`sau_lava`, with
`lava_glow` channels from `path` events) running off toward the next tile,
ash north-east of it and hot springs on its west flank.

Cascadelle, the city, is a `mesa` island in the mere (capped in
`city_flags`). Four stone bridges in the Charles Bridge manner cross to the
shores, each a chain of `bridge_bay` arches (pier, arch, parapets, and over each
pier a pair of robed dinosaur saints, a long-neck and a horned one, with plain
gold details and no Christian symbols) hung at deck height, with a gothic `bridge_tower` at the
shore end and a `sauropod_gate` at the island end. The city is a radial `village` of Venetian
palazzi, canal houses, mansard blocks and wedge, trapezoid, crescent,
L-shaped and narrow infill buildings, the Rotunda and a campanile. The
Grand and North canals are long narrow `steep` lakes held a little above
the mere, with a `canal_lock` at each outer end. The mere uses the lake's `keep_islands`, added for it: without
it the bowl is dug again at the end over the island,
and the lake holds the level it had when it was dug. A `mesa` raised out
of a lake's bowl now clears the cells' water flag, so a `village` can lay
streets on the island (every other world's map is unchanged).

Round the city: walled upper farms and fenced lower farms with stone
farmhouses, great barns and granaries; Ferncross, a timber town of stilt
houses on the north road; the Parkland and Thunderfield, open grass with
long-necks, horned and crested herds, gallimimus flocks and
quetzalcoatlus; the Fernwood, split into high forest, stream brakes, the
Titan Stand, fern glades, a horsetail marsh and a dawn redwood swamp; a
corner of Hemlow's faerie wood in the south-west with toadstool rings.
The Wend leaves at Hemlow's bed height because a negative river `floor`
now holds a bed above the sea through settling as well as carving.
Roads meet Hemlow's cliff-top track at the edge at z 392 and z 1108.
Bones: the Sleeper (a 55 m sauropod on its side with its neck curled
round to its back) and Ashjaw (a tyrannosaur half sunk in the ash) are
`skeleton` events of the `sauropod` and `theropod` kinds, added for them;
the Arch (a diplodocus neck) and the triceratops skulls of Hornbone Gully
are voxel structures. New creatures:
stegosaurus, ankylosaurus, gallimimus, quetzalcoatlus. New plants:
dawn redwood, titan and young monkey-puzzles, plane tree; araucaria moved
to the `branching` form. Anomalies: why the animals lived on here, and the
size of the Sleeper.

Ten small structures now fill in the country's working life. A gilt long-neck
shrine (`spray_meadow_shrine`) stands in Spray Meadow above the city.
Ferncross has a night-watch tower (`ferncross_watchtower`) at its west edge.
Bathing pools (`spring_pool_terraces`) step up at the Hot Springs, and a
lava-warmed bake pit (`ember_bake_pit`) sits on Cinderhorn's flank. The
Parkland has a long-neck trough (`sauropod_trough`), and the Nestings have a
screened hide (`nesting_hide`). Bone-wardens' work shows at the Sleeper's
Glade (`sleeper_watch_hut`) and in the Ash (`excavators_awning`). A femur farm
gate (`femur_gate`) stands by the upper farms, and a reed-cutters' boardwalk
and shelter (`swamp_walk_shelter`) is in the Dawn Swamp.

### Kitehold

The country south of Saurischia and east of Gannet Harbor, 1.5 km across,
built to meet both (`"neighbours": {"north": {"world": "saurischia"},
"west": {"world": "gannet"}}`). The Lessa comes in out of Cascade Mere at
x 1108 and splits the map; Cinderhorn's older flows come in beside it; a
spring at the west foot of the lava is the head of Gannet's Cold River east
branch (z 76); the road west meets Gannet's town gate at z 975; the faerie
wood in the corner the three worlds share comes over both edges, and a
ragged fringe of Saurischia's Fernwood thins into the plain. Its title is Kitehold Plains. It shares their
sea level, height and seasons; `--seam` reports a mean step of about a metre
along the north edge and a hundredth along the west.

West of the river is the Plain: `terrain` with `drainage` and a deep
`course` for the Lessa, gold bunchgrass (`kh_plains_grass`, with a `drift`)
over twelve buried stream beds that show as `region` ribbons of the same
grass with one flower through it (materials `kh_ribbon_lupine`, `_paintbrush`
and `_poppy`, each a `bloom` of 0.4), three compact prairie-dog towns of
about sixty `burrow_mound`s each on pale aprons, four muddy pans on buried beds
(`lake` events `pan_north` at 335, 866, `pan_south` at 266, 1288, `pan_mid` at
690, 700 and `pan_far_south` at 455, 1400, the only water on the Plain away
from the Lessa, each with a survey drink anchor; two were too few, and the
herds crowded them), and
wild horses, pronghorn, bison, a pair of lions and compsognathus. In the north-west the lava field (Saurischia's
`sau_cinder` on a `cinder` region, so it matches Cinderhorn's cone) has three
`lava_tube`s with skylights and, under them, a network of nine more joined to them underground (`mouths` none or one, `depths` per point for the Undertube's lower level, `chambers`, `vary`, and `glowworm_ceiling` linings in the darker reaches): the Braid and the East Braid loop off the Long and East Tubes, a cross-passage and the Cross Tube join the three, the Bat Hall ends in a high chamber with its own dusk `roost`, and the Pilgrims' Door and the Fern Door are two more ways in. `sau_cinder` has `cave_creatures` (bats, glassmoths, a few ember drakes), out at any hour while the player is under a roof. The field also has tumuli (`deposit` domes), a `pahoehoe` surface (stepped flow lobes, ropy folds round their fronts, split pressure ridges, aa tongues and cooling cracks, on smooth-meshed ground), kipukas, a bathhouse
and shrines at the skylights, and steam (`vent`) out of three of them. Inside, `find` events and
`place`s with `height` reward going down: offerings of bell charms and coins
under the bathhouse skylight by a lit stone lantern, a glowing gallery (a
`passage` with a `lumen_moss` lining over the Long Tube, lava drips, cave
mushrooms), cave-bear bones and teeth in the West Tube, and old glowing
lanterns over pottery shards deep in the East Tube. In
the middle the Kite, a `mesa` of columnar basalt 19 m high with one ledge
(`tiers`) and a wide talus skirt, carries
Kitehold: a `town` (village layout, plaza and landmarks) whose own plots and
`infill` (32) stand about 35 of the world's houses in four kinds (`kh_house`,
`kh_house_b`, the kite makers' `kh_kite_loft` and the pilgrims'
`kh_pilgrim_house`), each with a footpath from its door (`paths`), plus four
wind towers, two tower windmills, a stupa and the flag mast. The road up runs in a cutting: a `vale` with `fall` 8
along the road's line cuts a ramp back into the south face and on inside
the east rim, and the `road` follows its floor. The pilgrim road north to
the Skylights is a `vale` 3 m deep with a `ribbon` along its floor and
cairns on its banks. West, the Wayfinders' station (shelters, lookout, a
lit beacon, a wind pump) stands where the spruce begins.

East of the river the Steps come on from Saurischia as two `escarpment`
faces with `region`s for their high sides: maples (`kh_maple`) on the
foothills, redwoods on the bench, cloud forest on the upper bench and the
foot of the moor (`mist` 0.9, bromeliads as a `crust` plant), and the
páramo above 206 m (`mist` 0.85: tussock grass, frailejones, cushion bog
along the streams, three tarns). Maple Beck, the Cloud Run and Tarn Water
come off the moor over both faces in falls. North of Maplebridge a broad `vale` (side 150 m)
turns the Lessa's gorge into a green valley with a meadow floor
(`kh_vale_meadow`); the holloway runs up it, a `ribbon` lane on one smooth
curve in a `vale` cutting, with seven cottages (`mb_house`) and their gardens
(`kh_cottage_garden`) on the uphill side, footpaths cut up the bank to each
gate, and a gapped field wall on the river side. Maplebridge stands at the Maple
Beck confluence with a covered toll bridge, a mill, an inn and sugar houses;
the east road climbs a side canyon and the back face to the observatory,
passing under the Hollow Titans (`titan_arch`), a ring of fused redwoods.
In the south low foothills (`terrain` relief) come down to a delta: a
`subside` marsh of reed, pools and hummocks across the whole mouth, and a
`watercourse` that leaves the Lessa above it and splits into channels to
the south edge.

New behaviours that came with it:

- **Cloth** (`world/cloth.rs`, events `flags` and `kites`): flag lines and
  kites drawn as plates each frame, swung by the clock and the weather's
  wind. Flag lines are strung point to point, fanned from a mast, or linked
  between the tops of named structures (Kitehold's 44 lines across its
  roofs and towers). Kites ride and rock on sagging strings with waving
  tails, higher in a strong wind, and come down at night and in still air.
- **Burrows** (movement `burrow`, `creatures/walk.rs`): each prairie dog
  spawns on a `burrow_mound` of its own, keeps to it, sits bolt upright on
  lookout (rig `sit_up`), and, startled, runs back and goes down the hole
  until the danger has passed.
- **Bloom** (material field `bloom`, `mesh/sprites.rs`): one flower,
  at a share, through a ground's own grass, and a fifth flower layer, the
  orange poppy (also the herb sprite `poppy`).
- **Finds** (event `find`): collectibles laid on a lava tube's floor or at a
  height, for caches and offerings underground.
- **Roosts** (event `roost`, `creatures/roost.rs`): at dusk, with the player
  near, the bats come up out of the Skylights one at a time
  and spiral out over the lava.

New library entries: biomes `kh_*` (21), plants frailejón, bromeliad,
paintbrush, ash poppy, sunflower, flax; creatures prairie dog, vicuña,
spectacled bear, quetzal, morpho, poison frog, swordbill, ember drake;
structures for Kitehold (`kh_wind_tower`, `kh_house`, `kh_house_b`, `kh_kite_loft`, `kh_pilgrim_house`,
`kh_tower_mill`, `kh_flag_mast`), Maplebridge (`mb_toll_bridge`, `mb_mill`,
`mb_inn`, `mb_house`), the Wayfinders (`wf_shelter`, `wf_lookout`,
`wf_beacon`, `wind_pump_well`), the lava and the moor (`burrow_mound`,
`skylight_shrine`, `lava_bathhouse`, `weather_observatory`,
`spirit_lantern`, `cloth_cairn`) and `titan_arch`; materials for the
dyed kite cloths, maple planks, the plains and páramo grasses, cushion bog
and the old lava; city kit `kitehold`. Anomalies: the ember drakes, which
glow and keep to the lava, fewer the further from Cinderhorn; and the lit
lanterns on the cloud-forest road that nobody admits to lighting.

Kitehold now has ten more places. On the rim of the Kite are a kite terrace
with its big reel (`kite_terrace`) and a memorial wall hung with the kites
flown for the dead (`kite_memorial_wall`), and a dye yard (`dye_vat_yard`)
stands at the foot of the rock by the west road. Out on the Plain, two
herders' felt tents (`herders_ger`) stand beside the north pan. A vicuna
funnel trap (`chaku_funnel`) lies on the moor, and a refuge hut
(`cloudroad_hut`) and a redwood-root shrine (`titan_root_shrine`) are in the
cloud forest and the Hollow Titans. A keepers' hide (`exodus_hide`) overlooks
the big skylight, a stile (`gorge_stile`) crosses the holloway wall, and a
flax yard (`flax_retting_yard`) sits among the farms.

### Bonebight

The coast east of Ribshore and south of Kitehold, 1.5 km across, built to
meet both (`"neighbours": {"west": {"world": "ribshore"}, "north":
{"world": "kitehold"}}`), which fills the last square of the six. The land
is `terrain` with the bay let down by two `subside`s rather than an edge
sea, so the Lessa's marsh can stand on the north shore where Kitehold's
delta comes over the edge; the bay is 25 to 31 m deep, the deepest water in
the series (the floor stays 2 m over bedrock). Kitehold's sunken pilgrim road
now runs on south to its edge (a `vale` and `cattle_track` added to its
chronicle) and comes down the end of the Plain into Bonebight. Mirror Creek
rises in Kagami Pond, kept out of the 160 m seam band so the blend cannot
tilt it, runs south through the hills and leaves over the west edge at the
height of Ribshore's creek (a `watercourse` with `floor` -19.6); a second
arm braids down to the sea at Vila Azul.

In the dunes a `ribcage` skeleton 422 m long stands in a hollow the chronicle
levels (`subside` with a negative `level`), its ribs up to 208 m over the
sea. Its new `open_under` key takes only the ground round each rib's root,
so Rib Town, a `town` event of about 440 buildings on the `bonebight` city kit
(cedar shingle over bone footings), fills the lane, the ground under the
bows and between the ribs, and spills past both ends of the cage and down to
the harbour: a cove (`subside`) with a quay and breakwater of bone blocks
(`earthwork` with `mat`), a pier, boats, a fish house and net shed. Its `colony`
key puts about 75 colonies of glass-ear shelf fungi, each amber or teal and lighting the ground below at night, on the overhanging outer
faces of the ribs. The ferry line's marker buoys (`pg_buoy`) are platforms that float. A second,
toothed skeleton lies from the shore dunes up into the Plain; titan teeth and
loose vertebrae (`bb_vertebra`, `_b`) lie scattered in the dunes. Vila Azul is
a dense walled maze `town` of about 145 buildings on the `vila_azul` kit, a
medieval and Renaissance hill town all white limewash with cobalt trim under
terracotta, its church, market and twelve towers of seven designs standing
as landmarks, a windmill on the headland and a wayside chapel on the coast road, and flies two kites from its tower roofs (the new `up` key on
`kites`); a coast road joins it to Rib Town. Pelagos Outpost stands on
Frondwell, an `atoll` in basalt whose regions carry a prefix (`regions`) so
its cold-water biomes (`fw_kelp`, `fw_wall`, `fw_flat`, `fw_lagoon`,
`fw_islet`) claim them and the tropical reef biomes stay out of the world: a
base station south of the ring joined by `pelagos_walk` trusses to three rim
stations, and Station Calypso alone on the north-east rim inside a `bloom`,
where `fw_pale` turns the kelp and rock to glass growth. The stations are
steel hulls 19 to 23 m across and 34 to 37 m high, written by
`tools/pelagos_stations.py`: nine storeys of rooms round a hall with two
stairs, a roof deck, and outside galleries where the walkways land. Two more
`bloom`s, at Calypso and at the white-crusted pale islet 45 m south-east of
it, are strong enough for `fw_pale_milk` and `fw_pale_water`, whose `water`
colours stain the sea between them milk-white (they take both of the world's
alternate water colours). The chain ferry (a
platform drawn as `bb_ferry_skiff`, floating with the tide) runs straight from
Vila Azul's quay to the steps of the base's stage, and fifteen drift-bells ride the tide in the
pens off the bight and the quay. In the north-west the temple on Kagami Pond
stands in a dense redwood and spruce wood, all its buildings on the north
shore (the lake's `keep_islands` holds its level above the outlet's cut, and
`bank_slope` gives it gentle banks), koi in the pond, reached only by a footpath that fades out. The Lessa's
easternmost channel is the salmon run, a knee-deep riffle (`shallow` on the
watercourse) where the `bear`, common there through its biome's
`spawn_chance`, comes down to fish (`fish` display) for `spawning_salmon`; the driftwood graveyard heaps giant logs along the
marsh shore. Wolves range the spruce hollows and the Plain's edge and a cougar the
temple wood, so the elk and deer herds are hunted (`--eco-soak` holds steady
over twenty game days). Smaller finds: a schooner wreck on the bay floor below
Frondwell's wall, a yellow tether cable along the bed from the base toward
Calypso (kit `pelagos_tether`), marker buoys on the ferry line, a smokehouse
on the salmon run, the marrow works at the smaller titan's hips, a lookout on
the Plain's edge and a teahouse on the pond. Bonebight's own windows use
`window_dark`, which does not glint.

New: materials for the tiles, mosaics and awnings (`azulejo_*`, `va_*`),
cedar shingle, bone block, marrow crystal, glass-ear fungus, the outpost's
1970s paints (`pg_*`), raked gravel and temple timber; plants `momiji`,
`hydrangea`, `pale_kelp`; kits `pelagos_walk`, `oyster_walk`, `va_street`;
the structures named above with the prefixes `bb_`, `va_`, `pg_`, `tm_` and
`drift_bell`; creatures `spawning_salmon` and four for
Frondwell's water. Engine: platforms drawn as structures, `floats`, the
`tide` trigger and `absolute` heights; watercourse `shallow`; ribcage `colony`
and `open_under`; atoll `regions`; kite `up`; the `fish` display. Anomalies: the marrow-crystal that drives the
ferry, the drift-bells that lift with the tide, and the pale spreading from
the black glass under Calypso.

Bonebight gains ten small works. In the town, the cutters' hall
(`bb_cutters_hall`) stands at the north end of the lane under a bone-rib arch,
with a vertebra well (`bb_vertebra_well`) in the first camp. A timber bone
gantry (`bb_bone_gantry`) and a tide staff (`bb_tide_staff`) stand at the head
of the quay. East of the ribs a beehive bone kiln (`bb_bone_kiln`) burns
offcuts, and a round crystal hut (`bb_crystal_hut`) sits near the marrow
works. A salmon weir (`bb_salmon_weir`) crosses the east channel above the
smokehouse, a pilgrim niche (`bb_pilgrim_niche`) stands beside the old road on
the Plain, and Vila Azul's tile kiln and drying shed (`va_tile_kiln`) sit on
Mirror Creek. The temple has a water basin (`tm_water_basin`) near its hall.

### Saltmirror

A salt pan 1.5 km across, flat to the horizon, with the Saltmirror Array on
it: eleven radio dishes built larger than life, a hundred metres across, on
three dirt-road arms from a hub, the pads further apart the further out. The
array was built 1964-71 and abandoned ten years ago, three weeks after
something came down over the range at night. A grey quartzite range with
fynbos (heath, restio, protea, pincushion, silver trees in the ravines) fills
the north-east corner, white gypsum dunes are piled against its foot, and
gravel fans below it carry cardon, saguaro, ocotillo and cholla. The pan has
two waters: the Brine in the south, a few centimetres deep over pink mud,
which lies like a mirror of the sky, with flamingos on it; and the Turquoise
in the north-west, a clear blue-green lake ringed with brine eyes and
orange microbial mats. Three quartzite rock islands carry the cacti.
Elephant-sized salt tortoises cross the open salt.

Places: the control building at the hub, the transporter stopped halfway
out the east arm with a dish on its back, the staff camp on the fan
(A-frames, prefab bungalows, the mess hall with its planet mural, the water
tower, pickups in the motor pool), Varga Dome on the western summit, and the
last pickup at the end of the fire road. Behind the eastern ridge, in a
hollow you cannot see from the pan, is the wreck: a dark lifting body broken
in two in a ten-year-old burn, its pieces and hull shards (a collectible)
strewn down the slope. The anomaly is pad 12, at the end of the short arm:
from more than 420 m away between 10:30 and 15:30 a dish stands on it, and up
close there is only the pad (a `place` with `when`).

Its weather was written for it: after a shower the salt floods into one
sheet that mirrors the sky and the dishes (`floods`), dry storms come in with
silent lightning that shows overhead and again in the wet pan (`storm`), and
on hot days the far flat turns to a mirage (`mirage`). See "Sheet floods,
reflections and the mirage" under the weather.

The dishes use the `dish` shape op (a paraboloid shell at any tilt), added
for this world. Its chronicle is edited as JSON.

The array's working life now has more to find. At the hub there are an
assembly gantry on its runway (`assembly_gantry`), a cable yard
(`cable_drum_yard`), a lightning mast (`lightning_mast`) and the open-day
stand where visitors watched the dishes turn (`visitors_stand`). Out on the
pan are a coring rig on the crust (`crust_drill_rig`) and a receiver cabin
standing apart from the dishes (`receiver_cabin`). In the camp are a diesel
stand by the motor pool (`camp_fuel_stand`) and a scale solar-system walk
(`solar_walk`), and on the range a memorial to Ilse Varga beside her dome
(`varga_marker`) and a fire lookout above the fire road
(`fire_lookout_tower`).

### Kaldvik

A northern fjord in early winter at about 64 degrees north: a basalt
plateau cut by a glacial trough, with a hamlet on the gravel flat at its head.

Kaldvik gains ten places. The hamlet has a stabbur (`stabbur`) and a Yule
sheaf pole (`yule_sheaf_pole`), and Nesvaer a herring gutting stage
(`herring_gutting_stage`). Ytternes has the keeper's house with its oil store
(`ytternes_keeper_house`) and a tarred daymark on the point
(`tarred_daymark`), and the pool path leads to a bathers' hut at Laugin
(`laugin_hut`). A sulphur works (`sulphur_works`) stands by the fumarole field
and a turf dairy (`saeter_dairy`) at the saeter. The woodcutter has a log
slide at Skogen (`log_chute`), and the Nordstjerne's depot in Hengdal now has
its stores under a tarpaulin (`depot_stores`).

### Slagdeck

The shooter map, a world that is a map rather than a place to walk in. A
smelter on a granite shelf off a cold coast: one building on a five-metre
plinth, laid out as a classic arena read as a foundry. A hall open to
the sky round a slag pit four metres down; a roofed shop either side with a
gallery over it; a walkway ring at nine metres joining the two galleries; a
platform over the north walk, reached by two ramps, with the whole hall under
it; and corridors behind the hall so the deck is a loop with no dead end on
it. All ten weapons, nine spawn points and two bots.

The whole deck is under one roof, with five monitor slots down the hall
letting shafts of daylight in between the trusses, and 44 lamps light the
rest (see "Lamps" above). The two shops are lit from under their galleries
and through windows in the outer wall; the corridors are lit only by their
own bulkheads.

It allows `walk`, `shooter` and `screenshot` and nothing else -- no bike, no
glider, no camera, no animals except a few squirrels on the ballast outside.
Nothing decays (`weathering: 0`), because a map that changes is not a map.

The whole arena is one structure, `library/structures/slagdeck_arena.json`,
written by `worlds/slagdeck/make_arena.py` from a description in metres. The
same script writes the `lamp` events into `chronicle.json`, so the lights and
the fittings they hang from cannot drift apart. Edit the script, never either
output. Its ramps rise a quarter-metre per metre of run,
which is the grade the mesher draws as one clean slope ("Slopes" above); at
any other grade they come out as visible steps.

Its own `look.json` pulls most of the colour out and flattens the sun, so the
only warm thing in the view is the slag in the pit -- and a tracer.

## Testing without a window

Two things to know when writing tests:

- **A `Store` fixture has to insert the chunks it writes into.** `Store::set`
  outside an inserted chunk is silently dropped, and everything outside the
  store reads as *solid*, so a body placed out there is inside implicit rock
  and cannot move in any direction. The symptom is a body whose velocity is
  **exactly** zero while it presses forward on what looks like open ground; a
  collision does not look like that.
- **Tests share a process, and so share the material table.** `matlib`
  installs one global `TABLE` at world load, so once any test has loaded the
  real library, a fixture writing raw material ids reads whatever `hurt`,
  `glow` or drift that library happens to have at those ids. Test against a
  closure rather than the table where the shape of the search is what you are
  checking (`terrain::worst_under` does).

Every part of the engine can be checked offscreen:

```bash
cargo run --release -- --headless --screenshot shot.png --stats stats.json
```

- `--pos X,Y,Z --look YAW,PITCH` puts a flying camera anywhere; `--ground X,Z`
  stands on the ground instead. Yaw 0 looks north (-Z), -90 looks east.
- `--dig N`, `--place N` and `--showcase` exercise editing and the creature
  models before the screenshot.
- `--sound-bake FILE --secs N` renders what is heard where the camera
  stands into a WAV, with the music too under `--music` (see "Sound").
- `--call-bake DIR [--calls a,b] [--call-m M]` renders animal calls alone,
  each to a WAV with a spectrogram (see "Sound").
- `--anim-sheet NAME:moves` on a snake shows its crawl, a turn and a swim, and
  lying out, coiled, raised to strike, climbing, draped and limp.
- `--anim-sheet NAME` floats two rows of a rigged creature above eye height,
  each column with one bone bent (lower row pitch, upper row yaw, rest first),
  and prints which bone each column bends. `--anim-sheet NAME:moves` shows the
  gaits at four phases and every posture instead (for birds, the wingbeat at
  eight phases and the glide, soar, bound, bank, flare and perched poses),
  `NAME:family` the creature beside its subspecies and morphs, `NAME:herd`
  twenty individuals of it. See [docs/ANIMATION.md](docs/ANIMATION.md) and
  [docs/CREATURES.md](docs/CREATURES.md).
- `VG_SPAWN=name,name` (an environment variable) puts one of each named
  creature (a group for flocks and schools) about `VG_SPAWN_DIST` m (default
  4) from the player when the world loads, or the nearest spot further out
  that suits it (water for fowl, a trunk for a woodpecker, flowers for a bee),
  to watch behaviour that needs the player close: a tortoise hiding in its
  shell, a heron taking off, geese flushing. It prints where each landed.
  `VG_SPAWN_AT=x,z` rings them round that spot instead (with
  `VG_SPAWN_DIST=0`, on it), to watch them from out of their flee distance:
  ibex on the Fall in Jokulgil with `VG_SPAWN=ibex,ibex VG_SPAWN_AT=504,345
  VG_SPAWN_DIST=2` and `--pos 518,264,341 --look 90,-6 --frames 1500`.
  Headless `--stats` counts them in `creature_pathing` (`hiding_steps`,
  `flights`, `flying_steps`, `dives`, `drinking_steps`). `--hour H` sets the
  clock, which drinking follows.
- `--bench` flies a fixed 30-second route with streaming live and reports
  frame time percentiles. It works in the window too.
- `--map map.png` writes a top-down map of the world; `--profile-gen` times
  generation and meshing on one thread.
- `--site-report` builds the world, prints each plant site field's spread by
  biome and how well each plant's ground suits it, and exits. Run it under
  `VG_PLANTS=v1` and `VG_PLANTS=v2` to compare the two placements
  (docs/PLANTS.md).
- The animal debug view headless: `--eco-map creatures`
  draws the ecology map in the shot, `--eco-pin NAME` pins the nearest walker
  whose species has NAME in it (`nearest` for any), and `--eco-dump FILE`
  writes one JSON line of every animal each `--eco-every` seconds (default
  10), with the pinned one's senses and decision log. `--eco-walk S` walks
  the player at the pinned animal from S seconds in (`--eco-run` runs),
  and `--eco-freeze S` freezes the animals then. `--clock-run` lets the
  clock run on from `--hour` (night goes by at about 2.7 hours a minute). `--eco-map` also takes any
  world survey channel (`cover`, `open`, `drink`, `pass_person`...; the error
  lists them) or plant site field (`wet`, `soil`, `shade`...), drawn as a
  heatmap under the animals, and `fit` and `border` show how well the plants
  suit their ground and which crossed a biome border; in the game `[` and `]`
  step through the layers while the map is open.
- The world survey (`crates/lur_world/src/world/survey/`): every world
  that can be explored ships a `survey.bin` of 4 m grids (passability, water,
  forage, cover, roofs, openness, rise, built-up, underfoot, lamplight, roads).
  Its key hashes the built world and the survey code, so a stale file is
  never used: loading rewrites it, `--validate` reports it, and `--survey`
  measures afresh, writes it and prints each channel.
- The live grid (`crates/lur_world/src/world/live.rs`, laid by `src/game/live.rs`): threat, noise,
  scent down the wind, carrion, grazers, predators and trampled ground on 8 m
  cells, ticked every 5 s and never saved. Its channels are ecology map layers
  too (`--eco-map threat`), and `--eco-dump` lines carry each one's total and
  highest cell.
- The survey's graph (`crates/lur_world/src/world/survey/graph.rs`, in survey.bin): zones,
  anchors (focal, vantage, pinch, entry, refuge, nook, drink, feed) each with
  one measured record, and links per body class. `--survey` prints counts and
  an audit; the map layers `links_person`, `links_large` and `links_vehicle`
  draw them. On the map the wheel zooms, a left drag pans, a right click shows
  the whole world again, and hovering shows what is under the cursor;
  headless, `--eco-view X,Z,ZOOM` and `--eco-cursor SX,SY` set the view and
  the hover. Herds read the graph (`crates/lur_play/src/creatures/roam.rs`, docs/CREATURES.md
  "Where a herd goes"); the map draws each herd's way and goal, and
  `--eco-dump` lines carry every trip. Prey herds and predators (packs and
  lone hunters) are kept as records across the whole map
  (`crates/lur_play/src/creatures/roster.rs`, docs/CREATURES.md "Herd records" and "Packs"):
  the map draws the ones not drawn as hollow squares, red for predators, and
  dump lines carry the roster with each record's kind and each hunt's quarry.
  `VG_ROAM_LOG=1` prints every herd's and pack's decisions to stderr.
- `--ride bike|wing|launch|rope|climb` rides for `--ride-secs` (default 4)
  before the screenshot and prints mode, speed and position every half second:
  the bike (holding W), gliding from `--pos`, a glide launched from the
  ground, the rope thrown at the view and climbed (holding W), or walking (W)
  into whatever is ahead and climbing it. `--chase` uses the chase camera,
  `--boost` holds Shift and `--tuck` holds Ctrl, so a bike ride down a hill
  stores its charge and the jump at the bottom is the floated one; the
  half-second lines show TUCK and the percentage as it fills. The Chimneys hoodoos in Glassfall are good for
  climbing and rope tests: `--ground 296.5,493 --look -90,5 --ride climb`, or
  `--ground 300,495 --look 0,12 --ride rope --chase`.
- `--screenshot-mode` enters screenshot mode before the frames and saves an
  image through the same capture as the window into `screenshots/`; with
  `--screenshot` you get the view with the overlay as well.
- `--camera` takes the camera out with the viewfinder up (`--camera-out`:
  down), `--lens portrait,12,2.8,85` sets the frame, focus, f-number and focal
  length, and `--shoot FILE` takes a photo after the frames, writes it to FILE
  and prints everything the photo measured and how it did against each task.
  It goes into the scrapbook only when `--save` names a folder other than
  `saves`; `--keep` keeps a photo that did no task too. `--book N` shows the
  logbook (0) or scrapbook page N. To put an animal in front of the lens use
  `VG_SPAWN=deer VG_SPAWN_DIST=10` and look toward it. The stats JSON lists
  the current tasks under `camera_tasks`.
- `--frames N` sets how many frames a headless run steps before the
  screenshot (default 30), and `--wait S` the most seconds it waits for the
  view to stream in before giving up and shooting anyway (default 120). It
  prints how many columns were still missing; those show as sky.
- `--tour S` walks a loop round the island for S seconds and reports every
  creature met, by species.
- `--hud` shots take `--show-help` (the key help over the view) and
  `--show-worlds` (the PLAY screen for the current world).
- The bot and weapon benches: `--duel N` (with `--duel-seconds S` and
  `--duel-weapon NAME` for one gun's row) is the weapon bench under
  "Shooters"; `--tourney N` (with `--tourney-seconds S`) the movement
  tournament and `--league N` (with `--league-weapon NAME|all`) the league,
  both in `docs/BOTS.md`. `--no-player` takes the player out of a
  shooter match, so a headless match measures the bots against each other.
- `tools/timing.sh` wraps a headless run and prints a one-line summary.
- `cargo test --release` runs the unit tests (noise, generator, mesher,
  physics, allocator, riding, gliding, climbing and the rope) of the game and
  its crates. Add `--workspace` for the prototypes' too, or `-p` and a crate's
  name for that crate alone.

`lurelia --knobs` lists every environment switch the game reads, with a line
on what each is for, and marks the ones set in the current shell. They are all
rows of one table, `crates/lur_base/src/knob.rs`, and a new one goes there.

`lurelia --facts` lists the facts the world keeps about itself (ground water,
land shade, climate wet, the sun on each facing, what the weather has left,
lying snow, the tide and the rest): each one's range, where it is kept, how
often it changes, the file that owns it and the files that read it. The table
is `crates/lur_world/src/world/facts.rs`, and a test beside the layer test
fails when a file reads a fact without being listed as a reader. The eco map
shows each site field's readers in its legend, and has a `climate_wet` layer.

`--validate` also lists every value the library takes from an entry's name
(a ground is grass if it says "grass", bare rock if it says "granite"), one
line a property: `understory`, `glints`, `foliage`, `rock`, `volcanic`,
`surface`, `tread`, `sprites` and a plant's `ruin_giant`. Each is an optional
field the entry can set instead (`crates/lur_world/src/world/named.rs`).

Environment switches that the sections above do not mention, all for
comparisons and debugging:

- `VOXEL_GRASS_FILL=0` drops the near grass fill, `VOXEL_SPRITE_RANGES=0`
  draws every sprite at every distance, `VOXEL_TUBES=0` turns off stem
  bevelling (full detail only: past 128 m stems are plain voxel faces anyway,
  `TUBE_MAX_LOD` in mesh.rs), and `VOXEL_UNDERSTORY=0` the grass understory in `scene.wgsl`.
- `VOXEL_TIMING=1` prints how long the horizon map took to bake.
- `VOXEL_TEX_SHEET=out.png` writes the material texture sheet as it is
  built.
- `VG_CROWD=1` prints, once a second, how many walkers stand in each other,
  the deepest overlap and the fastest big walker's turn; `VG_CROWD=still`
  measures without pushing them apart. `VG_THUMP=k` scales the view's jolt
  at a big animal's footfall (0: off). See docs/CREATURES.md, "Big bodies
  in a herd".
- `--away X,Z,FROM,TO` (headless) moves the camera to (x, z), facing away,
  between `from` and `to` seconds and back after: are the large animals
  still there on the return (docs/CREATURES.md, "Large animals").
- `VG_SPAWN_WET=1` lets `VG_SPAWN` set walkers down in rivers, to test
  swimming; `VG_CATCH_M=12` lets a hunter take prey across a clearing and
  prints each kill.
- `VG_CATALOG_DEBUG=1` prints how `--catalog` framed each subject.
- `--edit-pose`, `--edit-repose`, `--edit-roll`, `--edit-orbit`,
  `--edit-secs`, `--edit-paint` and `--edit-step` drive the EDIT page in a
  headless `--edit` shot (docs/EDITOR.md).
- `SPRITES_OUT=dir` and `TEXOPTS_OUT=dir` point the two ignored export tests
  (`cargo test -- --ignored export_sprites` and `export_texture_options`) at
  a folder.

### Jokulgil

The country east of Kitehold's páramo, 1.5 km across, built to meet Kitehold's
east edge (`"neighbours": {"west": {"world": "kitehold"}}`); folder
`worlds/jokulgil` (it was `rimeholt` while its library was built). The páramo
comes in over the west edge as a levelled shelf (an `earthwork`) and meets a
low snowy ridge only 10-30 m above it (its `fell` scours to `snowy_crag`
and lays `jk_snow`, so the tops stay white; two small groups of conglomerate
`tower`s are its only pinnacles, since scattered along it they read as lumps), whose east face (`escarpment` "the Fall") drops steeply to
alpine meadows; south of the glacier three staggered NNE fault steps
(`escarpment` paths ending inside the map, which fade there) come down to the
machair. Out of a cirque under the ridge the Gil comes east down a `trough`:
the `glacier` event lays the ice in it, 790 m long, filling the valley wall
to wall, crevassed, with a dirty-ice moraine band, and rolling over in a
rounded, serac-broken snout (`snout`, `face`, `lobe`) to a short toe cliff
above the town; lateral moraines (`earthwork` ridges) line both margins,
with snowbound ground and rime gardens on the shaded north side and a
rockbound `jk_moraine_field` on the south, unchanged through the year. Its region's biome
(`jk_glacier`) has `rock: gil_ice`, banded turquoise, so the face and the
column are ice, and Jokulgil's mine is a cave `network` of the `ice_gallery`
kit bored inside the tongue at the town's level (a network `height` is metres
above the sea, 46.7 here, not the ground's absolute height), entered through the
`ice_adit` portal; its `shoulder` lines walls and roof in ice, and the nodes keep
north of the snout lake's gorge so no gallery breaks out into the open. A meltwater `lake` lies
under the face; the stream runs milky blue (`jk_meltwater` and `jk_sandur`
carry their own `water`) down a ravine, under a `rope_span` ribbon laid as
a `bridge`, so its deck is seated on both rims and joins the trails, to a black-sand sandur (a low `deposit` fan
kept clear of the map edge, which the renderer stretches) with braided
channels and stranded ice. A `region` paints the valley walls beside the
snout into the ice's biome, so the face is ice from wall to wall. All three settlements are `town` events with their own city kits
(`jokulgil`, `driftcairn`, `tangleweald`): Jokulgil a dense maze-core town of
Kaldvik's painted houses (about 110 buildings), Tangleweald the treefolk's
monoliths round the Sap-Amber Archive with herders' log houses, deep in
redwood and fir (`jk_evergreen`), Driftcairn
blackhouses on the machair. North: a stony erratic belt NNE to the corner,
the Frost-Edge Grove, the Tangleweald Gathering (the Carried Stones) and a
fossil ridge of black shale with steam vents and warm fern pools toward
Saurischia. South: birch and rowan woods, a wide machair on shell sand behind
dunes, heath, and `carved_steps` (a graded kit with `steps`) up to Vesper
Dome, a stone and verdigris-copper observatory, with mammoths below it (an
`ice_age` realm patch). The mountains are split by slope and moisture so they
never read as one grey-and-white sheet: `jk_mountain_spruce` (dark fir and
spruce on the wetter slopes), `jk_blaeberry_fell` (heather and blaeberry, red
in autumn, on the dry shoulders), `jk_crag` (lichened stone and clinging pines
on faces steeper than 0.85, its rock the blocky `montserrat_face`, since a
smoothed cliff holds winter snow in a grid), and `jk_spruce_vale`, the wooded
vale north of Vesper Dome. Snow lies above about 234 m on gentle ground
(`jk_summit_snow`, rock `snowy_crag`); `look.json` grades it cold and blue. The world has spring,
autumn and winter only, starting in autumn; winter puts snow on Jokulgil's roofs.

- Fantasy: `frost_coats` puts rime in every animal's coat all year; the
  `ice_elk` is ghostly glacier-blue, faintly glowing, with bright ice antlers; one pack of `rime_wolf` (the same blue, glowing) lives on the glacier and hunts them, and grey wolves run in the woods; `rime_fox`, `rime_hare` and `icewing`
  are frost-blue recolours; the rime gardens are `rime_fern`, `rime_fan` and
  `rime_spire`; the elder stone pines' `elder_needles` shed `lantern_seed`
  lights after dark, which drift toward `lure_bearing` (the ice).
- Animals: arctic fox, bear, elk, ibex, chamois, ptarmigan, chough,
  wallcreeper, bearded vulture, marmot, stoat; fox, rabbit and badger on the
  machair; arctic tern (a gull recolour), eider and oystercatcher on the
  coast; mammoth under Vesper Dome.
- Plants: larch, stone pine, elder stone pine, mountain pine, dwarf willow,
  alpenrose, edelweiss, trumpet gentian, soldanella, moss campion, saxifrage,
  beard lichen; `silver_birch`, rowan, hazel, bracken, `primrose`, foxglove;
  machair `red_clover`, `birdsfoot_trefoil`, `harebell`, `machair_orchid`,
  `golden_sedge`, wild thyme; Saltmirror's restio and pincushion on the heath;
  Saurischia's seed ferns, cycads and horsetails at the warm pools.
- Treefolk town (monoliths): `standing_hall`, `elders_hall`, `threshold_gate`,
  `rooting_niches`, `giant_steps`, `seed_vault`, `rooting_terrace`,
  `sap_amber_archive`, `frost_grove_stone`(`_tall`).
- Jokulgil is built from Kaldvik's houses plus `jokulgil_headframe` and
  `ice_adit`; Driftcairn from `blackhouse` and `blackhouse_byre`; Vesper Dome
  from `vesper_dome`, `vesper_dome_small` and `vesper_hall`. Also
  `fog_catcher` at the páramo edge, `stranded_ice_*` on the sandur,
  `fossil_frond_slab`(`_small`) on the ridge, and from the earlier library
  pass `pleached_hall`, `raccard`, `alpine_log_house`, `wedge_barn`,
  `refuge_hut`, `carried_stone`(`_small`), `glacier_table`, the bridges
  `grown_arch_bridge`, `lying_elder_bridge` and `lace_arch_bridge`, and the
  kits `root_span`, `bisse` and `bisse_trestle`.

### Xtabentun

The tile east of Saurischia and north of Jokulgil (`worlds/xtabentun`, 1.5
km, neighbours west and south). A Pantanal held up on a plateau: the
land stands 150-220 m above the sea so its two rivers, the Saur from the
north edge and the Tinta from the east, can meet at Los Almendros and run
west into Saurischia. The Saur crosses where Saurischia's already did; the
south arm (the Tinta "again on the old maps") reaches Saurischia's east edge
at z 1120, and Saurischia's chronicle now carries it on over the Steps into
Cascade Mere (watercourse `tinta`, `max_climb` 2.5). The rivers are the widest in any world (Saur 30 m, Tinta 24 m, south arm 18 m, 3.5-5 m deep so the botos can dive), and two `vale` events laid after them lower the plain to a floodplain nearly level with the water; the Saur's vale stops 300 m short of the west edge, so the river leaves through a short cut that meets Saurischia's. A vale laid before a `watercourse` breaks its routing (the channel can't climb out of the lowered floor), so these come after. Terrain is one
`terrain` sketch with reliefs: Saurischia's two Steps come in as
`escarpment`s across the north-west, Jokulgil's mountains come down into
the south-west in wide, low reliefs, and the south-east rises to a ridge of
cerrado that ends high over the sea in the corner. `--seam`: steps under
1.1 m on both edges, both rivers met.

The floodplain is 29 `lake`s (four of them salinas with a white salt
rim and green water), `cordilheira` sand ridges (relative `earthwork`s with
a ragged region band each), 18 `capao` mounds (dome `deposit`s with ragged
regions), corixo channels, and the brejo, a reed marsh of small pools in
the Tinta's crook east of town (`xt_brejo`, a child of `sau_marsh`).
Biomes by habitat: `xt_pantanal` (default), `xt_riverbank`, `xt_salina`,
`xt_cordilheira`, `xt_capao`, `xt_rainforest`, `xt_butterfly_wood` (the
island between the Saur's arms and round Pepen Witz, where the big
butterflies are), `xt_temple`, `xt_ceiba`, `xt_cerrado`, `xt_vereda`,
`xt_town`, `xt_bluff`, plus Saurischia's `sau_thunderfield` over the NW
plain and Jokulgil's `jk_birchwood`, `jk_erratics` and `jk_meadow` carried
over the south edge.

Three Maya centres, each a cluster of the existing `maya_*` structures
placed with age 1250: Wakah Chan (NE, by the ceiba), Chak Ek' (E, the
observatory) and Pepen Witz (SW, on a hill in the butterfly wood). The
temple biome is closed forest (`ruin.overgrowth` 1.0, crumble 0.8, moss
1.9), so trees, figs and vines grow out of the ruins. Sacbes are
`ribbon`s of kit `sacbe_overgrown` on a 1.2 m relative `earthwork` of the
same grassy material: from the ground a straight bank with a kerb stone
here and there. The Pepen Witz sacbe runs on, worn lower, to the confluence,
where two `sacbe_pier_ruin`s stand in the river (placed with `height`) and
one on each bank, and a last faint length climbs to the town. Los Almendros is a `town` (kit `los_almendros`, houses
`almendros_house` and `almendros_patio_house`, landmarks the church and
the ice house; about 60 houses). A `vent` of `rising_sheet` over one patio
house lets a sheet go up now and then. Los Nombres is a 10-house `town` at
the edge of Chak Ek' with painted-board `sign`s naming things. The
`steamer_wreck` (87 m) stands on the south-east ridge, with its old haul
swath (kit `haul_scar`, three `rotted_roller`s) running down to the sea; four
`jabiru_nest_tree`s stand in open grass. The ice road comes up from
Jokulgil's north edge at x 1412 (`network`).

Its `look.json` holds the greens toward olive (saturation 0.86, `site_lush` 0.6) and darkens and cools the shadows (ambient and the low end of the tint), so the trees sit in the land. The open ground is grass in clumps with bare patches between (`xt_floodgrass`, `xt_cerrado_grass`, and some 580 small `silt_bare` / `cerrado_bare` regions of `xt_flood_silt` and `xt_red_earth`). Rainforest and temple woods are planted after Jadewater's `karst_jungle`; the big trees are `xt_ceiba`, a kapok on broad plank buttresses under one full dome. Its crown is grown from the leaves inward (plant `boughs`, flora.rs `boughs`): some forty clumps are laid over the dome, then limbs grow out to them, forking and thinning by what each carries, so the canopy is shut and the forks show underneath. A tree plant's `vines` lists the vines it always carries (`plant`, `strands`, `loops`; flora.rs `carried_vines`), besides any its biome hangs on it by chance: the ceiba has lianas, some to the ground and some looped between limbs, and white morning glory. Trails use `xt_trail`, the footpath with a frayed edge (kit `fray`), and the sacbe banks are laid in short uneven lengths.

Anomalies: the two flower groves, yellow (`xt_yellow_grove`) in the north
plain and pink (`xt_pink_grove`) below Chak Ek', near-monochrome (three blossom morphs each), ringed by a petal-strewn edge
biome and stray trees further out, petals on
the ground and always falling; the rising sheets; the size of the
butterflies (`giant_morpho`, `king_swallowtail`, `cracker_butterfly`,
`white_witch_moth`). New animals: `rhea`, `giant_anteater`, `piranha`,
`boto`.

Engine changes made for it: a material's `rains` key names an fx it lets
fall all day in every season near the camera (fx/ambient.rs `rain`; the
grove blossoms use `petal_fall`); the sprite rule `"floating giant"` draws
a few pads 1.5-2.5 m across (`victoria_lily`); floating pads now lie 7.5
cm over the water with a smaller swell, so they no longer dip into it and
flicker.

### The catalogue

`--catalog DIR` renders everything one world reaches into a review page:

```bash
cargo run --release -- --world glassfall --catalog catalog/glassfall
```

Each biome gets a ground view along its longest run inside and an aerial;
each plant the roomiest specimen the world placed, close and with its
neighbours; each creature one in its habitat (under the water for fish),
one side-on against the sky, and its ages in a row; each find where it lies and against the sky.
Cameras test their line of sight against the voxels and turn until it is
clear. A run of Glassfall takes about ten minutes; `--match aspen,deer`
re-renders only those entries and keeps the rest, and `--only plants,creatures`
limits the kinds. `--hour` sets the light (default 11).

`catalog/` is gitignored. Open `DIR/index.html` straight from disk. Every
entry shows its pictures, what the engine made of it (how many were placed,
movement verb and mover, rig, size, biomes, which ages it comes in), its
library settings as chips
with colour swatches, the full entry folded underneath, and its spot on the
world map. Keys: `j`/`k` move, `1` good, `2` needs work, `3` bad, `n` writes
a note, `v` shows the pictures large. Ratings live in the browser, keyed by
world and entry, and survive a re-render (an entry rendered since its note is
marked). "Copy feedback" puts the rated entries on the clipboard as markdown,
with each entry's library file, ready to paste.

## How it works

- World (`crates/lur_world/src/world`): the chronicle, fields, biomes and flora described
  above, the `WorldSpec` file and noise for the random island, the chunk
  generator and the full-detail voxel store. Every generator function is pure,
  so any column can be generated on any thread, at any level of detail, in any
  order.
- Streaming (`crates/lur_world/src/stream.rs`): a quadtree picks a level of detail for each
  column of chunks. Full detail reaches the view distance (`--view`, VIEW
  DISTANCE in SETTINGS, default 128 m) but never past 128 m
  (`stream::FULL_DETAIL_M`, `--full-detail` to compare). The first coarse
  level reaches twice the view distance and each level after that twice
  again, so a 256 m view keeps its far forest and its far cover where they
  were and draws 128-256 m at half resolution. Worker threads (cores minus four, at most eight,
  `--threads`) generate and mesh columns nearest-first, below normal
  priority. A column that is no longer wanted keeps drawing until its
  replacement has loaded, so there are no holes and no overlap.
- Meshing (`crates/lur_world/src/mesh/mod.rs`, `crates/lur_world/src/mesh/`): greedy meshing with ambient occlusion
  into 16-byte quads, grouped by face direction. With slopes on, each ground
  corner moves to the mean height of the ground surfaces in the 4x4 columns
  around it (within four levels), and side faces move their edges to match;
  the module comment explains the rules that keep the surface closed. The
  third word holds the corner offsets and the neighbouring ground material
  with its share at each corner. A test meshes generated chunks and checks
  that every edge is shared. Merged quads meet smaller ones at T-junctions,
  where rounding leaves pinholes; the vertex shader grows flat quads by a
  thousandth of a metre to seal them. Tree corners are placed by surface nets
  on a blurred tree density. Leaning quads are regrouped by the axis they face
  most and sorted by lean, so culling can keep only the ones that might show.
- Rendering (`crates/lur_voxel_render/src/render`, `crates/lur_voxel_render/src/shaders`): one large storage buffer of quads
  (up to 1 GiB, or what the device allows) that the vertex shader expands,
  with a shared index buffer and no vertex buffer. Each frame the CPU culls
  chunks against the view, drops face directions that point away from the
  camera, orders them front to back and issues one multi-draw where the device
  supports it. Shadows are the three cascades described above. Rendering is
  4x MSAA or none (the setting; `--msaa 2` as well) into an HDR target, then the post pass (`post.wgsl`: tone mapping,
  the distance blur and sun rays, among others) and the HUD.
- Game (`src/game.rs`, `player.rs`, `physics.rs`, `entities.rs`,
  `creatures/`, `items.rs`, `models.rs`): a fixed 60 Hz step with
  interpolated rendering, box-versus-voxel physics with a two-voxel step-up,
  creatures in a hecs world, voxel models at a finer scale than the terrain.
  Walking off a ledge of up to two voxels snaps down instead of falling, and
  the eye height follows the body through a critically damped spring (about
  0.1 s), so steps up and down read as slopes.
