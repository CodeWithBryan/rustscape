//! The skill-side item handlers that are not part of a skill's own library:
//! `content.global.skill.gather.PickaxeRepairPlugin` ([`pickaxe`]),
//! `content.global.handlers.item.withitem.GraniteSplittingPlugin`
//! ([`granite`]) and the anvil dialogues `DragonShieldDialogue` and
//! `GodswordDialogue` ([`anvil`]) and
//! `content.global.handlers.item.withobject.AmmoMouldOnFurnace` ([`ammo`])
//! and `content.global.skill.smithing.BarbSpearListener` with its
//! `BarbSpearPulse` ([`barb_spear`]), and the Ectofuntus's
//! `BoneGrinderListener`, `EctoplasmFillPlugin` and PhasmatysZone's
//! worship ([`ecto`]), `SpiritShieldBlessListener` ([`spirit_shield`]),
//! the ghost disciple's `GhostDiscipleDialogue` and `TokenCollectOption`
//! ([`ghost`]), small item-on-item listeners ([`withitem`]), the
//! godsword's hilts ([`godsword`]), the firelighter and lava scale
//! plugins ([`usewith`]), the imp jar plugin ([`impjar`]) and
//! `FruitCutting` ([`fruit`]) and the bolt pouch's `BoltPouchListener`
//! and `BoltPouchInterface` ([`bolt_pouch`]).
//!
//! Differential corpus: `fixtures/skill-items` (oracle/skill-items),
//! replayed by `tests/skill_items.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method. The
//! live binding is `world/live/items/skill_items.rs` (docs/skill-items.md).

pub mod ammo;
pub mod anvil;
pub mod barb_spear;
pub mod bolt_pouch;
pub mod ecto;
pub mod fruit;
pub mod fur;
pub mod ghost;
pub mod godsword;
pub mod granite;
pub mod impjar;
pub mod pickaxe;
pub mod spirit_shield;
pub mod usewith;
pub mod withitem;

