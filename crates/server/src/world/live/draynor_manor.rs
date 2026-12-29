//! Draynor Manor's live state for Ernest the Chicken (docs/ernest-the-chicken.md):
//! the answers to `world::content::draynor::draynor_manor_plugin::Host`
//! (DraynorManorPlugin, ErnestTheChickenPlugin with its LeverZone) and to
//! `world::content::global::fishfood_plugin::Host`.
//!
//! - The handlers' anonymous pulses are kept here and run once a tick from
//!   the tick after their submission, after the world runner's pulses
//!   ([`Live::draynor_manor_tick`]), until they answer true; the bookcase
//!   lever's never does, as the original's, so it runs until its player
//!   leaves (`Pulse(1, player)`'s checked node). LeverCacheExtension.pull's
//!   `Pulse(1)` has no node: it runs once; a departed player's is dropped,
//!   nothing of the player being left to update.
//! - `LeverCacheExtension` (a player extension) is a per-player array here,
//!   dropped at logout (after the zones' leave, which saves it).
//! - FishfoodPlugin's pulse runs on the player's pulse manager in the
//!   original (a new `run` replaces the old): kept here, one per player,
//!   a later one replacing it, as Gertrude's Cat's binding does.
use super::{P, host::Live};
use crate::world::{
    content::{
        SceneryRef,
        draynor::draynor_manor_plugin::{self as dm, ManorPulse, Replacement},
        global::fishfood_plugin as ff,
    },
    dialogue::{Error, NodeHandle, Result},
    doors::{self, Location},
    player_walk::Node,
    zones::{self, EntityKind, Zone},
};

/// FishfoodPlugin's handler id in this world (super::items::milking's
/// dispatch).
pub const FISHFOOD_HANDLER: usize = 95;

/// A running pulse of the two handlers.
pub struct Run {
    pub player: P,
    pub pulse: ManorPulse,
    /// The first tick it may run on.
    pub from: i32,
}

/// FishfoodPlugin's pending pulse: the player, the first tick it runs on,
/// and the used item, the other and the product.
pub type FishfoodRun = (P, i32, (i32, i32, Option<i32>));

/// What the live world keeps for the manor.
#[derive(Default)]
pub struct ManorWorld {
    pub pulses: Vec<Run>,
    /// Each player's LeverCacheExtension levers.
    pub levers: std::collections::HashMap<Node, [bool; 6]>,
    /// FishfoodPlugin's pending pulse of each player: used, with, product.
    pub fishfood: Vec<FishfoodRun>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn location([x, y, z]: [i32; 3]) -> Location {
    Location::new(x, y, z)
}

impl Live {
    /// A player left the world: its pulses and extension go.
    pub fn draynor_manor_logout(&mut self, node: Node) {
        let m = &mut self.content.manor;
        m.pulses.retain(|r| r.player.node() != node);
        m.levers.remove(&node);
        m.fishfood.retain(|(p, _, _)| p.node() != node);
    }
    /// The manor's pulses due this tick, each run once.
    pub fn draynor_manor_tick(&mut self) -> std::result::Result<(), String> {
        let now = self.inner.ticks;
        let runs = std::mem::take(&mut self.content.manor.pulses);
        let mut kept = Vec::new();
        for mut r in runs {
            if r.from > now {
                kept.push(r);
                continue;
            }
            if !self.inner.node_active(r.player.node()) {
                continue;
            }
            // As the canonical pulse runner: a failed pulse is logged and
            // dropped alone; the others (other players') keep running.
            let done = dm::pulse(self, &r.player.0, &mut r.pulse);
            self.inner.drain(&r.player);
            match done {
                Ok(false) => kept.push(r),
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("Draynor Manor pulse failed: {e:?}")),
            }
        }
        kept.append(&mut self.content.manor.pulses);
        self.content.manor.pulses = kept;
        let food = std::mem::take(&mut self.content.manor.fishfood);
        for (p, at, (used, with, product)) in food {
            if at > now {
                self.content
                    .manor
                    .fishfood
                    .push((p, at, (used, with, product)));
                continue;
            }
            if !self.inner.node_active(p.node()) {
                continue;
            }
            let done = ff::pulse(self, &p.0, used, with, product);
            self.inner.drain(&p);
            if let Err(e) = done {
                self.inner
                    .log_line(format!("FishfoodPlugin pulse failed: {e:?}"));
            }
        }
        Ok(())
    }
    /// FishfoodPlugin's `handle(event)` of an item used on an item.
    pub fn fishfood_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::items::Node>,
    ) -> Result<bool> {
        let (super::items::Node::Item(used), super::items::Node::Item(with)) =
            (&event.used, &event.with)
        else {
            return Err(Error::Binding(
                "FishfoodPlugin: an event node that is not an item".into(),
            ));
        };
        let (used, with) = (used.read().id(), with.read().id());
        let handled = ff::handle(self, &player.0, used, with);
        self.inner.drain(player);
        handled
    }
    /// The landscape object a handler's scenery names: the one of its id at
    /// its location, or the wrapper there whose child it is (the basement's
    /// doors and levers are varp-configured: the handler is given
    /// `getChild(player)`, and SceneryBuilder works on its wrapper).
    fn manor_object(&mut self, scenery: &SceneryRef) -> Result<doors::Handle> {
        if let Ok(object) = self.content_scenery(scenery) {
            return Ok(object);
        }
        let [x, y, z] = scenery.at;
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        for shape in 0..=22 {
            let Some(object) = world
                .object(Location::new(x, y, z), -1, shape)
                .map_err(bind)?
            else {
                continue;
            };
            let Some(children) = crate::world::scenery_node::children(&object) else {
                continue;
            };
            let found = (0..children.len())
                .filter_map(|i| children.get(i))
                .any(|c| c.read().id == scenery.id);
            if found {
                return Ok(object);
            }
        }
        Err(Error::Null)
    }
    fn manor_levers(&mut self, player: &NodeHandle) -> [bool; 6] {
        self.content
            .manor
            .levers
            .get(&player.node)
            .copied()
            .unwrap_or_default()
    }
}

