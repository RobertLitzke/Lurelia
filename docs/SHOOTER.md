# Shooters

A second kind of game on the same engine: guns, damage, and rules about what
happens when you die. The first one is an arena deathmatch on Slagdeck
(`worlds/slagdeck`), laid out as a classic arena. A later one might be an
open-world sniper game, so the split below keeps the rules out of the weapons.

## Three layers

| Layer | What it knows | Where |
|---|---|---|
| Weapons | one gun: its fire modes, damage, ammo, how it looks and sounds | `library/weapons/*.json`, `crates/lur_play/src/combat/weapon.rs` |
| Combat | firing a shot and what it hits: rays, flying shells, splash, push, damage to the player and to creatures | `crates/lur_play/src/combat.rs`, `crates/lur_play/src/combat/shot.rs` |
| Rules | health, armour, respawn, score, the loadout a world hands out, the HUD | `crates/lur_modes/src/shooter/` (a `modes::Activity`), `"shooter"` in `world.json` |

Combat never reads the rules, and the rules never reach inside a weapon. A
sniper game writes a different `Rules` (one life, no respawn, long sight
lines) and reuses both layers below it; an arena map writes only
`world.json`.

## A weapon

`library/weapons/<name>.json`, a library entry like any other. Two fire
modes, `fire` (left button) and `alt` (right), each one of:

- `hitscan` — a ray, `pellets` of them inside `spread_deg`, falling off over
  `range`. The minigun, the sidearm, the sniper rifle and the Digger's blast.
- `shell` — a body that flies at `speed`, drops at `gravity`, and bursts on
  what it touches: `splash` damage inside `radius`, `push` on whoever it
  catches (the player included, scaled by `self_damage` and `self_push` —
  that is the rocket jump), and `bounces` for scrap shards and razor discs.
  `bounce_keep` is the share of its speed it keeps through each bounce (0.45
  unless stated; the skipjack disc keeps 0.72 and has no fuse, so it ends on
  a body or on the wall after its last bounce, never in the air).
- `beam` — a ray held on a target rather than fired: `damage` is per second,
  the line is resolved afresh every step the trigger is down, and the store
  runs down at `rpm` rounds a minute while it is live. Both of the pulse
  gun's buttons.

Ammo is per weapon, `ammo_max` and `per_shot`; `ammo_max: 0` is a weapon with
nothing in it to run out of, which is the Digger. Guns that name the same
`ammo_type` take one kind of round out of one store: the sidearm and the
minigun are both `bullets`, so what either fires is gone from both and a pad
for either fills both, while each keeps its own magazine. Guns of one type must
agree on `ammo_max` (the validator checks). `rpm` sets the
cadence, `spin_up` the seconds before a minigun reaches it, `kick` how far the
view climbs, `mag` and `reload_s` the magazine.

The remaining fields are each one gun's own trick, and each is a few lines of
engine behind a number in a file:

