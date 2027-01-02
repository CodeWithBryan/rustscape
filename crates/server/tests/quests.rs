//! Replays the quest framework corpus (fixtures/quests) through
//! `world::quests` and the Cook's Assistant port. Every service answers from
//! the case the way the oracle's recording adapters do; every recorded call,
//! result, error and the state after each operation is compared. The tables
//! the generator wrote (world/quests/table.rs) are compared with the ones the
//! compiled original reports (provenance `tables`).
use rs09_server::player::persisted::quests::Repository;
use rs09_server::world::content::alkharid::prince_ali_rescue::PrinceAliRescue;
use rs09_server::world::content::ardougne::clock_tower::ClockTower;
use rs09_server::world::content::ardougne::fight_arena::FightArena;
use rs09_server::world::content::ardougne::hazeel_cult::HazeelCult;
use rs09_server::world::content::ardougne::monks_friend::MonksFriend;
use rs09_server::world::content::ardougne::plague_city::PlagueCity;
use rs09_server::world::content::ardougne::sheep_herder::SheepHerder;
use rs09_server::world::content::burthorpe::death_plateau::DeathPlateau;
use rs09_server::world::content::burthorpe::heroes_quest::HeroesQuest;
use rs09_server::world::content::burthorpe::troll_stronghold::TrollStronghold;
use rs09_server::world::content::desert::desert_treasure::DesertTreasure;
use rs09_server::world::content::digsite::the_dig_site::TheDigSite;
use rs09_server::world::content::dorgeshuun::lost_tribe::LostTribe;
use rs09_server::world::content::draynor::ernest_the_chicken::ErnestTheChicken;
use rs09_server::world::content::draynor::vampire_slayer::VampireSlayer;
use rs09_server::world::content::falador::black_knights_fortress::BlackKnightsFortress;
use rs09_server::world::content::falador::dorics_quest::DoricsQuest;
use rs09_server::world::content::falador::the_knights_sword::TheKnightsSword;
use rs09_server::world::content::goblinvillage::goblin_diplomacy::GoblinDiplomacy;
use rs09_server::world::content::kandarin::scorpion_catcher::ScorpionCatcher;
use rs09_server::world::content::kandarin::tree_gnome_village::TreeGnomeVillage;
use rs09_server::world::content::kandarin::waterfall_quest::WaterfallQuest;
use rs09_server::world::content::karamja::jungle_potion::JunglePotion;
use rs09_server::world::content::lighthouse::horror_from_the_deep::HorrorFromTheDeep;
use rs09_server::world::content::lumbridge::cooks_assistant::CooksAssistant;
use rs09_server::world::content::lumbridge::lost_city::{self, LostCity};
use rs09_server::world::content::lumbridge::restless_ghost::RestlessGhost;
use rs09_server::world::content::lumbridge::rune_mysteries::RuneMysteries;
use rs09_server::world::content::lumbridge::sheep_shearer::SheepShearer;
use rs09_server::world::content::lumbridge::tears_of_guthix::TearsOfGuthix;
use rs09_server::world::content::misthalin::priest_in_peril::PriestInPeril;
use rs09_server::world::content::morytania::creature_of_fenkenstrain::CreatureOfFenkenstrain;
use rs09_server::world::content::morytania::haunted_mine::HauntedMine;
use rs09_server::world::content::morytania::nature_spirit::NatureSpiritQuest;
use rs09_server::world::content::portsarim::pirates_treasure::PiratesTreasure;
use rs09_server::world::content::rellekka::fremennik_trials::FremennikTrials;
use rs09_server::world::content::rimmington::witchs_potion::WitchsPotion;
use rs09_server::world::content::seers::merlin_crystal::MerlinCrystal;
use rs09_server::world::content::taverley::druidic_ritual::{self, DruidicRitual};
use rs09_server::world::content::taverley::witchs_house::WitchsHouse;
use rs09_server::world::content::taverley::wolf_whistle::WolfWhistle;
use rs09_server::world::content::varrock::demon_slayer::DemonSlayer;
use rs09_server::world::content::varrock::dragon_slayer::{self, DragonSlayer};
use rs09_server::world::content::varrock::family_crest::FamilyCrest;
use rs09_server::world::content::varrock::gertrudes_cat::GertrudesCat;
use rs09_server::world::content::varrock::romeo_juliet::RomeoJuliet;
use rs09_server::world::content::varrock::shield_of_arrav::ShieldofArrav;
use rs09_server::world::content::wiztower::imp_catcher::ImpCatcher;
use rs09_server::world::quests::{
    self, Definition, Error, Host, Level, Player, Quest, Registry, Result, RewardClose, api,
    commands, quest, repository,
    requirements::{self, Requirement},
    tab_utils, table,
};
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The corpus, in the generator's shards (oracle/quests/generate.py `SHARDS`:
/// each under GitHub's file size limit); their concatenation is the corpus.
const CORPUS: [&str; 8] = [
    include_str!("../../../fixtures/quests/oracle-1.jsonl"),
    include_str!("../../../fixtures/quests/oracle-2.jsonl"),
    include_str!("../../../fixtures/quests/oracle-3.jsonl"),
    include_str!("../../../fixtures/quests/oracle-4.jsonl"),
    include_str!("../../../fixtures/quests/oracle-5.jsonl"),
    include_str!("../../../fixtures/quests/oracle-6.jsonl"),
    include_str!("../../../fixtures/quests/oracle-7.jsonl"),
    include_str!("../../../fixtures/quests/oracle-8.jsonl"),
];

fn corpus_lines() -> impl Iterator<Item = &'static str> {
    CORPUS.iter().flat_map(|part| part.lines())
}
const PROVENANCE: &str = include_str!("../../../fixtures/quests/provenance.json");

fn int(v: &Json) -> i32 {
    v.as_i64().unwrap() as i32
}

