# Gertrude's Cat (`GertrudesCat`, its dialogues, the lumber yard)

A port of the quest-content kit (docs/quest-kit.md). Completing the quest gives the player a kitten as a pet and
lets Gertrude sell more kittens. This port covers the quest class, every dialogue that drives its stages, and every
original class outside `quest/gertrude/` that checks `Quests.GERTRUDES_CAT` when it needs only the quest check. Each
part is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `GertrudesCat` (`content/region/misthalin/varrock/quest/gertrude/GertrudesCat.java`) | `world/content/varrock/gertrudes_cat.rs` | `quests` (docs/quests.md) |
| `GertrudeDialogue` (780) | `world/content/varrock/gertrude_dialogue.rs` | `gertrude-dialogue` |
| `ShilopDialogue` (781) | `world/content/varrock/shilop_dialogue.rs` | `shilop-dialogue` |
| `WiloughDialogue` (783) | `world/content/varrock/wilough_dialogue.rs` (the same body as Shilop's) | `wilough-dialogue` |
| `GertrudesCatDialogue` (Fluffs, 2997) with its pulses | `world/content/varrock/gertrudes_cat_dialogue.rs` | `gertrudes-cat-dialogue` |
| `GCItemOnCat` (`content/global/handlers/item/withnpc/`) with its kittens' pulse, `LumberYardCratePlugin` (`content/region/misthalin/varrock/handlers/`), `FluffNPC`, `LumberKittenNPC`, `SeasonedSardinePlugin` (`content/global/handlers/item/withitem/`), `DoogleLeafInteraction` (`content/global/handlers/scenery/`) | `world/gertrudes_cat/mod.rs` | `gertrudes-cat` |

## What is ported

- `GertrudesCat`: `Quest(GERTRUDES_CAT, 67, 66, 1, 180, 0, 1, 100)` (varp 180: 0, 1 started, 100 done; no
  `getConfig` override), `newInstance` (itself), `drawJournal` (every stage band), `finish` (the base body, the
  reward lines, 1525 Cooking experience, the kitten's model at zoom 240, `setStage(100)`, the kitten drawn by
  `RandomFunction.random(1555, 1560)` summoned as a pet or, with a familiar out, `addItemOrBank`, then the chocolate
  cake and the bowl of stew added or dropped). It is in `live::quests::PORTED`.
- `GertrudeDialogue`: every stage band (0: the story, the quest accepted or declined; 10 to 50; 60: the hug, a full
  inventory, the kitten and the finish; 100: another kitten for sale, refused with a kitten pet out, another pet, a
  familiar, a kitten held or banked, or bought for 100 coins).
- `ShilopDialogue` and `WiloughDialogue`: the brag (0), the price (10: declined, without the coins, or paid: the 100
  coins removed, the item message, `setStage(20)`, which runs even when the removal fails), 20 to 50, and the `id`
  field from the NPC or an Integer argument. The two classes differ only in their ids and their brother's, so they
  share one body (`shilop_dialogue::Lad`).
- `GertrudesCatDialogue` (Fluffs): Talk-with, Pick-up and Stroke at every stage, with Pick-up's and Stroke's
  `Pulse(1, player)` run on the player's pulse manager and Stroke's 7-tick end pulse on the world pulser.
- `world::gertrudes_cat`: GCItemOnCat's four use-with pairs on Fluffs (the milk at stage 20: the bucket back, the
  animation, "Mew!", stage 30; the doogle sardine at 30: stage 40; a raw sardine: "The cat doesn't seem interested in
  that."; the kittens: stage 60, the kitten NPC 761 made at the player and the kittens' `Pulse(1)`: both purr and walk
  to 3310,3510,1, and five runs later the kitten is cleared and Fluffs hides from the player for a minute through the
  `hidefluff` attribute); LumberYardCratePlugin (the fence's Squeeze-under from either side with animation 9221; the
  crates' and the kittens' Search: stage 50 back to 40 when the kittens are neither held nor banked, a one-in-three
  draw that sets `findkitten`, and the next search's kitten at stage 40 with a free slot); FluffNPC's `isHidden`
  (below stage 20, or until the `hidefluff` time); LumberKittenNPC's `init` (`setWalks(false)`), `tick` (the mew and
  hide timers) and `isHidden` (its field, or a stage outside 20 to 50); SeasonedSardinePlugin (doogle leaves on a raw
  sardine); DoogleLeafInteraction (Pick-leaf on the bush 31155). Every outside call is a `Host` method.

