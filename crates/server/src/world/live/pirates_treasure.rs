//! Pirate's Treasure's live state (docs/pirates-treasure.md):
//! PiratesTreasurePlugin's answers
//! (`world::content::portsarim::pirates_treasure_plugin::Host`) and what the
//! gardener (GardenerNPC, 1217) its dig makes keeps.
//!
//! - The item handlers (the message's "read", the casket's "open") are
//!   [`ContentItemOption`]s in the item definitions' handlers, dispatched
//!   from the item option path (`items.rs`) to
//!   `content::item_option_handler`.
//! - The dig spots are DigSpadeHandler registrations of the everyday
//!   statics (`NoCallback::ContentDig`), run from the dig pulse through
//!   `content::dig_action`.
//! - The gardener's "target" (a Player) is kept by node here: the live
//!   attribute store holds no player values. GardenerNPC's tick, finalizeDeath
//!   and isAttackable (`world::npc_classes::classes`) read it through the
//!   live `npc_classes::Host` (super::subclasses); isAttackable is the NPC's
//!   runtime class in the combat kernel ([`GardenerClass`]).
//! - GardenerNPC's leash pulse (`GameWorld.Pulser.submit(new Pulse(2))`,
//!   clearing the gardener) is a clear due two ticks later, run after the
//!   world runner's pulses ([`Live::pirates_treasure_tick`]); a gardener
//!   already gone is skipped. A player's logout drops the target (its handle
//!   would outlive the player) and makes the clear the leash's inactive
//!   target leads to: due on the tick after the next.
//! - PortSarimPlugin's one-tick pulses (the guard's line, the crate's
//!   search) run from the same tick hook, after the leash clears; a player's
//!   logout drops theirs.
//! - `npc.setRespawn(false)` is Vampire Slayer's no-respawn attribute.
use super::{P, host::Live};
use crate::world::{
    content::portsarim::pirates_treasure_plugin as ptp,
    content::{
        SceneryRef,
        portsarim::{port_sarim_plugin as psp, wydin_dialogue},
    },
    dialogue::{Error, NodeHandle, Result},
    player_managers::hint_icons::{self, Target},
    player_walk::Node,
};
use std::collections::BTreeMap;

/// What the live world keeps for Pirate's Treasure.
#[derive(Default)]
pub struct PiratesWorld {
    /// Each gardener's "target" (by the NPC's node).
    pub target: BTreeMap<Node, P>,
    /// The leash pulses: a gardener and the tick its clear runs on.
    pub clears: Vec<(P, i32)>,
    /// PortSarimPlugin's `Pulse(1)`s: the player, the tick it runs on.
    pub sarim: Vec<(P, i32, psp::SarimPulse)>,
}

/// PiratesTreasurePlugin's handler object in an item definition's handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentItemOption(pub &'static str);
impl crate::definitions::option_handler::NativeOptionHandler for ContentItemOption {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: the gardeners it was the target of lose it.
    pub fn pirates_treasure_logout(&mut self, node: Node) {
        // PortSarimPlugin's pulses of a player who left are dropped.
        self.content
            .pirates_treasure
            .sarim
            .retain(|(p, _, _)| p.node() != node);
        let due = self.inner.ticks + 3;
        let gone: Vec<Node> = self
            .content
            .pirates_treasure
            .target
            .iter()
            .filter(|(_, p)| p.node() == node)
            .map(|(npc, _)| *npc)
            .collect();
        for npc in gone {
            self.content.pirates_treasure.target.remove(&npc);
            if let Ok(handle) = self.inner.state.retain_node(npc) {
                self.content.pirates_treasure.clears.push((P(handle), due));
            }
        }
    }
    /// GardenerNPC's leash pulse: the gardener cleared `delay` ticks later.
    pub fn gardener_submit_clear(&mut self, npc: &P, delay: i32) {
        let due = self.inner.ticks + delay;
        self.content
            .pirates_treasure
            .clears
            .push((npc.clone(), due));
    }
    /// The leash pulses that are due: each gardener still in the world is
    /// cleared (and loses its target).
    pub fn pirates_treasure_tick(&mut self) -> std::result::Result<(), String> {
        let now = self.inner.ticks;
        let (due, kept): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.content.pirates_treasure.clears)
                .into_iter()
                .partition(|(_, at)| *at <= now);
        self.content.pirates_treasure.clears = kept;
        for (npc, _) in due {
            if !self.inner.node_active(npc.node()) {
                continue;
            }
            self.content.pirates_treasure.target.remove(&npc.node());
            self.npc_clear(&npc.0)
                .map_err(|e| format!("GardenerNPC clear: {e:?}"))?;
        }
        let (due, kept): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.content.pirates_treasure.sarim)
                .into_iter()
                .partition(|(_, at, _)| *at <= now);
        self.content.pirates_treasure.sarim.extend(kept);
        for (player, _, pulse) in due {
            if !self.inner.node_active(player.node()) {
                continue;
            }
            psp::pulse(self, &player.0, pulse)
                .map_err(|e| format!("PortSarimPlugin pulse: {e:?}"))?;
            self.inner.drain(&player);
        }
        Ok(())
    }
    /// The "target" attribute of a gardener this world made.
    pub fn gardener_target(&self, npc: Node) -> Option<P> {
        self.content.pirates_treasure.target.get(&npc).cloned()
    }
    /// `handle(player, item, option)` of a [`ContentItemOption`] handler.
    pub fn content_item_option(
        &mut self,
        class: &str,
        player: &P,
        id: i32,
        option: &str,
    ) -> Result<bool> {
        let handler = crate::world::content::item_option_handler::<Live>(class)
            .ok_or_else(|| Error::Binding(format!("no item side of {class}")))?;
        let result = (handler.handle)(self, &player.0, id, option);
        self.inner.drain(player);
        result
    }
    /// A content DigAction's `run(player)` (`content::dig_action`).
    pub fn content_dig(&mut self, class: &str, player: &P) -> Result<()> {
        let run = crate::world::content::dig_action::<Live>(class)
            .ok_or_else(|| Error::Binding(format!("no dig action of {class}")))?;
        let result = run(self, &player.0);
        self.inner.drain(player);
        result
    }
}

