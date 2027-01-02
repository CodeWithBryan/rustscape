//! The live world's state for the systems installed after combat: runtime
//! NPCs ([`super::runtime_npcs`]), graves ([`super::graves`]) and the
//! players' `HintIconManager`s (`world::player_managers::hint_icons`, with
//! ContentAPI `registerHintIcon`/`clearHintIcon`).
use super::{P, host::Live, runtime_npcs::Spawning};
use crate::{
    player::attributes::AttributeValue,
    world::{
        player_death::grave,
        player_managers::{
            self as pm,
            hint_icons::{self, HintIconManager, Target},
        },
        player_walk::{Node, NodeHandle},
    },
};
use rs09_protocol::game::Frame;
use std::collections::BTreeMap;

/// The state of the systems installed here.
pub struct ContentWorld {
    pub spawning: Spawning,
    /// Each grave by its NPC's node (`node as? Grave`).
    pub graves: BTreeMap<Node, grave::Handle>,
    /// `player.getHintIconManager()` of each player.
    pub hint_icons: BTreeMap<Node, HintIconManager<P>>,
    /// The dragons' and MonkNPC's swing handler instances.
    pub dragons: super::dragons::Dragons,
    /// The slayer classes' swing handler objects (`BansheeNPC.COMBAT_HANDLER`,
    /// `MirrorShieldHandler.SINGLETON`, ...; super::slayer), by handler slot.
    pub slayer_handlers: BTreeMap<usize, super::slayer::SlayerHandler>,
    /// The dreadfowl's and the titans' own swing handlers.
    pub familiar_handlers: super::familiars::handlers::FamiliarHandlers,
    /// The NPCs content made that only their makers hold
    /// ([`Live::npc_new_transient`]: TheDoorDialogues' uninitialised Master
    /// Crafter, FarmingPatchZone's Githan), each with the number of its
    /// handles the actor itself keeps (counted when it was made); reclaimed
    /// once only those are left ([`Live::reclaim_transient_npcs`]).
    pub transient_npcs: BTreeMap<Node, usize>,
    /// `ChinchompaSwingHandler.getInstance()` and
    /// `SalamanderSwingHandler.INSTANCE` by handler slot, each with its
    /// subclass fields (world::equipment_registers), made when a player
    /// first swings with one ([`Live::equipment_handler`]).
    pub equipment_handlers: BTreeMap<usize, crate::world::equipment_registers::Subclass>,
    /// Each nechryael's `deathSpawns` attribute (an `ArrayList<NPC>`),
    /// by node ([`super::nechryael`]).
    pub death_spawns: BTreeMap<Node, Vec<P>>,
    /// Desert Treasure's bosses and torch timers (super::desert_treasure).
    pub desert_treasure: super::desert_treasure::DtWorld,
    /// Horror from the Deep's fights (super::horror_from_the_deep).
    pub horror_from_the_deep: super::horror_from_the_deep::HftdWorld,
    /// Clock Tower's runTasks (super::clock_tower).
    pub clock_tower: super::clock_tower::ClockTowerWorld,
    /// Tree Gnome Village's pulses (super::tree_gnome_village).
    pub tree_gnome_village: super::tree_gnome_village::TreeGnomeWorld,
    /// Nature Spirit's pulses (super::nature_spirit).
    pub nature_spirit: super::nature_spirit::NatureSpiritWorld,
    /// Creature of Fenkenstrain's pulses and ghosts (super::creature_of_fenkenstrain).
    pub fenkenstrain: super::creature_of_fenkenstrain::FenkenstrainWorld,
    /// The Phoenix crossbow a ShieldArravPlugin "take" is on, while it runs
    /// (super::shield_of_arrav).
    pub arrav_crossbow: Option<crate::world::ground_item::Handle>,
    /// Monk's Friend's parties (super::monks_friend).
    pub monks_friend: super::monks_friend::MonksFriendWorld,
    /// Waterfall Quest's rope crossing (super::waterfall_quest).
    pub waterfall_quest: super::waterfall_quest::WaterfallWorld,
    /// Witch's House's NPCs and pulses (super::witchs_house).
    pub witchs_house: super::witchs_house::WitchsHouseWorld,
    /// Troll Stronghold's pulses and classes (super::troll_stronghold).
    pub troll_stronghold: super::troll_stronghold::TrollStrongholdWorld,
    /// Family Crest's pulses, zone and Chronozon (super::family_crest).
    pub family_crest: super::family_crest::FamilyCrestWorld,
    /// Scorpion Catcher's scorpion tasks (super::scorpion_catcher).
    pub scorpion_catcher: super::scorpion_catcher::ScorpionCatcherWorld,
    /// The Book on Baxtorian's book tables (super::waterfall_quest).
    pub waterfall_books: crate::world::books::Tables,
    /// `RockCrabNPC` is the class of its ids (the class scan names it).
    pub rock_crab_installed: bool,
    /// Each rock crab's `aggressor` and `target` fields, by node
    /// ([`super::rock_crab`]).
    pub rock_crabs: BTreeMap<Node, crate::world::rock_crab::Crab<P>>,
    /// The last location the rock crab binding read of each entity.
    pub rock_crab_seen: BTreeMap<Node, [i32; 3]>,
    /// The crabs that keep their constructor's AGGRO_BEHAVIOR handler
    /// ([`super::rock_crab`]).
    pub rock_crab_kept: std::collections::BTreeSet<Node>,
    /// PCRewardInterface's "pc-reward" attribute (a Reward constant) by
    /// player (super::items::pest_control).
    pub pc_rewards: BTreeMap<Node, crate::world::pest_control::reward::Reward>,
    /// Lost City's static NPCs and pulses ([`super::lost_city`]).
    pub lost_city: super::lost_city::LostCityWorld,
    /// Harold's tasks and dice callbacks ([`super::ported::harold_dialogue`]).
    pub harold: super::ported::harold_dialogue::HaroldWorld,
    /// Gertrude's Cat's pulses ([`super::ported::gertrudes_cat_dialogue`]).
    pub gertrudes_cat: super::ported::gertrudes_cat_dialogue::GertrudesCatWorld,
    /// Vampire Slayer's counts and their players ([`super::vampire_slayer`]).
    pub vampire_slayer: super::vampire_slayer::VampireWorld,
    /// Pirate's Treasure's gardeners and their targets ([`super::pirates_treasure`]).
    pub pirates_treasure: super::pirates_treasure::PiratesWorld,
    /// The Restless Ghost (super::restless_ghost).
    pub restless_ghost: super::restless_ghost::GhostWorld,
    /// Ernest the Chicken's pulses (super::ernest_the_chicken).
    pub ernest: super::ernest_the_chicken::ErnestWorld,
    /// Imp Catcher's pulses (super::imp_catcher).
    pub imp_catcher: super::imp_catcher::ImpWorld,
    /// Demon Slayer's closets and pulses (super::demon_slayer).
    pub demon_slayer: super::demon_slayer::DemonSlayerWorld,
    /// Draynor Manor's handlers, pulses and lever extensions (super::draynor_manor).
    pub manor: super::draynor_manor::ManorWorld,
    /// Black Knights' Fortress's pulses (super::black_knights_fortress).
    pub fortress: super::black_knights_fortress::FortressWorld,
    /// TheDigSiteListeners' six digging, specimen and panning tables, made
    /// the first time one rolls ([`super::dig_site`]).
    pub dig_site_tables: Option<Vec<crate::world::drop_tables::WeightBasedTable>>,
}

