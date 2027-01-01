# Fight Arena (`FightArena`; the quest class only)

The original Fight Arena (`content/region/kandarin/ardougne/quest/arena/`): only the quest class is ported.
`FightArenaListeners`, the dialogues (Lady Servil, the guards, the lazy guard, the barman, Jeremy and Justin Servil,
General Khazard, ...), the cutscenes and the arena NPCs (the ogre, the scorpion, Bouncer) are not, so the quest is
not playable live and has no live scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `FightArena.kt` | `world::content::ardougne::fight_arena` | the quests corpus (`oracle/quests`, the "arena" group) |

`Quest(FIGHT_ARENA, 61, 60, 2, 17, 0, 1, 14)`. `drawJournal` draws the base body, then from line 11: at stage 0 the
start and the level line, struck for a combat level of 89 or more (`player.properties.combatLevel`, read after the
first two lines: `quests::Host::combat_level`, the live profile's combat level); then the sections opening at 10,
20, 35, 50, 60, 68, 71, 88 (its two lines struck at 89 and 91), 91 and 99, each struck past its own boundary, and
`%%QUEST COMPLETE!&&` at 100. `finish`: the coins' model, four reward lines (10 to 13), 12,175 Attack and 2,175
Thieving experience and 1,000 coins added or dropped. It is in `live::quests::PORTED`.

## Rules for changes

- Run `suite::quests` and the quests corpus (JDK 11). Preserve its case count (docs/quests.md).

## Not ported

- Everything but the quest class (above).

## Not covered by a corpus

The corpus does not establish packet bytes, real interfaces or a live session.
