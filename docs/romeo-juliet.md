# Romeo & Juliet (`RomeoJuliet`)

A port of the quest-content kit (docs/quest-kit.md). Romeo, by Varrock's fountain, sends the player to Juliet;
her father opposes the match, so Father Lawrence plans a Cadava potion to make Juliet seem dead; the Apothecary
brews it from the cadava berries south-east of Varrock; Juliet drinks it in a cutscene, and in a second cutscene
Romeo finds her cousin Phillipa instead. The quest can be started and finished live
(`live_quests/romeo_juliet.toml`).

| Original (`content/region/misthalin/varrock/`) | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `quest/romeo/RomeoJuliet.java` | `world/content/varrock/romeo_juliet.rs` | `quests` (docs/quests.md) |
| `dialogue/ApothecaryDialogue.java` (638) | `world/content/varrock/apothecary_dialogue.rs` | `apothecary-dialogue` |
| `dialogue/FatherLawrenceDialogue.java` (640) | `world/content/varrock/father_lawrence_dialogue.rs` | `father-lawrence-dialogue` |
| `quest/romeo/RJCutscenePlugin.java` with `RomeoDialogue` (639), `JulietCutscenePlugin.java`, `JulietDialogue.java` (637), `RomeoQuestPlugin.java`, `JulietNPC.java`, `RomeoNPC.java` | `world/romeo_juliet` (library), `world/live/rj_cutscene.rs` (live binding) | `romeo-juliet-cutscenes` |

## What is ported

- `RomeoJuliet`: `Quest(ROMEO_JULIET, 26, 25, 5, 144, 0, 1, 100)`, its journal by the repository's stage (the
  original's stage-20 string literal `"...message + 7+ 7); take back"` kept) and `finish` (returns at once when the
  quest is complete; the reward lines, the potion's model, the tab). It is in `live::quests::PORTED`.
- `ApothecaryDialogue`: the four topics (the strength potion: the red spiders' eggs, the limpwurt root and 5 coins
  removed with `remove(Item...)`, the potion added and the Varrock diary's task 1/0 finished), stage 40 (the
  berries asked for: 50), 50 and 60 (the berries handed over: the potion added or dropped, 60; at 60 with the
  potion held or banked the greeting is sent twice, as the original's fall-through does).
- `FatherLawrenceDialogue`: the song before 30, the sermon and the plan at 30 (stage 40), 40, 50 to 70, 100.
- `RJCutscenePlugin` ("Romeo & Juliet Cutscene", a copy of region 9288): `start` (two Romeos made at the base's
  (30, 37): the first faced east, locked and set not walking but never added nor initialised, the second added
  and initialised), `open` (the dialogue opened with the cutscene, the camera, the player locked), `configure`,
  `register` (RomeoDialogue defined), `fade` (the quest finished again: a no-op once complete), the start and spawn
  locations.
- `RomeoDialogue` (639): every stage's branch (0: the start, 10; 20 with the message held or lost; 30 to 60 with
  the four-topic loop; 70: the cutscene started with the player locked; 100) and the cutscene's script (740 to
  751: the camera moves, the 5- and 12-tick pulses, Phillipa made, walked and added to the cutscene's NPCs; the
  quest finished from the last line after `cutscene.stop(true)`).
- `JulietCutscenePlugin` ("Juliet Cutscene", a copy of region 12597): `start` (Juliet, Phillipa and the father
  made and initialised, the door at the base's (29, 41, 1) removed), `open` (the camera, the faces, the dialogue
  opened with the cutscene, the player locked for 1,000,000 ticks), `configure`, the start location.
- `JulietDialogue` (637): the three answers at 0, the message at 10 (dropped under the player when the inventory
  is full), its loss at 20 (inventory and bank read), 30 to 60 (the potion read with `contains` at open and
  `containsItem` at 951), 70, the default (Romeo the scoundrel), and the cutscene's script (2000 to 2014: the
  drink and faint pulses, the father walked to the player's north, the potion removed, stage 70 and
  `cutscene.stop(true)`; nothing when the potion is gone).