/// The recorded calls of one operation, with the sweep's injected failure.
#[derive(Default)]
struct Recorder {
    events: Vec<Json>,
    calls: i64,
    fail_at: i64,
    quiet: bool,
}

impl Recorder {
    fn emit(&mut self, event: Json) -> Result<()> {
        if self.quiet {
            return Ok(());
        }
        self.events.push(event);
        self.calls += 1;
        if self.calls == self.fail_at {
            return Err(Error::Binding("injected".into()));
        }
        Ok(())
    }
}

type Shared = Arc<Mutex<Recorder>>;

/// The case's recording quest (oracle.CaseQuest): each member the case
/// overrides is recorded and answered from the case.
struct CaseQuest {
    definition: Definition,
    constant: String,
    spec: serde_json::Map<String, Json>,
    recorder: Shared,
}

impl CaseQuest {
    fn emit(&self, event: Json) -> Result<()> {
        self.recorder.lock().unwrap().emit(event)
    }
}

impl Quest for CaseQuest {
    fn class(&self) -> &str {
        "oracle.CaseQuest"
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }
    fn new_instance(&self, _: &mut dyn Host) -> Result<()> {
        if let Some(message) = self.spec.get("newInstance") {
            self.emit(json!(["new_instance", self.constant]))?;
            return Err(Error::IllegalState(message.as_str().map(str::to_string)));
        }
        Ok(())
    }
    fn finish(self: Arc<Self>, h: &mut dyn Host, player: Player) -> Result<()> {
        quest::finish(h, self, player)
    }
    fn get_config(&self, _: &mut dyn Host, _: Player, stage: i32) -> Result<Option<Vec<i32>>> {
        match self.spec.get("getConfig") {
            None => quest::get_config(&self.definition, stage).map(Some),
            Some(values) => {
                self.emit(json!(["custom_config", self.constant, stage]))?;
                Ok(Some(values.as_array().unwrap().iter().map(int).collect()))
            }
        }
    }
    fn update_varps(&self, _: &mut dyn Host, _: Player) -> Result<()> {
        if self.spec.contains_key("updateVarps") {
            self.emit(json!(["update_varps", self.constant]))?;
        }
        Ok(())
    }
    fn has_requirements(&self, _: &mut dyn Host, _: Player) -> Result<bool> {
        match self.spec.get("hasRequirements") {
            None => Ok(true),
            Some(answer) => {
                self.emit(json!(["has_requirements", self.constant]))?;
                Ok(answer.as_bool() == Some(true))
            }
        }
    }
    fn reset(&self, _: &mut dyn Host, _: Player) -> Result<()> {
        if self.spec.contains_key("reset") {
            self.emit(json!(["reset", self.constant]))?;
        }
        Ok(())
    }
    fn set_stage(&self, h: &mut dyn Host, player: Player, stage: i32) -> Result<()> {
        // A test-only override (no corpus case names one): recorded, then nothing.
        if self.spec.contains_key("setStage") {
            return self.emit(json!(["set_stage", self.constant, stage]));
        }
        quest::set_stage(h, &self.definition, player, stage)
    }
    fn quest_close_event(&self, _: &mut dyn Host, _: Player, component: i32) -> Result<()> {
        if self.spec.contains_key("questCloseEvent") {
            self.emit(json!(["close_event", self.constant, component]))?;
        }
        Ok(())
    }
}

struct PlayerState {
    name: String,
    repository: Repository,
    spec: Json,
}

struct World {
    registry: Arc<Registry>,
    objects: HashMap<String, Arc<dyn Quest>>,
    players: Vec<PlayerState>,
    online: Vec<String>,
    opened: Option<(i32, Option<RewardClose>)>,
    recorder: Shared,
    /// `new Random()`s so far: the oracle seeds the k-th with k.
    seeds: i64,
    /// The last script `queueScript` queued.
    queued: Option<quests::Queued>,
}

impl World {
    fn emit(&mut self, event: Json) -> Result<()> {
        self.recorder.lock().unwrap().emit(event)
    }
    fn acting(&self) -> &Json {
        &self.players[0].spec
    }
    fn snapshot(&self) -> Json {
        let registry: Vec<&str> = self
            .registry
            .values()
            .map(|q| table::QUESTS[q.definition().quest as usize].0)
            .collect();
        let players: Vec<Json> = self
            .players
            .iter()
            .map(|p| {
                let stages: Vec<Json> = p
                    .repository
                    .stages
                    .iter()
                    .map(|(k, v)| json!([k, v]))
                    .collect();
                json!({"name": p.name, "points": p.repository.points, "stages": stages})
            })
            .collect();
        let opened = self
            .opened
            .as_ref()
            .map(|(id, close)| json!([id, close.is_some()]));
        json!({"registry": registry, "players": players, "opened": opened})
    }
}