| Field | What it does | Whose |
|---|---|---|
| `charge_s`, `charge_mult` | the shot is held back while the button is down and is worth up to `charge_mult` when it goes, which is when the button comes up; a full charge stays loaded until then | goo gun's alt |
| `stick_s` | how long a shell waits where it landed before it goes off; it goes sooner if somebody comes within reach. With a `goo_r` it is the glob's fuse | goo gun |
| `goo_r` | the shell lands as this many metres of real sludge voxels, which cling, slump, stack and set each other off | goo gun |
| `head_mult` | a ray, or a shell with no burst, through the top 18% of a body is worth this much more | sniper rifle, sidearm, harpoon gun |
| `zoom` | the right button narrows the view to this share of it and fires nothing | sniper rifle |
| `bore_r` | the ray cuts a tunnel this many metres wide through the world as it goes, and does not stop on a wall | none now (the bore's beam, before it became a slug) |
| `burst`, `burst_gap_s` | fires `burst` rounds at `rpm`, then waits `burst_gap_s`; a burst that has started finishes even if the button comes up | sidearm's alt |
| `splash.curve` | how the burst's damage falls from centre to rim: (1 - x) to this power, 1 a straight line; above 1 the centre and the reach are the same and the damage dies away sooner between (1.22 is about 10% less in all) | rocket launcher |
| `splash.crater` | the burst takes a ball of this radius in metres out of the world where it goes off; 0.33 is about four voxels of floor, and under 0.25 is the one solid voxel nearest the burst. Up to concrete and plain stone the ball is whole; granite and iron, harder than a blast's force of 4 (world/substance.rs `BLAST`), lose less, as the cube root of force over hardness, and an `unbreakable` material none | rocket launcher, minigun's alt |
| `burst_spread_deg` | degrees added to the spread for each round already fired in a burst | sidearm's alt |
| `ring` | the pellets go out evenly round the rim of the `spread_deg` cone, all at one speed, instead of scattered inside it | minigun's alt |
| `pierce_m` | metres of solid the round goes through, hollowing the way; on a charging mode, scaled by the charge | sniper rifle's alt |
| `guide` | radians a second a shell turns toward its owner's crosshair | rocket launcher's alt |
| `billow` | a beam drawn as billows of burning fuel thrown along the line (particles `flame_core`, `flame_stream`, `flame_smoke`) instead of a rope of light, this many times as thick, and voiced as a roar | flamethrower |
| `lodge_s` | a shell that strikes the world goes in nose first and stays this many seconds, doing nothing, then is gone. It cuts nothing going in, and only its owner's newest one stays | harpoon gun |
| `wake_m`, `wake_push` | a shell that passes within `wake_m` metres of a body and misses shoves it up to `wake_push` m/s away from its line, less the further off, once a body: a 0-damage `Hit` with a push | harpoon gun |
| `recall` | the mode fires nothing (`per_shot` 0). It calls back its owner's lodged bolt if their eye can see its tail, even mid-reload: `tear_w` voxels across come out of the face it was in, one voxel deep, and the bolt flies home at the mode's `speed` through anything, hitting every body within `pad_m` of its line once for the mode's `damage`. A bolt caught on its way home is a round back in the pouch. Bots press it when somebody not on their side stands on the line home, and with nobody about to fetch a bolt they can see (`duel::recall_worth`) | harpoon gun's alt |
| `ammo_type` | the store the gun's rounds come out of, shared with every gun naming the same type | sidearm, minigun |

A gun with a `zoom` may have an `alt` only if the alt charges: holding the
button scopes and winds the shot up, letting go fires it.

## The arsenal

Ten guns, on the digits 1 to 9 and 0, each one a different question about
range and timing, and the warhead past them:

| Slot | Gun | Left | Right |
|---|---|---|---|
| 1 | Digger | a three-metre blast that takes none of its own (head to the floor and ride the shove onto the gantry), and a spade that bites the wall while the handle is squeezed | a weaker squeeze that throws them much further |
| 2 | sidearm | a P90-style bullpup, 40 rounds along the top, half again for a head shot; takes the minigun's bullets | bursts of six that open out as the muzzle climbs |
| 3 | goo gun | lobbed globs that land as real sludge: they cling, stack and go off in a chain | hold to grow one glob, up to three times the burst |
| 4 | bore | slugs at 200 a minute, each through 0.6 m of wall and whoever is behind it; no magazine | half-metre blocks of the map's rock, lobbed, that stay where they land |
| 5 | arc gun | a beam held on a target, damage by the second | the same stream focused: half again the reach, steadier |
| 6 | skipjack | razor discs that bounce four times, out of a bright plastic toy | one that bursts where it lands |
| 7 | minigun | a wall of bullets after a spin-up | all six barrels at once: a ring of burning flechettes at the scrap gun's pace, each biting a voxel out of what it hits |
| 8 | scrap gun | nine shards you can watch fly | one shell lobbed whole |
| 9 | rocket launcher | a rocket that bursts on what it meets and takes a few voxels out of it | a guided rocket that follows the crosshair with a lag, a fifth weaker |
| 0 | harpoon gun | a bolt at 320 m/s with a flat drop, 65 and twice that in the head, one in the tube and 1.3 s to load; it stays in the wall five seconds, and one that goes close past somebody shoves them | calls the bolt back if you can see it: it tears a disc three voxels across out of the wall and hits everybody it passes on the way home for half |
| wheel | warhead | one slow rocket that clears a room and craters the floor ("Power-ups and the warhead") | the same, flown after the crosshair |

## Fire on the ground

A fire mode or a burst may carry a `burn`: `{"secs", "dps", "radius",
"self_damage"}` (`library::BurnDef`, `Combat::light`). A held beam lights
the floor where it ends, or the floor under it within 2.5 m when it is held
on a wall; a burst lights the floor under it. A stream held still feeds the
patch already there rather than lighting another, so one stream is one
fire, and at most 48 burn at once. Anybody whose feet are inside a patch
burns by the second, the one who lit it at `self_damage` (half unless
stated), and creatures too. It dies down over its last second. It is drawn
as tongues of flame in the overlay and lit like a small burst
(`Combat::flashes`). The flamethrower's stream leaves a patch that burns four
seconds after it is fed, and its lobbed fuel a wide one that burns for seven.
Bots do not yet walk round it.

## Weapon kits

A map names the arena's guns, but what a pad stands for is the gun's
`role`. Every weapon file names one (`weapon_kit::ROLES`), and the role
fixes the digit it sits on:

| Slot | Role | Arena | Realistic |
|---|---|---|---|
| 1 | melee | Digger | shovel (digs, like the Digger's spade) or knife |
| 2 | sidearm | sidearm | pistol |
| 3 | lobber | goo gun | grenade launcher |
| 4 | breacher | bore | anti-materiel rifle (goes through a metre of wall) |
| 5 | stream | arc gun | flamethrower |
| 6 | midrange | skipjack | assault rifle |
| 7 | heavy | minigun | machine gun |
| 8 | spread | scrap gun | shotgun |
| 9 | explosive | rocket launcher | shoulder rocket |
| 0 | marksman | harpoon gun | bolt-action sniper rifle |
| wheel | super | warhead | none: the pad comes off the map |

A kit (`library/weapon_kits/*.json`) lists the guns that may fill each role.
When a match starts, `weapon_kit::apply` swaps every gun the rules issue and
every weapon and ammunition pad on the floor for the kit's gun in the same
role. A gun the kit lists in its own role is left alone, which is why the
arena kit plays a map exactly as it was written; a role the kit leaves out
takes its gun and every pad for it off the map.

A role may offer more than one gun: the realistic kit's melee is a shovel or a
knife. One is drawn per role for the match (from the clock, or from the
world's seed in a run that has to repeat), and every pad of that role takes
it, so there is never ammunition lying about for a gun the map does not
have. The platform under a swapped pad keeps the map gun's colour
(`PickupDef::pad_of`): it says what kind of gun lies there, and that is the
role, so a spot reads the same whichever kit is in play.

Which kit: the launch screen's WEAPONS line, else the game's `kit`, else the
map's `shooter.kit`, else `arena`. `--kit realistic` does the same from the
command line. The realistic guns share ammunition the way real ones would:
the assault rifle and the machine gun both take `rifle_rounds`.

Both kits' guns are drawn at their real size ("What they look like"), and
the marks on each model are how a bot carries it (`figure::Grasp`): a long
gun in the shoulder with the left hand on its fore-end, a rocket tube higher
over the shoulder, a pistol out in both hands, a knife in the right hand
only, a shovel in both on its haft. A knife or a shovel rests raised and
swings rather than recoiling, in the player's view and in a bot's arms alike.

## A game's own mechanics

A kit picks which guns a match has; a game file can also change how they
and the ground behave, for its own matches only (`crates/lur_play/src/tune.rs`). There are
three layers: the engine's rules (the walk, the physics) are the same
everywhere, the library's entries are what every game gets by default, and
a game's overrides sit on top.

- `weapon_tune` is JSON merged onto each weapon's own file when a match is
  armed: `"*"` for every gun, then the gun's role, then its name, later ones
  winning. Objects merge key by key, so `{"fire": {"kick": 0.6}}` changes
  only the kick, and `{"times": x}` scales a number instead of replacing it
  (and is skipped where the gun has no such key: a shovel has no reload).
  The party bots' guns are tuned the same way.
- A tune can also switch on mechanics no weapon file uses, which the code
  carries for whichever game wants them and leaves off everywhere else.
  The first is `move_spread` on a fire mode: degrees of spread added for
  each metre a second of speed over the ground (`per_mps`), up to
  `most_deg`, and `air_deg` more off the ground, for the player and bots
  alike (`library::MoveSpread`). The crosshair's gap opens with it, and
  with a burst's bloom, so what it shows is the spread a shot would go out
  with now. New ones go the same way: an optional
  block with its own numbers, absent by default.
- `terrain_pace` is the share of their pace bodies keep on each terrain
  class (`world::survey::terrain`): marsh (ankle-deep or wading water),
  town, beach (sand underfoot), forest, rock, flats, meadow, ground. The
  classes come from the survey's channels and the material underfoot, not
  from biome names, so a new biome falls into one without being listed.
  `Player::ground_pace` carries it, set each step by the shooter.

The zombie game is the only one that uses either so far ("The zombie
round").

## The bench

`lurelia --world duelbox --duel 8 --duel-seconds 45` (src/tools/duel.rs).
`--kit realistic` benches that kit's guns instead, every gun a role offers
(the shovel and the knife both), with the map's pads swapped as a match
swaps them.

The bench is how the numbers in the weapon files are tuned. A live match on
Slagdeck cannot settle one: two bots on a map with a pit and three
galleries spend most of a round out of each other's sight, the map hands out
all ten guns, and what comes out is which gun the bots *chose*. So
`worlds/duelbox` is one empty room -- fifty-eight metres by thirty-four, flat,
roofed, no cover, no height, no pickups, two spawns at opposite ends -- and
the bench forces one weapon per fighter with `Shooter::arm`. Both bots are the
same person with the same aim, so skill cannot be the difference, and the
player is parked outside the room, because a body standing still in the middle
of a weapons bench is a free kill that goes to whichever gun reaches it.

Two passes. The **bench** gives both bots the same gun and reports how it
behaves: kills a minute, what share of rounds land, what a round is worth when
it does, damage a minute, the range the fight happens at, and how much of the
firing is on the right button. The **table** fights every gun against every
other, both ways round so the spawn is not what wins, and scores net kills.
A round of eight takes about a minute, and the same arguments give the same
table every time -- there is no wall clock in the loop.

`--duel-bots K` puts K bots in each bench bout, all with the gun, and
`--duel-kills N` ends a bout at the first to N kills with `--duel-seconds`
as the cap; `--duel-bench-only` skips the table and prints a summary line
(mean kills a minute, their spread across the guns, the slowest against the
fastest, mean accuracy). Two bots on a full-size map rarely meet, nobody
dies, nobody respawns with rounds, and the bench measures who ran dry; four
bots to 15 kills is a match's pace. A beam counts a hit for every step it is
held on somebody, so its accuracy is not a share and the summary leaves it
out.

It runs on any world with a `shooter` block, and should be run on two. On a
map with pads it drops the weapon pads and any ammunition for a gun nobody in
the match carries, so the only thing on the floor is health, armour and
rounds for the two guns being asked about.

**The standing is a property of the map, and one map is not an answer.** The
same ten guns, the same bots, the same session: the minigun is first in the
empty room and near the bottom on Slagdeck, and the skipjack is last in the
room and in the middle on Slagdeck. Hitscan wins where there is nothing to
hide behind and loses where there is, and a weapon whose whole use is a
corner cannot show it in a room with none. Slagdeck is the arena, so Slagdeck
is the authority on the numbers; the box is a control that isolates the gun
from the map, which is what makes it the right instrument for a *mechanism*
and the wrong one for a balance pass. `shots/guns/duel_slagdeck.txt` and
`duel_duelbox.txt` are both tables as they stand.

What the box cannot see at all: `WANT_FAR` pins the fight at about sixteen
metres, so neither a marksman's gun at four hundred nor the scrap gun's cone at
touching distance is ever the question.

## What they look like

Every weapon is a voxel model drawn at its real size (`crates/lur_play/src/combat/real/`),
drawn as an ordinary entity rather than a HUD overlay, so it takes the light
of the room it is in. Each model fills its 32 grid along its length, marks its
grip, muzzle, butt and where the left hand goes, and is scaled so muzzle to
butt is its length in centimetres: the sidearm is 48, the minigun 115, the
sniper rifle 135; in the realistic kit the pistol is 19 and the anti-materiel
rifle 145. `the_real_guns_are_their_real_size` checks the marks and the
lengths. The marks are also the hold (see "Weapon kits"): where the bot's
hands go, where the muzzle flash and the shot leave from, and how far out a
long gun sits in the player's view, which is pushed out until its butt is
half a metre ahead of the eye so a long stock does not fill the screen.

The arena's guns are painted the way the realistic ones are, gunmetal,
black, tan and silver, with one or two colours of their own so each reads
across a hall: the skipjack's orange plastic and blue disc drum, the goo
gun's lit jar, the bore's yellow core drill and plasma bit. The palette has
sixteen slots for that paint (64..80, `real::c`), four of them lit. The
minigun's six barrels are a model of their own (`arena_c::minigun_barrels`,
`viewmodel::BARRELS`) that spins about its axis in the player's hands.

In first person the gun is held by a pair of arms (`hold::arms`): gloved
hands on the grip and the fore mark, or both on the grip for a pistol and
one for a knife, with a forearm and an upper arm each solved back to a
shoulder fixed under the eye (`hold::elbow`, two bones, the elbow bent down
and out). Long guns are held further out than an arm reaches, so the
shoulder slides along the line toward the hand until it does; it is below
the frame and nobody sees it move. A reload rolls the gun in toward the
middle with its magazine well to the free hand, which goes to the magazine,
away below the frame for a fresh one and back (`Hold::reload`, the gun's
`reload_frac`). The minigun is carried lower and further right than the
other long guns, at the hip, so its drum does not fill the corner.

`--gun-sheet` lays a kit's guns out side by side at one scale (`--kit`, the
arena's by default; `--sheet-guns` keeps a few), turned through half a
revolution, which is the only way to see a model that is otherwise only ever
viewed from the one place it is held. `--bot-sheet --sheet-guns a,b` stands a
bot holding each, still on the top row and swinging or firing below.

Two things show a gun working, both set in code (`combat/brass.rs`) rather
than in the gun's file. Every fourth minigun round (`TRACERS`) is a tracer: a
bright streak 3 m long with a fainter tail, flying down that round's real line
at 280 m/s and stopping where it hit, drawn for everybody whoever fired it.
The other rounds keep their thin flicker. Guns that throw brass (`BRASS`: the
minigun, sidearm and sniper rifle in the arena, the realistic kit's rifles and
pistol; shotgun shells from the shotgun) eject a spent case to the right and
up from the muzzle's side for every round, the player's and every bot's. A case
is a particle (`library/fx/casing.json`, `casing_shell.json`) that falls,
bounces with `bounce` of its speed (a new `FxDef` key) and rings on each hard
bounce (`Kind::Clink`, at most `CLINKS` a step). Each kind keeps to its `most`
(48 cases, 16 shells), the oldest going first, and lies for under three
seconds.

## A weapon that writes to the world

The bore, the Digger, the goo gun and the rocket's crater change the map. An
activity is handed the store to **read** and not to write, because the store,
the streamer and the chunks the mesher is rebuilding are one thing and `Game`
owns all of it.

`ActivityCtx::edits` is the seam that lets a weapon write. A weapon pushes
`([x, y, z], material)` onto it, `Game` applies the lot with `Streamer::edit` at the end of the tick,
and the mesher rebuilds what changed. Two rules fall out of where the seam
sits, and both are deliberate:

- **Nothing an activity writes this tick can be read back this tick.**
  Anything that places voxels has to keep its own account of what it put
  where, which is the right discipline anyway.
- **The floor rule is `Game`'s.** Nothing more than `BURIED_LIMIT` below the
  generated ground may be taken away, because the world keeps no detail down
  there and a hole into it is a hole out of the world. `Game::dig` knows
  that; the bore does not have to, and should not.

`Combat::bore` walks the ray in quarter-metre steps -- the voxel edge -- and
takes every voxel within `bore_r` of the *line*, not of the step, or the
tunnel comes out as a string of beads. The ray itself does not stop on the
wall it is eating: it reaches its full `range` and hits whoever is behind it.
No gun uses `bore_r` now: the bore's left button is a slug with a
`pierce_m`, hollowing 0.6 m the way the anti-materiel rifle does, and the
code stays for a mode that wants a whole tunnel.

### The spade

The Digger is the other way round: it takes one ball out of the first wall it
reaches and stops there. `dig` on the weapon (not on a fire mode) gives it a
`radius`, an `rpm` and a `range`, and `Combat::bite` cuts the same ball
`Game::dig` cuts out in the world -- 0.45 m at 430 bites a minute, which is
the rate a shovel works at.

The clock is the weapon's own and not the fire mode's: the blast goes off at
84 rounds a minute and the spade bites at 430, so one squeeze of the handle
does both at its own pace. `Held::pull` reports it as `Pulled::dig`, which is
why a bot gets it for nothing -- the player's path and `bots_fire` both read
the same field, and a bot at the bottom of a borer hole can cut its way out
of it.

### Sludge is matter

The goo gun is the harder half: the bore only takes
voxels away, and a glob has to put them somewhere and then live there.

A shell with a `goo_r` that finds a body still bursts on it. One that finds a
wall, a floor or the end of its fuse lands as a ball of sludge voxels
(`library/materials/sludge.json`) laid wherever there is air for it, and
`combat::sludge` keeps it from there: its own list of voxels, its fuse, its
burst and whose it was.

What a blob does each tick is all there is to the physics, and it is enough:

- **It clings to any face it touches** -- a wall, a ceiling, the floor, or
  another blob. That is what sticks a glob to a wall, and it is also
  what makes globs stack, so a doorway can be filled or a step built.
- **With nothing adjacent at all it slumps**, a voxel at a time, five metres
  a second and no acceleration: sludge oozes. Bore away what a stack stands
  on and the stack comes down.
- **It goes off** when its fuse runs out or somebody comes within reach, and
  its burst lights the fuse of every blob it reaches rather than setting
  them off inline. Each link of a chain is its own bang, 0.08 s apart, and a
  chain of forty cannot run away down the call stack.

Two things in there are forced by the seam rather than chosen:

- The store answers for the world and a `claimed` set answers for the
  sludge, because a blob laid this tick is not in the store until `Game` has
  applied the edits. Neither is asked about the other.
- **A burst waits one step.** The voxels go back to air on the queue, and the
  burst happens on the next tick, when they are gone. A burst resolved in
  the same tick goes off in the middle of its own glob, and `burst` checks
  that it can see each body it hurts -- so it would see nothing and touch
  nobody. One step is 1/60 s and reads as the same bang.

The cap is forty blobs on the map at once; past it the oldest is given a
zero fuse, so a held trigger reads as a chain going off rather than as a glob
vanishing.

## The arena rules

`"shooter"` in `world.json`:

```json
"shooter": {
  "weapons": ["minigun", "rocket_launcher", "scrap_gun"],
  "health": 100, "armour": 0,
  "respawn_s": 4.0,
  "spawns": [[x, z, bearing], ...],
  "fall_damage": false,
  "give_all": true
}
```

`respawn_s` is how long the dead wait: 4 s by default and in every world the
game lists (duelbox, a bench instrument, keeps 2 s). `give_all` hands out every weapon full at spawn. Without it a respawn hands
back the lowest gun that takes ammunition and everything that takes none --
the sidearm and the Digger -- and the rest are on the floor as pads.
An ammunition pad for a gun you are not carrying still hands its rounds over
(`ammo_without_gun`, on unless a world's `shooter` block says `false`): they
are kept for the gun and given with it when you find it, and lost at a death,
as in the older arena shooters.
A weapon with no ammunition is never taken away, because there is nothing for
a pad to give it back and a slot that could never be filled again is worse
than a weapon everybody has.

Slagdeck has weapon pads but runs with `give_all` on, so for now its weapon pads
only top up ammunition. With it off, a bot that ran its guns dry and had nothing
to swap to stood about unarmed; the floor becomes the whole economy again once
that case is handled.

## Two sides

The launch screen offers the games a world lists in `"games"` in its
world.json, its own first: `["ctf", "team"]` on a flag map, `["deathmatch",
"team"]` on any other arena (`launch::games`). Each is a file in
`library/games/`, which may state rules of its own over the map's (Slagdeck
also lists `instagib`: one rifle, one hit, a bare floor). A world with no list
is offered whatever its blocks allow. TEAM DEATHMATCH and CAPTURE THE FLAG both set
`ShooterDef::teams`, and `shooter/teams.rs` deals the sides: a bot the world put
on a side stays there (`BotDef::team`), the rest go to the shorter side, and
the player joins the side the launch screen named or the shorter one. Side 0 is
cyan and side 1 magenta, the first and third of `avatar::TEAM_COLOURS`, each
shaded a little per bot. A world's own bot colour is not used in a team match.

The rest is one rule applied in a few places:

- A teammate's round does `friendly_fire` of its damage (0 unless the world
  says otherwise) and all of its push, so a rocket still lifts a teammate. A
  blow from anything that can also hurt its own firer (a burst with
  `self_damage`, a shell with `self_hit`: rockets, goo, scrap, the skipjack)
  lands in full whatever `friendly_fire` says. It
  scores no hit, sets no blame and does not count as a blow on a bot
  (`Shooter::settle`).
- A teammate killed by one is nobody's kill (`down`).
- A body comes back at its own side's spawns (`SpawnPoint::team`), as far as
  it can from the other side.
- In team deathmatch a side's kills between them reach the target
  (`round::Goal::TeamKills`). The scoreboard groups the sides.

## Capture the flag

```json
"ctf": {
  "flags": [{"team": 0, "at": [x, z]}, {"team": 1, "at": [x, z]}],
  "captures": 3,
  "time_s": 600,
  "return_s": 25,
  "need_home": true,
  "carrier_pace": 1.0
}
```

`carrier_pace` is the share of their pace a fighter keeps while carrying a
flag (1, the default, for all of it; it is clamped to at least 0.1). It
goes on top of haste and the ground's pace, for the player and the bots.

`shooter/flag.rs` owns the flags the way `pickup.rs` owns the pads, and
decides every move a flag makes:

| From | What happens | To |
|---|---|---|
| Home | an enemy comes within 1.3 m of the stand | Carried |
| Carried | the carrier dies | Dropped where they fell, on the floor under it |
| Dropped | one of its own side comes within reach | Home, a return |
| Dropped | an enemy comes within reach | Carried |
| Dropped | `return_s` runs out, or it lies in burning ground or the void | Home |
| Carried | the carrier reaches their own stand with their own flag home | Home, a capture |

Everything else listens to the `flag::Event`s that come out of a step. The
scores count grabs, captures and returns, the feed gets a line, the player gets
an alert across the top of the screen worded for their side (`Shooter::heard_flag`),
and the team brain re-plans at once (docs/BOTS.md, "The team"). The match ends
at the capture count or on the clock, a level match on the clock being a draw
(`round::Goal::Captures`). The command line plays a world's own count and
clock; the launch screen overrides them.

The HUD in a team match has the sides' scores top middle with the clock
between them and, under each, where its flag is: HOME, TAKEN and the carrier's
name, or DOWN and the seconds before it goes home. A player carrying a flag
gets a pulsing border in its colour. `Activity::marks` puts markers on the
screen through walls, pinned to the edge when off it (`modes::draw_marks`,
projected by `Game`, which has the camera). The shooter marks a flag lying
anywhere, a teammate carrying one, our own flag on an enemy's back while one
of our bots can see them, and home while the player carries. These are the
same things a bot's side may know.

A flag is a lit pole and cloth in the side's colour (`avatar::FLAG_M`), on its
stand, lying where it fell, or across a carrier's back. A stand is a lit ring
on the floor (`STAND_M`), there whether or not the flag is. A flag away from
its stand has a tall column of light over it.

`--validate` checks a CTF layout (`teams::check`): a flag for each side within
3 m of a nav node, two spawns a side, a route from each side's spawns to the
other flag and from there home, and the two sides' runs within a tenth of
each other.

The two CTF worlds are written by their scripts, which lay the structure, the
nav graph, the spawns, the flags and the pads together. `worlds/ctfbox/make_box.py`
writes the bench room. `worlds/sluice/make_map.py` writes Sluice, which is
mirrored about its middle by construction (every box is laid twice): two pump
yards across a drained spillway, joined by a gantry three metres up along the
north wall, the spillway floor two metres down with three gate pillars in it,
and a roofed culvert with a dog-leg along the south wall. Its outer walls,
the wall across each yard and the stands are `ctf_wall` and `ctf_stand`,
whose substance is `unbreakable` (`library/substances/`), so Sluice issues the
bore: it opens the channel, the culvert and the gantry, never a way round a
yard or out of the map. Ctfbox issues neither the bore nor the Digger. In any
CTF match the shooter drops a cut that would take a stand's floor or the air
over it (`Flags::keep_stands`, 1.5 m round and 2.5 m up), which covers the
maps whose stands are only a flag on the floor (Megalith, Starfall). A round
that pierces walls stops at an unbreakable one.

## Mutators

A mutator changes a match without being a game of its own. Each is a file in
`library/mutators/`, read by `src/mutators.rs`:

```json
{
  "name": "one_gun",
  "title": "ONE GUN",
  "help": "Everybody carries one gun; every gun pad hands out its rounds.",
  "rules": {"pickups": false},
  "hooks": {"one_gun": {"gun": "rocket_launcher"}},
  "excludes": ["no_pickups"],
  "games": ["deathmatch", "team"]
}
```

`rules` takes the same keys a game file in `library/games/` takes
(`weapon_tune`, `terrain_pace`, `pickups`, `gravity` and the rest), and goes
on after the game's own. A mutator that only sets keys needs no Rust.
`hooks` names behaviours written in Rust, each with its params; a missing
params object means the defaults, and an unknown param is refused when the
library loads. `excludes` lists mutators that cannot run with this one (either
side may name the other), and `games` the games it is offered for (all when
missing).

A hook is a type that implements `Hook` in
`crates/lur_modes/src/shooter/mutators.rs`, plus one line in `build` there.
The match's `Rules` are wrapped in `Mutated`, which asks the game first and
then each hook, so a hook can change a hit before it lands (`judge`), react to
one (`landed`) or to a kill (`killed`), arm a spawn (`shape`), take the round
over (`round`, `totals`) and draw over the HUD. Gravity is the one rule the
shooter does not hold: `gravity` multiplies the world's own, applied when the
match starts.

The ones there are:

- LOW GRAVITY: `gravity` 0.4.
- VAMPIRE: a share (0.3) of the damage you land comes back as health, up to
  your maximum. Not off a teammate or yourself.
- HEADSHOTS ONLY: a hit anywhere but the head lands at a quarter of its
  damage, and guns that pay for a head pay twice as much there. Your own blast
  hurts in full. Bots rarely aim at a head, so a bot-only match under it has
  few kills.
- NO PICKUPS: a bare floor and every gun from the start.
- ONE GUN: everybody carries `gun` (the rocket launcher); weapon and ammo pads
  hand out its rounds.
- FRAGILE WALLS: every gun's craters four times the size.
- THE RELIC, below.
- JUGGERNAUT, below.
- GUN LADDER, below.

The launch screen and the arena page have a MUTATORS line when the game has
any to offer. It opens a checklist: tick as many as you like, and one that
clashes with a ticked one is greyed out. The choice is kept per world and
game. The opening banner and the scoreboard heading name what is on.
`--mutators a,b` picks them from the command line.

There is no weather mutator: the weather comes from the launch screen's own
lines rather than the shooter's rules, so it would need a path of its own.
Instagib stays a game, because it replaces the whole armoury.

## The relic

THE RELIC is a mutator that changes how a match is won. One relic rests on a
point. Touch it and you carry it, drawn on your back and marked to everybody
through walls. Die and you drop it where you fell; it goes back to its point if
it falls out of the map, into hurting or burning ground, or lies untouched for
`return_s` (20 s).

The match runs for a fixed time (`minutes`, 5, with a MINUTES line on the
launch screen while the relic is on) and has no kill target. The holder earns
relic points each second, 1 in the first third of the match, 2 in the second
and 3 in the last (`rates`), with a banner at each step. Killing the holder
pays a `bounty` of 10. The most relic points wins, a side's total in a team
game. A tie goes to whoever holds the relic at the end (or their side), then
to the most kills, then the fewest deaths; a team game level on all of that is
a draw. Kills still show on the board, which sorts by relic and has a RELIC
column.

The point is chosen on its own: the damage amp's pad if the map has one, or
else the nav node nearest the middle of the spawns that is more than 4 m from
any of them. A map can name its own in the mutator's file,
`"points": {"porch": [x, y, z]}` (or `[x, z]`) inside the hook's params.

Bots treat a loose relic as an errand worth more than any pickup. The holder
runs to a node clear of the others and fights less; its teammates escort it;
everybody else knows where it is and goes for it. In a five-minute bot match
on Porch the relic was taken nine times and the three bots finished on 320,
206 and 121.

The HUD shows the clock, the relic's state (AT REST, HELD BY name, DOWN with
the seconds before it goes back) with its rate, and your score against the
leader's. Taken, dropped and back use the flag's sounds and banners; each step
up in value, the last 30 seconds and the result have their own
(`docs/JUICE.md`).

## The gun ladder

GUN LADDER (`shooter/ladder.rs`, `library/mutators/gun_ladder.json`) is a
deathmatch where every kill hands you the next gun. Everybody starts on the
first rung with that rung's gun and nothing else; a kill moves the killer up a
rung, the gun changing at once and full. The last rung is the digger, and a
kill with it finishes the ladder and wins the match. The rungs are the file's
`rungs`, strongest and easiest first: rocket launcher, minigun, scrap gun, arc
gun, skipjack, harpoon gun, sidearm, digger. Eleven rungs (with the goo gun,
bore and sniper rifle) were too many: bots on Porch kill at about two a minute
between three of them, and nobody finished on Slagdeck or Megalith in ten
minutes. With eight, a bot finished Porch in 7:41 and Megalith (five bots) in
5:45; Slagdeck's two bots made eight kills in ten minutes, as they do in a
plain deathmatch, and the clock decided it. The digger's rung was never where a
match stalled (21 s and 7 s on it): the longest anybody sat on a rung was 2 to
4 minutes on the minigun, arc gun or skipjack.

- There are no weapon or ammunition pads; health, armour and power-ups stay.
  A rung's gun is filled whenever it falls under `refill` (half) of its most,
  so nobody runs dry.
- A death credited to nobody (your own blast, the void, the floor) costs a
  rung, never below the first. A death to the floor or the void after
  somebody's blow is theirs, as everywhere in the arena, so it moves them up
  and costs the one who fell nothing.
- With a clock (`minutes`, 10, or the run's own), the highest rung when it
  runs out wins, then the most kills.
- `tune` is weapon tuning for these matches only: the digger's blow is half as
  hard again and reaches a little further, so the last rung does not stall.

It is offered for deathmatch only. In teams a side's kills would have to be
pooled or split, and either way one fighter's ladder decides for everybody;
capture the flag is won by flags. It excludes ONE GUN and NO PICKUPS (which
fight it over the guns) and THE RELIC (which fights it over the result).
JUGGERNAUT can run with it: it grows whoever is highest on the ladder.

The HUD shows the clock, your rung and gun, the next gun (or A KILL WINS IT on
the last rung) and the leader's rung. The board and the final board have a
RUNG column and sort by whoever finished, then the rung; the Tab sheet says
TOP for whoever finished; the final board's
heading says FIRST TO THE TOP OF THE LADDER. Its moments are in
docs/JUICE.md. Bots need nothing new: they hold one gun and fight with what
they have, and close in with the digger as they always do.

## The juggernaut

JUGGERNAUT makes the leader bigger and so easier to hit. It gives no extra
health, armour or damage, and does not change speed or fire rate. It is
`library/mutators/juggernaut.json` and `crates/lur_modes/src/shooter/juggernaut.rs`.

A fighter's size follows its lead over the lowest score on the board: one
`step` (0.08) bigger per point of lead, up to `cap` (1.8, ten steps). In a
deathmatch a point is a kill. Under THE RELIC it is `relic_points` (25) relic
points, and in capture the flag a capture counts as `capture_points` (3)
kills. In a team game each fighter is sized by its own score, never the side's.
A benched player is left out of the lowest. Size eases toward its target at
`grow_per_s` (0.4 a second), stays through death and goes back to 1 at a new
match.

The size multiplies the hit box (`Hitbox` height and width), so the head zone,
splash and the bots' aim point (`Foe` height, so `chest()`) grow with it. The
drawn body, the held gun, its lamps, the carried flag and the relic on the back
scale too. The moving body does not: movement, step-up, crouching and the eye
keep the normal size, so a grown fighter goes through every door and tunnel a
normal one does. In a low tunnel the drawn head can go into the ceiling.

The fighter with the most steps, at least one, is the juggernaut. A tie keeps
the one there is, or makes none. Becoming it gets a banner (NAME IS THE
JUGGERNAUT) and a feed line; each further step gets a GROWS callout. The final
board marks the juggernaut's row with JUGGERNAUT in pink.

Ten-minute bot-only matches, one run a map with and without (no player, the
leader's deaths a minute, then the gap between first and second):

| Map | Plain | Juggernaut |
|---|---|---|
| ctfbox | 3.0, 4 | 3.9, 2 |
| megalith | 0.4, 3 | 0.5, 0 |
| porch | 0.9, 1 | 1.0, 2 |
| sluice | 1.9, 3 | 2.3, 2 |
| starfall | 0.9, 0 | 0.8, 0 |
| transmission | 0.6, 3 | 0.4, 3 |

The leader died more often on four of six maps (1.28 against 1.48 a minute on
average) and the gap at the top narrowed from 2.3 to 1.5 kills. A headless run
is repeatable, so each map had one run and the numbers are a hint, not a
measurement.

`--bot-sheet --mutators juggernaut` poses pairs of the same build, one normal
and one at the cap, for checking how a grown fighter looks in a doorway.

## How a body moves in an arena

The arena's movement is `crates/lur_play/src/player.rs`, behind one flag. `Player::arena` is
set off the world's modes for the player and by the shooter for a bot, which
walks and never rides, and it turns on four things at once:

- **The running pace is a sprint.** 8.3 m/s with nothing held, where a
  walking world does 5. An arena is a place you cross, not a place you hike.
- **Shift is a boost, not a sprint**: 15% over the pace, out of a meter that
  empties in 1.6 s and refills in 4.5 -- `Ride`'s bargain for the bike, down
  to the lock that will not let a boost restart on the dregs. A key you can
  hold forever is not a decision; a meter is. It is the lowest bar in the
  bottom-left corner of the HUD.
- **A direction key tapped twice is a dodge**: 12.2 m/s that way and a little
  lift, which is hard enough that the air-control branch keeps it rather than
  steering out of it. Two presses inside 0.26 s, with a release between them,
  so holding a key is never a dodge.
- **Space inside 0.34 s of a dodge is a dodge-jump**, which lifts 9.1 m/s
  against a standing jump's 7.6 and carries the dodge's run with it. It
  stands in for the ground jump rather than coming on top of it.

`air_jumps` is 3 in an arena and 1 out in a world, where a double jump would
undo every climb and drop the terrain is laid out for. An air jump *sets* the
climb rather than adding to it, so falling fast and jumping still gets you up
and rising fast gains nothing by it.

A world may set its own gravity (`"gravity": {"g": 0.3}`, GUIDE.md "Gravity").
Starfall does: every jump goes about three times as high, and a body in the
air there is steered by its keys however fast it is going.

A bot is the same body with the same flag, so it boosts and triple-jumps for
nothing, and it dodges too -- by tapping the keys, not by being handed a move
the player has not got. `steer::Tapper` is the hand; `Duel::may_dodge` is the
habit of keeping moving and `Duel::struck_dodge` the reaction to a blow
landed, which gets it off the line it was hit along. docs/BOTS.md has why a
dodge needs a hand rather than a flag, and what it is worth.

## The dead

A fighter who is down is no longer driven: the body keeps its box and is moved
by gravity and the walls alone (`physics::tumble`), with whatever killed it
still in it. Every hit carries a `fling` beside its `push` -- a shot tips a man
over along the line it came in on, a burst throws him -- and the two are
separate numbers because `push` is a living fighter's footing, which the rocket
jump is tuned against, and a corpse should go further than a rocket jump is
worth. Under `FLUNG` metres a second the body simply drops where it stood.

A bot a burst kills (`Hit::blast`: a burst, or a shell that bursts) comes
apart instead (`shooter/gibs.rs`): every bone's part and the two chest lamp bars
fly off from the pose it died in, bounce and settle, and are gone when it
respawns. Every dead bot's lamps flash white and gutter out over most of a
second (`lamp_dying`), with sparks off them at the moment of death.

What the player sees of their own hits: a hit marker of four diagonal dashes,
longer for a bigger hit and red on a head shot; a red and white X on the
killing blow; and KILLED NAME, with medals under it for kills less than three
seconds apart and other feats (`shooter/feats.rs`). The words are the juice
layer's (docs/JUICE.md), plain with juice off, and ordinary zombies get none.
The feats, most telling first: two or more with one blast (TWO WITH ONE),
FIRST BLOOD, the streak, CARRIER DOWN on a fighter holding a flag, PUSHED IN
when the slag or the void finished what the player's blow started, OUT OF THE
AIR on a bot caught off the ground, FROM ABOVE when the player had been in
the air most of a second, LONG SHOT from 40 m or more, PAYBACK on the
player's nemesis (below), REVENGE, RIVAL, RUN ENDED, CLOSE CALL, and every
fifth kill without dying. The same list is worked out for every fighter's
kills (`Kill::earned`), so the final board can count anyone's medals, but
only the player's are told. Two fit under the
name. A bot's run is news to everyone: every fifth kill it makes without
dying puts NAME IS ON A RUN up as a callout.

While the player is dead the camera stays where they fell (`shooter/show.rs`).
It sinks most of a metre, turns to whoever killed them over half a second,
and narrows the view on a killer more than 12 m off, as far as half the
usual width. The HUD says who it was, the gun they are holding and the
health they kept, low on the screen so the killer stays clear. A death to
the player's own blast, or to the floor with nobody to blame, keeps looking
the way it was facing.
Being hurt shows as red arcs round the crosshair toward what did it.

### The kill camera

When another fighter kills the player, the respawn wait first shows the last
3.5 s again through the killer's eyes, ending on the kill
(`shooter/killcam.rs`). It is a real replay, not a camera following the
killer live. The arena records itself 30 times a second into a ring of the
last 6 s (`crate::replay::Ring`, with the arena's samples in
`shooter/tape.rs`): every fighter's place, facing, eye, pose, gun in hand,
colour and lamps, every shell in the air and every tracer and beam. The
replay draws the fighters and the shots from that recording, the killer
left out so the view is clean, and the world as it is now. Nothing is
rewound: holes blown since stay blown, and the match goes on underneath
with the respawn clock untouched. The last second narrows the view a
little onto the kill. A bar along the bottom shows how far it has got.

The caption is the juice layer's (`ArenaMoment::KilledBy`, recipe
`arena_killed_by`): KILLED BY NAME in the banner lane, and under it
NEMESIS where it applies, the gun, the killer's health left and this
match's score between the two ("YOU 2 - 3 SLAG"). With juice off it is
plain text. The HUD adds KILL CAMERA and FIRE OR JUMP TO SKIP, which leaves
it for the ordinary death view above. It never delays a respawn: it is
fitted inside the wait, and a wait or a recording too short for a second of
it shows none.

There is none for a death to the void or the floor, a fighter's own blast,
in the zombie round (`Rules::kill_camera`), for a benched player or in a
`--no-player` run, or with KILL CAMERA off in SETTINGS (`Settings::kill_camera`,
on by default). The recorder knows nothing of the kill camera, so a play of
the match or a kart highlight can read the same kind of ring. Headless,
`--kill-me S` has the bot most nearly facing the player kill them S seconds
in; run the same command with several `--frames` counts to get frames through
the replay.

## Head to head

The player has a record against every bot with a name of its own, kept in
`rivals.json` in the save folder beside the race records (`saves/rivals.json`
by default; `shooter/rivals.rs`). A bot is known by its name whatever its
skill, so the record follows it from map to map, with the split by skill
kept under it. Numbered stand-ins (BOT2) and a guest's seat (P2) are not
kept. For each bot it holds matches played together, matches the player
finished above it on the final board, the player's kills of it and its kills
of the player, how the last match went and the run of matches going the
same way.

Kills go in as they happen, so a match left early still counts them; a
match counts as played only once it is over. Team games and capture the flag
count, against the other side's bots; the zombie round does not
(`Rules::records`). A headless run keeps no record unless `--save` names a
folder other than `saves`. An older file, or none, loads as an empty record.

A bot that has killed the player twice or more without being killed back is
their nemesis; the one with most such kills if several. The word goes beside
it on the stats sheet, the final board and the kill camera's caption.
Killing it is PAYBACK (`Kill::payback`, recipe `arena_payback`), which says
REVENGE and more, so it takes REVENGE's place.

Tab during a match puts up the stats sheet (`shooter/sheet.rs`): every
fighter's numbers so far, best first, with the player's own row picked out,
and the head-to-head with each bot under it, this match and all time. Tab
again takes it down.

## The final board

The board comes in a step at a time with juice announcements on
(`round::Round::timeline`): the winner's name in the arena's victory
lettering, then the rows from last place up, each sliding in with its
numbers counting up, then the player's own numbers counting up in a YOUR
MATCH panel down the left, the awards one at a time, and last the
head-to-head lines under that panel. Each step has a sound through the
juice layer (`ArenaMoment::Reveal`, recipes `arena_board_*`), a lead that
changed hands this match louder than the rest ("YOU NOW LEAD SLAG 14-12").
Fire, jump or Enter finishes it at once. With juice off everything is up
together.

YOUR MATCH has damage dealt and taken, accuracy, the best streak, the
favourite gun (most kills), the medals earned and the best of them, and
flag takes, captures and returns in capture the flag, or relic points and
time held under the relic. Tab turns to every fighter's numbers in one
table, the same as the stats sheet. The lines under the board, ENTER
REMATCH and ESC CHANGE MAP OR QUIT, are up from the start; a cup's say what
its next round is. The pause menu in a match has RESTART MATCH and CHANGE
MAP, which opens the arena's worlds (the zombie round's, in the zombie
round).
A death in the slag within half a second of another fighter's hit is that
fighter's kill (`Fighter::blame`).

## Where you come back

Of four spawn points drawn at random, a body takes the one standing farthest
from everybody still up. Walking the list in turn would hand out the same
corner first in every match, and whoever shot you would know exactly where
you are about to be.

A match also stands the player on a spawn point when it begins, rather than
wherever `Game` put them (with a `progress.json` in the save folder, the spot
they quit from). The placement is retried for a few seconds, because the floor under a spawn
is not there until the world has streamed in (the same wait as the nav graph
and the pads), and it is dropped the moment the player walks off under their
own steam. In a deathmatch the saved position is not read at all; exploring
still comes back to where you were.

A fighter coming back is seen coming (`shooter/spawn.rs`). In the last
`RING_S` (0.8 s) of their respawn wait, or the last 60% of a shorter one, their
spawn point is chosen by the same rule and held for them, and a ring comes up
on the floor there: a dashed circle in their side's colour (their own in a
deathmatch) closing from 1.5 m to 0.45 m and brightening, with a rising hum
from the spot (`Kind::SpawnRise`). As they appear it is thrown outward and
fades, and the hum resolves (`Kind::SpawnArrive`). The wait is not lengthened;
the only change to the match is that the spawn is chosen up to 0.8 s earlier.
Bots are not told about the ring. The player's own return has no ring (they are
watching their death) and keeps its own sound at the ear (`Kind::Respawn`).
The first spawns of a match have no wait, so they only flash as the fighters
appear, after the opening shot. Zombies have none, or a horde's return would
cover the floor; the zombie round's survivors and capture the flag's sides do.

