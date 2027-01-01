# Lost City (`LostCity`, the swamp warrior, Shamus, the Tree Spirit, the shed to Zanaris)

A port in the quest-content kit (docs/quest-kit.md): the quest that opens Zanaris. The shed door in the Lumbridge
Swamp (2406) takes a player wearing a Dramen staff to Zanaris once the Tree Spirit is dead, the Dramen tree on
Entrana (1292) can be cut only past stage 20, and the dragon longsword and dagger can be equipped only once the quest
is complete. The quest class, its dialogues, its listeners, its NPC class and Entrana's cave monk are ported, each
checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `LostCity` (with `DramenTreeHook` and its login listener) | `world/content/lumbridge/lost_city.rs` | `quests` (docs/quests.md) |
| `WarriorDialogue` (650) | `world/content/lumbridge/warrior_dialogue.rs` | `warrior-dialogue` |
| `ShamusDialogue` (654) | `world/content/lumbridge/shamus_dialogue.rs` | `shamus-dialogue` |
| `ShamusTreeListener` (2409, chop) | `world/content/lumbridge/shamus_tree_listener.rs` | `shamus-tree-listener` |
| `LostCityListeners` (the shed door 2406, the knife on a Dramen branch) | `world/content/lumbridge/lost_city_listeners.rs` | `lost-city` |
| `TreeSpiritNPC` (655) | `world/content/lumbridge/tree_spirit_npc.rs` | `lost-city` |
| `CaveMonk` (656, `region/misc/entrana/dialogue/CaveMonk.java`) | `world/content/entrana/cave_monk.rs` | `cave-monk` |

All the originals except CaveMonk are in `content/region/misthalin/lumbridge/quest/lostcity/`. The live world's
answers are `world/live/lost_city.rs` (the listeners, the hook, the Tree Spirit, Shamus and the pulses), the
dialogue kit's live host (`world/live/content.rs`) and `world/live/quests.rs` (the quest Host).

## What is ported

- `LostCity`: `Quest(LOST_CITY, ...)` with its journal at every stage band (the requirements, Crafting 31 and
  Woodcutting 36, struck through when met), `finish` (3 quest points, the reward lines, the dragon longsword's
  model), `setStage` (hooks `DramenTreeHook` at 20 and unhooks it at 21 and after) and the login listener that
  hooks it for a player at 20 or below. It is in `live::quests::PORTED`.
- `DramenTreeHook`: "chop down" on the Dramen tree at stage 20 without a spirit already out spawns the Tree Spirit
  (655) by the tree, sets `treeSpawned`, makes it attack and shout "You must defeat me before touching the tree!".
- `WarriorDialogue`: the camp's story and the slip about the leprechaun (starts the quest: stage 10), and the
  lines at 10, 20 and 21 and after.
- `ShamusDialogue`: Shamus caught (stage 10): the shed, the Dramen staff and Entrana, then "The leprechaun
  magically disappears." and stage 20; at other stages his short answers.
- `ShamusTreeListener`: the static Shamus (made at boot, invisible); "chop" on his tree with no usable hatchet is
  "You do not have an axe which you have the level to use."; else Shamus appears at his spawn, shouts, and a
  100-tick pulse hides him again once nobody is talking to him.
- `LostCityListeners`: the shed door walks the player through (`handleAutowalkDoor`); from outside with a Dramen
  staff worn past stage 20 (and not teleblocked) it submits the 2-tick pulse: "The world starts to shimmer...", the
  fairy ring teleport to Zanaris, and the finish if the quest is not complete. The knife on a Dramen branch at
  Crafting 31 carves the staff in a 2-tick task; below 31 it is the level dialogue.
