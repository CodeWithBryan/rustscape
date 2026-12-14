# Blast Furnace (`world::blast_furnace`)

Scope: the pinned `content/minigame/blastfurnace` classes and KeldagrimPlugin's
`BlastFurnaceDoorDialogue`: `BlastFurnace` (the MapArea's `areaEnter`/`areaLeave`,
PersistPlayer's `savePlayer`/`parsePlayer`, the TickListener's `tick` with the pumper,
the pedaler, the visuals and the bars, and the companion's `placeAllOre`,
`getPlayerState`, `addOreToBelt`, the belt counts, `getNeededCoal`, `getBarForOreId`,
`getNpcForOre`, `getEntranceFee`, `enter`, `insideBorders`), `BlastConsts`,
`BlastState`, `BFOreContainer`, `BFPlayerState`, `BFBeltOre`, `BFSceneryController`,
`BFTempEntranceTimer`, `BlastFurnaceListeners` (the stairs, the pump and the pedals
with their pulses and `forceMove` callbacks, the coke, the stove, the belt and its
DialogueFile, ore on the belt, the gauge, the dispenser, water on the dispenser, the
four repairs, the sink, the two destinations) and `BlastFurnaceInterfaceListener`
(the bar stock 28 and the gauge 30); and `BlastFurnaceForemanNPC`
(content/region/misc/keldagrim/dialogue: `getIds`, `construct`, `handleTickActions`).

| original | here |
|---|---|
| `BFOreContainer` | `OreContainer` |
| `BlastState`, `RandomFunction.roll` | `BlastState`, `roll` |
| `BlastFurnace` companion statics | `Furnace` (`players`, `states` by uid, `state`, `pedaler`, `pumper`), held by the caller |
| `BlastFurnace.tick`, `areaEnter`, `areaLeave`, `savePlayer`, `parsePlayer` | `tick`, `area_enter`, `area_leave`, `save_player`, `parse_player` |
| `BFPlayerState` | `PlayerState` with `process_ores`, `claim_bars`, `set_bar_claim_varbits`, `cool_bars`, `check_bars`, `state_json` |
| `BFBeltOre` | `BeltOre` (`create_npc`, `belt_tick`) |
| `BFSceneryController` | `update_stove`, `update_breakable`, `update_animations`, `reset_all_scenery` |
| `BlastFurnaceListeners` | `registrations`, `listener`, `handle`, `ore_on_belt`, `water_on_dispenser`, `force_move_arrived`, `pulse`, `pulse_stop`, `belt_dialogue` |
| `BlastFurnaceInterfaceListener` | `open_bar_stock`, `open_gauge`, `close_gauge`, `bar_stock_button` |
| `BFTempEntranceTimer.run` | `timer_run` |
| `BlastFurnaceDoorDialogue` | `door_dialogue` |
| `BlastFurnaceForemanNPC` (`MESSAGES`, `handleTickActions`) | `FOREMAN`, `FOREMAN_MESSAGES`, `foreman_tick` (over `ForemanHost`) |

Every call outside the classes is a `Host` (and `Chat`, for the two DialogueFiles)
method named after the call.

## The live binding

