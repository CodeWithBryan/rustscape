# Nechryael death spawns (`world::nechryael`)

Scope: the pinned `content/global/skill/slayer/NechryaelBehavior.kt`, both
of its classes: `NechryaelBehavior` (the nechryael, `Tasks.NECHRYAELS`:
1613) and `DeathspawnBehavior` (the death spawn, 1614).

| original | here |
|---|---|
| `NechryaelBehavior.afterDamageReceived` | `after_damage_received` |
| `spawnDeathSpawn` | `spawn_death_spawn` |
| `canSpawnDeathspawn`, `getNextSpawn`, `setNextSpawn` | `can_spawn`, `next_spawn`, `set_next_spawn` |
| `addSpawn`, `removeSpawn` (`getSpawns`: the `deathSpawns` list) | `add_spawn`, `remove_spawn` (`Host::spawns`, `set_spawns`) |
| `NechryaelBehavior.shouldIgnoreMultiRestrictions` | `nechryael_ignores_multi` |
| `DeathspawnBehavior.onCreation`, `onRemoval`, `tick` | `deathspawn_created`, `deathspawn_removed`, `deathspawn_tick` |
| `DeathspawnBehavior.shouldIgnoreMultiRestrictions`, `canBeAttackedBy` | `deathspawn_ignores_multi`, `deathspawn_attackable_by` |

## Rules for changes

- Run `cargo xtask nechryael-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::nechryael::`; the live binding runs
  live_world's `nechryael` scenario. Preserve the 38 cases (75 operations).
- Keep the original's order and quirks: only a player attacker can call up
  a spawn; a full list (two spawns) pushes the next-spawn tick to now + 50
  and refuses; the 1-in-5 roll (`RandomFunction.roll(5)`) comes after the
  timer check; `spawnDeathSpawn` reads the nechryael's location and
  direction (`location.transform(direction, 1)`) before anything else and
  throws on a null one; the spawn gets `parent`, `target`, no respawn and
  `init` (whose `onCreation` sets `despawn-time` = now + 100 and attacks the
  target) before it joins the list, the timer is set and the nechryael
  animates 9491; `onRemoval` takes the spawn off its parent's list only when
  the parent's behaviour is a NechryaelBehavior; `tick` clears the spawn when
  its target is inactive or dead or `despawn-time` has passed and answers
  true either way; the spawn can be attacked only by its target.

## Evidence, and what it does not show

- `fixtures/nechryael/oracle.jsonl` (38 cases, 75 operations) is recorded
  by `oracle/nechryael/generate.py` (`cargo xtask nechryael-oracle`):
  NechryaelBehavior.kt and Direction.java compiled unchanged over recording
  adapters (ContentAPI's attribute and animate calls, NPC.create, init,
  clear, the combat pulse's victim and attack, DeathTask.isDead,
  GameWorld.ticks, RandomFunction.roll and Location.transform).
  `tests/nechryael.rs` replays every case over this module. The cases:
  after-damage with a player and an NPC attacker, before and at the timer,
  a full and a half-full list, passing and failing rolls; a spawn in each
  direction, with a null location or direction and at wrapping coordinates;
  the timer and list helpers; both multi checks; the death spawn's creation
  with and without a target, its removal with each kind of parent, its tick
  over each clearing condition, and who may attack it.
- What it does not establish (`scope` in the provenance): the combat that
  calls these hooks, NPC construction and `init`, `clear`, and the
  animation in a world.

## Live world

`world/live/nechryael.rs`: `behaviour_for` answers both behaviours for the
live AI (live/combat/behaviour.rs, after the slayer behaviours), so
`afterDamageReceived`, `shouldIgnoreMultiRestrictions` and
`canBeAttackedBy` run from the live combat. The host: entity attributes
(`parent`, `target`, `despawn-time`, `deathSpawnNextTick`), the
`deathSpawns` list kept by node in `ContentWorld::death_spawns`, the
nechryael's location and facing, `NPC.create` and `init` through the
runtime NPCs (live/runtime_npcs.rs) with `npc:no-respawn`, the animation
mask, the combat pulse's victim and `attack`, `DeathTask.isDead` and
`NPC.clear`. The death spawn's `onCreation` runs from `init`
(`Runtime::behavior_created` after the start-up's default behaviour); its
`tick` from the NPC tick (live/npcs.rs, where the kernel reaches
`behavior.tick`; a cleared spawn's tick ends there); its `onRemoval` from
`NPC.clear` (also reached by its death, as it does not respawn). A death
spawn is made by `Live::npc_construct_transient`: the start-up gives up
its root and it is a transient NPC, so its actor, rows and AI are
reclaimed once it is cleared and nothing else (the parent's list, its
target's combat) holds it.

live_world `nechryael`: `deathbait` (Slayer 80) fights a nechryael on the
Slayer Tower's top floor until a death spawn appears and the nechryael
animates 9491; the spawn attacks `deathbait` and is gone after its 100
ticks.

## Not ported

Nothing else in NechryaelBehavior.kt. The nechryael's own combat and drops
are the generic NPC ones.
