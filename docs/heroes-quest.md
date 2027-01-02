# Heroes' Quest (`HeroesQuest`, its dialogues, `HeroesQuestListener` and `GripBehavior`)

The original Heroes' Quest (`content/region/asgarnia/burthorpe/quest/heroesquest`): the quest class, the nine
dialogue plugins and files, the listener and Grip's NPC behaviour. The quest needs two players, one of each Shield of
Arrav gang: the Phoenix member kills Grip (a Black Arm member may not) and the Black Arm member opens the treasure
room with his key ring; each hands one of Scarface Pete's candlesticks to their own gang leader for the Master
Thieves' armband. Playable end to end in the live world: `tests/live_quests/heroes_quest.toml` walks every stage with
real actions and two characters (`second`, `who = 2`: tests/live_quests/README.md).

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `HeroesQuest.kt` | `world::content::burthorpe::heroes_quest` (with `hq`, the shared calls) | the quests corpus (`oracle/quests`, the "heroes" group) |
| `AchiettiesDialogue.kt` | `burthorpe::achietties_dialogue` | `achietties-dialogue` |
| `GarvDialogue.kt` | `burthorpe::garv_dialogue` | `garv-dialogue` |
| `TrobertDialogue.kt` | `burthorpe::trobert_dialogue` | `trobert-dialogue` |
| `GripDialogue.kt` | `burthorpe::grip_dialogue` | `grip-dialogue` |
| `AlfonseTheWaiterDialogue.kt` | `burthorpe::alfonse_the_waiter_dialogue` | `alfonse-the-waiter-dialogue` |
| `GruborDialogue.kt` | `burthorpe::grubor_dialogue` | `grubor-dialogue` |
| `GerrantDialogue.kt` | `burthorpe::gerrant_dialogue` | `gerrant-dialogue` |
| `CharlieTheCookDialogue.kt` | `burthorpe::charlie_the_cook_dialogue` | `charlie-the-cook-dialogue` |
| `KatrineDialogueFile.kt`, `StravenDialogueFile.kt` | `burthorpe::heroes_gang_files`, opened by Shield of Arrav's `varrock::katrine_dialogue` and `varrock::straven_dialogue` | `katrine-dialogue`, `straven-dialogue` (the "heroes" cases) |
| `HeroesQuestListener.kt`, `GripBehavior.kt` | `world/live/heroes_quest.rs` | the live scenario |

The quest class: the journal (the requirements before the start, each task's line by stage, gang and attribute, the
three items held), `reset` at stage 0 (the five attributes removed and the gang swapped, `swapGang`: the quests::Host
service `set_attribute_bool`; its `println` is not modelled, and the corpus discards the original's standard output)
and `finish` (the title, the dragon battleaxe's model, four reward lines, the twelve skills' experience).

Each dialogue corpus compiles its plugin with the original HeroesQuest, ShieldofArrav, Quests, Quest,
QuestRepository and Requirement under the quest kit overlay (oracle/reldo-dialogue/stand-ins). A Java plugin's null
`npc` (KatrineDialogue, StravenDialogue) reaches the file as a null vararg element: `heroes_gang_files::open`.

## The live binding

`world/live/heroes_quest.rs` installs every HeroesQuestListener registration in the source's order: the Black Arm
office door (2626: through for a Black Arm member Grubor let in from stage 2, else GruborDialogueFile with a new NPC
789), the kitchen door (2628: a Phoenix member from stage 3, else "This door is locked."), the kitchen wall (2629: a
Phoenix member from stage 4, else CharlieTheCookDialogueFile), the mansion's front door (2627: a Black Arm member
from stage 4, else GarvDialogueFile), the drinks cabinet (2636: the pirate guard's warning, the topics, then Grip's
chat and his walk to it), the back door (2622) and the chest door (2621) with their keys (the miscellaneous key and
Grip's key ring set the attribute and walk through), the chest (2632 open, 2633 close and search: two candlesticks
and stage 4 to 5 without one held) and the fire feather's ground "take" (with the ice gloves worn, else "Ouch!", a
hit of 9 and the message). GripBehavior is Grip's (792) behaviour (`behaviour_for`, combat/behaviour.rs): a Black
Arm member's attack is refused with the anonymous DialogueFile; his death moves a player killer from stage 4 to 5 and
leaves his key ring where he died, visible to anyone, for 5000 ticks. The binding keeps no per-player state: every
flag is a saved attribute. Named deviations and dead ends:

- The drinks cabinet (2636) is placed nowhere in the pinned cache's map: its lambda is installed but no live action
  reaches it (no scenario step).
- Grip is reached by the Phoenix member only through the back room's window: scenery 2637 (west of 2780, 3198)
  blocks walking, not projectiles (its definition's opcode 18), so the scenario's Phoenix member carries a bow and
  shoots him from that tile (`attack` with `from` and `zone`: tests/live_quests/README.md), waiting for his wander
  to bring him into its line. The passage's door 1530 (2782, 3194) and the hall's door 1533 (2767, 3194, on the way
  to the chest door) are plain doors opened on the way.

## Rules for changes

- Run `suite::quests`, `suite::content_dialogues::burthorpe::` and
  `suite::content_dialogues::varrock::katrine_dialogue` / `straven_dialogue`; the quests corpus and each corpus above
  (`cargo xtask <topic>-oracle --check`, JDK 11).
- The live steps are walked by `tests/live_quests/heroes_quest.toml` (`RS09_LIVE_SCENARIOS=heroes_quest`,
  docs/live-world.md); keep it passing. The explorer targets are `crates/headless/explore/<topic>.toml` for each
  dialogue above.
