# Ship travel (`world::ships`)

Scope: the pinned ship travel between Port Sarim, Karamja, Entrana,
Ardougne and Brimhaven and the gangplanks:

| original | here |
|---|---|
| `global/travel/ship/Ships.java` (the table, `sail`, `getDistance`) | `Ship`, `sail`, `distance` |
| `global/travel/ship/ShipTravelPulse.java` | `TravelPulse::pulse` |
| `global/travel/ship/SeamanDialoguePlugin.java` (376, 377, 378) | `Talk` with `Plugin::Seaman` |
| `region/asgarnia/portsarim/handlers/SeamanListener.kt` (every NPC's "pay-fare") | `listener(Listener::SeamanPayFare)` |
| `region/karamja/dialogue/CustomsOfficerDialogue.java` (380) | `Talk` with `Plugin::Customs` |
| `region/karamja/handlers/CustomsOfficerPlugin.java` ("option:pay-fare" of 380 and 381) | `customs_option` |
| `region/kandarin/ardougne/dialogue/CaptainBarnabyListener.kt` with `CaptainBarnabyDialogue` (4974) | `listener(BarnabyTalk / BarnabyPay)`, `file_handle(File::Barnaby)` |
| `region/asgarnia/portsarim/dialogue/MonkOfEntranaDialogue.java` (2728, 657, 2729, 2730, 658, 2731) | `Talk` with `Plugin::Monk` |
| `region/misc/entrana/handlers/EntranaListeners.kt` (the monks' "take-boat", its armour-check file) | `listener(TakeBoatHome / TakeBoatEntrana)`, `file_handle(File::EntranaRefused)` |
| `region/asgarnia/portsarim/handlers/PortsObjectPlugin.java` (the gangplanks, ladders and 2593/69) | `ports_handle` |
| each class's registration (`newInstance`, `defineListeners`, `getIds`) | `registrations(class)` |
| the classes' outside calls (interpreter, quests, diaries, containers, pulse, interfaces, ContentAPI) | `Host` |

## Rules for changes

- Run `cargo xtask ships-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::ships::`; the live binding runs live_world's
  `shipkaramja`, `shipentrana` and `shipbrimhaven`. Preserve the 327 cases
  (2387 operations).
- Keep the original's quirks:
  - SeamanDialoguePlugin's open sends "You may only use the Pay-fare option
    after completing Pirate's Treasure." for Talk-to too (any open that is
    not a paid fare with the quest complete), then the talk; the ring check
    reads the ring slot twice; the Karamja diary's first level halves the fare.
  - CustomsOfficerDialogue's rum loop (`for i < getAmount(rum); remove`)
    reads the amount again after each removal, so about half the rum goes;
    paying away from both docks (no dock within 40 tiles) takes the coins,
    sends the message and then fails on the null ship.
  - ShipTravelPulse locks for `delay + 1`, opens 299, sets varp 75 and the
    minimap state on its first call, teleports on its second (not for
    Crandor), and arrives on the call where the counter (already advanced)
    equals the delay; Crandor opens 317 and the 544 overlay instead of the
    arrival dialogue.
  - MonkOfEntranaDialogue's stage 511 sails without ending the dialogue.
  - SeamanListener's generic `on(NPC, "pay-fare")` answers before
    CustomsOfficerPlugin's definition handler, so the plugin only runs where
    the listener does not (the corpus records both).
  - EntranaListeners' file opens with no NPC argument and speaks as the
    monk's id (`NPC(npc)`, the loop variable).
  - PortsObjectPlugin's 2593 asks Dragon Slayer's stage, then the saved
    "ship" attribute; 69 and 2593 open the 563/744 dialogue keys with
    `Repository.findNPC`'s NPC (null when none).
- A new ship or port is added to the corpus first (oracle/ships/cases.py),
  then here.

## Evidence, and what it does not show

- `fixtures/ships/oracle.jsonl` (327 cases, 2387 operations) is recorded by
  `oracle/ships/generate.py` (`cargo xtask ships-oracle`): the ten classes,
  `content/data/Quests.kt` and `DialogueConst.kt` compiled unchanged over
  recording adapters (oracle/ships/adapters). The cases: every class's
  registration, the Ships table, every ship's pulse to its end, the seamen's
  talk and fare with and without the quest, the ring of charos and the
  Karamja gloves, the customs officer's every branch at Brimhaven, Karamja
  and elsewhere (rum 1 to 5, short coins, the gloves), CustomsOfficerPlugin
  with and without the quest, Captain Barnaby's talk and pay, the monks'
  talk and take-boat both ways with and without banned items, every
  PortsObjectPlugin id and option, and a Port Sarim-Karamja journey.
  `tests/ships.rs` replays every case over this module
  (`oracle/ships/native.rs`).
- What it does not establish (`scope` in the provenance): the dialogue
  interpreter, the interaction dispatch, the pulse scheduling, the teleport
  and the live world.

## Live world

`world/live/items/ships.rs` (`Live::install_ships`, at boot): the three
DialoguePlugins as native plugins of the interpreter's registry
(`ShipTalk`), the two DialogueFiles (`ShipFile`), the listeners in the
InteractionListeners registry (`ShipListener`, dispatched in items.rs),
CustomsOfficerPlugin as an NPC option handler (ported/npc_options.rs) and
PortsObjectPlugin as the scenery definitions' option handler
(`SceneryPlugin::Ports`). ShipTravelPulse runs on the player's pulse slot
(`ShipsWorld`, the content pulse chain in host.rs and milking.rs).

The host (`Sail`): the interpreter's senders, the quest repository
(Pirate's Treasure and Dragon Slayer are registered classes without a
port: their stages come from the save), the Karamja and Falador diaries,
the inventory and equipment through ContentAPI's ported bodies, the lock
(action locks), the interfaces, the minimap state, varp 75, the jingle
(the secondary MusicPacket), the teleport, ClimbActionHandler and
`ItemDefinition.canEnterEntrana` (world::entrana). Captain Barnaby's spawn
is NPC 381, which morphs into 4974 (`NPC.getShownNPC`), so its options run
4974's listeners. Refused by name: `QuestData.getDragonSlayerAttribute`
(the Crandor gangplank 2593 before Dragon Slayer is complete) and
`sendDialogues` of a morphing NPC by id.

live_world `shipkaramja`: `seakaramja` uses a seaman's Pay-fare without
Pirate's Treasure (the message, then the talk), pays 30 coins and sails to
Karamja, crosses the gangplank 2082, then the customs officer's talk
(search, "Ok.") takes 30 coins and sails him to Port Sarim; `searum`
(the quest complete, three rum) uses the officer's Pay-fare: two rum are
confiscated and he stays. `shipentrana`: `seadagger` (a bronze dagger) is
refused by Take-boat and by the monk's search; `seamonk` sails to Entrana,
crosses 2415 and takes the boat back with an Entrana monk.
`shipbrimhaven`: `seabrim` (the quest complete) sails Ardougne to
Brimhaven through Barnaby's talk, crosses 2088, sails back through the
Brimhaven customs officer's Pay-fare, crosses 2086 and is told "You don't
have enough coins." by Barnaby's Pay-fare.

Dialogue explorer: `crates/headless/explore/ships.toml` (11 targets: the
seamen with and without Pirate's Treasure and coins, the Karamja customs
officer with coins, rum and none, Captain Barnaby with and without coins,
the Port Sarim monk clean and with a dagger, the Entrana monk; 30 paths, all
ok): `RS09_EXPLORE=ships cargo test -p rs09-headless --test dialogue_explorer`.

## Not ported

- Pirate's Treasure and Dragon Slayer as quest content: the fares need
  Pirate's Treasure's stage 100 from the save, and the Crandor gangplank's
  saved "ship" attribute is refused (above). The Crandor voyage itself is
  Lady Lumbridge's (744) dialogue, not installed.
- Charter ships (`ShipCharter*`), the other ships of the table
  (Cairn Island, Port Khazard, the ship yard, Pest Control, Feldip) as
  journeys: their rows and pulses are in the corpus, but no installed
  class sails them.
