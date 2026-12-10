//! HouseTeleTabOptionListener (the house teleport tablet 8013's "break"),
//! TeleTabsListener (the twenty teleport tablets' "break") and
//! EnchantedJewelleryListener (operate/rub, its dialogue file and the queued
//! teleport script) in the live world: `world::global_items` over
//! [`Tablet`], a `global_items::Host` that answers the calls they make and
//! refuses every other by name. The same host answers the calls of
//! EctophialListener (super::ectophial). The rest of the global-items
//! library is not installed in `--world` (docs/global-items.md).
use super::scripts::ScriptCall;
use super::{
    P,
    host::Live,
    house::Visitor,
    items::{Ctx, Node},
};
use crate::world::dialogue::{self as d, File as DFile, FileBody};
use crate::{
    inventory::item::Handle as ItemHandle,
    world::{
        action_locks,
        animation::Animation as AnimNative,
        construction::visit,
        doors::Location,
        global_items::{
            Altar, Anim, Arg, Dialogue, Diary, Error, Expression, Gfx, ItemArg, Kind, LogLevel,
            MonitorLog, Outcome, PulseType, Quest, QueueStrength, Result, Store, StoreValue, Task,
            TaskInput, TeleportMethod, TeleportType, Value, registry, tablets,
        },
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container,
        teleport as tp,
    },
};
use std::sync::Mutex;

/// HouseTeleTabOptionListener's class and its `on(8013, ITEM, "break")`
/// lambda.
pub const CLASS: &str = "content.global.handlers.item.HouseTeleTabOptionListener";
const LAMBDA: &str = "content.global.handlers.item.HouseTeleTabOptionListener$defineListeners$1";

/// The "break" lambda's object.
pub struct Break;
impl crate::world::component_objects::NativeObject for Break {}

/// TeleTabsListener's class and its one `on(ids, ITEM, "break")` lambda.
pub const TELETABS_CLASS: &str = "content.global.handlers.item.TeleTabsListener";
const TELETABS_LAMBDA: &str = "content.global.handlers.item.TeleTabsListener$defineListeners$1";

/// TeleTabsListener's "break" lambda object.
pub struct TeleTabBreak;
impl crate::world::component_objects::NativeObject for TeleTabBreak {}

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

