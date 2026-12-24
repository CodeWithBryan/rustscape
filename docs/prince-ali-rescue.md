# Prince Ali Rescue (`PrinceAliRescue`, its dialogues, the Al Kharid toll gates)

The fifth port of the quest-content kit (docs/quest-kit.md). Completing it lets a player through the Al Kharid toll
gates for free, and the Sorceress's Garden's apprentice and OsmanDialogue read it (docs/sorceress-garden.md). This
port covers the quest class, every dialogue that drives its stages, and every original class outside
`quest/princealirescue/` that checks `Quests.PRINCE_ALI_RESCUE` when it needs only the quest check. Each part is
checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `PrinceAliRescue` (`content/region/desert/alkharid/quest/princealirescue/PrinceAliRescue.java`) | `world/content/alkharid/prince_ali_rescue.rs` | `quests` (docs/quests.md) |
| `HassanDialogue` (923) | `world/content/alkharid/hassan_dialogue.rs` | `hassan-dialogue` |
| `LeelaDialogue` (915) | `world/content/draynor/leela_dialogue.rs` | `leela-dialogue` |
| `JoeGuardDialogue` (916) | `world/content/draynor/joe_guard_dialogue.rs` | `joe-guard-dialogue` |
| `TollGateOptionPlugin` (`content/region/desert/handlers/`), `BorderGuardDialogue` (925), `PrinceAliRescuePlugin`, `WigDyePlugin`, `LadyKeliNPC`, `LadyKeliDialogue` (919), `PrinceAliDialogue` (920) with its two pulses, `AggieDialogue` (922), `RopeOnLadyKeli` (`content/global/handlers/item/withnpc/`) | `world/prince_ali_rescue/mod.rs`, `world/prince_ali_rescue/dialogues.rs` | `prince-ali-rescue` |
| `OsmanDialogue` (924, nested in `GardenObjectsPlugin`) | `world/sorceress_garden/osman.rs` | `sorceress-garden` (docs/sorceress-garden.md) |

## What is ported

- `PrinceAliRescue`: `Quest(PRINCE_ALI_RESCUE, 24, 23, 3, 273, 0, 1, 110)` (varp 273: 0, 1 started, 110 done; no
  `getConfig` override), `newInstance` (it defines LadyKeliDialogue, LadyKeliNPC, PrinceAliRescuePlugin and
  WigDyePlugin), `drawJournal` (every stage band, with the rope, paste, skirt and wig lines that depend on the
  inventory), `finish` (the base body, "The chancellor pays you 700 coins.", the reward lines "3 Quests Points" and
  "700 Coins", the coins' model at zoom 230, the 700 coins added or dropped and `guard-drunk` removed). It is in
  `live::quests::PORTED`.
- `HassanDialogue`, `LeelaDialogue` and `JoeGuardDialogue`, on the dialogue content kit with the quest kit overlay:
  every stage band and topic. Hassan starts the quest (10) and finishes it (60), and hands out a jug of water.
  Leela gives the key (30, a new key for 15 coins when it is lost) and the plan (40, 50). Joe takes three beers and
  sets the saved `guard-drunk` attribute (40).
- `world::prince_ali_rescue`: TollGateOptionPlugin's two options on 35549, 35551 and 2882 (Pay-toll: free after
  stage 50, else 10 coins, the autowalk and the `alkharid_gate` stat; Open: BorderGuardDialogue with
  `Repository.findNPC(925)` and the gate); BorderGuardDialogue (its gate from the player's tile, the toll, the free
  pass); PrinceAliRescuePlugin (the guard's Talk-to with its `getDestination`, the prison door 2881 and the jail door
  4639); WigDyePlugin (the yellow dye on the wool wig); LadyKeliNPC (`isHidden` by the `keli-gone` tick, walk radius
  2); LadyKeliDialogue (the boasts, the key's imprint in soft clay); PrinceAliDialogue (the disguise handed over, the
  transforms and the two pulses that turn him back); AggieDialogue (every topic, the dyes, the skin paste);
  RopeOnLadyKeli (Lady Keli tied up at stage 40 or 50 with the guard drunk). Every outside call is a `Host` method.
- `OsmanDialogue` was already ported in world::sorceress_garden; this port turns on its quest stages live.

Quest calls go through the quest framework (world::live::quests): `Quest.setStage` is the repository's monotonic
`setStage`; ContentAPI `setQuestStage` also synchronises the quest tab.

## Rules for changes

