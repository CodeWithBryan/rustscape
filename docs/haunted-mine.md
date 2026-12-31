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

The class is **not** in the live quest registry (`world/live/quests.rs`, `PORTED`): the live world keeps the
`NotPorted` object (its getConfig and updateVarps skipped, as before). Its `updateVarps` writes varbit 382 at every
`syncronizeTab`, and at stage 0 its last write is 8; Desert Treasure keeps the troll child's reunion in the same
varbit 382 (`varbitChildReunite`), so with the class registered a quest tab refresh can undo it (the original's
collision). With the class registered, the full live_world's `desert_treasure` scenario failed at the troll child
("Hello there." never said); without it, it passes. Registering it needs that collision settled first.

Quirks kept: the journal reads ContentAPI `getQuestStage`, not its argument, and stage 0 calls `limitScrolling`
twice (true, then false); `reset` and `updateVarps` pass the quest's varp id (382) to `setVarbit` as a varbit id;
`updateVarps`'s `<=` tests all pass at low stages, so stage 0 writes varbit 382 seven times (0, 1, 3, 4, 6, 7, 8) and
each test reads the stage again; `reset` removes Lair of Tarn's kill.

## Not ported

- `ZealotDialogue.kt`, `HauntedMineListeners.kt`, `AbandonedMineZones.kt`, `PointsSettingsInterface.kt`,
  `PointsSettingsCutscene.kt`, `TreusDaythCutscene.kt` and the NPC classes (`LoadingCraneNPC`, `MinecartNPC`,
  `MischievousGhostNPC`, `PossessedPickaxeNPC`, `SkeletalMinerNPC`, `TreusDaythNPC`), and `GhostClipper`'s use.
- No live scenario, and no live registration (above).

## Rules for changes

- Run `suite::quests` and `cargo xtask quests-oracle --check` (JDK 11).
- Registering the class live adds its seven stage-0 writes of varbit 382 to the live quest tab's native entry
  count (`QUEST_TAB_NATIVE` in crates/server/tests/live_world.rs, 76 to 83) and makes varp 442 native in
  `reinitVarps` (its `differ` list loses "013a"); see above for why it is not registered.
