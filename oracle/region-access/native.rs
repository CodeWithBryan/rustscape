//! Native replay of the region access corpus (TaverlyDungeonPlugin,
//! ArmourSuitNPC, GnomeStrongholdPlugin, GnomeStrongholdLadderListener,
//! WildernessDitchPlugin, WildernessInterfacePlugin, KeldagrimOptionHandlers,
//! ShantayPassPlugin with its ShantayComponentPlugin, ShantayOptionPlugin).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's. The harness
//! keeps what the original's statics and core keep: the NPCs in creation
//! order (ArmourSuitNPC's registered prototype is one), the AbstractNPC
//! mapping, the submitted pulses and TaverlyDungeonPlugin's `ARMOUR_SUITS`.
use rs09_server::world::region_access::boatman::{self as boat, BoatHost, BoatTopic};
use rs09_server::world::region_access::dialogues::{self as dl, TalkHost};
use rs09_server::world::region_access::keldagrim::{self as kg, CartHost, Ride};
use rs09_server::world::region_access::rug::{self, RugHost};
use rs09_server::world::region_access::{
    self as ra, Class, DialogueArgs, DitchHost, Error, Host, LadderClimb, LadderHost, Node, Result,
    ShantayHost, Suits,
};
use serde_json::{Map, Value, json};

struct Npc {
    at: [i32; 3],
    suit: bool,
    active: bool,
}

/// A pulse submitted to the world pulser.
enum Submitted {
    Suit(usize),
    Charge(Node),
    Ladder(LadderClimb),
    Ditch(Node),
    /// ShantayDialogue's jail pulse (on the open dialogue).
    Jail,
    /// ShantayGuard's walk pulse to its destination.
    Pass([i32; 3]),
    /// A KeldagrimCartMethods ride.
    Cart(Ride<usize>),
    /// RugDestination.travel's carpet pulse.
    Carpet(rug::Carpet),
    /// A boatman's travel pulse.
    Boat(boat::Boat),
}

/// The open boatman dialogue: Back or Forth, its stage and NPC (by id).
#[derive(Clone)]
struct Boatman {
    back: bool,
    stage: i32,
    npc: Option<i32>,
    /// Still the interpreter's dialogue (end() and the close clear it).
    open: bool,
}

struct World {
    /// The open DwarvenBoatman dialogue, the interpreter's active topics and
    /// the case's username.
    boat: Option<Boatman>,
    topics: Vec<BoatTopic>,
    username: String,
    /// The open CartConductorDialogue's fields.
    conductor: Option<kg::Conductor>,
    /// The open RugMerchantDialogue's fields.
    rug: Option<rug::Rug>,
    /// Whether init() defined RugMerchantPlugin.
    rug_plugin: bool,
    /// The declared equipment (slot to id).
    equipment: std::collections::BTreeMap<i32, i32>,
    /// `GameWorld.getTicks()`.
    ticks: i32,
    /// The registered logout listeners' keys.
    logout: Vec<String>,
    /// The open GETrapdoorDialogue's stage.
    trapdoor: Option<i32>,
    /// InteractionListener.on's registrations so far.
    listeners: usize,
    /// The case's hasRequirement answer.
    requirement: bool,
    /// The open dialogue (ShantayDialogue or ShantayGuard) and its fields.
    talk: Option<(dl::Which, dl::Talk)>,
    /// `Repository.findNPC`'s ids (the case's "found").
    found: Vec<i32>,
    /// The declared inventory (id to amount), when the case declares one.
    items: std::collections::BTreeMap<i32, i32>,
    /// The scenery attributes (wildy_ditch, wildy_gate).
    scenery_attributes: std::collections::HashMap<String, Node>,
    interaction_locked: bool,
    movement_locked: bool,
    levels: Map<String, Value>,
    /// Each clicked scenery's charge (1000 until set), by id, tile and rotation.
    charges: std::collections::HashMap<(i32, [i32; 3], i32), i32>,
    objects: Map<String, Value>,
    attributes: Map<String, Value>,
    player: [i32; 3],
    attacking: Vec<bool>,
    in_combat: Vec<bool>,
    suit_registered: bool,
    npcs: Vec<Npc>,
    pulses: Vec<Submitted>,
    suits: Suits<usize>,
    trace: Vec<Value>,
}

fn key([x, y, z]: [i32; 3]) -> String {
    format!("{x},{y},{z}")
}

fn flag(list: &[bool], index: usize) -> bool {
    list.get(index).copied().unwrap_or(false)
}

