//! The Dig Site workmen's "steal-from" in the live world
//! (`world::thieving_digsite`, whose library has the JVM corpus
//! `fixtures/thieving`; this binding has none): TheDigSiteListeners' one
//! listener registered at boot when the class is in the scan, with its
//! queued script. The class's other listeners (the quest) are not bound.
//!
//! Joined: pickpocketing's host (super::pickpocket's `Thief`: the tables,
//! `canRoll`, the roll, the chance, the animations, the stun, the hit, the
//! facing), the static Thieving level, the quest stage through the quest
//! framework (`quests::api::get_quest_stage`: the stage the save holds for
//! The Dig Site), `PICKPOCKET_ANIM`'s duration from the cache, the queued
//! NORMAL script, `addItemOrDrop`, the item dialogue and either side's
//! ForceChat. The two workman tables are made from the shared generator at
//! the first "steal-from"; the original makes them (and the class's other
//! tables) at the class scan.
use super::{
    super::{
        host::Live,
        scripts::{Queued, ScriptCall},
    },
    Node, P,
    pickpocket::Thief,
    woodcutting::{Bound, bind},
};
use crate::{
    scripts::Strength,
    world::{
        animation::Animation,
        combat_swing, global_items2 as gi,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        thieving_digsite::{self as digsite, Host, ScriptHost},
        thieving_pickpocket::{self as pick, Error, Result},
    },
};

/// The "steal-from" lambda.
pub struct StealFrom;
impl crate::world::component_objects::NativeObject for StealFrom {}

/// The queued script's lambda (either branch's).
pub const SCRIPT_LAMBDA: &str =
    "content.region.misthalin.digsite.quest.thedigsite.TheDigSiteListeners$defineListeners$4$1";

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Host for Thief<'_> {
    fn static_level(&mut self) -> Result<i32> {
        combat_swing::Host::static_level(self.live, &self.p, digsite::THIEVING).map_err(fail)
    }
    fn quest_stage(&mut self) -> Result<i32> {
        let ordinal = super::super::quests::ordinal("The Dig Site").map_err(fail)?;
        self.live
            .inner
            .quest_call(&self.p, |h, me| {
                crate::world::quests::api::get_quest_stage(h, me, ordinal)
            })
            .map_err(fail)
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn pickpocket_duration(&mut self) -> Result<i32> {
        Ok(Animation::new(pick::PICKPOCKET_ANIM).duration(&mut self.live.walk.animations))
    }
    fn queue_script(&mut self, delay: i32, loot: Vec<(i32, i32)>) -> Result<()> {
        let function = Function::new(
            FunctionKind::Void,
            SCRIPT_LAMBDA,
            Queued::DigsiteSteal(loot),
        );
        let call = ScriptCall::Queue(function, delay, Strength::Normal, false);
        self.live
            .script_call(&self.p, call)
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_animator(&mut self, id: i32) -> Result<()> {
        pick::Host::npc_animate(self, id)
    }
    fn send_chat(&mut self, npc: bool, message: &str) -> Result<()> {
        // sendChat(entity, message): `entity.sendChat(message)`, the
        // ForceChat mask of the workman or of the player.
        if npc {
            return self
                .live
                .npc_chat(self.npc.node(), message.into())
                .map(|_| ())
                .map_err(fail);
        }
        self.live
            .inner
            .canonical(&self.p)
            .player
            .masks()
            .force_chat(message)
            .map(|_| ())
            .map_err(fail)
    }
}

/// The queued script's host.
struct Script<'a> {
    live: &'a mut Live,
    p: P,
}
impl ScriptHost for Script<'_> {
    fn add_item_or_drop(&mut self, id: i32) -> Result<()> {
        let node = Node::Player(self.p.0.clone());
        let added = gi::Host::add_item_or_drop(
            &mut super::everyday::Everyday(super::Ctx(self.live)),
            &node,
            id,
            1,
        );
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()> {
        let item = crate::world::dialogue::Host::new_item(self.live, id).map_err(fail)?;
        self.live
            .content_send_item_dialogue(&self.p, &item, message)
            .map_err(fail)
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.live
            .script_call(&self.p, ScriptCall::Stop)
            .map_err(fail)
    }
}

impl Live {
    /// TheDigSiteListeners.defineListeners: the "steal-from" registration
    /// only.
    pub fn define_digsite_steal_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::super::global::RootCasing;
        let option: Vec<u16> = digsite::OPTION.encode_utf16().collect();
        self.item_actions
            .listeners
            .clone()
            .add_ids(
                &casing,
                &digsite::WORKMEN,
                listeners::Kind::Npc.ordinal(),
                &[option],
                Function::new(FunctionKind::On, digsite::LAMBDA, StealFrom),
            )
            .map_err(|e| format!("{}: {e:?}", digsite::CLASS))
    }

    /// The lambda, for the workman whose option was clicked.
    pub fn digsite_steal_option(&mut self, player: &Node, npc: &Node) -> Bound<bool> {
        let (Node::Player(player), Node::Npc(npc)) = (player, npc) else {
            return Err(bind("a steal-from of a node that is not an NPC"));
        };
        let (p, npc) = (P(player.clone()), P(npc.clone()));
        let mut thief = Thief {
            live: self,
            p: p.clone(),
            npc,
        };
        let result = digsite::steal_from(&mut thief);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// The queued script at `stage`.
    pub fn digsite_steal_queued(
        &mut self,
        p: &P,
        loot: &[(i32, i32)],
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut host = Script {
            live: self,
            p: p.clone(),
        };
        let result = digsite::script(&mut host, loot, stage);
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("{}: {e:?}", digsite::CLASS)))
    }
}
