# Jungle Potion (`JunglePotion`; the quest class only)

The original Jungle Potion (`content/region/karamja/quest/junglepotion/`): only the quest class is ported so far.
`TrufitusJPDialogue.kt` (Trufitus's quest dialogue) and `JunglePotionListeners.kt` (the five herb searches, the
cave's rocks and hand holds) are not, so the quest is not playable live yet and has no live scenario.

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `JunglePotion.kt` | `world::content::karamja::jungle_potion` | the quests corpus (`oracle/quests`, the "jungle" group) |

`Quest(JUNGLE_POTION, 81, 80, 1, 175, 0, 1, 12)`. `drawJournal` draws from line 12 by the repository stage
(`getStage(player)` shadows the argument) and whether `getQuestStage` is above 0: the start; each herb's struck and
open lines for stages 1 to 11; the summary from 12 up (stages 12 to 99 draw only the base body). `updateVarps` sets
varp 175 (saved) to the stage, 12 from stage 12 up, and once complete the ten Tai Bwo Wannai villagers' varbit 902
(saved) to 306783378. `reset` clears the varbit (saved) and synchronises the tab. `finish`: the title on 277:4, the
clean volencia moss's model, "1 Quest Point" and "775 Herblore XP", and 775 Herblore experience. It is in
`live::quests::PORTED`, and the quest tab's varp is now written natively for it (live_world's
`QUEST_TAB_NATIVE`).

## Rules for changes

- Run `suite::quests` and the quests corpus (JDK 11). Preserve its case count (docs/quests.md).
- `updateVarps` runs on every quest-tab synchronisation (each login): keep it infallible for every stage.

## Not ported

- `TrufitusJPDialogue.kt` and `JunglePotionListeners.kt` (above): Trufitus still answers with the unported
  dialogue refusal, and the herb scenery has no handler.

## Not covered by a corpus

The corpus does not establish packet bytes, real interfaces or a live session.
