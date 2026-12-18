# Region access handlers (`world::region_access`)

Scope: the pinned `content/region/asgarnia/taverley/handlers/TaverlyDungeonPlugin.java` and
`ArmourSuitNPC.java` (the suits-of-armour gate), and
`content/region/kandarin/gnomestronghold/handlers/GnomeStrongholdPlugin.java` and
`GnomeStrongholdLadderListener.kt` (the Gnome Stronghold's main gate, the Grand Tree's doors, the rocks and the
ladder at 2408,3435), `content/region/wilderness/handlers/WildernessDitchPlugin.java` and
`WildernessInterfacePlugin.java` (the ditch 23271 and the warning interface 382), and
`content/region/misc/keldagrim/handlers/KeldagrimPlugin.kt`'s `KeldagrimOptionHandlers` (the Keldagrim tunnel's
entrance and exit), and `content/region/desert/handlers/ShantayPassPlugin.java` (with its `ShantayComponentPlugin`)
and `ShantayOptionPlugin.java` (the Shantay Pass), and `content/region/desert/dialogue/ShantayDialogue.java` and
`ShantayGuard.java` (Shantay's and the guards' talk, the pass sale, the jail and its fine), and Keldagrim's
`KeldagrimListeners.kt` (the doorways 23286/23287), KeldagrimPlugin.kt's `GETrapdoorDialogue` and
`KeldagrimCartMethods.kt` (the cart rides `TravelToKeldagrimPulse` and `TravelFromKeldagrimPulse`), and
`content/region/misc/keldagrim/dialogue/CartConductorDialogue.kt` (the three cart conductors),
`content/region/misc/keldagrim/dialogue/DwarvenBoatmanDialogue.kt` (the two boatmen and their travel pulses), and
`content/region/desert/dialogue/RugMerchantDialogue.java` (the rug merchants, their "travel" option and the magic
carpet ride): their handlers, the keys `newInstance` puts on definitions, `getDestination`, their pulses.

