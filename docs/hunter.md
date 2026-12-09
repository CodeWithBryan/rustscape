# Hunter (`world::hunter`)

Scope: the pinned `content/global/skill/hunter` trap framework: `Traps`,
`TrapSetting` with `MagicBoxSetting`, `DeadfallSetting` and
`NetTrapSetting`, `TrapNode` with `BoxTrapNode` and `NetTrapNode`,
`TrapWrapper`, `TrapHook`, `HunterManager`, `HunterGear`,
`TrapCreatePulse`, `TrapDismantlePulse`, `HunterNPC`, `HunterPlugin`'s
option handler and its `HuntingItemUseWithHandler` (bait and a lit torch
used on a set trap); butterfly and impling netting (`bnet`: `BNetTypes`,
`BNetNode`, `ImplingNode`, `BNetPulse`, in `world::hunter::bnet`) with
HunterPlugin's `HunterNetPlugin` ("catch") and `HunterItemPlugin`
("release", "loot"), and `ImplingJarListener`'s "loot" on the impling jars
(`content/global/handlers/item`); and pitfalls (`HunterPitfall.kt`:
PitfallListeners and PitfallNPC, in `world::hunter::pitfall`); and kebbit
tracking (`tracking`: HunterTracking with CommonKebbitEast and
PolarKebbitHunting, TrailDefinition, in `world::hunter::tracking`); and
falconry (`world::hunter::falconry`: FalconryActivityPlugin with its
FalconryPlugin option handler and equipment plugin, FalconCatch,
FalconryCatchPulse with its return pulse, and PiscFalconryListener).
Matthias's dialogue (`MathiasFlaconryDialogue`: the falcon hire,
quick-falconry's dialogue) is a content-kit port, docs/mathias-flaconry-dialogue.md.
The impling classes (`world::hunter::implings`: ImplingController,
ImplingSpawnerBehavior, ImplingBehavior and ImplingData with
ImplingClipper, with `WeightedTable.roll`) are ported and live. Puro Puro
(`world::hunter::puro`, `content/minigame/puropuro`): PuroPuroPlugin (the
"puro puro" MapZone on region 10307 with its minimap state, the 35 wheat
sets and their world pulse, `pushThrough`) with its PuroOptionHandler
(the jar generator, the impling scroll's "toggle-view", Elnock's "trade"),
CropCircleController and ImpDefenderBehavior; its FairyAerykaDialogue and
WanderingImplingDialogue are content-kit ports
(docs/fairy-aeryka-dialogue.md, docs/wandering-impling-dialogue.md).

## Rules for changes

Read this section before changing this area: it lists the checks to run and
what must be preserved.

- For the trap framework (world/hunter) run `cargo test -p rs09-server
  --test all suite::hunter::` and `cargo xtask hunter-oracle --check` with
  Python/JDK 11 (oracle/hunter, its [[check]] in oracle/ci.toml).
  Preserve the 627 cases of fixtures/hunter; add cases at the end of
  oracle/hunter/cases.py. The pitfall cases' `System.currentTimeMillis()`
  is the oracle JVM's wall clock (the replay's is the state's `now`):
  only stamps far from both (long past, or the year 2100) are compared.
  The tracking classes' Kotlin `Collection.random()` (the unseeded
  `Random.Default`) is answered in the oracle by a same-package adapter
  (`adapters/content/global/skill/hunter/tracking/KotlinRandom.kt`, the
  case's `kdraws`) and in the library by `tracking::Host::kotlin_random`:
  keep it apart from `RandomFunction.RANDOM` (`next_int`). Falconry's
  `RandomFunction.getRandom` is `Math.random()` (unseeded): the oracle
  answers it from the case's `mdraws`, the library through
  `falconry::Host::math_random`. The generator runs the JVM with
  `-XX:hashCode=2` (identity hashes pinned). The implings' (group 9)
  `WeightedTable.roll` shuffles with Kotlin's `shuffled()` (an unseeded
  `Collections.shuffle`): the oracle's WeightedTable is the pinned text
  with that one call answered from the case's `sdraws`, the library's
  `implings::Draws::shuffle_draw`; keep it apart from `random_double`
  (`RandomFunction.random(a, b)`, the case's `doubles`). Puro Puro
  (group 10) adds three more unseeded sources: CropCircleController's
  Kotlin `Array.random()` (`kdraws`, `puro::Host::kotlin_random`),
  ImpDefenderBehavior's `RandomFunction.randomDouble` (ThreadLocalRandom:
  `tdoubles`, `random_double`) and `ZoneBorders.getRandomLoc` (the case's
  `randomLoc`, `borders_random_loc`); `GameWorld.getTicks()` (`ticks`,
  unrecorded) and ContentAPI `getWorldTicks()` (`api_ticks`, recorded as
  `worldTicks`) are separate methods. The oracle resets PuroPuroPlugin's
  statics (WHEAT, PULSE) and CropCircleController's companion before every
  case by reflection, since one JVM runs every case.
  Every call the original makes outside these
  classes is a required `hunter::Host` method in the original order; never
  add a default or answer one inside the library.
