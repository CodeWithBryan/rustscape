# Magic spell framework

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For the spell framework (world/spells: Runes, CombinationRune, MagicStaff,
  SpellUtils.hasRunes, MagicSpell/CombatSpell/DefaultCombatSpell, SpellType,
  SpellBookManager, SpellBlocks, WeaponInterface's autocast members and the
  53 combat spell registrations), run `cargo test -p rs09-server --test all
  suite::spells::` and `cargo xtask spells-oracle --check` with Python/JDK 11, plus
  the combat_swing, combat_pulse and prayer suites and their oracles.
  Preserve the 8,600 cases. Keep hasRunes' JDK HashMap walk (resizes
  included), combination runes first in declaration order with zero-usage
  entries, the stale spell:runes attribute, the staff-of-light draw before
  any rune check, the autocast-staff check against the autocast spell, the
  binding delay through Player.sendMessage, every repeated location/weapon/
  god-cast/NPC-id read, the God spells' three failure sounds and delay-0
  impact sound, Crumble undead's null NPC and the double requirement checks
  of Teleblock and the miasmic spells. Spell objects are host-owned values
  (spell_id and DefaultCombatSpell's projectile mutate); every outside call
  is a required service with no default. spells::combat answers the combat
  slices' spell services and is replayed against the same corpus; no corpus
  runs the real MagicSwingHandler with these spells. fireEffect of the nine
  classes with an effect is spells::effects (its own Effects services, the
  combat host's spell_fire_effect answers through it): ported from the
  pinned classes with NO JVM corpus, so run `cargo test -p rs09-server --test
  all suite::spell_effects::` (a recording host) and, with the cache,
  `--test all suite::live_spell_effects::`; do not cite it as differential evidence.
  Keep the impling's -2 before the splash return, Bind's -2 only for BIND,
  the binding ticks read from the state's spell (9/17/25) and entangleDelay
  = tick + ticks + 2, the god spells' drain whatever the hit, Teleblock's
  second timer query and its cast of the caster, the ice ticks
  `(ordinal - 4) * 8` with frozen marked only for a Barrage, Blood's
  `hit / 4`, Shadow's truncated tenth and Miasmic's `(spellId - 15) * 20`
  whatever the hit. The live world installs the library for every
  registered combat spell (world/live/magic.rs); the non-combat
  MagicSpell plugins run there through spells::plugins
  (world/live/magic_plugins.rs, AncientTeleportPlugin's nine
  teleports included; live_world `ancientteleports`), TeleotherSpells
  too (live_world `teleother`; keep its checks' order: the player
  target, the zone check, active/teleblocked/interface open, the
  Wilderness-and-in-combat answer of `true` with no runes taken, accept
  aid, then the requirements). The lunar book is `spells::lunar`
  (below); what of it is not bound live is refused by name.
- For the standard book's listeners (`spells::modern`: SpellListeners.run,
  SpellListener's requires/removeRunes/addXP/setDelay, ModernListeners and
  HomeTeleportHelper), run `cargo test -p rs09-server --test all
  suite::modern_spells::` and `cargo xtask modern-spells-oracle --check`
  with Python/JDK 11, plus `suite::spells::`. Preserve the 1,280 cases. Keep
  the id-specific key before the generic one (and the charge orbs' stray
  id 3 registration), removeWeakScripts before the dispatch, the movement
  pulse for NPC/OBJECT/PLAYER/GROUND_ITEM with the maxnorm range and line
  of sight before the body, the SpellCastEvent only after a NONE/ITEM body
  that did not throw, IllegalStateException removing "spell:runes" and
  nothing else, requires' order (magic-delay, tablet-spell, the level
  message, the rune message through ContentAPI sendMessage with the
  lowercased name), sendTeleport's runes, experience and five-tick delay
  only when the teleporter accepts, the quest gates through
  hasRequirement before the rune check, Ardougne's attribute before the
  rune check, Camelot's diary task before the teleport, the home
  teleport's tutorial check and its eighteen stages (globalAudio with -1,
  graphics, animation, a one-tick delay) before the arrival, alchemy's
  checks (coins, tradeable or alchemizable, the playground, the coin space
  only for a stack) before the visuals and the removal, superheat's ore
  walk from the highest bar down and its smithing level message, and the
  bone conversion's per-slot replacement. For the non-combat `MagicSpell`
  plugins (`spells::plugins`: `MagicSpell.castSpell`'s non-combat branch,
  `meetsRequirements`, `EnchantSpell`, `EnchantCrossbowSpell` with
  `BoltEnchantingInterface`, `ChargeSpell` with `SpellCharge.run`,
  `TelekineticGrabSpell`, `BountyLocateSpell`) the same suite and oracle
  apply. Keep castSpell's order (the magic delay, the registry, the book
  read, the 15-tile Euclidean check and facing for a node with a location
  other than the caster, `faceTemporary(target, 1)` for an entity, the
  body, experience with `playerMod` true through `getExperience(player)`,
  the delay only when not already later, the event with the target's id),
  the assisted level read (`getLevel(MAGIC, false)`) and the capital
  "Magic" level message, the autocast staff check reading the weapon's
  name twice, the staff of light's draw before the runes, the rune message
  with the unlowered item name, `visualize`'s global audio with delay 20,
  the enchant's viewed tab before the lookup and its MTA shapes in every
  level's map, the Enchantment Chamber's three-quarter experience (the zone
  read twice), the bolt interface's own staff check (no combination runes)
  and its second rune check in the pulse after the bolts are swapped, the
  charge's named lock before the runes and its timer removed before the
  new one, the grab's checks before the runes and the pulse delay `(int)
  (2 + distance * 0.5)`, and the bounty locate's runes kept while in
  combat-free teleport until the teleport is sent. The live binding is
  world/live/modern_spells.rs: run the live_world `teleport`, `magic`,
  `modernteleports`, `alchemy`, `superheat`, `bonesto` and `chargeorb`
  scenarios after changing it. The plugins' live binding is
  world/live/magic_plugins.rs (the same `ModernHost`): run `enchant`,
  `bolts`, `charge`, `telegrab` and `bountylocate` after changing it or
  `cast_spell`'s plugin routing in world/live/magic.rs.
- A listener's movement pulse (charge orbs on an obelisk) runs on the live
  walk: `SpellListeners.run`'s MovementPulse becomes an option approach
  with `Pathfinder.SMART`, kept in `walk.spell_motions`; each walk step's
  `player_walk::Services::movement_update` answers the pulse's `update()`
  (maxnorm range to the node's centre, then projectile line of sight) and
  stops the walk, and the arrival or that stop runs `movement_arrive`
  (face, reset, `movement_pulse`) or `movement_pulse` with the whole
  world (`Deferred::SpellMotion`). Keep the range check before the line
  of sight, the override only for an approach whose option is a spell
  motion's, and `movement_pulse`'s IllegalStateException removing
  "spell:runes" only. The skill dialogue's "Make All" on 309 is child 3:
  DialogueInterpreter hands the handler `buttonId - 1`.
- For the lunar book (`spells::lunar`: LunarListeners' bodies and the five
  lunar MagicSpell classes), run the modern-spells suite and oracle above
  (the `lunar-` cases share its fixture). Keep requires before every body,
  the teleblock read and the global audio before `sendTeleport`,
  `sendTeleport`'s LUNAR teleport type, `sendGroupTeleport`'s order (every
  local player within one tile except the caster, skipped when teleblocked,
  inactive, refusing aid or an ironman, in that order; the attribute
  `t-o_location`, the teleother interface 326 and its two texts; the
  caster's own teleport last), the Barbarian group teleport's level 77 and
  the home teleport at 2100,3914. A service of another player is
  `Who::Other` and its trace rows are `["other", id, ...]`. The live
  binding is world/live/lunar_spells.rs; `modern_spells::other_registration`
  refuses by name every LunarListeners body whose services are not bound
  there, before `requires` runs. The login's `LUNAR_DIPLOMACY` gate
  (world/login/configuration.rs) is the only way onto the book: a save with
  `"spellbook": "430"` keeps it only when `hasRequirement` passes. For the
  lunar plugins keep `meetsRequirements`' binding-delay check on spell ids
  12, 30 and 56 whatever the book (Heal Group is 30), Magic Imbue's
  `spell:imbue` of ticks + 20 before its lock, Vengeance Other's target
  read before the requirements and the caster as a `Player` target when
  cast on itself, Heal's eleven percent read before the target, the share
  spells' two `Consumables` lookups, their requirements checked without
  removal before the players and with removal after, and the dose index
  `(ids - doses) + shared`. For the inventory spells keep Bake Pie's
  counter that never moves (the delay set at every pulse), String
  Jewellery's `requires` inside each pulse (its own magic delay can throw
  there), Superglass Make's weed walk in slot order with its 0.3 draw per
  glass, Humidify's runes before `delayEntity`, and Plank Make's coins read
  before their removal. For MagicAltarListener keep `hasRequirement` (with
  its message) before the static magic level, the prayer drain at the
  ancient altar only, the autocast reset only with both the weapon
  interface and an autocast spell, and both `spellBook` reads before the
  event; for HunterKitInteraction the six free slots before the kit's
  removal. For NPCContactInterface (`spells::npc_contact`) keep onOpen's
  config order with Bert's attribute read before Lost City, the lambda's
  cast before its removal, the removal before the call, the close before
  the dialogue, and the live `contact_ported` refusal before anything
  else (Bert and Larry). For SpellbookSwapDialogue (`lunar::swap_open`,
  `swap_handle`) keep the perk only for more than one open argument, the
  perk's `values()[buttonId - 1]` (an index failure outside 1..3), every
  other button but 1 meaning Modern, `hasRequirement(DESERT_TREASURE)`
  with its message only for Ancient, the stored runes removed only when
  non-empty and only then both attributes dropped, the 130 experience
  without the player modifier, the event before `setSpellBook` and
  `openTab` (no varbit 357), and `end()` last. Live, the SpellbookSwap
  timer's logout listener, weapon tab, autocast, book tab and varbit are
  answered by world/live/timers.rs (the parsed timer's hooks and listener
  queued as `TimerCall`s); keep them. Run the live_world `lunarteleports`,
  `lunarplugins`, `lunarinventory`, `lunarplayers`, `lunarnodes`, `lunaraltar`, `lunarcontact` and `lunarswap` scenarios after changing any of
  these.

## Overview

`world::spells` ports the framework that magic combat and spell casting run
on: rune requirements with combination runes and elemental staves, the cast
pipeline, the spell books with their registered combat spells, spell blocks
and autocast selection. It is a library. The live world (`--world`)
installs it for the registered combat spells, cast with the spell-on-entity
packets and from the combat pulse, with each class's `fireEffect`
(`spells::effects`, below), the standard book's listeners
(`spells::modern`) and its non-combat plugins (`spells::plugins`,
AncientTeleportPlugin and TeleotherSpells included);
the lunar book's teleports (`spells::lunar`); the
lunar spells whose services are not bound are
refused there by name (docs/live-world.md).

NPC casters: an NPC's `properties.spell` and `autocastSpell` are
`startup::npcs::NpcSpell` values on its row. `NPC.configure` gives a magic
NPC a new `DefaultCombatSpell` (`NpcSpell::Default`, numbered per
`configure` so a transform makes a new object) and, with a `spell_id`
configuration, that modern spell as both; DarkWizardNPC and InfernalMageNPC
set their modern spell in `init` (docs/npc-classes.md). The live world's
MagicSwingHandler reads them through the combat host (`spell`,
`autocast_spell`, `clear_spell` on the row); a `DefaultCombatSpell` object
is built with `cast::default_combat_spell` the first time it is read and
kept in the spell registry under a negative button no book registers
(`Live::npc_spell_key`, dropped when the NPC is cleared or configured
again), and its `Projectile.magic` is answered (speed `46 + distance * 10`,
distance `size << 5`, labelled by NPC). live_world `npcmagic`: a Wizard (13)
casts its definition's projectile 2729 and an Infernal Mage casts Fire
Strike (100). `NPC.configure` itself has no JVM corpus (the start-up's
service); InfernalMageNPC.init is in the npc-classes corpus. Nothing in the controlled
sessions calls it.

The sources are the pinned `MagicSpell.java`, `CombatSpell.java`,
`DefaultCombatSpell.java`, `SpellType.java`, `Runes.java`,
`CombinationRune.java`, `MagicStaff.java`, `SpellBlocks.java`,
`SpellBookManager.java`, `SpellUtils.kt`, the autocast members of
`WeaponInterface.java`, and the seventeen combat spell classes of the
standard and ancient books: `AirSpell`, `WaterSpell`, `EarthSpell`,
`FireSpell`, `BindSpell`, `CurseSpells`, `GodSpells`, `CrumbleUndead`,
`IbanBlast`, `MagicDart`, `TeleblockSpell`, `SonicWaveSpell`, `IceSpells`,
`BloodSpells`, `ShadowSpells`, `SmokeSpells` and `MiasmicSpells`.

## What is ported

| Original | Native |
| --- | --- |
| `Runes` (ids, `forId`, `isInfinite`), `CombinationRune` (`types`, `eligibleFor`), `MagicStaff` (`forId`, staves) | `runes::Rune`, `is_infinite`, `CombinationRune`, `MagicStaff` |
| `MagicSpell.usingStaff`, `SpellUtils.usingStaff`, `SpellUtils.hasRunes` | `runes::using_staff`, `has_runes` |
| `MagicSpell.meetsRequirements` (with `GodSpells`' override), `checkLevelRequirement`, `addExperience` (with `CurseSpells`' override), `getDelay`, `getExperience` | `cast::meets_requirements`, `check_level_requirement`, `add_experience`, `delay`, `experience` |
| `MagicSpell.castSpell` | `cast::cast_spell` |
| `CombatSpell.cast`, `visualize`, `visualizeImpact`, `getTargets`, and the overrides of each class; every class's `getMaximumImpact` | `cast::cast`, `visualize`, `visualize_impact`, `get_targets`, `maximum_impact` |
| `SpellType` (accuracy modifiers, `getImpactAmount` of every type) | `SpellType::accuracy_mod`, `impact_amount` |
| `DefaultCombatSpell` (constructor, `visualize`, `getMaximumImpact`) | `cast::default_combat_spell` and the `Default` class |
| `SpellBookManager` (`setSpellBook`, `update`, `getSpellBook`), `SpellBook` (`forInterface`, `register`, `getSpell`), `SpellbookChangeSource` | `book::SpellBookManager`, `SpellBook`, `Registry`, `SpellbookChangeSource` |
| `SpellBlocks` | `book::SpellBlocks` |
| `WeaponInterface.getAutospellId`, `selectAutoSpell`, `canAutocast` and the four autocast spell tables | `autocast::autospell_id`, `select_auto_spell`, `can_autocast` |
| The 53 combat spell registrations (33 standard including Sonic wave at 63232, 20 ancient): level, experience, runes, type, animation, start and end graphics, cast and impact audio, projectile templates | `table::combat_spells` |

A spell is an object the host owns: `Spell` holds the `MagicSpell` and
`CombatSpell` fields and the concrete class, whose overridden members the
functions dispatch on. Two fields change after construction, as in the
original: `spell_id` (set by `register`) and `projectile` (replaced by
`DefaultCombatSpell.visualize`).

## Behaviour that is easy to get wrong

- `hasRunes` checks the staff once per listed rune (one `equipment.get(3)`
  each). Combination runes are used first, in declaration order: each takes
  up to the largest remaining cost of its types, records an entry even when
  it uses none (amount 0), and lowers every one of its types by that usage,
  inserting keys that were not costs. The leftover walk follows the
  `HashMap<Integer, Integer>` table order (JDK 11, resizes included), so the
  missing rune reported and the removal order are the JDK's. Sums wrap.
- The removal list is the `spell:runes` attribute. It is written only when
  every rune is present and is left stale otherwise; `meetsRequirements`
  reads it with an empty-list default, removes each item, then removes the
  attribute. A staff of light (14726) negates the runes when
  `(int) (Math.random() * 101) < 13`, before any rune is checked or removed.
- `meetsRequirements` checks the autocast spell, not the spell being cast:
  with Magic Dart (31) or Claws of Guthix (42) on autocast and no Slayer's
  staff or Void knight mace, any spell fails, and the message is sent
  whatever the message flag. The weapon is read twice; an empty weapon slot
  with an autocast spell fails as a null.
- Bind (12), Snare (30) and Entangle (56) compare `entangleDelay` with the
  tick and answer through `Player.sendMessage`, not the packet dispatch.
- God spells: an NPC caster always passes. A player with fewer than 100
  casts outside the mage arena is told (the count is read again for the
  message); the staff message has two spaces before "to cast". Claws of
  Guthix accept the Void knight mace. `visualizeImpact` counts the cast, and
  on a splash plays all three failure sounds, because the three projectile
  constants it compares with are all null; the impact sound has delay 0.
- `CombatSpell.visualize` animates 1162 (1576 for Magic Dart) when the
  entity's autocast spell is this spell; an NPC with that autocast and no
  animation fails the original's cast to `Player`. An NPC's magic animation
  is read twice. The ancient and teleblock visualizations cast the target to
  an entity and never transform the projectile as an NPC's.
- `visualizeImpact` on a splash plays the failure sound before the splash
  graphic; on a hit it shows the end graphic before the impact sound. Ice
  spells show the barrage orb (1677) when the state is frozen.
- `addExperience` gives `hit * 1.33` hitpoints experience, and on defensive
  cast `(EXPERIENCE_MOD * hit) / 2.0` defence and magic; curses use the
  two-argument `addExperience` and nothing for the hit.
- Crumble undead reads the NPC id once per Zogre and Skogre id until a match
  and fails as a null for a target that is not an NPC. Teleblock and the
  miasmic spells check the requirements twice (their own check and the
  inherited `cast`).
- `castSpell` reads the target's location three times, uses the Euclidean
  `withinDistance(15)` on the same plane, and reads the tick a third time
  for the new `magic-delay`.
- `getMaximumImpact`: strike against NPC 205 is `8 + base`; bolt with chaos
  gauntlets (777) `11 + base`; god strike 30 only with the spell-charge timer
  and a god cape (2412 to 2414); Magic Dart `10 + magic / 10`; the trident
  type `(magic - 75) / 3 + base` with Java truncation; the miasmic base is
  read from the animation id. `DefaultCombatSpell` computes
  `(int) (14 + level + bonus / 8 + level * bonus * 0.016865) / 10 + 1` with
  wrapping integer steps; its spell id is 0 and its rune array is empty, not
  null.
- `SpellBlocks.isBlocked` reads both names for every listed node and never
  stops early; a null name of the queried node fails at the first element.
- `selectAutoSpell` reads the weapon name up to five times, the autocast
  spell after picking the table, sends the "on" configs of the old spell
  before forgetting, and for the Slayer's staff and Void knight mace tables
  sends nothing for a config outside 66..84.

## Required services

Everything outside the ported classes is a method of `spells::Host`, called
in the original order: the tick, development mode, node names and
locations, levels (with and without the assist flag), both
`addExperience` forms, worn items (`get` and `getNew`), inventory amounts and
removals, both message paths, interface configs, the cast event, facing,
graphics, animations and forced animations, global audio,
`Projectile.magic` and projectile transform-and-send, attributes, the
autocast and current spell, the combat pulse members `cast` calls, the
attack style and its index, magic and attack animations, multi-combat zones,
bonuses, zones, timers, god casts, NPC ids, slayer tasks and combat
graphics, multi-hit targets, tabs, varbits, component visibility,
`setAttackStyle` and `Math.random`. None has a default. Plain accessors (not
calls): node kind and identity, the spell object, the registry, item
definition names, `EXPERIENCE_MOD`, the player's spell book field, whether
the weapon interface is the staff one, and the god-cast array write.

Each spell's `fireEffect` is `spells::effects` (next section); the combat
host's `spell_fire_effect` service answers through it.

## Spell effects (`spells::effects`)

`effects::fire_effect` ports `fireEffect` of `BindSpell`, `CurseSpells`,
`GodSpells`, `TeleblockSpell`, `IceSpells`, `BloodSpells`, `ShadowSpells`,
`SmokeSpells` and `MiasmicSpells`; the other classes keep the empty
`CombatSpell.fireEffect`. It reads and writes the state's estimated hit and
frozen flag and reads its spell and style (`EffectState`). Its services
beyond `spells::Host` are the `Effects` trait: the movement lock and its
query, the walking queue's reset, `drainLevel`, `decrementPrayerPoints`,
`getStaticLevel`, `updateLevel`, `heal`, the style's handler's
`isAccurateImpact`, Protect from Magic, `registerTimer(spawnTimer(...))`
and `applyPoison`. None has a default.

**There is no JVM corpus for these members.** `tests/spell_effects.rs`
checks every class against a recording host, with expectations written
from the pinned source; `tests/live_spell_effects.rs` (cache-backed) checks
what the effects leave in a live NPC's levels, lifepoints and timers. Until
an oracle exists this is a reading of the source, not differential
evidence.

- Bind, Snare, Entangle: an impling's estimated hit becomes -2 before the
  splash test, so it is bound even on a splash; any other splash (-1)
  returns. Bind (the type) sets -2. The ticks are read from the state's
  spell id (30: 17, 56: 25, otherwise 9). A player victim whose movement
  is not locked is told through the packet dispatch; the queue is reset,
  movement locked, and the caster's `entangleDelay` is the tick plus the
  ticks plus 2.
- Curses: nothing on a splash; otherwise the hit becomes -2 and one
  `drainLevel` (Confuse and Stun Attack, Weaken and Enfeeble Strength,
  Curse and Vulnerability Defence; 5% for the first three, 10% for the
  others, the same number as the maximum).
- God spells: the drain happens whatever the hit (Saradomin one prayer
  point, Guthix 5% Defence, Zamorak 5% Magic), chosen by the second rune's
  amount.
- Teleblock: with no teleblock timer, a player victim and an accurate
  impact of the state's style, the timer is registered for 500 ticks (250
  under Protect from Magic); otherwise the timer is asked again and the
  caster, cast to a player, is told the target is already blocked.
- Ice: nothing on a splash; `(type ordinal - 4) * 8` ticks; with a frozen
  or frozen-immunity timer only a Barrage marks the state frozen;
  otherwise `spawnTimer("frozen", ticks, true)` is registered.
- Blood: a hit above -1 heals the caster `hit / 4` when that is positive,
  with a message for a player. Shadow: `updateLevel(ATTACK, (int) -(level *
  0.1), (int) (level - level * 0.1))` of the static level. Smoke:
  `applyPoison` with severity 4 from Blitz up, else 2. Miasmic: without the
  immunity timer, `spawnTimer("miasmic", (spellId - 15) * 20)`, whatever
  the hit.

## Joined to the combat slices

`spells::combat` gives the answers, in the combat slices' shapes and error
type, to `combat_swing::Host::spell_meets_requirements`,
`spell_maximum_impact`, `spell_targets`, `spell_is_blitz` and
`select_auto_spell`, and to `combat_pulse::Host::spell_id`,
`spell_add_experience`, `spell_visualize` and `spell_visualize_impact`. A
second replay runs the whole corpus with those operations answered there
(14,401 operations). No corpus runs `MagicSwingHandler` or `CombatPulse`
with the real spell classes; the combat corpora still use their recording
spells, and no combat host in the repository calls these answers yet.

`table::persisted_registry` fills the canonical player's save registry
(`player::persisted::spells::Registry`) from the table; it holds only the
combat spells.

## Standard-book listeners (`spells::modern`)

`SpellListeners.run` and every listener `ModernListeners` registers, with
`SpellListener`'s `requires`, `removeRunes`, `addXP`, `setDelay` and
`HomeTeleportHelper`, ported from the pinned sources as one library over a
`Host` of recorded services. `listener(book, button, kind, id)` answers
the registration (`registrations()` lists all of them, in the original's
order), `run` is `SpellListeners.run`, `movement_update` the movement
pulse's update, `script` a queued lambda at a stage (the home teleport,
the orb charge), `skill_max_amount`/`skill_create` the charge-orb skill
dialogue's callbacks. The teleports (home, Varrock, Lumbridge, Falador,
Camelot, Ardougne, Watchtower, Trollheim, Ape Atoll, house), low and high
alchemy, superheat item, bones to bananas and peaches and the four charge
orbs are all here.

`runes::rune_cost` is `hasRunes` without the attribute write (its
`RuneServices` are the staff and the inventory), shared with `has_runes`.

The corpus (`oracle/modern-spells`, 1,280 cases in `fixtures/modern-spells`)
compiles the unchanged sources over recording stand-ins; its scope is in
`fixtures/modern-spells/provenance.json`. Not established there: the
teleport, smelting, script processor, movement, container, dialogue and
quest behaviour behind the services (each has its own port).
LunarListeners is in the same corpus (below), and so is `MTAListeners.kt`
(73 `mta-` cases, `world::mta::listeners`): MTASpellListeners' playground
alchemy is the `Listener::MtaAlchemy` registration, id-specific under both
alchemy buttons for the arena's five items (6893-6897), with the
playground's shuffled costs and free convert answered by the host
(`mta_alch_cost`, `mta_free_convert`); keep its order (`requires` with no
runes first, the 10000-coin warning dialogue that does not stop the cast,
the space check only for a cost above 1, the rune `requires` only when the
item is not the free convert, lock, visualize, the sound and the coins only
when the item was removed, the magic tab, experience, a three-tick delay,
then `removeRunes`). MTAListeners' maze guardian "talk-to" and its
destination are `maze_talk` and `maze_destination`.

The live world (`world/live/modern_spells.rs`) binds the host to the
canonical player, the teleporter, the quest framework's `hasRequirement`,
the diaries, the script processor (`Queued::ModernSpell`), the smelting
pulse and the update masks. The magic tab reaches `run` with no node, the
spell-on-item packet (253) with the slot's item, the other spell packets
with their node (the spell-on-scenery packet with the object at the
tile). The LunarListeners bodies not bound live are
refused by name before the lookup, as is the house. MTAListeners' playground
alchemy is bound (live_world `mtaalchemy`), its costs the live world's
`MtaWorld` statics (super::items::mta). The movement pulse of a listener with a target
node (only the charge orbs register one, on scenery; another node is
refused by name) runs on the live walk, and the charge-orb skill dialogue
opens through `dialogue_dsl::skill` (`SkillDialogue.ONE_OPTION`, its
`getAll` the library's `skill_max_amount`, its `create`
`skill_create`).

The live_world `modernteleports` scenario plays the teleports from the
magic tab: the Watchtower teleport refused by the quest framework (an
unregistered quest's skill requirements and quest points), Camelot (the
Seers' diary task, the runes, 55.5 experience), the home teleport's
eighteen stages and arrival, Ardougne's dialogue without Plague City's
attribute, then Ardougne with the attribute and Watchtower with its
requirements met. Trollheim and Ape Atoll run the same gate and
`sendTeleport` and are covered by the corpus only.

The `alchemy` scenario casts low and high alchemy with the spell-on-item
packet (253): an iron dagger for 14 coins and a steel dagger for 75 (the
definitions' alchemy values), the runes and 31 and 65 experience, and the
coins refused ("already gold") without using runes.

The `superheat` scenario superheats an iron ore (an iron bar every time:
the smelting pulse's superheat branch, 12.5 smithing and 53 magic
experience), a copper ore with a tin ore (a bronze bar) and a gold ore at
smithing 20 (the level message, no runes used).

The `bonesto` scenario casts bones to bananas from the magic tab: three
bones become bananas in their slots, with the runes and 25 experience.
Bones to peaches (the saved Mage Training Arena unlock) and the
Creature Graveyard's bones are covered by the corpus only.

The `chargeorb` scenario casts Charge Air Orb on the Obelisk of Air (2152
at 3088,3569) from four tiles south inside its walled yard: the movement
pulse walks into range (three tiles, in sight), the skill dialogue (309)
offers the air orb and "Make All" charges both unpowered orbs six ticks
apart (the runes and 76 experience each). The water, earth and fire orbs
run the same code and are covered by the corpus only.

## Lunar book (`spells::lunar`)

`LunarListeners` (every listener it registers: the home teleport, the
fifteen teleports and group teleports, Bake Pie, Cure Plant, Monster
Examine, NPC Contact, Cure Other, Humidify, Cure Me, Hunter Kit, Cure
Group, Stat Spy, Superglass Make, Dream, String Jewellery, Fertile Soil,
Plank Make, Energy Transfer and Spellbook Swap) and the lunar
`MagicSpell` classes (`MagicImbueSpell`, `VengeanceSpell` for Vengeance
and Vengeance Other, `HealSpell` for Heal Other and Heal Group,
`StatBoostSpell`, `StatRestoreSpell`), ported from the pinned sources as
one library. `lunar::Host` extends `plugins::Host` (itself over
`modern::Host`) with the services the bodies call; a service on another
player takes `Who::Other(node)`. `modern::listener("lunar", ...)` answers
LunarListeners' registrations through `lunar::registered`, and
`plugins::registered` the lunar plugins through `lunar::registered_plugin`.
The pinned source has no Tune Bane Ore or Disrupt Shield; it has the
Ourania teleport (level 71, 69 experience).

The plugins' `lunar-` cases cast each through `MagicSpell.castSpell`:
Magic Imbue repeated, while charged (at, below and above the tick), below
its level, short of runes, with a staff and with steam runes; Vengeance and
Vengeance Other over the delay, the level, the runes, a target refusing
aid, out of range, the caster itself and an item; Heal Other over each
refusal and the caster's hitpoints; Heal Group over the local players'
filter, nobody left and the caster's hitpoints; Stat Boost and Stat Restore
Pot Share for every dose of two potions each, the dose limit, nobody
accepting aid, no local players, food, a vial, an untradeable potion, the
other's potions and the runes.

The inventory spells' `lunar-` cases run Bake Pie over the cooking levels
and pies, with its pulses and runes running out; Humidify over every empty
kind and none; Superglass Make over its draws, each missing ingredient, a
full inventory and the runes; String Jewellery's pulses (with and without
the ticks passing its own magic delay); Plank Make for each log at, below
and above its price and on another item; Hunter Kit over its free slots.

The player spells' `lunar-` cases run Cure Other over each refusal (an
NPC, an inactive, locked or non-accepting player, one not poisoned, out of
range, short of runes), Cure Me and Cure Group poisoned and not (Cure Group
over the local players' filter and alone), Energy Transfer over each
refusal and the caster's hitpoints with the energies capped either way,
Stat Spy (and its runes), Monster Examine over the distance, the
definitions and the poison immunity, NPC Contact's interface and its
caller, Dream at full hitpoints and its queued script over the heals and
the hard reset, Spellbook Swap at and below its level, and Cure Plant and
Fertile Soil over a compost bin, a non-patch and each patch state.

`MagicAltarListener` (the ancient altar 6552 and the Lunar Isle altar
17010, "pray-at" and "pray") is `lunar::pray_at_altar`: `hasRequirement`
(Desert Treasure or Lunar Diplomacy, through the quest framework live),
the static magic level (50 or 65), then the swap: `lock`, the prayer
recharge sound, animation 645, the ancient altar's prayer drain, the
weapon interface's autocast reset, `SpellbookChangeEvent` (source ALTAR),
the message, `setSpellBook` and `SpellBookManager.update` (the book's tab
and varbit 357); praying at the altar of the current book swaps back to
the standard book. `NPCContactInterface` (interface 429) is `spells::npc_contact`, a library
over its own `Host`: `onOpen` hides Honest Jimmy, Advisor Ghrim, Lanthus,
Sumona and Murphy, shows Bert only with The Hand in the Sand's saved
attribute, Chaeldar only after Lost City (`isQuestComplete`, stage 100) and
never Cyrisus; `onClose` drops `contact-caller`; a head maps to its contact,
reads and removes the stored lambda (a value of another type fails the
cast first), runs it (`lunar::contact_caller`: the runes, 63 experience,
the visuals), closes the interface and opens Bert's dialogue file or the
contact's own dialogue key with `NPC(id, Location(0, 0))`. Its `contact-`
cases (70) run the unchanged source over every button after the cast, the
gates, onOpen over Bert's attribute (absent, false, true, an int) and Lost
City, onClose, no lambda, a lambda of another type, a second click and short
runes. Live (world/live/npc_contact.rs) the onOpen and onClose run inside
the interface manager, the heads from the button packet; the slayer
masters (Turael, Mazchna, Duradel, Vannaka, Chaeldar) open the ported
`SlayerMasterDialogue` (docs/slayer-master-dialogue.md) with a transient
NPC; Bert and Larry are refused by name (`contact_ported`, a live-only gate
the recording world answers without a record) before the lambda; live_world
`lunarcontact`.
`SpellbookSwapDialogue` (dialogue 3264731, opened by the Spellbook Swap
spell, which then registers the `SpellbookSwap` timer) is `lunar::swap_open` and `lunar::swap_handle`:
"Ancient" and "Modern" (the magic cape perk's open with two arguments
offers all three books and swaps without cost), Ancient refused without
Desert Treasure, otherwise the stored `spell:runes` removed, 130 Magic
experience, `SpellbookChangeEvent(LUNAR, book, SPELLBOOK_SWAP_CAST)`, the
book set and its tab opened, the two-minute message and `end()`. Its
`swap-` cases (19) run the unchanged source over a DialoguePlugin stand-in.
Live it is a native dialogue plugin (world/live/spellbook_swap.rs,
registered when the class scan names it) over the same `ModernHost`; its
close reaches the timer's DialogueCloseEvent hook (an unanswered close
drops the stored runes and the timer, the book still lunar). The timer
(timers/content/swap.rs, docs/content-timers.md) reverts the book on a
spell of another book (its SpellCastEvent hook), at its two minutes, and
through its logout listener before the save; a book change of another
source (the altars) removes it. live_world `lunarswap`.
`HunterKitInteraction` (LunarData's "open" on the hunter kit) is
`lunar::hunter_kit_open`: six free slots, the kit's removal, each tool
added or dropped (`addItemOrDrop`); its `kit-` cases run it unchanged over
its registration, the free slots around six and a missing kit. Its
`altar-` cases run the original listener unchanged
over its registration, the quest gate (each quest alone), the levels at
and below each altar's, each current book, the weapon interface and
autocast combinations, praying twice and the prayer points.

The `lunar-` cases of the modern-spells corpus run LunarListeners
unchanged through `SpellListeners.run`: each teleport accepted, teleblocked
and refused by the teleporter (and repeated within the magic delay), below
and at its level, one short in each rune, with exactly its runes and as a
tablet; each group teleport over seven local players (the caster, one of
each refusal and two who are asked), alone and short of runes; a staff and
a combination rune; the home teleport's stages, tutorial gate and
teleblock; the wrong node type and unregistered buttons.

The live world (`world/live/lunar_spells.rs`) binds `lunar::Host` to the
same `ModernHost`: the local players (`Live::local`), another player's
activity, interaction lock, accept-aid setting, teleblock, ironman flag,
attributes (a `Location` value included), interfaces, interface texts,
messages and visuals, the magic level and the LUNAR teleport; for the
plugins, facing, lifepoints and static levels (`combat_swing::Host`),
healing (`combat_pulse::Host::heal`), the caster's manual hit
(`combat_pulse::impact::manual_hit`), animation durations, and the
`Consumables` table with a potion's effect run by the consumables port
(`Live::consumable_effect`). The teleother interface (326) the group
teleport opens is the ported `TeleotherInterface`. The plugins are cast by
`spells::plugins` from the magic tab and the spell-on-player and
spell-on-item packets; runecrafting's combination runes read the
`spell:imbue` attribute Magic Imbue sets. The inventory spells add the
ContentAPI `freeSlots` and `removeItem` (world/live/ported/content_api.rs),
`randomDouble` on the world's generator, `delayEntity` (the script
processor's delay, then the lock) and the running plugin pulse's delay
(`MagicWorld::current_plugin_pulse`); their pulses run as the other
plugin pulses do. The player spells add another player's poison
(`isPoisoned`, `curePoison` over the content timers), run and special
energy (`Settings`, special energy through its varp), `openSingleTab`,
ContentAPI `impact`, `sendGraphics` at a location, `resetAnimator`, the
SkillRestore timer (`getOrStartTimer<SkillRestore>` and its heal amount)
and the spell listeners' movement pulse to another player (its face
location is the player's tile) or an NPC (its definition's size). Monster
Examine reads the NPC's definition (name, combat level, the `lifepoints`
handler), its swing handler's `calculateHit` (the combat port's
`npc_swing_handler` and `handler::calculate_hit`) and `isPoisonImmune`.
Cure Plant and Fertile Soil read `CompostBins` and `FarmingPatch` by the
scenery definition's varbit and the patch of the player's `CropGrowth`
timer (`Live::with_crops`, added when missing, as `getPatchFor` does);
`cureDisease` sets the patch's varbit, the supercompost is the patch's
field alone. Every other lunar service answers "not
ported in the live world", and `modern_spells::other_registration`
refuses those listeners by name before `requires` takes the runes.

The live_world `lunarteleports` scenario logs in a save on the lunar book
without Lunar Diplomacy's requirements (set back to the standard book with
the original's message, the lunar button does nothing), then one that
meets them (the nested quests, skills and quest points of
`QuestRequirements.LUNAR_DIPLOMACY`): the Ourania teleport refused by its
level, the Moonclan teleport (the arrival, the runes, 66 experience), and
the Moonclan group teleport, which asks a neighbour who accepts aid
through interface 326 with the caster's name and "Moonclan Island" and
takes the caster. The other teleports run the same code and are covered by
the corpus only.

The `lunarplugins` scenario stands a lunar caster in the air altar: a
water rune on the altar is refused without the water talisman, Magic
Imbue (its runes, 86 experience, its message) charges the caster, and the
water rune then binds both pure essence into mist runes without a
talisman. Vengeance takes its runes and 112 experience and a second cast
within the delay is refused. Heal Other (the spell-on-player packet) moves
three quarters of the caster's 50 hitpoints to a neighbour on 10 who
accepts aid. Heal Group and the two potion share spells run the same
bindings and are covered by the corpus only.

The `lunarinventory` scenario casts, from one save, Plank Make on logs (70
coins, a plank, 90 experience), Humidify (two vials and a jug filled),
Superglass Make (molten glass), Hunter Kit (the kit), String Jewellery
(its pulse strings a gold amulet, 4 crafting experience) and Bake Pie (its
pulse bakes two redberry pies, 78 cooking experience each), then opens
the kit (`HunterKitInteraction`'s "open": the kit for its seven tools).

The `lunarplayers` scenario logs in a lunar caster and a pal who accepts
aid, both poisoned (a saved poison timer): Cure Me cures the caster (69
experience) and is refused once cured, Cure Other (the spell-on-player
packet, walking to the pal) cures the pal (65 experience, the pal's
message), Stat Spy opens the stats tab with the pal's name (76
experience), Energy Transfer costs a tenth of the caster's hitpoints (100
experience, its nature rune). After a fresh login (the SkillRestore timer
restarts, so its own hitpoint restore is 100 ticks away) Dream takes its
runes and 82 experience and its queued script heals one hitpoint 50 ticks
after the start animation. Cure Group runs the same bindings and is
covered by the corpus only.

The `lunarnodes` scenario stands a lunar caster south of the Falador
north-west allotment with saved diseased potatoes: Cure Plant (the
spell-on-scenery packet, walking to the patch) cures them (60 experience)
and a second cast finds them "growing just fine"; Fertile Soil fertilizes
the patch (87 experience, its message) and a second cast is refused as
composted; Monster Examine (the spell-on-NPC packet) on the nearest NPC
opens the monster stats tab (522) with its five lines (66 experience).

The `lunaraltar` scenario prays at the Lunar Isle altar (17010, its
second option): a player without Lunar Diplomacy gets the quest
framework's refusal and keeps the standard book; one who meets
`QuestRequirements.LUNAR_DIPLOMACY` gets "Lunar spells activated!" and
varbit 357 = 2, and praying again "Modern spells activated!" and varbit
357 = 0. The ancient altar runs the same code and is covered by the
corpus only.

## Non-combat `MagicSpell` plugins (`spells::plugins`)

`spells::plugins` ports the standard book's non-combat `MagicSpell`
plugins with the cast path they run on: `MagicSpell.castSpell`'s
non-combat branch (`cast_spell`), `meetsRequirements` and
`checkLevelRequirement` of a non-combat spell, `visualize`, and the
classes `EnchantSpell` (buttons 5, 16, 28, 36, 51, 61: sapphire to onyx
jewellery and the MTA shapes), `EnchantCrossbowSpell` (button 3, which
opens interface 432) with `BoltEnchantingInterface` (`bolt_interface`
and its pulse), `ChargeSpell` (58) with the `SpellCharge` timer's `run`
(`spell_charge_run`), `TelekineticGrabSpell` (19, with its grab pulse)
and `BountyLocateSpell` (60). Its `Host` extends `spells::modern::Host`
with the services these classes call (each one recorded call, as in
`spells::modern`); the pulses are values the host keeps and hands back
(`pulse`). The registrations are `registered(book, button)` (the
original's plugin scan registers them by `newInstance`;
`BountyLocateSpell` only once the low-level Bounty Hunter activity
registers, which the pinned start-up does).

The modern-spells corpus covers them (278 of its 610 cases): the
registration table; every enchant level on each of its jewellery and the
five shapes, other items, the caster as target, the level boundary, each
rune short, exact runes, staves, the staff of light's draws, the autocast
staff checks, a combination rune, a stale `spell:runes`, the magic delay,
the other books, and the Enchantment Chamber's experience and points
(shapes, the conversion counter, the bonus shape, the dragonstone); the
crossbow spell and every bolt type at 1, 10 and 25 bolts, the level, each
rune short, no bolts, the space check, runes gone before the pulse and
staves; Charge with its lock, level, runes, staff and the timer's run;
Telekinetic grab at distances and planes, each refusal (locks, the clip,
space, `canTake`, the spell block, level, runes) and the pulse (the item
gone, inactive, Ahab's beer, the Telekinetic Theatre's statue, a charged
item); Bounty locate without an activity, entry or target, frozen and
stunned, in combat (the chase and its clamped tile) and out of combat
(the teleport sent or refused). The stand-ins answer the ground item
manager, `PickupHandler.canTake`, `isProjectileClipped`, `SpellBlocks`,
the timer registry, the interface manager, the MTA zones, the Bounty
Hunter activity and the teleporter from the case: those subsystems are
not established here.

The live world (`world/live/magic_plugins.rs`) implements the plugins'
`Host` on the listeners' `ModernHost`. `magic::cast_spell` routes every
`registered` spell to it with its target (`PluginTarget`: the caster from
the magic tab, the slot's item, the ground item, the entity or the
scenery from the spell packets). The bolt interface is component 432's
plugin (`BoltPlugin`, installed at boot); the bolt pulse runs in the
player's pulse manager and the grab pulse on the world pulser, both
dispatched by identity (`MagicWorld.plugin_pulses`). `SpellCharge` is a
content timer registered by the class scan (docs/content-timers.md) and
saved as `magic:spellcharge`. The grab's landing graphic is the positioned
graphic packet (`updates::positioned_graphic`, opcodes 26 and 17).
Answered from what the world holds: `SpellBlocks` (BallInteraction's block
of item 2407 when the class scan names it), Ahab's beer (the ground item
1917 at 3049,3257) and the Bounty Hunter extension (no port, so no player
carries it: the locate spell answers "You can only use this spell in the
Bounty Hunter craters."). Refused by name: `PlayerMonitor.log` (the
enchant's slot-replacement alert), the Telekinetic Theatre's statue move
and the Enchantment Chamber's shapes and points when
MageTrainingArenaPlugin is not installed (when it is, they are the
arena's statics, `increment_points` and `Live::mta_move_statue`,
docs/mta.md), Ahab's
dialogue, and the bounty services after the extension (never reached).

The live_world scenarios: `enchant` (a sapphire ring to a ring of recoil,
a dragonstone amulet to an amulet of glory, a dagger refused), `bolts`
(fifteen opal bolts enchanted through interface 432, ten then five, then
"You don't have any bolts to enchant."), `charge` (the charge, its timer
saved and, from a save with five ticks left, the fade message),
`telegrab` (a dropped item grabbed from three tiles with the positioned
graphic) and `bountylocate` (the craters message). The other enchant
levels (emerald, ruby, diamond, onyx) and bolt types run the same code
and are covered by the corpus only.

`AncientTeleportPlugin` (the ancient book's buttons 28 for Edgeville
home and 20 to 27 for Paddewwa to Ghorrock) is `ancient_teleport` in the
same module, registered for the ancient book only. Keep its order: the
teleblock and `meetsRequirements` without removal before anything ("A
magical force has stopped you from teleporting." for a teleblock only),
home teleport through `home_teleport` with `SpellCast` dispatched and
`false` returned, otherwise `RandomFunction.random(3)` for the offset
added to x and y, `send(dest, ANCIENT)`, then the requirements again with
removal, `stopTeleport` when they fail, the Varrock diary task (2, 11)
for the home teleport's location, `teleport:items` and the magic delay
at tick + 5. The corpus has 49 cases for it (each of the eight
destinations sent with an offset, refused by the teleporter,
teleblocked, below its level and short of runes; the delay, another
book, an item target; the home teleport with its teleblock timer,
locks, restriction, teleblock and tutorial checks). The live world binds `random_int` to the world random
and the ANCIENT teleport type; the live_world `ancientteleports`
scenario casts Paddewwa (arriving within its offset, runes and
experience taken) and refuses Ghorrock's level 96.

`TeleotherSpells` (buttons 54, 59, 62: Lumbridge, Falador, Camelot) is
`teleother` in the same module over `lunar::Host` (the other-player
services), with six services of its own: `zone_teleport`
(`zoneMonitor.teleport(0, null)`), `interface_opened_of`, `in_zone_of`,
`combat_pulse_in_combat`, `send_string_of` and `graphics_at`
(`Graphics.send` at the target's tile). A target that is not a player
gets "You can only cast this spell on other players."; from the magic
tab the target is the caster's own player, as in the original. The
target's accept is `TeleotherInterface` (docs/global-handlers.md). The
corpus has 27 cases (each spell sent, below its level, short of runes
and with exact runes; each refusal; the Wilderness-in-combat `true`; the
caster, an NPC and an item as targets; the distance and plane; the
magic delay; another book). The live world binds the six services to
the zone monitor, the interface manager, the combat pulse's attacker,
the string packet and the region graphic (world/live/lunar_spells.rs);
the live_world `teleother` scenario casts Teleother Falador on a player
refusing aid, then on one accepting it, who accepts and arrives.

`SpellTablets` (Bones to Bananas 8014 and Bones to Peaches 8015, "break")
is `spells::modern::break_tablet`: playAudio 979, `force_animation(4069)`
(a new `modern::Host` service), `lock(5)`, the `tablet-spell` attribute,
then the spell's listener through `SpellListeners.run(spell, NONE,
"modern")` with no node, and the tablet removed whatever the spell
answered (so a tablet broken with no bones is still used up, as in the
original). The corpus has 20 cases (the registrations; each tablet with
bones, a stack, no bones, Bones to Peaches unlocked, the Creature
Graveyard, another book, the magic delay and magic level 1; two breaks).
The live world registers both on the item listeners
(world/live/lunar_spells.rs `define_spell_tablets_listener`); the
live_world `spelltablets` scenario breaks both tablets.

## Reference tests

```powershell
cargo test -p rs09-server --test all suite::spells::
cargo xtask spells-oracle --check --python PATH_TO_PYTHON --java-home PATH_TO_JDK_11
```

`fixtures/spells/` holds **8,600 original JVM cases (5,238 designed and
3,362 single injected failures) with 31,181 operations and 142,715 recorded
calls**, and the hashes of every source. The oracle compiles the framework
classes, `Audio.kt`, `SpellUtils.kt` and the seventeen combat spell classes
unmodified with Kotlin 1.8.20 on JDK 11 and the published ConstLib 1.4.28,
whose `Sounds`, `Items`, `NPCs` and `Components` values are checked against
the suffixes of the names used. The classes register themselves once through
their own `newInstance`. `RandomFunction.getRandom`, the `Location` packing
and distance, the `Animator.Priority` constants, the equipment slot and skill
constants, the `SpellCastEvent` declaration, the Zogre and Skogre id arrays,
four `ContentAPI` attribute functions and `WeaponInterface`'s autocast tables,
constants and three methods are original text inserted at generation time;
`Math.random`'s generator is replaced by the case's script. Every other class
is a recording stand-in in `oracle/spells/adapters.py`; stand-ins for paths
the corpus does not drive throw.

The corpus covers the static tables; `isInfinite` for every rune against 21
weapons and 11 type arrays; every `SpellType` impact over entity kinds,
levels and integer extremes; `usingStaff` for 33 weapons and every rune and
combination id; `hasRunes` for every spell exactly, one short in each rune,
with staves, with every combination rune at 0, 1 and 100, 600 random
requirement/inventory/weapon sets and wrapping sums; `meetsRequirements` of
every spell below, at and above its level with both flags, missing runes,
NPC casters, autocast staves, the binding delay, staff-of-light draws at the
13/101 boundary and god spells over casts, arena and staves; repeated casts
draining split and combination stacks and a stale `spell:runes`; experience
for every spell, style and modifier; visualizations and impacts for every
spell, caster kind, autocast and target; maximum hits; targets in and out of
multi-combat; every cast gate; `castSpell` over the magic delay, books,
distance and planes; book switching and updates; spell blocks; autocast
selection over both books, the four tables, both styles and every button;
and `DefaultCombatSpell` over combat-graphics shapes, levels and bonuses.
Expected rows hold the result, the error class, the ordered calls and draws,
the static `EXPERIENCE_MOD`, the draw count and the whole state (attributes,
autocast, inventory, spell book, god casts) whenever an operation changed it.
The native test replays every row and compares it whole.

The inventory removal is a stand-in (from the first slot holding the id,
emptied slots leave): the corpus establishes what is removed and in which
order, not `Container.remove` itself, which the inventory port covers.

## Differences from the original

- Spell objects are host-owned values with a class field. Spell subclasses
  other than these eighteen classes cannot be represented.
- `NullPointerException`, index failures and `ClassCastException` become
  `Error::Null`, `Error::Index` and `Error::Cast` with the same preceding
  effects; other exception classes are not modelled. In the combat slices'
  error type a cast failure travels as `Binding("java.lang.ClassCastException")`.
- The registry is built from the table, not by the plugin scan running each
  class's `newInstance`; a registry built from it has no non-combat spells.
- Rune arrays cannot hold null elements; the original's array of a combat
  spell never does.
- Attribute values are `Int` or an item list; another stored type read as an
  int or a list fails as a cast.
- `SpellBlocks` is a value the world owns, not a process-wide static.
- `projectile.transform(...).send()` is one service naming the template by
  the field that holds it; the original mutates that shared template's
  source, speed and (for NPCs) distance, which is the projectile engine's
  state and not modelled here.

## Not ported

The house teleport's player-owned house
(`HouseManager`: refused by name in the live world); a listener's
movement pulse to a node other than scenery, a player or an NPC (none
registers one); the Telekinetic Theatre's statue move and the Enchantment
Chamber's shapes and points without the arena installed, and Ahab's
dialogue in the live world (refused by name); NPC Contact's
Bert (`BertNPCContactDialogueFile`: The Hand in the Sand and `ServerStore`'s
daily sand) and Larry (`LarryHandler`: Penguin Hide and Seek's
`PenguinManager` and the experience lamp) in the live world, refused by name
before the spell's lambda takes the runes (Honest Jimmy, Advisor Ghrim,
Lanthus, Sumona, Murphy and Cyrisus are hidden and inert in the original,
and "Random" does nothing);
`BountyHunterActivity` (no player carries its extension, so the locate
spell never gets past the craters message);
`WeaponInterface` beyond the three autocast members (`openAutocastSelect`,
`restoreAutocast`, styles, tabs); `PCTorcherNPC`'s spell; the projectile
engine; a JVM corpus for `fireEffect`. The live world binds `Host` and
`Effects` to the canonical player and the NPC rows (world/live/magic.rs);
spell blocks are not installed there. All source inventory rows remain
`not_replaced`.
