# The Fremennik Trials (`FremennikTrials` and its trials)

The quest that makes the player an honorary Fremennik and gates Rellekka's council content, the Fremennik helms and
rings, Lunar Diplomacy and more (`Quests.THE_FREMENNIK_TRIALS` is read by about twenty classes outside the quest's
folder). It is the biggest quest of the pinned server (`content/region/fremennik/rellekka/quest/thefremenniktrials/`,
about 5,000 lines). This port is **partial**: what is ported, each with its JVM corpus, is listed below, and so is
what is not.

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `FremennikTrials` (`FremennikTrials.kt`, package `core.game.content.quest.fremtrials`) | `world/content/rellekka/fremennik_trials.rs` | `quests` (docs/quests.md) |

## What is ported

- `FremennikTrials`: `Quest(THE_FREMENNIK_TRIALS, 64, 63, 3, 347, 0, 1, 10)` (varp 347: 0, 1 started, 10 done; no
  `getConfig` override), `newInstance` (three `SkillRequirement`s added to a list nothing reads; itself),
  `drawJournal` (the base body; then, by `questRepository.getStage > 0` and the stage argument: the requirements with
  the Woodcutting 40, Crafting 40 and Fletching 25 lines struck when the static level is met; the seven councillors
  struck by their `fremtrials:<name>-vote` attributes and "So far I have gotten N votes." (`1 vote` for one) from
  `fremtrials:votes`; or the completion text and the `fremennikname` attribute, "hingerdinger lmao" when unset) and
  `finish` (the base body, the Fremennik helm's model at zoom 235, five reward lines from 277:10, 2,812.4 experience
  in Strength, Defence, Attack, Hitpoints, Fishing, Thieving, Agility, Crafting, Fletching and Woodcutting in that
  order, then `syncronizeTab`). It is in `live::quests::PORTED`.
- The class is registered at all: its package is not its folder's, and `tools/port_quests.py` looked classes up by
  package path, so `quests::table::ORIGINAL` missed it and the live world registered 66 of the original's 67 quest
  classes (no stage, no tab varp, no requirement row for The Fremennik Trials). The generator now finds a class by
  its `package` line when the path does not match; the login's quest tab keeps one more entry (varp 347).

The journal's attribute reads go through `quests::Host::attribute_bool`, `attribute_int` and `attribute_string`
(the player's GameAttributes live).

## Not ported

Everything else in the folder, for now (see the PR body).

## The corpora

- `quests` (docs/quests.md): FremennikTrials' journal before it starts (the levels met, unmet and at the edge; an
  argument of 100 before it starts), while it runs (no votes, one, some, all seven, a negative count) and after (the
  name saved or not), its finish with the reward screen's close and a second finish, and its start, config and
  `toString`.

## Rules for changes

- Run `suite::quests::`, `cargo xtask quests-oracle --check` (JDK 11) and `python tools/port_quests.py --check`.
  Preserve the quests corpus's 21,180 cases.
- Keep the journal's quirks: whether it started is the repository's stage, the block is the argument's (an argument
  of 100 on a started quest draws the completion text); the last requirement line is drawn without advancing the
  counter; "Chieftan", "offerred" and "Agility,Crafting" as the original spells them.
- Keep finish's order: the model, the five lines, the ten skills in the original's order, then the tab.
