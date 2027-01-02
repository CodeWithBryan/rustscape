//! The state of the systems installed in the live world after the NPC class
//! overrides and the dragons: the dialogue interpreter per player and its
//! content (super::talk), the content listeners' walk to an NPC
//! ([`Approaches`]), input prompts, the bank (super::bank), shops, trade and
//! requests, following (super::follow). Each part lives in its own module; this
//! is only the world's holder of their state.
use crate::world::{
    doors::Location,
    interaction::OptionHandle,
    interaction_listeners::{Arrival, Function},
};
use std::collections::HashMap;

/// The content listeners' movement pulses (`InteractionListeners.run`'s
/// `MovementPulse(player, node, flag, destOverride)`): each is a movement of
/// the canonical state whose arrival is an [`crate::world::interaction::Approach`]
/// carrying a fresh option handle; the walk host finds the arrival here by
/// that handle's identity and the world runs it right after the walking call
/// (super::talk).
#[derive(Default)]
pub struct Approaches {
    /// The pending arrivals.
    pub arrivals: Vec<PendingArrival>,
    /// A destination override's answer, by the token the movement carries
    /// (`DestinationService::Override(token)`), with its function.
    pub destinations: HashMap<usize, (Function, Option<Location>)>,
    /// The token of each player's latest override (its earlier one is
    /// dropped when a new movement is made).
    pub player_tokens: HashMap<usize, usize>,
    pub next_token: usize,
}

/// What runs when an approach arrives.
pub enum Pending {
    /// `InteractionListeners.run`'s movement pulse body.
    Listener(Arrival<super::items::Node, super::items::Node>),
    /// `UseWithHandler.run`'s movement pulse body (`UseWithHandler$1`).
    UseWith(crate::world::packet_handlers::use_with::Body<super::items::Node>),
    /// AgilityHandler.walk's movement pulse body (`AgilityHandler$7`).
    Agility(crate::world::agility::AgilityPulse),
    /// GnomeStrongholdLadderListener's MovementPulse body
    /// (super::items::region_access).
    GnomeLadder(crate::world::region_access::LadderClimb),
    /// WildernessDitchPlugin's MovementPulse body: the ditch and its handle
    /// (super::items::region_access).
    Ditch(
        crate::world::region_access::Node,
        crate::world::doors::Handle,
    ),
}

/// A pending arrival: its option handle (the identity the walk host finds
/// it by), the player node, the body, and the lease of a scene object
/// target's canonical node.
pub struct PendingArrival {
    pub option: OptionHandle,
    pub player: usize,
    pub pending: Pending,
    pub lease: Option<crate::world::player_walk::NodeHandle>,
}

