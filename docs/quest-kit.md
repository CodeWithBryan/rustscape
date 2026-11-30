# The quest-content kit (design, work in progress)

Porting a quest as one unit: its `Quest` class, the dialogues and listeners that
read or set its stage, and a data-file scenario that walks its stages in the
live world. It builds on the quest framework (docs/quests.md, PR #96) and the
content kit (docs/content-porting.md). The proof port is Cook's Assistant.

Status: design. The implementation lands in this branch after #96 is merged
in. Nothing below is built yet.

## 1. The scaffold: `cargo xtask content-scaffold quest <QuestClass>`

Input: a quest class (`content/region/.../CooksAssistant.kt`, or its simple
name). The scaffold:

- reads the class's `Quest(Quests.X, index, button, points, configs...)` call
  (the same parser as tools/port_quests.py) to learn its `Quests` constant;
- scans the whole pinned source for the classes that reach that constant:
  `getQuest(Quests.X)` (then `getStage`, `setStage`, `start`, `finish`,
  `isCompleted`, `isStarted`), `questRepository.getStage(Quests.X)`,
  `isComplete`/`hasStarted`, and the ContentAPI functions `getQuestStage`,
  `setQuestStage`, `isQuestComplete`, `isQuestStarted`, `isQuestInProgress`,
  `startQuest`, `finishQuest`, `hasRequirement`, `requireQuest`. It classifies
  each class by its type (DialoguePlugin, DialogueFile, InteractionListener,
  other) and by whether `scan.initializable` holds it, and prints the list with
  the calls it found. The other quests' constants a dialogue reads are listed
  too (the cook reads The Lost Tribe's stage); the registry answers them as
  `NotPorted` objects, so they need no port;
- lays out: the quest module `world/content/<area>/<quest>.rs` (a
  `quests::Quest` impl with a stub per member the class overrides, and its
  `PORTED` entry, off until ported); one dialogue port per dialogue class,
  through the existing `dialogue` scaffold; one oracle `oracle/<quest>/`
  covering the quest class and its dialogues together; its CI fragment
  `oracle/ci.d/<quest>.toml`; and a scenario stub
  `crates/server/tests/live_quests/<quest>.toml`.

Listeners that touch the stage wait for the listener form (listener-kit); the
scaffold lists them and lays out nothing for them yet.

## 2. Kit support: the quest overlay

A quest port's oracle is the dialogue kit's (oracle/content-kit/dialogue.py)
plus a **quest overlay** of stand-ins, applied only to quest ports. Dialogue
ports' builds, and so their provenance, do not change:

- the real `Quest.java` and `QuestRepository.java` are compiled **unchanged**,
  replacing the dialogue-dsl `QuestRepository` stub (whose only member is
  `getStage(Quests)`). The quest class is compiled unchanged too, and a case
  registers it through ClassScanner's QUEST branch (an action);
- an overlay `Player` whose `getQuestRepository()` is the real repository. The
  outside calls of `Quest`/`QuestRepository` (`setVarp`, `setVarbit`,
  `playJingle`, `log`, `sendString`, `sendRunScript`,
  `sendItemZoomOnInterface`, `InterfaceManager.open` with a close event) are
  recorded stand-ins. The ContentAPI quest functions are inserted as original
  text (`ORIGINAL_METHOD`), as the quests oracle does;
- `Quest.finish`'s `new Random()` is redirected in the class file to a
  recorded seed (oracle/quests/Rewrite.java);
- no hook of its own: kit-v2 (#104) provides the extension point. A quest
  port calls `kit.main(topic, unchanged, cases, scope, doc, overlay=...)`.
  `Quest.java` and `QuestRepository.java` are listed in `unchanged`, which
  makes them replace the stand-ins of the same path. The overlay folder
  `oracle/quest-kit/stand-ins/<path>` (the overlay `Player` and the recorded
  outside calls, with `ORIGINAL_METHOD/LINE` markers) is shared by every quest
  port and hashed into each quest port's provenance only. The registration
  action (ClassScanner's QUEST branch) and the finish's close event are kit-v2
  ops (`oracle/content-kit/ops/<op>.java`) of this kit's own.

Natively, the recording host answers `quests::Host` over the dialogue-dsl
recording host with the same recorded names. Live, every quest call of a
ported dialogue goes through `inner.quest_call(&p, ...)` over the world's
registry (docs/quests.md); a dialogue never reads a stage from the save
directly.

## 3. The scenario format: `crates/server/tests/live_quests/<quest>.toml`

A data-file scenario run by live_world (`RS09_LIVE_SCENARIOS=<quest>`). Its
fields and runner build on the dialogue scenario's
(tests/live_dialogues/README.md):

```toml
quest = "COOKS_ASSISTANT"         # the Quests constant
at = [3209, 3214, 0]              # where the character logs in
inventory = [[0, 1927, 1]]        # optional starting stacks
stages = [["COOKS_ASSISTANT", 0]] # optional saved stages (the index from the registry)

[[step]]
journal = ["I can start this quest by speaking to the"]  # open the quest tab entry, assert lines

[[step]]
npc = 278
press = "talk"                    # dialogue steps as in live_dialogues
expect = "What am I to do?"

[[step]]
stage = 10                        # assert the quest's stage (its varp and the journal)

[[step]]
reward = ["1 Quest Point", "300 Cooking XP"]  # assert the reward screen (277)
points = 1                        # and the quest points varp
```

`stage` asserts. A scenario advances stages only the way a player does (the
dialogue, items). Setting a stage directly is `set = N` (through
`::setqueststage`, the original's command), for starting a scenario mid-quest.
Every quest scenario ends with a save and reload check (points and stages
kept).

## 4. The proof: Cook's Assistant end to end

- `CooksAssistant` (already ported in #96) joins the quest port's oracle.
- `LumbridgeCookDialogue` (278): Talk-to, the options, the start (stage 10),
  the ingredient hand-ins (milk, flour, egg attributes and item removal),
  `finish` with the reward screen, and the after-quest lines. It also reads The
  Lost Tribe's stage (a `NotPorted` registered quest: the save's stage).
- Gillie Groats and Millie Miller read no quest state: they are plain dialogue
  ports and are not part of this PR.
- The scenario: a fresh character talks to the cook, starts the quest, gets
  the three items (`::item`), hands them in, finishes, checks the journal, the
  reward screen and the points, then logs out and back in.

## Coordination

This kit keeps to quest-specific files on top of kit-v2's extension point:
its overlay folder, its ops and the scaffold's `quest` kind. kit-v2
(provenance hashing, ops, scaffold parsing), common-verbs (shared
item/chat/varp services) and listener-kit (the listener form) own the shared
kit files. Where the quest overlay needs a shared service (item removal,
chat), it uses common-verbs' once that lands.
