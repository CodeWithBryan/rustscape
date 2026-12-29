# The Restless Ghost (`RestlessGhost`)

A port through the quest-content kit (docs/quest-kit.md). Father Aereck in Lumbridge's church wants the ghost in his
graveyard gone; Father Urhney in Lumbridge Swamp hands over the Amulet of Ghostspeak; the ghost, shown when its
coffin is opened, has lost its skull to a warlock; the skull lies on the altar in the Wizards' Tower basement,
guarded by a skeleton, and goes back into the coffin.

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `RestlessGhost` (`content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhost.java`) | `world/content/lumbridge/restless_ghost.rs` | `quests` (docs/quests.md) |
| `FatherAereckDialogue` (456) | `world/content/lumbridge/father_aereck_dialogue.rs` | `father-aereck-dialogue` (2,769) |
| `FatherUhrneyDialogue` (458) | `world/content/lumbridge/father_uhrney_dialogue.rs` | `father-uhrney-dialogue` (3,701) |
| `RestlessGhostDialogue` (457) | `world/content/lumbridge/restless_ghost_dialogue.rs` | `restless-ghost-dialogue` (3,786) |
| `RestlessGhostPlugin` (the coffins and the altar), `RestlessGhostSkull`, `SkullDropPlugin` | `world/content/lumbridge/restless_ghost_plugin.rs`, live `world/live/restless_ghost.rs`, `world/live/ported/restless_ghost_plugin.rs` | `restless-ghost-dialogue` |
| `RestlessGhostPlugin.RestlessGhostNPC` (459, 457) | `world/npc_classes/classes.rs` (`Class::RestlessGhost`) | `npc-classes` (docs/npc-classes.md) |

## What is ported

- `RestlessGhost`: `Quest(THE_RESTLESS_GHOST, 25, 24, 1, 107, 0, 4, 5)`, `newInstance` (defines OldCronDialogue,
  `content.region.misthalin.draynor.quest.anma`, whose class is not ported: the definition is compiled only),
  `drawJournal` at every stage and `finish` (1 quest point, 1125 Prayer experience, the skull's model, varp 728 to
  31, `restless-ghost:urhney` removed). It is in `live::quests::PORTED`.
- `FatherAereckDialogue`: the start (stage 10), a line for each later stage (Urhney not yet found at 10: the
  `restless-ghost:urhney` game attribute), the gravestone shop (interface 652), Saradomin and the church, the
  Lumbridge diary task (0, 15) of the gravestone question.
- `FatherUhrneyDialogue`: the greeting's answers, the amulet at stage 10 (552, stage 20, `/save:restless-ghost:urhney`;
  a full pack ends the dialogue with a message), the lost amulet (held or worn, banked, or a spare with the Lumbridge
  diary task (1, 12)).
- `RestlessGhostDialogue`: without the amulet worn the three answers of ghost-speak; with it the skull's story at
  stage 20 (stage 30), the search at 30 (the skull held or not), the find at 40, "Fine, thanks." at any other stage.