impl ptp::Host for Live {
    fn pt_put_item_option_handler(
        &mut self,
        id: i32,
        key: &str,
        class: &'static str,
    ) -> Result<()> {
        let handler =
            crate::definitions::option_handler::Handler::new(class, ContentItemOption(class));
        self.inner.items.for_id(id).write().handlers.insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn pt_register_dig(&mut self, at: [i32; 3], class: &'static str) -> Result<bool> {
        self.register_content_dig(at, class).map_err(Error::Binding)
    }
    fn pt_gardener_attack(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| profile.saved.quest.gardener_attack)
            .map_err(bind)
    }
    fn pt_npc_set_target(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.content
            .pirates_treasure
            .target
            .insert(npc.node(), P(player.clone()));
        Ok(())
    }
    fn pt_npc_init(&mut self, npc: &P) -> Result<()> {
        self.npc_init(npc.node()).map_err(bind)
    }
    fn pt_npc_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.combat_attack(npc, &P(player.clone())).map_err(bind)?;
        self.inner.drain(&P(player.clone()));
        Ok(())
    }
    fn pt_open_message(&mut self, player: &NodeHandle) -> Result<()> {
        crate::world::player_death::Host::open_component(self, player, ptp::MESSAGE_COMPONENT)
            .map_err(bind)
    }
    fn pt_hint_icon(&mut self, player: &NodeHandle, npc: &P) -> Result<i32> {
        let p = P(player.clone());
        hint_icons::register(self, &p, Some(&Target::Entity(npc.0.clone()))).map_err(bind)
    }
}

/// GardenerNPC's `isAttackable` (`world::npc_classes::classes::is_attackable`)
/// as the NPC's runtime class in the combat kernel: only by its target, then
/// the NPC member.
pub struct GardenerClass;
impl crate::world::npc_behaviour::NpcClass<Live> for GardenerClass {
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        style: Option<crate::world::combat_swing::CombatStyle>,
        message: bool,
    ) -> crate::world::npc_behaviour::Result<bool> {
        match crate::world::npc_classes::classes::is_attackable(
            &mut super::subclasses::Classes::new(h),
            npc,
            Some(attacker),
        )
        .map_err(|e| crate::world::npc_behaviour::Error::Binding(format!("{e:?}")))?
        {
            Some(answer) => Ok(answer),
            None => crate::world::npc_behaviour::combat::npc_is_attackable(
                h, npc, attacker, style, message,
            ),
        }
    }
}

impl psp::Host for Live {
    fn psp_submit_pulse(&mut self, player: &NodeHandle, pulse: psp::SarimPulse) -> Result<()> {
        let at = self.inner.ticks + 1;
        self.content
            .pirates_treasure
            .sarim
            .push((P(player.clone()), at, pulse));
        Ok(())
    }
    fn psp_player_location(&mut self, player: &NodeHandle) -> Result<[i32; 3]> {
        Ok(self
            .inner
            .state
            .node_location(player.node)
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates())
    }
}

impl wydin_dialogue::Host for Live {
    fn wydin_autowalk_door(&mut self, player: &NodeHandle, door: &SceneryRef) -> Result<()> {
        let object = self.content_scenery(door)?;
        crate::world::content::listener::ListenerHost::handle_autowalk_door(
            self,
            player,
            Some(&object),
        )?;
        Ok(())
    }
}
