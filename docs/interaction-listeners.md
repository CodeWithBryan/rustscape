# Modern interaction listener dispatch

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For modern InteractionListeners changes, reproduce interaction-listeners-oracle
  and affected scripts/legacy-interaction/interaction-runtime/player-walk/pulses
  corpora; run interaction_listeners and those native suites plus all three examples.
  Preserve initial1168 observations and all1278 current cases. Compile the complete
  unchanged registry/interface/script sources with the declared reflection artifact.
  Retain actual native function identity/captures; no observer IDs select gameplay.
  Preserve scalar validation/bulk overwrite, partial registration, case/locale
  differences, reversed use fallback, wildcard modCount, result-discard differences,
  script/manager capture order and late IDs/zone/callback reads. No guard spans
  gameplay callbacks. Private sorted views do not establish HashMap iteration.
  Array identity hashes are explicit platform inputs. Canonical shared processor
  ownership/native objects and a real actor-clock/tick phase bridge exist;
  `rs09-server --world` runs `run` with the listener movement and arrival
  for NPC, player and scenery targets (world/live/talk.rs,
  world/live/scenery.rs) and installs a defineInteraction script in the
  player's ScriptProcessor, whose body runs with the whole world inside the
  script phase (world/live/scripts.rs: the woodcutting, mining and fishing
  listeners' handlers, and the global handlers' bank booth, chest and
  deposit box handlers in world/live/banks.rs; after touching them run the
  live_world `gather`, `booth`, `chest`, `depositbox` and `bankrefusals`
  scenarios); other defineInteraction scripts, content use-with listener
  bodies and events are still required runtime joins (only the unhandled
  use-with MovementPulse to NPCs, players and scenery is joined:
  world/live/items/use_with.rs).

## Overview

`world/interaction_listeners.rs` ports the complete InteractionListeners registry
and its three run paths. `rs09-server --world` installs it (world/live): NPC
and player listeners with their movement and arrival (talk.rs), and for scenery
the `on` listeners with their walk and the `defineInteraction` metadata
branch over the canonical script processor, whose handler runs inside the
script phase (scenery.rs, scripts.rs: the gathering listeners' handlers and the
bank booths', chests' and deposit boxes' in banks.rs; docs/live-world.md). Ported content listener classes (the
listener kit, docs/content-porting.md) register into the same registry at boot and run their handlers at arrival
through `invoke_on`/`invoke_use` and their overrides at the walk (world/live/ported/listeners.rs). The controlled examples still expose
their explicitly empty listener and script services. Existing legacy
InteractPlugin scheduling remains separate.

The1278-case JVM comparison compiles complete unchanged InteractionListeners.kt,
InteractionListener.kt, IntType.kt and Script.kt. Entity, scripts, locks, event,
zone, movement construction/run and callback bodies are mutable recording services.
The recorder invokes captured pulse bodies explicitly; those calls are not a
combined ScriptProcessor, collision-aware movement or full-world proof. The first
1168 observations are independently pinned. The declared kotlin-reflect1.5.20
dependency is pinned separately; a discarded stdlib-only draft produced different
duplicate-registration class text and is preserved in the investigation folder.

Registrations retain actual native function objects through the shared opaque
object header. Their typed payloads select behavior; observer labels never do.
Aliases retain identity, and headers expose their actual capture metadata for
later owning-world graph integration. New payloads with strong fields must trace
those fields. The registration's class name is real program metadata required by
the original instant-class rules, rather than a callback lookup key.

Preserved behavior includes scalar registration validation versus bulk overwrite,
partial registration on duplicate options/IDs, reversed item-use fallback, special
player-use lookup, specific/any/wildcard priority and retained wildcard iterator
modCount checks. A matching predicate may add a row and return its captured handler;
a false result reaches the next iterator check and fails. Private map views are
sorted diagnostic observations; their order does not establish JVM HashMap order.

Generic interaction metadata registration stores option casing unchanged even
though lookup uses ROOT lowercase. Legacy lookup and destination registration use
the current default locale. Generic destination lookup does not lowercase. The
IntArray use-metadata overload interpolates the array identity rather than its loop
element. That platform-specific identity hash is an explicit native API input;
only its private snapshot text is normalized in the oracle.

Normal actions remove weak scripts, check interaction locks, resolve a callback,
publish the ROOT option attribute and dispatch the default-locale event. Metadata
lookup follows that event and can observe newly registered handlers. It constructs
a script, captures the current script receiver for installation, then captures the
current pulse manager before movement construction. Its scenery destination flag
is null and it does not perform the legacy movement-lock check.

Legacy callbacks retain their chosen function and destination override. Arrival
reads the current zone, applies its veto, faces the current target location and
invokes the captured callback. Normal actions ignore callback booleans; direct
item-use and equip calls return them. Deferred use actions retain the original
used/with objects and flip flag, check the used-item cast after obtaining the zone,
then perform late ID reads for dispatch. Failure prefixes and reentrant receiver,
registration, result and ID changes match the JVM. No registry or wildcard guard
spans a gameplay callback.

Canonical Player ScriptProcessor ownership and actual native function/node
objects now exist; see [scripts.md](scripts.md). Its real tick/pulse phase bridge
now uses actor clocks, queues and typed native functions. Script projectile line
of sight now uses the owning scene. Required next joins are remaining
close/dialogue and modern-context services, MovementPulse arrival on
the existing world runner, real event/zone/lock
services and bank booth/banker content registration. PIN, profiles, dialogue trees,
use-with content, full game replacement and measured performance remain open.

```powershell
cargo test -p rs09-server --test all -- suite::interaction_listeners:: suite::scripts:: suite::interaction_runtime::
cargo xtask interaction-listeners-oracle --check --java-home runs/jdk11/jdk-11.0.32.1+1
```
