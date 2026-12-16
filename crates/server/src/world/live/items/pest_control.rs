//! Pest Control's rewards in the live world (`world::pest_control::reward`,
//! docs/pest-control.md): PCIslandOptionPlugin's "exchange" on the four
//! Void Knights (3786, 3788, 3789, 5956) and PCRewardInterface on
//! component 267, installed when the class scan names PCIslandOptionPlugin
//! (its newInstance defines the interface's plugin).
use super::super::{P, combat::Attr, host::Live};
use crate::{
    definitions::item::Shared,
    inventory::item::Item as NativeItem,
    world::pest_control::reward::{self as rw, Error, Host, Result, Reward},
};

/// The scanned class.
pub const ISLAND_CLASS: &str = "content.minigame.pestcontrol.reward.PCIslandOptionPlugin";

/// PCRewardInterface on component 267.
pub struct RewardPlugin;
impl crate::world::component_objects::NativeObject for RewardPlugin {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

struct Pc<'a> {
    live: &'a mut Live,
}

impl Pc<'_> {
    fn native_item(&self, id: i32, amount: i32) -> Shared<NativeItem> {
        Shared::new(NativeItem::new(id, amount, 1000, &self.live.inner.items))
    }
    fn ui(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let manager = self.live.inner.canonical(p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn activity<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut crate::player::saved_data::ActivityData) -> T,
    ) -> Result<T> {
        self.live
            .inner
            .with_profile(p, |profile| f(&mut profile.saved.activity))
            .map_err(fail)
    }
    fn inventory<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let done = self
            .live
            .content_container(&p.0, crate::world::content::Container::Inventory, f)
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
}

impl Host for Pc<'_> {
    type P = P;
    fn string(&mut self, p: &P, text: &str, iface: i32, child: i32) -> Result<()> {
        self.live.inner.text(p, text, iface, child).map_err(fail)?;
        self.live.inner.drain(p);
        Ok(())
    }
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.live.inner.message(p, text).map_err(fail)?;
        self.live.inner.drain(p);
        Ok(())
    }
    fn pest_points(&mut self, p: &P) -> Result<i32> {
        self.activity(p, |a| a.pest_points)
    }
    fn decrease_pest_points(&mut self, p: &P, amount: i32) -> Result<()> {
        self.activity(p, |a| a.decrease_pest_points(amount))
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        if key == "pc-reward" {
            self.live.content.pc_rewards.remove(&p.node());
        }
        self.live.inner.remove_attribute(p.node(), key);
        Ok(())
    }
    fn reward_attribute(&mut self, p: &P) -> Result<Option<Reward>> {
        Ok(self.live.content.pc_rewards.get(&p.node()).copied())
    }
    fn set_reward_attribute(&mut self, p: &P, reward: Reward) -> Result<()> {
        self.live.content.pc_rewards.insert(p.node(), reward);
        Ok(())
    }
    fn int_attribute(&mut self, p: &P, key: &str, default: i32) -> Result<i32> {
        match self.live.inner.attribute(p.node(), key) {
            None => Ok(default),
            Some(Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Binding(format!("{key} is not an int"))),
        }
    }
    fn set_int_attribute(&mut self, p: &P, key: &str, value: i32) -> Result<()> {
        self.live
            .inner
            .set_attribute(p.node(), key, Attr::Int(value));
        Ok(())
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        self.ui(p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open(inner, m, Some(c)).map(|_| ())
        })
    }
    fn close_interface(&mut self, p: &P) -> Result<()> {
        self.ui(p, |inner, m| {
            crate::world::interfaces::close(inner, m).map(|_| ())
        })
    }
    fn stat_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::static_level(self.live, p, skill).map_err(fail)
    }
    fn static_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::static_level(self.live, p, skill).map_err(fail)
    }
    fn level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self.live, p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &P, skill: i32, xp: f64) -> Result<()> {
        // Skills.addExperience(slot, experience): (slot, experience, false).
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, p, skill, xp, false)
                .map_err(fail);
        self.live.inner.drain(p);
        added
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        self.inventory(p, |c, _, _| Ok(c.free_slots()))
    }
    fn inventory_add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.native_item(id, amount);
        self.inventory(p, |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn drop_item(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        // GroundItemManager.create(item, player): at the player, theirs.
        let at = self
            .live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?;
        let item = self.native_item(id, amount);
        self.live
            .ground_create(item, at, Some(p.0.clone()))
            .map_err(fail)?;
        self.live.inner.drain(p);
        Ok(())
    }
    fn note_id(&mut self, id: i32) -> Result<i32> {
        Ok(self.live.inner.items.for_id(id).read().note_id)
    }
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32> {
        // RandomFunction.random(a, b): a + nextInt(b - a + 1) (a when the
        // bound is not positive, as RandomFunction.random(int) answers 0).
        let bound = b.wrapping_sub(a).wrapping_add(1);
        if bound <= 0 {
            return Ok(a);
        }
        let n = self
            .live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Binding("RandomFunction.random bound".into()))?;
        Ok(a.wrapping_add(n))
    }
    fn plain_dialogue(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        let lines = super::super::talk::lines(lines);
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.live.drain_all();
        sent.map_err(fail)
    }
}

impl Live {
    /// PCIslandOptionPlugin.newInstance when the class scan names it: the
    /// "option:exchange" handler of the four NPCs, then
    /// ClassScanner.definePlugin(new PCRewardInterface()): component 267's
    /// plugin.
    pub fn install_pest_control_rewards(&mut self) {
        if !crate::startup::scan::section("scan.initializable").contains(&ISLAND_CLASS) {
            return;
        }
        for id in rw::EXCHANGE_NPCS {
            self.put_content_npc_handler(id, "option:exchange", ISLAND_CLASS);
        }
        self.inner.registry.for_id(rw::INTERFACE).write().plugin =
            Some(crate::world::component_objects::Plugin::new(RewardPlugin));
    }

    /// PCIslandOptionPlugin.handle(player, node, option).
    pub fn pest_control_exchange(&mut self, p: &P, option: &str) -> Result<bool> {
        let done = rw::island_option(&mut Pc { live: self }, p, option);
        self.inner.drain(p);
        done
    }

    /// PCRewardInterface.handle(player, component, opcode, button, slot,
    /// itemId).
    pub fn pest_control_reward_button(&mut self, p: &P, button: i32) -> Result<bool> {
        let done = rw::handle(&mut Pc { live: self }, p, button);
        self.inner.drain(p);
        done
    }
}
