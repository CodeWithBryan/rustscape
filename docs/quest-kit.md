# The quest-content kit

Porting a quest as one unit: its `Quest` class, the dialogue that drives its
stage, one JVM corpus for both, and a data-file scenario that walks its stages
in the live world. It builds on the quest framework (docs/quests.md) and the
content kit (docs/content-porting.md). The proof port is Cook's Assistant
(docs/cooks-assistant.md); Rune Mysteries (docs/rune-mysteries.md) is the first
quest whose dialogues are several classes, with a corpus each.

## 1. The scaffold: `cargo xtask content-scaffold quest <QuestClass>`

`tools/content_scaffold.py quest` takes a registered quest class (its simple
name, class name or source path) and:

- parses its `Quest(Quests.X, index, button, points, configs...)` call with
  tools/port_quests.py's `registered()` (the class scan's QUEST classes); a
  class the scan does not register stops it;
- lists every pinned source that names `Quests.X`, with the lines, the classes
  it declares and whether the class scan registers them, and the other quests
  the driving dialogue reads (the registry answers those as `NotPorted`
  objects; the corpus registers them by their constructor values);
- joins the scanned DialoguePlugin that changes the quest's state
  (`getQuest(Quests.X)` then `start`, `finish` or `setStage`; `setQuestStage`,
  `startQuest`, `finishQuest`; `questRepository.setStage(Quests.X, ...)`). A
  dialogue that only reads it (`getQuest(...).getStage`, `getQuestStage`,
  `isQuestComplete`) is listed as its own port. A DialogueFile that drives the quest,
  more than one driving dialogue, or none, stops it with the reason;
- writes the dialogue's native module as the dialogue kind does (its `PORT` on
  the quest's topic; a `Host` of its own, its recording block and live stub when
  it calls something no shared service answers), one oracle `oracle/<topic>/`
  over the quest overlay with the framework's sources, the quest class and the
  dialogue, its CI fragment `oracle/ci.d/<topic>.toml` and a scenario stub
  `crates/server/tests/live_quests/<module>.toml`;
- says when the quest class has no native port (a `quests::Quest`, joined to
  `live::quests::PORTED` by hand). Listeners that name the quest are listed and
  wait for the listener form.

Nothing is overwritten without `--force`.

## 2. The quest overlay

A quest port's oracle is the dialogue kit's (oracle/content-kit/dialogue.py)
with `overlay=oracle/quest-kit/stand-ins`, hashed into that port's provenance
only. The real `Quests.kt`, `Quest.java`, `QuestRepository.java` and
`Requirement.kt` are listed among the port's sources, so they replace the
dialogue-dsl stand-ins of the same paths and run unchanged. The overlay holds:

- a `Player` whose `getQuestRepository()` is the original repository, made at
  its first use: the case's `questClasses` registered through ClassScanner's
  QUEST branch (`newInstance(null)`, then `QuestRepository.register`, its catch
  recorded as `printStackTrace`), the case's `questDefinitions` as base-only
  quests, `new QuestRepository(player)`, then the case's `questStages`.
  `setAttribute` stores a "/save:" key without its prefix, as GameAttributes
  does; `removeAttribute` is recorded. Its banks, equipment and recorded
  entity calls (`sendChat`, `animate`, `graphics`, `visualize`,
  `getAnimator`) are the content kit's Player's;
- `Skills.addExperience`, `InterfaceManager.open(Component)` (as
  `openComponent`), `Component.setCloseEvent` returning the component, and a
  ContentAPI with recorded `setVarp`, `setVarbit`, `playJingle` (as `jingle`,
  without the id: `Quest.finish` draws it from an unseeded `new Random()`) and
  `getStatLevel`, and the quest functions (`getQuestStage`, `startQuest`,
  `finishQuest`, `hasRequirement`, ...) as original text. `setVarp`,
  `setVarbit` and `getStatLevel` are the content kit's (its
  `core/api/ContentAPIShared.kt`, recorded and answered alike); they are here
  because the Java originals reach them through `ContentAPIKt`, and the
  overlay's empty `ContentAPIShared.kt` replaces the kit's, so each has one
  definition;