`world/live/items/blast_furnace.rs` installs the furnace in `rs09-server
--world` (boot's `install_blast_furnace`): the MapArea as the zone
`BlastFurnaceMapArea` over `AREA` (players' enter and leave), the tick listener
(`content_tick_listeners`, after the implings), the PersistPlayer hook
(`bf-state` in the save, through the save's content hooks), every
`BlastFurnaceListeners` registration (scenery and item options, ore and water
use-with, the pump's and pedals' destinations), the interface listeners (onOpen 28
and 30, onClose 30, the bar stock's buttons), `BFTempEntranceTimer` as the content
timer `Kind::BlastEntrance` (docs/content-timers.md), the pump's and pedals'
`forceMove` (agility's `content_force_move`, `ForceThen::Blast`), the submitted
pulses (their `stop` overrides for the pump and pedals), the belt ore NPCs
(transient, non-walking) and the scenery swaps. The door and belt DialogueFiles are
native dialogue files. The `Furnace` statics live on `Inner::blast` and are taken out
for each library call; a call that would re-enter the furnace (a pulse stopped, a
zone entered or left, an interface opened during a call) is queued and run after it.
The door dialogue and the belt dialogue's opening stage never touch the statics, so
they run inside the listener call that opened them (`with_blast_chat`).

Deviations of the binding, each scoped to the live world:

- `queueScript(npc, 1, STRONG) { animate(npc, ORE_DEPOSIT_ANIM) }` is run by the
  furnace's tick listener on the next tick, not by the NPC's script queue.
- `removeScenery`/`addScenery` of the pump and the pedals use the scenery found at
  the tile when it is first removed (the original caches it at listener definition).
- `onClose(30)`'s `pulseManager.clear()` stops only the player's gauge pulses.
- `onOpen(28)`/`onOpen(30)` run after `openInterface` returns, not inside it; an
  `onOpen` of those interfaces opened any other way is refused (not_ported).
- `BlastFurnaceForemanNPC.handleTickActions`: its own part (the 1-in-20 roll on
  the shared generator, then `MESSAGES.random()` on the world thread's
  ThreadLocalRandom, as Kotlin's `Random.Default`, and the NPC's ForceChat) runs
  right after the NPC tick kernel, whose handleTickActions is the `super` call,
  instead of inside it (`Live::blast_foreman_tick`, live/npcs.rs). It applies to
  every NPC 2553 when the scan lists the class.

## Rules for changes

- Run `cargo xtask blast-furnace-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::blast_furnace::`. Preserve the 108 cases (5 of them the foreman's NPC).
- Keep the original's quirks: `BFOreContainer.addOre` decrements `maxAdd` only when
  ore is left, so a container with no space still takes the first ore;
  `convertToBars` reads only the first 28 slots (bronze can fill 56: the rest is
  dropped) and pairs a bronze ore with its complement anywhere in the array, already
  copied or not; `fromJson` reads only the first 28 ores; `getBarForOreId(coal)` is
  STEEL (`Bar.forOre`); BLURITE has a bar count slot but no varbit; `placeAllOre`
  walks its ore counts in `HashMap` order (`id & 15`); the pedals need Agility above
  30, the pump Strength 30 or more; the cog's repair refusal says "Craft"; the door
  dialogue answers button 20 for "No", which a two-option menu never sends (stage 3
  stays); `Location.fromString` needs three parts.
- The live binding is checked by live_world's `blastfurnace` (`RS09_LIVE_SCENARIOS=
  blastfurnace`, flocked): the stairs, the sink, the coke and stove, the gauge, ore on
  the belt, the pedals and the pump until the ore smelts (repairing what breaks),
  water on the dispenser, the bar stock's "all iron" button, the save's `bf-state`,
  the door dialogue's fee and the entrance timer. Run it, and the content timers'
  suites, after changing the binding or `Kind::BlastEntrance`.
- `playerStates` is a `HashMap<Int, _>` by uid: the pedaler's ore pass walks it in
  bucket order; `Furnace::states` is a `BTreeMap`, the same order for uids under 16
  (the corpus's), not for larger uids.

## Not ported

- Not exercised live (bound, covered by the library corpus only): the belt's
  "put-ore-on" DialogueFile, the door dialogue's "No", the refusals (levels, missing
  tools, a full stove, someone else pumping or pedalling), the hot-air damage at
  100 degrees, the area's leave on logout and the entrance timer's expiry (1000
  ticks).
- The foreman's dialogue, `BlastFurnaceForemanDialogue`, is a content-kit port of
  its own (docs/blast-furnace-foreman-dialogue.md). His NPC's chat is not exercised
  by a live_world scenario (one tick in 20, a random message): the corpus covers the
  roll and the chat, not which message is chosen (Kotlin's unseeded `Random.Default`,
  recorded as membership of `MESSAGES`).
- The corpus does not establish the area's zone (borders only), the pulses'
  scheduling, the forced movement, the dialogue framework's topic jumps, the
  interfaces' contents or `splitLines` of the dialogue texts (recorded unsplit).
