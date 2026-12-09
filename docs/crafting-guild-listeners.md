# CraftingGuildListeners and TheDoorDialogues

The original CraftingGuildListeners (`content/region/asgarnia/handlers/CraftingGuildListeners.kt`), a listener port
(docs/content-porting.md, "The listener kit"), with the DialogueFile it opens, TheDoorDialogues
(`content/region/asgarnia/dialogue/TheDoorDialogues.kt`), ported to `world::content::asgarnia::crafting_guild_listeners`
and checked against their JVM corpus (`oracle/crafting-guild-listeners`, `fixtures/crafting-guild-listeners`).

## Rules for changes

- Run `cargo test -p rs09-server --test all -- suite::content_listeners::asgarnia::crafting_guild_listeners
  suite::content_registry::` and `cargo xtask crafting-guild-listeners-oracle --check` (JDK 11). Preserve the 435
  cases. A change to the listener kit reruns every listener oracle (docs/content-porting.md).
- The door's order: the player's location first (`== Location.create(2933, 3289, 0)`: the entrance tile, compared
  by x, y and z); away from it the door walks with no other read. At it: `hasLevelStat(CRAFTING, 40)` (the static
  level), then `anyInEquipment(1757, 9780, 9781)` (stopping at the first worn), then the dialogue, and only for the
  welcome the walk (`handleAutowalkDoor` after `openDialogue`). The handler answers false when the door stays shut.
- TheDoorDialogues builds `npc = NPC(805)` on every pass (`new NPC` live: an uninitialised NPC for its id and
  definition, world/live/talk.rs). Only the dialogue's handles keep it: `dialogue_dsl::Host::new_npc` makes it with
  `Live::npc_new_transient` (the start-up's root given up) and `Live::reclaim_transient_npcs` (every tick) removes the node, its rows and AI once no handle
  outside its own actor holds it (the page's next NPC replaced it, another dialogue replaced the file, or the player
  logged out: `round_logout` drops the interpreter's dialogue, which a DialogueFile refers back to; a file's
  `dialoguePlugin` back edge is weak, docs/dialogue.md, so a dropped plugin frees its file). The actor's own
  script processor holds a handle of it, so the count of those taken when it is made is what "no other handle" means.
- The tanner's "trade" is `TanningProduct.open(player, node.id)` (the shared `tanners::Host`).

## What is ported

Both registrations: `on(2647, SCENERY, "open")` (the guild door) and `on(804, NPC, "trade")` (the guild tanner).
The door from the entrance tile: Crafting 40 with a brown apron or either crafting cape worn, the Master Crafter's
"Welcome to the Guild of Master Craftsmen." and the walk through; Crafting 40 without them, "Where's your brown apron?
You can't come in here unless you're wearing one." and the player's "Err... I haven't got one."; below 40, "Sorry, only
experienced crafters are allowed in here. You must be level 40 or above to enter.". From any other tile (inside the
guild), the walk alone. Live (`live: true`), the class registers in scan.contentInterfaces order through
`Live::install_ported_listeners`.

## The corpus

435 cases (21 designed, 414 failure cases; 1,357 actions, 14,024 recorded calls): the registration; the door from
the entrance with the apron, each cape, level 99, no apron (each page), level 39 (with and without the apron); from
inside, a tile away, another plane and the default location (the door alone); the trade; options in the client's
case, unregistered options, firing before registration, the door on an NPC (the cast fails after the dialogue opened)
and on the player, a second definition.

The kit grew for it (listener builds only): `listener-stand-ins/core/api/ContentAPIDoors.kt` (hasLevelStat and
anyInEquipment as original text over the kit's recorded static level and inEquipment; handleAutowalkDoor recorded,
answering true), the listener Location's original equality (equals/hashCode on x, y, z; the three existing listener
corpora are byte-identical, their provenance regenerated for that file), the action `at` (`listener-ops/at.java`:
the player's location), and `ListenerHost::handle_autowalk_door`.

## Services

- `player.location`: `dialogue_dsl::Host::location`; the comparison is this port's `Host::location_equals`.
- `hasLevelStat`: `tutors::Host::static_level`; `anyInEquipment`: `Services::api_in_equipment` per id.
- `openDialogue(player, TheDoorDialogues(n))`: `dialogue_dsl::api::open_dialogue` with the native file.
- `handleAutowalkDoor(player, door)`: `ListenerHost::handle_autowalk_door` (live: DoorActionHandler's end location
  and autowalk over world::doors, as the thieving doors' binding).
- `TanningProduct.open(player, node.id)`: `tanners::Host::tanning_product_open` (docs/tanner-dialogues.md).

## Live

live_world `craftingguild` (coded): `guildlow` (Crafting below 40) and `guildbare` (40, no apron) get their lines and
stay outside; `guildman` (40, apron worn) is welcomed and walks into the guild; upstairs `guildtrade`'s Trade on the
tanner opens the tanning interface.

## Not covered

DoorActionHandler's walk is world::doors' corpus, not this one.