- for Rune Mysteries: a `Player.lock(ticks)` (recorded `lock`), `Skillcape`
  with `isMaster` (recorded `skillcapeMaster`, answered from the case's flag
  `master`), `GroundItemManager.create(item, location, player)` and
  `create(groundItem)` (recorded `groundCreate`: id, amount, location,
  dropper) over a `GroundItem` with that constructor, a `GameWorld.Pulser`
  whose `submit` records `submitPulse` (the pulse's delay; never run),
  `Properties.setTeleportLocation`, and the members WizardTowerPlugin's
  compilation needs that no case reaches (`Node.getLocation`, `Location`'s
  constructors and accessors, `Container.containItems`/`remove(Item...)`,
  `ContentAPI.handleDoor`, `OptionHandler.getDestination`), which throw.
  Classes no other stand-in declares (EssenceTeleport, recorded
  `essenceTeleport`; ClassScanner, recorded `definePlugin`; AbstractNPC, Pulse,
  Scenery, SceneryDefinition, the climb and door handlers, CombatSpell,
  CombatStyle, SpellBookManager, DragonSlayer's `SHIELD`) are in the content
  kit (oracle/content-kit/stand-ins), where a port that does not load them is
  not affected;
- for Wolf Whistle (Pikkupstix): `Container.add(Item, Player)` (recorded
  `add`, then `groundCreatePlayer` when it fails) and `add(Item...)`,
  `InterfaceManager.openInfoBars` (recorded `openInfoBars`), the one-argument
  `Player.getAttribute(key)`, a `ServerConstants.kt` whose `SERVER_NAME` is a
  `@JvmField`, and ContentAPI's `inInventory` and `getVarp` moved into the
  overlay's `ContentAPI.kt` (the Java originals reach them through
  `ContentAPIKt`) with an overlay copy of the kit's `ContentAPIContent.kt`
  without them, so each still has one definition. These changed the
  provenance (only) of the four earlier quest corpora.
- for Druidic Ritual (Kaqemeex, Sanfew): `Container.containItems` and
  `remove(Item...)` as the original bodies (the latter over
  `remove(item, fire)`, recorded `removeFire`, and `update`, recorded
  `update`: the names Matthias's port records), an overlay `NPC.java` (the
  kit's, plus `NPC.create(id, location)`, which throws: only the close event's
  script reaches it, and the script is recorded, never run), and ContentAPI's
  `queueScript` (recorded `queueScript`: entity, delay, the lambda's class,
  persist; never run) and `stopExecuting` (throws). The content kit gained
  `core/game/interaction/Script.kt` (QueueStrength's original text) and
  `rewardXP` is the kit's (`ContentAPI.rewardXP`). These changed the
  provenance (only) of the five earlier quest corpora.

- for Priest in Peril (the door, Drezel and the monument): the overlay
  `NPC.create(id, location)` and `setName` (recorded `npcCreate`,
  `npcSetName`), `Node.getId`, `Player.getGameAttributes`, ContentAPI's
  `handleDoor`, the combat pulse's `attack` and `stop` (recorded
  `combatAttack`, `combatStop`), `Player.getImpactHandler`, an overlay
  `NPCDefinition.java` (the kit's plus `setName`, recorded `npcDefSetName`)
  and an overlay `SavedData.java` (plus `getQuestData`). The content kit
  gained the stand-ins `ImpactHandler` (`handleImpact`), `QuestData`
  (`talkedDrezel`, `setTalkedDrezel`) and a compile-only Nature Spirit
  `NSDrezelDialogue` (its construction throws), and the `sceneryOption` op:
  the handler a scenery definition holds under `option:<name>`, run on a
  scenery at a location (natively `content::scenery_option_handler` over
  `SceneryRef`). These changed the provenance (only) of the earlier quest
  corpora.

- for Lost City (Shamus, his tree and the cave monk): static-NPC members on
  the overlay `NPC` (`NPC(id, Location)`, unrecorded, and `init`,
  `setWalks`, `isWalks`, `setInvisible`, `isInvisible`, `getProperties`,
  `getDialoguePlayer`, recorded with the NPC's id; the flags per case from
  the case's statics), an overlay `Properties` (`getSpawnLocation`, a
  compile-only `getTeleportLocation`) and `Skills.getPrayerPoints` and
  `decrementPrayerPoints`. The content kit gained the stand-ins
  `SkillingTool.getHatchet` (the case's `hatchet`) and a recording
  `ShamusTreeListener` (`disappearShamus`) for ShamusDialogue. These changed
  the provenance (only) of the earlier quest corpora.

- for The Fremennik Trials' Peer the Seer: an overlay `core/tools/RandomFunction.java` (the content kit's text
  with `getRandom(maxValue)` inserted as ORIGINAL_METHOD; its `Math.random()` is a nested `Math` that records
  "Math.random" and answers from the case's `mathDraws`, 0.0 once they are used up), Container's `isEmpty` and
  `itemCount` (recorded with the kind, answered from the slots the items take) and BankContainer's
  `openDepositBox` (recorded), and ContentAPI's `dumpContainer` (recorded with the player and the kind; the
  case's `bank` flag `dumpFails` banks nothing, otherwise the container's slots are counted and emptied). These
  changed the provenance (only) of the earlier quest corpora.

No new kit op was needed for the earlier ports: registration happens in the overlay Player.
Natively, the recording host (oracle/content-kit/hosts.rs, module
`quest_kit`) runs the native quest framework over the recording host with the
same recorded names: the registry built from the case, the repository kept in
the case's kit state between calls. The dialogue-dsl `Model` gained three
unrecorded helpers for it (`add_component`, `put_attr`, `remove_attr`).
Live, every quest call of a ported dialogue goes through `inner.quest_call`
over the world's registry.

## 3. The scenario format: `crates/server/tests/live_quests/<quest>.toml`

A data-file scenario run by live_world (`RS09_LIVE_SCENARIOS=<name>`; the full
run runs every file after the `quests` scenario). The format is in
tests/live_quests/README.md: the quest, the NPC, where the character logs in,
its inventory and saved stages, then steps: `journal` (the quest-tab entry's
texts), dialogue steps as in tests/live_dialogues (plus `press = "end"`),
`press = "next"` with `reward` (the reward screen's texts), `stage` (the tab
config at that stage), `points`, `set` (`::setqueststage`), `close` and `goto`
(`::tele`, optionally switching the NPC the dialogue steps talk to), `use`
(an item on a scenery) and `click` (an item's first option), each waiting for
a game message; `close` may wait for the dialogue it opens. Every
scenario ends with a save and reload check (the last stage and points kept).

## 4. The proof: Cook's Assistant

`LumbridgeCookDialogue` is ported (docs/cooks-assistant.md), checked with
`CooksAssistant` against one 1,083-case corpus, and walked end to end live.
Gillie Groats and Millie Miller read no quest state; they are plain dialogue
ports.

## 5. Rune Mysteries

Three dialogues (Duke Horacio, Sedridor, Aubury), each its own port with its
own corpus (`rune-mysteries`, `sedridor-dialogue`, `aubury-dialogue-plugin`;
1,698, 894 and 752 cases) over the overlay, and `RuneMysteries` in the quests
corpus. None of the three classes is scanned: each module names the scanned
class that defines it (`DEFINED_BY`, docs/content-porting.md). The scenario
`live_quests/rune_mysteries.toml` plays the quest end to end with `goto`
between the NPCs (docs/rune-mysteries.md).

## 6. Wolf Whistle

`PikkupstixDialogue` (`pikkupstix-dialogue`, 2,058 cases) over the overlay
with `WolfWhistle` in the quests corpus, and the training room's scenery in
the summoning corpus (docs/wolf-whistle.md). `live_quests/wolf_whistle.toml`
plays every stage Pikkupstix drives; the two cutscene stages (10 to 20, 50 to
60) are `set`, because the activity framework is not installed.
`live_quests/wolf_whistle_shop.toml` opens his shop after the quest. WolfWhistle
overrides `getConfig`, so both use the runner's `configs` rows.

## 7. Druidic Ritual

`KaqemeexDialogue` and `SanfewDialogue` (`kaqemeex-dialogue`, 595 cases;
`sanfew-dialogue`, 571) over the overlay, `DruidicRitual` in the quests
corpus, and the Cauldron of Thunder (`CauldronOfThunderListener`, a listener
port, `cauldron-of-thunder-listener`, 32 cases): docs/druidic-ritual.md.
`live_quests/druidic_ritual.toml` plays the quest from the first word to the
Herblore lesson and cleans a herb after it. The quest's close event queues a
script; the quest host's `queue_script` (docs/quests.md) carries it.

## 8. Priest in Peril

`DoorPerilDialogue` with `PriestInPerilOptionPlugin` (`door-peril-dialogue`,
948 cases), `DrezelDialogue` (`drezel-dialogue`, 479) and
`DrezelMonumentDialogue` (`drezel-monument-dialogue`, 820) over the overlay,
`PriestInPerilUseListener` (`priest-in-peril-use-listener`, 167),
`PriestInPeril` in the quests corpus, `KingRoaldPIPDialogue` in the
all-fired-up corpus and the two NPC classes in npc-classes:
docs/priest-in-peril.md. `PriestInPerilOptionPlugin` is the first ported
scenery option handler plugin: live, its handler sits in the scenery
definitions and the scenery InteractPlugin reaches it through
`SceneryPlugin::Content`. `live_quests/priest_in_peril.toml` plays from King
Roald to the essence count (the dog fight is `set`).

## 9. Prince Ali Rescue

`HassanDialogue`, `LeelaDialogue` and `JoeGuardDialogue` (`hassan-dialogue`,
369 cases; `leela-dialogue`, 725; `joe-guard-dialogue`, 291) over the overlay,
and `PrinceAliRescue` in the quests corpus. The content outside the quest
class (the toll gates, the border guard, Lady Keli, Prince Ali, Aggie, the
wig dye and the rope) is a native library with its own corpus
(`prince-ali-rescue`, 1,663 cases), and OsmanDialogue is world::sorceress_garden's:
docs/prince-ali-rescue.md. The kit's replay host (oracle/content-kit/hosts.rs)
stores a `/save:` attribute key without its prefix when the case declares
quest stages, as the overlay Player (GameAttributes) does: Joe's saved
`guard-drunk`. `live_quests/prince_ali_rescue.toml` starts the quest with
Hassan, hears Osman and pays the toll; `live_quests/prince_ali_rescue_jail.toml`
starts from a stage-40 save and plays Joe's beers, the rope on Lady Keli (the
runner's `useon` step: an item used on the current NPC), the prison door, the
prince's escape, the reward and the free toll.

## 10. Dragon Slayer

`GuildmasterDialogue` (`guildmaster-dialogue`, 646 cases) over the overlay, with
`DragonSlayer` in the quests corpus (docs/dragon-slayer.md). The overlay gained
ClassScanner's `definePlugins` (the original body), SavedData's QuestData,
PacketDispatch's `sendSceneryAnimation`, `core.api.Event`, Node's `getId` and
`getName`, the case's quest points (`questPoints`), and initialises the case's quest classes when the
Player is made, leaving the components their static fields make out of the
case (the JVM makes them once a run, in whichever case first touches the
class). Oziach (`oziach-dialogue`, 1,160 cases), Wormbrain
(`wormbrain-dialogue`, 269) and the Dwarven Mine chest (`dschest-dialogue`,
138) use the same build. The recording host records `definePlugin`
at a case's first use only, keeps a quest whose registration failed
unregistered for the case, and answers `dsAttribute` from `dsAttributes`.

## 11. Lost City

`WarriorDialogue` (`warrior-dialogue`, 513 cases), `ShamusDialogue`
(`shamus-dialogue`, 244), `ShamusTreeListener` (`shamus-tree-listener`, 104)
and `CaveMonk` (`cave-monk`, 529) over the overlay, `LostCityListeners` and
`TreeSpiritNPC` in their own `lost-city` oracle (53), and `LostCity` in the
quests corpus: docs/lost-city.md. `live_quests/lost_city.toml` plays from the
warrior to Zanaris and kills the Tree Spirit in live combat; it added the
runner's `equipment` and `skills` keys and its `attack` step (an NPC attacked
until it dies).

## 12. Death Plateau

`DeathPlateau` in the quests corpus, the dialogues of Denulth, Eohric,
Harold, Saba, Tenzing, Dunstan and the Burthorpe villagers, and
DeathPlateauInteractionListener with its door and IOU files,
SecretWayLocation and DiceGameInterfaceListener (one listener-kit corpus),
each over the overlay with its own corpus: docs/death-plateau.md. The overlay
gained the original ContentAPI dialogue helpers (`sendItemDialogue`,
`sendDoubleItemDialogue`, `sendDialogue`, `sendPlayerDialogue`,
`setInterfaceText`, `location`, `sendItemOnInterface`,
`setComponentVisibility`, `sendAnimationOnInterface`, `submitWorldPulse`), a
recording `runTask` whose task the kit keeps (the dialogue kit's `runTask`
op runs it), `GameWorld.Pulser.submit` keeping its pulse (`KitPulses`, run
by the `pulse` op), `setAttribute` of a Kotlin function recorded as `"fn"`
(called by the `attrCall` op), `NPC.getLocation` recorded as `npcLocation`
and `NPC.isWalks`/`setWalks`; `quests::Host` gained `api_add_item_or_drop`.
`live_quests/death_plateau.toml` walks the whole quest with real actions:
Harold's drinks, the dice game, the IOU, the stone mechanism, Saba,
Tenzing's door, the boots, the secret way and Denulth's finish.

## 13. Plague City

Eleven dialogues over the overlay (Edmond, Alrena, Bravek, the clerk, Jethick,
the kidnapped Elena, the three Rehnisons and two mourners: 5,613 cases in
eleven corpora) with `PlagueCity` in the quests corpus: docs/plague-city.md.
Bravek's `findLocalNPC` and Edmond's `UndergroundCutscene` are their modules'
own Hosts; `quests::Host` gained ContentAPI `removeAttribute` (a required service; the
kit's quest host records the ContentAPI call) and shares Death Plateau's
`api_add_item_or_drop`. The listeners, the grill cutscene, the plague house's
mourners, Sarah's box and the mourner HQ doors are a corpus of their own
(`plague-city`, 292 cases, not over the overlay) and `world/live/plague_city.rs`;
`live_quests/plague_city.toml` plays every stage with real actions.

## 14. The Fremennik Trials (partial)

`ChieftanBrundt` (`chieftan-brundt`, 1,339 cases) over the overlay, with
`FremennikTrials` in the quests corpus (docs/fremennik-trials.md; partial: the
trials are not ported). The overlay Player gained Entity's `incrementAttribute`
and Player's `hasItem` (the inventory, the bank, then the equipment), both
inserted as original text (`ORIGINAL_METHOD`); its GameAttributes object is the
field `attributes`, as Entity's is, so the original body reads it (recorded
"gameAttribute" and "gameSetAttribute"), and the attribute map is
`attributeMap`. It uses Death
Plateau's overlay ContentAPI `sendItemDialogue`. The kit gained a stand-in for
Kotlin's JDK 8 platform implementations, so `kotlin.random.Random.Default`'s
`nextInt(from, until)` is recorded "kotlinRandomRange" and answered from the
case's `kdraws` (from plus the draw). The recording host records and stores a
String attribute as the harness describes it, `["s", text]`, and the dialogue
model describes a case's String attribute the same way (no earlier corpus sets
one). The quest's definition is registered base-only (a `Quest` with the
original's constructor arguments): FremennikTrials' package is not its path,
which the kit's provenance cannot map. `live_quests/fremennik_trials.toml`
starts the quest with Brundt and reads the journal. The trade chain's sailor,
fisherman, Yrsa and Skulgrimen (`sailor-dialogue`, `fisherman-dialogue`,
`yrsa-dialogue`, `skulgrimen-dialogue`) Sigmund (`sigmund-dialogue`), Askeladden
(`askeladden-dialogue`) and the Rellekka citizens' gate (`talk-to-chief-dialogue`)
use the same build; the overlay Container gained `containsAtLeastOneItem(int[])` and
`isFull` as original text. The councillors Sigli, Olaf, Swensen and Thorvald, Thora, Lalli and the poison salesman
(`sigli-the-huntsman`, `olaf-the-bard`, `swensen-the-navigator`, `thorvald-dialogue`, `thora-dialogue`,
`lalli-dialogue`, `poison-salesman`) use it unchanged; the poison salesman's build also loads a compile-only
content-kit stand-in for MurderMystery's companion constant (no other build loads it). For ManniDialogue
(`manni-dialogue`) the overlay gained GameWorld's `submit(pulse)` (recorded "submitPulse" with the delay, as
Pulser's: it is `Pulser.submit`), an overlay `Animator.java` (the kit's plus a compile-only `animate`; the kit's
`Pulse` has the no-argument `Pulse()`, delay 1) and compile-only `lock()`/`unlock()` on the Player and NPC and
`isNeverWalks`/`setNeverWalks` on the NPC, for its `DrinkingPulse`, which is recorded and run by no case. These changed the provenance (only) of every
corpus over the overlay; `fremennik_trials_councillors.toml` plays Sigli's and Swensen's trials from a stage-10 save.