/// A failure of a handler.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The calls the handlers make outside their own bodies, on the player
/// whose event is handled.
pub trait Host {
    /// `player.inventory.freeSlots()`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `player.inventory.remove(Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.add(Item(id, amount))`.
    fn add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.packetDispatch.sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.sendMessage(text)` (Kotlin content).
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `playAudio(player, id)`.
    fn play_audio(&mut self, id: i32) -> Result<()>;
    /// `player.inventory.contains(id, amount)`.
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.containItems(ids...)`.
    fn contain_items(&mut self, ids: &[i32]) -> Result<bool>;
    /// ContentAPI `inInventory(player, id, amount)`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `removeItem(player, id, Container.INVENTORY)`.
    fn remove_item(&mut self, id: i32) -> Result<bool>;
    /// ContentAPI `addItem(player, id, amount, Container.INVENTORY)`.
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `rewardXP(player, skill, amount)`.
    fn reward_xp(&mut self, skill: i32, amount: f64) -> Result<()>;
    /// ContentAPI `lock(player, ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// ContentAPI `animate(player, id, forced)`.
    fn animate(&mut self, id: i32, forced: bool) -> Result<()>;
    /// `player.lock(ticks)`.
    fn player_lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.animate(Animation(id))`.
    fn player_animate(&mut self, id: i32) -> Result<()>;
    /// `player.skills.addExperience(skill, xp, playerMod)`, or the
    /// two-argument overload when `player_mod` is `None`.
    fn add_experience(&mut self, skill: i32, xp: f64, player_mod: Option<bool>) -> Result<()>;
    /// `SkillcapePerks.isActive(perk, player)`, by the perk's name.
    fn perk_active(&mut self, perk: &str) -> Result<bool>;
    /// `interpreter.sendDialogue(lines...)`.
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// The dialogue plugin's `end()`.
    fn end(&mut self) -> Result<()>;
    /// ContentAPI `face(player, location)` (`duration` -1).
    fn face(&mut self, at: [i32; 3]) -> Result<()>;
    /// ContentAPI `isQuestComplete(player, quest)`, by the constant's name.
    fn quest_complete(&mut self, quest: &str) -> Result<bool>;
    /// ContentAPI `sendDialogue(player, message)` (split into lines).
    fn api_dialogue(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, message)` (split at 86).
    fn api_message(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `getDynLevel(player, skill)`.
    fn dyn_level(&mut self, skill: i32) -> Result<i32>;
    /// ContentAPI `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `removeItem(player, item)` of the event's item (its id and
    /// amount) from the inventory.
    fn remove_item_amount(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `openDialogue(player, handler)` of AmmoMouldOnFurnace's
    /// `SkillDialogueHandler(player, ONE_OPTION, item)`: its `open()`.
    fn open_cannonball_dialogue(&mut self, used: ammo::Used) -> Result<()>;
    /// `submitIndividualPulse(player, pulse)`.
    fn submit_cannonball(&mut self, pulse: ammo::CannonballPulse) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, default)` of an Int.
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32>;
    /// ContentAPI `setAttribute(player, key, value)` of an Int.
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()>;
    /// `Item(id).name` / `ItemDefinition.forId(id).name`.
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
    /// BarbSpearListener's anonymous `SkillDialogueHandler(player, type,
    /// items...)`: its `open()`.
    fn open_spear_dialogue(&mut self, dialogue: barb_spear::Dialogue) -> Result<()>;
    /// `player.packetDispatch.sendString(text, interface, child)`.
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()>;
    /// `player.packetDispatch.sendAngleOnInterface(interface, child, zoom,
    /// pitch, yaw)`.
    fn send_angle(
        &mut self,
        interface: i32,
        child: i32,
        zoom: i32,
        pitch: i32,
        yaw: i32,
    ) -> Result<()>;
    /// `player.interfaceManager.close()`.
    fn close_interfaces(&mut self) -> Result<()>;
    /// `player.pulseManager.run(BarbSpearPulse(...))`: the pulse's
    /// `start()` (SkillPulse: [`barb_spear::SpearPulse::start`]) and its
    /// submission when it runs.
    fn run_spear_pulse(&mut self, pulse: barb_spear::SpearPulse) -> Result<()>;
    /// `player.animate(Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, default)` of a Boolean.
    fn attribute_bool(&mut self, key: &str, default: bool) -> Result<bool>;
    /// ContentAPI `setAttribute(player, key, value)` of a Boolean.
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()>;
    /// ContentAPI `removeAttributes(player, keys...)`.
    fn remove_attributes(&mut self, keys: &[&str]) -> Result<()>;
    /// `Animation(id).duration` (the definition's ticks, 1 without one).
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `stopWalk(player)`.
    fn stop_walk(&mut self) -> Result<()>;
    /// ContentAPI `forceWalk(player, dest, kind)`.
    fn force_walk(&mut self, dest: [i32; 3], kind: &str) -> Result<()>;
    /// `player.pulseManager.run(pulse)`, or with `PulseType.CUSTOM_1` when
    /// `custom`.
    fn run_grinder(&mut self, pulse: ecto::GrinderPulse, custom: bool) -> Result<()>;
    /// `Pulser.submit(pulse)`: the world's pulser.
    fn submit_world_grinder(&mut self, pulse: ecto::GrinderPulse) -> Result<()>;
    /// EctoplasmFillPlugin's `player.pulseManager.run(Pulse(3, player))`.
    fn run_ectoplasm(&mut self, pulse: ecto::EctoplasmPulse) -> Result<()>;
    /// `player.animate(Animation.create(id), delay)`.
    fn animate_delayed(&mut self, id: i32, delay: i32) -> Result<()>;
    /// `player.inventory.toArray()`: each slot's id.
    fn inventory_ids(&mut self) -> Result<Vec<Option<i32>>>;
    /// `player.inventory.remove(items...)`: every removal tried.
    fn remove_items(&mut self, items: &[(i32, i32)]) -> Result<bool>;
    /// `player.inventory.add(items...)`: up to the first failure.
    fn add_items(&mut self, items: &[(i32, i32)]) -> Result<bool>;
    /// `savedData.globalData.ectoCharges`.
    fn ecto_charges(&mut self) -> Result<i32>;
    /// `savedData.globalData.setEctoCharges(value)`.
    fn set_ecto_charges(&mut self, value: i32) -> Result<()>;
    /// ContentAPI `hasLevelDyn(player, skill, level)`.
    fn has_level_dyn(&mut self, skill: i32, level: i32) -> Result<bool>;
    /// ContentAPI `sendDialogueOptions(player, title, options...)`.
    fn send_dialogue_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// ContentAPI `addDialogueAction(player, action)` of
    /// SpiritShieldBlessListener's sigil lambda, with its `used` (id, amount).
    fn add_sigil_action(&mut self, used: (i32, i32)) -> Result<()>;
    /// ContentAPI `sendItemDialogue(player, id, message)`.
    fn send_item_dialogue(&mut self, item: i32, message: &str) -> Result<()>;
    /// `player.username`.
    fn username(&mut self) -> Result<String>;
    /// `Repository.sendNews(message)` (icon 12, colour CC6600).
    fn send_news(&mut self, message: &str) -> Result<()>;
    /// `player.inventory.hasSpaceFor(new Item(id, amount))`.
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.location.z`.
    fn plane(&mut self) -> Result<i32>;
    /// GhostDiscipleDialogue's `npc(messages...)`: the plugin's `npc` field
    /// speaking (`sendDialogues(npc, FRIENDLY, ...)`), or the key 1686 when
    /// the field is null.
    fn disciple_npc(&mut self, lines: &[&str]) -> Result<()>;
    /// GhostDiscipleDialogue's `player(messages...)` (a null expression).
    fn disciple_player(&mut self, lines: &[&str]) -> Result<()>;
    /// TokenCollectOption's `interpreter.open(1686, npc, true)`.
    fn open_disciple_collect(&mut self) -> Result<()>;
    /// ContentAPI `getStatLevel(player, skill)`.
    fn stat_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.animator.animate(Animation(id))`.
    fn animator_animate(&mut self, id: i32) -> Result<()>;
    /// `player.pulseManager.run(pulse)` of an OilFishingRodListener pulse.
    fn run_item_pulse(&mut self, pulse: withitem::ItemPulse) -> Result<()>;
    /// `player.inventory.containsItem(Item(id, amount))`.
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.replace(null, item.slot, false) == item`: the slot
    /// emptied, and whether the object it held was that event item.
    fn replace_null_is(&mut self, item: godsword::EventItem) -> Result<bool>;
    /// `player.inventory.update()`.
    fn update_inventory(&mut self) -> Result<()>;
    /// `player.inventory.getNew(slot).id`.
    fn slot_id(&mut self, slot: i32) -> Result<i32>;
    /// `player.inventory.freeSlot()`.
    fn free_slot(&mut self) -> Result<i32>;
    /// `RandomFunction.random(a, b)`.
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `player.inventory.getAmount(Item(id))`.
    fn inventory_amount(&mut self, id: i32) -> Result<i32>;
    /// `player.sendMessages(messages...)`.
    fn send_messages(&mut self, messages: &[&str]) -> Result<()>;
    /// ContentAPI `addItemOrDrop(player, id, amount)`.
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `getVarp(player, id)`.
    fn get_varp(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `setVarp(player, id, value, save)`.
    fn set_varp(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    /// `player.inventory.replace(Item(id), slot)` (fired; a slot outside
    /// the container throws).
    fn replace_slot(&mut self, id: i32, slot: i32) -> Result<()>;
    /// ContentAPI `openDialogue(player, FruitCuttingDialogue(...))`: the
    /// interpreter closes, opens the file and handles it with (0, -1)
    /// ([`fruit::handle`]).
    fn open_fruit_dialogue(&mut self, dialogue: fruit::Dialogue) -> Result<()>;
    /// ContentAPI `sendItemOnInterface(player, iface, child, item, amount)`.
    fn send_item_on_interface(
        &mut self,
        iface: i32,
        child: i32,
        item: i32,
        amount: i32,
    ) -> Result<()>;
    /// ContentAPI `openInterface(player, id)`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `getVarbit(player, id)`.
    fn get_varbit(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `setVarbit(player, id, value, save)`.
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    /// ContentAPI `removeAttribute(player, key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// ContentAPI `produceGroundItem(player, id, amount, player.location)`.
    fn produce_ground_item(&mut self, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `getItemFromEquipment(player, EquipmentSlot.AMMO)`: the
    /// ammo's (id, amount).
    fn equipped_ammo(&mut self) -> Result<Option<(i32, i32)>>;
    /// ContentAPI `amountInEquipment(player, id)`.
    fn amount_in_equipment(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `replaceSlot(player, slot, Item(id, amount), container =
    /// EQUIPMENT)`.
    fn replace_equipment_slot(&mut self, slot: i32, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `log(origin, Log.ERR, message)`.
    fn log_error(&mut self, origin: &str, message: &str) -> Result<()>;
    /// `Item(id).definition.hasRequirement(player, true, true)`.
    fn item_has_requirement(&mut self, id: i32) -> Result<bool>;
    /// `EquipHandler.unequip(player, slot, itemId)`.
    fn unequip(&mut self, slot: i32, id: i32) -> Result<()>;
    /// `player.equipment.add(Item(id, amount), true, slot)`.
    fn equip_add(&mut self, id: i32, amount: i32, slot: i32) -> Result<bool>;
    /// `player.dialogueInterpreter.sendDestroyItem(id, message)`.
    fn send_destroy_item(&mut self, id: i32, message: &str) -> Result<()>;
    /// ContentAPI `addDialogueAction(player, action)` of the pouch's destroy
    /// lambda, with its event item (id, amount) ([`bolt_pouch::destroy_action`]).
    fn add_pouch_destroy_action(&mut self, item: (i32, i32)) -> Result<()>;
    /// `InterfaceContainer.generateItems(player, items, options, iface,
    /// child, x, y, key)` of items (id, amount) or nulls (its answer, the
    /// key, is not used).
    #[allow(clippy::too_many_arguments)]
    fn generate_items(
        &mut self,
        items: &[Option<(i32, i32)>],
        options: &[&str],
        iface: i32,
        child: i32,
        x: i32,
        y: i32,
        key: i32,
    ) -> Result<()>;
    /// `player.achievementDiaryManager.finishTask(player, type, level,
    /// index)` of the diary type's ordinal.
    fn finish_diary_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()>;
}

/// `Skills.SMITHING`.
pub const SMITHING: i32 = 13;

/// `UseWithHandler.ITEM_TYPE`.
pub const ITEM_TYPE: i32 = 0;
