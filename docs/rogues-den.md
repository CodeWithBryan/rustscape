# Rogues' Den (`world::rogues_den`)

Scope: the pinned `content/global/handlers/scenery/ThievingGuidePlugin.java`, the Rogues' Den's only content in the
reference: `newInstance` (the handlers it puts on the wall safe 7236 "crack", the floor trap 7227 "disarm" and the
door 7256 "open"), `handle`, the safe's anonymous `Pulse(3, player)` and its trap's `Pulse(1)`, `handleSuccess`,
`addItem` and `success`. The reference has no maze (no other Rogues' Den obstacle, minigame or reward is
implemented there), so none is ported here. The den's NPC dialogues (BrianORichardDialogue 2266,
MartinThwaitDialogue 2270) are not part of this port.

| original | here |
|---|---|
| `newInstance`'s handler lines | `KEYS` (installed by `Live::install_rogues_den`) |
| `handle(player, node, option)` | `handle` |
| the two anonymous pulses | `Pulse::Crack { success }`, `Pulse::Reset` |
| `handleSuccess`, `addItem`, `success` | private functions of the module |
| the plugin's outside calls | `Host` |

## Rules for changes

- Run `cargo xtask rogues-den-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::rogues_den::`; the live binding runs live_world's `roguesden` scenario. Preserve the 785 cases (3254
  operations).
- Keep the original's quirks: the level is read twice (the check, then `success`); the chance is
  `ceil((level * 50 - 50 * mod) / 50 / 3 * 4)` with `mod` 8 with a stethoscope (5560) held and 17 without, against
  `RandomFunction.random(99)`; the lock (4), the message and the animation (2248 success, 2247 failure) come
  before the `Pulse(3, player)`, which always ends after one run; a failure draws `random(3) == 1` for the trap
  (message, animation 1113, a manual hit of `random(2, 6)`, then a `Pulse(1)` that resets the animation with HIGH
  priority); a success replaces the safe with 7238 for one tick, sends "You get some loot.", gives 70 Thieving
  experience (with the player's modifier) and adds the loot; `addItem` draws the table (`random(2) == 1` gems,
  else coins), shuffles a copy with `Collections.shuffle`, draws `random(100)` and always takes the shuffled
  first entry, except a diamond (1617) above its rate of 7, which becomes 20 coins; the loot's add result is
  ignored (a full inventory loses it; the free-slot check runs only before the crack); the trap's registered
  option is "disarm" but the switch has only "search", so "disarm" does nothing and still answers true (the
  "search" branch, animation 2244 and its message, is reachable only through `handle` directly). In the cache the
  trap's only option is "Search" (its fifth), so no client sends "disarm" and the plugin never runs for the trap;
  the trap's "Search" goes wherever the other handlers send it, which this port does not change; the door's line
  is `sendDialogues(2266, null, ...)`, Brian O'Richard with the default expression.

## Evidence, and what it does not show

- `fixtures/rogues-den/oracle.jsonl` (785 cases, 3254 operations) is recorded by `oracle/rogues-den/generate.py`
  (`cargo xtask rogues-den-oracle`): ThievingGuidePlugin and Pulse compiled unchanged with JDK 11 over recording
  adapters (Player, Skills, the inventory, the packet dispatch, ImpactHandler, the dialogue interpreter,
  RandomFunction answered from each case's declared draws, ChanceItem, Scenery, SceneryBuilder, SceneryDefinition
  and the pulser); `Collections.shuffle` is the JDK's with its private generator seeded per case. The driver runs
  every pending pulse's `update` once a tick, in submission order. The cases: the registrations; every option on
  each den id and another; the level and free-slot checks; the success roll around the chance at six levels with
  and without the stethoscope; the trap untriggered and triggered with each hit; the loot for both tables over 24
  shuffle seeds and every band of the roll; a full inventory; the player leaving before each tick; two cracks in
  a row. `tests/rogues_den.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): the option dispatch, the pulse runner, the scenery
  replacement, the hit, the lock, the inventory, the dialogue or the experience in a world.

## Live world

`world/live/items/rogues_den.rs`: `DenPlugin`, the plugin object on the three definitions' handlers (installed
when the class scan names the class), dispatched from the scenery option (`SceneryPlugin::RoguesDen`, no
`getDestination` override); its pulses are world pulses of `GameWorld.Pulser` whose bodies run in live/host.rs's
chain and stop when their player logs out. The host: the dynamic Thieving level, the canonical inventory
(`add(item, true, -1)`), the player's dialogue interpreter, the lock, `player.animate`, the impact handler's
manual hit, the experience, `Scenery.transform` and `SceneryBuilder.replace` (temporary, one tick) over the
cache scene, and the world's shared generators for RandomFunction and `Collections.shuffle`. The reset pulse
of a player who has left is dropped (the original animates the removed player object, which no one sees).

live_world `roguesden`: `rdlow` (Thieving 1) is refused the safe; `rdcracker` (Thieving 99, which always
succeeds) cracks a safe for the loot and the experience and gets Brian O'Richard's line at the door. No check
covers the failure path (a level that can fail is random), the trap's damage or the cracked safe's scenery.

## Not ported

BrianORichardDialogue and MartinThwaitDialogue (the den's NPCs keep the answers they had). There is no maze in
the reference to port.
