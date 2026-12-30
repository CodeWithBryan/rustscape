//! Scenery options in the live world: `processSceneryAction`
//! (`world::scenery_action` through `world::scenery_runtime`, the legacy
//! `InteractPlugin.handle` walk and arrival) over the cache scene's objects,
//! scenery's InteractPlugin tables (`world::scenery_options`, with the global
//! handlers' option defaults and per-definition handlers) and the global
//! handlers' OptionHandlers (LadderManagingPlugin, LookAt, Search), which run
//! with the whole world right after the walking call that reached them
//! ([`super::global::HandlerCall`]).
use super::{host::Live, walk::WalkHost};
use crate::world::{
    doors::{Handle, Location},
    global_handlers::registry::OptionPlugin,
    legacy_interaction as legacy,
    player_walk::{Node, State},
    scenery_action::{self as action, Error, Result},
    scenery_node, scenery_options, scenery_runtime,
};
use rs09_game_core::java_lower::lowercase_root;

fn binding(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A player context for `Scenery.getChild(player)`: the player's varbit
/// (`VarbitDefinition.getValue`, `None` without a definition) or varp, read
/// through the canonical player's variables.
pub(super) struct Morphs<'a> {
    pub state: &'a mut State,
    pub frames: &'a mut std::collections::BTreeMap<Node, Vec<rs09_protocol::game::Frame>>,
    pub players: &'a std::collections::BTreeMap<Node, super::inner::Slot>,
    pub varbits: &'a std::sync::Arc<rs09_cache::archive::Archive>,
}
impl Morphs<'_> {
    fn read<T>(
        &mut self,
        player: usize,
        f: impl FnOnce(
            &mut crate::player::owned::VariableServices<
                '_,
                std::sync::Arc<rs09_cache::archive::Archive>,
            >,
            &crate::world::player_walk::NodeHandle,
        ) -> crate::player::variables::Result<T>,
    ) -> crate::definitions::scenery::Result<T> {
        let fail = |e: String| crate::definitions::scenery::Error::Binding(e);
        let slot = self
            .players
            .get(&player)
            .ok_or_else(|| fail(format!("Scenery.getChild: no player {player}")))?;
        let owner = slot.canonical.owner.clone();
        let mut assets = self.varbits.clone();
        slot.canonical
            .player
            .apply_variables(self.state, self.frames, &mut assets, |ctx| f(ctx, &owner))
            .map_err(|e| fail(format!("{e:?}")))
    }
}
impl crate::definitions::scenery::PlayerContext for Morphs<'_> {
    fn varbit(
        &mut self,
        id: i32,
        player: usize,
    ) -> crate::definitions::scenery::Result<Option<i32>> {
        use crate::player::variables::{self, Context};
        self.read(player, |ctx, owner| {
            let Some(definition) = ctx.definition(id)? else {
                return Ok(None);
            };
            variables::get_varbit_definition(ctx, Some(owner), Some(&definition)).map(Some)
        })
    }
    fn varp(&mut self, id: i32, player: usize) -> crate::definitions::scenery::Result<i32> {
        self.read(player, |ctx, owner| {
            crate::player::variables::get_varp(ctx, Some(owner), id)
        })
    }
}

impl Live {
    /// `processSceneryAction`.
    pub fn scenery_action(
        &mut self,
        node: Node,
        action: &rs09_protocol::game::ClientAction,
    ) -> Result<()> {
        self.with_walk_host(|state, host| {
            let request = action::Request::from_action(node, action).ok_or(Error::Null)?;
            host.walk.scenery_dispatch = true;
            let result = scenery_runtime::process(state, host, request);
            host.walk.scenery_dispatch = false;
            result
        })
    }
}

