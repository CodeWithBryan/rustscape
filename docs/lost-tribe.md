# The Lost Tribe (`LostTribe`, its handlers, dialogues and cutscene)

A port in the quest-content kit (docs/quest-kit.md). The quest gates the Dorgeshuun mines and what reads
`Quests.THE_LOST_TRIBE` elsewhere: the Goblin Village beacon of All Fired Up (world/all_fired_up.rs), the Dorgeshuun
crest and the goblin symbol book's bookcase slot in a house (world/construction), the quest tab and
`Requirement.LOST_TRIBE` (world/quests). Those read the quest through the quest repository and needed no port of
their own once the quest class is ported. The quest class, the seven dialogue classes that speak for it, every
handler in `content/region/misthalin/dorgeshuun/quest/thelosttribe/` except `CaveGoblinMinerNPC`, and the GOBLIN_BOW
override of `Emotes.play` are ported, each checked against a JVM corpus. The quest plays through in the live world
from Sigmund's first line to the reward screen (the live scenario below). "Not ported" lists what is left out, and
none of it gates the quest.

| Original | Module (`crates/server/src/world/`) | Corpus | Cases |
| --- | --- | --- | --- |
| `thelosttribe/LostTribe` | `content/dorgeshuun/lost_tribe.rs` | `quests` (docs/quests.md), and run by every corpus below | 102,230 in all |
| `lumbridge/dialogue/SigmundDialogue` (2082) | `content/lumbridge/lumbridge_sigmund_dialogue.rs` | `lumbridge-sigmund-dialogue` | 1,310 (43 designed) |
| `lumbridge/dialogue/DukeHoracioDialogue`'s `DukeHoracioTLTDialogue` file (741) | `content/lumbridge/duke_horacio_dialogue.rs` | `rune-mysteries` (docs/rune-mysteries.md) | 1,698 (118) |
| `lumbridge/quest/cooksassistant/LumbridgeCookDialogue`'s Lost Tribe branch (278) | `content/lumbridge/lumbridge_cook_dialogue.rs` (ported before) | `lumbridge-cook-dialogue` | unchanged |
| `varrock/quest/shieldofarrav/ReldoDialogue` (2660, 2661) | `content/varrock/reldo_dialogue.rs`, live `live/ported/reldo_dialogue.rs` | `reldo-dialogue` | 788 (158) |
| `goblindiplomacy/GDiplomacyCutscene.GoblinGeneralDialogue` (4493, 4494), the Lost Tribe and post-quest branches | `content/goblinvillage/goblin_general_dialogue.rs` | `goblin-general-dialogue` | 434 (83) |
| `dorgeshuun/dialogue/MistagDialogue` (2084) with `thelosttribe/MistagLTDialogue` | `content/dorgeshuun/mistag_dialogue.rs`, live `live/ported/mistag_dialogue.rs` | `mistag-dialogue` | 715 (109) |
| `thelosttribe/KazgarDialogue` (2085) | `content/dorgeshuun/kazgar_dialogue.rs` | `kazgar-dialogue` | 211 (11) |
| `LostTribeOptionHandler`, `PickaxeOnRubble`, `PickpocketSigmund`, `SigmundChestHandler`, `CaveRockHandler`, `HistoryOfTheGoblinRace`, `CaveZone`, `GoblinFollower`, `LostTribeCutscene`, `Emotes.GOBLIN_BOW.play` | `content/dorgeshuun/lost_tribe_listeners.rs`, live `live/lost_tribe.rs` | `lost-tribe` (suite `suite::lost_tribe_listeners`) | 94 (243 compared operations) |