/// The holder of this install round's state ([`super::host::Live::round`]).
#[derive(Default)]
pub struct Round {
    /// `Graphics.send` at a location (super::graphics).
    pub graphics: super::graphics::GraphicFlags,
    pub talk: super::talk::TalkWorld,
    /// Tutorial Island's pulses (super::tutorial).
    pub tutorial: super::tutorial::TutorialWorld,
    pub trade: super::trading::TradeWorld,
    pub follow: super::follow::FollowWorld,
    pub eat: super::eating::EatWorld,
    pub magic: super::magic::MagicWorld,
    /// The content use-with handlers (super::items::everyday).
    pub everyday: super::items::everyday::EverydayWorld,
    /// Five small item-on-object listeners (super::items::withobject).
    pub with_object: super::items::withobject::WithObjectWorld,
    /// WoodcuttingSkillPulse (super::items::woodcutting).
    pub woodcutting: super::items::woodcutting::WoodcuttingWorld,
    /// MiningListener and ProspectListener (super::items::mining).
    pub mining: super::items::mining::MiningWorld,
    /// Shooting stars (super::items::shooting_star).
    pub stars: super::items::shooting_star::StarWorld,
    /// The Warriors' Guild (super::items::warriors_guild).
    pub wg: super::items::warriors_guild::WgWorld,
    /// FishingNPC's attributes (super::fishing_spots).
    pub fishing_spots: super::fishing_spots::FishingSpotWorld,
    /// Barbarian fishing (super::items::barbarian).
    pub barbarian: super::items::barbarian::BarbarianWorld,
    /// Pickpockets' tables (super::items::pickpocket).
    pub pickpocket: super::items::pickpocket::PickpocketWorld,
    /// Firemaking (super::items::firemaking).
    pub firemaking: super::items::firemaking::FiremakingWorld,
    /// The cooking recipes' pulses (super::items::cooking_recipes).
    pub cooking_recipes: super::items::cooking_recipes::RecipesWorld,
    /// HerblorePulse (super::items::herblore).
    pub herblore: super::items::herblore::HerbloreWorld,
    /// GrindItemPlugin and HerbTarPlugin with their pulses
    /// (super::items::herblore_tools).
    pub herblore_tools: super::items::herblore_tools::ToolsWorld,
    /// GemCutPulse and ChiselLimestonePulse (super::items::crafting_tools).
    pub crafting_tools: super::items::crafting_tools::CraftingToolsWorld,
    /// AmmoMouldOnFurnace's pulses (super::items::skill_items).
    pub skill_items: super::items::skill_items::SkillItemsWorld,
    /// The battlestaff task and the two glass pulses
    /// (super::items::crafting_wares).
    pub crafting_wares: super::items::crafting_wares::CraftingWaresWorld,
    /// FarmingPatchZone (super::items::patch_zone).
    pub patch_zone: super::items::patch_zone::PatchZoneWorld,
    /// SmokeDungeon's players and pulse (super::items::smoke_dungeon).
    pub smoke: super::items::smoke_dungeon::SmokeWorld,
    /// DesertZone's players and heat pulse (super::items::desert_zone).
    pub desert: super::items::desert_zone::DesertWorld,
    /// Fishing Trawler's state (super::items::fishing_trawler).
    pub trawler: super::items::fishing_trawler::TrawlerWorld,
    /// The Mage Arena's pulses (super::items::mage_arena).
    pub mage_arena: super::items::mage_arena::MageArenaWorld,
    /// The Pest Control game's state (super::items::pest_control_game).
    pub pest_control: super::items::pest_control_game::PcWorld,
    /// The Mage Training Arena's statics (super::items::mta).
    pub mta: super::items::mta::MtaWorld,
    /// ZogreFletchingListeners' runTask pulses (super::items::fletching_zogre).
    pub zogre: super::items::fletching_zogre::ZogreWorld,
    /// The activity and cutscene framework (super::activities).
    pub activities: super::activities::ActivityWorld,
    pub ds_cutscene: super::ds_cutscene::DsCutsceneWorld,
    /// Romeo & Juliet's cutscenes, dialogues and bushes (super::rj_cutscene).
    pub rj_cutscene: super::rj_cutscene::RjWorld,
    /// Goblin Diplomacy's changing-room pulses (super::gd_cutscene).
    pub gd_cutscene: super::gd_cutscene::GdWorld,
    /// Demon Slayer's cutscene fields, NPC classes and pulses
    /// (super::dsl_cutscene).
    pub dsl_cutscene: super::dsl_cutscene::DslWorld,
    /// ObeliskOptionPlugin and CreatePulse (super::items::summoning).
    pub summoning: super::items::summoning::SummoningWorld,
    /// JewelleryPulse (super::items::crafting_jewellery).
    pub crafting_jewellery: super::items::crafting_jewellery::CraftingJewelleryWorld,
    /// The three leather pulses (super::items::crafting_leather).
    pub crafting_leather: super::items::crafting_leather::CraftingLeatherWorld,
    /// The Gnome Stronghold course (super::items::agility).
    pub agility: super::items::agility::AgilityWorld,
    /// WallBeastNTrigger's restore pulses and the holes' creation
    /// (super::wall_beast).
    pub wall_beast: super::wall_beast::WallBeastWorld,
    /// Plague City's listeners (super::plague_city).
    pub plague_city: super::plague_city::PlagueCityWorld,
    /// The Lost Tribe's pulses (super::lost_tribe).
    pub lost_tribe: super::lost_tribe::LostTribeWorld,
    /// The Fremennik Trials' listeners, NPCs and pulses
    /// (super::fremennik_trials).
    pub fremennik_trials: super::fremennik_trials::FremennikTrialsWorld,
    /// The weave plugin and WeavePulse (super::items::crafting_weaving).
    pub crafting_weaving: super::items::crafting_weaving::CraftingWeavingWorld,
    /// StudArmourPulse and SnakeSkinPulse (super::items::crafting_armour).
    pub crafting_armour: super::items::crafting_armour::CraftingArmourWorld,
    /// The extinguisher and SnelmCraftPulse (super::items::crafting_lights).
    pub crafting_lights: super::items::crafting_lights::CraftingLightsWorld,
    /// PotteryPulse and FirePotteryPulse (super::items::crafting_pottery).
    pub crafting_pottery: super::items::crafting_pottery::CraftingPotteryWorld,
    /// The wheel plugin, SpinningPulse, SilverCraftingPulse and the
    /// furnaces (super::items::crafting_stations).
    pub crafting_stations: super::items::crafting_stations::CraftingStationsWorld,
    /// Cooking (super::items::cooking).
    pub cooking: super::items::cooking::CookingWorld,
    /// CowMilkingPlugin (super::items::milking).
    pub milking: super::items::milking::MilkingWorld,
    /// ThievableChestPlugin and its trap pulse (super::items::chests).
    pub chests: super::items::chests::ChestWorld,
    /// RangingGuildPlugin's ArcheryCompetitionPulses (super::items::ranging_guild).
    pub ranging: super::items::ranging_guild::RangingWorld,
    /// ShipTravelPulses (super::items::ships).
    pub ships: super::items::ships::ShipsWorld,
    /// PlunderData and PyramidPlunderMinigame's pulses
    /// (super::items::pyramid_plunder).
    pub plunder: super::items::pyramid_plunder::PlunderWorld,
    /// ThievingGuidePlugin's pulses (super::items::rogues_den).
    pub rogues_den: super::items::rogues_den::DenWorld,
    /// The Gnome Restaurant (super::items::gnome_restaurant).
    pub gnome: super::items::gnome_restaurant::GnomeWorld,
    /// PyreSiteListener's used sites, rituals and spirits
    /// (super::items::pyre_site).
    pub pyre: super::items::pyre_site::PyreWorld,
    /// The Sorceress's Garden (super::items::sorceress_garden).
    pub garden: super::items::sorceress_garden::GardenWorld,
    /// Prince Ali Rescue's content (super::items::prince_ali_rescue).
    pub prince_ali: super::items::prince_ali_rescue::RescueWorld,
    /// Dragon Slayer's content (super::items::dragon_slayer).
    pub dragon_slayer: super::items::dragon_slayer::DsWorld,
    pub ingredients: super::items::ingredients::IngredientsWorld,
    /// DoorManagingPlugin, the door pulses and the "autowalk" logout
    /// listeners (super::items::doors).
    pub doors: super::items::doors::DoorWorld,
    /// The PickableDoorHandler plugin (super::items::pick_doors).
    pub pick_doors: Option<crate::definitions::option_handler::Handle>,
    /// ThievingOptionPlugin and StallThiefPulse (super::items::stalls).
    pub stalls: super::items::stalls::StallWorld,
    /// The farming handlers' pulses (super::items::farming).
    pub farming: super::items::farming::FarmWorld,
    /// RunecraftingPlugin and EssenceTeleport (super::items::runecrafting).
    pub runecrafting: super::items::runecrafting::RunecraftingWorld,
    /// FurnaceOptionPlugin and SmeltingInterface (super::items::smelting).
    pub smelting: super::items::smelting::SmeltingWorld,
    /// SmithingPlugin and SmithingInterface (super::items::smithing).
    pub smithing: super::items::smithing::SmithingWorld,
    /// The region access handlers (super::items::region_access).
    pub access: super::items::region_access::AccessWorld,
    /// KalphiteEntranceHandler's teleport pulses
    /// (super::items::dungeon_entrances).
    pub dungeon_pulses: Vec<super::items::dungeon_entrances::TeleportPulse>,
    /// The Wilderness levers' pulses with the player's node
    /// (super::items::wilderness_levers).
    pub wilderness_pulses: Vec<(
        crate::pulses::Handle,
        usize,
        super::items::wilderness_levers::Task,
    )>,
    /// `ServerConstants.SECOND_BANK`.
    pub second_bank: bool,
}

