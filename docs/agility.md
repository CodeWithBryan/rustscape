# Agility: the Gnome Stronghold course (`world::agility`)

Scope: the pinned `content/global/skill/agility/AgilityHandler.java`,
`AgilityCourse.java` and `GnomeStrongholdCourse.kt`, over the ported
ForceMovement (`world::force_movement`, docs/force-movement.md). The other
courses (Barbarian Outpost, Wilderness, Ape Atoll, the brimhaven arena,
Werewolf and the rest of the package) and the agility shortcuts are not
ported.

| original | here |
|---|---|
| `AgilityCourse` (size, passed obstacles, completion experience), `isCompleted`, `reset`, `flag`, `finish`, `getHitAmount`, `getCourse` | `AgilityCourse`, `flag`, `finish`, `hit_amount`, `get_course` |
| `AgilityHandler.hasFailed` | `has_failed` |
| `failWalk`, `fail`, the two `forceWalk`, `climb`, `walk`, `setObstacleFlag` | `fail_walk`, `fail`, `force_walk`, `force_walk_delayed`, `climb`, `walk`, `set_obstacle_flag` |
| the anonymous ForceMovement subclasses' `stop` | `AgilityMovement`, `movement_stop` |
| the anonymous Pulses' and the MovementPulse's `pulse` | `AgilityPulse`, `pulse` |
| `GnomeStrongholdCourse.handle`, `getDestination`, `configure` | `gnome_handle`, `gnome_destination`, `gnome_configure` (`TRAINERS`, `GNOME_OPTIONS`) |
| the "forcewalk" and "agility" logout listeners | `Logout`, `logout` |

The bodies are functions over `agility::Host`, which extends
`force_movement::Host`; every call the original makes outside these
classes is a required method with no default.

## Evidence, and what it does not show

- `fixtures/agility/oracle.jsonl` (219 cases, about 2,200 operations) is
  recorded from the unmodified sources above with the unmodified
  ForceMovement, Pulse, Direction, Point, ClipMaskSupplier, Animation,
  ForceMoveCtx, EntityFlag, PulseType, Plugin and Initializable, compiled
  with Kotlin 1.8.20/JDK 11 (`oracle/agility/generate.py`, `cargo xtask
  agility-oracle`), and `cargo test -p rs09-server --test all suite::agility::` replays
  every case over this module and compares each result and each recorded
  call in order. `Math.random` is the JDK's own, seeded per case.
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

## Live world

`world/live/items/agility.rs` runs `newInstance` when the class scan names
GnomeStrongholdCourse: the trainers are made and initialised and the
course is the option handler of its ten obstacles' scenery definitions.
The binding has no JVM corpus.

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
- Not bound, and refused by name: AgilityHandler.walk's MovementPulse to
  the start tile (taken only by a player who is not on it) and the members
  only failing obstacles reach (`fail`, `failWalk`, `hasFailed`, the hit
  amount, impacts, the forced animation, the instant teleport). No Gnome
  obstacle fails.
- `tests/live_world.rs`' gather scenario runs one lap (`agility_part`):
  every obstacle in order, the three ForceMove masks of the western pipe
  as the client decodes them, and the lap's 86.5 experience.
