//! content/global/handlers/npc: `ChromaticDragonNPC`, `MetalDragonNPC` and
//! `ChromaticDragonBehavior`; content/global/skill/slayer: `BrutalDragonNPC`
//! and `MithrilDragonNPC` (with its `InRangeSwitchAttack` and `sendImpact`).
//!
//! The two classes are AbstractNPC subclasses ([`DragonClass`] implements
//! `npc_classes::Abstract`, so `npc_classes::registry` registers and
//! constructs them). Each class has one static dragonfire attack, made the
//! first time the class is used ([`dragonfire`]); each instance has its own
//! `MultiSwingHandler` over two melee attacks and that attack
//! ([`combat_action`]), which its `getSwingHandler` answers. Both answer
//! `getDragonfireProtection` with every token ([`PROTECTION`]).
use super::{Host, ItemValue, ProjectileTemplate, SwitchAttack, gfx, handler, multi};
use crate::world::combat_swing::{CombatStyle, Result};
use crate::world::npc_classes::{self as nc, Abstract, Constructor};
use crate::world::special_attacks::Priority;

/// One of the dragon AbstractNPC subclasses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DragonClass {
    Chromatic,
    Metal,
    Brutal,
    Mithril,
}

/// `getIds()` of each class.
pub mod ids {
    /// Green, blue, red and black dragons and the lava dragon.
    pub const CHROMATIC: [i32; 21] = [
        941, 4677, 4678, 4679, 4680, 55, 4681, 4682, 4683, 4684, 53, 4669, 4670, 4671, 4672, 54,
        4673, 4674, 4675, 4676, 8629,
    ];
    /// Bronze, iron, steel and the house's steel dragon.
    pub const METAL: [i32; 4] = [1590, 1591, 1592, 3590];
    /// `BrutalDragonNPC.getIds()`.
    pub const BRUTAL: [i32; 1] = [5362];
    /// `MithrilDragonNPC.getIds()`: `Tasks.MITHRIL_DRAGONS.getNpcs()`.
    pub const MITHRIL: [i32; 1] = [5363];
}

impl DragonClass {
    pub const ALL: [Self; 4] = [Self::Chromatic, Self::Metal, Self::Brutal, Self::Mithril];
}

impl Abstract for DragonClass {
    fn name(&self) -> &'static str {
        match self {
            Self::Chromatic => "content.global.handlers.npc.ChromaticDragonNPC",
            Self::Metal => "content.global.handlers.npc.MetalDragonNPC",
            Self::Brutal => "content.global.skill.slayer.BrutalDragonNPC",
            Self::Mithril => "content.global.skill.slayer.MithrilDragonNPC",
        }
    }
    fn ids(&self) -> Vec<i32> {
        match self {
            Self::Chromatic => ids::CHROMATIC.to_vec(),
            Self::Metal => ids::METAL.to_vec(),
            Self::Brutal => ids::BRUTAL.to_vec(),
            Self::Mithril => ids::MITHRIL.to_vec(),
        }
    }
    /// `ChromaticDragonNPC()` is `super(941, null)`, `MetalDragonNPC()`
    /// `super(1590, null)`, the two slayer dragons' `super(0, null)`;
    /// `AbstractNPC(id, location)` walks.
    fn prototype(&self) -> (i32, Constructor) {
        let id = match self {
            Self::Chromatic => 941,
            Self::Metal => 1590,
            Self::Brutal | Self::Mithril => 0,
        };
        (
            id,
            Constructor {
                walks: true,
                aggressive: None,
            },
        )
    }
    /// `construct(id, location, objects)`: `new XDragonNPC(id, location)`.
    fn construct(&self, _location: Option<[i32; 3]>) -> nc::Result<Option<Constructor>> {
        Ok(Some(Constructor {
            walks: true,
            aggressive: None,
        }))
    }
}

/// `getDragonfireProtection(fire)` of every class: `0x2 | 0x4 | 0x8`.
pub const PROTECTION: i32 = 0x2 | 0x4 | 0x8;

