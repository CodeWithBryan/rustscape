# Summoning: creation at the obelisks, the beast of burden interface and the training room

## Rules for changes

- For pouch and scroll creation and the obelisk options
  (`world/summoning`: `creation.rs` and `data.rs`; the live binding
  `world/live/items/summoning.rs`), run `cargo test -p rs09-server --test all
  suite::summoning::`, `cargo xtask summoning-oracle --check` (JDK 11) and the
  live_world `summoning` scenario (`RS09_LIVE_SCENARIOS=summoning`); after
  touching the familiar side also the rules of docs/familiars.md. Preserve the
  1,989 cases (the first 1,904 unchanged from before the training room but
  for the registrations case; the 85 room cases are last). For `BurdenInterfacePlugin` (`world/summoning/burden.rs`, its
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
- `SummoningTrainingRoom.handle` (`world/summoning/training_room.rs`): each
  `quest.getStage(player)` is its own `Host::quest_stage` call in the
  original's order (the `questVal` ternary reads it once at stage 0, three
  times otherwise), so the recorded reads match; "close" sets 1178 to 32989
  or `2048 + questVal`; "open" below 40 is locked, at 40 takes the key unless
  "has-key" is set (then saves `4096 + questVal`) and sets 1178 again
  unsaved; 28653's "climb-down" at stage 50 stops a running cutscene
  instead of climbing; "climb-down" and "climb" answer false away from
  2927, 3444 and 2209, 5349; the search reads `hasSpaceFor` before
  `containsItem` and adds the bones only when none are held. Keep the
  refusals of `ActivityManager.start("fluffy cutscene")` and
  `CutscenePlugin.stop` by name until the activity framework is installed.
