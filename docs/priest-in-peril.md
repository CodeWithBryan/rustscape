# Priest in Peril (`PriestInPeril`, King Roald, the Paterdomus temple, Drezel)

A port in the quest-content kit (docs/quest-kit.md): the quest that opens Morytania. The Paterdomus temple's holy
barrier (3443) lets a player through only once the quest is complete, and Wolfbane (2952) can be equipped only
then (ItemQuestRequirementListener, already in world::global_items2). The quest class, its dialogues, its option
handler, its use listener and its two NPC classes are ported, each checked against a JVM corpus:

| Original (`content/region/misthalin/quest/priestinperil/`) | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `PriestInPeril` | `world/content/misthalin/priest_in_peril.rs` | `quests` (docs/quests.md), and run by the three dialogue corpora |
| `KingRoaldPIPDialogue` (King Roald's quest file) | `world/all_fired_up.rs` (`pip_handle`) | `all-fired-up` (docs/all-fired-up.md) |
| `DoorPerilDialogue` (54584) | `world/content/misthalin/door_peril_dialogue.rs` | `door-peril-dialogue` |
| `PriestInPerilOptionPlugin` | `world/content/misthalin/priest_in_peril_option_plugin.rs` | `door-peril-dialogue` |
| `DrezelDialogue` (7690) | `world/content/misthalin/drezel_dialogue.rs` | `drezel-dialogue` |
| `DrezelMonumentDialogue` (7707) | `world/content/misthalin/drezel_monument_dialogue.rs` | `drezel-monument-dialogue` |
| `PriestInPerilUseListener` | `world/content/misthalin/priest_in_peril_use_listener.rs` | `priest-in-peril-use-listener` |
| `TempleGuardianNPC` (7711), `MonkOfZamorakNPC` (1046) | `world/npc_classes` (`Class::TempleGuardian`, `Class::MonkOfZamorak`) | `npc-classes` (docs/npc-classes.md) |

The live world's answers are `world/live/ported/priest_in_peril_option_plugin.rs` (the option handler's Host and
the scenery half of ported option handler plugins), `world/live/ported/priest_in_peril_use_listener.rs`,
`world/live/quests.rs` (the quest Host) and `world/live/subclasses.rs` (the NPC classes).

## What is ported

