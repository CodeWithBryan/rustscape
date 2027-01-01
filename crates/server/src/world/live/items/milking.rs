//! CowMilkingPlugin and its BucketHandler in the live world
//! (`world::creatures::cow_milking`, replayed against the
//! equipment-registers oracle): the dairy cows' "milk" option, the
//! "steal-cowbell" option handler and a bucket used on a cow.
//!
//! The live world is `equipment_registers::Host` and `creatures::Host` for
//! this class only. `newInstance` puts the plugin on the two cow
//! definitions and on scenery's option handlers, and its BucketHandler in
//! `UseWithHandler.HANDLERS` (the first handler class there). The milking
//! pulse is a `CreaturePulse` the player's pulse manager runs (STANDARD):
//! its `update` runs every tick from the world's runner and its `stop`
//! (the animation reset) also when the manager stops it. The services of
//! the other classes of `world::creatures` and of the equipment registers
//! (salamanders, chinchompas, the hasta listener, the stray dog's
//! behaviour) are refused by name: none of them is installed. Sheep
//! shearing (super::sheep) and decanting (super::decant) are bound.
//! Of the two dialogues the plugin opens, 3807 (a cow milked without a
//! bucket or a pail) is the ported GillieGroatsDialogue, opened through the
//! player's interpreter as the original does; 70099 ("steal-cowbell", Cold
//! War) is the core's SimpleDialoguePlugin, registered live.
use super::{super::host::Live, Ctx, Node, P};
use crate::{
    definitions::{item::Shared, option_handler},
    inventory::item::Item as NativeItem,
    pulses,
    world::{
        combat_swing::{CombatStyle, Error, Graphics, Result},
        creatures::{self as cr, CreaturePulse, cow_milking},
        dragonfire::ItemValue,
        equipment_registers as er,
        packet_handlers::{
            Container as Held,
            use_with::{Event, HandlerData, OBJECT_TYPE, UseHandler},
        },
    },
};

/// The plugin's class.
pub const CLASS: &str = "content.global.handlers.npc.CowMilkingPlugin";
/// `BucketHandler`'s id among this world's use-with handlers.
pub const BUCKET_HANDLER: usize = 1;

/// The CowMilkingPlugin object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct CowPlugin;
impl option_handler::NativeOptionHandler for CowPlugin {}

/// The plugin's objects and running pulses.
#[derive(Default)]
pub struct MilkingWorld {
    /// The plugin (`this` of `newInstance`).
    pub plugin: Option<option_handler::Handle>,
    /// `new BucketHandler()`.
    pub bucket: Option<UseHandler>,
    /// The milking pulses, by their pulse object.
    pub pulses: Vec<(pulses::Handle, CreaturePulse<Live>)>,
    /// CowMilkingPlugin was registered at boot.
    pub registered: bool,
    /// DecantListener's use-with registrations made so far (super::decant).
    pub decant_uses: u8,
    /// The DecantingDialogue being handled (super::decant).
    pub decant_file: Option<crate::world::dialogue::File<Live>>,
    /// SheepBehavior's `defineListeners` is running (super::sheep).
    pub sheep_defining: bool,
    /// The sheared sheep's re-transform pulses (super::sheep).
    pub sheep_pulses: Vec<CreaturePulse<Live>>,
}

fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    fn milking_plugin(&mut self) -> option_handler::Handle {
        self.round
            .milking
            .plugin
            .get_or_insert_with(|| option_handler::Handler::new(CLASS, CowPlugin))
            .clone()
    }
    fn native_item(&self, (id, amount, charge): ItemValue) -> crate::inventory::item::Handle {
        Shared::new(NativeItem::new(id, amount, charge, &self.inner.items))
    }

    /// `CowMilkingPlugin.newInstance(null)` if the class scan names the
    /// plugin.
    pub fn install_cow_milking(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.initializable").contains(&CLASS) {
            return Ok(());
        }
        cow_milking::new_instance(self).map_err(|e| format!("{CLASS}: {e:?}"))?;
        self.round.milking.registered = true;
        Ok(())
    }

    /// `UseWithHandler.handle(event)` of a handler of this world.
    pub fn use_handler_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<Node>,
    ) -> Option<Result<bool>> {
        // CrestCombiningInteraction, PerfectGoldSmeltingHandler and
        // PerfectJewelryOnUseHandler (super::super::family_crest).
        if let Some(result) = self.family_crest_handle(handler, player, event) {
            return Some(result.map_err(|e| Error::Binding(format!("{e:?}"))));
        }
        match handler {
            // BucketHandler.handle: `(Scenery) event.getUsedWith()` holds,
            // the handler is keyed by OBJECT_TYPE.
            BUCKET_HANDLER => Some(cow_milking::bucket_handle(self, player)),
            // RockHammerHandler.handle and IcecoolerPlugin.handle
            // (super::super::slayer): `(NPC) event.getUsedWith()`.
            super::super::slayer::ROCK_HAMMER_HANDLER
            | super::super::slayer::ICE_COOLER_HANDLER => {
                let Node::Npc(npc) = &event.with else {
                    return Some(Err(Error::Binding(
                        "ClassCastException: (NPC) event.getUsedWith()".into(),
                    )));
                };
                Some(
                    self.slayer_use_handle(handler, player, &P(npc.clone()))
                        .map_err(bind),
                )
            }
            // BuglanternPlugin.LightLanternPlugin.handle (super::super::slayer):
            // `event.getUsedItem().getSlot()`.
            super::super::slayer::LANTERN_LIGHT_HANDLER => {
                let Node::Item(item) = &event.used else {
                    return Some(Err(Error::Binding(
                        "ClassCastException: event.getUsedItem()".into(),
                    )));
                };
                let slot = item.read().index;
                Some(self.lantern_light(player, slot).map_err(bind))
            }
            // SlayerHelmCraftPlugin.handle (super::super::slayer).
            super::super::slayer::HELM_CRAFT_HANDLER => {
                Some(self.slayer_helm_craft(player).map_err(bind))
            }
            // SmeltUseWithHandler.handle: FurnaceOptionPlugin's handle.
            super::smelting::SMELT_HANDLER => {
                Some(self.furnace_handle(player, &event.with).map_err(bind))
            }
            // PickaxeRepairPlugin.handle and GraniteSplittingPlugin.handle
            // (super::skill_items).
            super::skill_items::PICKAXE_REPAIR_HANDLER
            | super::skill_items::GRANITE_HANDLER
            | super::skill_items::ECTOPLASM_HANDLER
            | super::skill_items::GODSWORD_HILT_HANDLER
            | super::skill_items::FIRELIGHTER_HANDLER
            | super::skill_items::LAVA_SCALE_HANDLER
            | super::skill_items::ANTIFIRE_HANDLER
            | super::skill_items::IMP_JAR_HANDLER => {
                Some(self.skill_item_handle(handler, player, event).map_err(bind))
            }
            // SmithingPlugin.handle.
            super::smithing::SMITH_HANDLER => Some(self.anvil_use(player, event).map_err(bind)),
            // AmuletStringingPlugin.handle, ChiselLimestonePlugin.handle and
            // GemCutPlugin.handle.
            super::crafting_tools::AMULET_HANDLER
            | super::crafting_tools::LIMESTONE_HANDLER
            | super::crafting_tools::GEM_HANDLER => Some(
                self.crafting_tool_handle(handler, player, event)
                    .map_err(bind),
            ),
            // JewelleryCraftPlugin.handle.
            super::crafting_jewellery::JEWELLERY_HANDLER => {
                Some(self.jewellery_handle(player).map_err(bind))
            }
            // LeatherCraftPlugin.handle.
            super::crafting_leather::LEATHER_HANDLER => {
                Some(self.leather_handle(player, event).map_err(bind))
            }
            // ChocolateBarCutter.handle and MakeStewPlugin.handle.
            super::cooking_recipes::CHOCOLATE_HANDLER | super::cooking_recipes::STEW_HANDLER => {
                Some(
                    self.cooking_recipe_handle(handler, player, event)
                        .map_err(bind),
                )
            }
            // SoftclayPlugin.handle.
            super::ingredients::SOFTCLAY_HANDLER => {
                Some(self.softclay_handle(player, event).map_err(bind))
            }
            // PotteryPlugin.handle.
            super::crafting_pottery::WHEEL_HANDLER => {
                Some(self.pottery_wheel_handle(player, event).map_err(bind))
            }
            // FireUseHandler.handle.
            super::crafting_pottery::FIRE_HANDLER => {
                Some(self.pottery_oven_handle(player).map_err(bind))
            }
            // StuddedArmourPlugin, SnakeSkinPlugin and StitchCraftPlugin.
            super::crafting_armour::STUDS_HANDLER
            | super::crafting_armour::SKIN_HANDLER
            | super::crafting_armour::STITCH_HANDLER
            | super::crafting_armour::YAK_HANDLER => Some(
                self.crafting_armour_handle(handler, player, event)
                    .map_err(bind),
            ),
            // LanternCrafting, LightSourceLighter and SnelmCraftPlugin.
            super::crafting_lights::LANTERN_HANDLER
            | super::crafting_lights::LIGHTER_HANDLER
            | super::crafting_lights::SNELM_HANDLER => Some(
                self.crafting_lights_handle(handler, player, event)
                    .map_err(bind),
            ),
            // SpikyVambraces.handle.
            super::crafting_wares::VAMBRACES_HANDLER => {
                Some(self.crafting_ware_handle(player, event).map_err(bind))
            }
            // GrindItemPlugin.handle and HerbTarPlugin.handle.
            super::herblore_tools::GRIND_HANDLER | super::herblore_tools::TAR_HANDLER => Some(
                self.herblore_tool_handle(handler, player, event)
                    .map_err(bind),
            ),
            // RopeSwing.handle.
            super::agility::ROPE_SWING_HANDLER => Some(
                self.agility_rope_use(player, event)
                    .map_err(|e| Error::Binding(format!("{e:?}"))),
            ),
            // HuntingItemUseWithHandler.handle.
            super::hunter::USE_HANDLER => Some(self.hunter_use_handle(player, event).map_err(bind)),
            // SummoningCreationPlugin.ObeliskHandler.handle.
            super::summoning::OBELISK_HANDLER => Some(self.obelisk_use(player).map_err(bind)),
            // HouseServantPlugin.handle (super::super::servants).
            super::super::servants::HOUSE_SERVANT_HANDLER => {
                Some(self.servant_use(player, event).map_err(bind))
            }
            // The giant ent's and the bunyip's configureFamiliar handlers
            // (super::super::familiars::specials).
            super::super::familiars::specials::USE_WITH_HANDLER => Some(
                self.familiar_use_with(player, event)
                    .map_err(|e| Error::Binding(format!("{e:?}"))),
            ),
            // FamiliarFeedPlugin.handle (super::super::familiars::pets).
            super::super::familiars::pets::FEED_HANDLER => Some(
                self.pet_feed(player, event)
                    .map_err(|e| Error::Binding(format!("{e:?}"))),
            ),
            // BoneOfferPlugin.handle and ShieldBlessingPlugin.handle
            // (super::super::chapel).
            h @ (super::super::chapel::BONE_OFFER_HANDLER
            | super::super::chapel::SHIELD_BLESSING_HANDLER) => {
                Some(self.chapel_use(player, h, event).map_err(bind))
            }
            // ArmourStand.handle (super::super::benches).
            super::super::benches::ARMOUR_STAND_HANDLER => {
                Some(self.armour_stand_use(player, event).map_err(bind))
            }
            // AnimationRoom's UseWithHandler (super::warriors_guild).
            super::warriors_guild::ANIMATOR_HANDLER => {
                Some(self.wg_animator_use(player, event).map_err(bind))
            }
            // The gnome cooking UseWithHandlers (super::gnome_restaurant):
            // `event.used` an Item, `usedWith` an Item or the range.
            super::gnome_restaurant::USE_HANDLER_BASE
                ..=super::gnome_restaurant::USE_HANDLER_LAST => {
                let class = super::gnome_restaurant::use_class(handler)?;
                let Node::Item(used) = &event.used else {
                    return Some(Err(Error::Binding(
                        "ClassCastException: a gnome cooking handler's used node".into(),
                    )));
                };
                let used = {
                    let u = used.read();
                    (u.id(), u.amount())
                };
                let with = match &event.with {
                    Node::Item(i) => {
                        let i = i.read();
                        (i.id(), i.amount())
                    }
                    Node::Scenery(o) => (o.read().id, 1),
                    _ => {
                        return Some(Err(Error::Binding(
                            "a gnome cooking handler used with an entity".into(),
                        )));
                    }
                };
                Some(self.gnome_use(class, player, used, with).map_err(bind))
            }
            // SqirkJuicePlugin.handle (super::sorceress_garden):
            // `event.getUsedItem()` and `getBaseItem()` are Items.
            super::sorceress_garden::JUICE_HANDLER => {
                let (Node::Item(used), Node::Item(_)) = (&event.used, &event.with) else {
                    return Some(Err(Error::Binding(
                        "ClassCastException: SqirkJuicePlugin's (Item) event nodes".into(),
                    )));
                };
                let used = used.read().id();
                Some(self.garden_juice(player, used).map_err(bind))
            }
            // PickaxeOnRubble.handle (super::super::lost_tribe): the used
            // item's id.
            super::super::lost_tribe::RUBBLE_HANDLER => {
                let Node::Item(used) = &event.used else {
                    return Some(Err(Error::Binding(
                        "NullPointerException: event.getUsedItem()".into(),
                    )));
                };
                let used = used.read().id();
                Some(self.tlt_rubble(player, used).map_err(Error::Binding))
            }
            // GoblinMailPlugin.handle (super::super::gd_cutscene): the
            // event's used and base items.
            super::super::gd_cutscene::MAIL_HANDLER => {
                let (Node::Item(used), Node::Item(with)) = (&event.used, &event.with) else {
                    return Some(Err(Error::Binding(
                        "GoblinMailPlugin: an event node that is not an item".into(),
                    )));
                };
                let (used, with) = (used.read().id(), with.read().id());
                Some(self.gd_mail_use(player, used, with).map_err(Error::Binding))
            }
            // SeasonedSardinePlugin.handle (super::gertrudes_cat): the
            // event's used and base items.
            super::gertrudes_cat::SARDINE_HANDLER => {
                let (Node::Item(used), Node::Item(with)) = (&event.used, &event.with) else {
                    return Some(Err(Error::Binding(
                        "SeasonedSardinePlugin: an event node that is not an item".into(),
                    )));
                };
                let pair = |i: &crate::inventory::item::Handle| {
                    let i = i.read();
                    (i.id(), i.amount())
                };
                let (used, with) = (pair(used), pair(with));
                Some(
                    self.gc_sardine(player, used, with)
                        .map_err(|e| Error::Binding(format!("SeasonedSardinePlugin: {e:?}"))),
                )
            }
            // FishfoodPlugin.handle (super::super::draynor_manor).
            super::super::draynor_manor::FISHFOOD_HANDLER => Some(
                self.fishfood_use(player, event)
                    .map_err(|e| Error::Binding(format!("FishfoodPlugin: {e:?}"))),
            ),
            // BKCabbagePlugin.handle (super::super::black_knights_fortress).
            super::super::black_knights_fortress::CABBAGE_HANDLER => Some(
                self.bk_cabbage_use(player, event)
                    .map_err(|e| Error::Binding(format!("BKCabbagePlugin: {e:?}"))),
            ),
            // DSlayerDrainPlugin.handle (super::super::demon_slayer).
            super::super::demon_slayer::DRAIN_HANDLER => Some(
                self.ds_drain_use(player, event)
                    .map_err(|e| Error::Binding(format!("DSlayerDrainPlugin: {e:?}"))),
            ),
            // CertificatePlugin.handle (super::super::shield_of_arrav).
            super::super::shield_of_arrav::CERTIFICATE_HANDLER => Some(
                self.arrav_certificate_use(player, event)
                    .map_err(|e| Error::Binding(format!("CertificatePlugin: {e:?}"))),
            ),
            // RestlessGhostSkull.handle (super::super::restless_ghost).
            super::super::restless_ghost::SKULL_HANDLER => Some(
                self.restless_ghost_skull_use(player, event)
                    .map_err(|e| Error::Binding(format!("RestlessGhostSkull: {e:?}"))),
            ),
            // WigDyePlugin.handle (super::prince_ali_rescue): the event's
            // items are not read.
            super::prince_ali_rescue::WIG_HANDLER => Some(
                self.par_wig_dye(player)
                    .map_err(|e| Error::Binding(format!("WigDyePlugin: {e:?}"))),
            ),
            // CrandorMapPlugin.handle and DSMagicDoorPlugin.handle
            // (super::dragon_slayer): the used item's id.
            h @ (super::dragon_slayer::MAP_HANDLER | super::dragon_slayer::DOOR_HANDLER) => {
                let Node::Item(used) = &event.used else {
                    return Some(Err(Error::Binding(
                        "a Dragon Slayer handler used with a non-item".into(),
                    )));
                };
                let used = used.read().id();
                Some(
                    self.ds_use(h, player, used)
                        .map_err(|e| Error::Binding(format!("{e:?}"))),
                )
            }
            // KalphiteEntranceHandler's rope (super::dungeon_entrances).
            super::dungeon_entrances::ROPE_HANDLER => Some(
                self.kalphite_rope_use(player, event)
                    .map_err(|e| Error::Binding(format!("{e:?}"))),
            ),
            // CombinationRunePlugin.handle.
            super::runecrafting::COMBINATION_HANDLER => {
                Some(self.combination_rune_handle(player, event).map_err(bind))
            }
            _ => None,
        }
    }

    /// A milking pulse by identity: `Some` with whether the runner drops it.
    pub fn milking_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.round.milking.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut task) = pulses.remove(at);
        let result = task.update(self);
        if matches!(result, Ok(false)) {
            self.round.milking.pulses.push((handle, task));
        }
        Some(result.map_err(|e| format!("{e:?}")))
    }

    /// A content pulse a pulse manager stopped: the milking pulse's `stop()`
    /// override.
    pub fn content_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Result<()> {
        let pulses = &mut self.round.milking.pulses;
        let Some(at) = pulses.iter().position(|(h, _)| h.same(pulse)) else {
            // PyramidPlunderMinigame's pulses: Pulse.stop().
            if self.plunder_pulse_stopped(pulse) {
                return Ok(());
            }
            // BuildingUtils' build pulse: Pulse.stop().
            if self.house_build_stopped(pulse) {
                return Ok(());
            }
            // GenericItemSelect's open pulse: its stop() (closeSingleTab).
            if let Some(result) = self.item_select_stopped(pulse) {
                return result.map_err(bind);
            }
            // ChairBenchPlugin's seat: its stop() (unlock, stand).
            if let Some(result) = self.seat_stopped(pulse) {
                return result.map_err(bind);
            }
            // TeleTabInterface's making pulse: Pulse.stop().
            if self.study_stopped(pulse) {
                return Ok(());
            }
            // BoneOfferPlugin's offering pulse: Pulse.stop().
            if self.offering_stopped(pulse) {
                return Ok(());
            }
            // SmeltingPulse: SkillPulse.stop().
            if let Some(result) = self.smelting_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // SmithingPulse: SkillPulse.stop().
            if let Some(result) = self.smithing_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // StallThiefPulse: SkillPulse.stop().
            if let Some(result) = self.stall_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // TrapCreatePulse and TrapDismantlePulse: SkillPulse.stop().
            if let Some(result) = self.hunter_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // BNetPulse: SkillPulse.stop() (no animation reset).
            if let Some(result) = self.hunter_net_stopped(pulse) {
                return result.map_err(bind);
            }
            // The pump's and pedals' pulses: their stop()
            // (super::blast_furnace).
            if let Some(result) = self.blast_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // FalconryCatchPulse: its stop() (the animation reset, unlock).
            if let Some(result) = self.falconry_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // RuneCraftPulse: SkillPulse.stop() (no animation reset).
            if self.rune_craft_stopped(pulse) {
                return Ok(());
            }
            // BarbFishingPulse: SkillPulse.stop().
            if let Some(result) = self.barbarian_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // FireMakingPulse and BarbFirePulse: SkillPulse.stop().
            if let Some(result) = self.firemaking_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // HerblorePulse: SkillPulse.stop().
            if let Some(result) = self.herblore_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // DairyChurnPulse: SkillPulse.stop(); the anonymous pulses: the
            // base stop().
            if let Some(result) = self.cooking_recipe_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // GemCutPulse and ChiselLimestonePulse: SkillPulse.stop().
            if let Some(result) = self.crafting_tool_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // AmmoMouldOnFurnace's pulse: Pulse.stop().
            if let Some(result) = self.skill_item_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // JewelleryPulse: SkillPulse.stop().
            if let Some(result) = self.crafting_jewellery_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // CreatePulse.stop().
            if let Some(result) = self.summoning_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // The leather pulses: SkillPulse.stop().
            if let Some(result) = self.crafting_leather_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // WeavePulse: SkillPulse.stop().
            if let Some(result) = self.crafting_weaving_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // The studded and snakeskin pulses: SkillPulse.stop().
            if let Some(result) = self.crafting_armour_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // SnelmCraftPulse: SkillPulse.stop().
            if let Some(result) = self.crafting_lights_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // The pottery pulses: SkillPulse.stop().
            if let Some(result) = self.crafting_pottery_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // SpinningPulse: SkillPulse.stop(); SilverCraftingPulse: no
            // stop() override.
            if let Some(result) = self.crafting_station_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // BattlestaffListener's task and the two glass pulses: no
            // stop() override.
            if let Some(result) = self.crafting_ware_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // ShipTravelPulse: no stop() override.
            if let Some(result) = self.ships_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // Fishing Trawler's listener pulses: no stop() override.
            if let Some(result) = self.trawler_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // ZogreFletchingListeners' runTask: no stop() override.
            if let Some(result) = self.zogre_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // GrindItemPlugin's pulse and HerbTarPulse: SkillPulse.stop().
            if let Some(result) = self.herblore_tool_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // ShootingStarMiningPulse.stop().
            if let Some(result) = self.star_pulse_stopped(pulse) {
                return result.map_err(bind);
            }
            // WoodcuttingSkillPulse.stop().
            return match self.woodcutting_pulse_stopped(pulse) {
                Some(result) => result.map_err(bind),
                None => Ok(()),
            };
        };
        let (_, mut task) = pulses.remove(at);
        task.stop(self)
    }

    /// The milking pulses of a player who left stop with it.
    pub fn milking_logout(&mut self, node: usize) {
        self.round.milking.pulses.retain(|(handle, task)| {
            let owned = task
                .checks
                .iter()
                .flatten()
                .any(|player| player.node() == node);
            if owned {
                pulses::stop_base(handle);
            }
            !owned
        });
    }
}

