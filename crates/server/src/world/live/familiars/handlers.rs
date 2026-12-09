//! The swing handlers DreadfowlNPC, IronTitanNPC and SteelTitanNPC set as
//! their combat handler (`world::summoning::specials::handlers`), as slots
//! of the combat handler table.
//!
//! `DreadfowlNPC.COMBAT_HANDLER` is one `MeleeSwingHandler` subclass object
//! for every dreadfowl: its slot is made the first time a dreadfowl is
//! constructed, and its `canSwing` and `swing` are the class's. Each titan's
//! constructor makes its own `MultiSwingHandler` over the class's static
//! attacks (`world::dragonfire::multi`, whose members the slot keeps) with
//! the titan's `swing` in place of the base one. The overriding members run
//! on a [`SpecialHost`] of the familiar object the attacking NPC is, with
//! the slot as the handler whose `super` they call.
use super::super::{
    P,
    combat::{HandlerSlot, style_handler},
    host::Live,
};
use super::specials::SpecialHost;
use crate::world::{
    animation::{Animation, Priority},
    combat_pulse::{Overrides, Specials},
    combat_swing::{self as cs, BattleState, CombatStyle, Handler, HandlerKind, InteractionType},
    dragonfire::{self as df, ProjectileTemplate, SwitchAttack, multi},
    familiars::Error,
    summoning::specials::{self as sp, Class},
};
use std::collections::HashMap;

/// The handler slots made here.
#[derive(Default)]
pub struct FamiliarHandlers {
    /// `DreadfowlNPC.COMBAT_HANDLER`.
    pub dreadfowl: Option<usize>,
    /// Each titan's own `MultiSwingHandler`: its class.
    pub titans: HashMap<usize, Class>,
}

/// `Animation.create(id)`.
fn animation(id: i32) -> Animation {
    Animation::with(id, 0, Some(Priority::Mid))
}

/// `Projectile.create(null, null, 1445, 60, 36, 41, 46)`: angle 5, distance
/// 11 (no source).
fn steel_projectile() -> ProjectileTemplate<Live> {
    ProjectileTemplate::create(None, None, 1445, 60, 36, 41, 46, 5, 11)
}

/// The constructor's `setCombatHandler`: the class's handler, if it sets
/// one.
pub fn combat_handler(live: &mut Live, class: Class) -> Result<Option<usize>, Error> {
    let bind = |e: cs::Error| Error::Binding(format!("{e:?}"));
    match class {
        Class::Dreadfowl => {
            if let Some(handler) = live.content.familiar_handlers.dreadfowl {
                return Ok(Some(handler));
            }
            live.inner.combat.handlers.push(HandlerSlot {
                handler: Handler::new(HandlerKind::Melee, &[]),
                specials: Specials::default(),
                class: "content.global.skill.summoning.familiar.DreadfowlNPC$1",
                special: None,
            });
            let handler = live.inner.combat.handlers.len() - 1;
            live.content.familiar_handlers.dreadfowl = Some(handler);
            Ok(Some(handler))
        }
        Class::IronTitan | Class::SteelTitan => {
            let melee = style_handler(CombatStyle::Melee);
            let melee_attack =
                SwitchAttack::new(Some(melee), Some(animation(8183)), None, None, None);
            let attacks = if class == Class::IronTitan {
                vec![melee_attack]
            } else {
                let ranged = |style| {
                    SwitchAttack::new(
                        Some(style_handler(style)),
                        Some(animation(8190)),
                        None,
                        None,
                        Some(steel_projectile()),
                    )
                };
                vec![
                    ranged(CombatStyle::Range),
                    ranged(CombatStyle::Magic),
                    melee_attack,
                ]
            };
            let handler = multi::new(live, true, attacks).map_err(bind)?;
            live.content.familiar_handlers.titans.insert(handler, class);
            Ok(Some(handler))
        }
        _ => Ok(None),
    }
}

/// The overriding members of a slot made here.
pub fn overrides(live: &Live, handler: &usize) -> Option<Overrides<Live>> {
    let handlers = &live.content.familiar_handlers;
    if handlers.dreadfowl == Some(*handler) {
        let mut o = Overrides::none();
        o.can_swing = Some(dreadfowl_can_swing);
        o.swing = Some(dreadfowl_swing);
        return Some(o);
    }
    if handlers.titans.contains_key(handler) {
        let mut o = df::overrides(live.content.dragons.subclasses.get(handler)?);
        o.swing = Some(titan_swing);
        return Some(o);
    }
    None
}

fn to_cs(e: sp::Error) -> cs::Error {
    match e {
        sp::Error::Null => cs::Error::Null,
        sp::Error::Index => cs::Error::Index,
        other => cs::Error::Binding(format!("{other:?}")),
    }
}

/// The familiar object the attacking NPC is (`(DreadfowlNPC) entity`; the
/// titans' handler reads its own titan's field).
fn host<'a>(live: &'a mut Live, handler: usize, entity: &P) -> cs::Result<SpecialHost<'a>> {
    let familiar = live
        .familiar_of_npc(entity.node())
        .ok_or_else(|| cs::Error::Binding("ClassCastException: not a familiar".into()))?;
    Ok(SpecialHost {
        live,
        familiar: Some(familiar),
        removed: None,
        handler: Some(handler),
    })
}

fn dreadfowl_can_swing(
    live: &mut Live,
    r: &usize,
    entity: &P,
    victim: &P,
) -> cs::Result<InteractionType> {
    let mut h = host(live, *r, entity)?;
    sp::handlers::dreadfowl_can_swing(&mut h, entity, victim).map_err(to_cs)
}

fn dreadfowl_swing(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut BattleState<Live>,
) -> cs::Result<i32> {
    let entity = entity.ok_or(cs::Error::Null)?;
    let mut h = host(live, *r, entity)?;
    let ticks = sp::handlers::dreadfowl_swing(&mut h, entity, victim, state).map_err(to_cs);
    live.sync_combat();
    ticks
}

fn titan_swing(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut BattleState<Live>,
) -> cs::Result<i32> {
    let class = *live
        .content
        .familiar_handlers
        .titans
        .get(r)
        .ok_or_else(|| cs::Error::Binding("not a titan's handler".into()))?;
    let entity = entity.ok_or(cs::Error::Null)?;
    let victim = victim.ok_or(cs::Error::Null)?;
    // The anonymous subclass reads its enclosing titan's field.
    let mut h = host(live, *r, entity)?;
    sp::handlers::titan_swing(&mut h, class, entity, victim, state).map_err(to_cs)
}