/// A scenery definition's OptionHandler this world runs: a global handler's
/// or a content plugin's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneryPlugin {
    Global(OptionPlugin),
    /// CowMilkingPlugin (super::items::milking).
    CowMilking,
    /// FurnaceOptionPlugin (super::items::smelting).
    Furnace,
    /// SmithingPlugin's anonymous OptionHandler (super::items::smithing).
    Anvil,
    /// ThievingOptionPlugin (super::items::stalls).
    Stall,
    /// FieldPickingPlugin (super::items::ingredients).
    Picking,
    /// ThievableChestPlugin (super::items::chests).
    Chest,
    /// ThievingGuidePlugin (super::items::rogues_den).
    RoguesDen,
    /// AncientCavern's whirlpool handler (super::items::agility::ancient_cavern).
    AncientCavern,
    /// SorceressGardenObject and SorceressApprenticePlugin
    /// (super::items::sorceress_garden).
    Garden(super::items::sorceress_garden::GardenPlugin),
    /// TollGateOptionPlugin and PrinceAliRescuePlugin
    /// (super::items::prince_ali_rescue).
    PrinceAli(crate::world::prince_ali_rescue::Class),
    /// LostTribeOptionHandler, SigmundChestHandler and CaveRockHandler
    /// (super::lost_tribe).
    LostTribe(super::lost_tribe::Class),
    /// LumberYardCratePlugin (super::items::gertrudes_cat).
    GertrudesCat,
    /// RomeoQuestPlugin (super::rj_cutscene).
    RomeoJuliet,
    /// GoblinDiplomacyPlugin's crates (super::gd_cutscene).
    GoblinDiplomacy,
    /// DragonSlayerPlugin (super::items::dragon_slayer).
    DragonSlayer,
    /// DoorManagingPlugin (super::items::doors).
    Door,
    /// PickableDoorHandler (super::items::pick_doors).
    PickDoor,
    /// The guild classes' scenery handlers (super::items::guild_doors).
    GuildDoor(crate::world::guild_doors::Guild),
    /// SlayerTowerPlugin and SlayerPlugin (super::items::slayer_entrances).
    SlayerEntrance(crate::world::slayer_entrances::Class),
    /// A ported content option handler plugin's scenery side
    /// (`content::scenery_option_handler`, super::ported): its class.
    Content(&'static str),
    /// The region access handlers (super::items::region_access).
    RegionAccess(crate::world::region_access::Class),
    /// EdgevilleNodePlugin (super::items::dungeon_entrances).
    DungeonEntrance(crate::world::dungeon_entrances::Class),
    /// WildernessLeverPlugin and KBDPlugin (super::items::wilderness_levers).
    WildernessLever(crate::world::wilderness_levers::Class),
    /// MageArenaPlugin (super::items::mage_arena).
    MageArena,
    /// PCObjectHandler (super::items::pest_control_game).
    PestControl,
    /// SpinSpinningWheelPlugin (super::items::crafting_stations).
    Wheel,
    /// FireOvenPlugin (super::items::crafting_pottery).
    Oven,
    /// StarChartPlugin's StarChartOptions (super::items::shooting_star).
    StarChart,
    /// The Warriors' Guild rooms' handlers (super::items::warriors_guild).
    WarriorsGuild(super::items::warriors_guild::WgRoom),
    /// DairyChurnOptionPlugin (super::items::cooking_recipes).
    Churn,
    /// WeaveOptionPlugin (super::items::crafting_weaving).
    Loom,
    /// CropHarvester and InspectionHandler (super::items::farming).
    Patch(super::items::farming::PatchPlugin),
    /// GnomeStrongholdCourse and BarbarianOutpostCourse (super::items::agility).
    Agility(super::items::agility::CoursePlugin),
    /// HunterPlugin (super::items::hunter).
    Hunter,
    /// RunecraftingPlugin (super::items::runecrafting).
    Runecrafting,
    /// MageTrainingArenaPlugin (super::items::mta).
    Mta,
    /// PortsObjectPlugin (super::items::ships).
    Ports,
    /// GrandExchangePlugin on the booth (super::ge).
    GrandExchange,
    /// ObeliskOptionPlugin (super::items::summoning).
    Obelisk,
    /// SummoningTrainingRoom (super::items::summoning).
    TrainingRoom,
    /// SpiritKyattOptionPlugin's scenery options (super::familiars::dialogues).
    KyattOption,
    /// HunterTracking's subclasses (super::items::tracking).
    Tracking(crate::world::hunter::tracking::Kind),
    /// PortalOptionPlugin (super::house).
    HousePortal,
    /// BuildOptionPlugin (super::furnish).
    HouseBuild,
    /// ConstructionDoorPlugin (super::house_doors).
    HouseDoor,
    /// LecternPlugin (super::study).
    HouseLectern,
    /// TelescopePlugin (super::study).
    HouseTelescope,
    /// PortalChamberPlugin (super::portal_chamber).
    HousePortalChamber,
    /// StaircasePlugin (super::stairs).
    HouseStairs,
    /// ChairBenchPlugin and FireplacePlugin (super::seats).
    HouseSeats,
    /// ClockPlugin, ShavingStandHandler, WardrobeHandler and CombatRing
    /// (super::bedroom).
    HouseBedroom,
    /// StorageOptionPlugin (super::storage).
    HouseStorage,
    /// ToolsPlugin and ClockmakersBenchPlugin (super::benches).
    HouseBenches,
}
impl SceneryPlugin {
    pub fn class(self) -> &'static str {
        match self {
            Self::Global(plugin) => plugin.class(),
            Self::CowMilking => super::items::milking::CLASS,
            Self::Furnace => crate::world::smelting::PLUGIN_CLASS,
            Self::Anvil => crate::world::smithing::OPTION_CLASS,
            Self::Stall => crate::world::thieving_stall::PLUGIN_CLASS,
            Self::Picking => crate::world::ingredients::PICKING_CLASS,
            Self::Chest => crate::world::thieving_chest::CLASS,
            Self::RoguesDen => crate::world::rogues_den::CLASS,
            Self::AncientCavern => crate::world::ancient_cavern::HANDLER_CLASS,
            Self::Garden(plugin) => plugin.class(),
            Self::PrinceAli(class) => class.class(),
            Self::LostTribe(class) => class.class(),
            Self::GertrudesCat => crate::world::gertrudes_cat::CRATE_CLASS,
            Self::RomeoJuliet => crate::world::romeo_juliet::BUSH_CLASS,
            Self::GoblinDiplomacy => crate::world::goblin_diplomacy::PLUGIN_CLASS,
            Self::DragonSlayer => crate::world::dragon_slayer::PLUGIN_CLASS,
            Self::Door => crate::world::door_option::CLASS,
            Self::PickDoor => crate::world::thieving_door::CLASS,
            Self::GuildDoor(guild) => guild.class(),
            Self::SlayerEntrance(class) => class.class(),
            Self::Content(class) => class,
            Self::RegionAccess(class) => class.class(),
            Self::DungeonEntrance(class) => class.class(),
            Self::WildernessLever(class) => class.class(),
            Self::MageArena => crate::world::mage_arena::PLUGIN_CLASS,
            Self::PestControl => super::items::pest_control_game::OBJECT_CLASS,
            Self::Wheel => crate::world::crafting_stations::WHEEL_CLASS,
            Self::Oven => crate::world::crafting_pottery::OVEN_CLASS,
            Self::StarChart => {
                "content.global.activity.shootingstar.StarChartPlugin$StarChartOptions"
            }
            Self::WarriorsGuild(room) => room.class(),
            Self::Churn => crate::world::cooking_recipes::CHURN_OPTION_CLASS,
            Self::Loom => crate::world::crafting_weaving::PLUGIN_CLASS,
            Self::Patch(plugin) => plugin.class(),
            Self::Agility(course) => course.class(),
            Self::Hunter => crate::world::hunter::PLUGIN_CLASS,
            Self::Runecrafting => crate::world::runecrafting::PLUGIN_CLASS,
            Self::Mta => crate::world::mta::PLUGIN_CLASS,
            Self::Ports => crate::world::ships::PORTS_CLASS,
            Self::GrandExchange => super::ge::PLUGIN_CLASS,
            Self::Obelisk => crate::world::summoning::creation::OBELISK_OPTION_CLASS,
            Self::TrainingRoom => crate::world::summoning::training_room::CLASS,
            Self::KyattOption => crate::world::summoning::dialogues::KYATT_OPTION_CLASS,
            Self::Tracking(kind) => crate::world::hunter::tracking::class_of(kind),
            Self::HousePortal => super::house::PORTAL_CLASS,
            Self::HouseBuild => super::furnish::BUILD_CLASS,
            Self::HouseDoor => crate::world::construction::door::CLASS,
            Self::HouseLectern => super::study::LECTERN_CLASS,
            Self::HouseTelescope => super::study::TELESCOPE_CLASS,
            Self::HousePortalChamber => crate::world::construction::portal::CLASS,
            Self::HouseStairs => crate::world::construction::stairs::CLASS,
            Self::HouseSeats => crate::world::construction::seats::CHAIR_CLASS,
            Self::HouseBedroom => crate::world::construction::bedroom::CLOCK_CLASS,
            Self::HouseStorage => crate::world::construction::storage::OPTION_CLASS,
            Self::HouseBenches => crate::world::construction::benches::TOOLS_CLASS,
        }
    }
    /// `isWalk()`: OptionHandler's true for a content plugin.
    pub fn is_walk(self) -> bool {
        match self {
            Self::Global(plugin) => plugin.is_walk(),
            Self::CowMilking
            | Self::Furnace
            | Self::Anvil
            | Self::Stall
            | Self::Picking
            | Self::Chest
            | Self::RoguesDen
            | Self::AncientCavern
            | Self::Garden(_)
            | Self::PrinceAli(_)
            | Self::LostTribe(_)
            | Self::GertrudesCat
            | Self::RomeoJuliet
            | Self::GoblinDiplomacy
            | Self::Door
            | Self::PickDoor
            | Self::GuildDoor(_)
            | Self::PestControl
            | Self::SlayerEntrance(_)
            | Self::Content(_)
            | Self::RegionAccess(_)
            | Self::DungeonEntrance(_)
            | Self::WildernessLever(_)
            | Self::Wheel
            | Self::Oven
            | Self::StarChart
            | Self::WarriorsGuild(_)
            | Self::Churn
            | Self::Loom
            | Self::Obelisk
            | Self::TrainingRoom
            | Self::KyattOption
            | Self::Patch(_)
            | Self::Agility(_)
            | Self::Tracking(_)
            | Self::HousePortal
            | Self::HouseBuild
            | Self::HouseDoor
            | Self::HouseLectern
            | Self::HouseTelescope
            | Self::HousePortalChamber
            | Self::HouseStairs
            | Self::HouseSeats
            | Self::HouseBedroom
            | Self::HouseStorage
            | Self::HouseBenches => true,
            // HunterPlugin.isWalk(): false.
            Self::Hunter => false,
            // DragonSlayerPlugin.isWalk(): false.
            Self::DragonSlayer => false,
            // RunecraftingPlugin.isWalk(): false.
            Self::Runecrafting => false,
            // MageArenaPlugin.isWalk(): false.
            Self::MageArena => false,
            // MageTrainingArenaPlugin.isWalk(): false.
            Self::Mta => false,
            // PortsObjectPlugin: OptionHandler's isWalk() true.
            Self::Ports => true,
            // GrandExchangePlugin: OptionHandler's isWalk() true.
            Self::GrandExchange => true,
        }
    }
    /// `isWalk(player, node)`: OptionHandler's false.
    pub fn is_walk_for(self) -> bool {
        match self {
            Self::Global(plugin) => plugin.is_walk_for(),
            Self::CowMilking
            | Self::Furnace
            | Self::Anvil
            | Self::Stall
            | Self::Picking
            | Self::Chest
            | Self::RoguesDen
            | Self::AncientCavern
            | Self::Garden(_)
            | Self::PrinceAli(_)
            | Self::LostTribe(_)
            | Self::GertrudesCat
            | Self::RomeoJuliet
            | Self::GoblinDiplomacy
            | Self::Door
            | Self::PickDoor
            | Self::GuildDoor(_)
            | Self::PestControl
            | Self::SlayerEntrance(_)
            | Self::Content(_)
            | Self::RegionAccess(_)
            | Self::DungeonEntrance(_)
            | Self::WildernessLever(_)
            | Self::Wheel
            | Self::Oven
            | Self::StarChart
            | Self::WarriorsGuild(_)
            | Self::Churn
            | Self::Loom
            | Self::Obelisk
            | Self::TrainingRoom
            | Self::KyattOption
            | Self::Patch(_)
            | Self::Agility(_)
            | Self::Tracking(_)
            | Self::HousePortal
            | Self::HouseBuild
            | Self::HouseDoor
            | Self::HouseLectern
            | Self::HouseTelescope
            | Self::HousePortalChamber
            | Self::HouseStairs
            | Self::HouseSeats
            | Self::HouseBedroom
            | Self::HouseStorage
            | Self::HouseBenches => false,
            // HunterPlugin.isWalk(player, node): a scenery is not an Item.
            Self::Hunter => true,
            // DragonSlayerPlugin.isWalk(player, node): not an Item.
            Self::DragonSlayer => true,
            // RunecraftingPlugin.isWalk(player, node): not an item.
            Self::Runecrafting => true,
            // MageArenaPlugin.isWalk(player, node): not an Item.
            Self::MageArena => true,
            // MageTrainingArenaPlugin.isWalk(player, node): not a GroundItem.
            Self::Mta => true,
            // PortsObjectPlugin: OptionHandler's isWalk(player, node) false.
            Self::Ports => false,
            // GrandExchangePlugin: OptionHandler's isWalk(player, node) false.
            Self::GrandExchange => false,
        }
    }
    /// `isDelayed(player)`: OptionHandler's true.
    pub fn is_delayed(self) -> bool {
        match self {
            Self::Global(plugin) => plugin.is_delayed(),
            Self::CowMilking
            | Self::Furnace
            | Self::Anvil
            | Self::Stall
            | Self::Picking
            | Self::Chest
            | Self::RoguesDen
            | Self::AncientCavern
            | Self::Garden(_)
            | Self::PrinceAli(_)
            | Self::LostTribe(_)
            | Self::GertrudesCat
            | Self::RomeoJuliet
            | Self::GoblinDiplomacy
            | Self::DragonSlayer
            | Self::Door
            | Self::PickDoor
            | Self::GuildDoor(_)
            | Self::PestControl
            | Self::SlayerEntrance(_)
            | Self::Content(_)
            | Self::RegionAccess(_)
            | Self::DungeonEntrance(_)
            | Self::WildernessLever(_)
            | Self::Wheel
            | Self::Oven
            | Self::StarChart
            | Self::WarriorsGuild(_)
            | Self::Churn
            | Self::Loom
            | Self::Patch(_)
            | Self::Agility(_)
            | Self::Hunter
            | Self::Obelisk
            | Self::TrainingRoom
            | Self::KyattOption
            | Self::Tracking(_)
            | Self::HousePortal
            | Self::HouseBuild
            | Self::HouseDoor
            | Self::HouseLectern
            | Self::HouseTelescope
            | Self::HousePortalChamber
            | Self::HouseStairs
            | Self::HouseSeats
            | Self::HouseBedroom
            | Self::HouseStorage
            | Self::HouseBenches => true,
            Self::Runecrafting => true,
            Self::MageArena => true,
            Self::Mta => true,
            Self::Ports => true,
            Self::GrandExchange => true,
        }
    }
}