- Run `cargo xtask prince-ali-rescue-oracle --check` and `cargo xtask quests-oracle --check` (JDK 11), the kit
  corpora `hassan-dialogue`, `leela-dialogue` and `joe-guard-dialogue` (`cargo xtask <corpus>-oracle --check`), and
  `cargo test -p rs09-server --test all -- suite::prince_ali_rescue:: suite::quests:: suite::content_dialogues::
  suite::content_registry:: suite::sorceress_garden::`. Preserve the 1,663 `prince-ali-rescue` cases (11,755
<<<<<<< HEAD
  operations), the 19,247 `quests` cases, and the 369, 725 and 291 cases of the three dialogue corpora.
- The live binding runs live_world's `prince_ali_rescue` quest scenario (`RS09_LIVE_SCENARIOS=prince_ali_rescue`)
  and the `doors` scenario (`tollone`: the gate's Open asks the border guard).
=======
  operations), the 14,430 `quests` cases, and the 369, 725 and 291 cases of the three dialogue corpora.
- The live binding runs live_world's `prince_ali_rescue` and `prince_ali_rescue_jail` quest scenarios
  (`RS09_LIVE_SCENARIOS=prince_ali_rescue,prince_ali_rescue_jail`) and the `doors` scenario (`tollone`: the gate's Open asks the border guard).
>>>>>>> quests/prince-ali
- Keep the original's quirks:
  - TollGateOptionPlugin's Pay-toll does not read the removal's answer.
  - BorderGuardDialogue compares the player's location again for every tile it names. A gate found from the tile
    replaces the one it was opened with. Without a gate the dialogue ends at once. Option 1 of the toll menu ends
    the dialogue twice when the coins are missing.
  - `inventory.remove(Item...)` removes every item it holds even when one is missing, then answers false.
  - LadyKeliNPC's `isHidden` compares the saved `keli-gone` tick with `GameWorld.getTicks()`, and its dialogue reads
    the world's name from `GameWorld.getSettings()`.
  - PrinceAliDialogue's pulses (50 and 20 ticks) run on the world pulser with no node checks.
  - Every `quest.getStage(player)` comparison reads the stage again.
  - PrinceAliRescuePlugin's `getDestination` names four guard tiles. Two of the four spawned guards (3266,3229 and
    3269,3229) stand on none of them, so the walk goes next to the guard, and BorderGuardDialogue, which finds no
    gate from that tile, ends at once. A guard across the gate from the player has a destination on the other
    side, which the walk cannot reach.
  - AggieDialogue keeps the original's stage numbering, including the branch that stays on the same stage.

## Live world

`world/live/items/prince_ali_rescue.rs` binds the library:
- The scenery plugins are `SceneryPlugin::PrinceAli` handlers on the definitions' `option:` keys (dispatched in
  `global.rs`).
- The border guard's Talk-to is a content NPC handler (`ported/npc_options.rs`), and its `getDestination` runs in
  the walk host (`walk.rs`).
- WigDyePlugin is use-with handler 89 (`items/milking.rs` dispatches it). RopeOnLadyKeli is a native use-with
  listener (`items.rs`).
- The dialogues are native DialoguePlugins. PrinceAliDialogue's pulses are world pulses (bodies in
  `live/host.rs`'s chain).
- LadyKeliNPC's `isHidden` is asked by the NPC renderer (`npcs.rs`).

`install_prince_ali_rescue` follows the class scan's `scan.initializable` and `scan.contentInterfaces` order.
PrinceAliRescue's `newInstance` defines its four classes again, as in the original.

Named deviation: Lady Keli is the start-up world's spawned NPC 919, which the start-up world constructs as a base
NPC. The install gives it LadyKeliNPC's walk radius 2, and the renderer asks `Live::keli_hidden` for it.

OsmanDialogue's quest stages are live too (`world/live/items/sorceress_garden.rs`): `quest_stage` reads the
framework's stage and `set_quest_stage` is the repository's monotonic `setStage`.

## Refused by name in the live world

- `GroundItemManager.create` from the quest class (`finish` with a full inventory: the 700 coins) is refused by name
  by the quest host (`world/live/quests.rs`), which holds no ground item manager. Hassan's jug of water with a full
  inventory is dropped live, through the kit's `ground_create_player` service (Pikkupstix's).

## Not ported

- `NedPARDialogue` (`quest/princealirescue/NedPARDialogue.kt`, the wool wig and the rope from Ned) is a
  `DialogueFile` opened only from `NedDialogue` (`content/region/misthalin/varrock/quest/dragonslayer/`), which is
  Dragon Slayer's and not ported. So in this world there is no wig from Ned. A wig can still be dyed with
  WigDyePlugin, and Aggie, Leela and the rest of the quest are live.
- `QuestTabUtils` and `Requirement.kt` name `PRINCE_ALI_RESCUE` only in their tables. They are the quest
  framework's (docs/quests.md).
