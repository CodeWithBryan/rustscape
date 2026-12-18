# Canoes (`world::canoe`)

Scope: the pinned `content/global/travel/canoe/CanoeListener.kt` (`CanoeListener`): the canoe stations along the
River Lum (Lumbridge, the Champions' Guild, Barbarian Village, Edgeville; the Wilderness Pond as a destination), their
destination overrides, the station sceneries' "chop-down", "shape-canoe", "float canoe"/"float log"/"float waka" and
"paddle log"/"paddle canoe" options with their queued scripts, the shaping interface 52 (onOpen and buttons, the
shaping `Pulse(3)` with its Woodcutting success roll and experience) and the station map 53 (onOpen and buttons, the
ride's `Pulse()`: the travel interface 758, the teleport, the fade and the sinking canoe).

| original | here |
|---|---|
| `defineDestinationOverrides`, `defineListeners`, `defineInterfaceListeners` (in the class scan's order) | `REGISTRATIONS`, `define` |
| the two `setDest` lambdas | `destination` |
| the four `on(stationIdArray, SCENERY, ...)` lambdas | `Handler`, `handle` |
| their `queueScript` lambdas (chop-down, float) | `Script`, `script` |
| `onOpen(CANOE_SHAPING_INTERFACE)`, `on(CANOE_SHAPING_INTERFACE)` | `open_shaping`, `shaping_button` |
| `onOpen(CANOE_DESTINATION_INTERFACE)`, `on(CANOE_DESTINATION_INTERFACE)` | `open_destinations`, `destination_button` |
| the shaping `Pulse(3)` and the ride's `Pulse()` (`pulse()`) | `CanoePulse`, `pulse` |
| `getAxeAnimation`, `checkSuccess` | `axe_animation`, `check_success` |
| `CanoeStationSceneries`, `Canoes`, `CanoeStationLocations` (`getCanoeStationbyLocation`) | `STATION_SCENERIES`, `CANOES`, `STATIONS` (`station_by_location`) |

Every call outside the class is a `Host` method named after the call. `SkillingTool` is
`world::gathering::tools::Tool`; `getSkillSuccessChance` is `gathering::random::skill_success_chance`.

## The corpus

`oracle/canoe` compiles CanoeListener unchanged with Pulse, Animation, IntType and Script.kt (Kotlin 1.8.20, JDK 11,
ConstLib 1.4.28), each case in a class loader of its own. SkillingTool's constants, `RandomFunction.randomDouble` and
`getSkillSuccessChance`, Skills' constants, `Animator.Priority`, `Location.regionId` and `transform(Location)` are
pinned text spliced into adapter shells; `ThreadLocalRandom` is the JDK's own with its seed set per case (the case's
`tlrSeed`), replayed by `drop_tables::random::ThreadLocalRandom`. ContentAPI, `SkillingTool.getHatchet` (the case's
tool by constant name), the scenery definition's `configFile`, the animation durations, the familiar manager, the
interface manager's tabs, the minimap packet and `SceneryBuilder.add` are recording adapters answered from declared
state. The driver calls each registered lambda, runs a queued script stage by stage and a pulse's `pulse()` tick by
tick: the queue's and the pulse manager's scheduling are not established by the corpus. `fixtures/canoe` has 334
cases; `tests/canoe.rs` replays them.

## The live binding

`world/live/items/agility/canoe.rs` installs the class in `rs09-server --world` when the class scan names it
(agility's `install_agility_listeners`), over the agility binding's host: the scenery lambdas as `CanoeFn` listener
values (live/items.rs `invoke_on`), the overrides as `CanoeDest` (live/talk.rs `listener_movement`, evaluated when the
movement is made: the station's tile does not depend on where anything stands), the scripts as
`scripts::Queued::Canoe`, the interface listeners as `CanoeIface` (live/inner.rs `listener_open`, live/buttons.rs),
and both pulses as the agility binding's `Kept::Canoe` on the player's pulse manager (STANDARD, no node checks). The
station varbit is the clicked child's definition's `configFileId` (the wrapper's, set by `getChildObject`, as in the
original). `setVarbit` is the player's varbit, `animateScenery(player, ..)` the AnimateObjectPacket to the player,
`animateScenery(scenery, ..)` the chunk's AnimateObjectUpdateFlag, `SceneryBuilder.add(.., 3)` a temporary scenery,
`randomDouble` the world's ThreadLocalRandom, `getFamiliarBoost` the current familiar's boost, `rewardXP`
`addExperience(skill, xp)`.

Deviations of the binding, each scoped to the live world:

- The onOpens of 52 and 53 run right after this binding's `openInterface` returns; an open of those interfaces from
  anywhere else is refused by name ("CanoeListener's onOpen(..) outside its openInterface").

## Not ported

- Nothing outside CanoeListener: the Lumbridge diary's "Make a Waka Canoe" task has no hook in the class.

## Rules for changes

- Run `cargo xtask canoe-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all suite::canoe::`; the
  live binding runs live_world's `canoe` scenario. Preserve the 334 cases.
- Keep the original's quirks: the chop-down reads the hatchet and the clicked child's `configFile` before its level
  check, and a missing `configFile` throws only in the script's first stage (after the animator stops); the
  shaping onOpen asks the static level once per canoe; an unknown shaping button closes the interface, then throws;
  the shaping button's station varbit defaults to 1839 when no shape-canoe set it; the black axe halves both tier
  modifiers; the success roll is `randomDouble(100.0) < getSkillSuccessChance(low, high, dynamic + boost)` over the
  tool's ordinal; the map's unknown buttons ride to Lumbridge; the ride's `when` tests the counter against
  `duration + 1` before `duration + 1 + fade` (with a fade of no ticks the teleport's branch takes that tick and the
  ride never ends), compares the counter before its increment and ends only on equality; the ride's end always adds `A_SINKING_CANOE_12159` (rotation 1, 3
  ticks) whatever the canoe and resets the origin's varbit (varbit 0 from the Wilderness).