impl WalkHost<'_> {
    /// The handler an option handler id of the scenery arena holds.
    pub fn scenery_handler(&self, id: usize) -> legacy::Result<SceneryPlugin> {
        let handler = self
            .walk
            .scenery
            .handler(id)
            .map_err(|e| legacy::Error::Binding(Some(format!("{e:?}"))))?;
        let handler = handler.read();
        if let Some(plugin) = handler.value::<OptionPlugin>() {
            return Ok(SceneryPlugin::Global(*plugin));
        }
        if handler
            .value::<super::items::milking::CowPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::CowMilking);
        }
        if handler
            .value::<super::items::smelting::FurnacePlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Furnace);
        }
        if handler
            .value::<super::items::smithing::AnvilPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Anvil);
        }
        if let Some(plugin) = handler.value::<super::items::farming::PatchPlugin>() {
            return Ok(SceneryPlugin::Patch(*plugin));
        }
        if handler
            .value::<super::items::stalls::StallPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Stall);
        }
        if handler
            .value::<super::items::ingredients::PickingPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Picking);
        }
        if handler
            .value::<super::items::chests::ChestPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Chest);
        }
        if let Some(plugin) = handler.value::<super::items::sorceress_garden::GardenPlugin>() {
            return Ok(SceneryPlugin::Garden(*plugin));
        }
        if let Some(plugin) = handler.value::<super::items::prince_ali_rescue::ParPlugin>() {
            return Ok(SceneryPlugin::PrinceAli(plugin.0));
        }
        if let Some(plugin) = handler.value::<super::lost_tribe::TltPlugin>() {
            return Ok(SceneryPlugin::LostTribe(plugin.0));
        }
        if handler
            .value::<super::items::gertrudes_cat::CratePlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::GertrudesCat);
        }
        if handler.value::<super::rj_cutscene::BushPlugin>().is_some() {
            return Ok(SceneryPlugin::RomeoJuliet);
        }
        if handler.value::<super::gd_cutscene::GdPlugin>().is_some() {
            return Ok(SceneryPlugin::GoblinDiplomacy);
        }
        if handler
            .value::<super::items::dragon_slayer::DsPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::DragonSlayer);
        }
        if handler
            .value::<super::items::rogues_den::DenPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::RoguesDen);
        }
        if handler
            .value::<super::items::agility::ancient_cavern::CavernPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::AncientCavern);
        }
        if handler
            .value::<crate::world::door_option::Program>()
            .is_some()
        {
            return Ok(SceneryPlugin::Door);
        }
        if handler
            .value::<super::items::pick_doors::PickDoorPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::PickDoor);
        }
        if let Some(plugin) = handler.value::<super::items::guild_doors::GuildDoorPlugin>() {
            return Ok(SceneryPlugin::GuildDoor(plugin.0));
        }
        if handler
            .value::<super::items::mage_arena::MageArenaPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::MageArena);
        }
        if handler
            .value::<super::items::pest_control_game::PcObjectPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::PestControl);
        }
        if let Some(plugin) =
            handler.value::<super::items::slayer_entrances::SlayerEntrancePlugin>()
        {
            return Ok(SceneryPlugin::SlayerEntrance(plugin.0));
        }
        if let Some(plugin) =
            handler.value::<super::ported::priest_in_peril_option_plugin::ContentSceneryHandler>()
        {
            return Ok(SceneryPlugin::Content(plugin.class));
        }
        if let Some(plugin) =
            handler.value::<super::items::dungeon_entrances::DungeonEntrancePlugin>()
        {
            return Ok(SceneryPlugin::DungeonEntrance(plugin.0));
        }
        if let Some(plugin) =
            handler.value::<super::items::wilderness_levers::WildernessLeverPlugin>()
        {
            return Ok(SceneryPlugin::WildernessLever(plugin.0));
        }
        if let Some(plugin) = handler.value::<super::items::region_access::RegionAccessPlugin>() {
            return Ok(SceneryPlugin::RegionAccess(plugin.0));
        }
        if handler
            .value::<super::items::crafting_stations::WheelPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Wheel);
        }
        if handler
            .value::<super::items::crafting_pottery::OvenPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Oven);
        }
        if handler
            .value::<super::items::shooting_star::StarChartOptions>()
            .is_some()
        {
            return Ok(SceneryPlugin::StarChart);
        }
        if let Some(room) = handler.value::<super::items::warriors_guild::WgScenery>() {
            return Ok(SceneryPlugin::WarriorsGuild(room.0));
        }
        if handler
            .value::<super::items::cooking_recipes::ChurnPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Churn);
        }
        if handler
            .value::<super::items::crafting_weaving::WeavePlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Loom);
        }
        if handler
            .value::<super::items::hunter::HunterPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Hunter);
        }
        if let Some(plugin) = handler.value::<super::items::tracking::TrackingPlugin>() {
            return Ok(SceneryPlugin::Tracking(plugin.0));
        }
        if let Some(course) = handler.value::<super::items::agility::CoursePlugin>() {
            return Ok(SceneryPlugin::Agility(*course));
        }
        if handler
            .value::<super::items::runecrafting::RunecraftingPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Runecrafting);
        }
        if handler.value::<super::items::mta::MtaPlugin>().is_some() {
            return Ok(SceneryPlugin::Mta);
        }
        if handler
            .value::<super::items::ships::PortsPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Ports);
        }
        if handler.value::<super::ge::BoothPlugin>().is_some() {
            return Ok(SceneryPlugin::GrandExchange);
        }
        if handler
            .value::<super::items::summoning::ObeliskPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::Obelisk);
        }
        if handler
            .value::<super::items::summoning::RoomPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::TrainingRoom);
        }
        if handler
            .value::<super::familiars::dialogues::KyattPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::KyattOption);
        }
        if handler.value::<super::house::PortalPlugin>().is_some() {
            return Ok(SceneryPlugin::HousePortal);
        }
        if handler.value::<super::furnish::BuildPlugin>().is_some() {
            return Ok(SceneryPlugin::HouseBuild);
        }
        if handler
            .value::<super::house_doors::HouseDoorPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::HouseDoor);
        }
        if handler
            .value::<super::portal_chamber::PortalChamberPlugin>()
            .is_some()
        {
            return Ok(SceneryPlugin::HousePortalChamber);
        }
        if handler.value::<super::stairs::StaircasePlugin>().is_some() {
            return Ok(SceneryPlugin::HouseStairs);
        }
        if handler.value::<super::seats::SeatsPlugin>().is_some() {
            return Ok(SceneryPlugin::HouseSeats);
        }
        if handler.value::<super::bedroom::BedroomPlugin>().is_some() {
            return Ok(SceneryPlugin::HouseBedroom);
        }
        if handler.value::<super::storage::StoragePlugin>().is_some() {
            return Ok(SceneryPlugin::HouseStorage);
        }
        if handler.value::<super::benches::BenchesPlugin>().is_some() {
            return Ok(SceneryPlugin::HouseBenches);
        }
        if handler.value::<super::study::StudyPlugin>().is_some() {
            return Ok(if handler.label() == super::study::TELESCOPE_CLASS {
                SceneryPlugin::HouseTelescope
            } else {
                SceneryPlugin::HouseLectern
            });
        }
        Err(legacy::Error::Binding(Some(
            "not ported in the live world: a scenery option handler that is not a global handler (other content)".into(),
        )))
    }
}

