# Tears of Guthix (`TearsOfGuthix`, `JunaDialogue`, `TearsOfGuthixListeners`)

The original Tears of Guthix (`content/region/misthalin/lumbridge/quest/tearsofguthix`). The quest class, Juna's
listener and dialogue file and the chasm's listeners are ported and installed in the live world, and the quest plays
from Juna's story to the reward there: the live scenario `crates/server/tests/live_quests/tears_of_guthix.toml` walks
every stage with real actions. **Not the minigame**: `TearsOfGuthixMinigame` (the Tears cave itself) and the light
creatures' `LightCreatureBehavior` tick are not ported (below).

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `TearsOfGuthix.kt` (journal, companion `daysLeft`, `xpLeft`, `questPointsLeft`, `hasRequirements`, `finish`, `reset`) | `world::content::lumbridge::tears_of_guthix` | the quests corpus (97 `tears` cases) |
| `JunaDialogue.kt` (`JunaDialogue`, both sceneries' talk-to, and `JunaDialogueFile`; the companion's helpers the file calls, `isHandsFree` among them) | `world::content::lumbridge::juna_dialogue` | `tears-of-guthix-files` (2,697 cases) |
| `TearsOfGuthixListeners.kt` (the rocks, the lantern swaps and their lit refusals, the magic stone's bowl, the light creature's `crossTheChasm` and While Guthix Sleeps' menu, the light creature's destination override) | `world::content::lumbridge::tears_of_guthix_listeners` | `tears-of-guthix-listeners` (953 cases) |

