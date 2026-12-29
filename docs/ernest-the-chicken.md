# Ernest the Chicken (`ErnestTheChicken`, Veronica)

A port of the quest-content kit (docs/quest-kit.md). Veronica, outside Draynor Manor, asks after her fiancé Ernest;
Professor Oddenstein, upstairs, has turned him into a chicken and needs an oil can, a pressure gauge and a rubber tube
to turn him back. The parts are behind the manor's puzzles: poisoned fish food kills the fountain's piranhas (the
gauge), the compost heap's key opens the room with the tube, and the basement's six levers open the doors to the
oil can. Ernest's thanks finish the quest (300 coins). Each part is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `ErnestTheChicken` (`content/region/misthalin/draynor/quest/ernest/ErnestTheChicken.java`) | `world/content/draynor/ernest_the_chicken.rs` | `quests` (docs/quests.md) |
| `VeronicaDialogue` (285, `content/region/misthalin/draynor/dialogue/VeronicaDialogue.java`) | `world/content/draynor/veronica_dialogue.rs` | `veronica-dialogue` |
| `ProfessorOddensteinPlugin` (286, `.../draynor/dialogue/ProfessorOddensteinPlugin.java`) | `world/content/draynor/professor_oddenstein_dialogue.rs`, `world/live/ernest_the_chicken.rs` | `professor-oddenstein-dialogue` |
| `ErnestDialogue` (287, `.../quest/ernest/ErnestDialogue.java`) | `world/content/draynor/ernest_dialogue.rs` | `ernest-the-chicken` |
| `DraynorManorPlugin` (`.../draynor/handlers/DraynorManorPlugin.java`), `ErnestTheChickenPlugin` with `LeverZone` (`.../quest/ernest/ErnestTheChickenPlugin.java`) | `world/content/draynor/draynor_manor_plugin.rs`, `world/live/draynor_manor.rs` | `manor-fountain-dialogue` |
| `ManorFountainDialogue` (3954922, `.../draynor/handlers/ManorFountainDialogue.java`) | `world/content/draynor/manor_fountain_dialogue.rs` | `manor-fountain-dialogue` |
| `FishfoodPlugin` (`content/global/handlers/item/withitem/FishfoodPlugin.java`) | `world/content/global/fishfood_plugin.rs`, `world/live/draynor_manor.rs` | `manor-fountain-dialogue` |

## What is ported

- `ErnestTheChicken`: the class (docs/quests.md: journal, finish, the Killerwatt varbit 1766 by `updateVarps`). It
  is in `live::quests::PORTED`.
- `VeronicaDialogue`: the start (0: the help accepted, `quest.start` and the tab synchronised; or the violent
  person), 10, 20 (the chicken) and 100.
- `ProfessorOddensteinPlugin`: stage 10 (Ernest is the chicken: stage 20; the machine option's quirk into the
  stage-10 branch), 20 (the parts held or not; given: the lock, the messages, the machine's `Pulse(1, player)`: the
  animation, the graphics, the parts removed, Ernest (287) made where the chicken is with his `target` attribute
  and his dialogue opened), 100 and the house.
- `ErnestDialogue`: the thanks; the close clears Ernest and finishes the quest unless it is complete.
- `DraynorManorPlugin`: the front doors (134, 135: in from the south; they slam shut and will not open from
  inside), the library's bookcases (155, 156) and lever (160) with their pulses, the locked door (131: the key), the
  basement ladders (133, 11498), the compost heap (152: the key with a spade), the fountain (153: its dialogue) and
  the shortcut's wall (37703).
- `ErnestTheChickenPlugin`: the six levers' pull and inspect (the player's `LeverCacheExtension`, varps 33 and 668,
  the saved `draynorLever` array), the basement doors (11450: walked through, open for two ticks) and `LeverZone`
  (region 12440: the levers read on entering, saved on leaving).
- `ManorFountainDialogue`: the piranhas' bite while they live; after `piranhas-killed` the gauge
  (`/save:pressure-gauge`, a full inventory refused); with the gauge taken and held, dead fish.
