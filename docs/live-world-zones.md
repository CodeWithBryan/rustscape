# Content zones before options (`world/live/content_zones.rs`)

Scope: `ZoneMonitor.interact(target, option)` for a **scenery**, **NPC**,
**player** or **ground item** target in `rs09-server --world`, for the
content zones the original registers at start-up. Inventory item options
are not changed by this work (see "Not covered").

## The original's order

`InteractPlugin`'s walk, delayed and default arrivals and
`InteractionListeners.run`'s movement pulse all ask
`player.getZoneMonitor().interact(node, option)` before the option's
handler or listener. `ZoneMonitor.interact` asks every zone the player is
in, in the order the player entered them, and the first `true` takes the
option; the handler then does not run. A zone answering `false` after an
effect (PhasmatysZone's bar trapdoor) lets the handler run after it.

The live world's monitors hold only ZoneBuilder.startup's zones
(`region_zones.rs`). Before this binding a player in Port Phasmatys was
never asked of PhasmatysZone, so every scenery option there went straight
to its handler (a door option to DoorManagingPlugin).

## Where the zones are: `fixtures/zone-claims` (booted original)

`oracle/zone-claims/generate.py` (`cargo xtask zone-claims-oracle
[--check]`) boots the whole unmodified server as oracle/world-trace compiles
it (the same boot as door-claims) and walks `RegionManager`'s region cache:
for each region its `regionZones` in list order, the zone's class and name,
the class that declares the `MapZone.interact(Entity, Node, Option)` the
zone object answers, and the RegionZone's borders (with plane,
zeroPlaneCheck and exceptions). Two fresh JVM runs must agree byte for byte.
On this build: 970 RegionZones over 584 regions, 68 zone classes, 31 of
which override `interact`. `world/zone_claims.txt` embeds the fixture byte
for byte (`tests/zone_claims.rs`), and `world::zone_claims::at` answers
which RegionZones of a location's region contain it, with the ported
`ZoneBorders.insideBorder` (`zones::Borders`).

