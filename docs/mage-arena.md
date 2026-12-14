# Mage Arena (`world::mage_arena`)

Scope: the pinned `content/minigame/magearena/**` with
`content/data/GodType.java`: `MageArenaPlugin` (its registrations, `handle`
for the two sparkling pools, the three god statues and the three god capes'
"take" and "drop", `isWalk`, `getDestination`, `handlePool` and its
pulses), `MageArenaZone` ("mage arena": `configure`'s borders, `leave` with
its pulse, `continueAttack`), `KolodionSession` (`create`, `start` and its
pulse, `close`), `KolodionNPC` (its constructor, `init`,
`handleTickActions`, `startDeath`, `setRandomSpell`, the swing handler's
`impact`, `isAttackable`, `canSelectTarget`, `KolodionType.transform` and
its pulse), `MageArenaNPC` (the battle mages: constructor, `init`,
`handleTickActions`, `canSelectTarget`) and the three dialogues
(`KolodionDialogue` 905, `LundailDialogue` 903, `ChamberGuardianDialogue`
904).

| original | here |
|---|---|
| MageArenaPlugin.newInstance's registrations | `handlers`, `KOLODION_IDS`, `MAGE_IDS`, `DIALOGUES` |
| `handle`, `isWalk`, `getDestination`, `handlePool` | `handle`, `is_walk`, `destination`, `handle_pool` |
| the DialogueActions (pool, prayer) | `Action`, `action` |
| GodType (`pray`, `hasAny`, `getCape`, `isFriendly`) | `God`, `pray`, `has_any`, `get_cape`, `is_friendly` |
| MageArenaZone `configure`, `leave`, `continueAttack` | `zone_borders`, `zone_leave`, `continue_attack` |
| KolodionSession | `Session`, `session_create`, `session_start`, `session_close` |
| KolodionNPC and KolodionType | `Kolodion`, `Form`, `kolodion_construct`, `kolodion_init`, `kolodion_tick`, `kolodion_start_death`, `kolodion_impact`, `kolodion_attackable`, `kolodion_can_select`, `set_random_spell`, `form_transform` |
| MageArenaNPC | `mage_construct`, `mage_init`, `mage_tick`, `mage_can_select` |
| the submitted pulses | `Pulse`, `pulse` |
| the three dialogues | `Dialogue`, `dialogue_open`, `dialogue_handle` |

A player's KolodionSession extension is an index into `Arena::sessions`
kept by the host (`Host::session_of`); a KolodionNPC's own fields are in
`Arena::kolodions`.

## Rules for changes

- Run `cargo xtask mage-arena-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::mage_arena::`. Preserve the 111 cases (784
  operations).
- Keep the original's quirks: `handlePool` removes the attribute "mc-loc"
  (so "mb-loc" stays); a pool with Kolodion killed asks through a dialogue
  action, otherwise walks in and out ("Your boots get wet."); a cape "take"
  of an inventory item and any cape option on a scenery throw
  (ClassCastException); a non-cape item does nothing; `MageArenaZone.leave`
  without logout only submits its pulse (closing the session when the
  player is out of the zone a tick later); on logout the session is closed
  before the never-true relocation; `continueAttack` refuses every style but
  magic and anyone but a KolodionNPC (any, sessionless too) attacking a
  player with a session; `KolodionSession.close` removes the player's
  extension even if another session replaced it; `KolodionType.transform`
  plays the death animation at count 1 (count 3 for the ghost), and the
  END form's pulse runs on to count 7 (stage 2, the teleport to 2540,4717);
  the boss index past the end throws (ArrayIndexOutOfBounds);
  `KolodionDialogue` "That's barbaric!" and "What's the point of that?"
  both end at stage 30; `ChamberGuardianDialogue` "What do you have to
  offer?" ends before opening the shop; MageArenaNPC of another id throws
  only where it needs its god (init, a chat, a player target); the
  zone's twentieth border is registered as written (x 3120 to 2125).

## Evidence, and what it does not show

- `fixtures/mage-arena/oracle.jsonl` (111 cases) is recorded by
  `oracle/mage-arena/generate.py` (`cargo xtask mage-arena-oracle`): the
  eight arena classes and GodType compiled unchanged with javac (JDK 11),
  StringUtils.formatDisplayName spliced from the original, over recording
  adapters (scope in the provenance). `tests/mage_arena.rs` replays every
  case over this module.
- Not established: pulse scheduling, combat, spell casting, NPC spawning,
  ground items, zone membership and interfaces in a world.

## Live world

`world/live/items/mage_arena.rs` binds the module when the class scan names
MageArenaPlugin: the "mage arena" zone (MageArenaZone's borders, its
RANDOM_EVENTS restriction and `leave`), the three dialogue plugins, and
MageArenaPlugin's handlers: the statues' "pray at" (GodType.pray, its
dialogue action and pulse, the cape on the ground), the pools' "step-into"
(`getDestination`'s "mb-loc" and "mb-dir" attributes as a Location and a
Direction object, the dialogue action, AgilityHandler.walk and the
entering, wet-boots and pool pulses), the capes' "drop" (an inventory
item's option handler) and "take" (a ground item's, dispatched as
HunterPlugin's ground traps are; PickupHandler.take or
GroundItemManager.destroy). KolodionDialogue's `startFight` starts the
fight: `Entity.teleport(location, 3)` as a world pulse, KolodionSession (a
player's session index kept by node beside the attributes) and its start
pulse, and KolodionNPC as a plain runtime NPC that the arena's state lists:
its `handleTickActions` runs after `NPC.tick()` (in the original the extra
lines run inside the tick, right after the base `handleTickActions`),
`startDeath` from the impact handler, `getSwingHandler` as one
MagicSwingHandler object whose `impact` draws a new spell four times in
ten, `isAttackable` and `canSelectTarget` as its NPC class;
`setRandomSpell` writes the NPC row's spell and autocast spell
(SpellBook.MODERN 41 to 43), which the NPC magic casts (docs/spells.md).
The transformation pulse (`NPC.transform`, the death and appear
animations, the positioned graphics, `fullRestore`, the impact handler's
disabled ticks) ends at the END form with the stage 2 and the teleport to
2540,4717.

live_world `magearena`: Claws of Guthix outside the arena refused and
inside cast and counted (the saved god casts); Kolodion's, Lundail's and
the Chamber Guardian's talk; then a fighter at stage 1 asks Kolodion to
fight ("Hi."), is teleported into the arena, beats the five forms with
Fire Blast (each form's appearance and chat checked) and is sent back to
the pools; the pool 2878 takes them into the Chamber of the gods, Guthix's
statue gives the cape, which is taken, and the Chamber Guardian hands over
Guthix's staff (the saved stage 3, form 5). The binding has no JVM corpus
of its own.

## Not ported

- MageArenaNPC in the live world: the battle mages (912 to 914) stay plain
  NPCs (no `init` spell or magic style, no tick chat, no
  `canSelectTarget`).
- MageArenaZone.continueAttack in the live world: the zone monitor's
  `continueAttack` passes no combat style here.