impl Host for World {
    type Npc = usize;
    fn player_location(&mut self) -> Result<[i32; 3]> {
        Ok(self.player)
    }
    fn attribute_bool(&mut self, key: &str) -> Result<bool> {
        self.trace.push(json!(["getAttribute", key]));
        Ok(self
            .attributes
            .get(key.strip_prefix("/save:").unwrap_or(key))
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        self.trace.push(json!(["setAttribute", key, value]));
        self.attributes.insert(
            key.strip_prefix("/save:").unwrap_or(key).into(),
            json!(value),
        );
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["removeAttribute", key]));
        self.attributes.remove(key);
        self.scenery_attributes.remove(key);
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.trace.push(json!(["message", text]));
        Ok(())
    }
    fn autowalk(&mut self, door: &Node) -> Result<()> {
        self.trace.push(json!(["autowalk", door.id, door.location]));
        Ok(())
    }
    fn npc_active(&mut self, npc: &usize) -> Result<bool> {
        self.trace.push(json!(["isActive", npc]));
        Ok(self.npcs[*npc].active)
    }
    fn npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<usize> {
        let index = self.npcs.len();
        let suit = self.suit_registered && id == ra::SUIT;
        if suit {
            // AbstractNPC(id, location): super.setWalks(true).
            self.trace.push(json!(["setWalks", index, true]));
        }
        self.npcs.push(Npc {
            at,
            suit,
            active: true,
        });
        let class = if suit { "ArmourSuitNPC" } else { "NPC" };
        self.trace.push(json!(["create", id, at, index, class]));
        Ok(index)
    }
    fn npc_init(&mut self, npc: &usize) -> Result<()> {
        if self.npcs[*npc].suit {
            ra::suit_init(self, npc)
        } else {
            self.npc_init_base(npc)
        }
    }
    fn npc_init_base(&mut self, npc: &usize) -> Result<()> {
        self.trace.push(json!(["init", npc]));
        Ok(())
    }
    fn npc_set_respawn(&mut self, npc: &usize, value: bool) -> Result<()> {
        self.trace.push(json!(["setRespawn", npc, value]));
        Ok(())
    }
    fn submit_suit_pulse(&mut self, npc: &usize) -> Result<()> {
        self.pulses.push(Submitted::Suit(*npc));
        self.trace
            .push(json!(["submit", ra::SUIT_PULSE_DELAY, npc]));
        Ok(())
    }
    fn npc_attack_player(&mut self, npc: &usize) -> Result<()> {
        self.trace.push(json!(["attack", npc]));
        Ok(())
    }
    fn npc_attacking(&mut self, npc: &usize) -> Result<bool> {
        self.trace.push(json!(["isAttacking", npc]));
        Ok(flag(&self.attacking, *npc))
    }
    fn npc_in_combat(&mut self, npc: &usize) -> Result<bool> {
        self.trace.push(json!(["inCombat", npc]));
        Ok(flag(&self.in_combat, *npc))
    }
    fn npc_clear_base(&mut self, npc: &usize) -> Result<()> {
        self.trace.push(json!(["clear", npc]));
        self.npcs[*npc].active = false;
        Ok(())
    }
    fn npc_spawn_location(&mut self, npc: &usize) -> Result<[i32; 3]> {
        Ok(self.npcs[*npc].at)
    }
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        self.trace.push(json!(["getObject", at]));
        Ok(self
            .objects
            .get(&key(at))
            .map(|v| v.as_i64().unwrap() as i32))
    }
    fn remove_object(&mut self, at: [i32; 3]) -> Result<()> {
        let id = self.objects.remove(&key(at)).ok_or(Error::Null)?;
        self.trace.push(json!(["remove", id, at]));
        Ok(())
    }
    fn add_object(&mut self, id: i32, at: [i32; 3], rotation: i32) -> Result<()> {
        self.trace.push(json!(["add", id, at, 10, rotation]));
        self.objects.insert(key(at), json!(id));
        Ok(())
    }
    fn charge(&mut self, node: &Node) -> Result<i32> {
        self.trace.push(json!(["getCharge", node.id]));
        Ok(*self
            .charges
            .get(&(node.id, node.location, node.rotation))
            .unwrap_or(&1000))
    }
    fn set_charge(&mut self, node: &Node, charge: i32) -> Result<()> {
        self.trace.push(json!(["setCharge", node.id, charge]));
        self.charges
            .insert((node.id, node.location, node.rotation), charge);
        Ok(())
    }
    fn submit_charge_pulse(&mut self, node: &Node, _: &'static str) -> Result<()> {
        self.pulses.push(Submitted::Charge(*node));
        self.trace.push(json!(["submit", 4, -1]));
        Ok(())
    }
    fn replace_for(&mut self, node: &Node, id: i32, ticks: i32) -> Result<()> {
        self.trace
            .push(json!(["replaceFor", node.id, node.location, id, ticks]));
        Ok(())
    }
    fn add_for(&mut self, id: i32, at: [i32; 3], ticks: i32) -> Result<()> {
        self.trace.push(json!(["addFor", id, at, 10, 0, ticks]));
        Ok(())
    }
    fn find_walk(&mut self, end: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["find", end]));
        self.trace.push(json!(["walk"]));
        Ok(())
    }
    fn agility_walk(
        &mut self,
        course_index: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: Option<i32>,
        experience: f64,
    ) -> Result<()> {
        self.trace.push(json!([
            "agilityWalk",
            course_index,
            start,
            end,
            animation,
            experience,
            null
        ]));
        Ok(())
    }
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool> {
        self.trace.push(json!(["hasLevel", skill, level]));
        let have = self
            .levels
            .get(&skill.to_string())
            .map_or(1, |v| v.as_i64().unwrap() as i32);
        Ok(have >= level)
    }
    fn force_move_south(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        path_speed: i32,
    ) -> Result<()> {
        // ForceMovement.WALKING_SPEED is 10.
        self.trace.push(json!([
            "forceMove",
            start,
            end,
            animation,
            animation,
            "SOUTH",
            10,
            path_speed
        ]));
        self.trace.push(json!(["endAnimation", -1]));
        Ok(())
    }
}

