//! ImpBoxListener in the live world (`world::hunter::imp_box`, corpus
//! `fixtures/hunter` group 11): installed when the class scan names it
//! (`scan.contentInterfaces`). Its InteractionListener registrations go
//! into the world's InteractionListeners registry (an item used on either
//! box through `onUseAnyWith`, the boxes' "bank" and "talk-to"), its
//! InterfaceListener's `onOpen(478)` and `on(478)` into the
//! InterfaceListeners registry; ImpBoxDialogueFile is
//! [`ImpConversation`] over the dialogue_dsl labeller
//! (`world::dialogue_dsl::labeller`), opened by ContentAPI `openDialogue`
//! with a new NPC 1531.
//!
//! The ContentAPI calls (messages, interfaces, the inventory and the bank,
//! `unnote`, `amountInInventory`, `sendNPCDialogue`) go through the
//! ContentAPI port's live host (`live/ported/content_api.rs`) or the same
//! live services it uses; `PlayerMonitor.log` is a line of the world's log.
use super::super::{P, host::Live, ported::content_api::Node as ApiNode};
use crate::world::{
    content_api::{self as api, Arg, Container, Host as _, Member as M},
    dialogue::{Arg as DArg, FacialExpression},
    dialogue_dsl::{
        self as dsl, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
    hunter::{
        Error, Result,
        imp_box::{self, Exec, IronmanMode, Item, Step},
    },
    interface_listeners::{Button, Callback},
    player_walk::NodeHandle,
};
use std::sync::Arc;

/// ImpBoxListener's InteractionListener lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpBoxListener {
    /// `onUseAnyWith(ITEM, *BOXES)`.
    Use,
    /// `on(BOXES, ITEM, "bank")`.
    Bank,
    /// `on(BOXES, ITEM, "talk-to")`.
    TalkTo,
}
impl crate::world::component_objects::NativeObject for ImpBoxListener {}

/// ImpBoxListener's InterfaceListener lambdas on 478.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImpBoxInterface {
    Open,
    Button,
}
impl crate::world::component_objects::NativeObject for ImpBoxInterface {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// ImpBoxListener's host over the live world.
pub struct Imp<'a> {
    pub live: &'a mut Live,
}
impl Imp<'_> {
    fn api_node(&self, p: &P) -> Result<ApiNode> {
        self.live.content_api_player(&p.0).map_err(fail)
    }
    fn new_item(&self, item: Item) -> crate::inventory::item::Handle {
        crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            item.id,
            item.amount,
            1000,
            &self.live.inner.items,
        ))
    }
}

