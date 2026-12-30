//! Talking in the live world: a `DialogueInterpreter` per player
//! (`world::dialogue`) with the live world as its `Host`, the dialogue DSLs
//! (`world::dialogue_dsl`) and the banker conversation
//! (`dialogue_dsl::banker::talk_to`, which answers npc_classes'
//! `banker_conversation`), the Continue packet
//! (`interface_packets::continue_option`), input prompts
//! (`world::input_prompt`: `RunScript.processInput`, the InputPromptResponse
//! branch, `BankUtils.transferX`) and the content listeners' walk to an NPC
//! (`InteractionListeners.run`'s movement pulse, [`super::round::Approaches`]).
//!
//! The interpreter is made the first time a player's is asked for
//! (`new DialogueInterpreter(player)` in the Player constructor) and dropped
//! when the player leaves. The dialogue plugin registry (the static
//! `DialogueInterpreter.PLUGINS`) holds SkillDialoguePlugin
//! (super::items::fletching), LeatherCraftDialogue
//! (super::items::crafting_leather) and the ported content plugins
//! (`world::content`, the live classes of `content::PORTS`, registered by
//! `super::ported`); for any other NPC `open(key)` answers false as the
//! original does with nothing registered for that key.
use super::{
    P,
    events::{EventError, LiveEvent, LiveHook},
    host::Live,
};
use crate::{
    definitions::item::{Handle as Definition, Shared},
    inventory::item::{Handle as ItemHandle, Item},
    player::attributes::{AttributeObject, AttributeValue},
    world::{
        dialogue::{self as d, Interpreter, Lines, ScriptValue, Text},
        dialogue_dsl::{self as dsl, CloseEvent, CloseHook, RunScript, banker},
        doors::Location,
        input_prompt::{self as input, InputType, Response, Transfer},
        interfaces,
        player_walk::NodeHandle,
    },
};
use rs09_protocol::game::{Frame, updates};
use std::{collections::HashMap, sync::Arc};

/// The dialogue state of the live world.
#[derive(Default)]
pub struct TalkWorld {
    /// `DialogueInterpreter.PLUGINS` (SkillDialoguePlugin, LeatherCraftDialogue
    /// and the live ported content plugins of `content::PORTS`).
    pub registry: d::Registry<Live>,
    /// Each player's interpreter, by node.
    pub interpreters: HashMap<usize, Interpreter<Live>>,
    /// The `runscript` callbacks the DSLs store, by player node (the
    /// attribute holds a [`ScriptMark`] for them).
    pub scripts: HashMap<usize, Script>,
}

/// `RandomEvents.randomIDs`: each constant's NPC id in declaration order
/// (from the pinned RandomEvents.kt and the event NPC classes' constructors).
pub const RANDOM_EVENT_IDS: [i32; 22] = [
    3117, 409, 3206, 2538, 410, 410, 2790, 2463, 407, 411, 2478, 956, 2476, 410, 2458, 2791, 438,
    2477, 391, 413, 425, 419,
];
/// `HolidayRandomEvents.holidayRandomIDs` (HolidayRandomEvents.kt and the
/// holiday NPC classes' constructors).
pub const HOLIDAY_RANDOM_IDS: [i32; 14] = [
    4607, 61, 2716, 2714, 611, 2862, 1023, 3312, 8540, 6742, 8517, 6746, 6740, 4239,
];

/// The `runscript` attribute of a DSL prompt: its callback is in
/// [`TalkWorld::scripts`]. Its text is the pinned Function1's.
pub struct ScriptMark;
impl AttributeObject for ScriptMark {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn java_string(&self) -> String {
        "(kotlin.Any) -> kotlin.Unit".into()
    }
    fn function_arity(&self) -> Option<u8> {
        Some(1)
    }
}

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> d::Result<T> {
    Err(crate::world::content::refused(what))
}
fn string(text: &[u16]) -> String {
    String::from_utf16_lossy(text)
}
fn utf16(text: &str) -> Text {
    text.encode_utf16().collect()
}

/// ContentAPI's `splitLines(msg)` (DialUtils, 54 per line).
pub(super) fn content_split_lines(message: &str) -> d::Result<Lines> {
    let utf16: Vec<u16> = message.encode_utf16().collect();
    let lines = crate::world::plain_dialogue::split_lines(&utf16, 54).map_err(bind)?;
    Ok(Lines::new(lines.into_iter().map(Some).collect()))
}

/// ActivateEnchantedGem's class (the class scan's name).
pub const ENCHANTED_GEM_CLASS: &str = "core.game.dialogue.ActivateEnchantedGem";
/// ActivateEnchantedGem's handler object.
pub struct ActivateEnchantedGem;
impl crate::definitions::option_handler::NativeOptionHandler for ActivateEnchantedGem {}

impl Live {
    /// `ActivateEnchantedGem.newInstance(null)` if the class scan names it.
    pub fn install_activate_enchanted_gem(&mut self) -> std::result::Result<(), String> {
        if crate::startup::scan::section("scan.initializable").contains(&ENCHANTED_GEM_CLASS) {
            dsl::gem::new_instance(self).map_err(|e| format!("ActivateEnchantedGem: {e:?}"))?;
        }
        Ok(())
    }
    /// ActivateEnchantedGem's handler object.
    pub fn is_activate_enchanted_gem(handle: &crate::definitions::option_handler::Handle) -> bool {
        handle.read().value::<ActivateEnchantedGem>().is_some()
    }
    /// `ActivateEnchantedGem.handle(player, node, option)`.
    pub fn activate_enchanted_gem(&mut self, p: &P) -> d::Result<bool> {
        dsl::gem::handle(self, &p.0)
    }
    pub(super) fn talk_player(&self, player: &NodeHandle) -> d::Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(d::Error::Cast)
        }
    }
    fn talk_npc(&self, npc: &P) -> d::Result<&crate::startup::npcs::Npc> {
        self.inner.npcs.rows.get(&npc.node()).ok_or(d::Error::Null)
    }
    /// `player.getDialogueInterpreter()`.
    pub fn interpreter_of(&mut self, p: &P) -> Interpreter<Live> {
        let registry = self.round.talk.registry.clone();
        let wrap = self.inner.line_wrap.clone();
        self.round
            .talk
            .interpreters
            .entry(p.node())
            .or_insert_with(|| Interpreter::with_line_wrap(Some(p.0.clone()), registry, wrap))
            .clone()
    }
    /// ContentAPI `sendDialogue(player, msg)`:
    /// `dialogueInterpreter.sendDialogue(*splitLines(msg))`. Shared by every
    /// live host that answers it (the global handlers, the everyday items).
    pub fn content_send_dialogue(&mut self, p: &P, message: &str) -> d::Result<()> {
        let lines = content_split_lines(message)?;
        let interpreter = self.interpreter_of(p);
        let sent = interpreter.send_dialogue(self, Some(&lines)).map(|_| ());
        self.drain_all();
        sent
    }
    /// ContentAPI `sendItemDialogue(player, item, msg)` with an Item (the
    /// Int form builds `Item(id)` first):
    /// `dialogueInterpreter.sendItemMessage(item, *splitLines(msg))`. Shared
    /// by every live host that answers it (the global handlers, the
    /// item-on-object listeners).
    pub fn content_send_item_dialogue(
        &mut self,
        p: &P,
        item: &<Live as d::Host>::Item,
        message: &str,
    ) -> d::Result<()> {
        let lines = content_split_lines(message)?;
        let interpreter = self.interpreter_of(p);
        let sent = interpreter
            .send_item_message(self, item, &lines)
            .map(|_| ());
        self.drain_all();
        sent
    }
    /// ContentAPI `sendNPCDialogue(player, npc, msg, expr)`:
    /// `dialogueInterpreter.sendDialogues(npc, expr, hideContinue,
    /// *splitLines(msg))`. Shared by every live host that answers it (the
    /// global handlers, the item-on-NPC listeners).
    pub fn content_send_npc_dialogue(
        &mut self,
        p: &P,
        npc: i32,
        expression: d::FacialExpression,
        hide_continue: bool,
        message: &str,
    ) -> d::Result<()> {
        let lines = content_split_lines(message)?;
        let interpreter = self.interpreter_of(p);
        let sent = interpreter
            .send_dialogues(
                self,
                npc,
                d::FacialExpression::or_unset(Some(expression)),
                hide_continue,
                &lines,
            )
            .map(|_| ());
        self.drain_all();
        sent
    }
    /// A frame that takes `InterfaceManager.getPacketCount(1)`.
    fn counted(&mut self, p: &P, frame: impl FnOnce(i32) -> Frame) {
        let counter = self.inner.canonical(p).player.manager().packet_count(1);
        let frame = frame(counter);
        self.inner.queue_native(p, frame);
    }
    fn manager_owner(&self, m: &interfaces::Manager) -> d::Result<P> {
        let owner = m.player().ok_or(d::Error::Null)?;
        self.talk_player(&owner)
    }
}

impl d::Host for Live {
    type Npc = P;
    type Item = ItemHandle;
    type ItemDefinition = Definition;
    type Dispatch = P;
    type Manager = interfaces::Manager;
    type Component = interfaces::Handle;
    type WalkingQueue = P;
    type PulseManager = P;