## The opening shot

A match opens with one shot under three seconds long (`shooter/show.rs`,
`INTRO_S`). The world holds still (`Activity::pauses_world`) and nobody can
move or fire. The camera starts at the farthest spawn point or pad between
9 and 45 m that can see the player's eyes, raised 2.4 m, and runs along
that line into the eyes. For the last 40% of the shot it turns to the way the
player will face. The line needs open air 0.7 m all round it, so it goes
through no wall and threads no window. Where nothing qualifies, it is a crane shot from behind and above,
shortened until it is clear. The map's name is a banner over it, with the
game and what wins it under that ("DEATHMATCH, FIRST TO 15"), and a cup's
round before them. FIGHT comes up as it ends. The shot waits for the spawn
to stream in, for up to 2 s, and then the match starts without it. The
streaming a fresh map needs goes on behind it. Playing the map again goes
without the shot.

A headless match skips it so its frames line up with older builds';
`VG_INTRO=1` turns it on there, and `VG_NO_INTRO=1` turns it off anywhere.

## Awards

The final board has up to five awards under it, worked out from the board
alone (`round::awards`). MOST DAMAGE goes to whoever dealt the most, and BEST
AIM to the most hits per round fired, from 20 rounds up. LONGEST RUN needs
three kills or more between deaths (`Score::best_run`), and HEAD HUNTER two
kills or more with a head shot (`Score::heads`). Capture the flag adds FLAG
RUNNER (captures) and DEFENDER (returns). A team match names its MOST
VALUABLE player first, by kills plus three a capture, two a return and one a
grab. A tie goes to whoever is higher on the board. With juice
announcements on they come in one by one after the board's last row, each
rising into place with a chime a step higher than the one before.

