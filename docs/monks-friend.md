# Monk's Friend (`MonksFriend`, Omad's, Cedric's and the monks' dialogues)

The original Monk's Friend (`content/region/kandarin/ardougne/quest/monksfriend`): the quest class and the three
listeners with the DialogueFiles they open. Playable end to end in the live world: `tests/live_quests/monks_friend.toml`
walks every stage with real actions (the blanket taken from the thieves' cave floor, the jug of water and the logs held
from the start).

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `MonksFriend.kt` | `world::content::ardougne::monks_friend` | the quests corpus (`oracle/quests`, the "monks" group) |
| `BrotherOmadNPC.kt` | `world::content::ardougne::brother_omad_dialogue` (docs/brother-omad-dialogue.md) | `brother-omad-dialogue` |
| `BrotherCedricNPC.kt` | `world::content::ardougne::brother_cedric_dialogue` (docs/brother-cedric-dialogue.md) | `brother-cedric-dialogue` |
| `MonasteryMonkNPC.kt` | `world::content::ardougne::monastery_monk_dialogue` (docs/monastery-monk-dialogue.md) | `monastery-monk-dialogue` |
| BrotherOmadDialogue's party pulse | `world/live/monks_friend.rs` | the live scenario |

The quest class: the journal (every stage's lines and the struck-through ones) and `finish` (the reward scroll, the law
rune's zoom, 2000 Woodcutting experience and 8 law runes). The three listeners register live (`LISTENER.live`) and open
their files with `NPC(id)` as the interpreter argument (`monks_friend::open_file`).

## The live binding

`world/live/monks_friend.rs` answers `brother_omad_dialogue::Host`: `RegionManager.getNpc` (the first local NPC with
the id within the distance) and the party's `Pulser.submit(Pulse(1))`, run with the world pulses each tick
(`Live::monks_friend_pulses`): Omad, the player and the monk chat and animate on the odd counts 1 to 23 and the quest
finishes at 25 when the party came from stage 50. Named deviations:

- The original pulse never returns true (it counts on with nothing to do after 25); the live one ends after count 25.
- A missing Omad or monk (the original's `!!` on null) fails the pulse at that NPC's first step, logged; a player who
  left the world ends the pulse.

## Rules for changes

- Run `suite::quests` and `suite::content_listeners::ardougne::{brother_omad_dialogue,brother_cedric_dialogue,monastery_monk_dialogue}`;
  `cargo xtask <topic>-oracle --check` (JDK 11) for the three corpora and the quests corpus.
- The party's live steps are walked by `tests/live_quests/monks_friend.toml`
  (`RS09_LIVE_SCENARIOS=monks_friend`, docs/live-world.md); keep it passing.