Quest calls go through the quest framework (world::live::quests): `Quest.setStage` is the repository's monotonic
`setStage`; ContentAPI `setQuestStage` also synchronises the quest tab. The dialogues reach the quest through
`rune_mysteries::Host::rune_quest` (an unregistered quest answers no stage, as the original's null quest throws).

## Rules for changes

- Run `cargo xtask gertrudes-cat-oracle --check` and `cargo xtask quests-oracle --check` (JDK 11), the kit corpora
  `gertrude-dialogue`, `shilop-dialogue`, `wilough-dialogue` and `gertrudes-cat-dialogue` (`cargo xtask
  <corpus>-oracle --check`), and `cargo test -p rs09-server --test all -- suite::gertrudes_cat:: suite::quests::
  suite::content_dialogues::varrock:: suite::content_registry::`. Preserve the 198 `gertrudes-cat` cases (487
  operations), the 107,302 `quests` cases, and the 1,198, 327, 310 and 475 cases of the four dialogue corpora.
- The live binding runs live_world's `gertrudes_cat` quest scenario (`RS09_LIVE_SCENARIOS=gertrudes_cat`) and the
  explorer's targets (`RS09_EXPLORE=gertrude-dialogue,shilop-dialogue,wilough-dialogue,gertrudes-cat-dialogue`).
- Keep the original's quirks:
  - Shilop's and Wilough's `setStage(20)` follows the payment whether or not the coins were removed.
  - The crates' Search reads the stage again for each comparison; a search of a kitten (an NPC) sends "You search
    the crate." and "You find nothing." before the stage's own lines.
  - `RandomFunction.random(0, 3) == 1` is the draw; LumberKittenNPC's timers draw `random(10, 40)` and
    `random(20, 40)` from the world's shared generator every time they run out.
  - The squeeze compares the player's x with the fence's: from the east the start is 3296,3498, from the west the
    fence's own tile.
  - GCItemOnCat's handlers answer true whatever they did; the kittens' pulse counts to six with no node checks.
  - FluffNPC compares the saved `hidefluff` time with the wall clock (`System.currentTimeMillis`).

## Live world

`world/live/items/gertrudes_cat.rs` binds the library:
- GCItemOnCat's lambdas are native use-with listeners on Fluffs (`GcUse`, dispatched in `items.rs`).
- LumberYardCratePlugin is a `SceneryPlugin::GertrudesCat` handler on the crates' and the fence's `option:` keys
  (dispatched in `global.rs`; no `getDestination`, `walk.rs`) and a content NPC handler on the kittens
  (`ported/npc_options.rs`).
- SeasonedSardinePlugin is use-with handler 92 (`items/milking.rs` dispatches it).
- DoogleLeafInteraction is the `scripts::Interaction::Doogle` interaction on the bush (`scripts.rs`).
- FluffNPC's and LumberKittenNPC's `isHidden` are asked by the NPC renderer (`npcs.rs`); LumberKittenNPC's tick
  runs before each kitten's NPC tick (`npcs.rs`).
- The dialogues are native DialoguePlugins (`ported/gertrude_dialogue.rs`, `ported/gertrudes_cat_dialogue.rs`).

`install_gertrudes_cat` follows the class scan: the `scan.initializable` classes, and GCItemOnCat and
DoogleLeafInteraction when `scan.contentInterfaces` names them.

Named deviations:
- Fluffs and the two lumber kittens are the start-up world's spawned NPCs, which the start-up world constructs as
  base NPCs. The install gives each kitten LumberKittenNPC's fields and its `init` (`setWalks(false)`), and the
  renderer and the tick ask `Live::gc_hidden` and `Live::gc_kitten_tick`.
- The pulses run from `Live::gertrudes_cat_pulses` each tick, not on the world pulser or the player's pulse manager.
  Fluffs' Pick-up and Stroke pulses replace only an earlier Fluffs pulse of the player (the player's other pulses
  are not stopped), and walking does not stop them. They are dropped when their player logs out. The kittens'
  pulse runs on after a logout (the kitten walks home and is cleared), but the `hidefluff` time of a player no
  longer in the world is not set.
- The quest's kitten is summoned right after the quest call returns (`Live::summon_quest_pets`), not inside
  `finish`.

## Refused by name in the live world

- `finish` with a full inventory: `addItemOrBank` beyond the inventory (the kitten with a familiar out) and
  `GroundItemManager.create` of the cake or the stew are refused by name by the quest host (`world/live/quests.rs`),
  which holds neither the bank's definitions nor the ground item manager.

