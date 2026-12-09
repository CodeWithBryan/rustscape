# Praying at altars (`world::prayer_altar`)

Scope: the pinned `content/global/skill/prayer/PrayerAltarListener.kt`.

| original | here |
|---|---|
| the companion's `altars` (87 scenery ids) and `boostedAltars` | `ALTARS`, `BOOSTED_ALTARS` |
| the `on(altars, IntType.SCENERY, "pray", "pray-at")` lambda and the private `pray` | `pray_at` |
| the chaos altar 412's `queueScript(player, 4, QueueStrength.STRONG)` lambda | `trap` |
| the `on(Scenery.CHAOS_ALTAR_61, IntType.SCENERY, "check")` lambda | `check` |

The bodies are functions over `prayer_altar::Host`; every call the original
makes outside the class is a required method with no default.

## Evidence, and what it does not show

- `cargo xtask prayer-altar-oracle --check` (oracle/prayer-altar) runs the
  unmodified PrayerAltarListener.kt with adapters for ContentAPI, the
  player and the event bus, and writes fixtures/prayer-altar: 52 cases, 116
  operations (`define`, `interact` with a scenery id and option, `queued`
  for the trap's script). They cover both registrations, the 87 altars and
  unregistered ids and options, full and drained points at plain and
  boosted altars, Elidinis' statuette, the tribal statue with and without
  its quest, the trap with and without a recharge, and the check at
  Merlin's Crystal stages 0, 1, 60, 69, 70, 71, 80 and 100. Every operation's result and
  the calls it made in order are recorded.
- `suite::prayer_altar::` replays every case over `world::prayer_altar`
  with a recording host answering from the case's declared state
  (oracle/prayer-altar/native.rs).
- `cargo test -p rs09-server --lib prayer_altar`: the recording host's
  own checks, kept from before the corpus.
- The live world's `gather` scenario: `prayaltar` recharges a level 43
  player from 3 points at Lumbridge church's altar (36972 at 3243,3206)
  and then reads the full points message; `praycheck` uses the chaos
  altar 61's "check" (option 2, at 3259,3381 in Varrock's Zamorak temple)
  at stage 0 and reads "An altar of the evil god Zamorak.". No live check
  reaches a boosted altar, the statuette, the tribal statue, the trap or
  the check at stage 70.

## Kept behaviour worth knowing

- The recharge is `Skills.setLevel(PRAYER, level)`: it sets the prayer
  points and the dynamic prayer level, two above the static level at the
  altars 2640 and 3521.
- Elidinis' statuette (10439) sets hitpoints to the static level plus 7 and
  sends its message even when the prayer points were full.
- The trapped chaos altar (412) only springs when the prayer was
  recharged: four ticks locked, then "It's a trap!" and an instant
  teleport to 2583,9576.

## Live world

`world/live/items/altar.rs` registers both of the listener's
registrations at boot when `PrayerAltarListener` is in the scan. `hasRequirement` goes through the quest
framework (docs/quests.md) over the save's stages: the tribal statue (3863)
returns without a message for a player without Tai Bwo Wannai Trio complete,
as the original does. `PrayerPointsRechargeEvent` is dispatched (docs/entity-events.md); no
hook registered in the live world listens for it.

The check's `getQuestStage` reads the save's stage through the quest
framework. At stage 70 the inscription dialogue is sent, then
`setQuestStage(MERLINS_CRYSTAL, 80)` is refused by name ("not ported in
the live world") because Merlin's Crystal is not a registered quest.
