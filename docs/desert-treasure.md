# Desert Treasure (`DesertTreasure`, its dialogues, listeners and bosses)

A port in the quest-content kit (docs/quest-kit.md). The quest class and every dialogue class the quest talks
through are ported, each checked against a JVM corpus. The quest's `InteractionListener`s (the four diamonds'
listeners, `DesertTreasureListeners`, `RasoloTradeListeners`), its two attack MapAreas, the four bosses' and the
ice blocks' `NPCBehavior`s, the standing torches' timer and the queued scripts are written over the live world in
`world/live/desert_treasure.rs` with the original's messages, ids, checks and their order: no corpus checks them
(see "The live binding"). What is left out is listed under "Not ported". The Ancient Magicks spellbook is set by
Azzanadra's finish (the `azzanadra-dialogue` corpus); the ancient altar's spellbook swap (scenery 6552) was ported
before, in `world/live/lunar_spells.rs`.

| Original (`content/region/desert/quest/deserttreasure/`, except where named) | Module (`crates/server/src/world/content/`) | Corpus | Cases |
| --- | --- | --- | --- |
| `DesertTreasure` | `desert/desert_treasure.rs` | `quests` (docs/quests.md), and run by every corpus below | 102,230 in all |
| `ArchaeologistDialogue` with its file (1918) | `desert/archaeologist_dialogue.rs` | `archaeologist-dialogue` | 1,552 |
| `misthalin/digsite/quest/thedigsite/ArchaeologicalExpertDialogue`'s Desert Treasure stages (Terry Balando, 619) | `digsite/archaeological_expert_dialogue.rs` | `archaeological-expert-dialogue` | 1,304 |
| `BartenderDialogue` (1921) | `desert/bartender_dialogue.rs` | `bartender-dialogue` | 1,327 |
| `EblisDialogue` (1923) | `desert/eblis_dialogue.rs` | `eblis-dialogue` | 1,807 |
| `EblisDialogue.kt`'s `EblisCollectionsListeners` | `desert/eblis_collections_listeners.rs` | `eblis-collections-listeners` | 452 |
| `EblisMirrorsDialogue` (1924) | `desert/eblis_mirrors_dialogue.rs` | `eblis-mirrors-dialogue` | 1,159 |
| `AzzanadraDialogue` (1970, 1971) | `desert/azzanadra_dialogue.rs` | `azzanadra-dialogue` | 477 |
| `MalakDialogue` (1920) | `desert/malak_dialogue.rs`, live `world/live/ported/malak_dialogue.rs` | `malak-dialogue` | 2,243 |
| `RuantunDialogue` (1916) | `desert/ruantun_dialogue.rs` | `ruantun-dialogue` | 1,225 |
| `misc/entrana/dialogue/HighPriestEntranaDialogue` (216) | `entrana/high_priest_entrana_dialogue.rs` | `high-priest-entrana-dialogue` | 913 |
| `TrollChildDialogue` (1932) | `desert/troll_child_dialogue.rs` | `troll-child-dialogue` | 1,218 |
| `IceTrollDialogue` (1935) | `desert/ice_troll_dialogue.rs` | `ice-troll-dialogue` | 659 |
| `FatherAndMotherTrollDialogue.kt`: `FatherTrollDialogue` and its chat files (1943) | `desert/father_troll_dialogue.rs` | `father-troll-dialogue` | 1,318 |
| `FatherAndMotherTrollDialogue.kt`: `MotherTrollDialogue` (1945) | `desert/mother_troll_dialogue.rs` | `mother-troll-dialogue` | 1,313 |
| `RasoloDialogue` (1972) | `desert/rasolo_dialogue.rs` | `rasolo-dialogue` | 2,304 |
| `desert/bandits/handlers/BanditDialogue` (1926) | `bandits/bandit_dialogue.rs` | `bandit-dialogue` | 1,223 |

