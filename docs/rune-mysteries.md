# Rune Mysteries (`RuneMysteries`, Duke Horacio, Sedridor, Aubury)

The second port of the quest-content kit (docs/quest-kit.md), and the quest runecrafting needs. The quest class
`RuneMysteries` (`content/region/misthalin/lumbridge/quest/runemysteries/RuneMysteries.java`, now
`world::content::lumbridge::rune_mysteries`) and the three dialogues that drive it are ported, each dialogue with
its own JVM corpus:

| Original | Module (`crates/server/src/world/content/`) | Corpus |
| --- | --- | --- |
| `DukeHoracioDialogue` and the files it loads (`DukeHoracioRMDialogue`, `DukeHoracioDSDialogue`, `DukeHoracioTLTDialogue`) | `lumbridge/duke_horacio_dialogue.rs` | `rune-mysteries` |
| `WizardTowerPlugin.SedridorDialogue` | `wiztower/sedridor_dialogue.rs` | `sedridor-dialogue` |
| `WizardTowerPlugin.AuburyDialoguePlugin` | `wiztower/aubury_dialogue_plugin.rs` | `aubury-dialogue-plugin` |

`RuneMysteries` itself is checked by the quests corpus (`oracle/quests`, docs/quests.md) and runs in all three
dialogue corpora. The live_world scenario `crates/server/tests/live_quests/rune_mysteries.toml` plays the quest from
start to finish over the protocol.

## What is ported

- `RuneMysteries`: `Quest(RUNE_MYSTERIES, 27, 26, 1, 63, 0, 1, 6)`, `newInstance` (itself), `drawJournal` (the base
  lines, then a block for each of stages 0, 10, 20, 30, 40 and 50 read with `getStage(player)`, and the completed
  journal on the `stage == 100` argument, so a journal drawn with a different argument shows as the original does)
  and `finish` (the base body, then the reward screen's "1 Quest Point", "Runecrafting skill", "Air talisman", the
  completion line and the talisman's model at zoom 240). It is in the live world's `quests::PORTED`; every other
  member is the framework's base.
- `DukeHoracioDialogue` (741): `open` offers Dragon Slayer's file (done without the anti-dragon shield in the
  inventory or the bank, or started and not complete) and The Lost Tribe's (started and not complete) through
  `addOption`/`sendChoices`, else greets; `handle` has the options, the money answer, "Have you any quests for me?"
  loading the Rune Mysteries file while that quest is not complete, and the castle line. `DukeHoracioRMDialogue`:
  every stage band (0: the offer, accepted with `sendDialogue`, `start` and the talisman added or dropped on the
  ground, or declined; 10: the reminder; above 10: the castle line; anything else: `abandonFile`).
- `SedridorDialogue` (300): the whole dialogue: the greeting, the options without the quest, stage 10 (the head
  wizard, the talisman handed over: stage 20), 20 (the story, the research package: stage 30), 30 (the reminder,
  the lost package), 50 (the secret, the notes taken, the air talisman returned or dropped, `finish`,
  `syncronizeTab`) and after the quest (the essence mine teleport, then the Lumbridge diary task 1/14).
- `AuburyDialoguePlugin` (553): the whole dialogue: the runes offer and the shop, the Skillcape of Runecrafting for a
  master, stage 30 (the package taken: stage 40), 40 (from `open`: the notes given, stage 50), 50 (the reminder,
  duplicate notes when lost) and after the quest (the shop, the essence mine teleport).