- `PriestInPeril`: `Quest(PRIEST_IN_PERIL, ...)` with its journal at every stage band and `finish` (the base body,
  `priest-in-peril:rune` removed, the reward lines "1 Quest Point", "1406 Prayer XP", "Wolfbane dagger", "Route to
  Canifis", the Wolfbane dagger added (on the ground when the inventory is full), `priest_in_peril:key` and the
  rune count removed, 1406 Prayer experience, the dagger's model on the reward screen). It is in
  `live::quests::PORTED`.
- `KingRoaldPIPDialogue`: the quest offered, declined or accepted (start: stage 10), "no news" (to 11), the dog
  killed (12: the king's fury, stage 13), the shouting (13), and the reminders of 14 to 17 and after. It is routed
  from KingRoaldDialogue's "Priest in Peril" option in world::all_fired_up.
- `DoorPerilDialogue`: the voice behind the temple door that `knock-at` opens with the door: the monks' ruse at
  stage 10 (they ask for the dog in the crypt to be killed: stage 11), their laughter at 12, and from 13 the door
  opening (`handleDoor`).
- `PriestInPerilOptionPlugin`: `newInstance` puts the handler under 29 option keys (28 scenery options and the dog's
  attack); `handle` runs the seven monuments' study screen (interface 272, the item model, zoom and angle, the
  inscription) and take-from (a 2 melee hit and "A holy power prevents you stealing from the monument!"), the
  crypt gate (3444, locked to stage 13), the trapdoor (30573) and ladders (30575, 30571), the holy barrier (3443,
  passable once complete), the well (3485), Drezel's cell door (3463: open from 15, talk-through), the coffin
  (30728), the inner gate (3445, from 17), the temple doors (30707/30708: open from 13, knock-at at 10, 12 and 13)
  and the dog (7711: refused at 10, attacked after, "already killed" at 12, stopped from 13).
- `DrezelDialogue`: the temple's story (or its short form) and the plea for help (13 to 14), the key still missing
  (14), the murky water blessed (15), and the escape once the vampire is sealed (16 to 17). `open` names the NPC and
  its definition "Drezel" first.
- `DrezelMonumentDialogue`: the damage to the Salve explained (17 to 18), the fifty essence counted in (18, the
  `priest-in-peril:rune` attribute with the original's arithmetic), the quest finished with the Wolfbane dagger, the
  warning about Morytania (100, once: the saved `talkedDrezel`), then the Nature Spirit greeting or "I heard you
  finished your quest with Filliman!".
- `PriestInPerilUseListener`: the six monuments that swap a tool for its golden copy once, the seventh that swaps
  the golden key for the iron key (again when the iron key is lost before stage 16), the well that fills a bucket,
  the iron key on the cell door (stage 15, Drezel's thanks) and the blessed water on the coffin (stage 16).
- `TempleGuardianNPC`: its death sets stage 11 to 12. `MonkOfZamorakNPC`: its death drops the golden key (2944) at
  its location for the killer while the quest is started. Both cast the killer to `Player` unchecked, as the
  original does. The start-up world registers both (`STARTUP_NPC_CLASSES`).

Quest calls go through the quest framework (`rune_mysteries::Host::rune_quest` and `quest_value`), never the save.

## Services

The dialogue and listener kits' services, plus:

- `priest_in_peril_option_plugin::Host`: the handler put into a scenery definition (`put_scenery_option_handler`,
  live: the definition's `Property::OptionHandler`, found by the scenery InteractPlugin's `SceneryPlugin::Content`),
  `handleDoor` (world::items::doors), the teleport location, a melee impact (`combat_pulse::impact::handle_impact`),
  the combat pulse's `attack` and `stop`, game attributes, the saved `talkedDrezel`, and `NPCDefinition.setName`.
- `priest_in_peril_use_listener::Host`: `NPC.create` and `setName` for the Drezel the cell door makes (constructed,
  never in the world).
- `quests::Host` gained `game_attribute_int`, `game_remove_attribute`, `inventory_add_item` and
  `ground_create_here` for the finish.
- `npc_classes::Host` gained `quest_stage` and `quest_set_stage`.
- The content kit gained the `sceneryOption` op (oracle/content-kit/ops/sceneryOption.java) and
  `content::scenery_option_handler`/`SceneryRef`; the quest kit overlay gained the combat pulse's `attack`/`stop`,
  `Player.getImpactHandler`, `NPCDefinition.setName` and `SavedData.getQuestData`; the content kit's stand-ins gained
  `ImpactHandler`, `QuestData` and a compile-only `NSDrezelDialogue`.

## Refused by name in the live world

- Nature Spirit's `NSDrezelDialogue`, which DrezelMonumentDialogue opens for Nature Spirit's stages 6 to 99 and from
  the greeting's second option: Nature Spirit is not ported.
- `GroundItemManager.create` from the finish when the inventory is full (the dagger on the ground): the quest
  host holds no ground item manager.

## Not ported

- `MorytaniaArea` (content/region/morytania/handlers): the zone that sends a player without the quest out of
  Morytania (Abidor Crank's dialogue and the teleport back). Without it, the live world does not stop a player who
  is already in Morytania. The holy barrier is the gate this port has, and the other ways in are not ported either.
- The fairy rings ALQ, BKR and CKS (`FairyRingInterface`, "to use this ring.") and the Port Phasmatys charter
  (`ShipCharter`, "to go there."): neither the fairy ring interface nor charter ships are ported (docs/ships.md),
  so neither quest check is ported.
- No explorer file for DoorPerilDialogue: the explorer talks to NPCs, and this dialogue is opened by a scenery
  option (the live scenario shows the door instead).

## The corpora

- `door-peril-dialogue` (`cargo xtask door-peril-dialogue-oracle --check`, replayed by
  `suite::content_dialogues::misthalin::door_peril_dialogue`): 948 cases, 223 designed and 725 injected failures;
  3,539 actions. DoorPerilDialogue and PriestInPerilOptionPlugin with PriestInPeril, Quests, Quest, QuestRepository
  and Requirement.kt compiled unchanged over the dialogue content kit with the quest kit overlay: the registrations,
  every option on every scenery at the stages that matter, the dog, the door dialogue's three branches.
- `drezel-dialogue` (`suite::content_dialogues::misthalin::drezel_dialogue`): 479 cases, 29 designed and 450
  injected failures; 8,086 actions. Each stage, the long and the short story, the "No" answer, the water blessed or
  missing.
- `drezel-monument-dialogue` (`suite::content_dialogues::misthalin::drezel_monument_dialogue`): 820 cases, 42
  designed and 778 injected failures; 3,889 actions. Stage 17's explanation, plain and pure essence in several
  amounts (the count's arithmetic), the finish (with room and without), `talkedDrezel`, and the Nature Spirit stages
  (NSDrezelDialogue's construction refused).
- `priest-in-peril-use-listener` (`suite::content_listeners::misthalin::priest_in_peril_use_listener`): 167 cases,
  47 designed and 120 injected failures; 328 actions.
- `quests` (docs/quests.md): PriestInPeril's journal at every stage band and its finish (21,180 cases in all).
- `all-fired-up` (docs/all-fired-up.md): the KingRoaldPIPDialogue cases (259 in all).
- `npc-classes` (docs/npc-classes.md): the two classes' registration, construction, tick and death, with the NPC
  killer, the null killer and the missing quest (881 in all).

## The live scenario

`RS09_LIVE_SCENARIOS=priest_in_peril` (tests/live_quests/priest_in_peril.toml): a character carrying the golden key,
a bucket and a bucket of blessed water asks King Roald for the quest (stage 10), finds the temple door locked from
inside, is set past the dog fight (12: the guardian's death is the npc-classes corpus's), is shouted at by the king
(13), hears Drezel's plea (14; the scenario stands in the cell, since the runner has no wait for the door's
talk-through) and finds the cell door locked, swaps the golden key for the iron key at its monument, unlocks the cell
(15: the iron key used on the door walks to it through `DoorActionHandler.getDestination`, which the live walk now
answers), is pointed to the Salve's water, pours the blessed water on the coffin (16), is sent down to the monument
(17), fills the bucket at the well, hears about the essence (18) and is told 50 are needed, and is turned back by
the holy barrier. The save keeps stage 18. Not in the scenario, because the runner's closing Continue allows no
text after it and an inventory change sends the weight text: Drezel's blessing of the murky water and an essence
hand-in (both in their corpora), and so the finish.

## Rules for changes

- Run `suite::content_dialogues::misthalin::`, `suite::content_listeners::misthalin::priest_in_peril_use_listener`,
  `suite::quests::`, `suite::all_fired_up::`, `suite::npc_classes::` and the oracles `door-peril-dialogue`,
  `drezel-dialogue`, `drezel-monument-dialogue`, `priest-in-peril-use-listener`, `quests`, `all-fired-up` and
  `npc-classes` with `--check`, the explorer (`RS09_EXPLORE=drezel-dialogue,drezel-monument-dialogue`) and the
  live_world `priest_in_peril` scenario. Preserve the 948, 479, 820 and 167 cases.
- 30707 falls through to 30708's case in the original switch: both doors share it.
- The monument's essence count keeps the original's arithmetic (`runes - amt` when fewer are brought, 0 when more,
  the `amt == runes` subtraction); a 25 then 25 hand-in finishes, 26 then 24 does not.
- DrezelDialogue's `open` names the NPC and then its definition before reading the stage.
- The guardian and the monk cast the killer unchecked: an NPC killer fails on the cast, a null one on the
  dereference, and a missing quest after `getQuest`.
- The holy barrier reads `isComplete` from the repository, not the stage.
