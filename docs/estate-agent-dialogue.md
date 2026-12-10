# `EstateAgentDialogue`

The original `EstateAgentDialogue` (`content/global/skill/construction/EstateAgentDialogue.kt`), ported to
`world::content::global::estate_agent_dialogue` and checked against its own JVM corpus
(`oracle/estate-agent-dialogue`, `fixtures/estate-agent-dialogue`). The recipe is docs/content-porting.md; the
HouseManager, HouseLocation and HousingStyle it calls are `world::construction` (docs/construction.md), checked by
their own corpus.

## What is ported

All of the class: `open` (the NPC argument, the greeting with the server's name), every stage of `handle` (the
no-house menu and buying the starter house for 1000 coins, the lore of houses, the house menu, every move and
redecoration with their More/Previous/Back pages, the guidebook, the skillcape with its purchase),
`configureMove` and `redecorate` (the level, the same location or style, the coins, the Varrock diary tasks 0/11
and 2/7 when in region 12854 and not done yet). `CONSTRUCTION_GUIDE_8463` is an instance property, a new Item at
each construction: the plugin made by `newInstance` builds it then, the registered prototype at its first host
call. Kept as the original has them: stage 13's "Back" (button 4) and stage 33's are not handled (the next
Continue does nothing).

Live (`PORT.live`): NPC 4247 opens it on Talk-to. live_world's `estateagent` (tests/live_dialogues/
estateagent.toml) buys the starter house in Varrock, checks the logout save's `houseData` (Rimmington, basic
wood, the garden at (4, 3) with the exit portal), talks again and is given the guidebook. The dialogue explorer's
`estate-agent-dialogue` targets walk every no-house path with and without the coins.

## The corpus

`cargo xtask estate-agent-dialogue-oracle --check` (JDK 11) compiles the source unchanged over the dialogue
content kit with this port's overlay (`oracle/estate-agent-dialogue/stand-ins`) and reproduces
`fixtures/estate-agent-dialogue`: 647 cases (74 designed, 573 failure cases, 112,648 recorded calls). `cargo test
-p rs09-server --test all suite::content_dialogues::global::estate_agent_dialogue` replays them.

New kit stand-ins (`oracle/content-kit/stand-ins/content/global/skill/construction`): `HouseManager` (recording
"hasHouse", "houseLocation", "setHouseLocation", "houseStyle", "redecorate", "createNewHouseAt" over the case's
`house`; its fields are private, or the Kotlin source in the same package would read them directly),
`HouseLocation` and `HousingStyle` (the pinned constants with the original `hasLevel` and `getName`). The overlay
adds `Player.getHouseManager`, the original `Player.hasItem`, `Player.getLocation` from the case's `at`,
`Location.isInRegion`, `DiaryType.VARROCK`, the original `AchievementDiaryManager.hasCompletedTask` and
`Skillcape.isMaster`.

## Services

- `player.houseManager.hasHouse()`, `location`, `location = `, `style`, `redecorate`, `createNewHouseAt`: `Host`
  members (`house_*`); live they run `world::construction` on the player's manager (world/live/construction.rs),
  each change written to the save view.
- `HouseLocation`/`HousingStyle` constants, `hasLevel`, `levelRequirement`, `cost`, `getName`, `level`: data
  (`world::construction::tables`) and `tutors::Host::static_level`, not calls.
- `player.location.isInRegion(12854)`: `dialogue_dsl::Host::location` and `Host::location_in_region`.
- `achievementDiaryManager.hasCompletedTask`: `content::Services::diary_is_complete`, now answered live from the
  save's diaries; `finishTask`: the Lumbridge Guide's `finish_diary_task`.
- `Skillcape.isMaster`: the original body over `static_level`; `Skillcape.purchase`: the shared tutors service
  (refused live by name, as for the other tutors).
- `inventory.contains`, `remove`, `add`, `hasItem` (inventory, bank, equipment): the shared container services.
- `settings!!.name`: `content::Services::settings_name`.

## Not covered

The real HouseManager (oracle/construction checks its data), the diary and the skillcape purchase bodies (case
inputs and recorded calls), packet bytes, real interfaces or definitions. Live, the skillcape purchase is world::skillcapes' (docs/skillcapes.md).

## Rules for changes

- Run `cargo xtask estate-agent-dialogue-oracle --check` (JDK 11), the replay above, `suite::content_registry::`,
  `suite::construction::` (docs/construction.md) and live_world's `estateagent` scenario. Preserve the 647 cases
  (74 designed, 573 failure cases).
- The overlay's copies of the kit's stand-ins (Player, Location, DiaryType, AchievementDiaryManager, Skillcape)
  must stay alike with their sources: a change there is a change here (rerun this corpus).
- The construction stand-ins are kit stand-ins, compiled into every port; only a port that initialises them hashes
  them. Keep HouseManager's fields private (the Kotlin source shares its package and would read a visible field
  without the recorded getter).
- Keep the reads in the original's order: `configureMove` and `redecorate` ask the diary task first, then the
  level, the current location or style, the coins; the Varrock check reads the player's location after the npc
  line.