fn scenery_value(node: &Node) -> Value {
    json!([node.id, node.location, node.rotation])
}

impl DitchHost for World {
    fn run_ditch_pulse(&mut self, node: &Node) -> Result<()> {
        self.trace
            .push(json!(["movementPulse", node.id, null, null]));
        self.pulses.push(Submitted::Ditch(*node));
        self.trace.push(json!(["run", "STANDARD"]));
        Ok(())
    }
    fn face(&mut self, at: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["faceLocation", at]));
        Ok(())
    }
    fn scenery_attribute(&mut self, key: &str) -> Result<Option<Node>> {
        self.trace.push(json!(["getAttribute", key]));
        Ok(self.scenery_attributes.get(key).copied())
    }
    fn set_scenery_attribute(&mut self, key: &str, node: &Node) -> Result<()> {
        self.trace
            .push(json!(["setAttribute", key, scenery_value(node)]));
        self.scenery_attributes.insert(key.into(), *node);
        Ok(())
    }
    fn jump(&mut self, start: [i32; 3], end: [i32; 3], animation: i32, speed: i32) -> Result<()> {
        self.trace.push(json!([
            "forceMove",
            start,
            end,
            null,
            animation,
            null,
            10,
            speed
        ]));
        self.trace.push(json!(["endAnimation", null]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32, delay: i32) -> Result<()> {
        self.trace.push(json!(["playAudio", id, delay, 1]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.trace.push(json!(["close"]));
        Ok(())
    }
    fn teleport(&mut self, to: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["teleport", to]));
        Ok(())
    }
    fn open_dialogue(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["openDialogue", id]));
        Ok(())
    }
}

impl World {
    fn amount(&self, id: i32) -> i32 {
        self.items.get(&id).copied().unwrap_or(0)
    }
    fn set_amount(&mut self, id: i32, amount: i32) {
        if amount == 0 {
            self.items.remove(&id);
        } else {
            self.items.insert(id, amount);
        }
    }
}

impl ShantayHost for World {
    fn open_bank(&mut self) -> Result<()> {
        self.trace.push(json!(["bankOpen"]));
        Ok(())
    }
    fn handle_door(&mut self, door: &Node) -> Result<()> {
        self.trace
            .push(json!(["handleDoor", door.id, door.location]));
        Ok(())
    }
    fn open_dialogue_with(&mut self, id: i32, args: DialogueArgs) -> Result<()> {
        let args = match args {
            DialogueArgs::NullTrue => json!([null, true]),
            DialogueArgs::Npc(npc) => json!([format!("npc:{npc}")]),
            DialogueArgs::NpcTrueTrue(npc) => json!([format!("npc:{npc}"), true, true]),
        };
        self.trace.push(json!(["openDialogue", id, args]));
        Ok(())
    }
    fn send_plain_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.trace.push(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn send_dialogues(
        &mut self,
        npc: i32,
        expression: i32,
        hide: bool,
        lines: &[&str],
    ) -> Result<()> {
        self.trace
            .push(json!(["sendDialogues", npc, expression, hide, lines]));
        Ok(())
    }
    fn send_item_message(&mut self, item: i32, lines: &[&str]) -> Result<()> {
        self.trace.push(json!(["sendItemMessage", item, lines]));
        Ok(())
    }
    fn send_npc_dialogue(
        &mut self,
        npc: i32,
        text: &str,
        expression: i32,
        hide: bool,
    ) -> Result<()> {
        self.trace
            .push(json!(["sendNPCDialogue", npc, text, expression, hide]));
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.trace.push(json!(["sendMessage", text]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["openInterface", id]));
        Ok(())
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["contains", id, amount]));
        Ok(self.amount(id) >= amount)
    }
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["containsItem", id, amount]));
        Ok(self.amount(id) >= amount)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["remove", id, amount]));
        let have = self.amount(id);
        if have < amount {
            return Ok(false);
        }
        self.set_amount(id, have - amount);
        Ok(true)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<()> {
        self.trace.push(json!(["add", id, amount]));
        let have = self.amount(id);
        self.set_amount(id, have + amount);
        Ok(())
    }
    fn force_move_api(
        &mut self,
        start: [i32; 3],
        dest: [i32; 3],
        start_arrive: i32,
        dest_arrive: i32,
        animation: i32,
    ) -> Result<()> {
        self.trace.push(json!([
            "forceMoveApi",
            start,
            dest,
            start_arrive,
            dest_arrive,
            null,
            animation,
            false
        ]));
        Ok(())
    }
}