/// The class's static `DRAGONFIRE`: `DragonfireSwingHandler.get` with
/// animation 81 (HIGH) and maximum 52; chromatic dragons breathe in melee
/// range with graphic (1, 64), metal dragons from afar with projectile 54.
pub fn dragonfire<H: Host>(h: &mut H, class: DragonClass) -> SwitchAttack<H> {
    let animation = h.new_animation(81, Priority::High);
    match class {
        DragonClass::Chromatic => handler::get(
            h,
            true,
            52,
            Some(animation),
            Some(gfx(1, 64)),
            None,
            None,
            true,
        ),
        DragonClass::Metal => {
            let projectile = ProjectileTemplate::create(None, None, 54, 40, 36, 41, 46, 20, 255);
            handler::get(
                h,
                false,
                52,
                Some(animation),
                None,
                None,
                Some(projectile),
                true,
            )
        }
        // `DragonfireSwingHandler.get(false, 52, Animation(81, HIGH),
        // Graphics.create(1), null, null)`: fire, from afar, no projectile.
        DragonClass::Brutal | DragonClass::Mithril => handler::get(
            h,
            false,
            52,
            Some(animation),
            Some(gfx(1, 0)),
            None,
            None,
            true,
        ),
    }
}

/// `Projectile.create((Entity) null, null, id, 20, 20, 41, 40, 18, 255)`:
/// the slayer dragons' magic (500) and ranged (16) projectiles.
fn slayer_projectile<H: Host>(id: i32) -> ProjectileTemplate<H> {
    ProjectileTemplate::create(None, None, id, 20, 20, 41, 40, 18, 255)
}

/// An instance's `combatAction`: two melee attacks (animations 80 and 91)
/// and the class's dragonfire; melee distance only for metal dragons.
pub fn combat_action<H: Host>(
    h: &mut H,
    class: DragonClass,
    dragonfire: &SwitchAttack<H>,
) -> Result<H::HandlerRef> {
    let melee = h.style_handler(CombatStyle::Melee);
    match class {
        DragonClass::Brutal => {
            // Two melee attacks (80), the magic projectile (81), DRAGONFIRE.
            let magic = h.style_handler(CombatStyle::Magic);
            let mut attacks = vec![];
            for _ in 0..2 {
                let animation = h.new_animation(80, Priority::High);
                attacks.push(SwitchAttack::new(
                    Some(melee.clone()),
                    Some(animation),
                    None,
                    None,
                    None,
                ));
            }
            let animation = h.new_animation(81, Priority::High);
            attacks.push(SwitchAttack::new(
                Some(magic),
                Some(animation),
                None,
                None,
                Some(slayer_projectile(500)),
            ));
            attacks.push(dragonfire.clone());
            return multi::new(h, true, attacks);
        }
        DragonClass::Mithril => {
            // The static MELEE, MAGIC, DRAGONFIRE and the in-range RANGE.
            let attacks = mithril_attacks(h, dragonfire);
            return multi::new(h, true, attacks);
        }
        _ => {}
    }
    let mut attacks = vec![];
    for id in [80, 91] {
        let animation = h.new_animation(id, Priority::High);
        attacks.push(SwitchAttack::new(
            Some(melee.clone()),
            Some(animation),
            None,
            None,
            None,
        ));
    }
    attacks.push(dragonfire.clone());
    multi::new(h, class == DragonClass::Metal, attacks)
}

/// `ChromaticDragonBehavior`'s dragon ids and its mutable `EGG_RATE` (1000).
pub mod behaviour {
    pub const GREEN: [i32; 5] = [941, 4677, 4678, 4679, 4680];
    pub const BLUE: [i32; 5] = [55, 4681, 4682, 4683, 4684];
    pub const RED: [i32; 5] = [53, 4669, 4670, 4671, 4672];
    pub const BLACK: [i32; 5] = [54, 4673, 4674, 4675, 4676];
    /// The initial `EGG_RATE`.
    pub const EGG_RATE: i32 = 1000;
    pub const BLACK_EGG: i32 = 12480;
    pub const RED_EGG: i32 = 12477;
    pub const BLUE_EGG: i32 = 12478;
    pub const GREEN_EGG: i32 = 12479;
    pub const DRAGON_BONES: i32 = 536;

    /// `NPCBehavior(*ids)`: the ids the behaviour is registered for.
    pub fn ids() -> Vec<i32> {
        [GREEN, BLUE, RED, BLACK].concat()
    }
}

/// `Skills.SUMMONING`.
const SUMMONING: i32 = 23;