| original | here |
|---|---|
| each class's `newInstance` (`SceneryDefinition.forId(id).getHandlers().put(key, this)`) | `Class::keys` |
| `TaverlyDungeonPlugin.handle` | `taverly_gate` (through `handle`) |
| `ArmourSuitNPC.init`, its `Pulse(50, this)` body, `clear` | `suit_init`, `suit_pulse`, `suit_clear` |
| `GnomeStrongholdPlugin.handle` (`openGates`, `openTreeDoor`, the rocks) | `gnome_handle` (through `handle`) |
| its two anonymous pulses (the charge back to 1000) | `charge_pulse` |
| `getDestination` (OptionHandler's null for TaverlyDungeonPlugin) | `destination` |
| `GnomeStrongholdLadderListener.handle`, its MovementPulse's `pulse` | `ladder_is_this`, `ladder_handle`, `ladder_pulse` |
| `WildernessDitchPlugin.handle`, `handleDitch`, its MovementPulse's `pulse` | `ditch_handle`, `ditch_jump` |
| `WildernessInterfacePlugin.handle` (382), `handleDitch`, `handleGate` | `warning_button`, `warning_ditch` |
| `KeldagrimOptionHandlers.handle` | `keldagrim_handle` |
| `ShantayPassPlugin.handle`, `getDestination`; `ShantayComponentPlugin.handle` (565) | `shantay_handle`, `destination`; `shantay_button` |
| `ShantayOptionPlugin.handle` (Shantay's "buy-pass") | `shantay_buy_pass` |
| `KeldagrimListeners.defineListeners` and its two lambdas | `keldagrim::DOORWAYS`, `enter` |
| `GETrapdoorDialogue` `getIds`, `open`, `handle` | `keldagrim::trapdoor_ids`, `trapdoor_open`, `trapdoor_handle` |
| `KeldagrimCartMethods.goToKeldagrim`, `leaveKeldagrimTo`; the two pulses' `pulse()` | `keldagrim::go_to_keldagrim`, `leave_keldagrim_to`; `ride_pulse` |
| `ShantayDialogue`/`ShantayGuard` `open`, `handle`, `getIds`; their pulses; `ShantayGuard.handleShantayPass` | `dialogues::open`, `handle`, `Which::ids`; `jail_pulse`, `pass_pulse`; `handle_shantay_pass` |
| `CartConductorDialogue` `getIds`, `open`, `handle`, `purchaseTrip`, its `npc(..)` | `keldagrim::conductor_ids`, `conductor_open`, `conductor_handle`, `purchase_trip`, `conductor_npc` |
| `DwarvenBoatmanForthDialogue`/`DwarvenBoatmanBackDialogue` `getIds`, `handle`; `TravelForthPulse`/`TravelBackPulse` `pulse()` | `boatman::forth_ids`, `back_ids`, `forth_handle`, `back_handle`; `boat_pulse` |
| `RugMerchantDialogue` `getIds`, `open`, `handle` (`handleDefault`, `sendOptions`), `getDestination`; `RugMerchantPlugin.handle`; `RugDestination` with `travel`, its pulse's `pulse()` and `stop()`, the logout listener | `rug::ids`, `open`, `handle`, `destinations`; `travel_option`; `Dest`, `travel`, `carpet_pulse`, `carpet_stop`, `logout` |

## Rules for changes

- Run `cargo xtask region-access-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::region_access::`; the live binding runs live_world's `gnomestronghold`, `wildernessditch`, `keldagrim`, `shantaypass`,
  `shantaydialogue`, `keldagrimcart`, `rugmerchant`, `keldconductor` and `keldboatman` scenarios and the `druidic_ritual` quest scenario (which walks through the Taverley gate). Preserve the 444 cases
  (2990 operations).
- Keep the original's quirks: TaverlyDungeonPlugin answers false for ids other than 2143/2144; from the west with
  `spawned_suits` unset it recreates only the suits that are gone (none recreated: it walks through instead), each
  `NPC.create(453, spot)` stored, `init()` (ArmourSuitNPC's: `setRespawn(false)`, its 50-tick pulse), then the
  attack, then the scenery at the spot removed if there is one; the attribute and message once after the loop. The
  suit's pulse clears it only when it is neither attacking nor in combat; `clear` puts 818 back at its spawn with
  rotation 1.
- GnomeStrongholdPlugin: the gate and the tree doors guard on the clicked scenery's charge (0 for the gate, 88 for a
  tree door) and give it back after 4 ticks; the gate's walk end is chosen by the player's y against the gate's
  (strictly greater: the north tile 2461,3382 is the end, else 2461,3385), its destination by strictly less; the
  tree door walks two tiles by `y <= 3491`; the rocks check Agility 37 only after choosing the direction (the
  refusal message says "climb down" either way); ForceMovement south with the climb or descend animation, path
  speed 13, then the RESET end animation.
- WildernessDitchPlugin: `getDistance` ignores the plane; closer than 3 jumps at once, else a MovementPulse (STANDARD)
  whose `pulse()` jumps. The jump faces the ditch, sets `wildy_ditch` to the scenery, then reads it back and removes
  it; the rotation's parity picks the axis, `y <= ditch y` (or `x > ditch x`) the side; start and end are on plane 0
  whatever the player's plane; ForceMovement.run(start, end, 6132, 20) with the end animation cleared, then
  JUMP2 (2462) with delay 30. The warning interface (382) is never opened by the ditch (the original's warning is
  commented out); its handle closes the interface first, answers true for every button and only button 18 jumps the
  kept ditch, else walks through the kept `wildy_gate` (handleAutowalkDoor). handleBotDitch is not ported (bots).
- KeldagrimOptionHandlers answers true for every id and option, does nothing for the climb options it registers on
  9084 and 9138 (those ladders do nothing), teleports with 5973/5998 "go-through" and 5014 "enter", and opens
  GETrapdoorDialogue (22381232) on 28094 "open".
- ShantayPassPlugin answers true for every option. "open" opens the bank on the chest 2693; on any other id it reads
  `shantay-jail` twice (removed between when set and the player's x is over 3299): unset, ContentAPI handleDoor;
  set, ShantayDialogue (836) opened with `(null, true)`. "bribe" opens ShantayGuard (838) with the NPC. "look-at" is
  the four red warning lines. "go-through" south of y 3117 sends "You go through the gate." and walks two tiles north
  (AgilityHandler.walk, course 0, no animation, no experience); from y 3117 it opens 565. "quick-pass" north of
  3116 needs the pass (`inInventory`, else the guard's sendNPCDialogue) and removes it, then the message; from 3116 or
  south it moves without a check. Both then forceMove two tiles (north of 3116: south) with startArrive 0, destArrive
  `ticksToCycles(2)` = 60 and the default animation 819. getDestination: 35543/35544 one tile west, 35542 one tile
  east, on the player's side (north only when strictly north); none for 35400 and the rest.
- ShantayComponentPlugin (565): button 17 closes, then without the pass the guard's three lines (sendDialogues 838,
  no expression), with it ShantayGuard opened with `(null, true)`; button 18 closes and postpones; any other button
  does nothing. All true.
- ShantayOptionPlugin: removes five coins (the whole Item: four coins are not enough), then adds the pass and the
  item message; else the player's "Sorry, I don't seem to have enough money.".
- ShantayDialogue: `open` with two arguments (the jail door's `(null, true)`) sends "Shantay saunters over to talk
  with you." and asks the fine (stage 703); the NPC is taken only from an NPC first argument. The pass sale (stage 40)
  ends when the player has fewer than five coins, else removes them, adds the pass and the item message. The outlaw
  answer (702) messages, closes, `lock(10)`, then a 3-tick pulse with the player as its node sets
  `/save:shantay-jail`, teleports to 3298,3123 and asks the fine (stage 703 on the plugin). Paying at 705 removes
  `shantay-jail` (the unsaved key: the saved one stays); paying at 821 removes nothing; refusing twice (805) removes
  it and teleports to Port Sarim's prison 3018,3188. "Can I see what you have to sell" ends, then `npc.openShop`
  (a null NPC throws). Unknown stages and buttons do nothing and answer true.
- ShantayGuard: two arguments ask for the pass (stage 13); 837, or no NPC, gets the "Go talk to Shantay" lines; 838
  greets. Without the pass at 11 the lines go through `Repository.findNPC(838)` (null when it is not spawned). At 15
  the pass is removed, the player walked to 3303,3117 (`y < 3304`: always, at the gate) and locked, and a 1-tick
  pulse unlocks and runs handleShantayPass (AgilityHandler walk two tiles by `y > 3116`) once the player stands
  there; `end()` either way.
- KeldagrimListeners: each lambda teleports to its fixed tile (23287 to 2435,5535; 23286 to 2941,10179) and answers
  true. GETrapdoorDialogue reads `keldagrim-visited` (false when unset): visited, the options "Travel to Keldagrim" /
  "Nevermind." (stage 10), else the plain line (stage 0, ended by any button). Its handle never changes the stage:
  at 10 button 1 rides then ends, 2 ends, any other button does nothing. goToKeldagrim and leaveKeldagrimTo do
  nothing without `hasRequirement(THE_GIANT_DWARF)` (message on); goToKeldagrim makes the cart `NPC(1544)` before
  submitting its pulse. The pulses are `Pulse()` (delay 1, no node check), counted from 0: the ride to Keldagrim
  locks and opens 115 at 0, rides (`rideCart(true)` first) and teleports to 2942,10175 at 3, walks to 2915,10175 at
  5, swaps 115 for 170 at 7, at 19 closes 170, unlocks, stops riding, puts the cart at the player facing west,
  `init()`s it and teleports the player a tile north, and clears the cart and stops at 33. The ride out locks and
  opens 170 at 0, teleports to 2911,10171 then rides at 4, walks to 2936,10171 at 5, closes and reopens 170 at 6,
  opens 120 at 14, resets the walk, teleports to the destination and stops riding at 21, swaps 120 for 170 at 23,
  unlocks and closes 170 and stops at 25.
- CartConductorDialogue: `open` reads `args[0] as NPC` (none: AIOOBE; null: NPE), then `keldagrim-visited`, then the
  player's "I'd like to use your cart, please."; the stage by the NPC: 2180/2181 go to 100/200 when visited, else 0
  ("only take people who have been there before", then 1000 ends); 2182 to 300; any other NPC keeps 0. Its `npc(..)`
  is `npc(OLD_NORMAL, ..)`. At 102/202 button 1 ends first, then purchaseTrip (containsItem of the whole fare, then
  remove and goToKeldagrim, else the plain "You can not afford that."), button 2 ends, others do nothing and the
  stage stays. At 302 buttons 1-3 call leaveKeldagrimTo (the Grand Exchange 3140,3507, White Wolf Mountain
  2875,9871, Ice Mountain 2997,9837) and then end; any other button does nothing.
- DwarvenBoatmanDialogue: both keep DialoguePlugin's own `open` (the active topics cleared, `args[0]` as the NPC: none
  throws AIOOBE and null an NPE at the warning's `getClass()`, then the interpreter's `handle(0, 0)`, so stage 0 runs
  at once and the dialogue opens at stage 1). The Forth handle re-reads `/save:keldagrim-visited` on every call (the
  attribute read stripped). Not visited: 0-6 alternate npcl/playerl (the player's line at 1 is the username and a
  period), 7 shows the topics ("That's a deal!" to 8, "I prefer the mines to the city." to 15); a Continue on the
  topics (button below 2) runs stage 7 again and appends both topics again, so a later topic button counts over the
  longer list. 10 hides 228's child 6, shows child 9 and sends "(Not Done) Start The Giant Dwarf quest?" Yes/No; 11
  takes buttons 1 (to 12) and 2 (to 14), others do nothing; 13 ends first, then submits TravelForthPulse; 14 and 15
  set END_DIALOGUE, whose next handle closes. Visited: 0 greets by name, 1 the topics (to 2 or 3), 2 ends and
  submits the pulse, 3 (OLD_NORMAL) ends. Back: 0, 1 the topics, 2 ends and submits TravelBackPulse, 3-5 the
  "slight accident" lines, END. The pulses (Pulse(1), no node check): counter 0 lock(10) and opens 120, 3 teleports
  (Forth 2892,10225, Back 2838,10127), 4 closes and opens 170, 6 unlocks, closes, Forth sets
  `/save:keldagrim-visited` true, and answers true.
- RugMerchantDialogue: `open` reads `args[0]` as the NPC (none throws AIOOBE, a null NPC throws at `getId()`); with
  two arguments or more (RugMerchantPlugin's "travel" opens it with `(npc, true, true)`) it sends the destinations and
  sets stage 11, so a single destination's "Travel back to X?" (sendOptions' stage 8) is overwritten and its Continue
  flies at once; stages 8 and 9 are unreachable. Stage 10 does the same. Stage 11: fewer than 200 coins, the fare
  line (stage 20); else `end()` first, then the destination (`options[buttonId - 1]` with more than one: a button out
  of range throws after the end), hasRequirement only for Uzer (The Golem), Bedabin Camp (The Tourist Trap) and
  Sophanem (Icthlarin's Little Helper), then the weapon slot (the colorized message, coins kept), then the coins
  removed and `travel`. `travel` locks, sets varp 499 to 0, disables impacts until tick + 200, removes tabs 0-13,
  puts the carpet 5614 in the weapon slot, hides 548:69, plays 1196 and jingle 132, registers "magic-carpet" (the
  carpet out of the equipment at logout) and submits `Pulse(1, player)`. The pulse counts from 1: 1 faces the
  merchant's launch tile (to Shantay Pass and South Pollnivneach the route becomes the merchant's waypoints reversed
  plus the destination), 2 walks there (AgilityHandler.walk), 3 faces the destination, 4 sets varp 499 to 1, 200
  does nothing; any other count walks (infiniteRun) to the next waypoint when the player stands on the previous one
  (or at the first), and past the last jumps the count to 900; 901 lands (weapon slot cleared, tabs restored,
  548:69 shown, impacts on, unlock, animation -1, varp 0, 1195, the listener cleared), 902 moves a step and ends;
  `stop()` unlocks.
- GnomeStrongholdLadderListener answers only for 1747 at 2408,3435,0 and 1746 at 2408,3435,1; any other 1747/1746
  answers false so the ladder's option handler runs. A locked player (interaction, then movement) is refused with
  true.

## Evidence, and what it does not show

- `fixtures/region-access/oracle.jsonl` (256 cases, 1144 operations) is recorded by
  `oracle/region-access/generate.py` (`cargo xtask region-access-oracle`): the four classes and the core's `Pulse`
  compiled unchanged over recording adapters (the definitions' handler map, AbstractNPC's mapping, NPC create,
  init, clear, setRespawn, the combat pulse's attack and isAttacking, the pulser's submit, handleAutowalkDoor,
  RegionManager.getObject, SceneryBuilder, Scenery's charge, Skills.hasLevel, ForceMovement.run,
  AgilityHandler.walk, Pathfinder.find with Path.walk, PluginInteraction and its manager, MovementPulse's
  constructor, PulseManager.run with its PulseType, ActionLocks, faceLocation, ClimbActionHandler.climb,
  ComponentDefinition.put, InterfaceManager.close, playAudio, Location.getDistance, Properties.setTeleportLocation
  and DialogueInterpreter.open). The scenery attributes `wildy_ditch` and `wildy_gate` are declared by an
  `attribute` op where content outside the corpus would set them; GETrapdoorDialogue and BlastFurnaceDoorDialogue
  compile against shape-only adapters and are not driven. ShantayPassPlugin and ShantayOptionPlugin are compiled
  unchanged with FacialExpression, TickUtils and core.api.Container; NPCDefinition's handler map,
  `ComponentDefinition.forId().setPlugin`, the inventory (over the case's declared items), the bank's open, the
  interpreter's open, sendDialogue, sendDialogues and sendItemMessage, InterfaceManager.open and ContentAPI's
  handleDoor, sendMessage, sendNPCDialogue and forceMove are recording adapters (inInventory and removeItem keep
  their bodies). An NPC option is driven by `npcHandle`. ShantayDialogue and ShantayGuard are compiled unchanged over
  DialoguePlugin (its `end`, `close` and `player` recorded), the interpreter's sendOptions, Player's lock/unlock,
  NPC.openShop and `Repository.findNPC` (the case's spawned NPCs); the `dialogue` and `talk` ops drive `open` and
  `handle` as the interpreter does, and their pulses run through the pulse op. GETrapdoorDialogue is driven the same
  way; KeldagrimListeners (`listen`, `listener`: InteractionListener.on recorded with its handler kept) and
  KeldagrimCartMethods (`cart`, then the pulse op tick by tick) are compiled unchanged over recording
  hasRequirement (the case's `requirement` flag), NPC(id) with its location, direction, init and clear,
  Appearance.rideCart, WalkingQueue.reset/addPath and InterfaceManager.open/close(Component).
  DwarvenBoatmanDialogue is compiled unchanged with DialUtils.kt, DialogueTopic.kt and DialogueConst.kt: `dialogue`
  runs DialoguePlugin's own open (adapter body is the original's), and `choose` runs the interpreter's handle with the
  original's body for a plugin without a file (the chatbox-buttonid attribute and the selection event are not
  covered); its result is the plugin's stage and the active topics' count.
  CartConductorDialogue is compiled unchanged and driven the same way; the interpreter's sendDialogues returns a
  component (never null), as the original's does, since the Kotlin override returns it as a non-null Component.
  RugMerchantDialogue is compiled unchanged with Globals.kt (colorize): the `init` op runs ClassScanner's dialogue
  branch (DialogueInterpreter.add recorded, the RugMerchantPlugin it defines driven by `npcHandle`), `dialogue` and
  `talk` as above, the carpet pulse by `pulse`, `stop` and `logout`, over recording setVarp, playJingle,
  register/clearLogoutListener, removeItem (equipment), GameWorld.getTicks, setDisabledTicks, removeTabs/restoreTabs,
  the equipment's get/replace/remove, sendInterfaceConfig, animate, moveStep and AgilityHandler.walk's infiniteRun
  overload. `tests/region_access.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): option dispatch, the door walk, NPC spawning, combat,
  pulse scheduling (the delay and node checks), forced movement, path walking, the ladder's walk to its approach
  tile, and scenery changes in a world.

## Live world

`world/live/items/region_access.rs`: at boot, when scan.initializable names the class, its handler on each key (a
handler on a definition wins over the door claims' refusal and the default door handler); ArmourSuitNPC's overrides
when the scan names it (the suits are runtime NPCs, their `clear` is reached through `Live::npc_clear`); the gate
and tree door pulses are world pulses; GnomeStrongholdLadderListener as PluginInteractionManager's OBJECT plugin
step (`scenery_plugin` in live/scenery.rs): false at once for any other 1747/1746 (before, every 1747/1746 ladder
in the world was refused by name), its handle for the two ladders with the whole world, the MovementPulse as a
location motion to the approach tile. WildernessDitchPlugin's "cross" handler on 23271, its MovementPulse as an
option motion to the ditch whose arrival (`Pending::Ditch`) jumps (ForceMovement.run with speed 20 over the live
ForceMovement pulse, its end animation cleared; the JUMP2 sound), the scenery attributes `wildy_ditch`/`wildy_gate`
kept per player in `AccessWorld::scenery_attributes`; WildernessInterfacePlugin on component 382 (live/buttons.rs).
KeldagrimOptionHandlers' keys; its teleports set `teleportLocation`; the GE trapdoor 28094 "open"
opens GETrapdoorDialogue, a native dialogue plugin (`TrapdoorTalk`) when the scan names it. KeldagrimListeners'
two lambdas go in the InteractionListeners registry (`define_keldagrim_listeners`, from scan.contentInterfaces).
The cart rides are world pulses with no node check (as `Pulse()`); hasRequirement is the live quest API's, the
cart NPC a transient NPC placed and `init()`ed at 19 and cleared at 33, rideCart the live appearance's, the walk the
live walking queue. A ride whose player has left stops (clearing a cart already put down), where the original's
goes on with the logged-out player. ShantayPassPlugin's scenery
keys, its "bribe" and ShantayOptionPlugin's "buy-pass" as NPC definition handlers (super::super::ported::npc_options),
ShantayComponentPlugin on 565 (live/buttons.rs); the bank is the live bank, handleDoor the door binding, forceMove the
live ContentAPI forceMove, the dialogues the live interpreter. ShantayDialogue and ShantayGuard are native dialogue
plugins (`ShantayTalk`) registered for 836 and 837/838 when the scan names them: lock and unlock are the player's
locks, openShop the NPC's shop, findNPC the live NPC table, the jail and pass pulses player pulses (stopped when the
player leaves).

live_world `wildernessditch`: `ditchfar` clicks the ditch at 3087,3521 from two tiles south (the option's walk up to
the ditch, then the jump to 3087,3523) and back from the north (to 3087,3520). The handler's own MovementPulse (three
tiles or more away) is not reached live: the option walk (isWalk) brings the player next to the ditch first, as in
the original. live_world `keldagrim`:
`keldtunnel` goes through 5973 (to 2838,10125), back through 5998 (to 2780,10161) and out through 5014 (to
2730,3713). live_world `shantaypass`: `shantay` buys a pass from Shantay (five coins), reads the gate 35544,
hands the pass over by "quick-pass" from the north (walked to 3305,3117, forced to 3305,3115), goes back through
from the south (walked to 3305,3117), opens the warning 565 by "go-through" from the north and stays out (button 18),
and is refused "quick-pass" without a pass. live_world `shantaydialogue`: `shantaytalk` buys a pass in Shantay's
talk, then answers "What is this place?" as an outlaw, is jailed at 3298,3123 and pays the fine; `shantayguard`
is sent to Shantay by the gate guard 837, then hands the pass to the desert guard 838 and is walked to 3303,3117 and
through to 3303,3115. live_world `keldagrimcart`: `keldoor` goes through 23287 (to 2435,5535) and back through
23286 (to 2941,10179); `keldnew` opens the GE trapdoor without having visited Keldagrim; `keldlow` (visited, below
The Giant Dwarf's requirement levels) is refused with hasRequirement's message; `keldcart` (visited, Crafting 12,
Firemaking 16, Magic 33, Thieving 14 and five quest points: The Giant Dwarf is not a registered quest, so its
requirements are what hasRequirement asks) takes "Travel to Keldagrim" and rides the cart (fade 115) to the station, put down at y 10176.
CartConductorDialogue is a native dialogue plugin (`ConductorTalk`) registered for 2180-2182 when the scan names it;
its rides are KeldagrimCartMethods' above. live_world `keldconductor`: `condnew` (not visited) is refused by 2180;
`condpoor` (50 coins) cannot afford 2181's 100; `condice` (visited, The Giant Dwarf's requirements, 150 coins) pays
2180 and rides into Keldagrim; `condout` asks 2182 for the Grand Exchange and rides out to 3140,3507.
The boatmen are native dialogue plugins (`BoatTalk`) registered for 2205 and 2206 when the scan names them; npcl,
playerl and showTopics are the dialogue library's, and the interpreter's topic selection sets the stage the handle
reads. The travel pulses are world pulses without a node check; one whose player has left ends (the original runs on
over the logged-out player, whose save is already written, so keldagrim-visited is lost either way). live_world
`keldboatman`: `boatno` declines at the mines; `boatnew` (not visited) takes the deal and the Giant Dwarf "Yes", is
ferried to 2892,10225, rides back with 2206 to 2838,10127 and is then greeted by 2205 as a visitor.
RugMerchantDialogue is a native dialogue plugin (`RugTalk`) registered for its seven ids when the scan names it, its
RugMerchantPlugin's "travel" a content NPC handler (super::super::ported::npc_options); the carpet pulse is a player
pulse (stop() unlocks after the landing; a player who left ends it), the "magic-carpet" listener runs in the logout
chain (`Live::carpet_logout_listener`), AgilityHandler.walk is world::agility's, hasRequirement the live quest API's.
live_world `rugmerchant`: `rugpoor` (150 coins) is asked for 200; `rugsword` (a bronze sword wielded) takes "Travel"
and is refused by the red unequip message; `rugfly` talks the Shantay Pass merchant 2291 through to North
Pollnivneach: the fare paid, the carpet in the weapon slot, the waypoints flown, put down a step from 3349,3003
without the carpet.

live_world `gnomestronghold` (tests/live_world/region_access.rs): `gnomegate` walks up to gate 190 from the south
and is walked through and back; `gnometree` through the Grand Tree's door 1967 and back; `gnomelow` (Agility 36) is
refused at the rocks; `gnomerock` (Agility 37) climbs 9316 up and 9317 down; `gnomeladder` climbs 1747 up and 1746
down at 2408,3435.

Taverley: in this cache the gate in front of the Cauldron of Thunder is 31841/31844 (DoorManagingPlugin's double
door) with suits 32292 beside it; 2143/2144 and the suit scenery 818 are in no region the start-up world loads near
the cauldron, so TaverlyDungeonPlugin's handler is installed but no live check reaches it (in the original too the
suits never come to life there). The `druidic_ritual` scenario walks from the dungeon ladder through 31841.

## Not ported

- The wilderness warning interface 382 is never opened by any ported content (the ditch's warning is commented out
  in the original; the gates that set `wildy_gate` are not ported), so its live binding is reached by no live check.
  `handleBotDitch` (bots) is not ported.
- The Shantay Pass's other content: the desert heat is DesertZone (docs/desert-zone.md); the rug merchants are RugMerchantDialogue (above; the quest
  checks for Uzer, Bedabin Camp and Sophanem are the live hasRequirement's, not driven by a live check). The jail door
  itself is ShantayPassPlugin's (above); the saved `shantay-jail` is never cleared by paying at stage 705, as in the
  original.
- The rest of Keldagrim's NPCs and dialogues are not ported here (CartConductorDialogue and DwarvenBoatmanDialogue
  are, above). The Giant Dwarf quest the boatman's options name is not ported. The trapdoor is scenery, so the dialogue explorer (NPC targets) does not walk it;
  `keldagrimcart` does.

Nothing else of Taverley Dungeon or the Gnome Stronghold: the agility course is world::agility's
(docs/agility.md), the Gnome Stronghold's NPCs and dialogues are elsewhere or not ported.
