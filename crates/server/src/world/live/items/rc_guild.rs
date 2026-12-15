//! The Runecrafting Guild in the live world (`world::rc_guild`, corpus
//! `fixtures/rc-guild`; docs/rc-guild.md).
//!
//! Installed when the class scan names the classes:
//! `RunecraftingGuildListeners` (the portal, the machines, the map table's
//! study and use-with, the bookcases, the hats' goggles and operate),
//! `TokenExchangeInterface` (onOpen and on of 779) and `MapTableInterface`
//! (onOpen and onClose of 780, onOpen and on of 778).
//!
//! [`Guild`] is the library's `Host` over the live world. An onOpen of 779,
//! 780 or 778 is recorded by the interface context while this binding's own
//! `openInterface`/`openSingleTab` runs and is run right after it returns
//! (so 778's, opened by 780's onOpen, runs inside 780's onOpen as in the
//! original); an open of those interfaces from anywhere else is refused by
//! name. onClose(780)'s `closeSingleTab` runs in the interface context.
use super::super::{P, host::Live};
use super::Node;
use crate::world::{
    content_api as api,
    doors::Location,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    interface_listeners::Callback,
    rc_guild::{self as rc, Attr, Container, Error, Handler, Loc, Registration, Result, ShopItem},
};

/// The classes this binding installs.
pub const LISTENERS_CLASS: &str =
    "content.region.misthalin.wiztower.handlers.rcguild.RunecraftingGuildListeners";
pub const EXCHANGE_CLASS: &str =
    "content.region.misthalin.wiztower.handlers.rcguild.TokenExchangeInterface";
pub const MAP_CLASS: &str = "content.region.misthalin.wiztower.handlers.rcguild.MapTableInterface";

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A RunecraftingGuildListeners `on` lambda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RcOn(pub Handler);
impl crate::world::component_objects::NativeObject for RcOn {}

/// The map table's `onUseWith` lambda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RcUse;
impl crate::world::component_objects::NativeObject for RcUse {}

/// The interface listeners of TokenExchangeInterface and MapTableInterface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RcIface {
    OpenExchange,
    ExchangeButton,
    OpenMap,
    CloseMap,
    OpenSide,
    SideButton,
}
impl crate::world::component_objects::NativeObject for RcIface {}

/// The exchange's X prompt: the player and the item it was asked for.
#[derive(Clone)]
pub struct RcScript(pub P, pub ShopItem);

/// This binding's state.
#[derive(Default)]
pub struct RcWorld {
    /// An open of this binding is running: its onOpen listeners are
    /// recorded (player node, interface) and run right after.
    pub opening: bool,
    pub opened: Vec<(usize, i32)>,
}

pub struct Guild<'a> {
    pub live: &'a mut Live,
}

impl Guild<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn api<T>(
        &mut self,
        node: usize,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> crate::world::content_api::Result<T>,
    ) -> Result<T> {
        let p = self.p(node)?;
        let api_node = self.live.content_api_player(&p.0).map_err(fail)?;
        let result = self
            .live
            .with_content_api(|h| f(h, &api_node))
            .map_err(fail);
        self.live.inner.drain(&p);
        result
    }
    /// Runs `open` with the onOpen listeners recorded, then runs them.
    fn opening(&mut self, open: impl FnOnce(&mut Self) -> Result<()>) -> Result<()> {
        let outer = self.live.inner.rc_guild.opening;
        self.live.inner.rc_guild.opening = true;
        let opened = open(self);
        self.live.inner.rc_guild.opening = outer;
        opened?;
        let pending = std::mem::take(&mut self.live.inner.rc_guild.opened);
        for (p, id) in pending {
            match id {
                rc::MAP => rc::open_map(self, &p)?,
                rc::MAP_SIDE => rc::open_side(self, &p)?,
                _ => rc::open_exchange(self, &p)?,
            };
        }
        Ok(())
    }
}

