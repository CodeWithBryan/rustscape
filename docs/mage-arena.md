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

## Not ported

- The live binding: see "Live world" (added with the live commit, if any).