impl imp_box::Host for Imp<'_> {
    type Player = P;
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.live.inner.message(p, text).map_err(fail)
    }
    fn interface_text(&mut self, p: &P, text: &str, iface: i32, child: i32) -> Result<()> {
        self.live.inner.text(p, text, iface, child).map_err(fail)
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        let opened = self.live.content_open_interface(&p.0, id);
        self.live.inner.drain(p);
        opened.map_err(fail)
    }
    fn close_interface(&mut self, p: &P) -> Result<()> {
        let closed = self.live.content_close_interface(&p.0);
        self.live.inner.drain(p);
        closed.map(|_| ()).map_err(fail)
    }
    fn open_box_dialogue(&mut self, p: &P, box_id: i32) -> Result<()> {
        // openDialogue(player, ImpBoxDialogueFile(box), NPC(NPCs.IMP_1531)).
        let npc = dsl::Host::new_npc(self.live, imp_box::IMP).map_err(fail)?;
        let file = labeller::file(ImpConversation(box_id));
        let opened =
            dsl::api::open_dialogue(self.live, &p.0, &Dialogue::File(file), &[DArg::Npc(npc)]);
        self.live.inner.drain(p);
        opened.map_err(fail)
    }
    fn iface_settings(
        &mut self,
        p: &P,
        settings: i32,
        child: i32,
        iface: i32,
        from: i32,
        to: i32,
    ) -> Result<()> {
        // packetDispatch.sendIfaceSettings(settings, child, iface, from, to).
        let counter = self
            .live
            .inner
            .canonical(p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_events(
            iface.wrapping_shl(16) | child,
            from,
            to,
            settings,
            counter,
        );
        self.live.inner.queue_native(p, frame);
        Ok(())
    }
    fn inventory_slot(&mut self, p: &P, slot: i32) -> Result<Option<Item>> {
        let node = self.api_node(p)?;
        let live = &mut *self.live;
        let got = live.with_content_api(|h| {
            let container = h.container(&node, api::Holder::Inventory);
            h.call(M::ContainerGet, vec![Arg::Node(container), Arg::Int(slot)])?
                .node()
        });
        let got = got.map_err(fail)?;
        Ok(got.map(|n| {
            let live = &mut *self.live;
            let id = live.with_content_api(|h| Ok(h.id(&n))).unwrap_or(-1);
            let amount = live
                .with_content_api(|h| Ok(h.item_amount(&n)))
                .unwrap_or(0);
            Item { id, amount }
        }))
    }
    fn examine(&mut self, id: i32) -> Result<String> {
        let definition = self.live.inner.items.for_id(id);
        crate::world::packet_handlers::examine::item_examine_text(&definition, |s| {
            rs09_game_core::java_lower::lowercase_root(s)
        })
        .map_err(fail)
    }
    fn teleblocked(&mut self, p: &P) -> Result<bool> {
        crate::world::zones::is_tele_blocked(self.live, &p.0).map_err(fail)
    }
    fn bankable(&mut self, id: i32) -> Result<bool> {
        use crate::definitions::property::Property;
        let definition = self.live.inner.items.for_id(id);
        let definition = definition.read();
        match definition
            .handlers
            .get(crate::definitions::item_config::constants::BANKABLE)
        {
            None | Some(Property::Null) => Ok(true),
            Some(Property::Bool(value)) => Ok(*value),
            Some(_) => Err(Error::Cast),
        }
    }
    fn ironman_mode(&mut self, p: &P) -> Result<IronmanMode> {
        use crate::player::ironman::Mode;
        let mode = self.live.inner.canonical(p).player.ironman().mode();
        Ok(match mode {
            None | Some(Mode::None) => IronmanMode::None,
            Some(Mode::Standard) => IronmanMode::Standard,
            Some(Mode::Hardcore) => IronmanMode::Hardcore,
            Some(Mode::Ultimate) => IronmanMode::Ultimate,
        })
    }
    fn in_combat(&mut self, p: &P) -> Result<bool> {
        crate::world::npc_behaviour::combat::in_combat(self.live, p).map_err(fail)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        crate::world::hunter::Host::random(&mut super::hunter::Hunt { live: self.live }, bound)
    }
    fn skull_level(&mut self, p: &P) -> Result<i32> {
        crate::world::player_managers::skull::answers::level(self.live, &p.0).map_err(fail)
    }
    fn npc_dialogue(&mut self, p: &P, npc: i32, message: &str) -> Result<()> {
        self.live
            .content_send_npc_dialogue(p, npc, FacialExpression::OldDefault, false, message)
            .map_err(fail)
    }
    fn unnote(&mut self, id: i32) -> Result<i32> {
        let definition = self.live.inner.items.for_id(id);
        let definition = definition.read();
        if definition.unnoted {
            return Ok(id);
        }
        Ok(if definition.note_id > -1 {
            definition.note_id
        } else {
            id
        })
    }
    fn bank_add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = self.api_node(p)?;
        let added = self
            .live
            .with_content_api(|h| api::items::add_item(h, &node, id, amount, Container::Bank));
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn remove_item(&mut self, p: &P, item: Item) -> Result<bool> {
        let node = self.api_node(p)?;
        let it = ApiNode::Item(self.new_item(item));
        let removed = self.live.with_content_api(|h| {
            api::items::remove_item(h, &node, &api::Value::Node(it), Container::Inventory)
        });
        self.live.inner.drain(p);
        removed.map_err(fail)
    }
    fn bank_remove(&mut self, p: &P, item: Item) -> Result<bool> {
        let node = self.api_node(p)?;
        let it = ApiNode::Item(self.new_item(item));
        let removed = self.live.with_content_api(|h| {
            api::items::remove_item(h, &node, &api::Value::Node(it), Container::Bank)
        });
        self.live.inner.drain(p);
        removed.map_err(fail)
    }
    fn dupe_alert(&mut self, p: &P, details: &str) -> Result<()> {
        // PlayerMonitor.log(player, DUPE_ALERT, details): the world's log.
        self.live.inner.log_line(format!(
            "PlayerMonitor DUPE_ALERT (node {}): {details}",
            p.node()
        ));
        Ok(())
    }
    fn amount_in_inventory(&mut self, p: &P, id: i32) -> Result<i32> {
        let node = self.api_node(p)?;
        self.live
            .with_content_api(|h| api::items::amount_in_inventory(h, &node, id))
            .map_err(fail)
    }
    fn add_item(&mut self, p: &P, id: i32) -> Result<()> {
        let node = self.api_node(p)?;
        let added = self
            .live
            .with_content_api(|h| api::items::add_item(h, &node, id, 1, Container::Inventory));
        self.live.inner.drain(p);
        added.map(|_| ()).map_err(fail)
    }
}

/// ImpBoxDialogueFile(box) over the dialogue_dsl labeller: the steps of
/// [`imp_box::CONVERSATION`] in order.
pub struct ImpConversation(pub i32);