    fn interpreter(&mut self, player: &NodeHandle) -> d::Result<Option<Interpreter<Self>>> {
        let p = self.talk_player(player)?;
        Ok(Some(self.interpreter_of(&p)))
    }
    fn dispatch(&mut self, player: &NodeHandle) -> d::Result<P> {
        self.talk_player(player)
    }
    fn manager(&mut self, player: &NodeHandle) -> d::Result<interfaces::Manager> {
        let p = self.talk_player(player)?;
        Ok(self.inner.canonical(&p).player.manager())
    }
    fn username(&mut self, player: &NodeHandle) -> d::Result<Option<Text>> {
        let p = self.talk_player(player)?;
        Ok(Some(utf16(&self.inner.slot(&p).name)))
    }
    fn is_male(&mut self, player: &NodeHandle) -> d::Result<bool> {
        let p = self.talk_player(player)?;
        Ok(self.inner.canonical(&p).player.appearance().is_male())
    }
    fn is_debug(&mut self, player: &NodeHandle) -> d::Result<bool> {
        // Player.isDebug(): an administrator with the debug attribute.
        let p = self.talk_player(player)?;
        let admin = self
            .inner
            .with_profile(&p, |profile| profile.details.rights())
            .map_err(bind)?
            .map_err(bind)?
            == crate::player::details::Rights::Administrator;
        if !admin {
            return Ok(false);
        }
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .boolean("debug", false)
            .map_err(|_| d::Error::Cast)
    }
    fn player_id(&mut self, player: &NodeHandle) -> d::Result<i32> {
        let p = self.talk_player(player)?;
        Ok(self.inner.slot(&p).index)
    }
    fn send_message(&mut self, player: &NodeHandle, message: Text) -> d::Result<()> {
        let p = self.talk_player(player)?;
        self.inner.message(&p, &string(&message)).map_err(bind)
    }
    fn set_attribute(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: d::Attribute,
    ) -> d::Result<()> {
        let p = self.talk_player(player)?;
        let value = match value {
            d::Attribute::Int(i) => AttributeValue::Int(i),
            d::Attribute::Bool(b) => AttributeValue::Bool(b),
        };
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn dispatch_event(&mut self, player: &NodeHandle, event: d::Event<Self>) -> d::Result<()> {
        match event {
            // player.dispatch(...): the player's hooks (super::events).
            d::Event::Close(plugin) => self.entity_event(player, LiveEvent::DialogueClose(plugin)),
            d::Event::Open(_) => self.entity_event(player, LiveEvent::DialogueOpen),
            d::Event::OptionSelection {
                current_stage,
                option_id,
                ..
            } => self.entity_event(
                player,
                LiveEvent::DialogueOptionSelection {
                    stage: current_stage,
                    option: option_id,
                },
            ),
        }
        .map_err(|e| match e {
            EventError::Dialogue(e) => e,
            EventError::Message(s) => d::Error::Binding(s),
        })
    }
    fn send_string(
        &mut self,
        p: P,
        text: Option<Text>,
        interface: i32,
        child: i32,
    ) -> d::Result<()> {
        let text = string(&text.ok_or(d::Error::Null)?);
        self.inner.text(&p, &text, interface, child).map_err(bind)
    }
    fn send_interface_config(
        &mut self,
        p: P,
        interface: i32,
        child: i32,
        hidden: bool,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_hidden(hidden, c, interface.wrapping_shl(16) | child)
        });
        Ok(())
    }
    fn send_animation_interface(
        &mut self,
        p: P,
        animation: i32,
        interface: i32,
        child: i32,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_animation(interface.wrapping_shl(16) | child, animation, c)
        });
        Ok(())
    }
    fn send_item_on_interface(
        &mut self,
        p: P,
        item: i32,
        amount: i32,
        interface: i32,
        child: i32,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_object(interface.wrapping_shl(16) | child, item, amount, c)
        });
        Ok(())
    }
    fn send_npc_on_interface(
        &mut self,
        p: P,
        npc: i32,
        interface: i32,
        child: i32,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_npc_head(interface.wrapping_shl(16) | child, npc, c)
        });
        Ok(())
    }
    fn send_player_on_interface(&mut self, p: P, interface: i32, child: i32) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_player_head(interface.wrapping_shl(16) | child, c)
        });
        Ok(())
    }
    fn send_reposition_on_interface(
        &mut self,
        p: P,
        interface: i32,
        child: i32,
        x: i32,
        y: i32,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_position(interface.wrapping_shl(16) | child, x, y, c)
        });
        Ok(())
    }
    fn send_angle_on_interface(
        &mut self,
        p: P,
        interface: i32,
        child: i32,
        zoom: i32,
        pitch: i32,
        yaw: i32,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_angle(interface.wrapping_shl(16) | child, pitch, yaw, zoom, c)
        });
        Ok(())
    }
    fn send_run_script(
        &mut self,
        p: P,
        id: i32,
        types: &str,
        arguments: Vec<ScriptValue>,
    ) -> d::Result<()> {
        let mut objects = Vec::with_capacity(arguments.len());
        for argument in arguments {
            objects.push(match argument {
                ScriptValue::Int(i) => updates::ScriptArg::Int(i),
                ScriptValue::Bool(b) => updates::ScriptArg::Int(i32::from(b)),
                ScriptValue::Text(t) => updates::ScriptArg::Text(string(&t).into_bytes()),
                ScriptValue::Null => return Err(d::Error::Null),
            });
        }
        let counter = self.inner.canonical(&p).player.manager().packet_count(1);
        let frame =
            updates::run_client_script(id, types.as_bytes(), &objects, counter).map_err(bind)?;
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn open_chatbox(&mut self, manager: interfaces::Manager, interface: i32) -> d::Result<()> {
        let p = self.manager_owner(&manager)?;
        self.inner.current = Some(p.clone());
        let component = self.inner.registry.component(interface);
        interfaces::open_chatbox(&mut self.inner, &manager, &component).map_err(bind)?;
        self.inner.drain(&p);
        Ok(())
    }
    fn close_chatbox(&mut self, manager: interfaces::Manager) -> d::Result<()> {
        let p = self.manager_owner(&manager)?;
        self.inner.current = Some(p.clone());
        interfaces::close_chatbox(&mut self.inner, &manager).map_err(bind)?;
        self.inner.drain(&p);
        Ok(())
    }
    fn chatbox(&mut self, manager: interfaces::Manager) -> d::Result<Option<interfaces::Handle>> {
        Ok(manager.fields.read().chatbox.clone())
    }
    fn component_id(&mut self, component: &interfaces::Handle) -> d::Result<i32> {
        Ok(component.read().id)
    }
    fn has_close_event(&mut self, component: &interfaces::Handle) -> d::Result<bool> {
        Ok(component.read().close_event.is_some())
    }
    fn npc_id(&mut self, npc: &P) -> d::Result<i32> {
        Ok(self.talk_npc(npc)?.id)
    }
    fn shown_npc(&mut self, npc: &P, player: Option<&NodeHandle>) -> d::Result<P> {
        // NPC.getShownNPC: the NPC itself unless its definition morphs; a
        // morph shows the child the player's variables name
        // (super::runtime_npcs).
        if self
            .talk_npc(npc)?
            .definition
            .read()
            .child_npc_ids
            .is_none()
        {
            return Ok(npc.clone());
        }
        let Some(player) = player else {
            return refuse("NPC.getShownNPC(null) for a morphing NPC (child ids)");
        };
        let shown = self
            .shown_npc_node(npc.node(), &P(player.clone()))
            .map_err(d::Error::Binding)?;
        if shown == npc.node() {
            return Ok(npc.clone());
        }
        let handle = self
            .inner
            .state
            .retain_node(shown)
            .map_err(|e| d::Error::Binding(format!("{e:?}")))?;
        Ok(P(handle))
    }
    fn set_dialogue_player(&mut self, npc: &P, player: Option<&NodeHandle>) -> d::Result<()> {
        // NPC.setDialoguePlayer: the NPC tick kernel's field (the NPC
        // stands still while its dialogue player has a chatbox open).
        self.talk_npc(npc)?.brain.fields.write().dialogue = player.map(|p| p.node);
        Ok(())
    }
    fn walking_queue(&mut self, npc: &P) -> d::Result<P> {
        self.talk_npc(npc)?;
        Ok(npc.clone())
    }
    fn reset_walking_queue(&mut self, queue: P) -> d::Result<()> {
        let node = queue.node();
        self.with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(bind)
    }
    fn pulse_manager(&mut self, npc: &P) -> d::Result<P> {
        self.talk_npc(npc)?;
        Ok(npc.clone())
    }
    fn clear_pulses(&mut self, manager: P) -> d::Result<()> {
        let node = manager.node();
        self.with_walk(|world| world.clear_pulses(node))
            .map_err(bind)
    }
    fn npc_name(&mut self, id: i32) -> d::Result<Option<Text>> {
        Ok(self
            .npc_definition_name(id)
            .map_err(bind)?
            .map(|n| utf16(&n)))
    }
    fn item_definition(&mut self, id: i32) -> d::Result<Definition> {
        Ok(self.inner.items.for_id(id))
    }
    fn model_zoom(&mut self, definition: &Definition) -> d::Result<i32> {
        Ok(definition.read().model_zoom)
    }
    fn model_rotation_x(&mut self, definition: &Definition) -> d::Result<i32> {
        Ok(definition.read().model_rotation_x)
    }
    fn model_rotation_y(&mut self, definition: &Definition) -> d::Result<i32> {
        Ok(definition.read().model_rotation_y)
    }
    fn definition_name(&mut self, definition: &Definition) -> d::Result<Option<Text>> {
        Ok(definition.read().name.as_deref().map(utf16))
    }
    fn destroy_message(&mut self, definition: &Definition) -> d::Result<Option<Text>> {
        use crate::definitions::property::Property;
        Ok(match definition.read().handlers.get("destroy_message") {
            Some(Property::Text(t)) => Some(utf16(t)),
            _ => None,
        })
    }
    fn new_item(&mut self, id: i32) -> d::Result<ItemHandle> {
        // new Item(id): amount 1, charge 1000.
        Ok(Shared::new(Item::new(id, 1, 1000, &self.inner.items)))
    }
    fn item_id(&mut self, item: &ItemHandle) -> d::Result<i32> {
        Ok(item.read().id())
    }
    fn item_amount(&mut self, item: &ItemHandle) -> d::Result<i32> {
        Ok(item.read().amount())
    }
    fn server_name(&mut self) -> d::Result<Option<Text>> {
        Ok(Some(utf16(&self.inner.constants.server_name)))
    }
    fn log(&mut self, origin: &str, level: d::LogLevel, message: Text) -> d::Result<()> {
        self.inner
            .log_line(format!("[{origin}] {level:?} {}", string(&message)));
        Ok(())
    }
    fn stderr(&mut self, message: Text) -> d::Result<()> {
        self.inner
            .log_line(format!("System.err {}", string(&message)));
        Ok(())
    }
    fn stack_trace(&mut self, error: &d::Error) -> d::Result<()> {
        self.inner.log_line(format!("printStackTrace {error:?}"));
        Ok(())
    }
}