- Keep the original's quirks: `TrapCreatePulse`'s constructor runs
  `checkRequirements` and `start()` runs it again (a refusal's message is
  sent twice); `HunterGear`'s `contained` counter is not reset between gear
  sets; `TrapDismantlePulse` sets `busyTicks` to the world tick plus the
  wrapper's absolute tick; the catch pulse asks `getTransformId` twice;
  `NetTrapSetting.handleCatch` sets the failed object at counter 3 even on a
  success; the imp teleport's `getLocation() != teleportLocation` is a
  reference comparison and always true; a grenwall's note is sent before
  its Summoning check; `HunterNPC.getMovementDestination` draws
  `random(170)` before anything else and falls back to NPC's own
  destination (`npc_hunter_destination` answers `None` there);
  `HuntingItemUseWithHandler.handle` refuses the trap's owner ("This
  isn't your trap!", its `isOwner` test is not negated) and fails with a
  NullPointerException on another player's trap (`use_with_trap`);
  HunterItemPlugin's "loot" casts `BNetTypes.forItem` to ImplingNode (a
  ClassCastException on the black warlock jar 10014, a
  NullPointerException on an unknown item); BNetPulse does not reset the
  animation when it stops; `BNetPulse.isSuccessful` and
  `ImplingNode.isBroken` divide by an unseeded `new Random()` draw
  (`bnet::Host::unseeded_next_int`) and `getChanceItem` shuffles
  (`shuffle`): never fold them into `RandomFunction.RANDOM`.