## Cups and rotations

An arena cup is a `library/cups/` file with `"way": "arena"`, beside the kart
cups and read by the same code (`crates/lur_modes/src/cup.rs`):

```json
{
  "name": "foundry", "title": "FOUNDRY CUP", "order": 10, "way": "arena",
  "bots": 3,
  "rounds": [
    {"world": "porch", "game": "deathmatch", "skill": "easy", "target": 10},
    {"world": "transmission", "game": "deathmatch", "skill": "average", "target": 12}
  ]
}
```

Each round names its map and may name its game, how well the bots play
(`skill`), what wins it (`target`: kills, or captures in capture the flag),
a clock (`minutes`) and its own `bots`. The cup's `bots` stands for every
round that doesn't say, held to what each map holds. A cup always plays the
launch roster (`Chosen::roster`), never a map's own bots, so DROSSEL, KILN
and the rest are the same bots on every map. `Chosen::at_cup_stop` sets a
run up for its round. The cups are cards at the front of the ARENA grid,
and Enter on one starts its first round.

When a round is over the cup scores it by name (`Cup::score_names`), 10, 8,
6, 5, 4, 3, 2 and 1 points by place on the final board. In a team match the
board puts the winning side first, so everyone who won places above
everyone who lost. The board shows the cup's table beside it, with what
the round gave each and who the player is chasing (`Cup::rival`). Enter goes
on to the next round's map (`Activity::outcome` answers `Outcome::Next`, which main.rs loads),
not this one again. After the last round Enter brings up the final table and
the trophy, kept in `trophies.json` under the cup's name and class `Cup`.
Enter again goes back to the arena's cards. `shooter/series.rs` does all of
this for a match.

