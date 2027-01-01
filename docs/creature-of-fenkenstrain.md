# Creature of Fenkenstrain (`CreatureOfFenkenstrain`, its dialogues, listeners and the gardener ghost)

The original Creature of Fenkenstrain (`content/region/morytania/quest/creatureoffenkenstrain`), with Roavar's
`RoavarDialogue` (content/region/morytania/canifis, docs/roavar-dialogue.md). Every class of the quest's directory is
ported and installed in the live world, and the quest plays from the signpost to the reward there: the live scenario
`crates/server/tests/live_quests/creature_of_fenkenstrain.toml` walks every stage with real actions. The listeners and
the ghost's NPC class have no JVM corpus (live-only bindings, as Nature Spirit's); the deviations are named below.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `CreatureOfFenkenstrain.kt` (journal, `hasRequirements`, `reset`, `finish`, `setStage`, `updateVarps`) | `world::content::morytania::creature_of_fenkenstrain` | the quests corpus |
| `DrFenkenstrainDialogue.kt` (the plugin and `DrFenkenstrainDialogueFile`) | `world::content::morytania::fenkenstrain_dialogue` | `fenkenstrain-dialogue` (4,348 cases) |
| `LordRologarthDialogue.kt` (the plugin and `LordRologarthDialogueFile`) | `world::content::morytania::rologarth_dialogue` | `rologarth-dialogue` (692 cases) |
| `BookcaseDialogueFile.kt` (`BookcaseWestDialogueFile`, `BookcaseEastDialogueFile`, `ChimneySweepingOnABudgetBook`), `RoavarDialogueFile.kt`, `GardenerGhostDialogue.kt`'s `GardenerGhostDialogueFile` | `world::content::morytania::fenkenstrain_files` | `fenkenstrain-files` (5,620 cases) |
| `RoavarDialogue.kt` (canifis) | `world::content::canifis::roavar_dialogue` | `roavar-dialogue` (3,341 cases) |
| `CreatureOfFenkenstrainListeners.kt` (every listener, with `addClimbDest(3504, 9970)`), `GardenerGhostDialogue` (the plugin), `GardenerGhostNPC` | `world::live::creature_of_fenkenstrain` | the live scenario |

The dialogue corpora run on the dialogue content kit with the quest kit overlay (oracle/quest-kit/stand-ins),
CreatureOfFenkenstrain registered through ClassScanner's QUEST branch. `fenkenstrain-files` runs on the listener kit
with the quest overlay and its own stand-ins (oracle/fenkenstrain-files/stand-ins: BookInterface's `pageSetup`
recorded, a compile-only GardenerGhostNPC), each file opened with the listener kit's `openFileArgs` action (the file
built by reflection from its class and constructor arguments). The files are opened natively through
`content::dialogue_files` (the `Target::File` of a topic, or a listener's `openDialogue`). The quest class replaces the
`NotPorted` object in the live quest registry (`world/live/quests.rs`, `PORTED`).

Quirks kept: the journal reads the repository's stage (`getStage`), not its argument; `hasRequirements` evaluates
all four checks; `updateVarps` writes varp 399 only at stage 4 (3) and from 8 (8); `DrFenkenstrainDialogueFile` sets
varp 399 to 3 itself before sewing; the plugin's ids include the two werewolf ids (1668, 1669: the live spawn is 1668,
a varp-399 morph showing 1670) and Lord Rologarth's handle answers false; the fireplace's "examine" listener is
registered though the fireplace has no such option (only the brush's use-with reaches the mould); the shed door's and
the cavern entrance's keys are removed before the door is walked through; the chest gives a key at every search;
a grave's dig gives its part only when the player holds none (`hasAnItem`), the attribute check left commented out
as in the original; GardenerGhostDialogueFile's head story ends in the cast to GardenerGhostNPC (a `Cast` failure in
the kit, the follow live).

## The live binding

