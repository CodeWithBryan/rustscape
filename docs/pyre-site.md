# Barbarian pyre ships (`world::pyre_site`)

Scope: `content/region/kandarin/handlers/PyreSiteListener.kt` at the pinned
revision: the pyre site's (25286) "construct" option with its checks, the
ritual's queued script (the carved logs and the pyre boat beside the site,
the logs and bones taken, the Crafting and Firemaking experience, the
spirit, the reward roll and the prayer bonus charges), the destination
override it declares, and its two NPC classes, FerociousBarbarianNPC
(`handleTickActions`, `isAttackable`, `finalizeDeath`) and
PeacefulBarbarianNPC (no override). This is the barbarian training's
Firemaking stage: Otto's `pyre_ship` labels (`dialogue_dsl::otto`) start it
(`barbtraining:pyreship` 1) and finish it (3, after the ship sets 2), and
BoneBuryListener spends the bonus charges (`world::bone_burying`).

| original | here |
|---|---|
| `on(PYRE_SITE, SCENERY, "construct")` | `construct` |
| `ritual` (up to the queued script) and its `queueScript` lambda | `start_ritual`, `ritual` (one call per stage, the lambda's holders in `Ritual`) |
| `setDest(SCENERY, intArrayOf(PYRE_SITE))` | `destination` |
| `replace`, `getLocation`, `getRandomItem`, `getAnimation` | `replace`, `ship_location`, `random_item`, `Tool::animation` |
| `LogType` (with `getType`) | `LogType` |
| FerociousBarbarianNPC `handleTickActions`, `isAttackable`, `finalizeDeath` | `ferocious_tick`, `ferocious_attackable`, `ferocious_death` |

## Rules for changes

- Run `cargo xtask pyre-site-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::pyre_site::`. Preserve the 152 cases (1283
  operations). After changing the live binding
  (`world/live/items/pyre_site.rs`) run the live_world `pyreship` scenario.
- Keep the original's quirks: `face(player, obj)` faces nothing (a Scenery
  is neither a Location nor an Entity); `setDest` names no option, so the
  original's `addDestOverrides` registers no override and the walk to the
  site is the ordinary one; the ship is placed with rotation 4 at x 2503
  and 1 elsewhere; the site is only re-added when the ship stood on the
  site's own tile (the site at 2503,3498 facing west); `usedLocations` is
  one list for the whole world, freed at the script's last stage; the logs
  and bones are taken at stage 4 only if both are still held, and the ship
  burns anyway; a null `getChanceItem` throws after the spirit and the
  messages; `LogType.level` is never checked.

## The corpus

`oracle/pyre-site` compiles PyreSiteListener.kt and BarbarianTraining.kt
unchanged over adapters (the scope string in `fixtures/pyre-site/provenance.json`
lists them): the player, NPC and AbstractNPC, Scenery and Direction,
Location, SceneryBuilder, Animation durations, `SkillingTool.getHatchet`,
`RandomFunction.roll` and `getChanceItem`, and the ContentAPI members the
listener calls answer from declared state and record every effect. The
cases cover every check in order, every log type and axe, both bones, every
reward index and none, the dragon full helm, every special site position
and rotation, the southern spirit offset, items gone before stage 4, the
site in use for another player and freed at the end, and the ferocious
spirit's tick (near, far, other plane, inactive target, no target),
`isAttackable` and `finalizeDeath`.

## Live world

`world/live/items/pyre_site.rs` installs the "construct" lambda (if the
content scan names PyreSiteListener) and answers the Host:

- The ritual is a queued script of the player's ScriptProcessor
  (`scripts::Queued::PyreSite`, the ritual kept in `round.pyre` by id with
  the ship scenery it built); the ship is `SceneryBuilder.add`/`replace`/
  `remove` over the scene.
- `SkillingTool.getHatchet` is checked with the gathering tools' table
  (static Woodcutting level, the weapon slot, the inventory; the inferno
  adze at Firemaking 92).
- The spirits are transient NPCs; FerociousBarbarianNPC's
  `handleTickActions` runs in place of the NPC's inside the NPC tick
  (`npcs::npc_tick_of`, the kernel's behaviour query answering false for
  752), so `Entity.tick` (walking, timers, masks) still runs; its
  `isAttackable` answers before
  the NPC's (`combat/host.rs`) and its `finalizeDeath` runs the NPC's, then
  removes the target's attribute (`subclasses::npc_finalize_death`). The
  `barbtraining:ferocious-spirit` attribute holds an NPC, so it lives in
  `round.pyre`, not the player's attribute store (it is not saved in the
  original either); `round_logout` drops the player's entry, as the
  attribute goes with the original's Player.
- The reward is `global_items2::random::get_chance_item` over the shared
  generators; the dragon full helm's news is `Repository.sendNews`; the
  arctic pine's Fremennik hard task is the diary manager's `finishTask`.

live_world `pyreship`: see the scenario's module doc.

## Not ported

- All Fired Up, which also burns logs, is `docs/all-fired-up.md`.
- The Ancient Cavern's whirlpool (AncientCavern), which reads
  `barbtraining:pyreship`, is its own port: docs/ancient-cavern.md.
