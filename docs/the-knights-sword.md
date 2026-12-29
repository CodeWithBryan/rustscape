# The Knight's Sword (`TheKnightsSword`, the squire)

A port of the quest-content kit (docs/quest-kit.md). Sir Vyvin's squire, in Falador Castle's courtyard, has lost
his master's sword; Reldo in Varrock knows of the Imcando dwarves, and Thurgo, south of Port Sarim, makes a new one
for a redberry pie, a picture of the sword (the portrait in Sir Vyvin's cupboard), a blurite ore and two iron bars.
The reward is 1 quest point and 12,725 Smithing experience. Each part is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `TheKnightsSword` (`content/region/asgarnia/falador/quest/TheKnightsSword.java`) | `world/content/falador/the_knights_sword.rs` | `quests` (docs/quests.md) |
| `FaladorSquireDialogue` (606, `content/region/asgarnia/falador/dialogue/FaladorSquireDialogue.java`) | `world/content/falador/falador_squire_dialogue.rs` | `falador-squire-dialogue` |
| `FaladorNodePlugin` (`content/region/asgarnia/falador/handlers/FaladorNodePlugin.java`) | `world/content/falador/falador_node_plugin.rs` | `falador-squire-dialogue` |
| `ThuroDialogue` (604, `content/region/asgarnia/dialogue/ThuroDialogue.java`) | `world/content/asgarnia/thuro_dialogue.rs` | `thuro-dialogue` |
| `ReldoDialogue` (2660, its Knight's Sword branch) | `world/content/varrock/reldo_dialogue.rs` (already ported, docs/lost-tribe.md) | `reldo-dialogue` |

SmeltingPulse's and FurnaceOptionPlugin's blurite checks (`isComplete(THE_KNIGHTS_SWORD)`) are `world::smelting`'s,
already ported (docs/smelting.md): they read the quest through the framework, so the registered class answers.

## What is ported

- `TheKnightsSword`: `Quest(THE_KNIGHTS_SWORD, 22, 21, 1, 122, 0, 1, 7)`, its journal by the argument stage (the
  sword held, worn or banked at 60) and `finish` (the reward lines, the sword's model, 12,725 Smithing experience).
  It is in `live::quests::PORTED`.
- `FaladorSquireDialogue`: "Chat" at every stage (0: every topic, the quest started with `setStage(10)` and the tab;
  10/20, 30, 40: `setStage(50)`, 50, 60: the sword handed in, removed and `quest.finish`; 100) and "Talk about the
  Falador Achievement Diary" (the hard level's replacement, reward, questions and the shield's description).
- `ThuroDialogue`: the Skillcape of Smithing (the `thurgo:1` attribute's branch and the quest switch's `default`,
  which differ only in the coins check) and stages 20 (the pie: `setStage(30)`), 30 (`setStage(40)`), 40, 50 (the
  portrait taken: `setStage(60)`) and 60 (the sword made of the ore and two bars).
- `FaladorNodePlugin`: Sir Vyvin's cupboard (2271 open, 2272 shut and search: the portrait, dropped when the pack
  is full, or "a load of junk" when one is held), the mine cart (5020), the crevice's Agility check (30868), the
  park NPC 2290's talk-to and the estate door (11708, ContentAPI `handleDoor`); its `getDestination` (2290's tile,
  the door's for a player on it).

## Rules for changes

- Regenerate with `oracle/falador-squire-dialogue/generate.py` and `oracle/thuro-dialogue/generate.py`
  (`--java-home <JDK 11>`), check with `python tools/run_oracles.py --check-inputs`, replay with `cargo test -p
  rs09-server --test all -- suite::quests:: suite::content_dialogues::falador:: suite::content_dialogues::asgarnia::thuro_dialogue`. Preserve the
  `falador-squire-dialogue` (5,254) and `thuro-dialogue` (4,811) cases.
- The live binding runs live_world's `the_knights_sword` quest scenario (`RS09_LIVE_SCENARIOS=the_knights_sword`)
  and the explorer's targets (`RS09_EXPLORE=falador-squire-dialogue,thuro-dialogue`).
- The overlay `oracle/the-knights-sword/stand-ins` is Black Knights' Fortress's with Redbeard Frank's
  AchievementDiary statics and DiaryType.FALADOR. ForceMovement is a compile-only kit stand-in.
- Keep the original's quirks:
  - The squire's diary branch sticks (`useDiaryDialogueTree`) once chosen; the chat's stage 10/20 branch has an
    unreachable stage 166.
  - Thurgo's stage 50 has no stage 4: "Well, come back when you do." leaves the dialogue open.
  - Thurgo's stage 0 with button 1 is always the cape's question; the quest is "Something else.".
  - The cupboard's search does not check the quest or Sir Vyvin.

## Live world

- The quest class is in `live::quests::PORTED`; both dialogues are kit DialoguePlugins registered by the class
  scan; FaladorNodePlugin is in `LIVE_NPC_OPTION_HANDLERS` (its puts by its `newInstance`), its destinations in
  `world/live/walk.rs`.
- The diary statics are Redbeard Frank's binding (`world/live/ported/redbeard_frank_dialogue.rs`): the reads
  answer from the persisted diary; `flagRewarded` and `grantReplacement` refuse by name.
- Refused by name: the crevice (30868) at Agility 42 or more (`ForceMovement.run` and its `Pulse(7, player)`: the
  forced movement is not ported); the squire's diary reward and replacement (above).

## Not ported

- The crevice's squeeze (ForceMovement), above. Sir Vyvin's own dialogue does not check the quest.

## The corpora

- `quests` (docs/quests.md): the class's journal at every stage, the finish, the scan.
- `falador-squire-dialogue` and `thuro-dialogue` (`suite::content_dialogues::falador::falador_squire_dialogue`, `suite::content_dialogues::asgarnia::thuro_dialogue`): the classes compiled
  unchanged over the dialogue content kit with the overlay above; the provenance files list the covered branches,
  with failure sweeps. The crevice at Agility 42 or more is not replayed.
- What the corpora do not establish: the walks, the scenery and the interpreter in a world. The scenario covers
  that.

## The live scenario

`RS09_LIVE_SCENARIOS=the_knights_sword` (tests/live_quests/the_knights_sword.toml), every stage with real actions:
the squire (10), Reldo (20), Thurgo's pie (30) and sword (40), the squire's portrait (50), the cupboard opened and
searched, Thurgo's portrait (60) and the sword made, the squire's finish (100, 1 quest point, the reward screen).
The ore, the bars and the pie are in the save. The travel is `::tele`.

## Dialogue explorer

`crates/headless/explore/falador-squire-dialogue.toml` and `thuro-dialogue.toml`.

## Original dead end kept

The squire's start ("Ok, I'll give it a go.") sets the quest's stage 10 and the dialogue's stage 999 in one step,
and the stage-10 branch has no case 999: the chatbox stays open after "Thank you very much! As I say..." with
nothing to continue, as in the original. The live scenario closes it; the explorer has no not-started target.