`world::live::creature_of_fenkenstrain` installs the listeners when the class scan names
CreatureOfFenkenstrainListeners, and the ghost's plugin and NPC when it names them, over the live world's services
with the original's ids, numbers, checks and order; a player's logout drops their pulses and releases a ghost that
follows them. Named deviations:

- The grave's dig `Pulse(5)` and the memorial's `Pulse(3)` (`player.pulseManager.run`) run as this module's pulses
  each tick, not in the player's PulseManager: an action the player takes meanwhile does not cancel them.
- GardenerGhostDialogue (a DialoguePlugin of 1675 whose handle casts its NPC to GardenerGhostNPC) is installed as the
  ghost's "talk-to" listener, which the interaction runs before the dialogue plugins.
- GardenerGhostNPC's `MovementPulse(this, player, Pathfinder.DUMB)` is a follow motion of the walk state (as a
  familiar's) whose arrival does not face the player; its handleTickActions' own part runs before the kernel's NPC
  tick, which still runs while the ghost follows; `walkRadius` is not changed.

## The live scenario

`creature_of_fenkenstrain.toml` (character `fenkenstrain`, Priest in Peril and The Restless Ghost complete): the
signpost (1); the interview (2); both bookcases' amulets, snapped together; the island memorial's depression, three
graves dug for the torso, arms and legs; the star amulet on the memorial, its push into the caverns, the chest's key,
the ladder back to the island (addClimbDest), the push again and the key on the cavern entrance; Ed Lestwit's grave
read and dug for the head; Roavar's brain bought through the food topic, squeezed into the head; the parts (3) and the
needle and thread (4) to Fenkenstrain; the ghost's shed key (the Amulet of Ghostspeak worn); three canes, the shed
door with the key, the cupboard's brush, three bronze wires; the extended brush on the fireplace for the mould; the
conductor cast at Port Phasmatys's furnace; the conductor repaired (5); the tower key (6); the tower door and
ladder to Lord Rologarth (7); the pickpocket that finishes the quest (100, 2 quest points). Travel between places is
by `goto`. The `configs` rows give varp 399 as updateVarps leaves it.

## Explorer targets

`crates/headless/explore/fenkenstrain-dialogue.toml` (stages 0 to 7), `rologarth-dialogue.toml` (stages 6 and 7),
`roavar-dialogue.toml` and `fenkenstrain-files.toml` (the gardener ghost without the amulet: a target cannot wear
equipment, so the amulet branches are the scenario's and the corpus's). Lord Rologarth at stage 8 is not a target:
from stage 8 the varp-controlled 1671 opens no dialogue on Talk-to in the live world; the corpus checks that branch.

## Not ported

- Nothing of the quest's directory. The Chimney Sweeping book opens its first page only (BookInterface's page
  turning for content books is not ported; docs/books.md).
- The pickled brain's "take" from Roavar's table (3492, 3474) opens `RoavarDialogueFile(2)`; the table's brain is a
  ground spawn the scenario does not take (it buys the brain through the dialogue instead).

## Rules for changes

- Run `suite::quests` (the quests corpus, `cargo xtask quests-oracle --check` on JDK 11),
  `suite::content_dialogues::morytania`, `suite::content_dialogues::canifis`, `suite::content_listeners::dialogue_files`;
  `cargo xtask fenkenstrain-dialogue-oracle --check`, `rologarth-dialogue-oracle --check`,
  `fenkenstrain-files-oracle --check` and `roavar-dialogue-oracle --check`; keep the case counts above.
- A change to `world/live/creature_of_fenkenstrain.rs` runs the live scenario
  (`RS09_LIVE_SCENARIOS=creature_of_fenkenstrain`).
- The dialogues' helpers (`fenkenstrain_dialogue::stage`, `advance`, `on_stages`) are the quest calls every
  Creature of Fenkenstrain dialogue makes: a further port uses them.
- The live quest tab's native entry count (`QUEST_TAB_NATIVE` in crates/server/tests/live_world.rs) includes this
  class's `updateVarps` (nothing at stage 0).