impl super::host::Live {
    /// A pulse this round submitted to `GameWorld.Pulser`, by identity:
    /// `Some` with whether it finished.
    pub fn round_pulse_body(
        &mut self,
        pulse: &crate::pulses::Handle,
    ) -> Option<Result<bool, String>> {
        if let Some(result) = self.trade_pulse(pulse) {
            return Some(result.map_err(|e| format!("{e:?}")));
        }
        None
    }
    /// A player left the world: what this round keeps for it goes.
    pub fn round_logout(&mut self, node: usize) {
        self.magic_logout(node);
        self.familiar_forget(node);
        self.harold_forget(node);
        self.desert_treasure_logout(node);
        self.horror_from_the_deep_logout(node);
        self.waterfall_quest_logout(node);
        self.witchs_house_logout(node);
        self.troll_stronghold_logout(node);
        self.family_crest_logout(node);
        self.scorpion_catcher_logout(node);
        self.tree_gnome_village_logout(node);
        self.nature_spirit_logout(node);
        self.creature_of_fenkenstrain_logout(node);
        self.gertrudes_cat_forget(node);
        self.vampire_slayer_logout(node);
        self.pirates_treasure_logout(node);
        self.restless_ghost_logout(node);
        self.ernest_the_chicken_logout(node);
        self.imp_catcher_logout(node);
        self.demon_slayer_logout(node);
        self.dsl_logout(node);
        self.draynor_manor_logout(node);
        self.black_knights_fortress_logout(node);
        // DigSpadeHandler's pending dig pulses of the player (Pulse(1,
        // player): its checked node is gone, so it stops).
        self.round
            .everyday
            .world_pulses
            .retain(|(owner, _, _)| *owner != node);
        // Its KoscheiSession, an extension of the Player, goes with it (the
        // KoscheiNPC is cleared by its own tick, which finds the player gone).
        self.round.fremennik_trials.sessions.remove(&node);
        let talk = &mut self.round.talk;
        if let Some(interpreter) = talk.interpreters.remove(&node) {
            // The interpreter and its open dialogue refer to each other (a
            // DialogueFile keeps its interpreter): a cycle the JVM's collector
            // frees with the Player. Drop the edge so both go, with the
            // player's handle and a file's own NPC (TheDoorDialogues').
            interpreter.set_dialogue(None);
        }
        talk.scripts.remove(&node);
        self.inner.shops.open.remove(&node);
        // The Player object, and its hook map with it, is gone.
        self.inner.entity_hooks.remove(&node);
        // The player's SlayerManager (saved already) goes with it.
        self.inner.slayer.managers.remove(&node);
        // Its BarcrawlManager (saved already) and pending drink pulses too.
        self.inner.barcrawl.managers.remove(&node);
        // Its JobManager (the "job-manager" attribute) goes with the Player.
        self.inner.jobs.managers.remove(&node);
        self.inner
            .barcrawl
            .pulses
            .retain(|(p, _, _)| p.node() != node);
        // The player's HouseManager and HouseZone, once its house is torn down.
        self.house_logout(node);
        let trade = &mut self.round.trade;
        trade.modules.remove(&node);
        trade.targets.remove(&node);
        trade.last.remove(&node);
        trade.alerts.retain(|(_, player, _)| player.node != node);
        self.round
            .follow
            .movements
            .retain(|(_, _, _, player, target)| player.node != node && target.node != node);
        self.walk.follows.retain(|(_, mover)| *mover != node);
        self.round.eat.doses.retain(|(_, owner, _)| *owner != node);
        self.milking_logout(node);
        self.smithing_logout(node);
        self.runecrafting_logout(node);
        self.puro_logout(node);
        self.round.chests.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.walk.hunter.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.plunder_forget(node);
        self.garden_forget(node);
        self.gnome_forget(node);
        // The player's `barbtraining:ferocious-spirit` attribute (not saved)
        // goes with the Player; the spirit's own tick clears the spirit.
        self.round.pyre.attribute.remove(&node);
        // A Fishing Trawler passenger still waiting for the boat.
        self.trawler_forget(node);
        // A Pest Control player's session extension.
        self.pc_forget(node);
        // The player's TelekineticZone, also after leaving the theatre.
        self.mta_logout(node);
        self.round
            .rogues_den
            .pulses
            .retain(|(handle, owner, _, _)| {
                if *owner == node {
                    crate::pulses::stop_base(handle);
                }
                *owner != node
            });
        self.round.ranging.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.round.stalls.pulses.retain(|(handle, owner, _, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.round.smelting.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.round.cooking.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        // The player's content pulses stop with it (the runner drops a
        // pulse that is not running).
        self.round.everyday.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.round.with_object.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                crate::pulses::stop_base(handle);
            }
            *owner != node
        });
        self.round
            .woodcutting
            .pulses
            .retain(|(handle, owner, _, _)| {
                if *owner == node {
                    crate::pulses::stop_base(handle);
                }
                *owner != node
            });
        self.walk.approaches.arrivals.retain(|a| a.player != node);
        if let Some(token) = self.walk.approaches.player_tokens.remove(&node) {
            self.walk.approaches.destinations.remove(&token);
        }
    }
}