Gertrude's Cat (docs/gertrudes-cat.md) ports `GertrudeDialogue` (`gertrude-dialogue`, 1,198 cases),
`ShilopDialogue` and `WiloughDialogue` (`shilop-dialogue`, 327, and `wilough-dialogue`, 310: one native body) and
`GertrudesCatDialogue` (`gertrudes-cat-dialogue`, 475) over the overlay, with `GertrudesCat` in the quests corpus.
The overlay Player gained `getFamiliarManager()` and `getPulseManager()`, answering the content kit's new
`FamiliarManager` (`hasFamiliar`, `hasPet`, `getFamiliar` and `summon` recorded and answered from the case's
`familiar` and `petItem`), `Familiar`, `Pet` (`getItemId`) and `PulseManager` (`run(pulse)` recorded "pulseRun" and
the pulse kept) stand-ins; ContentAPI `freeSlots` moved from the overlay's ContentAPIContent.kt copy to its
ContentAPI.kt, as `inInventory` and `getVarp` did, since Java content reaches it through ContentAPIKt. The kit gained
a `pulse` action (one `pulse()` of a kept pulse, as the Pulser would run it), so Fluffs' Pick-up and Stroke pulses
run tick by tick. These changed the provenance (only) of every corpus over the overlay.

## 15. Desert Treasure

