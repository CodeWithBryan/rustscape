//! The Restless Ghost's live state (docs/restless-ghost.md): the answers to
//! `world::content::lumbridge::restless_ghost_plugin::Host` beyond the game
//! attributes (super::ported::restless_ghost_plugin), and what the ghost and
//! the skeleton keep.
//!
//! - RestlessGhostPlugin's static `GHOST` is the world's: made (never
//!   reclaimed) on the first coffin or altar option of any player, kept here.
//! - The ghost's hiding pulse (`Pulse(100, GHOST)`) is due 100 ticks after
//!   the coffin shows it and runs after the world runner's pulses
//!   ([`Live::restless_ghost_tick`]); the ghost is never cleared.
//! - The skeleton's "player" attribute (a Player) is kept by node here, as
//!   Vampire Slayer's Count Draynor's is: the live attribute store holds no
//!   player values. RestlessGhostNPC's tick, finalizeDeath, isAttackable and
//!   isHidden (`world::npc_classes::classes`) read it through the live
//!   `npc_classes::Host` (super::subclasses). A player's logout drops it from
//!   every NPC: the skeleton's tick then finds no player and keeps it (the
//!   original's leash reads the attribute's player, gone with the logout).
//! - RestlessGhostSkull is a use handler ([`SKULL_HANDLER`], dispatched by
//!   items::milking) over the skull's id on its three coffins.
//! - `npc.setRespawn(false)` is Vampire Slayer's no-respawn attribute.
use super::{P, host::Live};
use crate::world::{
    content::{SceneryRef, lumbridge::restless_ghost_plugin as rgp},
    dialogue::{Error, NodeHandle, Result},
    doors::Location,
    packet_handlers::use_with::HandlerData,
    player_walk::Node,
};
use std::collections::BTreeMap;

/// The UseWithHandler id of RestlessGhostSkull (items::milking dispatches it).
pub const SKULL_HANDLER: usize = 94;

/// What the live world keeps for The Restless Ghost.
#[derive(Default)]
pub struct GhostWorld {
    /// RestlessGhostPlugin's static `GHOST`.
    pub ghost: Option<P>,
    /// The hiding pulses: the tick each runs on.
    pub hides: Vec<i32>,
    /// Each skeleton's "player" (by the NPC's node).
    pub owner: BTreeMap<Node, P>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: the NPCs it was the "player" of lose it.
    pub fn restless_ghost_logout(&mut self, node: Node) {
        self.content
            .restless_ghost
            .owner
            .retain(|_, p| p.node() != node);
    }
    /// The "player" attribute of a RestlessGhostNPC this world made.
    pub fn restless_ghost_player(&self, npc: Node) -> Option<P> {
        self.content.restless_ghost.owner.get(&npc).cloned()
    }
    /// RestlessGhostNPC's `finalizeDeath`: `removeAttribute("player")`.
    pub fn restless_ghost_remove_player(&mut self, npc: Node) {
        self.content.restless_ghost.owner.remove(&npc);
    }
    /// RestlessGhostNPC's `isHidden(viewer)` (`npc_classes::classes::is_hidden`)
    /// for an NPC of that class, or `None`.
    pub fn restless_ghost_hidden(
        &mut self,
        viewer: &P,
        npc: Node,
    ) -> Option<std::result::Result<bool, crate::world::npc_classes::Error>> {
        use crate::world::{creatures::classes::WorldClass, npc_classes as nc};
        let row = self.inner.npcs.rows.get(&npc)?;
        if row.class != Some(WorldClass::Npc(nc::Class::RestlessGhost)) {
            return None;
        }
        let handle = self.inner.state.retain_node(npc).ok()?;
        let result = nc::classes::is_hidden(
            &mut super::subclasses::Classes::new(self),
            &P(handle),
            Some(viewer),
        );
        Some(result.map(|hidden| hidden.unwrap_or(false)))
    }
    /// The hiding pulses that are due: `GHOST.setInvisible(true)`.
    pub fn restless_ghost_tick(&mut self) -> std::result::Result<(), String> {
        let now = self.inner.ticks;
        let hides = &mut self.content.restless_ghost.hides;
        let due = hides.iter().filter(|at| **at <= now).count();
        hides.retain(|at| *at > now);
        for _ in 0..due {
            rgp::hide(self).map_err(|e| format!("RestlessGhostPlugin's pulse: {e:?}"))?;
        }
        Ok(())
    }
    /// RestlessGhostSkull's `handle(event)` of the skull on a scenery.
    pub fn restless_ghost_skull_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::items::Node>,
    ) -> Result<bool> {
        let super::items::Node::Scenery(object) = &event.with else {
            return Err(Error::Binding(
                "ClassCastException: RestlessGhostSkull's (Scenery) used-with node".into(),
            ));
        };
        let scenery = {
            let o = object.read();
            SceneryRef {
                id: o.id,
                at: o.location.coordinates(),
            }
        };
        let handled = rgp::skull_handle(self, &player.0, &scenery);
        self.inner.drain(player);
        handled
    }
}