impl Host for World {
    fn registry(&self) -> Arc<Registry> {
        self.registry.clone()
    }
    fn repository(&mut self, player: Player) -> Result<&mut Repository> {
        Ok(&mut self.players[player.0 as usize].repository)
    }
    fn name(&mut self, player: Player) -> Result<String> {
        Ok(self.players[player.0 as usize].name.clone())
    }
    fn username(&mut self, player: Player) -> Result<String> {
        Ok(self.players[player.0 as usize].name.clone())
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        let level = match level {
            Level::Warn => "WARN",
            Level::Err => "ERR",
        };
        self.emit(json!(["log", origin, level, message]))
    }
    fn print_stack_trace(&mut self, error: &Error) -> Result<()> {
        self.emit(json!(["print_stack_trace", error_text(error)]))
    }
    fn not_ported(&mut self, class: &str, member: &str) -> Result<()> {
        panic!("the corpus registers no NotPorted quest ({class}.{member})")
    }
    fn varp(&mut self, _: Player, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["varp", id, value, save]))
    }
    fn varbit(&mut self, _: Player, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["varbit", id, value, save]))
    }
    fn send_string(&mut self, _: Player, text: &str, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["string", text, interface, child]))
    }
    fn packet_message(&mut self, _: Player, text: &str) -> Result<()> {
        self.emit(json!(["packet_message", text]))
    }
    fn player_message(&mut self, _: Player, text: &str) -> Result<()> {
        self.emit(json!(["player_message", text]))
    }
    fn api_message(&mut self, _: Player, text: &str) -> Result<()> {
        self.emit(json!(["api_message", text]))
    }
    fn run_script(&mut self, _: Player, id: i32, types: &str, args: &[i32]) -> Result<()> {
        self.emit(json!(["run_script", id, types, args]))
    }
    fn open_component(&mut self, _: Player, id: i32, close: Option<RewardClose>) -> Result<()> {
        let has = close.is_some();
        // The interface manager keeps the component after the recorded call.
        self.emit(json!(["open_component", id, has]))?;
        self.opened = Some((id, close));
        Ok(())
    }
    fn open_interface(&mut self, _: Player, id: i32) -> Result<()> {
        self.emit(json!(["open_interface", id]))
    }
    fn close_interface(&mut self, _: Player) -> Result<()> {
        self.emit(json!(["close_interface"]))
    }
    fn interface_text(&mut self, _: Player, text: &str, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["interface_text", text, interface, child]))
    }
    fn jingle(&mut self, _: Player, id: i32) -> Result<()> {
        self.emit(json!(["jingle", id]))
    }
    /// `new Random().nextInt(bound)`: the oracle seeds the k-th
    /// construction of a case with k (oracle/quests/Rewrite.java).
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.seeds += 1;
        self.emit(json!(["new_random", self.seeds]))?;
        Ok(rs09_game_core::random::JavaRandom::new(self.seeds)
            .next_bound(bound)
            .expect("a positive bound"))
    }
    fn stat_level(&mut self, _: Player, skill: i32) -> Result<i32> {
        self.emit(json!(["stat_level", skill]))?;
        Ok(self.acting()["levels"]
            .get(skill.to_string())
            .map_or(1, int))
    }
    fn player_by_name(&mut self, name: &str) -> Result<Option<Player>> {
        self.emit(json!(["player_by_name", name]))?;
        if !self.online.iter().any(|n| n == name) {
            return Ok(None);
        }
        Ok(self
            .players
            .iter()
            .position(|p| p.name == name)
            .map(|i| Player(i as u32)))
    }
    fn attribute_bool(&mut self, _: Player, key: &str, default: bool) -> Result<bool> {
        self.emit(json!(["attribute", key, default]))?;
        match self.acting()["attributes"].get(key) {
            None => Ok(default),
            Some(v) => v.as_bool().ok_or(Error::Cast),
        }
    }
    fn attribute_int(&mut self, _: Player, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["attribute", key, default]))?;
        match self.acting()["attributes"].get(key) {
            None => Ok(default),
            Some(v) => v.as_i64().map(|n| n as i32).ok_or(Error::Cast),
        }
    }
    /// The quests oracle's ContentAPI adapter reads `player.getAttribute`.
    fn api_attribute_int(&mut self, p: Player, key: &str, default: i32) -> Result<i32> {
        self.attribute_int(p, key, default)
    }
    fn attribute_string(&mut self, _: Player, key: &str, default: &str) -> Result<String> {
        self.emit(json!(["attribute", key, default]))?;
        match self.acting()["attributes"].get(key) {
            None => Ok(default.to_string()),
            Some(v) => v.as_str().map(str::to_string).ok_or(Error::Cast),
        }
    }
    fn remove_attribute(&mut self, _: Player, key: &str) -> Result<()> {
        self.emit(json!(["remove_attribute", key]))
    }
    fn attribute_present(&mut self, _: Player, key: &str) -> Result<bool> {
        self.emit(json!(["attributes_contains_key", key]))?;
        Ok(self.acting()["attributes"]
            .get(key)
            .is_some_and(|v| !v.is_null()))
    }
    fn inventory_contains(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_contains", id, amount]))?;
        let held = self.acting()["inventory"]
            .get(id.to_string())
            .map_or(0, int);
        Ok(held >= amount)
    }
    fn bank_contains(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["bank_contains", id, amount]))?;
        let held = self.acting()["bank"].get(id.to_string()).map_or(0, int);
        Ok(held >= amount)
    }
    fn dragon_slayer_attribute(&mut self, _: Player, name: &str) -> Result<bool> {
        self.emit(json!(["ds_attribute", name]))?;
        Ok(self.acting()["dsAttributes"]
            .as_array()
            .is_some_and(|a| a.iter().any(|v| v == name)))
    }
    fn hook(&mut self, _: Player, hook: quests::Hook) -> Result<()> {
        self.emit(json!(["hook", hook.event(), hook.class()]))
    }
    fn unhook(&mut self, _: Player, hook: quests::Hook) -> Result<()> {
        self.emit(json!(["unhook", hook.class()]))
    }
    fn random_function_next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["random_next_int", bound]))?;
        Ok(self.acting()["draw"].as_i64().map_or(0, |n| n as i32))
    }
    fn has_familiar(&mut self, _: Player) -> Result<bool> {
        self.emit(json!(["has_familiar"]))?;
        Ok(self.acting()["familiar"].as_bool().unwrap_or(false))
    }
    fn summon_pet(&mut self, _: Player, id: i32, pet: bool, delete_item: bool) -> Result<()> {
        self.emit(json!(["summon", id, pet, delete_item]))
    }
    fn api_add_item_or_bank(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["add_item_or_bank", id, amount]))
    }
    /// The quests oracle's Player.getLocation adapter ("location").
    fn location(&mut self, _: Player) -> Result<[i32; 3]> {
        druidic_ritual::ScriptHost::location(self)
    }
    fn api_get_varbit(&mut self, _: Player, id: i32) -> Result<i32> {
        self.emit(json!(["get_varbit", id]))?;
        Ok(self.acting()["varbits"].get(id.to_string()).map_or(0, int))
    }
    /// The quests oracle's ContentAPI adapter reads `player.getAttribute`.
    fn api_attribute_bool(&mut self, p: Player, key: &str, default: bool) -> Result<bool> {
        self.attribute_bool(p, key, default)
    }
    fn model_on_interface(
        &mut self,
        _: Player,
        model: i32,
        interface: i32,
        child: i32,
        zoom: i32,
    ) -> Result<()> {
        self.emit(json!(["model", model, interface, child, zoom]))
    }
    fn angle_on_interface(
        &mut self,
        _: Player,
        interface: i32,
        child: i32,
        zoom: i32,
        pitch: i32,
        yaw: i32,
    ) -> Result<()> {
        self.emit(json!(["angle", interface, child, zoom, pitch, yaw]))
    }
    fn scenery_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        self.emit(json!(["scenery_at", at]))?;
        Ok(self.acting().get("scenery").map(int))
    }
    fn scenery_replace(&mut self, at: [i32; 3], from: i32, id: i32, ticks: i32) -> Result<()> {
        self.emit(json!(["scenery_replace", from, at, id, ticks]))
    }
    fn current_time_millis(&mut self) -> Result<i64> {
        self.emit(json!(["current_time_millis"]))?;
        Ok(self
            .acting()
            .get("now")
            .and_then(Json::as_i64)
            .unwrap_or(1_700_000_000_000))
    }
    fn total_xp(&mut self, _: Player) -> Result<i32> {
        self.emit(json!(["total_xp"]))?;
        Ok(self.acting().get("totalXp").map_or(0, int))
    }
    fn api_attribute_long(&mut self, _: Player, key: &str, default: i64) -> Result<i64> {
        self.emit(json!(["attribute", key, default]))?;
        match self.acting()["attributes"].get(key) {
            None => Ok(default),
            Some(v) => v.as_i64().ok_or(Error::Cast),
        }
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["define_plugin", class]))
    }
    fn item_zoom(
        &mut self,
        _: Player,
        item: i32,
        zoom: i32,
        interface: i32,
        child: i32,
    ) -> Result<()> {
        self.emit(json!(["item_zoom", item, zoom, interface, child]))
    }
    fn add_experience(&mut self, _: Player, skill: i32, experience: f64) -> Result<()> {
        self.emit(json!(["add_experience", skill, experience]))
    }
    /// `inInventory` (original text): `player.inventory.contains`.
    fn api_in_inventory(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        self.inventory_contains(player, id, amount)
    }
    /// `amountInInventory` (original text): `player.inventory.getAmount(id)`.
    fn api_amount_in_inventory(&mut self, _: Player, id: i32) -> Result<i32> {
        self.emit(json!(["inventory_amount", id]))?;
        Ok(self.acting()["inventory"]
            .get(id.to_string())
            .map_or(0, int))
    }
    fn get_varp(&mut self, _: Player, id: i32) -> Result<i32> {
        self.emit(json!(["get_varp", id]))?;
        Ok(self.acting()["varps"].get(id.to_string()).map_or(0, int))
    }
    fn skill_level(&mut self, _: Player, skill: i32) -> Result<i32> {
        self.emit(json!(["skill_level", skill]))?;
        Ok(self.acting()["dynamic"]
            .get(skill.to_string())
            .map_or(1, int))
    }
    fn static_level(&mut self, _: Player, skill: i32) -> Result<i32> {
        self.emit(json!(["static_level", skill]))?;
        Ok(self.acting()["levels"]
            .get(skill.to_string())
            .map_or(1, int))
    }
    fn combat_level(&mut self, _: Player) -> Result<i32> {
        self.emit(json!(["combat_level"]))?;
        Ok(self.acting().get("combat").map_or(3, int))
    }
    fn npc_new(&mut self, class: &str, id: i32, at: [i32; 3]) -> Result<i32> {
        self.emit(json!(["npc_new", class, id, at]))?;
        Ok(id)
    }
    fn npc_set_walks(&mut self, npc: i32, walks: bool) -> Result<()> {
        self.emit(json!(["npc_walks", npc, walks]))
    }
    fn npc_set_respawn(&mut self, npc: i32, respawn: bool) -> Result<()> {
        self.emit(json!(["npc_respawn", npc, respawn]))
    }
    fn npc_init(&mut self, npc: i32) -> Result<()> {
        self.emit(json!(["npc_init", npc]))
    }
    fn npc_set_direction(&mut self, npc: i32, direction: &str) -> Result<()> {
        self.emit(json!(["npc_direction", npc, direction]))
    }
    fn static_levels(&mut self, _: Player) -> Result<Vec<i32>> {
        self.emit(json!(["static_levels"]))?;
        Ok((0..24)
            .map(|skill| {
                self.acting()["levels"]
                    .get(skill.to_string())
                    .map_or(1, int)
            })
            .collect())
    }
    fn inventory_add(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_add", id, amount]))?;
        Ok(self.acting()["room"].as_bool().unwrap_or(true))
    }
    fn api_add_item_or_drop(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["add_item_or_drop", id, amount]))
    }
    fn open_info_bars(&mut self, _: Player) -> Result<()> {
        self.emit(json!(["open_info_bars"]))
    }
    fn item_zoom_amount(
        &mut self,
        _: Player,
        item: i32,
        amount: i32,
        zoom: i32,
        interface: i32,
        child: i32,
    ) -> Result<()> {
        self.emit(json!([
            "item_zoom_amount",
            item,
            amount,
            zoom,
            interface,
            child
        ]))
    }
    fn inventory_add_item(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_add_item", id, amount]))?;
        Ok(self.acting()["room"].as_bool().unwrap_or(true))
    }
    /// The adapter's ContentAPI addItem records the inventory add it makes.
    fn api_add_item(&mut self, player: Player, id: i32, amount: i32) -> Result<bool> {
        self.inventory_add_item(player, id, amount)
    }
    /// The adapter's Container.add records a constant's add as any other.
    fn inventory_add_constant(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inventory_add_item", id, amount]))?;
        Ok(self.acting()["room"].as_bool().unwrap_or(true))
    }
    fn ground_create(&mut self, _: Player, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["ground_create", id, amount]))
    }
    fn reward_xp(&mut self, player: Player, skill: i32, amount: f64) -> Result<()> {
        // rewardXP's original body: player.skills.addExperience.
        self.add_experience(player, skill, amount)
    }
    fn close_chatbox(&mut self, _: Player) -> Result<()> {
        self.emit(json!(["close_chatbox"]))
    }
    fn game_attribute_int(&mut self, _: Player, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["game_attribute", key, default]))?;
        Ok(self.acting()["attributes"].get(key).map_or(default, int))
    }
    /// The quests oracle inserts ContentAPI `removeAttribute` as original
    /// text: the Entity's `removeAttribute` without the "/save:" prefix.
    fn api_remove_attribute(&mut self, player: Player, key: &str) -> Result<()> {
        self.remove_attribute(player, &key.replace("/save:", ""))
    }
    fn unlock(&mut self, _: Player) -> Result<()> {
        self.emit(json!(["unlock"]))
    }
    fn set_attribute_bool(&mut self, _: Player, key: &str, value: bool) -> Result<()> {
        self.emit(json!(["set_attribute", key, value]))
    }
    fn api_set_attribute_int(&mut self, _: Player, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["set_attribute", key, value]))
    }
    fn game_remove_attribute(&mut self, _: Player, key: &str) -> Result<()> {
        self.emit(json!(["game_remove_attribute", key]))
    }
    fn ground_create_here(&mut self, _: Player, id: i32, amount: i32, _: bool) -> Result<()> {
        let at = druidic_ritual::ScriptHost::location(self)?;
        self.emit(json!(["ground_create", id, amount, at]))
    }
    fn queue_script(
        &mut self,
        _: Player,
        delay: i32,
        strength: rs09_server::scripts::Strength,
        persist: bool,
        script: quests::Queued,
    ) -> Result<()> {
        let name = format!("{strength:?}").to_uppercase();
        self.emit(json!(["queue_script", delay, name, persist]))?;
        self.queued = Some(script);
        Ok(())
    }
    fn api_in_bank(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["in_bank", id, amount]))?;
        let acting = self.acting();
        let held = |bank: &str| acting[bank].get(id.to_string()).map_or(0, int);
        Ok(held("bank").wrapping_add(held("bankSecondary")) >= amount)
    }
    fn api_in_equipment(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["in_equipment", id, amount]))?;
        let held = self.acting()["equipment"]
            .get(id.to_string())
            .map_or(0, int);
        Ok(held >= amount)
    }
    fn equipment_contains(&mut self, _: Player, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["equipment_contains", id, amount]))?;
        let held = self.acting()["equipment"]
            .get(id.to_string())
            .map_or(0, int);
        Ok(held >= amount)
    }
}

