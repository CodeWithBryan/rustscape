//! Barbarian pyre ships in the live world (`world::pyre_site`, corpus
//! `fixtures/pyre-site`): PyreSiteListener's "construct" on the pyre site
//! (25286), its ritual script ([`super::super::scripts::Queued::PyreSite`]),
//! the two spirits and FerociousBarbarianNPC's handleTickActions,
//! isAttackable and finalizeDeath.
//!
//! [`Pyre`] answers the library's Host over this world:
//! - `usedLocations`, the queued rituals (with the ship scenery each one
//!   built), the spirits and the players' `barbtraining:ferocious-spirit`
//!   attribute (an NPC, which the attribute store cannot hold) live in
//!   [`PyreWorld`].
//! - `SkillingTool.getHatchet` is checked here with the gathering tools'
//!   table (`gathering::tools`: static Woodcutting level, the weapon slot,
//!   the inventory, then the inferno adze at Firemaking 92).
//! - The spirits are transient NPCs (`npc_new_transient`, NPC.init with no
//!   class); FerociousBarbarianNPC's handleTickActions replaces the NPC's
//!   inside the NPC tick (`npcs::npc_tick_of`; the kernel's behaviour query
//!   answers false for the spirit), so Entity.tick still walks the spirit,
//!   runs its timers and prepares its masks.
//! - A player's attribute entry goes at logout (`round_logout`), as the
//!   unsaved attribute goes with the original's Player.
//! - The listener's `setDest(SCENERY, [25286])` names no option, so the
//!   original registers no override; nothing is registered here either.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::world::{
    action_locks,
    animation::Animation,
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
    packet_handlers::Container as Held,
    pyre_site::{self as pyre, Error, Loc, Result, Ritual, Ship, Site, Tool},
    scenery::{self as builder, ReplaceMode},
};
use std::collections::HashMap;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The "construct" lambda's value in the listener registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Construct;
impl crate::world::component_objects::NativeObject for Construct {}

/// The listener's state in this world.
#[derive(Default)]
pub struct PyreWorld {
    /// PyreSiteListener's static `usedLocations`.
    pub used: Vec<Loc>,
    /// The queued rituals by id, with the ship scenery each one built.
    pub rituals: HashMap<u64, (Ritual<P>, Option<doors::Handle>)>,
    pub next: u64,
    /// The ferocious spirits and their targets.
    pub ferocious: HashMap<crate::world::player_walk::Node, P>,
    /// `barbtraining:ferocious-spirit` by player.
    pub attribute: HashMap<crate::world::player_walk::Node, P>,
}

/// `pyre_site::Host` over the live world; the ship scenery of the ritual
/// being run.
pub struct Pyre<'a> {
    pub live: &'a mut Live,
    ship: Option<doors::Handle>,
}

