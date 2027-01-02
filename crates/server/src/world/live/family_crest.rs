//! Family Crest in the live world (docs/family-crest.md, "The live binding"):
//! `CrestCombiningInteraction` (the three pieces joined), `JohnathonAntiPosionInteraction`
//! (an antipoison on Johnathon), `PerfectGoldSmeltingHandler` (perfect gold ore on a
//! furnace, its two-tick pulse), `PerfectJewelryOnUseHandler` (a perfect gold bar on a
//! furnace opens the "perfect-jewelry" dialogue), `WitchavenLeverInteraction` (the
//! dungeon's levers and the doors they open), `ChronozonCaveZone` (Chronozon spawned for
//! a player who enters at stages 19 to 99 without Johnathon's piece, cleared when no
//! player is near) and `ChronozonNPC` (hurt only once hit by each of the four elemental
//! blasts; its death moves the quest to 20), written over the live world's services with
//! the original's messages, ids, checks and their order. No corpus checks them: the
//! scenario `tests/live_quests/family_crest.toml` walks them.
//!
//! The smelting pulse is kept as a task run at the start of each tick
//! ([`Live::family_crest_tick`]), which also sees players enter and leave the cave's
//! borders (the zone's `enter` and `leave`); a player's pulse is dropped at logout.
use super::{P, host::Live};
use crate::world::{
    combat_swing::{BattleState, CombatStyle},
    content::{
        Actor, Anim, ApiContainer, Attr, Container, ItemArg, Services,
        everyday::get_attribute_bool,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::{family_crest::FAMILY_CREST, fc, perfect_jewelry_handler as pj},
    },
    dialogue::{self as d, Error, Registry, Result},
    dialogue_dsl::{Dialogue, api},
    doors::{self, Location},
    force_movement as fm,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    npc_behaviour as nb,
    packet_handlers::use_with::{Event, HandlerData, ITEM_TYPE, OBJECT_TYPE},
};
use std::collections::BTreeSet;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn nberr(e: Error) -> nb::Error {
    nb::Error::Binding(format!("{e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const ANTIPOISON_CLASS: &str =
    "content.region.misthalin.varrock.quest.familycrest.JohnathonAntiPosionInteraction";
pub const LEVER_CLASS: &str =
    "content.region.misthalin.varrock.quest.familycrest.WitchavenLeverInteraction";
pub const COMBINING_CLASS: &str =
    "content.region.misthalin.varrock.quest.familycrest.CrestCombiningInteraction";
pub const SMELTING_CLASS: &str =
    "content.region.misthalin.varrock.quest.familycrest.PerfectGoldSmeltingHandler";
pub const JEWELRY_CLASS: &str =
    "content.region.misthalin.varrock.quest.familycrest.PerfectJewelryOnUseHandler";
pub const ZONE_CLASS: &str = "content.region.misthalin.varrock.quest.familycrest.ChronozonCaveZone";

/// This world's use-with handler ids of the three UseWithHandlers.
pub const COMBINING_HANDLER: usize = 100;
pub const SMELTING_HANDLER: usize = 101;
pub const JEWELRY_HANDLER: usize = 102;

/// `NPCs.JOHNATHON_668`, `NPCs.CHRONOZON_667`.
pub const JOHNATHON: i32 = 668;
pub const CHRONOZON: i32 = 667;
/// The antipoisons from four doses down, and the vial the last dose leaves.
const POISONS: [i32; 4] = [2446, 175, 177, 179];
const VIAL: i32 = 229;
/// `Items.PERFECT_GOLD_ORE_446`, `PERFECT_GOLD_BAR_2365`.
const PERFECT_ORE: i32 = 446;
const PERFECT_BAR: i32 = 2365;
/// `Skills.SMITHING`.
const SMITHING: i32 = 13;
/// `FurnaceOptionPlugin.SmeltUseWithHandler.furnaceIDS`.
const SMELT_FURNACES: [i32; 13] = [
    4304, 6189, 11010, 11666, 12100, 12809, 14921, 18497, 26814, 30021, 30510, 36956, 37651,
];
/// PerfectJewelryOnUseHandler's `furnaceIDs`.
const JEWELRY_FURNACES: [i32; 18] = [
    2349, 2351, 2353, 2359, 2361, 2363, 2366, 2368, 9467, 11286, 1540, 11710, 11712, 11714, 11666,
    11686, 11688, 11692,
];
/// The Witchaven levers (`NORTH_LEVER_A`, `NORTH_LEVER_B`, `SOUTH_LEVER` and each one's "up" id).
const NORTH_LEVER_A: i32 = 2421;
const NORTH_LEVER_B: i32 = 2425;
const SOUTH_LEVER: i32 = 2423;
const LEVERS: [i32; 6] = [
    NORTH_LEVER_A,
    NORTH_LEVER_A + 1,
    NORTH_LEVER_B,
    NORTH_LEVER_B + 1,
    SOUTH_LEVER,
    SOUTH_LEVER + 1,
];
/// The doors: `NORTH_DOOR`, `HELLHOUND_DOOR`, `SOUTHWEST_DOOR`, `SOUTHEAST_DOOR`.
const NORTH_DOOR: i32 = 2431;
const HELLHOUND_DOOR: i32 = 2430;
const SOUTHWEST_DOOR: i32 = 2427;
const SOUTHEAST_DOOR: i32 = 2429;
const DOORS: [i32; 4] = [NORTH_DOOR, HELLHOUND_DOOR, SOUTHWEST_DOOR, SOUTHEAST_DOOR];
/// `DOWN_ANIMATION`, `UP_ANIMATION`.
const DOWN_ANIMATION: i32 = 2140;
const UP_ANIMATION: i32 = 2139;
/// The cave's `ZoneBorders(3079, 9927, 3095, 9944)` and Chronozon's `spawnLoc`.
const CAVE: [i32; 4] = [3079, 9927, 3095, 9944];
const SPAWN: [i32; 3] = [3086, 9936, 0];
/// The blasts' spell ids: wind, water, earth, fire.
const BLASTS: [i32; 4] = [24, 27, 33, 38];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FcLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for FcLambda {}

/// The listeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Antipoison,
    Lever,
    Door,
}

/// `Pulser.submit(object : Pulse(2, player))` of PerfectGoldSmeltingHandler.
struct Smelt {
    player: P,
    due: i32,
}

/// ChronozonNPC's fields: `targetplayer` and the four damage totals (air, water, earth, fire).
struct Chronozon {
    npc: P,
    target: P,
    taken: [i32; 4],
}

/// The module's state in the world.
#[derive(Default)]
pub struct FamilyCrestWorld {
    zone: bool,
    classes: bool,
    smelts: Vec<Smelt>,
    /// The players inside the cave's borders at the last tick.
    inside: BTreeSet<usize>,
    chronozon: Option<Chronozon>,
}

fn stage_of(live: &mut Live, p: &P) -> Result<i32> {
    quest_value(live, &p.0, FAMILY_CREST, QuestCall::ApiStage)
}
fn in_cave([x, y, z]: [i32; 3]) -> bool {
    z == 0 && (CAVE[0]..=CAVE[2]).contains(&x) && (CAVE[1]..=CAVE[3]).contains(&y)
}

impl Live {
    /// The listeners, use-with handlers, the zone and the NPC class of the scanned classes.
    pub fn install_family_crest(&mut self) -> R<()> {
        let initializable = crate::startup::scan::section("scan.initializable");
        self.content.family_crest.zone = initializable.contains(&ZONE_CLASS);
        self.content.family_crest.classes = initializable.contains(&ZONE_CLASS);
        let handler = |name: &str, allowed: Vec<i32>, id: usize| {
            crate::definitions::item::Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(allowed),
                dynamic: false,
                handler: id,
            })
        };
        if initializable.contains(&COMBINING_CLASS) {
            // UseWithHandler(779, 780, 781), addHandler of each as ITEM_TYPE.
            let h = handler(
                "CrestCombiningInteraction",
                vec![779, 780, 781],
                COMBINING_HANDLER,
            );
            for id in [779, 780, 781] {
                self.item_actions
                    .use_handlers
                    .add_handler(id, ITEM_TYPE, &h);
            }
        }
        if initializable.contains(&SMELTING_CLASS) {
            let h = handler(
                "PerfectGoldSmeltingHandler",
                vec![PERFECT_ORE],
                SMELTING_HANDLER,
            );
            for furnace in SMELT_FURNACES {
                self.item_actions
                    .use_handlers
                    .add_handler(furnace, OBJECT_TYPE, &h);
            }
        }
        if initializable.contains(&JEWELRY_CLASS) {
            let h = handler(
                "PerfectJewelryOnUseHandler",
                vec![PERFECT_BAR],
                JEWELRY_HANDLER,
            );
            for furnace in JEWELRY_FURNACES {
                self.item_actions
                    .use_handlers
                    .add_handler(furnace, OBJECT_TYPE, &h);
            }
        }
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let s = |e: listeners::Error| format!("{e:?}");
        if scanned.contains(&ANTIPOISON_CLASS) {
            let f = Function::new(
                FunctionKind::UseWith,
                ANTIPOISON_CLASS,
                FcLambda(Lambda::Antipoison),
            );
            let npc = listeners::Kind::Npc.ordinal();
            for used in POISONS {
                registry
                    .add_use_ids(npc, used, &[JOHNATHON], f.clone())
                    .map_err(s)?;
            }
        }
        if scanned.contains(&LEVER_CLASS) {
            let scenery = listeners::Kind::Scenery.ordinal();
            let on = |ids: &[i32], o: &[&str], l: Lambda| {
                let f = Function::new(FunctionKind::On, LEVER_CLASS, FcLambda(l));
                registry
                    .add_ids(&casing, ids, scenery, &opts(o), f)
                    .map_err(s)
            };
            on(&LEVERS, &["pull"], Lambda::Lever)?;
            on(&DOORS, &["open"], Lambda::Door)?;
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn family_crest_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Family Crest: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = match (lambda, node) {
            (Lambda::Lever, super::items::Node::Scenery(o)) => self.fc_lever(&p, o),
            (Lambda::Door, super::items::Node::Scenery(o)) => self.fc_door(&p, o),
            _ => Err(Error::Cast),
        };
        self.inner.drain(&p);
        result
            .map(|_| true)
            .map_err(|e| format!("Family Crest {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`: an antipoison on Johnathon.
    pub fn family_crest_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Family Crest: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = match (used, with) {
            (super::items::Node::Item(item), super::items::Node::Npc(npc)) => {
                self.fc_antipoison(&p, item, &P(npc.clone()))
            }
            _ => Err(Error::Cast),
        };
        self.inner.drain(&p);
        result
            .map(|_| true)
            .map_err(|e| format!("Family Crest {lambda:?}: {e:?}"))
    }

    fn fc_message(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }

    /// JohnathonAntiPosionInteraction: at stage 17 the dose taken (the next dose, or the vial, given back),
    /// stage 18 and Johnathon's dialogue; otherwise "Nothing interesting happens."
    fn fc_antipoison(
        &mut self,
        p: &P,
        item: &crate::inventory::item::Handle,
        npc: &P,
    ) -> Result<()> {
        let id = item.read().id();
        let index = POISONS.iter().position(|&x| x == id).ok_or(Error::Null)?;
        let back = if index + 1 == POISONS.len() {
            VIAL
        } else {
            POISONS[index + 1]
        };
        let stage = stage_of(self, p)?;
        // `removeItem(player, antip)`: the used Item itself.
        if stage == 17
            && self.api_remove_item(&p.0, ItemArg::Item(item), ApiContainer::Inventory)?
        {
            self.api_add_item(&p.0, back, 1, ApiContainer::Inventory)?;
            quest_value(self, &p.0, FAMILY_CREST, QuestCall::ApiSetStage(18))?;
            api::open_dialogue(
                self,
                &p.0,
                &Dialogue::Key(JOHNATHON),
                &[d::Arg::Npc(npc.clone())],
            )?;
        } else {
            self.fc_message(p, "Nothing interesting happens.")?;
        }
        Ok(())
    }

    /// WitchavenLeverInteraction's "pull": the lever's attribute flipped, the messages and the animation. The
    /// per-player ConstructScenery/ClearScenery of the lever's other position is not sent (docs/family-crest.md).
    fn fc_lever(&mut self, p: &P, lever: &doors::Handle) -> Result<()> {
        let id = lever.read().id;
        let base = if id % 2 == 0 { id - 1 } else { id };
        if stage_of(self, p)? == 0 {
            self.fc_message(p, "Nothing interesting happens.")?;
        }
        let key = format!("family-crest:witchaven-lever:{base}");
        let old = get_attribute_bool(self, &p.0, &key, false)?;
        self.api_set_attribute(&p.0, &key, Attr::Bool(!old))?;
        let direction = if old { "down" } else { "up" };
        self.fc_message(p, &format!("You pull the lever {direction}."))?;
        self.fc_message(p, "You hear a clunk.")?;
        let anim = if old { DOWN_ANIMATION } else { UP_ANIMATION };
        self.animate(Actor::Player(&p.0), Anim::new(anim))?;
        Ok(())
    }

    /// WitchavenLeverInteraction's "open": the RSC door formulae over the three levers; `doDoor`'s one step.
    fn fc_door(&mut self, p: &P, door: &doors::Handle) -> Result<()> {
        let lever = |live: &mut Live, id: i32| {
            get_attribute_bool(
                live,
                &p.0,
                &format!("family-crest:witchaven-lever:{id}"),
                false,
            )
        };
        let north_a = lever(self, NORTH_LEVER_A)?;
        let north_b = lever(self, NORTH_LEVER_B)?;
        let south = lever(self, SOUTH_LEVER)?;
        let complete = quest_value(self, &p.0, FAMILY_CREST, QuestCall::Stage)? >= 100;
        let (id, rotation, at) = {
            let d = door.read();
            (d.id, d.rotation, d.location.coordinates())
        };
        let pass = match id {
            NORTH_DOOR => !north_a && (south || north_b),
            HELLHOUND_DOOR => complete || (north_a && north_b && !south),
            SOUTHWEST_DOOR => (north_a && !south) || (north_a && north_b && !south),
            SOUTHEAST_DOOR => (north_a && south) || (north_a && north_b && south),
            _ => false,
        };
        if !pass {
            return self.fc_message(p, "The door is locked.");
        }
        self.fc_message(p, "The door swings open. You go through the door.")?;
        // doDoor(player, scenery).
        let here = self
            .inner
            .state
            .node_location(p.node())
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates();
        let d = if rotation == 0 || rotation == 3 {
            -1
        } else {
            0
        };
        let direction = if rotation % 2 == 0 {
            if here[0] <= at[0] + d {
                fm::Direction::East
            } else {
                fm::Direction::West
            }
        } else if here[1] <= at[1] + d {
            fm::Direction::North
        } else {
            fm::Direction::South
        };
        let [dx, dy] = match direction {
            fm::Direction::East => [1, 0],
            fm::Direction::West => [-1, 0],
            fm::Direction::North => [0, 1],
            _ => [0, -1],
        };
        let to = [here[0] + dx, here[1] + dy, here[2]];
        self.force_movement_run(p, here, to, fm::WALK_ANIMATION_ID, direction, 8)
            .map_err(bind)
    }

    /// `UseWithHandler.handle(event)` of the three handlers: `None` for another handler.
    pub fn family_crest_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<super::items::Node>,
    ) -> Option<Result<bool>> {
        let result = match handler {
            COMBINING_HANDLER => self.fc_combine(player, event),
            SMELTING_HANDLER => {
                // Pulser.submit(Pulse(2, player)); handle answers true.
                let due = self.inner.ticks.wrapping_add(2);
                self.content.family_crest.smelts.push(Smelt {
                    player: player.clone(),
                    due,
                });
                Ok(true)
            }
            JEWELRY_HANDLER => {
                // dialogueInterpreter.open("perfect-jewelry").
                let key: Vec<u16> = pj::DIALOGUE_KEY.encode_utf16().collect();
                let key = Registry::<Live>::dialogue_key(&key);
                api::open_dialogue(self, &player.0, &Dialogue::Key(key), &[]).map(|_| true)
            }
            _ => return None,
        };
        self.inner.drain(player);
        Some(result)
    }

    /// CrestCombiningInteraction: a piece used on a piece, all three held: the three removed, the crest added.
    /// The handler answers false either way (the original's `true` is discarded).
    fn fc_combine(&mut self, p: &P, event: &Event<super::items::Node>) -> Result<bool> {
        let used = match &event.used {
            super::items::Node::Item(i) => i.read().id(),
            _ => return Err(Error::Cast),
        };
        let with = match &event.with {
            super::items::Node::Item(i) => i.read().id(),
            _ => return Err(Error::Cast),
        };
        if ![fc::CREST_AVAN, fc::CREST_CALEB, fc::CREST_JOHNATHON].contains(&used)
            || ![fc::CREST_AVAN, fc::CREST_CALEB, fc::CREST_JOHNATHON].contains(&with)
        {
            return Ok(false);
        }
        let pieces = [fc::CREST_AVAN, fc::CREST_CALEB, fc::CREST_JOHNATHON];
        if fc::contain_items(self, &p.0, Container::Inventory, &pieces)? {
            for id in pieces {
                let item = d::Host::new_item(self, id)?;
                fc::remove(self, &p.0, &item)?;
            }
            let crest = d::Host::new_item(self, fc::CREST)?;
            fc::add(self, &p.0, &crest)?;
        }
        Ok(false)
    }

    /// The smelting pulses due, and the cave's entries and exits.
    pub fn family_crest_tick(&mut self) {
        let now = self.inner.ticks;
        let smelts = std::mem::take(&mut self.content.family_crest.smelts);
        for smelt in smelts {
            if smelt.due > now {
                self.content.family_crest.smelts.push(smelt);
                continue;
            }
            if !self.inner.players.contains_key(&smelt.player.node()) {
                continue;
            }
            if let Err(e) = self.fc_smelt(&smelt.player) {
                eprintln!("PerfectGoldSmeltingHandler pulse: {e:?}");
            }
            self.inner.drain(&smelt.player);
        }
        if self.content.family_crest.zone {
            self.fc_zone();
        }
    }

    /// The pulse: the ore removed, the animation, the bar and 22.5 Smithing experience.
    fn fc_smelt(&mut self, p: &P) -> Result<()> {
        if self.api_remove_item(&p.0, ItemArg::Id(PERFECT_ORE), ApiContainer::Inventory)? {
            self.api_animate(Actor::Player(&p.0), Anim::new(3243), false)?;
            self.api_add_item(&p.0, PERFECT_BAR, 1, ApiContainer::Inventory)?;
            self.add_experience(&p.0, SMITHING, 22.5)?;
        }
        Ok(())
    }

    fn fc_location(&self, node: usize) -> Option<[i32; 3]> {
        self.inner
            .state
            .node_location(node)
            .ok()
            .flatten()
            .map(|l| l.coordinates())
    }

    /// The zone's `enter` for each player now inside the borders who was not, `leave` for each who left.
    fn fc_zone(&mut self) {
        let nodes: Vec<usize> = self.inner.players.keys().copied().collect();
        let mut now = BTreeSet::new();
        for node in nodes {
            if self.fc_location(node).is_some_and(in_cave) {
                now.insert(node);
            }
        }
        let before = std::mem::take(&mut self.content.family_crest.inside);
        for &node in now.difference(&before) {
            if let Err(e) = self.fc_enter(node) {
                eprintln!("ChronozonCaveZone.enter: {e:?}");
            }
        }
        let left = before.difference(&now).count();
        self.content.family_crest.inside = now;
        if left > 0 {
            self.fc_leave();
        }
    }

    /// `enter(e)`: at stages 19 to 99 without Johnathon's piece, Chronozon spawned for the player unless he is
    /// already near his spawn.
    fn fc_enter(&mut self, node: usize) -> Result<()> {
        let p = P(self.inner.state.retain_node(node).map_err(bind)?);
        let stage = stage_of(self, &p)?;
        if !(19..=99).contains(&stage)
            || self
                .api_has_an_item(&p.0, &[fc::CREST_JOHNATHON], false, false)?
                .is_some()
        {
            return Ok(());
        }
        let near = self
            .content
            .family_crest
            .chronozon
            .as_ref()
            .is_some_and(|c| {
                self.inner
                    .npcs
                    .rows
                    .get(&c.npc.node())
                    .is_some_and(|r| r.active)
                    && self
                        .fc_location(c.npc.node())
                        .is_some_and(|l| within(l, SPAWN, 5))
            });
        if near {
            return Ok(());
        }
        // The zone holds ONE ChronozonNPC: a live one away from the spawn is re-initialised at spawnLoc for this
        // player (setPlayer(e), location = spawnLoc, init()), so the previous target's kill no longer counts, as in
        // the original. Here the old NPC is cleared and a fresh one spawned, so only one Chronozon ever exists.
        if let Some(old) = self.content.family_crest.chronozon.take()
            && self
                .inner
                .npcs
                .rows
                .get(&old.npc.node())
                .is_some_and(|r| r.active)
        {
            self.npc_clear(&old.npc.0).map_err(bind)?;
        }
        // setPlayer(e), isRespawn = false, location = spawnLoc, init() (the four totals reset).
        let [x, y, z] = SPAWN;
        let npc = P(self
            .npc_new_transient(CHRONOZON, Some(Location::new(x, y, z)), None)
            .map_err(bind)?);
        self.inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::combat::Attr::Bool(true),
        );
        self.content.family_crest.chronozon = Some(Chronozon {
            npc: npc.clone(),
            target: p,
            taken: [0; 4],
        });
        self.npc_init(npc.node()).map_err(bind)?;
        Ok(())
    }

    /// `leave(e, logout)`: Chronozon cleared when no player is within 5 of his spawn.
    fn fc_leave(&mut self) {
        let nodes: Vec<usize> = self.inner.players.keys().copied().collect();
        let near = nodes
            .into_iter()
            .any(|n| self.fc_location(n).is_some_and(|l| within(l, SPAWN, 5)));
        if near {
            return;
        }
        if let Some(c) = self.content.family_crest.chronozon.take()
            && self
                .inner
                .npcs
                .rows
                .get(&c.npc.node())
                .is_some_and(|r| r.active)
        {
            let _ = self.npc_clear(&c.npc.0);
        }
    }

    /// A player's pulses dropped at logout, and the zone's leave.
    pub fn family_crest_logout(&mut self, node: usize) {
        self.content
            .family_crest
            .smelts
            .retain(|s| s.player.node() != node);
        if self.content.family_crest.inside.remove(&node) {
            self.fc_leave();
        }
    }

    fn fc_is_chronozon(&self, npc: &P) -> bool {
        self.content.family_crest.classes
            && self
                .content
                .family_crest
                .chronozon
                .as_ref()
                .is_some_and(|c| c.npc.node() == npc.node())
    }

    /// Whether the NPC is this module's Chronozon (its runtime class).
    pub fn is_family_crest_npc(&self, npc: &P) -> bool {
        self.fc_is_chronozon(npc)
    }

    /// ChronozonNPC.checkImpact (no super call): every hit neutralized until each blast has hurt him once (and a
    /// killing hit or one not magic neutralized too); each blast's first hurt says "Chronozon weakens...".
    fn fc_impact(&mut self, npc: &P, state: &mut BattleState<Live>) -> Result<()> {
        let Some(c) = self.content.family_crest.chronozon.as_ref() else {
            return Ok(());
        };
        let (target, taken) = (c.target.clone(), c.taken);
        let lifepoints = crate::world::combat_swing::Host::lifepoints(self, npc).map_err(bind)?;
        if taken.contains(&0)
            && (state.style != Some(CombatStyle::Magic) || state.total_damage() >= lifepoints)
        {
            state.neutralize_hits();
        }
        let Some(spell) = state.spell else {
            return Ok(());
        };
        let id = crate::world::combat_pulse::Host::spell_id(self, &spell).map_err(bind)?;
        let Some(i) = BLASTS.iter().position(|&b| b == id) else {
            return Ok(());
        };
        let damage = state.total_damage();
        if damage > 0 && taken[i] == 0 {
            self.fc_message(&target, "Chronozon weakens...")?;
            self.inner.drain(&target);
        }
        if let Some(c) = self.content.family_crest.chronozon.as_mut() {
            c.taken[i] = c.taken[i].wrapping_add(damage);
        }
        Ok(())
    }

    /// ChronozonNPC.finalizeDeath(killer): `None` when the NPC is not Chronozon. The target player's kill moves
    /// the quest to 20; then the base death (the drop), then clear() (the original clears before its super call).
    pub fn fc_finalize_death(&mut self, npc: &P, killer: &P) -> Option<R<()>> {
        if !self.fc_is_chronozon(npc) {
            return None;
        }
        let result = (|| -> Result<()> {
            let target = self
                .content
                .family_crest
                .chronozon
                .as_ref()
                .map(|c| c.target.clone())
                .ok_or(Error::Null)?;
            if killer.node() == target.node() && stage_of(self, &target)? != 20 {
                quest_value(self, &target.0, FAMILY_CREST, QuestCall::SetStage(20))?;
                self.inner.drain(&target);
            }
            crate::world::npc_death::npc_finalize_death(self, &npc.0, &killer.0).map_err(bind)?;
            if self
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .is_some_and(|r| r.active)
            {
                self.npc_clear(&npc.0).map_err(bind)?;
            }
            Ok(())
        })();
        Some(result.map_err(|e| format!("ChronozonNPC.finalizeDeath: {e:?}")))
    }
}

fn within(a: [i32; 3], b: [i32; 3], distance: i32) -> bool {
    a[2] == b[2] && (a[0] - b[0]).abs() <= distance && (a[1] - b[1]).abs() <= distance
}

/// ChronozonNPC as the NPC's runtime class in the combat kernel.
pub struct ChronozonClass;
impl nb::NpcClass<Live> for ChronozonClass {
    fn check_impact(&self, h: &mut Live, npc: &P, state: &mut BattleState<Live>) -> nb::Result<()> {
        h.fc_impact(npc, state).map_err(nberr)
    }
}