- `RomeoQuestPlugin`: `pick-from` on the bushes 23625 to 23627 (23627 picked bare: two messages; a full inventory:
  the message; otherwise the berries added, the animation, and every third pick, counted by the one plugin
  object's counter over every player and bush, the bush replaced by 23627 for 30 ticks).
- `JulietNPC.isHidden`: every 637 is hidden from a player whose stage is above 60 and below 100.

## Not ported, or different live

- `RomeoNPC` (639's AbstractNPC class): its `init` (`setWalks(true)` around `super.init()`) is ported
  (`romeo_juliet::romeo_init`) and replayed, but the live NPC registry does not construct a RomeoNPC: the
  fountain's Romeo walks by its spawn flag (1) and the cutscene's Romeo is locked by `open`, so nothing differs
  in the walk. Its `tick` body is commented out in the original.
- JulietDialogue's stages 965 to 979 (the cutscene's script without pulses) are unreachable in the original (no
  branch sets 965) and are not ported beyond the corpus's direct `stage` cases. Her stage-70 line ("Quickly! Go
  and tell Romeo the plan!") is unreachable as well: JulietNPC hides her from 61 to 99.
- Live, a pulse whose dialogue's player has left the world ends without running (the cutscene's logout already
  ended the cutscene; the original would run it on a closed session). Every NPC the cutscenes make is transient:
  RJCutscenePlugin's first Romeo, never initialised, is dropped once nothing holds it.
- Long dialogue lines are wrapped live (docs/dialogue-line-wrap.md), as everywhere.

## The corpora

- `quests`, `apothecary-dialogue` (2,318 cases), `father-lawrence-dialogue` (2,001).
- `romeo-juliet-cutscenes` (`cargo xtask romeo-juliet-cutscenes-oracle --check`, `--java-home <JDK 11>`; replayed
  by `cargo test -p rs09-server --test all -- suite::romeo_juliet_cutscenes`): 3,404 cases, 49,714 operations.
  The six classes run unchanged over recording adapters (oracle/romeo-juliet-cutscenes/adapters: the activity
  framework, the dialogue interpreter, entities, paths, scenery, containers, the quest and the camera): each
  override and dialogue stage over every branch's inputs (stages, items held or banked, a full inventory, null
  NPCs and cutscenes, the wrong argument types), the pulses run tick by tick, both cutscenes' scripted walks
  end to end, the bushes' counter across players and bushes, and `isHidden` at every stage.

## Rules for changes

- Regenerate with `oracle/apothecary-dialogue/generate.py`, `oracle/father-lawrence-dialogue/generate.py` and
  `cargo xtask romeo-juliet-cutscenes-oracle` (`--java-home <JDK 11>`), check with `python
  tools/run_oracles.py --check-inputs`, replay with `cargo test -p rs09-server --test all -- suite::quests::
  suite::content_dialogues::varrock:: suite::romeo_juliet_cutscenes`. Preserve the `apothecary-dialogue`
  (2,318), `father-lawrence-dialogue` (2,001) and `romeo-juliet-cutscenes` (3,404) cases.
- Changes to the activity framework or the Dragon Slayer cutscene's binding (world/live/ds_cutscene.rs, whose
  entity and camera calls this binding reuses) also run the `romeo_juliet` scenario.
- The overlay of the two dialogue corpora is The Knight's Sword's (oracle/the-knights-sword/stand-ins, with
  DiaryType.VARROCK).

## Live checks

- `RS09_LIVE_SCENARIOS=romeo_juliet` (`crates/server/tests/live_quests/romeo_juliet.toml`): the whole quest with
  real actions, Romeo to Juliet to Romeo, Father Lawrence, the Apothecary, a bush picked, the Apothecary again,
  the Juliet Cutscene and the Romeo & Juliet Cutscene to the reward screen, five quest points and the journal.
- The explorer (`RS09_EXPLORE=romeo-dialogue,juliet-dialogue,apothecary-dialogue,father-lawrence-dialogue`):
  `crates/headless/explore/romeo-dialogue.toml` and `juliet-dialogue.toml` walk Romeo and Juliet at every stage
  outside the cutscenes (the message held or lost, the potion held); the other two walk the Apothecary and
  Father Lawrence.
  The last run (2026-12-29) left one path that is not `ok`, and it is the original's: Romeo before the quest,
  "Perhaps I could help to find her for you?" then "Sorry Romeo, I've got better things to do right now but"
  ends in a `hang` with the chatbox open, because RomeoDialogue sets stage 50 there and has no `case 50` (Continue
  does nothing until the player walks away). Every other path closed or joined.