/// LeverZone (ErnestTheChickenPlugin's MapZone over region 12440).
pub struct LeverArea;
impl zones::Behavior<Live> for LeverArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(&self, _: &Zone<Live>, host: &mut Live, entity: &NodeHandle) -> zones::Result<bool> {
        // A player: the extension read; any other entity: MapZone's true.
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        dm::zone_enter(host, entity).map_err(zerr)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        dm::zone_leave(host, entity).map_err(zerr)
    }
}

fn zerr(e: Error) -> zones::Error {
    zones::Error::Binding(format!("LeverZone: {e:?}"))
}

impl dm::Host for Live {
    fn dm_climb(&mut self, player: &NodeHandle, anim: i32, to: [i32; 3]) -> Result<()> {
        let p = P(player.clone());
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::global::GHost { live: self },
            &super::global::GNode::Entity(p.clone()),
            Some(anim),
            to,
            &[],
        );
        self.inner.drain(&p);
        climbed.map(|_| ()).map_err(bind)
    }
    fn dm_agility_walk(
        &mut self,
        player: &NodeHandle,
        course: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: Option<i32>,
    ) -> Result<()> {
        let walk = crate::world::agility::Walk {
            course_index: course,
            start,
            end,
            animation,
            experience: 0.0,
            message: None,
            infinite_run: false,
        };
        self.agility_walk(&P(player.clone()), walk).map_err(bind)
    }
    fn dm_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        Ok(self
            .inner
            .state
            .node_location(player.node)
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates())
    }
    fn dm_region_object(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<SceneryRef>> {
        let walk = &mut self.walk;
        let object = walk
            .scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(bind)?;
        Ok(object.map(|o| {
            let o = o.read();
            SceneryRef {
                id: o.id,
                at: o.location.coordinates(),
            }
        }))
    }
    fn dm_replace(&mut self, object: &SceneryRef, with: Replacement, ticks: i32) -> Result<()> {
        use crate::world::doors::Context;
        let remove = self.manor_object(object)?;
        let (shape, rotation) = {
            let o = remove.read();
            (o.shape, o.rotation)
        };
        let mut opener = super::items::doors::Opener { live: self };
        let construct = opener
            .construct(
                with.id,
                location(with.at),
                shape,
                with.rotation.unwrap_or(rotation),
            )
            .map_err(bind)?;
        if let Some(charge) = with.charge {
            construct.write().charge = charge;
        }
        opener
            .replace(&remove, construct, Some(ticks), true)
            .map(|_| ())
            .map_err(bind)
    }
    fn dm_remove(&mut self, object: Option<&SceneryRef>) -> Result<()> {
        let Some(object) = object else {
            return Ok(());
        };
        let handle = self.manor_object(object)?;
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::remove(&mut world, Some(&handle))
            .map(|_| ())
            .map_err(bind)
    }
    fn dm_add(&mut self, id: i32, at: [i32; 3]) -> Result<()> {
        // new Scenery(id, location): type 10, rotation 0.
        let walk = &mut self.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            location(at),
            10,
            0,
            false,
        )
        .map_err(bind)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::add(&mut world, Some(&object), -1, None)
            .map(|_| ())
            .map_err(bind)
    }
    fn dm_path_walk(&mut self, player: &NodeHandle, to: [i32; 3]) -> Result<()> {
        // Pathfinder.find(player, destination).walk(player): SMART, near.
        let node = player.node;
        self.with_walk(|world| {
            let path = world.find_path(node, location(to), crate::world::movement::SMART, true)?;
            world.walk_path(node, path)
        })
        .map_err(bind)
    }
    fn dm_face_location(&mut self, player: &NodeHandle, at: [i32; 3]) -> Result<()> {
        self.inner
            .canonical(&P(player.clone()))
            .player
            .masks()
            .face_location(Some(location(at)))
            .map(|_| ())
            .map_err(bind)
    }
    fn dm_second_door(
        &mut self,
        object: &SceneryRef,
        _: &NodeHandle,
    ) -> Result<Option<SceneryRef>> {
        let handle = self.manor_object(object)?;
        let mut opener = super::items::doors::Opener { live: self };
        let second = doors::second_door(&mut opener, &handle).map_err(bind)?;
        Ok(second.map(|o| {
            let o = o.read();
            SceneryRef {
                id: o.id,
                at: o.location.coordinates(),
            }
        }))
    }
    fn dm_submit_pulse(&mut self, player: &NodeHandle, pulse: ManorPulse) -> Result<()> {
        let from = self.inner.ticks + 1;
        self.content.manor.pulses.push(Run {
            player: P(player.clone()),
            pulse,
            from,
        });
        Ok(())
    }
    fn dm_manual_hit(&mut self, player: &NodeHandle, hit: i32) -> Result<()> {
        let p = P(player.clone());
        let result = crate::world::combat_pulse::impact::manual_hit(
            self,
            &p,
            Some(&p),
            hit,
            Some(crate::world::combat_pulse::HitsplatType::Normal),
        )
        .map(|_| ())
        .map_err(bind);
        self.sync_combat();
        result
    }
    fn dm_lever_extension(&mut self, player: &NodeHandle) -> Result<Option<[bool; 6]>> {
        Ok(self.content.manor.levers.get(&player.node).copied())
    }
    fn dm_add_lever_extension(&mut self, player: &NodeHandle, levers: [bool; 6]) -> Result<()> {
        self.content.manor.levers.insert(player.node, levers);
        Ok(())
    }
    fn dm_levers(&mut self, player: &NodeHandle) -> Result<[bool; 6]> {
        Ok(self.manor_levers(player))
    }
    fn dm_store_levers(&mut self, player: &NodeHandle, levers: [bool; 6]) -> Result<()> {
        self.content.manor.levers.insert(player.node, levers);
        Ok(())
    }
    fn dm_saved_levers(&mut self, player: &NodeHandle) -> Result<[bool; 6]> {
        let p = P(player.clone());
        let saved = self
            .inner
            .with_profile(&p, |profile| profile.saved.quest.draynor_lever.clone())
            .map_err(bind)?;
        let mut levers = [true; 6];
        for (l, s) in levers.iter_mut().zip(saved) {
            *l = s;
        }
        Ok(levers)
    }
    fn dm_store_saved_levers(&mut self, player: &NodeHandle, levers: [bool; 6]) -> Result<()> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| {
                profile.saved.quest.draynor_lever = levers.to_vec()
            })
            .map_err(bind)
    }
    fn dm_configure_lever_zone(&mut self) -> Result<()> {
        let zone = Zone::new(Some(dm::LEVER_ZONE), true, &[], LeverArea);
        zone.register_region(self, dm::LEVER_REGION).map_err(bind)?;
        zone.configure(self).map_err(bind)
    }
}

