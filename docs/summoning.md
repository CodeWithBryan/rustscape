# Summoning: creation at the obelisks and the beast of burden interface

## Rules for changes

- For pouch and scroll creation and the obelisk options
  (`world/summoning`: `creation.rs` and `data.rs`; the live binding
  `world/live/items/summoning.rs`), run `cargo test -p rs09-server --test all
  suite::summoning::`, `cargo xtask summoning-oracle --check` (JDK 11) and the
  live_world `summoning` scenario (`RS09_LIVE_SCENARIOS=summoning`); after
  touching the familiar side also the rules of docs/familiars.md. Preserve the
  1,904 cases. For `BurdenInterfacePlugin` (`world/summoning/burden.rs`, its
  live binding in `world/live/familiars.rs`) run the same, plus the live_world
  `familiar` scenario.
- Keep the quirks the corpus pins:
  - `CreatePulse` reads `RegionManager.getObject(2209, 5344, 0)` when it is
    made, at whichever obelisk the player stands: it animates that object
    (8509 on the first reward, 8510 after, and in `stop()`); a null object
    throws inside `reward` and again inside `stop`.
  - `checkRequirements` runs at `start()` and before every `pulse()`: it
    closes the interface first, then the static level, `amount == 0`, then
    each required item; the first reward only switches the delay to 4.
  - The reward loop makes up to `amount` (Infuse 1, 5, 10, All 28, X the
    prompt's value) and stops at the first missing item; `remove(Item...)`
    is tried for every item and a failed removal adds nothing.
  - `slot > 50 ? slot - 1 : slot`; the pouch interface's slots are
    `SummoningPouch.forSlot`, the scroll interface's `SummoningScroll.forId`
    (both the first constant of the slot); "List" (opcode 166) always looks
    the slot up as a pouch, on either interface, and reads the CS2 mapping
    1186 before the pouch (a null mapping or a missing pouch throws).
  - `DOOMSPHERE_SCROLL`'s item is -1; `ObeliskHandler.IDS` holds 28278, not
    28728 (the obelisk at [2323, 9629] takes no pouch); option names are
    compared as the original receives them ("infuse-pouch", "renew-points").
  - "renew-points" compares the dynamic and static levels with `==`: a
    boosted level is set back down.
- `BurdenInterfacePlugin.handle`: no familiar or not a beast of burden
  answers false; 671 is the beast's container, every other component the
  inventory; the slot is read only inside the container's capacity; a null
  item answers true unless the button is 29 (then 155 is Withdraw-all and
  196/124/199/234 transfer a null item, 168 throws); 199 transfers the
  container's whole amount of the id; 234 (X) prompts and answers false, a
  text answer is a ClassCastException; any other opcode answers false.
- The live world installs the classes the class scan names: the component
  plugin of 669 and 673, ObeliskHandler as `UseWithHandler` 26 on the seven
  ids, ObeliskOptionPlugin through `SceneryDefinition.setOptionHandler`, and
  decodes `CS2Mapping.forId(1186)` from the cache's archive 17 at boot.
  `SummoningPointsRechargeEvent` is dispatched; no hook of this world listens
  for it (the Fremennik diary's is not ported).

## Overview

| Original | Native |
| --- | --- |
| `SummoningCreator` (`open`, `configure`, `create`, `list`, `CreatePulse`, `SummoningNode`) | `creation` (`open`, `configure`, `create`, `list`, `CreatePulse`, `SummoningNode`) |
| `SummoningCreationPlugin.handle`, `getItemAmount`, the Infuse-X lambda | `creation::handle`, `item_amount`, `input` |
| `SummoningCreationPlugin.ObeliskHandler` | `creation::obelisk_use`, `OBELISKS`, `OBELISK_ITEMS` |
| `ObeliskOptionPlugin.handle` | `creation::obelisk_option` |
| `SummoningPouch` (slot, pouch, level, create experience, items; `forSlot`, `get`) and `SummoningScroll` (`forId`, `forItemId`, `forPouch`) | `data` (the familiar members of `SummoningPouch.get` stay in `live/familiars/pouches.rs`) |
| `familiar/BurdenInterfacePlugin` (665 and 671) | `burden::handle`, `burden::input` |
| `CS2Mapping.load` | `live::items::summoning::decode_cs2` (no corpus) |

Every outside call is a `creation::Host` method: interfaces, run scripts,
access masks, messages, the Summoning levels, the inventory, experience,
locks, the animator and graphics, audio, `RegionManager.getObject`, the
scenery animation, the recharge event, the CS2 mapping, examine texts, the
amount prompt and the pulse manager.

## Oracle

`cargo xtask summoning-oracle --check` (oracle/summoning, JDK 11) compiles
SummoningCreator, SummoningCreationPlugin, ObeliskOptionPlugin,
SummoningPouch, SummoningScroll, BurdenInterfacePlugin, InputType, Event, Pulse, SkillPulse,
NodeUsageEvent, Plugin and Initializable unchanged over recording adapters
(the scope string in fixtures/summoning/provenance.json lists them). The
fixture holds 1,904 cases: the registrations and both enums constant by
constant with every slot lookup and `SummoningScroll.forPouch` of every
pouch; renew and infuse over levels; every opcode
on both interfaces around the slots; every pouch and scroll made, below its
level, short of one item and with nothing; the amounts against what is held;
Infuse-X and Transform-X with numbers and strings; the missing or other
object at 2209, 5344; the world changing under a running pulse; and "List"
over a mapping, a missing key, a null mapping and a null map; and
BurdenInterfacePlugin with no familiar, a plain one and a beast of burden,
every opcode on 665, 671 and others with buttons 0, 28 and 29 around the
slots, and Store-X / Withdraw-X with numbers and strings (the familiar,
the containers and BurdenBeast's `transfer` and `withdrawAll` are
adapters; world/familiars' own corpus covers those).
`tests/summoning.rs` replays every operation's result, failure class and
recorded calls.

## The live world

`rs09-server --world` binds the library (`world/live/items/summoning.rs`, no
corpus of its own): "Infuse-pouch" and "Renew-points" on every obelisk whose
definition has them (`SceneryPlugin::Obelisk`, walk true, no destination
override), the buttons of 669 and 673 (`buttons.rs`), the Infuse-X prompt
(`Script::Summoning`, `talk.rs`), ObeliskHandler (handler 26, the
two-argument MovementPulse), CreatePulse on the player's pulse manager with
`setDelay(4)` copied to the pulse object and `stop()` also when the manager
stops it, the obelisk animation as an AnimateObjectUpdateFlag on the chunk of
the object at 2209, 5344 (the shared `Live::flag_scenery_animation`), and
`InterfaceManager.close()` inside an amount prompt's handler removing the
`runscript` attribute (the interface context's `remove_runscript`, which this
world did not answer before). The live_world `summoning` scenario renews
points, infuses two spirit wolf pouches with Infuse-5, transforms one into
ten howl scrolls with a pouch used on the obelisk, and is refused by Infuse-X
without the items and by the thorny snail's level. With Wolf Whistle done in
its save it then summons from the made pouches through the familiar port
(docs/familiars.md): the thorny snail pouch is refused by its level ("You need
a Summoning level of 13 to summon this familiar."), the made spirit wolf
pouch summons NPC 6829 and spends one point (10 to 9), and Renew-points
refills it.

Charm drops are not part of this area: the drop tables' charm sections
(`NPCDropTable` charm drops, 183 of the 444 tables in `drop_tables.json`) are
ported and live with the drop tables (docs/drop-tables.md) and NPC death
(docs/npc-death.md).

The beast of burden interface is live (`world/live/familiars.rs`): "Store"
and "Withdraw" on a beast of burden run `BurdenBeast.openInterface` (671 with
its close event, the 665 store tab, the keyed `generateItems` of both grids,
the container refresh), `BurdenInterfacePlugin` is the component plugin of
665 and 671 with its X prompt, and `isAllowed` reads the item definitions
(value, tradeable, `BANKABLE`, the name). `SummoningScroll.forPouch` answers
the familiar framework, so a special move's checks (special points, the
scroll held, the distance) run; the familiar classes' `specialMove` bodies
are still refused by name. The live_world `familiar` scenario stores a log
and 40 coins (Store-1, Store-X) in a thorny snail, withdraws them (Withdraw-1,
Withdraw-all), is refused the tab's special move without a scroll and
dismisses the snail with the interface open.

## Not ported

Here: the summoning training room (`SummoningTrainingRoom`), the carved evil
turnip listener, Pikkupstix and the Wolf Whistle quest, and the
familiar classes' special move bodies (`SpiritWolfNPC` and `ThornySnailNPC`
are the only classes installed; docs/familiars.md lists what of the
familiars runs). A Java exception inside
`CreatePulse.pulse` stops the pulse as `Pulse.update` does; the exception the
original's `stop()` would then throw escapes as a binding error (it cannot
happen in this world: the object at 2209, 5344 is in the cache).
