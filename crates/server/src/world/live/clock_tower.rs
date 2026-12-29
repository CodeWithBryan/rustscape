//! Clock Tower in the live world (docs/clock-tower.md, "The live binding"):
//! `ClockTowerListener`'s lambdas (the cogs on their spindles, the wrong
//! spindles, the rats' levers and gates, the rat poison on the food trough
//! with its `runTask`s, the white cog's gate, the blue cog's wall, the four
//! cogs' ground-item "take" and the bucket of water on the black cog),
//! written over the live world's services with the original's messages, ids,
//! checks and their order. No corpus checks them; the scenario
//! `tests/live_quests/clock_tower.toml` walks them. Named deviations:
//!
//! - The rat poison's `runTask(player, 1)` and each rat's `runTask(rat, 15)`
//!   run as this module's world tasks (the player's pulse manager is not
//!   asked): a player who leaves the world first drops the rats' walk; a rat
//!   no longer in the world drops its death.
use super::{P, host::Live};
use crate::world::{
    content::{
        Actor, Anim, ApiContainer, ItemArg, Services,
        ardougne::clock_tower as q,
        burthorpe::files as f,
        everyday::get_attribute_bool,
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, Result},
    dialogue_dsl,
    doors::{self, Location},
    entity_regions::Select,
    ground_item::Handle as Ground,
    ground_manager as manager,
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned class this module installs.
pub const LISTENER_CLASS: &str =
    "content.region.kandarin.ardougne.quest.clocktower.ClockTowerListener";
const QUEST: &str = q::CLOCK_TOWER;

/// `Items.WHITE_COG_20`, `BLACK_COG_21`, `BLUE_COG_22`, `RED_COG_23`.
pub const WHITE_COG: i32 = 20;
pub const BLACK_COG: i32 = 21;
pub const BLUE_COG: i32 = 22;
pub const RED_COG: i32 = 23;
const COGS: [i32; 4] = [WHITE_COG, BLACK_COG, BLUE_COG, RED_COG];
/// `Items.RAT_POISON_24`, `BUCKET_OF_WATER_1929`, `BUCKET_1925`, `ICE_GLOVES_1580`.
pub const RAT_POISON: i32 = 24;
pub const BUCKET_OF_WATER: i32 = 1929;
pub const BUCKET: i32 = 1925;
pub const ICE_GLOVES: i32 = 1580;
/// The spindles: `CLOCK_SPINDLE_25` to `28` fit no cog; 29 red, 30 black, 31 white, 32 blue.
const WRONG_SPINDLES: [i32; 4] = [25, 26, 27, 28];
/// `Scenery.LEVER_33`, `LEVER_34`, `GATE_37`, `GATE_39`, `FOOD_TROUGH_40`, `WALL_1586`.
const LEVER_33: i32 = 33;
const LEVER_34: i32 = 34;
const GATE_37: i32 = 37;
const GATE_39: i32 = 39;
const FOOD_TROUGH: i32 = 40;
const WALL: i32 = 1586;
/// `NPCs.DUNGEON_RAT_224`.
const DUNGEON_RAT: i32 = 224;
/// `DOWN_ANIMATION`, `UP_ANIMATION`.
const DOWN_ANIMATION: i32 = 2140;
const UP_ANIMATION: i32 = 2139;
/// `MapDistance.RENDERING` (`getLocalNPCs(location)`'s distance).
const RENDERING: i32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CtLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for CtLambda {}

/// The listener's lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// A cog on a spindle 25 to 28.
    WrongSpindle,
    /// A cog on its spindle: the cog and its attribute.
    Spindle(i32, &'static str),
    Lever,
    RatGate,
    Poison,
    WhiteGate,
    Wall,
    /// A cog's ground-item "take" (the black cog's has its own).
    TakeCog(i32),
    TakeBlackCog,
    BucketOnBlackCog,
}

/// One pending `runTask`.
enum Task {
    /// `runTask(player, 1)` of the rat poison: the rats walk to the gate.
    Rats(P),
    /// `runTask(rat, 15) { rat.startDeath(null) }`.
    Death(P),
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct ClockTowerWorld {
    tasks: Vec<(i32, Task)>,
}

impl Live {
    /// The listeners of the scanned class.
    pub fn install_clock_tower(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&LISTENER_CLASS) {
            return Ok(());
        }
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, l: Lambda| Function::new(kind, LISTENER_CLASS, CtLambda(l));
        let s = |e: listeners::Error| format!("{e:?}");
        let scenery = listeners::Kind::Scenery.ordinal();
        let ground = listeners::Kind::GroundItem.ordinal();
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(FunctionKind::On, l))
                .map_err(s)
        };
        let use_with = |kind: i32, used: i32, with: i32, l: Lambda| {
            registry
                .add_use_ids(kind, used, &[with], f(FunctionKind::UseWith, l))
                .map_err(s)
        };
        // defineListeners, in the source's order.
        for spindle in WRONG_SPINDLES {
            for cog in COGS {
                use_with(scenery, cog, spindle, Lambda::WrongSpindle)?;
            }
        }
        use_with(
            scenery,
            WHITE_COG,
            31,
            Lambda::Spindle(WHITE_COG, q::WHITE_COG),
        )?;
        use_with(
            scenery,
            BLACK_COG,
            30,
            Lambda::Spindle(BLACK_COG, q::BLACK_COG),
        )?;
        use_with(
            scenery,
            BLUE_COG,
            32,
            Lambda::Spindle(BLUE_COG, q::BLUE_COG),
        )?;
        use_with(scenery, RED_COG, 29, Lambda::Spindle(RED_COG, q::RED_COG))?;
        on(&[LEVER_33, LEVER_34], scenery, &["pull"], Lambda::Lever)?;
        on(&[GATE_37], scenery, &["open"], Lambda::RatGate)?;
        use_with(scenery, RAT_POISON, FOOD_TROUGH, Lambda::Poison)?;
        on(&[GATE_39], scenery, &["go-through"], Lambda::WhiteGate)?;
        on(&[WALL], scenery, &["push"], Lambda::Wall)?;
        on(&[WHITE_COG], ground, &["take"], Lambda::TakeCog(WHITE_COG))?;
        use_with(ground, BUCKET_OF_WATER, BLACK_COG, Lambda::BucketOnBlackCog)?;
        on(&[BLACK_COG], ground, &["take"], Lambda::TakeBlackCog)?;
        on(&[BLUE_COG], ground, &["take"], Lambda::TakeCog(BLUE_COG))?;
        on(&[RED_COG], ground, &["take"], Lambda::TakeCog(RED_COG))?;
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn clock_tower_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Clock Tower: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.ct_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Clock Tower {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn clock_tower_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        _used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Clock Tower: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.ct_use(lambda, &p, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Clock Tower {lambda:?}: {e:?}"))
    }

    /// Runs the tasks due this tick.
    pub fn clock_tower_tasks(&mut self) {
        let now = self.inner.ticks;
        let tasks = std::mem::take(&mut self.content.clock_tower.tasks);
        for (at, task) in tasks {
            if at > now {
                self.content.clock_tower.tasks.push((at, task));
                continue;
            }
            let result = match &task {
                Task::Rats(p) if self.inner.players.contains_key(&p.node()) => {
                    let r = self.ct_rats(p);
                    self.inner.drain(p);
                    r
                }
                Task::Death(rat) if self.inner.npcs.rows.contains_key(&rat.node()) => {
                    super::combat::death::start_death_base(self, rat, None).map_err(bind)
                }
                _ => Ok(()),
            };
            if let Err(e) = result {
                self.inner
                    .log_line(format!("ClockTowerListener's runTask failed: {e:?}"));
            }
        }
    }

    fn ct_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::Lever => {
                let lever = scenery_of(node)?;
                // The rotation read before each replace: a guard held across
                // `ct_replace` would block its write to the lever.
                let (id, at, rotation) = {
                    let o = lever.read();
                    (o.id, o.location.coordinates(), o.rotation)
                };
                // This one opens the first and only gate.
                if at == [2591, 9661, 0] {
                    if id == LEVER_33 {
                        let gate = self.ct_scenery([2595, 9657, 0])?.ok_or(Error::Null)?;
                        let to = gate.read().location.coordinates();
                        self.ct_face(p, [2591, 9660, 0])?;
                        self.ct_animate(p, UP_ANIMATION)?;
                        self.ct_replace(&gate, GATE_37, 3, Some([to[0] + 1, to[1], to[2]]))?;
                        self.ct_replace(&lever, LEVER_34, rotation, None)?;
                    } else if id == LEVER_34 {
                        let gate = self.ct_scenery([2596, 9657, 0])?.ok_or(Error::Null)?;
                        let to = gate.read().location.coordinates();
                        self.ct_face(p, [2591, 9660, 0])?;
                        self.ct_animate(p, DOWN_ANIMATION)?;
                        self.ct_replace(&gate, GATE_37, 6, Some([to[0] - 1, to[1], to[2]]))?;
                        self.ct_replace(&lever, LEVER_33, rotation, None)?;
                    }
                }
                if at == [2593, 9661, 0] {
                    // This one does nothing: the second gate is fixed.
                    if id == LEVER_34 {
                        self.ct_face(p, [2593, 9660, 0])?;
                        self.ct_animate(p, DOWN_ANIMATION)?;
                        self.ct_replace(&lever, LEVER_33, rotation, None)?;
                    } else if id == LEVER_33 {
                        self.ct_face(p, [2593, 9660, 0])?;
                        self.ct_animate(p, UP_ANIMATION)?;
                        self.ct_replace(&lever, LEVER_34, rotation, None)?;
                    }
                }
                Ok(true)
            }
            Lambda::RatGate => {
                self.ct_msg(p, "The door doesn't seem to open from here...")?;
                Ok(true)
            }
            Lambda::WhiteGate => {
                if get_attribute_bool(self, &p.0, q::RATS_POISONED, false)? {
                    self.ct_lines(
                        p,
                        &[
                            "The death throws of the rats seem to have shaken the door loose of",
                            "its hinges. You pick it up and go through.",
                        ],
                    )?;
                    let door = scenery_of(node)?;
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                } else {
                    f::send_player_dialogue(
                        self,
                        &p.0,
                        "It won't open. Maybe the monk knows how to open this door?",
                    )?;
                    self.ct_set(p, q::ASK_KOJO_ABOUT_RATS)?;
                }
                Ok(true)
            }
            Lambda::Wall => {
                let door = scenery_of(node)?;
                ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                Ok(true)
            }
            Lambda::TakeCog(cog) => {
                let ground = ground_of(node)?;
                if self.ct_holds_cog(p)? {
                    f::send_dialogue(
                        self,
                        &p.0,
                        "The cogs are too heavy to carry more than one at a time.",
                    )?;
                } else if self.ct_space_for(p, cog)? {
                    self.ct_add(p, cog)?;
                    self.ct_remove_ground(p, &ground)?;
                }
                Ok(true)
            }
            Lambda::TakeBlackCog => {
                let ground = ground_of(node)?;
                if self.ct_holds_cog(p)? {
                    f::send_dialogue(
                        self,
                        &p.0,
                        "The cogs are too heavy to carry more than one at a time.",
                    )?;
                    return Ok(true);
                }
                if self.ct_space_for(p, BLACK_COG)?
                    && get_attribute_bool(self, &p.0, q::BLACK_COG_COOLED, false)?
                {
                    self.ct_add(p, BLACK_COG)?;
                    self.ct_remove_ground(p, &ground)?;
                    return Ok(true);
                }
                if !self.api_in_inventory(&p.0, BUCKET_OF_WATER, 1)?
                    && !self.api_in_equipment(&p.0, ICE_GLOVES, 1)?
                {
                    f::send_dialogue(
                        self,
                        &p.0,
                        "The cog is red hot from the flames. You cannot pick it up.",
                    )?;
                    return Ok(true);
                }
                if self.ct_space_for(p, BLACK_COG)?
                    && (self.api_in_inventory(&p.0, BUCKET_OF_WATER, 1)?
                        || self.api_in_equipment(&p.0, ICE_GLOVES, 1)?)
                    && !get_attribute_bool(self, &p.0, q::BLACK_COG_COOLED, false)?
                {
                    // Dousing it in water or the ice gloves.
                    if !self.api_in_equipment(&p.0, ICE_GLOVES, 1)?
                        && self.ct_remove(p, BUCKET_OF_WATER)?
                    {
                        f::send_dialogue(
                            self,
                            &p.0,
                            "You pour water over the cog. It quickly cools down enough to take.",
                        )?;
                        self.ct_add(p, BUCKET)?;
                        self.ct_add(p, BLACK_COG)?;
                        self.ct_set(p, q::BLACK_COG_COOLED)?;
                        self.ct_remove_ground(p, &ground)?;
                    } else if self.api_in_equipment(&p.0, ICE_GLOVES, 1)?
                        && !self.api_in_inventory(&p.0, BUCKET_OF_WATER, 1)?
                    {
                        f::send_dialogue(
                            self,
                            &p.0,
                            "You grab the cog with your ice gloves. It quickly cools down enough to take.",
                        )?;
                        self.ct_set(p, q::BLACK_COG_COOLED)?;
                        self.ct_remove_ground(p, &ground)?;
                        self.ct_add(p, BLACK_COG)?;
                    }
                }
                Ok(true)
            }
            _ => Err(Error::Binding(format!("{lambda:?} is not an `on` lambda"))),
        }
    }

    fn ct_use(&mut self, lambda: Lambda, p: &P, _with: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::WrongSpindle => {
                self.ct_msg(p, "The cog doesn't seem to fit.")?;
                Ok(true)
            }
            Lambda::Spindle(cog, attribute) => {
                if !get_attribute_bool(self, &p.0, attribute, false)? {
                    if self.ct_remove(p, cog)? {
                        self.ct_msg(p, "The cog fits perfectly.")?;
                        self.ct_set(p, attribute)?;
                        if self.ct_quest(p, QuestCall::ApiIsComplete)? == 0 {
                            let stage = self.ct_quest(p, QuestCall::ApiStage)?;
                            self.ct_quest(p, QuestCall::ApiSetStage(stage.wrapping_add(1)))?;
                        }
                    }
                } else {
                    self.ct_msg(p, "The cog has already been placed.")?;
                }
                Ok(true)
            }
            Lambda::Poison => {
                if get_attribute_bool(self, &p.0, q::RATS_POISONED, false)? {
                    f::send_dialogue(
                        self,
                        &p.0,
                        "The gate has already been damaged, you see no reason to cause more suffering.",
                    )?;
                    return Ok(true);
                }
                if self.ct_remove(p, RAT_POISON)? {
                    self.ct_msg(p, "The rats swarm towards the poisoned food...")?;
                    self.ct_msg(p, "... and devour it hungrily.")?;
                    self.ct_msg(p, "You see them smashing against the gates in a panic.")?;
                    self.ct_msg(p, "They seem to be dying.")?;
                    self.ct_set(p, q::RATS_POISONED)?;
                    let at = self.inner.ticks + 1;
                    self.content
                        .clock_tower
                        .tasks
                        .push((at, Task::Rats(p.clone())));
                }
                Ok(true)
            }
            Lambda::BucketOnBlackCog => {
                if self.ct_remove(p, BUCKET_OF_WATER)? {
                    self.ct_add(p, BUCKET)?;
                    f::send_dialogue(
                        self,
                        &p.0,
                        "You pour water over the cog. It quickly cools down enough to take.",
                    )?;
                    self.ct_set(p, q::BLACK_COG_COOLED)?;
                }
                Ok(true)
            }
            _ => Err(Error::Binding(format!(
                "{lambda:?} is not a use-with lambda"
            ))),
        }
    }

    /// The rat poison's `runTask(player, 1)`: the local dungeon rats; for
    /// each within 20 of the gate, every rat walks to its place in the rows
    /// before the gate (the original's nested loop), then that rat's death in
    /// 15 ticks.
    fn ct_rats(&mut self, p: &P) -> Result<()> {
        let gate = [2579, 9656, 0];
        let here = self.ct_location(p)?;
        let local = self
            .local(
                Location::new(here[0], here[1], here[2]),
                RENDERING,
                Select::Npcs,
            )
            .map_err(bind)?;
        let rats: Vec<P> = local
            .into_iter()
            .filter(|n| {
                self.inner
                    .npcs
                    .rows
                    .get(&n.node)
                    .is_some_and(|r| r.id == DUNGEON_RAT)
            })
            .map(P)
            .collect();
        for rat in &rats {
            let at = self.ct_location(rat)?;
            if !crate::world::guild_doors::within_distance(at, gate, 20) {
                continue;
            }
            let (mut x, mut y) = (0, -1);
            for other in &rats {
                let to = Location::new(gate[0] + x, gate[1] + y, gate[2]);
                let node = other.node();
                self.with_walk(|world| {
                    let path = world.find_path(node, to, crate::world::movement::SMART, true)?;
                    world.walk_path(node, path)
                })
                .map_err(bind)?;
                x += 1;
                if x == 4 {
                    x = 0;
                    y += 1;
                }
            }
            let due = self.inner.ticks + 15;
            self.content
                .clock_tower
                .tasks
                .push((due, Task::Death(rat.clone())));
        }
        Ok(())
    }

    // The services, as ContentAPI names them.

    fn ct_msg(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }
    fn ct_quest(&mut self, p: &P, call: QuestCall) -> Result<i32> {
        quest_value(self, &p.0, QUEST, call)
    }
    /// `setAttribute(player, key, true)`.
    fn ct_set(&mut self, p: &P, key: &str) -> Result<()> {
        self.api_set_attribute(&p.0, key, crate::world::content::Attr::Bool(true))
    }
    fn ct_location(&mut self, e: &P) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node()).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }
    /// `face(player, location)`.
    fn ct_face(&mut self, p: &P, at: [i32; 3]) -> Result<()> {
        let [x, y, z] = at;
        self.inner
            .canonical(p)
            .player
            .masks()
            .face_location(Some(Location::new(x, y, z)))
            .map(|_| ())
            .map_err(bind)
    }
    /// `animate(player, animation)`.
    fn ct_animate(&mut self, p: &P, id: i32) -> Result<()> {
        self.api_animate(Actor::Player(&p.0), Anim::new(id), false)
    }
    fn ct_scenery(&mut self, at: [i32; 3]) -> Result<Option<doors::Handle>> {
        ListenerHost::get_scenery(self, at)
    }
    /// ContentAPI `replaceScenery(toReplace, with, -1, rotation, loc)`
    /// (`Direction.WEST` is 3, `SOUTH` 6), or the overload without a
    /// direction (the object's own rotation): SceneryBuilder.replace with
    /// `toReplace.transform(with, rotation, newLoc)`, then
    /// `toReplace.isActive = false`.
    fn ct_replace(
        &mut self,
        object: &doors::Handle,
        with: i32,
        rotation: i32,
        location: Option<[i32; 3]>,
    ) -> Result<()> {
        use crate::world::scenery::{self as builder, ReplaceMode};
        let (current, shape) = {
            let o = object.read();
            (o.location.clone(), o.shape)
        };
        let at = location.map_or(current, |[x, y, z]| Location::new(x, y, z));
        let walk = &mut self.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            with,
            at,
            shape,
            rotation,
            false,
        )
        .map_err(bind)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(object),
            Some(&construct),
            ReplaceMode::default(),
        )
        .map_err(bind)?;
        builder::set_active(&mut world, object, false).map_err(bind)
    }
    /// ContentAPI `sendDialogueLines(player, lines...)`.
    fn ct_lines(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        let lines = dialogue_dsl::lines(&dialogue_dsl::texts(lines));
        let interpreter = d::Host::interpreter(self, &p.0)?.ok_or(Error::Null)?;
        interpreter.send_dialogue(self, Some(&lines))?;
        Ok(())
    }
    /// `inInventory` of any of the four cogs, in the source's order.
    fn ct_holds_cog(&mut self, p: &P) -> Result<bool> {
        for cog in COGS {
            if self.api_in_inventory(&p.0, cog, 1)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    /// `hasSpaceFor(player, Item(id))`.
    fn ct_space_for(&mut self, p: &P, id: i32) -> Result<bool> {
        let item = d::Host::new_item(self, id)?;
        self.api_has_space_for(&p.0, &item)
    }
    /// `addItem(player, id)`.
    fn ct_add(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api_add_item(&p.0, id, 1, ApiContainer::Inventory)
    }
    /// `removeItem(player, id)`.
    fn ct_remove(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api_remove_item(&p.0, ItemArg::Id(id), ApiContainer::Inventory)
    }
    /// `removeGroundItem(groundItem)`: GroundItemManager.destroy.
    fn ct_remove_ground(&mut self, p: &P, ground: &Ground) -> Result<()> {
        let destroyed = super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            manager::destroy(w, &manager, Some(ground.clone()))
        });
        self.inner.drain(p);
        destroyed.map(|_| ()).map_err(bind)
    }
}

fn scenery_of(node: &super::items::Node) -> Result<doors::Handle> {
    match node {
        super::items::Node::Scenery(o) => Ok(o.clone()),
        _ => Err(Error::Null),
    }
}
fn ground_of(node: &super::items::Node) -> Result<Ground> {
    match node {
        super::items::Node::Ground(g) => Ok(g.clone()),
        _ => Err(Error::Null),
    }
}