impl dsl::Host for Live {
    type Location = Location;

    fn location(&mut self, player: &NodeHandle) -> d::Result<Option<Location>> {
        self.inner.state.node_location(player.node).map_err(bind)
    }
    fn face_location(&mut self, npc: &P, location: &Location) -> d::Result<()> {
        if self.inner.is_npc_node(npc.node()) {
            return self
                .npc_face_location(npc.node(), Some(location.clone()))
                .map(|_| ())
                .map_err(bind);
        }
        refuse("faceLocation of a player from a dialogue")
    }
    fn new_npc(&mut self, id: i32) -> d::Result<P> {
        // `new NPC(id)`: `NPC(id, null)`, no location, facing south, never
        // initialised (not in a region, not ticked): what a dialogue
        // reads of it is its id and definition (TheDoorDialogues' Master
        // Crafter). Only the dialogue's handles keep it: once the dialogue
        // drops it `reclaim_transient_npcs` removes the node and its rows
        // (the JVM's garbage collection of the unreferenced NPC).
        let npc = self
            .npc_new_transient(id, None, Some(rs09_game_core::direction::Direction::South))
            .map_err(bind)?;
        Ok(P(npc))
    }
    fn new_item_amount(&mut self, id: i32, amount: i32) -> d::Result<ItemHandle> {
        Ok(Shared::new(Item::new(id, amount, 1000, &self.inner.items)))
    }
    fn set_value(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: dsl::Value<Self>,
    ) -> d::Result<()> {
        let p = self.talk_player(player)?;
        let value = match value {
            dsl::Value::Bool(b) => AttributeValue::Bool(b),
            dsl::Value::Int(i) => AttributeValue::Int(i),
            dsl::Value::InputType(kind) => AttributeValue::Object(Arc::new(kind)),
            dsl::Value::Script(script) => {
                self.round
                    .talk
                    .scripts
                    .insert(p.node(), Script::Dsl(script));
                AttributeValue::Object(Arc::new(ScriptMark))
            }
        };
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn attribute_bool(&mut self, player: &NodeHandle, key: &str, default: bool) -> d::Result<bool> {
        let p = self.talk_player(player)?;
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .boolean(key, default)
            .map_err(|_| d::Error::Cast)
    }
    fn set_close_event(
        &mut self,
        component: &interfaces::Handle,
        event: CloseEvent,
    ) -> d::Result<()> {
        if event == CloseEvent::DesignAccepted {
            component.write().close_event = Some(interfaces::CloseEvent::new(
                crate::world::component_objects::DesignAccepted,
            ));
            return Ok(());
        }
        component.write().close_event = Some(interfaces::CloseEvent::new(
            crate::world::component_objects::Unclosable,
        ));
        Ok(())
    }
    fn hook_dialogue_closed(
        &mut self,
        player: &NodeHandle,
        hook: CloseHook<Self>,
    ) -> d::Result<()> {
        self.talk_player(player)?;
        // player.hook(Event.DialogueClosed, hook): the player's one hook map.
        self.inner.hook_entity(
            player.node,
            crate::world::entity_events::EventClass::DialogueClose,
            LiveHook::DialogueClose(hook),
        );
        Ok(())
    }
    fn unhook(&mut self, player: &NodeHandle, hook: &CloseHook<Self>) -> d::Result<()> {
        self.inner
            .unhook_entity(player.node, &LiveHook::DialogueClose(hook.clone()));
        Ok(())
    }
    fn quest_stage(&mut self, player: &NodeHandle, quest: &str) -> d::Result<i32> {
        // player.questRepository.getStage(Quests.X) (world::live::quests).
        let p = self.talk_player(player)?;
        self.inner
            .quest_call(&p, |h, me| {
                crate::world::quests::repository::stage_of(h, me, super::quests::ordinal(quest)?)
            })
            .map_err(bind)
    }
    fn stdout(&mut self, message: Text) -> d::Result<()> {
        self.inner
            .log_line(format!("System.out {}", string(&message)));
        Ok(())
    }
    fn debug(&mut self, player: &NodeHandle, message: Text) -> d::Result<()> {
        // player.debug(message): sent when the player is in debug mode.
        if d::Host::is_debug(self, player)? {
            let p = self.talk_player(player)?;
            self.inner
                .message(&p, &format!("[debug] {}", string(&message)))
                .map_err(bind)?;
        }
        Ok(())
    }
    fn item_name(&mut self, item: &ItemHandle) -> d::Result<Option<Text>> {
        let definition = item.read().definition.clone().ok_or(d::Error::Null)?;
        let name = definition.read().name.clone();
        Ok(name.as_deref().map(utf16))
    }
    fn send_item_zoom_on_interface(
        &mut self,
        p: P,
        item: i32,
        zoom: i32,
        interface: i32,
        child: i32,
    ) -> d::Result<()> {
        self.counted(&p, |c| {
            updates::interface_object(interface.wrapping_shl(16) | child, item, zoom, c)
        });
        Ok(())
    }
    fn send_child_position(
        &mut self,
        player: &NodeHandle,
        interface: i32,
        child: i32,
        x: i32,
        y: i32,
    ) -> d::Result<()> {
        let p = self.talk_player(player)?;
        self.counted(&p, |c| {
            updates::interface_position(interface.wrapping_shl(16) | child, x, y, c)
        });
        Ok(())
    }
    fn inventory_amount(&mut self, player: &NodeHandle, item: &ItemHandle) -> d::Result<i32> {
        let p = self.talk_player(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .inventory()
            .amount(Some(item)))
    }
    fn dispatch_message(&mut self, p: P, message: Text) -> d::Result<()> {
        self.inner.message(&p, &string(&message)).map_err(bind)
    }
    fn slayer_started(&mut self, player: &NodeHandle) -> d::Result<bool> {
        // SlayerManager.getInstance(player).hasStarted(): a fresh manager's
        // for a player the login listener never reached.
        let p = self.talk_player(player)?;
        Ok(self.slayer_manager(&p).unwrap_or_default().has_started())
    }
    fn register_item_option(&mut self, item: i32, key: &str) -> d::Result<()> {
        // ItemDefinition.forId(item).getHandlers().put(key, ActivateEnchantedGem),
        // dispatched by super::items' `handler_handle`. The gem's
        // "activate" is EnchantedGemListener's (everyday), which runs first
        // here as in the original, so this handler is not reached there.
        let plugin = crate::definitions::option_handler::Handler::new(
            ENCHANTED_GEM_CLASS,
            ActivateEnchantedGem,
        );
        self.inner.items.for_id(item).write().handlers.insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(plugin),
        );
        Ok(())
    }
}

