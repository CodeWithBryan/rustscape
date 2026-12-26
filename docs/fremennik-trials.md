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
| `SailorDialogue` (`FremennikSailorDialogue.kt`) | `world/content/rellekka/sailor_dialogue.rs` | `sailor-dialogue` (380 cases) |
| `FishermanDialogue` (`FishermanDialogue.kt`) | `world/content/rellekka/fisherman_dialogue.rs` | `fisherman-dialogue` (377 cases) |
| `YrsaDialogue` (`YrsaDialogue.kt`) | `world/content/rellekka/yrsa_dialogue.rs` | `yrsa-dialogue` (423 cases) |
| `SkulgrimenDialogue` (`SkulgrimenDialogue.kt`) | `world/content/rellekka/skulgrimen_dialogue.rs` | `skulgrimen-dialogue` (393 cases) |
| `SigmundDialogue` (`SigmundDialogue.kt`) | `world/content/rellekka/sigmund_dialogue.rs` | `sigmund-dialogue` (383 cases) |
| `AskeladdenDialogue` (`AskeladdenDialogue.kt`) | `world/content/rellekka/askeladden_dialogue.rs` | `askeladden-dialogue` (459 cases) |
| `ManniDialogue` (`ManniDialogue.kt`) | `world/content/rellekka/manni_dialogue.rs`, `world/live/ported/manni_dialogue.rs` | `manni-dialogue` (534 cases) |
| `SigliTheHuntsman` (`SigliTheHuntsman.kt`) | `world/content/rellekka/sigli_the_huntsman.rs` | `sigli-the-huntsman` (558 cases) |
| `OlafTheBard` (`OlafTheBard.kt`) | `world/content/rellekka/olaf_the_bard.rs` | `olaf-the-bard` (506 cases) |
| `SwensenTheNavigator` (`SwensenTheNavigator.kt`) | `world/content/rellekka/swensen_the_navigator.rs` | `swensen-the-navigator` (366 cases) |
| `ThorvaldDialogue` (`ThorvaldDialogue.kt`) | `world/content/rellekka/thorvald_dialogue.rs` | `thorvald-dialogue` (522 cases) |
| `ThoraDialogue` (`ThoraDialogue.kt`) | `world/content/rellekka/thora_dialogue.rs` | `thora-dialogue` (282 cases) |
| `LalliDialogue` (`LalliDialogue.kt`) | `world/content/rellekka/lalli_dialogue.rs` | `lalli-dialogue` (383 cases) |
| `PoisonSalesman` (`PoisonSalesman.kt`; Seers' Village, 820) | `world/content/rellekka/poison_salesman.rs` | `poison-salesman` (244 cases) |
| `TalkToChiefDialogue` (`content/region/fremennik/rellekka/dialogue/TalkToChiefDialogue.kt`, outside the quest's folder) | `world/content/rellekka/talk_to_chief_dialogue.rs` | `talk-to-chief-dialogue` (186 cases) |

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
  Requirements that name it now read its stage, as the original's do: `hasRequirement(LUNAR_DIPLOMACY)`
  (`QuestReq(FREM_TRIALS)`) needs it complete, where it was met by its nested skills before. So the login sets a
  lunar-book save without it back to Modern, and the Astral altar and runes refuse such a player, as in the original
  (live_world's lunar saves complete it).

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

- Sigmund's trade chain, four of its links, live: each reads its exchange item, the item it hands over,
  `sigmundreturning`, then `sigmund-steps` at its own step (the step's line moves `sigmund-steps` on with
  `incrementAttribute`), and otherwise its own greeting:
  - `SailorDialogue` (1385): the flower (3698) for Olaf's love ballad (3699); steps 2, then `sigmund-started`
    (`getAttribute(...)!!`: a stored non-Boolean fails the cast). He says nothing otherwise, and with
    `sigmundreturning` his line is shown again on every Continue (the original never moves that stage on).
  - `FishermanDialogue` (1302): the unusual fish (3703) for Swensen's map (3704); steps 8 and 7; then
    `isQuestComplete` (asked twice when the quest is not complete) for the greeting by gender and name.
  - `YrsaDialogue` (1301): the sturdy boots (3700) for Brundt's fiscal statement (3708), given only when the
    statement is taken and the boots added; steps 4 and 3; after the quest her shop (`npc.openShop`).
  - `SkulgrimenDialogue` (1303): the custom bowstring (3702) for the fish, the same way; steps 7 and 6; after the
    quest a greeting by name and his shop.

- `SigmundDialogue` (1282), live: Sigmund the Merchant's trial and vote. `open` in the original's order: complete
  (the shop menu by gender and name), the quest's stage at most 0 (sent to Brundt), the flower held (the vote:
  the flower taken, `sigmund-steps`, `sigmund-started` and `sigmundreturning` removed, `fremtrials:votes` raised by
  one and `fremtrials:sigmund-vote` saved), `sigmundreturning` with none of the chain's thirteen items
  (`containsAtLeastOneItem`, `getAmount` of each until one is held: the promissory note given again with
  `addItemOrDrop`), `sigmund-started`, the trial offered while the vote is not given (accepting saves
  `sigmund-started` and `sigmund-steps` 1), and the vote given. With `sigmundreturning` and some of the items held,
  the later branches run as usual. The two `!!` reads fail on a stored non-Boolean.
  So with Olaf's ballad, Swensen's map, Sigli's map, Thora's cocktail and Askeladden's note not ported, the chain
  cannot yet be walked live from start to end.

- `AskeladdenDialogue` (2439), live. `open` in the original's order: the promissory note held (his cunning plan),
  `sigmund-steps` 13 (the written promise for 5,000 coins: bought only with the coins and a free slot,
  `inventory.isFull` being `freeSlots() < 1`; it removes the coins, adds the note and moves `sigmund-steps` on;
  otherwise, or on "No", the stage is set to 25 with nothing said, so the next click on the options says the
  refusal), `sigmundreturning`, the quest complete (his new name, the player's by `fremennikname`, a new pet rock),
  the repository's stage above 0 (the pet rock 3695 and `fremtrials:askeladden-talkedto`), `lalli-talkedto` (only
  reached before the quest: the stage check comes first; `!!` fails on a stored non-Boolean), and his greeting.

- `TalkToChiefDialogue` (Borrokar, Freidir, Inga, Jennella, Lanzig, Pontak and Sassilik), live, a gate outside the
  quest's folder: `isQuestComplete(THE_FREMENNIK_TRIALS)` false sends the player to Brundt, true a greeting.

- The councillors' dialogues, live, each in the original's `open` order (the trade-chain items first, then
  `sigmundreturning`, then `sigmund-steps` at the councillor's own steps, then the trial):
  - `ManniDialogue` (1286): the repository's stage first (at 0 or below, the custom's lines); then the
    cocktail 3707 for the champion's token 3706 (ContentAPI removeItem and addItem), the token, steps 12 and 11,
    `fremtrials:manni-accepted` (with a keg 3712 or 3711, `containsItem` in that order: the contest offered;
    accepting it ends the dialogue and submits `DrinkingPulse(player, curNPC, keg-mixed)`, `curNPC` being the
    first `open` argument as an NPC, else null); the vote given; complete (a beer 1917 after his line); the trial.
    The pulse itself (the contest's locks, faces, drinks and lines, and with the mixed keg the vote) is not
    ported: the oracle records its submission ("submitPulse", delay 1) and never runs it, and the live world
    refuses it by name (`manni_dialogue::Host`), so Manni's vote is not given live.
  - `SigliTheHuntsman` (1281): the bowstring 3702 for the tracking map 3701 (steps 6 and 5); the vote given
    (read only when the quest's stage is above 0); `fremtrials:draugen-killed` (the charged talisman 3697 taken
    with `inventory.remove`, then `draugen-killed` removed and the vote and count saved; without the talisman
    only "Thanks!"); complete; the trial, which gives the talisman 3696 (`inventory.add`, after the line) and saves
    `fremtrials:sigli-accepted`.
  - `OlafTheBard` (1269): the sturdy boots 3700 for the love ballad 3699 (steps 3 and 2; ContentAPI removeItem
    and addItem); `lyreConcertPlayed` (his vote, through ContentAPI `setAttribute`/`getAttribute`);
    `fremtrials:olaf-accepted`; complete (the lyre's teleport tip); the trial's instructions (the vote is only
    given once the concert is played).
  - `SwensenTheNavigator` (1283): the weather forecast 3705 for the sea fishing map 3704 (steps 9 and 8; the
    stage moves on only when both the removal and the addition succeed); `fremtrials:maze-complete` (his vote:
    `maze-complete` and `swensen-accepted` removed first); the vote given; complete (the greeting by gender and
    the constructor's `fName`); the trial (`fremtrials:swensen-accepted`).
  - `ThorvaldDialogue` (1289): the champion's token 3706 for the warrior's contract 3710 (steps 11 and 10); a
    second `open` argument (KoscheiNPC's FightEndPulse opens him so: the words after the fight); complete; the
    vote given; not started; the trial (`fremtrials:warrior-accepted`) and, once accepted, the three questions.
    The original's "Can't I do something else?" goes on at stage 130, the middle of the opponent's story, so its
    own lines (140 to 143) are never said, and the unreachable second `isComplete` branch reads the repository
    again; both are kept.
  - `ThoraDialogue` (1300): the promissory note 3709 for the legendary cocktail 3707 (`inventory.remove` and
    `add`, then `/save:sigmundreturning`: the way back of the chain starts here); steps 13 and 12; after the
    quest her shop. Her constructor's `NPC(0, Location(0, 0, 0))` is never initialised or read; natively nothing
    is made. Stage 20 moves to 21, which has no line, as in the original.
  - `LalliDialogue` (1270): `open` first prints `lalliEatStew` (`println(Boolean)`: a stored non-Boolean fails the
    cast); then complete, the four stew attributes all or any, `lalliEatStew` (the fleece 3693 when
    `inventory.isFull` is false), `hasWool`, `fremtrials:askeladden-talkedto` (the cunning plan; its
    `removeAttribute("fremtrials:fremtrials:lalli-talkedto")` keeps the original's doubled prefix), and the
    repository's stage above 0 (`fremtrials:lalli-talkedto` saved by "Other human?"). Before the quest he says
    nothing and `open` answers true. After it, the fleece for 1,000 coins.
  - `PoisonSalesman` (820, Seers' Village): his two topics; every `handle` first reads Murder Mystery's and The
    Fremennik Trials' repository stages, in that order. Murder Mystery at 0, 1 and 100 (the topics, with the
    pungent pot's `IfTopic` and the poison clue `/save:quest:murdermystery-poisonclue` = 1); The Fremennik Trials
    at 0, above 30 and 1 to 30 (the sales pitch and the low-alcohol keg 3712 for 250 coins: `containsItem`, then
    `remove` and `add`). Murder Mystery is not ported; its stage is the repository's (0 when it is not registered).

The journal's attribute reads go through `quests::Host::attribute_bool`, `attribute_int` and `attribute_string`
(the player's GameAttributes live).

## Not ported

Everything else in the folder, for now: Manni's `DrinkingPulse` (refused by name live), the dialogues of Peer the
Seer (`PeerTheSeerDialogue`) and the council worker (`CouncilWorkerFTDialogue`, a DialogueFile), and the trials'
listeners and NPCs: `TFTInteractionListeners` (the kegs, the cherry bomb and the pipe, the lyre, the Fossegrimen
offering, the stew, the golden fleece, the longhall's back door, Swensen's ladder and the maze's portals,
Thorvald's ladders, the shop NPCs' Trade option), `SeersHouseListeners`, `SeerLockInterfaceListener`, `KoscheiNPC`
and `KoscheiSession`, `Draugen`, `LonghallStageZone` and `HunterTalismanListener`. The dialogues ported here say
every line live and set every attribute they set in the original, but the trials' own actions (the drinking
contest, the maze, the draugen hunt, the concert, the seer's puzzle and the fight) are in those listeners, so a live
player still gains only Sigmund's vote by playing; Sigli's, Swensen's and Olaf's votes are given live from a save
that holds their trial's attribute (`fremtrials:draugen-killed`, `fremtrials:maze-complete`, `lyreConcertPlayed`).
Outside the folder the Rellekka gates (LonghallBouncer, the shop NPCs, CouncilWorker and the rest listed in the PR
body) are not ported either.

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

- `manni-dialogue`, `sigli-the-huntsman`, `olaf-the-bard`, `swensen-the-navigator`, `thorvald-dialogue`,
  `thora-dialogue`, `lalli-dialogue` and `poison-salesman` (the same quest form): every `open` branch in its order, each trial's
  choices, each trade-chain exchange with and without the item and room, the votes with mistyped counts, the
  greetings after the quest with and without a name, mistyped attributes (`getAttribute(key, 0) == n` casts its
  read, a name read straight into a string template does not), and failure sweeps. Thorvald's words after the fight
  are opened with two arguments (`openArgs`). The poison salesman's build adds a compile-only content-kit stand-in
  for MurderMystery's companion constant `attributePoisonClue`, a Java class whose value is not a compile-time
  constant, so only builds that read it list it; Murder Mystery is registered by its constructor values.
- `sailor-dialogue`, `fisherman-dialogue`, `yrsa-dialogue`, `skulgrimen-dialogue`, `sigmund-dialogue`, `askeladden-dialogue`, `talk-to-chief-dialogue` (the same quest form): every
  `open` branch in its order, each line of the chain, the exchange with and without room, a null NPC argument for
  Yrsa and Skulgrimen, the shops, and failure sweeps.

## Live checks

- `crates/server/tests/live_quests/fremennik_trials.toml`: a fresh character takes up the trials with Brundt
  (stage 10, the tab config 1) and reads the journal's councillor list.
- `crates/headless/explore/chieftan-brundt.toml`: before the quest, 0, 1, 4 and 7 votes, the trade chain, and after
  the quest; `sailor-dialogue.toml`, `fisherman-dialogue.toml`, `yrsa-dialogue.toml` and
  `skulgrimen-dialogue.toml`: each link's steps and exchange, and the greetings; `sigmund-dialogue.toml`: the trial,
  the flower for the vote, the goods lost, the vote given and the shop; `askeladden-dialogue.toml`: the pet rock, the
  promise with and without the coins, the note, his new name; `talk-to-chief-dialogue.toml`: before and after the
  quest.
- `crates/server/tests/live_quests/fremennik_trials_councillors.toml`: from a stage-10 save, Sigli's trial heard and
  accepted (the talisman added), then Swensen's (the maze accepted).
- `crates/headless/explore/manni-dialogue.toml`, `sigli-the-huntsman.toml`, `olaf-the-bard.toml`, `swensen-the-navigator.toml`,
  `thorvald-dialogue.toml`, `thora-dialogue.toml`, `lalli-dialogue.toml` and `poison-salesman.toml`: each
  councillor's trial and its choices, the vote from its trial's attribute, the trade-chain step and exchange, and
  the greeting after the quest; Lalli's talk, plan, stew and fleece; the salesman's keg and Murder Mystery topics.
- The explorer over the eight targets (`RS09_EXPLORE=chieftan-brundt,sailor-dialogue,fisherman-dialogue,yrsa-dialogue,skulgrimen-dialogue,sigmund-dialogue,askeladden-dialogue,talk-to-chief-dialogue`):
  39 targets, 76 paths. Every path ends cleanly except Askeladden's promise, where "No", and "Yes" without the coins,
  end as a `hang` with the chatbox open. That is the original's own pause: stage 21 sets stage 25 and sends
  nothing, so the refusal comes on the next click (above), and the explorer does not click again. Brundt's seven
  votes end on the reward screen (277), which opens in the tick that sends "From this day onward".

## Rules for changes

- Run `suite::quests::`, `cargo xtask quests-oracle --check` (JDK 11) and `python tools/port_quests.py --check`.
  Preserve the quests corpus's 29,819 cases.
- Keep the journal's quirks: whether it started is the repository's stage, the block is the argument's (an argument
  of 100 on a started quest draws the completion text); the last requirement line is drawn without advancing the
  counter; "Chieftan", "offerred" and "Agility,Crafting" as the original spells them.
- Run `suite::content_dialogues::rellekka::` (every port here) and `cargo xtask chieftan-brundt-oracle --check`;
  preserve its 1,339 cases. Run the councillors' oracles with `--check` (`manni-dialogue`, `sigli-the-huntsman`, `olaf-the-bard`,
  `swensen-the-navigator`, `thorvald-dialogue`, `thora-dialogue`, `lalli-dialogue`, `poison-salesman`) and
  preserve their 534, 558, 506, 366, 522, 282, 383 and 244 cases. Their shared senders and attribute reads are
  `world/content/rellekka/trials.rs`: keep `attr_is` casting (`getAttribute(key, 0) == n`) and `attr_show` not
  casting (a read straight into a string template). Keep Brundt's quirks: the silent `open` at two votes, the draws after the line, the names
  that cannot be drawn, "Chieftan" and the original's punctuation.
- Keep finish's order: the model, the five lines, the ten skills in the original's order, then the tab.