A rotation is the same file with `"rotation": true`: no points, no table,
and Enter on a board goes to the next map, round and round.

`--cup NAME --world FIRST_MAP` plays a cup's first round from the command
line. `--show-menu cup-table` and `cup-final` draw a made-up cup's table and
final table.

## The arena mends

A match is played in the arena as it was built. What the guns take out of it
belongs to that match, so a deathmatch starts from an empty edit map
(`edits.bin` is not read) and never writes one, and playing again mends the
holes in place: the shooter asks through `Activity::wants_world_clean`, and
`Game` empties the edit map and regenerates every loaded column, which is
the same machinery a turn of the season uses (`Streamer::clear_edits`,
`set_turn`). A column is built from the generator and the edit map is
reapplied to it, so emptying the map is the whole of the undo -- and because
the same job refills the store, the collision comes back with the mesh
rather than a step behind it.

Exploring is the other way round: a world you are walking is the one place
where a hole you dug is worth keeping, so nothing here touches what walk
mode saves. A match does not overwrite that file either -- it leaves it
exactly as exploring left it.

## What the engine provides

- `ActivityCtx` carries `&mut Player` and the creatures, so an activity
  can push the player (splash, rocket jump), move them (respawn) and hurt an
  animal.
- `ModeId::Shooter`, which a world allows in `"modes"`. The activity starts
  itself on spawn when the world has a `"shooter"` block, rather than from a
  key, since in an arena the gun is never put away.