impl ContentWorld {
    pub fn new(spawning: Spawning) -> Self {
        Self {
            spawning,
            graves: BTreeMap::new(),
            hint_icons: BTreeMap::new(),
            dragons: Default::default(),
            slayer_handlers: BTreeMap::new(),
            familiar_handlers: Default::default(),
            transient_npcs: Default::default(),
            equipment_handlers: BTreeMap::new(),
            death_spawns: BTreeMap::new(),
            rock_crab_installed: false,
            rock_crabs: BTreeMap::new(),
            rock_crab_seen: BTreeMap::new(),
            rock_crab_kept: Default::default(),
            pc_rewards: BTreeMap::new(),
            lost_city: Default::default(),
            harold: Default::default(),
            desert_treasure: Default::default(),
            horror_from_the_deep: Default::default(),
            clock_tower: Default::default(),
            tree_gnome_village: Default::default(),
            nature_spirit: Default::default(),
            fenkenstrain: Default::default(),
            arrav_crossbow: None,
            monks_friend: Default::default(),
            waterfall_quest: Default::default(),
            witchs_house: Default::default(),
            troll_stronghold: Default::default(),
            family_crest: Default::default(),
            scorpion_catcher: Default::default(),
            waterfall_books: Default::default(),
            gertrudes_cat: Default::default(),
            vampire_slayer: Default::default(),
            pirates_treasure: Default::default(),
            restless_ghost: Default::default(),
            ernest: Default::default(),
            imp_catcher: Default::default(),
            demon_slayer: Default::default(),
            manor: Default::default(),
            fortress: Default::default(),
            dig_site_tables: None,
        }
    }
}

impl Live {
    /// The singleton swing handler of an equipment register subclass
    /// (`ChinchompaSwingHandler.getInstance()`,
    /// `SalamanderSwingHandler.INSTANCE`): one handler slot each, made the
    /// first time a player's `getSwingHandler` answers it.
    pub fn equipment_handler(
        &mut self,
        singleton: crate::world::equipment_registers::Subclass,
    ) -> usize {
        use crate::world::equipment_registers::Subclass;
        let same = |s: &Subclass| {
            matches!(
                (s, singleton),
                (Subclass::Chinchompa, Subclass::Chinchompa)
                    | (Subclass::Salamander { .. }, Subclass::Salamander { .. })
            )
        };
        if let Some((handler, _)) = self
            .content
            .equipment_handlers
            .iter()
            .find(|(_, s)| same(s))
        {
            return *handler;
        }
        self.inner.combat.handlers.push(super::combat::HandlerSlot {
            handler: singleton.instance(),
            specials: crate::world::combat_pulse::Specials::default(),
            class: singleton.class_name(),
            special: None,
        });
        let handler = self.inner.combat.handlers.len() - 1;
        self.content.equipment_handlers.insert(handler, singleton);
        handler
    }
}

