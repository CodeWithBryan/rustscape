# `SawmillListener`

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved.

- SawmillListener (docs/sawmill-listener.md): preserve the 36 cases (17 designed, 19 distinct injected failures).
  Keep the three `on` registrations then the `setDest` one, all in `defineListeners` (none in
  `defineDestinationOverrides`); Talk-to's `dialogueInterpreter.open(4250, node)` (the interpreter read first, its
  answer ignored), Buy-plank's `interfaceManager.open(Component(403))` (the manager read, then the component, then the
  open), Trade's `node.asNpc().openShop(player)` (its answer ignored); every handler's true; the override's
  `Location.create(3302, 3491, 0)` for every option. Run `cargo xtask sawmill-listener-oracle --check`,
  `suite::content_listeners::varrock::sawmill_listener`, content_registry and the live_world `sawmill` scenario.

## Overview

The original SawmillListener (`content/region/misthalin/varrock/handlers/SawmillListener.kt`), ported to
`world::content::varrock::sawmill_listener` through the listener kit (docs/content-porting.md, "The listener kit") and
checked against its own JVM corpus (`oracle/sawmill-listener`, `fixtures/sawmill-listener`): the Varrock sawmill
operator's Talk-to, Buy-plank and Trade, and the tile in front of his counter that each walks to.

## What is ported

`defineListeners()`:

- `on(4250, NPC, "talk-to")`: `player.dialogueInterpreter.open(4250, node)` (SawmillOperator's key); true.
- `on(4250, NPC, "buy-plank")`: `player.interfaceManager.open(Component(403))`, the plank interface; true.
- `on(4250, NPC, "trade")`: `node.asNpc().openShop(player)`; true.
- `setDest(NPC, intArrayOf(4250), "talk-to", "buy-plank", "trade")`: `Location.create(3302, 3491, 0)`.

The class is live. At boot its registrations go into the world's registry and its override into the destination
overrides, so each option walks to (3302, 3491) before its handler runs (the live world evaluates the override when the
walk is made, as it does for the bankers'). The live_world `sawmill` scenario (tests/live_listeners/sawmill.toml)
clicks Buy-plank (the plank interface, 403, opens) and Trade (the shop, 620, opens).

Talk-to opens the dialogue key 4250, whose plugin is SawmillOperator (another class, not ported). Live, that is a dead
end: `ListenerHost::open_dialogue` refuses the key by name (logged, counted for the refusal census) instead of the
silent false an empty registry answers; it opens once SawmillOperator is ported. The plank interface's buttons are
SawmillPlankInterface's (another class, not ported). Both are listed in docs/live-world.md.

## The corpus

`cargo xtask sawmill-listener-oracle --check` reproduces the fixture; `cargo test -p rs09-server --test all
suite::content_listeners::varrock::sawmill_listener` replays it natively. 36 cases: 17 designed and 19 injected
failures; 81 actions, 268 recorded calls.

The designed cases: the registration; each option once, Talk-to and Buy-plank twice (a new Component each time); Trade
without a shop (still true); the options in the client's case; another option; another NPC; firing before registration;
the destination of each option and of another option; every option in turn.

The failures: 4 fail a registration; 12 fail Talk-to's calls (the interpreter read and the interpreter's own
`setDialoguePlayer`, walking queue reset and pulse clear: the dialogue library's, not the listener's), 2 Buy-plank's
(the manager read, the open) and 1 Trade's `openShop`.

## Services

- `player.dialogueInterpreter.open(key, node)`: `ListenerHost::open_dialogue` with the node passed uncast
  (`Node::arg`): the interpreter read (recorded "interpreter") and the ported interpreter's open; live, a named
  refusal when no ported plugin opens.
- `interfaceManager.open(Component(id))`: `ListenerHost::open_interface` (recorded "manager", then "openInterface" with
  the new component's ref); live, `interfaces::open_id` with the world's interface context.
- `npc.openShop(player)`: `content::Services::open_shop` (shared).

## Not covered

SawmillOperator's dialogue and the plank interface's buttons (other classes); the registry's own lookups, locks, events
and movement; packet bytes.
