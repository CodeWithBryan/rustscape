# Activities and cutscenes

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For the activity and cutscene framework (world/activities: ActivityManager's
  registry, register and start; ActivityPlugin and CutscenePlugin as a native
  zones::Zone with their enter/leave, region bases over native instances,
  start/leave/stop/end and the StartPulse/EndPulse bodies; Cutscene.kt with
  its stages, dialogue updates, camera, NPC and teleport helpers, timed and
  ending pulses, death hook and logout listener), run `cargo test -p rs09-server
  --test all suite::activities::` and `cargo xtask activities-oracle --check`
  with Python/JDK 11 (its cache input is fixtures/dynamic-regions/cache.json,
  hash-checked, never re-exported), plus the dynamic_regions, zones,
  dialogue, dialogue_dsl, interfaces, pulses and content_timers suites and
  dynamic-regions-oracle. Preserve the 513 cases (68 designed, 445 injected
  failures). Keep register's configure only when not instanced, start's
  reassigned plugin (a failing configure reports the new instance) and the
  dev-mode reads that fail on null settings; safeRespawn read at
  construction; the start/end pulses built with `checks = [null]` and their
  `counter++` switches; "real-end" removed then stored, the EndPulse's
  original-loc read before real-end with one cast; setRegionBase(regions)
  comparing region units with tile coordinates and adding RegionZones to the
  lists directly; Cutscene.start running the stored stage before resetting
  it; the lateinit base failing as Uninitialized; the fading end's `when`
  returning true right after the ninth-run teleport; the stop override's
  empty-simple-name log of failing end actions; addedNPCs in Java HashMap
  order with the table kept by clear(). Every outside call is a required
  Host service with no default (the host is the zones and dynamic_region
  host); PlayerCamera and the ContentAPI dialogue functions are services;
  pulses dispatch by identity through activities::Pulses. Content
  activities and cutscenes are Content/Script implementations;
  `Content::end` is overridable (FluffyCutscene's `end()` calls
  `plugin::end_base` first, as `super.end()`), and so is
  `Content::start_pulse` (`getStartPulse()`: `None` is the framework's
  StartPulse; DragonSlayerCutscene's returns its own). The framework is
  installed in `--world` for FluffyCutscene, DragonSlayerCutscene, Romeo &
  Juliet's RJCutscenePlugin and JulietCutscenePlugin, Goblin Diplomacy's
  GDiplomacyCutscene (world/live/activities.rs, world/live/ds_cutscene.rs,
  world/live/rj_cutscene.rs, world/live/gd_cutscene.rs) and, through the
  Kotlin Cutscene utility, Plague City's UndergroundCutscene and The Lost
  Tribe's LostTribeCutscene: changes to it also run the `fluffy-cutscene`,
  `dragon-slayer-cutscene`, `romeo-juliet-cutscenes` and `goblin-diplomacy`
  suites and oracles, the live_world `wolfwhistleplay`, `dragon_slayer`,
  `romeo_juliet` and `goblin_diplomacy` scenarios, docs/plague-city.md's
  checks (the `plague_city` scenario) and docs/lost-tribe.md's (the
  `lost_tribe` scenario).

## Overview