- The live world installs the classes the class scan names: the component
  plugin of 669 and 673, ObeliskHandler as `UseWithHandler` 28 on the seven
  ids, ObeliskOptionPlugin through `SceneryDefinition.setOptionHandler`, and
  decodes `CS2Mapping.forId(1186)` from the cache's archive 17 at boot.
  `SummoningPointsRechargeEvent` is dispatched; no hook of this world listens
  for it (the Fremennik diary's is not ported).
- For the combat familiar classes (`world/summoning/specials.rs`:
  `SpiritWolfNPC`, `ThornySnailNPC`, `ArcticBearNPC`, `SpiritJellyNPC`,
  `SpiritLarupiaNPC` and the six minotaurs of `MinotaurFamiliarNPC`; the
  live binding `world/live/familiars/specials.rs`), run `cargo test -p
  rs09-server --test all suite::familiar_specials::`, `cargo xtask
  familiar-specials-oracle --check` (JDK 11) and the live_world
  `familiarcombat` and `familiar` scenarios, plus the familiars rules of
  docs/familiars.md. Preserve the 373 cases. Keep each class's super
  call (ticks, pouch, cost, attack style, a beast's container size), its
  boosts in order, the `isPoisonImmune` (the snail, every minotaur) and
  `getCombatStyle` (MELEE for the steel and adamant minotaurs only)
  overrides; the order of every call in each `specialMove`; Howl's
  instanceof NPC test before the walk radius (> 20 refuses) and the
  cutscene branch before `canAttack`; `(Entity) special.getNode()` of a
  plain node is a cast failure; Slime Spray's pulse delay `2 +
  floor(distance * 0.5)` read after the projectile, `setNextAttack(4)` and
  its own hit pulse (randomize(8) only when accurate, MAGIC, graphic 1387);
  `bullRush` draws `random(maxHit)` for the hit and, except bronze and rune,
  `random(10) < 6` for the stun pulse; the arctic bear's projectile speed
  25; the jelly and larupia drain the target's static level minus 3 / 1.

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
| `SummoningTrainingRoom` (`newInstance`'s seven handler keys, `handle`) | `training_room::OPTIONS`, `training_room::handle` (`FluffyCutscene` not ported) |
| `SpiritWolfNPC`, `ThornySnailNPC`, `ArcticBearNPC`, `SpiritJellyNPC`, `SpiritLarupiaNPC`, `MinotaurFamiliarNPC` (constructors, `getIds`, overrides, `specialMove`, the pulses they submit) | `specials::Class` (`construction`, `special_move`, `pulse`) |

Every outside call is a `creation::Host` method: interfaces, run scripts,
access masks, messages, the Summoning levels, the inventory, experience,
locks, the animator and graphics, audio, `RegionManager.getObject`, the
scenery animation, the recharge event, the CS2 mapping, examine texts, the
amount prompt and the pulse manager.

## Oracle

`cargo xtask summoning-oracle --check` (oracle/summoning, JDK 11) compiles
SummoningCreator, SummoningCreationPlugin, ObeliskOptionPlugin,
SummoningPouch, SummoningScroll, BurdenInterfacePlugin, SummoningTrainingRoom, InputType, Event, Pulse, SkillPulse,
NodeUsageEvent, Plugin and Initializable unchanged over recording adapters
(the scope string in fixtures/summoning/provenance.json lists them). The
fixture holds 1,989 cases: the registrations (with the training room's
seven handler keys) and both enums constant by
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
adapters; world/familiars' own corpus covers those); and 85 training room
cases: the trapdoor opened, closed, reopened and climbed at every stage band
with and without the key or "has-key", the climbs away from their tiles and
an unknown option, the stairs, the ladder down and the body at every band
with and without a familiar, the pouch and scroll, and a running cutscene,
the cutscene's start answering false, and the search with the bones held,
one bone, no space and already searched. The cutscene classes are compiled
over adapters (ActivityManager records `activityStart`, a cutscene's `stop`
`cutsceneStop`, ClimbActionHandler `climbLadder` and `climb`) and never run.
`tests/summoning.rs` replays every operation's result, failure class and
recorded calls.

## The live world

`rs09-server --world` binds the library (`world/live/items/summoning.rs`, no
corpus of its own): "Infuse-pouch" and "Renew-points" on every obelisk whose
definition has them (`SceneryPlugin::Obelisk`, walk true, no destination
override), the buttons of 669 and 673 (`buttons.rs`), the Infuse-X prompt
(`Script::Summoning`, `talk.rs`), ObeliskHandler (handler 28, the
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

The training room is live (`SceneryPlugin::TrainingRoom`, installed by
`install_training_room` on the seven per-id keys of the definitions; the
trapdoor at 2927, 3444 is object 4039, whose varp 1178 child is 28675 or
28676): the quest stage is the save's Wolf Whistle stage, the climbs are the
global handlers' `climbLadder` and `climb`. `ActivityManager.start("fluffy
cutscene")` (the stairs at stages 10 and 50) is refused by name; nothing sets
"in-cutscene" here, so the ladder's `stop` is unreachable. The live_world
`summoning` scenario's training room part: at stage 10 the trapdoor is
locked and the stairs' cutscene is refused (the player stays downstairs); at
stage 40 "Open" takes the key and sets 1178 to 4101, "Climb-down" reaches the
obelisk cellar at 2209, 5348, the cellar ladder climbs back to 2926, 3444 and
"Close" sets 1178 to 2053. Pikkupstix and the quest are docs/wolf-whistle.md.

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

## Combat familiar special moves

`world/summoning/specials.rs` ports eleven combat familiar classes: their
constructor arguments and boosts, `getIds`, the `isPoisonImmune` and
`getCombatStyle` overrides, the `specialMove` bodies (Howl, Slime Spray,
the arctic bear's Arctic Blast, the jelly's Dissolve, the larupia's Rending
and the minotaurs' Bull Rush) and the pulses they submit (the howled NPC
running three tiles away along `Direction.getLogicalDirection`, the
snail's magic hit, the minotaurs' stun). The framework members the bodies
call (`canCombatSpecial`, `canAttack`, `sendFamiliarHit`,
`visualizeSpecialMove`, `projectile`) are `world::familiars`' and reached
through `specials::Host`.

Oracle: `cargo xtask familiar-specials-oracle --check`
(oracle/familiar-specials, JDK 11, `-XX:hashCode=2`) compiles the six
class files, `FamiliarSpecial`, `SkillBonus`, `Pulse`, `Plugin` and
`Initializable` unchanged over recording adapters (the Skills ids,
WeaponInterface's styles and `getLogicalDirection` spliced verbatim;
`Familiar` and `BurdenBeast` are adapters recording the super call and the
framework members). 373 cases: each class constructed with both ids; the
special refused, against a player, a plain node and null; against an NPC on
seven tiles around the familiar with accurate and inaccurate impacts; five
draw sequences (the minotaurs' hit and stun draws); two specials in a row;
four target levels; and for the wolf the walk radius 0/20/21/100, the
cutscene with NPC 6990 or another, with and without the wolf dialogue and
`canAttack`, and `canAttack` false on every tile. After each special the
submitted pulses run in order (a pulse with none submitted is the driver's
index failure). `tests/familiar_specials.rs` replays every operation's
value, failure class and recorded calls.

The live world (`world/live/familiars/specials.rs`) installs the eleven
classes from the class scan (`MinotaurFamiliarNPC.newInstance` defines its
six in order) and answers `specialMove` with them. Joined with it:

- the familiar combat rules: the live combat sees a familiar's NPC as
  `Kind::Familiar` (the zones as `EntityKind::Familiar`); a familiar
  victim answers `Familiar.isAttackable` (the owner's "betray" message, the
  Wilderness and multicombat checks for a player attacker, then
  `NPC.isAttackable`); a familiar attacker's `continueAttack` is
  `Familiar.continueAttack` (through the zones' `continueAttack`); its swing
  handler is `Familiar.getSwingHandler`. The framework's `combat_attack`,
  `setNextAttack`, the combat pulse's style, `SkullManager.isWilderness`,
  `NPC.isAttackable` and `NPC.getSwingHandler` are answered, so a combat
  familiar assists its owner in a multicombat zone (`Familiar.handleTickActions`).
- the special move packet: a scroll used on an NPC or player from 662
  (`executeSpecialMove(new FamiliarSpecial(target, iface, child, item))`);
  the tab's special button passes the owner.
- `sendFamiliarHit`'s pulse and the classes' pulses run on the world pulser
  (`Submitted::Familiar`); `Entity.faceTemporary(entity, reset, ticks)`
  faces `reset` afterwards (`Submitted::FaceTo`); BattleState,
  `isAccurateImpact` of the style's swing handler, `handleImpact`,
  `Projectile.magic`/`ranged` (speed by distance, or `setSpeed`), the stun
  (`ContentAPI.stun`), `Pathfinder.find(...).walk`, `RandomFunction.random`,
  `random(a, b)` and `randomize`, and the owner's special visualization.

The live_world `familiarcombat` scenario (Lumbridge chicken pen, Summoning
13, Wolf Whistle done): the wolf's Howl on a chicken uses a howl scroll
and the chicken runs; Howl from the tab's
special button (the owner as the node) is refused; the snail's Slime Spray
out of combat is refused ("Your familiar cannot fight whilst you are not in
combat.") without using a scroll; after the player attacks a chicken, Slime
Spray uses a scroll. The scrolls' experience is not checked there (the base
save has not finished the tutorial, so Skills caps it).

## Not ported

Here: `FluffyCutscene` and its `FluffyDialogue` (the wolpertinger cutscenes
of Wolf Whistle's stages 10 and 50; the activity and cutscene frameworks are
not installed in the live world, docs/activities.md), the carved evil turnip
listener, and every familiar class but the eleven of `specials` (their
specials, passives and dialogues; summoning one of their pouches answers
`Invalid familiar`). Of the eleven: the Wolf Whistle cutscene branches
(`SpiritWolfNPC`'s `init`, `startFollowing`, `call`, `getSpawnLocation` and
Howl's cutscene branch; "in-cutscene" is never set in this world: the
cutscene's `stop` and the "wolf-dial" dialogue are refused by name),
`MinotaurFamiliarNPC.fireEvent`, and a special on an item, ground item or
scenery (refused by name; no combat class takes one). The minotaurs'
`isPoisonImmune` is answered through the familiar's
`poison_immune_override`, which the live poison reads. A Java exception inside
`CreatePulse.pulse` stops the pulse as `Pulse.update` does; the exception the
original's `stop()` would then throw escapes as a binding error (it cannot
happen in this world: the object at 2209, 5344 is in the cache).