/// `ChromaticDragonBehavior.onDropTableRolled(self, killer, drops)`: every
/// dragon egg is removed, then a killer with static summoning 99 who rolls
/// `EGG_RATE` gets the dragon's egg (dragon bones for an id of none of the
/// four colours). `egg_rate` is the current `EGG_RATE`.
pub fn on_drop_table_rolled<H: Host>(
    h: &mut H,
    npc: &H::Entity,
    killer: &H::Entity,
    drops: &mut Vec<ItemValue>,
    egg_rate: i32,
) -> Result<()> {
    use behaviour::*;
    drops.retain(|(id, _, _)| ![BLACK_EGG, RED_EGG, BLUE_EGG, GREEN_EGG].contains(id));
    if h.static_level(killer, SUMMONING)? >= 99 && roll(h, egg_rate)? {
        let id = h.id(npc)?;
        let egg = if GREEN.contains(&id) {
            GREEN_EGG
        } else if BLUE.contains(&id) {
            BLUE_EGG
        } else if RED.contains(&id) {
            RED_EGG
        } else if BLACK.contains(&id) {
            BLACK_EGG
        } else {
            DRAGON_BONES
        };
        drops.push((egg, 1, 1000));
    }
    Ok(())
}

/// `RandomFunction.roll(chance)`.
fn roll<H: Host>(h: &mut H, chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(super::random(h, chance)? == 1)
}

/// MithrilDragonNPC's static attacks in its `combatAction`'s order: MELEE
/// (80), MAGIC (81, projectile 500), DRAGONFIRE and RANGE (81, projectile
/// 16), an `InRangeSwitchAttack`.
fn mithril_attacks<H: Host>(h: &mut H, dragonfire: &SwitchAttack<H>) -> Vec<SwitchAttack<H>> {
    let melee = h.style_handler(CombatStyle::Melee);
    let magic = h.style_handler(CombatStyle::Magic);
    let range = h.style_handler(CombatStyle::Range);
    let melee_animation = h.new_animation(80, Priority::High);
    let magic_animation = h.new_animation(81, Priority::High);
    let range_animation = h.new_animation(81, Priority::High);
    let mut in_range = SwitchAttack::new(
        Some(range),
        Some(range_animation),
        None,
        None,
        Some(slayer_projectile(16)),
    );
    in_range.in_range = true;
    vec![
        SwitchAttack::new(Some(melee), Some(melee_animation), None, None, None),
        SwitchAttack::new(
            Some(magic),
            Some(magic_animation),
            None,
            None,
            Some(slayer_projectile(500)),
        ),
        dragonfire.clone(),
        in_range,
    ]
}

/// `MithrilDragonNPC.sendImpact(state)`: a hit above the style's cap (28
/// melee, 18 magic and range) becomes `random(cap - 5, cap)`. It replaces
/// `Entity.sendImpact` (the last sent attack tick is not set).
pub fn mithril_send_impact<H: Host>(
    h: &mut H,
    style: Option<CombatStyle>,
    estimated: &mut i32,
) -> Result<()> {
    let Some(style) = style else {
        return Ok(());
    };
    if *estimated < 1 {
        return Ok(());
    }
    let cap = match style {
        CombatStyle::Melee => 28,
        CombatStyle::Magic | CombatStyle::Range => 18,
    };
    if *estimated > cap {
        // RandomFunction.random(a, b): min(a, b) + random(|b - a|).
        *estimated = cap - 5 + super::random(h, 5)?;
    }
    Ok(())
}

/// The slayer NPC behaviours whose `getSwingHandlerOverride` answers a
/// switching handler of the behaviour instance (one per class, shared by
/// every NPC it covers): SkeletalWyvernBehavior.kt and WaterfiendBehavior.kt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BehaviourClass {
    SkeletalWyvern,
    Waterfiend,
}

/// `Tasks.SKELETAL_WYVERN.ids` and `Tasks.WATERFIENDS.ids`.
pub mod behaviour_ids {
    pub const SKELETAL_WYVERN: [i32; 4] = [3068, 3069, 3070, 3071];
    pub const WATERFIEND: [i32; 1] = [5361];
}

impl BehaviourClass {
    pub const ALL: [Self; 2] = [Self::SkeletalWyvern, Self::Waterfiend];

    pub fn ids(self) -> &'static [i32] {
        match self {
            Self::SkeletalWyvern => &behaviour_ids::SKELETAL_WYVERN,
            Self::Waterfiend => &behaviour_ids::WATERFIEND,
        }
    }

    pub fn for_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.ids().contains(&id))
    }
}

/// A behaviour instance's handlers: SkeletalWyvernBehavior's
/// `COMBAT_HANDLER` (`near`) and `COMBAT_HANDLER_FAR`; WaterfiendBehavior's
/// `combatHandler` (`near`, no `far`).
#[derive(Clone, Debug)]
pub struct BehaviourHandlers<R> {
    pub near: R,
    pub far: Option<R>,
}