/// The queued script's calls, as the oracle's adapters record them.
impl druidic_ritual::ScriptHost for World {
    type Npc = i32;
    type Error = Error;
    fn location(&mut self) -> Result<[i32; 3]> {
        self.emit(json!(["location"]))?;
        Ok(match self.acting().get("location") {
            Some(l) => [int(&l[0]), int(&l[1]), int(&l[2])],
            None => [3222, 3218, 0],
        })
    }
    fn npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<i32> {
        self.emit(json!(["npc_create", id, at]))?;
        Ok(id)
    }
    fn open_dialogue(&mut self, dialogue: i32, npc: i32, flag: bool) -> Result<()> {
        self.emit(json!(["open_dialogue", dialogue, [["npc", npc], flag]]))
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stop_executing"]))?;
        Ok(true)
    }
}

fn error_text(error: &Error) -> String {
    match error {
        Error::Null => "Null".into(),
        Error::Index(m) => format!("Index: {m}"),
        Error::IllegalState(m) => format!("IllegalState: {}", m.as_deref().unwrap_or("null")),
        Error::Cast => "Cast".into(),
        Error::Binding(_) => "Binding".into(),
    }
}

fn build(spec: &Json, recorder: &Shared) -> Arc<dyn Quest> {
    if spec["kind"] == "cooks" {
        return Arc::new(CooksAssistant::default());
    }
    if spec["kind"] == "rune" {
        return Arc::new(RuneMysteries::default());
    }
    if spec["kind"] == "wolf" {
        return Arc::new(WolfWhistle::default());
    }
    if spec["kind"] == "druidic" {
        return Arc::new(DruidicRitual::default());
    }
    if spec["kind"] == "deathplateau" {
        return Arc::new(DeathPlateau::default());
    }
    if spec["kind"] == "priest" {
        return Arc::new(PriestInPeril::default());
    }
    if spec["kind"] == "lost" {
        return Arc::new(LostCity::default());
    }
    if spec["kind"] == "horror" {
        return Arc::new(HorrorFromTheDeep::default());
    }
    if spec["kind"] == "sheep" {
        return Arc::new(SheepShearer::default());
    }
    if spec["kind"] == "waterfall" {
        return Arc::new(WaterfallQuest::default());
    }
    if spec["kind"] == "monks" {
        return Arc::new(MonksFriend::default());
    }
    if spec["kind"] == "clock" {
        return Arc::new(ClockTower::default());
    }
    if spec["kind"] == "tree" {
        return Arc::new(TreeGnomeVillage::default());
    }
    if spec["kind"] == "witch" {
        return Arc::new(WitchsPotion::default());
    }
    if spec["kind"] == "doric" {
        return Arc::new(DoricsQuest::default());
    }
    if spec["kind"] == "imp" {
        return Arc::new(ImpCatcher::default());
    }
    if spec["kind"] == "demon" {
        return Arc::new(DemonSlayer::default());
    }
    if spec["kind"] == "vampire" {
        return Arc::new(VampireSlayer::default());
    }
    if spec["kind"] == "pirate" {
        return Arc::new(PiratesTreasure::default());
    }
    if spec["kind"] == "bkf" {
        return Arc::new(BlackKnightsFortress::default());
    }
    if spec["kind"] == "sword" {
        return Arc::new(TheKnightsSword::default());
    }
    if spec["kind"] == "romeo" {
        return Arc::new(RomeoJuliet::default());
    }
    if spec["kind"] == "witchhouse" {
        return Arc::new(WitchsHouse::default());
    }
    if spec["kind"] == "scorpion" {
        return Arc::new(ScorpionCatcher::default());
    }
    if spec["kind"] == "jungle" {
        return Arc::new(JunglePotion::default());
    }
    if spec["kind"] == "merlin" {
        return Arc::new(MerlinCrystal::default());
    }
    if spec["kind"] == "hazeel" {
        return Arc::new(HazeelCult::default());
    }
    if spec["kind"] == "arena" {
        return Arc::new(FightArena::default());
    }
    if spec["kind"] == "herder" {
        return Arc::new(SheepHerder::default());
    }
    if spec["kind"] == "arrav" {
        return Arc::new(ShieldofArrav::default());
    }
    if spec["kind"] == "heroes" {
        return Arc::new(HeroesQuest::default());
    }
    if spec["kind"] == "crest" {
        return Arc::new(FamilyCrest::default());
    }
    if spec["kind"] == "troll" {
        return Arc::new(TrollStronghold::default());
    }
    if spec["kind"] == "nature" {
        return Arc::new(NatureSpiritQuest::default());
    }
    if spec["kind"] == "fenk" {
        return Arc::new(CreatureOfFenkenstrain::default());
    }
    if spec["kind"] == "haunted" {
        return Arc::new(HauntedMine::default());
    }
    if spec["kind"] == "tears" {
        return Arc::new(TearsOfGuthix::default());
    }
    if spec["kind"] == "goblin" {
        return Arc::new(GoblinDiplomacy::default());
    }
    if spec["kind"] == "ernest" {
        return Arc::new(ErnestTheChicken::default());
    }
    if spec["kind"] == "ghost" {
        return Arc::new(RestlessGhost::default());
    }
    if spec["kind"] == "gertrude" {
        return Arc::new(GertrudesCat::default());
    }
    if spec["kind"] == "prince" {
        return Arc::new(PrinceAliRescue::default());
    }
    if spec["kind"] == "dragon" {
        return Arc::new(DragonSlayer::default());
    }
    if spec["kind"] == "fremennik" {
        return Arc::new(FremennikTrials::default());
    }
    if spec["kind"] == "digsite" {
        return Arc::new(TheDigSite::default());
    }
    if spec["kind"] == "desert" {
        return Arc::new(DesertTreasure::default());
    }
    if spec["kind"] == "plague" {
        return Arc::new(PlagueCity::default());
    }
    if spec["kind"] == "tribe" {
        return Arc::new(LostTribe::default());
    }
    let constant = spec["quest"].as_str().unwrap().to_string();
    Arc::new(CaseQuest {
        definition: Definition {
            quest: quests::quest_ordinal(&constant).unwrap(),
            index: int(&spec["index"]),
            button: int(&spec["button"]),
            points: int(&spec["points"]),
            configs: spec["configs"]
                .as_array()
                .unwrap()
                .iter()
                .map(int)
                .collect(),
        },
        constant,
        spec: spec["overrides"].as_object().cloned().unwrap_or_default(),
        recorder: recorder.clone(),
    })
}

