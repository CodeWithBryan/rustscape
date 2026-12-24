# Plague City (`PlagueCity`, Edmond, Alrena, Bravek, Elena) — partial

A port in the quest-content kit (docs/quest-kit.md). The quest gates West Ardougne, Biohazard (its requirement is
already in world::quests::table) and the Ardougne teleport (the spell and the tablet read
`PlagueCityListeners.ARDOUGNE_TELE_ATTRIBUTE` natively: world/spells/modern.rs, world/global_items/tablets.rs). **The
port is partial**: the quest class and eleven of its thirteen dialogue classes are ported, each checked against a JVM
corpus; the listeners that dig the tunnel, open the grill, use the manhole and the plague house's doors, the grill
cutscene and the mourners at the plague house are not (below). A player cannot play the quest through in the live
world: stages 3 to 6 and 11 to 12 and 16 to 17 need content that is not ported.

| Original (`content/region/kandarin/ardougne/quest/plaguecity/`) | Module (`crates/server/src/world/content/ardougne/`) | Corpus | Cases |
| --- | --- | --- | --- |
| `PlagueCity` | `plague_city.rs` | `quests` (docs/quests.md), and run by every corpus below | 27,143 in all |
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
  (2 to 3: Edmond reads `elena:dig` and `elena:bucket`), the hints at 4 to 98, the grill at 6 (the cutscene: refused
  live, below), the finish at 99 and the spare magic scroll at 100 (unless the teleport is learnt or a scroll owned).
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

## Refused by name in the live world

- `UndergroundCutscene` (Edmond at stage 6): the Kotlin `Cutscene` utility it runs on is not bound live
  (docs/activities.md). Edmond's dialogue closes and the refusal ends it; the quest stays at 6.

## Not ported

- `PlagueCityListeners` (435 lines): the spade in the mud patch, the buckets of water on it and the dig into the
  sewers (stages 3 to 5), the rope on the grill (6), the manhole and the pipe, the plague house's doors and its
  barrel and the cellar, the magic scroll's read (which sets the Ardougne teleport attribute), the wardrobe's spare
  mask, the picture and the book's return, Martha's door. Without it no one reaches West Ardougne by the quest's way,
  and no one learns the Ardougne teleport.
- `UndergroundCutscene` (124 lines): the grill-pulling cutscene and its stage 7 (above).
- `MournerKidnapDialogue` and its `MournerKidnapDialogueFile` (3216, the plague house's door guards: stage 11 to 12
  and, with the warrant, 16 to 17): the file needs `RegionManager.getLocalNPCs` at distance 2 and 10, the mourners'
  queued script, `forceWalk` and `handleAutowalkDoor`.
- `MournerGuardDialogue`: an `@Initializable` DialogueFile that nothing opens (no code names it), so unreachable.
- Outside the directory: the West Ardougne mourners and the head mourner (`westardougne/dialogue/MournerDialogue`,
  `HeadMournerDialogue`, Biohazard's), `MournerHQDoors` and `SarahsBox` (`westardougne/handlers`), the house's Plague
  City painting (construction's `PaintingType`), Skippy's hangover cure branch (`SkippyDialogue`, not ported) and
  `SaveVersionHooks`' varbit migration (Edmond in the tunnel at 6 to 98, Elena free at 99 to 100). Biohazard's
  requirement on Plague City (world::quests::table), the quest tab's name (`QuestTabUtils`) and the teleport spell
  and tablet's checks of the attribute were ported before.

## The corpora

Each is `cargo xtask <topic>-oracle --check` (oracle/ci.d/<topic>.toml), replayed by
`suite::content_dialogues::ardougne::<module>`: the cases in the table above, each the designed cases plus injected
failures (each recorded call failing once in turn). The cases walk every stage band each class reads, every option
menu and an unlisted button, the items held, worn, banked or missing, the inventory full or an add failing, the
attributes of the wrong type, Continues past the end, and the failure sweeps; each generator's SCOPE says which.
The overlay Player and the kit's ContentAPI `getAttribute` read a `/save:` key as given, where the original
GameAttributes strips the prefix, so the cases store `elena:bucket`, `elena:dig` and `Ardougne:teleport` under their
prefixed keys (the live world's attribute store strips it, as the original does).

## The live scenario

`RS09_LIVE_SCENARIOS=plague_city` (tests/live_quests/plague_city.toml): a character with dwellberries and a hangover
cure starts the quest with Edmond (1), takes the berries to Alrena for the gas mask (2) and is sent digging by
Edmond (3); the scenario then sets stage 14 (the tunnel, grill and city are not ported), cures Bravek upstairs in
West Ardougne (15) and gets the warrant (16), frees Elena in the plague house's cellar (99) and is rewarded by Edmond:
the reward screen, the quest point, the Mining experience (capped at 175: traceone has not finished the tutorial), the scroll, "QUEST COMPLETE!" in the journal.

## Rules for changes

- Run `suite::content_dialogues::ardougne::`, `suite::quests::` and the oracles `edmond-dialogue`,
  `alrena-dialogue`, `bravek-dialogue`, `clerk-dialogue`, `jethick-dialogue`, `kidnapped-elena-dialogue`,
  `martha-rehnison-dialogue`, `milli-rehnison-dialogue`, `ted-rehnison-dialogue`, `mourner-ardougne-wall-dialogue`,
  `mourner-edmond-house-dialogue` and `quests` with `--check`, and the live_world `plague_city` scenario. Preserve the
  1,153, 969, 957, 547, 523, 146, 198, 176, 202, 236 and 506 cases.
- Run the dialogue explorer on the eleven targets (`crates/headless/explore/<topic>.toml`, docs/dialogue-explorer.md):
  `RS09_EXPLORE=edmond-dialogue,alrena-dialogue,bravek-dialogue,clerk-dialogue,jethick-dialogue,kidnapped-elena-dialogue,martha-rehnison-dialogue,milli-rehnison-dialogue,ted-rehnison-dialogue,mourner-ardougne-wall-dialogue,mourner-edmond-house-dialogue
  cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`. Each target logs in beside its NPC with the
  quest stage (and the item) its branch reads, so it does not need the unported listeners. 36 targets, 74 paths:
  every path ends cleanly except Edmond at stage 6, which ends `refused-closed` (the cutscene's named refusal).
- `.also { stage = if (...) }` after a line sets the stage only once the condition is read (Bravek's and Edmond's
  `open` and stage 100): a failing read leaves the stage as it was.
- Edmond's `open` reads the quest stage before `args[0] as NPC`, and `inEquipmentOrInventory` before the stage
  comparison; stage 3's bucket count reads the attribute once per `else if`.
- `player.getAttribute(key, 0) == 1` of a Boolean is a ClassCastException; `getAttribute(key, false) == true` of an
  Int is false.
- Bravek's `open` with a null argument is a NullPointerException (Kotlin's `as NPC`), with an Int a new NPC.
- The ContentAPI dialogue helpers (`pc::item_dialogue`, `dialogue`, `dialogue_lines`) fetch
  `player.dialogueInterpreter`, not the plugin's interpreter: the recorded `interpreter` call is the original's.
