# Vampire Slayer (`VampireSlayer`, Morgan, Dr Harlow, Count Draynor)

A port of the quest-content kit (docs/quest-kit.md). Morgan in Draynor Village asks the player to rid the village of
Count Draynor; Dr Harlow in Varrock's Blue Moon Inn trades a stake for a beer; the Count sleeps in a coffin in Draynor
Manor's basement and dies for good only to a stake and hammer. The reward is 3 quest points and 4825 Attack
experience. This port covers the quest class, both dialogues, the scenery plugin and the Count's NPC class. Each part
is checked against a JVM corpus:

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `VampireSlayer` (`content/region/misthalin/draynor/quest/vampire/VampireSlayer.java`) | `world/content/draynor/vampire_slayer.rs` | `quests` (docs/quests.md) |
| `MorganDialogue` (755, `content/region/misthalin/draynor/dialogue/MorganDialogue.java`) | `world/content/draynor/morgan_dialogue.rs` | `morgan-dialogue` |
| `VampireSlayerPlugin` (`quest/vampire/VampireSlayerPlugin.java`) | `world/content/draynor/vampire_slayer_plugin.rs`, `world/live/vampire_slayer.rs` | `morgan-dialogue` (its plugin cases) |
| `DrHarlowDialogue` (756, `content/region/misthalin/varrock/dialogue/DrHarlowDialogue.java`) | `world/content/varrock/dr_harlow_dialogue.rs`, `world/live/ported/dr_harlow_dialogue.rs` | `dr-harlow-dialogue` |
| `MissSchismDialogue` (2634, `content/region/misthalin/draynor/dialogue/MissSchismDialogue.java`) | `world/content/draynor/miss_schism_dialogue.rs` | `miss-schism-dialogue` |
| `VampireSlayerNPC` (757, `quest/vampire/VampireSlayerNPC.java`) | `world/npc_classes/classes.rs` (`Class::VampireSlayer`), `world/live/subclasses.rs`, `world/live/vampire_slayer.rs` (`VampireClass`) | `npc-classes` (docs/npc-classes.md) |

## What is ported

- `VampireSlayer`: `Quest(VAMPIRE_SLAYER, 30, 29, 3, 178, 0, 1, 3)` (varp 178: 0, 1 started, 3 done), `newInstance`
  (itself), `drawJournal` (stages 0, 10, 20, 30 and 100; any other stage draws only the base body) and `finish` (the
  base body, 4825 Attack experience, "3 Quest Point" and "4825 Attack XP", the stake's model at zoom 260). It is in
  `live::quests::PORTED`.
- `MorganDialogue`: the plea at stage 0 with its three options (two start the quest: `quest.start` and the tab
  synchronised on the last Continue), the reminder from 10 to 30, the thanks at 100; any other stage opens with no
  line.
- `DrHarlowDialogue`: the drink request, then by stage: 10 (the options; "Morgan needs your help!" sets 20), 20 and
  30 (the beer given, removed, stage 30, the stake handed over and the advice; at 30 with no stake in the bank or
  pack, the stake handed over again first), any other stage ("No, you've had enough."). A full pack drops the stake
  at Dr Harlow's location for the player.
- `VampireSlayerPlugin`: `newInstance`'s four definition handlers (the garlic cupboard 33502 and the coffin 2614
  "option:open", the basement stairs' "option:walk-down" 32835 and "option:walk-up" 32836) and `handle`: the coffin
  (a pillow at 100; at 30 with a stake or a hammer (the original's `&&` of two negations), Count Draynor made at the
  player's location with `setRespawn(false)`, its "player" attribute, `init` and the attack, unless the player's
  "count" is still active; the message when neither is held), the cupboard's clove of garlic (with the message when
  the pack is full), the stairs' teleports to (3077, 9770, 0) and (3115, 3356, 0).
- `MissSchismDialogue`, an outside gate that only reads `questRepository.isComplete(VAMPIRE_SLAYER)`: the news
  (the vampire: "nothing to tell NOW" once the quest is complete, otherwise the shorthand `npc(...)` line; the bank
  robbery), who she is (the museum exchange only once the quest is complete) and the horrible woman.
- `VampireSlayerNPC` (docs/npc-classes.md has the member table): 40 hitpoints; the tick's leash (16 tiles from its
  player, the plane ignored, clears it), the attack, the candles' force chat and burn, the heals without the stake
  and hammer and with or without garlic; `onImpact`'s heal; `finalizeDeath` (the stake removed with the hammer held
  finishes the quest at stage 30); `checkImpact` (a player's hits zeroed without both); `isAttackable` (only its
  player). It is in `STARTUP_NPC_CLASSES`.

## Rules for changes

- Run `cargo xtask quests-oracle --check`, `cargo xtask morgan-dialogue-oracle --check`, `cargo xtask
  dr-harlow-dialogue-oracle --check`, `cargo xtask miss-schism-dialogue-oracle --check` and `cargo xtask npc-classes-oracle --check` (JDK 11), and `cargo test -p
  rs09-server --test all -- suite::quests:: suite::content_dialogues::draynor::morgan_dialogue
  suite::content_dialogues::varrock::dr_harlow_dialogue
  suite::content_dialogues::draynor::miss_schism_dialogue suite::npc_classes::`. Preserve the `quests` cases
  (docs/quests.md), the 1,148 `morgan-dialogue` cases, the 2,284 `dr-harlow-dialogue` cases, the 1,999
  `miss-schism-dialogue` cases and the `npc-classes`
  cases (docs/npc-classes.md).
