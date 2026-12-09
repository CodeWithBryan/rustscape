//! Native replay of the combat familiar special corpus: the case's declared
//! state answers every query as the oracle's recording world does, and every
//! recorded call is logged in the same form.
use rs09_game_core::random::JavaRandom;
use rs09_server::world::combat_swing::InteractionType;
use rs09_server::world::summoning::specials::{
    self, Anim, Class, Element, Error, Gaze, Gfx, Host, Item, Loc, Metal, NodeKind, Priority,
    Projectile, ProjectileKind, Result, SpecialPulse, Style, Void,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    pulses: Vec<SpecialPulse<String>>,
    draws: Vec<i64>,
    charged: bool,
    fields: HashMap<&'static str, i32>,
    last: Option<SpecialPulse<String>>,
    /// The owner's int attributes (`"fruitBat"` seeds "fruit-bat").
    attributes: HashMap<String, i32>,
    /// `Collections.shuffle`'s generator, seeded with `"shuffleSeed"`.
    shuffle: JavaRandom,
}

fn class(name: &str) -> Class {
    match name {
        "SpiritWolfNPC" => Class::SpiritWolf,
        "DreadfowlNPC" => Class::Dreadfowl,
        "IronTitanNPC" => Class::IronTitan,
        "SteelTitanNPC" => Class::SteelTitan,
        "ThornySnailNPC" => Class::ThornySnail,
        "ArcticBearNPC" => Class::ArcticBear,
        "SpiritJellyNPC" => Class::SpiritJelly,
        "SpiritLarupiaNPC" => Class::SpiritLarupia,
        "BronzeMinotaurNPC" => Class::Minotaur(Metal::Bronze),
        "IronMinotaurNPC" => Class::Minotaur(Metal::Iron),
        "SteelMinotaurNPC" => Class::Minotaur(Metal::Steel),
        "MithrilMinotaurNPC" => Class::Minotaur(Metal::Mithril),
        "AdamantMinotaurNPC" => Class::Minotaur(Metal::Adamant),
        "RuneMinotaurNPC" => Class::Minotaur(Metal::Rune),
        "AlbinoRatNPC" => Class::AlbinoRat,
        "GraniteCrabNPC" => Class::GraniteCrab,
        "GraniteLobsterNPC" => Class::GraniteLobster,
        "IbisNPC" => Class::Ibis,
        "MagpieNPC" => Class::Magpie,
        "EvilTurnipNPC" => Class::EvilTurnip,
        "SpiritKyattNPC" => Class::SpiritKyatt,
        "AbyssalLurkerNPC" => Class::AbyssalLurker,
        "AbyssalParasiteNPC" => Class::AbyssalParasite,
        "BarkerToadNPC" => Class::BarkerToad,
        "BullAntNPC" => Class::BullAnt,
        "SpiritTerrorbirdNPC" => Class::SpiritTerrorbird,
        "WarTortoiseNPC" => Class::WarTortoise,
        "SpiritKalphiteNPC" => Class::SpiritKalphite,
        "KaramthulhuOverlordNPC" => Class::KaramthulhuOverlord,
        "LavaTitanNPC" => Class::LavaTitan,
        "PrayingMantisNPC" => Class::PrayingMantis,
        "SpiritDagannothNPC" => Class::SpiritDagannoth,
        "SwampTitanNPC" => Class::SwampTitan,
        "TalonBeastNPC" => Class::TalonBeast,
        "GiantEntNPC" => Class::GiantEnt,
        "ObsidianGolemNPC" => Class::ObsidianGolem,
        "WolpertingerNPC" => Class::Wolpertinger,
        "FireTitanNPC" => Class::ElementalTitan(Element::Fire),
        "IceTitanNPC" => Class::ElementalTitan(Element::Ice),
        "MossTitanNPC" => Class::ElementalTitan(Element::Moss),
        "GeyserTitanNPC" => Class::GeyserTitan,
        "HoneyBadgerNPC" => Class::HoneyBadger,
        "VampireBatNPC" => Class::VampireBat,
        "SpiritMosquitoNPC" => Class::SpiritMosquito,
        "DesertWyrmNPC" => Class::DesertWyrm,
        "StrangerPlantNPC" => Class::StrangerPlant,
        "SpiritCockatrice" => Class::Cockatrice(Gaze::Cockatrice),
        "SpiritGuthatrice" => Class::Cockatrice(Gaze::Guthatrice),
        "SpiritZamatrice" => Class::Cockatrice(Gaze::Zamatrice),
        "SpiritPengatrice" => Class::Cockatrice(Gaze::Pengatrice),
        "SpiritCoraxatrice" => Class::Cockatrice(Gaze::Coraxatrice),
        "SpiritVulatrice" => Class::Cockatrice(Gaze::Vulatrice),
        "SpiritSaratrice" => Class::Cockatrice(Gaze::Saratrice),
        "BloatedLeechNPC" => Class::BloatedLeech,
        "UnicornStallionNPC" => Class::UnicornStallion,
        "SpiritTzKihNPC" => Class::SpiritTzKih,
        "SmokeDevilNPC" => Class::SmokeDevil,
        "RavenousLocustNPC" => Class::RavenousLocust,
        "SpiritScorpionNPC" => Class::SpiritScorpion,
        "GiantChinchompaNPC" => Class::GiantChinchompa,
        "ForgeRegentNPC" => Class::ForgeRegent,
        "VoidRavagerNPC" => Class::Void(Void::Ravager),
        "VoidShifterNPC" => Class::Void(Void::Shifter),
        "VoidSpinnerNPC" => Class::Void(Void::Spinner),
        "VoidTorcherNPC" => Class::Void(Void::Torcher),
        "SpiritSpiderNPC" => Class::SpiritSpider,
        "MacawNPC" => Class::Macaw,
        "FruitBatNPC" => Class::FruitBat,
        "SpiritCobraNPC" => Class::SpiritCobra,
        "PackYakNPC" => Class::PackYak,
        "BunyipNPC" => Class::Bunyip,
        "PyreLordNPC" => Class::PyreLord,
        "AbyssalTitanNPC" => Class::AbyssalTitan,
        "SpiritGraahkNPC" => Class::SpiritGraahk,
        "BeaverNPC" => Class::Beaver,
        "CompostMoundNPC" => Class::CompostMound,
        "HydraNPC" => Class::Hydra,
        other => panic!("{other}"),
    }
}

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}
fn anim(a: Anim) -> Value {
    json!([
        a.id,
        match a.priority {
            Priority::Mid => "MID",
            Priority::High => "HIGH",
        }
    ])
}
fn gfx(g: Gfx) -> Value {
    json!([g.id, g.height])
}
fn style(s: Style) -> &'static str {
    match s {
        Style::Melee => "MELEE",
        Style::Magic => "MAGIC",
        Style::Range => "RANGE",
    }
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn flag(&self, name: &str) -> bool {
        self.state
            .get(name)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn number(&self, name: &str, fallback: i64) -> i32 {
        self.state
            .get(name)
            .and_then(Value::as_i64)
            .unwrap_or(fallback) as i32
    }
    /// The case's declared `InteractionType` name (STILL_INTERACT when
    /// undeclared).
    fn interaction(&self, name: &str) -> InteractionType {
        match self.state.get(name).and_then(Value::as_str) {
            Some("NO_INTERACT") => InteractionType::NoInteract,
            Some("MOVE_INTERACT") => InteractionType::MoveInteract,
            _ => InteractionType::StillInteract,
        }
    }
    /// The case's `"amounts"` of a container kind (0 when undeclared).
    fn amount(&self, kind: &str, id: i32) -> i32 {
        self.state
            .get("amounts")
            .and_then(|a| a.get(kind))
            .and_then(|a| a.get(id.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn level(&self) -> i32 {
        self.state["level"].as_i64().unwrap() as i32
    }
    fn draw(&mut self, name: &str, max: i32) -> Result<i32> {
        self.emit(json!([name, max]));
        if self.draws.is_empty() {
            return Err(Error::Binding("index".into()));
        }
        Ok(self.draws.remove(0) as i32)
    }
}

impl Host for World {
    type Node = String;
    type State = ();
    fn this(&mut self) -> Result<String> {
        Ok("f".into())
    }
    fn owner(&mut self) -> Result<String> {
        Ok("p".into())
    }
    fn kind(&mut self, node: &String) -> NodeKind {
        match node.as_str() {
            "t" => match self.state["target"].as_str() {
                Some("npc") => NodeKind::Npc,
                Some("player") => NodeKind::Player,
                Some("scenery") => NodeKind::Scenery,
                _ => NodeKind::Other,
            },
            "p" => NodeKind::Player,
            _ => NodeKind::Npc,
        }
    }
    fn location(&mut self, node: &String) -> Result<Option<Loc>> {
        Ok(self.state["locations"].get(node.as_str()).map(|v| {
            let v: Vec<i32> = v
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_i64().unwrap() as i32)
                .collect();
            [v[0], v[1], v[2]]
        }))
    }
    fn npc_id(&mut self, _npc: &String) -> Result<i32> {
        Ok(self.state["targetId"].as_i64().unwrap() as i32)
    }
    fn walk_radius(&mut self, _npc: &String) -> Result<i32> {
        Ok(self.state["walkRadius"].as_i64().unwrap() as i32)
    }
    fn in_cutscene(&mut self) -> Result<bool> {
        Ok(self.flag("cutscene"))
    }
    fn wolf_dialogue(&mut self) -> Result<bool> {
        Ok(self.flag("wolfDial"))
    }
    fn can_attack(&mut self, target: Option<&String>) -> Result<bool> {
        self.emit(json!(["can_attack", target]));
        Ok(self.flag("canAttack"))
    }
    fn can_combat_special(&mut self, target: Option<&String>) -> Result<bool> {
        self.emit(json!(["can_combat_special", target]));
        if let Some(keys) = self.state.get("combatable").and_then(Value::as_array) {
            return Ok(target.is_some_and(|t| keys.contains(&json!(t))));
        }
        Ok(self.flag("canCombatSpecial"))
    }
    fn visualize_special_move(&mut self) -> Result<()> {
        self.emit(json!(["visualize_special_move"]));
        Ok(())
    }
    fn send_familiar_hit(
        &mut self,
        target: Option<&String>,
        max_hit: i32,
        graphics: Option<Gfx>,
    ) -> Result<()> {
        self.emit(json!([
            "send_familiar_hit",
            target,
            max_hit,
            graphics.map(gfx)
        ]));
        Ok(())
    }
    fn familiar_projectile(&mut self, target: Option<&String>, id: i32) -> Result<()> {
        self.emit(json!(["familiar_projectile", target, id]));
        Ok(())
    }
    fn message(&mut self, player: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", player, text]));
        Ok(())
    }
    fn play_audio(&mut self, player: &String, sound: i32) -> Result<()> {
        self.emit(json!(["play_audio", player, sound]));
        Ok(())
    }
    fn face_temporary(
        &mut self,
        entity: &String,
        target: Option<&String>,
        reset: Option<&String>,
        ticks: i32,
    ) -> Result<()> {
        self.emit(json!(["face_temporary", entity, target, reset, ticks]));
        Ok(())
    }
    fn visualize(&mut self, entity: &String, a: Anim, g: Gfx) -> Result<()> {
        self.emit(json!(["visualize", entity, anim(a), gfx(g)]));
        Ok(())
    }
    fn animate(&mut self, entity: &String, a: Anim) -> Result<()> {
        self.emit(json!(["animate", entity, anim(a)]));
        Ok(())
    }
    fn graphics(&mut self, entity: &String, g: Gfx, delay: i32) -> Result<()> {
        self.emit(json!(["graphics", entity, gfx(g), delay]));
        Ok(())
    }
    fn projectile(
        &mut self,
        source: &String,
        target: Option<&String>,
        p: Projectile,
    ) -> Result<()> {
        let kind = match p.kind {
            ProjectileKind::Magic => "magic",
            ProjectileKind::Ranged => "ranged",
            ProjectileKind::Create => "create",
        };
        self.emit(json!([
            "projectile",
            kind,
            source,
            target,
            p.id,
            p.start_height,
            p.end_height,
            p.delay,
            p.angle,
            p.speed
        ]));
        Ok(())
    }
    fn next_attack(&mut self, entity: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["next_attack", entity, ticks]));
        Ok(())
    }
    fn static_level(&mut self, entity: &String, skill: i32) -> Result<i32> {
        self.emit(json!(["static_level", entity, skill]));
        Ok(self.state["level"].as_i64().unwrap() as i32)
    }
    fn update_level(
        &mut self,
        entity: &String,
        skill: i32,
        amount: i32,
        maximum: i32,
    ) -> Result<()> {
        self.emit(json!(["update_level", entity, skill, amount, maximum]));
        Ok(())
    }
    fn stun(&mut self, entity: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["stun", entity, ticks]));
        Ok(())
    }
    fn walk_to(&mut self, entity: &String, d: Loc) -> Result<()> {
        self.emit(json!(["find_path", entity, d[0], d[1], d[2]]));
        self.emit(json!(["walk", entity, d[0], d[1], d[2]]));
        Ok(())
    }
    fn cutscene_stop(&mut self, fade: bool) -> Result<()> {
        self.emit(json!(["cutscene_stop", fade]));
        Ok(())
    }
    fn wolf_dialogue_handle(&mut self) -> Result<()> {
        self.emit(json!(["dialogue_handle", 0, 0]));
        Ok(())
    }
    fn battle_state(&mut self, attacker: &String, victim: &String) -> Result<()> {
        self.emit(json!(["battle_state", attacker, victim]));
        Ok(())
    }
    fn accurate_impact(&mut self, s: Style, attacker: &String, victim: &String) -> Result<bool> {
        self.emit(json!(["accurate_impact", style(s), attacker, victim]));
        Ok(self.flag("accurate"))
    }
    fn set_estimated_hit(&mut self, _state: &mut (), hit: i32) -> Result<()> {
        self.emit(json!(["set_estimated_hit", hit]));
        Ok(())
    }
    fn handle_impact(
        &mut self,
        target: &String,
        source: &String,
        hit: i32,
        s: Style,
        _state: &mut (),
    ) -> Result<()> {
        self.emit(json!(["handle_impact", target, source, hit, style(s)]));
        Ok(())
    }
    fn forager_produce(&mut self, item: Item) -> Result<bool> {
        self.emit(json!(["forager_produce", item.id, item.amount]));
        Ok(self.flag("produce"))
    }
    fn is_owner_attackable(&mut self) -> Result<bool> {
        self.emit(json!(["is_owner_attackable"]));
        Ok(self.flag("ownerAttackable"))
    }
    fn call(&mut self) -> Result<bool> {
        self.emit(json!(["familiar_call"]));
        Ok(true)
    }
    fn lock(&mut self, entity: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", entity, ticks]));
        Ok(())
    }
    fn update_level_by(&mut self, entity: &String, skill: i32, amount: i32) -> Result<()> {
        self.emit(json!(["update_level_by", entity, skill, amount]));
        Ok(())
    }
    fn heal(&mut self, entity: &String, amount: i32) -> Result<()> {
        self.emit(json!(["heal", entity, amount]));
        Ok(())
    }
    fn add_experience(&mut self, player: &String, skill: i32, experience: f64) -> Result<()> {
        self.emit(json!(["add_experience", player, skill, bits(experience)]));
        Ok(())
    }
    fn object_at(&mut self, l: Loc) -> Result<bool> {
        self.emit(json!(["object_at", l[0], l[1], l[2]]));
        Ok(self
            .state
            .get("objects")
            .and_then(Value::as_array)
            .is_some_and(|tiles| {
                tiles
                    .iter()
                    .filter_map(Value::as_array)
                    .any(|t| t[..3] == [json!(l[0]), json!(l[1]), json!(l[2])])
            }))
    }
    fn ground_item(&mut self, item: Item, l: Loc, player: &String) -> Result<()> {
        self.emit(json!([
            "ground_item",
            item.id,
            item.amount,
            l[0],
            l[1],
            l[2],
            player
        ]));
        Ok(())
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        self.draw("random", max)
    }
    fn randomize(&mut self, max: i32) -> Result<i32> {
        self.draw("randomize", max)
    }
    fn level(&mut self, entity: &String, skill: i32) -> Result<i32> {
        self.emit(json!(["level", entity, skill]));
        let level = World::level(self);
        let fallback = self.number("dynamic", level as i64);
        Ok(
            match self.state.get("dynamicLevels").and_then(Value::as_array) {
                Some(levels) => levels[skill as usize].as_i64().unwrap() as i32,
                None => fallback,
            },
        )
    }
    fn lifepoints(&mut self, entity: &String) -> Result<i32> {
        self.emit(json!(["lifepoints", entity]));
        Ok(self.number("hp", 10))
    }
    fn maximum_lifepoints(&mut self, entity: &String) -> Result<i32> {
        self.emit(json!(["maximum_lifepoints", entity]));
        Ok(self.number("maxHp", 10))
    }
    fn heal_no_restrictions(&mut self, entity: &String, amount: i32) -> Result<()> {
        self.emit(json!(["heal_no_restrictions", entity, amount]));
        Ok(())
    }
    fn decrement_prayer_points(&mut self, entity: &String, amount: f64) -> Result<()> {
        self.emit(json!(["decrement_prayer_points", entity, bits(amount)]));
        Ok(())
    }
    fn run_energy(&mut self, player: &String) -> Result<f64> {
        self.emit(json!(["run_energy", player]));
        Ok(f64::from(self.number("runEnergy", 50)))
    }
    fn update_run_energy(&mut self, player: &String, amount: f64) -> Result<()> {
        self.emit(json!(["update_run_energy", player, bits(amount)]));
        Ok(())
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        self.emit(json!(["random_range", a, b]));
        if self.draws.is_empty() {
            return Err(Error::Binding("index".into()));
        }
        Ok(self.draws.remove(0) as i32)
    }
    fn attack_animation(&mut self, entity: &String) -> Result<Option<Anim>> {
        self.emit(json!(["attack_animation", entity]));
        Ok(Some(Anim::mid(self.number("attackAnim", 0))))
    }
    fn bonuses(&mut self, entity: &String) -> Result<Vec<i32>> {
        self.emit(json!(["bonuses", entity]));
        Ok(self
            .state
            .get("bonuses")
            .and_then(Value::as_array)
            .ok_or(Error::Null)?
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect())
    }
    fn combat_attack(&mut self, entity: &String, target: Option<&String>) -> Result<()> {
        self.emit(json!(["combat_attack", entity, target]));
        Ok(())
    }
    fn apply_poison(&mut self, victim: &String, source: &String, severity: i32) -> Result<()> {
        self.emit(json!(["apply_poison", victim, source, severity]));
        Ok(())
    }
    fn manual_hit(&mut self, victim: &String, source: &String, hit: i32) -> Result<()> {
        self.emit(json!(["manual_hit", victim, source, hit]));
        Ok(())
    }
    fn charged(&mut self) -> Result<bool> {
        Ok(self.charged)
    }
    fn charge(&mut self) -> Result<()> {
        self.emit(json!(["charge"]));
        self.charged = true;
        Ok(())
    }
    fn is_charged(&mut self) -> Result<bool> {
        self.emit(json!(["is_charged"]));
        Ok(self.charged)
    }
    fn cure_poison(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["cure_poison", entity]));
        Ok(())
    }
    fn remove_timer(&mut self, entity: &String, identifier: &str) -> Result<()> {
        self.emit(json!(["remove_timer", entity, identifier]));
        Ok(())
    }
    fn local_entities(&mut self, l: Loc, distance: i32) -> Result<Vec<String>> {
        self.emit(json!(["local_entities", l[0], l[1], l[2], distance]));
        Ok(self
            .state
            .get("local")
            .and_then(Value::as_array)
            .ok_or(Error::Null)?
            .iter()
            .map(|k| k.as_str().unwrap().to_owned())
            .collect())
    }
    fn can_combat_special_quiet(&mut self, target: Option<&String>) -> Result<bool> {
        self.emit(json!(["can_combat_special", target, false]));
        if let Some(keys) = self.state.get("combatable").and_then(Value::as_array) {
            return Ok(target.is_some_and(|t| keys.contains(&json!(t))));
        }
        Ok(self.flag("canCombatSpecial"))
    }
    fn send_chat(&mut self, entity: &String, text: &str) -> Result<()> {
        self.emit(json!(["send_chat", entity, text]));
        Ok(())
    }
    fn execute_special_move(&mut self, node: Option<&String>) -> Result<bool> {
        self.emit(json!(["execute_special_move", node]));
        Ok(self.flag("execute"))
    }
    fn dismiss(&mut self) -> Result<()> {
        self.emit(json!(["dismiss"]));
        Ok(())
    }
    fn set_charged(&mut self, charged: bool) -> Result<()> {
        self.emit(json!(["set_charged", charged]));
        self.charged = charged;
        Ok(())
    }
    fn lock_indefinitely(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["lock_indefinitely", entity]));
        Ok(())
    }
    fn unlock(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["unlock", entity]));
        Ok(())
    }
    fn set_teleport_location(&mut self, entity: &String, l: Loc) -> Result<()> {
        self.emit(json!(["set_teleport_location", entity, l[0], l[1], l[2]]));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.number("ticks", 0))
    }
    fn field(&mut self, name: &'static str) -> Result<i32> {
        Ok(self.fields.get(name).copied().unwrap_or(0))
    }
    fn set_field(&mut self, name: &'static str, value: i32) -> Result<()> {
        self.fields.insert(name, value);
        Ok(())
    }
    fn inventory(&mut self, player: &String) -> Result<Vec<Option<Item>>> {
        self.emit(json!(["inventory", player]));
        Ok(self
            .state
            .get("inventories")
            .and_then(|v| v.get(player.as_str()))
            .and_then(Value::as_array)
            .map(|items| items.iter().map(item_of).collect())
            .unwrap_or_default())
    }
    fn inventory_remove(&mut self, player: &String, item: Item) -> Result<bool> {
        self.emit(json!(["inventory_remove", player, item.id, item.amount]));
        Ok(!self.flag("removeFails"))
    }
    fn inventory_add(&mut self, player: &String, item: Item) -> Result<bool> {
        self.emit(json!(["inventory_add", player, item.id, item.amount]));
        Ok(!self.flag("addFails"))
    }
    fn free_slots(&mut self, player: &String) -> Result<i32> {
        self.emit(json!(["free_slots", player]));
        Ok(self.number("freeSlots", 28))
    }
    fn equipment(&mut self, player: &String, slot: i32) -> Result<Option<Item>> {
        self.emit(json!(["equipment_get", player, slot]));
        Ok(self
            .state
            .get("equipment")
            .and_then(|v| v.get(player.as_str()))
            .and_then(|v| v.get(slot.to_string()))
            .and_then(item_of))
    }
    fn equipment_remove(&mut self, player: &String, item: Item) -> Result<bool> {
        self.emit(json!(["equipment_remove", player, item.id, item.amount]));
        Ok(!self.flag("removeFails"))
    }
    fn consumable(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["consumable", id]));
        Ok(self
            .state
            .get("consumables")
            .and_then(Value::as_array)
            .is_some_and(|ids| ids.contains(&json!(id))))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.emit(json!(["item_name", id]));
        Ok(self
            .state
            .get("names")
            .and_then(|v| v.get(id.to_string()))
            .and_then(Value::as_str)
            .unwrap_or("null")
            .to_owned())
    }
    fn positioned_graphic(
        &mut self,
        _player: &String,
        id: i32,
        height: i32,
        delay: i32,
        l: Loc,
    ) -> Result<()> {
        self.emit(json!([
            "positioned_graphic",
            id,
            height,
            delay,
            l[0],
            l[1],
            l[2]
        ]));
        Ok(())
    }
    fn teleport_permitted(&mut self, l: Loc) -> Result<bool> {
        self.emit(json!(["teleport_permitted", l[0], l[1], l[2]]));
        Ok(!self
            .state
            .get("blocked")
            .and_then(Value::as_array)
            .is_some_and(|tiles| tiles.contains(&json!([l[0], l[1], l[2]]))))
    }
    fn animate_delayed(&mut self, entity: &String, a: Anim, delay: i32) -> Result<()> {
        self.emit(json!(["animate_delayed", entity, anim(a), delay]));
        Ok(())
    }
    fn attribute_int(&mut self, _player: &String, key: &str, default: i32) -> Result<i32> {
        Ok(self.attributes.get(key).copied().unwrap_or(default))
    }
    fn set_attribute_int(&mut self, player: &String, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["set_attribute", player, key, value]));
        self.attributes.insert(key.to_owned(), value);
        Ok(())
    }
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32> {
        self.shuffle.next_bound(bound).ok_or(Error::Index)
    }
    fn inventory_replace(&mut self, player: &String, item: Item, slot: i32) -> Result<()> {
        self.emit(json!([
            "inventory_replace",
            player,
            item.id,
            item.amount,
            slot
        ]));
        Ok(())
    }
    fn bankable(&mut self, id: i32) -> Result<bool> {
        Ok(!self
            .state
            .get("unbankable")
            .and_then(Value::as_array)
            .is_some_and(|ids| ids.contains(&json!(id))))
    }
    fn unnoted(&mut self, id: i32) -> Result<bool> {
        Ok(!self
            .state
            .get("noted")
            .and_then(Value::as_object)
            .is_some_and(|m| m.contains_key(&id.to_string())))
    }
    fn note_change(&mut self, id: i32) -> Result<i32> {
        Ok(self
            .state
            .get("noted")
            .and_then(|m| m.get(id.to_string()))
            .and_then(Value::as_i64)
            .map_or(id, |v| v as i32))
    }
    fn bank_add(&mut self, player: &String, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["bank_add", player, id, amount]));
        Ok(!self.flag("bankAddFails"))
    }
    fn container_remove(
        &mut self,
        player: &String,
        holder: specials::Holder,
        item: Item,
    ) -> Result<bool> {
        let name = match holder {
            specials::Holder::Inventory => "INVENTORY",
            specials::Holder::Bank => "BANK",
        };
        self.emit(json!([
            "container_remove",
            player,
            name,
            item.id,
            item.amount
        ]));
        Ok(!self
            .state
            .get("apiRemoveFails")
            .and_then(Value::as_array)
            .is_some_and(|names| names.contains(&json!(name))))
    }
    fn dupe_alert(&mut self, player: &String, text: &str) -> Result<()> {
        self.emit(json!(["dupe_alert", player, text]));
        Ok(())
    }
    fn close_dialogue(&mut self, player: &String) -> Result<()> {
        self.emit(json!(["close_dialogue", player]));
        Ok(())
    }
    fn cooked_consumable(&mut self, id: i32) -> Result<bool> {
        if !self.consumable(id)? {
            return Err(Error::Null);
        }
        Ok(!self.flag("nullConsumable"))
    }
    fn cook_level(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["cook_level", id]));
        self.state
            .get("cookLevels")
            .and_then(|m| m.get(id.to_string()))
            .and_then(Value::as_i64)
            .map(|v| v as i32)
            .ok_or(Error::Null)
    }
    fn health_effect(&mut self, player: &String, _id: i32) -> Result<i32> {
        self.emit(json!(["health_effect", player]));
        Ok(self.number("health", 0))
    }
    fn open_jewellery(&mut self, player: &String) -> Result<()> {
        self.emit(json!(["open_jewellery", player]));
        Ok(())
    }
    fn inventory_amount(&mut self, player: &String, id: i32) -> Result<i32> {
        self.emit(json!(["inventory_amount", player, id]));
        Ok(self.amount("inventory", id))
    }
    fn burden_amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["burden_amount", "f", id]));
        Ok(self.amount("burden", id))
    }
    fn burden_remove(&mut self, item: Item) -> Result<bool> {
        self.emit(json!(["burden_remove", "f", item.id, item.amount]));
        Ok(!self.flag("removeFails"))
    }
    fn bank_has_space(&mut self, player: &String, items: &[Item]) -> Result<bool> {
        let row: Vec<Value> = items.iter().map(|i| json!([i.id, i.amount])).collect();
        self.emit(json!(["bank_has_space", player, row]));
        Ok(!self.flag("noSpace"))
    }
    fn is_owner(&mut self, player: &String) -> Result<bool> {
        self.emit(json!(["is_owner", player, "f"]));
        Ok(player == "p" && !self.flag("notOwner"))
    }
    fn movement_locked(&mut self, entity: &String) -> Result<bool> {
        self.emit(json!(["movement_locked", entity]));
        Ok(self.flag("movementLocked"))
    }
    fn is_poisoned(&mut self, entity: &String) -> Result<bool> {
        self.emit(json!(["is_poisoned", entity]));
        Ok(self.flag("poisoned"))
    }
    fn set_invisible(&mut self, entity: &String, invisible: bool) -> Result<()> {
        self.emit(json!(["set_invisible", entity, invisible]));
        Ok(())
    }
    fn scenery_at(&mut self, l: Loc) -> Result<Option<(i32, String)>> {
        self.emit(json!(["object_at", l[0], l[1], l[2]]));
        let row = self
            .state
            .get("objects")
            .and_then(Value::as_array)
            .and_then(|rows| {
                rows.iter()
                    .filter_map(Value::as_array)
                    .find(|t| t[..3] == [json!(l[0]), json!(l[1]), json!(l[2])])
            });
        Ok(row.map(|t| match t.get(3) {
            Some(id) => (
                id.as_i64().unwrap() as i32,
                t[4].as_str().unwrap().to_owned(),
            ),
            None => (0, String::new()),
        }))
    }
    fn animation_ticks(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["animation_ticks", id]));
        Ok(self.number("animTicks", 3))
    }
    fn in_zone(&mut self, entity: &String, name: &str) -> Result<bool> {
        self.emit(json!(["in_zone", entity, name]));
        Ok(self
            .state
            .get("zones")
            .and_then(Value::as_array)
            .is_some_and(|z| z.contains(&json!(name))))
    }
    fn move_step(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["move_step", entity]));
        Ok(())
    }
    fn scenery_name(&mut self, _scenery: &String) -> Result<String> {
        Ok(self.state["sceneryName"].as_str().unwrap_or("").to_owned())
    }
    fn walk_from(&mut self, entity: &String, a: Loc, d: Loc) -> Result<()> {
        self.emit(json!([
            "find_path_from",
            a[0],
            a[1],
            a[2],
            d[0],
            d[1],
            d[2]
        ]));
        self.emit(json!(["walk", entity, d[0], d[1], d[2]]));
        Ok(())
    }
    fn clear_pulses(&mut self, entity: &String) -> Result<()> {
        self.emit(json!(["clear_pulses", entity]));
        Ok(())
    }
    fn face_location(&mut self, entity: &String, l: Loc) -> Result<()> {
        self.emit(json!(["face_location", entity, l[0], l[1], l[2]]));
        Ok(())
    }
    fn ground_item_kept(&mut self, item: Item, l: Loc, player: &String) -> Result<usize> {
        self.ground_item(item, l, player)?;
        Ok(0)
    }
    fn ground_active(&mut self, _ground: usize) -> Result<bool> {
        self.emit(json!(["ground_active", "g"]));
        Ok(!self.flag("groundGone"))
    }
    fn ground_destroy(&mut self, _ground: usize) -> Result<()> {
        self.emit(json!(["ground_destroy", "g"]));
        Ok(())
    }
    fn add_fire(&mut self, _player: &String, fire: i32, l: Loc, life: i32) -> Result<()> {
        self.emit(json!([
            "add_fire",
            fire,
            l[0],
            l[1],
            l[2],
            life,
            [specials::plugins::ASHES]
        ]));
        Ok(())
    }
    fn finish_diary(&mut self, player: &String, kind: i32, level: i32, task: i32) -> Result<()> {
        self.emit(json!(["finish_diary", player, kind, level, task]));
        Ok(())
    }
    fn is_attacking(&mut self, entity: &String) -> Result<bool> {
        self.emit(json!(["is_attacking", entity]));
        Ok(self.flag("attacking"))
    }
    fn in_combat(&mut self, entity: &String) -> Result<bool> {
        self.emit(json!(["in_combat", entity]));
        Ok(self.flag("inCombat"))
    }
    fn next_attack_tick(&mut self, entity: &String) -> Result<i32> {
        self.emit(json!(["next_attack_tick", entity]));
        Ok(self.number("nextAttack", 0))
    }
    fn magic_can_swing(
        &mut self,
        entity: &String,
        victim: Option<&String>,
    ) -> Result<InteractionType> {
        self.emit(json!(["magic_can_swing", entity, victim]));
        Ok(self.interaction("magicCanSwing"))
    }
    fn super_can_swing(&mut self, entity: &String, victim: &String) -> Result<InteractionType> {
        self.emit(json!(["super_can_swing", entity, victim]));
        Ok(self.interaction("superCanSwing"))
    }
    fn super_swing(
        &mut self,
        entity: &String,
        victim: Option<&String>,
        _state: &mut (),
    ) -> Result<i32> {
        self.emit(json!(["super_swing", entity, victim]));
        Ok(self.number("superSwing", 1))
    }
    fn handler_accurate_impact(&mut self, entity: &String, victim: &String) -> Result<bool> {
        self.emit(json!(["handler_accurate_impact", entity, victim]));
        Ok(self.flag("accurate"))
    }
    fn handler_calculate_hit(&mut self, entity: &String, victim: &String) -> Result<i32> {
        self.emit(json!(["handler_calculate_hit", entity, victim, bits(1.0)]));
        Ok(self.number("maxHit", 5))
    }
    fn handler_current_style(&mut self) -> Result<Option<Style>> {
        self.emit(json!(["handler_current_style"]));
        Ok(
            match self.state.get("currentStyle").and_then(Value::as_str) {
                Some("MELEE") => Some(Style::Melee),
                Some("RANGE") => Some(Style::Range),
                Some("MAGIC") => Some(Style::Magic),
                _ => None,
            },
        )
    }
    fn set_maximum_hit(&mut self, _state: &mut (), max: i32) -> Result<()> {
        self.emit(json!(["set_maximum_hit", max]));
        Ok(())
    }
    fn set_style(&mut self, _state: &mut (), s: Option<Style>) -> Result<()> {
        self.emit(json!(["set_style", s.map(style)]));
        Ok(())
    }
    fn set_targets(&mut self, _state: &mut (), extra: Vec<()>) -> Result<()> {
        self.emit(json!(["set_targets", extra.len() + 1, true]));
        Ok(())
    }
    fn inventory_add_or_drop(&mut self, player: &String, item: Item) -> Result<bool> {
        self.emit(json!([
            "inventory_add_or_drop",
            player,
            item.id,
            item.amount
        ]));
        Ok(!self.flag("addFails"))
    }
    fn farming_patch(&mut self, scenery: &String) -> Result<bool> {
        self.emit(json!(["farming_patch", scenery]));
        Ok(self.flag("patch"))
    }
    fn regrow_patch(&mut self, owner: &String, _scenery: &String) -> Result<()> {
        self.emit(json!(["patch_for", owner, true]));
        self.emit(json!(["regrow_if_tree_stump"]));
        Ok(())
    }
    fn compost_bin(
        &mut self,
        owner: &String,
        scenery: &String,
    ) -> Result<Option<specials::scenery::Bin>> {
        self.emit(json!(["compost_bins", scenery]));
        let Some(bin) = self.state.get("bin").filter(|b| !b.is_null()).cloned() else {
            return Ok(None);
        };
        self.emit(json!(["bin_for", owner]));
        let get = |name: &str| bin.get(name).and_then(Value::as_bool).unwrap_or(false);
        Ok(Some(specials::scenery::Bin {
            finished: get("finished"),
            full: get("full"),
            closed: get("closed"),
        }))
    }
    fn compost_bin_fill(&mut self, owner: &String, scenery: &String, item: Item) -> Result<()> {
        // CompostBins.forObject and getBinForPlayer again are this
        // service's lookups; the original holds the bin.
        let _ = (owner, scenery);
        self.emit(json!(["bin_add", item.id, item.amount]));
        self.emit(json!(["bin_close"]));
        Ok(())
    }
    fn submit(&mut self, delay: i32, pulse: SpecialPulse<String>) -> Result<()> {
        self.emit(json!(["submit", delay]));
        self.pulses.push(pulse);
        Ok(())
    }
}