- `RestlessGhostPlugin`: "open", "close" and "search" on the six coffin ids (2145, 15061, 15052, 15053, 15050,
  15051; the altar is the 2146 multiloc's 15050/15051 by varbit 2130). The first option of any player makes the
  world's static `GHOST` (`new RestlessGhostNPC(457, 3250 3195 0)`, initialised and invisible, never reclaimed).
  Opening the closed coffin (2145) replaces it with 15061 (animation 536) and, unless the quest is complete, shows the
  ghost for 100 ticks; "open" falls through to "close" as the original's switch does. The altar at stage 30 gives the
  skull (dropped when the pack is full), sets varp 728 to 5, stage 40, and makes the skeleton (`NPC.create(459,
  3120 9568 0)`: not walking, not respawning, its "player", melee, attacking). 15051's search gives a spare skull
  when the quest is not complete and none is held or banked, then sets stage 40.
- `RestlessGhostSkull`: the skull on 2145, 15052 or 15061 (UseWithHandler 94 live): on the closed coffin the hint,
  otherwise the skull removed and the quest finished. It has no `getDestination`, so it is in the live use-with
  walk's list of handlers that keep UseWithHandler's (`items/use_with.rs`; a handler missing from that list is
  refused silently, as the original's printStackTrace). The open coffin 15061 is a multiloc (varbit 2129: 15052,
  15053): the event's node is its child. `SkullDropPlugin`: the skull's "drop" refused with a message.
- `RestlessGhostNPC`: `construct` (autowalk off), `init` (the melee style), `tick` (with a "player": its `dead`
  attribute or the player not within 16 tiles on its plane clears it), `isAttackable` (only by its player; the cast
  to Player first), `finalizeDeath` (then the "player" removed) and `isHidden` (respawning, the viewer's quest
  complete, or another player's NPC). Live: `new RestlessGhostNPC().newInstance(arg)` defines the class in the live
  world's registry when RestlessGhostPlugin installs (`Live::install_ported`); isHidden is the NPC renderer's
  (`live/npcs.rs`), isAttackable the combat kernel's runtime class (`GardenerClass`, which dispatches by class).
- Live state (`live/restless_ghost.rs`): the ghost, its hiding pulses (due 100 ticks later, run after the world
  runner's pulses) and each skeleton's "player" by node (the attribute store holds no players). A player's logout
  drops it from every NPC.

## Rules for changes

- Run `cargo xtask quests-oracle --check`, `cargo xtask father-aereck-dialogue-oracle --check`,
  `cargo xtask father-uhrney-dialogue-oracle --check`, `cargo xtask restless-ghost-dialogue-oracle --check`,
  `cargo xtask npc-classes-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all -- suite::quests::
  suite::npc_classes:: suite::content_dialogues::lumbridge::`, plus the live_world scenario `restless_ghost`
  (tests/live_quests).
- Keep the original's quirks: "open" falls through to "close"; the altar's `hasSkull` is the scenery id 15051 (the
  skull is given only on 15050); the spare skull's search sets stage 40 whatever the stage; Aereck's stage-10 branch
  sends nothing when Urhney was found.
- The three corpora's overlays are copies of the quest kit's (oracle/quest-kit/stand-ins) with their own additions
  (`GameAttributes.getAttributes().containsKey` recorded; for the plugin Morgan's NPC members, AbstractNPC's
  three-argument constructor and init, CombatPulse.setStyle, Scenery.transform, RestlessGhostNPC's overrides
  compile-only): update them when the quest kit's stand-ins change. The content kit's `useWith` op, its
  UseWithHandler, NodeUsageEvent and SceneryBuilder stand-ins and the `resetStatic` op came with this port.

## Not ported

- The start-up's three 459 spawns (near 2566 9507) stay plain NPCs: the live world defines RestlessGhostNPC when the
  ported content installs, after the NPC spawner, where the original's plugin scan ran before it (so the original's
  skeletons there are RestlessGhostNPCs without a player: never attackable).
- The ghost-speak dialogue cannot be an explorer target (the ghost is made by the coffin, invisible until then, and
  the amulet must be worn); the live_world scenario walks it.

## The corpora

- `quests`: the class (journal, finish, scan).
- `father-aereck-dialogue`, `father-uhrney-dialogue`: each NPC at every stage, with unknown buttons, Continues past
  the ends and failure sweeps.
- `restless-ghost-dialogue`: the ghost's dialogue, RestlessGhostPlugin's registration and handlers, the skull on
  each coffin and its drop.
- `npc-classes`: RestlessGhostNPC (the `restless_ghost_cases` batch).
- What the corpora do not establish: packet bytes, real interfaces or definitions. The live_world scenario
  `restless_ghost` walks the quest in the world; the explorer files `father-aereck-dialogue` and
  `father-uhrney-dialogue` walk the two priests.