Every dialogue corpus compiles its class unchanged with the original `LostTribe`, `Quests`, `Quest`,
`QuestRepository` and `Requirement.kt` over the dialogue content kit with the quest kit's overlay
(oracle/quest-kit/stand-ins). `reldo-dialogue` has its own overlay, which is the quest kit's plus the
AchievementDiary statics and ShieldofArrav's plugin stand-ins. `goblin-general-dialogue` adds stand-ins for the
activity and cutscene plugins, `DynamicRegion`, `Pathfinder`, `Repository.findNPC`, the camera packets, `Emotes`
and `Direction`. Every class is registered live (`PORT.live`), and `LostTribe` is in `live::quests::PORTED`.

## What is ported

- `LostTribe`: `Quest(THE_LOST_TRIBE, 84, 83, 1)`, its journal at every stage, `getConfig` (varp 465: 1 below 44, or
  4 once `tlt-hole-cleared` is set; 7 at 44 to 45, 8 at 46 to 49, 9 at 50 to 99, 11 at 100) and `finish`: the base
  body, "1 Quest Point", "3000 Mining XP", "A Ring of Life", "Freedom of the Dorgeshuun mines.", the Mining
  experience and the ring by `addItemOrDrop`.
- `SigmundDialogue` (Lumbridge): who he is and his advice. With Goblin Diplomacy and Rune Mysteries complete and the
  quest not started, he tells of the cellar's damage, starts the quest (stage 10) and saves `tlt-witness`. While the
  quest runs he asks what it was.
- The Duke's `DukeHoracioTLTDialogue`: the investigation allowed (20 to 30), the brooch sent to Reldo (30 to 40), the
  generals' story (44 to 45), the cave goblins (46 to 47), and Sigmund dismissed with the peace treaty written (49 to
  50, varbit 532 = 9).
- The cook's line about the creature (10 to 20) was already in `LumbridgeCookDialogue`'s port.
- `ReldoDialogue`: in full. Shield of Arrav's start and its stages 10 and 20, The Knight's Sword's Imcando dwarves,
  The Lost Tribe's brooch at 40 (42), his small talk, and the Varrock diary (level 1), whose statics refuse live by
  name.
- `GoblinGeneralDialogue`: at stage 43 the legend of the Dorgeshuun and its three answers, then the goblin bow and
  the salute shown (`tlt-goblin-emotes`, both emotes unlocked, varbit 532 = 7, stage 44). After Goblin Diplomacy
  they are bored. Goblin Diplomacy's own branches refuse by name (below).
- `MistagDialogue` and `MistagLTDialogue`: Mistag panics at a surface dweller until the goblin bow greets him (the
  greeting file, stage 46, `mistag-greeted`). At 45 he tells the same story, and at 50 he takes the treaty and starts
  `LostTribeCutscene`. Otherwise he offers the rocks and the way out (`GoblinFollower.sendToLumbridge`).
- `KazgarDialogue`: who he is, and the way to the mine (`GoblinFollower.sendToMines`).
- `LostTribeOptionHandler`: the brooch's look-at (interface 50), the book's read (interface 183 and
  `storeBookInHouse`), the bookcase (the book from stage 41 if it is in neither the inventory nor the bank), the
  crate (the silverware at 48: stage 49), Mistag's and Kazgar's Follow, and the Dorgeshuun doors' refusal line.
- `PickaxeOnRubble`: the pickaxe on the cellar wall (6898, 6903 to 6905). Below stage 30 it gives the vandalism line,
  with no usable pickaxe "You don't have a pick...", below 13 Mining "You need 13 mining". Otherwise it locks the
  player, walks to 3219, 9618, plays the tool's animation, and then "You dig a narrow tunnel" with
  `tlt-hole-cleared` and varbit 532 = 4.
- `PickpocketSigmund`: the key at stage 47, otherwise the thieving refusal.
- `SigmundChestHandler`: the H.A.M. robes with the key at 47 (stage 48).
- `CaveRockHandler`: the markers' look-at (interface 62 with its model) and its `getDestination`.
- `HistoryOfTheGoblinRace`: the book's pages and their buttons, and the close event (the symbol line, stage 43).
- `CaveZone`: the eleven trap tiles. A third of the time the player falls into the swamp caves (3159, 9546, after
  five ticks), and otherwise takes a hit of 1 to 7.
