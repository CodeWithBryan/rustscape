# Dragon Slayer (`DragonSlayer`)

The quest that gates the rune platebody (Oziach's shop and ItemQuestRequirementListener's equip check), Crandor and
the anti-dragon shield. Ported in parts; this document says exactly which.

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `DragonSlayer` (`content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt`) | `world/content/varrock/dragon_slayer.rs` | `quests` (docs/quests.md) |
| `GuildmasterDialogue` (198) | `world/content/varrock/guildmaster_dialogue.rs` | `guildmaster-dialogue` |
| `OziachDialogue` (747) | `world/content/varrock/oziach_dialogue.rs` | `oziach-dialogue` |
| `WormbrainDialogue` (745) | `world/content/varrock/wormbrain_dialogue.rs` | `wormbrain-dialogue` |
| `DSChestDialogue` (dialogue 3802875) | `world/content/varrock/dschest_dialogue.rs` | `dschest-dialogue` |
| `DukeHoracioDSDialogue` (Duke Horacio's file) | `world/content/lumbridge/duke_horacio_dialogue.rs` | `rune-mysteries` (docs/rune-mysteries.md) |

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
  Live, Talk-to from outside his cell answers "I can't reach that.": DragonSlayerPlugin's `getDestination` for 745
  ((3012, 3188)) is not ported, and whether the original's NPCTalkListener (which runs first, without that
  destination) reaches him through the bars is not established. The explorer talks to him from inside the cell.
- `DSChestDialogue` (3802875): the Dwarven Mine chest's inscription (four pages), the magic piece (1537) shown and
  added or dropped. Registered live, but its only opener is DragonSlayerPlugin's chest (2587), not ported: live
  nothing opens it.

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
- `handleMagicDoor` (the companion's magic door body, called from DSMagicDoorPlugin and DragonSlayerPlugin): not
  ported, with those plugins.
- Not ported, by class (each is registered by DragonSlayer's `newInstance` in the original; the live world
  registers none of them, so their options, NPCs and scenery answer as any unported content does: the generic
  "Nothing interesting happens." of the legacy arrival, or the NPC's plain class):
  - `DragonSlayerPlugin` (the option handler of Melzar's maze doors, ladders, chest and trapdoor, the coloured key
    doors, the map pieces' "study", the Dwarven Mine chest (2587), the Lady Lumbridge's repair (planks, nails,
    hammer: `setDragonSlayerPlanks`, varp 177), Crandor's entrances, climbs, secret door and wall, Elvarg's and
    Wormbrain's "attack", and their destinations). The rest of the quest's path (stages 20 to 40) goes through it.
  - `CrandorMapPlugin` (the three pieces joined into the map), `DSMagicDoorPlugin` (the Dwarven Mine's magic door
    and the four items used on it), `DSListeners.kt`.
  - `CabinBoyJenkins`, `NedDialogue` with `NedDSDialogue` and `DSNedNPC` (Ned's ship captaincy: hiring him,
    the voyage). NedDialogue's topics also load Prince Ali Rescue's `NedPARDialogue` and the Lumbridge diary's
    `NedDiaryDialogue`, both other ports' content: Ned is left for a port that covers all three.
  - `DragonSlayerCutscene` (the voyage to Crandor and the shipwreck: an activity cutscene with its own region
    and NPCs).
  - `ElvargNPC` (Elvarg's combat: her dragonfire, the anti-dragon shield's protection, the death and the head),
    `MeldarMadNPC` (Melzar the Mad's spells and drops), `MazeDemonNPC`, `MazeGhostNPC`, `MazeSkeletonNPC`,
    `MazeZombieNPC` and `ZombieRatNPC` (the maze NPCs dropping the coloured keys), `WormbrainNPC` (his map piece
    drop).
- Outside the quest's directory, the small content that only checks `Quests.DRAGON_SLAYER`: the rune platebody's
  equip gate (ItemQuestRequirementListener) and the Lady Lumbridge's gangplank (PortsObjectPlugin, 2593) were
  already ported (docs/global-items2.md, docs/ships.md), as are the Crandor charter's `requireQuest`
  (ShipCharter, docs/ships.md) and the south Crandor shooting star site's `hasRequirement` (docs/shooting-stars.md);
  they read the stage through the quest repository, which now holds the ported DragonSlayer. Duke Horacio's file
  is ported here. Not ported:
  `OracleDialogue` (the Oracle on Ice Mountain, the magic door's riddle), `KlarenseDialogue` (selling the Lady
  Lumbridge), the Wormbrain attack check in PortSarimPlugin and AhabDialogue's `isComplete` line: each is a
  dialogue or plugin of its own, not only the quest check.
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
  at each of its branches (1,131 cases).
- `oziach-dialogue` (`cargo xtask oziach-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::varrock::oziach_dialogue`): 1,160 cases (42 designed, 1,118 failure cases, 3,546
  actions), the same build as the Guildmaster's with OziachDialogue. The cases: every stage by Talk-to and by the
  two-argument open, the quest given and refused, the heads taken and the finish (reward screen, experience,
  unhooks), the shop, the visage and each outcome of the forge, an unregistered quest, and failure sweeps.
- The explorer (`RS09_EXPLORE=guildmaster-dialogue,oziach-dialogue,wormbrain-dialogue`, one file each in
  crates/headless/explore) talks to the three live.
- The live_world scenario `live_quests/dragon_slayer.toml` (`RS09_LIVE_SCENARIOS=dragon_slayer`): the ported
  stages end to end (below).
- The explorer (`RS09_EXPLORE=guildmaster-dialogue`, crates/headless/explore/guildmaster-dialogue.toml) talks to
  the Guildmaster at each stage live.

## Rules for changes

- Run `suite::quests::` and `cargo xtask quests-oracle --check` (JDK 11). Preserve the quests corpus's 29,819 cases.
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