## Not ported

- `GertrudeCatUsePlugin` (`content/global/handlers/item/withnpc/`), a UseWithHandler on Fluffs for the same four
  items: InteractionListeners run before UseWithHandler, so GCItemOnCat answers every use it would register; in the
  original it never runs. The corpus reads it for provenance only.
- `QuestTabUtils` and `Requirement.kt` name `GERTRUDES_CAT` only in their tables: they are the quest framework's.
- Raising the kitten (feeding, stroking, growing into a cat) is the pets' (docs/summoning.md), not this port's.

## The corpora

- `gertrudes-cat` (`cargo xtask gertrudes-cat-oracle --check`, replayed by `suite::gertrudes_cat::`): 198 cases, 487
  operations. `oracle/gertrudes-cat/generate.py` compiles the six classes with `Quests.kt`, `Pulse.java`,
  `IntType.kt` and `ContentInterface.kt` unchanged with Kotlin 1.8.20 on JDK 11, over recording adapters
  (`adapters/`); `RandomFunction`'s `random(a, b)` and `random(max)` are spliced from the original text over a
  recorded `RANDOM.nextInt`, and the packages' `System.currentTimeMillis` is the case's clock. The cases cover every
  registration, each use on Fluffs at every stage band with and without the item, the kittens' pulse to its end,
  both squeezes, every search band with and without `findkitten`, a free slot and the kittens held or banked, each
  draw, both NPC classes' overrides, the sardine and the leaves.
- `gertrude-dialogue`, `shilop-dialogue`, `wilough-dialogue`, `gertrudes-cat-dialogue`
  (`suite::content_dialogues::varrock::<module>`): 1,198, 327, 310 and 475 cases. Each dialogue is compiled unchanged
  over the dialogue content kit with the quest kit overlay; every stage band, topic and item state is covered, and
  Fluffs' pulses run tick by tick through the kit's `pulse` action.
- `quests` (docs/quests.md): `GertrudesCat`'s journal at every stage band and its finish (with and without a
  familiar, a full inventory), 107,302 cases with the other ported quests.
- What the corpora do not establish: the option dispatch and the walks, the force movement, the dialogue
  interpreter, the pulse runners, the NPC renderer and tick, and the quest repository in a world. The scenario
  covers part of that.

## The live scenario

`RS09_LIVE_SCENARIOS=gertrudes_cat` (tests/live_quests/gertrudes_cat.toml), every stage with real actions, from a
fresh character with 100 coins, a bucket of milk and a raw sardine (`goto` only between the places):
1. Gertrude, west of Varrock: the story, the quest accepted (stage 10, the journal names Shilop and Wilough).
2. Shilop in the market: the price paid (the item message, the coins gone, stage 20).
3. The lumber yard's broken fence (31149 at 3295,3498): Squeeze-under from the west onto 3296,3498; the ladder up
   (24354): Fluffs (2997) in view from stage 20.
4. The milk on Fluffs (the runner's `useon` with `holds`: the bucket back, stage 30). The journal is closed again:
   an interaction script (the bush's) does not run while an interface is open.
5. The doogle bush south of Gertrude's house (31155 at 3154,3398): "You pick some doogle leaves."; the leaves on the
   sardine ("You rub the doogle leaves over the sardine.", the doogle sardine held).
6. The doogle sardine on Fluffs (stage 40).
7. A crate below (2620 at 3304,3500) searched until the kitten turns up (the runner's `tries`: the draw is random):
   "You find a kitten! ...", the kittens held, stage 50.
8. The kittens on Fluffs (stage 60: the kittens' pulse).
9. Gertrude: the hug, the kitten and the reward screen's texts, stage 100 and 1 quest point; the journal says
   "QUEST COMPLETE!". The kitten follows as a pet; the pack ends with the bucket, the cake and the stew, and the
   save keeps the stage and the point.

## Dialogue explorer

`crates/headless/explore/gertrude-dialogue.toml` (Gertrude at stages 0, 10, 30 and 100), `shilop-dialogue.toml` (0,
and 10 without the coins), `wilough-dialogue.toml` (10 with 100 coins, and 20) and `gertrudes-cat-dialogue.toml`
(Fluffs upstairs in the lumber yard at stages 20 and 40) give one target per stage band the dialogues read. With
`RS09_EXPLORE=gertrude-dialogue,shilop-dialogue,wilough-dialogue,gertrudes-cat-dialogue`, every target is ok.