fn repository_of(registry: &Registry, spec: &Json) -> Repository {
    let mut repository = Repository::new(registry.persisted());
    for stage in spec["stages"].as_array().unwrap() {
        repository.stages.put(int(&stage[0]), int(&stage[1]));
    }
    repository.points = spec.get("points").map_or(0, int);
    repository
}

fn world(input: &Json) -> World {
    let recorder: Shared = Arc::new(Mutex::new(Recorder {
        quiet: true,
        fail_at: -1,
        ..Recorder::default()
    }));
    let mut w = World {
        registry: Arc::new(Registry::default()),
        objects: HashMap::new(),
        players: Vec::new(),
        online: input["online"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_str().unwrap().to_string())
            .collect(),
        opened: None,
        recorder: recorder.clone(),
        seeds: 0,
        queued: None,
    };
    let mut late = Vec::new();
    for spec in input["quests"].as_array().unwrap() {
        let object = build(spec, &recorder);
        let constant = table::QUESTS[object.definition().quest as usize].0;
        w.objects.insert(constant.to_string(), object.clone());
        match spec["when"].as_str().unwrap() {
            "before" => Arc::make_mut(&mut w.registry).register(object),
            "scan" => scan(&mut w, object).unwrap(),
            "after" => late.push(object),
            _ => {}
        }
    }
    for spec in input["players"].as_array().unwrap() {
        let repository = repository_of(&w.registry, spec);
        w.players.push(PlayerState {
            name: spec["name"].as_str().unwrap().to_string(),
            repository,
            spec: spec.clone(),
        });
    }
    for object in late {
        Arc::make_mut(&mut w.registry).register(object);
    }
    recorder.lock().unwrap().quiet = false;
    w
}

