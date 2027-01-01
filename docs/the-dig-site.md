# The Dig Site (`TheDigSite`, its dialogues and listeners)

A port in the quest-content kit (docs/quest-kit.md). The quest class and every dialogue and listener class of
`content/region/misthalin/digsite/quest/thedigsite/` are ported, with the Exam Centre's examiner and researcher
(`digsite/dialogue/`) and the Varrock Museum curator who stamps the letter. The dialogue classes and
`ArchaeologicalExpertListener` are each checked against a JVM corpus. `TheDigSiteListeners` (the panning, digging,
winches, chest, barrel, chemicals, explosion and tablet) and `DigsiteWorkmanDialogue`'s letter listener are written
over the live world in `world/live/dig_site.rs` with the original's messages, ids, checks and their order: no corpus
checks them (see "The live binding"). What is left out is listed under "Not ported".

| Original (`content/region/misthalin/digsite/quest/thedigsite/`, except where named) | Module (`crates/server/src/world/content/`) | Corpus | Cases |
| --- | --- | --- | --- |
| `TheDigSite` | `digsite/the_dig_site.rs` | `quests` (docs/quests.md), and run by the corpora below | 102,230 in all |
| `digsite/dialogue/ExaminerDialogue` and its file (618, 4566, 4567) | `digsite/examiner_dialogue.rs` | `examiner-dialogue` | 3,236 |
| `StudentsDialogue.kt`: `StudentGreenDialogue` and its file (615) | `digsite/student_green_dialogue.rs` | `student-green-dialogue` | 795 |
| `StudentsDialogue.kt`: `StudentPurpleDialogue` and its file (617) | `digsite/student_purple_dialogue.rs` | `student-purple-dialogue` | 1,215 |
| `StudentsDialogue.kt`: `StudentBrownDialogue` and its file (616) | `digsite/student_brown_dialogue.rs` | `student-brown-dialogue` | 923 |
| `DougDeepingDialogue` and its file (614) | `digsite/doug_deeping_dialogue.rs` | `doug-deeping-dialogue` | 618 |
| `PanningGuideDialogue` and its file (620); `PanningGuideCannotPanDialogueFile` | `digsite/panning_guide_dialogue.rs` | `panning-guide-dialogue` (the cannot-pan file: none) | 627 |
| `DigsiteWorkmanDialogue` (613, 4564, 4565); its letter file | `digsite/digsite_workman_dialogue.rs` | `digsite-workman-dialogue` (the letter file: none) | 339 |
| `ArchaeologicalExpertListener` and its item file (619) | `digsite/archaeological_expert_listener.rs` | `archaeological-expert-listener` | 684 |
| `ArchaeologicalExpertDialogue` (619): Desert Treasure's stages and the small talk | `digsite/archaeological_expert_dialogue.rs` | `archaeological-expert-dialogue` (docs/desert-treasure.md) | 1,304 |
| `varrock/quest/shieldofarrav/CuratorHaigHalenDialogue` (646), with `CuratorHaigHalenSOADialogue` | `varrock/curator_haig_halen_dialogue.rs` | `curator-haig-halen-dialogue` | 1,810 |
| `digsite/dialogue/ResearcherDialogue` (4568): an outside gate | `digsite/researcher_dialogue.rs` | `researcher-dialogue` | 736 |
| `TheDigSiteListeners` (but "steal-from") and `DigsiteWorkmanDialogue`'s listener | `world/live/dig_site.rs` | none (live_world `the_dig_site`) | |
| `TheDigSiteListeners`' "steal-from" on the workmen | `world/thieving_digsite.rs`, `world/live/items/digsite_pickpocket.rs` | `thieving` (docs/thieving-pickpocket.md) | |

`ds.rs` holds what the Kotlin dialogues share (their ContentAPI quest calls, attribute reads and item calls over the
shared services); the builder's Kotlin defaults are Desert Treasure's `dt::Chain`. The examiner, the students, Doug
Deeping, the panning guide and the expert's item file are `DialogueBuilderFile` ports; the workman, the curator and
the researcher are `DialoguePlugin`s. Every class is registered live (`PORT.live`), and `TheDigSite` is in
`live::quests::PORTED`.

