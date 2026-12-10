//! HouseTeleTabOptionListener (the house teleport tablet 8013's "break") in
//! the live world: `world::global_items::tablets::house_tablet` over
//! [`Tablet`], a `global_items::Host` that answers the calls the tablet
//! makes and refuses every other by name. The same host answers the calls of
//! EctophialListener (super::ectophial). The rest of the global-items
//! library is not installed in `--world` (docs/global-items.md).
use super::{
    P,
    host::Live,
    house::Visitor,
    items::{Ctx, Node},
};
use crate::{
    inventory::item::Handle as ItemHandle,
    world::{
        action_locks,
        animation::{Animation as AnimNative, Graphics as AnimGraphics, Priority as AnimPriority},
        construction::visit,
        doors::Location,
        global_items::{
            Altar, Anim, Arg, Dialogue, Diary, Error, Expression, Gfx, ItemArg, Kind, LogLevel,
            MonitorLog, PulseType, Quest, QueueStrength, Result, Store, StoreValue, Task,
            TeleportMethod, TeleportType, Value, tablets,
        },
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container,
        teleport as tp,
    },
};

/// HouseTeleTabOptionListener's class and its `on(8013, ITEM, "break")`
/// lambda.
pub const CLASS: &str = "content.global.handlers.item.HouseTeleTabOptionListener";
const LAMBDA: &str = "content.global.handlers.item.HouseTeleTabOptionListener$defineListeners$1";

/// The "break" lambda's object.
pub struct Break;
impl crate::world::component_objects::NativeObject for Break {}

/// A node of the tablet's calls (`==` is identity).
#[derive(Clone, PartialEq)]
pub struct TabNode(pub(super) Node);
impl std::fmt::Debug for TabNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.0 {
            Node::Player(n) => write!(f, "Player({})", n.node),
            Node::Npc(n) => write!(f, "Npc({})", n.node),
            Node::Item(_) => write!(f, "Item"),
            Node::Ground(_) => write!(f, "Ground"),
            Node::Scenery(_) => write!(f, "Scenery"),
        }
    }
}

/// A global-items animation as the animator's.
fn native_anim(a: Anim) -> AnimNative {
    let priority = match a.priority {
        crate::world::global_items::Priority::Low => AnimPriority::Low,
        crate::world::global_items::Priority::Mid => AnimPriority::Mid,
        crate::world::global_items::Priority::High => AnimPriority::High,
        crate::world::global_items::Priority::VeryHigh => AnimPriority::VeryHigh,
    };
    AnimNative::with(a.id, a.delay, Some(priority))
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(Some(format!("{e:?}")))
}
fn refused<T>(what: &str) -> Result<T> {
    Err(Error::Binding(Some(format!(
        "not ported in the live world: global_items::Host::{what} outside HouseTeleTabOptionListener and EctophialListener"
    ))))
}
fn house_error(e: crate::world::construction::Error) -> Error {
    use crate::world::construction::Error as C;
    match e {
        C::Null => Error::Null,
        C::Index => Error::Index,
        C::Cast => Error::Cast,
        other => fail(other),
    }
}

/// The tablet's host: the player breaking it (or using the ectophial).
pub(super) struct Tablet<'a> {
    pub(super) live: &'a mut Live,
    pub(super) p: P,
}
impl Tablet<'_> {
    pub(super) fn player(&self, node: &TabNode) -> Result<P> {
        match &node.0 {
            Node::Player(p) if p.node == self.p.node() => Ok(self.p.clone()),
            Node::Player(_) => refused("a player other than the tablet's"),
            _ => Err(Error::Cast),
        }
    }
    fn item(node: &TabNode) -> Result<&ItemHandle> {
        match &node.0 {
            Node::Item(item) => Ok(item),
            _ => Err(Error::Cast),
        }
    }
}