Fifteen dialogues (the Archaeologist, Terry Balando, the bartender, Eblis and his mirrors, Azzanadra, Malak,
Ruantun, the High Priest of Entrana, the troll child, the ice trolls, the troll parents, Rasolo and the bandits:
the first `DialogueBuilderFile` ports, over `dialogue_dsl::builder`) and `EblisCollectionsListeners` (a listener
port), with `DesertTreasure` in the quests corpus: docs/desert-treasure.md. `quests::Host` gained ContentAPI
`getAttribute` (`api_attribute_int`) and `inEquipment` (`api_in_equipment`). Malak's `manualHit` and the troll
parents' reunion script are their modules' own Hosts. The listeners, the attack areas, the bosses and the torches'
timer are a live-only binding (`world/live/desert_treasure.rs`, no corpus); `live_quests/desert_treasure.toml`
walks the quest.

## 16. The Dig Site

Ten dialogue classes (the examiner, the three students, Doug Deeping, the panning guide, the workmen, the curator
of Varrock Museum and the researcher) and `ArchaeologicalExpertListener` (a listener port), with `TheDigSite` in the
quests corpus: docs/the-dig-site.md. The examiner and student corpora build over the Dig Site's overlay of the
quest kit (`oracle/dig-site/stand-ins`). `quests::Host` gained `api_attribute_bool`, `model_on_interface` and
`angle_on_interface`. `TheDigSiteListeners` and the workman's letter listener are a live-only binding
(`world/live/dig_site.rs`, no corpus); `live_quests/the_dig_site.toml` walks the quest.
## 17. Sheep Shearer