- Tracers, shells and bursts are drawn as `lur_scene::overlay` lines, which are
  ribbons a fixed width in metres: everything they draw has to start clear of
  the camera or it fills the screen.
- `Activity::instances` lets an activity draw models. The gun in hand goes
  through it rather than onto the HUD, so it is lit by the room it is in.
- `lur_scene/src/lamps.rs` and the `lamp` chronicle event. An arena has a roof, and
  every other light in the engine comes from the sky.

## What is on the floor

`crates/lur_modes/src/shooter/pickup.rs`. Six kinds -- health, armour, ammo, a weapon, and the
two power-ups, `amp` and `haste` -- and they are Rust rather than library
files, because each one is a thing the rules do to a `Fighter` and there are
only six. What is data is where they stand,
how much they give and how long they take to come back, which lives in the
world's `shooter.pickups`.

Three rules do most of the work:

- **A pad over somebody who has no use for it stays standing.** Walk over a
  health pack at full health and nothing happens, which has to be true or the
  player learns to edge around their own pickups.
- **The clock is per pad, not per kind.** That is what lets the rocket
  launcher be the slow one, and it is most of what makes a map a map.
- **The pad rates itself for whoever is asking.** `Pad::good` takes a
  `Fighter` and answers how much good it would do them; `brain::Lure` is that
  answer plus a point in the world, and it is the whole of what a bot is told.
  The brain never learns what a health pack is, so a fifth kind of pickup
  needs no bot code -- the same arrangement as `brain::desire`, where a gun
  rates itself for the range rather than the bot knowing what a scrap gun
  is. A bot subtracts the walk (a third of a point per ten metres) and needs
  to want the thing four times as badly to break off a fight for it as to
  fetch it while idle.

