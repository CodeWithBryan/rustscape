# Clock Tower (`ClockTower`, Brother Kojo's dialogue and `ClockTowerListener`)

The original Clock Tower (`content/region/kandarin/ardougne/quest/clocktower`, with
`content/region/kandarin/ardougne/dialogue/BrotherKojoDialogue.kt`): the quest class, Brother Kojo's dialogue and its
file, and the listener that carries the quest. Playable end to end in the live world:
`tests/live_quests/clock_tower.toml` walks every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `ClockTower.kt` | `world::content::ardougne::clock_tower` | the quests corpus (`oracle/quests`, the "clock" group) |
| `BrotherKojoDialogue.kt`, `BrotherKojoDialogueFile.kt` | `world::content::ardougne::brother_kojo_dialogue` (docs/brother-kojo-dialogue.md) | `brother-kojo-dialogue` |
| `ClockTowerListeners.kt` (`ClockTowerListener`) | `world/live/clock_tower.rs` | the live scenario |

The quest class: the journal (drawn by the player's own stage, `getStage(player)` shadowing the argument; each cog's
line by its `/save:quest:clocktower-<colour>cogplaced` attribute, read twice as the source does) and `finish` (the
title, the coins' model, two reward lines, 500 coins with `addItemOrDrop`).

## The live binding

`world/live/clock_tower.rs` installs every ClockTowerListener registration in the source's order: the cogs on the
four wrong spindles ("The cog doesn't seem to fit."), each cog on its spindle (taken, its attribute set, the stage
up one unless the quest is complete), the two levers (the first swaps the rats' metal gate 37 between its closed and
open tiles with `replaceScenery`'s direction overload: WEST 3, SOUTH 6), gate 37's "open", the rat poison on the food
trough (the four messages, the attribute, then `runTask(player, 1)`: the local dungeon rats within 20 of the gate
walk to the rows before it, the original's nested loop kept, each dying 15 ticks later), the white cog's gate (loose
after the poison, else Kojo is to be asked), the blue cog's wall, the cogs' ground-item "take" (one at a time) with
the black cog's heat (the bucket of water or the ice gloves) and the bucket of water on the black cog. Named
deviations:

- The `runTask`s are this module's world tasks, not the player's pulse manager: a player who leaves first drops the
  rats' walk, and a rat already gone drops its death.

## Rules for changes

- Run `suite::quests` and `suite::content_dialogues::ardougne::brother_kojo_dialogue`;
  `cargo xtask brother-kojo-dialogue-oracle --check` and the quests corpus (JDK 11).
- The listener's live steps are walked by `tests/live_quests/clock_tower.toml`
  (`RS09_LIVE_SCENARIOS=clock_tower`, docs/live-world.md); keep it passing.