`FredTheFarmerDialogue` with `SSFredTheFarmerDialogue` (`fred-the-farmer-dialogue`, 1,371 cases) over the overlay,
with `SheepShearer` in the quests corpus: docs/sheep-shearer.md. `quests::Host` gained ContentAPI
`amountInInventory` (`api_amount_in_inventory`; the content kit's recording host answers it through
`content::Services`). SheepBehavior's shear option is bound live (`world/live/items/sheep.rs`) so the quest can be
completed; `live_quests/sheep_shearer.toml` walks it, spinning with the runner's `button` step (which now takes an
opcode and a `holds` check).

## 18. Witch's Potion

`HettyDialogue` (`hetty-dialogue`, 1,033 cases) over the overlay and `WitchsPotionListener` (the cauldron,
`witchs-potion-listener`, 163 cases) over the listener kit, with `WitchsPotion` in the quests corpus:
docs/witchs-potion.md. The overlay had no ContentAPI `sendItemZoomOnInterface` (the journal's and reward's item
model): a new kit stand-in file (`oracle/content-kit/stand-ins/core/api/ContentAPIItemZoom.kt`) adds it, so no
other corpus's provenance changed. The quest finishes from a scenery action, so the runner's `reward` step also
stands alone (the screen is already open, its texts already sent).

