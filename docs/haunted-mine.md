# Haunted Mine (`HauntedMine`)

The original Haunted Mine's quest class (`content/region/morytania/quest/hauntedmine/HauntedMine.kt`). **A partial
port**: only the quest class. The Zealot's dialogue that starts it, the mine's listeners, zones, NPCs (the minecart,
the loading crane, the mischievous ghosts, the possessed pickaxes, the skeletal miners, Treus Dayth), the points
settings interface and both cutscenes are not ported, so the quest cannot be walked in the live world; there is no
live scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `HauntedMine.kt` (journal, `reset`, `finish`, `setStage`, `updateVarps`) | `world::content::morytania::haunted_mine` | the quests corpus (with `LairOfTarn.kt` for its attribute and `ClipMaskSupplier.java` for `GhostClipper`) |

The class is in the live quest registry (`world/live/quests.rs`, `PORTED`), as in the original. Its `updateVarps`
writes varbit 382 (varp 442, bits 19 to 23) at every `syncronizeTab`: at stages 0 to 7 its last write is 8, at 100 it
writes 11, at stage 8 nothing. Desert Treasure keeps the troll child's morph in the same varbit 382
(`varbitChildReunite`: 0 shows 1934, 1 to 5 show 1933), and the original's `QUESTS` is a TreeMap over the `Quests`
enum, where `DESERT_TREASURE` comes before `HAUNTED_MINE`, so Haunted Mine's write is the last at every sync. At 8 or
11 `NPCDefinition.getChildNPC` falls to the last child id, -1, and the troll child shows its base NPC 1932, which has
no options: `processNpcAction` finds no option and the troll child cannot be talked to (the chocolate cake's use-with
still works, it is keyed by 1932). This is the original's collision and the live world keeps it: the
`desert_treasure` scenario's character has Haunted Mine at stage 8 (no writes), and with Haunted Mine at stage 0 it
fails at the troll child's "Hello there." exactly as the original would.

Quirks kept: the journal reads ContentAPI `getQuestStage`, not its argument, and stage 0 calls `limitScrolling`
twice (true, then false); `reset` and `updateVarps` pass the quest's varp id (382) to `setVarbit` as a varbit id;
`updateVarps`'s `<=` tests all pass at low stages, so stage 0 writes varbit 382 seven times (0, 1, 3, 4, 6, 7, 8) and
each test reads the stage again; `reset` removes Lair of Tarn's kill.

## Not ported

- `ZealotDialogue.kt`, `HauntedMineListeners.kt`, `AbandonedMineZones.kt`, `PointsSettingsInterface.kt`,
  `PointsSettingsCutscene.kt`, `TreusDaythCutscene.kt` and the NPC classes (`LoadingCraneNPC`, `MinecartNPC`,
  `MischievousGhostNPC`, `PossessedPickaxeNPC`, `SkeletalMinerNPC`, `TreusDaythNPC`), and `GhostClipper`'s use.
- No live scenario: the quest's content (above) is not ported, so no stage can be reached live.

## Rules for changes

- Run `suite::quests` and `cargo xtask quests-oracle --check` (JDK 11).
- The live registration's seven stage-0 writes of varbit 382 are counted in the live quest tab's native entries
  (`QUEST_TAB_NATIVE` in crates/server/tests/live_world.rs) and make varp 442 native in `reinitVarps` (its `differ`
  list lost "013a"). Keep the collision with Desert Treasure above; keep `desert_treasure.toml`'s Haunted Mine stage
  8 while the scenario talks to the troll child.