impl banker::BankHost for Live {
    fn has_seal_of_passage(&mut self, _: &NodeHandle) -> d::Result<bool> {
        refuse("hasSealOfPassage (Lunar Isle content)")
    }
    fn has_ultimate_ironman_restriction(&mut self, player: &NodeHandle) -> d::Result<bool> {
        let p = self.talk_player(player)?;
        self.has_ironman_restriction(&p, crate::player::ironman::Mode::Ultimate)
            .map_err(bind)
    }
    fn has_awaiting_grand_exchange_collections(&mut self, player: &NodeHandle) -> d::Result<bool> {
        let p = self.talk_player(player)?;
        self.ge_awaiting_collections(&p).map_err(bind)
    }
    fn open_bank_account(&mut self, player: &NodeHandle) -> d::Result<()> {
        let p = self.talk_player(player)?;
        Live::open_bank_account(self, &p).map_err(bind)
    }
    fn activate_secondary_bank_account(&mut self, _: &NodeHandle) -> d::Result<banker::Activation> {
        refuse(
            "activateSecondaryBankAccount (buying the secondary bank: amountInBank and the 5m removal are not ported)",
        )
    }
    fn toggle_bank_account(&mut self, player: &NodeHandle) -> d::Result<()> {
        // restrictForIronman(player, ULTIMATE) { if activated, flip
        // player.useSecondaryBank }.
        let p = self.talk_player(player)?;
        let manager = self.inner.canonical(&p).player.ironman();
        let restricted = manager
            .check(
                &mut super::bank::BankUi::new(&mut self.inner),
                Some(crate::player::ironman::Mode::Ultimate),
            )
            .map_err(bind)?;
        self.inner.drain(&p);
        if restricted || !banker::BankHost::has_activated_secondary_bank_account(self, player)? {
            return Ok(());
        }
        let player = self.inner.canonical(&p).player.clone();
        player.set_use_secondary_bank(!player.use_secondary_bank());
        Ok(())
    }
    fn is_using_secondary_bank_account(&mut self, player: &NodeHandle) -> d::Result<bool> {
        let p = self.talk_player(player)?;
        Ok(self.inner.canonical(&p).player.use_secondary_bank())
    }
    fn has_activated_secondary_bank_account(&mut self, player: &NodeHandle) -> d::Result<bool> {
        // getAttribute(player, "UnlockedSecondaryBank", false).
        let p = self.talk_player(player)?;
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .boolean("UnlockedSecondaryBank", false)
            .map_err(|_| d::Error::Cast)
    }
    fn open_bank_pin_settings(&mut self, _: &NodeHandle) -> d::Result<()> {
        refuse("openBankPinSettings (the bank PIN settings interface is not installed)")
    }
    fn open_grand_exchange_collection_box(&mut self, player: &NodeHandle) -> d::Result<()> {
        let p = self.talk_player(player)?;
        self.ge_open_collection_box(&p).map_err(bind)
    }
    fn remove_item(&mut self, player: &NodeHandle, item: &ItemHandle) -> d::Result<bool> {
        let p = self.talk_player(player)?;
        self.remove_from_inventory(&p, item).map_err(bind)
    }
    fn api_message(&mut self, player: &NodeHandle, message: Text) -> d::Result<()> {
        let p = self.talk_player(player)?;
        self.inner.message(&p, &string(&message)).map_err(bind)
    }
    fn second_bank(&mut self) -> d::Result<bool> {
        Ok(self.round.second_bank)
    }
}

// ---------------------------------------------------------------- Continue

/// `PacketProcessor`'s ContinueOption branch over the player's interpreter
/// (`interface_packets::continue_option`).
impl Live {
    pub fn continue_option(
        &mut self,
        p: &P,
        action: crate::world::interface_packets::Action,
    ) -> Result<(), String> {
        let owner = p.0.clone();
        let result = crate::world::interface_packets::continue_option(
            &mut super::buttons::Buttons { live: self },
            &owner,
            action,
        )
        .map_err(|e| format!("{e:?}"));
        self.inner.drain(p);
        if let Err(error) = &result {
            self.end_refused_dialogue(p, error);
        }
        result
    }
    /// The dead-end rule (docs/content-porting.md, "Dead ends"): a dialogue
    /// that reaches a named refusal (`content::REFUSED`) ends there with the
    /// original's own close, `DialogueInterpreter.close()` (the chatbox
    /// closed, the plugin finished), instead of leaving the chatbox open on
    /// its last screen. Nothing the refused call would have done happens;
    /// the caller still logs the refusal. Any other error is left alone.
    pub fn end_refused_dialogue(&mut self, p: &P, error: &str) {
        if !error.contains(crate::world::content::REFUSED) || !self.has_dialogue(p) {
            return;
        }
        if let Err(e) = self.close_dialogue_of(p) {
            self.inner
                .log_line(format!("closing the refused dialogue failed: {e:?}"));
        }
    }
    /// `player.getDialogueInterpreter().close()`.
    pub fn close_dialogue_of(&mut self, p: &P) -> d::Result<bool> {
        let interpreter = self.interpreter_of(p);
        let result = interpreter.close(self);
        self.inner.drain(p);
        result
    }
    /// `player.getDialogueInterpreter().getDialogue() != null`.
    pub fn has_dialogue(&mut self, p: &P) -> bool {
        self.interpreter_of(p).dialogue().is_some()
    }
}

// ---------------------------------------------------------------- input prompts

/// A `runscript` attribute's callback.
#[derive(Clone)]
pub enum Script {
    /// `BankUtils.transferX`'s captured lambda.
    Transfer(Arc<Transfer>),
    /// A callback a DSL stored (`sendInputDialogue`).
    Dsl(RunScript<Live>),
    /// The shops' Buy-X/Sell-X handler (`shop::run_amount`).
    Shop(crate::world::shops::shop::AmountScript),
    /// StockMarket's quantity and price handlers (`stock_market::run_input`).
    Ge(crate::world::grand_exchange::InputScript),
    /// A trade's Offer-X/Remove-X handler (`trade::plugin::run_amount`).
    Trade(crate::world::trade::AmountScript<NodeHandle>),
    /// CookingDialogue's amount handler (`cooking::AmountInput::run`).
    Cook(super::items::cooking::CookScript),
    /// SmeltingInterface's amount handler (`smelting::AmountInput::run`).
    Smelt(super::items::smelting::SmeltScript),
    /// SmithingInterface's amount handler (`smithing::AmountInput::run`).
    Smith(super::items::smithing::SmithScript),
    /// GlassCraftingListener's amount handler (`crafting_wares::glass_input`).
    Glass(super::items::crafting_wares::GlassScript),
    /// TanningInterface's amount handler (`crafting_tanning::input`).
    Tan(super::items::crafting_tanning::TanScript),
    /// JewelleryInterface's amount handler (`crafting_jewellery::input`).
    Jewellery(super::items::crafting_jewellery::JewelleryScript),
    /// SummoningCreationPlugin's Infuse-X / Transform-X handler
    /// (`summoning::creation::input`).
    Summoning(super::items::summoning::SummoningScript),
    /// BurdenInterfacePlugin's Store-X / Withdraw-X handler
    /// (super::familiars).
    Burden(super::familiars::BurdenScript),
    /// LeatherCraftInterface's and LeatherCraftDialogue's amount handlers
    /// (`crafting_leather::input`).
    Leather(super::items::crafting_leather::LeatherScript),
    /// SpinningInterface's amount handler (`crafting_stations::spin_input`).
    Spin(super::items::crafting_stations::SpinScript),
    /// SilverCraftingListener's amount handler
    /// (`crafting_stations::silver_input`).
    Silver(super::items::crafting_stations::SilverScript),
    /// ToolLeprechaunInterface's amount handlers (`farming::leprechaun::input`).
    Leprechaun(super::items::leprechaun::LeprechaunScript),
    /// TokenExchangeInterface's Buy-X handler (`rc_guild::exchange_input`).
    RcGuild(super::items::rc_guild::RcScript),
    Vinesweeper(super::items::vinesweeper::VsScript),
    /// BogrogPouchSwapper's Swap X handler (`summoning::bogrog::swap_input`),
    /// of its player, with the item.
    Bogrog(super::items::bogrog::BogrogScript),
    /// PortalDialogue's friend's name handler, of its player
    /// (`construction::town::friend`).
    Friend(NodeHandle),
}

struct Prompt<'a> {
    live: &'a mut Live,
}

fn ierror(e: impl std::fmt::Debug) -> input::Error {
    input::Error::Binding(format!("{e:?}"))
}
/// A prompt's answer as the crafting stations' handlers take it.
fn station_input(value: &Response) -> crate::world::crafting_stations::Input {
    use crate::world::crafting_stations::Input;
    match value {
        Response::Int(n) => Input::Int(*n),
        Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
    }
}
/// `Integer.parseInt`'s NumberFormatException keeps its kind.
fn station_error(e: crate::world::crafting_stations::Error) -> input::Error {
    match e {
        crate::world::crafting_stations::Error::Number => input::Error::Number,
        other => ierror(other),
    }
}

impl Prompt<'_> {
    fn p(&self, owner: &NodeHandle) -> input::Result<P> {
        self.live.talk_player(owner).map_err(ierror)
    }
}

