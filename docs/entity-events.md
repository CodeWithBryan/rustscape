# Entity event hooks

`crates/server/src/world/entity_events.rs` is the original's per-entity
event hook machinery: `Entity.hook`, `Entity.unhook` and `Entity.dispatch`
(core/game/node/entity/Entity.java) over the 35 event classes of
core/game/event/Events.kt.

An entity keeps `HashMap<Class<?>, ArrayList<EventHook>> hooks`.

- `hook(Class, hook)`: the class's list is created if absent, the hook is
  appended unless the list already `contains` it, and the list is stored
  under the class either way. `contains` and `remove` compare by reference
  identity (no hook class in the pinned source overrides `equals`). So a hook
  is in a list at most once, can be in several classes' lists, and keeps the
  position of its first registration. `hook(Event, hook)` keys by
  `event.getClass()`.
- `unhook(hook)`: the first occurrence leaves every list; a list emptied
  this way stays in the map (the corpus shows the empty key).
- `dispatch(event)`: only the event's exact class is looked up (a hook
  stored under the `Event` interface or `Object` never runs). The list is
  copied before any hook runs, then each hook of the copy runs in order:
  a hook unhooked by an earlier one (or by itself) during the dispatch
  still runs this time, a hook added during the dispatch (to this or
  another list) does not, and a hook re-added after unhooking itself moves
  to the end for the next dispatch. A failing hook ends the dispatch with
  its exception; the mutations made before it stay. Nested dispatches take
  their own copies.

The map's own iteration order (a HashMap over class identity hashes) is
seen only by `unhook`, which removes by identity without calling into a
hook, so it is not observable and the port does not reproduce it.

The library is `Hooks<K, H>` (the map), the `Hook` trait (identity), the
`Host` trait (the entity's map, `event.getClass()` and the hook bodies) and
the functions `dispatch`, `hook`, `hook_event` and `unhook`. `EventClass`
lists the 35 classes in declaration order with their simple names.

## Corpus

`cargo xtask entity-events-oracle --check` (Python, JDK 11) compiles
`core/game/event/Event.kt`, `EventHook.kt`, `Events.kt` and
`core/api/Event.kt` unchanged with Kotlin 1.8.20, and inserts the `hooks`
field and the four members (`dispatch`, `unhook`, both `hook`s) verbatim
from Entity.java into an otherwise empty `Entity` adapter. The types
Events.kt names are empty adapters. Hooks are scripted `EventHook`
implementations: each carries one action list per call (hook by class, by
an event instance or by a `core.api.Event` constant, unhook, a nested
dispatch, a throw). The corpus records every hook call in order with the
entity and the event instance it was given, and each entity's map after
every operation (keys by simple name, lists in order, empty lists kept).

520 cases: 23 designed (order, duplicates, a hook under two classes, the
`core.api.Event` constants, missing and empty keys, exact class keys, two
entities, every class, self-unhook, unhooking earlier and later hooks,
adding during a dispatch, re-hooking, nested dispatches on the same and
another entity, a throwing hook, a nested throw, DialogueLabeller's
self-unhooking close hook), 400 random scripts over two entities and five
hooks, and 97 with an injected failure at every hook call of the designed
cases. `fixtures/entity-events/provenance.json` also holds the event class
names read from Events.kt, which the replay compares with `EventClass`.

`cargo test -p rs09-server --test all suite::entity_events::` replays every case through
the library.

Not covered by the corpus: the hook bodies (each is its owner's: the
dialogue DSL's close hook is dialogue-dsl-oracle's, the timers' hooks are
content-timers-oracle's, DarkZone's is wilderness-oracle's), Entity's
construction and `clear`, and the dispatch sites.

## Live world

`world/live/events.rs` installs it in `rs09-server --world`
(docs/live-world.md, "entity events"): one map per entity in
`Inner::entity_hooks`, holding the hooks the engine registers there
(DialogueLabeller.afterClose's close hook, the SkillRestore and
SpellbookSwap timers' hooks, DarkZone's UsedWith hook), and a dispatch at
each original dispatch site the live world reaches. Content hooks are
registered by login listeners, quests, cutscenes and random events, none of
which is ported, so a dispatch reaches only the engine's hooks. The live
binding has no JVM corpus of its own. Two live_world scenarios check it:

- `prayerhook`: a dispatch reaching SkillRestore's PrayerActivatedEvent hook
  (the hitpoint 50 ticks after Rapid Heal, not 100 ticks after login).
- `events`: a test probe (`boot::Options::event_probe`, empty in
  `rs09-server`) hooks every class but Tick on the named players and tells
  each dispatch as a game message at the dispatch, so its frame index
  orders it against the handler's frames: ButtonClickEvent before the
  prayer listener's varp; the item option's InteractionEvent "wield" and
  InteractionListeners.run's "equip" before ItemEquipEvent (whose slot is
  the item's inventory slot, as the original passes `item.slot`);
  ItemUnequipEvent on Remove; UseWithEvent before firemaking's first
  message; the banker's InteractionEvent "bank" before the bank's
  InterfaceOpenEvent, which comes after the component is sent;
  InterfaceCloseEvent on Close; and in a DarkZone (Lumbridge swamp caves
  with a lit candle) DarkZone's UsedWith hook running with the use-with
  after it. DialogueOpen/OptionSelection are not probed.

Hooks are cleared with their entity: a player's map at logout (the one
path that frees a player slot, server.rs through `round_logout`), an NPC's
in `npc_clear`. Node identities are never reused
(`player_walk::State::allocate_node`), so a new entity never sees an old
map.

Engine hooks observe the action that dispatches them and must not abort
it: DarkZone's tinderbox task (`runTask`'s two-tick `checkDarkArea`) is a
named skip, not a refusal. SpellbookSwap's DialogueCloseEvent hook reads
the closed plugin's ids when it runs; it never starts here (the Lunar book
is not ported).
