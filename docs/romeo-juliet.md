# Romeo & Juliet (`RomeoJuliet`) — partial port

A port of the quest-content kit (docs/quest-kit.md), **not complete: the quest cannot be started or finished live**.
Romeo, by Varrock's fountain, sends the player to Juliet; her father opposes the match, so Father Lawrence plans a
Cadava potion to make Juliet seem dead; the Apothecary brews it from the cadava berries south-east of Varrock;
Juliet drinks it in a cutscene, and in a second cutscene Romeo finds her cousin Phillipa instead. What is ported:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `RomeoJuliet` (`content/region/misthalin/varrock/quest/romeo/RomeoJuliet.java`) | `world/content/varrock/romeo_juliet.rs` | `quests` (docs/quests.md) |
| `ApothecaryDialogue` (638, `content/region/misthalin/varrock/dialogue/ApothecaryDialogue.java`) | `world/content/varrock/apothecary_dialogue.rs` | `apothecary-dialogue` |
| `FatherLawrenceDialogue` (640, `.../varrock/dialogue/FatherLawrenceDialogue.java`) | `world/content/varrock/father_lawrence_dialogue.rs` | `father-lawrence-dialogue` |

## What is ported

- `RomeoJuliet`: `Quest(ROMEO_JULIET, 26, 25, 5, 144, 0, 1, 100)`, its journal by the repository's stage (the
  original's stage-20 string literal `"...message + 7+ 7); take back"` kept) and `finish` (returns at once when the
  quest is complete; the reward lines, the potion's model, the tab). It is in `live::quests::PORTED`.
- `ApothecaryDialogue`: the four topics (the strength potion: the red spiders' eggs, the limpwurt root and 5 coins
  removed with `remove(Item...)`, the potion added and the Varrock diary's task 1/0 finished), stage 40 (the
  berries asked for: 50), 50 and 60 (the berries handed over: the potion added or dropped, 60; at 60 with the
  potion held or banked the greeting is sent twice, as the original's fall-through does).
- `FatherLawrenceDialogue`: the song before 30, the sermon and the plan at 30 (stage 40), 40, 50 to 70, 100.

## Not ported (the quest's live dead end)

- `RJCutscenePlugin` with its nested `RomeoDialogue` (639): Romeo's whole dialogue (the start at 0, the messages at
  20, the stages to 70) is registered by the cutscene's `register()` and finishes the quest from the cutscene's
  last line (`cutscene.stop(true)`, `quest.finish`). Without it Romeo has no dialogue live, so the quest cannot be
  started live.
- `JulietCutscenePlugin` (the Cadava potion drunk in a copy of region 12597: stage 70) and `JulietDialogue` (637,
  which the cutscene's constructor defines), `RomeoQuestPlugin` (the cadava bushes 23625 to 23627),
  `JulietNPC.isHidden` (hidden from 61 to 99) and `RomeoNPC` (walks).
- Both cutscenes need the activity framework's CutscenePlugin binding as Dragon Slayer's has it
  (`world/dragon_slayer/cutscene.rs`, `world/live/ds_cutscene.rs`, with its own corpus): camera packets, NPCs made
  in a dynamic region, NPC paths and the Pulser. That is the next step of this port.

## Rules for changes

- Regenerate with `oracle/apothecary-dialogue/generate.py` and `oracle/father-lawrence-dialogue/generate.py` (`--java-home <JDK 11>`), check with `python
  tools/run_oracles.py --check-inputs`, replay with `cargo test -p rs09-server --test all --
  suite::quests:: suite::content_dialogues::varrock::`. Preserve the `apothecary-dialogue` (2,318) and `father-lawrence-dialogue` (2,001) cases.
- The explorer's targets (`RS09_EXPLORE=apothecary-dialogue,father-lawrence-dialogue`) walk both NPCs at saved stages; there is no quest
  scenario until Romeo's dialogue is ported.
- The overlay is The Knight's Sword's (oracle/the-knights-sword/stand-ins, with DiaryType.VARROCK).

## Dialogue explorer

`crates/headless/explore/apothecary-dialogue.toml` and `father-lawrence-dialogue.toml`.
