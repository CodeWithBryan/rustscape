# Firemaking (`world::firemaking`)

Scope: the pinned `content/global/skill/firemaking`.

| original | here |
|---|---|
| `Log` (the 18 constants, `forId`) | `LOG_VALUES`, `log_for_id` |
| `FireMakingPulse` (a tinderbox) and `BarbFirePulse` (a bow), with `SkillPulse`'s `start`, `pulse` and `stop` | `Pulse` with `Kind::Tinderbox` and `Kind::Bow` |
| `FiremakingListener`'s `logs` and `bows` | `LOGS`, `BOWS` |

The bodies are functions over `firemaking::Host`; every call the original
makes outside these classes is a required method with no default.

## Evidence, and what it does not show

**There is no JVM differential corpus for this module.** It was ported by
reading the pinned sources.

- `cargo test -p rs09-server --lib firemaking`: a recording host written
  from the same sources checks the calls of the main branches in order (an
  inventory log lit on the third tick, a log lit at once after a recent
  fire, a failed roll, each refusal's message, a log already on the ground,
  the bow's training and level checks and its training progress, the bow's
  silent refusal of cursed magic logs and jogre bones). It shows agreement
  with one reading of the sources, not with the original classes running.
- The live world's `gather` scenario (`firelog`) lights two logs with a
  tinderbox and waits for the first fire's ashes; `groundfire` lights a
  dropped log by its "light" option and another by a tinderbox used on it.
  Nothing live uses a bow.

## Kept quirks

- `SkillPulse.stop()` sends "The fire catches and the logs begin to burn."
  whenever the pulse stops, including when a requirement fails mid-pulse.
- `BarbFirePulse.createFire`'s `face(player, fireObject)` does nothing (a
  Scenery is neither of that function's cases), so only the tinderbox pulse
  turns the player to the fire.
- Pyre logs and the other listed logs that are no `Log` constant start a
  pulse that fails its first check without a message.
- The success roll divides by the log's level (or barbarian level), so a
  jogre bone or cursed log's barbarian level of -1 never reaches it.

## In the live world

`world/live/items/firemaking.rs` installs the listener's five
registrations in source order (a tinderbox or a bow used with logs in the
inventory, the same on logs on the ground, and the ground logs' "light"
option) and runs the pulses.

- The fire is `SceneryBuilder.add(object, life, ash)` over the scene. The
  ashes are created by a content tick listener when the scene's pulse hands
  the ash back, on the tick the fire goes out or the next one.
- The ground registrations: the ground item option packet asks the
  world's InteractionListeners for a GROUNDITEM `on` listener after
  PluginInteractionManager (world/live/ground_items.rs `ground_listeners`);
  its answer is computed in the packet (false only for an
  interaction-locked player) and the run (the MovementPulse to the item,
  DestinationFlag.ITEM, then the lambda) is deferred to right after the
  packet's kernel (`Live::ground_listener_run`). The use-with packet on a
  ground item reaches the GROUNDITEM use-with registrations through the
  packet handler's listener step. The pulse's node is the ground item
  (`with.asItem()`, slot -1) and the pulse gets it as `groundItem`, so
  nothing is dropped. ITEM `on` listeners for a ground item's option are not
  asked in the live world (a recorded default answer); live_world
  `groundfire` lights a dropped log by "light" and one by a tinderbox used
  on it. There is still no JVM corpus for firemaking.
- `LitFireEvent` is dispatched (docs/entity-events.md); the diary and
  tutorial hooks that listen for it are content and not registered. `replaceSlot` is joined only for an unstacked log.
- Cooking on a lit fire is not checked.