The student and examiner corpora compile the classes with the original `Quest` and `QuestRepository` under the Dig
Site's overlay of the quest kit (`oracle/dig-site/stand-ins`: the quest kit's copy, with `sendModelOnInterface` and a
`getSlot`/`replaceSlot` model for the expert). The expert listener's corpus is a listener-kit corpus over that
overlay. `quests::Host` gained `api_attribute_bool`, `model_on_interface` and `angle_on_interface` for the journal.

## What is ported

- `TheDigSite`: `Quest(THE_DIG_SITE, 47, 46, 2, 131, 0, 1, 9)`, its journal at every stage (the requirements
  before it starts, the students' errands read from `/save:digsite:*` attributes), `reset` (the companion's saved
  attributes) and `finish` (2 Quest Points, 15,300 Mining and 2,000 Herblore experience, two gold bars, the reward
  screen's tablet model). The quest never sets stage 12: the expert finishes it from 11.
- The dialogues at every stage they read: the examiner's start (0 to 1), the stamped letter back (2 to 3), the three
  exams (3 to 4 with the trowel and level 1 certificate, 4 to 5, 5 to 6), the lost letter and trowel replaced; the
  curator's stamp (1 to 2, a lost sealed letter replaced); the students' errands (the skull, the teddy, the special
  cup, the opal) and exam answers; Doug Deeping's chest key; the panning guide's tea; the workmen's small talk; the
  expert's item identifications, the talisman for the invitation letter (6 to 7) and the tablet's finish (11); the
  researcher's greeting (`isQuestComplete` read first; both branches say the same).

## The live binding

`world/live/dig_site.rs` (no corpus; it runs in live_world's `the_dig_site` scenario), installed when the scan
names `TheDigSiteListeners` or `DigsiteWorkmanDialogue`:

- The certificates' look-at (interfaces 440, 441, 444 with the player's name), the purple student's pickpocket line,
  the two bushes (the teddy), the tea on the panning guide, the panning tray on a panning point and the point's
  "pan" (queued scripts, `PanningGuideCannotPanDialogueFile` before the tea), the trays' "search" (the panning
  table), the trowel on the soil (the training, level 1, 2 and 3 zones, their certificates and the workman's
  refusal; the dig tables; queued), the winches (the bucket's line without a rope, the ropes used on them and
  their saved attributes), the shaft ropes' climb-up, the invitation letter's read, the brick's search, the
  chest key on the locked chest (`replaceScenery` 2360 for 100 ticks), the open chest's powder, the specimen tray
  (with a specimen jar, the specimen table), the barrels (the trowel, varbit 2547, the vial's builder file, the
  unidentified liquid), the three mixes, the compound and the tinderbox on the brick (the explosion: a camera shake of its own
  `PlayerCamera`, the walk back, the teleport to 3366, 9766), the stone tablet's take (varbit 2548) and read, the explosive
  liquids' empty and drop lines (their `impact` damage), the museum gates' refusal, the cupboards' and sacks' finds, the
  bookcase, the six signposts; `DigsiteWorkmanDialogue`'s listener (the invitation letter on a workman, its letter
  file: stage 7 to 8).
- The six digging, specimen and panning tables are made the first time one rolls (each weighted entry drawing its
  place, in declaration order), in `LiveContent::dig_site_tables`, not with the class.
