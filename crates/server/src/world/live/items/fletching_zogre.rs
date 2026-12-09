//! ZogreFletchingListeners in the live world (`world::fletching_zogre`,
//! whose library has the JVM corpus `fixtures/fletching`; this binding has
//! none): the comp ogre bow's `onEquip` gate and the nails on flighted ogre
//! arrows, with the ONE_OPTION skill dialogue (`dialogue_dsl::skill`) and
//! `runTask`'s pulse on the player's pulse manager.
//!
//! Joined: the quest stage through the quest framework
//! (`quests::api::get_quest_stage` over the live repository: the stage the
//! save holds), the static Fletching level, messages, the canonical
//! inventory and the experience.
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    fletching::{Fletch, dialogue_error, fail},
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        combat_swing,
        dialogue::{self as d, NodeHandle},
        dialogue_dsl::skill::{Handler, HandlerBody, SkillDialogue},
        fletching_logs::{Host as _, Quest, Result},
        fletching_zogre::{self as zogre, BrutalArrow, Host, Task},
        interaction_listeners::{self as listeners, Function, FunctionKind},
    },
};

/// The onEquip lambda's marker.
pub struct ZogreEquip;
impl crate::world::component_objects::NativeObject for ZogreEquip {}
/// The onUseWith lambda's marker.
pub struct ZogreUse;
impl crate::world::component_objects::NativeObject for ZogreUse {}

/// The running `runTask` pulses with their player.
#[derive(Default)]
pub struct ZogreWorld {
    pulses: Vec<(pulses::Handle, usize, Task)>,
}

/// `fletching_zogre::Host` over the live world, for one player.
struct Zogre<'a>(Fletch<'a>);
impl Host for Zogre<'_> {
    fn quest_stage(&mut self, quest: Quest) -> Result<i32> {
        // ContentAPI getQuestStage (world::quests::api over the live
        // repository: the saved stage, registered or not).
        let ordinal = super::super::quests::ordinal(quest.name()).map_err(fail)?;
        self.0
            .live
            .inner
            .quest_call(&self.0.p, |h, me| {
                crate::world::quests::api::get_quest_stage(h, me, ordinal)
            })
            .map_err(fail)
    }
    fn static_level(&mut self) -> Result<i32> {
        combat_swing::Host::static_level(self.0.live, &self.0.p, zogre::FLETCHING).map_err(fail)
    }
    fn message(&mut self, message: &str) -> Result<()> {
        self.0.message(message)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.0.amount_in_inventory(id)
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.0.node();
        let mut everyday = Everyday(Ctx(self.0.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.0.live.inner.drain(&self.0.p);
        removed.map_err(fail)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.0.add_item(id, amount)
    }
    fn reward_xp(&mut self, experience: f64) -> Result<()> {
        self.0.reward_xp(experience)
    }
    fn open_dialogue(&mut self, arrow: &'static BrutalArrow, used: i32, with: i32) -> Result<()> {
        // sendSkillDialogue with one item, Item(product, 5): ONE_OPTION.
        let items = vec![Everyday(Ctx(self.0.live)).native(arrow.product, zogre::DIALOGUE_AMOUNT)];
        let handler = Handler::new(
            self.0.p.0.clone(),
            Some(SkillDialogue::OneOption),
            items,
            ZogreHandler { used, with },
        );
        let opened = handler.open(self.0.live);
        self.0.live.inner.drain(&self.0.p);
        opened.map_err(fail)
    }
    fn run_task(&mut self, task: Task) -> Result<()> {
        let p = self.0.p.clone();
        self.0.live.run_zogre_task(&p, task).map_err(fail)
    }
}

fn zogre<'a>(live: &'a mut Live, p: &P) -> Zogre<'a> {
    Zogre(Fletch { live, p: p.clone() })
}

/// sendSkillDialogue's anonymous SkillDialogueHandler: the two ids the
/// lambda was given.
struct ZogreHandler {
    used: i32,
    with: i32,
}
impl ZogreHandler {
    fn host<'a>(live: &'a mut Live, player: &NodeHandle) -> d::Result<Zogre<'a>> {
        if !live.inner.players.contains_key(&player.node) {
            return Err(d::Error::Cast);
        }
        Ok(zogre(live, &P(player.clone())))
    }
}
impl HandlerBody<Live> for ZogreHandler {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        index: i32,
    ) -> d::Result<()> {
        let mut z = Self::host(host, handler.player())?;
        zogre::create(&mut z, self.used, self.with, amount, index).map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, index: i32) -> d::Result<i32> {
        let mut z = Self::host(host, handler.player())?;
        zogre::get_all(&mut z, self.used, self.with, index).map_err(dialogue_error)
    }
}

impl Live {
    /// ZogreFletchingListeners.defineListeners: onEquip, then onUseWith.
    pub fn define_zogre_fletching_listeners(&mut self) -> std::result::Result<(), String> {
        let registry = self.item_actions.listeners.clone();
        registry
            .add_equip(
                zogre::COMP_OGRE_BOW,
                Function::new(FunctionKind::On, zogre::EQUIP_LAMBDA, ZogreEquip),
                true,
            )
            .map_err(|e| format!("{}: {e:?}", zogre::CLASS))?;
        registry
            .add_use_arrays(
                listeners::Kind::Item.ordinal(),
                &zogre::nail_ids(),
                &[zogre::FLIGHTED_OGRE_ARROW],
                Function::new(FunctionKind::UseWith, zogre::USE_LAMBDA, ZogreUse),
            )
            .map_err(|e| format!("{}: {e:?}", zogre::CLASS))
    }

    /// The onEquip lambda.
    pub fn zogre_equip(&mut self, player: &Node) -> Bound<bool> {
        let Node::Player(player) = player else {
            return Err(bind(
                "the comp ogre bow equipped by a node that is not a player",
            ));
        };
        let p = P(player.clone());
        let result = zogre::equip(&mut zogre(self, &p));
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// The onUseWith lambda.
    pub fn zogre_use(&mut self, player: &Node, used: &Node, with: &Node) -> Bound<bool> {
        let (Node::Player(player), Node::Item(used), Node::Item(with)) = (player, used, with)
        else {
            return Err(bind("nails used with a node that is not an item"));
        };
        let p = P(player.clone());
        let (used, with) = (used.read().id(), with.read().id());
        let result = zogre::use_with(&mut zogre(self, &p), used, with);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// `runTask`: `entity.pulseManager.run(object : Pulse(delay) {...})`.
    fn run_zogre_task(&mut self, p: &P, task: Task) -> Bound<()> {
        self.round
            .zogre
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        let handle = Shared::new(pulses::Pulse::new(
            zogre::TASK_DELAY,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            zogre::TASK_CLASS.into(),
        ));
        let submitted = self
            .run_content_pulse(p, handle.clone(), |_| true)
            .map_err(bind)?;
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round.zogre.pulses.push((handle, p.node(), task));
        }
        Ok(())
    }

    /// The task's pulse by identity: `Some` with whether the runner drops
    /// it.
    pub fn zogre_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.zogre.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let result = task.pulse(&mut zogre(self, &p));
        self.inner.drain(&p);
        match result {
            Ok(false) => {
                self.round.zogre.pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            finished => {
                pulses::stop_base(&handle);
                Some(finished.map(|_| true).map_err(bind))
            }
        }
    }

    /// The task's pulse stopped by its pulse manager: no `stop()` override.
    pub fn zogre_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.zogre.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        pulses.remove(at);
        Some(Ok(()))
    }
}