impl rc::Host for Guild<'_> {
    type P = usize;
    fn location(&mut self, p: &usize) -> Result<Loc> {
        let at = self.live.inner.state.node_location(*p).map_err(fail)?;
        at.map(|l| l.coordinates()).ok_or(Error::Null)
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        crate::world::combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.content_send_dialogue(&p, text).map_err(fail)
    }
    fn face_scenery(&mut self, _: &usize, _: i32) -> Result<()> {
        // ContentAPI face(entity, scenery): `when (toFace)` takes a
        // Location or an Entity only, so a scenery faces nothing.
        Ok(())
    }
    fn teleport_rc_guild(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        // teleport(player, loc, RC_GUILD): `teleporter.send(loc, type)`.
        let p = self.p(*p)?;
        let at = Location::new(x, y, z);
        let sent = self.live.with_teleports(|t| {
            let manager = crate::world::teleport::Host::teleporter(t, &p)?;
            manager.send_type(
                t,
                Some(&at),
                Some(crate::world::teleport::TeleportType::RcGuild),
            )
        });
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn animate_scenery(&mut self, _: i32, at: Option<Loc>, anim: i32) -> Result<()> {
        // animateScenery(node, anim): an AnimateObjectUpdateFlag on the
        // object's chunk (the clicked object, found at its tile).
        let [x, y, z] = at.ok_or(Error::Null)?;
        let object = {
            let walk = &mut self.live.walk;
            walk.scene
                .context(&mut walk.maps)
                .object(Location::new(x, y, z), -1, -1)
                .map_err(fail)?
                .ok_or(Error::Null)?
        };
        let animated = {
            let o = object.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.live
            .flag_scenery_animation(animated, anim)
            .map_err(Error::Binding)
    }
    fn open_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        let node = *p;
        self.opening(|g| {
            let player = g.p(node)?;
            let opened = crate::world::player_death::Host::open_component(g.live, &player.0, id)
                .map_err(fail);
            g.live.inner.drain(&player);
            opened
        })
    }
    fn open_single_tab(&mut self, p: &usize, id: i32) -> Result<()> {
        let node = *p;
        // InterfaceManager.openSingleTab(Component(id)).
        self.opening(|g| {
            let p = g.p(node)?;
            let manager = g.live.inner.canonical(&p).player.manager();
            let c = g.live.inner.registry.component(id);
            let opened = crate::world::interfaces::open_single_tab(&mut g.live.inner, &manager, &c)
                .map(|_| ())
                .map_err(fail);
            g.live.inner.drain(&p);
            opened
        })
    }
    fn close_single_tab(&mut self, p: &usize) -> Result<()> {
        let p = self.p(*p)?;
        let manager = self.live.inner.canonical(&p).player.manager();
        let closed = crate::world::interfaces::close_single_tab(&mut self.live.inner, &manager)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(&p);
        closed
    }
    fn interface_text(&mut self, p: &usize, iface: i32, child: i32, text: &str) -> Result<()> {
        self.api(*p, |h, n| {
            api::ui::set_interface_text(h, n, text, iface, child)
        })
    }
    fn set_component_hidden(
        &mut self,
        p: &usize,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()> {
        // setComponentVisibility: `packetDispatch.sendInterfaceConfig`.
        let p = self.p(*p)?;
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hide,
            counter,
            iface.wrapping_shl(16) | child,
        );
        self.live.inner.queue_native(&p, frame);
        self.live.inner.drain(&p);
        Ok(())
    }
    fn attribute(&mut self, p: &usize, key: &str, default: Attr) -> Result<Attr> {
        let default = match default {
            Attr::Bool(b) => api::Value::Bool(b),
            Attr::Int(n) => api::Value::Int(n),
        };
        match self.api(*p, |h, n| api::state::get_attribute(h, n, key, default))? {
            api::Value::Bool(b) => Ok(Attr::Bool(b)),
            api::Value::Int(n) => Ok(Attr::Int(n)),
            _ => Err(Error::Cast),
        }
    }
    fn set_attribute(&mut self, p: &usize, key: &str, value: Attr) -> Result<()> {
        let value = match value {
            Attr::Bool(b) => api::Value::Bool(b),
            Attr::Int(n) => api::Value::Int(n),
        };
        self.api(*p, |h, n| api::state::set_attribute(h, n, key, &value))
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        self.api(*p, |h, n| api::state::remove_attribute(h, n, key))
    }
    fn amount_in_inventory(&mut self, p: &usize, id: i32) -> Result<i32> {
        self.api(*p, |h, n| api::items::amount_in_inventory(h, n, id))
    }
    fn inventory_add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        // `player.inventory.add(Item(id, amount))`: ContentAPI addItem is
        // that call on the inventory.
        self.api(*p, |h, n| {
            api::items::add_item(h, n, id, amount, api::Container::Inventory)
        })
    }
    fn remove_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.api(*p, |h, n| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, n, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn replace_slot(&mut self, p: &usize, container: Container, slot: i32, id: i32) -> Result<()> {
        // replaceSlot(player, slot, Item(id)) with no current item:
        // `container.replace(item, slot)`.
        let p = self.p(*p)?;
        let item = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            id,
            1,
            1000,
            &self.live.inner.items,
        ));
        let replaced = match container {
            Container::Inventory => {
                let node = Node::Player(p.0.clone());
                super::Ctx(self.live)
                    .with_container(
                        &node,
                        crate::world::packet_handlers::Container::Inventory,
                        |c, defs, ctx| c.replace(Some(&item), slot, true, defs, ctx),
                    )
                    .map(|_| ())
                    .map_err(fail)
            }
            Container::Equipment => super::super::equipment::with(self.live, &p, |c, defs, ctx| {
                c.replace(Some(&item), slot, true, defs, ctx)
            })
            .map(|_| ())
            .map_err(fail),
        };
        self.live.inner.drain(&p);
        replaced
    }
    fn amount_prompt(&mut self, p: &usize, prompt: &str, item: ShopItem) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .rc_guild_prompt(&p, prompt, RcScript(p.clone(), item))
            .map_err(fail)
    }
    fn inventory(&mut self, p: &usize) -> Result<Vec<Option<(i32, i32)>>> {
        let p = self.p(*p)?;
        let node = Node::Player(p.0.clone());
        let container = super::Ctx(self.live)
            .container(&node, crate::world::packet_handlers::Container::Inventory)
            .map_err(fail)?;
        let items = container.items();
        let items = items.read();
        Ok(items
            .iter()
            .map(|slot| {
                slot.as_ref().map(|item| {
                    let item = item.read();
                    (item.id(), item.amount())
                })
            })
            .collect())
    }
    #[allow(clippy::too_many_arguments)]
    fn generate_items(
        &mut self,
        p: &usize,
        items: &[Option<(i32, i32)>],
        options: &[&str],
        iface: i32,
        child: i32,
        x: i32,
        y: i32,
    ) -> Result<()> {
        use rs09_protocol::game::updates::WireItem;
        let p = self.p(*p)?;
        let wire: Vec<Option<WireItem>> = items
            .iter()
            .map(|i| i.map(|(id, amount)| WireItem { id, amount }))
            .collect();
        let inner = &mut self.live.inner;
        let exchange = inner.interface_container.exchange.clone();
        let result = crate::world::grand_exchange::sets_interface::generate_items(
            &mut super::super::interface_container::Frames { inner, exchange },
            &p.0,
            &wire,
            options,
            iface,
            child,
            x,
            y,
        );
        self.live.inner.drain(&p);
        result.map(|_| ()).map_err(fail)
    }
    fn examine(&mut self, id: i32) -> Result<String> {
        let definition = self.live.inner.items.for_id(id);
        crate::world::packet_handlers::examine::item_examine_text(&definition, |s| {
            rs09_game_core::java_lower::lowercase_root(s)
        })
        .map_err(fail)
    }
}