impl ff::Host for Live {
    fn ff_add_handler(&mut self, with: i32) -> Result<()> {
        use crate::world::packet_handlers::use_with::{HandlerData, ITEM_TYPE};
        let handler = crate::definitions::item::Shared::new(HandlerData {
            name: ff::SIMPLE_NAME.into(),
            allowed_nodes: Some(ff::usables()),
            dynamic: false,
            handler: FISHFOOD_HANDLER,
        });
        self.item_actions
            .use_handlers
            .add_handler(with, ITEM_TYPE, &handler);
        Ok(())
    }
    fn ff_pulse_run(
        &mut self,
        player: &NodeHandle,
        used: i32,
        with: i32,
        product: Option<i32>,
    ) -> Result<()> {
        let at = self.inner.ticks + 1;
        let food = &mut self.content.manor.fishfood;
        food.retain(|(p, _, _)| p.node() != player.node);
        food.push((P(player.clone()), at, (used, with, product)));
        Ok(())
    }
    fn ff_message_null(&mut self, _: &NodeHandle) -> Result<()> {
        // PacketDispatch.sendMessage(null): the message's null string.
        Err(Error::Binding(
            "NullPointerException: FishfoodPlugin's sendMessage(msgFor) of a pair no use names"
                .into(),
        ))
    }
}