impl input::Context for Prompt<'_> {
    type Value = Response;
    type Script = Script;
    type Interpreter = Interpreter<Live>;
    type Bank = crate::inventory::bank::Bank;

    fn script(&mut self, owner: &NodeHandle) -> input::Result<Option<Script>> {
        let p = self.p(owner)?;
        match self
            .live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .get("runscript")
        {
            None => Ok(None),
            Some(AttributeValue::Object(object)) => {
                if object.as_any().downcast_ref::<ScriptMark>().is_some() {
                    return self
                        .live
                        .round
                        .talk
                        .scripts
                        .get(&p.node())
                        .cloned()
                        .map(Some)
                        .ok_or(input::Error::Null);
                }
                if let Some(transfer) = object.as_any().downcast_ref::<Transfer>() {
                    return Ok(Some(Script::Transfer(Arc::new(transfer.clone()))));
                }
                Err(input::Error::Type)
            }
            Some(_) => Err(input::Error::Type),
        }
    }
    fn interaction_locked(&mut self, owner: &NodeHandle) -> input::Result<bool> {
        let state = &mut self.live.inner.state;
        state
            .locks(owner)
            .map_err(ierror)?
            .is_kind_locked(
                crate::world::action_locks::Kind::Interaction,
                state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(ierror)
    }
    fn input_type(&mut self, owner: &NodeHandle) -> input::Result<InputType> {
        let p = self.p(owner)?;
        match self
            .live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .get("input-type")
        {
            None => Ok(InputType::Numeric),
            Some(AttributeValue::Object(v)) => v
                .as_any()
                .downcast_ref::<InputType>()
                .copied()
                .ok_or(input::Error::Type),
            Some(_) => Err(input::Error::Type),
        }
    }
    fn parse_amount(&mut self, owner: &NodeHandle) -> input::Result<bool> {
        let p = self.p(owner)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .boolean("parseamount", false)
            .map_err(|_| input::Error::Type)
    }
    fn string(&mut self, value: &Response) -> input::Result<Vec<u16>> {
        Ok(match value {
            Response::Int(n) => n.to_string().encode_utf16().collect(),
            Response::Text(s) => s.clone(),
        })
    }
    fn invoke(&mut self, script: Script, value: Response) -> input::Result<()> {
        match script {
            Script::Transfer(transfer) => input::invoke_transfer(self, &transfer, &value),
            Script::Dsl(script) => script.invoke(self.live, value).map_err(|e| match e {
                d::Error::Number => input::Error::Number,
                d::Error::Cast => input::Error::Type,
                other => ierror(other),
            }),
            Script::Trade(script) => self
                .live
                .trade_amount(&script, &value)
                .map_err(|e| match e {
                    crate::world::trade::Error::Number => input::Error::Number,
                    crate::world::trade::Error::ClassCast => input::Error::Type,
                    other => ierror(other),
                }),
            Script::Cook(script) => {
                let value = match &value {
                    Response::Int(n) => crate::world::cooking::Input::Int(*n),
                    Response::Text(text) => {
                        crate::world::cooking::Input::Text(String::from_utf16_lossy(text))
                    }
                };
                self.live.cooking_amount(&script, &value).map_err(ierror)
            }
            Script::Smelt(script) => {
                let value = match &value {
                    Response::Int(n) => crate::world::smelting::Input::Int(*n),
                    Response::Text(text) => {
                        crate::world::smelting::Input::Text(String::from_utf16_lossy(text))
                    }
                };
                self.live.smelting_amount(&script, &value).map_err(ierror)
            }
            Script::Smith(script) => {
                let value = match &value {
                    Response::Int(n) => crate::world::smelting::Input::Int(*n),
                    Response::Text(text) => {
                        crate::world::smelting::Input::Text(String::from_utf16_lossy(text))
                    }
                };
                self.live.smithing_amount(&script, &value).map_err(ierror)
            }
            Script::Glass(script) => {
                // `Integer.parseInt(value.toString())`.
                let amount = match &value {
                    Response::Int(n) => *n,
                    Response::Text(text) => String::from_utf16_lossy(text)
                        .parse::<i32>()
                        .map_err(|_| input::Error::Number)?,
                };
                self.live.glass_amount(&script, amount).map_err(ierror)
            }
            Script::Tan(script) => {
                // `value as Int`: a text answer is no Int.
                let value = match &value {
                    Response::Int(n) => Some(*n),
                    Response::Text(_) => None,
                };
                self.live.tan_amount(&script, value).map_err(ierror)
            }
            Script::Jewellery(script) => {
                use crate::world::crafting_jewellery::Input;
                let value = match &value {
                    Response::Int(n) => Input::Int(*n),
                    Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
                };
                self.live.jewellery_amount(&script, &value).map_err(ierror)
            }
            Script::Summoning(script) => {
                use crate::world::summoning::creation::Input;
                let value = match &value {
                    Response::Int(n) => Input::Int(*n),
                    Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
                };
                self.live.summoning_amount(&script, &value).map_err(ierror)
            }
            Script::Burden(script) => {
                use crate::world::summoning::creation::Input;
                let value = match &value {
                    Response::Int(n) => Input::Int(*n),
                    Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
                };
                self.live.burden_amount(&script, &value).map_err(ierror)
            }
            Script::Leprechaun(script) => {
                use crate::world::farming::leprechaun::Input;
                let value = match &value {
                    Response::Int(n) => Input::Int(*n),
                    Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
                };
                self.live
                    .leprechaun_amount(&script, &value)
                    .map_err(|e| match e {
                        crate::world::farming::Error::Cast => input::Error::Type,
                        other => ierror(other),
                    })
            }
            Script::RcGuild(script) => {
                // The handler's `value as Int`.
                let value = match &value {
                    Response::Int(n) => Some(*n),
                    Response::Text(_) => None,
                };
                self.live
                    .rc_guild_amount(&script, value)
                    .map_err(|e| match e {
                        crate::world::rc_guild::Error::Cast => input::Error::Type,
                        other => ierror(other),
                    })
            }
            Script::Bogrog(script) => {
                use crate::world::summoning::bogrog::Input;
                let value = match &value {
                    Response::Int(n) => Input::Int(*n),
                    Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
                };
                self.live
                    .bogrog_amount(&script, &value)
                    .map_err(|e| match e {
                        crate::world::summoning::bogrog::Error::ClassCast => input::Error::Type,
                        other => ierror(other),
                    })
            }
            Script::Vinesweeper(script) => {
                // The lambdas' `value as Int` / `amount: Int`.
                let value = match &value {
                    Response::Int(n) => Some(*n),
                    Response::Text(_) => None,
                };
                self.live
                    .vinesweeper_amount(&script, value)
                    .map_err(|e| match e {
                        crate::world::vinesweeper::Error::Cast => input::Error::Type,
                        other => ierror(other),
                    })
            }
            Script::Friend(owner) => {
                // The handler's `(String) value`.
                let name = match &value {
                    Response::Int(n) => n.to_string(),
                    Response::Text(text) => String::from_utf16_lossy(text),
                };
                let p = self.p(&owner)?;
                let result = self.live.portal_friend(&p, &name).map_err(ierror);
                self.live.inner.drain(&p);
                result
            }
            Script::Leather(script) => {
                use crate::world::crafting_leather::Input;
                let value = match &value {
                    Response::Int(n) => Input::Int(*n),
                    Response::Text(text) => Input::Text(String::from_utf16_lossy(text)),
                };
                self.live.leather_amount(&script, &value).map_err(ierror)
            }
            Script::Spin(script) => {
                let value = station_input(&value);
                self.live
                    .spin_amount(&script, &value)
                    .map_err(station_error)
            }
            Script::Silver(script) => {
                let value = station_input(&value);
                self.live
                    .silver_amount(&script, &value)
                    .map_err(station_error)
            }
            Script::Ge(script) => self.live.ge_input(&script, &value).map_err(|e| match e {
                crate::world::grand_exchange::Error::Number => input::Error::Number,
                crate::world::grand_exchange::Error::ClassCast => input::Error::Type,
                other => ierror(other),
            }),
            Script::Shop(script) => self
                .live
                .shop_call(None, |host| {
                    crate::world::shops::shop::run_amount(host, &script, &value)
                })
                .map_err(|e| match e {
                    crate::world::shops::Error::Number => input::Error::Number,
                    crate::world::shops::Error::ClassCast => input::Error::Type,
                    other => ierror(other),
                }),
        }
    }
    fn dialogue(&mut self, owner: &NodeHandle, text: Vec<u16>) -> input::Result<()> {
        let p = self.p(owner)?;
        let interpreter = self.live.interpreter_of(&p);
        interpreter
            .send_dialogue(self.live, Some(&d::line(&text)))
            .map(|_| ())
            .map_err(ierror)
    }
    fn remove(&mut self, owner: &NodeHandle, key: &str) -> input::Result<()> {
        let p = self.p(owner)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .remove(key);
        if key == "runscript" {
            self.live.round.talk.scripts.remove(&p.node());
        }
        Ok(())
    }
    fn set_parse_amount(&mut self, owner: &NodeHandle, value: bool) -> input::Result<()> {
        let p = self.p(owner)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .set_boolean("parseamount", value);
        Ok(())
    }
    fn interpreter(&mut self, owner: &NodeHandle) -> input::Result<Interpreter<Live>> {
        let p = self.p(owner)?;
        Ok(self.live.interpreter_of(&p))
    }
    fn send_input(
        &mut self,
        d: Interpreter<Live>,
        string: bool,
        prompt: Vec<u16>,
    ) -> input::Result<()> {
        d.send_input(self.live, string, vec![ScriptValue::Text(prompt)])
            .map_err(ierror)
    }
    fn send_long(&mut self, d: Interpreter<Live>, prompt: Vec<u16>) -> input::Result<()> {
        d.send_long_input(self.live, vec![ScriptValue::Text(prompt)])
            .map_err(ierror)
    }
    fn send_message(&mut self, d: Interpreter<Live>, prompt: Vec<u16>) -> input::Result<()> {
        d.send_message_input(self.live, Some(prompt))
            .map_err(ierror)
    }
    fn set_script(&mut self, owner: &NodeHandle, script: Script) -> input::Result<()> {
        let p = self.p(owner)?;
        let value = match script {
            Script::Transfer(transfer) => AttributeValue::Object(transfer),
            other => {
                self.live.round.talk.scripts.insert(p.node(), other);
                AttributeValue::Object(Arc::new(ScriptMark))
            }
        };
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .set_value("runscript", Some(value));
        Ok(())
    }
    fn set_type(&mut self, owner: &NodeHandle, kind: InputType) -> input::Result<()> {
        let p = self.p(owner)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .set_value("input-type", Some(AttributeValue::Object(Arc::new(kind))));
        Ok(())
    }
    fn make_transfer(&mut self, transfer: Transfer) -> input::Result<Script> {
        self.p(&transfer.player)?;
        // The deposit box's after body is the only one installed
        // (super::banks::DepositRefresh).
        if transfer
            .after
            .as_ref()
            .is_some_and(|a| a.value::<super::banks::DepositRefresh>().is_none())
        {
            return Err(input::Error::Binding(
                "not ported in the live world: a transfer's after callback".into(),
            ));
        }
        Ok(Script::Transfer(Arc::new(transfer)))
    }
    fn bank(&mut self, owner: &NodeHandle) -> input::Result<crate::inventory::bank::Bank> {
        let p = self.p(owner)?;
        Ok(self.live.inner.canonical(&p).player.bank())
    }
    fn take(
        &mut self,
        bank: crate::inventory::bank::Bank,
        slot: i32,
        amount: i32,
    ) -> input::Result<()> {
        let owner = bank.owner().ok_or(input::Error::Null)?;
        let p = self.p(&owner)?;
        self.live.bank_take(&p, &bank, slot, amount).map_err(ierror)
    }
    fn deposit(
        &mut self,
        bank: crate::inventory::bank::Bank,
        slot: i32,
        amount: i32,
    ) -> input::Result<()> {
        let owner = bank.owner().ok_or(input::Error::Null)?;
        let p = self.p(&owner)?;
        self.live
            .bank_deposit(&p, &bank, slot, amount)
            .map_err(ierror)
    }
    fn last_amount(
        &mut self,
        bank: crate::inventory::bank::Bank,
        amount: i32,
    ) -> input::Result<()> {
        let owner = bank.owner().ok_or(input::Error::Null)?;
        let p = self.p(&owner)?;
        self.live
            .bank_last_amount(&p, &bank, amount)
            .map_err(ierror)
    }
    fn after(&mut self, after: crate::world::component_objects::Plugin) -> input::Result<()> {
        // { player.bank.refreshDepositBoxInterface() } with its captured
        // player (super::banks).
        let Some(refresh) = after.value::<super::banks::DepositRefresh>() else {
            return Err(input::Error::Binding(
                "not ported in the live world: a transfer's after callback".into(),
            ));
        };
        let p = self.p(&refresh.0)?;
        self.live.deposit_refresh(&p).map_err(input::Error::Binding)
    }
}