`world/activities` ports the activity and cutscene framework of
`core.game.activity`: ActivityManager, ActivityPlugin, CutscenePlugin and the
Kotlin Cutscene utility. Content activities and cutscenes (Pest Control, the
quests' cutscenes, ...) are not ported; they are [`plugin::Content`] and
[`cutscene::Script`] implementations the framework calls.

- `manager.rs` is ActivityManager: the world's map of plugins by name
  (`Host::activities`; only `get` and `put` reach it, so its iteration order
  is never observed), `register` (the content's `register()`, the map entry,
  then `configure()` for a plugin that is not instanced) and `start`: an
  unknown name logs `Unhandled activity - <name>!` in development mode (null
  settings fail with Null, as the original's `getSettings().isDevMode()`);
  an instanced activity is replaced by the content's `newInstance(player)`
  and configured (the variable is reassigned first, so a failing configure
  reports the new instance and a null instance reports "null"); every
  failure is printed, reported to the player in development mode as
  `Error starting activity <name>!` and answers false.
- `plugin.rs` is ActivityPlugin and CutscenePlugin. A plugin is a native
  `zones::Zone` (MapZone(name, true, RANDOM_EVENTS), then each restriction,
  the flags and the SAFE zone type) whose behaviour is `Activity`; its own
  fields live in a `Core` (instanced, multicombat, safe, region, base,
  `safeRespawn` read from ServerConstants.HOME_LOCATION at construction, the
  player) with the cutscene plugin's (fade, npcs, the StartPulse and EndPulse
  objects made at construction with `checks = [null]`, since `player` is
  still null then, and their counters). `enter`/`leave` are the
  original's (a player's spawn location from the content, the safe flags,
  the "activity" attribute holding the plugin; on leave the spawn back home,
  an instance's spawn location on logout, the flags cleared, the attribute
  removed). `register_borders` is the ZoneBorders override (the multiway
  zone first when multicombat), `set_region_base` toggles multicombat on the
  plugin's instance and takes the south-west corner of its borders,
  `set_region_base_regions` keeps the original's comparison of region units
  with tile coordinates and adds one RegionZone of the plugin (and of the
  multiway zone) to every region's list directly. CutscenePlugin's `start`
  stores the original location twice ("real-end" removed first) and either
  submits the fade-in StartPulse or does at once what it would (minimap
  state, tabs, teleport to the start location, unlock, walking reset, the
  1,000,000-tick movement lock, close, `open()`), then locks; `leave` with a
  started player puts a logging-out player back and ends, or fades out
  (`unpause`), then unlocks, opens the default tabs, resets and unlocks
  movement; `end` clears every NPC of the instance plane by plane, shows the
  minimap, restores the tabs, unlocks and resets. The pulses keep
  `switch (counter++)`: 1 dims, 3 sends the map state and removes the tabs,
  4 teleports (the EndPulse reads "cutscene:original-loc" then "real-end"
  and casts the value it picks once), 5 finishes (the EndPulse ends, stops
  itself, fades, sends minimap 0 and closes only while the session is
  active).