The generator is not in `oracle/ci.toml`, like door-claims: it needs the
complete pinned cache and world-trace's compiled original, which CI does
not have (the manifest's own rule). CI does run `tests/zone_claims.rs`,
which pins the embedded table to the fixture byte for byte. The harness
refuses a border exception with exceptions of its own (the row format is
flat); none is recorded, and the test checks that too.

## What each override does with a scenery target (read from source)

There is **no JVM corpus** for this part: the reading of each `interact`
body is from the pinned source, and `tests/zone_claims.rs` only checks that
every recorded override has a reading. Each zone whose override can act on
a scenery target refuses those targets by name; the others answer false.

| Zone (declaring class) | Scenery reading | Live answer |
|---|---|---|
| WildernessZone, DarkZone | acts only on an NPC (Revenant) / an Item | installed; the monitor answers false |
| BountyHunterActivity, PestControlActivityPlugin | acts only on ground items / items, or only `super` | false |
| VarrockGuardSignpost's zone | counts a pickpocket of a target named like "guard", always false | a named skip (the count) for a "pickpocket" option on a "guard", then false |
| MiningCampZone | "Equip"/"Wear" (case sensitive) submit its jail pulse, false | refused for those two options, else false |
| MapClueScroll (MapCluePlugin crates) | "Search" of the zone's crate (357, 354, 354, 18506) rewards or messages | refused for "Search" of the zone's own crate |
| AlchemistZone | 10734, 10782, any target named "Cupboard" (case sensitive), and 6893-6897 unless the option is "drop" or "take" | refused, with the same option rule |
| DuelArea | true for every target without a duel session (this world has none) | every scenery refused |
| PhasmatysZone | 7434 "open"/7435 "close" swap the trapdoor then `break` (false); 5259, 5267, 5268, 9307, 9308, 5264, 5282 true | 7434/7435 **ported**; the seven ids refused |
| BrimhavenArena | 3610, 3608, 3581 | refused |
| SlayerTowerZone | 9319, 10527, 10528 | refused |
| AncientCavern | 25216, 25362 | refused |
| FremennikDungeon | 9326, 9321 | refused |
| BarrowsActivityPlugin | 6702-6712, the wrapper ids 6727/6724/6746/6743, 6714, 6733, the sarcophagi 6821/6771/6773/6822/6772/6823, the chest 6774/6775 | refused (id or wrapper id) |
| ClanWarsChallengeRoom | 28213 | refused |
| DuelArenaActivity | 3192 | refused |
| EnchantingZone / GraveyardZone / TelekineticZone | 10799-10803 / 10735, 10725-10728 / none, each with MTAZone's 10782 | refused |
| PCLanderZone | 14314, 25629, 25630 | refused |
| PuroPuroPlugin | 25016, 25029, 25019, 25018, 25020, 25021 | refused |
| GodwarsMapzone | 26439, 26384, 26303, 26293/26295/26297/26299, 26296/26300, 26286-26289, 26425-26428 | refused |
| NeitiznotZone | 21301; 5506 only on "Craft-goods" | refused (5506: only "Craft-goods") |
| RellekkaZone | 4306, 4310, 4309, 4304, 4308, 100; 2435-2438 only on "Travel" | refused (2435-2438: only "Travel") |
| WaterBirthDungeonZone | 8966, 10193, 10177, 10230, 10229 | refused |
| WaterBirthIslandZone | 8929, 8930; 2438 only on "Travel" | refused (2438: only "Travel") |
| TzhaarFightPitsPlugin | 9369, 9368 | refused |
| StrongHoldSecurityPlugin | its ladders, portals, reward chests, skeleton and the 15 doors (16043-16046, 16065-16068, 16089, 16090, 16092, 16123, 16124, 16126, 16127) | refused |
| GnomeCopterActivity | 30032, 30036 (item targets: see below) | refused |
| ChaosTunnelZone | 28779 | refused |

Where the original's branch tests the option name and falls through to
`false` for other options (Neitiznot's "Craft-goods", Rellekka's and
Waterbirth Island's "Travel", AlchemistZone's "drop"/"take"), only the
options the branch acts on are refused, with the same case-sensitive
comparison; every other option of that id reaches its handler. Branches
that answer true whatever the option (Barrows' chest, whose "Close" and
other options both answer true) or gate on player state (the Slayer
Tower's agility check, the Barrows puzzle attribute) refuse every option.
A recorded override with no reading (a class not in `RULES`) is refused
whole.

A refusal is an error from the zone check, and it leaves nothing behind:

- Legacy path (`InteractPlugin`): `legacy_interaction::arrival` catches it
  like the original's `catch (Exception e)` (logged), and the movement
  pulse returns true and ends. The arrival only reads the interaction
  lock before the zone check; it sets none. The player has already faced
  the target.
- Listener path (`InteractionListeners`): the pending arrival is taken off
  the list before `listeners::arrival` runs, and the error is logged by
  the walk host, as the original's exception reaches `Pulse.update`'s catch
  and stops the pulse. Nothing is locked.

The option's handler does not run and the player gets no message.

## The ported branch: PhasmatysZone's bar trapdoor

`case 7434` with "open" and `case 7435` with "close" (`equalsIgnoreCase`)
call `SceneryBuilder.replace(target, target.transform(other))` (clipped,
not permanent, no restore pulse) and `break` to `super.interact`, so the
zone answers false and DoorManagingPlugin's trapdoor branch still runs:
"This doesn't seem to go anywhere." (the tile 6400 north is not
teleport-permitted). The original therefore leaves the trapdoor open (7435)
after the message; the live world did not before this binding. The zone's
write of its shared `player` field on every call is not observable and
not kept.

## NPC, player and ground item targets

The same zones are asked, at the original's points:

- Legacy path (`InteractPlugin`'s walk, delayed and default arrivals):
  `WalkHost::zone` in `ground_items.rs` for a player target (the player
  option handlers), an NPC target (an NPC's InteractPlugin handler, or its
  default arrival) and a ground item (PickupPlugin). This path has no
  monitor, so the installed zones are read there too: WildernessZone takes
  an NPC whose name contains "Revenant" (refused: its combat-pulse attack
  is not run from here), DarkZone a light source's product id under the
  lowered option "drop" or "extinguish" (refused; no ground option in the
  cache is named either).
- Listener path (`InteractionListeners.run`'s movement pulse, for a
  non-instant listener only, as in the original: instant listeners such as
  AttackListener and `defineInteraction` scripts ask no zone): `zone_on` in
  `items.rs`. For an NPC or player target the installed monitor is asked
  first (`zones::Monitor::interact`, WildernessZone's Revenant attack), then
  the recorded content zones; for a ground item the recorded zones with
  the installed ones read, as on the legacy path.

What each override does with a non-scenery target, from the pinned source
(no JVM corpus):

- The overrides that test `target.getId()` (or the option) without a type
  check take an NPC or ground item whose id is listed, with the same option
  gates: SlayerTowerZone, AncientCavern, the MTA zones, DuelArenaActivity,
  PuroPuroPlugin, MiningCampZone ("Equip"/"Wear" on any target),
  NeitiznotZone (Thakkrad, NPC 5506, "Craft-goods"), RellekkaZone (the
  sailors 2435-2438 "Travel"), the two Waterbirth zones, the Stronghold of
  Security, ChaosTunnelZone, MapClueScroll ("Search" of the crate id) and
  AlchemistZone (the arena items 6893-6897 under any option but "drop" and
  "take", case sensitive, so a ground item's "Take" is taken; any target
  named "Cupboard").
- `SCENERY_ONLY`: BrimhavenArena, FremennikDungeon, BarrowsActivityPlugin,
  ClanWarsChallengeRoom, PCLanderZone, GodwarsMapzone,
  TzhaarFightPitsPlugin and GnomeCopterActivity's scenery ids answer false
  for any other kind (`instanceof Scenery`). The wrapper id is a scenery's
  only.
- PhasmatysZone: for an NPC, the ghost banker (1702) makes the zone answer
  false at once; an NPC whose lowered name contains "ghost", or named
  "velorina" (any case), or whose name contains "husband" is taken while
  the player's equipment does not contain the amulet of ghostspeak (552);
  then the id switch as for scenery. The bar trapdoor ids 7434/7435 under
  their option cast the target to a scenery: refused for another kind.
- DuelArea takes every target (no duel session in this world).
- BountyHunterActivity takes a ground item's "take" (case sensitive; the
  cache's ground option is "Take", so in practice never).
- GnomeCopterActivity takes any ground item (a GroundItem is an Item)
  while the player's "gc:flying" attribute is true; nothing in this world
  sets it (flyGnomeCopter is behind the refused scenery 30032).
- VarrockGuardSignpost's zone: an option containing "pickpocket" on a
  target whose lowered name contains "guard" is
  `GlobalStats.incrementGuardPickpockets()`, a named skip ("statistics
  database not ported", as `incrementDeathCount` is elsewhere); the zone
  answers false and the pickpocket runs. This also changes the scenery
  reading of #60, which refused it.

The amulet and "gc:flying" are read before the zones are walked
(`Facts`); the reads have no effect, so the order is not observable. A
refusal on the listener path is logged by the walk host and the listener
does not run; on the legacy path it is caught at the arrival, as for
scenery. The option's handler does not run and the player gets no message.

## Kept differences

- A zone object is identified by its class and name (`zone_claims::at`
  keeps one row per pair), where the original compares objects
  (`z.getZone() == zone.getZone()`). The fixture records no object
  identity, so two zone objects with the same class and name would be
  asked once here.
- `at` keys on the region id of the player's tile, so an instanced
  (dynamic) region, whose id is not a start-up region's, finds no zones;
  instances are not handled.
- Membership is the recorded borders at the player's location, not a
  monitor entry: the original enters a zone only when `enter` answers true,
  and keeps zones in entry order, not region list order. No ported branch
  answers true, so the order decides only which refusal is named, and a
  zone's effect before a later zone's refusal (only PhasmatysZone's swap
  could be one; no recorded zone overlaps its bar) is not made.
- Zones registered after start-up (activities, instances, dynamic regions)
  are not in the fixture and are not asked.
- On the listener path the installed zones (the monitor) are asked before
  the recorded ones for an NPC or player target; the original asks every
  zone in entry order. Only WildernessZone acts on an NPC among the
  installed zones (a Revenant), and no recorded zone overlapping the
  wilderness acts on an NPC named like one, so the order changes no answer
  here.

## Not covered

- Inventory item options (`InteractPlugin.handleItemOption`, still refused
  inside any installed zone, and the listener path's ITEM type, which is
  instant in the original and asks no zone).
- `handleUseWith`, `actionButton` and the other MapZone members of content
  zones.

## Evidence

- live_world `zonenpc` (run from `shop`): Port Phasmatys' ghost
  shopkeeper (1699) "Trade" opens no shop without the amulet of ghostspeak
  and opens the Port Phasmatys General Store with it; a bowl dropped in a
  duel arena cannot be taken back. The `shop` scenario's Lumbridge trade
  and the `items` scenario's drop and take are the same options outside
  any zone.
- `tests/zone_claims.rs` `entity_cases`: Thakkrad, the Rellekka sailors,
  Barrows' scenery-only ids, the ghosts with and without the amulet, the
  ghost banker, the Varrock guard's skip, the MTA arena items on the
  ground, a duel area's player target, Lumbridge.

- `cargo test -p rs09-server --test zone_claims`: the fixture against its
  provenance, the embedded table, a reading for every recorded override,
  and the decisions at Port Phasmatys, Lumbridge, Varrock and a duel area.
- `cargo xtask zone-claims-oracle --check` (JDK 11, cache, the compiled
  original): reproduces the fixture.
- `tests/zone_claims.rs` also has table-driven cases: inclusive corners and
  one tile outside, a plane mismatch, zeroPlaneCheck, an exception
  rectangle, the Barrows wrapper ids, the map clue crates, AlchemistZone's
  cupboards and option rule, and the "Travel"/"Craft-goods" gates.
- The live_world `gather` scenario's zone part (`RS09_LIVE_SCENARIOS=zonedoor`
  runs it alone), on the wire:
  - "Open" on 7434 at (3681, 3498): the door plugin's message, and a LocDel
    of shape 22 then a LocAdd of 7435 at the tile; "Close" on 7435: the
    message, a LocDel and a LocAdd of 7434 (restored).
  - "Open" on the trapdoor 5267 at (3653, 3519), which PhasmatysZone takes
    (legacy path): the player faces it (the arrival ran), and then no
    message, no movement and no scene update.
  - "Prospect" on the mithril rock 19012 at (3318, 9463) inside
    MiningCampZone (listener path): the zone lets it pass and
    ProspectListener answers. No listener this world installs is on a
    scenery a zone refuses, so a refusal on the listener path is covered
    only by `decide` in `tests/zone_claims.rs` (`zone_on` calls the same
    function).
  - The Lumbridge door part before it still opens, walks through and closes
    an ordinary door outside any zone, and the lock-pick part after it still
    passes.