- No live check walks Leela's briefing and key, Lady Keli's imprint, Osman's key (stage 30) or Aggie's paste: the
  rescue scenario starts from a save at stage 40 holding the key and the disguise (below). The corpora cover them.

## The corpora

- `prince-ali-rescue` (`cargo xtask prince-ali-rescue-oracle --check`, replayed by `suite::prince_ali_rescue::`):
  1,663 cases, 11,755 operations. `oracle/prince-ali-rescue/generate.py` compiles the nine classes, `Quests.kt`,
  `Pulse.java`, `StatAttributeKeys.kt`, `IntType.kt`, `FacialExpression.java` and `ContentInterface.kt` unchanged
  with Kotlin 1.8.20 on JDK 11, over recording adapters (`adapters/`). The provenance's `scope` lists what the cases
  cover:
  - every registration;
  - both toll options at every quest band, with and without the toll;
  - the border guard from every tile it names, with and without a gate, at every stage and button;
  - the prison door at every stage, with and without Lady Keli gone and the key; the jail door;
  - the guard's destination from each tile;
  - the wig dye; Lady Keli's NPC and dialogue;
  - Prince Ali's hand-over and its pulses run to the end;
  - Aggie's topics;
  - the rope.
- `hassan-dialogue`, `leela-dialogue`, `joe-guard-dialogue` (`suite::content_dialogues::alkharid::hassan_dialogue`,
  `suite::content_dialogues::draynor::leela_dialogue`, `suite::content_dialogues::draynor::joe_guard_dialogue`):
  369, 725 and 291 cases. Each dialogue is compiled unchanged over the dialogue content kit with the quest kit
  overlay; every stage band, topic and item state is covered.
- `quests` (docs/quests.md): `PrinceAliRescue`'s journal at every stage band with every inventory line, and its
  finish (19,247 cases with the other ported quests).
- What the corpora do not establish: the option dispatch, the walk to the gate and the autowalk through it, the
  dialogue interpreter, the pulse runner, the NPC renderer and the quest repository in a world. The scenario covers
  part of that.

## The live scenarios

`RS09_LIVE_SCENARIOS=prince_ali_rescue` (tests/live_quests/prince_ali_rescue.toml), the start:
1. A character with 20 coins asks Hassan for work and starts the quest (stage 10). The journal sends it to Osman.
2. Osman tells it what he needs (stage 20; the journal names the kidnapping).
3. At the Lumbridge side of the toll gate it talks to the border guard south of the gate. The guard's
   `getDestination` tile is 3267,3227, so BorderGuardDialogue finds the gate from it. The character asks where the
   money goes and turns the toll down ("As you wish. Don't go too near the scorpions.").
4. It pays at the gate (35549's Pay-toll, option 4: "You quickly pay the 10 gold toll and go through the gates.",
   on 3268,3227 with 10 coins left). The save keeps stage 20.

`RS09_LIVE_SCENARIOS=prince_ali_rescue_jail` (tests/live_quests/prince_ali_rescue_jail.toml), the rescue, from a
save at stage 40 holding three beers, a rope, the bronze key, the paste, the yellow wig and the pink skirt:
1. In Lady Keli's hideout Joe takes the three beers ("The guard is drunk, and no longer a problem."; `guard-drunk`
   saved).
2. The rope used on Lady Keli (the runner's `useon` step) ties her up: stage 50, Keli hidden.
3. The prison door (2881 at 3123,3243) unlocks with the key ("You unlock the door.").
4. Prince Ali takes the disguise and the key (stage 60, `guard-drunk` removed) and escapes.
5. Hassan pays the reward: the reward screen's texts, stage 100 and 3 quest points.
6. At the gate the guards let it through for free. It ends holding the 700 coins, and the save keeps stage 100, the
   points and no `guard-drunk`.

## Dialogue explorer

`crates/headless/explore/hassan-dialogue.toml`, `leela-dialogue.toml`, `joe-guard-dialogue.toml` and
`prince-ali-rescue.toml` (the border guard and Lady Keli) give one target per stage band the dialogues read.
`sorceress-garden.toml` adds Osman at stage 10. With
`RS09_EXPLORE=hassan-dialogue,leela-dialogue,joe-guard-dialogue,prince-ali-rescue,sorceress-garden`, every target
is ok:
- Hassan: the water given; the 700 coins at stage 60.
- Leela: the key at 30; a lost key bought again for 15 coins at 40.
- Joe: the three beers taken.
- The border guard: 10 coins paid on two paths.
- Lady Keli: 7 paths.
- Osman at stage 10: 6 paths.

Prince Ali and Aggie have no targets.