- The live binding runs live_world's `vampire_slayer` quest scenario (`RS09_LIVE_SCENARIOS=vampire_slayer`) and the
  explorer's targets (`RS09_EXPLORE=morgan-dialogue,dr-harlow-dialogue,miss-schism-dialogue`).
- Keep the original's quirks:
  - The coffin's check is `!stake && !hammer`: either one alone lets the Count out; without both he cannot be
    harmed (`checkImpact`) and heals 10 a tick, and his death then only says "The vampire returns to his coffin.
    Next time use a stake and hammer.".
  - `finalizeDeath` removes the stake (with the hammer held) before reading the stage: at any stage but 30 the stake
    goes and nothing else happens. A missing quest fails only after the removal.
  - The leash measures `getDistance` (x and y only): a player on another plane within 16 tiles keeps the Count.
  - Dr Harlow's stake-again branch checks the bank and the pack; the beer branch's `remove` failing leaves the
    dialogue on its stage with nothing sent.
  - Morgan's "Have you got any tips" option starts the quest too (both buttons go to stage 3).
- `morgan-dialogue`'s overlay (oracle/morgan-dialogue/stand-ins) is the quest kit's with NPC's `setRespawn`,
  `setAttribute` and `isActive` recorded; other corpora do not list it.

## Live world

- The quest class is in `live::quests::PORTED`; both dialogues are kit DialoguePlugins (`PORT` live) registered by
  the class scan; the plugin's handlers are content scenery option handlers.
- The player's "count" and the Count's "player" are kept by node in `live::vampire_slayer` (the live attribute store
  holds no NPC values). A logout drops the player's "count" and clears its Count if it is still in the world (the
  tick's clear with its player gone; DesertTreasure's bosses go the same way); a Count that has left the world
  (killed, cleared by its 16-tile leash or a logout) loses its "player" each tick (`vampire_slayer_reclaim`, before
  the transient NPCs are reclaimed), so no departed player's state stays reachable through the world-level map. `setRespawn(false)` is the start-up's no-respawn attribute.
- `isAttackable` and `checkImpact` reach the combat kernel through the NPC's runtime class (`VampireClass`, an
  `npc_behaviour::NpcClass` chosen for an NPC whose row is `Class::VampireSlayer`).
- The candles' `player.sendChat` is the player's ForceChat mask.

## Not ported

- `QuestTabUtils`/`Requirement.kt`'s table entries are the framework's.

## The corpora

- `quests` (docs/quests.md): `VampireSlayer`'s journal at every stage and others, its finish (twice), `start`,
  `setStage`, `getConfig`, `toString`, the scan and the requirement checks.
- `morgan-dialogue` (`suite::content_dialogues::draynor::morgan_dialogue`): 1,148 cases (76 designed, the rest
  injected failures): MorganDialogue at every stage and option, and VampireSlayerPlugin's `newInstance` and every
  `handle` branch (the coffin at each stage with each of the stake and hammer held or not, an active or inactive
  "count", the cupboard with and without room, both stairs, an unregistered quest).
- `dr-harlow-dialogue` (`suite::content_dialogues::varrock::dr_harlow_dialogue`): 2,284 cases (81 designed, the rest
  injected failures): every stage, the beer held or not, the stake banked, held or neither, a full pack.
- `miss-schism-dialogue` (`suite::content_dialogues::draynor::miss_schism_dialogue`): 1,999 cases (73 designed,
  the rest injected failures): every branch with the quest not started, started and complete, an unregistered
  quest, an unknown button and a null NPC.
- `npc-classes`: VampireSlayerNPC's members (docs/npc-classes.md), rows 881 onwards.
- What the corpora do not establish: the dialogue interpreter, the reward screen, the combat itself and the quest
  repository in a world. The scenario covers that.

## The live scenario

`RS09_LIVE_SCENARIOS=vampire_slayer` (tests/live_quests/vampire_slayer.toml), every stage with real actions, from a
character holding a beer and a hammer (buying them is the shops') with 99 melee skills:
1. Morgan: the plea, "Ok, I'm up for an adventure." (stage 10).
2. Dr Harlow: "Morgan needs your help!" (stage 20); talked to again, the beer given and the stake handed over (stage
   30).
3. The cupboard upstairs in Morgan's house: a clove of garlic. Draynor Manor's basement stairs: the basement.
4. The coffin: Count Draynor appears and attacks; killed with the stake and hammer held: the reward screen's texts,
   stage 100, 3 quest points, the stake gone, the journal's "QUEST COMPLETE!", and Morgan's thanks.

## Dialogue explorer

`crates/headless/explore/morgan-dialogue.toml` and `crates/headless/explore/dr-harlow-dialogue.toml` give Morgan at
stages 0, 10 and 100 and Dr Harlow at stages 0, 10, 20 (no beer) and 30 (no stake);
`crates/headless/explore/miss-schism-dialogue.toml` gives Miss Schism with the quest not done and done.