`dt.rs` holds what the dialogues share: the quest stage and sub-stage calls (`getSubStage`/`setSubStage` over the
`/save:quest:deserttreasure-*` attributes), `onQuestStages` over the quest service and the builder defaults. Every
dialogue is a `DialogueBuilderFile` port over `dialogue_dsl::builder` (Archaeologist's was the first) except the
High Priest's and the bandits' plain `DialoguePlugin`s. Every class is registered live (`PORT.live`), and
`DesertTreasure` is in `live::quests::PORTED`.

## What is ported

- `DesertTreasure`: `Quest(DESERT_TREASURE, 45, 44, 3, [440, 358, 0, 1, 15])`, its journal at every stage (the six
  quests and four skills of `hasRequirements` in their order), `setStage` and `updateVarps` (varbit 358),
  `reset` and `finish` (3 Quest Points, 20,000 Magic experience, "Ancient Magicks").
- The dialogues at every stage they read: the etchings (0 to 1), Terry's translation (1 to 3), the partnership (3 to
  5), the bartender's beer and the four diamonds (5 to 6), Eblis's story and ingredients (6 to 8, with
  `EblisCollectionsListeners`' hand-ins), the mirrors (8 to 9), Malak's deal, the pot of blood and the Diamond of
  Blood (blood sub-stages 0 to 100: `manualHit` 5 live through the combat pulse's impact), Ruantun's silver pot, the
  High Priest's blessing (every pot of the chain), the troll child's cake and diamond (ice sub-stages), the ice
  trolls, the troll parents (their reunion's fade script, the chat files), Rasolo (the cross, the ring: shadow
  sub-stages), the bandits' random greeting, and Azzanadra's finish (stage 10 to 100, the ancient spellbook set and
  sent).

## The live binding

`world/live/desert_treasure.rs` (no corpus; it runs in live_world's `desert_treasure` scenario):

- `DesertTreasureListeners`: the obelisks (a wrong diamond, the right one at Magic above 50: varbit, the inserted
  attribute, all four: stage 10), the pyramid entrances (sealed until all four), the pyramid's eight ladders, the
  sarcophagi, the backdoor tunnel (after the quest), the portal. The mirrors' look-into is refused by name.
- `DiamondOfBloodListeners`: the spice and garlic-powder pot conversions, raw garlic refused, the blessed pot of
  blood on the tomb: Dessous made a tick later at (3570, 3405, 0), not walking, attacking the player.
- `DiamondOfSmokeListeners`: the burnt chest (the four torches lit: smoke sub-stage 1, the warm key), the gates 6451
  and 6452 (the key, `unlockedgate`, Fareed made at the first entry at sub-stage 1, the diamond returned after 100),
  the dark hole, the standing torches (Firemaking 50; `StandingTorchTimer`: 250 ticks, then the burn-out message).
- `DiamondOfIceListeners`: the cake on the troll child (sub-stage 1 and its anonymous file), the ice gates, the cave
  entrance and exit (lock 3, animation 2796, the teleport as a queued script after 3 ticks), the iced-over cave, the
  ice ledge (spiked boots), the upper gates, the ice blocks' talk-to and smash-ice.
- `DiamondOfShadowListeners`: the hidden ladder, the ring of visibility's equip and unequip (varbit 393), the secure
  chest (its anonymous file, `pickAttempt`'s three locks: `getSkillSuccessChance(52, 128, Thieving)` each, a snapped
  pick, 3 damage and poison on a failure; the Gilded Cross).
- `RasoloTradeListeners`: Rasolo's shop.
- `IceAreaAttack`, `ShadowDungeonAttack` and `ShadowDungeonWarning` (MapArea zones): Kamil made at ice sub-stage 2,
  Damis at shadow sub-stage 3 (its chat), the Diamond of Shadow returned after 100 (by the attack area past stage 9, by
  the warning area at 2726 to 2728, 5072 at stage 9); the walls' warning at sub-stage 3 needs the warning attribute
  already true (the original only reads it).
- The bosses (`DessousMeleeBehavior`, `FareedBehavior`, `KamilBehavior`, `DamisBehavior`): made per player and kept
  in `DtWorld::bosses` in place of the instance attributes; only their player may attack them ("It's not after
  you..."); the tick clears a boss whose player left or that strayed past its walk radius (Kamil 1.5 times) with its
  farewell message; the deaths' sub-stages and rewards (Dessous's anonymous file, Kamil's line, Fareed's diamond,
  Damis's second form 1975 at full lifepoints and its diamond drop, with its `queueScript(self, 2, NORMAL)`: "Now I
  show... you... my true power!" and attack speed 3; the second form's prayer drain of 5).
- `FatherTrollBehavior`, `MotherTrollBehavior`: the killing blow refused (the block back at full lifepoints), the
  frozen varbits, both freed: the reunion varbit and the chat; one freed: its line, both from the block's
  `queueScript(self, 1, NORMAL)` a tick later. `NPC.getShownNPC` resolves the block's child for the attacker
  (continueAttack's "smash-ice" check, live/combat/behaviour.rs).
- An NPC's `queueScript` asked for in a player's tick (a combat hit: the script host holds the canonical state then)
  is kept in `DtWorld::npc_scripts` and handed to the NPC's own queue as the next tick starts, with the tick it was
  asked for (`ScriptCall::QueueFrom`), so it runs at the original's `max(ticks + 1, ticks + delay)`; the NPC's tick
  runs it (Entity.tick's preMovement, live/npcs.rs).
- `IceTrollBehavior` (1936 to 1942): from stage 9 the first five kills set the kill count and the cave entrance's
  varbit 378 ("A chunk of ice falls away from the cave entrance...").
- A logout clears the player's bosses and torch timers.

## Refused by name in the live world

- The mystical mirrors' look-into cutscenes (`*MirrorLookCutscene`): `content::refused`, listed in
  docs/live-world.md's dead ends.
- The Archaeologist's "Read book" at stage 3 (`BookInterface.openBook(player, FANCY_BOOK_3_49,
  TranslationBook::display)`): the translation book is not ported; the dead-end rule closes the dialogue.

## Not ported

- The tomb's split (`replaceScenery` 6438, `animateScenery` 1915), the eight bat projectiles and the jump-out
  projectile of `DiamondOfBloodListeners`; Dessous's ranged form (1915), its prayer transform, teleport-near and hiss.
- Kamil's freezing special; Fareed's magic neutralizing and the weapon drop of an unprotected melee hit; Damis's
  500-tick revert (`transformNpc(self, 1975, 500)` is a permanent transform here).
- `PyramidArea` (its mummies `MummyNPC`, scarabs `ScarabNPC`, the trapdoor), `ComicalTrippingIceArea`,
  `TranslationBook` (refused above).

## The live scenario

`crates/server/tests/live_quests/desert_treasure.toml` plays the quest from the Archaeologist's first line to the
ancient altar with real actions: every dialogue (the steps follow the explorer's recorded screens), Eblis's
hand-ins, the pots, the four torches, the chest and gate, the cake, the ice gate, cave, ledge and upper gate, the
ice blocks smashed, five ice trolls killed for the cave, the secure chest, the ring, the hidden ladder, the four boss fights (Dessous, Fareed, Kamil,
Damis in both forms) and their deaths' rewards, the obelisks, the pyramid's door and ladders, Azzanadra's finish
and the altar's swap back. Two states come from the save: the six prerequisite quests complete, and the shadow
sub-stage 2 that the secure chest's lockpicking leaves (three rolls of `getSkillSuccessChance(52, 128, 99)`, 50.4 %
each: about one success in eight, not walkable deterministically).
Between areas the scenario moves with `goto` (the travel itself is not the quest's): to the tomb's north side, the
ice gate's plane, each obelisk, and next to each pyramid level's ladder, because the pyramid's mazes (doors 6526 and
6529) and `PyramidArea`'s traps are not ported or walked. The pyramid door's autowalk locks the player for 4 ticks and
each ladder's climb for a few more, so a `pause` follows each (a click inside a lock is dropped, as in the original).
The ice blocks follow two of the original's quirks: the freeing hit is `lifepoints + 1` before the lifepoints are reset,
so a block freed by its first hit dies and its death clears the queued line; the scenario attacks until the frozen
varbit (380 or 381) reads 1 and then talks. `MotherTrollDialogue` is registered on 1950, while Talk-to opens the
block's key 1945, so talking to the mother opens nothing; the scenario talks to the father (1943) both times.
`desert_treasure_lockpick.toml` walks Rasolo's first meeting (shadow sub-stage 1) and the lockpick's first lock
attempt on the chest.
`desert_treasure_shadow_return.toml` walks into `ShadowDungeonWarning`'s area at stage 9 with the shadow sub-stage at
100 (set by the save) and no diamond, and takes the Diamond of Shadow it drops at 2739, 5088.
The runner gained, for these: a varbit tab config (DesertTreasure's `[440, 358, 0, 1, 15]`, by `configs` rows of
`[stage, varbit, value]`), `useon` waiting for a game message, `attack` waiting for the dialogue a hit opens, and
`take = [id]` (the drop where the client sees it), `attack` with `varbit = [id, value]` (re-attacks until the
varbit reads the value), `press = "end"` (continues the chatbox's last text, skipping the music and resent
interfaces) and a scenery `reach` checked on the player's plane.

## Rules for changes

- Run `suite::content_dialogues::desert::`, `suite::content_dialogues::digsite::archaeological_expert_dialogue`,
  `suite::content_dialogues::entrana::high_priest_entrana_dialogue`, `suite::content_listeners::desert::`, `suite::content_dialogues::bandits::bandit_dialogue`,
  `suite::quests::` and the oracles `archaeologist-dialogue`, `archaeological-expert-dialogue`,
  `bartender-dialogue`, `eblis-dialogue`, `eblis-collections-listeners`, `eblis-mirrors-dialogue`,
  `azzanadra-dialogue`, `malak-dialogue`, `ruantun-dialogue`, `high-priest-entrana-dialogue`,
  `troll-child-dialogue`, `ice-troll-dialogue`, `father-troll-dialogue`, `mother-troll-dialogue`, `rasolo-dialogue`,
  `bandit-dialogue` and `quests` with `--check` (JDK 11). Preserve the 1,552, 1,304, 1,327, 1,807, 452, 1,159, 477,
  2,243, 1,225, 913, 1,218, 659, 1,318, 1,313, 2,304 and 1,223 cases.
- A change to `world/live/desert_treasure.rs` (no corpus) runs the live_world `desert_treasure` scenario and keeps
  the original's messages, ids and check order; the listeners' registrations follow the scanned classes.
- `malak-dialogue`, `father-troll-dialogue` and `mother-troll-dialogue` carry their own stand-ins (the
  `ImpactHandler` `manualHit`, `ContentAPIDoors.kt`'s compile-only overlay calls); `troll-child-dialogue` wraps the
  constant-name check (its source's comment names `NPCs.TROLL_CHILD_1932`, which ConstLib lacks).
- Anonymous Kotlin `DialogueFile`s have the simple name "" (the native `class_name`).
- Run the dialogue explorer on the fifteen target files (`crates/headless/explore/<topic>.toml`):
  `RS09_EXPLORE=archaeologist-dialogue,archaeological-expert-dialogue,bartender-dialogue,eblis-dialogue,eblis-mirrors-dialogue,azzanadra-dialogue,malak-dialogue,ruantun-dialogue,high-priest-entrana-dialogue,troll-child-dialogue,ice-troll-dialogue,father-troll-dialogue,mother-troll-dialogue,rasolo-dialogue,bandit-dialogue
  cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`.
  Malak's stage 9 question loop needs `RS09_EXPLORE_DEPTH=140` (at the default 80 two paths stop at the depth
  limit; at 140 all 50 paths close, join or loop: worst ok).