impl TalkHost for World {
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.trace.push(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.trace.push(json!(["end"]));
        if let Some(b) = self.boat.as_mut() {
            b.open = false;
            self.topics.clear();
        }
        Ok(())
    }
    fn close(&mut self) -> Result<()> {
        self.trace.push(json!(["close"]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.trace.push(json!(["lock", ticks]));
        Ok(())
    }
    fn lock_forever(&mut self) -> Result<()> {
        self.trace.push(json!(["lock"]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.trace.push(json!(["unlock"]));
        Ok(())
    }
    fn open_shop(&mut self, npc: i32) -> Result<()> {
        self.trace.push(json!(["openShop", npc]));
        Ok(())
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<i32>> {
        self.trace.push(json!(["findNPC", id]));
        Ok(self.found.contains(&id).then_some(id))
    }
    fn submit_jail_pulse(&mut self) -> Result<()> {
        self.pulses.push(Submitted::Jail);
        self.trace.push(json!(["submit", dl::JAIL_PULSE_DELAY, -1]));
        Ok(())
    }
    fn submit_pass_pulse(&mut self, dest: [i32; 3]) -> Result<()> {
        self.pulses.push(Submitted::Pass(dest));
        self.trace.push(json!(["submit", dl::PASS_PULSE_DELAY, -1]));
        Ok(())
    }
}

impl CartHost for World {
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.trace.push(json!(["hasRequirement", quest, true]));
        Ok(self.requirement)
    }
    fn close_component(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["closeInterface", id]));
        Ok(())
    }
    fn ride_cart(&mut self, ride: bool) -> Result<()> {
        self.trace.push(json!(["rideCart", ride]));
        Ok(())
    }
    fn walk_reset(&mut self) -> Result<()> {
        self.trace.push(json!(["walkReset"]));
        Ok(())
    }
    fn walk_add_path(&mut self, x: i32, y: i32) -> Result<()> {
        self.trace.push(json!(["addPath", x, y]));
        Ok(())
    }
    fn new_npc(&mut self, id: i32) -> Result<usize> {
        let index = self.npcs.len();
        self.npcs.push(Npc {
            at: [0, 0, 0],
            suit: false,
            active: true,
        });
        self.trace.push(json!(["npc", id, index]));
        Ok(index)
    }
    fn npc_set_location(&mut self, npc: &usize, at: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["npcLocation", npc, at]));
        self.npcs[*npc].at = at;
        Ok(())
    }
    fn npc_set_direction(&mut self, npc: &usize, direction: &str) -> Result<()> {
        self.trace.push(json!(["direction", npc, direction]));
        Ok(())
    }
    fn submit_cart_pulse(&mut self, ride: Ride<usize>) -> Result<()> {
        self.pulses.push(Submitted::Cart(ride));
        self.trace.push(json!(["submit", kg::PULSE_DELAY, -1]));
        Ok(())
    }
}

impl RugHost for World {
    fn weapon_equipped(&mut self) -> Result<bool> {
        self.trace.push(json!(["equipmentGet", rug::SLOT_WEAPON]));
        Ok(self.equipment.contains_key(&rug::SLOT_WEAPON))
    }
    fn equipment_replace(&mut self, item: Option<i32>, slot: i32) -> Result<()> {
        self.trace.push(json!(["equipmentReplace", item, slot]));
        match item {
            Some(id) => self.equipment.insert(slot, id),
            None => self.equipment.remove(&slot),
        };
        Ok(())
    }
    fn equipment_remove(&mut self, id: i32) -> Result<bool> {
        self.trace.push(json!(["equipmentRemove", id, 1]));
        let slot = self
            .equipment
            .iter()
            .find(|(_, held)| **held == id)
            .map(|(slot, _)| *slot);
        Ok(slot.is_some_and(|slot| self.equipment.remove(&slot).is_some()))
    }
    fn set_varp(&mut self, index: i32, value: i32) -> Result<()> {
        self.trace.push(json!(["setVarp", index, value, false]));
        Ok(())
    }
    fn game_ticks(&mut self) -> Result<i32> {
        Ok(self.ticks)
    }
    fn set_disabled_ticks(&mut self, ticks: i32) -> Result<()> {
        self.trace.push(json!(["disabledTicks", ticks]));
        Ok(())
    }
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()> {
        self.trace.push(json!(["removeTabs", tabs]));
        Ok(())
    }
    fn restore_tabs(&mut self) -> Result<()> {
        self.trace.push(json!(["restoreTabs"]));
        Ok(())
    }
    fn send_interface_config(&mut self, interface: i32, child: i32, hide: bool) -> Result<()> {
        self.trace
            .push(json!(["interfaceConfig", interface, child, hide]));
        Ok(())
    }
    fn play_jingle(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["playJingle", id]));
        Ok(())
    }
    fn register_logout_listener(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["registerLogoutListener", key]));
        self.logout.retain(|k| k != key);
        self.logout.push(key.into());
        Ok(())
    }
    fn clear_logout_listener(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["clearLogoutListener", key]));
        self.logout.retain(|k| k != key);
        Ok(())
    }
    fn agility_walk_run(&mut self, start: [i32; 3], end: [i32; 3]) -> Result<()> {
        self.trace.push(json!([
            "agilityWalkRun",
            -1,
            start,
            end,
            null,
            0.0,
            null,
            true
        ]));
        Ok(())
    }
    fn animate_reset(&mut self) -> Result<()> {
        self.trace.push(json!(["animate", -1]));
        Ok(())
    }
    fn move_step(&mut self) -> Result<()> {
        self.trace.push(json!(["moveStep"]));
        Ok(())
    }
    fn submit_carpet_pulse(&mut self, carpet: rug::Carpet) -> Result<()> {
        self.pulses.push(Submitted::Carpet(carpet));
        self.trace
            .push(json!(["submit", rug::CARPET_PULSE_DELAY, -1]));
        Ok(())
    }
}

