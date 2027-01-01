# Plague City (`PlagueCity`, its listeners, dialogues and cutscene)

A port in the quest-content kit (docs/quest-kit.md). The quest gates West Ardougne, Biohazard (its requirement is
already in world::quests::table) and the Ardougne teleport (the spell and the tablet read
`PlagueCityListeners.ARDOUGNE_TELE_ATTRIBUTE` natively: world/spells/modern.rs, world/global_items/tablets.rs). The
quest class, eleven of its thirteen dialogue classes, `PlagueCityListeners` with its dialogue files,
`MournerKidnapDialogue` with its file, `UndergroundCutscene` and West Ardougne's `SarahsBox` and `MournerHQDoors` are
ported, each checked against a JVM corpus, and the quest plays through in the live world from Edmond's first line to
the scroll read (the live scenario below). What is left out is listed under "Not ported": none of it gates the quest.

| Original (`content/region/kandarin/ardougne/quest/plaguecity/`) | Module (`crates/server/src/world/content/ardougne/`) | Corpus | Cases |
| --- | --- | --- | --- |
| `PlagueCity` | `plague_city.rs` | `quests` (docs/quests.md), and run by every corpus below | 107,302 in all |
| `dialogue/EdmondDialogue` (3213, 3214) | `edmond_dialogue.rs`, live `world/live/ported/edmond_dialogue.rs` | `edmond-dialogue` | 1,153 (125 designed) |
| `dialogue/AlrenaDialogue` (710) | `alrena_dialogue.rs` | `alrena-dialogue` | 969 (137) |
| `dialogue/BravekDialogue` (711) | `bravek_dialogue.rs`, live `world/live/ported/bravek_dialogue.rs` | `bravek-dialogue` | 957 (63) |
| `dialogue/ClerkDialogue` (713) | `clerk_dialogue.rs` | `clerk-dialogue` | 547 (34) |
| `dialogue/JethickDialogue` (725) | `jethick_dialogue.rs` | `jethick-dialogue` | 523 (47) |
| `dialogue/KidnappedElenaDialogue` (715) | `kidnapped_elena_dialogue.rs` | `kidnapped-elena-dialogue` | 146 (32) |
| `dialogue/MarthaRehnisonDialogue` (722) | `martha_rehnison_dialogue.rs` | `martha-rehnison-dialogue` | 198 (35) |
| `dialogue/MilliRehnisonDialogue` (724) | `milli_rehnison_dialogue.rs` | `milli-rehnison-dialogue` | 176 (36) |
| `dialogue/TedRehnisonDialogue` (721) | `ted_rehnison_dialogue.rs` | `ted-rehnison-dialogue` | 202 (35) |
| `dialogue/mourners/MournerArdougneWallDialogue` (719) | `mourner_ardougne_wall_dialogue.rs` | `mourner-ardougne-wall-dialogue` | 236 (24) |
| `dialogue/mourners/MournerEdmondHouseDialogue` (718) | `mourner_edmond_house_dialogue.rs` | `mourner-edmond-house-dialogue` | 506 (90) |
| `PlagueCityListeners` (its four dialogue files and the scroll's), `UndergroundCutscene`, `dialogue/mourners/MournerKidnapDialogue` and `MournerKidnapDialogueFile` (3216), `westardougne/handlers/SarahsBox` and `MournerHQDoors` | `plague_city_listeners.rs`, live `world/live/plague_city.rs` | `plague-city` (suite `suite::plague_city_listeners`) | 292 |

`pc.rs` holds the calls the dialogues share (the dialogue library's `npcl`/`playerl`/`npc`/`player`/`options`/
`showTopics`, ContentAPI's `sendItemDialogue`, `sendDialogue`, `sendDialogueLines` and `inEquipmentOrInventory` over
the player's interpreter, the quest calls, Kotlin's reflective `newInstance`): no service of its own. Every dialogue
corpus compiles its class unchanged with the original `PlagueCity`, `Quests`, `Quest`, `QuestRepository` and
`Requirement.kt` over the dialogue content kit with the quest kit's overlay (oracle/quest-kit/stand-ins), except
`mourner-ardougne-wall-dialogue`, which reads no quest state and builds on the plain kit. Every class is registered
live (`PORT.live`), and `PlagueCity` is in `live::quests::PORTED`.

## What is ported

- `PlagueCity`: `Quest(PLAGUE_CITY, 98, 97, 1, [165, 0, 1, 29])`, its journal at every stage (the lines struck out as
  the stages pass, "QUEST COMPLETE!") and `finish`: the base body, the gas mask's model (zoom 230), "1 Quest Point",
  "2,425 Mining XP", "An Ardougne Teleport Scroll", 2,425 Mining experience (`rewardXP`), the scroll by
  `addItemOrDrop` and `removeAttributes` of `elena:dig` and `elena:bucket`.
- `EdmondDialogue`: the quest offered and started (stage 1) with both option menus, the dwellberries (1), the digging
  (2 to 3: Edmond reads `elena:dig` and `elena:bucket`), the hints at 4 to 98, the grill at 6 (`UndergroundCutscene`, below), the finish at 99 and the spare magic scroll at 100 (unless the teleport is learnt or a scroll owned).
- `AlrenaDialogue`: the gas mask from the dwellberries (stage 2), the spare mask, the tunnel and wardrobe hints, the
  pestle and mortar at 15, the thanks at 99 and 100.
- `BravekDialogue`: the hangover and its menus before stage 14 (Trudi's recipe, the scruffy note: stage 14), the cure
  (15: Bravek's drinking animation and "Grruurgh!" through `findLocalNPC`), the warrant (16) and the thanks after.
  `open` takes an NPC or an NPC id (`NPC(id)`).
- `ClerkDialogue`: the clerk's way to Bravek at stage 12 to 13.
- `JethickDialogue`: the picture shown, the Rehnisons' book handed over.
- `KidnappedElenaDialogue`: from stage 16 Elena is freed: stage 99, the rescue varbit (1784) 1, the tunnels varbit
  (1783) 0.
- The Rehnisons (`MilliRehnisonDialogue` names the house: stage 11) and the two mourners' dialogues.
- `PlagueCityListeners`: Billy's refusal; the manhole opened (2543 to 2544 and the cover 2545 added), closed and
  climbed down (its destination one tile north); Bravek's door (from stage 13, else Bravek's line and the authentic
  typo message); the mud pile (the climb's queued script) and the dug hole; the magic scroll read (the teleport
  attribute set and the two-line file, or, learnt, the explosion: graphics 157, a zero impact, the ashes); the
  scruffy note (interface 222 and its five lines); the plague house's doors (`KidnapDoorDialogue`, then
  `MournerKidnapDialogueFile` with a new NPC 3216; from stage 17 the auto-walk door); the wardrobe's spare mask
  (stage 2 or later, the mask nowhere, a free slot); the buckets of water on the mud patch (the `elena:bucket`
  count, the fourth sets `elena:dig`), the spade on the patch and `onDig` at 2566, 3332 (the dig's queued script:
  stage 4, the tunnels and mud-pile varbits 1783 and 1785 1, the fall into the sewer); the grill (stage 4 to 5) and
  the rope tied to it (its queued script: the walk, the face, varbit 1787 5, stage 6); the pipe with the gas mask
  worn from stage 7 (the queued climb and the forced move south) and the rope on it; Ted's door
  (`TedRehnisonDoors`: the book returned, stage 9, from 9 the auto-walk door); the barrel's small key; the spooky
  stairs; Elena's door (`ElenaDoorDialogue`, the key used on it, from stage 99 or with the key the auto-walk door);
  the hangover cure on Bravek (his dialogue); Martha's door (2054, from the quest's completion); the destination
  overrides of the grill, the pipe and the open manhole.
