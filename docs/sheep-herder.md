# Sheep Herder (`SheepHerder`; the quest class only)

The original Sheep Herder (`content/region/kandarin/ardougne/quest/sheepherder/`): only the quest class is ported.
`HalgriveDialogue`, `OrbonDialogue`, `GateInteractionHandler`, `SheepPoisonHandler`, `IncineratorHandler`,
`ProdActionHandler` and `HerderSheepNPC` are not, so the quest is not playable live and has no live scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `SheepHerder.java` | `world::content::ardougne::sheep_herder` | the quests corpus (`oracle/quests`, the "herder" group) |

`Quest(SHEEP_HERDER, 113, 112, 4, 60, 0, 1, 3)`. `drawJournal` reads, before the base body, the protective gear
(the inventory's plague jacket and trousers, else the equipment's, `containsItem`, short-circuited; any stage from 20
has it) and `sheep_herder:all_dead`, then draws from line 12: the start at 0; otherwise the accepted lines, the gear
lines (struck) or Orbon's hint, at 10 the herding lines by each sheep's attribute (read in red, green, blue, yellow
order, only when not all dead), and from 100 the summary and `%%QUEST COMPLETE!&&`. `finish`: the coins' model, two
reward lines, the five attributes removed, then 3,100 coins by `inventory.add(item)` (nothing dropped).
`newInstance` constructs and `init`s the sixteen `HerderSheepNPC`s, then Farmer Brumty (291 at 2594, 3357:
`setWalks(false)`, `setRespawn(true)`, `init`, `setDirection(NORTH)`), through `quests::Host::npc_new`,
`npc_init`, `npc_set_walks`, `npc_set_respawn` and `npc_set_direction` (recorded by the corpus's NPC adapter, the
herder sheep a stand-in of its super call). It is in `live::quests::PORTED`.

## Rules for changes

- Run `suite::quests` and the quests corpus (JDK 11). Preserve its case count (docs/quests.md).

## Not ported

- Everything but the quest class (above).
- Live, `newInstance` does not run (the live world registers `PORTED` directly, without the class scan), so the
  herder sheep and Farmer Brumty are not spawned; the live quest host refuses the NPC services by name.

## Not covered by a corpus

The corpus does not establish packet bytes, real interfaces or a live session. `HerderSheepNPC`'s own constructor
body and behaviour are not run by the corpus.
