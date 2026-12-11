//! The skill-side item handlers in the live world (`world::skill_items`,
//! whose library has the JVM corpus `fixtures/skill-items`; this binding
//! has none): PickaxeRepairPlugin's and GraniteSplittingPlugin's
//! `UseWithHandler` registrations, reached through `UseWithHandler.run`'s
//! item-on-item pulse (super::use_with) and super::milking's
//! `use_handler_handle`; DragonShieldDialogue and GodswordDialogue as
//! dialogue plugins of the native interpreter (SmithingPlugin opens them by
//! key, super::smithing).
//!
//! Joined: the canonical inventory (`freeSlots`, `contains`,
//! `containItems`, `remove`, `add`, ContentAPI's `inInventory`, `removeItem`
//! and `addItem`), the packet dispatch's message, the synth sound, the
//! player's lock and animator, the experience (`addExperience`, `rewardXP`),
//! the dialogue interpreter's `sendDialogue` and the plugin's `end()`.
//! `SkillcapePerks.isActive` answers false by name (perks are not ported).
//! AmmoMouldOnFurnace's `onUseWith` (a steel bar on a furnace) runs over
//! the same host: the face, the quest stage (world::live::quests), the
//! dynamic level, ContentAPI's dialogue and message, the one-option skill
//! dialogue (`dialogue_dsl::skill`) and the anonymous Pulse on the player's
//! pulse manager (STANDARD, `submitIndividualPulse`).
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        action_locks,
        animation::{Animation, Priority},
        combat_pulse,
        dialogue::{self as d, NodeHandle, Plugin, PluginBody},
        dialogue_dsl::skill::{Handler, HandlerBody, SkillDialogue},
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::use_with::{Event, HandlerData, ITEM_TYPE, OBJECT_TYPE},
        skill_items::{
            Error, Host, Result, ammo, anvil, barb_spear, bolt_pouch, ecto, fruit, fur, ghost,
            godsword, granite, impjar, pickaxe, spirit_shield, usewith, withitem,
        },
    },
};
use rs09_protocol::game::updates;
use std::sync::Mutex;

/// The plugins' handler ids in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const PICKAXE_REPAIR_HANDLER: usize = 60;
pub const GRANITE_HANDLER: usize = 61;
/// EctoplasmFillPlugin's (defined by PhasmatysZone's `newInstance`).
pub const ECTOPLASM_HANDLER: usize = 62;
/// GodswordHiltAttachPlugin's.
pub const GODSWORD_HILT_HANDLER: usize = 63;
/// FirelighterPlugin's, LavaScalePlugin's and its AntifireMakePlugin's.
pub const FIRELIGHTER_HANDLER: usize = 64;
pub const LAVA_SCALE_HANDLER: usize = 65;
pub const ANTIFIRE_HANDLER: usize = 66;
/// ImpJarCreatePlugin's.
pub const IMP_JAR_HANDLER: usize = 67;

/// GodswordDismantlePlugin, the godswords' "option:dismantle" handler.
pub struct GodswordDismantle;
impl crate::definitions::option_handler::NativeOptionHandler for GodswordDismantle {}

/// A UseWithHandler plugin of `install_skill_items`: its class, name,
/// allowed nodes, keys, key type and handler id.
type PluginRow = (
    &'static str,
    &'static str,
    &'static [i32],
    &'static [i32],
    i32,
    usize,
);

/// AmmoMouldOnFurnace's `onUseWith` reference.
pub struct CannonballUse;
impl crate::world::component_objects::NativeObject for CannonballUse {}
/// The lambda's label.
pub const CANNONBALL_LAMBDA: &str =
    "content.global.handlers.item.withobject.AmmoMouldOnFurnace::cannonBallOnUseWithHandler";

/// The cannonball pulses running in this world, with their player.
#[derive(Default)]
pub struct SkillItemsWorld {
    pulses: Vec<(pulses::Handle, usize, ammo::CannonballPulse)>,
    /// BarbSpearPulse's.
    spears: Vec<(pulses::Handle, usize, barb_spear::SpearPulse)>,
    /// BoneGrinderListener's and EctoplasmFillPlugin's.
    ecto: Vec<(pulses::Handle, usize, EctoTask)>,
}

/// A running Ectofuntus pulse.
#[derive(Clone, Copy)]
enum EctoTask {
    Grinder(ecto::GrinderPulse),
    Ectoplasm(ecto::EctoplasmPulse),
    /// OilFishingRodListener's anonymous `Pulse()`s.
    Item(withitem::ItemPulse),
}

/// BoneGrinderListener's `on` lambdas: fill, wind, status, empty.
pub struct GrinderOn(pub u8);
impl crate::world::component_objects::NativeObject for GrinderOn {}
/// Its `onUseWith(SCENERY, LOADER, *boneIDs)` lambda.
pub struct GrinderUse;
impl crate::world::component_objects::NativeObject for GrinderUse {}
/// The lambdas' labels.
pub const GRINDER_LAMBDA: &str =
    "content.region.morytania.phas.handlers.BoneGrinderListener::defineListeners";

/// SpiritShieldBlessListener's two `onUseWith` references (the altar's,
/// the anvil's).
pub struct ShieldBless;
impl crate::world::component_objects::NativeObject for ShieldBless {}
pub struct SigilAttach;
impl crate::world::component_objects::NativeObject for SigilAttach {}
const SHIELD_LAMBDA: &str =
    "content.global.handlers.item.withobject.SpiritShieldBlessListener::defineListeners";

