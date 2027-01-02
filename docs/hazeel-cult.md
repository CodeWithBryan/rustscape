# Hazeel Cult (`HazeelCult`; the quest class only)

The original Hazeel Cult (`content/region/kandarin/ardougne/quest/hazeelcult/`): only the quest class is ported.
`HazeelCultListeners` (the sewer valves, the rafts, the poison, the wardrobe, the scroll) and the dialogues of
Ceril, Clivet, Alomone, Henryeta, Philipe, Butler Jones, the guard and the wardrobe reveal are not, so the quest is
not playable live and has no live scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `HazeelCult.kt` (with `HazeelCultListeners`' companion constants) | `world::content::ardougne::hazeel_cult` | the quests corpus (`oracle/quests`, the "hazeel" group) |

`Quest(HAZEEL_CULT, 74, 73, 1, 223, 0, 1, 9)`. The companion's `carnilleanArc` and `mahjarratArc` each read the two
saved attributes (`/save:quest:hazeelcult-hazeel`, `/save:quest:hazeelcult-carnillean`) through ContentAPI
`getAttribute`, short-circuited as the original's `&&`; `drawJournal` reads mahjarrat's then carnillean's after the
base body, then draws from line 11 the shared sections (stages 0, 1, 2), the Mahjarrat side's (3, 4, 5, 100) and the
Carnillean side's (2, 4, 5, 100), each struck once the next is reached, and QUEST COMPLETE! at 100. `finish`: the
coins' model, three reward lines (10 to 12), 1,500 Thieving experience and 2,000 coins added or dropped. `reset`
removes the seven attributes. It is in `live::quests::PORTED`. The corpus compiles the quest class unchanged over a
stand-in `HazeelCultListeners` whose companion holds the original constant lines (the `ORIGINAL_HAZEEL_CONSTANTS`
marker); the companion's `fakeFinish` is compiled but not reached by the class.

## Rules for changes

- Run `suite::quests` and the quests corpus (JDK 11). Preserve its case count (docs/quests.md).
- Keep the arcs' read order and short-circuit (each is a pair of recorded calls).

## Not ported

- `HazeelCultListeners` and every dialogue above; the companion's `fakeFinish` (the Carnillean side's false
  ending, called by Ceril's dialogue).

## Not covered by a corpus

The corpus does not establish packet bytes, real interfaces or a live session.