- `MournerKidnapDialogue` (3216) and `MournerKidnapDialogueFile`: the mourners found at distance 2 and 10
  (`RegionManager.getLocalNPCs`), the refusal with its topics (stage 11 to 12) and, with the warrant, the mourners'
  queued script on the mourner's own queue (the walk to the door, the two chats, stage 17, the sneak in, the faces).
  The companion's `closeMourner`, `farMourner` and `east` are one world-wide value, as the original's statics are.
- `UndergroundCutscene`: `setup` (the exit, the run toggled off, region 10136, Edmond 714 added) and its fourteen
  stages (the fades, the teleport, varbit 1787 2, the rope sceneries replaced and animated, the camera, the pull,
  Edmond's chats and lines, the player's reply) and the end action (stage 7), on the Kotlin `Cutscene` utility.
- `SarahsBox` (2062 opened to 2063, searched for the doctor's gown after the quest, closed) and `MournerHQDoors`
  (the front door 2036: the mourner's "Who are you? Go away!" until the quest is complete, then the auto-walk door;
  the trapdoor 8783's teleport).

## Services

The dialogue kit's shared services (docs/content-porting.md), plus:

- `edmond_dialogue::Host::underground_cutscene_start` (`UndergroundCutscene(player).start()`); the kit records
  "UndergroundCutscene.start" (stand-in `oracle/content-kit/stand-ins/content/region/kandarin/ardougne/quest/
  plaguecity/UndergroundCutscene.kt`).
- `bravek_dialogue::Host::find_local_npc` (ContentAPI `findLocalNPC(entity, id)`); live, the region index around the
  entity (MapDistance RENDERING, 15), the first NPC of the id; the kit stand-in `ContentAPIFindLocalNPC.kt` (a file
  of its own) treats every NPC of the case as local.
- `quests::Host::api_remove_attribute` (ContentAPI `removeAttribute`), a required service: the live and quests-oracle
  hosts remove the key without its "/save:" prefix; the kit's quest host records the ContentAPI call. ContentAPI
  `addItemOrDrop` is Death Plateau's `quests::Host::api_add_item_or_drop` (the quests oracle records it as one
  call; live, an amount of 1 is `inventory.add`).
- Kit stand-ins: `ContentAPIDialogues.kt` (the original `sendDialogueLines`, `inEquipmentOrInventory` and
  `removeAttributes`, inserted from the pinned source; `sendItemDialogue`, `sendDialogue` and `sendPlayerDialogue`
  are the quest overlay's) and the
  `PlagueCityListeners` companion's two attribute keys (original lines).

## The live binding

`world/live/plague_city.rs` installs the three listener classes as scan.contentInterfaces names them
(`Live::install_plague_city`) into the InteractionListeners registry (`on`, `onUseWith`, `setDest`; `onDig` through
SpadeDigListener's registry, `NoCallback::PlagueCityDig`) and `MournerKidnapDialogue` as scan.initializable does
(its prototype in the dialogue registry for 3216). `Pc` answers `pcl::World` for one player: ContentAPI's item,
attribute, quest, varbit, animation, chat, graphics, impact, face, `forceWalk` (the smart path) and `forceMove`
(the agility force-move body) calls over the live world; the dialogue sends over the player's interpreter; the
dialogue files as native `FileBody` files (`PcFile`) and the scenery replacements, additions and auto-walk doors
through world/doors. The queued scripts are `Queued::PlagueCity` scripts: the player's, and the kidnap mourners'
on the mourner (run from the NPC tick, world/live/npcs.rs). The mourners' script keeps the warrant holder's handle:
if that player logs out before it ends, the JVM goes on acting on the closed session's Player object (which sends
nothing and is never saved); live, the player's side (faces, the forced walk, the dialogue and the file's end, the
stage-6 auto-walk door, which is left closed) does nothing for a player no longer in the world, a quest read is a
returned error, and the mourners' own chat and faces run as before (`Pc::gone`). `UndergroundCutscene` is a `cutscene::Script` on the
Kotlin `Cutscene` utility, now bound live (docs/activities.md); Edmond's dialogue starts it
(`edmond_dialogue::Host::underground_cutscene_start`).

## Refused by name in the live world

- `Pc::teleport` of a type other than INSTANT, `forceMove` with a callback or a direction other than SOUTH, an
  impact of a type other than the zero hit, and a cutscene member called outside `UndergroundCutscene`: the classes
  make none of these calls.

## Not ported

- `MournerGuardDialogue`: an `@Initializable` DialogueFile that nothing opens (no code names it), so unreachable.
- Outside the directory: the West Ardougne mourners and the head mourner (`westardougne/dialogue/MournerDialogue`,
  `HeadMournerDialogue`, Biohazard's): they do not gate Plague City (no stage is read or set there); the house's
  Plague City painting (construction's `PaintingType`), Skippy's hangover cure branch (`SkippyDialogue`, not
  ported) and `SaveVersionHooks`' varbit migration (Edmond in the tunnel at 6 to 98, Elena free at 99 to 100).
  Biohazard's requirement on Plague City (world::quests::table), the quest tab's name (`QuestTabUtils`) and the
  teleport spell and tablet's checks of the attribute were ported before.
- The Kotlin `Cutscene` utility's `DynamicRegion.create(ZoneBorders)` (`createInstanceArea`) stays refused: the
  cutscene calls `loadRegion`, not it.
- The wardrobe (2525) is registered and checked by the corpus, but no 2525 was found near Alrena in the cache (a
  2524 "Open" wardrobe stands at 2574, 3335): the live scenario does not search it.

## The corpora

Each is `cargo xtask <topic>-oracle --check` (oracle/ci.d/<topic>.toml), replayed by
`suite::content_dialogues::ardougne::<module>`: the cases in the table above, each the designed cases plus injected
failures (each recorded call failing once in turn). The cases walk every stage band each class reads, every option
menu and an unlisted button, the items held, worn, banked or missing, the inventory full or an add failing, the
attributes of the wrong type, Continues past the end, and the failure sweeps; each generator's SCOPE says which.
The overlay Player and the kit's ContentAPI `getAttribute` read a `/save:` key as given, where the original
GameAttributes strips the prefix, so the cases store `elena:bucket`, `elena:dig` and `Ardougne:teleport` under their
prefixed keys (the live world's attribute store strips it, as the original does).

`plague-city` (`cargo xtask plague-city-oracle --check`, oracle/ci.toml) is a corpus of its own, not the dialogue
kit's: it compiles `PlagueCityListeners`, `UndergroundCutscene`, `MournerKidnapDialogue`, `SarahsBox` and
`MournerHQDoors` unchanged (with the original `PlagueCity`, `Quests`, `DialogueTopic`, `FacialExpression`, `IntType`,
`Script` and `DialogueConst`) over recording adapters (oracle/plague-city/adapters: the Player, NPC, Scenery, Item,
Location, `RegionManager.getLocalNPCs`, InteractionListener, DialogueFile, DialoguePlugin, the Kotlin `Cutscene`
utility's members and the ContentAPI members the classes call). Its 292 designed cases
(oracle/plague-city/cases.py) run the registrations, every handler on its node at the stages it reads, the queued
scripts stage by stage, the dialogue files button by button, the kidnap plugin and `UndergroundCutscene`'s setup,
every stage and its end and continue lambdas, with the failures the original throws (a null `!!`, an attribute of
the other type, the `lateinit base`). `suite::plague_city_listeners` replays them through oracle/plague-city/native.rs
(over 1,500 compared operations).

## The live scenario

`RS09_LIVE_SCENARIOS=plague_city` (tests/live_quests/plague_city.toml) plays the quest through with real actions
and no `set`: a character with dwellberries, a hangover cure, four buckets of water, a spade, a rope and Elena's
picture starts the quest with Edmond (1), takes the berries to Alrena for the gas mask (2) and is sent digging (3);
finds Martha's door locked; pours the four buckets on the mud patch and digs into the sewer (4); fails to open the
grill (5), ties the rope to it (6) and pulls it off with Edmond in the cutscene (7); wears the mask and climbs the
pipe into West Ardougne; shows Jethick the picture and takes his book through Ted's door (9); hears from Milli where
Elena was taken (11); is refused by the plague house's mourners (12); is let in to Bravek by the clerk (13), opens his
door, takes the scruffy note (14) and reads it, gives him the hangover cure (15) and gets the warrant (16); fools the
mourners (17); takes the barrel's key, goes down the stairs and unlocks Elena's cell; frees her (99); goes back up,
out of the house, is turned away at the mourners' HQ door, opens, closes and opens again the manhole by the gate,
climbs down it and up the mud pile to Edmond, who rewards the player: the reward
screen, the quest point, the Mining experience (capped at 175: traceone has not finished the tutorial), "QUEST
COMPLETE!" in the journal; then reads the scroll (the Ardougne teleport learnt).

The quest tab's config is the same at every stage from 1 to 99 (`[165, 0, 1, 29]`), so the scenario's `stage` steps
there show only that the quest is started; each stage is shown by the dialogue or action the next stage opens.
`UndergroundCutscene`'s last line is the player's, sent by ContentAPI `sendPlayerDialogue`, which passes
`entity.getId()` to `sendDialogues` as an NPC id: it opens the NPC chatbox (241), as the original does. The
cutscene's end keeps the player locked for about ten ticks after that line (the fading end), so the scenario's
walk to Edmond is resent until it is accepted; the auto-walk doors lock the player a few ticks too, so the walk after
Bravek's, Elena's and the plague house's doors is resent the same way. Sarah's box is checked by the corpus only:
the scenario does not walk to it.

## Rules for changes

- Run `suite::content_dialogues::ardougne::`, `suite::quests::` and the oracles `edmond-dialogue`,
  `alrena-dialogue`, `bravek-dialogue`, `clerk-dialogue`, `jethick-dialogue`, `kidnapped-elena-dialogue`,
  `martha-rehnison-dialogue`, `milli-rehnison-dialogue`, `ted-rehnison-dialogue`, `mourner-ardougne-wall-dialogue`,
  `mourner-edmond-house-dialogue` and `quests` with `--check`, and the live_world `plague_city` scenario. Preserve the
  1,153, 969, 957, 547, 523, 146, 198, 176, 202, 236 and 506 cases.
- For the listeners, the kidnap mourners, the cutscene, Sarah's box and the HQ doors
  (`world/content/ardougne/plague_city_listeners.rs`, `world/live/plague_city.rs`), run `suite::plague_city_listeners::`
  and `cargo xtask plague-city-oracle --check` (JDK 11) and the live_world `plague_city` scenario; preserve the 292
  cases. A change to the live Kotlin `Cutscene` binding (`world/live/activities.rs`) also runs docs/activities.md's
  checks.
- The library's bodies call the world in the original's order (each recorded call is one adapter call): keep a
  `getAttribute` read once per branch, `removeItem` before the animation, the queued scripts' stage numbers with their
  `delayScript` of 1, and `MournerKidnapDialogueFile`'s companion fields shared by every player.
- `MournerKidnapDialogue.handle` with a null NPC is a NullPointerException (Kotlin's vararg `Any` null check), not a
  file opened without an NPC.
- Varbits: the tunnels 1783, Elena's rescue 1784, the mud pile 1785 and the grill (`SEWER`) 1787, as ConstLib's
  `Vars` names them (not 1786).
- Run the dialogue explorer on the eleven targets (`crates/headless/explore/<topic>.toml`, docs/dialogue-explorer.md):
  `RS09_EXPLORE=edmond-dialogue,alrena-dialogue,bravek-dialogue,clerk-dialogue,jethick-dialogue,kidnapped-elena-dialogue,martha-rehnison-dialogue,milli-rehnison-dialogue,ted-rehnison-dialogue,mourner-ardougne-wall-dialogue,mourner-edmond-house-dialogue
  cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`. Each target logs in beside its NPC with the
  quest stage (and the item) its branch reads. 36 targets, 74 paths: every path ends cleanly (Edmond at stage 6
  starts the grill cutscene, and the explorer's logout mid-cutscene runs the "cutscene" logout listener's end pulse
  after the player left, with no error: docs/activities.md).
- `.also { stage = if (...) }` after a line sets the stage only once the condition is read (Bravek's and Edmond's
  `open` and stage 100): a failing read leaves the stage as it was.
- Edmond's `open` reads the quest stage before `args[0] as NPC`, and `inEquipmentOrInventory` before the stage
  comparison; stage 3's bucket count reads the attribute once per `else if`.
- `player.getAttribute(key, 0) == 1` of a Boolean is a ClassCastException; `getAttribute(key, false) == true` of an
  Int is false.
- Bravek's `open` with a null argument is a NullPointerException (Kotlin's `as NPC`), with an Int a new NPC.
- The ContentAPI dialogue helpers (`pc::item_dialogue`, `dialogue`, `dialogue_lines`) fetch
  `player.dialogueInterpreter`, not the plugin's interpreter: the recorded `interpreter` call is the original's.
