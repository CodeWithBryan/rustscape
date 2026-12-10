# The Lumbridge combat tutors

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For the Lumbridge combat tutors (world/content/lumbridge: HarlanDialogue,
  RangedTutorDialogue, MagicTutorDialogue, GameInstructorPlugin and their
  shared tutors::Host; world/live/ported/tutors.rs and npc_options.rs), run
  `cargo xtask harlan-dialogue-oracle --check`, `ranged-tutor-dialogue-oracle
  --check` and `magic-tutor-dialogue-oracle --check` with Python/JDK 11, `cargo
  test -p rs09-server --test all -- suite::content_dialogues::lumbridge::harlan_dialogue
  suite::content_dialogues::lumbridge::ranged_tutor_dialogue suite::content_dialogues::lumbridge::magic_tutor_dialogue
  suite::content_registry::` and the live_world `harlan`, `nemarti` and
  `mikasi` scenarios, plus what a content port runs (docs/content-porting.md). Preserve the
  582, 715 and 835 cases. Keep Harlan's hasBoth count per container and
  item, stage 16 repeating for a held shield, the stage written after a
  refused add's end(); the claim time read before the clock, the refusal
  order (bow, then arrows; inventory, bank, worn), BOW and ARROW built per
  instance (the prototype's at its first getIds), the arrows retried at
  stage 230; Mikasi's scan (x outer, two location reads per tile, droppedBy
  storing the dropper, getDropper read twice, "mind" whenever a mind rune is
  on the tile), worn runes unchecked and the claim without a dialogue. Static
  Item constants are not recorded (the kit's Item stand-in, constant_item)
  and no corpus compares them. The cases verify the dialogue and handler
  logic over the kit's stand-in containers, skills and GlobalData, not
  those services' original bodies; live container behaviour is covered
  only by the three live_world scenarios.
  Skillcape.purchase is world::skillcapes' live (docs/skillcapes.md, live_world `skillcapes`).

## Overview

Harlan (melee, 705), Nemarti (ranged, 1861) and Mikasi (magic, 4707): the three DialoguePlugins of
`content/region/misthalin/lumbridge/dialogue` and the Claim option `GameInstructorPlugin`, ported through the content
kit (docs/content-porting.md) and installed in `rs09-server --world`. Each has its own document and corpus:
docs/harlan-dialogue.md, docs/ranged-tutor-dialogue.md (with GameInstructorPlugin), docs/magic-tutor-dialogue.md.

What a new character gets, exactly as the original gives it:

| Tutor | How | Items | Refused when |
| --- | --- | --- | --- |
| Harlan | Talk-to, "Can you tell me about different weapon types I can use?", the pages, "I'd like a training sword and shield." | training sword 9703, then training shield 9704 | both held in the inventory, bank or equipment (one held: only the other); no inventory room (the dialogue ends) |
| Nemarti | Claim | training shortbow 9705, then 25 training arrows 9706 | a claim less than 30 minutes ago (shared with Mikasi); the bow or the arrows in the inventory, bank or worn; fewer than two free slots |
| Mikasi | Claim | 30 mind runes 558 and 30 air runes 556 | a claim less than 30 minutes ago (shared with Nemarti); runes the player dropped within the 16 x 16 tiles to the north-east; fewer than two free slots; mind or air runes in the inventory or bank (then only the other kind) |

These classes have no ironman check: the original gives the same items to every account type. Harlan has no cooldown.

## What the corpora establish

The 582, 715 and 835 cases verify the dialogue and handler logic of the four classes over the content kit's stand-in
containers, skills, GlobalData, clock and ground items: those services answer from the case, so the corpora do not
compare the original bodies of Container, Skills, GlobalData, GroundItemManager or Skillcape. Live container, skill and
claim-time behaviour is covered only by the three live_world scenarios (`harlan`, `nemarti`, `mikasi`). The static Item
constants (`constant_item`: Harlan's sword and shield, Mikasi's rune constants) are not recorded and so are not compared
by any corpus; only the ids and amounts they carry reach recorded calls.

## Shared services (`world::content::lumbridge::tutors`)

The calls the four classes make outside the dialogue library, one `Host` trait the three ports share, every one
required with no default:

| Service | Original | Recording host (oracle/content-kit/hosts.rs) | Live world (world/live/ported/tutors.rs) |
| --- | --- | --- | --- |
| `constant_item` | a static `new Item(id)` | not recorded (below) | a new item |
| `contains_item`, `add_item`, `free_slots` | `containsItem`, `add(item)`, `freeSlots()` on `getInventory()`, `getBank()`, `getEquipment()` | the case's containers, changed by adds; `room` successful adds | the canonical containers through the items host's `with_container` (the InventoryListeners send the update); the active bank |
| `static_level` | `getSkills().getStaticLevel` | the case's `levels` | the canonical skills |
| `skillcape_purchase` | `Skillcape.purchase` | the case's flag | `world::skillcapes::purchase` over the live player (docs/skillcapes.md) |
| `tutor_claim`, `set_tutor_claim` | GlobalData's tutorClaim | the case's, changed by sets | the saved `GlobalData.tutor_claim` (written with the save) |
| `current_time_millis` | `System.currentTimeMillis()` | the case's `now` | the wall clock |
| `transform` | `Location.transform` | coordinate sums | `Location::new` of the sums |
| `ground_item`, `dropped_by`, `dropper_is` | `GroundItemManager.get`, `droppedBy`, `getDropper() == player` | the case's `ground` entries | `ground_manager::get`, `ground_item::dropped_by`, the stored dropper's node |
| `put_npc_option_handler` | `NPCDefinition.forId(id).getHandlers().put` | recorded and stored for the harness's `option` action | `walk.npc_definition_handlers` (one handler object per class) |

## The kit additions

The oracle side (oracle/content-kit) gained what these classes reach, as recording stand-ins in
`oracle/content-kit/stand-ins`: Container (the same `getAmount`; `containsItem`, `add`, `freeSlots` by container kind),
Player (`getBank`, `getEquipment`, `getSkills`, `getSavedData`, unrecorded getters like `getInventory`), Skills,
Skillcape, SavedData and GlobalData (tutorClaim), GroundItem and GroundItemManager, Location.transform, NPCDefinition
(one per id and case, with its handler map), Item, and a `System` class in the dialogues' package: Java resolves
`System` there before `java.lang`, so the unchanged sources' `currentTimeMillis()` is the case's clock. Harness actions
`registerOption` (an option handler's `newInstance(null)`) and `option` (the handler stored under "option:NAME", then
its `handle`). A case may limit its sweep to the swept action's last calls (`sweepLast`).

Static item constants: the JVM builds `HarlanDialogue.SWORD` once per process, before whichever case first touches the
class, so recording it would make the corpus depend on case order. The kit's Item stand-in leaves an Item built by a
class initialiser unrecorded and unlisted; the native side builds such constants with `constant_item`, which the
recording host keeps apart from the case's items (`constant_item` in oracle/dialogue-dsl/native.rs).

The kit change regenerated Donie's corpus: its rows are byte-identical and only the provenance's source hashes changed;
dialogue-dsl-oracle still reproduces its 3,600 cases.

## The live binding

The three dialogues are live `content::PORTS` and `content::LIVE_NPC_OPTION_HANDLERS` lists GameInstructorPlugin;
`Live::install_ported` registers both in scan order. The NPC InteractPlugin's `getOptionHandler` now reads the
definitions' own handler map before OPTION_HANDLERS, and the legacy arrival defers a content handler's `handle` to run
with the whole world (`Deferred::ContentNpcHandler`). The live destination service answered an option handler's
`getDestination` only for player targets and PickupPlugin: an NPC option handler without an override
(FamiliarNPCOptionPlugin, GameInstructorPlugin) now gets OptionHandler's null, so a Claim from a distance walks to the
NPC. Before, it was refused and the player stood still.

`LumbridgeInstructorNPC` (the AbstractNPC class of these tutors and the skill tutors, walk radius 4) is not ported:
the tutors keep the start-up's NPC behaviour.

## Tests

- `cargo xtask harlan-dialogue-oracle --check`, `ranged-tutor-dialogue-oracle --check` and
  `magic-tutor-dialogue-oracle --check` (JDK 11), and `cargo test -p rs09-server --test all --
  suite::content_dialogues::lumbridge::harlan_dialogue suite::content_dialogues::lumbridge::ranged_tutor_dialogue suite::content_dialogues::lumbridge::magic_tutor_dialogue
  suite::content_registry::`;
- `RS09_LIVE_SCENARIOS=harlan,nemarti,mikasi cargo test -p rs09-server --test live_world` (the cache and the start-up
  template), and the whole live_world.