impl Conversation<Live> for ImpConversation {
    fn class_name(&self) -> &str {
        "ImpBoxDialogueFile"
    }
    fn add_conversation(&self, host: &mut Live, c: &Dsl<'_, Live>) -> dsl::Result<()> {
        let box_id = self.0;
        for step in imp_box::CONVERSATION {
            match *step {
                Step::Exec(Exec::Start) => c.exec(host, |_, p, _| {
                    c.load_label(p, imp_box::start_label(box_id));
                    Ok(())
                })?,
                Step::Exec(Exec::Open(b)) => c.exec(host, |host, p, _| {
                    let player = P(p.clone());
                    imp_box::exec_open(&mut Imp { live: host }, &player, b)
                        .map_err(|e| crate::world::dialogue::Error::Binding(format!("{e:?}")))?;
                    c.file().end(host)
                })?,
                Step::Label(l) => c.label(&[l]),
                Step::Goto(l) => c.goto(l),
                Step::Player(m) => c.player(host, &texts(m))?,
                Step::Npc(m) => c.npc_lines(host, ChatAnim::OldDefault, &texts(m), false)?,
                Step::Options(options) => {
                    let options: Vec<Arc<DialogueOption<Live>>> = options
                        .iter()
                        .map(|(goto, option, spoken)| {
                            Arc::new(DialogueOption::new(goto, option).spoken(spoken))
                        })
                        .collect();
                    c.options(host, &options, "Select an Option", false)?
                }
            }
        }
        Ok(())
    }
}

impl Live {
    /// ImpBoxListener's defineListeners and defineInterfaceListeners, if
    /// the class scan names it.
    pub fn install_imp_box(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{Function, FunctionKind, Kind};
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&imp_box::CLASS) {
            return Ok(());
        }
        let class = imp_box::CLASS;
        let err = |e| format!("{class}: {e:?}");
        let registry = self.item_actions.listeners.clone();
        let item = Kind::Item.ordinal();
        registry
            .add_any(
                item,
                &imp_box::BOXES,
                Function::new(
                    FunctionKind::UseWith,
                    format!("{class}$defineListeners$1"),
                    ImpBoxListener::Use,
                ),
            )
            .map_err(err)?;
        for (n, option, listener) in [
            (2, "bank", ImpBoxListener::Bank),
            (3, "talk-to", ImpBoxListener::TalkTo),
        ] {
            let function = Function::new(
                FunctionKind::On,
                format!("{class}$defineListeners${n}"),
                listener,
            );
            let texts = vec![option.encode_utf16().collect::<Vec<u16>>()];
            registry
                .add_ids(&super::Ctx(self), &imp_box::BOXES, item, &texts, function)
                .map_err(err)?;
        }
        self.listeners
            .add_open(
                imp_box::RELEASE_IFACE,
                Callback::open(ImpBoxInterface::Open),
            )
            .map_err(|e| format!("{class}: {e:?}"))?;
        self.listeners
            .add(
                imp_box::RELEASE_IFACE,
                None,
                Callback::button(ImpBoxInterface::Button),
            )
            .map_err(|e| format!("{class}: {e:?}"))
    }

    /// An ImpBoxListener `on` lambda at its arrival, with the box's id.
    pub fn imp_box_on(&mut self, listener: ImpBoxListener, p: &P, box_id: i32) -> Result<bool> {
        let mut host = Imp { live: self };
        let result = match listener {
            ImpBoxListener::Bank => imp_box::bank(&mut host, p, box_id),
            ImpBoxListener::TalkTo => imp_box::talk_to(&mut host, p, box_id),
            ImpBoxListener::Use => Err(Error::Binding("onUseAnyWith as an `on`".into())),
        };
        self.inner.drain(p);
        result
    }

    /// The `onUseAnyWith` lambda: the used item (the node the registry
    /// hands as `used`).
    pub fn imp_box_use(&mut self, p: &P, used: Item) -> Result<bool> {
        let result = imp_box::use_with(&mut Imp { live: self }, p, used);
        self.inner.drain(p);
        result
    }

    /// ImpBoxListener's interface lambdas, if the callback is one.
    pub fn imp_box_interface(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: Option<Button>,
    ) -> Option<Result<bool>> {
        let listener = *callback.value::<ImpBoxInterface>()?;
        let p = P(owner.clone());
        let mut host = Imp { live: self };
        let result = match (listener, button) {
            (ImpBoxInterface::Open, _) => imp_box::on_open(&mut host, &p),
            (ImpBoxInterface::Button, Some(b)) => {
                imp_box::on_button(&mut host, &p, b.opcode, b.button, b.slot)
            }
            (ImpBoxInterface::Button, None) => Err(Error::Binding(
                "an imp box button without its button".into(),
            )),
        };
        self.inner.drain(&p);
        Some(result)
    }
}

impl super::super::inner::Inner {
    /// ImpBoxListener's `onOpen(478)` (`imp_box::on_open`): its one call,
    /// `sendIfaceSettings(IfaceSettingsBuilder().enableOptions(0, 1).build(),
    /// 14, 478, 0, 28)`, with the interface manager's state (it runs inside
    /// `InterfaceManager.open`).
    pub fn imp_box_open(&mut self, p: &P) {
        let counter = self.canonical(p).player.manager().packet_count(1);
        let frame = rs09_protocol::game::updates::interface_events(
            imp_box::RELEASE_IFACE.wrapping_shl(16) | 14,
            0,
            28,
            imp_box::SETTINGS,
            counter,
        );
        self.queue_native(p, frame);
    }
}