impl scenery_runtime::Bindings for WalkHost<'_> {
    fn scenery_object(
        &mut self,
        _: &mut State,
        x: i32,
        y: i32,
        z: i32,
        id: i32,
        shape: i32,
    ) -> Result<Option<Handle>> {
        self.walk
            .scene
            .context(&mut self.walk.maps)
            .object(Location::new(x, y, z), id, shape)
            .map_err(|e| Error::Binding(e.0))
    }
    fn scenery_construct(&mut self, _: &mut State, _: i32, _: Location) -> Result<Handle> {
        Err(Error::Binding(
            "not ported in the live world: the hardcoded constructed scenery of processSceneryAction".into(),
        ))
    }
    fn scenery_child(
        &mut self,
        state: &mut State,
        object: &Handle,
        player: Node,
    ) -> Result<Option<Handle>> {
        let mut morphs = Morphs {
            state,
            frames: self.frames,
            players: self.players,
            varbits: self.varbits,
        };
        scenery_node::child(
            &mut self.walk.scene.definitions,
            &mut morphs,
            object,
            Some(player),
        )
        .map(Some)
        .map_err(binding)
    }
    fn scenery_interaction(
        &mut self,
        state: &mut State,
        object: &Handle,
    ) -> Result<scenery_options::Captured> {
        let registry = self.walk.scenery.clone();
        registry
            .initialize(state, &mut self.walk.scene.definitions, object, |t| {
                Ok(lowercase_root(t))
            })
            .map_err(binding)?;
        registry.capture(state, object).map_err(binding)
    }
    fn scenery_varbit(&mut self, state: &mut State, id: i32) -> Result<Option<i32>> {
        // VarbitDefinition.forObjectID: the cache's definition, by its own id.
        let mut assets = self.varbits.clone();
        let definition = state
            .identity()
            .varbits()
            .for_object_id(id, &mut assets)
            .map_err(binding)?;
        Ok(Some(definition.read().id))
    }
    fn scenery_listeners(
        &mut self,
        state: &mut State,
        id: i32,
        option: Option<String>,
        player: Node,
        object: &Handle,
    ) -> Result<bool> {
        // InteractionListeners.run(id, SCENERY, option, player, node) of an
        // `on` listener or a defineInteraction script: the run itself (the weak scripts, the lock check,
        // the option, the walk and the arrival's lambda) needs the whole
        // world, so it is deferred to right after this packet's kernel
        // returns (`Live::scenery_listener_run`); its answer, false only
        // for an interaction-locked player, is computed here. With no
        // listener registered the answer is false.
        let registry = self.walk.interactions.clone().ok_or(Error::Null)?;
        let text: Vec<u16> = option.as_deref().unwrap_or("null").encode_utf16().collect();
        let scenery = crate::world::interaction_listeners::Kind::Scenery;
        let casing = super::global::RootCasing;
        let listener = registry
            .get(&casing, id, scenery.ordinal(), &text)
            .is_some()
            || registry
                .get_generic(&casing, &text, scenery.ordinal())
                .is_some();
        // defineInteraction's metadata: an interaction script installed in
        // the player's ScriptProcessor and the walk to the object, made by
        // the same deferred run. Only a handler this world runs
        // (super::scripts: the gathering listeners' and the bank booths',
        // chests' and deposit boxes'); any other stays refused by name.
        let script = !listener
            && match registry.metadata(&casing, id, scenery, &text) {
                Some(meta) if Live::script_installed(&meta.read().function) => true,
                Some(_) => {
                    return Err(Error::Binding(
                        "not ported in the live world: InteractionListeners' defineInteraction scripts for scenery other than the gathering listeners' and the bank booths', chests' and deposit boxes'".into(),
                    ));
                }
                None => false,
            };
        if listener || script {
            let owner = state.retain_node(player).map_err(binding)?;
            let locks = state.locks(&owner).map_err(binding)?;
            let locked = locks
                .is_kind_locked(
                    crate::world::action_locks::Kind::Interaction,
                    state,
                    &mut crate::world::action_locks::Clock,
                )
                .map_err(binding)?;
            self.deferred.push(super::walk::Deferred::SceneryListener {
                player: owner,
                id,
                option: text,
                object: object.clone(),
            });
            return Ok(!locked);
        }
        self.not_ported.default_answer(
            "InteractionListeners for scenery (none registered for the option: false)",
        );
        Ok(false)
    }
    fn scenery_plugin(&mut self, _: &mut State, player: Node, object: &Handle) -> Result<bool> {
        // PluginInteractionManager.handle: a content plugin the original
        // registers for this object (crate::world::door_claims, from the
        // booted original) is asked before the option handler and its walk,
        // whatever the option; it is not ported, so the click is refused
        // here, before any walk.
        let id = object.read().id;
        // FogInteractionHandler's ladders: its handle (the ClimbPulse) runs
        // with the whole world right after this call and answers true
        // (super::items::fist_of_guthix).
        if self.walk.fog_ladders && crate::world::fist_of_guthix::LADDERS.contains(&id) {
            self.deferred
                .push(super::walk::Deferred::FogLadder(player, object.clone()));
            return Ok(true);
        }
        // GnomeStrongholdLadderListener (1747, 1746): false at once for any
        // other ladder, so the option handler runs; its handle for the two
        // at 2408,3435 runs with the whole world right after this call
        // (super::items::region_access) and answers true.
        if self.walk.gnome_ladders && crate::world::region_access::LADDERS.contains(&id) {
            let node = {
                let o = object.read();
                crate::world::region_access::Node {
                    id,
                    location: o.location.coordinates(),
                    rotation: o.rotation,
                }
            };
            if !crate::world::region_access::ladder_is_this(&node) {
                return Ok(false);
            }
            self.deferred
                .push(super::walk::Deferred::GnomeLadder(player, object.clone()));
            return Ok(true);
        }
        if let Some(owner) = crate::world::door_claims::plugin(id) {
            return Err(Error::Binding(format!(
                "not ported in the live world: PluginInteractionManager's {owner} for scenery {id}"
            )));
        }
        self.not_ported.default_answer(
            "PluginInteractionManager for scenery (no plugin registered for the object: false)",
        );
        Ok(false)
    }
}
