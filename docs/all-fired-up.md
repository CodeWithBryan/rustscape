# All Fired Up's beacon network (`world::all_fired_up`)

Scope: the pinned `content/minigame/allfiredup/**` (`AFUBeacon` with
`BeaconState`, `AFUBeaconListeners` in AFUBeaconHandler.kt with its three
queued scripts, `AFUTimer`, `AFURepairClimbHandler` with
`RepairClimbObject`, `BeaconTenderDialogue`, `KingRoaldAFUMiniDialogue`) and
`content/region/misthalin/varrock/dialogue/KingRoaldDialogue.kt` (defined by
ShieldofArrav's `newInstance`), which routes to the mini-game file, and
Priest in Peril's file `KingRoaldPIPDialogue` (the quest offered and started,
the dog's death reported: docs/priest-in-peril.md). The All
Fired Up quest itself (`AllFiredUp`, `BlazeSharpeyeDialogue`,
`SquireFyreDialogue`, `KingRoaldAFUDialogue`) is not part of it.

| original | here |
|---|---|
| AFUBeacon, `forLocation`, `getState` | `Beacon`, `for_location`, `state` |
| AFUBeaconListeners' `on(SCENERY, "add-logs", "light")` | `beacon_option` |
| `fillBeacon`, `lightBeacon`, `restoreBeacon` and their scripts | `Script`, `script` |
| AFUTimer `run`, `addTime`, `getLitBeacons`, `getBonusExperience` | `timer_run`, `add_time`, `lit_beacons`, `bonus_experience` (the timer itself: `timers::content::Kind::AfuTimer`) |
| AFURepairClimbHandler "repair", "climb", `isRepaired` | `repair_option`, `climb_option`, `is_repaired`, `Rco` |
| BeaconTenderDialogue | `Tender`, `tender_open`, `tender_handle` |
| KingRoaldPIPDialogue | `pip_handle` (from `roald_handle`; its stage is the `File::Quest` stage) |
| KingRoaldDialogue and KingRoaldAFUMiniDialogue | `Roald`, `File`, `roald_open`, `roald_handle` |

## Rules for changes

- Run `cargo xtask all-fired-up-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::all_fired_up::`. Preserve the 259 cases
  (1324 operations). After changing `Kind::AfuTimer` also run
  `suite::content_timers::` (docs/content-timers.md), and after changing the
  live binding the live_world `allfiredup` scenario.
- Keep the original's quirks: the queued fill, light and restore scripts do
  their work at stage 0 (the animation and the delay only at stage 1,
  which never runs after `stopExecuting`); `hasRequirement(ALL_FIRED_UP)`
  gates "repair" on the quest's requirements (Priest in Peril, Firemaking
  43), not its completion, and "climb" is not gated at all; a climb whose
  player is near no rock falls back to the GWD object with no destination
  (NullPointerException); `restoreBeacon` animates LIGHT_ANIM but locks for
  FILL_ANIM's duration; the beacon a location does not name is
  RIVER_SALVE with a warning; the quest stage set while lighting is
  monotonic (`setQuestStage`); `removeAttribute("/save:beacon:N:...")`
  removes nothing (GameAttributes.removeAttribute compares the raw key, so
  the logs ids stay saved); the tender's stage 1000 closes on the next
  click; King Roald's END_DIALOGUE check reads his loaded file's stage
  first.

## Evidence, and what it does not show

- `fixtures/all-fired-up/oracle.jsonl` (271 cases) is
  recorded by `oracle/all-fired-up/generate.py` (`cargo xtask
  all-fired-up-oracle`): the eight classes above with `Quests.kt`,
  `NailType.java`, `DialUtils.kt`, `DialogueConst.kt` and `Globals.kt`
  compiled unchanged with Kotlin 1.8.20 (JDK 11) over recording adapters
  (scope in the provenance). `tests/all_fired_up.rs` replays every case
  over this module.
- Not established by the corpus: script scheduling, the timer's ticking in
  a world, force movement, the dialogue interpreter's components.

## Live world

`world/live/items/all_fired_up.rs` binds the module when the class scans
name the classes: AFUBeaconListeners' generic "add-logs" and "light" on
scenery (any scenery with those options, as the original's `on(SCENERY,
...)`), its queued scripts (`scripts::Queued::AllFiredUp`), the AFUTimer
(registered and saved as a content timer; its run is
`Live::afu_timer_run`), AFURepairClimbHandler's "repair" (38480, 38470,
38494) and "climb" (38469, 38471, 38486, 38481; ForceMovement with the
rock's animation as both start and walk animation and `endAnimation`
`Animation(-1)`), BeaconTenderDialogue (8065 to 8076) and KingRoaldDialogue
(648, 2590, 5838; installed when ShieldofArrav is scanned). The keepers
morph (8067 is a wrapper with varbit 5134): the tender's `npc` is the child
the world NPC shows the player and speaks as that child; an `NPC(keeper)`
made by the beacon handler was never initialised and shows itself. King Roald's
DialogueFile is kept in the plugin's fields and the plugin's stage is set to
END_DIALOGUE when the file or the plugin ends, which is what the
interpreter's check reads. The binding has no JVM corpus of its own.

Dialogue explorer: `crates/headless/explore/all-fired-up.toml` (the Jolly Boar
keeper without a lit beacon, the Monastery keeper at Prayer 1 and 53, Nanuq at
Summoning 1, King Roald with a saved `afu-mini:ring`; 6 paths, all ok).

live_world `allfiredup`: see the scenario's module doc
(`crates/server/tests/live_world/all_fired_up.rs`).

## Not ported

- The All Fired Up quest (AllFiredUp, BlazeSharpeyeDialogue,
  SquireFyreDialogue) and one of the three quest files King Roald opens:
  KingRoaldAFUDialogue is refused by name in the live world when its `handle` is reached
  (KingRoaldPIPDialogue and Shield of Arrav's KingRoaldArravDialogue are ported: `pip_handle`, `arrav_handle`).