fn scan(w: &mut World, object: Arc<dyn Quest>) -> Result<()> {
    let mut registry = (*w.registry).clone();
    let result = quests::scan_register(w, &mut registry, object);
    w.registry = Arc::new(registry);
    result
}

fn label(quest: Option<Arc<dyn Quest>>) -> Json {
    quest.map_or(Json::Null, |q| {
        json!(table::QUESTS[q.definition().quest as usize].0)
    })
}

fn requirement(req: &Requirement) -> Json {
    match *req {
        Requirement::Skill { skill, level, soft } => json!(["skill", skill, level, soft]),
        Requirement::Quest { requirement, stage } => {
            json!(["quest", requirements::row(requirement).0, stage])
        }
        Requirement::Qp(amount) => json!(["qp", amount]),
        Requirement::QpCumulative(amount) => json!(["qpc", amount]),
    }
}

fn parse_requirement(v: &Json) -> Requirement {
    match v[0].as_str().unwrap() {
        "skill" => Requirement::Skill {
            skill: int(&v[1]),
            level: int(&v[2]),
            soft: v[3].as_bool().unwrap(),
        },
        "quest" => Requirement::Quest {
            requirement: requirements::position(v[1].as_str().unwrap()).unwrap(),
            stage: int(&v[2]),
        },
        "qp" => Requirement::Qp(int(&v[1])),
        _ => Requirement::QpCumulative(int(&v[1])),
    }
}