- `GoblinFollower`: the fade, and the teleport to 3319, 9616 or 3232, 9610.
- `LostTribeCutscene`: the Duke and Ur-tag at the Dorgeshuun door, the treaty's lines, the ring and the finish.
- The GOBLIN_BOW override: in region 13206, without `mistag-greeted`, at stage 45 with Mistag within three tiles,
  it opens Mistag's greeting and saves `mistag-greeted`.

## The live binding

`world/live/lost_tribe.rs`. `Lt` answers `lost_tribe_listeners::World` for one player. `install_lost_tribe` puts the
handlers on their item, scenery and NPC definitions when the class scan names the class:

- PickaxeOnRubble is a UseWithHandler (handler 93, in the use-with exclusion list).
- PickpocketSigmund is an `on` listener.
- HistoryOfTheGoblinRace is interface 183's ComponentPlugin.
- CaveZone is a MapZone.
- LostTribeCutscene runs on the Kotlin Cutscene utility (world::activities::cutscene).

Named deviations, all of them timings inside one tick or the next:

- The pulses run at the start of a tick, `delay` ticks after the one they were submitted in. A pulse whose player
  has left the world is dropped.
- HistoryOfTheGoblinRace's `open` runs right after the interface opens. Its close event runs once the close
  returns: right after the tick's packets, or at the start of the next tick.
- The GOBLIN_BOW override's greeting runs right after the emote button's handling returns, after the bow's
  animation and lock.

## Refused by name in the live world

- The SALUTE and GIVE_THANKS emotes' content overrides ("the SALUTE and GIVE_THANKS emotes (content)").
- Reldo's Varrock diary statics (`AchievementDiary.canClaimLevelRewards`, `canReplaceReward`, `flagRewarded`,
  `grantReplacement`: diary rewards are not ported).
- The goblin generals' Goblin Diplomacy branches ("GoblinGeneralDialogue's Goblin Diplomacy branches ...: Goblin
  Diplomacy is not ported").

## Not ported

- `CaveGoblinMinerNPC`: the miners' random mining animation. Nothing in the quest reads it.
- Goblin Diplomacy (its quest class, `GDiplomacyCutscene`'s own cutscene and the generals' Goblin Diplomacy
  branches). The live scenario's character saves Goblin Diplomacy's stage 100.
- The Varrock Achievement Diary rewards behind Reldo's diary option.
- An original gap, kept as it is: the cellar's tunnel mouth cannot be walked through. Walls 6901 and 6906 (3220 and
  3221, 9618, blockwalk 1) are clipped by the original's LandscapeParser whatever varbit 532 shows. The hole they
  show at 532 = 4 (6905, "Squeeze-through") has no handler, so the original answers "Nothing interesting happens".
  The live scenario teleports past the wall (`::tele`, the original's command). This is in docs/live-world.md's
  dead-end list.

## The corpora

- `lost-tribe`: `cargo xtask lost-tribe-oracle --check` (oracle/lost-tribe: generate.py, the adapters, cases.py and
  native.rs, JDK 11) compiles the ten classes and Emotes.java unchanged over recording adapters and reproduces
  fixtures/lost-tribe. `cargo test -p rs09-server --test all suite::lost_tribe_listeners` replays the 94 cases
  natively through oracle/lost-tribe/native.rs (243 compared operations; the suite asserts at least 240).
- The dialogue corpora: `cargo xtask <topic>-oracle --check`, replayed by
  `suite::content_dialogues::<area>::<module>` (lumbridge::lumbridge_sigmund_dialogue,
  lumbridge::duke_horacio_dialogue, varrock::reldo_dialogue, goblinvillage::goblin_general_dialogue,
  dorgeshuun::mistag_dialogue, dorgeshuun::kazgar_dialogue).
- `quests`: LostTribe's journal at every stage, `getConfig` at every band and `finish` (1,745 of the quests corpus's
  cases).