### Three sizes of health, and being able to see them

Health comes in a vial (+10), a pack (+25) and a crate (+50). The amount is
the only thing a world states; `pickup::Size::of` reads the size off it, and
the size decides how long it takes to come back (12, 20 and 40 seconds). So
a map asks for a crate by writing `"amount": 50.0`, and a pad with no amount
is the middle one. How big it is drawn is `Pad::scale`, which is not in
steps: the amount over the middle one (25 health, 50 armour) to the power
0.55, held between 0.6 and 2.2. Armour is sized the same way, so a 30-point
plate is smaller than the 50 and a 100-point one is bigger.

`Pad::good` multiplies the bot's urgency by how much of the gap the pad
actually closes, or the three sizes would be three looks and one decision: a
bot at ten health would want a vial exactly as much as the crate across the
hall and take whichever was nearer. The term starts at 0.4 rather than 0, so
a vial still beats nothing.

What is on a pad turns over it, see-through (`Instance::glass`, drawn after
everything solid with no depth written and no shadow cast), so it reads as
something floating there to be taken rather than a solid in the way:

- **Health** is a cross and **armour** a curved breastplate, both in the
  lamp's emissive slot and tinted green and blue, the size of what they
  give. Neither is flat, because the pad turns on the spot and a flat shape
  spends a quarter of every turn edge-on.
- **Ammunition** is the rounds themselves, one look per kind
  (`viewmodel::AMMOS`): a can of bullets, two rockets, a hopper of scrap, a
  jar of sludge, the bore's lit core, a pulse cell, a stack of razor discs,
  three sniper rounds, a rack of harpoon bolts. The look follows the gun's `ammo_type` where it has
  one, else its `view`, so guns that share a store share a look.
- **A gun** is the gun.

Each pad stands on a **platform**: a square of half-height slab a metre
across (wider under a pickup drawn bigger), in the kind's colour for health
and armour and the gun's own colour under a gun and under its ammunition.
The rules lay it, not the world (`Pickups::platforms`, pushed through the
activity's voxel edits once a pad has found its floor), so any world with
pickups gets them and the world file says nothing about them. Only level
floor round the pad is covered, so a platform at the foot of a wall does not
climb it. A pad with less than two metres of air over the platform or the
half metre round it gets none: stepping up onto it lifts the head an eighth
of a metre, and in a tunnel built to body height that hits the ceiling, so
the platform would be a wall. The materials are `pickup_pad_health`, `pickup_pad_armour` and
`weapon_pad_<gun>` (`PickupDef::pad_material`), and `worldload::reach` gives
them ids in a world whose shooter has pads.

Two more marks say what is on the floor from a distance:

- **The platform**, which stays when the pickup has been taken, so an empty
  pad still says what comes back there.
- **A column of light** over every pad that is standing, in the pad's own
  colour (`Shooter::beacons`, drawn into the overlay). Depth-tested, so a
  wall still hides one: it says where a thing is from across a room, not
  through the floor. It fades out with height, and it is not drawn within
  two and a half metres, where it would be in your face and say nothing you
  do not know.

Pads do not wait for the nav graph, which on Slagdeck never fully settles
because a few of its nodes never find a floor. They go down on the first
pass at the height the world states, and `settle_pads` asks again for the
ones whose column had not loaded.

`nothing_the_avatar_draws_is_empty` checks every model the avatar hands out,
the pad blob, the cross and the plate included, because a hand-built shape that comes out empty draws
nothing without complaint, which a library one does not.

An arsenal holds every weapon the world issues whether or not you have
found it (`Held::have`), because a slot has to be a slot either way and a gun
you pick up again has to remember the rounds you had for it. `give_all` is the
world's choice of respawn: with it a respawn hands over
everything, without it a respawn hands back the sidearm and the guns are where
the map keeps them. Keeping what you were carrying would be the worst of both,
since whoever was winning would stay armed through death.
`worlds/slagdeck/make_arena.py` places Slagdeck's pads on nav nodes rather
than at coordinates of their own, which gets three things for free -- the
floor is known to be standable, nothing is inside a pillar, and a bot can
always route to the thing it wants, because the thing it wants *is* a node.

### Power-ups and the warhead

Two timed boosts, lost on dying, each with a clock the pad's `amount` sets in
seconds:

- **Damage amp** (`"kind": "amp"`, 30 s, back in 90): every blow its owner
  lands is doubled, their own rockets on themselves included
  (`brain::AMP_MULT`, applied where the hits are settled).
- **Haste** (`"kind": "haste"`, 20 s, back in 60): 35% faster on foot and
  30% faster guns (`HASTE_PACE`, `HASTE_FIRE`). The pace rides on
  `Player::ground_pace` beside a game's `terrain_pace`; the guns' clocks are
  run that much faster, so they cycle, reload and spin up sooner.

There is no invisibility, on purpose. A pad is left standing for a fighter
with three quarters of its time still to run. Its mark is a violet spiked
star or three cyan arrowheads, turning over the lit blob, with a taller
column than any other pad. A bot under one wears the mark over its head,
blinking in its last three seconds; the player's HUD shows the name, the
seconds left and a bar over the health, also blinking at the end. Taking one
plays a swell and a climbing chord, three seconds left plays three pips, and
running out a falling note.

The **warhead** is the arena's super weapon, on a role of its own (`super`,
slot 11, past the digits: the wheel reaches it). One round, no more, drawn
the moment it is picked up: a slow rocket with a 400-point burst eleven
metres across that takes a 1.4 m crater out of the floor and hurts whoever
fired it as much as anyone. The right button flies it after the crosshair.
The realistic kit has no super weapon, so its pad comes off the map there.

Imported maps put them where their originals had power-ups, by the importer's
own table (it lives outside the repository, with the importer). On the
hand-built maps:

| Map | Amp | Haste | Warhead |
|---|---|---|---|
| Slagdeck | south walkway over the hall, facing the gantry armour | blind end of the east gallery | none: it hands every gun out at spawn |
| Porch | East Mid Deck, across the chasm | West Lower Corridor | north end of the High East Skyway |
| Transmission | east end of the coolant trench under the hub | west half of the south figure-8 maze | south end of the east conduit trench |
| Megalith | North Overlook Butte, on the mirror axis | none | none: one round decides too much in CTF |

Starfall's crater is already full and its void makes the warhead's push a
kill, and Sluice is small and hands everything out, so neither has any.
Slagdeck's are in `make_arena.py`'s pad table; the other three are `item amp`,
`item haste` and `gun warhead` lines in their `.arena` files, and were also
written straight into each `world.json` rather than rebuilding the maps.

### What a pad sounds like

Taking one is heard at the ear (`sound/watch.rs`), a bot taking one where it
stands (`Grab`), and a pad coming back where it stands (`PadBack`): a small
rising shimmer for rounds, guns, health and armour, and a deeper swell for a
power-up, loud enough to time from the next room.

## Slagdeck's floor

The weapon pads are placed by the range each gun is for: the marksman's (the
harpoon gun in the arena kit, which replaced the sniper rifle) at
the blind end of the west gallery, the bore on the east walkway over the
hall, the arc gun in the west shop and the skipjack in the east, and the
goo gun down the sump ramp. The four health pads are one pack on the open
deck, the crate on the far corner where standing still costs something, and
a vial on each wing. The Digger and the sidearm are on nobody's floor.
`worlds/slagdeck/make_arena.py` writes them.

## Water you can get into

The world's own water is a field and not voxels -- `game::water_over` reads
a surface and a current out of `Fields`. A pool inside a structure is made
of voxels instead, in a material flagged `water`:

- `Store::cell` answers `Cell::Water` for a voxel whose material carries the
  `WATER` flag. `Store::solid` still counts it solid, so creatures, the bike
  and the lifts behave exactly as they did.
- `physics::hits_wet` is `hits` with water let through: the collision a body
  that can swim uses. The player and the shooter's bots move with it.
- `physics::water_voxel_top` gives the surface over a point inside water, by
  running up the column to the first voxel that is not water.
- `game::water_at` is `water_over` with that counted in, and is what anything
  stepping a body asks. A voxel pool wins over the field, which under an
  arena is usually the sea, far below.

So the swim, the wade, the current, the dive and the underwater view all come
out of the code that handles rivers; the pool only has to answer the same
question. One move is its own: a tank with vertical sides would hold a
swimmer forever, because the float keeps the eyes at the waterline and that
leaves the feet a body's length below the rim. Swimming into a wall with a
floor just above the surface pushes off hard enough to land on it
(`Player::haul_out`).

## The zombie round

