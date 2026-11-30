# The Lumbridge skill tutors and the Lumbridge Guide

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- The Lumbridge skill tutors and the Lumbridge Guide
  (docs/lumbridge-tutors.md: Woodsman, Fishing, Mining, Cooking, Crafting
  and Prayer tutors, LumbridgeGuideDialogue; the *-tutor-dialogue,
  miningtutor-dialogue and lumbridge-guide-dialogue oracles and
  `suite::content_dialogues::<area>::<module>` tests, plus the live_world `skilltutors`, `woodsman`
  and `lumbridgeguide` scenarios): preserve the 1,165/460/287/601/227/368/
  1,398 cases. Keep the Woodsman's `freeSlots() == 1` refusal followed by the
  coin check (whose stage replaces 99), the trimmed cape only above one
  mastered skill, the unreachable stages, the mining tutor's "Are there are",
  the Guide's four reads on every pass and second isStaff after end(). None
  of these seven classes gives a starting tool in the original (the combat
  tutors Harlan, Nemarti and Mikasi do give items: #86): never add one here. The Guide's
  quest stages are its own service (the live dialogue host refuses
  getStage); ModeratorZone.teleport and Graphics.send stay named refusals
  live. Java DialoguePlugin field calls are world/content/java_plugin.rs.
- For the Smelting tutor (world/content/varrock:
  SmithingApparenticeDialogue, the Lumbridge Smelting tutor 4904 and the
  Varrock Smithing apprentice 7959; it lives under varrock because the kit
  lays content out by the source's region folder), run `cargo xtask
  smithing-apparentice-dialogue-oracle --check` with Python/JDK 11, `cargo
  test -p rs09-server --test all -- suite::content_dialogues::varrock::smithing_apparentice_dialogue
  suite::content_registry::` and the live_world `smeltingtutor` scenario,
  plus what a content port runs (docs/content-porting.md). Preserve the 219 cases (16
  designed, 203 injected failures). Keep getIds' order {7959, 4904}, the
  stage written only after its send returns, end() at stage 1 leaving the
  stage at 1, other stages doing nothing and the button never read. The
  class calls nothing outside the dialogue library: it has no Host of its
  own and nothing is refused live. LumbridgeInstructorNPC (the
  tutors' AbstractNPC, walk radius 4) is not ported. See
  docs/lumbridge-tutors.md.

## Overview

Seven DialoguePlugins of `content/region/misthalin/lumbridge/dialogue/`, ported to `world::content::lumbridge`, and
the Smelting tutor's `SmithingApparenticeDialogue` of `content/region/misthalin/varrock/dialogue/`, ported to
`world::content::varrock`, with the content porting kit (docs/content-porting.md), each checked against its own JVM
corpus and installed in `rs09-server --world` through the live `content::PORTS`:

| Class | NPC | Module | Corpus | Gives items |
| --- | --- | --- | --- | --- |
| `WoodsmanTutorDialogue.java` | Wilfred, 4906 | `woodsman_tutor_dialogue.rs` | `woodsman-tutor-dialogue` | the Skillcape of Woodcutting, bought |
| `FishingTutorDialogue.java` | 4901 | `fishing_tutor_dialogue.rs` | `fishing-tutor-dialogue` | no |
| `MiningtutorDialogue.java` | 4902 | `miningtutor_dialogue.rs` | `miningtutor-dialogue` | no |
| `CookingTutorDialogue.java` | 4899 | `cooking_tutor_dialogue.rs` | `cooking-tutor-dialogue` | no |
| `CraftingTutorDialogue.java` | 4900 | `crafting_tutor_dialogue.rs` | `crafting-tutor-dialogue` | no |
| `PrayerTutorDialogue.java` | 4903 | `prayer_tutor_dialogue.rs` | `prayer-tutor-dialogue` | no |
| `LumbridgeGuideDialogue.kt` | Phileas, 2244 | `lumbridge_guide_dialogue.rs` | `lumbridge-guide-dialogue` | no |
| `SmithingApparenticeDialogue.java` | Smelting tutor 4904; Smithing apprentice 7959 (Varrock) | `varrock/smithing_apparentice_dialogue.rs` | `smithing-apparentice-dialogue` | no |

## The Smelting tutor

The Lumbridge Smelting tutor (4904, spawned at 3228, 3254 north of the castle) has no dialogue class in the
lumbridge folder: its Talk-to reaches `SmithingApparenticeDialogue` in the varrock folder, whose `getIds` is
`{ 7959, 4904 }`, so the Varrock Smithing apprentice (7959, at 3188, 3425) says the same. The module lives in
`world::content::varrock` because the kit lays ported content out by the source's region folder (the scaffold's
`--area` default), not by where the NPC stands.

The whole class: `open` stores `npc = (NPC) args[0]`, sends the player's "Can you teach me the basics of smelting
please?" (HALF_GUILTY) and sets stage 0; `handle` at stage 0 sends the NPC's three lines ("You'll need to have mined
some ore to smelt first. Go" / "see the mining tutor to the south if you're not sure" / "how to do this.",
HALF_GUILTY) and sets stage 1, at stage 1 calls `end()` and leaves the stage at 1, and at any other stage does
nothing; every path answers true and the button is never read. A stage is set only after its send returns, as in
the original. It calls nothing outside the dialogue library, so its `Host` has no members and the live world refuses
nothing for it. It gives no items.

## No starting tools

In the pinned original none of these tutors hands out a starting tool. The only item-giving branch of the seven
classes is the Woodsman's skillcape: with 99 Woodcutting the tutor offers it, and "Yes, please." with 99,000 coins
removes the coins and adds the cape (9807, or the trimmed 9808 when `getMasteredSkills() > 1`) and the hood (9809).
The axes topic says "talk to me if you have mislaid yours", but no body gives an axe. No other listener gives the
tutors items: the other references to these NPC ids in the pinned source are the jobs system's `Employers`
(`WorkForInteractionListener`, a "Work-for" option, not ported here). A new player's tools come from elsewhere,
not from these dialogues.

## What is ported

Each Java tutor overrides `open` (`npc = (NPC) args[0]`, then the first line or menu and its stage) and `handle` (a
stage switch over `interpreter.sendDialogues`, `sendOptions`, `sendItemMessage`, `sendDoubleItemMessage` and `end`).
`world/content/java_plugin.rs` holds those calls on the plugin's own fields, each the dialogue library's body. The
Guide is a Kotlin plugin without an `open` override (DialoguePlugin.open runs `handle(0, 0)`) that uses `npcl`,
`showTopics` with `Topic`/`IfTopic` and `sendDialogue`.

Kept as the original has them: the Woodsman's purchase checks exactly one free slot (`freeSlots() == 1`), says the
refusal and sets stage 99, then still runs the coin check, whose stage replaces 99 (with the coins the cape is
bought); the unreachable stages (Woodsman 0, 2002) are ported; the mining tutor's player line "Are there are mining
related quests?" differs from its option; the Prayer tutor's first tip line is `"For you " + player.getUsername()`;
the Guide reads `isStaff`, `isIronman` and both quests' stages on every pass whatever the stage, reads `isStaff` a
second time after `end()` before `ModeratorZone.teleport`, and compares a nullable ironman mode with HARDCORE.

## The corpora

Each corpus compiles its source unchanged over the dialogue content kit (`oracle/content-kit`) on JDK 11:
`cargo xtask <topic>-oracle --check` reproduces it, and `cargo test -p rs09-server --test all
suite::content_dialogues::<area>::<module>` replays it natively over the dialogue-dsl recording host and the kit's recording hosts.

| Corpus | Cases | Designed | Failure cases | Failures of a content service | Failures of a library call |
| --- | --- | --- | --- | --- | --- |
| woodsman-tutor-dialogue | 1,165 | 44 | 1,121 | 24 | 1,097 |
| fishing-tutor-dialogue | 460 | 21 | 439 | 0 | 439 |
| miningtutor-dialogue | 287 | 14 | 273 | 0 | 273 |
| cooking-tutor-dialogue | 601 | 25 | 576 | 0 | 576 |
| crafting-tutor-dialogue | 227 | 11 | 216 | 0 | 216 |
| prayer-tutor-dialogue | 368 | 19 | 349 | 0 | 349 |
| lumbridge-guide-dialogue | 1,398 | 44 | 1,354 | 121 | 1,233 |
| smithing-apparentice-dialogue | 219 | 16 | 203 | 0 | 203 |

The cases walk every branch and option of each class, the ends and a stale Continue after them, buttons outside a
menu's range, an unregistered key, an open without an NPC, closes mid-way and registration alone; each provenance's
`scope` lists them. The Woodsman's cover levels 98 and 99, the purchase with and without the coins, one and two other
mastered skills, exactly one free slot and a full inventory; the Guide's cover both quest gates, combat levels 29
and 30, staff, ironmen (standard, hardcore, ultimate and a null mode), both de-iron answers and a missing location.
The Smelting tutor's cover both ids as the key (each walked to its end, a Continue after the end and buttons the
class never reads), an NPC whose id differs from the key (the chathead is the opened NPC), and closes before and
after the answer. A failure case is a designed case cut after its swept action with one recorded call of it failing.

The kit gained stand-ins (`oracle/content-kit/stand-ins`) for what the Woodsman and the Guide reach: Player
(the dialogue-dsl stand-in with getSkills, getIronmanManager, isStaff, getProperties and getAchievementDiaryManager),
the inventory Container (freeSlots, contains, remove, add), Skills (the constants inserted from Skills.java),
IronmanManager (isIronman keeps the original body), Properties.getCurrentCombatLevel,
AchievementDiaryManager.finishTask, DiaryType, ModeratorZone.teleport, Graphics.send, the Quests constants inserted
from Quests.kt, and ContentAPI's isQuestComplete and sendGraphics inserted from ContentAPI.kt. A kit stand-in can
now insert original text with `/* ORIGINAL_METHOD path :: signature */` and `/* ORIGINAL_LINE path :: prefix */`.
Donie's corpus is byte-identical over the new kit; only its provenance lists the new kit files.

## Services

The five tutors without items and the Smelting tutor call nothing outside the dialogue library (the Prayer tutor's `getUsername` is the
dialogue host's `username`). The Woodsman's `Host`: `skill_level`, `mastered_skills`,
`inventory_contains` and `inventory_remove`; its inventory's `freeSlots()` and `add(item)` are the combat tutors'
shared `tutors::Host::free_slots` and `add_item` (docs/combat-tutors.md), recorded as `freeSlots` and `add` with
the container's kind (the item construction is the DSL host's `new_item_amount`). The Guide's `Host`: `guide_quest_stage` (`questRepository.getStage` inside `isQuestComplete`),
`is_staff`, `is_ironman`, `ironman_mode`, `set_ironman_mode`, `current_combat_level`, `finish_diary_task`,
`moderator_teleport` and `send_graphics` (the location is the DSL host's `location`).

These services are recorded, not run, in the corpora. The kit stand-ins for `Container.freeSlots`, `contains`,
`remove` and `add`, `Skills.getLevel` and `getMasteredSkills`, `Properties.getCurrentCombatLevel` (and the
other Guide services) record each call and answer from the case's world. The recording host
(oracle/content-kit/hosts.rs) answers them the same way. They are not the original bodies. The corpora therefore
verify the dialogue logic over those services (which calls, in which order, with which arguments, and what each
answer leads to), not the services themselves. The live behaviour of the services is covered only by the
live_world scenarios.

## The live world

`world/live/ported/*.rs` answers them from the canonical player, with no corpus of their own:

- Woodsman: `Skills.getLevel` through the combat host's level read, `getMasteredSkills` from the profile's skills,
  the native inventory's `contains`, `remove(item)` as the native container's
  `remove(Some(item), None, true, ...)` (through `Live::remove_from_inventory`, world/live/bank.rs), and
  `freeSlots()` and `add(item)` as the combat tutors' live answers (world/live/ported/tutors.rs: the native
  container's `free_slots` and `add(item, true, -1)`).
- Guide: `isStaff` from the profile's rights, the native IronmanManager, the current combat level as the NPC
  behaviour host reads it, the Lumbridge diary's `finishTask` (the join of world/live/subclasses.rs), and
  `getStage` as the stage the save holds for the quest class's index (Cook's Assistant 15, Sheep Shearer 28; 0
  without one), as world/live/items/fletching.rs answers it. Refused by name: `ModeratorZone.teleport` (the P-Mod
  room is not ported) and `Graphics.send` at a location (no native GraphicUpdateFlag), so a staff member's P-Mod
  room request ends the dialogue without the teleport. An ironman who asks to de-iron reaches stage 312 ("Sit still
  for a moment..."), where the next Continue hits the `Graphics.send` refusal, and the dead-end rule
  (docs/content-porting.md) closes the dialogue there with `DialogueInterpreter.close()`. The mode never changes.

The live_world scenarios (`RS09_LIVE_SCENARIOS=skilltutors,smeltingtutor,woodsman,lumbridgeguide`) talk to each NPC over the
protocol: `skilltutors` walks one main branch of each tutor without items to its end; `smeltingtutor` talks to
the Smelting tutor (4904) in Lumbridge through the whole dialogue (the question, the three lines in order, the
Continue that closes the chatbox; the inventory stays empty); `woodsman` the axes branch
(no axe given), the cape bought with 99,000 coins (the coins gone, 9807 and 9809 in the inventory) and the refusal
without them (the coins kept); `lumbridgeguide` a staff member's More Options and P-Mod room (the dialogue ends,
the refused teleport leaves the player in place), and for regular players (accounts stored with rights 0) the quest
answer, security, and an ironman's More Options and de-iron up to the refused spell.

## Not covered

The live bindings have no corpus; the corpora's skills, inventory, rights, ironman mode, diary and quest stages are
case inputs. Not ported: the jobs system (`WorkForInteractionListener`), ModeratorZone, the location graphics flag,
the tutors' other options and the combat tutors (Harlan, Nemarti, Mikasi: a separate port), and
`LumbridgeInstructorNPC` (the AbstractNPC of 4904 and six other Lumbridge tutors, walk radius 4 around the spawn):
the tutors keep the start-up's NPC behaviour. No live_world scenario talks to the Varrock Smithing apprentice
(7959); its path is the same plugin under the other key, which the corpus covers.
