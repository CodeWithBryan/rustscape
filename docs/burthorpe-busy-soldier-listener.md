# `BurthorpeBusySoldierListener`

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved.

- BurthorpeBusySoldierListener (docs/burthorpe-busy-soldier-listener.md): preserve the 41 cases (20 designed, 21
  distinct injected failures). Keep the five registrations in the source's order, each an `on(intArrayOf(...))` of its
  own group with a lambda of its own (five labels; none captures the instance, so a second instance registers the
  same five function objects), the one `sendMessage` per handler and the handlers' true. Run
  `cargo xtask burthorpe-busy-soldier-listener-oracle --check`, `suite::content_listeners::asgarnia::
  burthorpe_busy_soldier_listener`, content_registry and the live_world `busysoldiers` scenario.

## Overview

The original BurthorpeBusySoldierListener (`content/region/asgarnia/burthorpe/dialogue/BurthorpeBusySoldierListener.kt`),
ported to `world::content::asgarnia::burthorpe_busy_soldier_listener` through the listener kit
(docs/content-porting.md, "The listener kit") and checked against its own JVM corpus
(`oracle/burthorpe-busy-soldier-listener`, `fixtures/burthorpe-busy-soldier-listener`). It is the listener kit's first
port: Talk-to on Burthorpe's busy NPCs answers with one message, no dialogue.

## What is ported

`defineListeners()`: five `on(intArrayOf(...), IntType.NPC, "talk-to")` registrations, one per group, each handler
calling ContentAPI `sendMessage(player, text)` and answering true:

| NPCs | Message |
| --- | --- |
| Sergeants 1061, 1062 | The Sergeant is busy training the soldiers. |
| Soldiers training 1063, 1064 | The soldier is busy training. |
| Soldiers eating 1066, 1067, 1068 | The soldier is busy eating. |
| Archers 1073, 1074 | The archer won't talk whilst on duty. |
| Guards 1076, 1077 | The guard won't talk whilst on duty. |

The class is live (`LISTENER`, `live: true`): `Live::install_ported_listeners` runs `defineListeners` at boot into the
world's InteractionListeners registry, and Talk-to on these NPCs now reaches this listener (an id's own listener comes
before NPCTalkListener's generic "talk-to", as in the original) instead of NPCTalkListener's `open(id)`, which answers
false. The live_world `busysoldiers` scenario (tests/live_listeners/busysoldiers.toml) clicks Talk-to on a sergeant,
a training soldier and an eating soldier and waits for each message.

## The corpus

`cargo xtask burthorpe-busy-soldier-listener-oracle --check` (Python, JDK 11, the pinned reference and ConstLib 1.4.28)
compiles the source unchanged over the listener kit and reproduces the fixture; `cargo test -p rs09-server --test all
suite::content_listeners::asgarnia::burthorpe_busy_soldier_listener` replays it natively. 41 cases: 20 designed and 21
injected failures; 81 actions, 242 recorded calls.

The designed cases: the registration; Talk-to on each of the eleven NPCs; twice on one; the option in other cases
("Talk-to", "TALK-TO": the registry lowercases); another option; an unregistered NPC (1065); Talk-to before
registration; every group in turn; the class registered twice (the same five labels: the lambdas capture nothing).

The failures: 10 fail a registration (each of the five in turn, from the registration case and from the second
definition) and leave the earlier registrations in place; 11 fail the handler's `sendMessage`.

## Services

- `sendMessage(player, text)`: the dialogue host's `api_message` (`banker::BankHost`), recorded "apiMessage"; live,
  the player's game message.

## Not covered

The registry's own lookups, interaction locks, events and the walk to the NPC (interaction-listeners-oracle, and the
live world's listener movement); packet bytes.