impl er::Host for Live {
    fn equipment_subclass(&self, handler: &usize) -> Option<er::Subclass> {
        // The ChinchompaSwingHandler and SalamanderSwingHandler instances
        // (super::super::combat::equipment_handlers).
        self.content.equipment_handlers.get(handler).copied()
    }
    fn set_salamander_style(&mut self, handler: &usize, style: CombatStyle) {
        // The salamander instance's private `style` field.
        if let Some(er::Subclass::Salamander { style: field }) =
            self.content.equipment_handlers.get_mut(handler)
        {
            *field = style;
        }
    }
    fn equipment_remove(&mut self, player: &P, item: &Self::Item) -> Result<bool> {
        // player.getEquipment().remove(item).
        crate::world::live::equipment::remove(self, player, item).map_err(bind)
    }
    fn equipment_remove_value(&mut self, player: &P, item: ItemValue) -> Result<bool> {
        // player.getEquipment().remove(new Item(id, amount)).
        let item = self.native_item(item);
        crate::world::live::equipment::remove(self, player, &item).map_err(bind)
    }
    fn equipment_add(&mut self, _: &P, _: ItemValue, _: i32, _: bool, _: bool) -> Result<bool> {
        refuse("the equipment registers' equipment.add (HastaEquipListener)")
    }
    fn equipment_refresh(&mut self, _: &P) -> Result<()> {
        refuse("the equipment registers' equipment.refresh")
    }
    fn add_item_or_drop(&mut self, _: &P, _: i32, _: i32) -> Result<()> {
        refuse("the equipment registers' addItemOrDrop")
    }
    fn attribute_int(&mut self, player: &P, key: &str, default: i32) -> Result<i32> {
        // `getAttribute(player, key, default)` of an Int (DecantListener's
        // barbarian training); another type is the generic read's
        // ClassCastException.
        let attributes = self.inner.canonical(player).player.attributes();
        attributes
            .integer(key, default)
            .map_err(|_| bind("ClassCastException: the attribute"))
    }
    fn send_dialogue(&mut self, _: &P, _: &str) -> Result<()> {
        refuse("the equipment registers' sendDialogue (HastaEquipListener)")
    }
    fn on_equip(&mut self, _: &[i32]) -> Result<()> {
        refuse("HastaEquipListener.defineListeners")
    }
}

