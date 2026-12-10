# Skillcapes

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved.

- `world/skillcapes.rs` is `core.game.global.Skillcape` (purchase, trim, the
  item tables), the skillcapeperks `Skillcape`, `SkillcapePerks`,
  `SkillcapeEquipmentPlugin` and `SkillcapeOperatePlugin`, checked by
  `cargo xtask skillcapes-oracle --check` (fixtures/skillcapes, 474 cases
  replayed by `cargo test -p rs09-server --test all -- suite::skillcapes::`).
  Every outside call is one `Host` method made in the original's order; keep
  the order when changing a body, and regenerate the corpus only from the
  pinned sources.
- `SkillcapePerks.isActive` is `getAttribute(attribute, false)` and throws for
  an attribute that is not a Boolean: every live caller goes through
  `Inner::perk_active` (world/live/skillcapes.rs), never a hard-coded false.
  A new class that asks a perk calls it too.
- `skillcape_perks` is the world configuration's (`WorldSettings`); with it off
  (the shipped world) `activate` only reads it and `operate` says "This item
  can not be operated.". The calls reached only with perks on (the operate
  effects' ServerStore archives, `MagicCapeDialogue`/`RCCapeDialogue`, the
  firemaking cape's Temple of Ikov teleport) are refused by name; never answer
  them with a success.
- Live, run the `skillcapes` live_world scenario (and `harlan`, `jewellery` for
  the shared tutors host and the worn items' Operate).

## What is ported

- `Skillcape.purchase(player, skill)`: the master check, the free slots, the
  coins, the remove and the add of the cape (trimmed when more than one skill
  is mastered) and the hood, with the original's dialogue lines. Every skill
  master that calls it goes through the shared `tutors::Host::skillcape_purchase`
  (Harlan, the slayer masters, Aubury, the estate agents and the other tutors).
- `Skillcape.trim(player)` at a level-up past the first 99: the inventory,
  equipment and bank in turn, then the POH cape rack (StorableFamily's cape
  rack container of the persisted house storage). The worn cape is replaced
  through the live equipment context (its listener's slot and appearance
  update); live_world `skillcapes`' `capetrim` trims a worn cape at a second
  99.
- `SkillcapePerks` (`isActive`, `forSkillcape`, `activate`, `deactivate`,
  `operate`), `SkillcapeEquipmentPlugin` (`updateCapePerks` from the equipment
  container listener, `onEquip`/`onUnequip` from the equipment interaction)
  and `SkillcapeOperatePlugin` (the worn items' Operate:
  EquipmentTabInterface.operateItem runs `InteractionListeners.run`, then the
  operate handler; world/live/global.rs).
- `SkillcapePerks.isActive` for every perk a ported class asks: smithing
  (BAREFISTED_SMITHING), cooking (HASTY_COOKING), fishing, mining and
  woodcutting (gathering), pickpocketing (SMOOTH_HANDS), slayer
  (TRICKS_OF_THE_TRADE), the dark zone (CONSTANT_GLOW), the combat handlers
  and prayer (PRECISION_STRIKES, FINE_ATTUNEMENT, GRAND_BULLWARK, DIVINE_FAVOR,
  DAMAGE_SPONG ...), familiars (PET_MASTERY) and the walking queue
  (MARATHON_RUNNER).

## The corpus

oracle/skillcapes compiles the pinned sources unchanged with Kotlin 1.8.20 on
JDK 11 over recording adapters (generate.py's SCOPE lists them) and records
474 cases: the registrations and tables, `forId` and the cape index over every
cape id and its neighbours, `isMaster`/`getItems` over levels and mastered
counts, `purchase` of every skill and every requirement combination, `trim`
over every container and the rack, `isActive`/`activate`/`deactivate` of every
perk with perks on, off and without settings, the firemaking cape's light in
and around the Temple of Ikov, `operate` of every perk and the stores'
cooldowns, and the two plugins over every registered id.

## Live

world/live/skillcapes.rs; the live_world `skillcapes` scenario buys the
Defence cape from Harlan (705) with 99 Defence and 99,000 coins (cape 9753 and
hood 9755), wears it (`updateCapePerks` deactivates two perk attributes from
an older save), operates it ("This item can not be operated.": perks are off),
removes it, and checks the logout save holds no `cape_perks:` attribute.

## Not ported

- The operate effects with perks on (the ServerStore archives
  `daily-librarian-magus`, `daily-abyss-warp`, `daily-seed-attract`, the two
  cape dialogues 509871234 and 509871233, SEED_ATTRACTION's seed draw) and the
  firemaking cape's Temple of Ikov teleport: refused by name.
- Not part of this port but related: the Mining Guild's dwarf sells his
  cape without `Skillcape.purchase` (docs/mining-skill-cape-dwarf-dialogue.md);
  CapeMerchantDialogue (team capes) and CapelessMasterCrafterDialogue sell no
  skillcape (docs/cape-merchant-dialogue.md,
  docs/capeless-master-crafter-dialogue.md).
- The other `option:operate` handlers (SilverSicklePlugin 2963,
  FaladorShieldPlugin 14577-14579, WLBelowPlugin's beacon ring 11014) are
  refused by name from the worn items' Operate.
