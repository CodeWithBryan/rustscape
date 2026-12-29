//! Black Knights' Fortress's live state (docs/black-knights-fortress.md): the
//! answers to `world::content::falador::bk_fortress_plugin::Host`
//! (BKFortressPlugin, BKCabbagePlugin) and
//! `world::content::falador::fortress_guard_dialogue::Host`.
//!
//! - BKFortressPlugin's two anonymous pulses are kept here and run once a
//!   tick after the world runner's pulses ([`Live::black_knights_fortress_tick`]):
//!   the grill's `Pulse(2, player)` from two ticks after its submission,
//!   dropped when its player leaves; the dossier's `Pulse(1)` (no node) each
//!   tick from the next, dropped with a departed player (nothing of the
//!   player is left to update).
//! - BKCabbagePlugin is a use handler on the hole ([`CABBAGE_HANDLER`],
//!   dispatched by super::items::milking).
use super::{P, host::Live};
use crate::world::{
    content::{
        self, SceneryRef,
        falador::{bk_fortress_plugin as bk, fortress_guard_dialogue as fg},
    },
    dialogue::{Error, NodeHandle, Result},
    doors::Location,
    player_walk::Node,
};

/// BKCabbagePlugin's handler id in this world (super::items::milking's
/// dispatch).
pub const CABBAGE_HANDLER: usize = 96;

/// A running pulse of BKFortressPlugin.
pub struct Run {
    pub player: P,
    pub pulse: bk::BkPulse,
    /// The first tick it may run on.
    pub from: i32,
}

/// What the live world keeps for the fortress.
#[derive(Default)]
pub struct FortressWorld {
    pub pulses: Vec<Run>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: its pulses go.
    pub fn black_knights_fortress_logout(&mut self, node: Node) {
        self.content
            .fortress
            .pulses
            .retain(|r| r.player.node() != node);
    }
    /// The fortress's pulses due this tick, each run once.
    pub fn black_knights_fortress_tick(&mut self) -> std::result::Result<(), String> {
        let now = self.inner.ticks;
        let runs = std::mem::take(&mut self.content.fortress.pulses);
        let mut kept = Vec::new();
        for mut r in runs {
            if r.from > now {
                kept.push(r);
                continue;
            }
            if !self.inner.node_active(r.player.node()) {
                continue;
            }
            let done = bk::pulse(self, &r.player.0, &mut r.pulse);
            self.inner.drain(&r.player);
            // As the canonical pulse runner: a failed pulse is logged and
            // dropped alone; the others (other players') keep running.
            match done {
                Ok(false) => kept.push(r),
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("BKFortressPlugin pulse failed: {e:?}")),
            }
        }
        kept.append(&mut self.content.fortress.pulses);
        self.content.fortress.pulses = kept;
        Ok(())
    }
    /// BKCabbagePlugin's `handle(event)` of an item used on the hole.
    pub fn bk_cabbage_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::items::Node>,
    ) -> Result<bool> {
        let (super::items::Node::Item(used), super::items::Node::Scenery(object)) =
            (&event.used, &event.with)
        else {
            return Err(Error::Binding(
                "BKCabbagePlugin: an event node that is not an item on a scenery".into(),
            ));
        };
        let used = used.read().id();
        let scenery = {
            let o = object.read();
            SceneryRef {
                id: o.id,
                at: o.location.coordinates(),
            }
        };
        let handled = bk::cabbage_handle(self, &player.0, used, &scenery);
        self.inner.drain(player);
        handled
    }
}

impl bk::Host for Live {
    fn bk_climb_ladder(
        &mut self,
        player: &NodeHandle,
        ladder: &SceneryRef,
        option: &str,
    ) -> Result<()> {
        let p = P(player.clone());
        let ladder = self.content_scenery(ladder)?;
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::global::GHost { live: self },
            &super::global::GNode::Entity(p.clone()),
            Some(&super::global::GNode::Scenery(ladder)),
            Some(option),
        );
        self.inner.drain(&p);
        climbed.map(|_| ()).map_err(bind)
    }
    fn bk_all_in_equipment(&mut self, player: &NodeHandle, ids: &[i32]) -> Result<bool> {
        for &id in ids {
            if !content::Services::api_in_equipment(self, player, id, 1)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn bk_node_item(&mut self, id: i32) -> Result<Self::Item> {
        crate::world::dialogue_dsl::Host::new_item_amount(self, id, 1)
    }
    fn bk_submit_pulse(&mut self, player: &NodeHandle, pulse: bk::BkPulse) -> Result<()> {
        let delay = match pulse {
            bk::BkPulse::Listen => 2,
            bk::BkPulse::Read { .. } => 1,
        };
        let from = self.inner.ticks + delay;
        self.content.fortress.pulses.push(Run {
            player: P(player.clone()),
            pulse,
            from,
        });
        Ok(())
    }
    fn bk_lock(&mut self, player: &NodeHandle) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&P(player.clone()).0).map_err(bind)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn bk_unlock(&mut self, player: &NodeHandle) -> Result<()> {
        let state = &mut self.inner.state;
        state.locks(&P(player.clone()).0).map_err(bind)?.unlock();
        Ok(())
    }
    fn bk_add_use_handler(&mut self) -> Result<()> {
        use crate::world::packet_handlers::use_with::{HandlerData, OBJECT_TYPE};
        let handler = crate::definitions::item::Shared::new(HandlerData {
            name: bk::CABBAGE_SIMPLE_NAME.into(),
            allowed_nodes: Some(vec![bk::CABBAGE, bk::MANOR_CABBAGE]),
            dynamic: false,
            handler: CABBAGE_HANDLER,
        });
        self.item_actions
            .use_handlers
            .add_handler(bk::HOLE, OBJECT_TYPE, &handler);
        Ok(())
    }
}

impl fg::Host for Live {
    fn fg_local_npcs(&mut self, player: &NodeHandle) -> Result<Vec<P>> {
        // RegionManager.getLocalNPCs(player.getLocation()): MapDistance.RENDERING (15).
        let at = self
            .inner
            .state
            .node_location(player.node)
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates();
        let nodes = self
            .local(
                Location::new(at[0], at[1], at[2]),
                15,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(bind)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn fg_npc_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.combat_attack(npc, &P(player.clone())).map_err(bind)?;
        self.inner.drain(&P(player.clone()));
        Ok(())
    }
}