/// The dialogue class of a case's `class`.
fn which(class: &str) -> dl::Which {
    match class {
        dl::SHANTAY_DIALOGUE_CLASS => dl::Which::Shantay,
        dl::GUARD_DIALOGUE_CLASS => dl::Which::Guard,
        other => panic!("no dialogue {other}"),
    }
}

impl LadderHost for World {
    fn interaction_locked(&mut self) -> Result<bool> {
        self.trace.push(json!(["isInteractionLocked"]));
        Ok(self.interaction_locked)
    }
    fn movement_locked(&mut self) -> Result<bool> {
        self.trace.push(json!(["isMovementLocked"]));
        Ok(self.movement_locked)
    }
    fn run_movement_pulse(
        &mut self,
        node: &Node,
        approach: [i32; 3],
        climb: LadderClimb,
    ) -> Result<()> {
        self.trace
            .push(json!(["movementPulse", node.id, null, approach]));
        self.pulses.push(Submitted::Ladder(climb));
        self.trace.push(json!(["run"]));
        Ok(())
    }
    fn face_location(&mut self, at: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["faceLocation", at]));
        Ok(())
    }
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<()> {
        self.trace
            .push(json!(["climb", animation, destination, []]));
        Ok(())
    }
}

fn tile(v: &Value) -> [i32; 3] {
    let at = v.as_array().unwrap();
    [0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32)
}

fn bools(v: &Value) -> Vec<bool> {
    v.as_array().map_or(Vec::new(), |a| {
        a.iter().map(|b| b.as_bool().unwrap()).collect()
    })
}

impl BoatHost for World {
    fn username(&mut self) -> Result<String> {
        Ok(self.username.clone())
    }
    fn npcl(&mut self, expr: i32, message: &str) -> Result<()> {
        // npc(expr, splitLines(msg, 54)): the NPC's id, or the first id.
        let lines = split(message);
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let b = self.boat.clone().unwrap();
        let id = b.npc.unwrap_or(if b.back {
            boat::BACK_BOATMAN
        } else {
            boat::FORTH_BOATMAN
        });
        self.send_dialogues(id, expr, false, &lines)
    }
    fn playerl(&mut self, expr: i32, message: &str) -> Result<()> {
        let lines = split(message);
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        self.send_dialogues(-1, expr, false, &lines)
    }
    fn show_topics(&mut self, topics: &[BoatTopic]) -> Result<()> {
        // Two topics: added to the active list, the options sent.
        self.topics.extend_from_slice(topics);
        let texts: Vec<&str> = topics.iter().map(|t| t.text).collect();
        self.send_options(dl::OPTIONS_TITLE, &texts)
    }
    fn submit_boat_pulse(&mut self, back: bool) -> Result<()> {
        self.trace.push(json!(["submit", boat::PULSE_DELAY, -1]));
        self.pulses
            .push(Submitted::Boat(boat::Boat { back, counter: 0 }));
        Ok(())
    }
}

/// DialUtils.splitLines(message, 54).
fn split(message: &str) -> Vec<String> {
    let text: Vec<u16> = message.encode_utf16().collect();
    rs09_server::world::plain_dialogue::split_lines(&text, 54)
        .unwrap()
        .into_iter()
        .map(|l| String::from_utf16(&l).unwrap())
        .collect()
}

/// The boatman's handle with the open dialogue's stage.
fn boat_handle(w: &mut World, button: i32) -> Result<bool> {
    let mut b = w.boat.clone().ok_or(Error::Null)?;
    let handled = if b.back {
        boat::back_handle(w, &mut b.stage, button)
    } else {
        boat::forth_handle(w, &mut b.stage, button)
    };
    if let Some(open) = w.boat.as_mut() {
        open.stage = b.stage;
    }
    handled
}

