# The quest framework

The pinned original's quest engine, ported as `world::quests`
(crates/server/src/world/quests) with a JVM differential oracle, and installed in
`rs09-server --world` (crates/server/src/world/live/quests.rs). No quest content is
ported here except Cook's Assistant's and Rune Mysteries' `Quest` classes (their
journals and reward screens); their dialogues are content ports
(docs/cooks-assistant.md, docs/rune-mysteries.md).

## What is ported

| Original | Native |
| --- | --- |
| `core/game/node/entity/player/link/quest/Quest.java` | `quests::Quest` (the trait a quest class implements: each overridable member is a method whose default is the base body) and `quests::quest` (the base bodies: `start`, `drawJournal`, `finish`, both `line`s, `limitScrolling`, `drawReward`, `setStage`, `getConfig`, `getStage`, `isStarted`, `isCompleted`, `toString`) |
| `QuestRepository.java` | `quests::repository`: the members over a host. The stage map and points are the player's persisted `Repository` (player/persisted/quests.rs); `syncronizeTab`, `forButtonId`, `forIndex` and the base `getConfig` are `world::player_tabs::quests`. Both are joined, not copied. `QUESTS` is `quests::Registry` |
| `content/data/Quests.kt` | `quests::table::QUESTS` (generated) |
| `core/game/requirement/Requirement.kt` | `quests::requirements` (`SkillReq`, `QuestReq`, `QPReq`, `QPCumulative`, `evaluate`) and `quests::table::REQUIREMENTS` (`QuestRequirements`, generated) |
| `content/global/handlers/iface/tabs/QuestTabUtils.kt` | `quests::tab_utils` (`showRequirementsInterface`; `getNameForButton` as `table::BUTTON_NAMES`, generated) |
| ContentAPI `getQuestPoints`, `getQuestStage`, `setQuestStage`, `isQuestInProgress`, `isQuestStarted`, `isQuestComplete`, `getQuest`, `startQuest`, `finishQuest`, both `hasRequirement`s, `requireQuest` | `quests::api` |
| `core/game/system/command/sets/QuestCommandSet.kt` (`allquest`, `quest`, `setqueststage`, `quests`) | `quests::commands` |
| ClassScanner's QUEST branch (`newInstance(null)`, then `QuestRepository.register`, inside `catch (e: Throwable)`) | `quests::scan_register` |
| The 67 quest classes the original registers (their constructor values and the members each overrides) | `quests::table::ORIGINAL` (generated) and `quests::NotPorted` |
| `content/region/misthalin/lumbridge/quest/cooksassistant/CooksAssistant.kt` | `world::content::lumbridge::cooks_assistant` |
| `content/region/misthalin/lumbridge/quest/runemysteries/RuneMysteries.java` | `world::content::lumbridge::rune_mysteries` |
| `content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt` | `world::content::varrock::dragon_slayer` (docs/dragon-slayer.md) |
| `content/region/kandarin/ardougne/quest/plaguecity/PlagueCity.kt` | `world::content::ardougne::plague_city` (docs/plague-city.md) |
| `content/region/desert/quest/deserttreasure/DesertTreasure.kt` | `world::content::desert::desert_treasure` (docs/desert-treasure.md) |
| `content/region/fremennik/lighthouse/quest/horror/HorrorFromTheDeep.kt` | `world::content::lighthouse::horror_from_the_deep` (docs/horror-from-the-deep.md) |
| `content/region/kandarin/quest/waterfall/WaterfallQuest.kt` | `world::content::kandarin::waterfall_quest` (docs/waterfall-quest.md) |
| `content/region/kandarin/ardougne/quest/monksfriend/MonksFriend.kt` | `world::content::ardougne::monks_friend` (docs/monks-friend.md) |
| `content/region/kandarin/ardougne/quest/clocktower/ClockTower.kt` | `world::content::ardougne::clock_tower` (docs/clock-tower.md) |
| `content/region/asgarnia/taverley/quest/witchshouse/WitchsHouse.java` | `world::content::taverley::witchs_house` (docs/witchs-house.md) |
| `content/region/kandarin/quest/scorpioncatcher/ScorpionCatcher.kt` | `world::content::kandarin::scorpion_catcher` (docs/scorpion-catcher.md; `quests::Host::static_levels` for `skills.staticLevels`) |
| `content/region/karamja/quest/junglepotion/JunglePotion.kt` | `world::content::karamja::jungle_potion` (docs/jungle-potion.md; overrides `updateVarps` and `reset`) |
| `content/region/kandarin/seers/quest/merlinsquest/MerlinCrystal.java` | `world::content::seers::merlin_crystal` (docs/merlins-crystal.md; its fifteen defined plugins are compile-only stand-ins in the corpus) |
| `content/region/kandarin/ardougne/quest/hazeelcult/HazeelCult.kt` | `world::content::ardougne::hazeel_cult` (docs/hazeel-cult.md; HazeelCultListeners' companion constants are original text in the corpus) |
| `content/region/kandarin/ardougne/quest/arena/FightArena.kt` | `world::content::ardougne::fight_arena` (docs/fight-arena.md; `quests::Host::combat_level` for `properties.combatLevel`) |
| `content/region/kandarin/ardougne/quest/sheepherder/SheepHerder.java` | `world::content::ardougne::sheep_herder` (docs/sheep-herder.md; `quests::Host::npc_new` and the NPC calls of its `newInstance`) |
| `content/region/kandarin/quest/tree/TreeGnomeVillage.kt` | `world::content::kandarin::tree_gnome_village` (docs/tree-gnome-village.md) |
| `content/region/morytania/quest/naturespirit/NatureSpiritQuest.kt` | `world::content::morytania::nature_spirit` (docs/nature-spirit.md) |
| `content/region/morytania/quest/creatureoffenkenstrain/CreatureOfFenkenstrain.kt` | `world::content::morytania::creature_of_fenkenstrain` (docs/creature-of-fenkenstrain.md) |
| `content/region/morytania/quest/hauntedmine/HauntedMine.kt` | `world::content::morytania::haunted_mine` (docs/haunted-mine.md) |
| `content/region/misthalin/lumbridge/quest/tearsofguthix/TearsOfGuthix.kt` | `world::content::lumbridge::tears_of_guthix` (docs/tears-of-guthix.md; `quests::Host::current_time_millis`, `total_xp` and `api_attribute_long` for the companion's clock, the total experience and the saved date) |
| `content/region/asgarnia/burthorpe/quest/heroesquest/HeroesQuest.kt` | `world::content::burthorpe::heroes_quest` (docs/heroes-quest.md) |
| `content/region/asgarnia/burthorpe/quest/trollstronghold/TrollStronghold.kt` | `world::content::burthorpe::troll_stronghold` (docs/troll-stronghold.md; `quests::Host::api_in_bank` for `inBank`) |
| `content/region/misthalin/varrock/quest/familycrest/FamilyCrest.kt` | `world::content::varrock::family_crest` (docs/family-crest.md; `quests::Host::api_set_attribute_int` for the gauntlets' attribute) |
| `content/region/misthalin/wiztower/quest/ImpCatcher.java` | `world::content::wiztower::imp_catcher` (docs/imp-catcher.md) |
| `content/region/fremennik/rellekka/quest/thefremenniktrials/FremennikTrials.kt` (package `core.game.content.quest.fremtrials`) | `world::content::rellekka::fremennik_trials` (docs/fremennik-trials.md) |

`QuestTabInterface` (the quest tab's button listener) was already
`world::global_handlers::tabs::quest_journal`. Its quest services now answer
through this framework.

## Evidence

`cargo xtask quests-oracle --check` (oracle/quests, JDK 11) compiles the unchanged
Quest, QuestRepository, Quests, Requirement.kt, QuestTabUtils, Globals.kt,
CommandSet, QuestCommandSet, CooksAssistant, RuneMysteries, WolfWhistle,
DruidicRitual, PriestInPeril, PrinceAliRescue, DragonSlayer, PlagueCity, FremennikTrials, LostTribe, GertrudesCat, DesertTreasure, TheDigSite, SheepShearer, WitchsPotion, DoricsQuest, VampireSlayer, PiratesTreasure and ImpCatcher (with the others the generator lists) over
recording adapters. The ContentAPI quest functions, `inInventory`, `amountInInventory`, `sendItemZoomOnInterface` and
ClassScanner's QUEST branch are inserted as original text. The corpus
(fixtures/quests) has 132,744 cases: 1,681 designed and 131,063 injected failures
(every recorded call of a marked operation fails once in turn), written as eight
consecutive shards (`oracle-1.jsonl` to `oracle-8.jsonl`, each under GitHub's
100 MB file limit; `fixtureSha256` hashes their concatenation). RuneMysteries'
cases draw its journal at every stage (0 to 50, 99, 100, and with an argument
other than the stage), finish it with the reward screen and its close, and
start it. WolfWhistle's (docs/wolf-whistle.md) draw its journal at every stage
band with the inventory, the "has-key" attribute and the Summoning levels each
branch reads, finish it (the charms added or not) and run `getConfig` for every
branch of varp 1178. DruidicRitual's (docs/druidic-ritual.md) draw its journal
at every stage, finish it (the reward screen, the Herblore experience, the
chatbox closed) and run its close event (the lesson script queued, then run:
Kaqemeex created at the player and his dialogue opened). PriestInPeril's
(docs/priest-in-peril.md) draw its journal at every stage band and finish it
(the reward screen, the Wolfbane dagger added or dropped, the Prayer
experience, the attributes removed). PrinceAliRescue's
(docs/prince-ali-rescue.md) draw its journal at every stage band with the rope,
paste, skirt and wig each line reads, and finish it (the 700 coins added or
dropped, `guard-drunk` removed). DragonSlayer's
(docs/dragon-slayer.md) draw its journal at every stage with each branch's
inputs (the 32 quest points, each map piece and the shield in the inventory,
the bank or neither, the ship bought and repaired, the "demon-slayer:memorize"
attribute, Elvarg's head), finish it, set stage 20 (its two event hooks
added), run its login listener and scan it (newInstance defining its
eighteen plugins, empty stand-ins). PlagueCity's (docs/plague-city.md) draw its
journal at every stage band and finish it (the gas mask's model, the Mining
experience, the scroll added or dropped, the two saved attributes removed). FremennikTrials' (docs/fremennik-trials.md)
draw its journal before it starts (the three skill levels met or not), while
it runs (each councillor's vote attribute and the vote count, "1 vote") and
after (the Fremennik name), and finish it (the helm's model, the ten skills'
experience, the tab). GertrudesCat's (docs/gertrudes-cat.md) draw its journal
at every stage band and finish it (the reward lines, the Cooking experience,
the kitten drawn and summoned as a pet or, with a familiar out, added with
`addItemOrBank`, the cake and the stew added or dropped). LostTribe's (docs/lost-tribe.md) draw its journal at
every stage, run `getConfig` at every band (with and without
`tlt-hole-cleared`) and finish it. SheepShearer's (docs/sheep-shearer.md) draw
its journal at every stage band (the delivered count and the balls held in each
combination) and finish it (the Crafting experience, the 60 coins, both saved
attributes removed). WitchsPotion's (docs/witchs-potion.md) draw its journal at
every stage band (each ingredient held or not) and finish it (the eye of newt's
model through ContentAPI, the Magic experience). DoricsQuest's (docs/dorics-quest.md)
draw its journal at every stage band (each material held or short) and finish it (the
steel pickaxe's model, the Mining experience, the 180 coins, the angry count removed). VampireSlayer's
(docs/vampire-slayer.md) draw its journal at every stage and finish it (the stake's model, the Attack experience). PiratesTreasure's (docs/pirates-treasure.md) define its plugin
(a compile-only stand-in), draw its journal by the argument stage (the rum, `pirate-read` through
`getAttributes().containsKey`, the note held or banked, the key) and finish it (the casket's model, both attributes
removed, the casket added or dropped). RestlessGhost's (docs/restless-ghost.md) define OldCronDialogue (a
compile-only stand-in), draw its journal at every stage and finish it (the skull's model, the Prayer experience,
varp 728, `restless-ghost:urhney` removed). ErnestTheChicken's define its two nested AbstractNPCs (over a
compile-only AbstractNPC), draw its journal (stage 0 read from the repository, the machine parts held or not) and
finish it (unlocked, the coins added or dropped where the player stands, the Killerwatt varbit 1766); its
`updateVarps` sets that varbit by completion. Its dialogues and the manor's handlers are ported too (docs/ernest-the-chicken.md); its two NPC classes
are not. BlackKnightsFortress's (docs/black-knights-fortress.md) define its two plugins and Sir Amik's dialogue
(compile-only stand-ins), draw its journal by the argument stage (the 12-point requirement crossed by the
repository's points) and finish it (the dossier's model); TheKnightsSword's (docs/the-knights-sword.md) draw its
journal by the argument stage (the sword held, worn or banked at 60) and finish it (the sword's model, 12,725
Smithing experience); RomeoJuliet's (docs/romeo-juliet.md, a partial port) draw its journal by the repository's
stage and finish it (at once when complete; the potion's model, the tab). That native varbit raises live_world's
`QUEST_TAB_NATIVE` to 74 (73 with HorrorFromTheDeep's varbit 34). `cargo test -p rs09-server --test all
suite::quests::` replays every case through the native library. It compares
every recorded call, result, error and the state after each operation: the
registry, each player's stage map in its HashMap order and points, and the
opened component. It also compares the generated `Quests`, `QuestRequirements`
and `getNameForButton` tables with the ones the compiled original reports (the
provenance's `tables`).

Not covered by the corpus:

- The 67 rows of `table::ORIGINAL` come from `tools/port_quests.py`. It reads the
  class scan's order (startup/scan_order.txt) and each class's constructor call
  and overrides from the pinned sources (a class whose package is not its
  folder's, as FremennikTrials', is found by its `package` line; before that
  the table missed it and the live world registered 66). The oracle checks the one ConstLib value
  they use (`Vars.VARP_QUEST_CHOMPY`) against the jar. No corpus compiles the 67
  classes; the live world's login compares its quest tab varps with the
  world-trace login (below).
- `Quest.finish`'s `new Random()` is unseeded in the original. The oracle
  redirects that one call site in the compiled class file (oracle/quests/
  Rewrite.java, the world-trace oracle's technique) to `new Random(seed)` with a
  recorded seed (1, 2, ... per case), and the replay draws with the native
  `java.util.Random` from the same seed. The source is unchanged.
- The live binding (world/live/quests.rs) has no corpus of its own. The
  live_world `quests` scenario and the login-tick comparison check it.

## In the live world

The world registers the original's 67 quest classes at boot. Each is a
`NotPorted` object over its constructor values, except the classes in
`live::quests::PORTED` (Cook's Assistant, Rune Mysteries, Wolf Whistle, Druidic Ritual, Priest in Peril, Prince Ali Rescue, Dragon Slayer, Lost City, Death Plateau, Plague City, The Fremennik Trials, Gertrude's Cat, Desert Treasure, The Dig Site, Sheep Shearer, Witch's Potion, Doric's Quest, Vampire Slayer, Pirate's Treasure, Horror from the Deep, Waterfall Quest, Monk's Friend, Clock Tower, Tree Gnome Village, Witch's House, Scorpion Catcher, Jungle Potion, Nature Spirit, Creature of Fenkenstrain, Haunted Mine, Tears of Guthix, Imp Catcher, Demon Slayer, Merlin's Crystal, Hazeel Cult, Fight Arena, Sheep Herder, Heroes' Quest, Troll Stronghold, Family Crest). So every stage read, the points,
`hasCompletedAll`, the requirement checks (`hasRequirement`, the requirement page)
and the quest tab's varps answer for every quest the original has, from the
player's persisted stages, whether or not its class is ported. A new character's
save holds a stage for each of the 67, as the original's does.

What a `NotPorted` object does with a member its class overrides
(`Host::not_ported`):

- `getConfig` and `updateVarps` are named skips: that quest's varp is not sent
  and its own varps are not set. `syncronizeTab` runs at every login, so refusing
  them would refuse every login. Sixteen classes are skipped this way: five
  override `getConfig` (GoblinDiplomacy, DwarfCannon, ElementalWorkshopQuest, AnimalMagnetism and WhatLiesBelow) and eleven override `updateVarps` (DesertTreasure, TheGolemQuest, ZogreFleshEaters, ObservatoryQuest, WaterfallQuest, SeaSlug, TheHandintheSand, JunglePotion, ErnestTheChicken, CreatureOfFenkenstrain and HauntedMine; CreatureOfFenkenstrain now ported, docs/creature-of-fenkenstrain.md; HauntedMine now ported and registered, its varbit 382 colliding with Desert Treasure's as in the original, docs/haunted-mine.md). Each
  skip is counted under its class's name (`Foo.getConfig (...)`,
  `Foo.updateVarps (...)`). WolfWhistle's `getConfig` is ported
  (`live::quests::PORTED`): its varp 1178 is sent natively at login, so the
  login-tick comparison keeps 62 quest tab entries.
- Everything else (`drawJournal`, `finish`, `start`, `reset`, `hasRequirements`,
  `setStage`, `questCloseEvent`) is refused by name and logged. Clicking such a
  quest in the quest tab refuses the click.

At login the native quest tab writes 61 entries: the points varp and one varp or
varbit for each of the 60 classes that do not override `getConfig`. The live_world
login-tick comparison keeps each `syncronizeTab` entry of the world-trace login
that is, byte for byte, the next native entry, and pins both counts
(`QUEST_TAB_NATIVE`, `QUEST_TAB_SKIPPED`). In `reinitVarps` one varp (The Golem's
437) holds the base config's value where the original's skipped override changed
it; the comparison allows exactly the varps those skipped entries write.

These go through the framework:

- the quest tab's journal (button, `forButtonId`, `drawJournal`) and the
  requirement page of a quest without a registered class;
- the reward screen (277), opened with `finish`'s close event; closing it runs
  `questCloseEvent`;
- `QuestCommandSet` (`::allquest`, `::quest`, `::setqueststage`, `::quests`);
- the quest calls of the other live hosts: cooking, smelting, smithing, stalls,
  shops, herblore, the prayer altar, Otto, the everyday items, cow milking's
  sheep, the NPC class overrides, the dialogue DSL's `getStage` and the login's
  spell book checks.

`::allquest` catches whatever a quest's `finish` throws, refusals included, as the
original catches every exception: a refused quest is skipped and the refusal is
logged.

`boot::Options::quest_probe` (test only; `rs09-server` leaves it false) adds
`::questprobe start|finish <QUESTS_CONSTANT>`. It runs ContentAPI
`startQuest`/`finishQuest` for the sender and tells them the outcome. No ported
content calls those functions yet; the probe lets the live_world `quests`
scenario reach them. It is not a command of the original and is never registered.

Known differences of the live binding:

- `syncronizeTab` reads a copy of the player's repository taken when it starts. A
  content `updateVarps` that changed another quest's stage during the same sync
  would not be seen by the quests after it. No ported class does that.
- `Repository.getPlayerByName` (`::quest -p <name>`) is looked up before the body
  runs (a read of the name map, nothing else).
- `new Random()` is a `java.util.Random` seeded from the OS, apart from the world's
  generators.

The scenario's character has not completed the tutorial, so Cook's Assistant's
300 Cooking experience is capped at 175, as `Skills.addExperience` does in the
original.

## How a quest-content port plugs in

For Cook's Assistant, The Restless Ghost, Rune Mysteries, Sheep Shearer and the
others:

1. The quest class. Implement `quests::Quest` in `world/content/<region>/` (the
   content kit's layout), overriding what the source overrides, and call
   `quests::quest::*` where the source calls `super`. `finish` takes
   `self: Arc<Self>` so the base `finish` can keep the object for its close event
   (see `cooks_assistant.rs`). Add any service the class reaches to
   `quests::Host` (the "content services" at its end), answered by
   `live::quests::QuestHost` and by the test hosts. Add the class to
   `live::quests::PORTED`; from then on its `NotPorted` row no longer answers.
   Give it JVM evidence: compile the unchanged class in the quests oracle (add it
   to `UNCHANGED` in oracle/quests/generate.py and cases to cases.py, as
   CooksAssistant is) or in its own content oracle.
2. Its dialogues. They call ContentAPI's quest functions; in the dialogue's live
   host, answer them through the framework, for example
   `inner.quest_call(&p, |h, me| quests::api::start_quest(h, me, live::quests::ordinal("COOKS_ASSISTANT")?))`.
   `ordinal` takes the `Quests` constant or its display name. Never answer a
   stage or a completion from anywhere else.
3. Nothing else is needed for the quest tab: the journal, the reward screen and
   the requirement checks follow from the registered class.

## Rules for changes

- For the quest framework (world/quests: Quest, QuestRepository's joins,
  Requirement.kt, QuestTabUtils, the ContentAPI quest functions,
  QuestCommandSet, ClassScanner's QUEST branch, the generated tables), the Cook's
  Assistant or Rune Mysteries class (world/content/lumbridge/cooks_assistant.rs,
  rune_mysteries.rs) or the live
  binding (world/live/quests.rs), run `cargo test -p rs09-server --test all
  suite::quests::`, `cargo xtask quests-oracle --check` with Python/JDK 11 and
  `python tools/port_quests.py --check`. Also run the player_tabs, player_save,
  player_state, canonical_player, global_handlers and dialogue_dsl suites and the
  live_world `quests` scenario. A change to the live binding also needs the full
  live_world once: its login-tick comparison pins the quest tab's entries.
  Preserve the 122,909 cases (1,475 designed, 121,434 injected failures). Keep every
  shard under 100 MB: raise `SHARDS` in oracle/quests/generate.py and the
  `CORPUS` array in tests/quests.rs together.
- Keep the original's order and quirks:
  - `isQuestComplete`'s `== 100` against `isComplete`'s `>= 100`;
  - `hasStarted`'s null check on the argument (an unregistered quest fails);
  - `getStage(Quests)` is 0 for an unregistered quest, but `getStage(Quest)`
    fails on a missing index;
  - the monotonic `setStage`, with its warning naming the repository's player;
  - `finish`'s order: fifteen cleared lines, stage, points, tab, component,
    points text, completion text, message, then the jingle;
  - `line`'s second BLUE for split lines, and Java `split` dropping trailing
    empty strings;
  - `getConfig`'s exception message, and `syncronizeTab`'s varbit for three
    values;
  - `QPCumulative(5)` for an unregistered quest, with each nested requirement
    evaluated before `&&`;
  - the requirement page's HashMap and HashSet order and its 300 lines;
  - `allquest` catching everything (a service failure included) and logging only
    a message, and ClassScanner's catch of everything;
  - `QuestCommandSet`'s rejects sending their messages before the exception.
- Every outside call is a required `quests::Host` service with no default. A
  quest class's overridden member without a port goes to `Host::not_ported`. The
  live world answers it with a named skip only for `getConfig`/`updateVarps` and
  a refusal otherwise, never with a fabricated answer.
- A quest-content port implements `quests::Quest`, joins `live::quests::PORTED`
  and gets JVM evidence (above). Its dialogues answer quest calls through
  `inner.quest_call`, never from the save directly.
- A quest's `queueScript` (DruidicRitual's close event) goes through
  `quests::Host::queue_script` with a `quests::Queued` name. The live quest
  host holds no walk host, so it keeps the request in `Inner::quest_scripts`
  and `Live::queue_quest_scripts` queues it at the start of the next tick as
  of the tick it was asked for (`ScriptCall::QueueFrom`,
  `Runtime::queue_script_from`: next execution `max(at + 1, at + delay)`, the
  one `addToQueue` gave it then; a plain `Queue` would clamp it to the hand-over
  tick + 1, a tick late); the script itself runs as a
  `scripts::Queued::Quest`. Add a `Queued` variant per lambda; never run the
  body inside the quest call.
- `quests::table` is generated: change tools/port_quests.py, never the file.
- The quest probe (`boot::Options::quest_probe`, `::questprobe`) is test-only and
  must stay off in `rs09-server`.