impl<'a> Pyre<'a> {
    pub fn new(live: &'a mut Live) -> Self {
        Self { live, ship: None }
    }
    fn node(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn container(&mut self, p: &P, held: Held) -> Result<crate::inventory::container::Container> {
        Ctx(self.live).container(&Self::node(p), held).map_err(fail)
    }
    fn scenery(&mut self, id: i32, at: Loc, shape: i32, rotation: i32) -> Result<doors::Handle> {
        let [x, y, z] = at;
        crate::world::scenery_node::construct(
            &mut self.live.walk.scene.definitions,
            id,
            Location::new(x, y, z),
            shape,
            rotation,
            false,
        )
        .map_err(fail)
    }
    fn add(&mut self, object: &doors::Handle) -> Result<()> {
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(object), -1, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn level(&mut self, p: &P, skill: i32, static_level: bool) -> Result<i32> {
        use crate::world::combat_swing::Host as _;
        if static_level {
            self.live.static_level(p, skill).map_err(fail)
        } else {
            self.live.level(p, skill).map_err(fail)
        }
    }
    /// `SkillingTool.checkTool(player, WOODCUTTING, tool)`.
    fn check_tool(&mut self, p: &P, tool: &crate::world::gathering::tools::Tool) -> Result<bool> {
        if self.level(p, pyre::WOODCUTTING, true)? < tool.level {
            return Ok(false);
        }
        let weapon = self.container(p, Held::Equipment)?.get(3);
        if weapon.is_some_and(|w| w.read().id() == tool.id) {
            return Ok(true);
        }
        let items = self.live.inner.items.clone();
        Ok(self
            .container(p, Held::Inventory)?
            .amount_id(tool.id, &items)
            >= 1)
    }
}

impl pyre::Host for Pyre<'_> {
    type P = P;
    type N = P;
    fn attribute_int(&mut self, p: &P, key: &str, default: i32) -> Result<i32> {
        use crate::player::attributes::AttributeValue;
        match self.live.inner.canonical(p).player.attributes().get(key) {
            None => Ok(default),
            Some(AttributeValue::Int(v)) => Ok(v),
            Some(other) => Err(Error::Binding(format!(
                "ClassCastException: {key} is {}",
                other.java_string()
            ))),
        }
    }
    fn set_attribute_int(&mut self, p: &P, key: &str, value: i32) -> Result<()> {
        self.live
            .inner
            .canonical(p)
            .player
            .attributes()
            .set_integer(key, value);
        Ok(())
    }
    fn ferocious_attribute(&mut self, p: &P) -> Result<Option<P>> {
        Ok(self.live.round.pyre.attribute.get(&p.node()).cloned())
    }
    fn set_ferocious_attribute(&mut self, p: &P, npc: &P) -> Result<()> {
        self.live.round.pyre.attribute.insert(p.node(), npc.clone());
        Ok(())
    }
    fn remove_ferocious_attribute(&mut self, p: &P) -> Result<()> {
        self.live.round.pyre.attribute.remove(&p.node());
        Ok(())
    }
    fn in_inventory(&mut self, p: &P, id: i32) -> Result<bool> {
        Ok(self.amount_in_inventory(p, id)? >= 1)
    }
    fn amount_in_inventory(&mut self, p: &P, id: i32) -> Result<i32> {
        let items = self.live.inner.items.clone();
        Ok(self.container(p, Held::Inventory)?.amount_id(id, &items))
    }
    fn remove_item(&mut self, p: &P, id: i32) -> Result<bool> {
        let node = Self::node(p);
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, 1);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(p);
        removed.map_err(fail)
    }
    fn add_item_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        let node = Self::node(p);
        let added = crate::world::global_items2::Host::add_item_or_drop(
            &mut Everyday(Ctx(self.live)),
            &node,
            id,
            amount,
        );
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn send_dialogue(&mut self, p: &P, text: &str) -> Result<()> {
        let node = Self::node(p);
        let sent = Everyday(Ctx(self.live)).dialogue(&node, text);
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_message(&mut self, p: &P, text: &str) -> Result<()> {
        let node = Self::node(p);
        let sent = Everyday(Ctx(self.live)).message(&node, text);
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn hatchet(&mut self, p: &P) -> Result<Option<Tool>> {
        use crate::world::gathering::tools::{self, Tool as Gathering};
        let mut found = None;
        for name in tools::HATCHET_PRIORITY {
            let tool = Gathering::named(name);
            if self.check_tool(p, &tool)? {
                found = Some(tool);
                break;
            }
        }
        let adze = Gathering::named("INFERNO_ADZE");
        if self.check_tool(p, &adze)? && self.level(p, pyre::FIREMAKING, false)? >= 92 {
            found = Some(adze);
        }
        Ok(found.and_then(|t| Tool::named(t.name)))
    }
    fn location(&mut self, p: &P) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn used_locations(&mut self) -> &mut Vec<Loc> {
        &mut self.live.round.pyre.used
    }
    fn queue_ritual(&mut self, p: &P, ritual: Ritual<P>) -> Result<()> {
        use super::super::scripts::{Queued, ScriptCall};
        let world = &mut self.live.round.pyre;
        let id = world.next;
        world.next += 1;
        world.rituals.insert(id, (ritual, None));
        let function = Function::new(
            FunctionKind::Void,
            pyre::RITUAL_SCRIPT,
            Queued::PyreSite(id),
        );
        self.live
            .script_call(
                p,
                ScriptCall::Queue(function, 0, crate::scripts::Strength::Soft, false),
            )
            .map(drop)
            .map_err(fail)
    }
    fn delay_script(&mut self, p: &P, ticks: i32) -> Result<bool> {
        use super::super::scripts::ScriptCall;
        self.live
            .script_call(p, ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn stop_executing(&mut self, p: &P) -> Result<bool> {
        use super::super::scripts::ScriptCall;
        self.live.script_call(p, ScriptCall::Stop).map_err(fail)
    }
    fn lock(&mut self, p: &P, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, p: &P) -> Result<()> {
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn animate(&mut self, p: &P, anim: i32) -> Result<()> {
        let shown = self
            .live
            .entity_visualize(p, Some(Animation::new(anim)), None)
            .map_err(fail);
        self.live.inner.drain(p);
        shown
    }
    fn reset_animator(&mut self, p: &P) -> Result<()> {
        // Animation(-1, Priority.VERY_HIGH).
        let shown = self
            .live
            .entity_visualize(
                p,
                Some(Animation::with(
                    -1,
                    0,
                    Some(crate::world::animation::Priority::VeryHigh),
                )),
                None,
            )
            .map_err(fail);
        self.live.inner.drain(p);
        shown
    }
    fn animation_duration(&mut self, anim: i32) -> Result<i32> {
        Ok(Animation::new(anim).duration(&mut self.live.walk.animations))
    }
    fn reward_xp(&mut self, p: &P, skill: i32, xp: f64) -> Result<()> {
        let added = crate::world::combat_pulse::Host::add_experience(self.live, p, skill, xp, true);
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn scenery_add(&mut self, ship: &Ship) -> Result<()> {
        let object = self.scenery(ship.id, ship.location, ship.kind, ship.rotation)?;
        self.add(&object)?;
        self.ship = Some(object);
        Ok(())
    }
    fn scenery_replace(&mut self, _: &Ship, new: &Ship) -> Result<()> {
        let old = self.ship.clone().ok_or(Error::Null)?;
        let object = self.scenery(new.id, new.location, new.kind, new.rotation)?;
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&old),
            Some(&object),
            ReplaceMode::default(),
        )
        .map_err(fail)?;
        self.ship = Some(object);
        Ok(())
    }
    fn scenery_remove(&mut self, _: &Ship) -> Result<()> {
        let old = self.ship.clone().ok_or(Error::Null)?;
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(&old)).map_err(fail)?;
        Ok(())
    }
    fn scenery_add_site(&mut self, site: &Site) -> Result<()> {
        let object = self.scenery(pyre::PYRE_SITE, site.location, site.kind, site.rotation)?;
        self.add(&object)
    }
    fn scenery_id_at(&mut self, at: Loc) -> Result<Option<i32>> {
        let [x, y, z] = at;
        let live = &mut *self.live;
        Ok(live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(|e| fail(e.0))?
            .map(|o| o.read().id))
    }
    fn roll(&mut self, chance: i32) -> Result<bool> {
        // RandomFunction.roll: `chance <= 1` or `random(chance) == 1`.
        if chance <= 1 {
            return Ok(true);
        }
        let r =
            crate::world::global_items2::random::random(&mut self.live.inner.generators, chance);
        Ok(r == 1)
    }
    fn chance_item(&mut self, rates: &[f64]) -> Result<Option<usize>> {
        use crate::world::global_items2::random::{ChanceItem, get_chance_item};
        let items: Vec<ChanceItem> = rates
            .iter()
            .enumerate()
            .map(|(k, rate)| {
                let (id, amount, _) = pyre::REWARDS[k];
                ChanceItem {
                    id,
                    minimum: amount,
                    maximum: amount,
                    rate: *rate,
                }
            })
            .collect();
        Ok(get_chance_item(&mut self.live.inner.generators, &items))
    }
    fn username(&mut self, p: &P) -> Result<String> {
        Ok(self.live.inner.slot(p).name.clone())
    }
    fn send_news(&mut self, text: &str) -> Result<()> {
        // Repository.sendNews(message, 12, "CC6600").
        let repository = self.live.repository.clone();
        repository
            .send_news(self.live, text, 12, "CC6600", false)
            .map_err(fail)
    }
    fn finish_fremennik_hard(&mut self, p: &P, task: i32) -> Result<()> {
        use crate::world::{dialogue_dsl::otto::FREMENNIK, player_managers::diary};
        // getDiaryLevelIndex(FREMENNIK, HARD): "Hard" is the third level.
        let finished = super::super::subclasses::with_diaries(self.live, p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(FREMENNIK), 2, task)
        });
        self.live.inner.drain(p);
        finished.map_err(fail)
    }
    fn spawn_peaceful(&mut self, p: &P, at: Loc) -> Result<P> {
        let [x, y, z] = at;
        let npc = self
            .live
            .npc_new_transient(pyre::PEACEFUL_SPIRIT, Some(Location::new(x, y, z)), None)
            .map(P)
            .map_err(fail)?;
        // isRespawn = false, then init(), face(player), animate(6724).
        self.live.inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::super::combat::Attr::Bool(true),
        );
        self.live.npc_init_base(npc.node()).map_err(fail)?;
        self.live.entity_face(&npc, Some(p)).map_err(fail)?;
        self.live
            .npc_animate(npc.node(), Some(Animation::new(pyre::SPIRIT_ANIM)), None)
            .map_err(fail)?;
        Ok(npc)
    }
    fn spawn_ferocious(&mut self, p: &P, at: Loc) -> Result<P> {
        let [x, y, z] = at;
        let npc = self
            .live
            .npc_new_transient(pyre::FEROCIOUS_SPIRIT, Some(Location::new(x, y, z)), None)
            .map(P)
            .map_err(fail)?;
        // isRespawn = false, isAggressive = true, target, init(), moveStep().
        self.live.inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::super::combat::Attr::Bool(true),
        );
        if let Some(row) = self.live.inner.npcs.rows.get(&npc.node()) {
            row.brain.fields.write().aggressive = true;
        }
        self.live.round.pyre.ferocious.insert(npc.node(), p.clone());
        self.live.npc_init_base(npc.node()).map_err(fail)?;
        let from = self.npc_location(&npc)?;
        self.live
            .entity_move_step(npc.node(), Location::new(from[0], from[1], from[2]))
            .map_err(fail)?;
        Ok(npc)
    }
    fn npc_clear(&mut self, npc: &P) -> Result<()> {
        self.live.round.pyre.ferocious.remove(&npc.node());
        self.live.npc_clear(&npc.0).map_err(fail)
    }
    fn npc_active(&mut self, npc: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(npc.node()))
    }
    fn npc_location(&mut self, npc: &P) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(npc.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn player_active(&mut self, p: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(p.node()))
    }
    fn npc_attacking(&mut self, npc: &P) -> Result<bool> {
        crate::world::npc_behaviour::Host::is_attacking(self.live, npc).map_err(fail)
    }
    fn npc_attack(&mut self, npc: &P, p: &P) -> Result<()> {
        self.live.combat_attack(npc, p).map_err(fail)
    }
}

