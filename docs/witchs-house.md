# Witch's House (`WitchsHouse`, `BoyDialoguePlugin` and the house's handlers)

The original Witch's House (`content/region/asgarnia/taverley/quest/witchshouse/`): the quest class, the boy's
dialogue, the house's option and use handlers, the ball's ground item plugin, the three NPC classes and the diary.
Playable end to end in the live world: `tests/live_quests/witchs_house.toml` walks every stage with real actions.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `WitchsHouse.java` | `world::content::taverley::witchs_house` | the quests corpus (`oracle/quests`, the "witchhouse" group) |
| `BoyDialoguePlugin.java` (895) | `world::content::taverley::boy_dialogue_plugin` | `boy-dialogue-plugin` (562 cases) |
| `WitchsHousePlugin.java` (with `WitchsHouseUseWithHandler` and its anonymous magnet handler) | `world/live/witchs_house.rs` | the live scenario |
| `BallInteraction.java` (PluginInteractionManager's ground item plugin on 2407) | `world/live/witchs_house.rs`, answered by `world/live/ground_items.rs` | the live scenario |
| `MouseNPC.java`, `WitchsExperimentNPC.java`, `NoraTHaggNPC.java` | `world/live/witchs_house.rs` | the live scenario |
| `WitchesDiaryBook.kt` (2408 "read", BookInterface's FANCY_BOOK_3_49) | `world/live/witchs_house.rs` over `world::books` | the live scenario |

The quest class: `Quest(WITCHS_HOUSE, 124, 123, 4, 226, 0, 1, 7)`; `drawJournal` by its stage argument (the start
lines at 0, the garden line at 10, the completed lines from 100) and `finish` (four quest points, 6,325 Hitpoints
experience, the ball's item zoom). It is in `live::quests::PORTED`.

The boy: the greeting before the quest (its two refusals and the start at "Ok, I'll see what I can do."), the busy
boy after it, the ball asked for during the quest, and the ball given back (removed, then the finish). `open` never
sets the dialogue's `npc` field: its NPC lines go by the NPC id (`getIds()[0]`), as the original's do.

## The live binding

`world/live/witchs_house.rs` installs, when the class scan names them:

- WitchsHousePlugin's thirteen definition handlers: the flower pot's "look-under" (the door key), the front door (the
  key, or from inside; locked after the quest), the basement gates (the leather gloves worn, else a hit of
  `RandomFunction.random(2, 3)` and the shock), the back door (the magnet on the mouse, or from outside), the
  gramophone, the stairs, the piano, the boxes (the needle, gloves, boots, cabbage and thread in turn), the cupboard
  (the magnet), the shed door (the shed key, or from inside) and the fountain's "check" (the shed key once the diary
  is read; its `debug` line first).
- WitchsHouseUseWithHandler: the cheese on the mouse hole (15518): the mouse (901, MouseNPC) comes out for six ticks
  (`(int) (4 / 0.6)`), even when the cheese could not be removed (the original's `if` has no braces); with a mouse
  out, "You can't do this right now." first. The magnet on the mouse attaches it (`attached_magnet`).
- BallInteraction's take of the ball: the plugin answers at the packet (`world/live/ground_items.rs`,
  `ground_plugin`); its shared `handled` field is kept (`Walk::witchs_ball`), so the "Finish fighting the
  experiment first!" branch answers the last value. Before the shapeshifter is killed the take lowers skills 0 to 4
  by five (the original's loop indices: attack, defence, strength, hitpoints, ranged), sends the glare and spawns
  WitchsExperimentNPC at the saved form (`witchs_house:experiment_id`, default 897); afterwards, a player without the
  ball takes it with the ordinary pickup.
- WitchsExperimentNPC: attacks its player every tick it is not attacking, gone (and `npc_spawned` removed) when the
  player leaves its view; only its player can attack or be its target; its player's kill locks it, saves the form's
  id and, a tick later, restores and transforms it into the next form (spider, bear, wolf) with the form's two
  messages; the wolf's kill sets `witchs_house:experiment_killed` and clears it.
- NoraTHaggNPC: patrols the maze's row (y 3463) between x 2904 and 2930 one step a tick; a player in her sector,
  ahead of her or on her column, in line of sight, not interaction-locked and alive is spotted (her animation 5803
  and the original's location message), locked, and over five ticks loses the ball and both keys, hears her two
  lines, sees the graphics and the minimap state, and is teleported to the front door.
- WitchesDiaryBook: the read opens the diary on interface 49 and stores its display callback; the page turns run its
  `display`, whose last page sets `/save:readWitchsBook`.

Named deviations:

- WitchsHousePlugin's definition handlers and the use handlers are listener-registry lambdas of the same ids and
  options (the live dispatch runs listeners first, as the original's InteractionListeners do; no listener of these
  ids exists). The plugin's own put on the diary's "read" has no case, and WitchesDiaryBook's listener runs first in
  the original: it is not registered.
- The pulses (the transform, Nora's teleport) are this module's world tasks, run after the world's pulses; a player
  leaving drops them. Nora's `tick()` own part runs once a tick after the NPC ticks.
- NoraTHaggNPC's `newInstance` (`configure(); init()` at the class scan) runs on the world's first tick, not at
  start-up (the start-up records are the original's without the content's NPCs).
- ExperimentType END's `npc.transform(-1)` is not made (no NPC type -1): the shapeshifter is cleared in its place.
- BallInteraction's `MovementPulse` to the tile south of the ball is a smart-path walk.
- A cleared mouse stays held (the player's last one, dropped at the next mouse and at logout): the original's cleared
  NPC object outlives `clear()` while the player's face and interaction still refer to it, and reclaiming it here
  left the player's next walk on a missing node. Its tick ends at the clear (the original's later reads of the
  cleared NPC change nothing).
- BookInterface's component listener on 49 runs only the diary's display (for a player whose stored callback is the
  diary's); the Book on Baxtorian, the other book on 49, keeps its first page as before (docs/waterfall-quest.md).

## Rules for changes

- Run `suite::quests` and `suite::content_dialogues::taverley::boy_dialogue_plugin`;
  `cargo xtask boy-dialogue-plugin-oracle --check` and the quests corpus (JDK 11). Preserve the case counts above.
- The boy's corpus cases give `questRandom` (the finish's jingle draw).
- The live steps are walked by `tests/live_quests/witchs_house.toml` (`RS09_LIVE_SCENARIOS=witchs_house`,
  docs/live-world.md); keep it passing. Its garden steps `goto` past Nora's patrol: a spotted player loses the keys.
- The explorer targets (`crates/headless/explore/boy-dialogue-plugin.toml`) cover the boy's four states.

## Not ported

- WitchsHousePlugin's `case 897..900` (`option.equals("attack")`): never registered on an NPC by its `newInstance`,
  so never reached.
- `ExperimentSession` (commented out of the original's `startFight`, which nothing calls).
- `storeBookInHouse` (POH bookcase storage) answers false.

## Not covered by a corpus

The live binding: no JVM corpus checks WitchsHousePlugin, the use handlers, BallInteraction, the three NPC classes
or the diary; the scenario walks them. The corpora do not establish packet bytes, real interfaces, scenery or
definitions, the walks or a live session.