## 19. Doric's Quest

`DoricDialogue` with `DoricDoricsQuestDialogue` (`doric-dialogue`, 1,732 cases) over the overlay, with `DoricsQuest`
in the quests corpus: docs/dorics-quest.md. DoricDialogue's `PDC` is a Kotlin `core.game.activity.Cutscene`: a new
content-kit stand-in (`oracle/content-kit/stand-ins/core/game/activity/Cutscene.kt`, not `const`) records `start()`
as "cutscene.start" with the subclass's simple name and throws for every other member, so no other corpus's
provenance changed; the dialogue's own `Host` answers it (recorded by the recording host, refused by name live).

## 20. Vampire Slayer

`MorganDialogue` with `VampireSlayerPlugin` (`morgan-dialogue`, 1,148 cases) and `DrHarlowDialogue`
(`dr-harlow-dialogue`, 2,284 cases) over the overlay, with `VampireSlayer` in the quests corpus and Count Draynor's
`VampireSlayerNPC` in npc-classes: docs/vampire-slayer.md. The plugin makes an NPC and reads its `isActive`, which the
overlay's NPC does not record: morgan-dialogue builds over a copy of the overlay
(oracle/morgan-dialogue/stand-ins, with NPC's `setRespawn`, `setAttribute` and `isActive`), so no other corpus's
provenance changed. The scenario's `attack` step kills the Count; the quest finishes in his `finalizeDeath`, so a
stand-alone `reward` step checks the screen.

## 21. Pirate's Treasure (the quest class only)

`PiratesTreasure` in the quests corpus, with its `definePlugin` of PiratesTreasurePlugin recorded against a
compile-only stand-in and a new `quests::Host` service for `getAttributes().containsKey`: docs/pirates-treasure.md.
No dialogue, listener or plugin that moves its stage is ported, so it has no kit corpus and no live scenario.

## 17. Horror from the Deep

Four listener ports (Larrissa, Gunnjorn, injured Jossik and the lighthouse Jossik, over `dialogue_dsl::labeller`)
with `HorrorFromTheDeep` in the quests corpus: docs/horror-from-the-deep.md. `quests::Host` gained ContentAPI
`getVarbit` (`api_get_varbit`) and the boolean `getAttribute` (`api_attribute_bool`). The dialogue corpora build
over the overlay and `oracle/horror-from-the-deep-kit`. The listeners, the strange wall, the cutscenes and the two
fights are a live-only binding (`world/live/horror_from_the_deep.rs`, no corpus);
`live_quests/horror_from_the_deep.toml` walks the quest. The runner gained a pick's `message` and an attack's
`within`.

## 18. Waterfall Quest

Four dialogue ports (Almera, Hadley and Golrie as listener ports; HudonDialogueFile, which only the live-only
WaterfallListeners opens, through the listener kit's new `openFile` action and `content::dialogue_files`) with
`WaterfallQuest` in the quests corpus: docs/waterfall-quest.md. `quests::Host` gained `location` (an entity's
`getLocation`, recorded as "location"; the journal reads the player's tile). The dialogue corpora build over the
overlay and `oracle/kandarin-quests-kit`. The listeners, the book's read and Golrie's scripts are a live-only binding
(`world/live/waterfall_quest.rs`, no corpus); `live_quests/waterfall_quest.toml` and `waterfall_quest_cave.toml`
walk the quest.

## 19. Monk's Friend

Three listener ports (Brother Omad, Brother Cedric, a monastery monk), each opening its DialogueFile with `NPC(id)`,
with `MonksFriend` in the quests corpus: docs/monks-friend.md. The Kandarin quest kit gained a RegionManager stand-in
(the content kit's `getObject` plus `getNpc`, recorded and answered null). Omad's party is the module's Host: the
corpus records the region reads and the pulse's submission; the live world runs the party
(`world/live/monks_friend.rs`); `live_quests/monks_friend.toml` walks the quest.

## 20. Clock Tower

Brother Kojo's DialoguePlugin and the file it opens (a dialogue port over the listener kit's `register` and `openId`,
modelled on Rasolo's) with `ClockTower` in the quests corpus: docs/clock-tower.md. ClockTowerListener is a live-only
binding (`world/live/clock_tower.rs`, no corpus, its cogs' ground-item "take" listeners included);
`live_quests/clock_tower.toml` walks the quest.

## 21. Tree Gnome Village

The eleven DialogueFiles in one corpus over the listener kit's `openFile` (`tree-gnome-village-dialogues`, with the
Kandarin kit's `teleport` and `NPC.attack` stand-ins) with `TreeGnomeVillage` in the quests corpus:
docs/tree-gnome-village.md and docs/tree-gnome-village-dialogues.md. TreeGnomeVillageListeners and
KhazardWarlordNPC are a live-only binding (`world/live/tree_gnome_village.rs`, no corpus);
`live_quests/tree_gnome_village.toml` walks the quest.

## 22. Witch's House

The boy's DialoguePlugin (`boy-dialogue-plugin`, over the quest kit's overlay) with `WitchsHouse` in the quests
corpus: docs/witchs-house.md. WitchsHousePlugin, its use handlers, BallInteraction (the first ground item plugin the
live world answers), the mouse, the shapeshifter, Nora T. Hagg and the diary are a live-only binding
(`world/live/witchs_house.rs`, no corpus); `live_quests/witchs_house.toml` walks the quest. The runner's `take`
gained `message` and `use`/`click` gained `npc`.

## 23. Scorpion Catcher

Thormac's, the Seer's and Peksa's DialoguePlugins with the files they open (`thormac-dialogue`, `seer-dialogue`,
`peksa-dialogue`, over the quest kit's overlay and oracle/scorpion-catcher-kit's Skills and InterfaceManager) with
`ScorpionCatcher` in the quests corpus: docs/scorpion-catcher.md. `quests::Host` gained `static_levels` (the Kotlin
`skills.staticLevels`, recorded as "static_levels"). SCWallListener and ScorpionCatcherUseListener are a live-only
binding (`world/live/scorpion_catcher.rs`, no corpus); `live_quests/scorpion_catcher.toml` walks the quest.

## 24. Imp Catcher

`WizardTowerPlugin.WizardMizgogDialogue` (`wizard-mizgog-dialogue`) with `ImpCatcher` in the quests corpus:
docs/imp-catcher.md. Its overlay is a copy of the quest kit's (oracle/wizard-mizgog-dialogue/stand-ins) with
Scenery's `transform`, SceneryBuilder's three-argument `replace` and a recorded `Player.unlock`, so no other corpus's
provenance changed. `quests::Host` gained `scenery_at` and `scenery_replace` (the finish's table); the finishing pulse
is the kit's kept pulse (`pulse` op) and, live, `world/live/imp_catcher.rs`. `live_quests/imp_catcher.toml` walks the
quest.

## 25. Nature Spirit

`NatureSpiritQuest` in the quests corpus, and three corpora on the nature-spirit kit (`oracle/nature-spirit-kit`:
this overlay with Nature Spirit's patches and stand-ins): `nature-spirit-dialogue`, `nstarlock-dialogue` and
`nature-spirit-files` (NSDrezelDialogue, NSJournalDialogue and FillimanCompletionDialogue over `openFile`);
`drezel-monument-dialogue` moved to the same kit to open NSDrezelDialogue: docs/nature-spirit.md. The pulses,
NSListeners, MorytaniaListeners, the sickle's bloom and the ghasts are a live-only binding
(`world/live/nature_spirit.rs`, no corpus); `live_quests/nature_spirit.toml` walks the quest.

## 26. Creature of Fenkenstrain and Haunted Mine

`CreatureOfFenkenstrain` and `HauntedMine` in the quests corpus, and two corpora on this overlay with the dialogue
content kit, as the Archaeologist's: `fenkenstrain-dialogue` and `rologarth-dialogue`
(docs/creature-of-fenkenstrain.md, docs/haunted-mine.md), and for Creature of Fenkenstrain also `roavar-dialogue`
(RoavarDialogue with the RoavarDialogueFile its food topic opens) and `fenkenstrain-files` (the listener kit with this
overlay: the bookcases', Roavar's and the gardener ghost's files, each opened with `openFileArgs`). Creature of
Fenkenstrain is ported whole and walked by its live scenario; Haunted Mine is a partial port (docs/haunted-mine.md),
its class registered live.

## 27. Tears of Guthix

`TearsOfGuthix` in the quests corpus (its companion's clock through oracle/quests/Rewrite.java, the total experience
and the saved date from the case), and two corpora on this overlay with the listener kit, built by one generator:
`tears-of-guthix-files` (JunaDialogue and JunaDialogueFile) and `tears-of-guthix-listeners` (TearsOfGuthixListeners),
docs/tears-of-guthix.md. The quest is walked by its live scenario; the minigame is not ported.

## Rules for changes

- For the overlay (oracle/quest-kit/stand-ins), the recording host's
  `quest_kit` module or the live_quests runner, run every quest port's corpus
  and replay (`cargo xtask cooks-assistant-oracle --check`,
  `suite::content_dialogues::lumbridge::lumbridge_cook_dialogue`, and Rune
  Mysteries' three: `rune-mysteries`, `sedridor-dialogue`,
  `aubury-dialogue-plugin`, docs/rune-mysteries.md; Wolf Whistle's
  `pikkupstix-dialogue`, docs/wolf-whistle.md; Druidic Ritual's
  `kaqemeex-dialogue` and `sanfew-dialogue`, docs/druidic-ritual.md; Priest in
  Peril's `door-peril-dialogue`, `drezel-dialogue`, `drezel-monument-dialogue`
  and `priest-in-peril-use-listener`, docs/priest-in-peril.md; Prince
  Ali Rescue's `hassan-dialogue`, `leela-dialogue` and `joe-guard-dialogue`,
  docs/prince-ali-rescue.md; Dragon
  Slayer's `guildmaster-dialogue`, `oziach-dialogue`, `wormbrain-dialogue` and
  `dschest-dialogue`, docs/dragon-slayer.md; Lost City's
  `warrior-dialogue`, `shamus-dialogue`, `shamus-tree-listener` and
  `cave-monk`, docs/lost-city.md; Death
  Plateau's, docs/death-plateau.md; Plague City's eleven,
  docs/plague-city.md; Desert Treasure's sixteen, docs/desert-treasure.md; The Dig Site's eleven,
  docs/the-dig-site.md; Horror from the Deep's four, docs/horror-from-the-deep.md; Waterfall Quest's four, docs/waterfall-quest.md; Monk's Friend's three, docs/monks-friend.md; Clock Tower's Kojo, docs/clock-tower.md; Witch's House's `boy-dialogue-plugin`, docs/witchs-house.md; Creature of Fenkenstrain's `fenkenstrain-dialogue` and `rologarth-dialogue`, docs/creature-of-fenkenstrain.md; The Fremennik Trials'
  `chieftan-brundt`, `sailor-dialogue`, `fisherman-dialogue`, `yrsa-dialogue`,
  `skulgrimen-dialogue`, `sigmund-dialogue`, `askeladden-dialogue` and
  `talk-to-chief-dialogue`, `manni-dialogue`, `sigli-the-huntsman`, `olaf-the-bard`, `swensen-the-navigator`,
  `thorvald-dialogue`, `thora-dialogue`, `lalli-dialogue` and `poison-salesman`, docs/fremennik-trials.md; Sheep
  Shearer's `fred-the-farmer-dialogue`, docs/sheep-shearer.md; Witch's Potion's `hetty-dialogue` and
  `witchs-potion-listener`, docs/witchs-potion.md; Doric's Quest's `doric-dialogue`, docs/dorics-quest.md; Vampire Slayer's `morgan-dialogue` and
  `dr-harlow-dialogue`, docs/vampire-slayer.md), the kit
  self-test (`suite::content_dialogues::kit_selftest`), `suite::quests::` and
  `cargo xtask quests-oracle --check`, and the live_world quest scenarios
  (`RS09_LIVE_SCENARIOS=clock_tower,cooks_assistant,death_plateau,desert_treasure,desert_treasure_lockpick,dorics_quest,dragon_slayer,dragon_slayer_door,druidic_ritual,fremennik_trials,fremennik_trials_councillors,fremennik_trials_votes,horror_from_the_deep,lost_city,plague_city,priest_in_peril,prince_ali_rescue,prince_ali_rescue_jail,rune_mysteries,sheep_shearer,the_dig_site,tree_gnome_village,vampire_slayer,monks_friend,nature_spirit,waterfall_quest,scorpion_catcher,waterfall_quest_cave,witchs_house,witchs_potion,wolf_whistle,wolf_whistle_shop`; the full live_world
  once for a runner change). Dialogue ports' builds do not use the overlay: their provenance must
  not change.
- The overlay's recorded names are the recording host's: change both together.
  Keep the overlay Player's order (quest classes, then definitions, then the
  repository, then the saved stages) and the jingle recorded without its id.
- A quest scenario advances stages only as a player does; `set` is for starting
  mid-quest, and `attributes` only for a state no real action reaches (a dead end
  of the original), named in the scenario's header and the quest's doc. Never
  loosen the runner's waits.
- A listener-kit corpus built over the overlay takes the listener kit's
  stand-ins: a member both define (anyInEquipment) is dropped from the overlay's
  copy in its generate.py (death-plateau-interaction-listener,
  priest-in-peril-use-listener, shamus-tree-listener). After an overlay change,
  check each regeneration's exit, not only its last line.
- A quest port's dialogue answers every quest call through the quest framework
  (its host's `quests::Host`), never from the save.

## Not covered

Listeners that drive a quest (the listener form), quests driven from a
DialogueFile, varbit tab configs in the scenario runner, scenery options in
the scenario runner (the training room is a coded part of the `summoning`
scenario; only item-on-scenery is a step), and the scaffold
laying out a quest class's native module.