/// The lambda names of `defineListeners`, in registration order.
fn lambda(n: usize) -> String {
    format!("{LISTENERS_CLASS}$defineListeners${n}")
}

impl Live {
    fn with_guild<T>(&mut self, f: impl FnOnce(&mut Guild<'_>) -> Result<T>) -> Result<T> {
        f(&mut Guild { live: self })
    }

    /// RunecraftingGuildListeners, TokenExchangeInterface and
    /// MapTableInterface: each if the class scan names it.
    pub fn install_rc_guild(&mut self) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        let registry = self.item_actions.listeners.clone();
        let casing = super::super::global::RootCasing;
        let scenery = listeners::Kind::Scenery.ordinal();
        let item = listeners::Kind::Item.ordinal();
        let mut n = 0;
        for r in rc::registrations() {
            match r {
                Registration::On(id, is_scenery, option, handler) => {
                    if !content.contains(&LISTENERS_CLASS) {
                        continue;
                    }
                    n += 1;
                    let f = Function::new(FunctionKind::On, lambda(n), RcOn(handler));
                    let kind = if is_scenery { scenery } else { item };
                    registry
                        .add_ids(&casing, &[id], kind, &[option.encode_utf16().collect()], f)
                        .map_err(|e| format!("{LISTENERS_CLASS}: {e:?}"))?;
                }
                Registration::UseWith(used, with) => {
                    if !content.contains(&LISTENERS_CLASS) {
                        continue;
                    }
                    let f = Function::new(FunctionKind::UseWith, lambda(0), RcUse);
                    registry
                        .add_use(used, with, scenery, f)
                        .map_err(|e| format!("{LISTENERS_CLASS}: {e:?}"))?;
                }
                Registration::Open(id) | Registration::Close(id) | Registration::Button(id) => {
                    let class = if id == rc::EXCHANGE {
                        EXCHANGE_CLASS
                    } else {
                        MAP_CLASS
                    };
                    if !content.contains(&class) {
                        continue;
                    }
                    let err = |e| format!("{class}: {e:?}");
                    match (r, id) {
                        (Registration::Open(_), rc::EXCHANGE) => self
                            .listeners
                            .add_open(id, Callback::open(RcIface::OpenExchange))
                            .map_err(err)?,
                        (Registration::Open(_), rc::MAP) => self
                            .listeners
                            .add_open(id, Callback::open(RcIface::OpenMap))
                            .map_err(err)?,
                        (Registration::Open(_), _) => self
                            .listeners
                            .add_open(id, Callback::open(RcIface::OpenSide))
                            .map_err(err)?,
                        (Registration::Close(_), _) => self
                            .listeners
                            .add_close(id, Callback::open(RcIface::CloseMap))
                            .map_err(err)?,
                        (_, rc::EXCHANGE) => self
                            .listeners
                            .add(id, None, Callback::button(RcIface::ExchangeButton))
                            .map_err(err)?,
                        _ => self
                            .listeners
                            .add(id, None, Callback::button(RcIface::SideButton))
                            .map_err(err)?,
                    }
                }
            }
        }
        Ok(())
    }

