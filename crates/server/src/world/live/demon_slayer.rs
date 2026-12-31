//! Demon Slayer's live state (docs/demon-slayer.md): the answers to the
//! ported dialogues' own Hosts.
//!
//! - Traiborn's closet (`world::content::varrock::traiborn_dialogue`): the
//!   scenery his incantation adds (kept here, so the pulse removes that
//!   object) and the closet pulse (`Pulse(1)`, no nodes), run once a tick
//!   from the tick after it was submitted until it answers true
//!   ([`Live::demon_slayer_tick`]). The pulse has no checked node: a player
//!   who leaves does not stop it (its face of the player fails and is
//!   logged; the closet still goes).
//! - Sir Prysin's box (`world::content::varrock::sir_prysin_dialogue`): the
//!   Silverlight pulse (`Pulse(1, player)`), run once a tick from the tick
//!   after it was submitted until it answers true or the player leaves.
//! - DemonSlayerPlugin and DSlayerDrainPlugin
//!   (`world::content::varrock::demon_slayer_plugin`): the drain's use
//!   handler ([`DRAIN_HANDLER`], allowed node the bucket of water, with
//!   DSlayerDrainPlugin's `getDestination` as a destination override), the
//!   saved `demonSlayer[0]` flag (`profile.saved.quest.demon_slayer`) and
//!   the player's combat pulse on Delrith.
use super::{P, host::Live};
use crate::world::{
    content::{
        Actor, SceneryRef,
        varrock::{
            demon_slayer_plugin as dp,
            sir_prysin_dialogue::{self as sp, SilverlightPulse},
            traiborn_dialogue::{self as tb, Closet, ClosetPulse},
        },
    },
    dialogue::{Error, NodeHandle, Result},
    doors::{self, Location},
    player_walk::Node,
};

/// DSlayerDrainPlugin's use handler on the castle drain.
pub const DRAIN_HANDLER: usize = 99;

/// DSlayerDrainPlugin's `getDestination` object (a destination override).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrainDestination;
impl crate::world::component_objects::NativeObject for DrainDestination {}

/// What the live world keeps for Demon Slayer.
#[derive(Default)]
pub struct DemonSlayerWorld {
    /// The closets Traiborn put up, with their scenery objects.
    pub closets: Vec<(Closet, doors::Handle)>,
    /// The closet pulses, each with the tick it first runs on.
    pub closet_pulses: Vec<(ClosetPulse<P>, i32)>,
    /// Sir Prysin's Silverlight pulses: the player, the pulse, the tick it
    /// first runs on.
    pub silverlight_pulses: Vec<(NodeHandle, SilverlightPulse<Live>, i32)>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: the Silverlight pulse of the player stops
    /// (`Pulse(1, player)`); the closet pulse checks no node.
    pub fn demon_slayer_logout(&mut self, node: Node) {
        self.content
            .demon_slayer
            .silverlight_pulses
            .retain(|(p, _, _)| p.node != node);
    }
    /// The closet and Silverlight pulses due this tick.
    pub fn demon_slayer_tick(&mut self) -> std::result::Result<(), String> {
        self.silverlight_tick();
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.content.demon_slayer.closet_pulses);
        let mut kept = Vec::new();
        for (mut pulse, at) in pulses {
            if at > now {
                kept.push((pulse, at));
                continue;
            }
            let player = pulse.player.clone();
            match tb::closet_pulse(self, &mut pulse) {
                Ok(true) => {}
                Ok(false) => kept.push((pulse, at)),
                Err(e) => {
                    self.inner
                        .log_line(format!("TraibornDialogue closet pulse failed: {e:?}"));
                    if pulse.counter <= 7 {
                        kept.push((pulse, at));
                    }
                }
            }
            if let Some(p) = player.filter(|p| self.inner.node_active(p.node)) {
                self.inner.drain(&P(p));
            }
        }
        kept.append(&mut self.content.demon_slayer.closet_pulses);
        self.content.demon_slayer.closet_pulses = kept;
        Ok(())
    }
}

impl Live {
    fn silverlight_tick(&mut self) {
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.content.demon_slayer.silverlight_pulses);
        let mut kept = Vec::new();
        for (player, mut pulse, at) in pulses {
            if at > now {
                kept.push((player, pulse, at));
                continue;
            }
            if !self.inner.node_active(player.node) {
                continue;
            }
            match sp::silverlight_pulse(self, &mut pulse) {
                Ok(true) => {}
                Ok(false) => kept.push((player.clone(), pulse, at)),
                Err(e) => self
                    .inner
                    .log_line(format!("SirPyrsinDialogue Silverlight pulse failed: {e:?}")),
            }
            if self.inner.node_active(player.node) {
                self.inner.drain(&P(player));
            }
        }
        kept.append(&mut self.content.demon_slayer.silverlight_pulses);
        self.content.demon_slayer.silverlight_pulses = kept;
    }
    fn actor_p(entity: Actor<'_, P>) -> P {
        match entity {
            Actor::Player(p) => P(p.clone()),
            Actor::Npc(n) => n.clone(),
        }
    }
    fn ds_location(&mut self, node: Node) -> Result<[i32; 3]> {
        Ok(self
            .inner
            .state
            .node_location(node)
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates())
    }
    /// DSlayerDrainPlugin's `getDestination(player, with)` for the use-with
    /// movement pulse of `player`: a destination override token whose tile
    /// is (3225, 3495) (cleared at the arrival, as setDest's).
    pub fn drain_destination_token(&mut self, player: Node) -> usize {
        let [x, y, z] = dp::POUR_DESTINATION;
        let function = crate::world::interaction_listeners::Function::new(
            crate::world::interaction_listeners::FunctionKind::Destination,
            dp::DRAIN_SIMPLE_NAME,
            DrainDestination,
        );
        let approaches = &mut self.walk.approaches;
        approaches.next_token = approaches.next_token.wrapping_add(1);
        let token = approaches.next_token;
        if let Some(old) = approaches.player_tokens.insert(player, token) {
            approaches.destinations.remove(&old);
        }
        approaches
            .destinations
            .insert(token, (function, Some(Location::new(x, y, z))));
        token
    }
    /// DSlayerDrainPlugin's `handle(event)`: an item used on the drain.
    pub fn ds_drain_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::items::Node>,
    ) -> Result<bool> {
        let super::items::Node::Scenery(object) = &event.with else {
            return Err(Error::Binding(
                "DSlayerDrainPlugin: an event node that is not a scenery".into(),
            ));
        };
        let scenery = {
            let o = object.read();
            SceneryRef {
                id: o.id,
                at: o.location.coordinates(),
            }
        };
        let handled = dp::drain_handle(self, &player.0, &scenery);
        self.inner.drain(player);
        handled
    }
}

