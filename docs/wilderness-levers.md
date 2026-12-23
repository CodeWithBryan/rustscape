# Wilderness levers (`world::wilderness_levers`)

The Wilderness's teleport levers and its deep-wilderness gates, ported from the pinned 2009scape server:

- `WildernessLeverPlugin` (content/region/kandarin/ardougne/handlers): its `LeverSets` (ARDY: 1814 at Ardougne
  2561,3311 and 1815 north of the Edgeville ruins 3153,3923; MAGE_BANK: 5959 at 3090,3956 and 5960 in the mage's cave
  2539,4712; ARENA: 9706 at 3104,3956 and 9707 in the Mage Arena 3105,3952), `canPull` (Kolodion 905 refuses 9706
  to a player who has not beaten him), `pull`, `pullLever` (lock 2, the set's animation, sound 2400, the two-tick
  pulse) and its pulse (the teleblock timer refuses with "A magical force has stopped you from teleporting.", else
  the two messages and a `WILDY_TELEPORT` to the other lever), and the `LeverDialogue` ("wilderness-lever") the
  Ardougne lever opens before pulling into the wilderness.
- `WildernessPlugin.KBDPlugin` (content/region/wilderness/handlers/WildernessPlugin.java), which WildernessPlugin's
  `newInstance` registers: the King Black Dragon lair's levers 1816 (3067,10252, to the lair 2272,4680) and 1817
  (2273,4680, back to 3067,10253) and the lair's ladders 1765 and 1766.
- `WildernessGateHandler` (content/region/wilderness/handlers/WildernessGateHandler.kt): the gates 1596/1597's "open"
  listener, `enterDeepWilderness` and its `GateDialogue`, which only acts in a world with the enhanced deep
  wilderness (`ServerConstants.ENHANCED_DEEP_WILDERNESS`, off in the pinned world: every gate then walks through as an
  autowalk door).

Every outside call is a `Host` method. Not ported: WildernessPlugin's own handler (the Wilderness's other ladders
and doors 37749, 37928, 37929, 38811, 39188 and 39191, and the Corporeal Beast's warning interface 650), the
obelisks.

## Rules for changes

- Run `cargo xtask wilderness-levers-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::wilderness_levers::`; the live binding runs live_world's `wildernesslevers` scenario. Preserve the 104 cases
  (393 operations).
- Keep the original's quirks: the lever handler replaces every pulled ARDY and MAGE_BANK lever with 1817 for two
  ticks, the Ardougne lever too, right after opening its dialogue and before the player chooses; that 1817 is the KBD
  lair's lever, so pulling it in those two ticks reaches KBDPlugin, which does nothing away from the lair. The ARENA
  set has no transform. Kolodion's refusal only applies to 9706 (9707 always pulls). The pulse's messages say "into"
  for index 0 and "out of" otherwise, and teleport to the other lever's location (`location(index)`); the KBD levers
  teleport with `WILDY_TELEPORT` in and type 0 out, send the second message five ticks later, and need the player
  within 15 tiles (Euclidean, one plane) of the lever's landing tile, else do nothing and answer true. The KBD
  ladders climb only at their lair tiles; elsewhere they climb as plain ladders. LeverDialogue's stage 0 sends the
  options whatever button was pressed; stage 1 ignores buttons other than 1 and 2; its "Yes" pulls with `force`
  (no second dialogue). With the enhanced wilderness on, LeverDialogue's open runs `enterDeepWilderness`: a saved
  skip flag (`/save:skip-deep-wilderness-warning`) pulls at once and leaves LeverDialogue open; GateDialogue's
  topics are re-shown on a button that names none, "don't show this warning again" saves the flag before acting,
  and a gate above y 3890 asks only on the way in (out it refuses in combat, else walks out and clears the deep
  wilderness). `getDestination` is never overridden (always null).

## Evidence, and what it does not show

- `fixtures/wilderness-levers/oracle.jsonl` (104 cases, 393 operations) is recorded by
  `oracle/wilderness-levers/generate.py` (`cargo xtask wilderness-levers-oracle`): the three classes (and IntType,
  DialogueTopic, FacialExpression, DialogueConst) compiled unchanged over recording adapters (the definitions'
  handler map, the class scanner, InteractionListener's `on`, the ContentAPI members they call, ClimbActionHandler,
  SceneryBuilder, the pulser, the teleport manager, the timers, the skull manager, the activity data, the dialogue
  interpreter and DialogueFile). `tests/wilderness_levers.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): option dispatch, walks, teleports, climbs, dialogue
  rendering and scenery changes in a world.

## Live world

`world/live/items/wilderness_levers.rs`: at boot, when scan.initializable names WildernessLeverPlugin (or
WildernessPlugin, for KBDPlugin), the handler on each key of the scenery definitions (a scenery plugin,
`SceneryPlugin::WildernessLever`), with LeverDialogue in the interpreter's plugins; when scan.contentInterfaces names
WildernessGateHandler, its "open" listener on 1596/1597 in the InteractionListeners registry (ahead of the door
claims' refusal). The lever pulse runs on the world pulser (`Round::wilderness_pulses`). The host answers through the
teleport manager, the scene's timed replacements, the player's saved activity data (Kolodion), the interpreter, the
ported ContentAPI (attributes, `openDialogue`), the skull manager's deep wilderness, the door binding's autowalk and
ClimbActionHandler. live_world `wildernesslevers` pulls the Ardougne lever through its warning and back, the Mage
Bank's levers, the Arena's (refused without Kolodion, pulled with him beaten), the KBD levers and walks a gate both
ways.