impl Live {
    /// The InputPromptResponse branch (`RunScript.processInput` through
    /// `input_prompt::receive`).
    pub fn input_response(&mut self, p: &P, value: Response) -> Result<(), String> {
        let owner = p.0.clone();
        let result = input::receive(&mut Prompt { live: self }, &owner, value);
        self.inner.drain(p);
        result.map_err(|e| format!("{e:?}"))
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of a
    /// shop's Buy-X or Sell-X.
    pub fn shop_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: crate::world::shops::shop::AmountScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Amount,
            utf16(prompt),
            Script::Shop(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, type, prompt, handler)` of StockMarket's
    /// quantity (170) and price (185) buttons.
    pub fn ge_prompt(
        &mut self,
        p: &P,
        kind: InputType,
        prompt: &str,
        script: crate::world::grand_exchange::InputScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            kind,
            utf16(prompt),
            Script::Ge(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of
    /// CookingDialogue's Cook-X.
    pub fn cook_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::cooking::CookScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Cook(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of
    /// SmeltingInterface's Smelt-X.
    pub fn smelt_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::smelting::SmeltScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Smelt(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of
    /// SmithingInterface's Make-X.
    pub fn smith_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::smithing::SmithScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Smith(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, InputType.AMOUNT, prompt, handler)` of
    /// GlassCraftingListener's Make-X.
    pub fn glass_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::crafting_wares::GlassScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Amount,
            utf16(prompt),
            Script::Glass(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of
    /// TanningInterface's Make-X.
    pub fn tan_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::crafting_tanning::TanScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Tan(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, false, prompt, handler)` of
    /// PortalDialogue's "Go to a friend's house" (STRING_SHORT).
    pub fn friend_prompt(&mut self, p: &P, prompt: &str) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Short,
            utf16(prompt),
            Script::Friend(owner.clone()),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, InputType.AMOUNT, prompt, handler)` of
    /// TokenExchangeInterface's Buy-X.
    pub fn rc_guild_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::rc_guild::RcScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Amount,
            utf16(prompt),
            Script::RcGuild(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, InputType.AMOUNT, prompt, handler)` of
    /// BogrogPouchSwapper's Swap X.
    pub fn bogrog_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::bogrog::BogrogScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Amount,
            utf16(prompt),
            Script::Bogrog(script),
        );
        self.inner.drain(p);
        result
    }
    /// Vinesweeper's amount prompts. Blinkin's roots (`first`):
    /// `sendInputDialogue(player, InputType.AMOUNT, first, handler)`, then
    /// `dialogueInterpreter.sendInput(false, "Enter the amount:")`. The
    /// reward shop's Buy-X: `setAttribute("runscript", handler)`, then the
    /// same `sendInput`.
    pub fn vinesweeper_prompt(
        &mut self,
        p: &P,
        first: Option<&str>,
        script: super::items::vinesweeper::VsScript,
    ) -> input::Result<()> {
        use input::Context as _;
        let owner = p.0.clone();
        let mut prompt = Prompt { live: self };
        let result = (|| {
            let script = Script::Vinesweeper(script);
            match first {
                Some(text) => {
                    input::send(&mut prompt, &owner, InputType::Amount, utf16(text), script)?
                }
                None => prompt.set_script(&owner, script)?,
            }
            let interpreter = prompt.interpreter(&owner)?;
            prompt.send_input(interpreter, false, utf16("Enter the amount:"))
        })();
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true or InputType.AMOUNT, prompt,
    /// handler)` of ToolLeprechaunInterface's stacked deposits and
    /// withdrawals.
    pub fn leprechaun_prompt(
        &mut self,
        p: &P,
        numeric: bool,
        prompt: &str,
        script: super::items::leprechaun::LeprechaunScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let kind = if numeric {
            InputType::Numeric
        } else {
            InputType::Amount
        };
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            kind,
            utf16(prompt),
            Script::Leprechaun(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true or InputType.AMOUNT, prompt,
    /// handler)` of LeatherCraftInterface's and LeatherCraftDialogue's
    /// Make-X.
    pub fn leather_prompt(
        &mut self,
        p: &P,
        numeric: bool,
        prompt: &str,
        script: super::items::crafting_leather::LeatherScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let kind = if numeric {
            InputType::Numeric
        } else {
            InputType::Amount
        };
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            kind,
            utf16(prompt),
            Script::Leather(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of
    /// JewelleryInterface's Make-X.
    pub fn jewellery_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::crafting_jewellery::JewelleryScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Jewellery(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, true, prompt, handler)` of
    /// SummoningCreationPlugin's Infuse-X and Transform-X.
    pub fn summoning_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::summoning::SummoningScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Summoning(script),
        );
        self.inner.drain(p);
        result
    }
    /// BurdenInterfacePlugin's Store-X and Withdraw-X.
    pub fn burden_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::familiars::BurdenScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Burden(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(p, true, prompt, handler)` of SpinningInterface's
    /// Make-X.
    pub fn spin_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::crafting_stations::SpinScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Numeric,
            utf16(prompt),
            Script::Spin(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, InputType.AMOUNT, prompt, handler)` of
    /// SilverCraftingListener's Make-X.
    pub fn silver_prompt(
        &mut self,
        p: &P,
        prompt: &str,
        script: super::items::crafting_stations::SilverScript,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            InputType::Amount,
            utf16(prompt),
            Script::Silver(script),
        );
        self.inner.drain(p);
        result
    }
    /// `sendInputDialogue(player, numeric, prompt, handler)` of a trade's
    /// Offer-X or Remove-X.
    pub fn trade_prompt(
        &mut self,
        p: &P,
        numeric: bool,
        prompt: &str,
        script: crate::world::trade::AmountScript<NodeHandle>,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let kind = if numeric {
            InputType::Numeric
        } else {
            InputType::Short
        };
        let result = input::send(
            &mut Prompt { live: self },
            &owner,
            kind,
            utf16(prompt),
            Script::Trade(script),
        );
        self.inner.drain(p);
        result
    }
    /// `BankUtils.transferX(player, slot, withdraw)`.
    /// `BankUtils.transferX(player, slot, withdraw, after)` with an after
    /// body (super::banks).
    pub fn transfer_x_after(
        &mut self,
        p: &P,
        slot: i32,
        withdraw: bool,
        after: Option<crate::world::component_objects::Plugin>,
    ) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::transfer_x(&mut Prompt { live: self }, &owner, slot, withdraw, after);
        self.inner.drain(p);
        result
    }
    pub fn transfer_x(&mut self, p: &P, slot: i32, withdraw: bool) -> input::Result<()> {
        let owner = p.0.clone();
        let result = input::transfer_x(&mut Prompt { live: self }, &owner, slot, withdraw, None);
        self.inner.drain(p);
        result
    }
}

// ---------------------------------------------------------------- the walk to an NPC

use super::items::Node as INode;
use super::round::{Pending, PendingArrival};
use crate::world::{
    interaction::{Approach, ApproachKind, OptionData},
    interaction_listeners::{self as listeners, Arrival, Function, FunctionKind, Kind as IntType},
    movement::{self, Movement},
    npc_classes::{
        self as nc,
        listeners::{Destination, Interaction},
    },
};

fn lerr(e: impl std::fmt::Debug) -> listeners::Error {
    listeners::Error::Binding(format!("{e:?}"))
}

impl Live {
    /// `InteractionListeners.run`'s `MovementPulse(player, node, flag,
    /// destOverride)`: a movement of the canonical state toward the node
    /// whose arrival is kept by a fresh option handle. A destination
    /// override is evaluated now, when the pulse is made (the original
    /// evaluates it at each path search). That is the original's answer only
    /// for an override that does not depend on where the target stands now:
    /// BankerNPC's (over NPCs that do not walk while talked to) and the
    /// ported listeners' (world/live/ported/listeners.rs: SawmillListener's
    /// fixed tile). An override that reads the target's position needs the
    /// per-search evaluation first (docs/content-porting.md, "The listener
    /// kit").
    pub fn listener_movement(
        &mut self,
        arrival: Arrival<INode, INode>,
        flag: Option<listeners::Flag>,
        dest: Option<Function>,
    ) -> listeners::Result<Movement> {
        let (player, target) = match &arrival {
            Arrival::Empty { player, target } | Arrival::On { player, target, .. } => {
                (player.clone(), target.clone())
            }
            Arrival::Use { player, with, .. } => (player.clone(), with.clone()),
        };
        let INode::Player(player) = player else {
            return Err(listeners::Error::Type);
        };
        let override_method = match dest {
            None => None,
            Some(function) => {
                // A ported listener's override (the listener kit) runs the
                // port's handler; the others are this world's own.
                let at = match function.value::<super::ported::listeners::PortedDest>() {
                    Some(ported) => {
                        let [x, y, z] = self.ported_dest(&ported, &player, &target)?;
                        Some(Location::new(x, y, z))
                    }
                    // DSListeners' setDest reads the player's tile
                    // (super::items::dragon_slayer).
                    None if function
                        .value::<super::items::dragon_slayer::DsListener>()
                        .is_some() =>
                    {
                        let INode::Npc(npc) = &target else {
                            return Err(listeners::Error::Type);
                        };
                        let [x, y, z] = self
                            .ds_listener_dest(&P(player.clone()), &P(npc.clone()))
                            .map_err(|e| listeners::Error::Binding(format!("{e:?}")))?;
                        Some(Location::new(x, y, z))
                    }
                    // PitfallListeners' setDest reads the player's side
                    // of the pit (super::items::pitfall).
                    None if function
                        .value::<super::items::pitfall::PitfallDestination>()
                        .is_some() =>
                    {
                        let INode::Scenery(pit) = &target else {
                            return Err(listeners::Error::Type);
                        };
                        let [x, y, z] = self
                            .pitfall_destination(player.node, pit)
                            .map_err(|e| listeners::Error::Binding(format!("{e:?}")))?;
                        Some(Location::new(x, y, z))
                    }
                    None => match function.value::<super::items::agility::ListenerFn>() {
                        // StileShortcut's override (super::items::agility).
                        Some(_) => {
                            let INode::Scenery(object) = &target else {
                                return Err(listeners::Error::Type);
                            };
                            let [x, y, z] = self
                                .agility_listener_dest(&P(player.clone()), object)
                                .map_err(lerr)?;
                            Some(Location::new(x, y, z))
                        }
                        // CanoeListener's overrides: the station's tile
                        // (super::items::agility::canoe).
                        None if function
                            .value::<super::items::agility::canoe::CanoeDest>()
                            .is_some() =>
                        {
                            let INode::Scenery(object) = &target else {
                                return Err(listeners::Error::Type);
                            };
                            let dest = *function
                                .value::<super::items::agility::canoe::CanoeDest>()
                                .ok_or(listeners::Error::Type)?;
                            let [x, y, z] = self.canoe_dest(&dest, object).map_err(lerr)?;
                            Some(Location::new(x, y, z))
                        }
                        None if function
                            .value::<super::items::agility::werewolf::WerewolfFn>()
                            .is_some() =>
                        {
                            // The stepping stones' override
                            // (super::items::agility::werewolf).
                            let INode::Scenery(object) = &target else {
                                return Err(listeners::Error::Type);
                            };
                            let [x, y, z] = self.werewolf_dest(object).map_err(lerr)?;
                            Some(Location::new(x, y, z))
                        }
                        None => self.listener_destination(&function, &target)?,
                    },
                };
                let approaches = &mut self.walk.approaches;
                approaches.next_token = approaches.next_token.wrapping_add(1);
                let token = approaches.next_token;
                if let Some(old) = approaches.player_tokens.insert(player.node, token) {
                    approaches.destinations.remove(&old);
                }
                approaches.destinations.insert(token, (function, at));
                Some(token)
            }
        };
        let flag = flag.map(|f| match f {
            listeners::Flag::Entity => movement::Flag::Entity,
            listeners::Flag::Item => movement::Flag::Item,
            listeners::Flag::Object => movement::Flag::Object,
        });
        self.approach_movement(
            player,
            &target,
            flag,
            override_method,
            Pending::Listener(arrival),
        )
    }
    /// A `MovementPulse(player, node[, flag, destOverride])` toward an NPC,
    /// a player or a scene object whose arrival body is `pending`: a
    /// movement of the canonical state whose arrival is kept by a fresh
    /// option handle ([`super::round::Approaches`]).
    pub fn approach_movement(
        &mut self,
        player: crate::world::player_walk::NodeHandle,
        target: &INode,
        flag: Option<movement::Flag>,
        override_method: Option<usize>,
        pending: Pending,
    ) -> listeners::Result<Movement> {
        let (target_node, lease) = match target {
            INode::Npc(h) | INode::Player(h) => (h.node, None),
            // A scene object's node in the canonical state (the one its
            // options walk to); the lease keeps it until the arrival.
            INode::Scenery(object) => {
                let lease = self
                    .inner
                    .state
                    .scenery_target(object.clone())
                    .map_err(lerr)?;
                (lease.node, Some(lease))
            }
            // A ground item's node in the canonical state (the one its
            // options walk to); the lease keeps it until the arrival.
            INode::Ground(item) => {
                let lease = self
                    .inner
                    .state
                    .ground_target(item.clone(), &self.walk.ground.spawns)
                    .map_err(lerr)?;
                (lease.node, Some(lease))
            }
            _ => {
                return Err(listeners::Error::Binding(
                    "not ported in the live world: a content listener's walk to an inventory item"
                        .into(),
                ));
            }
        };
        let option = Shared::new(OptionData::new(None, -1));
        let approaches = &mut self.walk.approaches;
        approaches.arrivals.retain(|a| a.player != player.node);
        approaches.arrivals.push(PendingArrival {
            option: option.clone(),
            player: player.node,
            pending,
            lease,
        });
        let approach = Approach {
            player: player.node,
            target: Some(target_node),
            option: Some(option),
            kind: ApproachKind::Option,
        };
        self.with_walk(|world| world.listener_motion(approach, flag, override_method))
            .map_err(lerr)
    }
    /// `pulseManager.run(pulse)` of a content listener's movement.
    pub fn run_listener_movement(&mut self, pulse: Movement) -> listeners::Result<()> {
        let node = pulse.mover().ok_or(listeners::Error::Null)?;
        self.with_walk(|world| world.run_motion(node, pulse))
            .map_err(lerr)
    }
    /// A destination override (`setDest`) with the node.
    fn listener_destination(
        &mut self,
        function: &Function,
        target: &INode,
    ) -> listeners::Result<Option<Location>> {
        if function
            .value::<super::shopping::ShopDestination>()
            .is_some()
        {
            let INode::Npc(npc) = target else {
                return Err(listeners::Error::Type);
            };
            let [x, y, z] = self.shop_destination(&P(npc.clone())).map_err(lerr)?;
            return Ok(Some(Location::new(x, y, z)));
        }
        // PlagueCityListeners' setDest (super::plague_city).
        if let Some(lambda) = function.value::<super::plague_city::PcLambda>() {
            let INode::Scenery(object) = target else {
                return Err(listeners::Error::Type);
            };
            return Live::plague_city_destination(lambda.0, object)
                .map(Some)
                .map_err(listeners::Error::Binding);
        }
        // TreeGnomeVillageListeners' setDest (super::tree_gnome_village).
        if let Some(dest) = function.value::<super::tree_gnome_village::TgvDest>() {
            let [x, y, z] = dest.0;
            return Ok(Some(Location::new(x, y, z)));
        }
        // WaterfallListeners' setDest (super::waterfall_quest).
        if let Some(dest) = function.value::<super::waterfall_quest::WaterfallDest>() {
            let [x, y, z] = dest.0;
            return Ok(Some(Location::new(x, y, z)));
        }
        // BlastFurnaceListeners' setDest (super::items::blast_furnace).
        if let Some(dest) = function.value::<super::items::blast_furnace::BlastDest>() {
            let [x, y, z] = dest.0;
            return Ok(Some(Location::new(x, y, z)));
        }
        let Some(destination) = function.value::<Destination>() else {
            return Err(listeners::Error::Binding(
                "not ported in the live world: a destination override this world did not register"
                    .into(),
            ));
        };
        let INode::Npc(npc) = target else {
            return Err(listeners::Error::Type);
        };
        self.join_banker(npc.node).map_err(lerr)?;
        let npc = P(npc.clone());
        let at = nc::listeners::run_destination(
            &mut super::subclasses::Classes::new(self),
            *destination,
            Some(&npc),
        )
        .map_err(lerr)?;
        Ok(at.map(|[x, y, z]| Location::new(x, y, z)))
    }
    /// A content listener's movement arrived: `InteractionListeners`'
    /// arrival body (zone, face, the handler) with the whole world.
    pub fn listener_arrival(
        &mut self,
        option: &crate::world::interaction::OptionHandle,
    ) -> listeners::Result<()> {
        let Some(at) = self
            .walk
            .approaches
            .arrivals
            .iter()
            .position(|a| a.option.same(option))
        else {
            return Ok(());
        };
        let PendingArrival {
            player: node,
            pending,
            lease,
            ..
        } = self.walk.approaches.arrivals.remove(at);
        if let Some(token) = self.walk.approaches.player_tokens.remove(&node) {
            self.walk.approaches.destinations.remove(&token);
        }
        let result = match pending {
            Pending::Listener(arrival) => {
                listeners::arrival(&mut super::items::Ctx(self), arrival).map(|_| ())
            }
            // UseWithHandler's MovementPulse arrived: its pulse body.
            Pending::UseWith(body) => {
                crate::world::packet_handlers::use_with::pulse(&mut super::items::Ctx(self), &body)
                    .map(|_| ())
                    .map_err(lerr)
            }
            // AgilityHandler.walk's MovementPulse arrived: its pulse body.
            Pending::Agility(pulse) => self
                .agility_arrival(node, pulse)
                .map_err(|e| listeners::Error::Binding(format!("{e:?}"))),
            // GnomeStrongholdLadderListener's MovementPulse arrived.
            Pending::GnomeLadder(climb) => self
                .gnome_ladder_arrival(node, climb)
                .map_err(listeners::Error::Binding),
            // WildernessDitchPlugin's MovementPulse arrived.
            Pending::Ditch(ditch, handle) => self
                .ditch_arrival(node, ditch, handle)
                .map_err(listeners::Error::Binding),
        };
        drop(lease);
        if let Some(p) = self.player_of(node) {
            self.inner.drain(&p);
        }
        result
    }
    /// An NPC listener of NPCTalkListener or BankerNPC
    /// (`npc_classes::listeners::run_interaction`) with the live world as
    /// its host.
    pub fn npc_listener(
        &mut self,
        interaction: Interaction,
        player: &INode,
        node: &INode,
    ) -> listeners::Result<bool> {
        let (INode::Player(player), INode::Npc(npc)) = (player, node) else {
            return Err(listeners::Error::Type);
        };
        let (player, npc) = (P(player.clone()), P(npc.clone()));
        let result = nc::listeners::run_interaction(
            &mut super::subclasses::Classes::new(self),
            interaction,
            &player,
            Some(&npc),
        )
        .map_err(lerr);
        self.inner.drain(&player);
        result
    }

    /// The install round's start-up: BankInterface's listeners, the shared
    /// InterfaceListeners registry for `runOpen`, and the NPC listeners of
    /// NPCTalkListener and BankerNPC (`defineListeners` and
    /// `defineDestinationOverrides`, in the scan's order: BankerNPC first).
    pub fn install_round(&mut self) -> Result<(), String> {
        self.define_bank_interface()
            .map_err(|e| format!("BankInterface: {e:?}"))?;
        self.inner.interface_listeners = self.listeners.clone();
        let registry = self.item_actions.listeners.clone();
        let text = |s: &str| -> listeners::Text { s.encode_utf16().collect() };
        let texts = |o: &[&str]| -> Vec<listeners::Text> { o.iter().map(|s| text(s)).collect() };
        let on = |live: &mut Live, ids: Option<&[i32]>, options: &[&str], f: Interaction| {
            let function = Function::new(FunctionKind::On, f.class(), f);
            let options = texts(options);
            let kind = IntType::Npc.ordinal();
            match ids {
                Some(ids) => {
                    registry.add_ids(&super::items::Ctx(live), ids, kind, &options, function)
                }
                None => registry.add_generics(&super::items::Ctx(live), &options, kind, function),
            }
            .map_err(|e| format!("{e:?}"))
        };
        for name in crate::startup::scan::section("scan.contentInterfaces") {
            match nc::listeners::Listener::named(name) {
                Some(nc::listeners::Listener::Banker) => {
                    // BankerNPC(): its construction as an AbstractNPC
                    // prototype is not made (the class is not registered in
                    // this world's start-up).
                    self.inner
                        .not_ported
                        .skip("BankerNPC's prototype construction (the class is not registered)");
                    let ids = nc::Class::Banker.ids();
                    on(self, Some(ids), &["bank"], Interaction::Bank)?;
                    on(self, Some(ids), &["collect"], Interaction::Collect)?;
                    on(self, Some(ids), &["talk-to"], Interaction::BankerTalk)?;
                    let function = Function::new(
                        FunctionKind::Destination,
                        Destination::Banker.class(),
                        Destination::Banker,
                    );
                    registry
                        .add_destinations(
                            &super::items::Ctx(self),
                            IntType::Npc.ordinal(),
                            Some(ids),
                            &texts(&["bank", "collect", "talk-to"]),
                            function,
                        )
                        .map_err(|e| format!("{e:?}"))?;
                }
                Some(nc::listeners::Listener::Talk) => {
                    on(
                        self,
                        Some(&nc::talk::BARCRAWL_NPCS),
                        &["talk-to", "talk"],
                        Interaction::Barcrawl,
                    )?;
                    on(
                        self,
                        None,
                        &["talk-to", "talk", "talk to"],
                        Interaction::Talk,
                    )?;
                }
                None => {}
            }
        }
        // ConsumableListener.
        self.install_consumables()?;
        // TradeModule's components and TradeInterfacePlugin.
        self.install_trade();
        // Shops: defineInterfaceListeners, the NPC listeners, startup().
        self.install_shops()
    }

    /// A start-up banker as a `BankerNPC`, the first time it is interacted
    /// with. The start-up constructs the NPCs of `BankerNPC.NPC_IDS` as
    /// plain NPCs (it holds no region objects for the class's `init`); here
    /// the NPC gets the class and the booth part of `BankerNPC.init`
    /// (`findAdjacentBankBoothLocation` over the scene: the direction,
    /// `isWalks = false`, `facing_booth`), without repeating
    /// `super.init()`.
    pub fn join_banker(&mut self, node: usize) -> Result<(), String> {
        let ids = nc::Class::Banker.ids();
        match self.inner.npcs.rows.get_mut(&node) {
            Some(row) if row.class.is_none() && ids.contains(&row.id) => {
                row.class = Some(nc::Class::Banker.into());
            }
            _ => return Ok(()),
        }
        let npc = P(self
            .inner
            .state
            .retain_node(node)
            .map_err(|e| format!("{e:?}"))?);
        let mut host = super::subclasses::Classes::new(self);
        let booth = nc::banker::find_adjacent_bank_booth(&mut host, &npc)
            .map_err(|e| format!("BankerNPC.init: {e:?}"))?;
        if let Some((side, _)) = booth {
            nc::Host::set_direction(&mut host, &npc, Some(side)).map_err(|e| format!("{e:?}"))?;
            nc::Factory::set_walks(&mut host, &npc, false).map_err(|e| format!("{e:?}"))?;
            nc::Host::set_attribute(&mut host, &npc, "facing_booth", nc::Value::Bool(true))
                .map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }
}
/// Lines of one text, for the dialogue senders.
pub fn lines(texts: &[&str]) -> Lines {
    dsl::lines(&dsl::texts(texts))
}