/// `HintIconManager`'s calls outside its classes, over the live world.
impl hint_icons::Host for Live {
    type Player = P;
    type Entity = NodeHandle;
    type Node = NodeHandle;
    fn hint_icons(&mut self, player: &P) -> pm::Result<&mut HintIconManager<P>> {
        Ok(self.content.hint_icons.entry(player.node()).or_default())
    }
    fn index(&mut self, entity: &NodeHandle) -> pm::Result<i32> {
        if let Some(slot) = self.inner.players.get(&entity.node) {
            return Ok(slot.index);
        }
        self.inner
            .state
            .actor(entity.node)
            .map(|actor| actor.wire_index)
            .map_err(|e| pm::Error::Binding(format!("{e:?}")))
    }
    fn node_location(&mut self, node: &NodeHandle) -> pm::Result<Option<[i32; 3]>> {
        Ok(self
            .inner
            .state
            .node_location(node.node)
            .map_err(|e| pm::Error::Binding(format!("{e:?}")))?
            .map(|l| l.coordinates()))
    }
    fn send(&mut self, player: &P, frame: Frame) -> pm::Result<()> {
        if self.inner.players.contains_key(&player.node()) {
            self.inner.queue_native(player, frame);
        }
        Ok(())
    }
}

impl Live {
    /// `GameWorld.tickListeners` that are installed, in the class scan's
    /// order (`listeners.tick` of `startup/scan_order.txt`):
    /// FarmingPatchZone, SpotManager, ImplingController, the fires,
    /// GraveController.
    pub fn content_tick_listeners(&mut self) -> Result<(), String> {
        // ShootingStarPlugin (super::items::shooting_star): first in the
        // scan's order.
        self.shooting_star_tick()?;
        // FarmingPatchZone (super::items::patch_zone).
        self.patch_zone_tick()?;
        // SpotManager (super::items::barbarian).
        self.barbarian_tick();
        // ImplingController (super::items::implings).
        self.implings_tick()?;
        // BlastFurnace (super::items::blast_furnace).
        self.blast_tick()?;
        // CropCircleController, with Puro Puro's pulses (super::items::puro).
        self.puro_tick()?;
        // PyramidPlunderMinigame (super::items::pyramid_plunder).
        self.plunder_tick()?;
        // The ashes of the fires that went out (super::items::firemaking).
        self.firemaking_tick()?;
        self.graves_tick()
            .map_err(|e| format!("GraveController.tick: {e:?}"))?;
        // SmokeDungeon's world pulse (super::items::smoke_dungeon).
        self.smoke_tick()?;
        // DesertZone's heat pulse (super::items::desert_zone).
        self.desert_tick()?;
        // The Mage Training Arena's room pulses and dragonstone respawns
        // (super::items::mta).
        self.mta_tick()?;
        Ok(())
    }

    /// ContentAPI `registerHintIcon(player, node)`: nothing while the
    /// `hinticon` attribute is set; otherwise the manager's
    /// `registerHintIcon(player, node)` and the slot in the attribute.
    pub fn register_hint_icon(&mut self, player: &P, node: &NodeHandle) -> pm::Result<()> {
        let attributes = self.inner.canonical(player).player.attributes();
        if attributes.get("hinticon").is_some() {
            return Ok(());
        }
        let target = if self.inner.players.contains_key(&node.node) {
            Target::Player(node.clone())
        } else if self.inner.npcs.rows.contains_key(&node.node) {
            Target::Entity(node.clone())
        } else {
            Target::Node(node.clone())
        };
        let slot = hint_icons::register(self, player, Some(&target))?;
        attributes.set_value("hinticon", Some(AttributeValue::Int(slot)));
        Ok(())
    }
    /// ContentAPI `clearHintIcon(player)`: the attribute's slot (-1 when
    /// absent) is removed from the attributes, then from the manager.
    pub fn clear_hint_icon(&mut self, player: &P) -> pm::Result<()> {
        let attributes = self.inner.canonical(player).player.attributes();
        let slot = match attributes.get("hinticon") {
            Some(AttributeValue::Int(slot)) => slot,
            None => -1,
            Some(_) => {
                return Err(pm::Error::Binding(
                    "the hinticon attribute is not an integer".into(),
                ));
            }
        };
        attributes.remove("hinticon");
        hint_icons::remove(self, player, slot)
    }
}
