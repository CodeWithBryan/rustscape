//! EctophialListener in the live world: the empty ectophial 4252 used on
//! the Ectofuntus 5282 (`refillEctophial`) and the full ectophial 4251's
//! "empty" with its three-stage queued script, the library's
//! `world::global_items::items::{ectophial_refill, ectophial_empty,
//! ectophial_script}` over super::house_tablet's `global_items::Host`.
use super::{
    P,
    host::Live,
    house_tablet::{TabNode, Tablet},
    items::Node,
};
use crate::world::{
    global_items::items,
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

/// EctophialListener's class.
pub const CLASS: &str = "content.global.handlers.item.EctophialListener";
/// Its `onUseWith(SCENERY, ...)` and `on(..., "empty")` lambdas.
const REFILL_LAMBDA: &str = "content.global.handlers.item.EctophialListener$defineListeners$1";
const EMPTY_LAMBDA: &str = "content.global.handlers.item.EctophialListener$defineListeners$2";
/// The "empty" lambda's queued script.
pub const SCRIPT_LAMBDA: &str =
    "content.global.handlers.item.EctophialListener$defineListeners$2$1";

/// The refill lambda's object.
pub struct Refill;
impl crate::world::component_objects::NativeObject for Refill {}
/// The "empty" lambda's object.
pub struct Empty;
impl crate::world::component_objects::NativeObject for Empty {}

impl Live {
    /// `EctophialListener.defineListeners`.
    pub fn define_ectophial_listener(&mut self) -> std::result::Result<(), String> {
        let registry = self.item_actions.listeners.clone();
        let fail = |e: listeners::Error| format!("{CLASS}: {e:?}");
        registry
            .add_use_ids(
                listeners::Kind::Scenery.ordinal(),
                items::ECTOPHIAL_EMPTY,
                &[items::ECTOFUNTUS],
                Function::new(FunctionKind::UseWith, REFILL_LAMBDA, Refill),
            )
            .map_err(fail)?;
        let casing = super::global::RootCasing;
        registry
            .add(
                &casing,
                items::ECTOPHIAL,
                listeners::Kind::Item.ordinal(),
                &["empty".encode_utf16().collect()],
                Function::new(FunctionKind::On, EMPTY_LAMBDA, Empty),
            )
            .map_err(fail)
    }

    fn ectophial_player(player: &Node) -> std::result::Result<P, String> {
        match player {
            Node::Player(handle) => Ok(P(handle.clone())),
            _ => Err("ClassCastException: the ectophial's player".into()),
        }
    }

    /// The Ectofuntus lambda `(player, _, _)`: `refillEctophial(player)`.
    pub fn ectophial_refill(&mut self, player: &Node) -> std::result::Result<bool, String> {
        let p = Self::ectophial_player(player)?;
        let mut host = Tablet {
            live: self,
            p: p.clone(),
        };
        let out = items::ectophial_refill(&mut host, &TabNode(player.clone()));
        self.inner.drain(&p);
        out.map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// The "empty" lambda `(player, node)`.
    pub fn ectophial_empty(
        &mut self,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let p = Self::ectophial_player(player)?;
        let mut host = Tablet {
            live: self,
            p: p.clone(),
        };
        let out =
            items::ectophial_empty(&mut host, &TabNode(player.clone()), &TabNode(node.clone()));
        self.inner.drain(&p);
        out.map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// The queued script at `stage`, the node the "empty" lambda captured.
    pub fn ectophial_queued(
        &mut self,
        p: &P,
        item: &crate::inventory::item::Handle,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let me = TabNode(Node::Player(p.0.clone()));
        let node = TabNode(Node::Item(item.clone()));
        let mut host = Tablet {
            live: self,
            p: p.clone(),
        };
        let out = items::ectophial_script(&mut host, &me, &node, stage);
        self.inner.drain(p);
        out.map_err(|e| crate::scripts::Error::Binding(format!("{CLASS}: {e:?}")))
    }
}