The game `zombies` (`library/games/zombies.json`, `launch::Mode::Zombies`)
plays the shooter's rules on an explore world.
Every explore world offers it; it needs the world's
survey, which only explore worlds carry. It is `crates/lur_modes/src/shooter/zombies.rs`,
with two brains, `brain/zombie.rs` and `brain/companion.rs`.

- **The legs.** When the round starts, `zombies::plan` takes a refuge
  anchor within 90 m of where the player stands as the start (else the
  player's own spot), then three legs of 400-750 m by the survey's walking
  route: two to refuges and the last to an extraction site (a focal anchor
  where there is one). Each goal is 250 m from every earlier stop and
  further from the start than the leg begins, widening to 250-1100 m, then
  to other anchor kinds, then to any direction when nothing fits; a world
  too small for three gets fewer. Up to three caches go beside each leg's
  route (nooks and rooms within 45 m, 70 m apart): a gun, rounds for it and
  a medical kit, heavier guns the further on. Each refuge between legs holds
  two medical kits, rounds for the pistol, shotgun and assault rifle, and
  one long gun with its rounds. The guns are named by role
  (`zombies::FOUND`) and taken from the kit the round is played with
  (realistic, from the game file), so a kit with no gun for a role leaves
  its caches out. The map this makes is an ordinary `ShooterDef`, and the
  game file applies to it as to any arena. A world with no refuge in reach
  says so once, and the round is planned again when you have walked 120 m
  from there. You start with a shovel or knife, the pistol, a shotgun and an
  assault rifle, each with as much as it carries. Each cache whose gun is
  still there is marked on screen within 250 m. On foot only: no wheels,
  kayak, glider or wingsuit.
- **The party.** Up to three bots on your side (the BOTS line, 0-3, one by
  default), each
  with a long gun and the pistol. They walk in a loose formation round you,
  one behind and one out to each flank (`zombies::FORMATION`), falling back
  to a point on your trail where a place cannot be walked to or cannot see
  you. They push off each other like boids, run to keep up, and with
  nothing to shoot each watches its own arc: the rear guard behind, the
  others to the sides. X (the bike's key) has them hold where you stood.
  They have rounds to spare, fire short bursts only at zombies that are
  close or coming at the party, prefer the ones in their own arc, and past
  14 m fire shorter, sparser bursts only with the aim within half a metre
  of the target (about 30% fewer rounds), and hold
  fire (stepping sideways) while anybody in the party is within a metre of
  the line. Their rounds never hurt the party in this mode.
- **The zombies.** A pool of 40 bot slots; a slot not in play is a dead
  fighter whose respawn never comes. They walk where the director sends
  them: a 4 m flow field over the survey's person-passable cells for the
  approach, and close in a 0.5 m field measured on the voxels, 96 m a
  side, which finds doorways (door leaves count as open, since a door opens
  for any body near it) and refuses windows. A zombie in reach of a
  survivor lands a blow of 15 (2 more or less for each difficulty level
  either side), then stands for a second holding on. Whoever it hit keeps
  0.35 less of their pace for that second for each zombie that has hold
  of them, down to a quarter (`GRAB_S`, `Player::slowed`): you can sprint
  away from one while it stands, and two or three together pin you. A
  zombie has 82.5 health, half again the first cut's.
  One after the party goes at 6 m/s, a little over your 5 m/s walk and
  under your 8.3 m/s sprint; a runner at 7.2; one milling about at 1.4
  (`Player::walk_speed`, set by the rules each step). One ambient zombie in
  ten is a crawler: 1.9 m/s after you, 0.6 milling, a 0.7 m body that
  climbs nothing, with its hitbox moved forward to cover the head.
  Zombies groan with the library zombie's `voice` (`sound/watch.rs`): its
  idle call now and then while one mills about, its chase call as one turns
  after you, at most four at once.
  A chasing zombie looks for the party every 1-5 s (`LOOK_S`), out to 70 m
  on a clear day (28 at night, 16 in fog; within its close range it always
  knows). Each look it takes where they are as the place to make for, and
  until the next look it makes for that place, on a slant of up to 20
  degrees off the straight line when it is more than 8 m off. Where it can
  see them it takes the fields' way, round walls and in at doors. Break
  line of sight (a hill, trees, a house) and it goes to where it last saw
  you, pokes about within 7 m of it at 2.4 m/s for 10-15 s, then gives up
  and mills about. A shot it hears is where it goes instead.
  Anything up to 2.1 m with clear ground beyond (a hedge, a garden wall, a
  fence) is climbed over: a body held up against it for a third of a
  second goes up the face, across and down (`zombies::vault_over`, the
  figure's `vault` pose), and the fine field counts a way over as three
  metres of walking, so a gap close by is still taken first. A house wall
  goes on past that height and a window has wall over it, so neither is a
  way in. The party climbs the same way.
  A round or shell going into a zombie throws a puff of blood and a few
  falling drops back out of the hit (`Cue::Flesh`, `fx/blood_puff`,
  `fx/blood_drops`; the rules' `bleeds` says what bleeds, so robots and
  karts do not), and its body flashes at a quarter of a bot's flash.
  A hit to the head drops one, from any weapon, except the labourer in
  the hard hat (a build with a `hat` colour, `Body::hard_head`).
  The bodies and gaits are `avatar::zombie_build` and
  `figure::Walk::for_zombie`.
- **The director.** Build-up (ambient zombies, more as it goes), peak (three
  waves of a horde from one direction), relief (nothing new, two kept
  about), and again. Spawns are 42-85 m off, on unlit ground the fine field
  reaches, out of the player's sight. Four in five come from the way ahead,
  within about 45 degrees of the route 70 m on and mostly near the inside
  of the band; the rest from anywhere. Average difficulty has 0.85 of the
  first cut's numbers, 0.12 more or less for each level either side, and
  that is for a party of three bots: with two it is 0.8 of it, with one
  0.6, alone 0.4 (`PARTY_SHARE`). Rounds fired add heat (the player's
  at full weight, the party's at half), wake every idle zombie within 70 m,
  and past a threshold buy a horde of their own. A zombie 115 m off, or
  50 m behind the party and out of sight, or stuck for six seconds out of
  sight, goes back in the pool. The director's numbers are the constants
  at the top of `zombies.rs`, from `FIRST_BUILD_S` to `RUNNER_SHARE`.
- **Refuges.** Reaching a refuge stops the director: nothing new comes,
  zombies out of sight are let go, and a party bot that died comes back at
  half health beside you. The next leg starts when you go 25 m from the
  refuge, and each leg has a quarter more zombies than the one before.
- **The finale.** Reaching the extraction calls it: a holdout of 4-6
  minutes with a horde from any side every 20 s and a crowd of eight about
  between them. When the clock runs out the way out opens, and getting
  within 5 m of the mark wins the round. The extraction is marked on screen
  from the start, more faintly, so the party can scout it on the way.
- **Conditions.** The launch screen's CONDITION line (`zombies::Condition`)
  picks, or rolls when it is left on Random, what the round is played in,
  held for the whole round: a clear day (sun at 11:00), night (23:00),
  rain, heavy fog or a dry windstorm (breezy cloud; the wind itself is only
  the rules'). Night and fog shorten how far a zombie sees and how close it
  wakes, how far a party bot sees, and how near zombies are brought up;
  rain halves how far a shot carries and what it adds to the heat; an idle
  zombie downwind of the party smells it within 20 m, 40 m in the
  windstorm and 10 m in rain. Fire in dry grass is not built.
- **The end.** Get out and the round is won; die and it is lost. The
  screen says how long it took, the condition, who made it or which leg it
  was lost on, the health the party spent, zombies down, hordes and noise,
  and the run's tags (`Run::tags`): Ghost Run (under 6 noise a minute),
  Demolition Crew (6 or more rounds from the explosive guns), Swam For It
  (40 s or more swimming), Left Behind (out, with a bot dead), Last One
  Standing (out, with every bot dead). Enter plays the same round again
  from the start.

- **Its own mechanics.** The game file overrides the guns and the going
  for this game alone (`crates/lur_play/src/tune.rs`): `weapon_tune` halves the rounds
  every gun carries and starts with, makes reloads 15% slower and kick 30%
  harder, and spreads your aim on the move (0.35 degrees per m/s, at most
  3, and 2.5 more in the air), merged onto each weapon's own file; `terrain_pace` keeps 0.7 of
  your pace in a marsh, 0.9 on rock and 0.92 on sand, for zombies and the
  party too. Explore and the arenas set neither, so their guns and ground
  are as they were.

Headless, the `--stats` JSON carries `shooter.zombies`: the legs, the
stage, the phase, heat, spawns, kills, tags and each of the party.
`VG_ZOMBIE_WALK=1` walks the player down the route through the fine field
and keeps them whole (and leaves a refuge after 8 s), which is how a round
is run without anybody at the keys; `VG_ZOMBIE_CONDITION` names the
condition where the launch screen is not used. `VG_ZOMBIE_JUMP=1` stands
the player at each leg's goal after ten seconds on it, and
`VG_ZOMBIE_FINALE_S` sets the holdout's length, to run the refuges and the
finale through in a short run. These three are read when the round starts.