/// The behaviour's field initialisers in declaration order.
/// SkeletalWyvernBehavior: `MultiSwingHandler(SwitchAttack(MELEE,
/// Animation(2985)), SwitchAttack(RANGE, Animation(2989), Graphics(499)),
/// DragonfireSwingHandler.get(false, 54, Animation(2988), Graphics(501),
/// null, null, false))` (the vararg constructor: melee distance), then
/// `MultiSwingHandler(SwitchAttack(RANGE, Animation(2989), Graphics(499)))`.
/// WaterfiendBehavior: `MultiSwingHandler(true, MAGIC with Animation(302,
/// HIGH) and projectile 500, RANGE with Animation(302, HIGH) and
/// projectile 16)`, both `Projectile.create(null, null, id, 15, 30, 50, 50,
/// 14, 255)`.
pub fn behaviour_handlers<H: Host>(
    h: &mut H,
    class: BehaviourClass,
) -> Result<BehaviourHandlers<H::HandlerRef>> {
    match class {
        BehaviourClass::SkeletalWyvern => {
            let melee = h.style_handler(CombatStyle::Melee);
            let range = h.style_handler(CombatStyle::Range);
            let melee_animation = h.new_animation(2985, Priority::Mid);
            let range_animation = h.new_animation(2989, Priority::Mid);
            let fire_animation = h.new_animation(2988, Priority::Mid);
            let fire = handler::get(
                h,
                false,
                54,
                Some(fire_animation),
                Some(gfx(501, 0)),
                None,
                None,
                false,
            );
            let near = multi::new(
                h,
                true,
                vec![
                    SwitchAttack::new(Some(melee), Some(melee_animation), None, None, None),
                    SwitchAttack::new(
                        Some(range.clone()),
                        Some(range_animation),
                        Some(gfx(499, 0)),
                        None,
                        None,
                    ),
                    fire,
                ],
            )?;
            let far_animation = h.new_animation(2989, Priority::Mid);
            let far = multi::new(
                h,
                true,
                vec![SwitchAttack::new(
                    Some(range),
                    Some(far_animation),
                    Some(gfx(499, 0)),
                    None,
                    None,
                )],
            )?;
            Ok(BehaviourHandlers {
                near,
                far: Some(far),
            })
        }
        BehaviourClass::Waterfiend => {
            let magic = h.style_handler(CombatStyle::Magic);
            let magic_animation = h.new_animation(302, Priority::High);
            let range = h.style_handler(CombatStyle::Range);
            let range_animation = h.new_animation(302, Priority::High);
            let projectile =
                |id| ProjectileTemplate::create(None, None, id, 15, 30, 50, 50, 14, 255);
            let near = multi::new(
                h,
                true,
                vec![
                    SwitchAttack::new(
                        Some(magic),
                        Some(magic_animation),
                        None,
                        None,
                        Some(projectile(500)),
                    ),
                    SwitchAttack::new(
                        Some(range),
                        Some(range_animation),
                        None,
                        None,
                        Some(projectile(16)),
                    ),
                ],
            )?;
            Ok(BehaviourHandlers { near, far: None })
        }
    }
}

/// `getSwingHandlerOverride(self, original)`. The waterfiend always answers
/// its handler. The skeletal wyvern answers `original` without a combat
/// victim or for a victim that is not a player, else `COMBAT_HANDLER_FAR`
/// when `victim.location.getDistance(self.location) >= 5` and
/// `COMBAT_HANDLER` otherwise.
pub fn swing_handler_override<H: Host>(
    h: &mut H,
    class: BehaviourClass,
    handlers: &BehaviourHandlers<H::HandlerRef>,
    npc: &H::Entity,
    original: H::HandlerRef,
) -> Result<H::HandlerRef> {
    let Some(far) = handlers
        .far
        .clone()
        .filter(|_| class == BehaviourClass::SkeletalWyvern)
    else {
        return Ok(handlers.near.clone());
    };
    let Some(victim) = h.combat_pulse(npc).victim.clone() else {
        return Ok(original);
    };
    if !h.kind(&victim).is_player() {
        return Ok(original);
    }
    use crate::world::combat_swing::Error;
    let to = h.location(&victim)?.ok_or(Error::Null)?;
    let from = h.location(npc)?.ok_or(Error::Null)?;
    Ok(if crate::world::combat_swing::distance(to, from) >= 5.0 {
        far
    } else {
        handlers.near.clone()
    })
}