- `cutscene.rs` is Cutscene.kt: `exitLocation` copied at construction, then
  the PlayerCamera; `start` (the player's own region twice through
  RegionManager.forId, `setup`, minimap 2, the stored stage run before the
  stage attribute is reset, the attributes, the 15 tabs removed, the safe
  flags, lock, the SelfDeath hook, the "cutscene" logout listener, the
  AntiMacro pause); `loadRegion` (NPCs cleared, a new instance, base);
  teleport/move/camera helpers on the lateinit `base` (an uninitialised read
  fails as kotlin's UninitializedPropertyAccessException); the dialogue
  updates whose continue action is the default `incrementStage` or a content
  lambda; `timedUpdate`; `addNPC` (`new NPC(id)`, respawn/aggressive/walks
  off, placed, initialised, facing one step in the direction);
  `addedNPCs` with Java HashMap iteration (`NpcMap`: bucket order, chains in
  insertion order, the table kept by `clear()`); `incrementStage`,
  `updateStage` and the ended guard; `clearNPCs`; the ending pulses: the
  fading `end` runs nine times and its `when` falls through to `return true`
  right after the teleport on the ninth, so the fade from black is never
  reached; `endWithoutFade` teleports then finishes on its second run; their
  `stop()` override clears everything and runs the end actions, logging a
  failure with the anonymous class's empty simple name
  ("There's some bad nasty code in  end actions!") and printing it. The
  death hook ends the player's cutscene (with the fade) or unhooks itself;
  the logout listener moves the player to the exit location and ends the
  player's current cutscene. That end pulse runs on after the player left
  the world, as the JVM's runs on a Player object whose session is closed:
  the live binding keeps the player's username for its log lines and
  `clearNPCs`, and makes the tab restore, the AntiMacro unpause and the
  minimap packet no-ops for a player no longer in the world (they send
  nothing and nothing saves them); the dialogue explorer's
  `edmond-dialogue` stage 6 target, which logs out mid-cutscene, checks it.
  The JVM collects a Cutscene and its PlayerCamera once nothing holds
  them; live, the camera (`ActivityWorld::cameras`, by player) and the
  kept username are dropped when that end pulse stops for a player who
  has left, and a logout with no cutscene running drops the camera of an
  earlier one, and the logout listener removes the player's "cutscene"
  attribute (which holds the Cutscene) once it has ended it, while the
  player's actor is still reachable, so a held node lease never keeps a
  departed player's actor. An NPC's `username` (the log lines of `teleport`
  and `move` on a cutscene NPC, as LostTribeCutscene's) is
  `Node.getUsername()`: StringUtils.formatDisplayName of the NPC
  definition's name.
- Pulses are native `pulses::Pulse` handles. `Pulses` maps each activity
  pulse object to its body (`Body`: StartPulse, EndPulse, the timed update,
  the ending pulses); a host's `pulses::Context::pulse` and `stop` call
  `activities::run_pulse` and `stop_pulse` by identity. `Pulses::sweep`
  drops what Java would collect (a pulse nobody holds; a plugin core held by
  nothing but its own pulse entries while none of those pulses is held
  elsewhere); the replay sweeps after every operation, but no corpus case
  observes collection.

Every outside call is a required `Host` service with no default: attributes
(values are `AttributeValue`, the plugin and cutscene objects as
`PluginRef`/`CutsceneRef`), properties, locks, the walking queue, the
interface manager, the minimap packet, the session, logout listeners, the
dialogue interpreter's actions, the ContentAPI dialogue functions,
PlayerCamera, AntiMacro, NPC construction, logging, stack traces,
`DynamicRegion.create` and RegionManager.getObject. The host is a
`zones::Host` and a `dynamic_region::Host` whose zone host is itself, so the
plugin's RegionZones share region lists with the multiway zone; multiway
toggles, borders, base locations, region NPC lists and NPC clearing are
`dynamic_region`'s. No lock is held across a host or content call; diagnostic
ids never select behaviour.

## Verification

`cargo xtask activities-oracle --check` (Python and JDK 11) compiles the
unchanged ActivityManager, ActivityPlugin, CutscenePlugin and Cutscene.kt
with MapZone, Zone, ZoneRestriction, ZoneType, RegionZone, FacialExpression,
CameraShakeType, EventHook/Event, the core.plugin interfaces and the whole
dynamic-regions set (DynamicRegion, Region, RegionChunk, RegionManager, the
parsers, Scenery, SceneryBuilder, SceneryDefinition, the MinimapState writer)
over the real cache regions of `fixtures/dynamic-regions/cache.json` (its
hash is checked against that fixture's provenance; no new export). Original
text inserted: the dynamic-regions markers, Location.transform(Direction),
ContentAPI getAttribute/setAttribute/removeAttribute/openInterface/
closeInterface, Player.getCutscene and getCutsceneStage. The players, NPCs,
interfaces, dialogue functions, camera, AntiMacro, session, multiway zone
object and GameWorld are recording adapters (`oracle/activities/adapters.py`);
the content (TestActivity, TestCutscenePlugin, TestCutscene) is scripted
oracle content calling only inherited original members. Every case runs in a
class loader of its own.

The corpus (`oracle/activities/cases.py`) has 513 cases (68 designed, 445
single injected failures: in a marked operation each recorded call fails once
in turn) and 1,830 operations: plain, safe, multicombat and instanced
activities over Lumbridge (12850), the Fight Caves (9551), Pest Control
(10536) and the Clan Wars pair (13114/13115); unknown names with and
without development mode and without settings; failing content
configuration; re-registration; NPCs entering and leaving; no home
location; cutscene plugins with and without the fade, every tick of the
fade-in and fade-out, failures at every tick, inactive sessions, missing and
mistyped "real-end", leaving with and without logout and before starting,
NPCs in the instance, custom map states, tabs and start locations, their own
end pulses and inactive players, a start pulse submitted twice; Kotlin
cutscenes through every stage (NPCs, teleports, moves, every camera call,
every dialogue form, timed updates, getNPC/getNPCs/getObject over real
objects, exits, the fading and non-fading ends and endWithoutFade, end
actions that run and fail), logout and death, the hook without a cutscene,
mistyped cutscene and stage attributes, a stored stage, use before start,
two region loads, 29 NPC ids, logging off, custom continue actions and stage
updates after the end. After every operation the replay compares the result
or error, every recorded call with its arguments in order, the written
packet bytes, each plugin's and cutscene's fields, the registry, every
instance and every region holding zones (zones by name, object and borders),
the reserved areas, the pulse queue (class, owner, delay, ticks, running)
and the player's location, attributes, properties, logout listeners, hooks
and dialogue actions.

`cargo test -p rs09-server --test all suite::activities::` replays it against the port
with the real native scene, Region.load and `dynamic_region` over the same
cache. Fourteen deliberate breaks of the port were run against the replay
(the instanced logout spawn, the unlock/reset order, the "real-end"
preference, the region-base comparison, the logout end, the ninth-run
teleport, the NPC map order, the stored stage, every NPC of an id cleared,
the NPCs cleared on stop, the printed stack trace, the safe respawn, the
NPC map's growth threshold, the death hook's unhook); all fourteen fail it
(between 1 and 266 cases each).

## Not ported or not joined

- The framework is installed in `rs09-server --world` for five content
  activities (the two Romeo & Juliet cutscenes, `RJCutscenePlugin` and
  `JulietCutscenePlugin`, registered by the class scan and bound in
  world/live/rj_cutscene.rs, which also runs their dialogues' pulses:
  docs/romeo-juliet.md; Goblin Diplomacy's `GDiplomacyCutscene`, registered
  when the scan reaches GoblinDiplomacy and bound in world/live/gd_cutscene.rs
  with the changing room's pulse: docs/goblin-diplomacy.md) and these two: `FluffyCutscene` (Wolf Whistle, docs/wolf-whistle.md), registered
  by the training room's `newInstance` (`Live::register_fluffy`), and
  `DragonSlayerCutscene` (the voyage to Crandor, docs/dragon-slayer.md),
  registered by DragonSlayer's `definePlugins` (`Live::register_dragon_slayer_cutscene`,
  world/live/ds_cutscene.rs, which also runs its pulses and DSNedDialogue). The live
  host (`world/live/activities.rs`) implements `activities::Host`:
  `create_instance` is `dynamic_region::create` on the live scene (the
  template's NPCs read before the build and copied with
  `NPC.create(id, location, direction)` right after it), the minimap, tabs,
  overlay and close go through `world/interfaces`, attributes through the
  canonical player's store; framework pulses go to the driver's pulser
  (`region_activity::Host::submit_pulse` now submits them) and run through
  `activities::run_pulse`/`stop_pulse` with `Pulses::sweep` after each run.
  `ActivityManager.start` is reached through `Live::activity_start` (the
  falconry binding's entry, which hands "fluffy cutscene" on).
- The Kotlin `Cutscene` utility's services are bound live for Plague
  City's `UndergroundCutscene` (docs/plague-city.md) and The Lost Tribe's
  `LostTribeCutscene` (docs/lost-tribe.md, world/live/lost_tribe.rs, which
  also opens the Dorgeshuun door through the doors library): `LOG_CUTSCENE` from
  the server configuration, RegionManager.getObject on the live scene and
  the scenery's name, the cutscene NPCs' location field and their
  `Cutscene.move` (the smart path), the SelfDeath hook
  (`LiveHook::CutsceneDeath`), the "cutscene" logout listener (run before
  the other logout listeners), `DialogueInterpreter.addAction`
  (`CutsceneAction`), the ContentAPI dialogue functions over the player's
  interpreter (the live ContentAPI binding has no dialogue members),
  AntiMacro's pause and unpause, PlayerCamera (camera frames, one camera
  per player) and `addNPC` (a transient NPC, no respawn, initialised).
- Refused by name in the live world (no content reaches them):
  `DynamicRegion.create(ZoneBorders)` and an NPC's `setSpawnLocation`; an
  NPC's safe-zone and safe-respawn writes are skipped by name (only a
  player's death reads them). No other content activity is registered:
  every other `ActivityManager.start` name is refused as before.
- PlayerCamera and the ContentAPI dialogue functions belong to the
  ContentAPI port (core/api); here they are services. CameraViewPacket
  itself is native (world/command_packets.rs).
- MapZone.equals compares classes: every native activity plugin has the
  behaviour type `Activity`, so two plugins of different content classes and
  equal names compare equal natively but not in Java (reached only by
  Region.remove(RegionZone); no corpus case does).
- The activity zone's `uid` field is not compared: ActivityManager never runs
  ZoneBuilder.configure, which is what sets it.
- The log origin class (`this::class.java`) is a host argument the adapters
  do not record; the level and message are compared.
- `NpcMap` refuses a ninth colliding NPC id in a table of 64 or more buckets
  (Java would make a tree bin) with a Binding error.
- `Pulses::sweep`'s collection is native accounting; the corpus never
  observes when Java's garbage collector frees an object.