- `TreeSpiritNPC`: walks, never respawns; each tick it clears itself without a target, attacks the target when
  out of combat, and clears itself (and the target's `treeSpawned`) once the target is inactive or more than 15
  tiles away; its death by a player at stage 20 sets 21 and sends the dialogue about the branches.
- `CaveMonk`: "None of your business." before the quest and at 10, and from 20 the warning, the choice and the way
  down to the dungeon ([2822, 9774, 0]), draining 2 Prayer when the player has more than 2.

Quest calls go through the quest framework (`rune_mysteries::QuestCall` over `quest_value`), never the save.

Already ported before this port and checked by their own corpora (the quest check only):

- The Dramen tree's woodcutting check (`WoodcuttingListener`, stage 20 or below cannot cut 1292):
  `world/gathering/woodcutting.rs`.
- The cosmic altar's ruins (`MysteriousRuinListener`, "You need to have completed the Lost City quest in order to
  do that."): `world/runecrafting/ruins.rs`.
- The dragon longsword and dagger equip check (`ItemQuestRequirementListener`): `world/global_items2`.

## Services

The dialogue and listener kits' services, plus:

- `quests::Host` gained `bank_contains`, `equipment_contains` (the journal's Dramen staff checks), `hook` and
  `unhook` ([`quests::Hook::DramenTree`]).
- `rune_mysteries::QuestCall` gained `ApiStart` and `ApiFinish` (`startQuest`, `finishQuest`).
- `shamus_dialogue::Host::disappear_shamus`; `shamus_tree_listener::Host` (the static Shamus: init, walks,
  invisibility, teleport to spawn, the dialogue player, the hatchet, the pulse).
- `lost_city_listeners::World` and `tree_spirit_npc::World`, the generic worlds the two classes' bodies run over
  (the live world's and the `lost-city` oracle's recording world).
- The quest kit overlay gained static-NPC members on `NPC` (`NPC(id, Location)`, `init`, `setWalks`, `isWalks`,
  `setInvisible`, `isInvisible`, `getProperties`, `getDialoguePlayer`), `Properties` (`getSpawnLocation`, a
  compile-only `getTeleportLocation`) and `Skills.getPrayerPoints`/`decrementPrayerPoints`; the content kit's
  stand-ins gained `SkillingTool.getHatchet` and a recording `ShamusTreeListener` for ShamusDialogue's
  `disappearShamus`. Every corpus compiled over the overlay was regenerated (counts unchanged).
- The live_world quest scenario runner gained the `equipment` and `skills` keys and the `attack` step (tests/live_quests/README.md).

## Differences from the original

- The knife's `runTask` runs in the Lost City tick list (`Live::lost_city_pulses`), not the player's pulse
  manager, so a walk does not stop it.
- `DramenTreeHook` with no target (an interaction event without a node) is refused by name.
- The static Shamus is made when the live world boots, not when the class is first loaded.

## Not ported

- `NPCContactInterface`'s Chaeldar check (the NPC Contact spell is not ported), `CrestType.FAIRY` (Construction's
  crests), `Tasks.MUTATED_ZYGOMITES` (a slayer task the original does not assign) and `HeroesQuest`'s requirement
  checks (Heroes' Quest is not ported): each is part of a larger system, not a quest check alone.
- Zanaris itself (its NPCs, shops and the fairy rings past the arrival) is not part of this quest's sources.
- No explorer file for ShamusDialogue: Shamus is invisible until his tree is chopped, and the explorer talks to
  NPCs in view (the live scenario talks to him).

## The corpora

- `warrior-dialogue` (`cargo xtask warrior-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::lumbridge::warrior_dialogue`): 513 cases, 36 designed and 477 injected failures.
- `shamus-dialogue` (`suite::content_dialogues::lumbridge::shamus_dialogue`): 244 cases, 24 designed and 220
  injected failures.
- `shamus-tree-listener` (`suite::content_listeners::lumbridge::shamus_tree_listener`): 104 cases, 12 designed and
  92 injected failures.
- `cave-monk` (`suite::content_dialogues::entrana::cave_monk`): 529 cases, 25 designed and 504 injected failures.
- `lost-city` (`cargo xtask lost-city-oracle --check`, replayed by `suite::lost_city::` (crates/server/tests/lost_city.rs)): 53 cases.
  LostCityListeners and TreeSpiritNPC compiled unchanged over a recording world (oracle/lost-city/adapters): the
  registrations, the door from inside and outside at every stage band, with and without the staff, teleblocked,
  the door's pulse, the knife at and below Crafting 31 and its task, the spirit's ticks and its deaths.
- `quests` (docs/quests.md): LostCity's journal at every stage band, its `setStage`, its login listener, the hook
  and its finish (107,302 cases in all).

## The live scenario

`RS09_LIVE_SCENARIOS=lost_city` (tests/live_quests/lost_city.toml): a character with a bronze axe, a worn
Dramen staff and 99 Attack, Strength, Defence and Hitpoints hears the warrior's story (stage 10), chops Shamus's tree and sees him, hears him out until he
vanishes (20), goes to Entrana's dungeon and chops the Dramen tree (the Tree Spirit appears), kills the spirit
in the live combat (its death moves 20 to 21), and opens the shed door from outside: the shimmer, Zanaris and the finish (100,
3 quest points). The knife on a branch is not in the scenario (an item-on-item use; the corpus has it).

## Rules for changes

- Run `suite::content_dialogues::lumbridge::`, `suite::content_dialogues::entrana::`,
  `suite::content_listeners::lumbridge::shamus_tree_listener`, `suite::lost_city::`, `suite::quests::` and the oracles
  `warrior-dialogue`, `shamus-dialogue`, `shamus-tree-listener`, `cave-monk`, `lost-city` and `quests` with
  `--check`, the explorer (`RS09_EXPLORE=warrior-dialogue,cave-monk`) and the live_world `lost_city` scenario.
  Preserve the 513, 244, 104, 529 and 53 cases.
- ShamusDialogue reads the stage band at every Continue, as the original does.
- The shed door walks the player before the outside check reads the location.
- A change to the quest kit overlay regenerates every corpus compiled over it (their provenance hashes it).