/// The sigil lambda's `addDialogueAction` body, with its `used`.
struct SigilAction((i32, i32));
impl crate::world::dialogue::DialogueAction<Live> for SigilAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> crate::world::dialogue::Result<()> {
        use crate::world::dialogue::Error as D;
        let p = P(player.clone());
        let mut host = ItemHost {
            live,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = spirit_shield::attach_action(&mut host, self.0, button);
        host.live.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => D::Null,
            Error::Cast => D::Cast,
            Error::Index => D::Index,
            Error::Binding(text) => D::Binding(text),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The `onUseWith(ITEM, ...)` lambdas of the withitem listeners
/// (world::skill_items::withitem), by which lambda.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WithItem {
    Calquat,
    Watermelon,
    HaySack,
    OilRod,
    Snail,
    Poison,
    Clean,
    /// FruitCuttingListener's.
    Fruit,
}
pub struct WithItemUse(pub WithItem);
impl crate::world::component_objects::NativeObject for WithItemUse {}

/// FruitCuttingDialogue as a DialogueFile of the native interpreter: its
/// fields, the stage the file keeps (never changed by the body).
struct FruitFile(fruit::Dialogue);
impl d::FileBody<Live> for FruitFile {
    fn class_name(&self) -> &str {
        fruit::DIALOGUE_CLASS
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &d::File<Live>,
        _component: i32,
        button: i32,
    ) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let stage = this.stage(host)?;
        let mut items = ItemHost {
            live: host,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = fruit::handle(&mut items, &self.0, stage, button);
        host.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => d::Error::Null,
            Error::Cast => d::Error::Cast,
            Error::Index => d::Error::Index,
            Error::Binding(text) => d::Error::Binding(text),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// BoltPouchListener's `on(BOLT_POUCH, ITEM, ...)` lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PouchOn {
    Open,
    Destroy,
}
impl crate::world::component_objects::NativeObject for PouchOn {}
/// Its `onUseWith(ITEM, BOLT_POUCH, *BOLT_POUCH_ALLOWED_ITEMS)` lambda.
pub struct PouchUse;
impl crate::world::component_objects::NativeObject for PouchUse {}
/// BoltPouchInterface's `onOpen(433)` and `on(433)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PouchInterface {
    Open,
    Button,
}
impl crate::world::component_objects::NativeObject for PouchInterface {}
/// FurClothingInterface on interface 477's definition
/// (`ComponentDefinition.put(477, plugin)`).
pub struct FurPlugin;
impl crate::world::component_objects::NativeObject for FurPlugin {}

/// The destroy lambda's `addDialogueAction` body, with the event's item.
struct PouchDestroyAction((i32, i32));
impl crate::world::dialogue::DialogueAction<Live> for PouchDestroyAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> crate::world::dialogue::Result<()> {
        use crate::world::dialogue::Error as D;
        let p = P(player.clone());
        let mut host = ItemHost {
            live,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = bolt_pouch::destroy_action(&mut host, self.0, button);
        host.live.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => D::Null,
            Error::Cast => D::Cast,
            Error::Index => D::Index,
            Error::Binding(text) => D::Binding(text),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// BarbSpearListener's `onUseWith` reference.
pub struct SpearUse;
impl crate::world::component_objects::NativeObject for SpearUse {}
/// The lambda's label.
pub const SPEAR_LAMBDA: &str = "content.global.skill.smithing.BarbSpearListener::defineListeners";

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `skill_items::Host` over the live world, for one player.
pub(super) struct ItemHost<'a> {
    pub(super) live: &'a mut Live,
    pub(super) p: P,
    /// The dialogue plugin being handled (its `end()`).
    pub(super) plugin: Option<Plugin<Live>>,
    /// The NPC of an NPC option handler (TokenCollectOption's).
    pub(super) npc: Option<P>,
    /// The event's items (the godsword plugins'), whose identity
    /// `replace(null, slot, false) == item` asks.
    pub(super) event: Vec<crate::inventory::item::Handle>,
}
impl ItemHost<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    /// A ContentAPI call of the ported library on this player.
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> crate::world::content_api::Result<T>,
    ) -> Result<T> {
        let live = &mut *self.live;
        let node = live.content_api_player(&self.p.0).map_err(fail)?;
        live.with_content_api(|h| f(h, &node)).map_err(fail)
    }
}
impl Host for ItemHost<'_> {
    fn free_slots(&mut self) -> Result<i32> {
        Ok(self
            .live
            .inner
            .canonical(&self.p)
            .player
            .inventory()
            .free_slots())
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        // `Player.sendMessage`: the packet dispatch's.
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // `playAudio(player, id)`: the synth sound, once, no delay.
        self.live
            .inner
            .queue_native(&self.p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn contain_items(&mut self, ids: &[i32]) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        let inventory = player.inventory();
        Ok(ids.iter().all(|&id| inventory.contains(id, 1)))
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `player.inventory.contains(id, amount)`.
        self.contains(id, amount)
    }
    fn remove_item(&mut self, id: i32) -> Result<bool> {
        // `player.inventory.remove(Item(id))`.
        self.remove(id, 1)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `player.inventory.add(Item(id, amount))`.
        self.add(id, amount)
    }
    fn reward_xp(&mut self, skill: i32, amount: f64) -> Result<()> {
        // `player.skills.addExperience(skill, amount)`.
        self.add_experience(skill, amount, None)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.player_lock(ticks)
    }
    fn animate(&mut self, id: i32, _forced: bool) -> Result<()> {
        self.player_animate(id)
    }
    fn player_lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn player_animate(&mut self, id: i32) -> Result<()> {
        self.live
            .entity_visualize(&self.p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn add_experience(&mut self, skill: i32, xp: f64, player_mod: Option<bool>) -> Result<()> {
        let added = combat_pulse::Host::add_experience(
            self.live,
            &self.p,
            skill,
            xp,
            player_mod.unwrap_or(false),
        );
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn perk_active(&mut self, _perk: &str) -> Result<bool> {
        // The only perk these handlers ask for is BAREFISTED_SMITHING.
        self.live.inner.not_ported.default_answer(
            "SkillcapePerks.isActive(BAREFISTED_SMITHING) (skillcape perks off: false)",
        );
        Ok(false)
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        let lines: Vec<Vec<u16>> = lines.iter().map(|l| l.encode_utf16().collect()).collect();
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter
            .send_dialogue(self.live, Some(&crate::world::dialogue_dsl::lines(&lines)))
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(&self.p);
        sent
    }
    fn face(&mut self, at: [i32; 3]) -> Result<()> {
        let p = self.p.clone();
        self.live.content_face_location(&p, at).map_err(fail)
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        // ContentAPI isQuestComplete (world::live::quests).
        let p = self.p.clone();
        self.live
            .inner
            .quest_call(&p, |h, me| {
                crate::world::quests::api::is_quest_complete(
                    h,
                    me,
                    crate::world::live::quests::ordinal(quest)?,
                )
            })
            .map_err(fail)
    }
    fn api_dialogue(&mut self, message: &str) -> Result<()> {
        let node = self.node();
        let sent = Everyday(Ctx(self.live)).dialogue(&node, message);
        self.live.inner.drain(&self.p);
        sent.map_err(fail)
    }
    fn api_message(&mut self, message: &str) -> Result<()> {
        let node = self.node();
        Everyday(Ctx(self.live))
            .message(&node, message)
            .map_err(fail)
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn remove_item_amount(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.remove(id, amount)
    }
    fn open_cannonball_dialogue(&mut self, used: ammo::Used) -> Result<()> {
        // openDialogue: `dialogueInterpreter.close()`, then `handler.open()`.
        let interpreter = self.live.interpreter_of(&self.p);
        interpreter.close(self.live).map_err(fail)?;
        let items = vec![Everyday(Ctx(self.live)).native(used.id, used.amount)];
        let handler = Handler::new(
            self.p.0.clone(),
            Some(SkillDialogue::OneOption),
            items,
            CannonballHandler { used },
        );
        let opened = handler.open(self.live);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn submit_cannonball(&mut self, pulse: ammo::CannonballPulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_cannonball_pulse(&p, pulse).map_err(fail)
    }
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.integer(key, default).map_err(|_| Error::Cast)
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_value(
            key,
            Some(crate::player::attributes::AttributeValue::Int(value)),
        );
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let name = item.read().name.clone();
        Ok(name)
    }
    fn open_spear_dialogue(&mut self, dialogue: barb_spear::Dialogue) -> Result<()> {
        // `object : SkillDialogueHandler(player, type, *itemObjects) {...}.open()`.
        let items = dialogue
            .items
            .iter()
            .map(|&id| Everyday(Ctx(self.live)).native(id, 1))
            .collect();
        let handler = Handler::new(
            self.p.0.clone(),
            Some(dialogue.kind),
            items,
            SpearHandler { dialogue },
        );
        let opened = handler.open(self.live);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        self.live
            .inner
            .text(&self.p, text, interface, child)
            .map_err(fail)
    }
    fn send_angle(
        &mut self,
        interface: i32,
        child: i32,
        zoom: i32,
        pitch: i32,
        yaw: i32,
    ) -> Result<()> {
        let p = self.p.clone();
        d::Host::send_angle_on_interface(self.live, p, interface, child, zoom, pitch, yaw)
            .map_err(fail)
    }
    fn close_interfaces(&mut self) -> Result<()> {
        // `player.interfaceManager.close()`.
        let p = self.p.clone();
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(fail)
    }
    fn run_spear_pulse(&mut self, pulse: barb_spear::SpearPulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_spear_pulse(&p, pulse).map_err(fail)
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(Animation::with(-1, 0, Some(Priority::High))),
                None,
            )
            .map_err(fail)
    }
    fn attribute_bool(&mut self, key: &str, default: bool) -> Result<bool> {
        match self.api(|h, p| {
            crate::world::content_api::state::get_attribute(
                h,
                p,
                key,
                crate::world::content_api::Value::Bool(default),
            )
        })? {
            crate::world::content_api::Value::Bool(v) => Ok(v),
            _ => Err(Error::Cast),
        }
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        self.api(|h, p| {
            crate::world::content_api::state::set_attribute(
                h,
                p,
                key,
                &crate::world::content_api::Value::Bool(value),
            )
        })
    }
    fn remove_attributes(&mut self, keys: &[&str]) -> Result<()> {
        self.api(|h, p| crate::world::content_api::state::remove_attributes(h, p, keys))
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn stop_walk(&mut self) -> Result<()> {
        self.live.walk_reset(&self.p).map_err(fail)
    }
    fn force_walk(&mut self, dest: [i32; 3], kind: &str) -> Result<()> {
        let p = self.p.clone();
        let [x, y, z] = dest;
        self.live
            .content_force_walk(&p, [x, y, z], kind)
            .map_err(fail)
    }
    fn run_grinder(&mut self, pulse: ecto::GrinderPulse, custom: bool) -> Result<()> {
        let p = self.p.clone();
        let kind = if custom {
            pulses::Kind::Custom1
        } else {
            pulses::Kind::Standard
        };
        self.live
            .run_ecto_pulse(&p, EctoTask::Grinder(pulse), Some(kind))
            .map_err(fail)
    }
    fn submit_world_grinder(&mut self, pulse: ecto::GrinderPulse) -> Result<()> {
        let p = self.p.clone();
        self.live
            .run_ecto_pulse(&p, EctoTask::Grinder(pulse), None)
            .map_err(fail)
    }
    fn run_ectoplasm(&mut self, pulse: ecto::EctoplasmPulse) -> Result<()> {
        let p = self.p.clone();
        self.live
            .run_ecto_pulse(&p, EctoTask::Ectoplasm(pulse), Some(pulses::Kind::Standard))
            .map_err(fail)
    }
    fn animate_delayed(&mut self, id: i32, delay: i32) -> Result<()> {
        let p = self.p.clone();
        self.live.animate_after_delay(&p, id, delay).map_err(fail)
    }
    fn inventory_ids(&mut self) -> Result<Vec<Option<i32>>> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player
            .inventory()
            .items()
            .read()
            .iter()
            .map(|slot| slot.as_ref().map(|item| item.read().id()))
            .collect())
    }
    fn remove_items(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let list: crate::inventory::container::Items = Shared::new(
            items
                .iter()
                .map(|&(id, amount)| Some(everyday.native(id, amount)))
                .collect(),
        );
        let removed = everyday
            .0
            .with_container(
                &node,
                crate::world::packet_handlers::Container::Inventory,
                |c, defs, ctx| c.remove_many(&list, defs, ctx),
            )
            .map_err(bind);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add_items(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let list: crate::inventory::container::Items = Shared::new(
            items
                .iter()
                .map(|&(id, amount)| Some(everyday.native(id, amount)))
                .collect(),
        );
        let added = everyday
            .0
            .with_container(
                &node,
                crate::world::packet_handlers::Container::Inventory,
                |c, defs, ctx| c.add_many(&list, defs, ctx),
            )
            .map_err(bind);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn replace_null_is(&mut self, item: godsword::EventItem) -> Result<bool> {
        let node = self.node();
        let event = self.event.iter().find(|h| {
            let h = h.read();
            (h.id(), h.amount(), h.index) == item
        });
        let event = event.cloned();
        let old = Ctx(self.live)
            .with_container(
                &node,
                crate::world::packet_handlers::Container::Inventory,
                |c, defs, ctx| c.replace(None, item.2, false, defs, ctx),
            )
            .map_err(bind);
        self.live.inner.drain(&self.p);
        let old = old.map_err(fail)?;
        Ok(match (old, event) {
            (Some(old), Some(event)) => old.same(&event),
            _ => false,
        })
    }
    fn update_inventory(&mut self) -> Result<()> {
        let node = self.node();
        let done = Ctx(self.live)
            .with_container(
                &node,
                crate::world::packet_handlers::Container::Inventory,
                |c, defs, ctx| c.update(None, defs, ctx),
            )
            .map_err(bind);
        self.live.inner.drain(&self.p);
        done.map_err(fail)
    }
    fn slot_id(&mut self, slot: i32) -> Result<i32> {
        let player = &self.live.inner.canonical(&self.p).player;
        let inventory = player.inventory();
        let items = inventory.items();
        let items = items.read();
        let slot = items.get(slot as usize).ok_or(Error::Index)?;
        Ok(slot.as_ref().map_or(0, |item| item.read().id()))
    }
    fn free_slot(&mut self) -> Result<i32> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().free_slot())
    }
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32> {
        Ok(crate::world::drop_tables::random::random_range(
            &mut self.live.inner.generators,
            a,
            b,
        ))
    }
    fn inventory_amount(&mut self, id: i32) -> Result<i32> {
        // Container.getAmount(item): the same count by id.
        self.amount_in_inventory(id)
    }
    fn get_varp(&mut self, id: i32) -> Result<i32> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::get_varp(ctx, owner, id)
            })
            .map_err(fail)
    }
    fn set_varp(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p.clone();
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varp(ctx, owner, id, value, save)
            })
            .map_err(fail);
        self.live.inner.drain(&p);
        set
    }
    fn replace_slot(&mut self, id: i32, slot: i32) -> Result<()> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, 1);
        let done = everyday
            .0
            .with_container(
                &node,
                crate::world::packet_handlers::Container::Inventory,
                |c, defs, ctx| c.replace(Some(&item), slot, true, defs, ctx),
            )
            .map_err(bind);
        self.live.inner.drain(&self.p);
        done.map(|_| ()).map_err(|_| Error::Index)
    }
    fn open_fruit_dialogue(&mut self, dialogue: fruit::Dialogue) -> Result<()> {
        // ContentAPI openDialogue: the interpreter's close, then
        // open(file), whose EmptyPlugin hands the file handle(0, -1).
        let interpreter = self.live.interpreter_of(&self.p);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(&self.p);
        closed.map_err(fail)?;
        let file = d::File::new(FruitFile(dialogue));
        let opened = interpreter.open_file(self.live, Some(&file), &[]);
        self.live.inner.drain(&self.p);
        opened.map(|_| ()).map_err(fail)
    }
    fn send_item_on_interface(
        &mut self,
        iface: i32,
        child: i32,
        item: i32,
        amount: i32,
    ) -> Result<()> {
        // `player.packetDispatch.sendItemOnInterface(item, amount, iface, child)`.
        let p = self.p.clone();
        d::Host::send_item_on_interface(self.live, p, item, amount, iface, child).map_err(fail)
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        let opened = self.api(|h, n| crate::world::content_api::ui::open_interface(h, n, id));
        self.live.inner.drain(&self.p);
        opened
    }
    fn get_varbit(&mut self, id: i32) -> Result<i32> {
        let p = self.p.clone();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::get_varbit(ctx, owner, id)
            })
            .map_err(fail)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p.clone();
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                crate::world::content_api::vars::set_varbit(ctx, owner, id, value, save)
            })
            .map_err(fail);
        self.live.inner.drain(&p);
        set
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.api(|h, p| crate::world::content_api::state::remove_attribute(h, p, key))
    }
    fn produce_ground_item(&mut self, id: i32, amount: i32) -> Result<()> {
        // produceGroundItem(player, id, amount, player.location):
        // GroundItemManager.create(Item(id, amount), location, player).
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?;
        let item = Everyday(Ctx(self.live)).native(id, amount);
        let made = self
            .live
            .ground_create(item, at, Some(self.p.0.clone()))
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(&self.p);
        made
    }
    fn equipped_ammo(&mut self) -> Result<Option<(i32, i32)>> {
        let p = self.p.clone();
        let item =
            super::super::equipment::with(
                self.live,
                &p,
                |c, _, _| Ok(c.get(bolt_pouch::AMMO_SLOT)),
            )
            .map_err(fail)?;
        Ok(item.map(|i| {
            let i = i.read();
            (i.id(), i.amount())
        }))
    }
    fn amount_in_equipment(&mut self, id: i32) -> Result<i32> {
        self.api(|h, p| crate::world::content_api::items::amount_in_equipment(h, p, id))
    }
    fn replace_equipment_slot(&mut self, slot: i32, id: i32, amount: i32) -> Result<()> {
        // replaceSlot(..., currentItem = null, EQUIPMENT): an id of 65535 or
        // an amount of 0 or less empties the slot, else replace(item, slot).
        let p = self.p.clone();
        let item = (id != 65535 && amount > 0).then(|| Everyday(Ctx(self.live)).native(id, amount));
        super::super::equipment::with(self.live, &p, |c, defs, ctx| {
            c.replace(item.as_ref(), slot, true, defs, ctx)
        })
        .map(|_| ())
        .map_err(fail)
    }
    fn log_error(&mut self, origin: &str, message: &str) -> Result<()> {
        // SystemLogger.processLogEntry(origin, Log.ERR, message): a line of
        // the world's log.
        self.live.inner.log_line(format!("{origin} Err {message}"));
        Ok(())
    }
    fn item_has_requirement(&mut self, id: i32) -> Result<bool> {
        let definition = self.live.inner.items.for_id(id);
        super::has_requirement(&mut self.live.inner, &self.p, &definition, true, true).map_err(fail)
    }
    fn unequip(&mut self, slot: i32, id: i32) -> Result<()> {
        let p = self.p.clone();
        let done = self.live.unequip(&p, slot, id).map_err(fail);
        self.live.inner.drain(&p);
        done
    }
    fn equip_add(&mut self, id: i32, amount: i32, slot: i32) -> Result<bool> {
        // Container.add(item, fire, preferredSlot) (EquipmentContainer does
        // not override this overload).
        let p = self.p.clone();
        let item = Everyday(Ctx(self.live)).native(id, amount);
        super::super::equipment::with(self.live, &p, |c, defs, ctx| {
            c.add(Some(&item), true, slot, defs, ctx)
        })
        .map_err(fail)
    }
    fn generate_items(
        &mut self,
        items: &[Option<(i32, i32)>],
        options: &[&str],
        iface: i32,
        child: i32,
        x: i32,
        y: i32,
        key: i32,
    ) -> Result<()> {
        // InterfaceContainer.generateItems over the world's interface
        // context (super::super::global_ui, as the deposit box's).
        use rs09_protocol::game::updates::WireItem;
        let wire = items
            .iter()
            .map(|i| i.map(|(id, amount)| WireItem { id, amount }))
            .collect::<Vec<_>>();
        let p = self.p.clone();
        super::super::global_ui::generate_wire_items(
            self.live,
            &p,
            items.len(),
            || Ok(wire),
            options,
            [iface, child, x, y, key],
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn finish_diary_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()> {
        let p = self.p.clone();
        let finished = super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            crate::world::player_managers::diary::finish_task(
                h,
                owner,
                owner,
                Some(diary as usize),
                level,
                index,
            )
        });
        self.live.inner.drain(&self.p);
        finished.map_err(fail)
    }
    fn send_destroy_item(&mut self, id: i32, _message: &str) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_destroy_item(self.live, id);
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(fail)
    }
    fn add_pouch_destroy_action(&mut self, item: (i32, i32)) -> Result<()> {
        // player.dialogueInterpreter.addAction(action).
        let action: crate::world::dialogue::Action<Live> =
            std::sync::Arc::new(PouchDestroyAction(item));
        self.live.interpreter_of(&self.p).add_action(Some(action));
        Ok(())
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        let node = self.node();
        let done = crate::world::global_items2::Host::add_item_or_drop(
            &mut Everyday(Ctx(self.live)),
            &node,
            id,
            amount,
        );
        self.live.inner.drain(&self.p);
        done.map_err(fail)
    }
    fn send_messages(&mut self, messages: &[&str]) -> Result<()> {
        for m in messages {
            self.live.inner.message(&self.p, m).map_err(fail)?;
        }
        Ok(())
    }
    fn ecto_charges(&mut self) -> Result<i32> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.saved.global.ecto_charges)
            .map_err(fail)
    }
    fn set_ecto_charges(&mut self, value: i32) -> Result<()> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.saved.global.ecto_charges = value)
            .map_err(fail)
    }
    fn has_level_dyn(&mut self, skill: i32, level: i32) -> Result<bool> {
        // `player.skills.getLevel(skill) >= level`.
        Ok(self.dyn_level(skill)? >= level)
    }
    fn send_dialogue_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        // player.dialogueInterpreter.sendOptions(title, *options).
        let lines = crate::world::dialogue::Lines::new(
            options
                .iter()
                .map(|o| Some(o.encode_utf16().collect()))
                .collect(),
        );
        let interpreter = self.live.interpreter_of(&self.p);
        let sent =
            interpreter.send_options(self.live, Some(title.encode_utf16().collect()), &lines);
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(fail)
    }
    fn add_sigil_action(&mut self, used: (i32, i32)) -> Result<()> {
        // player.dialogueInterpreter.addAction(action).
        let action: crate::world::dialogue::Action<Live> = std::sync::Arc::new(SigilAction(used));
        self.live.interpreter_of(&self.p).add_action(Some(action));
        Ok(())
    }
    fn send_item_dialogue(&mut self, item: i32, message: &str) -> Result<()> {
        let p = self.p.clone();
        let item = Everyday(Ctx(self.live)).native(item, 1);
        self.live
            .content_send_item_dialogue(&p, &item, message)
            .map_err(fail)
    }
    fn username(&mut self) -> Result<String> {
        Ok(self.live.inner.slot(&self.p).name.clone())
    }
    fn send_news(&mut self, message: &str) -> Result<()> {
        // Repository.sendNews(message, 12, "CC6600").
        let repository = self.live.repository.clone();
        repository
            .send_news(self.live, message, 12, "CC6600", false)
            .map_err(fail)
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = Everyday(Ctx(self.live)).native(id, amount);
        let inventory = self.live.inner.canonical(&self.p).player.inventory();
        inventory.has_space_for(Some(&item)).map_err(fail)
    }
    fn plane(&mut self) -> Result<i32> {
        self.live
            .cloc(&self.p)
            .map(|l| l.coordinates()[2])
            .ok_or(Error::Null)
    }
    fn disciple_npc(&mut self, lines: &[&str]) -> Result<()> {
        use crate::world::{content::java_plugin, dialogue::FacialExpression};
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        // `npc.getId() > 8591 ? OLD_NORMAL : FRIENDLY`: 1686 is FRIENDLY.
        let expression = FacialExpression::Friendly;
        let lines = java_plugin::lines(lines);
        let sent = if plugin.npc().is_some() {
            java_plugin::npc(self.live, &plugin, Some(expression), &lines)
        } else {
            // `interpreter.sendDialogues(getIds()[0], expression, ...)`.
            let interpreter = plugin.interpreter().ok_or(Error::Null)?;
            interpreter
                .send_dialogues(
                    self.live,
                    ghost::NPC,
                    FacialExpression::or_unset(Some(expression)),
                    false,
                    &lines,
                )
                .map(|_| ())
        };
        self.live.inner.drain(&self.p);
        sent.map_err(fail)
    }
    fn disciple_player(&mut self, lines: &[&str]) -> Result<()> {
        use crate::world::content::java_plugin;
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        let sent = java_plugin::player(self.live, &plugin, None, &java_plugin::lines(lines));
        self.live.inner.drain(&self.p);
        sent.map_err(fail)
    }
    fn stat_level(&mut self, skill: i32) -> Result<i32> {
        // ContentAPI getStatLevel: `skills.getStaticLevel(skill)`.
        let levels = self
            .live
            .inner
            .with_profile(&self.p, |profile| profile.skills.static_levels)
            .map_err(fail)?;
        levels.get(skill as usize).copied().ok_or(Error::Index)
    }
    fn animator_animate(&mut self, id: i32) -> Result<()> {
        // `player.animator.animate(Animation(id))` is `player.animate`.
        self.player_animate(id)
    }
    fn run_item_pulse(&mut self, pulse: withitem::ItemPulse) -> Result<()> {
        let p = self.p.clone();
        self.live
            .run_ecto_pulse(&p, EctoTask::Item(pulse), Some(pulses::Kind::Standard))
            .map_err(fail)
    }
    fn open_disciple_collect(&mut self) -> Result<()> {
        // `player.getDialogueInterpreter().open(1686, node.asNpc(), true)`.
        let npc = self.npc.clone().ok_or(Error::Null)?;
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(
            self.live,
            ghost::NPC,
            &[d::Arg::Npc(npc), d::Arg::Bool(true)],
        );
        self.live.inner.drain(&self.p);
        opened.map(|_| ()).map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        let ended = plugin.end(self.live).map_err(fail);
        self.live.inner.drain(&self.p);
        ended
    }
}

fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Cast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(text) => d::Error::Binding(text),
    }
}

/// `open`'s `Object...` as boxed integers: an Integer is itself, a null
/// `None`; anything else fails the `(int)` cast.
fn int_args(args: &[d::Arg<Live>]) -> Vec<std::result::Result<Option<i32>, d::Error>> {
    args.iter()
        .map(|a| match a {
            d::Arg::Int(n) => Ok(Some(*n)),
            d::Arg::Null => Ok(None),
            _ => Err(d::Error::Cast),
        })
        .collect()
}

/// AmmoMouldOnFurnace's anonymous SkillDialogueHandler: the used item.
struct CannonballHandler {
    used: ammo::Used,
}
impl CannonballHandler {
    fn host<'a>(live: &'a mut Live, player: &NodeHandle) -> d::Result<ItemHost<'a>> {
        if !live.inner.players.contains_key(&player.node) {
            return Err(d::Error::Cast);
        }
        Ok(ItemHost {
            live,
            p: P(player.clone()),
            plugin: None,
            npc: None,
            event: Vec::new(),
        })
    }
}
impl HandlerBody<Live> for CannonballHandler {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        _index: i32,
    ) -> d::Result<()> {
        let mut items = Self::host(host, handler.player())?;
        ammo::create(&mut items, self.used, amount).map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, _index: i32) -> d::Result<i32> {
        let mut items = Self::host(host, handler.player())?;
        ammo::get_all(&mut items, self.used).map_err(dialogue_error)
    }
}

