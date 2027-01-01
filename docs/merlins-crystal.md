# Merlin's Crystal (`MerlinCrystal`; the quest class only)

The original Merlin's Crystal (`content/region/kandarin/seers/quest/merlinsquest/`): only the quest class is
ported. Its fifteen plugins (the dialogues of King Arthur, the knights, the Lady of the Lake, the beggar, the candle
maker and Thrantax, `MerlinCrystalPlugin`, `MerlinCrystalOptionPlugin`, `CrateCutscenePlugin`, `SirMordredNPC`,
`ThrantaxNPC`) and `MerlinListeners` / `ArheinMCDialogue` are not, so the quest is not playable live and has no live
scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `MerlinCrystal.java` | `world::content::seers::merlin_crystal` | the quests corpus (`oracle/quests`, the "merlin" group) |

`Quest(MERLINS_CRYSTAL, 87, 86, 6, 14, 0, 1, 7)`. `drawJournal` draws the base body, then one `line` from line 11
chosen by the stage argument (0, 10, 20, 30 and 40, 50, 60, 70, 80, 90, 99, 100; any other stage draws only the base
body). `finish`: the base body, "6 Quest Points" (277:10), "Excalibur" (277:11), Excalibur's model (zoom 235, 277:5)
and the tab's sync. `hasRequirements` is true. `newInstance` defines the fifteen plugins in the original's order
(`PLUGINS`; the live world registers none of them, as every unported plugin). It is in `live::quests::PORTED`.

## Rules for changes

- Run `suite::quests` and the quests corpus (JDK 11). Preserve its case count (docs/quests.md).

## Not ported

- Every plugin above and the listeners: the quest cannot be started live (King Arthur answers with the unported
  dialogue refusal).

## Not covered by a corpus

The corpus does not establish packet bytes, real interfaces or a live session.