impl sp::Host for Live {
    fn sp_teleport(&mut self, entity: Actor<'_, P>, at: [i32; 3]) -> Result<()> {
        let e = Self::actor_p(entity);
        let l = Location::new(at[0], at[1], at[2]);
        crate::world::activities::Host::set_teleport_location(self, &e.0, Some(&l)).map_err(bind)
    }
    fn sp_npc_location(&mut self, npc: &P) -> Result<[i32; 3]> {
        self.ds_location(npc.node())
    }
    fn sp_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        self.ds_location(player.node)
    }
    fn sp_lock(&mut self, entity: Actor<'_, P>) -> Result<()> {
        let e = Self::actor_p(entity);
        let state = &mut self.inner.state;
        let locks = state.locks(&e.0).map_err(bind)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn sp_unlock(&mut self, entity: Actor<'_, P>) -> Result<()> {
        let e = Self::actor_p(entity);
        let state = &mut self.inner.state;
        state.locks(&e.0).map_err(bind)?.unlock();
        Ok(())
    }
    fn sp_npc_walk_reset(&mut self, npc: &P) -> Result<()> {
        self.walk_reset(npc).map_err(bind)
    }
    fn sp_npc_pulse_clear(&mut self, npc: &P) -> Result<()> {
        let n = npc.node();
        self.with_walk(|world| world.clear_pulses(n)).map_err(bind)
    }
    fn sp_player_face(&mut self, player: &NodeHandle, npc: &P) -> Result<()> {
        self.entity_face(&P(player.clone()), Some(npc))
            .map_err(bind)
    }
    fn sp_npc_transform(&mut self, npc: &P, id: i32) -> Result<()> {
        self.npc_transform(npc.node(), id).map_err(bind)
    }
    fn sp_submit_pulse(
        &mut self,
        player: &NodeHandle,
        pulse: SilverlightPulse<Self>,
    ) -> Result<()> {
        let at = self.inner.ticks + 1;
        self.content
            .demon_slayer
            .silverlight_pulses
            .push((player.clone(), pulse, at));
        Ok(())
    }
}

impl dp::Host for Live {
    fn dp_attack(&mut self, player: &NodeHandle, npc: &P) -> Result<()> {
        let p = P(player.clone());
        self.combat_attack(&p, npc).map_err(bind)?;
        self.inner.drain(&p);
        Ok(())
    }
    fn dp_add_drain_handler(&mut self) -> Result<()> {
        use crate::world::packet_handlers::use_with::{HandlerData, OBJECT_TYPE};
        let handler = crate::definitions::item::Shared::new(HandlerData {
            name: dp::DRAIN_SIMPLE_NAME.into(),
            allowed_nodes: Some(vec![dp::BUCKET_OF_WATER]),
            dynamic: false,
            handler: DRAIN_HANDLER,
        });
        self.item_actions
            .use_handlers
            .add_handler(dp::DRAIN_ID, OBJECT_TYPE, &handler);
        Ok(())
    }
    fn dp_poured(&mut self, player: &NodeHandle) -> Result<bool> {
        // getDemonSlayer()[0]: the saved array always has its two entries.
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| {
                profile.saved.quest.demon_slayer.first().copied()
            })
            .map_err(bind)?
            .ok_or(Error::Index)
    }
    fn dp_set_poured(&mut self, player: &NodeHandle, value: bool) -> Result<()> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| {
                profile
                    .saved
                    .quest
                    .demon_slayer
                    .first_mut()
                    .map(|v| *v = value)
            })
            .map_err(bind)?
            .ok_or(Error::Index)
    }
}

impl tb::Host for Live {
    fn tb_scenery_add(&mut self, o: Closet) -> Result<()> {
        let walk = &mut self.walk;
        let [x, y, z] = o.at;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            o.id,
            Location::new(x, y, z),
            o.kind,
            o.rotation,
            false,
        )
        .map_err(bind)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::add(&mut world, Some(&object), -1, None).map_err(bind)?;
        self.content.demon_slayer.closets.push((o, object));
        Ok(())
    }
    fn tb_scenery_remove(&mut self, o: Closet) -> Result<()> {
        let Some(i) = self
            .content
            .demon_slayer
            .closets
            .iter()
            .position(|(c, _)| *c == o)
        else {
            return Ok(());
        };
        let (_, object) = self.content.demon_slayer.closets.remove(i);
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::remove(&mut world, Some(&object))
            .map(|_| ())
            .map_err(bind)
    }
    fn tb_submit_pulse(&mut self, pulse: ClosetPulse<P>) -> Result<()> {
        let at = self.inner.ticks + 1;
        self.content.demon_slayer.closet_pulses.push((pulse, at));
        Ok(())
    }
}
