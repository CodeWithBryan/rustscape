# Jungle Potion (`JunglePotion`, `TrufitusHandler` with `TrufitusJPDialogue`, `JunglePotionListeners`)

The original Jungle Potion (`content/region/karamja/quest/junglepotion/` and
`content/region/karamja/handlers/TrufitusHandler.kt`): the quest class, Trufitus Shakaya's handler and quest
dialogue, and the herb and cave listeners. It is playable live from the start to the reward (the scenario
`tests/live_quests/jungle_potion.toml`).

## What is ported

| Original | Port | Checked by |
| --- | --- | --- |
| `JunglePotion.kt` | `world::content::karamja::jungle_potion` | the quests corpus (`oracle/quests`, the "jungle" group) |
| `TrufitusHandler.kt`, `TrufitusJPDialogue.kt` (`TrufitusJunglePotionDialogueFile`), `JunglePotionListeners`' companion `giveHerb` | `world::content::karamja::trufitus_handler` | `trufitus-handler` (4,807 cases: 207 designed, 4,600 failure cases), `suite::content_listeners::karamja::trufitus_handler` |
| `JunglePotionListeners.kt` (the listeners) | `world::live::jungle_potion` | the live scenario only (no corpus) |

`Quest(JUNGLE_POTION, 81, 80, 1, 175, 0, 1, 12)`. `drawJournal` draws from line 12 by the repository stage
(`getStage(player)` shadows the argument) and whether `getQuestStage` is above 0: the start; each herb's struck and
open lines for stages 1 to 11; the summary from 12 up (stages 12 to 99 draw only the base body). `updateVarps` sets
varp 175 (saved) to the stage, 12 from stage 12 up, and once complete the ten Tai Bwo Wannai villagers' varbit 902
(saved) to 306783378. `reset` clears the varbit (saved) and synchronises the tab. `finish`: the title on 277:4, the
clean volencia moss's model, "1 Quest Point" and "775 Herblore XP", and 775 Herblore experience. It is in
`live::quests::PORTED`, and the quest tab's varp is written natively for it (live_world's `QUEST_TAB_NATIVE`).

### Trufitus (`trufitus_handler`)

`TrufitusHandler` registers Talk-to on Trufitus (740) and a use-with of any item on him. Talk-to opens the
DialogueLabeller conversation of `TrufitusJunglePotionDialogueFile`: its first exec jumps to `start`, the second to
`jpot<stage>`. Stage 0 is the greeting tree (with the player's gender in one line) and the offer; accepted, the
quest starts (1). Each herb stage asks for the next herb (with its clue pages) or, holding the clean herb, takes it
(stages 2n+1); the last (11) finishes the quest. Stage 100 is the after-quest tree. A herb used on him: a clean
herb he is still asking for opens the file at its check label; one already handed over is bought back by
`giveHerb` (`removeItem`, `RandomFunction.random(1, 5)` coins added or dropped, his NPC line split at 54
characters and "Trufitus gives you ... for the ..."); a grimy herb on its finding stage opens `dirtyherb`; anything
else `sorrybwana`. The corpus compiles the three sources unchanged over the Kandarin quest kit
(`oracle/jungle-potion-kit`, which adds casts to Node, `Animation.getDuration` and `RandomFunction.roll`, the
latter original text).

### The live binding (`live::jungle_potion`)

`JunglePotionListeners`, written over the live world's services with the original's ids, messages, checks and
order: the five herb searches (option "search"): the marshy jungle vine (2575) from stage 1 and the
fungus-covered cavern wall (32106) from stage 9 run `findHerb`, a queued script (delay 0, weak) that animates
(2094, 2097), says "You search the ...", waits the animation's duration, then on a one-in-four roll adds the grimy
herb (or drops it), sends the item dialogue "You find a grimy herb.", replaces the scenery with id + 1 for 80 ticks
and moves stage 1 to 2 or 9 to 10. The palm (2577, stage 3), the scorched earth (2579, 5) and the rock (2581, 7)
run `instaHerb` (at once, moving 3, 5 or 7 on). Below the stage each says its "nothing" message. The rocks (2584)
open the cave dialogue (enter: teleport to 2830, 9523); the hand holds (2585, "climb") the way out (2823, 3120).
Both dialogues are opened with a transient NPC 740, as the original's `NPC(NPCs.TRUFITUS_740)`.

## Rules for changes

- Run `suite::quests` and the quests corpus (JDK 11). Preserve its case count (docs/quests.md).
- Run `suite::content_listeners::karamja::trufitus_handler` and `cargo xtask trufitus-handler-oracle --check`;
  preserve its 4,807 cases.
- Run live_world `jungle_potion` after changing the live binding or the handler.
- `updateVarps` runs on every quest-tab synchronisation (each login): keep it infallible for every stage.
- `findHerb`'s roll happens in the queued script's second stage, after the animation's delay; a new interaction
  (weak script; `InteractionListeners` removes weak scripts) cancels it, as in the original. The search
  animations last ten ticks, so the scenario's chance searches retry only after `settle = 7800` milliseconds.

## Not ported

- Nothing of the quest's own sources; the villagers' post-quest dialogue (varbit 902) belongs to their own
  dialogue classes.

## Not covered by a corpus

The corpora do not establish packet bytes, real interfaces or a live session. `JunglePotionListeners` has no
corpus; the live scenario walks every stage with real actions.