- For the live binding (world/live/items/hunter.rs and its hooks in
  npc.rs, npc_walk.rs, npc_death.rs, live/regions.rs, live/npcs.rs,
  live/walk.rs, live/host.rs, live/scenery.rs, live/global.rs, live/items.rs,
  live/ground_items.rs (a ground trap's "lay"), live/graphics.rs (the
  positioned graphic and the chunk GraphicUpdateFlag), live/combat/host.rs
  (`check_impact`), navigation.rs and player_walk.rs (`find_between`),
  live/ported/npc_options.rs, items/milking.rs, items/pickpocket.rs `has_clue`, live/boot.rs,
  and for pitfalls items/pitfall.rs with its hooks in live/items.rs
  `invoke_on`, live/talk.rs `listener_movement` (the `setDest`),
  live/combat/behaviour.rs (PitfallNPC's class) and items/agility.rs
  `force_movement_run`, for tracking items/tracking.rs with its
  `SceneryPlugin::Tracking` in live/scenery.rs, live/global.rs and
  live/walk.rs, and for falconry items/falconry.rs with its hooks in
  items/hunter.rs, live/host.rs, items/milking.rs, ported/npc_options.rs,
  ground_items.rs (`handler_walk`, `handler_walk_for`), live/items.rs and
  combat/player_death.rs (the equipment plugin), items/agility.rs (the
  Falconry stile) and live/global.rs (the login plugin's
  `ActivityManager.start`), and for implings items/implings.rs with its
  hooks in live/content.rs (the tick listener), live/npcs.rs (the
  behaviours' tick, the respawn event), live/walk.rs (`npc_supplier`,
  `Deferred::ImplingRespawn`), live/host.rs, live/combat/behaviour.rs
  (`LiveImpling`), pathfinding/dispatch.rs and player_walk.rs
  (`IMPLING_CLIPPER`))
  run `RS09_LIVE_SCENARIOS=hunter cargo test --release -p rs09-server
  --test live_world -- --nocapture` (with `puro` for live/items/puro.rs
  and `impbox` for live/items/imp_box.rs; under `flock /tmp/live_world.lock`
  on a shared machine). The binding has no JVM corpus; keep the
  deviations listed under "Live world" named in this doc and in
  docs/live-world.md.

## Evidence, and what it does not show

- `fixtures/hunter/oracle.jsonl` (627 cases, 5,973 operations, 35,425
  trace rows) is recorded from the unmodified sources compiled with Kotlin
  1.8.20/JDK 11 (`oracle/hunter/generate.py`, `cargo xtask hunter-oracle`),
  and `suite::hunter::` replays every case over this module
  (`oracle/hunter/native.rs`) and compares each result and each recorded
  call in order. The cases cover the trap table (`Traps`, settings, nodes,
  `forNode`, `getNode`), the trap limits by level, the gear chance, laying
  a bird snare (requirements, the ground item, the scenery, the pulse's
  durations), the tick hook's time-up, logout, dismantling (ownership,
  inventory space), smoking and baiting, the catch rolls with success and
  failure, uncatchable NPCs, `getMovementDestination`'s draws, `handleDrops`
  and the imp rolls; box traps (a ferret's catch and failure, the
  Summoning levels of `BoxTrapNode`, the grenwall's note, bait and smoke,
  the collapse) and net traps on a young tree (the net on the player's
  side, a swamp lizard's catch and failure with `NetTrapSetting`'s
  `handleCatch`, the missing net or rope, the four sides, the collapse
  and logout); `HuntingItemUseWithHandler`'s ids and `handle` (compiled
  from the unmodified HunterPlugin.java): bait, a torch and a coin on a box
  trap by its owner and under another name, after logout, on a plain trap
  object without a manager, with one and under a name whose hash is the
  default uid; the netting table (`BNetTypes`, the implings' loot) and
  ImplingLoot's entries, the handlers HunterNetPlugin, HunterItemPlugin
  and ImplingJarListener register, "catch" on an NPC no type lists, each
  of BNetPulse's refusals (level, a weapon, no net for butterflies and
  implings, no jar with "a"/"an", an invisible or dead NPC), catches of
  each butterfly (the magic net's +5) and of implings in and out of the
  "puro puro" zone (eclectic and essence ask the zone again), a second
  catch inside the NPC's ten "dead" ticks ("Ooops! It's gone."),
  requirements lost mid-pulse, a stop; "release" of chinchompas (one and
  five), a ferret, a lizard, the butterflies and items without a release;
  HunterItemPlugin's "loot" (the cast failure, the null, a full
  inventory); ImplingJarListener's loot with and without a clue
  (`excluding`), an empty roll, a missing jar, two jars, a non-jar and
  before registration; deadfalls (group 4): a young tree's set-trap
  with a knife and logs at each of the four facings, a wild kebbit on
  each candidate side (DeadfallSetting.canCatch's `faceLocation` and
  "kebbit-dir", the fall on the kebbit's side, the final object), the
  missing knife or logs, the level, the one-deadfall limit, the time-up,
  a caught kebbit checked from either side and an unsprung deadfall
  dismantled; rabbit snares (group 4): laid below and at level 27,
  investigated, dismantled, a bird walking onto one (RABBIT_SNARE lists
  no NPC, so nothing is caught), the time-up and logout with two laid;
  a ground trap's "lay" (group 4): a box trap, a rabbit snare and a magic
  box from the ground at the player's tile, a snare below its level and a
  box whose ground item is a tile away (nothing is laid: TrapCreatePulse
  lays at the player's tile); imp boxes (group 5): an imp (708, 709, 1531)
  walking into a magic box at level 71 and 99, MagicBoxSetting.handleCatch's
  positioned graphic (932) and moveStep on a catch and a failure, the
  check (imp-in-a-box 10027 and 450 experience) and the failed box's
  dismantle, the movement destination at level 70 and 71, a laid box's
  bait, investigate and collapse, and bait on a caught box; pitfalls
  (group 6, HunterPitfall.kt compiled unchanged): the listeners'
  registrations, `setDest` (the nearest jump spot with HashMap order on
  ties, an unknown pit's "Error: Unimplemented pit" message), "trap"
  (the level, the trap limit with the count raised even when the logs or
  knife are missing, the varbit, the sound, the collapse pulse after 201
  updates with a stamp long past and one in the future), "jump" (no
  teased beast, a beast too far, the same pit twice, a catch: the beast's
  teleport into the pit, its death, the varbit 3; a miss: the landing
  tile `dst.transform(dir, 1 for south and west, else 0)`, the leap
  animation and the beast's attack), a spiked pit's "dismantle", each
  caught beast's "dismantle" (good or tatty fur on the skill chance, big
  bones, experience, the Karamja diary task for a graahk, which finishes
  and sends the message even without the two free slots), "tease" (the
  level by name, the stick, the attack) and PitfallNPC (ids, isAttackable,
  isIgnoreAttackRestrictions, walkRadius); kebbit tracking (group 7,
  HunterTracking.kt, TrailDefinition.kt, CommonKebbitEast.kt and
  PolarKebbitHunting.kt compiled unchanged): each tracker's `newInstance`
  (its draw, `addExtraTrails`, the registrations and the resulting
  linking list), "inspect" with no trail on a non-start object and at
  hunter level 0, whole trails generated from each start object with
  several draws (the tunnels of the polar trails, a draw past a short
  candidate list failing with an IndexOutOfBoundsException), every
  object inspected in rounds (tracks, nothing of interest, the end),
  "attack" with the noose wand worn, held or missing, and the reward
  pulse (fur, bones, meat, experience, the cleared trail; a full
  inventory's rewards dropped); falconry (group 8,
  FalconryActivityPlugin.java, FalconCatch.java, FalconryCatchPulse.java,
  FalconryZone.kt and PiscFalconryListener.kt compiled unchanged): the
  catch table, ActivityManager.register (the plugin's handlers and the
  equipment plugin), start (a new instance and zone each time, the saved
  attribute), enter, leave and logout with the glove and falcon in the
  inventory, worn or both (removeItems), teleport, interact, the isWalk
  answers, "quick-falconry" (dialogue 5093), the equipment plugin's
  "unequip" in and out of the zone, "catch" (the distance, the level,
  hands or shield worn, no falcon, a catch at several distances with
  each `Math.random()` draw for each kebbit, a kebbit that moved, a miss
  and a stop), the 100-tick return pulse (with and without Matthias in
  the repository), "retrieve" (success, a full inventory, the falcon
  after leave, the glove in the inventory, no falcon, another owner) and
  PiscFalconryListener's borders and areaLeave; implings (group 9,
  ImplingController.kt, ImplingBehavior.kt, ImplingSpawnerBehavior.kt and
  ImplingData.kt compiled unchanged): the tables, the registration and
  `defineCommands`, the controller's first tick (every site, three draw
  patterns), its countdown, the clearing by five and the next generation,
  generateSpawnersAt for each spawn type and at the weights' boundaries,
  deregister (graceful or not), an empty clear, the spawners' onCreation,
  tick before, at and after the transform time and the transform for
  each tier (overworld and Puro Puro), a spawner without a table (-1),
  onRespawn, the clipper, a controller-made spawner caught
  (onDeathFinished's deregister), the implings' onCreation, tick chat
  roll, onRespawn (with a null teleport location), drops, canBeAttackedBy
  (styles, books, spells, a null spell, an NPC attacker) and a transformed
  Puro spawner's death (reTransform); Puro Puro (group 10, 60 cases,
  PuroPuroPlugin.java, CropCircleController.kt and ImpDefenderBehavior.kt
  compiled unchanged): newInstance (the zone's uid, region and the four
  plugins, the option handler's five keys), configure twice, enter (a
  player, an NPC, before and after the wheat is spawned, from a plugin
  made without newInstance), the wheat pulse's wilting and regrowth over
  the world pulser (with the wheat pulses' animation durations), leave
  (logout or not, player or NPC), pushThrough from each side of the wheat
  (level, each imp box, an object in the way, both messages), interact by
  an NPC, on an NPC or an item (a ClassCastException for an item with a
  wheat id), the jar generator (both jars, "check", the last charge, too
  few charges, a removal that fails, a foreign option), the scroll in and
  out of the zone with and without an overlay, Elnock's options, a scenery
  option, the crop circle at each of the eight sites and its move after
  1,500 ticks, its login message before and after, "enter" (each imp box)
  and "leave"/"quick-leave" (with and without the saved exit), and the
  imp defenders' onCreation, tick (each roll, the capture tick, no player
  near, no jar, each jar, a repellent) and TryReleasePulse (freed or not);
  ImpBoxListener (group 11, 76 cases, ImpBoxListener.kt with Lamps.java,
  LightSource.java, IfaceSettingsBuilder.kt, FacialExpression.java and
  IronmanMode.java compiled unchanged; InterfaceListener, DialogueLabeller,
  PlayerMonitor, ItemConfigParser and the ContentAPI calls it makes are
  recording adapters): its registrations (none before defineListeners),
  "bank", "talk-to" (the dialogue file and its box) and a foreign option
  on each box, setText for every box and self-banking, the interface's
  onOpen settings (`IfaceSettingsBuilder`'s 6), bankItem through every
  check in order (ImpBoxRefusal swept over its ids and edges, teleblocked,
  unbankable, each ironman mode, the box itself, combat, the roll, the
  Wilderness level 20 and 21), banking a stack and a noted item (unnoted),
  each box's decrement (and none left), a full bank, a failed removal
  (recovered from the bank or not), the interface's deposit and examine on
  a slot, an empty slot (a NullPointerException) and other buttons and
  opcodes, and ImpBoxDialogueFile's conversation as its labeller calls in
  order with its three execs for each box (the conversation's paging
  through the live dialogue_dsl labeller is not part of this corpus).
  The oracle's SceneryBuilder adapter places a copy, so the wheat pulse's
  and the crop circle's removal of the original object answers false in
  the corpus (the replay's recording host emulates it); ElnockInquisitorDialogue's
  `openShop` is a recorded host service. Not covered: `generateTrail` running out
  of tries (no draw sequence of these trails reaches it). ImplingJarListener.kt, WeightedItem, IntType and
  Container are compiled unchanged; WeightBasedTable, InteractionListener,
  TreasureTrailManager and ContentAPI's removeItem/addItemOrDrop are
  recording adapters (as in oracle/thieving).
- Not established by the corpus: a failed catch (its outcome depends on
  the unseeded draw), an ImplingNode jar actually opened (getChanceItem's
  shuffle), the table's positions, weights and slots (the drop-tables
  corpus's) and the roll itself.
- What the corpus does not establish (see `scope` in
  `fixtures/hunter/provenance.json`): the player, NPC, scenery, ground item,
  region, world and definition services are recording adapters answered
  from declared case state. The driver calls the traps, the manager, the
  pulses and HunterNPC's overrides itself; no pulse runner, option
  dispatch, NPC walking or live world is run.
- The live world's `hunter` scenario (`snareman`, Hunter 99, the world in
  dev mode) lays a bird snare in the Feldip crimson swift area, waits for a
  crimson swift (5073) to walk into it (picking up and relaying a snare that
  falls over), checks it and asserts 34 Hunter experience, 8 red feathers
  (10088), raw bird meat (9978), bones (526) and the snare back. Its
  `boxman` part lays a box trap among the Piscatoris ferrets (5081) and
  checks the shaking box (19189) for the ferret (10092), the box and 100
  experience; its `netman` part sets the young tree (19679) at 3538,3445
  by the Canifis swamp lizards (5117) with a small fishing net and a rope,
  sees the bent tree and the net, and checks the caught trap (19675) for
  the net, the rope, a swamp lizard (10149), 152 experience and the young
  tree back. No live check asserts a failed catch, a trap limit, a
  requirement refusal, the dismantle of an unsprung trap, another
  player's trap, or logout. Its `baitman` part uses a banana and a lit
  torch on the player's own box trap in Lumbridge and sees "This isn't
  your trap!" with both kept (HuntingItemUseWithHandler). Its
  `netcatcher` part wields a butterfly net in the Piscatoris hunter area,
  "catch"es ruby harvests (5085) until one is caught (24 experience, the
  butterfly jar for a ruby harvest jar 10020) and "release"s it (the
  butterfly jar back); its `jarman` part "loot"s baby impling jars
  (11238) through ImplingJarListener until one opens (a roll of nothing
  keeps the jar) and sees one jar gone and the impling jar back. Its `fallman` part
  sets the Piscatoris young tree (19205) at 2316,3523 with a knife and
  logs (the deadfall 19206, a log used), waits for a wild kebbit (5089)
  to walk in (it faces the trap through its face mask) and fall the
  trap (19213 or 19214, then 19218), and "check"s it for kebbit fur
  (10113), bones (526) and 128 experience with the young tree back and
  the knife kept. Its `rabbitman` part lays a rabbit snare (10031) in
  Lumbridge (19333 on the player's tile) and "dismantle"s it for the
  snare back with no experience. Its `groundman` part drops a bird snare
  in Lumbridge and asks the ground item's "lay" (its fourth ground
  option) while standing on it: HunterPlugin.getDestination sends the
  player a step off and nothing is laid (TrapCreatePulse lays at the
  player's tile, so the original silently does nothing there); asked
  again, the player walks onto the snare, the ground item is taken, the
  snare set (19175) and "dismantle" hands it back. Its `impman` part
  "activate"s a magic box (10025) among the imps (708) at 2934,3301 until
  an imp walks in, sees the catch's positioned graphic (932,
  PositionedGraphic's 17) and the caught box (19226), "check"s it for an
  imp-in-a-box (10027, the magic box is not handed back) and Hunter experience (capped below the
  imp's 450 by the tutorial's cap), then waits (at most six minutes from
  login) for an imp teleport's graphic (1119) in a chunk update (230)
  from one of the imps in view (HunterNPC.tick's one in 1000). No live
  check asserts the teleport of `checkImpact` (a hit on an imp). Its
  `falconman` part logs in inside the Piscatoris falconry field (Hunter
  60, the falcon 10024 worn, the saved "falconry" attribute: the login
  plugin starts the activity), sees the falcon's "Remove" refused ("Leave
  the area in order to remove your falcon."), "catch"es spotted kebbits
  (5098) until one is caught (the glove 10023 worn meanwhile) and
  "retrieve"s the Gyr Falcon (5094) for spotted kebbit fur (10125), bones,
  Hunter experience and the falcon worn again. No live check climbs the
  Falconry stile (19222; its tile is not asserted), leaves the field,
  asserts a miss or the falcon's return pulse. Its `matthiasman` part
  hires the falcon from Matthias and hands it back through
  "quick-falconry" (docs/mathias-flaconry-dialogue.md). Its
  `implingman` part logs in at the Isafdar LowTierOnly site (2277,3186),
  whose spawner (made by ImplingController's first tick, invisible, its
  region inactive until then) turns into a low-tier impling on its first
  tick, "Catch"es it with a butterfly net (Hunter 99) for the impling's
  jar and sees it cleared (onDeathFinished's deregister). No live check
  asserts the controller's 30-minute clearing (poofClear), the 1119
  graphic of the transform, an impling's "Tee-hee!", walking over water
  (ImplingClipper), a Puro Puro spawner or respawn, canBeAttackedBy, a
  missed catch, a chinchompa release or a clue roll.

## Live world

`world/live/items/hunter.rs` installs HunterPlugin at boot when the class
scan names it: "option:lay"/"activate" on the item traps, "set-trap" on the
object traps, "dismantle"/"deactivate" on the fail ids, "deactivate",
"dismantle" and "investigate" on the set traps, "check" and "retrieve" on
the caught traps and the net trap ids, as `newInstance` puts them on the
definitions. HunterManager is run as the login and logout listener the
scan lists. TrapCreatePulse and TrapDismantlePulse run as content pulses of
the player's pulse manager (their `stop()` resets the animation); the catch
pulses GameWorld.Pulser holds run once a tick. HunterNPC's `updateLocation`
runs from the zone monitor's `updateLocation` of every NPC whose id `Traps`
lists, its `getMovementDestination` from the NPC's walk (`walk_next`), and
its `handleDrops` withholds the drops of a caught NPC in `NPC.finalizeDeath`.
HunterNetPlugin's "catch" is a content NPC handler (`put_content_npc_handler`,
run from `run_content_npc_handler`) on every netted NPC id; it runs BNetPulse
as a content pulse of the player's pulse manager. HunterItemPlugin is the
global "release" item option handler and "option:loot" on the black warlock
and impling jars; ImplingJarListener's "loot" is in the InteractionListeners
registry, run before the option handler as PacketProcessor does; the
registry's `run` answers true whatever the listener returns, so a roll of
nothing keeps the jar and HunterItemPlugin's "loot" is reached only on the
black warlock jar (10014), where its ImplingNode cast fails.
HuntingItemUseWithHandler is use-with handler 26 (`items/hunter.rs`
`USE_HANDLER`), keyed by every trap's set-trap ids (OBJECT_TYPE) with the
bait ids and the lit torch allowed; it has no `getDestination`, so the
player walks to the trap first.
A wrapper (the original's TrapWrapper) is dropped from the world's hunting
state at the end of each tick once no manager's trap list, no hook list and
no running catch or dismantle pulse holds it (`Hunting::reclaim`), as the
original's garbage collector would. A HunterManager's slot is freed the same
way once its player's attribute and tick hook are gone (logout) and no
running trap pulse holds it (`Hunting::retire_managers`); the next login
takes a freed slot before adding one.

Deviations, by name:

- HunterManager's tick hook runs right after the player's walking call
  returns (with the whole world), not inside `Entity.tick`'s dispatch
  before the walking queue moves.
- The catch pulses run after the world runner's other pulses, before the
  content tick listeners.
- `playAudio` at the trap's location is sent to the player as a plain synth
  sound, without the positioned radius.
- `HunterNPC.getMovementDestination` reads the trap owners' static Hunter
  and Summoning levels and worn hunter gear from a snapshot taken right
  before the NPC's tick (the NPC walks over the walking host, which has no
  player skills or equipment); nothing changes them in between.
- A ground trap's "lay" runs HunterPlugin from the ground items' option
  dispatch (`ground_items.rs` `ground_hunter`: isWalk() false,
  isWalk(player, node) true, delayed) with the whole world right after
  the walking call returns (`Deferred::HunterGround`), as the scenery
  handlers are; its getDestination is `walk.rs`'s ground branch.
- BNetPulse's NPC "dead" and "looting" attributes are kept in the hunter
  state (as the `hunter` attribute is), not the NPC's attribute map.
- ImplingLoot's tables (with their random insert positions) are made at
  the first jar looted, not at the class scan.
- Puro Puro (`world/live/items/puro.rs`, live_world `puro`): PuroPuroPlugin
  is installed after HunterPlugin when the class scan names it (the "puro
  puro" zone, SAFE, on region 10307 with its uid; the option handler's five
  keys; CropCircleController's three scenery listeners). The zone's `enter`
  and `leave` come from the zone monitors (an impling's experience now asks
  the real zone); its `interact` on the six wheat ids is
  `content_zones::Decision::Puro`, run with the whole world right after the
  scenery option (as BrimhavenArena's), and refused from an
  InteractionListeners arrival. Deviations, by name: PULSE, the wheat
  pulses and ImpDefenderBehavior's TryReleasePulse run on the content tick
  at CropCircleController's place among the tick listeners (after
  ImplingController), not on the world pulser or the NPC's pulse manager;
  the spawned imp defenders' onCreation runs once at the first such call
  (the zone is configured after the NPC spawn, so the start-up NPCs enter
  it when they first move, not during NPCSpawner); ImpDefenderBehavior's
  tick runs before the NPC kernel (as the impling behaviours');
  a captured player's logout (`Live::puro_logout`, from round_logout)
  drops the defender's capture and cancels its pending TryReleasePulse (the
  original's pulse would go on with the departed Player object; here the
  slot is gone);
  `RegionManager.getLocalPlayers(location, 2)` is the players within two
  tiles in node order; Kotlin's `Array.random()` and `randomDouble` draw the
  world thread's ThreadLocalRandom, `ZoneBorders.getRandomLoc` the
  start-up generators' unseeded constructions. PuroOptionHandler's
  Elnock branch runs ElnockInquisitorDialogue's `openShop`
  (docs/elnock-inquisitor-dialogue.md), though Shops' generic "trade"
  listener takes Elnock's "Trade" first, as in the original.
  CropCircleController's login listener runs as one of
  `GameWorld.loginListeners` (its message names the live world's own
  circle: live_world's login comparison checks it up to the name;
  world_login still pins the original's stand-in packet for it); the live
  scenario covers the zone's `enter`
  (the wheat spawned), the jar generator's "Butterfly-jar" and
  "Impling-jar", the impling scroll's "Toggle-view" (overlay 169) and the
  wheat's "Push-through" (the message and the forced move past it), not
  the crop circle's listeners or the defenders.
- ImpBoxListener (`world/hunter/imp_box.rs`, `world/live/items/imp_box.rs`,
  live_world `impbox`): installed when `scan.contentInterfaces` names it.
  Its `onUseAnyWith` on both boxes and the boxes' "bank" and "talk-to"
  go into the InteractionListeners registry (an item on a box arrives
  flipped, the used item first, as `InteractionListeners.run` does); its
  `onOpen(478)` runs inside `InterfaceManager.open` on the world's inner
  state (its one call, the slot settings packet) and `on(478)` from the
  button dispatch. ImpBoxDialogueFile is `ImpConversation` over the
  dialogue_dsl labeller, opened by ContentAPI `openDialogue` with a new
  NPC 1531. The bank add and removals, `unnote`, `amountInInventory` and
  the inventory slot read go through the ContentAPI port's live host;
  `PlayerMonitor.log(DUPE_ALERT)` is a line of the world's log (the
  player monitor is not ported). The live scenario covers "Bank" (the
  interface and its text), an item used on the two-charge box (banked,
  the box becomes the one-charge box), the interface's deposit (the
  magic box) and "Talk-to" opening the conversation; not the refusals,
  the examine button or the conversation's options.
- The magic box's positioned graphic is
  `Live::send_positioned_graphic` (`live/graphics.rs`, the telekinetic
  grab's packet). HunterNPC's `tick` (after the NPC's own tick, in
  `npc_tick_unisolated`) and `checkImpact` (after the NPC's own, in the
  combat host's `check_impact`) roll the imp teleport on every NPC id
  `Traps` lists; getPathableRandomLocalCoordinate is ported in the
  binding (`pathable_random`: ZoneBorders.getRandomLoc's two `new
  Random()` draws on the unseeded generators, `Pathfinder.find(center,
  dest, size)` as `Navigator::find_between`), `sendGraphics(1119,
  location)` is a GraphicUpdateFlag on the location's chunk
  (`Live::send_graphics_at`, a `chunk_sync::Flag::Foreign` written by
  `live/graphics.rs`) and the INSTANT teleport sets the NPC's teleport
  location. `Entity.faceLocation` of an NPC
  (`DeadfallSetting.canCatch`) registers the NPC's face-location mask
  (`Live::npc_face_location`).
- PitfallListeners' and HunterTracking's player attributes (the pit count
  and stamps, the teased beast, a beast's last pit; the trails and their
  indices) are kept in the pitfall and tracking states, not the attribute
  maps (the original's are not saved either). Their pulses (a pit's
  collapse, a kebbit's reward) run with the catch pulses, and a pulse
  whose player left stops without its body. Kotlin's `Collection.random()`
  in the trackers draws the shared generator (the original's is the
  unseeded `Random.Default`).
- Falconry (`items/falconry.rs`): ActivityManager holds only the falconry
  activity (a stile or login start of another name is refused by name);
  ActivityPlugin's own enter and leave set the safe zone, safe respawn and
  (on leave) the spawn location but keep no "activity" attribute (its
  object has no live reader); every `ActivityManager.start` registers a
  new instance zone as the original does. The catch pulse compares the
  kebbit's location by value (the original's `!=` is a reference
  comparison, true for a moved kebbit). The falcons' "falcon:owner" and
  "falcon:catch" attributes are kept in the falconry state and dropped
  at the hunter tick once the falcon has left the world; the return pulse
  runs with the catch pulses, and one whose player logged out still runs
  its body (the projectile and the falcon's clear). Positioned sounds are
  plain synth sounds; `Math.random()` draws the world's persistent
  Math.random stream (`WorldGenerators::math_random`, scaled by `max + 1`),
  not a generator rebuilt per draw (consecutive seeds give correlated first
  draws). FalconryPlugin's equipment plugin answers `fireEvent("unequip")`
  also on EquipmentContainer's replacement path (`player.equipment.add`
  swapping out the glove or falcon): the equipment context carries whether
  the player is in the falconry zone, and the refusal's dialogue is sent
  once the container operation returns (the original sends it inside
  `fireEvent`, before the operation's rollback). As in the original, the
  refused swap's rollback still moves the falcon through the inventory and
  re-adds it to the equipment's first free slot (live_world `falconman`).
  "quick-falconry" opens dialogue 5093 (MathiasFlaconryDialogue,
  docs/mathias-flaconry-dialogue.md).

Pitfalls (`items/pitfall.rs`): PitfallListeners' `on` handlers and its
`setDest` are in the InteractionListeners registry; the beasts get
PitfallNPC's class (`combat/behaviour.rs`) and `walkRadius` 22, and a jump
is `ForceMovement.run` (`items/agility.rs` `force_movement_run`). Tracking
(`items/tracking.rs`): CommonKebbitEast and PolarKebbitHunting install
their scenery handlers ("inspect", and "search"/"attack" on the burrows
19428 and 19435) as `SceneryPlugin::Tracking` (OptionHandler's walk:
`isWalk()` true, no destination override, delayed).

Implings (`items/implings.rs`): ImplingController's `tick` runs as a
tick listener (`Live::content_tick_listeners`, after SpotManager as in the
scan order), after the `poofClear` world pulses it submitted (their third
run hides the NPC with graphic 86 when its region is active, the fourth
clears it). The NPC's behaviour is `NPCBehavior.forId` of its current id
(the classes keep it so), so the hooks dispatch on the id:
ImplingSpawnerBehavior's and ImplingBehavior's `tick` run before the NPC
kernel in `Live::npc_tick_of` (RockSlug's place; both answer true),
`onCreation` after `NPC.init` of the spawners the controller makes and,
once at the first tick listener call, over the Puro Puro NPCs the spawn
file made (the start-up's `NPC.init` ran the default behaviour),
`onRespawn` after the kernel's respawn event (`Deferred::ImplingRespawn`;
the teleport location is the NPC's spawn), `onDeathFinished`,
`onDropTableRolled` and `canBeAttackedBy` through the live NPC behaviour
(`LiveImpling`), and ImplingClipper is the walk's custom clipping supplier
(`dispatch::IMPLING_CLIPPER`). "transformTime" is the live NPC attribute
map's, `setRespawnTicks` writes the definition's `respawn_delay`,
`isRespawn` the `npc:no-respawn` attribute; `WeightedTable`'s shuffle
draws the startup generators' unseeded constructions. Deviations: the
behaviour hooks run at those points rather than inside `NPC.tick` (the
tick before the kernel, onRespawn right after the walking call), and the
`implings` admin command (`defineCommands`) is not registered.

## Not ported

`CommonKebbitWest` (an empty class in the original). Puro Puro's
ElnockInquisitorDialogue is a content port of its own
(docs/elnock-inquisitor-dialogue.md). Rabbit snares catch nothing in the original
(`Traps.RABBIT_SNARE` lists no NPC node). A successful bait or smoke (`TrapWrapper.bait`,
`smoke`) is not reachable through HuntingItemUseWithHandler in the
original (the owner is refused, anyone else fails), so only the corpus
drives them.