- `FishfoodPlugin`: every `FishFoodUses` pair (poison on fish food, the guam, seaweed and fishbowl uses), each a
  one-tick pulse on the player's pulse manager (both items removed, the animation, the message, the product, a
  two-tick lock); the poisoned fish food on the fountain kills the piranhas (`PoisonFountainListener` is the
  manor's use).

## Rules for changes

- Run `python tools/run_oracles.py --check-inputs` and regenerate a corpus with its
  `oracle/<topic>/generate.py --java-home <JDK 11>`; replay with `cargo test -p rs09-server --test all --
  suite::quests:: suite::content_dialogues::draynor::`. Preserve the `quests` cases and the `veronica-dialogue`
  (1,109), `ernest-the-chicken` (960), `professor-oddenstein-dialogue` (2,436) and `manor-fountain-dialogue` (3,577)
  cases.
- The live binding runs live_world's `ernest_the_chicken` quest scenario (`RS09_LIVE_SCENARIOS=ernest_the_chicken`)
  and the explorer's targets (`RS09_EXPLORE=veronica-dialogue,professor-oddenstein-dialogue`).
- The overlay `oracle/ernest-the-chicken/stand-ins` (The Restless Ghost's copy of the quest kit's, with an
  `AbstractNPC` prototype for the class's two NPC classes, `NPC.clear` and `Player.lock()`/`unlock()` recorded,
  and the manor's members) is shared by the four corpora and by Black Knights' Fortress's overlay.
- Keep the original's quirks:
  - The bookcase lever's pulse never answers true: it runs until its player leaves.
  - `LeverCacheExtension.pull`'s `Pulse(1)` has no node: it runs once, and a departed player's is dropped.
  - The machine's projectile is built and never sent.
  - FishfoodPlugin's `sendMessage` of a pair no use names sends `null` (a NullPointerException live, below).

## Live world

- The quest class is in `live::quests::PORTED`; the dialogues are kit DialoguePlugins registered by the class
  scan; the manor's handlers are `LIVE_QUEST_OPTION_HANDLERS`' kind (`world/live/draynor_manor.rs` keeps their
  pulses, the lever extension and LeverZone; FishfoodPlugin is the use handler 95, `live/items/milking.rs`).
- The pulses run once a tick from the tick after their submission, after the world runner's pulses
  (`Live::draynor_manor_tick`, `Live::ernest_the_chicken_tick`); a player's logout drops theirs.
- Refused by name: FishfoodPlugin's message of a pair no `FishFoodUses` names (`sendMessage(null)`, a
  NullPointerException in the original: the use answers the refusal).

## Not ported

- `ErnestChickenNPC` and `ErnestNPC` (the class's nested AbstractNPCs): only their `isHidden` differs from a plain
  NPC (the chicken hidden at 100 or with `ernest-hide`; Ernest shown only to his `target`). Live, the chicken
  (288) is always shown and the Ernest the machine makes is seen by everyone; the `target` attribute is not kept.

## The corpora

- `quests` (docs/quests.md): the class's journal, finish and varbit.
- `veronica-dialogue`, `ernest-the-chicken`, `professor-oddenstein-dialogue` and `manor-fountain-dialogue`
  (`suite::content_dialogues::draynor::`): each class compiled unchanged over the dialogue content kit with the
  overlay above; the provenance files list the covered branches (every stage, option, lever combination and
  `FishFoodUses` pair), with failure sweeps.
- What the corpora do not establish: the walks, the scenery, the zones and the interpreter in a world. The scenario
  covers that.

## The live scenario

`RS09_LIVE_SCENARIOS=ernest_the_chicken` (tests/live_quests/ernest_the_chicken.toml), every stage with real
actions: Veronica starts the quest (10); the professor names the chicken (20); the fish food and the poison make
poisoned fish food, which kills the piranhas so the gauge can be taken; the compost heap's key opens the tube's
room; the bookcase, the ladder and the lever route (computed from the cache) reach the oil can; the professor's
machine turns Ernest back and his dialogue finishes the quest (100, 300 coins, the reward screen). The travel
between floors is `::tele`.

## Dialogue explorer

`crates/headless/explore/veronica-dialogue.toml` (Veronica at 0, 10, 20, 100) and
`professor-oddenstein-dialogue.toml`.

## Original dead end kept

At Ernest the Chicken's stage 10 Professor Oddenstein's menu offers the machine and the house as well as Ernest.
The house sets the dialogue's stage 20, which the class's stage-10 branch has no case for, so the chatbox stays
open with nothing to continue (the machine runs into Ernest's story from its line 11). The port keeps both as the
original has them; the explorer has no stage-10 target for that reason and the live scenario takes Ernest.
