//! Tanning in the live world (`world::crafting_tanning`, whose library has
//! the JVM corpus `fixtures/crafting-armour`; this binding has none):
//! TanningInterface's `on(324)` listener (its buttons through
//! super::super::buttons) and its "Enter the amount:" prompt (a
//! `talk::Script::Tan`). `TanningProduct.open` from the tanners' "trade" is
//! the Shops listener's (super::super::shopping).
//!
//! Joined: the canonical inventory, the item definitions' names, messages,
//! the interface manager and the achievement diaries' `finishTask`.
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::world::{
    crafting_tanning::{self as tanning, Error, Host, Product, Result},
    interface_listeners::{Button, Callback},
    player_walk::NodeHandle,
};

/// TanningInterface's class (`scan.contentInterfaces`).
pub const CLASS: &str = "content.global.handlers.iface.TanningInterface";

/// TanningInterface's `on(324)` handler object.
pub struct TanButtons;
impl crate::world::component_objects::NativeObject for TanButtons {}

/// The amount prompt's script: the player and the product (`None` for a
/// button with no product).
#[derive(Clone)]
pub struct TanScript(pub P, pub Option<&'static Product>);

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `crafting_tanning::Host` over the live world, for one player.
struct Tanner<'a> {
    live: &'a mut Live,
    p: P,
}
impl Tanner<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
}
impl Host for Tanner<'_> {
    fn open_interface(&mut self, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_interface(self.live, &self.p.0, id).map_err(fail)
    }
    fn close_interface(&mut self) -> Result<()> {
        crate::world::player_death::Host::close_interface(self.live, &self.p.0).map_err(fail)
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<()> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&self.p);
        added.map(|_| ()).map_err(fail)
    }
    fn definition_name(&mut self, id: i32) -> Result<Option<String>> {
        Ok(self.live.inner.items.for_id(id).read().name.clone())
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()> {
        let p = self.p.clone();
        self.live
            .diary_finish_task(&p, diary, level, task)
            .map_err(fail)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.amount(id)
    }
    fn send_input_dialogue(
        &mut self,
        prompt: &str,
        product: Option<&'static Product>,
    ) -> Result<()> {
        let p = self.p.clone();
        self.live
            .tan_prompt(&p, prompt, TanScript(p.clone(), product))
            .map_err(fail)
    }
}

impl Live {
    /// `TanningInterface.defineInterfaceListeners` if the class scan names
    /// it.
    pub fn install_tanning(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.contentInterfaces").contains(&CLASS) {
            return Ok(());
        }
        self.listeners
            .add(tanning::INTERFACE, None, Callback::button(TanButtons))
            .map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// TanningInterface's `on(324)`, if the callback is it.
    pub fn tanning_button(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: Button,
    ) -> Option<Bound<bool>> {
        callback.value::<TanButtons>()?;
        let p = P(owner.clone());
        let mut host = Tanner {
            live: self,
            p: p.clone(),
        };
        let result = tanning::interface(&mut host, button.opcode, button.button);
        self.inner.drain(&p);
        Some(result.map_err(bind))
    }

    /// The amount prompt answered: `value as Int` (`None` is a value that
    /// is not an Int).
    pub fn tan_amount(&mut self, script: &TanScript, value: Option<i32>) -> Bound<()> {
        let p = script.0.clone();
        let mut host = Tanner {
            live: self,
            p: p.clone(),
        };
        let result = tanning::input(&mut host, value, script.1);
        self.inner.drain(&p);
        result.map_err(bind)
    }
}