impl Live {
    fn rg_set_invisible(&mut self, npc: &P, invisible: bool) -> Result<()> {
        crate::world::zones::Host::set_invisible(self, &npc.0, invisible).map_err(bind)
    }
}

/// The rest of `restless_ghost_plugin::Host` (the attributes are
/// super::ported::restless_ghost_plugin's).
impl Live {
    pub(super) fn rg_ghost_npc(&mut self) -> Option<P> {
        self.content.restless_ghost.ghost.clone()
    }
    pub(super) fn rg_make_ghost(&mut self, id: i32, at: [i32; 3]) -> Result<P> {
        let [x, y, z] = at;
        let npc = self
            .npc_construct(id, Some(Location::new(x, y, z)), None)
            .map_err(|e| Error::Binding(format!("new RestlessGhostNPC({id}): {e:?}")))?;
        let npc = P(npc);
        self.content.restless_ghost.ghost = Some(npc.clone());
        Ok(npc)
    }
    pub(super) fn rg_init(&mut self, npc: &P) -> Result<()> {
        self.npc_init(npc.node()).map_err(bind)
    }
    pub(super) fn rg_invisible(&mut self, npc: &P) -> bool {
        self.inner
            .npcs
            .ai
            .get(&npc.node())
            .is_some_and(|ai| ai.invisible)
    }
    pub(super) fn rg_invisible_set(&mut self, npc: &P, invisible: bool) -> Result<()> {
        self.rg_set_invisible(npc, invisible)
    }
    pub(super) fn rg_hide_later(&mut self) {
        let at = self.inner.ticks + rgp::SHOW_TICKS;
        self.content.restless_ghost.hides.push(at);
    }
    pub(super) fn rg_replace(&mut self, scenery: &SceneryRef, with: i32) -> Result<()> {
        use crate::world::scenery::{self as builder, ReplaceMode};
        let object = self.content_scenery(scenery)?;
        let (at, shape, rotation) = {
            let o = object.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let walk = &mut self.walk;
        // object.transform(with): the same location, type and rotation.
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            with,
            at,
            shape,
            rotation,
            false,
        )
        .map_err(|e| bind(&e))?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&object),
            Some(&construct),
            ReplaceMode::default(),
        )
        .map_err(|e| bind(&e))?;
        Ok(())
    }
    pub(super) fn rg_create(&mut self, id: i32, at: [i32; 3]) -> Result<P> {
        let [x, y, z] = at;
        self.npc_construct_transient(id, Some(Location::new(x, y, z)), None)
            .map(P)
            .map_err(|e| Error::Binding(format!("NPC.create({id}): {e:?}")))
    }
    pub(super) fn rg_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        crate::world::content::burthorpe::harold_dialogue::Host::harold_set_walks(self, npc, walks)
    }
    pub(super) fn rg_respawn(&mut self, npc: &P, respawn: bool) {
        if respawn {
            self.inner.remove_attribute(npc.node(), "npc:no-respawn");
        } else {
            self.inner.set_attribute(
                npc.node(),
                "npc:no-respawn",
                super::combat::Attr::Bool(true),
            );
        }
    }
    pub(super) fn rg_owner(&mut self, npc: &P, player: &NodeHandle) {
        self.content
            .restless_ghost
            .owner
            .insert(npc.node(), P(player.clone()));
    }
    pub(super) fn rg_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.combat_attack(npc, &P(player.clone())).map_err(bind)?;
        self.inner.drain(&P(player.clone()));
        Ok(())
    }
    /// `new RestlessGhostNPC().newInstance(arg)`: the prototype made and
    /// its ids mapped in the live world's class registry, as the start-up's
    /// class scan does for a scanned AbstractNPC.
    pub(super) fn rg_define_class(&mut self) -> Result<()> {
        use crate::world::creatures::classes::WorldClass;
        let spawning = &mut self.content.spawning;
        let mut prototypes = crate::startup::npcs::Prototypes {
            npcs: &mut self.inner.npcs,
            definitions: &mut spawning.definitions,
            archive: spawning.archive.as_deref(),
        };
        let mut registry = std::mem::take(&mut prototypes.npcs.classes);
        let result = crate::world::npc_classes::registry::define(
            &mut prototypes,
            &mut registry,
            WorldClass::Npc(crate::world::npc_classes::Class::RestlessGhost),
        );
        prototypes.npcs.classes = registry;
        result.map(|_| ()).map_err(|e| bind(&e))
    }
    pub(super) fn rg_use_handler(&mut self, scenery: i32) {
        let handler = crate::definitions::item::Shared::new(HandlerData {
            name: rgp::SKULL_SIMPLE_NAME.into(),
            allowed_nodes: Some(vec![
                crate::world::content::lumbridge::restless_ghost::SKULL,
            ]),
            dynamic: false,
            handler: SKULL_HANDLER,
        });
        self.item_actions
            .use_handlers
            .add_handler(scenery, 2, &handler);
    }
}