## The live scenario

`crates/server/tests/live_quests/lost_tribe.toml`, run by live_world's `lost_tribe`
(`RS09_LIVE_SCENARIOS=lost_tribe`). The character "losttribe" has a bronze pickaxe and a lit torch (DarkZone darkens
the tunnels without a light source), 20 Mining, Agility and Thieving, and Goblin Diplomacy and Rune Mysteries
saved complete. With real clicks and dialogue presses the scenario does this:

1. Sigmund starts the quest (10), the journal is read, the cook tells of the creature (20), and the Duke allows the
   investigation (30).
2. The pickaxe is used on the cellar wall. The player teleports past the original's blocked tunnel mouth, takes the
   brooch and looks at it, and the Duke sends it to Reldo (40).
3. Reldo remembers the book (42). The bookcase gives it, and reading and closing it gives the symbol line (43).
4. The generals tell the legend and show the emotes (44), and the Duke wants more (45).
5. The player walks the tunnels to Mistag on 23 ground clicks that keep off CaveZone's trap tiles. Kazgar shows only
   once varbit 532 reaches 9. Mistag panics until the GOBLIN_BOW emote button greets him (46), then shows the way
   out (GoblinFollower).
6. The Duke hears of the silverware (47). Sigmund is pickpocketed for the key, his chest gives the robes (48), and
   the hideout's crate gives the silverware (49). The Duke dismisses Sigmund and writes the treaty (50).
7. Kazgar leads to the mine, and Mistag takes the treaty. LostTribeCutscene's lines run to the reward screen (stage
   100, the quest points) and its close.

`Quest.setStage` does not resend the tab config: the original's `syncronizeTab` runs only on `start`, `finish`,
ContentAPI's `setQuestStage` and login. So the scenario reads stages 46 to 49 from the journal. The other stages show
in varp 465, through a sync or through a write of varbit 532 (the varp the client receives then takes the
varbit's value: 4 after the dig, 7 after the generals, 9 with the treaty).

## Rules for changes

- For the listeners, the follower, the zone, the book and the cutscene
  (`world/content/dorgeshuun/lost_tribe_listeners.rs`, `world/live/lost_tribe.rs`), do all of these:
  - Run `suite::lost_tribe_listeners::` and `cargo xtask lost-tribe-oracle --check` (JDK 11), plus the live_world
    `lost_tribe` scenario.
  - Preserve the 94 cases.
  - If you change the live Kotlin `Cutscene` binding (`world/live/activities.rs`), also run docs/activities.md's
    checks.
- For the dialogues, run the `suite::content_dialogues::` replays named above with their oracles' `--check`. Preserve
  1,310 (lumbridge-sigmund-dialogue), 1,698 (rune-mysteries), 788 (reldo-dialogue), 434 (goblin-general-dialogue),
  715 (mistag-dialogue) and 211 (kazgar-dialogue). Run `suite::quests::` and `cargo xtask quests-oracle --check` for
  the quest class.
- The library's bodies call the world in the original's order, with each recorded call as one adapter call. The
  goblin bow reads the region before the attribute.
- Varbit 532 is the tunnel and Kazgar: 4 is the dug hole, 7 the generals' story, 9 the treaty, and NPC 2085 shows
  Kazgar (2086) from 9. Varp 465 is the quest's `getConfig`.
- Run the dialogue explorer on the five targets (`crates/headless/explore/<topic>.toml`, docs/dialogue-explorer.md):
  `RS09_EXPLORE=lumbridge-sigmund-dialogue,mistag-dialogue,kazgar-dialogue,reldo-dialogue,goblin-general-dialogue
  cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`. 12 targets, 32 paths: every path ends cleanly
  except Reldo's diary option, which is `refused-closed` (the diary statics refuse by name).
- The live scenario's chatbox numbers follow the live line wrap. Keep each `expect` short (at most 36 characters, cut
  at a word).
