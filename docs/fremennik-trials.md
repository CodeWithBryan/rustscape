# The Fremennik Trials (`FremennikTrials` and its trials)

The quest that makes the player an honorary Fremennik and gates Rellekka's council content, the Fremennik helms and
rings, Lunar Diplomacy and more (`Quests.THE_FREMENNIK_TRIALS` is read by about twenty classes outside the quest's
folder). It is the biggest quest of the pinned server (`content/region/fremennik/rellekka/quest/thefremenniktrials/`,
about 5,000 lines). This port is **partial**: what is ported, each with its JVM corpus, is listed below, and so is
what is not.

| Original | Module (`crates/server/src/`) | Corpus |
| --- | --- | --- |
| `FremennikTrials` (`FremennikTrials.kt`, package `core.game.content.quest.fremtrials`) | `world/content/rellekka/fremennik_trials.rs` | `quests` (docs/quests.md) |
| `ChieftanBrundt` (`ChieftanBrundtDialogue.kt`, with its file's `GenerateFremennikName` and `cleanupAttributes`) | `world/content/rellekka/chieftan_brundt.rs`, `world/live/ported/chieftan_brundt.rs` | `chieftan-brundt` (1,339 cases) |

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

- `ChieftanBrundt` (1294, the Rellekka longhall), live: `open` in the original's order (the hunting map 3701, the
  financial report 3708, `sigmundreturning`, `sigmund-steps` 5 then 4, then with `getQuestStage > 0` the vote count
  `fremtrials:votes` at 7 or more, 3 to 6, 1, and 0 read with a default of -1, then `isComplete`, then the
  repository's stage 0). With the quest started and two votes (or no count saved) nothing is said and `open` still
  answers true, as in the original. `handle`: the topics and the offer (321 starts the quest through
  `getQuest(...)?.start`), the vote counts, the sales-tax promise for Sigmund's trade chain (509 increments
  `sigmund-steps` through GameAttributes after the line; 515 takes the map and gives the report), the finish (547
  draws the name with two `kotlin.random.Random.nextInt(0, 15)` / `nextInt(0, 16)` calls after the line, so the last
  prefix "Ton" and the last suffix "vald" are never drawn, and saves `/save:fremennikname`; 560 says it, removes the 17
  trial attributes `cleanupAttributes` names, in its order, and finishes the quest), the post-quest topics and
  histories, and the seal of passage (1203: `hasRequirement(LUNAR_DIPLOMACY)` with its messages, then `hasItem` over
  the inventory, bank and equipment; 1204: `sendItemDialogue` and the seal 9083). Stage 340 is the original's
  `TODO("Not implemented yet")`, which nothing reaches; the port answers it with a binding error. The constructor's
  two fields are read once the base constructor has run (`isMale`, then `getAttribute("fremennikname", "bringle")`);
  the prototype has "sister" and a null name. Kotlin's `Random.Default` is its own generator
  (`chieftan_brundt::Host::ft_kotlin_random`; live: the thread-local generator).

The journal's attribute reads go through `quests::Host::attribute_bool`, `attribute_int` and `attribute_string`
(the player's GameAttributes live).

## Not ported

Everything else in the folder, for now (see the PR body): the twelve councillors' trials and their NPC dialogues
(Manni, Sigli, Olaf, Swensen, Peer, Thorvald, Sigmund and the trade chain's Yrsa, Skulgrimen, Thora, Askeladden,
Lalli, the fisherman, the sailor, the poison salesman, the council worker), `TFTInteractionListeners`,
`SeersHouseListeners`, `KoscheiNPC` and its session, the draugen, `LonghallStageZone`, `HunterTalismanListener` and
`SeerLockInterfaceListener`. Until they are ported no live player can gain a vote, so the finish is reached only from
a save that holds `fremtrials:votes`.

## The corpora

- `quests` (docs/quests.md): FremennikTrials' journal before it starts (the levels met, unmet and at the edge; an
  argument of 100 before it starts), while it runs (no votes, one, some, all seven, a negative count) and after (the
  name saved or not), its finish with the reward screen's close and a second finish, and its start, config and
  `toString`.

- `chieftan-brundt` (oracle/chieftan-brundt, the quest form over the quest kit's overlay): 60 designed cases (every
  `open` branch, each menu's options, the trade chain, the finish with drawn names, the seal with and without Lunar
  Diplomacy's requirements and with the seal held in each container) and 1,279 failure cases. The definition is
  registered base-only (`Quest` with the original's constructor arguments), because the class's package does not
  match its path; the quests corpus checks the class itself. The name draws are the kit's Kotlin platform stand-in
  (oracle/content-kit/stand-ins/kotlin/internal/jdk8), answered from the case's `kdraws`.

## Live checks

- `crates/server/tests/live_quests/fremennik_trials.toml`: a fresh character takes up the trials with Brundt
  (stage 10, the tab config 1) and reads the journal's councillor list.
- `crates/headless/explore/chieftan-brundt.toml`: before the quest, 0, 1, 4 and 7 votes, the trade chain, and after
  the quest.

## Rules for changes

- Run `suite::quests::`, `cargo xtask quests-oracle --check` (JDK 11) and `python tools/port_quests.py --check`.
  Preserve the quests corpus's 21,180 cases.
- Keep the journal's quirks: whether it started is the repository's stage, the block is the argument's (an argument
  of 100 on a started quest draws the completion text); the last requirement line is drawn without advancing the
  counter; "Chieftan", "offerred" and "Agility,Crafting" as the original spells them.
- Run `suite::content_dialogues::rellekka::chieftan_brundt` and `cargo xtask chieftan-brundt-oracle --check`;
  preserve its 1,339 cases. Keep Brundt's quirks: the silent `open` at two votes, the draws after the line, the names
  that cannot be drawn, "Chieftan" and the original's punctuation.
- Keep finish's order: the model, the five lines, the ten skills in the original's order, then the tab.