- The expert's `replaceSlot` runs ContentAPI `Container.replace` live (`live/ported/content_api.rs`).
- Nothing is kept per player (the scripts are on the player's queue), so a logout needs no hook.

## Dead ends and refusals

- The locked chest's "search" (2361, "The chest is locked."): the chest's definition offers "Open" only, so the
  listener is never reached; listed in docs/live-world.md's dead ends.
- `CuratorHaigHalenDialogue`'s Golem topic is shown as the original shows it; choosing it is refused by name
  (`CuratorHaigHalenGolemDialogue`: not ported). Its Shield of Arrav topic (`CuratorHaigHalenSOADialogue`) is ported
  with the dialogue (docs/shield-of-arrav.md).

## Not ported

- `digsite/dialogue/ArchaeologistcalExpertUsedOnDialogueFile`: nothing opens it in the original (dead code).
- `digsite/dialogue/ChemicalsBook` (the book on chemicals' read), `EdWoodDialogue`, `ElissaDialogue`,
  `MuseumGuardDialogue`.
- `varrock/dialogue/MuseumGuardsDialoguePlugin` (`DoorGuardDialogue` 5943, `GateGuardDialogue` 5941): the
  specimen-cleaning area's gates. They read `isQuestComplete`, but their door is
  `MuseumInteractionListener.handleMuseumDoor` (the guard's animation, the autowalk door) and the gate guard's
  `forceWalk`; the museum listener (its doors, maps and plaques) and the specimen cleaning are not ported.
- The digsite pendant, the Varrock Museum's kudos and its specimen cleaning.
- The cupboards 17303 and 35223 are bound, but no such scenery stands in the Dig Site's regions of the template
  world, so the scenario takes its specimen jar from the save.

## The live scenario

`crates/server/tests/live_quests/the_dig_site.toml` plays the quest from the examiner's first line to the reward
with real actions: the letter, its stamp in Varrock, the first exam failed, the students' errands (the bush, the
tea and a panned tray), the three exams, the talisman, the letter read and shown to a workman, both winches roped,
the bricks searched, Doug Deeping's key and the chest's powder, the barrel's liquid identified, the compound mixed
with the arcenia root, the explosion, the tablet taken, read and given (stage 100, 2 Quest Points, the reward
lines), then the full tray searched, a level 3 dig and the specimen tray, and the journal's "QUEST COMPLETE!". The
items set by the save (the scenario's header names them) are those only a random roll or a make-one interface gives:
the animal skull (a workman's pocket), the special cup and the uncut opal (panning finds), the ancient talisman (a
level 3 dig's, 1 in 23) and the ground charcoal (the pestle's make-one interface); with them the tea, the tray, two
ropes, the vial, the tinderbox and the specimen jar. Long walks use `goto`; the certificate interfaces are closed
after their name line.

## Rules for changes

- Run `suite::content_dialogues::digsite::`, `suite::content_listeners::digsite::`,
  `suite::content_dialogues::varrock::curator_haig_halen_dialogue`, `suite::quests::` and the oracles
  `examiner-dialogue`, `student-green-dialogue`, `student-purple-dialogue`, `student-brown-dialogue`,
  `doug-deeping-dialogue`, `panning-guide-dialogue`, `digsite-workman-dialogue`, `archaeological-expert-listener`,
  `curator-haig-halen-dialogue`, `researcher-dialogue` and `quests` with `--check` (JDK 11). Preserve the 3,236,
  795, 1,215, 923, 618, 627, 339, 684, 1,810 and 736 cases and the quests corpus's 102,230.
- A change to `oracle/dig-site/stand-ins` reruns every corpus built over it (the curator's keeps its own copy,
  `oracle/curator-haig-halen-dialogue/stand-ins`, with the five-argument item zoom; the examiner, the students, Doug, the
  panning guide, the expert listener); check each regeneration's exit.
- A change to `world/live/dig_site.rs` (no corpus) runs the live_world `the_dig_site` scenario and keeps the
  original's messages, ids and check order; the registrations follow the scanned classes.
- Run the dialogue explorer on the ten target files (`crates/headless/explore/<topic>.toml`):
  `RS09_EXPLORE=examiner-dialogue,student-green-dialogue,student-purple-dialogue,student-brown-dialogue,doug-deeping-dialogue,panning-guide-dialogue,digsite-workman-dialogue,curator-haig-halen-dialogue,archaeological-expert-dialogue,researcher-dialogue
  cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`.
