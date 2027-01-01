# Dragon Slayer (`DragonSlayer`)

The quest that gates the rune platebody (Oziach's shop and ItemQuestRequirementListener's equip check), Crandor and
the anti-dragon shield. Ported in parts; this document says exactly which. The quest is playable live from start to finish
(live_quests/dragon_slayer.toml), with Melzar's and Elvarg's combat specials left out (below).

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DragonSlayer` (`content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt`) | `world/content/varrock/dragon_slayer.rs` | `quests` (docs/quests.md) |
| `GuildmasterDialogue` (198) | `world/content/varrock/guildmaster_dialogue.rs` | `guildmaster-dialogue` |
| `OziachDialogue` (747) | `world/content/varrock/oziach_dialogue.rs` | `oziach-dialogue` |
| `WormbrainDialogue` (745) | `world/content/varrock/wormbrain_dialogue.rs` | `wormbrain-dialogue` |
| `DSChestDialogue` (dialogue 3802875) | `world/content/varrock/dschest_dialogue.rs` | `dschest-dialogue` |
| `DukeHoracioDSDialogue` (Duke Horacio's file) | `world/content/lumbridge/duke_horacio_dialogue.rs` | `rune-mysteries` (docs/rune-mysteries.md) |
| `CabinBoyJenkins` (6085) | `world/content/varrock/cabin_boy_jenkins.rs` | `cabin-boy-jenkins` |
| `OracleDialogue` (746) | `world/content/asgarnia/oracle_dialogue.rs` | `oracle-dialogue` |
| `KlarenseDialogue` (744) | `world/content/portsarim/klarense_dialogue.rs` | `klarense-dialogue` |
| `NedDialogue` (743) with `NedDSDialogue` and Prince Ali Rescue's `NedPARDialogue` | `world/content/varrock/ned_dialogue.rs` | `ned-dialogue` |
| `DragonSlayerPlugin`, `CrandorMapPlugin`, `DSMagicDoorPlugin` (with `DragonSlayer.handleMagicDoor`), `DSListeners.kt`, `MazeDemonNPC`, `MazeGhostNPC`, `MazeSkeletonNPC`, `MazeZombieNPC`, `ZombieRatNPC`, `WormbrainNPC`, `MeldarMadNPC`, `ElvargNPC` | `world/dragon_slayer/mod.rs`; live `world/live/items/dragon_slayer.rs` | `dragon-slayer` |
| `DragonSlayerCutscene` with `DSNedDialogue` (918) | `world/dragon_slayer/cutscene.rs`; live `world/live/ds_cutscene.rs` | `dragon-slayer-cutscene` |

## What is ported

- `DragonSlayer`: `Quest(DRAGON_SLAYER, 18, 17, 2, 176, 0, 1, 10)` (varp 176: 0, 1 started, 10 done; no `getConfig`
  override). `newInstance` (`definePlugins` of its eighteen plugins, then itself), `drawJournal` (the base body, then
  the block of `getStage(player)` read again: 0 with the 32 quest points line, 10, 15, 20 with each map piece and the
  shield in the inventory or the bank, the ship bought and repaired, 30, 40 with the "demon-slayer:memorize"
  attribute and Elvarg's head in the inventory, 100; the magic piece's "Mountain." drawn at line 25, where the
  Wormbrain block draws next, as the original does), `finish` (the base body, the four reward lines at 277:10 to 13,
  the completion text again, Elvarg's head (11279) at zoom 230, 18,650 Strength then Defence experience, both hooks
  removed), `setStage` (the base body, then at 20 `hook(SpellCast)` and `hook(PickedUp)`) and the `LoginListener`'s
  `login` (the two hooks at stage 20). It is in `live::quests::PORTED`.

- `GuildmasterDialogue` (198, the Champions' Guild): nothing below 32 quest points (`getPoints()`), else the
  greeting and the stages it drives: 0 (what is this place; the quest offered, `start` at the last line), 10 (the
  reminder), 15 (Oziach's quest told: `setStage(20)`, which adds the two hooks), 20 (the five topics: the route and
  the three map pieces, Melzar's maze key (1542) handed over when neither the inventory nor the bank holds one,
  dropped for the player when the inventory is full; the ship, the shield, the dragon), 30 and 40 (the greeting,
  then the end) and 100 (the description, another maze key under the same rule). `handle` after the points check
  failed reads the unset `quest` field: a NullPointerException, kept. It is registered by DragonSlayer's
  `newInstance` (`DEFINED_BY`), live.

- `OziachDialogue` (747, west of Edgeville): `open` debugs the stage (`player.debug`), then before the quest (and
  at any stage no branch names) the fair day and its two options; at 10 the platebody asked about and the quest
  set (`setStage(15)`) or the coward's answer; at 15 "Um... no."; at 20 and 30 the question then the end; at 40
  "Nope, not yet." without Elvarg's head (11279), else the story, then every head removed
  (`getAmount(ELVARG_HEAD)`, `remove(new Item(11279, heads))`) and, when the remove succeeds and the quest is not
  complete, `finish`; at 100 the shop (`NPC.openShop`), the topics, and with the draconic visage (11286) in the
  inventory the dragonfire shield (11283) forged for 1,250,000 coins and the anti-dragon shield (the visage, the
  coins and the shield checked in that order). Opened with a second argument (`open(747, npc, true)`, the
  Trade option's call in DragonSlayerPlugin) it refuses to sell at 15 to 40 and asks about the platebody at 10.
  Registered by DragonSlayer's `newInstance` (`DEFINED_BY`), live.

- `DukeHoracioDSDialogue` (the file Duke Horacio, 741, loads while Dragon Slayer is under way or done without the
  shield): from stage 20 to 99 without the anti-dragon shield (1540) in the inventory, the bank or the equipment,
  the story and the shield handed over (dropped for the player when the inventory is full); at 20 with it the
  warning; at 100 without it the shield again; at any other stage the file abandons itself. It replaces the
  refusal Rune Mysteries' port had for it.

- `WormbrainDialogue` (745, Port Sarim's jail): "Whut you want?", then at stage 20 without his map piece (1536) in
  the inventory or the bank the piece bought for 10,000 coins (`COINS`, a static Item: `containsItem` then
  `remove`; the piece added or dropped, the item message, `Discord.sendToOpenRSC`: a named skip live, as the
  hooks are), or "You don't have enough coins in order to do that."; the two topics otherwise. Stage 20's case
  has no `break`: after its branch the default's `defaultDial` runs too, and with the piece held `defaultDial`
  runs twice (the options, then the first option's answer to the same button), as the original does. Its own
  `Host` is the Discord call. Registered by DragonSlayer's `newInstance`, live.
  The explorer talks to him from inside the cell; DSListeners' destination for him is now ported (below).
- `DSChestDialogue` (3802875): the Dwarven Mine chest's inscription (four pages), the magic piece (1537) shown and
  added or dropped. Registered live; opened by DragonSlayerPlugin's chest (2587).

- `CabinBoyJenkins` (6085, on the Lady Lumbridge): at 20 Ned in Draynor named; at 30 and 40 Ned's "Splice the
  mainsail!" and Jenkins' answer; nothing at another stage. `OracleDialogue` (746, Ice Mountain): the riddle of the
  magic door's four items at 20, else her saying. `KlarenseDialogue` (744): the Lady Lumbridge's topics, the ship
  sold for 2,000 coins at 20 (the saved "ship" flag), the greeting once she is bought, disowned at 100, and with a
  second argument (the gangplank) "Hey, stay off my ship!". The saved quest data's Dragon Slayer members are a
  shared service (`world/content/varrock/ds_data.rs`), live the player's saved data.
- `NedDialogue` (743, Draynor) with the files its topics load: the rope (15 coins, or four balls of wool),
  `NedDSDialogue` (hiring Ned once the ship is repaired, the map handed over: stage 30; the quirk that hiring sets
  "ned" mid-branch, so the next Continue reads the hired branch's stage 8, which says nothing, kept) and Prince Ali
  Rescue's `NedPARDialogue` (the wig from three balls of wool). `NedDiaryDialogue` is a service of the port's
  Host: live a named refusal (the achievement diaries' rewards are not ported).
- `DragonSlayerPlugin` (pinned): every option it registers. Melzar's maze: the front door (the maze key), the
  coloured key doors ("The key disintegrates as it unlocks the door."), the ladders, the chest (2603 opened, 2604
  searched for the maze piece, 1535, or closed); the map pieces' "study" (each piece's item message; the joined
  map opens the map interface, 547); the Dwarven Mine chest (2587: DSChestDialogue, or "You already have the map
  piece."); the Lady Lumbridge's hole (25036 and 2589: a plank, 30 steel nails and a hammer per patch,
  `setDragonSlayerPlanks`, the "repaired" flag at the third; refused once the secret passage is memorized);
  Crandor's entrance (25154, down to the caves), the secret door (2606: "securely locked" from Karamja's side
  until found from Crandor's, which sets "memorized"), the climb to Karamja (25213, with the Karamja diary task:
  `diary_finish_task`), Elvarg's wall (25161: the jump, gated by the stage and her head); Elvarg's attack
  (refused once slain) and Wormbrain's; Oziach's trade (unreachable: below); `getDestination` (the magic door's
  two sides, the Dwarven Mine chest, Wormbrain's cell) and the walk flags. `CrandorMapPlugin`: the three pieces
  used on each other, joined into the map (1538). `DSMagicDoorPlugin` with `DragonSlayer.handleMagicDoor`: the
  four items used on the Dwarven Mine's magic door (25115, each saved flag set and the item removed), and the door
  opened and walked through once all four are in (its pulse). Live, the use-with movement pulse walks to the
  plugin's `getDestination` (3049, 9840: a destination override token, as setDest's, cleared at the arrival)
  before the handler runs. `DSListeners.kt`: the Wormbrain cell door (40184) and Wormbrain's destination.
  `Entity.lock()` without a duration (Elvarg's head-cutting) is the lock without an end, and `Entity.unlock()` is
  `locks.unlock()`, both as the activity host's (the ContentAPI binding does not bind `Entity.unlock`).
  ElvargNPC.finalizeDeath's head pulse has no node checks: if the killer logs out during it, its world side still
  runs (the corpse becomes the headless 25203 at 4 and is removed at 12), and its player side does nothing.
- The NPC classes' members outside combat swings: the maze NPCs' coloured keys (MazeDemonNPC green,
  MazeGhostNPC orange, MazeSkeletonNPC yellow, MazeZombieNPC blue: dropped for a killer within render distance of
  the class's room, the ghost's, skeleton's and zombie's on a roll), ZombieRatNPC's red key, its rat's tail while Witch's Potion is under way and its bones, WormbrainNPC's
  map piece (stage 20, neither held nor banked: "Wormbrain drops a map piece on the floor.") and `isAttackable`,
  MeldarMadNPC's purple key, ElvargNPC's `commenceDeath` and `finalizeDeath` (her head, 11279) and `isAttackable`
  (refused once slain). Live they are the start-up world's spawned NPCs of their ids (constructed as base NPCs),
  their members called where the base NPC's are (death, attack checks).
- `DragonSlayerCutscene` and `DSNedDialogue` (918, Ned on the Lady Lumbridge): the dialogue asks whether to depart
  once the ship is repaired, `Ships.PORT_SARIM_TO_CRANDOR`'s sail, then the cutscene (an activity cutscene over a
  copy of region 7500: Ned and Jenkins, the ship's bob pulse, the clouds, the flash, the fires, Elvarg's attack,
  the crash) and the player on Crandor's beach at stage 40. `getStartPulse` is the cutscene's own (the
  framework's `Content::start_pulse` hook, docs/activities.md). Live it is registered by DragonSlayer's
  `definePlugins` (`Live::register_dragon_slayer_cutscene`), its pulses on the world pulser. Each cutscene
  object's BobingPulse state is dropped once that pulse has finished (the Kotlin field dies with the cutscene
  object), so a finished voyage keeps no region, player or NPC handle.

Quest calls go through the quest framework (the Guildmaster's through Rune Mysteries' shared `rune_quest`, with
`QuestCall::RepositoryPoints` for `getPoints()`). The journal's bank reads are `quests::Host::bank_contains`, its saved
attributes `quests::Host::dragon_slayer_attribute` (the player's saved quest data, player/saved_data).

## Not ported, or skipped live

- The two event hooks' bodies (`SpellCastHook`, `PickedUpHook`): each only posts a Discord alert
  (`Discord.sendToOpenRSC`, which returns at once while `DISCORD_OPENRSC_HOOK` is empty, the default) and unhooks
  itself. The live world has no Discord integration, so `quests::Host::hook`/`unhook` are named skips there (logged
  "Skipped: player.hook(...)"). The corpus records both calls.
- The login listener is not installed live: it only adds those hooks (and the original runs login listeners before
  the save is parsed, when the stage still reads 0).
- MeldarMadNPC's `init` (its levels: a named refusal, so Melzar keeps his definition's levels), its tick chatter
  (`handleTickActions`: refused by name), and both combat swing handlers (MeldarSwingHandler's cabbages and spells,
  ElvargCombatSwingHandler's dragonfire and the anti-dragon shield's protection against it): Melzar and Elvarg
  fight as their definitions' plain NPCs. The corpus records `init` and the tick; the live world refuses them.
- `DSNedNPC`: the original never registers it (no `register` call reaches it), so Ned on the ship (918) is a plain
  NPC there as here; his Talk-to opens dialogue 918, DSNedDialogue, registered by the cutscene's `register`.
- `NedDiaryDialogue` (the Lumbridge diary topic of Ned's): a named refusal live.
- Live, the cutscene's Jenkins (6085, the copied ship's NPC) dies from Elvarg's hit as the original's does, but his
  death task logs `DeathTask printStackTrace Null` and is stopped (the live death of an NPC created in a
  cutscene's copied region; not investigated). The voyage goes on to the crash: nothing after it reads him.
- The deprecated `ForceMovement` constructor with `run(player, 10)` (the Crandor wall's climb) is the static `run`
  with path speed 10: the same walk animation, direction and speeds.
- Outside the quest's directory, the small content that only checks `Quests.DRAGON_SLAYER`: the rune platebody's
  equip gate (ItemQuestRequirementListener) and the Lady Lumbridge's gangplank (PortsObjectPlugin, 2593) were
  already ported (docs/global-items2.md, docs/ships.md), as are the Crandor charter's `requireQuest`
  (ShipCharter, docs/ships.md) and the south Crandor shooting star site's `hasRequirement` (docs/shooting-stars.md).
  Not ported: the Wormbrain attack check in PortSarimPlugin and AhabDialogue's `isComplete` line, each a plugin or
  dialogue of its own.
- DragonSlayerPlugin's Oziach "trade" handler (`option:trade` on 747: the shop at 100, the dialogue's two-argument
  open at 10 to 40, else "I ain't got nothing to sell ye..."): unreachable in the original, as live. Shops'
  InteractionListener `on(IntType.NPC, "trade", "shop")` answers every NPC's Trade option first
  (PacketProcessor runs InteractionListeners before PluginInteractionManager, and a listener with a method always
  claims the click), and Oziach has a shop (171, "Oziach's Armour"): Trade opens the shop for anyone, at any stage.
  The rune platebody is gated only by wearing it (ItemQuestRequirementListener, docs/global-items2.md).

## The corpora

- `quests` (docs/quests.md): `DragonSlayer`'s journal at every stage with each branch's inputs, the finish with its
  reward screen and close, `setStage` at 20 and another stage, `login` at 20 and other stages, the scan
  (`newInstance`'s eighteen `definePlugin` records; the plugins are empty stand-ins there) and the config.

- `guildmaster-dialogue` (`cargo xtask guildmaster-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::varrock::guildmaster_dialogue`): 646 cases (40 designed, 606 failure cases, 4,547
  actions). GuildmasterDialogue, DragonSlayer, Quests, Quest, QuestRepository and Requirement.kt compiled unchanged
  over the content kit with the quest kit overlay: the case's quest points, DragonSlayer registered through
  ClassScanner's QUEST branch (its eighteen `definePlugin` records, the plugins empty kit stand-ins). The cases:
  below 32 points, every stage above with each branch, the key held in the inventory, banked, given and dropped,
  an unregistered quest, and failure sweeps. The overlay leaves out of a case the components a quest class's
  static fields make (DragonSlayer's `MAP_COMPONENT`): the JVM makes them once a run, in whichever case first
  touches the class.
- `wormbrain-dialogue` (`cargo xtask wormbrain-dialogue-oracle --check`,
  `suite::content_dialogues::varrock::wormbrain_dialogue`): 269 cases (17 designed, 252 failure cases). The topics
  at 0 and 100, and at 20 the piece held or banked, the price refused, the piece bought (added or dropped) and too
  few coins.
- `dschest-dialogue` (`cargo xtask dschest-dialogue-oracle --check`,
  `suite::content_dialogues::varrock::dschest_dialogue`): 138 cases (8 designed, 130 failure cases). Every page,
  the piece added or dropped.
- `rune-mysteries` (docs/rune-mysteries.md): Duke Horacio's corpus, which talks through `DukeHoracioDSDialogue`
  at each of its branches (1,698 cases).
- `oziach-dialogue` (`cargo xtask oziach-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::varrock::oziach_dialogue`): 1,160 cases (42 designed, 1,118 failure cases, 3,546
  actions), the same build as the Guildmaster's with OziachDialogue. The cases: every stage by Talk-to and by the
  two-argument open, the quest given and refused, the heads taken and the finish (reward screen, experience,
  unhooks), the shop, the visage and each outcome of the forge, an unregistered quest, and failure sweeps.
- `cabin-boy-jenkins` (414 cases), `oracle-dialogue` (278), `klarense-dialogue` (610), `ned-dialogue` (452)
  (`cargo xtask <topic>-oracle --check`, replayed by `suite::content_dialogues::<area>::<module>`): each class
  compiled unchanged over the content kit with the quest kit overlay (Ned's with NedDSDialogue and NedPARDialogue;
  NedDiaryDialogue a kit stand-in), every stage and saved-flag branch and failure sweeps.
- `dragon-slayer` (`cargo xtask dragon-slayer-oracle --check`, replayed by `suite::dragon_slayer` over
  `world::dragon_slayer`): 373 cases, 857 operations. DragonSlayerPlugin, CrandorMapPlugin, DSMagicDoorPlugin,
  DragonSlayer (for `handleMagicDoor`), DSListeners and the eight NPC classes compiled unchanged over recording
  adapters: every class's registration, every option from the tiles and states each branch names, the
  destinations and walk flags, the join, the magic door's items and its pulse run to the end, the cell door, and
  the NPC classes' members (drops, Melzar's init and tick, Elvarg's death, head and attack checks).
- `dragon-slayer-cutscene` (`cargo xtask dragon-slayer-cutscene-oracle --check`, replayed by
  `suite::dragon_slayer_cutscene` over `world::dragon_slayer::cutscene`): 378 cases, 10,369 operations.
  DragonSlayerCutscene, Pulse and the plugin interfaces compiled unchanged over recording adapters of the
  activity framework, the dialogue interpreter, entities and Ships: the overrides, the start pulse and BobingPulse,
  and DSNedDialogue's every stage with each anonymous pulse run to its end.
- The explorer (`RS09_EXPLORE=guildmaster-dialogue,oziach-dialogue,wormbrain-dialogue,cabin-boy-jenkins,`
  `oracle-dialogue,klarense-dialogue,ned-dialogue`, one file each in crates/headless/explore) talks to them live.
- The live_world scenario `live_quests/dragon_slayer.toml` (`RS09_LIVE_SCENARIOS=dragon_slayer`): the quest from
  the Guildmaster to Oziach's reward with real actions: the maze chest searched, the three pieces joined, the ship
  bought and repaired, Ned hired, the voyage (the cutscene) to Crandor at stage 40, the cave entered, Elvarg
  killed over the wall, the climb to Karamja and the head handed to Oziach. Wormbrain's piece and the magic
  door's are carried in (their paths are the wormbrain-dialogue explorer's and the corpora's).
  Two of the original's own behaviours show in it: after "Ah, you only live once! I'll do it!" Ned says nothing
  more (the quirk above), so the player talks to him again; and the crash sets varp 176 to 8 after `setStage(40)`
  (the scenario's `configs` row for 40). The Crandor beach start is a `goto` beside the cave entrance.

## Rules for changes

- Run `suite::quests::` and `cargo xtask quests-oracle --check` (JDK 11). Preserve the quests corpus's 102,230 cases.
- For the Duke's file, run `cargo xtask rune-mysteries-oracle --check` and
  `suite::content_dialogues::lumbridge::duke_horacio_dialogue` (docs/rune-mysteries.md's rules).
- For Wormbrain and the chest, run `cargo xtask wormbrain-dialogue-oracle --check`,
  `cargo xtask dschest-dialogue-oracle --check` and their replays, and preserve their 269 and 138 cases.
- For Oziach, run `cargo xtask oziach-dialogue-oracle --check` and
  `suite::content_dialogues::varrock::oziach_dialogue`, and preserve its 1,160 cases.
- For the Guildmaster, run `cargo xtask guildmaster-dialogue-oracle --check` and
  `suite::content_dialogues::varrock::guildmaster_dialogue`, and preserve its 646 cases; for the quest kit overlay
  or the recording host's `quest_kit`, the rules of docs/quest-kit.md.
- Keep the journal's order: the inventory read before the bank, each piece's block in source order, the ship's
  attribute before the repair's; "Mountain." at 18 + 7.
- Keep finish's order: the reward lines, the completion text, the model, Strength before Defence, then the two
  unhooks.
- For DragonSlayerPlugin, CrandorMapPlugin, DSMagicDoorPlugin, DSListeners or the NPC classes, run
  `cargo xtask dragon-slayer-oracle --check` and `suite::dragon_slayer`, and preserve its 373 cases and 857
  operations; for their live binding (world/live/items/dragon_slayer.rs) the live_world `dragon_slayer` scenario.
- For the cutscene or DSNedDialogue, run `cargo xtask dragon-slayer-cutscene-oracle --check`,
  `suite::dragon_slayer_cutscene` (378 cases, 10,369 operations), docs/activities.md's rules, and the
  `dragon_slayer` scenario. Keep the bob pulse per cutscene object, the pulses reading the dialogue's fields when
  they run, and the cutscene's own start pulse (`Content::start_pulse`).
- For Jenkins, the Oracle, Klarense or Ned, run `cargo xtask <topic>-oracle --check` and its
  `suite::content_dialogues` replay, preserve 414, 278, 610 and 452 cases, and run the topic's explorer file. Keep
  NedDSDialogue's branch read from the saved "ned" flag at every Continue.
