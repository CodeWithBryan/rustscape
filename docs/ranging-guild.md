# Ranging Guild (`world::ranging_guild`)

Scope: the pinned `content/region/kandarin/seers/handlers/RangingGuildPlugin.java` other than its scenery
handler (`handle` and `getDestination` are world::guild_doors, docs/guild-doors.md): `newInstance`'s
registrations, the dialogue plugins it initialises (RangingGuildDoorman 679, GuardDialogue 678,
LeatherWorkerDialogue 680, ArmourSalesman 682, BowArrowSalesman 683, TribalWeaponSalesman 692 and
CompetitionJudge 693), TowerAdvisor (684-687, which the plugin never initialises), WarningInterface
(component 564, the tower ladder's warning), TowerArcher (688-691) and ArcheryCompetitionPulse (one shot at a
target 2513).

| original | here |
|---|---|
| `newInstance` | `new_instance` |
| the dialogue classes' `open` and `handle` | `Talk::open`, `Talk::handle` over `Dialogue` |
| `WarningInterface.handle` | `warning_button` |
| `ArcheryCompetitionPulse.pulse` | `CompetitionPulse::pulse` |
| the classes' outside calls (interpreter, containers, archery fields, skills, diary, shops, tanning, skillcapes, projectile, varps, interfaces, RandomFunction) | `Host` |

## Rules for changes

- Run `cargo xtask ranging-guild-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::ranging_guild::`; the live binding runs live_world's `rangingguild` scenario. Preserve the 577 cases
  (1529 operations).
- Keep the original's quirks: the doorman, the armour salesman, the tribal and bows salesmen cast their first
  argument to NPC (`ClassCastException` without one); the judge's stage 9 has no branch for its second button
  (nothing changes); the judge's reward (stage -1 path) pays `total / 10` tickets and the diary task without
  resetting the score before it reads it again; TowerAdvisor's stage 1 loops and its stage 999 falls through;
  the competition pulse sets the attack-speed delay on its first run only, removes one worn bronze arrow,
  computes `hit = (int) sum / 10 + 1` plus `RandomFunction.randomSign(random(3))`, maps `max(0, 13 - hit)` to
  the bands (100 bulls-eye, 50 yellow, 30 red, 20 blue, 10 black, 0 missed), gives half the points as Ranged
  experience, sends its three debug lines, opens 325, sets varps 156, 157 and 158 and the line 325:32, and
  always ends after one shot.

## Evidence, and what it does not show

- `fixtures/ranging-guild/oracle.jsonl` (577 cases, 1529 operations) is recorded by
  `oracle/ranging-guild/generate.py` (`cargo xtask ranging-guild-oracle`): RangingGuildPlugin compiled
  unchanged with Kotlin 1.8.20/JDK 11 over recording adapters (DialoguePlugin's npc/player/options/end bodies
  over a recording DialogueInterpreter; the player's containers, archery fields, skills, diary, properties,
  prayer, pulse and interface managers; NPC chat and shops; RandomFunction; Ammunition/Projectile;
  RegionManager.getLocalNPCs; ClimbActionHandler; TanningProduct; Skillcape; setVarp). The cases: the
  registrations, every judge path (entry with enough and too few coins, refusal, the rules, mid-competition
  with arrows worn or held, the reward with tickets, the diary and the bank), the other dialogues' every
  option, the armour salesman's cape purchase, the advisors at each level, the warning buttons, and 480
  competition shots over levels, bonuses, prayer and rolls that reach every target band (0-14).
  `tests/ranging_guild.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): the dialogue interpreter, interfaces, containers,
  projectiles, the pulse scheduling or any live world.

## Live world

`world/live/items/ranging_guild.rs`: the seven dialogue plugins as native DialoguePlugins of the interpreter's
registry (`RangerDialogue`); WarningInterface as the component plugin of 564 (`WarningPlugin`, dispatched in
live/buttons.rs); the guild door binding's "fire-at" reads the profile's archery targets and runs the
competition pulse on the player's pulse manager (`run_archery_pulse`, its body in live/host.rs's chain); the
tower ladder sets the "ladder" attribute and opens 564. The host: the interpreter, the shops
(`npc.openShop`), TanningProduct, the skillcapes (docs/skillcapes.md), the canonical containers (the worn
arrows through the EquipmentListener), the profile's archery fields, the Seers' Village diary,
ClimbActionHandler, the combat properties, the combat projectiles, the lock, the experience, the varps and the
world's shared generator. TowerArcher overrides nothing, so 688-691 stay plain NPCs; TowerAdvisor is never
initialised, so 684-687 keep the default talk, as in the original. The ticket exchange is the merchant 694's
shop ("Ranging Guild Ticket Exchange", currency 1464).

live_world `rangingguild`: `rgarcher` (Ranged 99, a shortbow and bronze arrows worn) pays the judge 200
coins, fires ten shots at a target (each opens 325 with its line), is refused an eleventh, and is paid the
score's tickets; `rgtickets` buys from the ticket exchange with tickets; `rgtower` climbs the tower ladder
through the warning to 2668, 3427, 2; `rgbuyer` opens the armour salesman's shop and `rgtanner` the leather
worker's tanning interface.

## Not reproduced

The pulse sets its end height and location on `Ammunition.get(882)`'s one shared projectile, which the
original keeps for every later bronze arrow; here each shot's projectile is a copy.