fn interaction_name(i: InteractionType) -> &'static str {
    match i {
        InteractionType::StillInteract => "STILL_INTERACT",
        InteractionType::MoveInteract => "MOVE_INTERACT",
        InteractionType::NoInteract => "NO_INTERACT",
    }
}

/// `CompostMoundDialogue`'s calls, recorded as the oracle's DialoguePlugin
/// adapter records them.
impl specials::scenery::Dialogue for World {
    type Node = String;
    fn player(&mut self) -> Result<String> {
        Ok("p".into())
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        self.emit(json!(["options", options]));
        Ok(())
    }
    fn npc(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["npc", specials::scenery::COMPOST_MOUND[0], lines]));
        Ok(())
    }
    fn say(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["player", lines]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
    fn open_forager_interface(&mut self) -> Result<()> {
        if self.flag("noFamiliar") {
            return Err(Error::Null);
        }
        self.emit(json!(["open_forager_interface"]));
        Ok(())
    }
    fn level(&mut self, player: &String, skill: i32) -> Result<i32> {
        Host::level(self, player, skill)
    }
    fn static_level(&mut self, player: &String, skill: i32) -> Result<i32> {
        Host::static_level(self, player, skill)
    }
    fn update_level_by(&mut self, player: &String, skill: i32, amount: i32) -> Result<()> {
        Host::update_level_by(self, player, skill, amount)
    }
    fn message(&mut self, player: &String, text: &str) -> Result<()> {
        Host::message(self, player, text)
    }
}

