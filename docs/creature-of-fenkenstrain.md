# Creature of Fenkenstrain (`CreatureOfFenkenstrain`, `DrFenkenstrainDialogue`, `LordRologarthDialogue`)

The original Creature of Fenkenstrain (`content/region/morytania/quest/creatureoffenkenstrain`): the quest class and
the two DialogueBuilderFile dialogues of Dr Fenkenstrain and Lord Rologarth. **A partial port**: the quest's
listeners (the signpost that starts it, the graves, the memorials, the bookcases, the amulets, the shed, the
chimney, the lightning conductor, the tower door and the pickpocket that finishes it), the gardener ghost
(`GardenerGhostDialogue`, `GardenerGhostNPC`) and Roavar's and the bookcases' DialogueFiles are not ported, so the
quest cannot be started or walked in the live world; there is no live scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `CreatureOfFenkenstrain.kt` (journal, `hasRequirements`, `reset`, `finish`, `setStage`, `updateVarps`) | `world::content::morytania::creature_of_fenkenstrain` | the quests corpus |
| `DrFenkenstrainDialogue.kt` (the plugin and `DrFenkenstrainDialogueFile`) | `world::content::morytania::fenkenstrain_dialogue` | `fenkenstrain-dialogue` (4,348 cases) |
| `LordRologarthDialogue.kt` (the plugin and `LordRologarthDialogueFile`) | `world::content::morytania::rologarth_dialogue` | `rologarth-dialogue` (692 cases) |

Both dialogue corpora run on the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins),
CreatureOfFenkenstrain registered through ClassScanner's QUEST branch, as the Archaeologist's does
(docs/desert-treasure.md). The builder files are built with `dialogue_dsl::builder`; the quest calls go through Rune
Mysteries' quest service; `DrFenkenstrainDialogueFile`'s six `Item`s (the four parts, the needle, the five
threads) are made before the builder runs, in the order `create` makes them (no other call of `create` is
recorded). The dialogues are installed live by the content registry (`live: true`); the quest class replaces the
`NotPorted` object in the live quest registry (`world/live/quests.rs`, `PORTED`), so its journal, requirements and
varp 399 are native in the live world.

Quirks kept: the journal reads the repository's stage (`getStage`), not its argument; `hasRequirements` evaluates
all four checks; `updateVarps` writes varp 399 only at stage 4 (3) and from 8 (8), each test reading the stage
again; `DrFenkenstrainDialogueFile` sets varp 399 to 3 itself before sewing; the plugin's ids include the two
werewolf ids (1668, 1669) and Lord Rologarth's handle answers false.

## Explorer targets

`crates/headless/explore/fenkenstrain-dialogue.toml` (stages 0 to 7) and `rologarth-dialogue.toml` (stages 6
and 7) were run. Lord Rologarth at stage 8 is not a target: from stage 8 updateVarps sets varp 399 to 8 and the
varp-controlled 1671 then opens no dialogue on Talk-to in the live world (not compared with the original's
client); the corpus checks that branch.

## Not ported

- `CreatureOfFenkenstrainListeners.kt` (every listener: the signpost's "read" that starts the quest, the graves'
  "read" and "dig", the bookcases, the amulets, the memorials, the cavern entrance and chest, the pickled brain's
  "take", the shed door, the canes, the cupboard, the brushes, the fireplace, the lightning conductor's "repair",
  the tower door, and Fenkenstrain's "pickpocket"), with `addClimbDest(3504, 9970)`.
- `GardenerGhostDialogue.kt` and `GardenerGhostNPC.kt` (the following ghost and the shed key).
- `RoavarDialogueFile.kt` and `BookcaseDialogueFile.kt` (the two bookcase files and the chimney book); Roavar's own
  `RoavarDialogue` (content/region/morytania/canifis) is not ported either.
- No live scenario: nothing in the live world reaches stage 1.

## Rules for changes

- Run `suite::quests` (the quests corpus, `cargo xtask quests-oracle --check` on JDK 11) and
  `suite::content_dialogues::morytania`; `cargo xtask fenkenstrain-dialogue-oracle --check` and
  `rologarth-dialogue-oracle --check`.
- The dialogues' helpers (`fenkenstrain_dialogue::stage`, `advance`, `on_stages`) are the quest calls every
  Creature of Fenkenstrain dialogue makes: a further port uses them.
- The live quest tab's native entry count (`QUEST_TAB_NATIVE` in crates/server/tests/live_world.rs) includes this
  class's `updateVarps` (nothing at stage 0).
