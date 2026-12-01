# `FredChestListener`

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved.

- FredChestListener (docs/fred-chest-listener.md): preserve the 22 cases (14 designed, 8 distinct injected
  failures). Keep the three registrations in order; Open's and Shut's lambdas capture the instance (they read the
  class's `OPEN`/`SHUT`: `Handler::capturing`, new labels for a second instance) and Search's does not; the cast
  before the location read before `replaceScenery(node.asScenery(), other, -1, node.location)`; Search's one
  `sendMessage`; every handler's true. Run `cargo xtask fred-chest-listener-oracle --check`,
  `suite::content_listeners::lumbridge::fred_chest_listener`, content_registry and the live_world `fredchest`
  scenario.

## Overview

The original FredChestListener (`content/region/misthalin/lumbridge/handlers/FredChestListener.kt`), ported to
`world::content::lumbridge::fred_chest_listener` through the listener kit (docs/content-porting.md, "The listener
kit") and checked against its own JVM corpus (`oracle/fred-chest-listener`, `fixtures/fred-chest-listener`): the chest
in Fred the Farmer's house. It is the listener kit's scenery port.

## What is ported

`defineListeners()`:

- `on(SHUT = 37009, SCENERY, "open")`: `replaceScenery(node.asScenery(), OPEN, -1, node.location)`; true.
- `on(OPEN = 37010, SCENERY, "shut")`: `replaceScenery(node.asScenery(), SHUT, -1, node.location)`; true.
- `on(OPEN, SCENERY, "search")`: `sendMessage(player, "You search the chest but find nothing.")`; true.

The class is live. In the map the closed chest stands at (3192, 3273, 0); the live_world `fredchest` scenario
(tests/live_listeners/fredchest.toml) opens it (37010 is added there), searches it (the message) and shuts it (37009 is
back).

## The corpus

`cargo xtask fred-chest-listener-oracle --check` reproduces the fixture; `cargo test -p rs09-server --test all
suite::content_listeners::lumbridge::fred_chest_listener` replays it natively. 22 cases: 14 designed and 8 injected
failures; 45 actions, 88 recorded calls.

The designed cases: the registration; each option; open, search and shut in turn; the options in the client's case;
each option on the chest that does not have it; Open and Search on an NPC and Shut on the player (Open's and Shut's
cast fails, a ClassCastException; Search never casts); firing before registration; the class registered twice (Open's
and Shut's lambdas are new objects, Search's is the same).

The failures: 3 fail a registration, 2 the scenery location read, 2 `replaceScenery` and 1 Search's `sendMessage`.

## Services

- `node.location` of a scenery: `ListenerHost::scenery_location` (recorded "sceneryLocation"); live, the scene
  object's location.
- `replaceScenery(scenery, with, forTicks, loc)`: `ListenerHost::replace_scenery` (recorded "replaceScenery" with its
  arguments); live, SceneryBuilder.replace over the scene then the replaced object made inactive (as the everyday item
  handlers' binding).
- `sendMessage(player, text)`: the dialogue host's `api_message`.

## Not covered

SceneryBuilder itself (the corpus records the call, the scenery library has its own corpus); the registry's lookups,
locks, events and movement; packet bytes.