Item handovers: the Duke's talisman (`Item(1438)`, built with the file) and Sedridor's and Aubury's static items
(1438, the package 290, the notes 291) use the shared container services; a full inventory drops the item where the
player stands (`GroundItemManager.create(item, location, player)`), through `rune_mysteries::Host::ground_create`.
Quest calls go through `rune_mysteries::Host::rune_quest` and `rune_mysteries::quest_call` over the host's quest
framework (`getQuest`, then `getStage`, `setStage`, `start`, `finish`, `isStarted`, `isCompleted`; or the
repository's `getStage`, `isComplete`, `syncronizeTab`), never the save.

None of the three dialogue classes is scanned: DragonSlayer's `newInstance` defines `DukeHoracioDialogue`, and
WizardTowerPlugin's defines Sedridor's and Aubury's (`ClassScanner.definePlugin`). Each module declares that class
as `DEFINED_BY` (the content kit's registry, docs/content-porting.md); the live world registers the dialogue when
its scan reaches that class. DragonSlayer and the rest of WizardTowerPlugin (its option handlers, the wizard NPCs
and their dialogues) are not ported.

All three `PORT`s are live: Talk-to on the Duke, Sedridor or Aubury opens them.

## Refused by name in the live world

`EssenceTeleport.teleport` (Sedridor's stage 405 and Aubury's stage 11) is ported with Runecrafting
(`world/runecrafting/essence.rs`, docs/runecrafting.md) and runs live; it is no longer refused.

- Sedridor's retrieval pulse (stage 806: `GameWorld.Pulser.submit` of a pulse that talks on in the dialogue two
  ticks later): the chatbox closes, Sedridor's graphic plays and the player is locked for 3 ticks, then the submit
  refuses; the package is not given back (stage 807 is reached only from that pulse).
- `Skillcape.purchase` (Aubury's stage 5) is world::skillcapes' through the shared tutors host (docs/skillcapes.md).
  `Skillcape.isMaster` is answered live by its one line (`getStaticLevel(skill) == 99`, the canonical skills).
- `DukeHoracioTLTDialogue` (The Lost Tribe's dialogue) is ported and talked through in this corpus
  (docs/lost-tribe.md). Dragon Slayer's `DukeHoracioDSDialogue` (the anti-dragon shield) is ported and
  talked through in this corpus (docs/dragon-slayer.md).

## The corpora

Each is `cargo xtask <corpus>-oracle --check` (Python, JDK 11, the pinned reference and ConstLib), compiling the
classes and the original Quests, Quest, QuestRepository, Requirement.kt and RuneMysteries unchanged over the
dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins), replayed by
`suite::content_dialogues::<area>::<module>`:

- `rune-mysteries` (`suite::content_dialogues::lumbridge::duke_horacio_dialogue`): 1,698 cases, 118 designed and 1,580
  injected failures; 10,622 actions. The greeting, the money answer, the Rune Mysteries file
  at every stage band (the talisman added, dropped, or dropped with no location), a second Talk-to after the start,
  Dragon Slayer's and The Lost Tribe's files offered, loaded and chosen, and Dragon Slayer's file talked through
  (the story and the shield at 20 and 50, given or dropped; the warning with the shield held or worn; abandoned at
  10 and with the shield banked; the shield again after the quest). The Lost Tribe's file (DukeHoracioTLTDialogue, docs/lost-tribe.md) is talked through at every stage it
  answers: the investigation, the brooch, the generals' story, the cave goblins and the treaty.
- `sedridor-dialogue` (`suite::content_dialogues::wiztower::sedridor_dialogue`): 894 cases, 31 designed and 863
  injected failures; 11,174 actions, 422,222 recorded calls. Every stage band, the talisman missing, the package and
  the talisman dropped on a full inventory, the lost package up to its submitted pulse (recorded `submitPulse`,
  never run), the finish with its reward screen, and the teleport with the diary task.
- `aubury-dialogue-plugin` (`suite::content_dialogues::wiztower::aubury_dialogue_plugin`): 752 cases, 32 designed and
  720 injected failures; 3,263 actions, 73,605 recorded calls. Every stage band, the shop (opened or not), the
  skillcape (bought, refused, declined), the package missing, the notes dropped, duplicate notes, and the
  after-quest options under their interface (230) and another.

The quests corpus has `RuneMysteries`' journal at every stage (and with a different argument), its finish with the
reward screen, its start and its config (docs/quests.md).

The overlay records the new calls by the names the recording host uses: `groundCreate` (id, amount, location,
dropper), `skillcapeMaster`, `essenceTeleport`, `lock` and `submitPulse` (the pulse's delay).

## The live scenario

`RS09_LIVE_SCENARIOS=rune_mysteries cargo test -p rs09-server --test live_world`: a fresh character upstairs in
Lumbridge Castle reads the journal at stage 0, asks the Duke for a quest and gets the air talisman (stage 10, the
journal), goes (`goto`, `::tele`) to the Wizards' Tower basement and hands Sedridor the talisman (stage 20) and takes
his package (stage 30), goes to Aubury in Varrock and hands it over (stage 40), talks again for his notes (stage 50),
goes back to Sedridor for the secret, hands the notes over and gets the talisman back with the reward screen (stage
100, one quest point, the completed journal), then picks Sedridor's essence mine option; the Continue that would
end the dialogue and teleport is not pressed (the runner's "end" step requires nothing sent after it; the teleport
is checked by the `runecrafting` scenario through Aubury, docs/runecrafting.md). The save keeps stage 100 and the point, and the inventory holds the talisman.

## Rules for changes

- Run the three replays (`suite::content_dialogues::lumbridge::duke_horacio_dialogue`,
  `suite::content_dialogues::wiztower::sedridor_dialogue`, `suite::content_dialogues::wiztower::aubury_dialogue_plugin`),
  `cargo xtask rune-mysteries-oracle --check`, `cargo xtask sedridor-dialogue-oracle --check`, `cargo xtask
  aubury-dialogue-plugin-oracle --check`, the quest framework's checks (docs/quests.md: `suite::quests::`, `cargo
  xtask quests-oracle --check`) and the live_world `rune_mysteries` scenario. Preserve the 1,698, 894 and 752 cases.
- Keep each stage's call order: the Duke's `sendDialogue`, `stage++`, `start`, then the talisman; Sedridor's
  `remove(NOTES)`, the talisman, `finish`, `syncronizeTab`, then `end()`; `setStage(30)` before the line before the
  package (stage 74); `end()` before the teleport before the diary task (stage 405); `close()`, the graphic, the lock,
  then the pulse (806); Aubury's `setStage(50)` before the notes before the message (902); the teleport before `end()`
  (stage 11); the bank checked before the inventory at 950, the inventory before the bank at Sedridor's 801.
- Every quest call goes through `rune_mysteries::Host::rune_quest` and the quest framework; never read a stage from
  the save. The dialogues read `getStage` again for each test, as the original does.
- The retrieval pulse stays a refusal by name until its system is ported; never answer it with a success.

## Not covered

Packet bytes, real interfaces or definitions, and the reward screen's close event (the corpora; the quests corpus
covers the close event). Not ported: the retrieval pulse's body
(stage 807's package), skillcape content, Dragon Slayer's and The Lost Tribe's Duke dialogue, DragonSlayer itself,
and the rest of WizardTowerPlugin. The live scenario moves between the three NPCs with `::tele`, not by walking.