The quests corpus compiles the quest class over the framework's recording adapters; its companion's
`System.currentTimeMillis()` is redirected (oracle/quests/Rewrite.java) to the case's clock ("now"), and the journal's
`totalXp` is the case's. `tears-of-guthix-files` (and `tears-of-guthix-listeners`, built the same way) runs on the
listener kit with the quest overlay
(oracle/quest-kit/stand-ins, TearsOfGuthix registered through ClassScanner's QUEST branch) and its own stand-ins
(oracle/tears-of-guthix-files/stand-ins): the quest package's `System` (the clock, answered from the case),
recording `TearsOfGuthixMinigame.startGame`, `LightCreatureBehavior.moveLightCreature` and `ForceMovement.run`; its
generate.py patches in `Skills.getTotalXp`, `Location.create(Location)`, `Animation.RESET`, ContentAPI
`getItemFromEquipment` (original text) and a recorded `forceMove`, and a recorded `Player.teleport`. Each listener
class has its own corpus (a listener port owns one topic): `tears-of-guthix-files` holds Juna's cases and
`tears-of-guthix-listeners` the chasm's, both from one build and one cases module (oracle/tears-of-guthix-files), so
`suite::content_listeners::lumbridge::juna_dialogue` and `::tears_of_guthix_listeners` replay one each.
The services beyond the shared ones are `juna_dialogue::Host` (the clock, the total experience, `startGame`, the
rocks' ForceMovement, the light creature's walk, `forceMove`, `teleport`), answered live by
`world::live::tears_of_guthix`.

Quirks kept: JunaDialogueFile's stage clauses read the repository's stage; `hasRequirements` evaluates all four
checks (quest points first); the stage-100 branch evaluates `daysLeft`, `xpLeft` and `questPointsLeft` with
Kotlin's short circuits, each call reading the clock or the attributes again; `isHandsFree` reads the shield slot
only when no weapon is worn; the stage-0 "Tell me... a story..." menu's placeholder returns to the options after the
Tears' story; the bowl is removed with `removeItem(player, id)` and the quest finished only if it was; the lantern
swaps remove the `with` item first and add both results only when both removals succeed (each `addItemOrDrop`);
rocks 6673 go west from x > 3240, rocks 6672 refuse from x > 3239; `crossTheChasm` moves the light creature to the
player's location, then throws the player to (3229, 9504, 2) from y > 9516, else to (3228, 9527, 2), with
`forceMove(..., 0, 400, null, 2048)`; While Guthix Sleeps is not registered in the original, so its
`hasRequirement` (the messages on) evaluates the quest's requirement table in full, skills and quests, and with them
met the anonymous menu's "Across the Chasm." crosses and "Into the Chasm." locks for two ticks and teleports to
(2538, 5881, 0); the light creature's "use" destination is the player's own tile.

## The live binding

JunaDialogue and TearsOfGuthixListeners are listener-kit ports (`live: true`) the live world registers from the
class scan (world/live/ported/listeners.rs); `world::live::tears_of_guthix` answers `juna_dialogue::Host`:

- the clock (`SystemTime`) and `skills.totalXp` as the quest class reads them;
- the rocks' `ForceMovement.run(..., Animation(1148), Animation(1148), WEST, 13)` on the live ForceMovement pulse,
  its end animation `Animation.RESET` (as All Fired Up's climb);
- `moveLightCreature`: `setNextWalk()` (ticks + 5 + `randomize(10)` on the shared generator), then the projectile
  traversal (world/pathfinding/projectile.rs) over the scene's clipping from the creature to the player, its
  points walked as `Path.walk` does (nothing while movement-locked, the queue reset, each point added);
- ContentAPI `forceMove` (no callback: Agility's plain force move) and `Entity.teleport` (the teleport location).

Named refusal: `TearsOfGuthixMinigame.startGame` (Juna's "Collect as much as you can from the blue streams" with
both hands free) fails with "not ported in the live world: TearsOfGuthixMinigame.startGame"; the Tears cave's
minigame is not ported (docs/live-world.md, the dead-end list).

## The live scenario

`tears_of_guthix.toml` (character `tearsguthix`; ten completed quests worth 43 quest points, Firemaking 49, Crafting
and Mining 20, Attack 99 for a total over 100,000 experience; a rune scimitar wielded): Juna's story and "Okay..."
(1); the magic stone carved with the chisel; the bowl handed to Juna (100, the reward, 44 quest points); back at
Juna the story is told again and, the week and the adventures past, the wielded scimitar keeps the player out
("both hands free"); the bullseye lantern's lens swapped for a sapphire; the lit sapphire lantern used on a light
creature from the chasm's north side. Juna is the multiloc 6657 (varbit 451: 31302 below 2, 31303 from 2); the
`configs` rows give varbit 451 (the class's configs 449, 451, 0, 1, 2).

## Explorer targets

None: Juna is a scenery (the multiloc 6657), and the dialogue explorer's targets are NPCs
(docs/dialogue-explorer.md); the corpus walks every branch of the file and the scenario its live path.

## Not ported

- `TearsOfGuthixMinigame.kt` (the Tears cave: its tab, the walk in, the bowl held, the streams' global tick, the
  rewards and the saved date, experience and points snapshot it sets): refused by name above.
- `LightCreatureBehavior.kt`'s `tick` (the light creatures' wander, radius 20) and `LightCreatureNPC`: the light
  creatures wander as plain NPCs. `moveLightCreature` is ported.
- The magic stone's mining messages (MiningNode's, the comment in TearsOfGuthixListeners): the scenario's save holds
  the stone.

## Rules for changes

- Run `suite::quests` (the quests corpus, `cargo xtask quests-oracle --check` on JDK 11),
  `suite::content_listeners::lumbridge::juna_dialogue` and `suite::content_listeners::lumbridge::tears_of_guthix_listeners`,
  and `cargo xtask tears-of-guthix-files-oracle --check` and `cargo xtask tears-of-guthix-listeners-oracle --check`; keep the case counts above.
- A change to `world/live/tears_of_guthix.rs` or either listener port runs the live scenario
  (`RS09_LIVE_SCENARIOS=tears_of_guthix`).
- The live quest tab's native entry count (`QUEST_TAB_NATIVE` in crates/server/tests/live_world.rs) includes this
  class's `getConfig` (a varbit config, nothing written by `updateVarps`).
