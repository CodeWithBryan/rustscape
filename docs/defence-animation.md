# Block animations (`Properties.updateDefenceAnimation`)

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For Properties.updateDefenceAnimation (player/properties.rs
  `update_defence_animation`) or its live call (world/live/inner.rs
  `EquipmentContext::defence_animation`), run `cargo test -p rs09-server --test
  all suite::defence_animation::` and `cargo xtask defence-animation-oracle
  --check` with Python/JDK 11, plus equipment, canonical_player and the
  live_world `block` scenario. Preserve the 264 cases. Keep the shield slot
  before the weapon, Animation.create's new MID object for 1156/424/397,
  the configured object's identity, the NPC's field kept without a
  configuration, and the field untouched by a failing cast or null
  definition.

## Overview

`player/properties.rs` ports `Properties.updateDefenceAnimation()` as
`Properties::update_defence_animation(DefenceSource)`:

- An NPC (`DefenceSource::Npc`): the definition's `defence_animation`
  configuration replaces the field only when present; absent keeps the
  current animation.
- A player (`DefenceSource::Player`, the equipment container): the shield
  slot's item (slot 5) with its configured `defence_anim` or a new
  `Animation.create(1156)`; else the weapon slot's (3) or 424; else 397.
- The configured animation is the definition's own object (identity is
  kept, as the original stores the configured `Animation`). A null item
  definition fails as the original's NullPointerException, a configuration
  of another class as its ClassCastException; either leaves the field as it
  was.

## Reference tests

```powershell
cargo test -p rs09-server --test all suite::defence_animation::
cargo xtask defence-animation-oracle --check --python PATH_TO_PYTHON --java-home PATH_TO_JDK_11
```

`fixtures/defence-animation/oracle.jsonl`: 264 cases. The oracle
(`oracle/defence-animation`) compiles `updateDefenceAnimation` and the
`defenceAnimation` field's initialiser verbatim from the pinned
`Properties.java`, Animation's `(int)` and `(int, int, Priority)`
constructors and `create(int)` verbatim, and reads the two
`DEFENCE_ANIMATION` keys and the slot constants from the pinned sources, on
JDK 11. Entity, NPC, Player, Container, Item and the two definitions'
`getConfiguration` are adapters (the item's with the original's null
fallback). Cases: an NPC with no, a wrongly typed or an Animation
configuration over three starting fields (the initialiser, null, another
object); a player with every pair of shield and weapon slots, each empty,
an item with a null definition, or an item whose configuration is absent,
of another class or one of five animations (ids, delays and priorities
including the integer limits). The native test compares the field's id,
delay, priority and identity (the configured object, a new object or the
previous one) and the exception class.

## The live world

`rs09-server --world` runs it where the original's EquipmentListener does
(`EquipmentContext::defence_animation` in `world/live/inner.rs`): `refresh`
at login and `update` when a weapon or shield slot changes. The impact's
`visualizeImpact` (world/combat_pulse) reads the field through the combat
host's `defence_animation`. The live_world `block` scenario checks it: a
bronze dagger (configured 378) and, after wielding a wooden shield (no
configuration), 1156.

Not covered: `Appearance.transformNPC`'s writes of the field (transformNPC
is not joined in the live world) and the NPC branch's only original caller
(KillerwattBehavior, content).