impl Live {
    /// PyreSiteListener.defineListeners, if the class scan names it.
    pub fn install_pyre_site(&mut self) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        if !content.contains(&pyre::LISTENER_CLASS) {
            return Ok(());
        }
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let scenery = listeners::Kind::Scenery.ordinal();
        let option: Vec<u16> = "construct".encode_utf16().collect();
        registry
            .add_ids(
                &casing,
                &[pyre::PYRE_SITE],
                scenery,
                &[option],
                Function::new(FunctionKind::On, pyre::CONSTRUCT_LAMBDA, Construct),
            )
            .map_err(|e| format!("{}: {e:?}", pyre::LISTENER_CLASS))?;
        // setDest(SCENERY, intArrayOf(PYRE_SITE)) with no option: the
        // original's addDestOverrides loops over no option and registers
        // nothing.
        Ok(())
    }

    /// The "construct" lambda `(player, node)`.
    pub fn pyre_site_on(
        &mut self,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("PyreSiteListener: a node that is not a player".into());
        };
        let p = P(player.clone());
        let site = match node {
            Node::Scenery(object) => {
                let o = object.read();
                Site {
                    location: o.location.coordinates(),
                    kind: o.shape,
                    rotation: o.rotation,
                }
            }
            _ => return Err("PyreSiteListener: a node that is not scenery".into()),
        };
        let handled = pyre::construct(&mut Pyre::new(self), &p, site);
        self.inner.drain(&p);
        handled.map_err(|e| format!("PyreSiteListener: {e:?}"))
    }

    /// The ritual script `id` at `stage`.
    pub fn pyre_site_queued(&mut self, p: &P, id: u64, stage: i32) -> crate::scripts::Result<bool> {
        let Some((mut ritual, ship)) = self.round.pyre.rituals.remove(&id) else {
            return Err(crate::scripts::Error::Binding(
                "PyreSiteListener: a ritual this world did not queue".into(),
            ));
        };
        let mut h = Pyre { live: self, ship };
        let result = pyre::ritual(&mut h, p, &mut ritual, stage);
        let ship = h.ship;
        if !matches!(result, Ok(true)) {
            self.round.pyre.rituals.insert(id, (ritual, ship));
        }
        self.inner.drain(p);
        self.drain_all();
        result
            .map_err(|e| crate::scripts::Error::Binding(format!("{}: {e:?}", pyre::RITUAL_SCRIPT)))
    }

    fn pyre_spirit_target(&self, npc: &P) -> Option<P> {
        self.round.pyre.ferocious.get(&npc.node()).cloned()
    }

    /// Whether `npc` is a FerociousBarbarianNPC.
    pub fn pyre_is_spirit(&self, npc: &P) -> bool {
        self.round.pyre.ferocious.contains_key(&npc.node())
    }

    /// FerociousBarbarianNPC.handleTickActions.
    pub fn pyre_spirit_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let target = self.pyre_spirit_target(npc)?;
        let result = pyre::ferocious_tick(&mut Pyre::new(self), npc, Some(&target));
        self.drain_all();
        Some(result.map_err(|e| {
            crate::world::npc::Error::Binding(format!("FerociousBarbarianNPC: {e:?}"))
        }))
    }

    /// FerociousBarbarianNPC.isAttackable before its super call: `Some`
    /// when the attacker is a player it is not after.
    pub fn pyre_spirit_attackable(
        &mut self,
        npc: &P,
        attacker: &P,
        message: bool,
    ) -> std::result::Result<Option<bool>, String> {
        if !self.inner.is_player_node(attacker.node()) {
            return Ok(None);
        }
        let is_target = self
            .pyre_spirit_target(npc)
            .is_some_and(|t| t.node() == attacker.node());
        let answer = pyre::ferocious_attackable(&mut Pyre::new(self), attacker, is_target, message);
        self.inner.drain(attacker);
        answer.map_err(|e| format!("FerociousBarbarianNPC.isAttackable: {e:?}"))
    }

    /// FerociousBarbarianNPC.finalizeDeath after its super call.
    pub fn pyre_spirit_death(&mut self, npc: &P, killer: &P) -> std::result::Result<(), String> {
        let Some(target) = self.pyre_spirit_target(npc) else {
            return Ok(());
        };
        self.round.pyre.ferocious.remove(&npc.node());
        if !self.inner.is_player_node(killer.node()) {
            return Ok(());
        }
        let is_target = target.node() == killer.node();
        pyre::ferocious_death(&mut Pyre::new(self), killer, is_target)
            .map_err(|e| format!("FerociousBarbarianNPC.finalizeDeath: {e:?}"))
    }
}