fn run(w: &mut World, op: &Json) -> Result<Json> {
    let me = Player(0);
    let object = w.objects.get(op["quest"].as_str().unwrap_or("")).cloned();
    let object = || object.clone().expect("the case names the quest");
    let constant = || quests::quest_ordinal(op["quest"].as_str().unwrap()).unwrap();
    let text = |key: &str| op[key].as_str().unwrap().to_string();
    Ok(match op["op"].as_str().unwrap() {
        "start" => json!(object().start(w, me)?),
        "draw_journal" => json!(object().draw_journal(w, me, int(&op["stage"]))?),
        "finish" => json!(object().finish(w, me)?),
        "line" => json!(quest::line(w, me, &text("message"), int(&op["line"]))?),
        "line_crossed" => json!(quest::line_crossed(
            w,
            me,
            &text("message"),
            int(&op["line"]),
            op["crossed"].as_bool().unwrap()
        )?),
        "limit_scrolling" => json!(quest::limit_scrolling(
            w,
            me,
            int(&op["line"]),
            op["top"].as_bool().unwrap()
        )?),
        "draw_reward" => json!(quest::draw_reward(w, me, &text("text"), int(&op["line"]))?),
        "set_stage" => json!(object().set_stage(w, me, int(&op["stage"]))?),
        "reset" => json!(object().reset(w, me)?),
        "get_config" => json!(object().get_config(w, me, int(&op["stage"]))?.unwrap()),
        "is_started" => json!(quest::is_started(w, object().definition(), me)?),
        "is_completed" => json!(quest::is_completed(w, object().definition(), me)?),
        "get_stage" => json!(quest::get_stage(w, object().definition(), me)?),
        "has_requirements" => json!(object().has_requirements(w, me)?),
        "to_string" => json!(quest::to_string(object().definition())),
        "close_reward" => {
            let (id, close) = w.opened.clone().unwrap();
            json!(quests::close_reward(w, &close.unwrap(), me, id)?)
        }
        "run_queued" => match w.queued.expect("a queued script") {
            quests::Queued::DruidicRitualLesson => json!(druidic_ritual::close_script(w)?),
        },
        "scan" => json!(scan(w, object())?),
        // LostCity and DragonSlayer are stateless: each login listener is the
        // class's body.
        "login" if op["quest"] == "LOST_CITY" => {
            json!(lost_city::login(&LostCity::default(), w, me)?)
        }
        "login" => {
            dragon_slayer::login(&DragonSlayer::default(), w, me)?;
            Json::Null
        }
        "sync_tab" => json!(repository::syncronize_tab(w, me)?),
        "repo_set_stage" => json!(repository::set_stage(
            w,
            me,
            object().definition(),
            int(&op["stage"])
        )?),
        "repo_set_stage_nonmonotonic" => json!(repository::set_stage_nonmonotonic(
            w,
            me,
            object().definition(),
            int(&op["stage"])
        )?),
        "increment_points" => json!(repository::increment_points(w, me, int(&op["value"]))?),
        "dock_points" => json!(repository::dock_points(w, me, int(&op["value"]))?),
        "sync_points" => json!(repository::sync_points(w, me)?),
        "available_points" => json!(repository::available_points(w)),
        "for_button" => label(repository::for_button(w, int(&op["button"]))),
        "for_index" => label(repository::for_index(w, int(&op["index"]))),
        "has_completed_all" => json!(repository::has_completed_all(w, me)?),
        "is_complete" => json!(repository::is_complete(w, me, constant())?),
        "has_started" => json!(repository::has_started(w, me, constant())?),
        "stage_of" => json!(repository::stage_of(w, me, constant())?),
        "repo_get_stage" => json!(repository::stage(w, me, object().definition())?),
        "get_quest" => label(repository::get_quest(w, constant())),
        "points" => json!(repository::points(w, me)?),
        "evaluate" => {
            let (met, unmet) = requirements::evaluate(w, me, &parse_requirement(&op["req"]))?;
            json!([met, unmet.iter().map(requirement).collect::<Vec<_>>()])
        }
        "api_points" => json!(api::get_quest_points(w, me)?),
        "api_stage" => json!(api::get_quest_stage(w, me, constant())?),
        "api_set_stage" => json!(api::set_quest_stage(w, me, constant(), int(&op["stage"]))?),
        "api_in_progress" => json!(api::is_quest_in_progress(
            w,
            me,
            constant(),
            int(&op["start"]),
            int(&op["end"])
        )?),
        "api_started" => json!(api::is_quest_started(w, me, constant())?),
        "api_complete" => json!(api::is_quest_complete(w, me, constant())?),
        "api_get_quest" => label(Some(api::get_quest(w, me, constant())?)),
        "api_start" => json!(api::start_quest(w, me, constant())?),
        "api_finish" => json!(api::finish_quest(w, me, constant())?),
        "api_has_req" => json!(api::has_requirement(
            w,
            me,
            constant(),
            op["message"].as_bool().unwrap()
        )?),
        "api_has_quest_req" => json!(api::has_requirement_req(
            w,
            me,
            &parse_requirement(&op["req"]),
            op["message"].as_bool().unwrap()
        )?),
        "api_require" => json!(api::require_quest(w, me, constant(), &text("message"))?),
        "show_requirements" => json!(tab_utils::show_requirements_interface(
            w,
            me,
            int(&op["button"])
        )?),
        "command" => {
            let args: Vec<String> = op["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap().to_string())
                .collect();
            json!(commands::run(w, int(&op["lambda"]), me, &args)?)
        }
        other => panic!("unknown op {other}"),
    })
}

#[test]
fn provenance_matches_the_corpus() {
    let provenance: Json = serde_json::from_str(PROVENANCE).unwrap();
    assert_eq!(
        provenance["fixtureSha256"],
        format!("{:x}", Sha256::digest(CORPUS.concat().as_bytes()))
    );
    assert_eq!(provenance["caseCount"], corpus_lines().count());
    assert_eq!(provenance["caseCount"], 132744);
}

#[test]
fn native_tables_are_the_originals() {
    let provenance: Json = serde_json::from_str(PROVENANCE).unwrap();
    let tables = &provenance["tables"];
    let quests: Vec<Json> = table::QUESTS
        .iter()
        .map(|(constant, name)| json!([constant, name, name]))
        .collect();
    assert_eq!(tables["quests"], json!(quests));
    let reqs: Vec<Json> = table::REQUIREMENTS
        .iter()
        .map(|(constant, quest, reqs)| {
            let inner: Vec<Json> = reqs
                .iter()
                .map(|r| requirement(&requirements::object(r)))
                .collect();
            json!([constant, quest, inner])
        })
        .collect();
    assert_eq!(tables["requirements"], json!(reqs));
    let buttons: Vec<Json> = (-1..=170)
        .map(|b| json!([b, tab_utils::name_for_button(b)]))
        .collect();
    assert_eq!(tables["buttons"], json!(buttons));
}

#[test]
fn native_quests_replay_the_original_corpus() {
    let provenance: Json = serde_json::from_str(PROVENANCE).unwrap();
    let mut mismatches = Vec::new();
    let mut steps = 0usize;
    for (number, line) in corpus_lines().enumerate() {
        let row: Json = serde_json::from_str(line).unwrap();
        let input = &row["input"];
        let mut w = world(input);
        if w.snapshot() != row["initial"] {
            mismatches.push(format!(
                "case {number}: initial state\n  native   {}\n  original {}",
                w.snapshot(),
                row["initial"]
            ));
            continue;
        }
        let mut previous = w.snapshot();
        for (k, (op, expected)) in input["ops"]
            .as_array()
            .unwrap()
            .iter()
            .zip(row["expected"].as_array().unwrap())
            .enumerate()
        {
            {
                let mut recorder = w.recorder.lock().unwrap();
                recorder.events.clear();
                recorder.calls = 0;
                recorder.fail_at = op["failAt"].as_i64().unwrap_or(-1);
            }
            let outcome = run(&mut w, op);
            let (result, error) = match outcome {
                Ok(v) => (v, Json::Null),
                Err(e) => (Json::Null, json!(error_text(&e))),
            };
            let state = w.snapshot();
            let state_json = if state == previous {
                Json::Null
            } else {
                state.clone()
            };
            previous = state;
            let events = std::mem::take(&mut w.recorder.lock().unwrap().events);
            let mine =
                json!({"result": result, "error": error, "events": events, "state": state_json});
            if &mine != expected {
                mismatches.push(format!(
                    "case {number} op {k} {op}:\n  native   {mine}\n  original {expected}"
                ));
                break;
            }
            steps += 1;
        }
        if mismatches.len() > 5 {
            break;
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    assert_eq!(
        steps,
        provenance["coverage"]["actions"].as_u64().unwrap() as usize
    );
}

/// A quest port's dialogue dispatches `getQuest(X).setStage(...)` through the
/// quest object (lumbridge_cook_dialogue::quest_call): a class's override runs
/// instead of the base body, and the base body still runs without one.
#[test]
fn dialogue_quest_calls_dispatch_set_stage_through_the_object() {
    use rs09_server::world::content::lumbridge::lumbridge_cook_dialogue::{QuestCall, quest_call};
    let quest = |overrides: Json| {
        json!({"kind": "case", "quest": "THE_LOST_TRIBE", "index": 84, "button": 83, "points": 1,
               "configs": [465, 0, 0, 0], "when": "before", "overrides": overrides})
    };
    for (overrides, overridden) in [(json!({"setStage": true}), true), (json!({}), false)] {
        let mut w = world(&json!({
            "online": [],
            "quests": [quest(overrides)],
            "players": [{"name": "one", "stages": [[84, 10]]}],
        }));
        let answer = quest_call(&mut w, Player(0), "THE_LOST_TRIBE", QuestCall::SetStage(20));
        assert_eq!(answer, Ok(Some(0)));
        let events = w.recorder.lock().unwrap().events.clone();
        let stage = w.players[0].repository.stages.get(84).copied();
        if overridden {
            assert_eq!(events, vec![json!(["set_stage", "THE_LOST_TRIBE", 20])]);
            assert_eq!(stage, Some(10), "the override replaces the base body");
        } else {
            assert!(events.is_empty(), "{events:?}");
            assert_eq!(stage, Some(20), "the base body stores the increase");
        }
    }
    let mut w =
        world(&json!({"online": [], "quests": [], "players": [{"name": "one", "stages": []}]}));
    let missing = quest_call(&mut w, Player(0), "THE_LOST_TRIBE", QuestCall::SetStage(20));
    assert_eq!(
        missing,
        Ok(None),
        "getQuest answers null: nothing is called"
    );
}