/// DialogueInterpreter.handle(0, button) for the open boatman: the
/// END_DIALOGUE close, a topic, else the plugin's handle(0, button - 1).
fn boat_interpret(w: &mut World, button: i32) -> Result<()> {
    let b = w.boat.clone().filter(|b| b.open).ok_or(Error::Null)?;
    if b.stage == boat::END_DIALOGUE {
        w.boat.as_mut().unwrap().open = false;
        w.topics.clear();
        return w.close();
    }
    if !w.topics.is_empty() && button >= 2 {
        let topic = w.topics[(button - 2) as usize];
        w.send_dialogues(-1, topic.expr, false, &[topic.text])?;
        w.boat.as_mut().unwrap().stage = topic.to;
        w.topics.clear();
        return Ok(());
    }
    boat_handle(w, button - 1).map(|_| ())
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let index = || op["index"].as_u64().unwrap() as usize;
    if op["op"] == "dialogue" {
        // The driver makes an NPC for each "npc:" argument: it takes the
        // next creation index.
        for arg in op["args"].as_array().unwrap() {
            if arg.as_str().is_some_and(|t| t.starts_with("npc:")) {
                w.npcs.push(Npc {
                    at: [0, 0, 0],
                    suit: false,
                    active: true,
                });
            }
        }
    }
    let boat_class = op["class"] == boat::FORTH_CLASS || op["class"] == boat::BACK_CLASS;
    match op["op"].as_str().unwrap() {
        "ids" if boat_class => Ok(json!(if op["class"] == boat::BACK_CLASS {
            boat::back_ids()
        } else {
            boat::forth_ids()
        })),
        "init" if boat_class => {
            let ids = if op["class"] == boat::BACK_CLASS {
                boat::back_ids()
            } else {
                boat::forth_ids()
            };
            Ok(Value::Array(
                ids.iter().map(|id| json!(["dialogue", id])).collect(),
            ))
        }
        "dialogue" if boat_class => {
            // DialoguePlugin.open: the topics cleared, args[0] as the NPC
            // (none an index error, null a NullPointerException), then the
            // interpreter's handle(0, 0).
            w.player = tile(&op["player"]);
            w.boat = Some(Boatman {
                back: op["class"] == boat::BACK_CLASS,
                stage: 0,
                npc: None,
                open: true,
            });
            w.topics.clear();
            let npc = match op["args"].as_array().unwrap().first() {
                None => return Err(Error::Index),
                Some(Value::String(t)) if t.starts_with("npc:") => t[4..].parse().unwrap(),
                Some(_) => return Err(Error::Null),
            };
            w.boat.as_mut().unwrap().npc = Some(npc);
            boat_interpret(w, 0)?;
            Ok(json!([true, w.boat.as_ref().map_or(0, |b| b.stage)]))
        }
        "choose" => {
            boat_interpret(w, op["button"].as_i64().unwrap() as i32)?;
            Ok(json!([
                w.boat.as_ref().map_or(0, |b| b.stage),
                w.topics.len()
            ]))
        }
        "pulse" if matches!(w.pulses[index()], Submitted::Boat(_)) => {
            let Submitted::Boat(mut b) = w.pulses[index()] else {
                unreachable!()
            };
            let done = boat::boat_pulse(w, &mut b);
            w.pulses[index()] = Submitted::Boat(b);
            done.map(Value::from)
        }
        "ids" if op["class"] == kg::CONDUCTOR_DIALOGUE_CLASS => Ok(json!(kg::conductor_ids())),
        "dialogue" if op["class"] == kg::CONDUCTOR_DIALOGUE_CLASS => {
            w.player = tile(&op["player"]);
            let npc = op["args"].as_array().unwrap().first().map(|a| match a {
                Value::String(t) if t.starts_with("npc:") => Some(t[4..].parse().unwrap()),
                _ => None,
            });
            let mut talk = kg::Conductor::default();
            let opened = kg::conductor_open(w, &mut talk, npc);
            let stage = talk.stage;
            w.conductor = Some(talk);
            opened.map(|done| json!([done, stage]))
        }
        "talk" if w.conductor.is_some() => {
            let mut talk = w.conductor.clone().unwrap();
            let handled = kg::conductor_handle(w, &mut talk, op["button"].as_i64().unwrap() as i32);
            let stage = talk.stage;
            w.conductor = Some(talk);
            handled.map(|done| json!([done, stage]))
        }
        "init" => {
            assert_eq!(op["class"], rug::RUG_DIALOGUE_CLASS);
            let mut rows: Vec<Value> = rug::ids()
                .iter()
                .map(|id| json!(["dialogue", id]))
                .collect();
            rows.extend(
                rug::ids()
                    .iter()
                    .map(|id| json!(["npcOption", id, rug::TRAVEL_KEY])),
            );
            w.rug_plugin = true;
            Ok(Value::Array(rows))
        }
        "ids" if op["class"] == rug::RUG_DIALOGUE_CLASS => Ok(json!(rug::ids())),
        "npcHandle" if op["class"] == rug::RUG_PLUGIN_CLASS => {
            w.player = tile(&op["player"]);
            if !w.rug_plugin {
                return Err(Error::Null);
            }
            rug::travel_option(w, op["node"].as_i64().unwrap() as i32).map(Value::from)
        }
        "dialogue" if op["class"] == rug::RUG_DIALOGUE_CLASS => {
            w.player = tile(&op["player"]);
            let args: Vec<rug::Arg> = op["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| match a {
                    Value::Null => rug::Arg::Null,
                    Value::String(t) if t.starts_with("npc:") => {
                        rug::Arg::Npc(t[4..].parse().unwrap())
                    }
                    _ => rug::Arg::Other,
                })
                .collect();
            let mut talk = rug::Rug::default();
            let opened = rug::open(w, &mut talk, &args);
            let stage = talk.stage;
            w.rug = Some(talk);
            opened.map(|done| json!([done, stage]))
        }
        "talk" if w.rug.is_some() => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            let mut talk = w.rug.clone().unwrap();
            let handled = rug::handle(w, &mut talk, op["button"].as_i64().unwrap() as i32);
            let stage = talk.stage;
            w.rug = Some(talk);
            handled.map(|done| json!([done, stage]))
        }
        "pulse" if matches!(w.pulses[index()], Submitted::Carpet(_)) => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            let Submitted::Carpet(carpet) = &w.pulses[index()] else {
                unreachable!()
            };
            let mut carpet = carpet.clone();
            let done = rug::carpet_pulse(w, &mut carpet);
            w.pulses[index()] = Submitted::Carpet(carpet);
            done.map(Value::from)
        }
        "stop" => {
            if matches!(w.pulses[index()], Submitted::Carpet(_)) {
                rug::carpet_stop(w)?;
            }
            Ok(Value::Null)
        }
        "logout" => {
            let key = op["key"].as_str().unwrap();
            if !w.logout.iter().any(|k| k == key) {
                return Ok(Value::from(false));
            }
            rug::logout(w)?;
            Ok(Value::from(true))
        }
        "register" => {
            let name = op["class"].as_str().unwrap();
            if name == ra::SUIT_CLASS {
                // ClassScanner's prototype (AbstractNPC(453, null)), then
                // newInstance: the mapping of getIds().
                w.trace.push(json!(["setWalks", w.npcs.len(), true]));
                w.npcs.push(Npc {
                    at: [0, 0, 0],
                    suit: true,
                    active: true,
                });
                w.suit_registered = true;
                return Ok(json!([["npc", ra::SUIT]]));
            }
            if name == ra::LADDER_CLASS {
                // PluginInteractionManager.register(this, OBJECT).
                w.trace
                    .push(json!(["registerInteraction", "OBJECT", ra::LADDERS]));
                return Ok(json!([]));
            }
            let class = Class::of_class(name).unwrap();
            let mut rows: Vec<Value> = class
                .keys()
                .iter()
                .map(|(id, key)| json!([id, key]))
                .collect();
            rows.extend(
                class
                    .npc_keys()
                    .iter()
                    .map(|(id, key)| json!(["npcOption", id, key])),
            );
            rows.extend(class.component().map(|id| json!(["component", id])));
            Ok(Value::Array(rows))
        }
        "handle" => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            let class = Class::of_class(op["class"].as_str().unwrap()).unwrap();
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
            };
            let mut suits = std::mem::take(&mut w.suits);
            let handled = ra::handle(w, class, &mut suits, &node, op["option"].as_str().unwrap());
            w.suits = suits;
            handled.map(Value::from)
        }
        "ids" if op["class"] == kg::TRAPDOOR_DIALOGUE_CLASS => Ok(json!(kg::trapdoor_ids())),
        "ids" => Ok(json!(which(op["class"].as_str().unwrap()).ids())),
        "dialogue" if op["class"] == kg::TRAPDOOR_DIALOGUE_CLASS => {
            w.player = tile(&op["player"]);
            let stage = kg::trapdoor_open(w)?;
            w.trapdoor = Some(stage);
            Ok(json!([true, stage]))
        }
        "talk" if w.trapdoor.is_some() => {
            let stage = w.trapdoor.unwrap();
            kg::trapdoor_handle(w, stage, op["button"].as_i64().unwrap() as i32)?;
            Ok(json!([true, stage]))
        }
        "listen" => {
            assert_eq!(op["class"], kg::LISTENERS_CLASS);
            let rows: Vec<Value> = kg::DOORWAYS
                .iter()
                .map(|(id, _)| {
                    w.listeners += 1;
                    json!(["on", id, "SCENERY", [kg::ENTER], w.listeners - 1])
                })
                .collect();
            Ok(Value::Array(rows))
        }
        "listener" => {
            w.player = tile(&op["player"]);
            kg::enter(w, index() % kg::DOORWAYS.len()).map(Value::from)
        }
        "cart" => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            match op.get("dest") {
                Some(dest) => kg::leave_keldagrim_to(w, tile(dest))?,
                None => kg::go_to_keldagrim(w)?,
            }
            Ok(Value::Null)
        }
        "pulse" if matches!(w.pulses[index()], Submitted::Cart(_)) => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            let Submitted::Cart(ride) = &w.pulses[index()] else {
                unreachable!()
            };
            let mut ride = ride.clone();
            let done = kg::ride_pulse(w, &mut ride);
            w.pulses[index()] = Submitted::Cart(ride);
            done.map(Value::from)
        }
        "dialogue" => {
            w.player = tile(&op["player"]);
            let kind = which(op["class"].as_str().unwrap());
            let args: Vec<dl::Arg> = op["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| match a {
                    Value::Null => dl::Arg::Null,
                    Value::String(t) if t.starts_with("npc:") => {
                        dl::Arg::Npc(t[4..].parse().unwrap())
                    }
                    _ => dl::Arg::Other,
                })
                .collect();
            let mut talk = dl::Talk::default();
            let opened = dl::open(w, kind, &mut talk, &args);
            w.talk = Some((kind, talk.clone()));
            opened.map(|done| json!([done, talk.stage]))
        }
        "talk" => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            let (kind, mut talk) = w.talk.clone().expect("an open dialogue");
            let handled = dl::handle(w, kind, &mut talk, op["button"].as_i64().unwrap() as i32);
            w.talk = Some((kind, talk.clone()));
            handled.map(|done| json!([done, talk.stage]))
        }
        "pulse" if matches!(w.pulses[index()], Submitted::Jail | Submitted::Pass(_)) => {
            if !op["player"].is_null() {
                w.player = tile(&op["player"]);
            }
            match w.pulses[index()] {
                Submitted::Pass(dest) => dl::pass_pulse(w, dest).map(Value::from),
                _ => {
                    let (kind, mut talk) = w.talk.clone().expect("the jail pulse's dialogue");
                    let done = dl::jail_pulse(w, &mut talk);
                    w.talk = Some((kind, talk));
                    done.map(Value::from)
                }
            }
        }
        "pulse" => match w.pulses[index()] {
            Submitted::Suit(npc) => ra::suit_pulse(w, &npc).map(Value::from),
            Submitted::Charge(node) => ra::charge_pulse(w, &node).map(Value::from),
            Submitted::Ladder(climb) => ra::ladder_pulse(w, &climb).map(Value::from),
            // The MovementPulse's pulse(): handleDitch, then true.
            Submitted::Ditch(node) => ra::ditch_jump(w, &node).map(|()| Value::from(true)),
            Submitted::Jail
            | Submitted::Pass(_)
            | Submitted::Cart(_)
            | Submitted::Carpet(_)
            | Submitted::Boat(_) => {
                unreachable!()
            }
        },
        "button" => {
            w.player = tile(&op["player"]);
            let button = op["button"].as_i64().unwrap() as i32;
            match op["component"].as_i64().unwrap() as i32 {
                ra::WARNING_COMPONENT => ra::warning_button(w, button).map(Value::from),
                ra::SHANTAY_COMPONENT => ra::shantay_button(w, button).map(Value::from),
                other => panic!("no component plugin {other}"),
            }
        }
        "npcHandle" => {
            w.player = tile(&op["player"]);
            let class = Class::of_class(op["class"].as_str().unwrap()).unwrap();
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: 0,
            };
            let mut suits = std::mem::take(&mut w.suits);
            let handled = ra::handle(w, class, &mut suits, &node, op["option"].as_str().unwrap());
            w.suits = suits;
            handled.map(Value::from)
        }
        "attribute" => {
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
            };
            w.scenery_attributes
                .insert(op["key"].as_str().unwrap().into(), node);
            Ok(Value::Null)
        }
        "interact" => {
            w.player = tile(&op["player"]);
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: 0,
            };
            ra::ladder_handle(w, &node).map(Value::from)
        }
        "destination" => {
            let class = Class::of_class(op["class"].as_str().unwrap()).unwrap();
            let node = Node {
                id: op["node"].as_i64().unwrap() as i32,
                location: tile(&op["at"]),
                rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
            };
            Ok(ra::destination(class, &node, Some(tile(&op["player"])))
                .map_or(Value::Null, |at| json!(at)))
        }
        "clear" => {
            // npc.clear(): ArmourSuitNPC's override, else NPC.clear.
            let npc = index();
            if w.npcs[npc].suit {
                ra::suit_clear(w, &npc)?;
            } else {
                w.npc_clear_base(&npc)?;
            }
            Ok(Value::Null)
        }
        "deactivate" => {
            let npc = index();
            w.npcs[npc].active = false;
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let mut w = World {
        boat: None,
        topics: Vec::new(),
        username: state["username"].as_str().unwrap_or("Player").to_owned(),
        conductor: None,
        rug: None,
        rug_plugin: false,
        equipment: state["equipment"]
            .as_object()
            .map_or_else(Default::default, |m| {
                m.iter()
                    .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                    .collect()
            }),
        ticks: state["ticks"].as_i64().unwrap_or(0) as i32,
        logout: Vec::new(),
        talk: None,
        trapdoor: None,
        listeners: 0,
        requirement: state["requirement"].as_bool().unwrap_or(false),
        found: state["found"].as_array().map_or_else(Vec::new, |ids| {
            ids.iter().map(|v| v.as_i64().unwrap() as i32).collect()
        }),
        items: state["items"]
            .as_object()
            .map_or_else(Default::default, |m| {
                m.iter()
                    .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                    .collect()
            }),
        scenery_attributes: Default::default(),
        interaction_locked: state["interactionLocked"].as_bool().unwrap_or(false),
        movement_locked: state["movementLocked"].as_bool().unwrap_or(false),
        levels: state["levels"].as_object().unwrap().clone(),
        charges: Default::default(),
        objects: state["objects"].as_object().unwrap().clone(),
        attributes: state["attributes"].as_object().unwrap().clone(),
        player: tile(&state["player"]),
        attacking: bools(&state["attacking"]),
        in_combat: bools(&state["inCombat"]),
        suit_registered: false,
        npcs: Vec::new(),
        pulses: Vec::new(),
        suits: Suits::default(),
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(value) => {
                result.insert("result".into(), value);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(Error::Index) => {
                result.insert(
                    "throws".into(),
                    json!("java.lang.ArrayIndexOutOfBoundsException"),
                );
            }
            Err(e) => panic!("{e:?}"),
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