    /// A RunecraftingGuildListeners `on` lambda at its arrival.
    pub fn rc_guild_on(&mut self, on: RcOn, p: &Node, n: &Node) -> Result<bool> {
        let Node::Player(player) = p else {
            return Err(Error::Cast);
        };
        let (id, at, slot) = match n {
            Node::Scenery(s) => {
                let s = s.read();
                (s.id, Some(s.location.coordinates()), 0)
            }
            Node::Item(i) => {
                let i = i.read();
                (i.id(), None, i.index)
            }
            _ => return Err(Error::Cast),
        };
        let node = player.node;
        let out = self.with_guild(|g| rc::handle(g, &node, on.0, id, at, slot));
        self.inner.drain(&P(player.clone()));
        out
    }

    /// The map table's `onUseWith` at its arrival.
    pub fn rc_guild_use(&mut self, p: &Node, used: &Node) -> Result<bool> {
        let (Node::Player(player), Node::Item(item)) = (p, used) else {
            return Err(Error::Cast);
        };
        let node = player.node;
        let id = item.read().id();
        let out = self.with_guild(|g| rc::use_on_map(g, &node, id));
        self.inner.drain(&P(player.clone()));
        out
    }

    /// The exchange's and the side tab's buttons, if the callback is this
    /// binding's.
    pub fn rc_guild_button(
        &mut self,
        callback: &Callback,
        owner: &crate::world::player_walk::NodeHandle,
        button: crate::world::interface_listeners::Button,
    ) -> Option<Result<bool>> {
        let listener = *callback.value::<RcIface>()?;
        let node = owner.node;
        Some(match listener {
            RcIface::ExchangeButton => {
                self.with_guild(|g| rc::exchange_button(g, &node, button.opcode, button.button))
            }
            RcIface::SideButton => {
                self.with_guild(|g| rc::side_button(g, &node, button.opcode, button.slot))
            }
            _ => Err(Error::Binding(
                "a Runecrafting Guild open listener as a button".into(),
            )),
        })
    }

    /// The exchange's X prompt answered.
    pub fn rc_guild_amount(&mut self, script: &RcScript, value: Option<i32>) -> Result<()> {
        let amount = value.ok_or(Error::Cast)?;
        let node = script.0.0.node;
        self.with_guild(|g| rc::exchange_input(g, &node, script.1, amount))
    }
}