impl cr::Host for Live {
    fn potion(&self, id: i32) -> Option<cr::Potion> {
        // `Consumables.getConsumableById(id).consumable as? Potion`: the
        // row is the object's identity.
        let table = &self.round.eat.table;
        let row = table.lookup(id)?;
        let consumable = &table.rows[row].consumable;
        matches!(
            consumable.kind,
            crate::world::consumables::Kind::Potion | crate::world::consumables::Kind::BarbarianMix
        )
        .then(|| cr::Potion {
            identity: row,
            ids: consumable.ids.clone(),
        })
    }
    fn potion_ids(&self) -> Vec<i32> {
        self.round.eat.table.potions.clone()
    }
    fn keg_ids(&self) -> Vec<i32> {
        crate::world::brewing::all_keg_ids()
    }
    fn api_chat(&mut self, e: &P, text: &str) -> Result<()> {
        self.creature_chat(e, text)
    }
    fn api_animate(&mut self, e: &P, id: i32) -> Result<()> {
        self.creature_animate(e, id)
    }
    fn lock(&mut self, e: &P, ticks: i32) -> Result<()> {
        self.creature_lock(e, ticks)
    }
    fn unlock(&mut self, e: &P) -> Result<()> {
        self.creature_unlock(e)
    }
    fn force_walk(&mut self, e: &P, dest: [i32; 3], kind: &str) -> Result<()> {
        self.creature_force_walk(e, dest, kind)
    }
    fn quest_started(&mut self, player: &P, quest: &str) -> Result<bool> {
        // questRepository.getQuest(quest).isStarted(player)
        // (world::live::quests); an unregistered quest is a null.
        self.inner
            .quest_call(player, |h, me| {
                let object = crate::world::quests::repository::get_quest(
                    h,
                    crate::world::live::quests::ordinal(quest)?,
                )
                .ok_or(crate::world::quests::Error::Null)?;
                crate::world::quests::quest::is_started(h, object.definition(), me)
            })
            .map_err(bind)
    }
    fn inventory_contains(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        // Container.contains(id, amount): getAmount(id) >= amount.
        let node = Node::Player(player.0.clone());
        let inventory = Ctx(self).container(&node, Held::Inventory).map_err(bind)?;
        Ok(inventory.amount_id(id, &self.inner.items) >= amount)
    }
    fn inventory_remove(&mut self, player: &P, item: ItemValue) -> Result<bool> {
        let node = Node::Player(player.0.clone());
        let item = self.native_item(item);
        Ctx(self)
            .with_container(&node, Held::Inventory, |c, defs, ctx| {
                c.remove(Some(&item), None, true, defs, ctx)
            })
            .map_err(bind)
    }
    fn inventory_add(&mut self, player: &P, item: ItemValue) -> Result<bool> {
        let node = Node::Player(player.0.clone());
        let item = self.native_item(item);
        Ctx(self)
            .with_container(&node, Held::Inventory, |c, defs, ctx| {
                c.add(Some(&item), true, -1, defs, ctx)
            })
            .map_err(bind)
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        self.creature_free_slots(p)
    }
    fn has_option(&mut self, npc: &P, option: &str) -> Result<bool> {
        self.creature_has_option(npc, option)
    }
    fn npc_transform(&mut self, npc: &P, id: i32) -> Result<()> {
        self.creature_transform(npc, id)
    }
    fn npc_re_transform(&mut self, npc: &P) -> Result<()> {
        self.creature_re_transform(npc)
    }
    fn api_add_item(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI addItem: `inventory.add(Item(id, amount))`.
        cr::Host::inventory_add(self, player, (id, amount, 1000))
    }
    fn api_remove_item(&mut self, player: &P, item: ItemValue) -> Result<bool> {
        // ContentAPI removeItem(player, item): `inventory.remove(item)`.
        cr::Host::inventory_remove(self, player, item)
    }
    fn send_graphics(&mut self, _: Graphics, _: [i32; 3]) -> Result<()> {
        refuse("world::creatures' sendGraphics (chinchompa deaths)")
    }
    fn submit_creature(&mut self, pulse: CreaturePulse<Self>) -> Result<()> {
        // SheepBehavior's re-transform (super::sheep).
        self.submit_sheep_pulse(pulse)
    }
    fn run_creature_pulse(&mut self, player: &P, mut pulse: CreaturePulse<Self>) -> Result<()> {
        // player.getPulseManager().run(pulse): STANDARD. The pulse object
        // here runs every tick and `CreaturePulse.update` keeps the
        // original's own delay, checks and ticks.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            format!("{CLASS}$1"),
        ));
        let submitted = self
            .run_content_pulse(player, handle.clone(), |_| {
                pulse.start();
                pulse.running
            })
            .map_err(Error::Binding)?;
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round.milking.pulses.push((handle, pulse));
        }
        Ok(())
    }
    fn open_dialogue(&mut self, player: &P, id: i32, args: &[cr::DialogueArg]) -> Result<()> {
        // player.getDialogueInterpreter().open(id, args...): 3807 is the
        // ported GillieGroatsDialogue (world/content/lumbridge), which
        // takes her milking lesson on two arguments; 70099 (the Cold War
        // "steal-cowbell" message) is the core's SimpleDialoguePlugin. A
        // key with no ported plugin opens nothing here, where the original
        // would open it: refused by name.
        use crate::world::dialogue::Arg as D;
        let args: Vec<D<Live>> = args
            .iter()
            .map(|a| match a {
                cr::DialogueArg::Bool(b) => D::Bool(*b),
                cr::DialogueArg::Str(s) => D::Text(s.encode_utf16().collect()),
            })
            .collect();
        let interpreter = self.interpreter_of(player);
        let opened = interpreter.open(self, id, &args);
        self.inner.drain(player);
        match opened {
            Ok(true) => Ok(()),
            Ok(false) => refuse(&format!(
                "dialogue plugin {id} opened by CowMilkingPlugin (no ported plugin)"
            )),
            Err(e) => {
                self.end_refused_dialogue(player, &format!("{e:?}"));
                Err(bind(e))
            }
        }
    }
    fn open_decanting_dialogue(&mut self, player: &P, npc: &P) -> Result<()> {
        self.open_decanting(player, npc)
    }
    fn dialogue_npc(&mut self, _: &P, text: &str) -> Result<()> {
        self.decanting_line(true, text)
    }
    fn dialogue_player(&mut self, _: &P, text: &str) -> Result<()> {
        self.decanting_line(false, text)
    }
    fn decant_container(&mut self, player: &P) -> Result<(Vec<ItemValue>, Vec<ItemValue>)> {
        self.decant_inventory(player)
    }
    fn decant_calquat(&mut self, player: &P) -> Result<(Vec<ItemValue>, Vec<ItemValue>)> {
        self.decant_kegs(player)
    }
    fn is_keg(&mut self, id: i32) -> Result<bool> {
        Ok(crate::world::brewing::is_keg(id))
    }
    fn combine_kegs(&mut self, player: &P, used: &Self::Item, with: &Self::Item) -> Result<bool> {
        let held = |i: &Self::Item| {
            let i = i.read();
            crate::world::brewing::Held {
                id: i.id(),
                slot: i.index,
            }
        };
        self.calquat_decant(player, false, held(used), held(with))
            .map_err(Error::Binding)
    }
    fn pour_into_glass(
        &mut self,
        player: &P,
        glass: &Self::Item,
        keg: &Self::Item,
    ) -> Result<bool> {
        let held = |i: &Self::Item| {
            let i = i.read();
            crate::world::brewing::Held {
                id: i.id(),
                slot: i.index,
            }
        };
        self.calquat_decant(player, true, held(glass), held(keg))
            .map_err(Error::Binding)
    }
    fn on_npc(&mut self, ids: Option<&[i32]>, options: &[&str]) -> Result<()> {
        if self.round.milking.sheep_defining && ids.is_none() {
            return self.sheep_on_npc(options);
        }
        self.decant_on_npc(ids, options)
    }
    fn on_use_with(&mut self, used: &[i32], with: &[i32]) -> Result<()> {
        self.decant_on_use_with(used, with)
    }
    fn put_scenery_handler(&mut self, id: i32, key: &str) -> Result<()> {
        // SceneryDefinition.forId(id).getHandlers().put(key, this).
        let plugin = self.milking_plugin();
        let definition = self.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(plugin),
        );
        Ok(())
    }
    fn scenery_option_handler(&mut self, name: &str) -> Result<()> {
        // SceneryDefinition.setOptionHandler(name, this).
        let plugin = self.milking_plugin();
        option_handler::set_option_handler(
            &self.walk.scenery.defaults(),
            Some(name.into()),
            Some(plugin),
        );
        Ok(())
    }
    fn define_bucket_plugin(&mut self) -> Result<()> {
        // new BucketHandler(): UseWithHandler(1925).
        self.round.milking.bucket = Some(Shared::new(HandlerData {
            name: "BucketHandler".into(),
            allowed_nodes: Some(vec![cow_milking::BUCKET]),
            dynamic: false,
            handler: BUCKET_HANDLER,
        }));
        Ok(())
    }
    fn add_use_with_handler(&mut self, id: i32, kind: i32) -> Result<()> {
        debug_assert_eq!(kind, OBJECT_TYPE);
        let bucket = self.round.milking.bucket.clone().ok_or(Error::Null)?;
        self.item_actions
            .use_handlers
            .add_handler(id, kind, &bucket);
        Ok(())
    }
}