/// A declared `[id, amount]` (null: no item).
fn item_of(v: &Value) -> Option<Item> {
    let a = v.as_array()?;
    Some(Item::new(
        a[0].as_i64().unwrap() as i32,
        a[1].as_i64().unwrap() as i32,
    ))
}

/// The case's declared battle state for `adjustPlayerBattle`.
fn battle(state: &Map<String, Value>) -> specials::Battle<String> {
    let b = &state["battle"];
    specials::Battle {
        style: b.get("style").and_then(Value::as_str).map(|s| match s {
            "MELEE" => Style::Melee,
            "MAGIC" => Style::Magic,
            _ => Style::Range,
        }),
        weapon: b.get("weapon").and_then(Value::as_array).map(|w| {
            (
                w[0].as_i64().unwrap() as i32,
                w[1].as_str().unwrap().to_owned(),
            )
        }),
        victim: b.get("victim").and_then(Value::as_str).map(str::to_owned),
    }
}

/// Every operation of one case: `{value, error, trace}` as the oracle writes them.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let draws = state["draws"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap())
        .collect();
    let mut w = World {
        state,
        trace: Vec::new(),
        pulses: Vec::new(),
        draws,
        charged: false,
        fields: HashMap::new(),
        last: None,
        attributes: HashMap::new(),
        shuffle: JavaRandom::new(0),
    };
    w.shuffle = JavaRandom::new(i64::from(w.number("shuffleSeed", 0)));
    if w.state.get("fruitBat").is_some() {
        let value = w.number("fruitBat", 0);
        w.attributes.insert("fruit-bat".to_owned(), value);
    }
    w.charged = w.flag("charged");
    let class = class(case["class"].as_str().unwrap());
    let id = case["id"].as_i64().unwrap();
    let target: Option<String> = w.state["target"].as_str().map(|_| "t".to_owned());
    let mut out = Vec::new();
    // The open CompostMoundDialogue's stage.
    let mut dialogue: Option<i32> = None;
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result: Result<Value> = match op["op"].as_str().unwrap() {
            "construct" => 'construct: {
                // The prototype's field initializers (its super call
                // records nothing without an owner).
                if let Err(e) = specials::constructed(&mut w, class) {
                    break 'construct Err(e);
                }
                let c = class.construction();
                w.emit(json!([
                    "familiar",
                    id,
                    c.ticks,
                    c.pouch_id,
                    c.special_cost,
                    c.attack_style
                ]));
                if let Some(size) = c.burden {
                    w.emit(json!(["burden", size]));
                }
                if let Some(items) = &c.forager {
                    w.emit(json!(["forager", items]));
                }
                if let Err(e) = specials::constructed(&mut w, class) {
                    break 'construct Err(e);
                }
                let boosts: Vec<Value> =
                    c.boosts.iter().map(|(s, b)| json!([s, bits(*b)])).collect();
                let text = match specials::text(&mut w, class) {
                    Ok(text) => text,
                    Err(e) => break 'construct Err(e),
                };
                Ok(json!([
                    c.ids,
                    text,
                    c.poison_immune,
                    style(c.style),
                    boosts
                ]))
            }
            "special" => specials::special_move(&mut w, class, target.as_ref()).map(Value::from),
            "itemspecial" => {
                let a = op["item"].as_array().unwrap();
                let item = specials::items::ItemNode {
                    id: a[0].as_i64().unwrap() as i32,
                    amount: a[1].as_i64().unwrap() as i32,
                    slot: a[2].as_i64().unwrap() as i32,
                };
                specials::special_move_on_item(&mut w, class, item)
                    .expect("an item class")
                    .map(Value::from)
            }
            "configure" => {
                if let Some(handler) = specials::plugins::use_handler(class) {
                    if handler.defined {
                        w.emit(json!(["define_plugin", handler.name]));
                    }
                    for (id, kind) in handler.keys {
                        w.emit(json!(["add_use_handler", id, kind]));
                    }
                }
                use specials::plugins::OptionKey;
                match specials::plugins::option_handler(class) {
                    Some((name, option, OptionKey::Definitions(ids))) => {
                        w.emit(json!(["define_plugin", name]));
                        for id in ids {
                            w.emit(json!(["npc_handler", id, format!("option:{option}")]));
                        }
                    }
                    Some((_, option, OptionKey::Global)) => {
                        w.emit(json!(["npc_option_handler", option]));
                    }
                    None => {}
                }
                if class == Class::CompostMound {
                    // DialogueInterpreter.contains(getIds()[1]), then the dialogue's definePlugin.
                    w.emit(json!([
                        "dialogue_contains",
                        specials::scenery::COMPOST_MOUND[1]
                    ]));
                    if !w.flag("dialogueRegistered") {
                        w.emit(json!([
                            "define_plugin",
                            specials::scenery::COMPOST_DIALOGUE
                        ]));
                    }
                }
                Ok(Value::Null)
            }
            "option" => {
                let player = op["player"].as_str().unwrap().to_owned();
                specials::plugins::option(&mut w, class, &player).map(Value::from)
            }
            "usewith" => {
                let a = op["item"].as_array().unwrap();
                let item = specials::items::ItemNode {
                    id: a[0].as_i64().unwrap() as i32,
                    amount: a[1].as_i64().unwrap() as i32,
                    slot: a[2].as_i64().unwrap() as i32,
                };
                let player = op.get("player").and_then(Value::as_str).unwrap_or("p");
                specials::plugins::use_with(&mut w, class, &player.to_owned(), item)
                    .map(Value::from)
            }
            "ticks" => {
                w.state.insert("ticks".into(), op["ticks"].clone());
                Ok(Value::Null)
            }
            "npctick" => {
                w.emit(json!(["npc_tick"]));
                specials::ticked(&mut w, class).map(|()| Value::Null)
            }
            // ((Forager) familiar): a cast for any other class.
            "passive" | "produce" if !class.is_forager() => Err(Error::Cast),
            "passive" => specials::passive_action(&mut w, class).map(|()| Value::Null),
            "produce" => specials::produce_random(&mut w, class).map(Value::from),
            // ((Forager) familiar).getRandom(): a cast for any other class.
            "random" if !class.is_forager() => Err(Error::Cast),
            "random" => Ok(json!(class.forager_random())),
            "text" => specials::text(&mut w, class).map(Value::from),
            "charged" => specials::is_charged(&mut w, class).map(Value::from),
            "allowed" => {
                let item = Item::one(op["item"].as_i64().unwrap() as i32);
                specials::allowed(&mut w, class, item).map(|go| {
                    if go {
                        w.emit(json!(["burden_is_allowed", "p", item.id, item.amount]));
                        Value::from(w.flag("allowed"))
                    } else {
                        Value::from(false)
                    }
                })
            }
            "visualize" => specials::visualize_override(&mut w, class).map(|done| {
                if !done {
                    w.emit(json!(["visualize_special_move"]));
                }
                Value::Null
            }),
            "pulse" => {
                if w.pulses.is_empty() {
                    Err(Error::Binding("index".into()))
                } else {
                    let p = w.pulses.remove(0);
                    w.last = Some(p.clone());
                    specials::pulse(&mut w, &p).map(Value::from)
                }
            }
            "again" => match w.last.clone() {
                None => Err(Error::Null),
                Some(p) => specials::pulse(&mut w, &p).map(Value::from),
            },
            "adjust" => {
                let b = battle(&w.state);
                specials::adjust_player_battle(&mut w, class, &b).map(|()| Value::Null)
            }
            "tick" => specials::familiar_tick(&mut w, class).map(|()| Value::Null),
            "attack" => specials::on_attack(&mut w, class).map(|()| Value::Null),
            // `(Entity) target` of a plain node.
            "canswing" | "swing" if w.state["target"].as_str() == Some("other") => Err(Error::Cast),
            // The familiar's own combat handler: canSwing and swing on the target.
            "canswing" => match class {
                Class::Dreadfowl => match target.as_ref() {
                    None => Err(Error::Null),
                    Some(t) => specials::handlers::dreadfowl_can_swing(&mut w, &"f".to_owned(), t)
                        .map(|i| json!(interaction_name(i))),
                },
                // The titans' MultiSwingHandler.canSwing is world::dragonfire's.
                other => panic!("{other:?} canswing"),
            },
            "swing" => match class {
                Class::Dreadfowl => specials::handlers::dreadfowl_swing(
                    &mut w,
                    &"f".to_owned(),
                    target.as_ref(),
                    &mut (),
                )
                .map(Value::from),
                Class::IronTitan | Class::SteelTitan => match target.as_ref() {
                    None => Err(Error::Null),
                    Some(t) => {
                        specials::handlers::titan_swing(&mut w, class, &"f".to_owned(), t, &mut ())
                            .map(Value::from)
                    }
                },
                other => panic!("{other:?} swing"),
            },
            "follow" => {
                // startFollowing(): the class's override, else Familiar's.
                let multi_chop = w
                    .fields
                    .get(specials::scenery::MULTI_CHOP)
                    .copied()
                    .unwrap_or(0);
                if !specials::scenery::start_following_override(class, multi_chop) {
                    w.emit(json!(["start_following"]));
                }
                Ok(Value::Null)
            }
            "bucket" => {
                let slot = op["slot"].as_i64().unwrap() as i32;
                // (Familiar) event.getUsedWith(): the target is a plain NPC.
                if op["with"].as_str() == Some("t") {
                    Err(Error::Cast)
                } else {
                    specials::scenery::compost_bucket(&mut w, &"p".to_owned(), slot)
                        .map(Value::from)
                }
            }
            "dopen" => {
                dialogue = Some(0);
                specials::scenery::compost_dialogue_open(&mut w).map(|open| json!([open, 0]))
            }
            "dhandle" => {
                let button = op["button"].as_i64().unwrap() as i32;
                let stage = dialogue.unwrap_or(0);
                specials::scenery::compost_dialogue_handle(&mut w, stage, button).map(|next| {
                    dialogue = Some(next);
                    json!([true, next])
                })
            }
            other => panic!("{other}"),
        };
        let (value, error) = match result {
            Ok(v) => (v, Value::Null),
            Err(Error::Null) => (Value::Null, json!("Null")),
            Err(Error::Cast) => (Value::Null, json!("Cast")),
            Err(Error::Binding(_)) | Err(Error::Index) => (Value::Null, json!("Index")),
        };
        out.push(json!({"error": error, "trace": w.trace.clone(), "value": value}));
    }
    Value::Array(out)
}