/// BarbSpearListener's anonymous SkillDialogueHandler.
struct SpearHandler {
    dialogue: barb_spear::Dialogue,
}
impl HandlerBody<Live> for SpearHandler {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        index: i32,
    ) -> d::Result<()> {
        let mut items = CannonballHandler::host(host, handler.player())?;
        barb_spear::create(&mut items, &self.dialogue, amount, index).map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, _index: i32) -> d::Result<i32> {
        let mut items = CannonballHandler::host(host, handler.player())?;
        barb_spear::get_all(&mut items, &self.dialogue).map_err(dialogue_error)
    }
    fn get_name(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        item: &crate::inventory::item::Handle,
    ) -> d::Result<d::Text> {
        let name = item.read().name.clone();
        // A null name fails in aOrAn before super.getName runs.
        name.as_ref().ok_or(d::Error::Null)?;
        let base = String::from_utf16_lossy(&handler.base_get_name(host, item)?);
        let named = barb_spear::get_name(name.as_deref(), &base).map_err(dialogue_error)?;
        Ok(d::text(&named))
    }
}

/// DragonShieldDialogue or GodswordDialogue: the godsword's `used` field
/// is the body's.
pub struct AnvilDialogue {
    godsword: bool,
    used: Mutex<i32>,
}
impl AnvilDialogue {
    fn new(godsword: bool) -> Self {
        Self {
            godsword,
            used: Mutex::new(0),
        }
    }
    fn host<'a>(live: &'a mut Live, this: &Plugin<Live>) -> d::Result<ItemHost<'a>> {
        let player = this.player().ok_or(d::Error::Null)?;
        Ok(ItemHost {
            live,
            p: P(player),
            plugin: Some(this.clone()),
            npc: None,
            event: Vec::new(),
        })
    }
    fn used(&self) -> std::sync::MutexGuard<'_, i32> {
        self.used.lock().unwrap_or_else(|e| e.into_inner())
    }
}
impl PluginBody<Live> for AnvilDialogue {
    fn class_name(&self) -> &str {
        if self.godsword {
            "GodswordDialogue"
        } else {
            "DragonShieldDialogue"
        }
    }
    fn ids(&self, _host: &mut Live, _this: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![if self.godsword {
            anvil::GODSWORD_KEY
        } else {
            anvil::SHIELD_KEY
        }])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _this: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, AnvilDialogue::new(self.godsword)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[d::Arg<Live>]) -> d::Result<bool> {
        // The arguments are cast as the body reads them: `args[0]` only.
        let args = int_args(args);
        let first: Vec<Option<i32>> = match args.first() {
            Some(Ok(v)) => vec![*v],
            Some(Err(e)) => return Err(e.clone()),
            None => Vec::new(),
        };
        let mut items = Self::host(host, this)?;
        let p = items.p.clone();
        let result = if self.godsword {
            let mut used = *self.used();
            let opened = anvil::godsword_open(&mut items, &first, &mut used);
            *self.used() = used;
            opened
        } else {
            let mut stage = this.stage();
            let opened = anvil::shield_open(&mut items, &first, &mut stage);
            this.set_stage(stage);
            opened
        };
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _interface: i32,
        _button: i32,
    ) -> d::Result<bool> {
        let mut items = Self::host(host, this)?;
        let p = items.p.clone();
        let mut stage = this.stage();
        let used = *self.used();
        let result = if self.godsword {
            anvil::godsword_handle(&mut items, used, &mut stage)
        } else {
            anvil::shield_handle(&mut items, &mut stage)
        };
        this.set_stage(stage);
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// GhostDiscipleDialogue as a dialogue plugin of the native interpreter;
/// its `npc` field is the plugin's.
pub struct GhostDialogue;
impl PluginBody<Live> for GhostDialogue {
    fn class_name(&self) -> &str {
        "GhostDiscipleDialogue"
    }
    fn ids(&self, _host: &mut Live, _this: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![ghost::NPC])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _this: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, GhostDialogue).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[d::Arg<Live>]) -> d::Result<bool> {
        // `npc = (NPC) args[0]`.
        crate::world::content::java_plugin::npc_arg(this, args)?;
        let kinds: Vec<ghost::Arg> = args
            .iter()
            .map(|a| match a {
                d::Arg::Npc(_) => ghost::Arg::Npc,
                d::Arg::Null => ghost::Arg::Null,
                _ => ghost::Arg::Other,
            })
            .collect();
        let mut items = AnvilDialogue::host(host, this)?;
        let p = items.p.clone();
        let mut stage = this.stage();
        let result = ghost::open(&mut items, &kinds, &mut stage);
        this.set_stage(stage);
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _interface: i32,
        button: i32,
    ) -> d::Result<bool> {
        let mut items = AnvilDialogue::host(host, this)?;
        let p = items.p.clone();
        let mut stage = this.stage();
        let result = ghost::handle(&mut items, button, &mut stage);
        this.set_stage(stage);
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// `DragonShieldDialogue.init()` and `GodswordDialogue.init()`, then
    /// `PickaxeRepairPlugin.newInstance(null)` and
    /// `GraniteSplittingPlugin.newInstance(null)`, each if the class scan
    /// names it (the handlers in the scan's order).
    pub fn install_skill_items(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let plugins: [PluginRow; 7] = [
            (
                usewith::FIRELIGHTER_CLASS,
                "FirelighterPlugin",
                &[usewith::LOGS],
                &usewith::LIGHTER_IDS,
                ITEM_TYPE,
                FIRELIGHTER_HANDLER,
            ),
            (
                usewith::LAVA_CLASS,
                "LavaScalePlugin",
                &[usewith::LAVA_SCALE],
                &[usewith::PESTLE],
                ITEM_TYPE,
                LAVA_SCALE_HANDLER,
            ),
            // LavaScalePlugin.newInstance's `ClassScanner.definePlugin(new
            // AntifireMakePlugin())`, right after its own handler.
            (
                usewith::LAVA_CLASS,
                "AntifireMakePlugin",
                &usewith::ANTIFIRES,
                &[usewith::SHARDS],
                ITEM_TYPE,
                ANTIFIRE_HANDLER,
            ),
            (
                godsword::ATTACH_CLASS,
                "GodswordHiltAttachPlugin",
                &godsword::HILTS,
                &[godsword::BLADE],
                ITEM_TYPE,
                GODSWORD_HILT_HANDLER,
            ),
            (
                granite::CLASS,
                "GraniteSplittingPlugin",
                &granite::ALLOWED,
                &granite::KEYS,
                ITEM_TYPE,
                GRANITE_HANDLER,
            ),
            (
                pickaxe::CLASS,
                "PickaxeRepairPlugin",
                &pickaxe::ALLOWED,
                &[pickaxe::HANDLE],
                ITEM_TYPE,
                PICKAXE_REPAIR_HANDLER,
            ),
            // PhasmatysZone.newInstance: `ClassScanner.definePlugin(new
            // EctoplasmFillPlugin())`, the slime keyed as OBJECT_TYPE.
            (
                ecto::ZONE_CLASS,
                "EctoplasmFillPlugin",
                &[ecto::BUCKET],
                &ecto::SLIME,
                OBJECT_TYPE,
                ECTOPLASM_HANDLER,
            ),
        ];
        let mut ordered: Vec<_> = plugins
            .into_iter()
            .filter_map(|p| scanned.iter().position(|c| *c == p.0).map(|at| (at, p)))
            .collect();
        ordered.sort_by_key(|(at, _)| *at);
        // ClassScanner's DIALOGUE and OPTION_HANDLER branches in the scan's
        // order: init() registers the ids; TokenCollectOption's
        // newInstance puts its handler on the disciple's definition.
        let mut dialogues: Vec<(usize, &str)> = [
            anvil::SHIELD_CLASS,
            anvil::GODSWORD_CLASS,
            ghost::DIALOGUE_CLASS,
            ghost::OPTION_CLASS,
            godsword::DISMANTLE_CLASS,
        ]
        .into_iter()
        .filter_map(|c| scanned.iter().position(|s| *s == c).map(|at| (at, c)))
        .collect();
        dialogues.sort_by_key(|(at, _)| *at);
        for (_, class) in dialogues {
            if class == godsword::DISMANTLE_CLASS {
                // GodswordDismantlePlugin.newInstance: each godsword's
                // `getHandlers().put("option:dismantle", this)`.
                let handler = crate::definitions::option_handler::Handler::new(
                    godsword::DISMANTLE_CLASS,
                    GodswordDismantle,
                );
                for id in godsword::GODSWORDS {
                    self.inner.items.for_id(id).write().handlers.insert(
                        "option:dismantle".into(),
                        crate::definitions::property::Property::OptionHandler(handler.clone()),
                    );
                }
                continue;
            }
            if class == ghost::OPTION_CLASS {
                self.put_content_npc_handler(ghost::NPC, ghost::HANDLER_KEY, ghost::OPTION_CLASS);
                continue;
            }
            let registry = self.round.talk.registry.clone();
            let prototype = if class == ghost::DIALOGUE_CLASS {
                Plugin::prototype(GhostDialogue)
            } else {
                Plugin::prototype(AnvilDialogue::new(class == anvil::GODSWORD_CLASS))
            };
            prototype
                .init(self, &registry)
                .map_err(|e| format!("{class}: {e:?}"))?;
        }
        for (_, (_, name, allowed, keys, kind, handler)) in ordered {
            let handler = Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(allowed.to_vec()),
                dynamic: false,
                handler,
            });
            for key in keys {
                self.item_actions
                    .use_handlers
                    .add_handler(*key, kind, &handler);
            }
        }
        // ImpJarCreatePlugin.newInstance: the paste and the flowers, the
        // children of the still's wrapper 5908 (`getValidChildren`: its
        // children without -1, each once) and the still 5909.
        if scanned.contains(&impjar::CLASS) {
            let handler = Shared::new(HandlerData {
                name: "ImpJarCreatePlugin".into(),
                allowed_nodes: Some(impjar::ALLOWED.to_vec()),
                dynamic: false,
                handler: IMP_JAR_HANDLER,
            });
            let children = self
                .walk
                .scene
                .definitions
                .for_id(impjar::STILL_WRAPPER)
                .read()
                .children_ids
                .as_ref()
                .map(|c| c.read().clone());
            let mut objects: Vec<i32> = Vec::new();
            match children {
                Some(children) => {
                    for c in children {
                        if c != -1 && !objects.contains(&c) {
                            objects.push(c);
                        }
                    }
                }
                None => objects.push(impjar::STILL_WRAPPER),
            }
            objects.push(impjar::STILL);
            let uses = &mut self.item_actions.use_handlers;
            for key in std::iter::once(impjar::ANCHOVY_PASTE).chain(impjar::FLOWERS) {
                uses.add_handler(key, ITEM_TYPE, &handler);
            }
            for key in objects {
                uses.add_handler(key, OBJECT_TYPE, &handler);
            }
        }
        Ok(())
    }

    /// `AmmoMouldOnFurnace.defineListeners`: `onUseWith(SCENERY, steel bar,
    /// furnaces...)`.
    pub fn define_ammo_mould_listener(&mut self) -> std::result::Result<(), String> {
        self.item_actions
            .listeners
            .clone()
            .add_use_ids(
                listeners::Kind::Scenery.ordinal(),
                ammo::STEEL_BAR,
                &ammo::FURNACES,
                Function::new(FunctionKind::UseWith, CANNONBALL_LAMBDA, CannonballUse),
            )
            .map_err(|e| format!("{}: {e:?}", ammo::CLASS))
    }

    /// `BarbSpearListener.defineListeners`: `onUseWith(SCENERY, BAR_IDS,
    /// BARBARIAN_ANVIL_25349)`, one registration per bar.
    pub fn define_barb_spear_listener(&mut self) -> std::result::Result<(), String> {
        let registry = self.item_actions.listeners.clone();
        for bar in barb_spear::BAR_IDS {
            registry
                .add_use_ids(
                    listeners::Kind::Scenery.ordinal(),
                    bar,
                    &[barb_spear::ANVIL],
                    Function::new(FunctionKind::UseWith, SPEAR_LAMBDA, SpearUse),
                )
                .map_err(|e| format!("{}: {e:?}", barb_spear::CLASS))?;
        }
        Ok(())
    }

    /// `SpiritShieldBlessListener.defineListeners`.
    pub fn define_spirit_shield_listener(&mut self) -> std::result::Result<(), String> {
        let registry = self.item_actions.listeners.clone();
        let fail = |e: crate::world::interaction_listeners::Error| {
            format!("{}: {e:?}", spirit_shield::CLASS)
        };
        for used in spirit_shield::COMPONENTS {
            registry
                .add_use_ids(
                    listeners::Kind::Scenery.ordinal(),
                    used,
                    &spirit_shield::ALTARS,
                    Function::new(FunctionKind::UseWith, SHIELD_LAMBDA, ShieldBless),
                )
                .map_err(fail)?;
        }
        for (sigil, _) in spirit_shield::SIGILS {
            registry
                .add_use_ids(
                    listeners::Kind::Scenery.ordinal(),
                    sigil,
                    &spirit_shield::ANVILS,
                    Function::new(FunctionKind::UseWith, SHIELD_LAMBDA, SigilAttach),
                )
                .map_err(fail)?;
        }
        Ok(())
    }

    /// SpiritShieldBlessListener's lambdas `(player, used, _)`: the altar's
    /// (`attach` false) or the anvil's.
    pub fn spirit_shield_use(&mut self, player: &Node, used: &Node, attach: bool) -> Bound<bool> {
        let Node::Player(player) = player else {
            return Err(bind(
                "a spirit shield item used by a node that is not a player",
            ));
        };
        let Node::Item(used) = used else {
            return Err(bind(Error::Cast));
        };
        let used = {
            let item = used.read();
            (item.id(), item.amount())
        };
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = if attach {
            spirit_shield::attach(&mut host, used)
        } else {
            spirit_shield::bless(&mut host)
        };
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// TokenCollectOption's `handle(player, node, option)`.
    pub fn token_collect(&mut self, p: &P, npc: &P, option: &str) -> Bound<bool> {
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: Some(npc.clone()),
            event: Vec::new(),
        };
        let result = ghost::collect(&mut host, option);
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// BoltPouchListener's defineListeners and BoltPouchInterface's
    /// defineInterfaceListeners, each if the class scan names it.
    pub fn install_bolt_pouch(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if scanned.contains(&bolt_pouch::LISTENER_CLASS) {
            let class = bolt_pouch::LISTENER_CLASS;
            let err = |e| format!("{class}: {e:?}");
            let registry = self.item_actions.listeners.clone();
            let item = listeners::Kind::Item.ordinal();
            for (n, option, on) in [(1, "open", PouchOn::Open), (2, "destroy", PouchOn::Destroy)] {
                let texts = vec![option.encode_utf16().collect::<Vec<u16>>()];
                registry
                    .add(
                        &super::super::global::RootCasing,
                        bolt_pouch::POUCH,
                        item,
                        &texts,
                        Function::new(FunctionKind::On, format!("{class}$defineListeners${n}"), on),
                    )
                    .map_err(err)?;
            }
            registry
                .add_use_ids(
                    item,
                    bolt_pouch::POUCH,
                    &bolt_pouch::ALLOWED,
                    Function::new(
                        FunctionKind::UseWith,
                        format!("{class}$defineListeners$3"),
                        PouchUse,
                    ),
                )
                .map_err(err)?;
        }
        if scanned.contains(&bolt_pouch::INTERFACE_CLASS) {
            use crate::world::interface_listeners::Callback;
            let class = bolt_pouch::INTERFACE_CLASS;
            self.listeners
                .add_open(bolt_pouch::INTERFACE, Callback::open(PouchInterface::Open))
                .map_err(|e| format!("{class}: {e:?}"))?;
            self.listeners
                .add(
                    bolt_pouch::INTERFACE,
                    None,
                    Callback::button(PouchInterface::Button),
                )
                .map_err(|e| format!("{class}: {e:?}"))?;
        }
        Ok(())
    }

    /// A BoltPouchListener `on` lambda with the pouch (the event's item).
    pub fn pouch_on(&mut self, on: PouchOn, player: &Node, item: &Node) -> Bound<bool> {
        let (Node::Player(player), Node::Item(item)) = (player, item) else {
            return Err(bind(
                "the bolt pouch's option on a node that is not an item",
            ));
        };
        let item = {
            let i = item.read();
            (i.id(), i.amount())
        };
        let p = P(player.clone());
        if on == PouchOn::Open {
            self.inner.interface_container.pouch_open = (true, false);
        }
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = match on {
            PouchOn::Open => bolt_pouch::open(&mut host),
            PouchOn::Destroy => bolt_pouch::destroy(&mut host, item),
        };
        self.inner.drain(&p);
        if on == PouchOn::Open {
            self.pouch_open_run(&p)?;
        }
        result.map_err(bind)
    }

    /// The `onUseWith` lambda `(player, _, with)`.
    pub fn pouch_store(&mut self, player: &Node, with: &Node) -> Bound<bool> {
        let (Node::Player(player), Node::Item(with)) = (player, with) else {
            return Err(bind(
                "bolts used on the pouch by a node that is not an item",
            ));
        };
        let with = with.read().id();
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = bolt_pouch::store(&mut host, with);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// BoltPouchInterface's onOpen(433) recorded while the pouch's "open"
    /// opened the interface: run after `interfaceManager.open` returns
    /// (it needs this host), as the deposit box's onOpen is.
    fn pouch_open_run(&mut self, p: &P) -> Bound<()> {
        let pending = std::mem::take(&mut self.inner.interface_container.pouch_open);
        if !pending.1 {
            return Ok(());
        }
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = bolt_pouch::on_open(&mut host);
        self.inner.drain(p);
        result.map(|_| ()).map_err(bind)
    }

    /// `FurClothingInterface.newInstance(null)`: `ComponentDefinition.put(477,
    /// plugin)`, if the class scan names it.
    pub fn install_fur_clothing(&mut self) {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&fur::CLASS) {
            self.inner.registry.for_id(fur::INTERFACE).write().plugin =
                Some(crate::world::component_objects::Plugin::new(FurPlugin));
        }
    }

    /// FurClothingInterface's `open(player, component)`: run by the opener
    /// right after the interface manager's open of 477 (Component.open's
    /// `plugin.open` after the open packet; super::super::inner's
    /// `plugin_open` leaves it to the opener, AsyffDialogue's stage 20).
    pub fn fur_clothing_open(&mut self, p: &P) -> Bound<()> {
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = fur::open(&mut host);
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// FurClothingInterface's `handle(player, component, opcode, button,
    /// slot, itemId)` (live/buttons.rs).
    pub fn fur_clothing_button(&mut self, p: &P, opcode: i32, slot: i32) -> Bound<bool> {
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = fur::handle(&mut host, opcode, slot);
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// BoltPouchInterface's `on(433)`, if the callback is one.
    pub fn bolt_pouch_button(
        &mut self,
        callback: &crate::world::interface_listeners::Callback,
        owner: &crate::world::player_walk::NodeHandle,
        button: crate::world::interface_listeners::Button,
    ) -> Option<Bound<bool>> {
        let listener = *callback.value::<PouchInterface>()?;
        if listener != PouchInterface::Button {
            return None;
        }
        let p = P(owner.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = bolt_pouch::button(&mut host, button.button);
        self.inner.drain(&p);
        Some(result.map_err(bind))
    }

    /// `defineListeners` of a withitem listener class (its scan name):
    /// `onUseWith(ITEM, used, with)`.
    pub fn define_withitem_listener(&mut self, class: &str) -> std::result::Result<(), String> {
        if class == withitem::POISON_CLASS {
            // `onUseWith(ITEM, poisons, *poisonableItems)` and
            // `onUseWith(ITEM, CLEANING_CLOTH, *poisonedItems)`.
            let registry = self.item_actions.listeners.clone();
            let lambda =
                "content.global.handlers.item.withitem.PoisonedWeaponListeners::defineListeners";
            let rows: Vec<(i32, Vec<i32>, WithItem)> = withitem::POISONS
                .iter()
                .map(|p| (*p, withitem::poisonable(), WithItem::Poison))
                .chain([(
                    withitem::CLEANING_CLOTH,
                    withitem::poisoned(),
                    WithItem::Clean,
                )])
                .collect();
            for (used, with, which) in rows {
                registry
                    .add_use_ids(
                        listeners::Kind::Item.ordinal(),
                        used,
                        &with,
                        Function::new(FunctionKind::UseWith, lambda, WithItemUse(which)),
                    )
                    .map_err(|e| format!("{class}: {e:?}"))?;
            }
            return Ok(());
        }
        if class == fruit::CLASS {
            // `onUseWith(ITEM, Fruit.cutable, KNIFE)`: the array overload.
            return self
                .item_actions
                .listeners
                .clone()
                .add_use_arrays(
                    listeners::Kind::Item.ordinal(),
                    &fruit::cutable(),
                    &[fruit::KNIFE],
                    Function::new(
                        FunctionKind::UseWith,
                        "content.global.handlers.item.withitem.FruitCuttingListener::defineListeners",
                        WithItemUse(WithItem::Fruit),
                    ),
                )
                .map_err(|e| format!("{class}: {e:?}"));
        }
        let rows: &[(i32, i32, WithItem)] = match class {
            withitem::CALQUAT_CLASS => {
                &[(withitem::CALQUAT_FRUIT, withitem::KNIFE, WithItem::Calquat)]
            }
            withitem::WATERMELON_CLASS => &[(
                withitem::STABBED_SACK,
                withitem::WATERMELON,
                WithItem::Watermelon,
            )],
            withitem::HAY_SACK_CLASS => &[(withitem::HAY_SACK, withitem::SPEAR, WithItem::HaySack)],
            withitem::OIL_ROD_CLASS => &[
                (
                    withitem::BLAMISH_OIL,
                    withitem::FISHING_ROD,
                    WithItem::OilRod,
                ),
                (withitem::THIN_SNAIL, withitem::PESTLE, WithItem::Snail),
            ],
            _ => return Ok(()),
        };
        let registry = self.item_actions.listeners.clone();
        let lambda: &'static str = match class {
            withitem::CALQUAT_CLASS => {
                "content.global.handlers.item.withitem.CalquatKeg::defineListeners"
            }
            withitem::WATERMELON_CLASS => {
                "content.global.handlers.item.withitem.WatermelonOnSack::defineListeners"
            }
            withitem::HAY_SACK_CLASS => {
                "content.global.handlers.item.withitem.HaySackOnSpear::defineListeners"
            }
            _ => "content.global.handlers.item.withitem.OilFishingRodListener::defineListeners",
        };
        for &(used, with, which) in rows {
            registry
                .add_use_ids(
                    listeners::Kind::Item.ordinal(),
                    used,
                    &[with],
                    Function::new(FunctionKind::UseWith, lambda, WithItemUse(which)),
                )
                .map_err(|e| format!("{class}: {e:?}"))?;
        }
        Ok(())
    }

    /// A withitem lambda `(player, used, with)`.
    pub fn withitem_use(
        &mut self,
        which: WithItem,
        player: &Node,
        used: &Node,
        with: &Node,
    ) -> Bound<bool> {
        let (Node::Player(player), Node::Item(used), Node::Item(with)) = (player, used, with)
        else {
            return Err(bind("a withitem listener with a node that is not an item"));
        };
        let used = {
            let i = used.read();
            (i.id(), i.amount())
        };
        let with = {
            let i = with.read();
            (i.id(), i.amount())
        };
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = match which {
            WithItem::Calquat => withitem::calquat(&mut host),
            WithItem::Watermelon => withitem::watermelon(&mut host),
            WithItem::HaySack => withitem::hay_sack(&mut host, used),
            WithItem::OilRod => withitem::oil_rod(&mut host, used, with),
            WithItem::Snail => withitem::snail(&mut host),
            WithItem::Poison => withitem::poison(&mut host, used.0, with),
            WithItem::Clean => withitem::clean(&mut host, with),
            WithItem::Fruit => fruit::use_with(&mut host, used.0),
        };
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// The BarbSpearListener lambda `(player, used, _)`.
    pub fn spear_use(&mut self, player: &Node, used: &Node) -> Bound<bool> {
        let Node::Player(player) = player else {
            return Err(bind("a bar used by a node that is not a player"));
        };
        let Node::Item(used) = used else {
            return Err(bind(Error::Cast));
        };
        let used = used.read().id();
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = barb_spear::use_with(&mut host, used);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// `pulseManager.run(BarbSpearPulse)`: `start()` (SkillPulse) as the
    /// pulse is put on the player's manager, then the submission when it
    /// runs.
    fn run_spear_pulse(&mut self, p: &P, mut pulse: barb_spear::SpearPulse) -> Bound<()> {
        self.round
            .skill_items
            .spears
            .retain(|(handle, ..)| handle.read().running);
        // `Pulse(1, player, node)`: the node is an Item, never deactivated.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            barb_spear::PULSE_CLASS.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                let mut host = ItemHost {
                    live,
                    p: p.clone(),
                    plugin: None,
                    npc: None,
                    event: Vec::new(),
                };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running
            })
            .map_err(bind)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(bind(error));
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round
                .skill_items
                .spears
                .push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// `cannonBallOnUseWithHandler(player, used, with)`.
    pub fn cannonball_use(&mut self, player: &Node, used: &Node, with: &Node) -> Bound<bool> {
        let Node::Player(player) = player else {
            return Err(bind("a steel bar used by a node that is not a player"));
        };
        let Node::Item(used) = used else {
            return Err(bind(Error::Cast));
        };
        let Node::Scenery(object) = with else {
            return Err(bind(Error::Cast));
        };
        let used = {
            let used = used.read();
            ammo::Used {
                id: used.id(),
                amount: used.amount(),
            }
        };
        let center = crate::world::scenery_node::center(object)
            .map_err(bind)?
            .coordinates();
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = ammo::use_with(&mut host, used, center);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// `submitIndividualPulse(player, pulse)`: a STANDARD pulse of delay 1
    /// on the player's pulse manager.
    fn run_cannonball_pulse(&mut self, p: &P, pulse: ammo::CannonballPulse) -> Bound<()> {
        self.round
            .skill_items
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            "content.global.handlers.item.withobject.AmmoMouldOnFurnace$cannonBallOnUseWithHandler$cannonBallPulse$1".into(),
        ));
        let submitted = self
            .run_content_pulse(p, handle.clone(), |_| true)
            .map_err(bind)?;
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round
                .skill_items
                .pulses
                .push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// A cannonball pulse by identity: `Some` with whether the runner drops
    /// it.
    pub fn skill_item_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        if let Some(result) = self.spear_pulse_body(pulse) {
            return Some(result);
        }
        if let Some(result) = self.ecto_pulse_body(pulse) {
            return Some(result);
        }
        let pulses = &mut self.round.skill_items.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = task.pulse(&mut host);
        self.inner.drain(&p);
        match result {
            Ok(false) => {
                self.round.skill_items.pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            finished => {
                pulses::stop_base(&handle);
                Some(finished.map(|_| true).map_err(bind))
            }
        }
    }

    /// A BarbSpearPulse by identity; its `delay` (changed by `reward`) is
    /// the runner's.
    fn spear_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let spears = &mut self.round.skill_items.spears;
        let at = spears.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = spears.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = task.pulse(&mut host);
        handle.write().delay = task.delay;
        match result {
            Ok(false) => {
                self.inner.drain(&p);
                self.round.skill_items.spears.push((handle, owner, task));
                Some(Ok(false))
            }
            finished => {
                // Pulse.update: `stop()` once `pulse()` answers true.
                let mut host = ItemHost {
                    live: self,
                    p: p.clone(),
                    plugin: None,
                    npc: None,
                    event: Vec::new(),
                };
                let stopped = task.stop(&mut host);
                self.inner.drain(&p);
                pulses::stop_base(&handle);
                Some(
                    finished
                        .and_then(|done| stopped.map(|_| done))
                        .map(|_| true)
                        .map_err(bind),
                )
            }
        }
    }

    /// A cannonball pulse a pulse manager stopped (Pulse.stop: the flag).
    pub fn skill_item_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let ecto = &mut self.round.skill_items.ecto;
        if let Some(at) = ecto.iter().position(|(h, ..)| h.same(pulse)) {
            // Pulse.stop(): the flag only.
            ecto.remove(at);
            return Some(Ok(()));
        }
        let spears = &mut self.round.skill_items.spears;
        if let Some(at) = spears.iter().position(|(h, ..)| h.same(pulse)) {
            // SkillPulse.stop(): the animation reset, then the flag.
            let (_, owner, mut task) = spears.remove(at);
            if !self.inner.players.contains_key(&owner) {
                return Some(Ok(()));
            }
            let p = match self.inner.state.retain_node(owner) {
                Ok(h) => P(h),
                Err(e) => return Some(Err(bind(e))),
            };
            let mut host = ItemHost {
                live: self,
                p: p.clone(),
                plugin: None,
                npc: None,
                event: Vec::new(),
            };
            let result = task.stop(&mut host);
            self.inner.drain(&p);
            return Some(result.map_err(bind));
        }
        let pulses = &mut self.round.skill_items.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        pulses.remove(at);
        Some(Ok(()))
    }

    /// `BoneGrinderListener.defineListeners`.
    pub fn define_bone_grinder_listener(&mut self) -> std::result::Result<(), String> {
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let fail =
            |e: crate::world::interaction_listeners::Error| format!("{}: {e:?}", ecto::CLASS);
        for (at, (id, option)) in [
            (ecto::LOADER, "fill"),
            (ecto::GRINDER, "wind"),
            (ecto::GRINDER, "status"),
            (ecto::BIN, "empty"),
        ]
        .into_iter()
        .enumerate()
        {
            let options: Vec<Vec<u16>> = vec![option.encode_utf16().collect()];
            registry
                .add(
                    &casing,
                    id,
                    listeners::Kind::Scenery.ordinal(),
                    &options,
                    Function::new(FunctionKind::On, GRINDER_LAMBDA, GrinderOn(at as u8)),
                )
                .map_err(fail)?;
        }
        // `onUseWith(SCENERY, LOADER, *boneIDs)`: the loader is the used id.
        let bones: Vec<i32> = ecto::BONES.iter().map(|b| b.0).collect();
        registry
            .add_use_ids(
                listeners::Kind::Scenery.ordinal(),
                ecto::LOADER,
                &bones,
                Function::new(FunctionKind::UseWith, GRINDER_LAMBDA, GrinderUse),
            )
            .map_err(fail)?;
        Ok(())
    }

    /// One of BoneGrinderListener's lambdas (0 fill, 1 wind, 2 status,
    /// 3 empty; the use-with is fill's).
    pub fn grinder_on(&mut self, which: u8, player: &Node) -> Bound<bool> {
        let Node::Player(player) = player else {
            return Err(bind("the bone grinder used by a node that is not a player"));
        };
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = match which {
            0 => ecto::fill(&mut host),
            1 => ecto::wind(&mut host),
            2 => ecto::status(&mut host),
            _ => ecto::empty(&mut host),
        };
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// PhasmatysZone's `worship(player)` (its `case 5282`).
    pub fn ecto_worship(&mut self, player: &crate::world::player_walk::NodeHandle) -> Bound<()> {
        let p = P(player.clone());
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = ecto::worship(&mut host);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// An Ectofuntus pulse: on the player's manager in the slot given
    /// (`pulseManager.run`), or submitted to the world (`Pulser.submit`)
    /// without one.
    fn run_ecto_pulse(&mut self, p: &P, task: EctoTask, kind: Option<pulses::Kind>) -> Bound<()> {
        self.round
            .skill_items
            .ecto
            .retain(|(handle, ..)| handle.read().running);
        let (delay, checks, name) = match task {
            EctoTask::Grinder(g) => (g.delay(), Vec::new(), ecto::CLASS),
            // `Pulse(3, player)`.
            EctoTask::Ectoplasm(_) => (3, vec![Some(p.node())], ecto::FILL_CLASS),
            // `Pulse()`: delay 1, no checked nodes.
            EctoTask::Item(_) => (1, Vec::new(), withitem::OIL_ROD_CLASS),
        };
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(checks)),
            pulses::Class::Other,
            format!("{name}$pulse"),
        ));
        let submitted = match kind {
            Some(kind) => self
                .run_content_pulse_of(p, handle.clone(), kind, |_| true)
                .map_err(bind)?,
            None => {
                self.driver
                    .pulser()
                    .submit(Some(handle.clone()))
                    .map_err(bind)?;
                true
            }
        };
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round.skill_items.ecto.push((handle, p.node(), task));
        }
        Ok(())
    }

    /// An Ectofuntus pulse by identity; the grinder's own `delay` is the
    /// runner's.
    fn ecto_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let tasks = &mut self.round.skill_items.ecto;
        let at = tasks.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = tasks.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = ItemHost {
            live: self,
            p: p.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let result = match &mut task {
            EctoTask::Grinder(g) => {
                let done = g.pulse(&mut host);
                handle.write().delay = g.delay();
                done
            }
            EctoTask::Ectoplasm(e) => e.pulse(&mut host),
            EctoTask::Item(i) => i.pulse(&mut host),
        };
        self.inner.drain(&p);
        match result {
            Ok(false) => {
                self.round.skill_items.ecto.push((handle, owner, task));
                Some(Ok(false))
            }
            finished => {
                pulses::stop_base(&handle);
                Some(finished.map(|_| true).map_err(bind))
            }
        }
    }

    /// GodswordDismantlePlugin's handler.
    pub fn is_godsword_dismantle(handle: &crate::definitions::option_handler::Handle) -> bool {
        handle.read().value::<GodswordDismantle>().is_some()
    }
    /// GodswordDismantlePlugin's `handle(player, node, option)`:
    /// `(Item) node`.
    pub fn godsword_dismantle(
        &mut self,
        player: &P,
        item: crate::inventory::item::Handle,
    ) -> Bound<bool> {
        let event = {
            let i = item.read();
            (i.id(), i.amount(), i.index)
        };
        let mut host = ItemHost {
            live: self,
            p: player.clone(),
            plugin: None,
            npc: None,
            event: vec![item],
        };
        let result = godsword::dismantle(&mut host, event);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// GodswordHiltAttachPlugin's `handle(event)`: `getUsedItem()` and
    /// `getBaseItem()`.
    fn godsword_hilt_handle(&mut self, player: &P, event: &Event<Node>) -> Bound<bool> {
        let Node::Item(base) = &event.with else {
            return Err(bind(Error::Cast));
        };
        let used = match &event.used {
            Node::Item(used) => Some(used.clone()),
            _ => return Err(bind(Error::Cast)),
        };
        let of = |h: &crate::inventory::item::Handle| {
            let i = h.read();
            (i.id(), i.amount(), i.index)
        };
        let used_item = used.as_ref().map(of);
        let base_item = of(base);
        let mut host = ItemHost {
            live: self,
            p: player.clone(),
            plugin: None,
            npc: None,
            event: used.into_iter().chain([base.clone()]).collect(),
        };
        let result = godsword::attach(&mut host, used_item, base_item);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `handle(event)` of one of the plugins.
    pub fn skill_item_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<Node>,
    ) -> Bound<bool> {
        if handler == GODSWORD_HILT_HANDLER {
            return self.godsword_hilt_handle(player, event);
        }
        // `event.used` / `event.getUsedItem()`: an item, the handlers are
        // keyed by ITEM_TYPE.
        let Node::Item(used) = &event.used else {
            return Err(bind(Error::Null));
        };
        let (id, amount) = {
            let used = used.read();
            (used.id(), used.amount())
        };
        let mut host = ItemHost {
            live: self,
            p: player.clone(),
            plugin: None,
            npc: None,
            event: Vec::new(),
        };
        let with = match &event.with {
            Node::Item(with) => Some(with.read().id()),
            _ => None,
        };
        let result = match handler {
            FIRELIGHTER_HANDLER | ANTIFIRE_HANDLER => match with {
                // `event.getBaseItem()` / `event.getUsedWith().asItem()`.
                None => Err(Error::Cast),
                Some(with) if handler == FIRELIGHTER_HANDLER => {
                    usewith::firelighter(&mut host, id, with)
                }
                Some(with) => usewith::antifire(&mut host, with),
            },
            LAVA_SCALE_HANDLER => usewith::lava_scale(&mut host),
            IMP_JAR_HANDLER => {
                let used = (id, amount, used.read().index);
                let with = match &event.with {
                    Node::Item(w) => {
                        let w = w.read();
                        impjar::With::Item((w.id(), w.amount(), w.index))
                    }
                    _ => impjar::With::Scenery,
                };
                impjar::handle(&mut host, used, with)
            }
            PICKAXE_REPAIR_HANDLER => pickaxe::handle(&mut host, id, amount),
            ECTOPLASM_HANDLER => ecto::handle_fill(&mut host),
            _ => granite::handle(&mut host, id),
        };
        self.inner.drain(player);
        result.map_err(bind)
    }
}