impl crate::world::global_items::Host for Tablet<'_> {
    type Node = TabNode;
    fn kind(&self, node: &TabNode) -> Kind {
        match &node.0 {
            Node::Player(_) => Kind::Player,
            Node::Npc(_) => Kind::Npc,
            Node::Item(_) | Node::Ground(_) => Kind::Item,
            Node::Scenery(_) => Kind::Scenery,
        }
    }
    fn id(&mut self, node: &TabNode) -> Result<i32> {
        Ok(Self::item(node)?.read().id())
    }
    fn lowercase_default(&self, text: &str) -> String {
        text.to_lowercase()
    }
    fn lowercase_root(&self, text: &str) -> String {
        text.to_lowercase()
    }
    fn ticks(&mut self) -> i32 {
        self.live.inner.ticks
    }
    fn current_time_millis(&mut self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as i64)
    }
    fn home_location(&mut self) -> Option<[i32; 3]> {
        self.live
            .inner
            .constants
            .home_location
            .as_ref()
            .map(Location::coordinates)
    }
    fn new_item(&mut self, id: i32, amount: i32) -> Result<TabNode> {
        let item = Visitor { live: self.live }.native(id, amount);
        Ok(TabNode(Node::Item(item)))
    }
    fn send_message(&mut self, player: &TabNode, text: &str) -> Result<()> {
        let p = self.player(player)?;
        self.live.inner.message(&p, text).map_err(fail)
    }
    fn lock(&mut self, entity: &TabNode, ticks: i32) -> Result<()> {
        let p = self.player(entity)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn close_interface(&mut self, player: &TabNode) -> Result<()> {
        let p = self.player(player)?;
        let closed = self.live.content_close_interface(&p.0);
        self.live.inner.drain(&p);
        closed.map(|_| ()).map_err(fail)
    }
    fn in_inventory(&mut self, player: &TabNode, id: i32, amount: i32) -> Result<bool> {
        let p = self.player(player)?;
        let player = &self.live.inner.canonical(&p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn remove_item(
        &mut self,
        player: &TabNode,
        item: ItemArg<TabNode>,
        store: Store,
    ) -> Result<bool> {
        let p = self.player(player)?;
        let item = match item {
            ItemArg::Item(node) => Self::item(&node)?.clone(),
            ItemArg::Id(id) => Visitor { live: self.live }.native(id, 1),
        };
        let which = match store {
            Store::Inventory => Container::Inventory,
            _ => return refused("removeItem from a container other than the inventory"),
        };
        let removed =
            Ctx(self.live).with_container(&Node::Player(p.0.clone()), which, |c, defs, ctx| {
                c.remove(Some(&item), None, true, defs, ctx)
            });
        self.live.inner.drain(&p);
        removed.map_err(fail)
    }
    fn teleport_send(
        &mut self,
        entity: &TabNode,
        location: [i32; 3],
        kind: TeleportType,
    ) -> Result<bool> {
        let p = self.player(entity)?;
        let [x, y, z] = location;
        let location = Location::new(x, y, z);
        let sent = self.live.with_teleports(|h| {
            let manager = tp::Host::teleporter(h, &p)?;
            manager.send_type(h, Some(&location), Some(kind))
        });
        self.live.inner.drain(&p);
        sent.map_err(fail)
    }
    fn house_exit_location(&mut self, player: &TabNode) -> Result<Option<[i32; 3]>> {
        // `houseManager.location.exitLocation`.
        let p = self.player(player)?;
        let location = self.live.house_of(&p).manager.read().location;
        Ok(visit::exit_location(location).map(|l| l.coordinates()))
    }
    fn house_pre_enter(&mut self, player: &TabNode, building: bool) -> Result<()> {
        let p = self.player(player)?;
        let house = self.live.house_of(&p);
        let entered = visit::pre_enter(&mut Visitor { live: self.live }, &house, &p, building);
        self.live.inner.drain(&p);
        entered.map_err(house_error)
    }
    fn house_enter_location(&mut self, player: &TabNode) -> Result<Option<[i32; 3]>> {
        let p = self.player(player)?;
        let house = self.live.house_of(&p);
        let at = visit::enter_location(&mut Visitor { live: self.live }, &house);
        Ok(at.map_err(house_error)?.map(|l| l.coordinates()))
    }
    fn house_post_enter(&mut self, player: &TabNode, building: bool) -> Result<()> {
        let p = self.player(player)?;
        let house = self.live.house_of(&p);
        let entered = visit::post_enter(&mut Visitor { live: self.live }, &house, &p, building);
        self.live.inner.drain(&p);
        entered.map_err(house_error)?;
        self.live.house_saved(&p).map_err(house_error)
    }
    fn name(&mut self, _: &TabNode) -> Result<Option<String>> {
        refused("name")
    }
    fn amount(&mut self, _: &TabNode) -> Result<i32> {
        refused("amount")
    }
    fn slot(&mut self, node: &TabNode) -> Result<i32> {
        // `Item.slot`: the node's index.
        Ok(Self::item(node)?.read().index)
    }
    fn location(&mut self, _: &TabNode) -> Result<Option<[i32; 3]>> {
        refused("location")
    }
    fn username(&mut self, _: &TabNode) -> Result<String> {
        refused("username")
    }
    fn new_npc(&mut self, _: i32) -> Result<()> {
        refused("new_npc")
    }
    fn get_attribute(&mut self, _: &TabNode, _: &str) -> Result<Option<Value>> {
        refused("get_attribute")
    }
    fn set_attribute(&mut self, _: &TabNode, _: &str, _: Value) -> Result<()> {
        refused("set_attribute")
    }
    fn send_messages(&mut self, _: &TabNode, _: &[&str]) -> Result<()> {
        refused("send_messages")
    }
    fn send_dialogue(&mut self, _: &TabNode, _: &str) -> Result<()> {
        refused("send_dialogue")
    }
    fn npc_dialogue(&mut self, _: &TabNode, _: i32, _: &str, _: Expression, _: bool) -> Result<()> {
        refused("npc_dialogue")
    }
    fn open_dialogue(&mut self, _: &TabNode, _: Dialogue<TabNode>) -> Result<()> {
        refused("open_dialogue")
    }
    fn open_dialogue_plugin(&mut self, _: &TabNode, _: i32, _: &[Arg]) -> Result<bool> {
        refused("open_dialogue_plugin")
    }
    fn send_options(&mut self, _: &TabNode, _: &str, _: &[&str]) -> Result<()> {
        refused("send_options")
    }
    fn interpreter_close(&mut self, _: &TabNode) -> Result<bool> {
        refused("interpreter_close")
    }
    fn add_dialogue_action(&mut self, _: &TabNode, _: Task<TabNode>) -> Result<()> {
        refused("add_dialogue_action")
    }
    fn send_item_select(
        &mut self,
        _: &TabNode,
        _: &[&str],
        _: bool,
        _: Task<TabNode>,
    ) -> Result<()> {
        refused("send_item_select")
    }
    fn set_varp(&mut self, _: &TabNode, _: i32, _: i32, _: bool) -> Result<()> {
        refused("set_varp")
    }
    fn has_requirement(&mut self, player: &TabNode, quest: Quest, message: bool) -> Result<bool> {
        // ContentAPI hasRequirement over the world's quest registry
        // (super::quests).
        let p = self.player(player)?;
        let out = self.live.inner.quest_call(&p, |h, me| {
            crate::world::quests::api::has_requirement(
                h,
                me,
                super::quests::ordinal(quest.name())?,
                message,
            )
        });
        self.live.inner.drain(&p);
        out.map_err(fail)
    }
    fn is_quest_complete(&mut self, _: &TabNode, _: Quest) -> Result<bool> {
        refused("is_quest_complete")
    }
    fn has_level_stat(&mut self, _: &TabNode, _: i32, _: i32) -> Result<bool> {
        refused("has_level_stat")
    }
    fn altar_requirement(&mut self, _: &TabNode, _: Altar) -> Result<bool> {
        refused("altar_requirement")
    }
    fn wilderness_check_teleport(&mut self, _: &TabNode, _: i32) -> Result<bool> {
        refused("wilderness_check_teleport")
    }
    fn zone_teleport(&mut self, _: &TabNode, _: i32, _: &TabNode) -> Result<bool> {
        refused("zone_teleport")
    }
    fn is_tele_blocked(&mut self, entity: &TabNode) -> Result<bool> {
        let p = self.player(entity)?;
        crate::world::zones::is_tele_blocked(self.live, &p.0).map_err(fail)
    }
    fn queue_script(
        &mut self,
        player: &TabNode,
        delay: i32,
        strength: QueueStrength,
        persist: bool,
        task: Task<TabNode>,
    ) -> Result<()> {
        let p = self.player(player)?;
        let Task::Ectophial { node, .. } = task else {
            return refused("queue_script of a task other than the ectophial's");
        };
        let item = Self::item(&node)?.clone();
        let strength = match strength {
            QueueStrength::Weak => crate::scripts::Strength::Weak,
            QueueStrength::Normal => crate::scripts::Strength::Normal,
            QueueStrength::Strong => crate::scripts::Strength::Strong,
            QueueStrength::Soft => crate::scripts::Strength::Soft,
        };
        let function = Function::new(
            FunctionKind::Void,
            super::ectophial::SCRIPT_LAMBDA,
            super::scripts::Queued::Ectophial(item),
        );
        let call = super::scripts::ScriptCall::Queue(function, delay, strength, persist);
        self.live.script_call(&p, call).map(|_| ()).map_err(fail)
    }
    fn delay_script(&mut self, player: &TabNode, ticks: i32) -> Result<bool> {
        let p = self.player(player)?;
        self.live
            .script_call(&p, super::scripts::ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn stop_executing(&mut self, player: &TabNode) -> Result<bool> {
        let p = self.player(player)?;
        self.live
            .script_call(&p, super::scripts::ScriptCall::Stop)
            .map_err(fail)
    }
    fn set_script_delay(&mut self, player: &TabNode, value: i32) -> Result<()> {
        // `player.scripts.delay = value`.
        let p = self.player(player)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .scripts()
            .set_delay(value);
        Ok(())
    }
    fn lock_all(&mut self, _: &TabNode) -> Result<()> {
        refused("lock_all")
    }
    fn unlock(&mut self, _: &TabNode) -> Result<()> {
        refused("unlock")
    }
    fn pulse_clear(&mut self, _: &TabNode, _: PulseType) -> Result<()> {
        refused("pulse_clear")
    }
    fn submit_world(&mut self, _: Task<TabNode>) -> Result<()> {
        refused("submit_world")
    }
    fn animate(&mut self, entity: &TabNode, animation: Anim) -> Result<bool> {
        let p = self.player(entity)?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .animate(
                &mut self.live.walk.animations,
                Some(native_anim(animation)),
                None,
            )
            .map_err(fail)
    }
    fn force_animation(&mut self, _: &TabNode, _: Anim) -> Result<bool> {
        refused("force_animation")
    }
    fn visualize(&mut self, entity: &TabNode, animation: Anim, graphics: Gfx) -> Result<bool> {
        // `Entity.visualize(anim, gfx)`: `animator.animate(anim, gfx)`.
        let p = self.player(entity)?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        let graphics = AnimGraphics::new(graphics.id, graphics.height, graphics.delay);
        animator
            .animate(
                &mut self.live.walk.animations,
                Some(native_anim(animation)),
                Some(graphics),
            )
            .map_err(fail)
    }
    fn graphics(&mut self, _: &TabNode, _: Gfx) -> Result<bool> {
        refused("graphics")
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(AnimNative::new(id).duration(&mut self.live.walk.animations))
    }
    fn play_audio(
        &mut self,
        player: &TabNode,
        id: i32,
        delay: i32,
        loops: i32,
        location: Option<[i32; 3]>,
        _: i32,
    ) -> Result<()> {
        // ContentAPI playAudio without a location: the synth sound.
        if location.is_some() {
            return refused("play_audio with a location");
        }
        let p = self.player(player)?;
        self.live.inner.queue_native(
            &p,
            rs09_protocol::game::updates::synth_sound(id, loops, delay),
        );
        Ok(())
    }
    fn play_global_audio(&mut self, _: [i32; 3], _: i32, _: i32, _: i32, _: i32) -> Result<()> {
        refused("play_global_audio")
    }
    fn face_location(&mut self, entity: &TabNode, at: [i32; 3]) -> Result<()> {
        let p = self.player(entity)?;
        self.live.content_face_location(&p, at).map_err(fail)
    }
    fn set_teleport_location(&mut self, _: &TabNode, _: [i32; 3]) -> Result<()> {
        refused("set_teleport_location")
    }
    fn set_disabled_ticks(&mut self, _: &TabNode, _: i32) -> Result<()> {
        refused("set_disabled_ticks")
    }
    fn teleport_event(
        &mut self,
        _: &TabNode,
        _: TeleportType,
        _: TeleportMethod,
        _: &TabNode,
        _: [i32; 3],
    ) -> Result<()> {
        refused("teleport_event")
    }
    fn close_all_interfaces(&mut self, player: &TabNode) -> Result<()> {
        // ContentAPI closeAllInterfaces: interfaceManager.close() with the
        // world's interface context, closeChatbox(), then the dialogue
        // interpreter's close().
        let p = self.player(player)?;
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(fail)?;
        self.live.inner.current = Some(p.clone());
        let manager = self.live.inner.canonical(&p).player.manager();
        crate::world::interfaces::close_chatbox(&mut self.live.inner, &manager).map_err(fail)?;
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(&p);
        closed.map(|_| ()).map_err(fail)
    }
    fn finish_diary_task(&mut self, _: &TabNode, _: Diary, _: i32, _: i32) -> Result<()> {
        refused("finish_diary_task")
    }
    fn replace_slot(
        &mut self,
        player: &TabNode,
        slot: i32,
        item: &TabNode,
        current: Option<&TabNode>,
        store: Store,
    ) -> Result<Option<TabNode>> {
        // ContentAPI replaceSlot on the inventory; the dupe-alert branch (the
        // current item not at the slot) is refused by name.
        let p = self.player(player)?;
        if store != Store::Inventory {
            return refused("replaceSlot on a container other than the inventory");
        }
        let item = Self::item(item)?.clone();
        let current = current.map(Self::item).transpose()?.cloned();
        let (id, amount) = {
            let i = item.read();
            (i.id(), i.amount())
        };
        let node = Node::Player(p.0.clone());
        let out = Ctx(self.live).with_container(&node, Container::Inventory, |c, defs, ctx| {
            if id == 65535 || amount <= 0 {
                return c.replace(None, slot, true, defs, ctx).map(|o| Ok(o));
            }
            let Some(current) = current else {
                return c.replace(Some(&item), slot, true, defs, ctx).map(|o| Ok(o));
            };
            if c.remove(Some(&current), Some(slot), true, defs, ctx)? {
                let old = c.replace(Some(&item), slot, true, defs, ctx)?;
                return Ok(Ok(old.or(Some(current))));
            }
            Ok(Err(()))
        });
        self.live.inner.drain(&p);
        match out.map_err(fail)? {
            Ok(old) => Ok(old.map(|i| TabNode(Node::Item(i)))),
            Err(()) => refused("replaceSlot's dupe-alert branch"),
        }
    }
    fn add_item(&mut self, player: &TabNode, id: i32, amount: i32, store: Store) -> Result<bool> {
        // ContentAPI addItem: `container.add(Item(id, amount))`.
        let p = self.player(player)?;
        if store != Store::Inventory {
            return refused("addItem to a container other than the inventory");
        }
        let item = Visitor { live: self.live }.native(id, amount);
        let node = Node::Player(p.0.clone());
        let added = Ctx(self.live).with_container(&node, Container::Inventory, |c, defs, ctx| {
            c.add(Some(&item), true, -1, defs, ctx)
        });
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn add_item_or_drop(&mut self, _: &TabNode, _: i32, _: i32) -> Result<()> {
        refused("add_item_or_drop")
    }
    fn inventory_remove(&mut self, _: &TabNode, _: &TabNode) -> Result<bool> {
        refused("inventory_remove")
    }
    fn inventory_add(&mut self, _: &TabNode, _: &TabNode) -> Result<bool> {
        refused("inventory_add")
    }
    fn inventory_get(&mut self, _: &TabNode, _: i32) -> Result<Option<TabNode>> {
        refused("inventory_get")
    }
    fn log(&mut self, _: &str, _: LogLevel, _: &str) -> Result<()> {
        refused("log")
    }
    fn monitor_log(&mut self, _: &TabNode, _: MonitorLog, _: &str) -> Result<()> {
        refused("monitor_log")
    }
    fn slayer_has_task(&mut self, _: &TabNode) -> Result<bool> {
        refused("slayer_has_task")
    }
    fn slayer_master_npc(&mut self, _: &TabNode) -> Result<Option<i32>> {
        refused("slayer_master_npc")
    }
    fn slayer_task_name(&mut self, _: &TabNode) -> Result<String> {
        refused("slayer_task_name")
    }
    fn slayer_kills_remaining(&mut self, _: &TabNode) -> Result<i32> {
        refused("slayer_kills_remaining")
    }
    fn slayer_task_flags(&mut self, _: &TabNode) -> Result<i32> {
        refused("slayer_task_flags")
    }
    fn store_archive(&mut self, _: &str) -> Result<()> {
        refused("store_archive")
    }
    fn store_get(&mut self, _: &str, _: &str) -> Result<Option<StoreValue>> {
        refused("store_get")
    }
    fn store_put(&mut self, _: &str, _: &str, _: StoreValue) -> Result<()> {
        refused("store_put")
    }
    fn run_energy(&mut self, _: &TabNode) -> Result<f64> {
        refused("run_energy")
    }
    fn update_run_energy(&mut self, _: &TabNode, _: f64) -> Result<()> {
        refused("update_run_energy")
    }
    fn alchemize(&mut self, _: &TabNode, _: &TabNode, _: bool, _: bool) -> Result<bool> {
        refused("alchemize")
    }
    fn prayer_effect(&mut self, _: &TabNode, _: f64, _: f64, _: bool) -> Result<()> {
        refused("prayer_effect")
    }
}

impl Live {
    /// `HouseTeleTabOptionListener.defineListeners`.
    pub fn define_house_tablet_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::global::RootCasing;
        self.item_actions
            .listeners
            .clone()
            .add(
                &casing,
                tablets::HOUSE_TABLET,
                listeners::Kind::Item.ordinal(),
                &["break".encode_utf16().collect()],
                Function::new(FunctionKind::On, LAMBDA, Break),
            )
            .map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// The "break" lambda.
    pub fn house_tablet_break(
        &mut self,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let Node::Player(handle) = player else {
            return Err("ClassCastException: the tablet's player".into());
        };
        let p = P(handle.clone());
        let mut host = Tablet {
            live: self,
            p: p.clone(),
        };
        let out =
            tablets::house_tablet(&mut host, &TabNode(player.clone()), &TabNode(node.clone()));
        self.inner.drain(&p);
        out.map_err(|e| format!("HouseTeleTabOptionListener: {e:?}"))
    }
}
