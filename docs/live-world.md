# The live world (`rs09-server --world`, `world/live`)

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For the live world (world/live: `rs09-server --world`, its boot, the
  production login/driver/repository/social hosts, walking, the player
  update with prepared masks, the player tabs and their buttons, NPCs,
  entity regions, zone monitors and music zones, region activation, the map
  chunk renderer, ground items and pickup, the item/NPC/player/examine,
  use-with, slot switch and scenery packets with DropListener and
  EquipHandler, EquipmentContainer and the appearance body, the region zones
  of ZoneBuilder.startup with SkullManager, the engine timers, the global
  handlers, combat (combat_pulse/combat_swing, ImpactHandler, NPC update
  masks, aggression, NPC death and drops, prayer, a player's death,
  projectiles, ammunition use, poison from swings, special attacks), the
  lobby (sendLobbyScreen, LastLoginInfo, the welcome screen's play button),
  runtime NPCs, graves, the NPC class overrides, the dragons,
  LoginValidationPlugin, the worker loop and the saver), run
  `cargo test -p rs09-server --test live_world` (needs assets/cache and
  runs/startup-loaders-oracle/template; it prints SKIPPED without them, and a
  skip establishes nothing) plus world_login, tick_driver, tick, world_update,
  repository, pulses, social, world_trace, canonical_player, startup,
  world_session, player_tabs, npc_walk, npc_behaviour, npc_render, zones,
  entity_regions, chunk_sync, map_chunk_render, player_walk, action_locks,
  scene, packet_handlers, ground_manager, ground_spawn, ground_spawn_loader,
  ground_options, ground_target, ground_runtime, pickup, wilderness,
  player_managers, equipment, inventory, interaction_listeners, timers,
  content_timers, global_handlers, scenery_action, wield_requirements,
  combat_pulse, combat_swing, prayer, npc_behaviour, npc_death, drop_tables,
  update_masks, prepared_masks, special_attacks, player_death, projectile,
  dragonfire, npc_masks, npc_classes, equipment_registers and familiars. Keep the
  libraries unchanged: a host answers through them (prepared_masks gained
  the player hit encoders and queue_impact; npc_death gained task_stop_with,
  DeathTask.stop with the caller's NPC finalizeDeath; the player_walk
  assembly gained follow_motion, MovementPulse(mover, destination,
  pathfinder) for a familiar's follow pulse, and walking_update, a walking
  queue update outside the entity's tick for an unrendered familiar's call).
  `zones::Host` is `Live` itself (a monitor per entity); NPCs keep the
  start-up's slots, store and generators; regions are never unloaded (named).
  Combat (world/live/combat): the live world is combat_swing::Host,
  combat_pulse::Host, npc_behaviour::Host, npc_death::Host/drop::Host and,
  per call, prayer::Host; one combat pulse and impact handler per entity in
  Inner.combat; the combat pulse is a Class::Combat pulse object current in
  the entity's canonical manager (STANDARD) and submitted to GameWorld.Pulser,
  dispatched by identity like every combat and death pulse; a walk's clear
  stops it right after the walking call. NPC masks are update_masks::Masks
  with the world/npc_masks encoders (npc-masks-oracle), prepared after the NPC's tick when it
  reached Entity.tick; selectTarget runs right after the NPC's tick kernel. The engine timers run on
  the canonical profile's timer manager (its lists aliased, never copied)
  through `timers::content::Natives` with world/live/timers.rs as the host
  (`Saving` while a save is written or parsed); processTimers runs right
  after the walking call of Entity.tick. The global handlers are registered
  by `register_scanned` into the live registries and replace the world's own
  tab button bodies; their scenery OptionHandlers run right after the
  walking call that reached them and getDestination over the scene
  (world/live/destination.rs). The live client of the test sends PING (93)
  during long waits (the 20-second ping timeout).
  Every call into a system without a port is a named answer in
  world/live/not_ported.rs (skipped, or the original's empty answer when that
  is what it does with no content) or a refusal; list each in
  docs/live-world.md and never answer one with a fabricated success. Keep the
  login-tick comparison with the world-trace new-character tick (removed
  segments pinned by marker and count, entries before reinitVarps in order,
  counter-carrying packets by opcode and length, reinitVarps as a subset); a
  segment that becomes native must be taken off the list. Saves are built on
  the worker thread and written by the saver thread; nothing blocks the tick
  on file I/O. Ground items join the start-up's manager, spawns and option
  table; DropListener's soft script runs at the player's next tick; the
  appearance block is appearance_writer over the live receivers, run at the
  mask write (live/appearance.rs; no transformNPC; isUsingSummoning from the
  pouch flag and the player's familiar manager); reconnect (operation 18) is LoginParser.reconnect with
  Player.initReconnect and, as in the original, no Entity.init. A player's death is player_death over the live world (the dying
  player's containers answer through its context); a
  projectile is a foreign chunk flag written as ProjectileUpdateFlag at the
  chunk update and dropped by resetAll (ported without a corpus of its own);
  the special handlers are HandlerSlots with their Special, their settings
  calls recorded and made after the combat call, their pulses dispatched by
  identity. NPCs made after start-up go through the start-up's npc_init
  context with the live repository, region move and renderable list
  (runtime_npcs.rs; the two NPC lists keep the same slots). A grave is that
  NPC, kept by node (graves.rs; Grave.tick replaces its NPC.tick,
  GraveController.tick is a tick listener; the server-store copy is not
  kept). NPC subclasses dispatch through npc_classes::classes where the
  original's virtual calls are (subclasses.rs; quest and diary reads from
  the persisted state, quest content refused); dragon and MonkNPC handler
  instances are handler slots whose subclass answers Host::overrides
  (dragons.rs). LoginValidationPlugin runs as the login plugin. Spells and
  teleports (world/live/magic.rs): the registered combat spells with their
  fireEffect (spells::effects; an NPC's prayer drain is a named skip, and
  no player reaches the ancient book: the login resets it without Desert
  Treasure) through MagicSpell.castSpell and the combat pulse, the
  spell-on-entity packets (items/component_use.rs), a TeleportManager per
  entity whose pulses run on the world runner with their stop override
  through driver::Host::pulse_stop, and SpellListeners.run with every
  ModernListeners listener (world/live/modern_spells.rs over
  spells::modern) from the magic tab and the spell packets (the charge
  orbs' movement pulse on the live walk and their skill dialogue), and the
  non-combat MagicSpell plugins (world/live/magic_plugins.rs over
  spells::plugins: enchanting, bolt enchanting with interface 432, Charge
  with its SpellCharge timer, Telekinetic grab, Bounty locate); the
  live_world magic, autocast, effects, teleport, modernteleports, ancientteleports, teleother, spelltablets, alchemy,
  superheat, bonesto, chargeorb, enchant, bolts, charge, telegrab and
  bountylocate scenarios cover them. A listener movement pulse runs on the
  walk: keep `player_walk::Services::movement_update` answering only an
  approach whose option is in `walk.spell_motions`, the range before the
  line of sight, and the step (`Deferred::SpellMotion`) run with the whole
  world. Content, NPC spells, the Mage
  Training Arena's `MTAZone.canRequest` (the plugin, the four rooms,
  their pulses, the dialogues and the rewards shop are live: live_world `mtaarena`,
  `mtashop`, `mtatheatre`, `mtahat` and `mtaalchemy`, docs/mta.md), Bounty Hunter,
  NPC Contact's Bert and Larry, ForceMovement,
  quick chat and region unloading remain open (the Grand Exchange is
  installed: world/live/ge.rs, docs/grand-exchange.md); commands
  are world/live/commands.rs (`::setlevel` there is ported without a
  corpus; the refusals and what any player can do under dev = true are in
  docs/live-world.md).
  Termination (world/live/system.rs, system_manager::Host over the live
  world): Ctrl+C/SIGTERM/the Windows console events, ::shutdown's
  exitProcess and the updater's last pulse all reach SystemShutdownHook ->
  flag(TERMINATED) -> SystemTermination.terminate on the worker thread;
  players leave through world::disconnection (logout listeners,
  finishClear, the save); run() waits at most 30 s (a second signal exits
  at once) and then for the saver, which writes each save through a .tmp
  rename; Running::stop answers a Summary and run() fails when it shows a
  problem (a failed or skipped save, a panic, a player left). No LOGOUT
  reaches the client, as in the original (the reactor is terminated before
  the players are cleared, so IoSession.write's key.isValid() check
  disconnects instead): keep it. A termination that does not complete
  is followed by an emergency save of everyone not yet saved; stale .tmp
  saves are removed at boot. After touching any of this run the live_world
  test `live_world_termination_saves_every_player`, `cargo test -p
  rs09-server --features test-hooks --test live_world
  live_world_termination_survives_a_panic_in_the_hook` (the feature is
  test-only fault injection, never enabled for rs09-server), the
  `world::live::server::tests` unit tests and the command_sets suite with
  command-sets-oracle (docs/live-world.md, "Termination").
  The eighth round (world/live/round.rs holds its state): one dialogue
  interpreter per player made when first asked for, the live world itself
  as dialogue::Host/dialogue_dsl::Host/BankHost (talk.rs), Continue through
  interface_packets::continue_option, the NPC talk and banker listeners
  dispatched by identity (a start-up banker becomes a BankerNPC when first
  interacted with), a content listener's walk as
  player_walk::World::listener_motion whose arrival is found by the
  approach's option handle and run right after the walking call, input
  prompts (the runscript attribute holds the transfer object or a mark for
  a callback the world keeps), the bank over the interface context
  (bank.rs: BankUi, also from InterfaceManager.close and runOpen), shops
  over the interface context too (shopping.rs; Shops.tick is a tick
  listener), requests and trade over the whole world (trading.rs: its
  trade::ui::Ui is the interface context of the Close packet and of a
  walk's close; a TradeCloseEvent reached through the plain context is
  refused), the player option handlers in an arena the legacy runtime
  resolves for a player target and the follow pulse as a canonical
  movement (follow.rs), and eating and drinking (eating.rs: skills taken
  out of the profile for the call, put back around calls into systems that
  read them). Also run dialogue, dialogue_dsl, input_prompt, bank,
  bank_interface, interfaces, shops, trade, consumables,
  consumables_timers, legacy_interaction and movement. Bank booths,
  chests and deposit boxes run (world/live/banks.rs: defineInteraction
  scripts on the canonical processor, the deposit box with generateItems
  through world/grand_exchange's Host; for these also run scripts,
  script_objects, script_runtime, interaction_listeners, global_handlers,
  region_queries, projectile and grand_exchange, and reproduce
  interaction-listeners-, scripts-, script-runtime-, global-handlers-,
  bank-, bank-interface-, projectile- and grand-exchange-oracle); the bank
  PIN, AssistSession and the global handlers' openDialogue remain refused
  (the global handlers' dialogue senders and ClimbDialogue run through the
  interpreter: world/live/global_ui.rs, live_world's climb scenario).
- In live_world, store a regular player's account (rights 0) with
  `regular_player`, never by hand: it gives the name its own loopback
  source address (127.0.0.2 on). Login's daily account limit per address
  (`checkAccountLimit`, kept as the original has it) counts every regular
  name an address logged in with that day, logged out or not, and the
  world data allows 127.0.0.1 five; one world serves a whole full run, so
  regular players all from 127.0.0.1 are refused (code 9) once a sixth
  logs in. Do not raise the limit or the exception for the tests.

## Overview

`crates/server/src/world/live/` installs the verified libraries in a running
server: the native start-up, the login, the tick driver, the repository and
disconnection queue, social, the canonical players with their own libraries,
the player tab systems (weapon tab, level-up icons, emotes, music, quest tab),
walking on the canonical actor state, the player update with prepared masks,
the start-up's NPCs (tick, random walking, the NPC update), entity regions
and zone monitors with music zones, region activation, the map chunk renderer
with chunk synchronisation, the interface buttons of the player tabs, ground
items (the start-up's spawns, `GroundItemManager`, the ground item packet,
pickup), the region zones of `ZoneBuilder.startup` with the players'
`SkullManager`, the routed item, NPC, player, examine and track-finished
packets (`world/packet_handlers`) with `DropListener` and `EquipHandler` in
the native `InteractionListeners`, `EquipmentContainer.add/remove` and the
appearance block with worn equipment, the engine timers (`timers::content`:
`addAutoTimers` at login, `processTimers` every tick, the timers of the save
file, the entity event hooks and the timer queries of the walking queue,
the zones and the SkullManager), the global handlers
(`world::global_handlers`, registered by `register_scanned`: the tab
interfaces, the game-frame interfaces, the ladder, look-at and search option
handlers, the worn items' Operate running `InteractionListeners.run` and then
SkillcapeOperatePlugin's operate handler (SilverSicklePlugin's, FaladorShieldPlugin's and
WLBelowPlugin's are refused by name); MysticStaffEnchantInterface (332) is registered but nothing opens
it: ThormacDialogue and `::iface` are not ported, docs/global-handlers.md), the scenery option packet (`world::scenery_action` through
`world::scenery_runtime`), use-with (`processUseWith`) and the slot switch
(`processSlotSwitch`), the first content use-with listeners (water sources,
sand pits, the hay sack and the hat stand of `world::global_items2`, the
stray dogs and the Falador sheepdog of `world::item_on_npc`, cooking on
ranges and fires of `world::cooking`, six small listeners of
`world::item_on_object` with the woodcutting pulse an axe on a tree starts), and combat (`world::combat_pulse` and
`world::combat_swing` for every entity, `ImpactHandler` with hit marks in the
player and NPC update masks, the NPC update masks themselves, NPC aggression
through `world::npc_behaviour`, NPC death and drops through `world::npc_death`
and `world::drop_tables`, prayer through `world::prayer` with its tab, and the
engine timers' poison and disease hits; `combat.rs` and `combat/`), a
player's death (`world::player_death`: `Player.commenceDeath`/`finalizeDeath`,
kept items, the death screen; `combat/player_death.rs`), projectiles
(`Projectile.send` as the chunk's `ProjectileUpdateFlag`, so ranged swings
complete; `combat/projectiles.rs`), `useAmmo`'s `equipment.replace`, poison
applied by a swing (the Poison timer of `timers::content` on a player or an
NPC), NPC timers (`timers.rs`: each NPC's own timer manager, processed at the
end of its `Entity.tick`, with `SkillRestore` healing and restoring NPCs), the
weapon special attacks (`world::special_attacks`: the 34 handlers registered
at boot, `Player.getSwingHandler`, the overriding members, the combat tab's
special bar and instant specials; `combat/specials.rs`), the lobby
(`LoginConfiguration.sendLobbyScreen` with `LastLoginInfo`, the welcome
screen's play button and `configureGameWorld`), a dialogue interpreter per
player (`world::dialogue` with the DSLs of `world::dialogue_dsl`, the
Continue packet, the banker conversation), the NPC talk and banker
listeners with the content listeners' walk to an NPC, input prompts
(`world::input_prompt`), the bank at a banker (`inventory::bank` with
`world::bank_interface`), shops (`world::shops`), requests and trading
(`world::trade`), the Attack and Follow player options, eating and drinking
(`world::consumables`), NPCs made at runtime
(`new NPC`, `NPC.init`, `NPC.transform`, `NPC.clear`; `runtime_npcs.rs`),
graves (`world::player_death`'s `Grave`/`GraveController` over a grave NPC
made at runtime, `GraveController.tick` as a tick listener, `Grave.tick`
with the owner's hint icon through `HintIconManager`, `hasGraveAt`;
`graves.rs`, `content.rs`), the NPC class overrides (`world::npc_classes`:
`init`, `tick`, `finalizeDeath`, `onAttack`, `onImpact`, `getSwingHandler`
with MonkNPC's `CombatAction`, their quest and diary reads from the
persisted state; `subclasses.rs`), the dragons (`world::dragonfire`: each
chromatic and metal dragon's MultiSwingHandler with the class's
DragonfireSwingHandler, the protection checks; `dragons.rs`) and the login
plugin `LoginValidationPlugin` (the global handlers'). A client
logs in, enters the world, walks, sees NPCs, players and ground items, uses
its weapon, emote and music tabs, takes, drops, moves, uses and wields items,
examines, uses an NPC's option, climbs a ladder, enters the wilderness,
regains hitpoints over time, toggles a prayer, attacks an NPC and kills it
(hit marks, the death, the drop on the ground), is attacked by an aggressive
NPC, dies and respawns, dies as a regular player and leaves a grave with its
lost items, kills a rat that is a `RatNPC` (its Witch's Potion rat tail),
is breathed on by a green dragon, shoots an arrow (projectile, ammunition),
uses a weapon's special attack, passes the lobby of a returning character,
talks to a banker and continues the conversation, opens the bank, deposits
and withdraws, buys from and sells to a shop (also by amount), trades with
another player, follows another player, eats food and drinks a potion,
casts Wind Strike on an NPC, teleports to Varrock from the magic tab,
logs out, and its character is saved and loaded again.

This is a playable engine slice, **not a complete server**: content (login
listeners, quests, the tutorial past its start and Skippy's skip
(docs/tutorial-island.md), content item, NPC and scenery handlers other
than the global handlers, content dialogues other than the banker's, the
bank PIN, assist sessions), NPC
timers, the spells and teleports listed below as refused, ForceMovement
other than the Gnome Stronghold, Barbarian Outpost and Wilderness courses'
and the agility shortcuts', the stile's and the grapples' (docs/agility.md),
the command bodies listed below as refused, quick chat, abuse reports and
every handler listed below as refused are not installed,
and every such call is answered by name below.

```powershell
cargo build --release -p rs09-server
target\release\rs09-server --world --cache <cache> --saves <dir> [--data <world dir>] [--tcp IP:PORT] [--websocket IP:PORT] [--verbose]
```

`--data` is the original's world directory (`worldprops/default.conf` and
`data/configs`); the default is `runs/startup-loaders-oracle/template` (the
world-trace template, which `cargo xtask startup-loaders-oracle` extracts).
`--saves` receives `players/<name>.json`, `serverstore/` and `world/`. Other
modes of `rs09-server` are unchanged.

## What runs

| Part | Original | Live world |
| --- | --- | --- |
| boot | `GameWorld.prompt` | `boot::boot`: `startup::sequence::start` (`ContinuePastRefusals`) over `<saves>/world`, whose `default.conf` is the data directory's with `data_path`, `cache_path`, `store_path` and `save_path` made absolute (nothing else changes); start-up writes are refused outside the saves directory |
| transport | `GameReadEvent`, `LoginReadEvent`, the socket | `runtime::Service` with `server::Gate` as its `session::World`; `World::enter_from` passes the peer address (`IoSession.getAddress`) |
| admission | `Login.proceedWith` â€¦ `LoginParser.initialize` | `login::admission::read` on the worker thread at the start of a tick |
| login pulse | LoginParser's `Pulse(1)` | `login::pulse::run` from `Driver::pulser` (`driver::Host::pulse_body`) |
| login reply | `LoginWriteEvent` | `login::write_response` â†’ `login::Host::write_bytes`, which completes the transport's admission with the same rights and index (the transport writes the identical bytes) |
| worker | `MajorUpdateWorker` | `server::worker_loop`: admissions, the read event, `Driver::tick`, the hand-offs, the management pump and social flush, delivery, the ping timeout (20 s) and the inactive-player failsafe; sleep to 600 ms |
| read event | `IoReadEvent`/`GameReadEvent.read` | `Driver::read` on the bytes of the frames the transport framed (re-encoded with the same size table); end of stream is `Driver::close` |
| packet routes | `PacketProcessor.process` | the driver's table; `Walk` (`player_walk::World::process`, i.e. `world::walk_request`), `Social` (`Social::process`), `DisplayUpdate` (client info and `interfaces::switch_window_mode`), `IfAction` and `CloseIface` (`interface_packets::if_action`/`close_iface`, `buttons.rs`), `GroundItemAction` (`ground_items.rs`), `SceneryAction` (`scenery.rs`), `ItemAction`, `NpcAction`, `PlayerAction`, `UseWith`, `SlotSwitch`, `Examine` and `TrackFinished` (`items.rs`) and `Command` (`commands.rs`) bound; the rest below |
| pulses | `GameWorld.Pulser.updateAll` | the driver's runner (login pulses, the combat tab's one-tick pulses), then the canonical state's runner (movement pulses) at the start of the tick-listener phase |
| `Player.tick` | `Entity.tick`, music, prayer â€¦ | `player_walk::World::entity_before_masks` (script phases through `script_runtime::phase` with `scripts.rs`'s `ScriptHost`, which runs a script's body with the whole world; the walking queue) and `prepare_masks`, then `MusicPlayer.tick`; the queue's entity is projected into the render view and the slot |
| player tabs | `WeaponInterface`, `LevelUp`, `EmoteManager`/`Emotes`, `MusicPlayer`, `QuestRepository.syncronizeTab` | `world::player_tabs` with `tabs::Tabs` as their host (the world-login test's binding): the weapon tab is created with the tab array (`create_weapon`), opened by `WeaponInterface.open` and refreshed by `updateInterface` from the equipment listener; `LevelUp.sendFlashingIcons` from `Skills.refresh`; the emote and music tabs at login (the quest tab's `syncronizeTab` is `quests.rs`, docs/quests.md); the persisted emotes, songs and quest stages joined, not copied |
| tab buttons | `CombatTabInterface`, `EmoteTabInterface`, `MusicTabInterface`, `AutocastSelectPlugin` | the component plugin of interface 92 and every weapon interface (attack styles through `WeaponInterface.setAttackStyle`, `openAutocastSelect`, `selectAutoSpell`; retaliate and special bar in `Pulse(1, p)`), the autocast selection (797, 319, 310, 406: `selectAutoSpell(button, true, false)` and the weapon tab reopened; the Spellbook Swap refusal), the selection tab held as the "autocast_component" attribute object (`tabs::AutocastComponent`) that `CombatSwingHandler.isAttackable` closes, EquipHandler's staff swap and `openDefaultTabs`' restore of a saved autocast (live_world `autocast`), listeners of 464 (`Emotes.handle`) and 187 (play, loop, the admin unlock); their few content lines are written over the libraries (not differentially tested themselves) |
| NPCs | `NPC.init`, `NPC.tick`, `NPC.reset` | the start-up's NPCs in the live repository (same slots and indices) and in the scene's chunks; `npc_walk::tick` (the `world::npc` kernel on the canonical actor's queue, navigation with the behaviour's pathfinder and clipping supplier, water NPCs' `Pathfinder.findWater` over the scene's water clipping, the shared runner, `RandomFunction.RANDOM` of the start-up's generators); behaviour hooks through `npc_behaviour` with the start-up's NPC store; `NPC.onRegionInactivity` through `npc_behaviour::lifecycle` (`npc_life.rs`) |
| `Player.update` | scene graph, three renderers | the native rebuild writer (XTEA keys from the start-up), `player_render::render` with `RegionManager.getLocalPlayers(location, 15)` candidates, `npc_render::render` with `getLocalNPCs` candidates, `map_chunk_render::render` with `chunk_sync` (synchronise, update, `ClearRegionChunk`) |
| regions | `RegionManager.move`, `Region.flagActive`, `ZoneMonitor` | `entity_regions::move_entity` at login and for every walking move (players and NPCs), over the scene's regions and chunks; `region_activity::flag_active` (load, renderable NPCs) from the move and the map chunk renderer; a zone monitor per entity (`zones::Monitor` with `Live` as its host) with `checkMusicZones` over the start-up's region music and music zones; `Entity.clear`'s chunk and tolerance part; `ZoneMonitor.clear` at logout |
| `Player.reset` | `Entity.reset` â€¦ | masks reset, teleport flag, render information, hitpoints packet, `flagged-for-save`, op counts; `ChunkUpdateTracker.resetAll` clears the scene's chunk update flags |
| `Animator.reset` | `entity.animator.reset()` | `prepared_animation` animators over the canonical masks and clocks, definitions from cache archive 20 |
| collision | `RegionManager` | `world::scene` over cache archive 5, regions loaded around players as they arrive |
| saves | `PlayerParser.saveImmediately`, `SaveTask`, autosave | the save text is built by the canonical player (`Player::save_text`) on the worker thread after the tick; the `PlayerSave` thread writes `<saves>/players/<name>.json`; the autosave every 50 ticks; at termination the disconnection queue's saves (below) |
| account | `details.save()` | the account storage `Auth.configure` made from the configuration (in memory with `persist_accounts = false`) |
| ground items | `GroundItemManager`, `GroundSpawn`, `GroundSpawnLoader` | `ground_items.rs`: the start-up's manager list, spawn registry and `ItemDefinition.OPTION_HANDLERS` (the loader ran in the start-up), each item joined to the scene chunk of its location in manager order; `world::ground_manager` (create, destroy, get, increase, `pulse` from the driver's update sequence) over the scene's chunks and dirty tracker; respawns submitted to `GameWorld.Pulser` (the driver's runner) and dispatched by identity; `GroundSpawn` answers its own privacy and activity in the manager and in chunk synchronisation; a departed dropper's uid and name stay readable, and a private packet to a departed dropper is dropped (the original writes it to the closed session) |
| ground item packet, pickup | `processGroundItemAction`, `PickupPlugin`, `PickupHandler.take` | `world::ground_runtime` with the walk host as `legacy_runtime::Bindings` (`InteractPlugin.handle` over the canonical legacy scheduler: movement, then `interaction_arrival`), `world::pickup` at arrival over the canonical inventory, attributes, Ironman, pickup types, animator (535) and sound (2582) |
| item, NPC, player, examine, track-finished packets | `processItemAction`, `InteractPlugin.handleItemOption` and `InteractPlugin$1`, `processNpcAction`, `processPlayerAction`, the examine branches, `TrackFinished` | `items.rs`: `world::packet_handlers` over the live world; an inventory item's InteractPlugin is a table made the first time it is asked for (`setDefault` over its definition's actions and `OPTION_HANDLERS`), an NPC's over its definition's options, a player's the one login set up; the item pulse on `GameWorld.Pulser`; `InteractPlugin.handle`/`handleInvalidInteraction` through the legacy runtime (walk, arrival, "Nothing interesting happens." with no content handler); `InteractionListeners` is the native registry (`world::interaction_listeners`) with `DropListener` and `EquipHandler` registered at boot (generic ITEM options) |
| drop, equip | `DropListener`, `EquipHandler`, `EquipmentContainer` | the drop's soft queued script (due a tick later), `Item.getDropItem`, `GroundItemManager.create`, `droppedItem:ID`, the save task; `EquipHandler.handleEquip` with `EquipmentContainer.add` (`inventory::equipment::add_at` over the live equipment context: `ItemDefinition.hasRequirement` (`items::has_requirement`, JDK HashMap key order), the EquipmentListener and the InventoryListener of the canonical containers); the canonical equipment container is an `EquipmentContainer` bound to its player with its listener |
| block animation | `Properties.updateDefenceAnimation` from `EquipmentListener.refresh`/`update`; `CombatSwingHandler.visualizeImpact` | `inner.rs` (`EquipmentContext::defence_animation`): `Properties::update_defence_animation` (`fixtures/defence-animation`, [defence-animation.md](defence-animation.md)) over the canonical equipment into the profile's Properties, at login (refresh) and when a weapon or shield slot changes (update); the impact's `defence_animation` service reads that field for a player and the NPC row's defence animation for an NPC. A failure (null item definition, a `defence_anim` of another class) propagates as the listener's exception. The NPC branch is ported but no live caller reaches it (the original's only caller is KillerwattBehavior, content) |
| appearance | `Appearance.sync`, `Appearance.setAnimations`, `PlayerFlags530.Appearance` | `Inner::appearance_sync` registers the mask (`player.updateAppearance()`) at login and from the EquipmentListener; `live/appearance.rs` runs `player::appearance_writer` when the update phase writes the mask, over the live receivers (the canonical Appearance, equipment, render info and attributes, the profile's Properties and Skills, the SkullManager, the node's size, the configuration's `pvp` and `wild_pvp_enabled`); `prepareBodyData` runs inside the writer; `setAnimations` from the EquipmentListener sets the weapon's animations and render animation |
| engine timers | `TimerRegistry` (the class scan's timers), `addAutoTimers`, `TimerManager.processTimers`, `saveTimers`/`parseTimers`, `Entity.hook`/`unhook`/`dispatch`, `hasTimerActive` | `timers.rs`: the fourteen `timers::content` prototypes in the world's registry (registered at the first timer operation, in scan order); `addAutoTimers` at `Entity.init` (AntiMacro, SkillRestore); `processTimers` for every player at the end of `Entity.tick`, the timer manager of the canonical profile (its three lists aliased); `timers::content::Natives` over `timers::Host` (the live world: native Skills through the live skills and settings contexts, the shared generator, messages, audio, equipment, rights, uids, the zone monitor's random-event restriction, the SkullManager, the per-entity hook lists) and over `timers::Saving` while a save is written or parsed (uids, ticks, the generator, the log; the messages and skull calls of a timer the parse registers are made right after the parse); `hasTimerActive` answers the walking queue (`frozen`), the zones (`teleblock`), the dragons (`dragonfire:immunity`), combat (`miasmic`) and `isPoisonImmune`; the SkullManager's `removeTimer`, `spawnTimer` and `registerTimer` go through the registry. NPCs: `processTimers` at the end of an NPC's `Entity.tick` over its own manager (the start-up's), `SkillRestore` joined at its first timer operation, `GrandExchangeTimer`'s NPC branch, NPC skills from the NPC row, NPC names from the definition, `NPC.task` from `world::slayer_tasks`, `applyPoison`, the specials' timers, `onEntityDeath`, `fullRestore`'s removals and the NPC behaviours' `removeTimer`; `Entity.scripts.removeWeakScripts` from a timer is the canonical script processor's |
| global handlers | `ClassScanner` of the global handler classes, `InterfaceListeners`, `ComponentDefinition` plugins, OptionHandlers, `ClimbActionHandler` | `global.rs`: `registry::register_scanned` over the live InterfaceListeners, the interface definitions' plugins, the native InteractionListeners and the scenery option defaults at boot; the per-definition scenery handlers bound into the scenery definitions; buttons, open and close listeners and component plugins dispatched through `run_button`, `run_open` and `run_plugin` (`buttons.rs`), the open and close listeners also through `global_ui.rs` (`Live::global_interface_listener`, from the world's interface context); scenery OptionHandlers through `run_handler` and `handler_destination` (`destination.rs`, over the scene); the bodies' `Task`s submitted to `GameWorld.Pulser` and run with `run_task`; `GHost` is the handlers' `Host` (attributes, messages, interface text, the weapon, emote and music tabs, settings toggles, locks, the animator, the teleport location, scenery geometry, SpecialLadders); `global_ui.rs`: ContentAPI `openInterface`/`openSingleTab`/`closeTabInterface`/`closeInterface` and the handlers' `interfaceManager.open`/`close`/`closeSingleTab` over the native InterfaceManager with `trade::ui::Ui<TradeHost>` as the interface context, whose `runOpen`/`runClose` (`interface_listeners::Registry::run_open`/`run_close`) run the handlers' open and close listeners (equipment screen 667 and its inventory side 670, items kept on death 102; the item select's (12) too, opened by Bogrog's `openSwap` (`items/bogrog.rs`); the rules listener would run the same way but nothing installed opens its interface, and the deposit box listener is not reached: `open_deposit_box` is refused); `sendIfaceSettings`, `sendRunScript`, `sendInterfaceConfig`, `EquipmentContainer.update`, `InterfaceContainer.generateItems` with a key, `DeathTask.getContainers`, the zone type, `isSkulled`, `setVarbit` and `LevelUp.sendFlashingIcons`; the dialogue senders (`sendDialogue`, `sendNPCDialogue`, `sendItemDialogue`, `sendDoubleItemDialogue`, `interpreter.sendOptions`) through the player's DialogueInterpreter (ContentAPI `sendDialogue`, `sendNPCDialogue` and `sendItemDialogue` are one body each, `talk.rs` `content_send_dialogue`/`content_send_npc_dialogue`/`content_send_item_dialogue`, shared with the everyday item, item-on-NPC, item-on-object and shop hosts; the other hosts' `sendDialogue(String...)` calls give the interpreter their lines without `splitLines`, as their originals do), and `ClimbActionHandler.ClimbDialogue` as a native DialoguePlugin (`ClimbPlugin`) set as the player's dialogue |
| scenery options | `processSceneryAction`, scenery `InteractPlugin` | `scenery.rs`: `world::scenery_runtime` (the legacy walk and arrival, `world::scenery_action`) over the cache scene's objects, `scenery_options::Registry` (the scenery tables and handler arena with the global handlers' defaults), `Scenery.getChild` over the scene's definitions, the InteractionListeners lookup for scenery |
| use-with, slot switch | `processUseWith`, `processSlotSwitch` | `items/use_with.rs`, `items/slots.rs`: `world::packet_handlers::use_with` (zone monitor, `InteractionListeners.run_use`, PluginInteractionManager, `UseWithHandler.HANDLERS`, `runUnhandledAction`) and `slot_switch` over the canonical inventory |
| content use-with listeners | `WaterSourceListener`, `SandSourceListener`, `SackOnHay`, `HatStand`, `ChestKeyListener`, `FeedOnStrayDog`, `FeedFaladorSheepdog`, `CiderOnForester` (its `CiderOnForesterDialogue` is a native DialogueFile, `items/withnpc.rs`, over `inBorders`, `sendNPCDialogue`, the player's attributes and the Seers' Village diary); `InteractionListeners.run`'s use-with path; `PulseManager.run(pulse)` and ContentAPI `runTask` for their pulses | `items/everyday.rs`: the five `global_items2` classes (`registry::define`) and the two `item_on_npc` classes registered in the native InteractionListeners at boot, in the class scan's order; `run_use` walks to the scene object (`DestinationFlag.OBJECT`) or the NPC and the arrival runs the lambda (`registry::run_interaction`, `item_on_npc::run`) with `Everyday` as both libraries' `Host` (the canonical inventory, the animators, messages, the synth sound, the ground manager for what does not fit, the dialogue interpreter, the Falador diary, an NPC's force chat); the fill pulse and the sand task are STANDARD pulses of the player's canonical pulse manager on `GameWorld.Pulser`, dispatched by identity. ChestKeyListener's `replaceScenery` is `world::scenery::replace` (SceneryBuilder) over the cache scene, then `setActive(false)`: the scene's pulse runner is `GameWorld.Pulser` (the driver's), so the restore pulse runs there and its body is the scene's (`Live::pulse_body`); the object updates reach viewers through the chunk synchronisation |
| small item-on-object listeners | `SapCollectListener`, `PoisonFountainListener`, `HairdresserCheeseListener`, `FishEasterEgg`, `GWDEntranceRopeListener`, `CoalTruckListener`, `KaramjaBananaCrateListener`, `SwampHoleRopeListener` | `items/withobject.rs`: `world::item_on_object` (ported without a JVM corpus, docs/item-on-object.md), registered at boot by `install_content_use` when the class scan names the class, with `WithObject` as its `Host` over `Everyday`'s services (the canonical inventory with its listeners, the animator, messages) plus `Container.replace` on the inventory, the action locks (`lock`, `unlock`), the player's attributes (a `/save:` key is saved), the persisted Falador diary (`finishTask`), `setVarbit`, and for the coal truck `sendDialogue`, the inventory's free slots and amounts, and the persisted Seers' Village diary (`isComplete`, `updateTask`, `finishTask`; an Int `setAttribute` runs the diary's coal truck `onAttributeSet` branch only, not the other diaries' attribute hooks). The truck's two options are scenery `on` listeners: `scenery.rs` defers `InteractionListeners.run` to `Live::scenery_listener_run` (the walk and the arrival's lambda); its `ZoneMonitor.interact` for a scenery answers false (of `ZoneBuilder.startup`'s six zones only WildernessZone and DarkZone override `interact`, for a Revenant NPC and for an Item). The banana crate and the swamp rope read and write the canonical player's `savedData.globalData` (`luthasTask`, `karamjaBananas`, `lumbridgeRope`), and the rope's `sendItemDialogue` is the interpreter's `sendItemMessage`. The use-with lambdas run at the arrival of `run_use`; the sap bucket's "empty" is an `on` listener run from the item option path (`items.rs` `invoke_on`). The three pulses are STANDARD pulses of the player's canonical pulse manager on `GameWorld.Pulser`, dispatched by identity (`WithObjectWorld`) |
| woodcutting pulse | `AxeOnTree`, `WoodcuttingSkillPulse` | `items/woodcutting.rs`: AxeOnTree (registered with the listeners above) runs `gathering::woodcutting::Pulse` (verified by the gathering corpus) as a STANDARD pulse of the player's canonical pulse manager, dispatched by identity (`WoodcuttingWorld`); `Pulse.update`'s inactive-node check reads the tree's active flag, and `stop()` (the animation reset) also runs when the manager stops it. `Chop` is its `service::Context` over the live world, written without a corpus of its own: the tree's id and active flag, `Scenery.transform` and `SceneryBuilder.replace` (the stump for the respawn duration, restored by the scene's pulse), the player's location, animator, messages, attributes, Skills, the canonical inventory and equipment, the Seers' Village diary, the interpreter's plain dialogue, item names, the local players, the player count, the synth sound, `RandomFunction.RANDOM` and `ThreadLocalRandom`. Skipped or defaulted by name: bird nests, the adze's projectile. A farmed tree's fall is farming's (`forObject`, `getPatchFor`, the patch state, StumpGrowth) |
| cooking | `CookingRewrite` (the use-with listener, `cook`), `StandardCookingPulse`, `PieCookingPulse`, `PizzaCookingPulse`, `IntentionalBurnPulse`, `CookingDialogue`, `CookableItems` | `items/cooking.rs`: `world::cooking` with `Cook` as its `Host` (the canonical inventory and equipment, the native Skills for the level and the experience, `RandomFunction.RANDOM` for the burn roll and the spit, messages, the synth sound, the animator at HIGH priority, the ground manager for a spit or cake tin that does not fit, the `stats_manager:food_cooked` attribute); registered in the native InteractionListeners at boot with the other content use-with classes; a cooking pulse is a STANDARD pulse of the player's canonical pulse manager on `GameWorld.Pulser` (`start()` runs inside `PulseManager.run`; `reward`'s `setDelay` is copied to the pulse object), dispatched by identity; CookingDialogue is a DialogueFile of the player's native interpreter (the chatbox 307 with its item, text and child positions, the sinew options) and Cook-X is an input prompt (`world::input_prompt`) whose script is the dialogue's handler |
| cooking recipes | CakeListener, CoconutListener, DoughMakingListener (DoughMakeDialogue), NettleTeaListener, SaucyKebabListener, SkeweredFoodListener, TeaInteraction, WatermelonSliceListener, WineFermentListener (WineFermentingPulse), the `recipe` package (`standardMix`, MixHandler, MixScript), ChocolateBarCutter, MakeStewPlugin, DairyChurnOptionPlugin, DairyChurnDialogue, DairyChurnPulse | `items/cooking_recipes.rs`: `world::cooking_recipes` (cooking-recipes-oracle, docs/cooking-recipes.md) with `Chef` as its `Host`; the listener classes defined at their place in the class scan, the two `UseWithHandler`s 21 and 22, the churns' "churn" option as `SceneryPlugin::Churn`, DoughMakeDialogue a native DialogueFile, MixScript a WEAK queued script, WineFermentingPulse on the world pulser. Refused by name: `TutorialStage.load` (dough before the tutorial is complete). |
| brewing | BrewingListener, AppleMushListener, Vat, BrewGrowth, KeldaStoutGrowth (KeldaBypasses), CalquatDecant's tables | `items/brewing.rs`: `world::brewing` (brewing-oracle, docs/cooking-recipes.md "Brewing"); the listeners defined from the class scan, their scripts `Queued::Brewing`, BrewGrowth and KeldaStoutGrowth through `farming.rs`'s `Farmed` timers context (varbits 736 to 739 in the farming layouts); live_world `brewing`. CalquatDecant's `combineKegs`/`pourIntoGlass` for DecantListener (`items/decant.rs`): `replaceSlot` on the canonical inventory (its dupe-alert branch refused by name), `playAudio` the synth sound; live_world `skillitems` part `decant_part` (`decantkeg`). |
| cow milking | `CowMilkingPlugin`, its `BucketHandler`; `UseWithHandler.HANDLERS`, `UseWithHandler$3` | `items/milking.rs`: `world::creatures::cow_milking` (replayed against the equipment-registers oracle) with the live world as `equipment_registers::Host` and `creatures::Host`, joined for this class only (the canonical inventory, the animator, the synth sound, messages; every service of the other creature and equipment-register classes refuses by name). `newInstance` runs at boot when the class scan names the plugin: "option:milk" on the definitions of the dairy cows 8689 and 12111 and "steal-cowbell" on scenery's option handlers (a `scenery::SceneryPlugin` beside the global handlers', run after the legacy walk and arrival), and the BucketHandler for the two cows in the world's `use_with::Registry`, which `processUseWith` now reads: its MovementPulse is the two-argument one (no `getDestination` override), its arrival faces the cow (`Node.getFaceLocation`) and runs `handle`. The milking pulse is a `CreaturePulse` run by the player's pulse manager (STANDARD), updated every tick by the world's runner; its `stop()` override (the animation reset) also runs when the manager stops it (`Deferred::ContentStop`). Without a bucket or a pail, `open(3807, true, true)` opens the ported GillieGroatsDialogue through the player's interpreter (docs/gillie-groats-dialogue.md, live_world `nomilk`); 70099 ("steal-cowbell") opens the core's SimpleDialoguePlugin, registered live (docs/guild-doors.md) |
| smelting | `FurnaceOptionPlugin`, its `SmeltUseWithHandler`, `SmeltingInterface`, `SmeltingPulse`, `Bar` | `items/smelting.rs`: `world::smelting` (ported without a JVM corpus, docs/smelting.md) with `Smelt` as its `Host` (the canonical inventory and equipment, the native Skills, the persisted diaries, `RandomFunction.RANDOM`, the animator, the synth sound, attributes, the numeric input prompt). `newInstance` runs at boot when the class scan names the plugin: "smelt" and "smelt-ore" on scenery's option handlers and "option:use" on 3044 and 21303 (a `scenery::SceneryPlugin`, whose `getDestination` is null: no "Donator Zone" is registered), and the SmeltUseWithHandler for the thirteen furnaces in the world's `use_with::Registry` (the two-argument MovementPulse). SmeltingInterface is the component plugin of 311 when the scan names it (`buttons.rs`); Smelt-X is a script of the input prompt (`talk.rs`). A smelting pulse is a STANDARD pulse of the player's canonical pulse manager on `GameWorld.Pulser`, dispatched by identity, whose `stop()` also runs when the manager stops it |
| smithing | `SmithingPlugin` and its anonymous `OptionHandler`, `SmithingBuilder`, `SmithingInterface`, `SmithingPulse`, `Bars`, `BarType`, `SmithingType`; `InterfaceContainer.generateItems` | `items/smithing.rs`: `world::smithing` (ported without a JVM corpus, docs/smithing.md) with `Smith` as its `Host` (the canonical inventory, the native Skills, the interpreter's plain dialogue, the interface manager, the persisted diaries, the animator, the numeric input prompt; `generateItems` as the client script 150, the access mask and the item container with the key counter in `SmithingWorld`; the three game attributes kept per player). `newInstance` runs at boot when the class scan names the plugin: the handler for the nine anvils in the world's `use_with::Registry` (the two-argument MovementPulse) and the OptionHandler on 42027's "option:smith" (a `scenery::SceneryPlugin`). SmithingInterface is the component plugin of 300 when the scan names it (`buttons.rs`); Make-X is a script of the input prompt (`talk.rs`). A smithing pulse is a STANDARD pulse of the player's canonical pulse manager on `GameWorld.Pulser` (`reward`'s `setDelay` is copied to the pulse object), dispatched by identity, whose `stop()` also runs when the manager stops it |
| summoning creation | `ObeliskOptionPlugin`, `SummoningCreationPlugin` (669, 673) and its `ObeliskHandler`, `SummoningCreator.CreatePulse`, `CS2Mapping.forId(1186)` | `items/summoning.rs`: `world::summoning::creation` (summoning-oracle, docs/summoning.md) with `Summoner` as its `Host`; "infuse-pouch" and "renew-points" on scenery's option handlers (`SceneryPlugin::Obelisk`), the component plugin of 669 and 673, Infuse-X as a script of the input prompt, ObeliskHandler as `UseWithHandler` 28 on the seven obelisk ids (the two-argument MovementPulse); CreatePulse is a pulse of the player's canonical pulse manager on `GameWorld.Pulser` (`setDelay(4)` copied to the pulse object), dispatched by identity, whose `stop()` also runs when the manager stops it; the object at 2209, 5344 animated through an AnimateObjectUpdateFlag; `SummoningPointsRechargeEvent` dispatched (no hook listens); the CS2 mapping decoded from archive 17 at boot; `SummoningTrainingRoom` (`world::summoning::training_room`, the summoning corpus's room cases) on its seven per-id "option:" keys (`SceneryPlugin::TrainingRoom`, no destination override): the quest stage from the save's stage of Wolf Whistle (index 146), varp 1178, the trapdoor key, `ClimbActionHandler.climbLadder` and `climb` through the global handlers, the dialogues through the interpreter; `ActivityManager.start("fluffy cutscene")` and `CutscenePlugin.stop` run FluffyCutscene (`activities.rs`: the activity framework installed for it, `world::summoning::fluffy`, fluffy-cutscene-oracle, docs/wolf-whistle.md; live_world `wolfwhistleplay`) |
| Bogrog's pouch swap | `BogrogPlugin` ("swap", `openSwap`, `BogrogDialogue`), `BogrogPouchSwapper`, ContentAPI `sendItemSelect` with GenericItemSelect's callback | `items/bogrog.rs`: `world::summoning::bogrog` (bogrog-oracle, docs/summoning.md "Bogrog's pouch swap"); `newInstance` from the class scan (a content NPC handler on 4472, the dialogue a native DialoguePlugin); `Live::send_item_select` (`global.rs`) opens 12 as the single tab and stores the callback as a `LiveObject` attribute run by GenericItemSelect's `on(12)`; Swap X is `talk.rs` `Script::Bogrog`; live_world `bogrog` |
| combat | `CombatPulse`, the melee/range/magic `CombatSwingHandler`s, `ImpactHandler`, `Entity.attack`/`onImpact`/`isAttackable`/`checkImpact`/`sendImpact`, `AttackListener` | `combat.rs`, `combat/host.rs`, `combat/behaviour.rs`: the live world is `combat_swing::Host`, `combat_pulse::Host` and `npc_behaviour::Host`; one combat pulse and impact handler per entity that fought (`Inner.combat`); the combat pulse is a `Class::Combat` pulse object current in the entity's canonical pulse manager (STANDARD) and submitted to `GameWorld.Pulser`, whose body is `combat_pulse::pulse::update`; the pulse's private MovementPulse is `world::combat_chase` (attack-chase-oracle) as a movement of the canonical state, made at the entity's first `setVictim` ([attack-chase.md](attack-chase.md)); impact, second-arrow and delayed-hit pulses on the same runner, dispatched by identity; NPC option "attack" through the native `InteractionListeners` (`AttackListener`, flagInstant, ported from the pinned AttackListener.kt); auto-retaliation, the NPC's swing handler and attackability through `npc_behaviour::combat`; experience through the native Skills (`LevelUp.levelup` on a level gained, with the player's `Skills` as its levels, milestones and prayer points: `tabs::LevelUpTabs`; the jingle is the secondary MusicPacket and graphic 199 the SpotAnim mask) |
| hit marks, NPC masks | `UpdateMasks.prepare`'s impact poll, `NPCFlags530`, `PlayerFlags530.PrimaryHit/SecondaryHit`, NPC `Animator` | `combat/masks.rs`: an `update_masks::Masks` per NPC with the NPCFlags530 providers and encoders of `world::npc_masks` (hits, animation, face entity, spot animation, type swap, force chat, animation sequence, face location; npc-masks-oracle, docs/npc-masks.md; a context of another type is logged and writes nothing), prepared at the end of the NPC's `Entity.tick` and written by `NPCRenderer`; the NPC's animator over them; a player's impacts handed to its prepared masks before `prepare` (`prepared_masks::queue_impact`, the hit encoders added there) |
| aggression | `AggressiveHandler.selectTarget` from `NPC.handleTickActions` | `combat/behaviour.rs`: the NPC's live `Ai` (made from the start-up's: DEFAULT, or WILDERNESS for the NPCs `ZoneBuilder.startup` gave it, with the start-up's radius, chance, tolerance and pause), `Region.isTolerated` over the scene regions' tolerances |
| NPC death, drops | `DeathTask`, `NPC.finalizeDeath`, `NPCDropTables`, the seven shared drop tables | `combat/death.rs`: `npc_death` and `drop` with the live world as host and the ground manager (`ground_items::World`) for `createDrop`; the death task a STRONG pulse of the entity's pulse manager on `GameWorld.Pulser`; the drop tables of the start-up's `DropTableParser`; the shared tables loaded at boot from `<config>/shared_tables` |
| prayer | `Prayer`, `PrayerTabInterface`, `Player.tick`'s `prayer.tick()` | `combat/prayer.rs`: `world::prayer` per player (`PrayerState` in `Inner.combat`), the global handlers' prayer tab services, the drain each `Player.tick`, the combat reads (bonuses, protection, smite, redemption) |
| region zones | `ZoneBuilder.startup` (a StartupListener), `SkullManager` | `region_zones.rs`: `wilderness_zone::startup` at boot (after the NPCs join, as the start-up runs startup listeners after NPCSpawner) registers WildernessZone, MultiwayCombatZone, ModeratorZone, DarkZone, KaramjaZone and BankZone in the scene's regions, where the zone monitors find them (entities already in a region enter, aggressive wilderness NPCs get the WILDERNESS AggressiveHandler); `Live` is `zone_impls::Host`, `dark_zone::Host` and `wilderness_zone::Host`; each player's `SkullManager` (`world::player_managers::skull`) answers the skull services; overlays through the interface manager; MultiwayCombatZone's overlay (745) through the ported interface manager: `getWindowPaneId` is `Manager::pane_id` (the open window pane, 548 with none), Interface through `interfaces::send_interface`, CloseInterface (149: the packet count, then the window and component as shorts) and the config (745, 1) through the interface context; the zone host sets and then restores the interface context's current player for each call; the live_world `multiway` scenario logs in inside Al Kharid's palace resizable and fixed (WindowsPane 746 or 548 before the overlay, exact Interface and CloseInterface pointers and counts, the config with the next count), walks there with a use-with and out to Zeke (no JVM corpus of this binding) |
| a player's death | `Player.commenceDeath`/`finalizeDeath`, `DeathTask.getContainers`, `DeathInterface` | `combat/player_death.rs`: `world::player_death` with the live world as `KeptHost`/`Host`, reached from the death task's `player_commence_death`/`player_finalize_death`; the canonical inventory and equipment with their listeners (the container context of the dying player), the ground manager for bones and lost items, the zone monitor's `handleDeath`, type and grave restriction, the SkullManager, the prayer library (Retribution, reset), native Settings (special and run energy), the interface manager (default tabs, the death screen 153, `InterfaceConfig`), `timers.onEntityDeath` (`TimerManager.death`); the death screen's button through the global handlers (`DeathInterface`); a dangerous death that allows a grave reaches the graves below |
| runtime NPCs | `new NPC(id, location)`, `NPC.create`, `NPC.init`, `NPC.transform`, `NPC.clear` | `runtime_npcs.rs`: construction, `Entity.init` (`addAutoTimers`), `initConfig`, `configure`, `setDefaultBehavior`, the child NPCs and `onCreation` through the start-up's `npc_init::Context` (`startup::npcs::Init`) over the live actors and NPC store, the start-up's NPC definition table (archive 18 and the `NPCConfigParser` configurations) and timer registry; `Repository.npcs.add` (the live repository and the start-up's list, same slots), `RegionManager.move` (`entity_regions` with the zone update), `Region.isActive` and `addRenderableNPC` are the live world's. `transform` sets the id, definition, size, `initConfig`, `configure` and the TypeSwap mask (synced unless back to the original id) and the renderer's view; `clear` is `Entity.clear` (inactive, out of its chunk, pulses cleared), `removeRenderableNPC`, `Repository.npcs.remove` and `onRemoval` |
| graves | `Grave`, `GraveController` (`tick`, the four options, `hasGraveAt`), `GraveType`, ContentAPI `registerHintIcon`/`clearHintIcon`, `HintIconManager` | `graves.rs`, `content.rs`: `world::player_death::grave` over a grave NPC made by `new Grave()` (`AbstractNPC(GRAVESTONE_6571, (0,0,0), false)`), kept by its NPC's node; `GraveController.tick` in `GameWorld.tickListeners` (scan order: GraveController before Shops); `Grave.tick` replaces the grave NPC's `NPC.tick` (the hint icon, no `Entity.tick`); the hint icon through `world::player_managers::hint_icons` per player; the four options registered in the native InteractionListeners at boot and dispatched by identity; `hasGraveAt` for DropListener |
| familiars, pets | `FamiliarFeedPlugin`, `FamiliarItemOptionPlugin`, `FamiliarManager` (summon, pets, `pickup`, `dismiss`, `login`, `parse`, `isUsingSummoning`, `adjustBattleState`), `Familiar` (init, `handleTickActions`, `call`, `startFollowing`, `dismiss`), `BurdenBeast` (its container, `withdrawAll`, the dismissal drop), `Pet`/`Pets`, the seventy-seven familiar classes of `world::summoning::specials` (the combat `SpiritWolfNPC`, `ThornySnailNPC`, `ArcticBearNPC`, `SpiritJellyNPC`, `SpiritLarupiaNPC`, the six minotaurs; the skilling `AlbinoRatNPC`, `GraniteCrabNPC`, `GraniteLobsterNPC`, `IbisNPC`, `MagpieNPC`, `EvilTurnipNPC`, `SpiritKyattNPC`; the 32 of `specials/other.rs`, docs/summoning.md "Other familiar classes"; the four of `specials/support.rs`, "Four support classes"; the eight of `specials/combat.rs`, "Eight combat classes"; the three of `specials/drops.rs`, "Three dropping classes"; the four of `specials/items.rs`, "Four item classes"; the two of `specials/kotlin.rs`, "Two Kotlin classes"; the three of `specials/handlers.rs`, "Three classes with their own swing handler"; the three of `specials/scenery.rs`, "Three scenery classes", with `CompostMoundDialogue`) with their special moves, a forager's production and passives, the familiar combat rules, `SummoningPouch.get`, `SummonFamiliarPlugin`, `FamiliarNPCOptionPlugin`, `SummoningTabListener`, `BurdenInterfacePlugin` (665, 671), `BurdenBeast.openInterface`/`transfer`, `SummoningScroll.forPouch`, `RegionManager.getSpawnLocation` | `familiars.rs` (the binding has no corpus of its own; the library is `world::familiars`, replayed against the familiars oracle): one `FamiliarManager` per player in `Inner::familiars`, made when first asked for over the profile's persisted `PetStore`, with a map from each familiar NPC to its owner (filled at `NPC.init`, emptied at `NPC.clear`) answering `instanceof Familiar`; `FAMILIARS` filled at boot in the class scan's order with the seventy-seven familiar classes ported in `world::summoning::specials` (their `construct`, `getIds`, `specialMove`, `getText` and `isAllowed` overrides, `familiars/specials.rs`; the base `configureFamiliar` but for the giant ent's and bunyip's use-with handlers (installed, use-with handler 34), the forge regent's and pyre lord's firemake use-with handlers and the compost mound's CompostBucketPlugin (installed on both NPC ids, use-with handler 34; the mound's CompostMoundDialogue is registered too, `familiars/compost.rs`) and the desert wyrm's, unicorn stallion's, smoke devil's and void torcher's option handlers (installed as content NPC handlers, `familiar_option`); the classes' `handleFamiliarTick`, `adjustPlayerBattle`, `onAttack` and `tick()` overrides; the dreadfowl's and the titans' own swing handlers, `familiars/handlers.rs`); `SummoningPouch.get` is the generated `familiars/pouches.rs` (`python tools/port_summoning_pouches.py --check`); a familiar's NPC is `new NPC(id, null)` made at runtime (`runtime_npcs.rs`), never an `AbstractNPC`; its `NPC.tick` runs `Familiar.handleTickActions` in place of `NPC.handleTickActions` (the NPC kernel's own walk, return, aggression and chat fields made inert), then `Entity.tick`; `startFollowing`'s `MovementPulse(this, owner, DUMB)` is a canonical movement (`player_walk::World::follow_motion`) whose `pulse()` answers false and whose `face` runs on the NPC's masks (`Deferred::NpcFace`); `call` of an unrendered familiar (its region gone inactive after the owner teleported or walked off) runs the NPC's walking queue update right away (`player_walk::World::walking_update`: the teleport and the region move) and prepares its masks; "summon" is `ItemDefinition.setOptionHandler`'s handler, run by `InteractPlugin$1`; a pet's "drop" is DropListener's `summon(item, true)`; the five NPC options are `NPCDefinition.OPTION_HANDLERS` (`Walk::npc_option_handlers`), run by the legacy arrival (`Deferred::NpcHandler`); `on(662)` is a registered InterfaceListener; `FamiliarManager.parse` runs right after the save's load (the save host keeps the `familiarManager` object; a failure is reported as `PlayerParser.parse` printing it, but after the later parse steps ran; the kept object is taken before anything can fail, so a failed login leaves none behind); a saved familiar whose class is not installed is refused by name instead of failing every login of the account: it is not spawned, the rest of the manager is parsed, and every save writes the saved entry back unchanged while the player has no familiar (a familiar summoned here replaces it; the original would have spawned it and answered "You already have a follower."); the current familiar is written into the persisted state before each save, logout clears the familiar's NPC (`Player.clear`) and the manager goes with the slot. The beast of burden interface is joined: "store"/"withdraw" run `openInterface` (671 opened with `BurdenClose` as its close event, answered in `Inner::close_event` by `closeSingleTab`; 665 as the single tab; both grids through the keyed `generateItems` of `global_ui::generate_wire_items`), `BurdenInterfacePlugin` (`world::summoning::burden`, summoning-oracle) is the component plugin of 665 and 671 with its X prompt (`talk.rs` `Script::Burden`), and `isAllowed` reads the item definitions; `SummoningScroll.forPouch` is `world::summoning::data`, so the special move's checks run. The specials, `sendFamiliarHit`'s pulse and the familiar combat rules are joined (docs/summoning.md, "Combat familiar special moves"; live_world `familiarcombat`), and so are the skilling familiars' specials, a forager's production (`Container.hasSpaceFor`, `getRandom`, the ibis's `produceItem` through `familiars::Host::produced`), the `visualizeSpecialMove` overrides and FishingListener's forager services, answered by the gathering host (`player.direction`, `Pathfinder.find`/`path.walk` of the forager, `forager.handlePassiveAction`; docs/summoning.md, "Skilling familiars"; live_world `familiarskill`; the other classes: live_world `familiarclasses`, `familiarsupport`, `familiarvoid`, `familiardrops`, `familiaritems`, `familiarkotlin`, `familiaruse`, `familiaroptions`, `familiarhandlers` and `familiarscenery`; a forager producing and the Hunter boosts not applying: live_world `familiarboosts`), the incubator (`IncubatorHandler` from the class scan, `IncubatorTimer` through the `Farmed` timers context; docs/summoning.md, "The incubator"; live_world `incubator`). FamiliarFeedPlugin is `UseWithHandler` 29 on its 60 foods for its 173 pet NPCs (`familiars/pets.rs`, `world::summoning::pets`, summoning-oracle; the NPC's familiar through the owner map), FamiliarItemOptionPlugin's "drop" and "release" are put on the pets' item definitions at boot and dispatched by `handler_handle` (DropListener takes a pet's "drop" first; no pet item has "release"), and `SummonFamiliarPlugin` finishes the Falador diary task of an ibis summoned on Port Sarim's jetty. The familiar dialogues of docs/summoning-dialogues.md (`FamiliarDialoguePlugin`, `DismissDialoguePlugin` from the tab's "Dismiss", the lava titan's, kyatt's and graahk's dialogues with their option plugins, `BeaverDialogue`, `KittenInteractDialogue` from a pet's "interact-with" with its chase pulse, the macaw's `MacawDialogue` with `RemoteViewDialogue` and `RemoteViewer`) are registered native dialogues (`familiars/dialogues.rs`); an "interact" whose NPC id no class registers opens nothing, as the original's interpreter answers false. `SummonFamiliarPlugin` inside a cutscene (the `in-cutscene` attribute) summons with Wolf Whistle unfinished, as the original; the spirit wolf summoned there keeps the cutscene (`SpiritWolfNPC`'s cutscene branches, `activities.rs`). Refused by name: every other familiar class. `isPoisonImmune` is the class's (`BurdenBeast` and `ThornySnailNPC` answer true; `SpiritWolfNPC` keeps the definition's), the gathering bodies' familiar, `getBoost` and `hasFamiliar` are the manager's |
| NPC class overrides | the AbstractNPC subclasses' members (ShopNPC, CowNPC, DuckNPC, RatNPC, GuardNPC, MonkNPC, HighwayManNPC, IceGiantNPC) | `subclasses.rs`: `world::npc_classes::classes` with the live world as `npc_classes::Host`: `tick` from the driver's NPC tick, `finalizeDeath` from the death task's stop (`npc_death::task_stop_with`), `onAttack` and `onImpact` from combat, `getSwingHandler` (MonkNPC's static `CombatAction` is a handler slot whose `swing` override is `monk_swing`), `init` of an NPC made at runtime. `getQuest`/`isStarted` go through the quest framework (`quests.rs`, docs/quests.md); the Falador diary is the persisted diary through `world::player_managers::diary` (`isComplete`, `updateTask` with its messages and tab lines) |
| dragons | `ChromaticDragonNPC`, `MetalDragonNPC`, `BrutalDragonNPC`, `MithrilDragonNPC` (`getSwingHandler`, `getDragonfireProtection`, the mithril dragon's `sendImpact` in `combat/host.rs`), `SkeletalWyvernBehavior`, `WaterfiendBehavior` (`getSwingHandlerOverride`, registered by `slayer.rs` `behaviour_for`; live_world `slayerswitching`), `DragonfireSwingHandler`, `MultiSwingHandler`, `calculateDragonfireMaxHit` | `dragons.rs`: the live world is `dragonfire::Host`; each class's static `DRAGONFIRE` and each dragon's `combatAction` are handler slots made the first time they are asked for (no draws), whose subclass answers `combat_pulse::Host::overrides` with `dragonfire::overrides`; projectile copies are sent as `Projectile.send` and a switching attack's `Projectile.transform` from the source's centre (live_world `slayerdragons`); NPC protection tokens are the dragon classes' (every token) or 0 |
| login plugin | `LoginConfiguration.LOGIN_PLUGINS`: `LoginValidationPlugin` | the global handlers' registration at boot; `login_plugin` runs `registry::run_login` with `GHost` (`unlock`, `SystemConfig.validLogin` (true), `toggleDebug` in dev mode, the fight caves/falconry attributes, Dragon Slayer's saved "repaired", the saved loot-share delay and points, `hasCompletedAll` over the live quest registry) |
| projectiles | `Projectile` (create, ranged, magic, copy), `Projectile.send`, `ProjectileUpdateFlag` | `combat/projectiles.rs`: the projectile fields (source centre, victim, end location, heights, delay, speed, angle, distance) kept per foreign chunk flag (`chunk_sync::Flag::Foreign`) on the source location's chunk; written by `RegionChunk.update` as opcode 16 inside the chunk update (230) with the target index and end location read at write time; dropped by `ChunkUpdateTracker.resetAll`. Ranged swings (`AmmunitionCopy`, the dark bow's `create`, NPC `ranged`), Retribution (location-based) and the specials send through it |
| ammunition, poison | `RangeSwingHandler.useAmmo`, `applyPoison` from a swing | `equipment.replace(item, slot)` over the canonical equipment (`Container.replace` with its listeners); `applyPoison` is `timers::content::apply_poison` over the victim's timer manager (a player; an NPC victim refuses: NPC timers) |
| special attacks | the 34 special handler classes' `newInstance` (`CombatSwingHandler.register`), `Player.getSwingHandler`, the subclass members, `CombatTabInterface`'s special bar and `handleInstantSpec` | `combat/specials.rs`: one handler instance per `Special` in the swing handler table (`HandlerSlot.special`), `register_all` at boot over the melee and range singletons; `combat_pulse::Host::overrides` answers `special_attacks::overrides`, `swing_handler` answers `player_swing_handler`; `special_attacks::Host` over the live world (settings recorded and made after the call, spawned timers through the timer registry, the specials' pulses on `GameWorld.Pulser` dispatched by identity, their projectiles); the global handlers' `special_handler`, `special_instant`, `combat_victim` and `special_swing` |
| dialogue | `DialogueInterpreter` (one per player), `DialoguePlugin`/`DialogueFile`, DialogueLabeller/DialogueBuilder, the ContinueOption branch | `talk.rs`: `world::dialogue` and `world::dialogue_dsl` with the live world as `dialogue::Host`, `dialogue_dsl::Host` and `banker::BankHost` (interface packets through the player's packet counter, the chatbox through the native InterfaceManager, attributes, NPC id, `setDialoguePlayer`, the NPC's walking queue reset and pulse clear, definitions); an interpreter made the first time a player's is asked for; `interface_packets::continue_option` over it (`buttons.rs`); `DialogueInterpreter.close()` from IfAction, the walk request (right after the request returns) and the trade; `DialogueClosed` hooks run from the close event; `Component.setUnclosable`'s close event. The plugin registry holds SkillDialoguePlugin (`items/fletching.rs`), LeatherCraftDialogue (`items/crafting_leather.rs`) and the ported content plugins marked live (its `PORT`, `live: true`) (registered by `ported/mod.rs` in scan order among themselves, after the other installs; a failing `init()` is printed and skipped as in ClassScanner.definePlugin: Donie, docs/donie-dialogue.md; the Lumbridge combat tutors Harlan, Nemarti and Mikasi, docs/combat-tutors.md; the six Lumbridge skill tutors and the Lumbridge Guide, docs/lumbridge-tutors.md; SmithingApparenticeDialogue for the Lumbridge Smelting tutor 4904 and the Varrock Smithing apprentice 7959 (`world::content::varrock`, no outside call, nothing refused; docs/lumbridge-tutors.md; LumbridgeInstructorNPC, the tutors' AbstractNPC, is still not ported); the Grand Exchange clerks (6528-6531, GrandExchangeClerk, docs/grand-exchange-clerk.md) and the Grand Exchange Tutor (6521, docs/grand-exchange-tutor.md), whose clerks' four Grand Exchange calls after `end()` go to `Live::ge_open_stock_market`, `ge_open_collection_box`, `ge_open_history_log` and `ge_open_item_sets` (`bank.rs`), refused by name while the Grand Exchange is not installed (live_world `geclerk`, `getutor`); docs/content-porting.md) |
| farming growth | `CropGrowth` (`PersistTimer` "farming:crops": `run`, `onRegister`, `getInitialRunDelay`, `save`, `parse`), `Patch`, the farming varbits | `farming.rs` (docs/farming.md): `world::farming` over the player's varbits (cache layouts), the clock, `LocalTime` minute (UTC) and the shared random; `Farmed` answers the timer in the tick, at login and at save. `items/farming.rs`: UseWithPatchHandler (items on a patch), PatchRaker, CropHarvester ("harvest", "pick"), InspectionHandler ("inspect"), HealthChecker ("check-health"), FruitAndBerryPicker and FruitTreeChopper over `world::farming::actions`, their pulses STANDARD pulses of the player's pulse manager and their scripts WEAK scripts. Scenario `farming` (a saved patch through login, `::grow` and the logout save; then rake, plant, `::grow` and harvest on the Falador allotment; then `::diseasecrops`, inspect and plant cure). The compost bins (CompostBinOptionHandler, UseWithBinHandler, the `Compost` timer) and the tool leprechauns (`items/leprechaun.rs`: ToolLeprechaunInterface's listeners on 125 and 126, the amount prompts, LeprechaunNoter, ToolLeprechaunHandler's "exchange"; their three dialogues through the content kit) are bound too; the farmers' protection (`items/farmers.rs`: FarmerPayOptionHandler's "pay" options, FarmerPayOptionDialogue as a native DialogueFile) is bound too; DigUpPatchDialogue is a native DialoguePlugin (`items/dig.rs`); SackBasketOptionHandler is on the sacks' and baskets' item definitions (`items/sacks.rs`); SeedlingListener's use-with lambdas and the SeedlingGrowth and StumpGrowth timers (`items/seedlings.rs`, `farming.rs`) are bound too; the `farming` scenario ends with the shed, pay, dig, sack, seed and stump parts and `toolleprechaun` (tests/live_dialogues) walks the dialogue. FarmingPatchZone is bound too (`items/patch_zone.rs`: its MapZone over the three borders, its tick first among the tick listeners, Githan's spawn and SpiritDialogue as a native DialogueFile; scenario `patchzone`). The Vinesweeper teleport is the Vinesweeper binding's (docs/vinesweeper.md). GardenerDialoguePlugin (Talk-to on every farmer: docs/gardener-dialogue-plugin.md, `ported/gardener_dialogue_plugin.rs` over `items/farmers.rs` `gardener_patch`) is bound too; scenarios `gardener` and `gardenercrops` (tests/live_dialogues) |
| content's everyday services | ContentAPI's item, attribute, varp, animation, chat, interface, message, skill and openNpcShop functions; `Container.add/remove/contains/containsItem/freeSlots/hasSpaceFor/getAmount/get`, `Entity.sendChat/animate/graphics/visualize`, `Animator.forceAnimation`, `Player.get/set/removeAttribute`, `Skills.addExperience` | `ported/everyday.rs` (`content::Services`, docs/content-porting.md "Shared services"): the ContentAPI functions run the ported bodies of `world::content_api` over the live binding `ported/content_api.rs` (`LiveApi`, docs/content-api.md), every member it does not bind refused by name; the other calls go to the canonical containers through their listeners, the NPC's ForceChat mask, the player's or NPC's `Animator`, the canonical GameAttributes and skills. Refused by name: a player's `sendChat`. A test-only probe dialogue (world/content/probe.rs, `boot::Options::content_probe`, never set by `rs09-server`) checks them live in the `everyday` scenario |
| slayer | `SlayerManager` (its login listener, save section and `NPCKilled` hook), `SlayerFlags`, `SlayerUtils`, `Master`, `Tasks`; `SlayerMasterDialogue` | `slayer.rs` (`world::slayer`, docs/slayer.md) and `ported/slayer_master_dialogue.rs` (docs/slayer-master-dialogue.md): one manager per player made at login, saved and parsed in the save's `slayer` section, a kill of a task NPC rewarding Slayer experience, the task varp 2502 and completion; the six masters assign tasks and the gem. Refused by name: `AchievementDiary.finishTask` (Vannaka's and Duradel's assignments), the Varrock diary statics, Animal Magnetism's `setStage`. Combat (`slayer::combat`): `SlayerEquipmentFlags` (equip, unequip, death), the black mask/slayer helmet bonus and the task for the combat handlers, `NPC.task` (the Slayer level to wound a task monster), BansheeNPC, GargoyleNPC and its rock hammer, KuraskNPC, DesertLizardPlugin and its ice cooler, TurothBehavior and RockSlug with its salt, AberrantSpectreNPC, BasiliskNPC and CockatriceNPC with MirrorShieldHandler, BugSwarmNPC, CaveHorrorNPC, DustDevilNPC, BuglanternPlugin (use-with handler 37 and the lit lantern's "extinguish"; live_world `slayermonsters`), AbyssalDemonNPC (its swing's teleport: `getPathableRandomLocalCoordinate` shared with hunter's, graphic 409, `Entity.teleport(location, 1)`'s pulse as `combat::Submitted::Teleport`; live_world `abyssaldemon`). Rewards (`slayer::rewards`): SlayerRewardPlugin on 161, 163 and 164, the masters' "rewards" (SlayerMasterPlugin), SlayerHelmCraftPlugin and the helm's "disassemble" (its anonymous OptionHandler under "option:disassemble" in the helm's definition handlers, dispatched by `items.rs` `handler_handle`; live_world `slayerhelm`). The enchanted gem: EnchantedGemListener's dialogue file on the native interpreter (`items/everyday.rs`, `EverydayFile`) with the manager's answers; ActivateEnchantedGem registers "option:activate" on the gem's definition (`talk.rs` `install_activate_enchanted_gem`) and is dispatched by `handler_handle`, but EnchantedGemListener's "activate" answers first, as in the original. Not ported: the other slayer NPC classes |
| Lumbridge combat tutors | `HarlanDialogue` (705), `RangedTutorDialogue` (Nemarti, 1861), `MagicTutorDialogue` (Mikasi, 4707), `GameInstructorPlugin` (Claim) | `ported/` (`world::content::lumbridge`, docs/combat-tutors.md): the three plugins in the live `content::PORTS` (Talk-to through NPCTalkListener); GameInstructorPlugin in `content::LIVE_NPC_OPTION_HANDLERS`, its `newInstance` run at boot in scan order, storing one handler under "option:claim" in the definitions of 4707 and 1861 (`walk.npc_definition_handlers`, read by the NPC InteractPlugin before OPTION_HANDLERS); the legacy walk to the NPC (OptionHandler's null `getDestination` for an NPC option handler without an override) and its `handle` deferred to run with the whole world (`Deferred::ContentNpcHandler`, `ported/npc_options.rs`); the shared `tutors::Host` (`ported/tutors.rs`): the canonical inventory, bank and equipment through their listeners, the canonical skills, the saved `GlobalData.tutor_claim`, the wall clock, the ground item manager. `Skillcape.purchase` is world::skillcapes' (live/skillcapes.rs, docs/skillcapes.md). Not ported: `LumbridgeInstructorNPC` (the tutors keep the start-up's NPC behaviour). Checked live by the `harlan`, `nemarti` and `mikasi` scenarios |
| Ported listeners (the listener kit) | `BurthorpeBusySoldierListener` (Talk-to on 1061-1064, 1066-1068, 1073, 1074, 1076, 1077), `SawmillListener` (4250: Talk-to, Buy-plank, Trade, the counter destination), `FredChestListener` (37009/37010: Open, Shut, Search) | `ported/listeners.rs` (`world::content`, docs/content-porting.md "The listener kit"): the live `content::LISTENERS` registered at boot in `scan.contentInterfaces` order (defineListeners, then defineDestinationOverrides) into the world's InteractionListeners registry, each handler run at the listener's arrival (`invoke_on`/`invoke_use`) and each override at the walk (`listener_movement`) with the whole world; a class that fails to register is logged ("Error loading content") and the scan goes on. Refused by name: `DialogueInterpreter.open(4250)` from the sawmill's Talk-to (SawmillOperator, its dialogue plugin, is not ported; counted as "DialogueInterpreter.open of a key with no ported dialogue plugin, from a ported listener"), and a ground item node for a ported listener (`listener_node`: the kit has no ground item node). Not ported: SawmillPlankInterface (the plank interface's buttons). Checked live by the `busysoldiers`, `sawmill` and `fredchest` scenarios (tests/live_listeners) |
| shared content services | `content::Services`, `content::random_between`/`random_below`, the shared `lumbridge::tutors::Host` | `ported/mod.rs` and `ported/tutors.rs`: `GameWorld.settings?.name` and `ServerConstants.SERVER_NAME` (the configured server name), `RandomFunction.RANDOM.nextInt` (the world's shared generator; `IllegalArgumentException` for a bound below 1), the Woodsman's and the candle seller's skill level, mastered skills, inventory `contains` and `remove` (the canonical player); `NPC.openShop(player)` as `Live::npc_open_shop` (`shopping.rs`, **no corpus**: an NPC whose name contains "assistant" opens the shop of the keeper `getId() - 1` that `RegionManager.getNpc(location, id, 16)` finds among the local NPCs, otherwise the NPC's own shop from `Shops.getShopsByNpc()`, false without one, then the open dialogue's `end()`). Refused by name (the dead-end rule closes the dialogue): `AchievementDiary.isComplete`/`updateTask` from content. The live ports on them: Gee (2237) and the candle seller (1834), docs/gee-dialogue.md and docs/candle-seller-dialogue.md, checked live by the `gee` and `candleseller` scenarios (tests/live_dialogues). The Cook (278, `LumbridgeCookDialogue`, docs/cooks-assistant.md, `ported/lumbridge_cook_dialogue.rs`) is live too: its quest calls go through the quest framework (`inner.quest_call`) and its saved attributes through the dialogue host's `setAttribute`; it is walked by the `cooks_assistant` quest scenario (tests/live_quests). Pikkupstix (6971, docs/wolf-whistle.md, `content::taverley::pikkupstix_dialogue` with its `ground_create_player` in `ported/rune_mysteries.rs`) is live with WolfWhistle in `live::quests::PORTED`: quest calls through `inner.quest_call`, `Container.add(item, player)`'s drop through the ground item manager, the shop through `npc_open_shop`; walked by the `wolf_whistle` and `wolf_whistle_shop` quest scenarios. Rune Mysteries' Duke Horacio (741), Sedridor (300) and Aubury (553) (docs/rune-mysteries.md, `ported/rune_mysteries.rs`) are live too, registered when the scan reaches the classes that define them (DragonSlayer, WizardTowerPlugin: `content::DEFINED_BY`): quest calls through `inner.quest_call` (RuneMysteries is in `live::quests::PORTED`), a full inventory's item through the ground item manager's `create(item, location, player)`, `player.lock(ticks)` through the action locks, `Skillcape.isMaster` as its one line over the canonical skills; walked by the `rune_mysteries` quest scenario. Druidic Ritual's Kaqemeex (455) and Sanfew (454) (docs/druidic-ritual.md, `content::taverley`) are live with DruidicRitual in `live::quests::PORTED`: quest calls through `inner.quest_call`, Sanfew's hand-in through the shared `container_remove_fire`/`container_update`, the reward's experience through `add_experience`, the close event's lesson script queued through `quests::Host::queue_script` (`Inner::quest_scripts`, drained at the next tick's start, run as `scripts::Queued::Quest`: Kaqemeex created at the player, his dialogue opened at stage 1000, the script stopped); the Cauldron of Thunder (`CauldronOfThunderListener`, 2142) is a live listener port; Kaqemeex's `Skillcape.purchase` is world::skillcapes'; not ported: `TaverlyDungeonPlugin` (the suits-of-armour gate 2143/2144 in front of the cauldron, and `ArmourSuitNPC`); walked by the `druidic_ritual` quest scenario. The abyss's Dark mage (2262, docs/dark-mage-dialogue.md, `ported/dark_mage_dialogue.rs`: `pouchManager.repair()` over the persisted pouches) and the Mages of Zamorak (2257 to 2261, docs/zamorak-mage-dialogue.md: Enter the Abyss on varp 492, Rune Mysteries through `inner.quest_call`, all shared services) are live, registered when the scan reaches AbyssPlugin; the abyss itself is checked by the `abyss` scenario (docs/runecrafting.md). Wizard Korvak (8029, the Runecrafting Guild; docs/wizard-korvak-dialogue.md, `ported/wizard_korvak_dialogue.rs`: `pouchManager.repair(id)` over that persisted pouch, ContentAPI `hasAnItem` through the shared `api_has_an_item`, whose `Container.containItems` the ContentAPI binding answers; its POH search, `StorageContainer.contains`, stays refused) is a live listener port, walked by the `korvak` and `korvakowned` scenarios (tests/live_dialogues) |
| skillcapes | `Skillcape` (`purchase`, `trim`), `SkillcapePerks`, `SkillcapeEquipmentPlugin`, `SkillcapeOperatePlugin` | `skillcapes.rs` (`world::skillcapes`, docs/skillcapes.md, the JVM corpus fixtures/skillcapes): `Skillcape.purchase` for every skill master through the shared tutors host, `Skillcape.trim` at a level-up past the first 99 (the inventory, equipment, bank and the POH cape rack), `updateCapePerks` from the equipment container listener, the plugin's onEquip/onUnequip from the equipment interaction, `SkillcapeOperatePlugin` as the worn items' operate handler (super::global), and every `SkillcapePerks.isActive` a ported class asks as the perk's Boolean attribute. `skillcape_perks` is the world configuration's (off in the shipped world: no perk activates and Operate says "This item can not be operated."). Refused by name, reached only with perks on: the operate effects' ServerStore archives, the two cape dialogues and the firemaking cape's Temple of Ikov teleport. Checked by the live_world `skillcapes` scenario |
| NPC talk, bankers | `NPCTalkListener`, `BankerNPC` (listeners, destination override, `init`'s booth search, companion), `BankerDialogueLabellerFile` | `talk.rs`, `subclasses.rs`: the listeners of `npc_classes::listeners` registered in the native InteractionListeners at boot (BankerNPC, then NPCTalkListener, as scanned), dispatched by `run_interaction` with the NPC class host; `banker_conversation` is `dialogue_dsl::banker::talk_to`; `RandomEvents.randomIDs` and `HolidayRandomEvents.holidayRandomIDs` are the pinned lists; a start-up banker becomes a `BankerNPC` the first time it is interacted with (class, direction, `isWalks = false`, `facing_booth` from `findAdjacentBankBoothLocation` over the scene) |
| the walk to an NPC or player for a listener | `InteractionListeners.run`'s `MovementPulse(player, node, flag, destOverride)` and its arrival | `talk.rs`, `round.rs`: `player_walk::World::listener_motion` (the `Destination` constructor of `world::movement`) with an approach whose option handle identifies the arrival; the arrival (`interaction_listeners::arrival`: zone, face, the handler) runs with the whole world right after the walking call; a destination override is evaluated when the pulse is made |
| input prompts | `RunScript.processInput`, the InputPromptResponse branch, `sendInputDialogue`, `BankUtils.transferX` | `talk.rs`: `world::input_prompt` with `Prompt` as its context; the `runscript` attribute holds the transfer object or a mark for a callback the world keeps (a DSL's, a shop's or a trade's amount script) |
| bank | `BankContainer` (open, close, add, take, tabs, note/insert), the private BankListener, `BankInterface` (762/763/767), `BankCloseEvent` | `bank.rs`: `inventory::bank` on the canonical player's bank with `BankUi` (a `bank::Context` over the interface manager, variables, packets and the canonical inventory binding); `bank_interface::Program` registered in the live InterfaceListeners; its open listener from `InterfaceListeners.runOpen`, its buttons from IfAction, the captured `BankClose` from `InterfaceManager.close`; `openBankAccount` with `restrictForIronman` |
| bank booths, chests, deposit boxes | `BankBoothListener` (Use-quickly, Use, Collect), `BankChestListener`, `BankDepositBoxListener` (their `defineInteraction` metadata), `InteractionListeners.run`'s metadata branch, `ScriptProcessor.setInteractionScript` and the interaction phases, `BankDepositBoxInterface` (11), `InterfaceContainer.generateItems`, `BankContainer.refreshDepositBoxInterface`, `Repository.findNPC(location)` | `banks.rs`, `scripts.rs`, `interface_container.rs`: a scenery option reaches `InteractionListeners.run` through the scenery listener run (`scenery.rs`, `Live::scenery_listener_run`); for metadata the script is made in this world's domain and installed with `interact_in` on the canonical processor and the empty movement pulse runs; the script phases run with `scripts.rs`'s `ScriptHost`, whose execution of a booth, chest or deposit box handler runs the global handler's body inside the phase (`Live::bank_script`), its answer the executor's and its failure logged and reset by `executeScript`; the deposit box opens 11 (only 11: `GHost.open` of any other interface, such as Report Abuse's 553, is refused) with its onOpen title (run right after `interfaceManager.open` returns) and its close event, removes the tabs, renders the inventory through `world::grand_exchange::sets_interface::generate_items` (its Host over the live frames, every other GE service refused; `InterfaceContainer.index` is the `container_index` of one `Exchange` per world) and deposits through `BankContainer.addItem` and `BankUtils.transferX` with its refresh |
| shops | `Shops` (start-up, `tick`, the NPC listeners, the destination override, the 620/621 listeners), `Shop`, `ShopListener` | `shopping.rs`: `shops::World` built by `controller::startup` at boot from `shops.json`; `ShopHost` (`shops::Host` over the interface context's state, so the shop's open and close listeners run wherever the interface manager is used); `Shops.tick` after `GraveController.tick` in the tick listeners; Buy-X/Sell-X through the input prompts |
| requests, trade | `RequestManager`, `RequestType`, `TradeModule`, `TradeContainer`, `TradeCloseEvent`, `TradeInterfacePlugin` | `trading.rs`: `world::trade` with `TradeHost` over the whole world; the global handlers' RequestOption listeners ("trade with", "req assist") through the native InteractionListeners; TradeInterfacePlugin on 334/335/336 from IfAction; `trade::ui::Ui<TradeHost>` is the interface context of the Close packet and of a walk's interface close; the alert pulse on `GameWorld.Pulser`, dispatched by identity |
| player options | `Option._P_ATTACK`/`_P_FOLLOW.setHandler`, `AttackOptionPlugin`, `FollowOptionPlugin` | `follow.rs`: the handlers bound into the option constants (ids of a player handler arena the legacy runtime resolves for a player target); the legacy walk and arrival, the handler run with the whole world right after; FollowOptionPlugin's `MovementPulse(player, target, FOLLOW_ENTITY)` is a movement of the canonical state whose body (`follow_pulse`: face the target, never finish) runs right after the walking call that reached it |
| spells | `SpellBook.register` of the combat spells, `MagicSpell.castSpell`, `CombatSpell.cast`/`visualize`/`visualizeImpact`/`getMaximumImpact`/`getTargets`/`addExperience`, `meetsRequirements`, `SpellUtils.hasRunes`, `processComponentUseWith`, the magic swing's spell services | `magic.rs`, `items/component_use.rs`: the 53 combat spells of `world::spells::table` in a registry the world owns (`MagicWorld`); `SpellHost` is `world::spells::Host` over the canonical player (skills, inventory, equipment, attributes, the spell book, the persisted autocast spell), the NPC rows, the animators, the live projectiles (`Projectile.transform(...).send()`) and the combat pulse; the combat hosts' spell services answer through `spells::combat`; the spell-on-NPC/player/item/ground item packet (239 and the others of `ComponentUseWith`) runs `world::packet_handlers::component` with the item handlers' context; `WeaponInterface.selectAutoSpell`/`updateInterface` and the weapon tab's `SpellBook.getSpell` lookup answer from the same table. Every one of the 53 is cast, the binds, curses, god spells, Teleblock and the ancient spells through `spells::effects` (ported without a JVM corpus, see below); no player reaches the ancient book yet, so its spells are exercised in process only |
| teleports | `TeleportManager`, `TeleportPulse` (`pulse`, `stop`), `Entity.isTeleporting` | `magic.rs`: one `teleport::Manager` per entity; its pulses submitted to `GameWorld.Pulser` and dispatched by identity, their `stop()` override run through the driver's `pulse_stop` hook (`TeleportPulse.stop`: unlock, the `tele-pulse` attribute, the end animation); the destination written to the walking queue's teleport location; the zone monitor's teleport check and `isTeleBlocked` |
| spell listeners | `SpellListeners.run`, `SpellListener` (`requires`, `removeRunes`, `addXP`, `setDelay`), `ModernListeners` (teleports, alchemy, superheat, bones to bananas/peaches, charge orbs), `HomeTeleportHelper` | `modern_spells.rs`: `ModernHost` is `world::spells::modern::Host` (verified by modern-spells-oracle) over the canonical player (attributes, skills, inventory and equipment with their listeners, the walking queue, the pulse manager, timers, locks, the zone monitor, the saved bones-to-peaches unlock), the teleporters above, the quest framework's `hasRequirement`, the diaries (`finishTask`, the completed level), the script processor (the home teleport's and the orb charge's lambdas as `Queued::ModernSpell`; `removeWeakScripts`; `setCurrentScriptState`), the smelting pulse (superheat), the update masks (`sendGraphic`, `sendAnimation`), `visualize`, the synth and area sounds and `ItemAlchemizationEvent`/`SpellCastEvent`/`TeleportEvent`/`ResourceProducedEvent`. The magic tab (192) reaches `run` through the global handlers' `tabs::magic` with no node; `processComponentUseWith` passes the slot's item or the node. The movement pulse of a listener with a scenery, player or NPC node (the charge orbs, the lunar node spells) is an option approach on the live walk (`walk.spell_motions`; `player_walk::Services::movement_update` stops it in range and sight, `Deferred::SpellMotion` runs `movement_arrive`/`movement_pulse`); `sendSkillDialogue` is a `dialogue_dsl::skill` handler (`OrbHandler`); `object_at` answers the scenery at the tile. The house teleport's `HouseManager` calls (`location.exitLocation`, `preEnter`, `getEnterLocation`, `postEnter`) are `world::construction::visit` through super::house's `Visitor`, the save view written back after `postEnter`. Refused by name: a movement pulse to a node other than scenery, a player or an NPC and the LunarListeners bodies whose services are not bound (looked up first, as their id-specific keys are). MTAListeners' playground alchemy is the listener `MtaAlchemy` (`world::mta::listeners`) over the arena's statics (super::items::mta's `MtaWorld`, the prices shuffled at install). Checked live by `chargeorb` and `mtaalchemy` |
| lunar book | `LunarListeners` (teleports and home; Bake Pie, Humidify, Superglass Make, String Jewellery, Plank Make, Hunter Kit; Cure Other, Cure Me, Cure Group, Energy Transfer, Stat Spy, Dream, Monster Examine, Cure Plant, Fertile Soil, NPC Contact, Spellbook Swap), `SpellbookSwapDialogue` (`spellbook_swap.rs`) with the `SpellbookSwap` timer's live services (`timers.rs`: the logout listener run by `Player.clear`, the weapon tab's autocast reset, the book tab and varbit 357), `NPCContactInterface` (interface 429: onOpen's hidden heads, onClose, the heads; `npc_contact.rs`), `MagicAltarListener` (the ancient and Lunar Isle altars), `HunterKitInteraction` (the kit's "open", ContentAPI `addItemOrDrop`), `sendTeleport`, `sendGroupTeleport`, the lunar `MagicSpell` plugins (Magic Imbue, Vengeance and Vengeance Other, Heal Other and Heal Group, Stat Boost and Stat Restore Pot Share) | `lunar_spells.rs`: `ModernHost` is also `world::spells::lunar::Host` (verified by the `lunar-` cases of modern-spells-oracle): the local players, another player's activity, interaction lock, accept aid, teleblock, ironman flag, attributes, interfaces and texts, messages and visuals, the magic level and the LUNAR teleport, facing, lifepoints, static levels, healing, the caster's manual hit, animation durations and the `Consumables` table with `Live::consumable_effect`, ContentAPI `freeSlots`/`removeItem`, the world generator's `randomDouble`, `delayEntity` and the running plugin pulse's delay, another player's poison and run/special energy, `openSingleTab`, ContentAPI `impact`, `sendGraphics`, `resetAnimator`, the SkillRestore timer and its heal amount, the movement pulse to another player or an NPC, an NPC's definition, swing handler `calculateHit` and poison immunity, `CompostBins`/`FarmingPatch` by the scenery's varbit and the player's `CropGrowth` patch (`Live::with_crops`); for the altars the prayer points, the weapon tab's `selectAutoSpell`, `SpellbookChangeEvent` (`LiveEvent::SpellbookChange`, reaching the timers' hooks), the profile's spell book and `SpellBookManager.update` (`open_tab_auto`, varbit 357), registered on the scenery options when the class scan names `MagicAltarListener`; for NPC Contact (`npc_contact.rs`, registered when `scan.contentInterfaces` names `NPCContactInterface`) the interface configs, Bert's saved attribute, Lost City's stage through the quest framework, the spell's lambda, the interface's close and the slayer masters' ported `SlayerMasterDialogue` opened with a transient `NPC(id, Location(0, 0))`, Bert's and Larry's heads refused by name before the lambda; every other lunar service is refused by name. The magic tab (430) reaches the same `run` and `cast_spell`; the login's `LUNAR_DIPLOMACY` gate keeps a save on the book. Checked live by `lunarteleports`, `lunarplugins`, `lunarinventory`, `lunarplayers`, `lunarnodes`, `lunaraltar`, `lunarcontact` and `lunarswap` |
| non-combat spells | `MagicSpell.castSpell` (non-combat), `EnchantSpell`, `EnchantCrossbowSpell` with `BoltEnchantingInterface`, `ChargeSpell` with `SpellCharge`, `TelekineticGrabSpell`, `BountyLocateSpell` | `magic_plugins.rs`: `ModernHost` is also `world::spells::plugins::Host` (verified by modern-spells-oracle); `magic::cast_spell` routes `plugins::registered` spells to `Live::cast_plugin` with a `PluginTarget`; component 432's plugin is `BoltPlugin`; the bolt pulse (player's pulse manager) and grab pulse (world pulser) are tracked in `MagicWorld.plugin_pulses` and dispatched by identity; `SpellCharge` is a content timer (`timers::register_all`, saved as `magic:spellcharge`); the grab's landing graphic is `updates::positioned_graphic`. Answered from the world: `SpellBlocks` (BallInteraction's item 2407), Ahab's beer, the Bounty Hunter extension (none). Bound to the arena (super::items::mta, docs/mta.md): the Enchantment Chamber's shapes and points and the theatre statue's `moveStatue`. Refused by name: `PlayerMonitor.log`, those three without the arena installed, Ahab's dialogue, the bounty services after the extension. Checked live by `enchant`, `bolts`, `charge`, `telegrab`, `bountylocate` |
| eating, drinking | `ConsumableListener`, `Consumable.consume` of every class, the effects, the potion's dose script | `eating.rs`: `world::consumables` with `Eating` as its `Host` for one player (native Skills taken out of the profile for the call, Settings, the player's clocks, the canonical inventory, the animator, `consumables::join` over the engine timers, the combat pulse's `delayNextAttack`, `manualHit`); the dose message is a SOFT script kept by the world and run at the player's tick once due |
| lobby | `LoginConfiguration.sendLobbyScreen`, `LastLoginInfo`, `LoginInterface` (378), `configureGameWorld` | a returning character with `tutorial:complete`: the login library's lobby with `LastLoginInfo` (164: the IPv4 address, written at once); the welcome screen's play button (140) through the global handlers (`player.locks.lock("login", 2)`, `closeInterface`, `runTask(1, 0)`) and `configure_game_world` over the live world; `LoginInterface`'s `onClose(378)` (`locks.isLocked("login")`) answers the interface context's `runClose`, so the Close packet the visual client sends before the button leaves the screen open |
| commands | the `Command` branch of `PacketProcessor.process` (`Decoders530.COMMAND`, `PlayerMonitor.log`, `CommandSystem.parse`), `CommandMapping` from the class scan, `Command.attemptHandling`, the legacy `CommandSet`s, the Moderation, System, Teleport, PlayerAttribute, Misc, Spawn and Stats sets, `DevelopmentCommandSet`'s `setlevel` | `commands.rs`: `world::commands::handle_packet` over the registry `registration::register_all` builds at boot (the class scan's order; `EasterEvent`'s commands only when its `checkActive` is true at boot: April in UTC or `FORCE_EASTER_EVENTS`); `CommandHost` is `commands::Host` and `commands::sets::Host` over the live world. The rights rules are the library's: the account record's rights, `PLAYER_COMMANDS`, `I_AM_A_CHEATER` and `isDevMode` from the configuration (the shipped development configuration has `dev = true`, so every player may run every command, as in the original). Answered natively: messages, the account record and account storage, the location, attributes, `TeleportManager.send` (the live teleporters), `properties.teleportLocation`, `ZoneMonitor.parseCommand`, the canonical inventory, equipment and banks with their listeners, item definitions, the repository's name lookup and players, the saved-data fields the sets read. `setlevel` is content logic ported in the host (`commands.rs`, `CommandHost::setlevel`) from the pinned `DevelopmentCommandSet.kt` over the native Skills (`setStaticLevel`, `setLevel`, `updateCombatLevel`): ported without a corpus, so it is not differentially verified (only the live_world `commands` scenario runs it). `::ban`, `::ipban` and `::jail` are withheld: at boot their registry entries are re-registered in place with their own origin as a content body, so the rights check runs as in the original and the body is refused before any of it runs |
| entity events | `Entity.hook`, `unhook` and `dispatch` (`HashMap<Class, ArrayList<EventHook>>`), the dispatch sites of InteractionEvent (InteractionListeners.run, InteractPlugin), ItemEquipEvent/ItemUnequipEvent (EquipHandler), ButtonClickEvent (PacketProcessor), InterfaceOpenEvent/InterfaceCloseEvent (InterfaceManager), DialogueOpen/OptionSelection/CloseEvent (DialogueInterpreter), UseWithEvent, PickUpEvent, TickEvent (Entity.tick), XPGainEvent and DynamicSkillLevelChangeEvent (Skills), PrayerActivated/DeactivatedEvent (Prayer), SelfDeathEvent (DeathTask), NPCKillEvent (NPC.finalizeDeath), SpellCastEvent (MagicSpell, SpellListeners), TeleportEvent (ModernListeners), AttributeSet/RemoveEvent (the teleporter's tele-pulse), ResourceProducedEvent, BoneBuryEvent, LitFireEvent, LitLightSourceEvent (LightSourceLighter), PrayerPointsRechargeEvent, ItemShopPurchase/SellEvent | `events.rs`: one `world::entity_events::Hooks` per entity in `Inner::entity_hooks` (verified by entity-events-oracle), holding the hooks the engine registers here: DialogueLabeller.afterClose's close hook, the SkillRestore and SpellbookSwap timers' hooks and DarkZone's UsedWith hook (which runs `dark_zone::process_use_with`; its tinderbox task, `runTask`'s two-tick pulse, is skipped by name so the use-with it observes still runs). Every site above dispatches at the original's point over a copy of the entity's list. Content hooks (the diaries, slayer, hunter, jobs, quests, cutscenes, random events) are registered by content that is not ported (`GameWorld.loginListeners` is skipped by name), so a dispatch reaches only the engine's hooks. A site inside a library host that holds only `Inner` or its parts (interface open/close, experience, level changes, pick-up, ground interactions, the tick) refuses by name any hook needing the whole world; none of the engine's hooks is registered for those classes. A player's map goes at logout, an NPC's at `npc_clear`. The live_world `prayerhook` and `events` scenarios check dispatches live (the latter through a test probe, `boot::Options::event_probe`, that `rs09-server` never sets) |

## Termination (`system.rs`)

`world::system_manager` is installed: `SystemManager.flag` at boot (PRIVATE
under `dev = true`, otherwise ACTIVE, as `GameWorld.prompt(true)` ends),
`::update [ticks]` (`setCountdown`, `flag(UPDATING)`: SystemUpdatePacket 85
to every player, the updater submitted to `GameWorld.Pulser` and dispatched
by identity), `::cancelupdate`, and `::shutdown`, whose `exitProcess`
runs the JVM's shutdown hook. Ctrl+C on `rs09-server --world` runs the same
hook. All three reach one path, `SystemShutdownHook.run` ->
`flag(TERMINATED)` -> `SystemTermination.terminate`, on the worker thread:
Ctrl+C between ticks, `::shutdown` and the updater's last pulse inside the
tick. In order:

1. Networking off (`Server.running = false`); `AIRepository.clearAllBots`
   (a named default answer: there are no bots).
2. `Server.getReactor().terminate()`: every session's link to the
   transport is dropped and pending admissions are refused.
3. The worker is stopped: the loop ends after the current tick.
4. For every player of the repository: `details.save()` (the account
   storage) and `player.clear()` (into the disconnection queue).
5. Shutdown listeners (the class scan registers none), PlayerMonitor's
   flush (named skip), the world persists `ServerStore` then
   `GraveController` (named skips: no archive writes are ported, so the
   store is the start-up's), then `save(DATA_PATH)`.
6. `save` drains the disconnection queue: `update()` every 100 ms for up to
   5 s of wall time (it acts only when the tick counter, now stopped, is a
   multiple of 3), then `clear()`, which finishes every entry by force:
   `sendLogout`, `finishClear` (the logout listeners, `Entity.clear`,
   zones, renderables, the logout events), `Repository.removePlayer`, the
   clan leave and the save.

Save texts are built on the worker thread (an entry `update()` finished
through `TaskExecutor` is built right after the loop ends). The `PlayerSave`
thread writes them, and the process exits only after that thread has
drained (`Running::stop` joins it). The tick never waits on file I/O.

LOGOUT: in the original, `Reactor.terminate()` closes the one selector
every client session is registered on, and it does so before the players
are cleared. So the LOGOUT (86) that `sendLogout` writes finds
`!key.isValid()` and the session is disconnected instead. The client sees
the connection end, not a logout, and so it does here: the frames queued
after step 2 are never delivered. The source of this, at the pinned commit:

- `SystemTermination.terminate()` calls `Server.getReactor().terminate()`
  before its loop of `p.clear()`. `NioReactor.terminate()` closes the server
  channel and `channel.getSelector()`, the one selector every accepted
  session registers its key on (`IoEventHandler.accept`), then
  `service.shutdownNow()` on the reactor's own executor.
- The LOGOUT comes later: `save()` -> `DisconnectionQueue.clear()` ->
  `finish(entry, true)` -> `PacketDispatch.sendLogout()` ->
  `PacketRepository.send` -> `PacketWriteQueue.handle` (Logout is written
  at once) -> `Logout.send` -> `IoSession.write(Object)` (IoSession.java
  168, 177-189).
- That submits the writer to the session's `service`. This is
  `IoEventHandler`'s own thread pool (`new IoSession(key, service)` in
  `IoEventHandler.accept`), not the reactor executor that `shutdownNow()`
  stopped, so the submission succeeds.
- The writer (`IoWriteEvent.run` -> `GameWriteEvent.write`) calls
  `IoSession.queue(buffer)` (196), then `write()` (211), whose first
  statement is `if (!key.isValid()) { disconnect(); return; }`. The key
  was invalidated when its selector closed, so the session is disconnected
  and the LOGOUT bytes are never written. (Had the submission been
  rejected, `PacketRepository.send`'s catch would have logged it; the
  outcome would be the same.)

This is the original's observable behaviour, kept on purpose (AGENTS.md:
preserve it). Do not "fix" it by delivering LOGOUT without recording it as
a deviation.

Ending the process:

- `run()` waits in `server::await_termination`: the first signal sets the
  terminate flag the worker reads between ticks. Then it waits at most
  `TERMINATION_LIMIT` (30 s) for the worker. A second signal, or that
  limit, exits at once with code 2 and says that saves since the last
  autosave may be lost.
- Signals: Ctrl+C everywhere; SIGTERM on Unix; on Windows also Ctrl+Break
  and the console's close, logoff and shutdown events. For those three,
  Windows ends the process on its own after a few seconds, so a long
  termination may not finish there. A kill (SIGKILL, Task Manager's End
  task) is not covered.
- The worker thread notifies its end from a drop guard, so a panic cannot
  leave `run()` waiting. The ticks run under `catch_unwind`, and after a
  panic the shutdown hook still runs with what is left.
- The termination counts as complete only once it reaches its last log
  line ("Server successfully terminated!"). Every save handed to the saver
  after `MajorUpdateWorker.stop()` is recorded by name. If the termination
  did not complete (a panic before or inside it), an emergency save runs:
  every player still in the repository or the disconnection queue whose
  save was not recorded gets `details.save()` and the save text, each
  failure printed. Nobody is saved twice: once the worker has stopped,
  `saveImmediately` passes over a character already saved since then, so a
  save task or autosave still queued for one (built by the tasks that run
  after the loop) cannot write it again.
- Once the worker has ended, closing the transport (at most 10 s) and
  draining the saver (at most 30 s) are bounded too. A signal there, or
  the limit, exits with code 2 and prints the saves queued, written and
  failed and how many were not written.
- The saver writes each save to `<name>.json.tmp`, `sync_all`s it and
  renames it over the save, so a kill in the middle leaves the last good
  save. A failed write is printed as `SAVE FAILED` and counted. At start-up,
  `.tmp` files a forced exit left in the players' directory are removed and
  logged; the saves they were replacing are kept.
- `Running::stop` answers a `server::Summary`: saves queued, written and
  failed; saves `saveImmediately` skipped (a save never parsed, each named
  aloud); a worker panic; and what the termination found and left (players
  and queue entries, failures printed). `run()` prints it and exits with an
  error when `Summary::problems` is not empty.

The live_world test `live_world_termination_saves_every_player` runs the
three ways in, in three worlds:

1. A signal through `await_termination`, which answers `Terminated`. A
   second character attacks a man and leaves right after the man's
   retaliation hits it (only a victim's `combat-time` is set), so
   `allowRemoval` keeps it in the disconnection queue (`queued_at` 1) until
   the queue's forced clear saves it.
2. `::shutdown`, with a third character whose save path is a directory:
   its save fails and `Summary::problems` reports it.
3. `::update 4`: 85 with the countdown, then the end.

Each time the test checks:
- the connection ends without 86;
- the termination found every online player and left none in the
  repository or the queue;
- every queued save was written (except the blocked one);
- the save on disk has the location and coins changed just before;
- no `.tmp` file is left.

The robustness paths have tests of their own:
- `live_world_termination_survives_a_panic_in_the_hook` runs only with the
  `test-hooks` feature (never enabled for `rs09-server`, and not by CI,
  which has no cache anyway). Run it locally with
  `cargo test -p rs09-server --features test-hooks --test live_world live_world_termination_survives_a_panic_in_the_hook`.
  It uses
  `server::start_with_faults` to panic inside the termination before its
  second save. The emergency save then saves the other character, both
  save files hold the changes, each character is saved once, and the
  summary reports the problem.
- Unit tests in `server.rs` cover a stuck worker (the 30 s limit), a second
  signal, the report of unwritten saves, the stale `.tmp` cleanup and
  `Summary::problems`.

Measured before this change: Ctrl+C stopped the transport, then the
worker, whose exit ran an Autosave of every playing character. The save
did reach the disk (location and inventory as they were), and the client
saw the connection end. None of the termination ran: no `player.clear()`
or disconnection queue (logout listeners, `finishClear`, removal), no
persists, and `::shutdown`/`::update` were refused.

## Deviations from the original

- Public hosting hardening (none of these changes what an honest player
  sees in normal play):
  - `run_ticks` admits at most `ADMISSIONS_PER_TICK` (20) logins a tick;
    the rest wait for the next ticks. The original proceeds with each login
    as it arrives. Hundreds in one tick stalled that tick for seconds.
  - A Rust panic in a packet handler, a session's read or a world pulse
    body becomes the `Exception` those call sites already catch
    (`driver::caught`): the packet's error is logged, the read disconnects
    its session, the pulse stops. Before, it unwound out of the tick and
    ended the world for every player.
  - A save the saver thread has not written yet is what a login parses
    (`player::save::pending`), as the original's `saveImmediately` writes
    the file before it returns. A quick re-login otherwise read the session
    before's file.
  - ServerStore's `daily-accounts` archive is kept in memory
    (`inner::DailyAccounts`), so login's daily account limit per address
    (`daily_accounts_per_ip`, `account_limit_exceptions.conf`, bypassed by
    administrators and player moderators) is enforced. It empties at UTC
    midnight rather than the host's local midnight, and on a restart.
  - The transport (runtime.rs) keeps accepting after an `accept` error
    instead of ending the listener (and with it every connection), and
    holds at most `max_connections_per_ip` (32) open connections per
    address; loopback addresses are not counted. After
    `max_failed_logins_per_ip` (10) wrong-password logins from one address
    in `failed_login_window` (5 minutes), that address's logins are
    answered `LoginLimitExceeded` without a password check until the
    window ends (loopback not counted).
  - The player name lookup of the management events
    (`social::Host::player_by_name`) is a lookup in the repository's name
    map rather than a walk of a copy of it; the answer is the same.
- `Entity.setAttribute`/`removeAttribute` dispatch AttributeSetEvent/
  AttributeRemoveEvent in the original on every attribute write. The live
  world dispatches them only where the teleporter writes and removes its
  attributes (world/live/magic.rs); its other attribute writes go straight
  to the canonical attribute store without a dispatch, and a save's parse
  does not dispatch (it holds no world). No hook the live world can
  register listens for these classes.
- SpellListeners.run dispatches its SpellCastEvent inside `try { ... }
  catch (IllegalStateException)`, which removes "spell:runes" and returns.
  The live world catches only the `requires` failure there; a hook failing
  the dispatch ends the cast with its error. No hook the live world
  registers throws IllegalStateException (SpellbookSwap's SpellCast hook
  reverts the book and removes its timer, neither of which throws it).
- The timers' hooks used to be appended without `ArrayList.contains`; they
  now share the entity's one map, so a hook already in a list is not added
  twice (Entity.hook's rule).
- Termination: after `::shutdown` or the updater's last pulse, the rest of
  that tick's `handleTickActions` runs here (the original's world thread
  never returns from `exitProcess`). From `MajorUpdateWorker.stop()` on:
  - These run nothing: packets (dropped), world pulse bodies (ended at
    once), tick listeners with the canonical movement runner, managers and
    `NPC.tick`. Each is recorded by name or returns at once, so a cleared
    player cannot change after its save was built and no login pulse
    admits a player.
  - These still run, with no effect on a saved player:
    - the disconnects phase;
    - the update sequence's player half over no players (the forced clear
      removed every one from the repository and the renderable list);
    - its NPC render and `NPC.reset`;
    - `GroundItemManager.pulse`;
    - the write queue's flush;
    - `server::tick`'s save tasks (they build the saves the drain left),
      the management pump, delivery (no session has a link) and
      collection. Once `save(directory)`'s drain has run one
  `DisconnectionQueue.update()`, its clock reads answer past the 5 s bound.
  The worker is stopped, so the tick counter (`update()` acts only on a
  multiple of 3) and every `allowRemoval` input are frozen, and the
  original would wait out the 5 s (two shutdowns in three) for nothing; the
  forced `clear()` follows as there. After the
  updater's termination, the original's JVM can stay up with no worker;
  here the process exits once the saver has drained. The
  disconnection queue's non-forced saves (`TaskExecutor.executeSQL`) are
  built before exit; in the original that coroutine races the JVM's exit.
  `MajorUpdateWorker.start()` on the running worker is the original's
  `IllegalThreadStateException`, so `::cancelupdate` fails after it has put
  the state back to ACTIVE, as there.

- `core.api.getAttribute(player, key, default)` for `::getattribute` answers
  with `GameAttributes.getAttribute(key, fail)`: "/save:" is removed from the
  key and a stored null answers the default (so
  `::getattribute /save:tutorial:complete` prints the stored value). This is
  the original's rule; the commands oracle's adapter keeps the key as given
  and prints a stored null as "null", and its corpus pins that (the corpus
  is not regenerated here).

- `InterfaceManager.switchWindowMode` for a character without
  `tutorial:complete` opens the default tabs, as the live login does for
  it; the original calls `TutorialStage.hideTabs(player, false)`, which
  opens only the tabs the tutorial stage has reached (`stage::hide_tabs` is
  ported, docs/tutorial-island.md, but the interface manager's context holds
  only `Inner`, not the world it needs). A character with `tutorial:complete` takes the original's
  branch (`openDefaultTabs`).
- Frames from the client are framed by the transport and re-encoded for the
  read event; a malformed size closes the connection in the transport
  instead of counting as an invalid packet.
- `GameWorld.Pulser` is two runners: the driver's (login and tab pulses) and
  the canonical actor state's (movement pulses), run one after the other in
  the pulse phase position. The movement runner's count is taken when the
  driver's runner starts (`Host::pulses_starting`), as the one queue's
  `pulses.size` is: a movement pulse a world pulse submits that tick first
  runs on the next one (AgilityHandler.walk's MovementPulse from the
  monkey bars' pulse, docs/agility.md). Within one tick the movement pulses
  still run after every world pulse, not interleaved in submission order.
- `RegionManager.move` from the walking queue runs right after the walking
  call that asked for it returns (it needs the whole world: zones, the
  repository), still inside the same entity's tick; at login it runs in
  place. `Repository.removeRenderableNPC` from `onRegionInactivity` runs
  likewise right after that NPC's tick call.
- Regions are never unloaded: the region activity pulse (`Region$1`, which
  would `flagInactive` an unviewed region after 50 ticks) is a named skip;
  an activated region stays active.
- The start-up's NPCs are copied into the scene's chunks by location (the
  start-up ran `RegionManager.move` against its own chunk store).
- The appearance block is written by the original's flag writer
  (`player::appearance_writer` through `live/appearance.rs`) when the mask is
  written, into a buffer of its own that is appended to the mask block (the
  original writes into the block's buffer; the bytes are the same). Its
  `FamiliarManager` receiver is the player's manager (`familiars.rs`):
  `isUsingSummoning` is the pouch flag or a summoned familiar that is not a
  pet, and the summoning combat level is the profile's. A player with no SkullManager entry yet is read as a new one's
  fields. `transformNPC` is not joined: the services only it reaches
  (`NPCDefinition.forId`, `setSize`, the combat animations) are refused, so a
  transformed player's block is not written. The live join has no JVM
  differential fixture of its own; the writer's has (docs/appearance-writer.md),
  and the new-character login tick is compared with the world trace.
- A reconnect (login operation 18) runs `LoginParser.reconnect` with
  `Player.initReconnect` (`Live::init_reconnect`) in place of `Player.init`,
  as the original does: a new player object from the save, no
  `Entity.init` (so no `addAutoTimers`: AntiMacro and SkillRestore are not
  registered for a reconnected player, as in the original), no lobby and no
  `logged-in-fully` attribute. While the old player is still in the
  repository the reply is AlreadyOnline (`Login.kt`). No world-trace scenario
  covers it; the live test covers one dropped connection.
- `DropListener`'s soft queued script is kept by the live world, not in the
  player's canonical script queue: it runs at the start of the player's
  `Player.tick` once its tick (the next one) is due.
- A player's `Entity.tick` takes the canonical state out of the world for
  the walking call and puts it back around each script body
  (`scripts.rs`): the body runs inside its `preMovement`/`postMovement`
  phase, where the original invokes the lambda, and its answer decides
  what the processor does next. What the walk services deferred earlier in
  the same tick (a region move, a closed interface) runs when a script
  body first calls into the walk again, not at the end of the tick. An
  NPC's tick still runs on the walk host alone, where a script execution
  is refused (nothing queues a script for an NPC).
- An item's `InteractPlugin` table uses the item handle's identity as its
  node id (no canonical node is made for an inventory item).
- `ZoneMonitor.interact` for an item option is answered false only when the
  player is in no zone; inside a zone it is refused (the zones' `Target` is a
  canonical node, which an inventory item is not).
- A player in the disconnection queue keeps its slot until it leaves the
  queue (the queue's next update reads it).
- The live world's own CombatTab, Emote and Music button bodies are replaced
  by the global handlers' (their services answer through the same tab
  libraries).
- An NPC's masks are prepared after its tick kernel returns when the tick
  reached `Entity.tick` (its region active and its respawn tick passed).
- `AggressiveHandler.selectTarget` needs the whole world: it runs right after
  the NPC's tick kernel returns (after that tick's walking step), and the
  kernel's query is answered false, so an NPC that just selected a target
  still reaches its force talk that tick. `ImpactHandler.setDisabledTicks`
  and `CombatPulse.stop` from an NPC's tick, and `CombatPulse.stop` from a
  pulse manager (a walk clears the pulses), run right after the walking call
  that asked for them returns.
- The combat pulse's private `MovementPulse.updatePath()` is a path to
  `DestinationFlag.ENTITY`'s tile beside the victim, found with the mover's
  pathfinder and walked, unless the last path went toward the victim's same
  tile and steps remain; the movement pulse's interrupt, truncation and face
  steps are not run.
- `CombatPulse.updateStyle()` from the weapon tab is applied at the next read
  of that player's combat pulse (only combat reads the style).
- A player's hit mark carries the health ratio read when the impact is
  handed to the masks (the end of its `Player.tick`), not when the mask is
  written in the update phase; nothing changes the player's lifepoints in
  between. An NPC's hit mark reads it when written, as the original does.
- `npc_death`'s view of the damage logs is made from the combat pulse's
  `ImpactHandler` at the start of each death call and written back (disabled
  ticks, cleared logs) when it returns.
- `Object.hashCode()` of an entity (the NPC damage log's order) is its node id.
- `playHurtAudio`'s Kotlin `Random.Default` draw comes from a generator of
  the live world's own (not one of the modelled Java generators).
- The seven shared drop tables are loaded at boot after the start-up (the
  original's StartupListeners run inside it): the rare table's positions are
  drawn from the shared generator at that point.
- The canonical state's collection (the native stand-in for the JVM's
  garbage collector) runs every 100 ticks: it traces every retained node,
  the joined NPCs included (about 0.8 s in a debug build).
- Save text is built on the worker thread (the original builds it on the
  executor thread); the file write is off the tick thread.
- `Auth.configure` runs a second time with the live repository's name map as
  the online lookup (the start-up's registry looks at the start-up's own
  repository, which holds only NPCs).
- `interfaces::close` asked by the walk request (and `close_chatbox`) runs
  right after the walk request returns, answered true meanwhile.
- The quest registry holds the original's 66 quest classes (`quests.rs`,
  docs/quests.md): `syncronizeTab` sends the points varp, the configs of
  the 59 classes that do not override `getConfig` and WolfWhistle's ported
  override (varp 1178, docs/wolf-whistle.md); the other content overrides of
  `getConfig` and `updateVarps` are named skips, counted per class (five
  `getConfig` overrides: GoblinDiplomacy, DwarfCannon, ElementalWorkshopQuest, AnimalMagnetism and WhatLiesBelow; eleven `updateVarps` overrides: DesertTreasure, TheGolemQuest, ZogreFleshEaters, ObservatoryQuest, WaterfallQuest, SeaSlug, TheHandintheSand, JunglePotion, ErnestTheChicken (ported, docs/quests.md), CreatureOfFenkenstrain (ported, docs/creature-of-fenkenstrain.md) and HauntedMine (ported, docs/haunted-mine.md)), and every
  other overridden member of a class without a port is refused by name.
- The Cook's Lost Tribe branch (docs/cooks-assistant.md) reaches LostTribe,
  which is ported (`live::quests::PORTED`, docs/lost-tribe.md): its stage 4's
  `setStage(player, 20)` sends the tab and LostTribe's `getConfig` (varp 465).
- Quest ports are also walked by the data-driven quest scenarios
  (`crates/server/tests/live_quests/<quest>.toml`, the runner `quest_scenario`
  in tests/live_world.rs, the format in that folder's README.md), run after the
  `quests` scenario in name order or alone with `RS09_LIVE_SCENARIOS=<quest>`.
- `timers.processTimers()` runs right after the walking call of
  `Entity.tick` returns (it is that call's last step), before the masks are
  prepared; the timers' messages and skull calls of a timer registered by a
  save's parse are made right after the parse returns.
- The global handlers' open and close listeners run where the interface
  manager runs with the world's context (`trade::ui::Ui<TradeHost>`): the
  handlers' own ContentAPI interface calls, the Close packet, a walk's
  close, `CombatPulse.setCombatFlags`' close of the victim's interfaces
  (combat/host.rs), the death screen's open and close
  (combat/player_death.rs), `closeAllInterfaces` of the item handlers
  (items.rs, items/use_with.rs) and the logout's `Player.clear` closes
  (host.rs). The other contexts hold only `Inner` and cannot run them;
  among them (the list is not exhaustive): the bank (`BankUi`, its
  `open_default_tabs` included), the shop's context, the social library's
  `open_component`, a zone's `close_component`, the dialogue's chatbox
  (talk.rs `open_chatbox`) and the tabs' `open_chatbox` (tabs.rs), the
  login library's `ui_of` (host.rs; `LoginConfiguration`'s
  `interfaceManager.close()`), the walk's deferred `closeChatbox`
  (`Deferred::CloseChatbox`, host.rs) and the death screen's
  `open_default_tabs` (combat/player_death.rs). A global listener reached
  through one of those is refused by name, never skipped. For example,
  opening the bank, a shop or the deposit box (banks.rs
  `deposit_open` opens 11 through `BankUi`) while the equipment screen is open, without
  the walk that closes it first; or, with 667 open, the clan tab's Clan
  Setup: `social::clan` opens 590 through `Inner`'s `open_component`,
  which closes 667 and reaches its onClose, refused, so 590 does not
  open. The refusals read "not ported in the live world:
  onOpen(ID)/onClose(ID) through the plain interface context (a registered
  listener this context does not run)" and "an interface listener of ID
  through the shop's interface context". With no listener registered,
  runOpen does nothing and runClose answers true, as the original does.
- The interface listeners registered in the live world, and where each
  runs (checked on PR #20's rebase onto PR #18 at 201692a, main f44e250):
  BankInterface's onOpen(762) (bank.rs) and the shop's onOpen(621) and
  onClose(620) (shopping.rs) in every context; SilverCraftingListener's
  onOpen(438) (items/crafting_stations.rs) in the plain and the world
  context; LoginInterface's onClose(378) (`locks.isLocked("login")`) in
  the plain and the world context; BankDepositBoxInterface's onOpen(11) in
  the world context, and in the plain context only within the deposit
  box's own open (banks.rs `deposit_open` records it and runs it right
  after `interfaceManager.open` returns; anywhere else it is refused with
  its own message); the other global handler listeners (items kept on
  death 102, the equipment screen 667 and 670, the rules' onClose(384) and
  GenericItemSelect's onOpen and onClose(12)) in the world context only,
  refused in the plain context as above. No other open or close listener is registered: the live
  crafting, jewellery, leather, glass, smithing, smelting and cooking
  bindings register none (their interfaces' buttons are `on` listeners or
  chatbox options), and the Grand Exchange's, the morph items' and the
  books' listeners are not installed. A new registration must be bound in
  `Inner::listener_open`/`listener_close` (or run by the world context)
  before anything opens its interface, or it is refused.
- `processWalkPacket`'s interface tests (walk.rs `interfaces`) read the
  opened and chatbox components' definitions' `isWalkable`, as
  PacketProcessor.kt does (lines 491 and 493); a missing definition is the
  original's null. Before PR #20's last round the chatbox answer was always
  null, so a walk with a dialogue chatbox up (the climb options 228) failed
  before closing anything, and the opened answer was
  InterfaceManager.isWalkable() (true but for 389), so a walk never closed a
  non-walkable main interface.
- `ClimbPlugin::open` is refused ("ClimbDialogue.open through the
  interpreter is not reached"): ClimbActionHandler opens the climb options
  itself before `setDialogue`, and no live path opens the plugin through
  `DialogueInterpreter.open`. The plugin's class name is
  `core.game.global.action.ClimbActionHandler$ClimbDialogue`; its two pulses carry the original's class
  names (`ClimbActionHandler$ClimbDialogue$1` for climb-up, `$2` for
  climb-down).
- `InterfaceContainer.index` (the static set index, 600 to 6999) is one
  value per live world: the `container_index` of the world's one
  `Exchange` (interface_container.rs). Both `generateItems` forms take it:
  the keyed one (the equipment screen's inventory side, key 93;
  global_ui.rs) advances it once, as the original's `generate` does, and
  the unkeyed one (the deposit box; banks.rs) through
  `sets_interface::generate_items`.
- `FamiliarManager.hasFamiliar` answers the global handlers from the
  player's familiar manager (super::familiars), as the interface context does.
- The global handlers' scenery OptionHandlers (LadderManagingPlugin,
  look-at, search) run right after the walking call that reached them
  returns (they need the whole world); a handler answering false sends
  `Nothing interesting happens.` then. `getDestination` runs inside the
  movement over the scene only.
- `PulseManager.runUnhandledAction` of an unhandled use-with is a world pulse
  (the canonical pulse manager does not take content bodies).
- The content use-with listeners (`items/everyday.rs`) are registered after
  the install round, not at their place in the class scan among the other
  listener classes: nothing registered earlier or later shares a key with
  them (item on scenery and item on NPC rows), so the registry's content is
  the same. Their pulses are base `Pulse` objects this world keeps beside
  the canonical state (`Walk.content_pulses`): a walk or another STANDARD
  pulse stops them through `PulseManager.clear`, as the original's, and the
  body is looked up by the pulse's identity when `GameWorld.Pulser` runs it.
  A pulse whose player left ends without running its body.
- `String.toLowerCase()` (the default locale) and Kotlin's `lowercase()`
  (`Locale.ROOT`) are both the root locale's in the content use-with
  listeners.
- An unhandled use-with on an NPC, a player or a scene object
  (`UseWithHandler$1`) is a movement of the canonical state toward the node
  (a scene object's canonical node, as its options walk to) with no
  destination flag; its body ("Nothing interesting happens." and the debug
  lines) runs right after the walking call that arrived, with the whole
  world, as the content listeners' arrivals do.
- An NPC's `timers.processTimers()` runs right after the walking call of its
  `Entity.tick` returns (when the call reached it), before its masks are
  prepared, as a player's does. `Entity.fullRestore()`'s removal of the
  `poison` and `poison:immunity` timers of an NPC runs right after the same
  walking call returns.
- NPC timers run on the start-up's per-NPC timer manager. The start-up's
  `Entity.init` registered three of the four automatic timers (no port of
  `SkillRestore`'s hooks there); `SkillRestore` is registered on an NPC at
  its first timer operation in the live world (before that operation, so its
  place in the lists and its first run, one interval after the NPC's first
  `processTimers`, are the original's). The start-up's `GrandExchangeTimer`
  on an NPC is answered by its NPC branch: no hooks, its constructor's
  interval as the initial delay, `run` false (removed at its first run).
- NPC skills in the timers are the NPC row's levels and lifepoints, copied
  for one timer operation and written back when it ends; a hit from a timer
  (`manualHit`) first writes back the skills a timer holds of the entity it
  hits (a player's too), so the hit and the timer's heals act on the same
  lifepoints. `Skills.lifepointsUpdate` of an NPC is not kept.
- An NPC's tick or reset that fails is isolated (`faults.rs`): the failure
  is recorded against that NPC and logged (the first failure, the 10th,
  100th, ... in a row, and whenever the error changes; one line when it
  recovers), and the update sequence goes on with the next entity. The
  original has no catch there: an exception from one NPC ends the rest of
  that tick's sequence (`handleTickActions`' catch), which in this world,
  where most failures are refusals of services without a port, stalled the
  whole world whenever one NPC's refusal recurred every tick. A player's
  tick still fails as the original's does.
- The settings calls of a special attack (`drainSpecial`, `toggleSpecialBar`,
  `setSpecialEnergy`: varps 300/301 and the energy message) are recorded
  while the special runs and made when the combat call returns
  (`sync_combat`): they keep their order among themselves but follow the
  swing's other packets of that call.
- The settings toggles the global handlers call (`SettingsTabInterface` on
  261: Run 261:3, chat effects 261:4, split private chat 261:5, mouse
  buttons 261:6, accept aid 261:7 behind `restrictForIronman`; the run orb
  `on(TOPSTAT_RUN_750)`; retaliate and the special bar from the combat
  tab) run the native `player::settings` toggles (`toggleRun`,
  `toggleChatEffects`, `toggleSplitPrivateChat`, `toggleMouseButton`,
  `toggleAcceptAid`, settings-oracle) over `SettingsContext`: varps 173,
  171, 287, 170 and 427. The original's WalkingQueue reads
  `settings.isRunToggled()`, `getRunEnergy()`, `getWeight()` and
  `skills.getLevel(AGILITY)` where it uses them; `world::walking` keeps
  copies of the four on its entity, so `Inner::sync_walking` refreshes them
  from the player's Settings and dynamic Agility level at the start of each
  player tick and right after a Run toggle, and `SettingsContext`'s
  `run_energy` (every `Settings.updateRunEnergy`) writes the energy through
  at once (before, only the login set the run flag and energy, and weight
  and Agility stayed at the walking library's defaults 0 and 1). A weight
  or Agility change earlier in the same tick (a script phase) reaches the
  queue at the next tick's refresh. Assisted levels are not consulted
  (AssistSession is refused). The live_world `run`
  scenario checks the buttons, two tiles a tick while running, one while
  walking, the energy drained and restored and the four other varps.
- ContentAPI `runTask` (the lobby's play button) submits its pulse to
  `GameWorld.Pulser` directly, not through the entity's pulse manager, so a
  walk does not stop it; a body run more than once refuses.
- `LastLoginInfo` parses `details.ipAddress` as an IPv4 literal (the
  original's `Inet4Address.getByName` would resolve a host name; a host name
  refuses).
- The container listeners of a dying player's inventory and equipment answer
  through that player's context (`CombatWorld.death_subject`) for the length
  of `finalizeDeath`.
- `SlayerEquipmentFlags.updateFlags` after a death recomputes the
  player's slayer equipment flags (docs/slayer.md).
- The daily restart is not run: `daily_restart = false` in the pinned
  configuration and its ServerStore daily/weekly clears are store archive
  writes that are not ported. `Server.heartbeat` (watchdog off) and the
  network reachability check are not run.
- A runtime NPC's `Repository.npcs.add` adds it to the live repository and
  to the start-up's NPC list (which the start-up's code still reads); the
  two keep the same slots, and a mismatch refuses.
- The `location` field Kotlin writes in `Grave` is the walking entity's
  location and the NPC kernel's copy, written together.
- `NPC.originalId` is kept for an NPC from its first transform; until then
  its id is the original.
- The dragons' static `DRAGONFIRE` attacks and each dragon's `combatAction`
  are made the first time the dragon is asked for its swing handler, not at
  class load and construction (making them draws nothing; only object
  creation moves). MonkNPC's static `CombatAction` likewise.
- A subclass's `finalizeDeath` is reached through
  `npc_death::task_stop_with` (the library's `DeathTask.stop` with the NPC
  member given by the caller); the base member is
  `npc_death::npc_finalize_death`.
- `getQuestRepository().getQuest(q)` and `isStarted` go through the quest
  framework over the original's registered classes (docs/quests.md).
- The persisted diaries are taken out of the player's profile for one
  diary call and put back after it.
- `NPC.getSwingHandler(swing)` of a base NPC does not read `swing`; the live
  world passes true.
- A player's `DialogueInterpreter` is made the first time it is asked for,
  not in the Player constructor; `DialogueInterpreter.close()` asked by a
  walk request runs right after the request returns, answered true
  meanwhile.
- A content listener's arrival (zone check, face, the handler) and a player
  option handler's `handle` run right after the walking call that reached
  them (they need the whole world). A destination override is evaluated
  once, when the movement pulse is made, not at each path search.
- The start-up constructs the NPCs of `BankerNPC.NPC_IDS` as plain NPCs: a
  banker gets its class and the booth part of `BankerNPC.init` the first
  time it is interacted with; `super.init()` is not repeated and BankerNPC's
  prototype is not constructed at registration.
- The follow pulse's `stop()` override (`mover.face(null)` after the
  movement's stop) is not run when another pulse replaces it; the walk
  request that replaces it clears the face itself.
- A bank button's `BankUtils.transferX` (its last call) is made right after
  the button's callback returns; a shop's or trade's `sendDialogue`,
  `sendNPCDialogue` and `sendInputDialogue` of a shop call likewise right
  after the shop call returns.
- `Shops.startup` runs at the live boot, after the start-up (as the shared
  drop tables do); its NPC listeners are registered after BankerNPC's and
  NPCTalkListener's.
- The `runscript` attribute of a prompt whose callback is not the bank's
  transfer object holds a mark; the callback is kept by the world.
- A potion's dose script is kept by the world, not in the canonical script
  queue: it runs at the start of the player's `Player.tick` once due, and
  `getActiveScript()` answers none for it.
- A teleport pulse still running when its player logs out is stopped with
  the base stop at the logout (no `TeleportPulse.stop` override, no ending
  animation); the original's pulse would run on against the stale Player
  object, which the live world no longer holds.
- `ShopHost` keeps the "shop", "shop-cont" and "shop-main" attributes, the
  trade world the `lastRequest` attribute, the RequestManager target and the
  TradeModule extension, by player (they hold objects).

## Answers by name (`world::live::not_ported`)

Skipped (the original runs content or a system without a port; nothing is
sent or changed; the first call of each is logged with `--verbose`, and
every call with `RS09_NOT_PORTED_LOG=every`, which only the refusal census
uses: [refusal-census.md](refusal-census.md)):
the termination's `PlayerMonitor.flushRemainingEventsImmediately`,
`ServerStore.save` and `GraveController.serializeToServerStore` (no archive
writes are ported), a packet after the termination (dropped) and a world
pulse after the termination (ended without its body);
the termination's `AIRepository.clearAllBots` is a default answer (no bots);
`addAutoTimers`' GrandExchangeTimer (run instead every 500 ticks per player
from world/live/ge.rs, docs/grand-exchange.md) and HolidayRandoms,
`AggressiveHandler`'s tolerance calls from the NPC renderer,
`GlobalStats.incrementDeathCount`,
`PlayerMonitor.log` PK
(logged only), `Repository.sendNews` (permadeath),
`checkForWealthUpdate`,
BankerNPC's prototype construction, `PlayerMonitor.logTrade` (logged only),
`GrandExchange.addBotOffer` from the shops' player stock clear only when
the Grand Exchange did not start (installed, the items are offered),
`CombatPulse.stop` before an interaction, `Commands.define`,
`ComponentPlugin.open`, `Discord.postPlayerAlert`,
the equip listeners' `removeWeakScripts` with no content listener (also on
EquipmentContainer's own equip listener path, `inner.rs`), `FriendsListInterface.open`,
`GameWorld.loginListeners`, `GameWorld.logoutListeners`, `GameWorld.tickListeners` other
than GraveController, Shops, SpotManager and ImplingController,
`PlayerMonitor` drop-trade
log and DUPE_ALERT (logged only),
LoginConfiguration's per-item equipment hooks, `Managers.tick`, NPC attributes (return-to-spawn,
lastForceTalk), `Player.tick`'s potion timers,
wealth and off-map check, `PlayerMonitor.log`/`logChat`/`logPrivateChat`/
`logXpGains`, `XPGainPlugins.run`, `PlayerStatsCounter.incrementKills`/`incrementRareDrop`, `core.api.sendNews`
(rare drops) and `Repository.sendNews` (200m experience and level 99 news),
the region activity pulse (no unloading),
`RulesAndInfo.openFor`,
`WalkingQueue.reset` at logout; in saves:
`AttributeSetEvent` (the parse holds no world),
persist-player content hooks. `HouseManager.parse` and `leave` are ported
(world/live/construction.rs, world/live/house.rs, docs/construction.md): the
parsed manager is the player's after the load, and `leave` at logout leaves
the house the player is in (HouseZone's logout listener). The scene
rebuild is `dynamic_scene::update_scene_graph` (BuildDynamicScene inside a
house's DynamicRegion, the normal rebuild elsewhere) and region activation
goes through `dynamic_region::*` (docs/dynamic-regions.md). Furniture
(world/live/furnish.rs): BuildingUtils' build pulse is a content pulse of
the player's pulse manager; a stopped one is dropped (Pulse.stop).
Rooms (world/live/rooms.rs): the room list 402, BuildRoomDialogue and
RemovalDialogue are installed when the class scan names them.
Servants (world/live/servants.rs): HouseServantPlugin's UseWithHandler
(handler 33) and HouseServantDialogue are installed when the class scan
names the plugin; the servant is a runtime NPC of the house, its
MovementPulse a follow motion and its return pulses visit pulses. Unloading
a house's regions clears its NPCs (`npc.clear()`). The house tablet 8013
(world/live/house_tablet.rs): HouseTeleTabOptionListener's "break" over
`global_items::tablets`; the same host also runs TeleTabsListener and
EnchantedJewelleryListener (docs/global-items.md, live_world `teletabs`
and `jewellery`). The
chapel (world/live/chapel.rs): BoneOfferPlugin and ShieldBlessingPlugin are
UseWithHandlers 31 and 32 on the altars, BoneOfferPlugin's offering a
standard pulse on the player's pulse manager, and BurnerListener's "light"
an item-actions scenery listener. The house doors
(world/live/house_doors.rs): ConstructionDoorPlugin is the definition
handler of "open" on the styles' door ids and of "open", "pick-lock" and
"force" on the dungeon doors when the class scan names it; opening is
`doors::open` over the door binding's `Opener`, the restore SceneryBuilder's
temporary replace pulse. The study (world/live/study.rs): LecternPlugin and
TelescopePlugin are the definition handlers of "study" and "observe",
TeleTabInterface the onOpen and button listener of interface 400; the
telescope reads the shooting star's ticks (docs/shooting-stars.md). The portal
chamber (world/live/portal_chamber.rs): PortalChamberPlugin is the definition
handler of "direct-portal", "scry" and "enter" on the foci and directed
portals, DirectPortalDialogue and PortalChamberDialogue dialogue plugins.
The workshop (world/live/workshop.rs): WorkbenchListeners' "work-at" and
"upgrade" are InteractionListener `on` handlers and its 397 button and
397/396 closes interface listeners; FlatpackListener's onUseWith is a
scenery use listener over every hotspot object; the flatpack branch of the
build button is ConstructionInterface's. Queued scripts run as
`Queued::Workshop`, the stool's seat and stand are agility's ContentAPI
forceMove with a callback, and StaySeated's PersistTimer is a world pulse of
delay 1, not written to the save (HouseZone's enter and leave remove it
first). The staircases (world/live/stairs.rs): StaircasePlugin is the
definition handler of its options on the staircases, the dungeon entrance,
the oubliette's ladders and the trapdoors when the class scan names it;
ClimbPohLadder and BuildDialogue are dialogue plugins, the "Remove which
room?" choice a dialogue action, the climb's Pulse(1) a world pulse and the
open trapdoor's restore SceneryBuilder's temporary replace pulse.
The seats and fireplaces (world/live/seats.rs): ChairBenchPlugin and
FireplacePlugin are the definition handlers of "sit-on" and "light" when
the class scan names them; the seat's ForceMovement is agility's
`force_movement_run`, its Pulse(2) a standard pulse whose stop() runs from
the pulse manager's stop chain, the fireplace's Pulse(2, player) a world
pulse and its lit form SceneryBuilder's temporary replace (the fireplace's
"light" is shadowed by AFUBeaconListeners' option-wide "light", as in the
original, so it is not reached live). The bedroom
(world/live/bedroom.rs): ClockPlugin, ShavingStandHandler, WardrobeHandler
and CombatRing are the definition handlers of their options when the scan
names them; the clock reads the system clock's minute in UTC, and the
hairdresser and clothes interfaces' ComponentPlugins are skipped by name.
The kitchen (world/live/kitchen.rs): LarderListener, ShelfListener,
BeerBarrelInteraction and StoveInteraction are interaction listeners when
the scan names them; AbstractContainer is a native DialogueFile, the
kettle's script the workshop's queued script. The costume room and
the bookcases (world/live/storage.rs): StorageOptionPlugin is the
definition handler of "search", "open" and "close" and StorageInterface
the component listener of 467 when the scan names them; the containers
are the profile's `pohstorage` state, the treasure chests' choice a
native DialogueAction. The quest and skill halls (world/live/halls.rs):
MountedGlory's and MountedCockatriceHead's `on` are interaction listeners
when the scan names them; the glory's "Rub" is refused by name
(EnchantedJewelleryDialogueFile is not installed live). The workshop's benches (world/live/benches.rs):
ToolsPlugin and ClockmakersBenchPlugin are definition handlers of
"search" and "craft" with their DialoguePlugins, ArmourStand use-with
handler 35 with RepairDialogue, EaselListener interaction listeners, each
when the scan names it. The town portals' "Go to a friend's house"
(world/live/house.rs over world/construction/town.rs) is a STRING_SHORT
input prompt whose script (`talk::Script::Friend`) finds the friend in
the repository and enters their house. ConstructionGuideBook's "read" is an
interaction listener on the guide (world/live/storage.rs); on a dev-mode
beta world its resources are added (what does not fit is dropped).

The original's answer with no content registered: `AssistSession` (none),
`BrawlingGlovesManager.GloveCharges` (empty: the manager is not ported),
`DialogueInterpreter.open` of an NPC key without a ported plugin (false: only
the classes of the live `content::PORTS` are registered), `DialogueInterpreter.close` after an equip or a drop (true),
`AntiMacro.getEventNpc` and `HolidayRandoms.getEventNpc` (null: no random
event content), `hasAwaitingGrandExchangeCollections` (false only when the
Grand Exchange did not start), `AIRepository.PulseRepository` (no
bot),
`DegradableEquipment.checkWeaponDegrades`/`checkArmourDegrades`/
`degrade` (nothing: no degradable equipment registered),
`ClueScrollPlugin.ORGANIZED` in a drop roll (none registered),
`Player.logoutListeners` (empty),
ServerStore `flagged-ips`
(empty),
`ZoneMonitor.move` (no installed region zone overrides move: true),
`ZoneMonitor.interact` for ground items (false), `ZoneMonitor.useWith` (false:
none of the six installed region zones overrides `handleUseWith`), `ItemDefinition.getItemPlugin`
(null: no item plugin is registered), `PluginInteractionManager` for ground
items, NPCs, scenery and use-with (false; for a scenery id the original
registers a plugin for, `world::door_claims::plugin`, refused by name,
docs/live-world-doors.md), `InteractionListeners` for ground
items (false) and for a scenery option nothing registers (false; a
registered scenery `on` listener runs, see the coal truck),
`UseWithHandler.HANDLERS` for a key no installed handler registered (null: only
CowMilkingPlugin's BucketHandler, FurnaceOptionPlugin's SmeltUseWithHandler,
SmithingPlugin, GrindItemPlugin and HerbTarPlugin are installed),
`NPCDefinition.getOptionHandler` (null: NPC option handlers are content; the definitions' own handler map holds only the ported ones of `content::LIVE_NPC_OPTION_HANDLERS`, GameInstructorPlugin's Claim of 4707 and 1861),
`DegradableEquipment.getDropReplacement` (the item's own id: no degradable
equipment registered),
`DialogueInterpreter.close` after
an equip (true).

Refused by zone (`content_zones.rs`, each named "not ported in the live
world: <class>.interact for scenery <id> '<option>' (zone <name>)"): a
scenery option, on the legacy handler path and on the listener path, by a
player standing inside a content zone the booted original registers at
start-up (`fixtures/zone-claims`) whose `interact` override can act on
that scenery and is not ported: the zone's scenery ids (every option, or
only the option names the original's branch tests), every scenery in a duel area, the map clue crates' "Search",
AlchemistZone's cupboards and MiningCampZone's "Equip"/"Wear"; a
recorded override without a reading is refused whole. PhasmatysZone's
bar trapdoor (7434 "open", 7435 "close") is ported: it swaps the trapdoor
and lets the handler run, as the original does. The same zones are asked
for an NPC, player, ground item or inventory item option (InteractPlugin's
arrivals for a player, NPC or ground item, `handleItemOption`'s pulse for
an inventory item, the listener path's movement pulse for an NPC, player
or ground item; refusals named "... for NPC|player|ground item|item <id>
'<option>' ..."): the overrides that test `getId()` whatever the
target is take an NPC or ground item with a listed id (Thakkrad's
"Craft-goods", the Rellekka and Waterbirth sailors' "Travel", the MTA
arena items 6893-6897 under any option but "drop"/"take"), the
`instanceof Scenery` branches do not, PhasmatysZone takes an NPC named
like a ghost (or Velorina, or a "husband") unless the player wears the
amulet of ghostspeak (552) and never the ghost banker (1702) (its dialogue
is opened when the NPC's id has a dialogue plugin here: the ghost disciple
1686, docs/skill-items.md), a duel area
every target, BountyHunterActivity a ground item's "take" and an item's "drop"
worth more than 1000 (both case sensitive), GnomeCopterActivity any item
while "gc:flying" is set (never in this world); a branch reading a null
`getName()` is refused, as the original throws. The legacy path, which has no monitor, also reads
the installed WildernessZone (an NPC named like "Revenant") and DarkZone (a
light source's "drop"/"extinguish") there. Skipped: the Varrock guard
zone's `GlobalStats.incrementGuardPickpockets` (statistics database not
ported) on a pickpocket of a "guard"; the zone then answers false and the
option runs. The list of zones and ids is docs/live-world-zones.md.

Refused (an error the caller logs; never a success). A content dialogue
that reaches a refusal is closed there with `DialogueInterpreter.close()`
(`Live::end_refused_dialogue`, the dead-end rule of docs/content-porting.md):
the quest host's `npc_new`, `npc_set_walks`, `npc_set_respawn`, `npc_init` and
`npc_set_direction` (a quest class's `newInstance` NPCs, SheepHerder's: `newInstance`
runs only in the class scan, which the live world does not run, so they are never
reached; docs/sheep-herder.md);
the Lumbridge Guide's `ModeratorZone.teleport` (the P-Mod room is not ported:
the dialogue has ended, no teleport) and its `Graphics.send` at a location
(the de-iron spell: no native GraphicUpdateFlag, so a de-iron stops before
the mode changes and the dialogue closes; `ported/lumbridge_guide_dialogue.rs`,
docs/lumbridge-tutors.md);
Sedridor's
retrieval pulse for a lost research package (`GameWorld.Pulser.submit` at
stage 806, after the close, the graphic and the 3-tick lock: the package is
not given back) and Duke Horacio's Dragon Slayer file
(`DukeHoracioDSDialogue`: that quest's content; the Lost Tribe file is ported, docs/lost-tribe.md),
`ported/rune_mysteries.rs` and `content/lumbridge/duke_horacio_dialogue.rs`,
docs/rune-mysteries.md; Edmond's `UndergroundCutscene(player).start()` at
Plague City stage 6 (the grill: the Kotlin `Cutscene` utility is not bound
live, so Edmond's dialogue closes and the quest stays at 6; the stage-6 dead
end, until the cutscene and PlagueCityListeners are ported),
`ported/edmond_dialogue.rs`, docs/plague-city.md;
Desert Treasure's mystical mirrors' look-into (`DesertTreasureListeners`'
`*MirrorLookCutscene`s: the cutscenes are not ported; the listener answers the
refusal and nothing moves), `world/live/desert_treasure.rs`, and the
Archaeologist's "Read book" (`BookInterface.openBook` with `TranslationBook`:
the dialogue closes, the translation stays held; "Don't read book" goes on),
`ported/archaeologist_dialogue.rs`, docs/desert-treasure.md;
Pirate's Treasure's (docs/pirates-treasure.md): Redbeard Frank's Falador
diary reward (`AchievementDiary.flagRewarded` and `grantReplacement`: diary
rewards are not ported, `ported/redbeard_frank_dialogue.rs`; the reads
`canReplaceReward`, `hasClaimedLevelRewards`, `hasCompletedLevel` answer);
Horror from the Deep's three books' "read" (`JossikJournal`, `AncientDiary`,
`LighthouseManual`: the book interfaces are not ported; the listener answers the
refusal and the book stays held), `world/live/horror_from_the_deep.rs`,
docs/horror-from-the-deep.md;
Waterfall Quest's mithril seeds' "plant" (`MithrilSeedsListener`: the listener
answers the refusal and the seeds stay held), `world/live/waterfall_quest.rs`,
docs/waterfall-quest.md;
Nature Spirit's grotto bridge "jump" (`MorytaniaListeners`: AgilityHandler's jump
and fall) and the secateurs on the nature spirit (`NSListeners`: Fairytale I's
requirement and the magic secateurs): the listeners answer the refusal,
`world/live/nature_spirit.rs`, docs/nature-spirit.md;
The Lost Tribe's (docs/lost-tribe.md): Reldo's Varrock diary option
(`AchievementDiary.canClaimLevelRewards`, `canReplaceReward`, `flagRewarded`,
`grantReplacement`: diary rewards are not ported, `ported/reldo_dialogue.rs`)
and the SALUTE and
GIVE_THANKS emotes' content overrides (`tabs.rs`; GOBLIN_BOW's is ported). An
original dead end kept as it is: the Lumbridge cellar's tunnel mouth (walls
6901 and 6906 at 3220 and 3221, 9618) clips walking whatever varbit 532 shows,
and the hole's "Squeeze-through" (6905) has no handler, so the `lost_tribe`
scenario teleports past it;
Doric's Quest's `PDC` cutscene (DoricDialogue's eleventh rude reply: the Cutscene utility's `PDC` is not
ported, `ported/doric_dialogue.rs`, docs/dorics-quest.md);
Black Knights' Fortress's Sir Amik Varze at stage 100 past his opening (`SirAmikVarzeDialogueFile`, Recruitment
Drive's: the dialogue closes), `content/falador/sir_amik_varze_dialogue.rs`, docs/black-knights-fortress.md;
The Knight's Sword's FaladorNodePlugin crevice (30868) at Agility 42 or more (`ForceMovement`: the squeeze
is not ported), `content/falador/falador_node_plugin.rs`, docs/the-knights-sword.md, and its squire's Falador
diary reward and replacement (`AchievementDiary.flagRewarded`, `grantReplacement`);
Ernest the Chicken's FishfoodPlugin message of a pair no `FishFoodUses` names (`sendMessage(null)`),
`world/live/draynor_manor.rs`, docs/ernest-the-chicken.md;
the original's own open-chatbox ends kept as they are: Professor Oddenstein's house option at Ernest the
Chicken's stage 10 (dialogue stage 20, no case) and the squire's quest start (dialogue stage 999 after the
stage becomes 10, no case) and Troll Stronghold's Dunstan file after the spiked boots (stage 42, no case),
docs/ernest-the-chicken.md, docs/the-knights-sword.md, docs/troll-stronghold.md;
Gertrude's Cat's `finish` with a full inventory (`addItemOrBank` beyond the
inventory, the kitten with a familiar out; `GroundItemManager.create` of the
cake or the stew: the quest host holds neither the bank's definitions nor the
ground item manager), `world/live/quests.rs`, docs/gertrudes-cat.md;
Imp Catcher's `finish` with a full inventory (`GroundItemManager.create` of the amulet where the player stands, as
Gertrude's Cat's) and a quest class's `RegionManager.getObject` from a quest call whose caller holds no scene (every
dialogue quest call holds it: `QuestHost::run_in_world`), `world/live/quests.rs`, docs/imp-catcher.md;
Tears of Guthix's (docs/tears-of-guthix.md): `TearsOfGuthixMinigame.startGame` (Juna's last line with both hands
free: the Tears cave's minigame);
The Dig Site's (docs/the-dig-site.md): the curator's Golem topic
(`CuratorHaigHalenGolemDialogue` is not ported: the dialogue closes), and an original dead end kept as it is:
the locked chest's "search" (2361, "The chest is locked.") is never reached,
since the chest's definition offers "Open" only;
Heroes' Quest's drinks cabinet (2636: placed nowhere in the pinned cache's map, its lambda installed but never
reached), `world/live/heroes_quest.rs`, docs/heroes-quest.md;
Troll Stronghold's climb (TrollheimPlugin, not ported: the rocks between Death Plateau and the arena, the
stronghold's entrances and stairs; the `troll_stronghold` scenario moves there with `goto`),
`world/live/troll_stronghold.rs`, docs/troll-stronghold.md;
Family Crest's Witchaven levers' per-player ConstructScenery/ClearScenery (not sent: the lever's attribute and
the doors' formulae work), ChronozonCaveZone's borders (tick-detected from the player's location, a new
Chronozon per spawn) and ChronozonNPC's `player.debug` lines, `world/live/family_crest.rs`,
docs/family-crest.md;
Ned's (743) "I'd like to ask about my Achievement Diary." topic, which opens `NedDiaryDialogue` (the Lumbridge diary's rewards
are not ported: Ned's dialogue closes there), and Dragon Slayer's
`MeldarMadNPC` `init` (its levels: Melzar keeps his definition's) and
`handleTickActions` (his chatter), with neither combat swing handler bound
(Melzar and Elvarg fight as plain NPCs), `world/live/items/dragon_slayer.rs`,
docs/dragon-slayer.md; content's
`AchievementDiary.updateTask` (`content::Services::diary_update_task`,
`ported/mod.rs`: only ManDialoguePlugin's cider branch calls it, which no
caller of the pinned source reaches; `diary_is_complete` is answered from the
save's diaries for the estate agent) and a `DiaryType` name without a row; in the live ContentAPI binding (`ported/content_api.rs`,
docs/content-api.md), every ContentAPI member it does not bind ("ContentAPI
member <name> (not bound live)"), the POH costume room container
(construction is not ported), `Animation.setObject` (animating a scenery
object), `setAttribute` of a value other than an Int, Long, Boolean or String,
ContentAPI's pulses (`submitIndividualPulse`, `runTask`, ...), its queued
scripts (`queueScript`, `sendChat` with a delay), entity clocks, Grand
Exchange records and `sendSkillDialogue`; ManDialoguePlugin's cider branch itself
(`world/content/global/man_dialogue_plugin.rs`: an Item second argument to
`open` is refused as "ManDialoguePlugin.open's cider branch (...)" before
the diary, which no caller passes and no native dialogue argument can carry;
docs/man-dialogue-plugin.md);
the routed packets
the driver refuses (quick chat, report abuse); in the command system
(`commands.rs`, each refusal named "not ported in the live world: ..."
and logged as "Command refused or failed"): every `Body::Content` command
body (the commands of the classes the commands-oracle registry names as
content: Development other than `setlevel`, Fun, Slayer, Animation,
Camera, Config, Music, the content classes' commands), the bodies of the
legacy `CommandPlugin`s (MapDumpCommand, SimpleDumpingCommands,
VisualCommand) for the names their `when (name)` handles (any other name
answers false, as their `parse` does, so an unknown name still reaches
"command not found"),
the bodies of `::ban`, `::ipban` and `::jail`, refused before they run
(each would write part of its effect before a refused call: ban and ipban
the online account's ban end before `Player.clear` and the store pulse,
leaving the player online but refused at the next login, and with
`PlayerDetails.save` returning early for a banned account so that session's
contact and last-login changes are lost; jail both jailing messages before
its pulse), the pulses, tasks, input dialogues and coroutines the other
ported bodies submit (mute's store pulse for an offline name, `reply`,
`ge search`), `Player.clear` (`::kick`), `Entity.unlock`,
`PlayerDetails.ipAddress` and `compName`, `core.api.addItemOrDrop`,
`RulesAndInfo.setBaseRulesAndInfo`, the AWT clipboard (answered with the
`HeadlessException` the headless original throws), `Entity.sendChat` (the silly chat of `::bank` without rights),
`sendDialogue`, the authenticator's password calls, `ServerStore`,
`ChargedItem` and `Item.setCharge` (`::charge`), the data-file read of
`::modcr`, Castle Wars' `::to` row, and from the Misc, Spawn and Stats sets:
NPC creation (`::npc`), scenery and region queries (`::object`,
`::objects`, `::loc` and the like), varcs (`setVarp`, `setVarbit` and
`getVarbit` are ContentAPI's over the player's varps: `::setvarp`,
`::setvarbit`, `::setvarbits` and `::getvarbit` run), interfaces and
books (`::stats`), action locks, the swing handlers' calculations, skills
reads, diaries, quests, ironman, slayer, clue and stats counters, compost
bins and brewing (`::grow` and `::diseasecrops` run the CropGrowth timer of
docs/farming.md), cutscenes, permadeath, news, the Grand
Exchange queries, private messages and the bot repository. A field read of
those sets without a result (`direction`, the diaries, a chunk's static
objects, an NPC's fields) refuses the whole command: every later call fails
before it acts. `PlayerMonitor.log` of a command is skipped (logged only);
content
item and NPC option handlers and listeners (`InteractionListeners`
functions other than DropListener, EquipHandler, AttackListener,
GraveController's, ConsumableListener, NPCTalkListener's, BankerNPC's,
Shops', the global handlers' RequestOption listeners and the content
use-with listeners, EnchantedGemListener and BirdNestScript of
`items/everyday.rs`, and the skill item handlers of `items/skill_items.rs`;
wildcard use-with predicates; every `global_items2::Host` service the
installed lambdas do not reach ("everyday item handler service NAME": the
quest and POH tables, the dig registries, interfaces, teleports, impacts, skills,
scenery replacement, `playAudio` at a location, `removeItem`/`addItem`
outside the inventory, an animation with a delay or a priority other than
MID, force chat on a player); cooking before the tutorial is complete
(CookingRewrite's tutorial island branch); a listener's walk
to an item; `defineInteraction` scripts other than the gathering listeners'
(woodcutting, mining, fishing) and the bank booth's, chest's and deposit box's; a destination override this
world did not register), item plugins (`ItemPlugin.remove`, `canPickUp`), the guild items'
dialogue, `EquipHandler.unequip`'s caller other than the global equipment
tab, equipment plugins' `fireEvent`, brawling gloves, the destroy dialogue
(`sendDestroyItem`, `addDialogueAction`: not bound to the interpreter through
ContentAPI; the bolt pouch's goes to the interpreter from its skill items host), `NPC.getShownNPC` of a
morphing NPC, `Lock.getMessage`, the scenery examine varbit lookup,
`NPCDefinition.forId` of an id no spawned NPC uses, `ZoneMonitor.interact`
for an item inside a zone; the region zones'
services without a port: the DarkZone darkness overlay, light sources,
insects and tinderbox, Karamja's inventory
removal, teleports from zones, `restoreTabs`, NPC walk/stacking, familiars
(hasPet, getFamiliar, transform), `NPC.reTransform`, `CombatPulse.attack`,
wilderness loot and news, the player Attack option (wild PvP), the
deep-wilderness listener and risk value; the timers' services without a
port: NPC settings and spell books in timers (only a player's are read),
familiars, and every SpellbookSwap service but
its hooks and logout listener (queued) while a save is parsed, the random event
content of AntiMacro's run (`RandomEvents`), and while a save is written or
parsed every service but uids, ticks, the generator and the log; the global
handlers' services without a binding (each `GHost` method named "global
handler service NAME": `openDialogue` and `DialogueInterpreter.contains`
(the bank booth's banker dialogue: the booth's Use with
`BANK_BOOTH_QUICK_OPEN` off reaches them and stops there), the
item-on-booth noting (`hasOption`, the note lookups, `free_slots`), the
deposit box's beast of burden button (familiars), the collection box,
quests and diaries, clans, assist sessions, bot info, familiars beyond
`hasFamiliar` (burden beasts), activities, spells and special attacks,
`open_tab`/`open_default_tabs`/`open_windows_pane`/`component_open`
(the friends list and tab rebuilds; `remove_tabs` is bound for the deposit
box), `scriptConfigs`,
pulse bodies other than FollowOptionPlugin's and the climbing ones, item examine
and item containers' other calls (`get`, `add`, `refresh`,
`getAmount`)); talking and banking: the bank PIN entry interface and PIN
settings, BankInterface's help and deposit dialogues, a transfer's after
callback other than the deposit box's refresh,
buying the secondary bank account,
`new NPC(id)`, the
Lunar Isle seal, a morphing NPC's shown NPC, random event and holiday NPC
conversations, a
TradeCloseEvent reached by an interface close without the world (deaths
and the other interface paths that close through the plain context);
shops: content item views; trade: `AssistSession.open`, the money-doubling bots;
consumables: `Player.sendChat`, the Trouble Brewing rum's pulses and
teleport, diary tasks, queued scripts other than the dose message; scenery:
the hardcoded constructed scenery of `processSceneryAction`, scenery option handlers that are not global handlers or DoorManagingPlugin (other
content, CowMilkingPlugin, FurnaceOptionPlugin and SmithingPlugin's aside); the use-with MovementPulse to a ground item, a UseWithHandler's
MovementPulse with a `getDestination` override (no such handler class is installed),
every `creatures::Host` and `equipment_registers::Host` service outside cow milking and sheep shearing (the stray dog's behaviour, decanting, the hasta listener; the chinchompa and salamander swing handlers' services are bound; sheep shearing: docs/sheep-shearer.md),
the slot switch's bank calls; content NPC clipping suppliers other than
ImplingClipper;
special attack handlers (`instant_spec`), `DialogueInterpreter.sendDialogue`
from the tab libraries and prayer (a locked emote), the SALUTE, GOBLIN_BOW and GIVE_THANKS emotes,
`AchievementDiary.updateTask`, tutorial content, `sendLastLoginInfo` of a host name, ContentAPI `runTask` with more than one repetition, a
saved spawn location or `login_type` attribute, the loot-share pulse, the
management-server session, account creation from social, familiars, region
NPC queries (`Repository.findNPC(location)`), the deferred login world
configuration of CloseIface, the zone services of
teleports, the scene's scenery services (doors, audio), a content script
this world did not install or queue, use-with interaction scripts and a
script execution in an NPC's tick; graves' services without a port: the server store's grave
archive (`ServerStore.getArchive`: graves are neither saved nor read back;
`serializeToServerStore`/`deserializeFromServerStore` are not called),
`GravePurchaseInterface`, `updateGraveType` and the `forcegravedeath`
command; the NPC class bodies' services without a port: `IdleAbstractNPC` (none registered), `reTransform`,
`setDirection`, a player's `sendChat`/`faceLocation` from a class body,
the diary interface (`open`, its tab and script) and diary rewards
(their container writes and free slots; the read-only `contains` and `get`
are joined for the reward checks smelting reaches); the dragonfire shield's own handler and listener
(`updateBonuses` after a charge, its varp, locks, `delayEntity`,
`replaceSlot`, the item plugin and listener) and `Projectile.transform` of
a switching attack; runtime NPC construction from a class body,
`AbstractNPC` subclass `init` of a dragon or an unregistered class at
runtime; combat's services without a port:
`Permadeath.permadeath`, equipment plugins' `fireEvent("unequip")`
and item plugins' `getDeathItem` in a death, the specials' services without a port (`Repository.findNPC`
for Chainhit's door supports, the anonymous RSTimers of Hamstring and
Phantom strike, `Clocks.STUN`, Shove's dumb path and `addPath`, a player's
`sendChat`, prayer points of an NPC), `BoltEffect` overrides other than DIAMOND, the duel
arena's ammunition list,
`EnchantedJewellery.RING_OF_LIFE`, `settings.updateRunEnergy` from combat
and `Player.fullRestore`, `sendDialogue` from prayer, `Player.sendChat`
(force chat on a player, Vengeance), the safespot rule's `Pathfinder.find`/
`walk`/`moveStep`, item
plugins' `createDrop`/`getItem`, loot share (clan, points,
`Communication.isLootShare`), `GrandExchange.getRecommendedPrice` in a drop,
`AIRepository.addItem`, `KillerwattBehavior.aggressUponKillerwatt`, NPC
chunk moves, the return pulse and `removeRenderableNPC` outside the NPC
tick.

The spell effects (`fireEffect` of BindSpell, CurseSpells, GodSpells,
TeleblockSpell and the ancient IceSpells, BloodSpells, ShadowSpells,
SmokeSpells and MiasmicSpells) run through `spells::effects`
(docs/spells.md), ported from the pinned classes without a JVM corpus:
`SpellHost` answers its services from the action locks (the binds'
movement lock), the walking queue, the native Skills of a player or the
levels and lifepoints of an NPC's row (drains, Shadow's Attack, Blood's
heal), the MAGIC handler's `isAccurateImpact`, the prayers, the timer
managers of a player or an NPC (`registerTimer(spawnTimer(...))` for
Teleblock, Frozen and Miasmic) and `applyPoison`. The ancient spells'
multi-target `getTargets` answers through `findMultihitTargets`
(`special_attacks::multihit`). Two limits: an NPC's prayer points are not
kept in its row, so Saradomin Strike's `decrementPrayerPoints` of an NPC is
a named skip; and a player reaches the ancient book here only from a save
that is on it with Desert Treasure complete, because the login puts a
character without it back on the standard book (`hasRequirement` over the
save's stages, docs/quests.md) and neither the altar nor `::spellbook` is ported,
so the ancient effects are exercised in process only
(`live_spell_effects`), never from a client. Teleblock on a player is
covered by the recording-host test only.

NPC casters cast their `DefaultCombatSpell` or modern autocast spell
(docs/spells.md, "NPC casters"; live_world `npcmagic`).

Spells and teleports refused by name (`magic.rs`): the
(every non-combat `MagicSpell` plugin is bound: AncientTeleportPlugin,
live_world `ancientteleports`, and TeleotherSpells, live_world
`teleother`); in `magic_plugins.rs`,
`PlayerMonitor.log`, the Mage Training Arena's parts without the arena
installed (with it, the Enchantment Chamber's shapes and points and the
theatre statue's move are bound, docs/mta.md), Ahab's dialogue and the bounty services after the extension; in
`modern_spells.rs`, a listener's
movement pulse to a node other than scenery, a player or an NPC (every LunarListeners body
is bound; MTAListeners' playground alchemy is bound, live_world `mtaalchemy`); NPC Contact's Bert
(`BertNPCContactDialogueFile`: The Hand in the Sand and `ServerStore`) and Larry
(`LarryHandler`: Penguin Hide and Seek's `PenguinManager`), refused before the
spell's lambda takes the runes; a combat spell cast on
an item, a ground item or scenery; familiar specials;
`playAudio` with a location; the spell classes' `openTab`, `setVarbit`,
`setComponentVisibility` and `setAttackStyle`.

The Mage Training Arena's dialogues are content ports (docs/mta-dialogues.md): the Entrance, Rewards, Alchemy,
Enchantment and Graveyard Guardians and the charmed warriors are live (live_world `entranceguar`, `rewardsguard`,
`alchemyguard`, `enchantguard`, `graveguard`, `charmedwarri`); the Rewards Guardian's trade opens the bound shop (docs/mta.md). The Telekinetic and Maze Guardians'
and the progress hat's dialogues are live too (live_world `mtatheatre`, `mtahat`; the Maze Guardian without a scenario, docs/mta-dialogues.md).

## Verification

```powershell
cargo test -p rs09-server --test live_world
```

`crates/server/tests/live_world.rs` (needs `assets/cache` and the template;
prints SKIPPED without them) starts the world in-process as `--world` does,
behind `runtime::Service`, and drives headless TCP clients built from the
native protocol code (`rs09_net::login::LoginPeer`, the game frame decoder,
the client-side player and NPC update decoders):

- `traceone` (new) logs in: reply 2, index 1, the rebuild (162) and player
  updates. Its login tick is compared with the world-trace new-character
  login tick: of the original's 394 entries after the reply, 46 come from
  calls answered as not ported (pinned by marker and count:
  FriendsListInterface 2, QuestRepository 44: the
  content classes' `getConfig` and `updateVarps` overrides; its other 60
  entries, the points varp and 59 configs, are native and kept when equal,
  byte for byte, to the next native entry; `FamiliarManager.login`'s three
  varbits are native and compared; CropCircleController.login's message
  is native, compared up to the circle's name, which each world draws at
  random); the
  231 entries before `reinitVarps` are equal in order, 185 byte for byte
  (LoginValidationPlugin's "Your debug mode is toggled to true." and
  MusicPlayer.play's track name with the " (62)" debug mode adds are now
  native) and 46 counter-carrying interface packets by opcode and length
  (the skipped calls' packets advance the original's interface packet
  counter); `reinitVarps`' 105 native varps are all among the original's
  116 except one a skipped quest override changes (The Golem's 437; 442, which
  Haunted Mine's updateVarps sets after Desert Treasure's, is native since Haunted Mine is ported); nothing
  else follows. The weapon tab (24 entries), the
  flashing icons, the emote refresh, the music player and the region move
  with its music zone are now in the compared entries.
- A walk three tiles east: three steps in the player updates, the client's
  position reaches the target.
- NPC updates (32) arrive and add NPCs within 15 tiles of the player.
- The weapon tab's button 3 (interface 92) sends the attack style varp 43 = 1;
  the music tab's loop button (187, 11) sends varp 19 = 1; the emote tab's
  YES (464, 2) shows animation 855 in the player update.
- `tracetwo` logs in (index 2): each client sees the other added, with the
  appearance block.
- `tracetwo` closes its connection: `traceone` sees it removed; `traceone`
  closes.
- Both saves are in `<saves>/players`, parse with
  `player::save::parser::parse_text`, and `traceone`'s location is where it
  walked; `traceone` logs in again from its save (the native parser) at
  that location.
- `traceone` uses the first option of its nearest NPC (`processNpcAction`).
  A "Talk-to" goes through the native InteractionListeners (NPCTalkListener's
  catch-all, the movement pulse and its arrival): the player walks to the
  NPC and `dialogueInterpreter.open(npc.id, npc)` finds no content dialogue
  registered. Any other first option is the NPC's InteractPlugin with the
  legacy walk and arrival: "Nothing interesting happens." (no content
  handler).
- `groundone` (a save made from `traceone`'s, placed on the start-up's bowl
  spawn 1923 at 3208,3214 with a bronze dagger 1205 in slot 0) sees the
  spawn in its chunk synchronisation, takes it (opcode 66: the item enters
  the inventory, the spawn leaves the ground, sound 2582), drops it (opcode
  135: DropListener, the item leaves the inventory and lies on the ground,
  sound 2739; `groundtwo`, logged in next to it, does not see the private
  item), takes it back after the `droppedItem` deadline (the drop/pickup round
  trip over TCP), wields the dagger (opcode 55: equipment slot 3, inventory
  slot 0 empty) and `groundtwo` sees the weapon slot in `groundone`'s
  appearance block; item and NPC examines answer with their texts.
- `wildone` (a save in the wilderness north of Edgeville's ditch) enters
  WildernessZone at login: overlay 381 opens and its level line reads
  "Level: 1" (SkullManager.setLevel).
- `groundone` moves the bowl to inventory slot 5 (opcode 231,
  `processSlotSwitch`) and uses the dagger on it (opcode 27,
  `processUseWith`: no listener, plugin or UseWithHandler takes it):
  "Nothing interesting happens." a tick later (`runUnhandledAction`).
- `useone` (a save south of Lumbridge's general store) uses a bronze dagger
  on the shop keeper (opcode 115) and `usetwo` (two tiles south of the ladder
  36768) uses one on the ladder (opcode 134), and `usethree` uses one on
  `usefour` (opcode 248): `processUseWith` finds no
  listener, plugin or UseWithHandler, so `UseWithHandler.run`'s
  MovementPulse walks each next to the node and "Nothing interesting
  happens." arrives only then (the ladder is not climbed).
- `usefill` (a save north of the fountain 36781 in Lumbridge castle's
  courtyard, two buckets and a jug) uses a bucket on the fountain (opcode
  134): `InteractionListeners.run` finds WaterSourceListener's row, the walk
  arrives and the fill pulse fills one bucket a tick ("You fill the
  bucket." twice, two buckets of water 1929 in the inventory container);
  the jug is untouched until it is used itself ("You fill the jug.", 1937).
  `usewell` uses a jug on the well 884 west of the castle: "If I drop my
  jug down there, I don't think I'm likely to get it back." and the jug
  stays. `usedog` uses bones on a stray dog (5917) in Varrock (opcode 115):
  "You feed the stray dog your bones." and the bones leave the inventory.
  `usecider` (a save in the Seers' Village pub with five ciders) uses each
  on a patron (NPC ids 1 to 5): "Ah, a glass of cider, Don't mind if I
  do!", Continue, "Thanks!" with the cider gone, Continue; after the fifth
  "Achievement Diary has been updated.". Cider outside the pub is not
  exercised through a socket.
  The sand pits, the hay bales, the hat stand, the Falador pump's diary
  task, the sheepdog and the dog's chat and animation are not exercised
  through a socket.
- `usecook` (a save east of the fire 5631 west of Lumbridge, tutorial
  complete, a bowl of water, cooked meat and three raw shrimps) uses each on
  the fire: the bowl becomes a bowl of hot water (4456) and the cooked meat
  burnt meat (2146, "You deliberately burn the perfectly good piece of
  meat."), neither with a roll; the shrimps open the chatbox 307 (its text
  names "Raw shrimps"), ContinueOption 307:3 ("All": the interpreter hands
  the file button 2) cooks the three, one every four ticks after the first,
  each "You manage to cook some shrimps." or "You accidentally burn some
  shrimps." by its roll, and a cooked one raises the client's cooking
  experience; the save starts three experience short of level 2, so the
  first cooked shrimp runs `LevelUp.levelup` ("You've just advanced a
  Cooking level! You have reached level 2."). A
  range, the sinew options, Cook-X, pies, pizzas, spits, the gauntlets and
  the level refusal are not exercised through a socket.
- `usechest` (a save upstairs in the Blue Moon Inn with the chest key 432)
  uses the key on the chest 2079 at 3219,3396,1 (opcode 134): the key
  becomes the pirate message 433 with the listener's three messages, a
  chunk update batch (230) deletes the chest and adds 2080, and three ticks
  later a second one adds 2079 again (`SceneryBuilder.replace`'s restore
  pulse on the world's runner).
- `usesmelt` (a save beside the Al Kharid furnace 11666 at 3272,3185 with
  two copper and two tin ores) uses a tin ore on the furnace (opcode 134):
  the chatbox 311 opens, its button 16 (bronze, 1) smelts a bar after five
  ticks ("You place the required ores and attempt to create a bar of
  Bronze.", "You retrieve a bar of bronze."); the furnace's second option
  ("Smelt", opcode 194) opens the chatbox again and button 15 (bronze, 5)
  smelts the second bar and stops with "You do not have the required ores
  to make this bar.". Iron's roll, the ring of forging, Smelt-X, the level
  refusal, the diaries and the Varrock armour are not exercised through a
  socket.
- `usesmith` (a save in the west Varrock smithy with a hammer and three
  bronze bars) uses a bar on the anvil 2783 at 3188,3424 (opcode 134): the
  interface 300 opens with "Bronze Smithing" and a white "Dagger"; its
  button 24 (dagger, 1) smiths a dagger ("You hammer the bronze and make a
  bronze dagger."); a second use and button 23 (dagger, 5) smiths the two
  bars left, the amount becoming the bar count. The item models of the
  interface (client script 150 and its containers) are sent but not
  asserted; Make-X, the other metals, the refusals and the diaries are not
  exercised through a socket.
- `usesap` (a save beside the tree 1278 at 3225,3232 with a knife, a
  bucket and a herring) uses the herring on the tree ("This is not the
  mightiest tree in the forest."), then the knife: two ticks after the
  arrival the bucket is a bucket of sap (4687) with its message. The sap's
  fourth option "Empty" (opcode 161) puts a bucket back in the same slot.
  `usepoison` (a save by the Draynor Manor fountain 153 at 3087,3334 with
  two poisoned fish food) uses one on the fountain: the three lines in
  order and one food gone; the second use answers "The piranhas are dead
  already." and keeps the food, and the save holds `piranhas-killed`.
  `usecheese` (a save by the Falador hairdresser's treadmill 11677 at
  2948,3380 with a cheese) uses it on the treadmill: three ticks later the
  cheese is gone with its message and the Falador diary's task line, and no
  "Nothing interesting happens.". `usecoal` (a save by the Seers' Village
  coal truck 2114 at 2696,3504 with three coal) reads "Investigate" (0
  coal), uses one coal on the truck (all three go in), reads 3 coal, takes
  them back with "Remove-coal", reads "The coal truck is empty.", deposits
  again, and the save holds `coal-truck-inventory`. The truck's fill at
  120 and its diary task are not exercised through a socket. `usecrate` (a
  save beside Luthas' crate 2072 at 2943,3151 with `luthasTask` set, three
  bananas and a Karamjan rum) searches the empty crate, packs one banana
  (its dialogue), reads "The crate has 1 banana inside.", fills the other
  two and stashes the rum; the save's GlobalData holds 3 bananas and the
  save holds `stashed-rum`. `userope` (a save by the dark hole 5947 at
  3169,3172 with two ropes) ties one (the item dialogue), is told a rope
  is already tied for the second, and the save's GlobalData holds
  `lumbridgeRope`. The crate without the task, a full crate and the rum
  stashed twice are not exercised through a socket. The knife without a bucket, the herring
  on a door and the God Wars rope are not exercised through a socket.
- `usechop` (a save by the tree 1276 at 3226,3248 with a bronze axe) uses
  the axe on the tree: "You swing your axe at the tree...", then, on a
  successful roll (one every four ticks), "You get some logs.", one log
  (1511) and 25 Woodcutting experience; the tree falls, so no second log
  comes in the next eight seconds. The stump's object update and its
  respawn, the level and full-inventory refusals, the other trees and axes
  and a second player's sound are not asserted through a socket.
- `chopdown` (the `gather` scenario: a save by the tree 1278 at 3225,3232
  with a bronze axe) takes the tree's "Chop down" option (opcode 254):
  WoodcuttingListener's interaction script says "You swing your axe at
  the tree..." (twice when the script first runs within its distance of
  the walk's end and restarts after the step, as the processor's rules
  have it), rolls every three ticks, gives one log and 25 Woodcutting
  experience, and clears itself when the tree falls: nothing more is said
  or given in the next eight seconds. The branch trees' queued script, a
  walk away during the script, the level, axe and full-inventory refusals,
  a second player and the stump's update are not asserted through a
  socket.
- `minerock` (the same scenario: a save in the Lumbridge swamp mine at
  3226,3146 with a bronze pickaxe) takes the tin rock 11933's "Prospect"
  option (opcode 194): ProspectListener says "You examine the rock for
  ores..." and, three ticks later, "This rock contains tin ore.". Then
  "Mine" (opcode 254): MiningListener's interaction script says "You swing
  your pickaxe at the rock.", rolls every four ticks, gives one tin ore
  (438) and 17.5 Mining experience with "You manage to mine some tin.",
  and ends when the rock is replaced by its empty object: nothing more is
  said or given in the next eight seconds. The gem rocks' table, essence,
  granite and sandstone, the bracelet of clay, the Varrock armour, the
  star bonus, the bonus gem, perfect gold, the level, pickaxe and
  full-inventory refusals and the empty rock's update and respawn are not
  asserted through a socket.
- `netfish` (the same scenario: a save at Draynor, 3088,3228, with a small
  fishing net) takes a fishing spot 316's "Net" option (opcode 78):
  FishingListener's interaction script walks it next to the spot, says
  "You cast out your net...", rolls every five ticks, gives raw shrimps
  (317) and 10 Fishing experience with "You catch some shrimps.", and
  keeps running: a second catch comes without another click. Bait and its
  removal, the other options and spots, the big-net extras, barehand
  fishing, the level, tool, bait and full-inventory refusals and the
  script's end when the player walks away are not asserted through a
  socket.
- `movespot` (the same scenario: a save in the Fishing Guild, 2598,3418)
  sees a fishing spot (326, 333 or 334) standing off every spawn tile of
  the guild, inside the guild's spot tiles: FishingNPC moved it on the
  first tick its region was active. The later moves (every 200 to 389
  ticks), the occupied-tile case, a script's end when its spot moves away
  and the other areas are not asserted through a socket.
- `barbfish` (the same scenario: a save at 2505,3495 below the Baxtorian
  Falls with a barbarian rod, 50 feathers and a knife, at Fishing 48,
  Agility 15 and Strength 15) sees SpotManager's fishing spots (2722)
  only on SpotManager's locations, takes the nearest one's "Use-rod"
  (opcode 78): "You cast out your line...", "You attempt to catch a
  fish.", then BarbFishingPulse catches a leaping trout (11328) with
  "You catch a leaping trout.", one feather gone and experience added to
  Fishing, Agility and Strength (each reads 175 afterwards: the save has
  not completed the tutorial, so `Skills.addExperience` caps it). The knife used on the trout runs FishCuttingPulse:
  the trout goes, with one of its three outcomes' messages (roe always
  comes with Cooking experience, offcuts only with roe). The salmon and
  sturgeon, the other baits, the requirement refusals, the full
  inventory, a spot's move when its time to live ends and the bed's
  "search" are not asserted through a socket.
- `usemilk` (a save beside the dairy cow 8689 at 3252,3275 with two
  buckets) uses the cow's first option (opcode 254): eight ticks later
  "You milk the cow." and a bucket of milk (1927). It then uses the other
  bucket on the cow (opcode 134): the BucketHandler's pulse takes the first
  one's place (the debug line names "Handler=BucketHandler"), and eight
  ticks later the second bucket is milk. `nomilk`, run after it (a save
  with an empty inventory beside the same cow, Gillie Groats 3807 in
  view), uses the cow's first option without a bucket or a pail:
  `open(3807, true, true)` opens the ported GillieGroatsDialogue's milking
  lesson, which is walked line by line to the Continue that closes it, and
  nothing is milked. "steal-cowbell" (dialogue 70099, the core's SimpleDialoguePlugin)
  is not exercised through a socket.
- `climbone` (a save south of the ladder 36768 at 3229,3213 east of
  Lumbridge castle) uses Climb-up (opcode 254): `processSceneryAction`, the
  legacy walk and arrival, the global handlers' LadderManagingPlugin and
  `ClimbActionHandler` (lock, the one-tick pulse, the teleport location);
  the client's plane becomes 1.
- `ifaceone` (a save in Lumbridge with a bronze dagger) clicks worn
  items' "Show equipment stats" (387:55): 667's onOpen opens the single tab
  670 (its onOpen's script 150 with key 93) and sends the bonus texts
  ("Attack bonus" at 667:34, "Stab: ..." at 667:36) before 667's own
  interface packet (script 150 and the texts come before 667's open);
  Close (184) runs 667's onClose, which closes 670 (149 to child 80 or 76)
  before 667 itself closes (child 11 or 6). "Items kept on death"
  (387:52): its onOpen's script 118 comes before 102's open. The
  settings tab's 261:16 and 261:18 open 742 and 743 and Close closes each;
  the stats tab's Attack (320:125) opens the skill guide 499 and sends
  varp 965 = 1. DISPLAY_UPDATE (243) with window mode 1 and then 2 (the
  graphics options' display modes) each send the tabs again, then 751 and
  752; the mode the client already has sends nothing.
- `ifacefight` (full hitpoints, next to the Lumbridge swamp's giant rats)
  attacks the nearest giant rat itself, then opens the equipment stats; the
  fight's next swing (`CombatPulse.setCombatFlags` closes the attacking
  player's interfaces, and a victim player's) closes them through the
  world's context and runs 667's onClose (670 closed, then 667). It used to
  wait for an aggressive rat, which made it depend on the aggression roll,
  and looked for the close only in frames after the open's batch, so a
  swing in the tick that opened 667 went unseen.
- `stairup`, `stairdown`, `stairleave` and `stairwalk` (saves on Lumbridge castle's
  middle floor at 3206,3229,1) use the north staircase 36777's first
  option, Climb (opcode 254 at 3204,3229): ClimbActionHandler finds a
  staircase above and below, sends the options (chatbox 228: "What would
  you like to do?", "Climb Up.", "Climb Down.") and sets ClimbDialogue.
  Continue (132) on 228:2 takes `stairup` to 3206,3229,2, on 228:3 takes
  `stairdown` to 3206,3229,0 (`ClimbDialogue.handle`: lock, the one-tick
  pulse, `end()`: the options closed, 149 to child 12, and script 101 for
  chatbox 137). `stairleave` clicks the settings tab's 261:16 instead:
  IfAction closes the dialogue first (the same close and script 101),
  then 742 opens. `stairwalk` walks to 3206,3226,1 instead:
  `processWalkPacket` closes the options chatbox (228's definition is not
  walkable) and the dialogue (the same close and script 101), then walks.
  For each, a later Continue on 228:2 moves nothing, runs
  no second `end()` (no chatbox close followed by script 101) and offers
  no options again: the dialogue is cleared. The landing tiles are the native ClimbActionHandler
  over the cache (the library is global-handlers-oracle's), not a JVM run
  of this staircase.
- `healone` (a save with 5 of its 10 hitpoints) regains one hitpoint about
  100 ticks after login (SkillRestore from `addAutoTimers`; the client's
  hitpoints skill packet goes from 5 to 6; measured 61.3 to 61.9 s); it runs
  beside the other scenarios and sends PING (93) every five seconds.
- `fightone` (a save in the Lumbridge chicken pen at 3232,3294 with attack
  and strength 40) toggles Thick Skin on the prayer tab (IfAction on
  271:5, the global handlers' PrayerTabInterface over `world::prayer`: varp
  83 = 1), then uses Attack (NPC option 2, opcode 3) on the nearest chicken
  (41 or 1017; a chicken the fence keeps out of reach times the combat pulse
  out, and the next is tried): AttackListener, the combat pulse, the melee
  swing, the impact pulse and `ImpactHandler`; the hit marks are read back
  from the NPC update's mask blocks (the RT4 client's reader in
  `rs09_protocol::game::npcs`), the chicken dies (DeathTask) and the tile it
  last stood on holds its drop (bones 526 and raw chicken 2138, through
  `NPCDropTables` and the ground manager); hitpoints experience rises above
  1154.
- `ratbait` (a save next to the Lumbridge swamp's giant rats, 86, aggressive;
  the save sets `allow_admin_aggression`, as the test accounts are
  administrators) is selected by `AggressiveHandler.selectTarget`, and the
  rat's hit mark arrives in its own player update (a miss: the character has
  not completed the tutorial, so `handleImpact` queues MISS).
- `blockone` (a save by the same rats wielding a bronze dagger, 1205, with
  a wooden shield, 1171, in its inventory) blocks a rat's hit with 378, the
  dagger's configured `defence_anim`, in its own mask block before the hit
  mark (never the Properties default 404); after it wields the shield the
  next block is 1156, the original's fallback for a shield with no
  `defence_anim`. `Properties.updateDefenceAnimation` runs from the
  EquipmentListener's refresh (login) and update (a weapon or shield slot),
  and the impact's `visualizeImpact` reads the field it set.
- `deathone` (a save next to the giant rats with one hitpoint, `tutorial:complete`
  and `allow_admin_aggression`) passes the lobby (the welcome screen with
  `LastLoginInfo` 164; IfAction 378:140 runs `configureGameWorld` a tick
  later), is killed by a rat (the death task, `Player.commenceDeath`,
  `Player.finalizeDeath`): "Oh dear, you are dead!" exactly once, the death
  screen 153, hitpoints restored to 10, respawned at the home location
  (3222,3218); an administrator keeps its items (no grave, no drop).
- `graveone` (an account registered in the world's account storage as a
  regular player before its first login, one hitpoint, `tutorial:complete`,
  six items) is killed by a giant rat: three items are kept, and the other
  three with the bones lie on its death tile, private to it (its ground
  item list shows them; `gravewatch`, standing nearby, does not); it reads
  "Because of your current gravestone, you have 2 minutes to get your items
  back." (colourized), gets the HintIcon packet (217, slot 0, an NPC
  target) from `Grave.tick`, and `gravewatch` sees the grave NPC (6565,
  MEM_PLAQUE) added. Against a running server (no account storage in
  reach) the scenario prints SKIPPED.
- `ratone` (Witch's Potion at stage 10 in its save) kills a rat (47, a
  `RatNPC` of the start-up) west of Draynor: RatNPC's `finalizeDeath` after
  the base death drops the rat tail (300) on the rat's tile.
- `dragonone` (Hitpoints, Defence, Attack and Strength 99) attacks a green
  dragon in the west wilderness (2982,3618): its MultiSwingHandler picks the
  dragonfire and the player reads "You are horribly burnt by the fiery
  breath." (`calculateDragonfireMaxHit`).
- `rangeone` (a shortbow 841 and 100 bronze arrows 882 worn, Ranged 40) shoots
  a chicken: the range swing, the arrow's projectile in the chunk update
  (opcode 16 in 230, target the chicken's index + 1), `useAmmo` (99 arrows
  left) and the hit mark.
- `specone` (a dragon dagger 1215 worn, Attack 60) turns the special bar on
  (the weapon tab's special bar button: varp 301 = 1) and attacks a chicken:
  Puncture (registered at boot) drains 25 energy (varp 300 = 750) and turns
  the bar off (varp 301 = 0).
- `bankone` (in front of Draynor bank's middle booth, a bronze dagger)
  talks to the banker behind it (494; NPC option 1): BankerNPC's "talk-to"
  listener with its destination override (the tile beyond the booth), the
  walk, the arrival, `DialogueLabeller.open` and the banker conversation:
  "Good day, would you like to access your bank account?" in chatbox 241;
  Continue (132) shows the options; the "access" option's component is
  answered and the player speaks it; Continue opens the bank (762). A
  deposit (155 on 763:0, slot 0) moves the dagger to the bank container
  (95), a withdraw (155 on 762:73) brings it back, Close (184) runs the
  captured BankClose (script 571). The banker's Bank option (3) then opens
  the bank directly (`BankerNPC.attemptBank`).
- `boothone` (two tiles east of Draynor's booth 2213 at 3091,3243, a bronze
  dagger) uses Use-quickly (194): the interaction script walks it to a
  cardinal neighbour and opens the bank (762); it deposits and withdraws
  the dagger. `chestone` (two tiles west of Castle Wars' chest 4483) uses
  the chest's Use (254): the bank opens and it deposits the dagger.
  `depositone` (Draynor bank, a dagger and 50 coins) uses the deposit box
  9398 (254): interface 11 with the inventory rendered under a
  generateItems key; Deposit-1 (155 on 11:15) and Deposit-All (199) move
  both to the bank; Close (184) runs the box's close event (the default
  tabs, 149, again); the booth then shows both in the bank. The box's
  title (11:12) is asserted, each deposit's redraw is a new generateItems
  key without the deposited item, and Deposit-X (234, 20 coins) redraws
  through its after body. `bankrefusals`: an ultimate ironman gets "You
  can't do that as an Ironman." at the booth, the box and the chest and
  none opens; a character with an active bank PIN gets its bank, as
  `BankContainer.open` skips the PIN in a development world and the test
  world has `dev = true` (the PIN entry refusal is not reached by the
  test); a player who walks away before reaching the booth
  gets no bank; Report Abuse (751:27) does not open 553.
- `shopone` (Lumbridge's general store, 100 coins, a bronze dagger) uses
  Trade on the shop keeper (520): Shops' NPC listener and destination
  override, `Shop.openFor` (620 with the side tab 621, the title text).
  Buy-1 (196 on 620:23) buys a pot (1931) for a coin; Value (155 on 621:0)
  and Sell-1 (196) sell the dagger into the store's player stock for 4
  coins; after switching back to the main stock (620:25), Buy-X (234)
  sends the amount prompt and the answer (INPUT_INT 23: 2) buys two more
  pots through `RunScript.processInput` and `shop::run_amount`.
- `tradeone` (a bronze dagger) and `tradetwo`: Trade with (player option
  3) from one sends "Sending a trade offer..." and the other reads
  "tradeone:tradereq:"; the other's Trade with accepts and both get the
  trade screen (335, side tab 336); the dagger is offered (155 on 336:0),
  both accept (335:16), the second screen (334) opens, both accept
  (334:20) and the dagger is in `tradetwo`'s inventory.
- `followone` uses Follow (player option 2) on `followtwo`: the bound
  FollowOptionPlugin, the walk to the player and the follow pulse; when
  `followtwo` walks six tiles west, `followone` ends beside it.
- `eatone` (4 of 10 hitpoints, shrimps 315, a strength potion (4) 113)
  eats the shrimps (ITEM option 1): "You eat the shrimps.", "It heals some
  health.", hitpoints 7, animation 829; it drinks the potion: "You drink
  some of your strength potion.", a three-dose potion (115) in the slot,
  Strength raised, and two ticks later "You have 3 doses of potion left.".
- `mageone` (magic 40, the tutorial complete, 100 air and mind runes) casts
  Wind Strike (192, button 1) on the nearest chicken with the spell-on-NPC
  packet (239): the spell's projectile (91) toward it, its hit mark, one
  air and one mind rune gone and magic experience added.
- `teleone` (magic 40, the tutorial complete, a fire, three air and a law
  rune) presses Varrock Teleport on the magic tab (192:15): it arrives at
  (3213,3424) four ticks later, the runes are gone and 35 experience is
  added; a second press after the magic delay gets "You don't have enough
  law runes to cast this spell." (`hasRunes` walks its cost map in Java
  HashMap order) and no teleport.
- `hexone` (magic 99, water, earth, body and nature runes) casts Confuse
  (192, button 2) on a chicken: projectile 103, a body, three water and two
  earth runes gone and exactly 13 experience; then Bind (button 12):
  projectile 178, and a second Bind inside `entangleDelay` gets "You have
  recently cast a binding spell." and takes no runes. `godone` (a Guthix
  staff worn, a hundred saved casts) casts Claws of Guthix (button 42): the
  swing reaches its hit mark through `GodSpells.fireEffect`, with its runes
  and experience. The scenario is `effects`.
- `lookone` (saved female, body colours 5/3/7/2/4, 40 Attack, Strength and
  Defence, a bronze two-handed sword 1307) and `looktwo`: `looktwo` reads
  `lookone`'s appearance block with the gender bit, the body slots of the
  saved looks, the colours, the name, combat level 38 twice and no
  wilderness level, render animation 1426; `lookone` receives the same
  block for itself. `lookone` wields the sword: the weapon slot is worn and
  the render animation is 124 (`Appearance.setAnimations`).
- `reconone` walks two tiles and its socket is dropped; it logs in again
  with the reconnect operation (18) until admitted (AlreadyOnline while the
  old player is in the repository; 4 such replies and 1.8 s in the measured
  run), is rebuilt where it stood, receives its own appearance block, and
  walks; `recontwo`, online throughout, sees it return with its appearance.
- `RS09_LIVE_SCENARIOS=goblins` (opt-in, not in the full run) is a probe
  for the test-world kit's one unexplained stall: the kit's goblin
  character (attack, strength and defence 20, a bronze sword, east of
  Lumbridge castle) fights `RS09_LIVE_FIGHTS` goblins (default 20) in a row
  and fails, with both positions and the hit history, if a fight sees no
  hit mark on either side for 30 seconds while the goblin is still shown.
  It found the stall on its fifteenth fight (the player and the goblin on
  one tile; a 60-fight run saw none), which `sametile` now reproduces.
- `tileone` (the goblin probe's character with attack and strength 1)
  `::tele`s onto the tile of the goblin it fights, up to 25 times; it fails
  if the two stay on one tile with no hit mark for 30 seconds. With the
  former simplified chase both stepped out onto the same tile together
  every tick and it failed on its second try; with `world::combat_chase`
  (the original's wait rule and inside-the-victim border step) they part
  within a step or two.
- `moveone` (the goblin probe's character) attacks a goblin it has just
  seen step, five times (each goblin killed before the next), and must hit
  it within `d + 10 + 4` ticks of the click (`d` the Chebyshev distance;
  one wander walk is at most 10 tiles, both walk a tile a tick; 4 for the
  packet's tick, the swing, melee's impact and a tick of slack). It records
  the (player, goblin) trail per tick. Before this round's chase change it
  passed too (5 of 5): it bounds the approach, it does not reproduce the
  reported circling.
- `chaseone` is attacked by a giant rat, walks four tiles away and attacks
  it back (each chases the other), three times; a hit mark on either side
  must follow within `d + 4 + 4` ticks (the rat in reach within `d` ticks
  while the wait rule holds the player, its speed 4, the same 4). It also
  passed before the chase change; it is a bound, not a reproduction.
- `RS09_LIVE_COMBAT_ONLY` runs only the combat scenarios (fight, aggression,
  block, sametile, moving, mutual, death, grave, subclass, dragon, ranged, magic, special) after the first
  character's save (a shortcut while working on combat);
  `RS09_LIVE_SCENARIOS=a,b` runs only the named ones.
- At least ten ticks, a mean interval between 590 and 700 ms.

`running_server_scenario` (ignored) drives the same client against a
running `rs09-server --world` (`RS09_LIVE_ADDRESS`, `RS09_LIVE_SAVES`).

Measured (2026-11-26, this machine, with the eighth round installed as
well: dialogue, the banker, the bank, shops, trade, follow, eating):
in-process debug test 300 ticks, mean work 32.69 ms, maximum 1,063.55 ms
(the first login: lazy definition loading in a debug build), mean interval
604.8 ms, 36 saves written (189.0 s). Release binary (`rs09-server
--world`, start-up 892 ms, 13,709 NPCs joined), the ignored scenario
against it (144.4 s, every step above but the grave, which needs the
in-process account storage), then idle: 599 ticks, mean work 6.95 ms,
maximum 147.86 ms, mean interval 600.3 ms (`Shops.tick` over the 245
shops runs every tick).
The world-login, tick-driver and world-trace comparisons of the libraries
are unchanged (their tests bind the same libraries with replayed
stand-ins); this test checks the production binding end to end.

## Commands under `dev = true`

The shipped development configuration has `dev = true`, and
`Command.attemptHandling` lets every player run every command in dev mode,
as the original does. In the live world that means any connected player
can, on another online player (or an offline account): mute them
(`::mute`, the online account's mute end); give or take their items
(`::giveitem`, `::removeitem`, `::removeitemall`); set any attribute, including a "/save:" key with a value
of the wrong type that a later load or content read fails on
(`::setattribute`); add or remove store credits on any existing account,
online or offline (`::modcr`); set their levels (`::setlevel`); and teleport
them or to them (`::teleto`, `::teletome`). On their own character any
player can also empty or fill their inventory and bank (`::empty`,
`::fillbank`, `::emptybank`) and change the save version
(`::setsaveversion`). Run a world others can
reach with `dev = false`.

## Not covered / still to do

- Content use-with: of the pinned source's 157 listener files that call
  `onUseWith`/`onUseAnyWith`/`onUseWithWildcard` and 36 `UseWithHandler`
  classes, thirty-eight listener classes are installed (above; CookingRewrite
  and the nine of docs/item-on-object.md are ported without a JVM corpus;
  the nineteen cooking recipe classes are docs/cooking-recipes.md).
  Not installed:
  the `UseWithHandler` classes
  other than CowMilkingPlugin's BucketHandler, FurnaceOptionPlugin's
  SmeltUseWithHandler, SmithingPlugin, GrindItemPlugin, HerbTarPlugin,
  AmuletStringingPlugin, ChiselLimestonePlugin, GemCutPlugin,
  SpikyVambraces (docs/crafting-wares.md), JewelleryCraftPlugin
  (docs/crafting-jewellery.md), LeatherCraftPlugin
  (docs/crafting-leather.md), PotteryPlugin and its FireUseHandler
  (docs/crafting-pottery.md), ChocolateBarCutter and MakeStewPlugin
  (docs/cooking-recipes.md)
  (the fifteen handlers in `UseWithHandler.HANDLERS` here; smelting and
  smithing are ported without a JVM corpus, docs/smelting.md and
  docs/smithing.md; the two herblore plugins are docs/herblore-tools.md
  and the three crafting plugins docs/crafting-tools.md),
  the
  enchanted-tablet use-withs of `world::global_items` (the ectophial's
  are installed: docs/global-items.md), and
  everything not ported at all: the cooking package's tutorial branches
  (docs/cooking.md, docs/cooking-recipes.md),
  the rest of `withobject` (AmmoMouldOnFurnace and SpiritShieldBless are
  installed: docs/skill-items.md)
  (CauldronOfThunder, DragonPlatebody; the God Wars hole
  the rope listener's varbit belongs to is not ported either), the rest of
  `withnpc`
  (docs/item-on-npc.md) and the rest of `withitem` (CalquatKeg,
  WatermelonOnSack, HaySackOnSpear, OilFishingRodListener,
  GodswordHiltAttachPlugin, FirelighterPlugin, LavaScalePlugin,
  PoisonedWeaponListeners, ImpJarCreatePlugin and FruitCutting are installed:
  docs/skill-items.md). The two dog listeners and CiderOnForester have
  no JVM corpus (docs/item-on-npc.md). Of `world::gathering` (verified
  by its corpus) the listeners are installed:
  `WoodcuttingSkillPulse`, started by an axe used on a tree;
  WoodcuttingListener, MiningListener and FishingListener, the trees',
  rocks' and fishing spots' own options as interaction scripts of the
  player's ScriptProcessor (`scripts.rs`); and ProspectListener
  (`items/mining.rs`). The fishing spots move between their area's tiles
  (`FishingNPC` and `FishSpots`, `fishing_spots.rs`: the behaviour runs
  with the whole world right before the NPC's tick kernel instead of
  through the start-up's behaviour registry, and there is no JVM corpus
  for it). A forager familiar steps ahead of the player and its passive
  action runs at each roll (docs/summoning.md), the Fist of
  Guthix gloves' charges are taken (docs/fist-of-guthix.md), barehand fishing's Fremennik diary
  task is joined (Otto's conversation sets the training attribute
  barehand fishing needs; no live check catches a fish barehanded), and
  the legacy `FishingPulse` is not installed. Firemaking is installed
  (`items/firemaking.rs`, no JVM corpus, docs/firemaking.md): a tinderbox
  or a bow used with logs in the inventory or on the ground, or the ground
  logs' "light", lights a fire that burns out into ashes. Ground item
  options reach GROUNDITEM `on` listeners (`ground_items.rs`, deferred to
  `Live::ground_listener_run`); ITEM listeners are not asked for a ground
  item's option. Bone burying is installed
  (`items/bones.rs` over `world/bone_burying.rs`, no JVM corpus,
  docs/bone-burying.md): the "bury" option of the 31 `Bones` items digs,
  and a STRONG queued script a tick later empties the slot and rewards
  the prayer experience; `BoneBuryEvent` is dispatched but reaches no
  hook (the jobs, which count it, are not ported), the pyre ship bonus the script reads is granted by the
  pyre ships (docs/pyre-site.md), and the Ectofuntus is not ported. Praying at altars is installed
  (`items/altar.rs` over `world/prayer_altar.rs`, replayed against the
  JVM corpus `fixtures/prayer-altar`, the live binding is not;
  docs/prayer-altar.md): "pray" and "pray-at" of PrayerAltarListener's 87
  altars recharge the prayer points, the two boosted altars give two
  more, Elidinis' statuette also raises hitpoints and the chaos altar 412
  queues its trap teleport; `hasRequirement` answers false, so the tribal
  statue never recharges. The chaos altar 61's "check" is installed
  (live_world `gather`, `praycheck`): it reads Merlin's Crystal's stage,
  and at stage 70 sends the inscription and has its `setQuestStage`
  refused by name because that quest is not registered. Fletching
  logs with a knife is installed (`items/fletching.rs` over
  `world/fletching_logs.rs`, docs/fletching-logs.md; the library is
  replayed against the JVM corpus `fixtures/fletching`, the live binding
  is not):
  LogCraftableListeners opens the make-X SkillDialogueHandler
  (`dialogue_dsl/skill.rs`; SkillDialoguePlugin is registered in the
  dialogue registry at boot, the first plugin there) and
  CraftItemWithLogScript cuts a log every three ticks; the ogre crafts
  read quest stages nothing here advances. Stringing and the three arrow
  assemblies are installed (`items/fletching_assembly.rs` over
  `world/fletching_assembly.rs`, same corpus,
  docs/fletching-assembly.md): StringingListeners and ArrowListeners open
  their one-option and make-sets dialogues and their four scripts run;
  SlayerFlags is not ported, so broad arrows are always refused. Bolts,
  darts, crossbow limbs, gem bolt tips and the mithril grapple are
  installed (`items/fletching_ammo.rs` over `world/fletching_ammo.rs`,
  same corpus, docs/fletching-ammo.md): broad bolts are always refused,
  and darts are refused unless the save already holds Tourist Trap at
  stage 100, which nothing here sets. ZogreFletchingListeners is
  installed (`items/fletching_zogre.rs` over `world/fletching_zogre.rs`,
  same corpus, docs/fletching-ammo.md; live_world `gather`,
  `fletchzogre`): the comp ogre bow's onEquip gate (Zogre Flesh Eaters
  stage 8) and nails on flighted ogre arrows (stage 7, the static
  Fletching level, the ONE_OPTION dialogue and `runTask`'s pulse), the
  stage read through the quest framework. Pickpocketing is installed (`items/pickpocket.rs` over
  `world/thieving_pickpocket.rs`, docs/thieving-pickpocket.md; the
  library is replayed against the JVM corpus `fixtures/thieving`, the
  live binding is not): ThievingListeners' "pickpocket" option rolls the
  18 Pickpockets tables, made on first use; the treasure trail manager
  is not ported, so `hasClue` is answered from the containers; the smooth
  hands perk is its attribute (docs/skillcapes.md). TheDigSiteListeners'
  "steal-from" on the Dig Site workmen is installed alone
  (`items/digsite_pickpocket.rs` over `world/thieving_digsite.rs`, same
  doc and corpus; live_world `digsite`); the class's other listeners (the
  quest) are `world/live/dig_site.rs` (docs/the-dig-site.md; live_world
  `the_dig_site`). Market stalls are
  installed (`items/stalls.rs` over `world/thieving_stall.rs`,
  docs/thieving-stalls.md; the library is replayed against the JVM
  corpus `fixtures/thieving-stalls`, the live binding is not):
  ThievingOptionPlugin's three option names run StallThiefPulse, which
  empties the stall through the cache scene; the Rellekka fur and fish
  stalls ask `isQuestComplete(The Fremennik Trials)` of the save's stage
  (docs/quests.md). Hunter's trap framework is installed
  (`items/hunter.rs` over `world/hunter`, docs/hunter.md; the library is
  replayed against the JVM corpus `fixtures/hunter`, the live binding is
  not): HunterPlugin's options on the trap items and scenery,
  HunterManager as login and logout listener with its tick hook (run
  right after the player's walking call), the trap pulses, the catch
  pulses (after the world runner's other pulses) and HunterNPC's
  `updateLocation`, `getMovementDestination` and `handleDrops`, and
  HuntingItemUseWithHandler on the set traps; trap
  sounds are plain synth sounds. HunterNetPlugin's "catch" (a content NPC
  handler running BNetPulse as a content pulse), HunterItemPlugin
  ("release", a global item option, and "loot" on the jars) and
  ImplingJarListener's "loot" (an InteractionListener, before the option
  handler) are installed; the NPC "dead"/"looting" attributes BNetPulse
  uses are kept in the hunter state and ImplingLoot's tables are made at
  the first loot (the original makes them at the class scan).
  PitfallListeners (`items/pitfall.rs` over `world/hunter/pitfall.rs`:
  its `on` handlers and `setDest` in the InteractionListeners registry,
  the collapse pulses after the catch pulses, PitfallNPC as the beasts'
  NPC class, the jump as `ForceMovement.run`, the attributes in the
  pitfall state) is installed, and so are CommonKebbitEast and
  PolarKebbitHunting (`items/tracking.rs` over `world/hunter/tracking.rs`:
  `SceneryPlugin::Tracking`, the reward pulses after the catch pulses, the
  trails in the tracking state, Kotlin's `random()` on the shared
  generator), and so is falconry (`items/falconry.rs` over
  `world/hunter/falconry.rs`: FalconryActivityPlugin registered through
  ActivityManager with a new instance zone at every start, FalconryPlugin
  as a content NPC handler, its equipment plugin, FalconryCatchPulse as a
  content pulse, the return pulse after the catch pulses and
  PiscFalconryListener's map area; ActivityManager holds only falconry
  and the fishing trawler, another name is refused by name; Matthias's dialogue 5093 is the
  MathiasFlaconryDialogue port, docs/mathias-flaconry-dialogue.md). The impling
  classes (`items/implings.rs`: ImplingController as a tick listener, the
  spawner and impling behaviours' hooks dispatched on the NPC's id,
  ImplingClipper as `dispatch::IMPLING_CLIPPER`; docs/hunter.md) are live;
  Puro Puro's classes (`items/puro.rs`: PuroPuroPlugin's zone, wheat and
  pushThrough, its PuroOptionHandler, CropCircleController with its login
  message, and ImpDefenderBehavior; docs/hunter.md "Live world" lists the
  deviations; ElnockInquisitorDialogue and its exchange interface 540 are a
  content port, docs/elnock-inquisitor-dialogue.md, live_world `elnock` and
  `elnockscroll`)
  and ImpBoxListener (`items/imp_box.rs`: the imp-in-a-box's banking, its
  release interface 478 and ImpBoxDialogueFile over the dialogue_dsl
  labeller) are live; an NPC's `faceLocation`
  (DeadfallSetting.canCatch) is its face mask; a ground trap's "lay" runs
  HunterPlugin from the ground items' option dispatch (deferred to the
  whole world); the magic box's positioned graphic is
  `PacketDispatch.sendPositionedGraphic` (`live/graphics.rs`, shared with
  the telekinetic grab), and HunterNPC's imp teleport (its `tick` and
  `checkImpact` rolls) runs getPathableRandomLocalCoordinate over the live
  pathfinder, `Graphics.send(1119, location)` as a chunk GraphicUpdateFlag
  (`live/graphics.rs`, a `chunk_sync::Flag::Foreign`) and an INSTANT
  teleport (the NPC's teleport location). Thieving chests are
  installed (`items/chests.rs` over `world/thieving_chest.rs`,
  docs/thieving-chests.md; the library is replayed against the JVM
  corpus `fixtures/thieving-chests`, the live binding is not):
  ThievableChestPlugin's "open" and "search for traps" on the six chest
  definitions, the trap pulse as a world pulse, and one respawn tick per
  constant for the whole world. Doors are installed (`items/doors.rs`
  over `world/door_option.rs` and `world/doors.rs`,
  docs/live-world-doors.md; the libraries are replayed against the JVM
  corpus `fixtures/doors`, the live binding is not): DoorManagingPlugin is
  the default of "open", "close", "shut" and "go-through", its
  destination and DoorActionHandler's pulses run over the cache scene,
  and a pair the booted original gives to other content
  (`fixtures/door-claims`, embedded as `world/door_claims.txt`) is
  refused by name instead of opened; a content zone whose `interact`
  takes the scenery first (`ZoneMonitor.interact`, docs/live-world-zones.md)
  refuses it by name, or runs PhasmatysZone's ported bar trapdoor; the three doors' diary tasks are a
  named skip. Lock-picked doors are installed (`items/pick_doors.rs`
  over `world/thieving_door.rs`, docs/thieving-doors.md; the library is
  replayed against the JVM corpus `fixtures/thieving-doors`, the live
  binding is not): PickableDoorHandler's "pick-lock" and "open" on its
  28 door definitions, with `handleAutowalkDoor` over the door binding.
  The Slayer Tower doors and the slayer dungeon entrances are installed
  (`items/slayer_entrances.rs` over `world/slayer_entrances.rs`,
  docs/slayer-entrances.md; the library is replayed against the JVM corpus
  `fixtures/slayer-entrances`, the live binding is not): SlayerTowerPlugin's
  and SlayerPlugin's scenery handlers and SlayerPlugin's eight Bryne dig
  actions (registered; the spade's dig option, SpadeDigOptionPlugin, is
  bound: `Live::spade_dig` and DigSpadeHandler's world pulse in
  `items/everyday.rs`, also running PiratesTreasurePlugin's dig). SlayerTowerZone is not installed.
  The dungeon entrances are installed (`items/dungeon_entrances.rs` over
  `world/dungeon_entrances.rs`, docs/dungeon-entrances.md; the library is
  replayed against the JVM corpus `fixtures/dungeon-entrances`, the live
  binding by live_world `edgeville`, `varrockmanhole`, `swampcaves`,
  `taverleygate`, `kalphite` and `karamja`): EdgevilleNodePlugin's
  handlers (its door's warning 382 is the region access binding's),
  VarrockInteractionListener, LumbridgeSwampHoleListener and
  TaverleyDungeonListeners as listeners, KalphiteEntranceHandler (its rope
  UseWithHandler, climbs and teleport pulse), SanibochPlugin's "pay" (shadowed
  by BrimhavenDungeonListeners' own "pay", which the agility binding installs:
  docs/agility.md, live_world `brimdungeon`) and
  KaramjaListeners (the palm tree's script queued on the player).
  The Wilderness levers are installed (`items/wilderness_levers.rs` over
  `world/wilderness_levers.rs`, docs/wilderness-levers.md; the library is
  replayed against the JVM corpus `fixtures/wilderness-levers`, the live
  binding by live_world `wildernesslevers`): WildernessLeverPlugin with its
  LeverDialogue and pulse, KBDPlugin's levers and ladders, and
  WildernessGateHandler's gate listener and GateDialogue.
  The Lumbridge Swamp Caves' wall beasts are installed (`wall_beast.rs`
  over `world/wall_beast.rs`, docs/wall-beast.md, live_world `wallbeast`):
  WallBeastNTrigger's MapArea zone, its two STRONG scripts (the hole's on
  the NPC's own script queue, run from the NPC's tick for these ids only),
  WallBeastBehavior's onCreation and onDeathFinished, and transformNpc's
  300-tick restore pulse.
  The Yanille Agility Dungeon's listeners are installed by the agility
  binding (`items/agility/yanille_dungeon.rs` over
  `world/yanille_dungeon.rs`, docs/agility.md, live_world
  `yanilledungeon`): its MapZone, the ladders, the rubble, the balancing
  ledges with their failure pulse and the sinister chest;
  SalarinTwistedNPC is not ported.
  The canoes (CanoeListener) are installed by the agility binding
  (`items/agility/canoe.rs` over `world/canoe.rs`, docs/canoe.md, corpus
  `fixtures/canoe`, live_world `canoe`): the stations' options with their
  scripts, the shaping interface 52 with its pulse and the station map 53
  with the ride; an onOpen of 52 or 53 outside the binding's own open is
  refused by name.
  The Ancient Cavern (AncientCavern with WhirlpoolWarningDialogue) is
  installed by the agility binding (`items/agility/ancient_cavern.rs` over
  `world/ancient_cavern.rs`, docs/ancient-cavern.md, corpus
  `fixtures/ancient-cavern`, live_world `ancientcavern`): the whirlpool's
  handler and destination, the zone's log ride and skeleton piles
  (`Decision::Cavern`), the three pulses and the warning file; the log
  overlay's CloseEvent is not installed.
  The region access handlers are installed (`items/region_access.rs` over
  `world/region_access.rs`, docs/region-access.md; the library is replayed
  against the JVM corpus `fixtures/region-access`, the live binding is
  not): TaverlyDungeonPlugin with ArmourSuitNPC, GnomeStrongholdPlugin's
  gate, tree doors and rocks, and GnomeStrongholdLadderListener as the
  PluginInteractionManager step for 1747/1746 (any other such ladder now
  falls through to its option handler instead of being refused),
  WildernessDitchPlugin's "cross" on 23271 with WildernessInterfacePlugin
  on component 382, and KeldagrimOptionHandlers' tunnel entrance and exit
  (5973, 5998, 5014; the GE trapdoor 28094 opens GETrapdoorDialogue and
  KeldagrimCartMethods' cart ride), KeldagrimListeners' doorways, and
  ShantayPassPlugin (the gates, the chest, the jail door, the guard's
  "bribe", its component 565) with ShantayOptionPlugin's "buy-pass"
  and ShantayDialogue/ShantayGuard as native dialogue plugins (the pass
  sale, the jail and its fine, the guard's pass check and walk), and
  CartConductorDialogue (2180-2182, live_world `keldconductor`),
  DwarvenBoatmanDialogue (2205, 2206 and their travel pulses, live_world
  `keldboatman`) and
  RugMerchantDialogue (2291-2294, 2296, 2298, 3020) as a native dialogue
  plugin with its RugMerchantPlugin "travel" and the magic carpet ride (a
  player pulse; its "magic-carpet" logout listener runs at logout;
  live_world `rugmerchant`).
  SmokeDungeon is installed (`items/smoke_dungeon.rs` over
  `world/smoke_dungeon.rs`, docs/smoke-dungeon.md; corpus
  `fixtures/smoke-dungeon`): its zone, its smoke pulse (run among the tick
  listeners) and the well and rope handler.
  DesertZone is installed (`items/desert_zone.rs` over
  `world/desert_zone.rs`, docs/desert-zone.md; corpus
  `fixtures/desert-zone`): its zone with the ten exceptions and its heat
  pulse (run among the tick listeners after SmokeDungeon's; live_world
  `desertheat`).
  Fishing Trawler is installed (`items/fishing_trawler.rs` over
  `world/fishing_trawler.rs`, docs/fishing-trawler.md "Live world"; the
  library is replayed against `fixtures/fishing-trawler`, the live binding
  is not): the waiting boat, the sessions on copies of regions 8011 and
  7755, the eight listeners, NetLootDialogue, NetRepairDialogue, the
  "ft-logout" listener and `::rolltrawlerloot` (live_world `trawler`, a
  whole game). The Mage Arena is installed (`items/mage_arena.rs` over
  `world/mage_arena.rs`, docs/mage-arena.md "Live world"; the library is
  replayed against `fixtures/mage-arena`, the live binding is not):
  MageArenaPlugin's statues, pools and capes, the "mage arena" zone, the
  three dialogues and the Kolodion fight (KolodionSession, KolodionNPC with
  its swing handler); MageArenaNPC is not bound (live_world `magearena`).
  Pest Control's game is installed (`items/pest_control_game.rs` over
  `world/pest_control`, docs/pest-control.md "Live world"; the library is
  replayed against `fixtures/pest-control`, the live binding is not): the
  three landers' activities and pulses, the sessions on copies of region
  10536, the portals, squire and seven pests, PCObjectHandler, the lander
  and island zones, PestControlSquire and SquireDialogue (live_world
  `pestcontrol`, opt-in: five players and a whole game; the bots,
  VoidSealPlugin's handlers and TorcherSpell are skipped by name).
  All Fired Up's beacon network is installed (`items/all_fired_up.rs` over
  `world/all_fired_up.rs`, docs/all-fired-up.md "Live world"; the library
  is replayed against `fixtures/all-fired-up`, the live binding is not):
  the beacons' "add-logs" and "light" with their queued scripts, the
  AFUTimer (`timers::content::Kind::AfuTimer`), the windbreaks' "repair",
  the rocks' "climb", BeaconTenderDialogue and KingRoaldDialogue with
  KingRoaldAFUMiniDialogue. Refused by name: All Fired Up's quest file King
  Roald opens (KingRoaldAFUDialogue); KingRoaldPIPDialogue and
  KingRoaldArravDialogue are ported (live_world `allfiredup`).
  Fist of Guthix's ladders and rewards are installed
  (`items/fist_of_guthix.rs` over `world/fist_of_guthix.rs`,
  docs/fist-of-guthix.md "Live world"; the library is replayed against
  `fixtures/fist-of-guthix`, the live binding is not): FogInteractionHandler
  (30204, 30203 with its ClimbPulse), FOGRewardsInterface (732) and
  ReggieDialogue (7601). The game (FOGActivityPlugin) is not registered by
  the original and is not installed (live_world `fistofguthix`).
  The Fist of Guthix gloves (FOGGlovesListener's `inspect`,
  `FOGGlovesManager.updateCharges` from runecrafting, fishing, slayer and
  the drop tables' herb slot) are live (docs/fist-of-guthix.md "The gloves
  in the live world"; live_world `foggloves`).
  The barbarian pyre ships are installed (`items/pyre_site.rs` over
  `world/pyre_site.rs`, docs/pyre-site.md "Live world"; the library is
  replayed against `fixtures/pyre-site`, the live binding is not):
  PyreSiteListener's "construct" on 25286, its ritual script, the peaceful
  and ferocious spirits (FerociousBarbarianNPC's tick, isAttackable and
  finalizeDeath) (live_world `pyreship`).
  The jobs system is installed (`items/jobs.rs` over `world/jobs.rs`,
  docs/jobs.md "Live world"; the library is replayed against
  `fixtures/jobs`, the live binding is not): JobManager's login listener,
  its BoneBuried and NPCKilled hooks and its save, "work-for" on the
  employers, the task list's "read" and StartJob/CheckJob dialogue files.
  The "daily-jobs-tracking" archive is this world's, in memory, never
  saved or reset (live_world `jobs`).
  CapnIzzyDialogue and PirateJackieDialogue are installed
  (`items/brimhaven_dialogues.rs` over `world/brimhaven_dialogues.rs`,
  docs/brimhaven-dialogues.md; the library is replayed against the JVM
  corpus `fixtures/brimhaven-dialogues`, the live binding is not): native
  DialogueFiles opened by BrimhavenListeners. Refused by name inside them:
  `Skillcape.purchase` and the AchievementDiary reward calls.
  Ship travel is installed (`items/ships.rs` over `world/ships.rs`,
  docs/ships.md; the library is replayed against the JVM corpus
  `fixtures/ships`, the live binding runs live_world's `shipkaramja`,
  `shipentrana` and `shipbrimhaven`): SeamanDialoguePlugin,
  CustomsOfficerDialogue and MonkOfEntranaDialogue as native dialogue
  plugins, CaptainBarnabyDialogue and EntranaListeners' file as native
  DialogueFiles, SeamanListener's, CaptainBarnabyListener's and
  EntranaListeners' listeners, CustomsOfficerPlugin's NPC option handler,
  PortsObjectPlugin's scenery handlers and ShipTravelPulse. Refused by name:
  `QuestData.getDragonSlayerAttribute` (the Crandor gangplank).
  The guild doors are installed (`items/guild_doors.rs` over
  `world/guild_doors.rs`, docs/guild-doors.md; the library is replayed
  against the JVM corpus `fixtures/guild-doors`, the live binding is not):
  the scenery handlers of MiningGuildPlugin, FishingGuild,
  ChefGuildDoorPlugin, RangingGuildPlugin, WizardGuildPlugin, WarriorsGuild
  (every scenery 1530 too, an ordinary door away from the guild) and
  HeroGuildPlugin, and ChampionsGuildDoor's listener; the Mining Guild's
  dwarf (MiningGuildDwarf) and the core's SimpleDialoguePlugin (70099) are
  registered dialogues. The Ranging Guild's targets and tower ladder run
  RangingGuildPlugin's competition pulse and WarningInterface
  (docs/ranging-guild.md); the other classes' dialogues, NPC handlers and
  other plugins are not installed (WarriorsGuild's NPC options and
  ClaimTokenDialogue are the Warriors' Guild's below).
  Pyramid Plunder is installed (`items/pyramid_plunder.rs` over
  `world/pyramid_plunder.rs`, docs/pyramid-plunder.md; the library is
  replayed against the JVM corpus `fixtures/pyramid-plunder`, the live
  binding runs live_world's `pyramidplunder`): PyramidPlunderMinigame's
  handlers, pulses, tick and logout listeners, PlunderData with the guardian
  mummy, GuardianMummyDialogue, TarikDialogue (Sophanem's Tarik, who sets
  the "tarik-spoken-to" attribute the entrances check) and the leave-tomb
  file. The attacking mummy and swarm (PyramidPlunderNPC with its two
  subclasses, `items/plunder_npc.rs` over `world/plunder_npc.rs`, corpus
  `fixtures/pyramid-plunder-npc`, live_world `plunderattackers`) run their
  tick, `isAttackable`, `isIgnoreMultiBoundaries` and region inactivity
  from the NPC, combat and region hooks; the sceptres are not ported.
  The Rogues' Den is installed (`items/rogues_den.rs` over
  `world/rogues_den.rs`, docs/rogues-den.md; the library is replayed
  against the JVM corpus `fixtures/rogues-den`, the live binding runs
  live_world's `roguesden`): ThievingGuidePlugin's wall safes, floor trap
  and door, with its two world pulses.
  The Sorceress's Garden is installed (`items/sorceress_garden.rs` over
  `world/sorceress_garden.rs`, docs/sorceress-garden.md; the library is
  replayed against the JVM corpus `fixtures/sorceress-garden`, the live
  binding runs live_world's `sorceressgarden`): GardenObjectsPlugin's
  trees, fountain, shelves and herbs with their world pulses and "garden"
  logout listeners, SqirkJuicePlugin (use-with handler 69), the gates, the
  apprentice's teleport, the five dialogues and the elementals' patrol and
  catch. Refused by name: OsmanDialogue at any Prince Ali Rescue stage but
  0 and 100 (the quest is not ported).
  Gnome Restaurant is installed (`items/gnome_restaurant.rs` over
  `world/gnome_restaurant.rs`, docs/gnome-restaurant.md; the library is
  replayed against the JVM corpus `fixtures/gnome-restaurant`, the live
  binding runs live_world's `gnomerestaurant`): the gnome cooking
  use-with handlers (70 to 79), item option handlers and interfaces 434 to
  437, Aluft Gianne Snr's and Jr's, Blurberry's and the reward token's
  dialogues, NPCTalkListener's GCCompletionDialogue with its tip and
  token, and the job, cooking and delivery world pulses.
  The Blast Furnace is installed (`items/blast_furnace.rs` over
  `world/blast_furnace.rs`, docs/blast-furnace.md; the library is replayed
  against the JVM corpus `fixtures/blast-furnace`, the live binding runs
  live_world's `blastfurnace`): its MapArea zone, tick listener, save hook,
  listeners, the bar stock and gauge interfaces, the entrance timer, the
  belt ore NPCs and the scenery swaps; the foreman's dialogue is a
  content-kit port (docs/blast-furnace-foreman-dialogue.md, live_dialogues
  `bfforeman`) and his NPC class's random chat runs after the NPC tick.
  Vinesweeper is installed (`items/vinesweeper.rs` over
  `world/vinesweeper.rs`, docs/vinesweeper.md; the library is replayed
  against the JVM corpus `fixtures/vinesweeper`, the live binding runs
  live_world's `vinesweeper`): its MapArea zone, `populateSeeds`, the
  listeners, the reward shop 686, VinesweeperNPC's tick and movement
  destination, the pulses, the Blinkin and Winkin dialogues and the tool
  leprechauns' teleport.
  The Ranging Guild is installed (`items/ranging_guild.rs` over
  `world/ranging_guild.rs`, docs/ranging-guild.md; the library is replayed
  against the JVM corpus `fixtures/ranging-guild`, the live binding runs
  live_world's `rangingguild`): RangingGuildPlugin's six dialogues, its
  WarningInterface (564), the archery competition pulse and the ticket
  exchange shop through the merchant's trade option.
  The Warriors' Guild is installed (`items/warriors_guild.rs` over
  `world/warriors_guild`, docs/warriors-guild.md; the library is replayed
  against the JVM corpus `fixtures/warriors-guild`, the live binding by the
  scenario `warriorsguild`): WarriorsGuild's NPC options with
  ClaimTokenDialogue, DummyRoom, ShotPutRoom with its `shot_put` dialogue,
  DustHandListeners, AnimationRoom with AnimatedArmour, CyclopesRoom
  with KamfreenaDial, BarrelRoom, CatapultRoom and WGuildListeners. The
  shots' "take" handlers are not installed.
  Raw ingredients are installed (`items/ingredients.rs` over
  `world/ingredients.rs`, docs/ingredients.md; the library is replayed
  against the JVM corpus `fixtures/ingredients`, the live binding is not):
  SoftclayPlugin's use-with handler on the three waters with its ONE_OPTION
  skill dialogue and pulse, FieldPickingPlugin on its 63 plants' "pick"
  and the budding branch's "take-cutting" with its world pulse, and
  MillingListener's hopper-control and flour-bin interaction scripts and
  its two use-with lambdas.
  Herblore's herb cleaning and potion mixing are installed
  (`items/herblore.rs` over `world/herblore.rs`, docs/herblore.md; the
  library is replayed against the JVM corpus `fixtures/herblore`, the
  live binding is not): HerbCleanListener's "clean", PotionMixingListener's
  two use-with registrations with the skill dialogue, and HerblorePulse on
  the player's pulse manager. Quest stages are the save's, and the
  potions that ask `hasRequirement` are refused by a named default.
  Grinding, herb tar and barbarian mixes are installed
  (`items/herblore_tools.rs` over `world/herblore_tools.rs`,
  docs/herblore-tools.md; the library is replayed against the JVM corpus
  `fixtures/herblore-tools`, the live binding is not): GrindItemPlugin and
  HerbTarPlugin in `UseWithHandler.HANDLERS`, reached through the
  item-on-item pulse `UseWithHandler$2`, with their skill dialogues and
  pulses, BarbarianMixListener's use-with registrations and
  SwampToadPlugin's "remove-legs" (an item option handler; live_world
  `swamptoad`).
  Gem cutting, limestone bricks, amulet stringing and silver stringing
  are installed (`items/crafting_tools.rs` over `world/crafting_tools.rs`,
  docs/crafting-tools.md; the library is replayed against the JVM corpus
  `fixtures/crafting-tools`, the live binding is not): GemCutPlugin,
  ChiselLimestonePlugin and AmuletStringingPlugin in
  `UseWithHandler.HANDLERS`, reached through the item-on-item pulse, with
  the gem dialogue and the two pulses, and SilverStringingListener's
  use-with registration.
  Battlestaves, glassblowing, molten glass and spiky vambraces are
  installed (`items/crafting_wares.rs` over `world/crafting_wares.rs`,
  docs/crafting-wares.md; the library is replayed against the JVM corpus
  `fixtures/crafting-wares`, the live binding is not): BattlestaffListener's,
  GlassCraftingListener's and GlassMakeListener's use-with registrations,
  GlassCraftingListener's `on(542)` with its amount prompt, the two skill
  dialogues, `runTask`'s pulse and the two glass pulses, and
  SpikyVambraces in `UseWithHandler.HANDLERS`.
  Spinning and silver casting are installed (`items/crafting_stations.rs`
  over `world/crafting_stations.rs`, docs/crafting-stations.md; the
  library is replayed against the JVM corpus `fixtures/crafting-stations`,
  the live binding is not): SpinSpinningWheelPlugin on the ten wheels'
  "option:spin", SpinningInterface as the component plugin of 459 with
  its amount prompt, SpinningPulse, SilverCraftingListener's use-with
  registration, `onOpen(438)` and `on(438)` with its amount prompt, and
  SilverCraftingPulse.
  Jewellery casting is installed (`items/crafting_jewellery.rs` over
  `world/crafting_jewellery.rs`, docs/crafting-jewellery.md; the library
  is replayed against the JVM corpus `fixtures/crafting-jewellery`, the
  live binding is not): JewelleryCraftPlugin in
  `UseWithHandler.HANDLERS` under the thirteen furnaces,
  JewelleryInterface as the component plugin of 446 with its amount
  prompt, and JewelleryPulse; the Slayer ring is refused, except
  through its Make-X, which the original does not guard, because slayer
  is not ported.
  Leather crafting with a needle is installed
  (`items/crafting_leather.rs` over `world/crafting_leather.rs`,
  docs/crafting-leather.md; the library is replayed against the JVM corpus
  `fixtures/crafting-leather`, the live binding is not):
  LeatherCraftPlugin in `UseWithHandler.HANDLERS` under the needle,
  LeatherCraftInterface as the component plugin of 154,
  LeatherCraftDialogue in `DialogueInterpreter.PLUGINS` under 48923, their
  amount prompts and the three pulses.
  Pottery is installed (`items/crafting_pottery.rs` over
  `world/crafting_pottery.rs`, docs/crafting-pottery.md; the library is
  replayed against the JVM corpus `fixtures/crafting-pottery`, the live
  binding is not): PotteryPlugin in `UseWithHandler.HANDLERS` under the
  four potter's wheels, FireOvenPlugin on the four ovens' "fire" option,
  FireUseHandler under the same ovens, their two five-option skill
  dialogues and the two pulses.
  Weaving is installed (`items/crafting_weaving.rs` over
  `world/crafting_weaving.rs`, docs/crafting-weaving.md; the library is
  replayed against the JVM corpus `fixtures/crafting-weaving`, the live
  binding is not): WeaveOptionPlugin as the scenery definitions' "weave"
  option handler, its three-option skill dialogue and WeavePulse.
  Studded and snakeskin armour are installed (`items/crafting_armour.rs`
  over `world/crafting_armour.rs`, docs/crafting-armour.md; the library
  is replayed against the JVM corpus `fixtures/crafting-armour`, the live
  binding is not): StuddedArmourPlugin under leather chaps and the
  leather body, SnakeSkinPlugin under the snakeskin, StitchCraftPlugin
  under the needle (never reached: LeatherCraftPlugin takes every leather
  first), their one- and five-option skill dialogues and the two pulses.
  Light sources and snelms are installed (`items/crafting_lights.rs`
  over `world/crafting_lights.rs`, docs/crafting-lights.md; the library
  is replayed against the JVM corpus `fixtures/crafting-lights`, the live
  binding is not): LanternCrafting, LightSourceLighter (dispatching
  `LitLightSourceEvent`) and SnelmCraftPlugin under their items,
  LightSourceExtinguisher as the item definitions' "extinguish" option
  handler, and SnelmCraftPulse. Tanning (TanningProduct.open from the
  Shops "trade" of the tanner, Ellis and Sbott, TanningInterface's
  on(324) and its amount prompt; live_world `tanning`) and
  YakArmourPlugin (defined by NeitiznotZone; live_world `yakarmour`) are
  installed (`items/crafting_tanning.rs`, `items/crafting_armour.rs`,
  docs/crafting-armour.md); the tanners' dialogues (EllisDialogue,
  TannerDialogue, SbottDialogue: docs/tanner-dialogues.md) and
  CraftingGuildListeners with TheDoorDialogues (the guild door and the
  tanner's trade: docs/crafting-guild-listeners.md, live_world
  `craftingguild`) are live content-kit ports; the rest of the crafting
  package is not.
  Agility's Gnome Stronghold and Barbarian Outpost courses are installed
  (`items/agility.rs` over `world/agility.rs`, docs/agility.md; the
  library is replayed against the JVM corpus `fixtures/agility`, the live
  binding is not): GnomeStrongholdCourse and BarbarianOutpostCourse as
  their obstacles' option handlers with their `getDestination`, the five
  trainers, AgilityHandler's pulses (with the failure paths), the swim
  pulse and ForceMovements on the world pulser, the ForceMove mask, the
  rope's scenery animation chunk flag, the course extension and the
  logout listeners. BarcrawlManager (the outpost's gates and the barcrawl
  card) and the guard's dialogue are bound (docs/barcrawl.md). Tutorial
  Island's start and skip are bound (`tutorial.rs`, docs/tutorial-island.md):
  TutorialLoginCheck among the login listeners, TutorialStage.load with its
  pulses, the character design (771), Skippy's tick and SkipTutorialDialogue,
  and Terrova's listener with the leave to Lumbridge; the full tutorial's
  event receivers are a named skip. The shared live_world world boots with
  the test-only `Options::skip_tutorial_login` (TutorialLoginCheck left out,
  as if unscanned: its scenarios' fresh characters predate the port); the
  test `live_world_tutorial_island_start_and_skip` runs a world of its own
  without it. The first eight
  AgilityShortcut classes (crumbling wall, log balances, fence jump, Al
  Kharid pit, Zanaris squeeze, strange floor, pipes, monkey bars) are their objects' option
  handlers, with their ForceMovements and pulses on the world pulser, the
  level dialogue and the diary tasks; the scorpions' NPC option is not
  registered. The Wilderness
  course is installed too (its gates' autowalk, the pipe's
  WILDY_TELEPORT, the stepping stones' queued script), and so are the
  other shortcut classes, StileShortcut and the grapples
  (InteractionListeners in the world's registry, with flagInstant and
  the stile's destination override; ContentAPI forceMove's queued script;
  the Falconry stile 19222 starts or leaves the falconry activity,
  docs/hunter.md). The Agility Pyramid and the Brimhaven arena (its
  course, zone, traps, ticket exchange and BrimhavenListeners) are
  installed too (docs/agility.md), and the Werewolf course
  (AgilityCourse: the Canifis trapdoor's ring of charos gate through
  anyInEquipment and the guard's sendNPCDialogue, the stepping stones and
  their destination override, hurdles, pipes, skull slope and the death
  slide's queued scripts, its MapArea's logout leave; live_world
  `werewolf`). Not ported, refused by name: the skullball course
  (SkullballCourse, SkullballBehavior: its ball comes only from
  SkullballBossDialogue) and the course's dialogues (AgilityBossDialogue,
  SkullballBossDialogue, SkullballTrainerDialogue, WerewolfGuardDialogue,
  AgilityTrainerDialogue's "give-stick"), whose NPCs keep the
  not-ported Talk-to answer.
  Barbarian fishing is installed (`items/barbarian.rs`, no
  JVM corpus): SpotManager's five spots are made at boot and tick with
  the whole world right before their NPC kernel, the manager is a
  content tick listener, and "use-rod", the bed's "search" and the knife
  on a leaping fish run their bodies; SpotManager's place among the
  start-up listeners is not reproduced. Otto Godblessed's conversation
  (`OttoGodblessedDialogue` and its DialogueLabeller file,
  `dialogue_dsl/otto.rs`, installed by `items/otto.rs`, no JVM corpus)
  sets the training attributes and varbits, hands out its two books and
  finishes the Fremennik diary task, so the bed gives the rod after the
  rod topic; `hasRequirement` goes through the quest framework, so the
  spear topic takes its Tai Bwo Wannai Trio rejection unless the save
  holds the quest complete, the
  other trainings' stage 2 is set by content that is not ported (barehand
  fishing's, spear smithing's (BarbSpearPulse, docs/skill-items.md) and
  barbarian mixes' and pyre ships (docs/pyre-site.md) are, bow firemaking is not), and `BarbarianSkillsBook` and `MyNotesBook` (reading the
  books) are not ported. In these bodies the familiar boost
  is the familiar manager's (no installed class adds one) and skillcape perks are their attributes (docs/skillcapes.md); the shooting star's bonus timer is read from the player's
  timers, which the star sprite's reward starts (docs/shooting-stars.md), and
  the Varrock armour's extra ore needs a diary no content here completes.
  `MiningSkillPulse` is not installed (dead code in the original);
  `PickaxeRepairPlugin` is docs/skill-items.md's. In both woodcutting
  bodies a bird nest falls through `BirdNest.drop`
  (`global_items2::everyday::drop_nest` over the live Everyday host), the
  inferno adze's projectile is skipped and a farmed tree finds no patch; the undercover tree 10041's
  dialogue (the pulse) and Kjallak's dialogue on Miscellania and Etceteria
  (the listener) are refusals, which end the listener's script with the
  processor's error line. The live bindings of the listeners have no
  corpus of their own, and its Lost City stage is read from the save (no quest
  content sets it).

- The remaining routed handlers: the driver's refused packets (quick chat, abuse reports); the command bodies refused above;
  the global handlers' `openDialogue` and `DialogueInterpreter.contains`
  (the bank booth's banker dialogue) are still refused;
  `ZoneMonitor.interact` for items inside a zone,
  hint icons and warning messages, the DarkZone's overlay and light
  sources.
- The rest of combat: NPC spells, a way onto the ancient book (quest
  requirements, the altar or the command), an NPC's prayer points,
  and the spell listeners refused
  above, the specials' services listed as refused, the ancient,
  home, diary- and quest-gated teleports,
  graves in the server store, the equipment registers (the degrader and
  HastaEquipListener; the chinchompa and salamander swing handlers are
  installed, live_world `chinchompa`; docs/equipment-registers.md) and the
  creature behaviours.
- The special attacks, the player's death, graves, the NPC class overrides
  and the dragons are installed without a corpus of the live binding
  itself: their libraries are the differentially tested ports
  (special-attacks-oracle, player-death-oracle, npc-classes-oracle,
  dragonfire-oracle). Ported here from the pinned sources without a
  differential corpus: `Projectile`/`ProjectileUpdateFlag`, `NPC.transform`,
  `NPC.clear` and the runtime half of `NPC.init` (runtime_npcs.rs),
  `GraveController.hasGraveAt`, ContentAPI `registerHintIcon`/
  `clearHintIcon`, `Player.toggleDebug`, `SystemConfig.validLogin` and
  `Projectile.copy` for the metal dragons' breath.
- Left of the install round's first two items: the bank PIN (the entry interface and the
  PIN settings; a character with a PIN cannot open its bank here), the
  secondary bank purchase, assist sessions (`world::player_managers`'
  AssistSession), the global handlers' `openDialogue`, and ForceMovement
  other than agility's (`world::force_movement`; the Gnome Stronghold and
  Barbarian Outpost courses run it with the players' ForceMove mask encoder,
  docs/agility.md).
- The rest of the install round (in order): the rest of spells and
  teleports (above), the teleport jewellery and tablets, the everyday item handlers
  other than the four use-with listeners installed (`items/everyday.rs`), zone overlays
  and `ZoneMonitor.interact` for an item inside a zone; the command bodies
  without a port, quick chat and abuse reports; the equipment registers and
  the creatures.
- This round's bindings have no corpus of their own: the libraries are the
  differentially tested ports (dialogue-oracle, dialogue-dsl-oracle,
  input-prompt-oracle, bank-oracle, bank-interface-oracle, shops-oracle,
  trade-oracle, consumables-oracle, npc-classes-oracle,
  interaction-listeners-oracle, global-handlers-oracle). Written here from
  the pinned sources without a differential corpus: the booth part of
  `BankerNPC.init` applied to a start-up banker, ContentAPI
  `hasIronmanRestriction`, `openBankAccount`, `toggleBankAccount` and
  `hasActivatedSecondaryBankAccount`, `RandomEvents.randomIDs` and
  `HolidayRandomEvents.holidayRandomIDs` (id lists read from the pinned
  classes), `player_walk::World::listener_motion` (a constructor wrapper),
  ContentAPI `sendMessage`'s 86-unit split as used by shops, trade and
  consumables, and `Entity.setDirection` for an NPC.
- The bank booths, chests and deposit boxes (banks.rs) have no corpus of
  the live binding: the libraries are interaction-listeners-oracle,
  scripts-oracle/script-runtime-oracle, global-handlers-oracle,
  bank-oracle, input-prompt-oracle and grand-exchange-oracle (whose
  `generateItems` answers through its Host over the live frames). Written here from
  the pinned sources without a differential corpus: `Repository.findNPC
  (location)` (through the live `RegionManager.getRegionChunk`), `checkLunarIsleRestriction` for a scenery node (the region
  test; the seal of passage is refused), `IronmanManager.checkRestriction`
  through the canonical manager, ContentAPI `runWorldTask`, the deposit
  box's stateless close event and BankUtils' refresh lambda. One known
  difference: the deposit box's
  onOpen title runs after `interfaceManager.open` has sent its frames
  rather than at `runOpen` inside it (nothing runs in between).
- `Repository.findNPC(location)` fails on a null entry in the region
  chunk's NPC list, as Kotlin's `n.location` does.
- The bank PIN refusal is exercised by its own test world: the shared
  live_world world has `dev = true` (`BankContainer.open` skips the PIN in
  development mode, so a PIN holder gets the bank there), and
  `live_world_bank_booth_refuses_a_pin_holder_outside_development_mode`
  boots a copy of the template with `dev = false`, where a PIN holder at the
  booth gets no bank (the PIN entry interface is refused) and a character
  without a PIN does.
- The per-player or per-world libraries behind other buttons and options:
  gathering listeners, quests and diaries, clans; content listeners.
- A transformed player's appearance (`transformNPC`); region unloading; the climb animation (828) was not seen in the player
  update by the test (the climb itself is).
- NPC timers have no corpus of the live binding: `timers::content` is the
  differentially tested port (content-timers-oracle); the join (the NPC
  manager, NPC skills, `GrandExchangeTimer`'s NPC branch, the slayer table
  generated from the pinned `Tasks.java`) is checked by
  `tests/live_npc_timers.rs` over the booted world. A runtime NPC that is
  cleared keeps its hook lists and its `SkillRestore` join mark (node ids
  are not reused).
- A failing player tick still ends the rest of that tick's sequence (the
  original's `handleTickActions` catch); only NPC ticks and resets are
  isolated.
- Reconnect beyond one dropped connection (in combat, with open interfaces,
  the client's own state-40 flow against this world), the lobby, AFK logout's
  client side, many players (capacity is
  not measured), concurrent saves of one character.