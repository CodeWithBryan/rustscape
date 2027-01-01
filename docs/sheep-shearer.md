# Sheep Shearer (`SheepShearer`, Fred the Farmer, the shearing)

A port of the quest-content kit (docs/quest-kit.md). Farmer Fred, north-west of Lumbridge, pays for 20 balls of
wool. This port covers the quest class, both dialogues that drive its stages, and SheepBehavior's shear option in
the live world (the library was already ported, docs/equipment-registers.md). Each part is checked against a JVM
corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `SheepShearer` (`content/region/misthalin/lumbridge/quest/sheepshearer/SheepShearer.kt`) | `world/content/lumbridge/sheep_shearer.rs` | `quests` (docs/quests.md) |
| `FredTheFarmerDialogue` (758, `content/region/misthalin/lumbridge/dialogue/`) with `SSFredTheFarmerDialogue` (`quest/sheepshearer/`) | `world/content/lumbridge/fred_the_farmer_dialogue.rs` | `fred-the-farmer-dialogue` |
| `SheepBehavior` (`content/global/handlers/npc/`): the shear option, live | `world/creatures/sheep.rs` (library), `world/live/items/sheep.rs` | `equipment-registers` |

## What is ported

- `SheepShearer`: `Quest(SHEEP_SHEARER, 28, 27, 1, 179, 0, 20, 21)` (varp 179: 0, 20 started, 21 done; no
  `getConfig` override), `newInstance` (itself), the companion's `getBallsOfWoolDelivered` (the saved
  `sheep-shearer:num-balls-of-wool-delivered`), `getBallsOfWoolRequired`, `getBallsOfWoolToRemove` and
  `getBallsOfWoolToCollect` (each reads the attribute and the inventory again), `drawJournal` (0; 10 and 90: the
  wool still to collect, or enough; 100; any other stage draws only the base body) and `finish` (the base body, the
  shears' model at zoom 240, the three reward lines, 150 Crafting experience, 60 coins with `addItemOrDrop`, both
  saved attributes removed). It is in `live::quests::PORTED`.
- `FredTheFarmerDialogue`: the angry greeting at stage 0 and from 100 (the three topics, "I'm looking for a quest."
  only before the quest starts), the file opened straight away between 1 and 99, and the lost and kill branches.
- `SSFredTheFarmerDialogue`: the offer (every topic: The Thing, the worry, the shearing and the spinning lessons,
  "Yes okay. I can do that." starting the quest and setting stage 10), the progress at 10 (none held, some held:
  the balls removed and counted with `deliverBallsOfWool`, "You give Fred N balls of wool", the last ones setting
  stage 90), the payment at 90 (`finishQuest`), and the penguin sheep's story with the player's name.

Quest calls go through the quest framework (world::live::quests). The dialogues reach the quest through
`rune_mysteries::Host::rune_quest`. `quests::Host` gained `api_amount_in_inventory` (ContentAPI
`amountInInventory`) for the companion's counts.

## Rules for changes

- Run `cargo xtask quests-oracle --check` and `cargo xtask fred-the-farmer-dialogue-oracle --check` (JDK 11), and
  `cargo test -p rs09-server --test all -- suite::quests:: suite::content_dialogues::lumbridge::fred_the_farmer_dialogue
  suite::equipment_registers::`. Preserve the 107,302 `quests` cases and the 1,371 `fred-the-farmer-dialogue` cases.
- The live binding runs live_world's `sheep_shearer` quest scenario (`RS09_LIVE_SCENARIOS=sheep_shearer`) and the
  explorer's targets (`RS09_EXPLORE=fred-the-farmer-dialogue`).
- Keep the original's quirks:
  - `getBallsOfWoolToCollect` reads `getBallsOfWoolRequired` twice (once itself, once through
    `getBallsOfWoolToRemove`); each read is a recorded attribute and inventory call.
  - The journal's stage-90 branch is stage 10's: at 90 it still counts the wool from the inventory.
  - Fred's file removes the balls before it counts them: a failed removal still adds the count.
  - The quest's `addItemOrDrop` adds the 60 coins as one stack (coins stack); a non-stacking amount is added one
    item at a time, as ContentAPI does.

## Live world

- The quest class is in `live::quests::PORTED`; the quest host's `addItemOrDrop` now adds stacking amounts as one
  stack and other amounts one by one (it refused every amount above 1 before).
- The dialogue is a kit DialoguePlugin: FredTheFarmerDialogue overrides no `newInstance`, so the live world builds it
  reflectively (`content::ardougne::pc::new_instance`).
- `world/live/items/sheep.rs` binds SheepBehavior's "shear" (`defineListeners`' catch-all NPC option, registered when
  the class scan names the class): the listener is a native function (`SheepFn`, dispatched in `items.rs`); the
  library's `creatures::Host` calls that only sheep reach (the NPC's chat and animation, lock and unlock, the
  force walk away, free slots, `hasOption`, the transform to the sheared sheep and back) are answered there. The
  sheared sheep's 80-tick pulse runs from `Live::sheep_pulses` each tick, not on the world pulser.

Named deviations:
- `SheepBehavior.tick` (the bleat, a draw of `random(35)` each tick) is an NPCBehavior the live world does not
  install: nothing calls it, so it is not refused; the sheep do not bleat.

## Not ported

- `SheepBehavior.tick` in the live world (above); the library has it.
- `LumbridgeGuideDialogue`'s Sheep Shearer mention and `QuestTabUtils`/`Requirement.kt`'s table entries: they are
  their own ports' and the framework's.

## The corpora

- `quests` (docs/quests.md): `SheepShearer`'s journal at every stage band (0, 5, 10 and 90 with the delivered count
  and the balls held in each combination, 99, 100, 101), its finish (with and without room), a second finish,
  `start`, `setStage`, `getConfig`, `toString`, the scan and the requirement checks; 107,302 cases with the other
  ported quests.
- `fred-the-farmer-dialogue` (`suite::content_dialogues::lumbridge::fred_the_farmer_dialogue`): 1,371 cases (53
  designed, 1,318 injected failures). Both classes are compiled unchanged with `SheepShearer.kt` over the dialogue
  content kit with the quest kit overlay; every stage band, topic and held count is covered.
- What the corpora do not establish: the option dispatch and the walk to the sheep, the dialogue interpreter, the
  spinning wheel, and the quest repository in a world. The scenario covers that.

## The live scenario

`RS09_LIVE_SCENARIOS=sheep_shearer` (tests/live_quests/sheep_shearer.toml), every stage with real actions, from a
fresh character with shears and 18 balls of wool (`goto` only between the places):
1. Fred, north-west of Lumbridge: the offer, the spinning lesson topics, the quest accepted (stage 10; the journal
   asks for 2 more balls).
2. Two sheep (43) south of the farm sheared ("You get some wool.").
3. The spinning wheel on Lumbridge Castle's first floor: the wool spun into the 19th and 20th balls (the runner's
   `button` step with an opcode, and `holds`); the journal says there is enough wool.
4. Fred: the 20 balls given (stage 90), the payment, the reward screen's texts, stage 100 and 1 quest point; the pack
   ends with the shears and 60 coins, and the journal says "QUEST COMPLETE!".

## Dialogue explorer

`crates/headless/explore/fred-the-farmer-dialogue.toml` gives Fred at stages 0, 10 (no wool) and 100. With
`RS09_EXPLORE=fred-the-farmer-dialogue`, every target is ok.
