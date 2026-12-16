# Agility: the Gnome Stronghold, Barbarian Outpost and Wilderness courses, the Agility Pyramid, the Brimhaven arena, the Werewolf course and skullball, the Brimhaven Dungeon's and the Yanille Agility Dungeon's listeners and the shortcuts (`world::agility`, `world::agility_shortcuts`, `world::agility_grapples`, `world::agility_pyramid`, `world::agility_brimhaven`, `world::agility_werewolf`, `world::brimhaven_dungeon`, `world::yanille_dungeon`)

Scope: the pinned `content/global/skill/agility/AgilityHandler.java`,
`AgilityCourse.java`, `GnomeStrongholdCourse.kt`,
`BarbarianOutpostCourse.kt` and `WildernessCourse.kt`, `AgilityShortcut.java` and thirteen of its
subclasses in `shortcuts/` (CrumblingWallShortcut, LogBalanceShortcut,
FenceJumpShortcut, AlKharidPitShortcut, ZanarisSqueezeShortcut,
StrangeFloorShortcut, PipeShortcut, MonkeyBarShortcut, TunnelShortcut,
RockClimbShortcut, BarSqueezeShortcut, BasaltRockShortcut and
SteppingStoneShortcut; the last is a plain OptionHandler) and the RopeSwing
UseWithHandler, over the ported ForceMovement
(`world::force_movement`, docs/force-movement.md), and the
InteractionListeners StileShortcut and `shortcuts/grapple` (AlKharidGrapple,
CatherbyGrappleShortcut, FaladorGrappleNorth and -South, KaramjaGrapple,
WaterOrbGrapple, YanilleGrapple over AbstractGrappleShortcut,
AbstractOneWayGrapple, AbstractTwoWayGrapple and WallGrappleInterfaceImpl,
with `core/api/utils/Vector`'s `betweenLocs` and `toDirection`), and the Agility
Pyramid (`pyramid/`: AgilityPyramidCourse, AgilityPyramidZone,
MovingBlockNPC and RollingBlock), and the Brimhaven arena (`brimhaven/`:
BrimhavenCourse, BrimhavenArena, FloorSpikes, SpinningBlades, BladeTrap,
DartTrap and PressurePad, with `content/global/handlers/iface/AgilityTicketInterface.java`,
the ticket exchange), and the Werewolf course
(`content/region/morytania/werewolfagility/`: AgilityCourse and
SkullballCourse with SkullballBehavior). The course's dialogues
(AgilityBossDialogue, SkullballBossDialogue, SkullballTrainerDialogue,
WerewolfGuardDialogue and AgilityTrainerDialogue's "give-stick" listener)
and BarbarianGuardDialogue are not ported; the pinned source has no Ape
Atoll course.

| original | here |
|---|---|
| `AgilityCourse` (size, passed obstacles, completion experience), `isCompleted`, `reset`, `flag`, `finish`, `getHitAmount`, `getCourse` | `AgilityCourse`, `flag`, `finish`, `hit_amount`, `get_course` |
| `AgilityHandler.hasFailed` | `has_failed` |
| `failWalk`, `fail`, the two `forceWalk`, `climb`, `walk`, `setObstacleFlag` | `fail_walk`, `fail`, `force_walk`, `force_walk_delayed`, `climb`, `walk`, `set_obstacle_flag` |
| the anonymous ForceMovement subclasses' `stop` | `AgilityMovement`, `movement_stop` |
| the anonymous Pulses' and the MovementPulse's `pulse` | `AgilityPulse`, `pulse` |
| `GnomeStrongholdCourse.handle`, `getDestination`, `configure` | `gnome_handle`, `gnome_destination`, `gnome_configure` (`TRAINERS`, `GNOME_OPTIONS`) |
| `BarbarianOutpostCourse.handle` (and its `handleRopeSwing`, `handleLogBalance`, `handleLedgeBalance`), `getDestination`, `configure`, `getSwimPulse`, the companion `ropeDelay` | `barbarian_handle`, `barbarian_destination`, `barbarian_configure`, `AgilityPulse::Swim`, `Host::rope_delay` (`BARB_SCENERY_OPTIONS`, `BARCRAWL_CARD`, `SCORPIONS`) |
| `WildernessCourse.handle` (and its `handleEntrance`, `handleEntranceObstacle`, `handlePipe`, `handleRopeSwing`, `handleSteppingStones`, `handleLogBalance`, `handleRockClimb`), `getDestination`, `configure`, the companion `ropeDelay` | `wild_handle`, `wild_destination`, `wild_configure`, `AgilityPulse::{WildEntrance, WildPipe, WildLogFail, WildRockReset}`, `wild_stones` (the queued script), `Host::wild_rope_delay` (`WILD_OPTIONS`) |
| the "forcewalk" and "agility" logout listeners | `Logout`, `logout` |
| `AgilityShortcut.handle`, `checkRequirements`, each subclass's `run`, `getDestination` and `newInstance`/`configure` | `agility_shortcuts::handle`, `configure`, `destination` (`Shortcut`, `LOG_BALANCES`, `CLASSES`) |
| FenceJumpShortcut's, StrangeFloorShortcut's, PipeShortcut's, MonkeyBarShortcut's, TunnelShortcut's and BasaltRockShortcut's anonymous Pulses | `ShortcutPulse`, `agility_shortcuts::pulse` (`PIPES`, `MONKEY_BARS`, `TUNNELS`, `BASALT_ROCKS`) |
| RockClimbShortcut's and BarSqueezeShortcut's `run` (and the bar squeeze's `checkRequirements`) | `agility_shortcuts::run` (`ROCK_CLIMBS`, `BAR_SQUEEZES`) |
| SteppingStoneShortcut's `handle` and its queued script | `agility_shortcuts::handle`, `stepping_script` (`STEPPING_STONES`) |
| RopeSwing's `handle(event)` | `rope_swing_use` |
| StileShortcut's and the grapples' construction and `defineListeners`, their `on` lambdas, the stile's `setDest` lambda and the queued lambdas | `agility_grapples::{construct, define_listeners, handle, stile_destination, script}` (`Class`, `Handler`, `Script`, `Instance`) |
| AbstractGrappleShortcut `canGrapple`, `grapple`, `isPlayerInRangeToGrapple` (and the overrides), each class's `animation`, `setStartEndSide`, `getGrappleScenery`, `updateDiary`; WallGrappleInterfaceImpl's `jump`, `fadeToBlack`, `showGame` | `can_grapple`, `grapple_option`, `in_range`, `animation`, `set_start_end_side`, `update_diary`, `jump`, `fade_to_black`, `show_game` |
| `Vector.betweenLocs(...).toDirection()` | `vector_direction` |
| AgilityPyramidCourse `handle` (and its `handleStairs`, `handleRockClimb`, `handleLowWall`, `handleLedge`, `handlePlank`, `handleJumpGap`, `handleGapCross`, `handlePyramidTop`), `getDestination`, `configure`, `addConfig`, `transformLevel`, its anonymous Pulses | `agility_pyramid::{handle, destination, configure, add_config, transform_level, pulse}` (`PyramidPulse`, `PYRAMID_OPTIONS`, `GAP_LOCATIONS`, `LEDGE_LOCATIONS`, `GAP_CROSS_LOCATIONS`) |
| AgilityPyramidZone `configure`, `enter`, `move` and `LOCATION_TRAPS` | `zone_configure`, `zone_enter`, `zone_move`, `PyramidHost::{trap, put_trap}` |
| RollingBlock `handle`, `isBackwards`, `BlockSets` and its Pulses | `rolling_block`, `BLOCK_SETS`, `PyramidPulse::{RollFail, RollReset}` |
| MovingBlockNPC `init`, `tick`, `checkBlock` and its Pulses | `block_init`, `block_tick`, `check_block` (`MovingBlock`, `BlockHandle`, `BLOCK_TILES`), `PyramidPulse::{BlockMove, BlockHit}` |
| BrimhavenCourse `handle` (every obstacle's branch), `getDestination`, `configure`, `getExp`, its eight anonymous Pulses | `agility_brimhaven::{course_handle, course_destination, course_configure, pulse}` (`BrimPulse`, `COURSE_OPTIONS`) |
| BrimhavenArena `configure`, `enter`, `leave`, `interact`, `move`, `locationUpdate`, `setDispenser`, `handlePlankSwitching`, `PlankSet`, `DISPENSERS`, `LOCATION_TRAPS`, `sawBladeActive` and its Pulse | `arena_configure`, `arena_enter`, `arena_leave`, `arena_interact`, `arena_move`, `arena_location_update`, `set_dispenser`, `PLANK_SETS`, `dispensers`, `TRAPS`, `BrimHost::{dispenser, brim_trap, saw_blade_active}`, `BrimPulse::Arena` |
| FloorSpikes, SpinningBlades, BladeTrap, DartTrap and PressurePad `handle` and their Pulses | `trap_handle` (`Trap`), `BrimPulse::{Spikes, Blades, Saw, Darts, Pad}` |
| AgilityTicketInterface `newInstance` and `handle`, StringUtils.formatDisplayName | `ticket_configure`, `ticket_handle`, `format_display_name` |
| Werewolf AgilityCourse `defineListeners` (the trapdoor, ladder, stepping stones, hurdles, pipes, skull slope and death slide), `defineDestinationOverrides`, its queued scripts, `defineAreaBorders`, `areaLeave` and the companion `nearestWerewolfSay` | `agility_werewolf::{define_listeners, define_destination_overrides, handle, stone_destination, script, course_borders, course_area_leave}` (`Handler`, `Script`, `STONES`) |
| SkullballCourse `defineListeners` (tap, kick, shoot, show-goal), `startBall`, `clearBall`, `nearestWerewolfSay`, `defineAreaBorders`, `areaLeave`, `calcTime`, `calcExp`; SkullballBehavior `tick`, `onRemoval`, `defineAreaBorders`, `areaLeave`, `moveBall`, `generatePath`, `showGoal` | `start_ball`, `clear_ball`, `skullball_borders`, `skullball_area_leave`, `calc_time`, `calc_exp`, `tick`, `on_removal`, `behavior_borders`, `behavior_area_leave`, `move_ball`, `show_goal` (`Behavior`, `GOALS`) |
| BrimhavenDungeonListeners `defineListeners` (the entrance 5083 behind Saniboch's fee, the exit 5084, the stairs, the stepping stones, the vines, Saniboch's "pay", the logs); BrimhavenUtils `handleStairs`, `handleSteppingStones` and its Pulse, `handleVines` and its Pulse, `getVineDestination` | `brimhaven_dungeon::{define_listeners, handle, pulse, stop, vine_destination}` (`Handler`, `REGISTRATIONS`, `DungeonPulse`) |
| YanilleAgilityDungeonListeners `defineListeners` (ZoneBuilder.configure of the YanilleAgilityDungeon MapZone, the ladders 1728, 1729 and 2316, the rubble 2317 and 2318, the ledges 35969 and 2303, the sinister chest 377 and 378), `handleBalancingLedge` and its Pulse | `yanille_dungeon::{define_listeners, handle, ledge_fail}` (`Handler`, `REGISTRATIONS`, `DungeonPulse::YanilleLedge`) |
| `RandomFunction.getSkillSuccessChance`, Kotlin's `sortedWith` (JDK 11 TimSort, `world::java_sort`) | `skill_success_chance`, `java_sort::sort` |

The bodies are functions over `agility::Host`, which extends
`force_movement::Host` (the pyramid's over `agility_pyramid::PyramidHost`,
which extends the shortcuts' host, and Brimhaven's over
`agility_brimhaven::BrimHost`, which extends the pyramid's); every call the original makes outside
these classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/agility/oracle.jsonl` (10189 cases; the Brimhaven arena's are
  cases 7807 to 9393, the Werewolf course's and skullball's cases 9394 to
  10017, the Brimhaven Dungeon's cases 10018 to 10091 and the Yanille
  Agility Dungeon's the last 97) is recorded from the
  unmodified sources above with the unmodified
  ForceMovement, Pulse, Direction, Point, ClipMaskSupplier, Animation,
  ForceMoveCtx, EntityFlag, PulseType, Plugin and Initializable, compiled
  with Kotlin 1.8.20/JDK 11 (`oracle/agility/generate.py`, `cargo xtask
  agility-oracle`), and `cargo test -p rs09-server --test all suite::agility::` replays
  every case over this module and compares each result and each recorded
  call in order. `Math.random` is the JDK's own, seeded per case. The
  static `Animation` objects `ForceMovement.run` raises (ForceMovement's
  `WALK_ANIMATION` and the shortcuts' statics) are put back to their
  first priority before each case, as the replay makes them fresh, and
  the zone's static `LOCATION_TRAPS` is put back to its snapshot after
  class initialisation (the rolling blocks' tiles) before each case;
  BrimhavenArena's static `LOCATION_TRAPS`, `DISPENSERS` and
  `sawBladeActive` are emptied before each case too, and
  `RandomFunction.randomize` answers the case's declared draws in order.
- What the corpus does not establish (see `scope` in
  `fixtures/agility/provenance.json`): the player, the walking queue, the
  masks, the NPCs, the scenery definitions, the pulser and ContentAPI are
  recording adapters answered from declared case state. The driver calls
  each method and each submitted pulse's `pulse()` and `stop()` itself,
  not `Pulse.update()`: the corpus does not show on which ticks a pulse
  runs, what path the walking queue takes, what a MovementPulse does, how
  an option reaches the course or what a lock does. The generator is not
  in `oracle/ci.toml`: CI replays the committed fixture but does not
  regenerate it.

## Kept behaviour worth knowing

- Every obstacle is the first option of its scenery: the log balance
  (2295, "walk-across"), the first nets (2285), the tree branch (35970),
  the tightrope (2312, and 4059, which only says "You can't do that from
  here."), the trees down (2314, 2315), the second nets (2286) and the
  pipes (154 and 4058). Each obstacle flags its index of the player's
  course; the last pipe movement flags the seventh and finishes the lap,
  which pays 39 experience only when every obstacle was flagged and then
  resets the course.
- `getDestination` sends the player to the log's start tile, to the tile
  south of the second net (its x kept inside the net's two tiles) and to
  the tile south of a pipe's southern end; every other obstacle has none.
- The log and the tightrope are walks: the player must stand on the start
  tile, the queue is reset and the end added with run disabled, the
  impact handler and the lock last the queue's size, the render animation
  becomes 155 and the run energy 100; a pulse of that many ticks restores
  the animations, gives the experience and flags the obstacle.
- The nets and trees are climbs: a lock of three ticks, animation 828, and
  a two-tick pulse that teleports, gives the experience and flags.
- The pipes are three forced movements (10580, 844, 10579) of which the
  second and third start after five and eight ticks; `USED_PIPES` keeps a
  pipe busy for ten ticks ("The pipe is being used."), and the northern
  ends say "You can't do that from here.".
- The five trainers (NPC 162) are made when the course is configured, with
  a walk radius of 3, and each says its line when its obstacle is taken.
- The Barbarian Outpost course's `handle` always answers true. Its
  obstacles are the rope swing (2282, flag 0: a delayed forced movement to
  (2551, 3549) with the rope's scenery animation 497, refused south of
  y 3554 and while `ropeDelay` is ahead of the world ticks), the log
  (2294, flag 1: a walk, or on a failure a walk to its middle and the swim
  pulse: the fall at its sixth tick, the bite, graphics 68 and a hit at
  its seventh, out of the water at its eleventh), the net (20211, flag 2:
  a climb, from its east side only), the ledge (2302, flag 3: a walk, and
  on a failure animation 760 and a fall to the pit) and the three low walls
  (1948, flags 4 to 6: forced movements from the west only). A failed
  rope swing calls `fail` without an animation, which does nothing. The
  gates (2115, 2116) open the guard's dialogue unless the barcrawl is
  finished and not started; the barcrawl card (455) reads it; the
  scorpions (385 to 387) sting for 3. The lap pays 46.2.
- `hasFailed` never fails 70 or more levels above the obstacle's level
  and otherwise draws `Math.random` twice.
- A shortcut below its level opens the dialogue "You need an Agility
  level of at least N to negotiate this obstacle." and does nothing else;
  none of the six can fail, and only the log balances pay experience
  (5 for 2296, 1 for the others). The Seers' log balance (9322, 9324) updates the Seers' Village
  diary's task (1, 0) when it ends at (2722, 3596) and the task is not yet
  complete; the Varrock fence's jump pulse finishes Varrock's task (0, 5).
  The crumbling wall, the fence and the strange floor pick their side by
  the player's x or y; the Al Kharid pit and the Zanaris squeeze move
  from wherever the player is. StrangeFloorShortcut registers only
  "jump-over" on its first id.
- A pipe's pulse runs a tick after the click: a lock, a forceWalk of three
  to seven tiles toward the pipe (`pipeDestination`, whose large `diffY`
  sets `diffX` to 1, kept) paying nothing (the pipes' constructor
  experience is never paid), then the crawl and exit animations two
  delayed `animate` calls later. The Barbarian Outpost pipe needs x 2552
  and the Edgeville pipe y 9906 ("I can't get into this pipe at that
  angle.").
- The monkey bars swing in the direction opposite the bars' rotation (the
  Edgeville bars by the player's side of y 9969, the Yanille bars by
  y 9494): render animation 745, a ForceMovement of two tiles, a
  "monkey-bar" logout listener back to the start, then a walk of four tiles
  and a forceWalk of one paying 14 (Edgeville) or 20 (Yanille). The
  Yanille bars draw `hasFailed(57, 0.01)`: a failure animates 743 and falls
  to (2599, 9564) for `RandomFunction.random(1, 3)`.

- The Wilderness course's `handle` always answers true. The entrance
  gate (2309, "open") at Agility 52, or from north of y 3916, runs
  `handleAutowalkDoor`; from the south it also submits the entrance
  pulse, which draws `hasFailed(1, 0.3)` when it is made: at its second
  tick the message and a walk over the ridge from (2998, 3917) to
  (2998, 3930) paying 15 (a failure walks to (2998, 3924), pays nothing
  and at the ninth tick falls two tiles aside with animation 771 and the
  course's hit), a three-tick lock at the fifteenth and the far gate's
  autowalk (`RegionManager.getObject(2998, 3931)`) at the sixteenth. Below
  Agility 52 the dialogue "You need an Agility level of at least 52 to
  enter." The north gates (2307, 2308) autowalk and run the same pulse
  back south. The message's "fail into the wolf pit" is kept.
- The pipe (2288, Agility 49, "You need an Agility level of at least 49
  to do this.") locks 10 and its pulse runs once (`when (counter++)`
  answers true in its first branch): a forceWalk of (3004, 3937) to
  (3004, 3940) delayed 1, an instant `teleporter.send(WILDY_TELEPORT)` to
  (3004, 3947), and a forceWalk of (3004, 3948) to (3004, 3950) delayed
  5 paying 12.5 and flagging obstacle 0. The northern end says "You can't
  do that from here.".
- The rope swing (2283, flag 1) is the Barbarian Outpost's with its own
  `ropeDelay`, (3005, 3958) and 20 experience; its "y < 3554" side check
  is copied from the outpost and never refuses here. The stepping stones
  (37704) lock 50, draw `hasFailed(1, 0.3)` and queue a SOFT script:
  six one-tile forceWalks west, two ticks apart; a failure at stage 2
  falls to (3001, 3963) for 26% of the lifepoints, and stage 5 flags
  obstacle 2, pays 20 and unlocks. The log (2297, flag 3) is a walk paying
  20, or a walk to its middle and, five ticks later, a fall to (2998,
  10345) with animation 770. The rocks (2328, flag 4) are a forceWalk of
  (2994, 3937) to (2994, 3933) and a four-tick pulse that resets the
  animator; the lap pays 499.
- `getDestination`: the rope (3005, 3953), the stones (3002, 3960), the
  log (3002, 3945) and the tile north of a rock; otherwise none.

- TunnelShortcut (9309/9310 Falador, 26; 9302/9301 Yanille, 16; 14922,
  1): a six-tick pulse that crawls in, teleports `2 + offset` tiles
  along the object's direction and climbs out `4 + offset` tiles from the
  start; the offset is the static the class keeps per instance, written
  by `configure`. Falador's tunnel finishes the Falador diary task (1, 1).
- RockClimbShortcut (level 1 in the handler) checks its own levels in
  `run`: 60 for the Trollheim rocks, 25 for 19849, and for 9296/9297 the
  level of the spot the player stands on (59, 85 or 68; anywhere else
  the dialogue reads "at least 0").
- BarSqueezeShortcut: 9334/9337 (66, 1 experience) and 2186 (1) refuse a
  player without Priest in Peril unless the player stands at y 3159 to
  3161 ("You need to have completed Priest in Peril in order to do
  this."), before the level check.
- SteppingStoneShortcut answers false for a player on neither end tile;
  below its level it is a message (not a dialogue), then a script queued
  two ticks later hops one tile a time to the far end.
- RopeSwing: the rope (954) on the swing (2327) within two tiles swings to
  (2505, 3087) for 22 experience; farther away "I can't reach that.". The
  class has no constructor, so its `allowedNodes` is UseWithHandler's
  empty array and `nodeAllowed(954)` is false: in the running server the
  handler is never asked and the rope gives "Nothing interesting
  happens." The corpus calls `handle` directly.

- StileShortcut registers `on(ids, SCENERY, "climb-over")` and a
  `setDest` on the twelve stile ids. The destination is the tile before
  or after the stile on the axis its rotation gives (EAST/WEST rotations
  horizontal, every other vertical), on the player's side. The handler
  takes the direction from the player to the stile by
  `Vector.toDirection` (a player on the stile's own tile gets NaN
  components and SOUTH_WEST, kept), walks to one tile on, runs
  `forceMove` over two tiles with animation 839 and its cycles, and
  queues a SOFT script five ticks on that walks one tile past the end;
  the Falconry stile 19222 starts the falconry activity when the end is
  at y 3619 and otherwise asks the activity to let the player leave.
- The grapples are flagInstant except Yanille's (whose player walks to the
  wall first). `canGrapple` reads the player against a box around the
  start tile (two tiles for Al Kharid, one for Catherby, the water orb and
  Karamja, four for the walls; the walls' box is only on the near side),
  walks there by the smart pathfinder, then needs the mithril grapple and
  one of four crossbows worn ("You need a Mithril crossbow and a Mithril
  grapple in order to do this.") and the levels, checked in the
  REQUIREMENTS HashMap's order (Agility, Strength, Ranged): the two-line
  dialogue names Agility and Ranged then Strength. Out of the box:
  "Nothing interesting happens.". A grapple locks for its duration (9, the
  Falador walls 14) and queues a SOFT script: the face and animation at
  stage 1, the scenery's model swap (id + 1 for ten ticks; Al Kharid
  skips its raft) at stage 5, the teleport at stage 5 + duration and the
  unlock and diary at the next. A `getScenery` that answered null makes
  the swap throw (kept). The walls (Falador's two, Yanille's) visualize
  4455 with graphics 760 at height 100, fade to black at stage 8 (overlay
  115, the minimap hidden, tabs 0 to 6, 11 and 12 removed, "Panic"
  printed when no single tab was open, as always), teleport at 13 and
  restore at 14; their "jump" walks to the start tile and teleports there
  two ticks later after animation 7268. The two-way grapples keep the
  side the last click chose on the shared listener object. Diaries:
  Falador (1, 2), Karamja (2, 6), Seers' Village (2, 10).

- The pyramid: every option is refused with "I can't reach that!" from
  three tiles (`getDistance`) or more, after `getCourse` has set the
  extension. `addConfig` changes varp 640 by the object's varbit (its
  start bit from the varbit definition, its current value read through
  the player's varbits); the stairs at (3354, 2831, 0) clear the passage's
  config, (3360, 2837, 3) and (3040, 4693, 2) lead to and from the
  pyramid's top floor, and climbing is `ClimbActionHandler.climb` with a
  null animation. The rocks 16536 want static Agility 30 ("You must be
  level 30 agility or higher to climb down the rocks."). The low wall
  never fails at Agility 75 or above. The top 10851 ("You've already claimed this!" once
  grabbed) gives 1000 experience three ticks on and, unless varp 640 is
  505 or 515 ("You find nothing on top of the pyramid."), the golden
  pyramid 6970 with its item message and jingle 151; the passage down
  (10855, 10856) clears the flag (with 300 experience when varp 640 is 505
  or 515). The zone's `move`
  asks the trap at the tile being left (`loc`), not the one entered: a
  rolling block (`BlockSets`) needs the rotated stone `getObject`
  answers and fails backwards or by `hasFailed(player, 2, 0.3)`; a moving
  block's tile refuses while it moves. The moving blocks (3124 east, 3125
  north) start a move two tiles on whenever their next-move tick has
  passed, checking the players within four tiles of their first tile
  (`checkBlock`: a player on one of its four tiles, without a later
  "block-move" attribute, is hit by a pulse of its own).

## Live world

`world/live/items/agility.rs` runs `newInstance` for each course the class
scan names, in its order: the trainers are made and initialised and each
course is the option handler of its obstacles' scenery definitions. The
binding has no JVM corpus. The six shortcut classes run their
`newInstance(null)` in the same scan order: each shortcut object is the
option handler of its ids.

- The scenery option reaches the course through the scenery runtime;
  `getDestination` is answered by the walk host from the player's
  location.
- The handler's Pulses and ForceMovements run on the world pulser
  (`Pulse.update`): a movement's `pulse()` is ForceMovement's, and the
  runner's `stop` is the subclass's (`movement_stop`). The ForceMove mask
  is `prepared_masks`' encoder for flag 0x400 (PlayerFlags530.ForceMove:
  the tiles as scene coordinates of the viewer's last scene graph).
  `updateRegion` flags the scene graph four chunks from the last one.
- The course extension and the "forcewalk" and "agility" logout
  listeners are kept by player; the listeners run at logout with the
  door's, and the extension leaves with the player.
- The failure paths are bound: `Math.random`, the lifepoints, the forced
  animation and its duration, the instant teleport (the teleport
  location), impacts with their hurt audio, manual hits, graphics, and the
  swim pulse on the world pulser. The rope's scenery animation is an
  `AnimateObjectUpdateFlag` on the object's chunk (a foreign chunk flag
  written as `AnimateObjectPacket.write`, dropped with the other chunk
  flags at the end of the tick).
- AgilityHandler.walk's MovementPulse to the start tile (taken by a player
  who is not on it, and by the swim pulse, whose teleport has not moved the
  player yet when it walks out of the water) is `player_walk`'s
  `location_motion`: a movement toward the tile whose arrival runs `walk`
  again with the whole world.
- BarcrawlManager (the Barbarian Outpost gates and the barcrawl card's
  "read", an item definition option handler dispatched by
  world/live/items.rs) and the guard's dialogue are bound live through
  world/content/kandarin/barcrawl.rs (docs/barcrawl.md). The scorpions'
  "pick-up" option is not registered (NPC definition option handlers
  have no live dispatch) and says so in the not-ported log at start-up.
- `tests/live_world.rs`' gather scenario runs one lap (`agility_part`):
  every obstacle in order, the three ForceMove masks of the western pipe
  as the client decodes them, and the lap's 86.5 experience.
  `barbarian_part` runs a Barbarian Outpost lap at Agility 99: the rope
  swing (and its ForceMove mask), the log, the net (20211 at (2538, 3545)),
  the ledge (65.5 experience so far), the ladder down (3205, the global
  ClimbActionHandler) and the three low walls, for the lap's 152.2. A
  player at Agility 1 then takes the log, which fails about 99 times in a
  hundred: the swim pulse's messages and its end at (2545, 3542) (the rare
  success is accepted and reported). The ledge's fall and the gates are
  not run live.
- WildernessCourse is installed in the same scan. ContentAPI
  `handleAutowalkDoor` is DoorActionHandler's end location and
  walk-through (`world::doors`, the pick-lock doors' binding) over the
  option's node or the object `RegionManager.getObject` answered (the
  scene's object at the tile); `teleporter.send` is the ported
  TeleportManager (`world::teleport`) with the INSTANT type and
  `WILDY_TELEPORT`; the stepping stones' script is queued on the player's
  ScriptProcessor (`Queued::WildStones`) and its `delayScript` and
  `stopExecuting` are the processor's. `wilderness_course_part`
  (`RS09_LIVE_SCENARIOS=agilitymore`, and the gather scenario) runs a lap
  at Agility 99 with the tutorial complete: the gate from (2998, 3916)
  to the far gate's tile (2998, 3931) with 15 experience, the pipe to
  (3004, 3950), the rope to (3005, 3958), the stones to (2996, 3960), the
  log to (2994, 3945) and the rocks to (2994, 3933), 586.5 experience in
  all; at Agility 51 the gate's level dialogue. The failures (the wolf
  pit, the rope's fall, the lava, the spikes) are not run live.
- The shortcuts' ForceMovements go on the world pulser as their own
  pulses (`ForceMovement.pulse` and `stop`), their anonymous Pulses too;
  `sendDialogue` is the interpreter's one-line dialogue and the diary
  calls (`finishTask`, `isComplete(level, index)`, `updateTask`) read and
  change the player's saved diaries. `shortcuts_part` climbs Falador's
  crumbling wall 11844 at (2935, 3355) west (with its ForceMove mask),
  jumps Varrock's fence 9300 at (3240, 3335) north after the walk to
  (3240, 3331), and is refused the fence at Agility 1 with the level
  dialogue. The log balances, the Al Kharid pit, the Zanaris squeeze and
  the strange floor are not run live. It also squeezes through Edgeville
  dungeon's pipe 29370 at (3150, 9906) from (3149, 9906) to (3155, 9906),
  and swings south onto Edgeville dungeon's monkey bars 29375 from
  (3120, 9970) to (3120, 9964) with 14 experience. The pulse's second
  tick reads (3120, 9969), before the ForceMovement's teleport to
  (3120, 9968) is applied, so the walk's MovementPulse is to (3120, 9968);
  that movement pulse first runs a tick later, after the teleport, so the
  walk goes on to (3120, 9965) and the forceWalk to (3120, 9964). The
  original server booted in the cloud (the world-trace harness, a saved
  player at (3120, 9970) with Agility 99) ends on the same tile, one tile
  a tick from (3120, 9969) to (3120, 9965), a tick there, then
  (3120, 9964). Only that end tile and the per-tick tiles were compared;
  the update masks were not. The other pipes and the Yanille bars
  (and their fall) are not run live. `Entity.animate(animation, delay)`
  is a pulse of its own on the world pulser.

- The second shortcut batch is installed in the same scan: the tunnels'
  offsets live in the shortcut world, the stepping stones' script is
  `Queued::SteppingStones` on the player's ScriptProcessor, RopeSwing is a
  UseWithHandler on 2327 (dispatched with the other use-with handlers,
  after the walk to the swing), `hasRequirement` and the quest
  repository's `isComplete` are the quest framework's. `shortcuts_more_part`
  (`RS09_LIVE_SCENARIOS=agilitymore`) jumps the basalt rocks 4550 at
  (2522, 3595) and back over 4551, crosses the river Lum stones 9315 from
  (3149, 3363) to (3154, 3363) at Agility 31 (refused with the message at
  30), climbs the Trollheim rocks 26327 at (2949, 3767) to (2942, 3768) at
  60 (the dialogue at 59), crawls through Falador's tunnel 9309 at
  (2948, 3310) from (2948, 3309) to (2948, 3313), is refused Morytania's
  bars 9334 at (3424, 3476) at Agility 99 without Priest in Peril, and
  uses a rope on the rope swing 2327 at (2512, 3092): no handler allows
  the rope, so "Nothing interesting happens." as in the original. The bar squeeze 2186 has no scenery at
  the tile its code names in this cache (none in the region of
  (3245, 3160)), so it is not run live; nor are the other tunnels, rock
  climbs and stones.

- StileShortcut and the grapples are installed after the course scan:
  each class of `scan.contentInterfaces` this module names is constructed
  (Catherby's and the water orb's `getScenery` at boot) and its
  `defineListeners` registers into the world's InteractionListeners
  registry (`ListenerFn`, the Kotlin lambda's class; flagInstant into
  `instant_classes`). The stile's override is answered in
  `listener_movement`, evaluated once when the walk is made (the answer
  depends only on the player's side of the stile). ContentAPI forceMove
  runs as its own SOFT queued script (`Queued::ForceMove`: the movement
  clock, the ForceMove mask, the animation while `animationFinished`, the
  teleport location at the end) after delayEntity's script delay and lock;
  `replaceScenery` replaces the object `getScenery` answered; the fade's
  overlay, tabs and MinimapState frame are the interface manager's and the
  packet's; `openTab` of a kept single tab is refused by name (the fade
  never finds one open in this world's flows). The Falconry stile's
  `ActivityManager.start`/`getActivity("falconry").leave` run the falconry
  activity (docs/hunter.md, `items/falconry.rs`); another activity name is
  refused by name.
  `listeners_part` (`RS09_LIVE_SCENARIOS=agilitymore`) grapples Catherby's
  rocks 17042 from (2866, 3429) to (2869, 3430) with a rune crossbow and
  the mithril grapple at Agility 32, Ranged 35 and Strength 35, is refused
  without the gear (the dialogue), at Ranged 34 (the two lines) and from
  (2863, 3429) ("Nothing interesting happens."), grapples up Falador's
  north wall 17049 at (3033, 3390) to (3033, 3389, 1) and jumps down over
  17051 to (3033, 3390, 0), and climbs the stile 33842 at (3197, 3276)
  from (3197, 3272) to (3197, 3278). The other grapples (Al Kharid,
  Karamja, the water orb, Falador's south wall, Yanille) and the other
  stiles are not run live.

- AgilityPyramidCourse is installed in the same scan (`CoursePlugin::Pyramid`).
  `configure`'s `definePlugin(new MovingBlockNPC())` maps the spawned
  NPCs 3124 and 3125 to moving blocks (`MovingBlock`, kept by node;
  `npc_class_tick` runs their `tick` first and `NPC.tick` as the super
  call; `NPC.init` already ran at the spawn, so the super `init` adds
  nothing) and `definePlugin(new AgilityPyramidZone())` makes and
  registers the zone over its two borders (`world::zones`; `enter` of a
  player runs the course's `addConfig`). The walking host's zone-move
  query answers the trap at the tile being left: a movement lock lets the
  step through, a moving block's tile answers `!moving` after
  `setDirection`, and a rolling block's tile stops the step and runs
  `RollingBlock.handle` after the walking call with the whole world
  (`Deferred::PyramidTrap`). `ClimbActionHandler.climb` with a null
  animation is lock(2) and a one-tick pulse to the destination
  (`Kept::Climb`). Not bound, and refused by name: the ground drop of the
  top's 6970 when the inventory is full (Container.add's
  GroundItemManager.create). `pyramid_part`
  (`RS09_LIVE_SCENARIOS=agilitymore`) climbs the stairs 10857 at
  (3354, 2831, 0) to (3354, 2833, 1) at Agility 99, walks north to the low
  wall 10865 at (3354, 2849, 1) over the rolling block's tiles (the walk
  stops, the forceWalk takes the player on with 12 experience, and the
  interaction's walk then goes on to (3354, 2848, 1)), climbs the wall to
  (3354, 2850, 1) ("... and make it over.", 8 experience), edges along the
  ledge 10860 at (3364, 2851, 1) to (3368, 2851, 1) ("You skillfully edge
  across the gap.", 52 experience), and is refused the rocks 16536 at
  (3351, 2828, 0) at Agility 29. The planks, gaps, moving blocks, the top,
  the passage down and every failure are not run live.
- BrimhavenCourse, BrimhavenArena and AgilityTicketInterface are
  installed from the same scan. The course is `CoursePlugin::Brimhaven`
  (its `getDestination` arm in the walk host). The arena's
  `ZoneBuilder.configure` makes the zone (`BrimZone`: `enter`, `leave`
  and `locationUpdate` of a player run the port with the whole world),
  registers region 11157, puts its traps in the live `BrimTraps` and
  submits its pulse with no player (`Kept::Brim(BrimPulse::Arena)`, owner
  `usize::MAX`). `move` is the walking host's zone-move query for a tile
  of the region: a movement lock or a tile with no trap lets the step
  through, the blade trap while the saw is still answers true after
  `setDirection`, and every other trap stops the step and runs
  `arena_move` after the walking call (`Deferred::BrimTrap`).
  `interact` is `content_zones`' `Decision::Arena` for 3610, 3608 and
  3581: the scenery option is taken (true) and its body runs right after
  the call (`Deferred::BrimInteract`); reached from an
  InteractionListeners arrival instead it is refused by name. The
  dispenser's arrow is HintIconManager's height icon over the location;
  `RandomFunction.randomize` is the shared RANDOM; `Region.assemblePlayerList(z)`
  is the live players standing in the region on that plane, in node
  order (the original's order is the order they entered it). The saw
  blade and plank swaps are `SceneryBuilder.replace` on the scene
  (temporary for the saw's three ticks); the plank charge is the scene
  object's `charge`. The darts' camera is CameraViewPacket
  (`command_packets::camera`), their projectile a located `Projectile`.
  The exchange is a component plugin of interface 6 (`TicketPlugin`,
  dispatched from `buttons.rs`). BrimhavenListeners (`scan.contentInterfaces`)
  registers its eight `on` handlers (`BrimListener`): the two ladders'
  climbs (`ClimbActionHandler.climb` with its animation), Pirate Jackie's
  "trade" (interface 6) and the restaurant door's two messages run;
  Cap'n Izzy's "talk-to" and "pay", the entrance ladder without the
  "capn_izzy" attribute and Pirate Jackie's "talk-to" open
  CapnIzzyDialogue and PirateJackieDialogue (docs/brimhaven-dialogues.md).
  Not bound, and refused by name: `Graphics.send` at a location (the
  pressure pads' rocks, before their jump) and the karambwan spot's
  `sendNPCDialogue`. `brimhaven_part`
  (`RS09_LIVE_SCENARIOS=agilitymore`) logs in on the ladder's platform
  (2805, 9589, 3) at Agility 99 (overlay 5 and the arrow), swings across
  the rope swing 3566 at (2806, 9585) to (2806, 9582) for 20, tags the
  dispenser 3608 at (2805, 9579) (the arrow's line or the first tag's,
  as the arrow points), jumps the pillars from 3578 at (2805, 9576) to
  (2805, 9570) for 18, walks west onto the floor spikes at (2800, 9568)
  (the jump lands on (2798, 9568) for 26), tags the dispenser 3581 at
  (2794, 9568), and sees the saw blade 3567 swapped in at (2788, 9579);
  a second player trades with Pirate Jackie (interface 6) and buys
  Agility experience for one ticket and a toadflax for three; a third
  climbs the exit ladder 3618 to the hut at (2809, 3193, 0). The other
  obstacles, the blades, darts and pads, the ticket of a second tag in a
  row, the plank switching and every failure are not run live.

## Rules for changes

- Each original class joins the one corpus (`oracle/agility`): add it to
  `UNMODIFIED`, adapt only what it calls outside the package (recorded,
  answered from case state), append its cases at the end of `cases.py`
  and check that no earlier case's expectation changes.
- An agility InteractionListener is a `Class` of `world/agility_grapples.rs`
  registered by `install_agility_listeners` (`ListenerFn` in the
  registry, dispatched from `invoke_on`; a destination override from
  `listener_movement`); its queued scripts are `Queued::AgilityListener`.
- A pyramid trap is an entry of the live `PyramidTraps` (read by the
  walking host's zone-move query); its Java side is the zone's
  `LOCATION_TRAPS`, which the oracle resets per case.
- A Brimhaven trap is an entry of the live `BrimTraps` (read by the
  walking host's zone-move query, with `sawBladeActive`); a scenery id
  BrimhavenArena takes is `content_zones`' `ARENA_IDS`, whose body runs as
  `Deferred::BrimInteract`.
- A course is a `CoursePlugin` variant of `world/live/items/agility.rs`
  installed by its class name from the scan, with its `getDestination`
  arm in `world/live/walk.rs`; a queued script is a `scripts::Queued`
  variant whose body runs with the whole world.
- Run `RS09_LIVE_SCENARIOS=agilitymore` (and the gather scenario's earlier
  agility parts) after touching the live binding.
- The Werewolf course is `world/agility_werewolf.rs` over its own
  `agility_werewolf::Host` (which extends the grapples'); its corpus cases
  are the last 624 and seed Kotlin's `Random.Default` (ThreadLocalRandom)
  per case from `tlrSeed`. Keep the quirks the corpus pins:
  `findLocalNPCs(location, 1663)` passes the trainer's id as the distance
  (the nearest NPC of any id talks), the nearest-werewolf comparator
  `(a.dist - b.dist).toInt()` is not transitive and is sorted with the
  JDK's TimSort (`world::java_sort`, whose contract failure is an error),
  and one SkullballBehavior instance (its `clearTime`) is shared by every
  ball. Live it is `live/items/agility/werewolf.rs`: the course's
  listeners are `WerewolfFn` entries of the registry (scenery, the stones'
  override from `listener_movement`), its scripts `Queued::Werewolf`, its
  MapArea the zone `AgilityCourseMapArea`. The skullball is not bound
  (its ball is made only by the unported SkullballBossDialogue) and its
  services refuse by name. Live, `findLocalNPCs(location, 1663)` walks
  only the chunks that hold an NPC, in the original's order and with its
  distance filter (the live chunk query refuses the 417 by 417 chunks the
  original visits; the region loads of the empty ones are skipped, a
  documented difference); `sendChat` of the player is its ForceChat mask
  (docs/prepared-masks.md); ContentAPI `forceMove` without a direction
  takes `Direction.getDirection` of the delta's larger axis, as the
  original. Run `RS09_LIVE_SCENARIOS=werewolf` after touching it.
- The Brimhaven Dungeon's listeners are `world/brimhaven_dungeon.rs` over
  `brimhaven_dungeon::Host` (which extends the Werewolf course's); its
  corpus cases are the last 74 (cases 10018 to 10091). The adapters added
  for it (SkillingTool.getHatchet, the diary's `isComplete()`, the
  interpreter's `open` with arguments recorded as `open_dialogue_args`
  only when there are any, `PulseManager.run(pulse)`, ContentAPI's logout
  listeners and `location`) change no earlier case. Keep the quirks:
  the entrance reads `saniboch:paid` before the Karamja diary (`||`) and
  removes the attribute after the climb (one fee, one entry); the
  stepping stones' pulse turns with `Direction.get(value & 3)` (cardinals
  only), starts at stage -1 only when the jump onto the first stone went
  north, ends at stage 5 when north (no diary task) or after its sixth
  walk, and its `stop` clears the "steppingstone" logout listener (which
  teleports the player back to where the first jump left it); the vines
  replace the vine with id 0 for 2 ticks and walk to the far side by the
  rotation's axis; the stairs ignore the option; the logs need agility
  30 and walk from wherever the player stands. Live it is
  `live/items/agility/brimhaven_dungeon.rs`: the registrations are
  `DungeonFn` entries of the registry (dispatched from `invoke_on`),
  installed by `install_agility_listeners` when the scan names the class;
  the stones' pulse runs on the world pulser and the vines' on the
  player's pulse manager (STANDARD), both kept as `Kept::Dungeon` among
  the agility pulses (the stones' kept until its stop). Saniboch's "pay"
  is this class's listener, so SanibochPlugin's handler is not reached,
  as in the original. Run `RS09_LIVE_SCENARIOS=brimdungeon` after
  touching it.
- The Yanille Agility Dungeon's listeners are `world/yanille_dungeon.rs`
  over `yanille_dungeon::Host` (which extends the Brimhaven Dungeon's and
  the arena's); its corpus cases are the last 97 (cases 10092 to 10188).
  The adapters added for it (the inventory's `freeSlots`, ContentAPI's
  `applyPoison` and `addItemOrDrop` recorded as single calls,
  `Player.sendMessages`, `Entity.teleport(location)`,
  `ClimbActionHandler.CLIMB_DOWN`, the BattleState, CombatStyle,
  `checkImpact` and `setAggressive` shells SalarinTwistedNPC compiles
  against, and MapZone no longer declaring `fireEvent`, which the
  original's MapZone does not) change no earlier case. Keep the quirks:
  both rubble ids answer both options and the id alone picks the way
  (2317 up to (2615, 9503), 2318 down to (2617, 9572)), each for 5.5
  experience; the ledge reads the player's location three times (the
  direction, `y == 9512` for the animation, the walk's start), draws
  `hasFailed(40, 0.01)` before the walk, and a failure still walks to the
  ledge itself (no experience) while its `Pulse(2, player)` calls
  `AgilityHandler.fail` to (2572, 9570) with `RandomFunction.random(1, 3)`
  drawn when the pulse runs; the chest checks the key before the free
  slots, locks for one tick only when the key is there, and replaces 377
  with 378 for 5 ticks only when the key was removed. SalarinTwistedNPC
  (205: aggressive, hit only by the four strike spells) is not ported.
  Live it is `live/items/agility/yanille_dungeon.rs`: the zone is a plain
  MapZone `Yanille agility`, the registrations `YanilleFn` entries of the
  registry (dispatched from `invoke_on`), installed by
  `install_agility_listeners` when the scan names the class; the ledge's
  failure pulse is a `DungeonPulse` on the world pulser, kept as
  `Kept::Dungeon` until it runs; `applyPoison` is the timers' and
  `addItemOrDrop` the ContentAPI port's. Run
  `RS09_LIVE_SCENARIOS=yanilledungeon` after touching it.