/// replaceSlot's container body (the removal of the current item, then the
/// replacement), over either container's listener context.
pub(super) fn replace_slot_body(
    c: &mut crate::inventory::container::Container,
    defs: &crate::definitions::item::Registry,
    ctx: &mut impl crate::inventory::container::Context,
    item: &ItemHandle,
    current: Option<&ItemHandle>,
    slot: i32,
) -> crate::inventory::Result<Option<ItemHandle>> {
    let (id, amount) = {
        let i = item.read();
        (i.id(), i.amount())
    };
    if id == 65535 || amount <= 0 {
        return c.replace(None, slot, true, defs, ctx);
    }
    let Some(current) = current else {
        return c.replace(Some(item), slot, true, defs, ctx);
    };
    if c.remove(Some(current), Some(slot), true, defs, ctx)? {
        return Ok(c
            .replace(Some(item), slot, true, defs, ctx)?
            .or_else(|| Some(current.clone())));
    }
    Ok(None)
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(Some(format!("{e:?}")))
}
fn refused<T>(what: &str) -> Result<T> {
    Err(Error::Binding(Some(format!(
        "not ported in the live world: global_items::Host::{what} outside HouseTeleTabOptionListener, TeleTabsListener, EnchantedJewelleryListener and EctophialListener"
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
            Store::Equipment => Container::Equipment,
            _ => return refused("removeItem from the bank"),
        };
        // The equipment's listeners are the live equipment context's.
        let removed = if which == Container::Equipment {
            super::equipment::with(self.live, &p, |c, defs, ctx| {
                c.remove(Some(&item), None, true, defs, ctx)
            })
            .map_err(fail)
        } else {
            Ctx(self.live)
                .with_container(&Node::Player(p.0.clone()), which, |c, defs, ctx| {
                    c.remove(Some(&item), None, true, defs, ctx)
                })
                .map_err(fail)
        };
        self.live.inner.drain(&p);
        removed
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
    fn name(&mut self, node: &TabNode) -> Result<Option<String>> {
        // `item.name`: the definition's name.
        let id = Self::item(node)?.read().id();
        Ok(self.live.inner.items.for_id(id).read().name.clone())
    }
    fn amount(&mut self, _: &TabNode) -> Result<i32> {
        refused("amount")
    }
    fn slot(&mut self, node: &TabNode) -> Result<i32> {
        // `Item.slot`: the node's index.
        Ok(Self::item(node)?.read().index)
    }
    fn location(&mut self, node: &TabNode) -> Result<Option<[i32; 3]>> {
        let p = self.player(node)?;
        Ok(self.live.cloc(&p).map(|l| l.coordinates()))
    }
    fn username(&mut self, _: &TabNode) -> Result<String> {
        refused("username")
    }
    fn new_npc(&mut self, _: i32) -> Result<()> {
        refused("new_npc")
    }
    fn get_attribute(&mut self, entity: &TabNode, key: &str) -> Result<Option<Value>> {
        // TeleTabs' Ardougne requirement: the player's attribute.
        use crate::player::attributes::AttributeValue as A;
        let p = self.player(entity)?;
        let value = self.live.inner.canonical(&p).player.attributes().get(key);
        Ok(match value {
            None => None,
            Some(A::Bool(b)) => Some(Value::Bool(b)),
            Some(A::Int(i)) => Some(Value::Int(i)),
            Some(A::Long(l)) => Some(Value::Long(l)),
            Some(A::Short(i)) => Some(Value::Int(i32::from(i))),
            Some(A::Byte(i)) => Some(Value::Int(i32::from(i))),
            Some(A::Text(t)) => Some(Value::Text(t)),
            Some(A::Location(l)) => Some(Value::Location(l.coordinates())),
            Some(A::Object(_)) => return refused("get_attribute of an object attribute"),
        })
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
    fn open_dialogue(&mut self, player: &TabNode, dialogue: Dialogue<TabNode>) -> Result<()> {
        // ContentAPI openDialogue(player, file): the interpreter closes, then
        // `open(file)`.
        if !matches!(dialogue, Dialogue::Jewellery { .. }) {
            return refused("open_dialogue of a dialogue other than the jewellery's");
        }
        let p = self.player(player)?;
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let opened = interpreter.close(live).and_then(|_| {
            let file = DFile::new(JewelleryFile(Mutex::new(dialogue)));
            interpreter.open_file(live, Some(&file), &[])
        });
        live.inner.drain(&p);
        opened.map_err(fail)
    }
    fn open_dialogue_plugin(&mut self, _: &TabNode, _: i32, _: &[Arg]) -> Result<bool> {
        refused("open_dialogue_plugin")
    }
    fn send_options(&mut self, player: &TabNode, title: &str, options: &[&str]) -> Result<()> {
        // `interpreter.sendOptions(title, options...)`.
        let p = self.player(player)?;
        let lines = d::Lines::new(options.iter().map(|o| Some(d::text(o))).collect());
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let sent = interpreter.send_options(live, Some(d::text(title)), &lines);
        live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn interpreter_close(&mut self, player: &TabNode) -> Result<bool> {
        let p = self.player(player)?;
        let live = &mut *self.live;
        let interpreter = live.interpreter_of(&p);
        let closed = interpreter.close(live);
        live.inner.drain(&p);
        closed.map_err(fail)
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
    fn is_quest_complete(&mut self, player: &TabNode, quest: Quest) -> Result<bool> {
        // QuestRepository.isComplete(quest) through the quest framework.
        let p = self.player(player)?;
        let ordinal = crate::world::quests::quest_ordinal(quest.name()).ok_or(Error::Null)?;
        self.live
            .inner
            .quest_call(&p, |h, me| {
                crate::world::quests::repository::is_complete(h, me, ordinal)
            })
            .map_err(fail)
    }
    fn has_level_stat(&mut self, _: &TabNode, _: i32, _: i32) -> Result<bool> {
        refused("has_level_stat")
    }
    fn altar_requirement(&mut self, player: &TabNode, altar: Altar) -> Result<bool> {
        // MysteriousRuinListener.checkReq(player, altar)
        // (super::items::runecrafting).
        let p = self.player(player)?;
        let checked = self.live.ruin_check_req(&p, altar.name());
        self.live.inner.drain(&p);
        checked.map_err(fail)
    }
    fn wilderness_check_teleport(&mut self, _: &TabNode, _: i32) -> Result<bool> {
        refused("wilderness_check_teleport")
    }
    fn zone_teleport(&mut self, player: &TabNode, kind: i32, _item: &TabNode) -> Result<bool> {
        // zoneMonitor.teleport(type, item). The item is read by the
        // Wilderness's level-30 glory/slaying rule and the tele-blocked
        // jewellery check, which this world does not hand an item node.
        let p = self.player(player)?;
        let monitor = self.live.monitor(&p.0);
        if monitor.is_in_zone(Some("Wilderness")).map_err(fail)? {
            return refused("zone_teleport of jewellery in the Wilderness (its item rule)");
        }
        monitor.teleport(self.live, kind, None).map_err(fail)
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
        use crate::scripts::Strength;
        let p = self.player(player)?;
        let strength = match strength {
            QueueStrength::Weak => Strength::Weak,
            QueueStrength::Normal => Strength::Normal,
            QueueStrength::Strong => Strength::Strong,
            QueueStrength::Soft => Strength::Soft,
        };
        let function = match task {
            Task::Ectophial { node, .. } => {
                let item = Self::item(&node)?.clone();
                Function::new(
                    FunctionKind::Void,
                    super::ectophial::SCRIPT_LAMBDA,
                    super::scripts::Queued::Ectophial(item),
                )
            }
            task @ Task::Jewellery(_) => Function::new(
                FunctionKind::Void,
                JEWELLERY_SCRIPT,
                super::scripts::Queued::GlobalItems(Mutex::new(task)),
            ),
            _ => {
                return refused(
                    "queue_script of a task other than the jewellery's or the ectophial's",
                );
            }
        };
        self.live
            .script_call(&p, ScriptCall::Queue(function, delay, strength, persist))
            .map(|_| ())
            .map_err(fail)
    }
    fn delay_script(&mut self, player: &TabNode, ticks: i32) -> Result<bool> {
        let p = self.player(player)?;
        self.live
            .script_call(&p, ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn stop_executing(&mut self, player: &TabNode) -> Result<bool> {
        let p = self.player(player)?;
        self.live.script_call(&p, ScriptCall::Stop).map_err(fail)
    }
    fn set_script_delay(&mut self, player: &TabNode, value: i32) -> Result<()> {
        // `scripts.delay = value`.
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
    fn unlock(&mut self, entity: &TabNode) -> Result<()> {
        let p = self.player(entity)?;
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn pulse_clear(&mut self, player: &TabNode, kind: PulseType) -> Result<()> {
        // pulseManager.clear(): the STANDARD pulses.
        let PulseType::Standard = kind else {
            return refused("pulse_clear of a pulse type other than STANDARD");
        };
        let p = self.player(player)?;
        let cleared = crate::world::combat_pulse::Host::pulse_manager_clear(self.live, &p);
        self.live.inner.drain(&p);
        cleared.map_err(fail)
    }
    fn submit_world(&mut self, _: Task<TabNode>) -> Result<()> {
        refused("submit_world")
    }
    fn animate(&mut self, entity: &TabNode, animation: Anim) -> Result<bool> {
        // animator.animate(Animation(id, delay, priority)).
        let p = self.player(entity)?;
        let animation = native_animation(animation);
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .animate(&mut self.live.walk.animations, Some(animation), None)
            .map_err(fail)
    }
    fn force_animation(&mut self, _: &TabNode, _: Anim) -> Result<bool> {
        refused("force_animation")
    }
    fn visualize(&mut self, entity: &TabNode, animation: Anim, graphics: Gfx) -> Result<bool> {
        // entity.visualize(animation, graphics): animator.animate(both).
        let p = self.player(entity)?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .animate(
                &mut self.live.walk.animations,
                Some(native_animation(animation)),
                Some(native_graphics(graphics)),
            )
            .map_err(fail)
    }
    fn graphics(&mut self, entity: &TabNode, graphics: Gfx) -> Result<bool> {
        let p = self.player(entity)?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .animate(
                &mut self.live.walk.animations,
                None,
                Some(native_graphics(graphics)),
            )
            .map_err(fail)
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
    fn play_global_audio(
        &mut self,
        [x, y, z]: [i32; 3],
        id: i32,
        delay: i32,
        loops: i32,
        radius: i32,
    ) -> Result<()> {
        self.live
            .global_audio_full(Location::new(x, y, z), id, delay, loops, radius)
            .map_err(fail)
    }
    fn face_location(&mut self, entity: &TabNode, at: [i32; 3]) -> Result<()> {
        let p = self.player(entity)?;
        self.live.content_face_location(&p, at).map_err(fail)
    }
    fn set_teleport_location(&mut self, entity: &TabNode, [x, y, z]: [i32; 3]) -> Result<()> {
        // `entity.properties.teleportLocation = location`.
        let p = self.player(entity)?;
        self.live
            .inner
            .state
            .actor(p.node())
            .map_err(fail)?
            .queue
            .state
            .write()
            .entity
            .teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn set_disabled_ticks(&mut self, entity: &TabNode, ticks: i32) -> Result<()> {
        let p = self.player(entity)?;
        crate::world::combat_pulse::impact::set_disabled_ticks(self.live, &p, ticks).map_err(fail)
    }
    fn teleport_event(
        &mut self,
        player: &TabNode,
        _: TeleportType,
        _: TeleportMethod,
        _: &TabNode,
        _: [i32; 3],
    ) -> Result<()> {
        // player.dispatch(TeleportEvent(...)): the world's event hooks (the
        // live event carries no fields; no hook reads them).
        let p = self.player(player)?;
        self.live
            .entity_event(&p.0, super::events::LiveEvent::Teleport)
            .map_err(fail)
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
    fn finish_diary_task(
        &mut self,
        player: &TabNode,
        diary: Diary,
        level: i32,
        index: i32,
    ) -> Result<()> {
        // AchievementDiaryManager.finishTask(player, type, level, index).
        let Diary::Varrock = diary;
        let p = self.player(player)?;
        let finished = super::subclasses::with_diaries(self.live, &p, |h, owner| {
            crate::world::player_managers::diary::finish_task(
                h,
                owner,
                owner,
                Some(1),
                level,
                index,
            )
        });
        self.live.inner.drain(&p);
        finished.map_err(fail)
    }
    fn replace_slot(
        &mut self,
        player: &TabNode,
        slot: i32,
        item: &TabNode,
        current: Option<&TabNode>,
        store: Store,
    ) -> Result<Option<TabNode>> {
        // ContentAPI replaceSlot(player, slot, item, currentItem, container).
        let p = self.player(player)?;
        let which = match store {
            Store::Inventory => Container::Inventory,
            Store::Equipment => Container::Equipment,
            _ => {
                return refused("replaceSlot in a container other than the inventory or equipment");
            }
        };
        let item = Self::item(item)?.clone();
        let current = current.map(Self::item).transpose()?.cloned();
        let node = Node::Player(p.0.clone());
        let (id, amount) = {
            let i = item.read();
            (i.id(), i.amount())
        };
        let current = current.as_ref();
        // The equipment's listeners are the live equipment context's.
        let replaced = if which == Container::Equipment {
            super::equipment::with(self.live, &p, |c, defs, ctx| {
                replace_slot_body(c, defs, ctx, &item, current, slot)
            })
            .map_err(fail)
        } else {
            Ctx(self.live)
                .with_container(&node, which, |c, defs, ctx| {
                    replace_slot_body(c, defs, ctx, &item, current, slot)
                })
                .map_err(fail)
        };
        self.live.inner.drain(&p);
        let replaced = replaced?;
        if replaced.is_none() && current.is_some() && id != 65535 && amount > 0 {
            // The dupe-alert branch (PlayerMonitor.log, then the other
            // container's removal).
            return refused("replaceSlot's dupe-alert branch (PlayerMonitor.log)");
        }
        Ok(replaced.map(|i| TabNode(Node::Item(i))))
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
    fn add_item_or_drop(&mut self, player: &TabNode, id: i32, amount: i32) -> Result<()> {
        // ContentAPI addItemOrDrop (world::content_api over the live world).
        let p = self.player(player)?;
        let live = &mut *self.live;
        let node = live.content_api_player(&p.0).map_err(fail)?;
        let added = live.with_content_api(|h| {
            crate::world::content_api::items::add_item_or_drop(h, &node, id, amount)
        });
        live.inner.drain(&p);
        added.map_err(fail)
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
    fn log(&mut self, class: &str, level: LogLevel, message: &str) -> Result<()> {
        // ContentAPI log(origin, type, message): the server log.
        eprintln!("[{class}] {}: {message}", level.name());
        Ok(())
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

fn native_animation(a: Anim) -> crate::world::animation::Animation {
    use crate::world::animation::{Animation, Priority as P};
    use crate::world::global_items::Priority;
    let priority = match a.priority {
        Priority::Low => P::Low,
        Priority::Mid => P::Mid,
        Priority::High => P::High,
        Priority::VeryHigh => P::VeryHigh,
    };
    Animation::with(a.id, a.delay, Some(priority))
}
fn native_graphics(g: Gfx) -> crate::world::animation::Graphics {
    crate::world::animation::Graphics::new(g.id, g.height, g.delay)
}

/// `EnchantedJewellery.attemptTeleport`'s queued lambda.
const JEWELLERY_SCRIPT: &str = "content.data.EnchantedJewellery$attemptTeleport$1";
/// EnchantedJewelleryListener's class and its two lambdas.
pub const JEWELLERY_CLASS: &str = "content.global.handlers.item.EnchantedJewelleryListener";

/// EnchantedJewelleryListener's `operate` (true) and `rub` (false) lambdas.
pub struct JewelleryOption(pub bool);
impl crate::world::component_objects::NativeObject for JewelleryOption {}

/// `EnchantedJewelleryDialogueFile` as a DialogueFile of the native
/// interpreter: its `handle` is `registry::run_dialogue` over [`Tablet`].
pub struct JewelleryFile(Mutex<Dialogue<TabNode>>);
impl JewelleryFile {
    fn state(&self) -> std::sync::MutexGuard<'_, Dialogue<TabNode>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}
impl FileBody<Live> for JewelleryFile {
    fn class_name(&self) -> &str {
        "content.global.handlers.item.EnchantedJewelleryListener$EnchantedJewelleryDialogueFile"
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &DFile<Live>,
        component: i32,
        button: i32,
    ) -> d::Result<()> {
        let player = this.player().ok_or(d::Error::Null)?;
        let p = P(player);
        let mut state = self.state().clone();
        let mut tablet = Tablet {
            live: host,
            p: p.clone(),
        };
        let result = registry::run_dialogue(&mut tablet, &mut state, component, button);
        *self.state() = state;
        host.inner.drain(&p);
        result
            .map(|_| ())
            .map_err(|e| d::Error::Binding(format!("{e:?}")))
    }
    fn stage(&self, _: &mut Live, _: &DFile<Live>) -> d::Result<i32> {
        Ok(self.state().stage())
    }
    fn set_stage(&self, _: &mut Live, _: &DFile<Live>, value: i32) -> d::Result<()> {
        match &mut *self.state() {
            Dialogue::Jewellery { stage, .. } | Dialogue::Crystal { stage, .. } => *stage = value,
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// `EnchantedJewelleryListener.defineListeners`: `operate`, then `rub`,
    /// over the keys of `idMap`.
    pub fn define_jewellery_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::global::RootCasing;
        let ids = crate::world::global_items::jewellery::id_map_keys();
        for (n, option, operate) in [(1, "operate", true), (2, "rub", false)] {
            self.item_actions
                .listeners
                .clone()
                .add_ids(
                    &casing,
                    &ids,
                    listeners::Kind::Item.ordinal(),
                    &[option.encode_utf16().collect()],
                    Function::new(
                        FunctionKind::On,
                        format!("{JEWELLERY_CLASS}$defineListeners${n}"),
                        JewelleryOption(operate),
                    ),
                )
                .map_err(|e| format!("{JEWELLERY_CLASS}: {e:?}"))?;
        }
        Ok(())
    }

    /// EnchantedJewelleryListener's `operate`/`rub`.
    pub fn jewellery_option(
        &mut self,
        player: &Node,
        node: &Node,
        equipped: bool,
    ) -> std::result::Result<bool, String> {
        let Node::Player(handle) = player else {
            return Err("ClassCastException: the jewellery's player".into());
        };
        let p = P(handle.clone());
        let mut host = Tablet {
            live: self,
            p: p.clone(),
        };
        let out = crate::world::global_items::jewellery::handle(
            &mut host,
            &TabNode(player.clone()),
            &TabNode(node.clone()),
            equipped,
        );
        self.inner.drain(&p);
        out.map_err(|e| format!("EnchantedJewelleryListener: {e:?}"))
    }

    /// A queued global-items script (`EnchantedJewellery.attemptTeleport`'s)
    /// at `stage`.
    pub fn global_items_script(
        &mut self,
        p: &P,
        task: &Mutex<Task<TabNode>>,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut body = task.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let mut host = Tablet {
            live: self,
            p: p.clone(),
        };
        let out = registry::run_task(&mut host, &mut body, TaskInput::Stage(stage));
        *task.lock().unwrap_or_else(|e| e.into_inner()) = body;
        self.inner.drain(p);
        match out {
            Ok(Outcome::Bool(b)) => Ok(b),
            Ok(Outcome::Unit) => Ok(true),
            Err(e) => Err(crate::scripts::Error::Binding(format!(
                "{}: {e:?}",
                crate::world::global_items::jewellery::CLASS
            ))),
        }
    }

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

    /// `TeleTabsListener.defineListeners`: one lambda for every tablet.
    pub fn define_teletabs_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::global::RootCasing;
        self.item_actions
            .listeners
            .clone()
            .add_ids(
                &casing,
                &tablets::TeleTab::ids(),
                listeners::Kind::Item.ordinal(),
                &["break".encode_utf16().collect()],
                Function::new(FunctionKind::On, TELETABS_LAMBDA, TeleTabBreak),
            )
            .map_err(|e| format!("{TELETABS_CLASS}: {e:?}"))
    }

    /// TeleTabsListener's "break" lambda.
    pub fn teletab_break(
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
        let out = tablets::teletab(&mut host, &TabNode(player.clone()), &TabNode(node.clone()));
        self.inner.drain(&p);
        out.map_err(|e| format!("TeleTabsListener: {e:?}"))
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
