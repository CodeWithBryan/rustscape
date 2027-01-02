//! Creature of Fenkenstrain in the live world (docs/creature-of-fenkenstrain.md, "The live binding"):
//! `CreatureOfFenkenstrainListeners` (with its `addClimbDest`), `GardenerGhostDialogue` and `GardenerGhostNPC`,
//! and the services of the quest's dialogue files (world::content::morytania::fenkenstrain_files::Host). Written
//! over the live world's services with the original's ids, numbers, checks and their order; the files have their
//! corpus, the listeners and the ghost none (the scenario `tests/live_quests/creature_of_fenkenstrain.toml` walks
//! them). Named deviations:
//!
//! - The grave's dig `Pulse(5)` and the memorial's `Pulse(3)` (`player.pulseManager.run`) run as this module's
//!   pulses each tick, not in the player's PulseManager: an action the player takes meanwhile does not cancel them.
//!   A player who leaves drops theirs.
//! - GardenerGhostDialogue (a DialoguePlugin of 1675 whose handle casts its NPC to GardenerGhostNPC) is installed as
//!   the ghost's "talk-to" listener, which the interaction runs before the dialogue plugins; the plugin has no
//!   corpus (in the kit every NPC is a plain NPC and the cast fails), its file has (fenkenstrain-files).
//! - GardenerGhostNPC's `MovementPulse(this, player, Pathfinder.DUMB)` is a follow motion of the walk state (as a
//!   familiar's, `Walk::familiar_follows`) whose arrival does not face the player; its handleTickActions' own part
//!   runs before the kernel's NPC tick, which still runs while the ghost follows (the original skips `super` then).
//!   `walkRadius` (200 while following, 11 after) is not changed.
use super::{P, host::Live};
use crate::world::{
    animation::Animation,
    content::{
        Actor, Anim, ApiContainer, ItemArg, Services,
        ardougne::bravek_dialogue::Host as _,
        burthorpe::files as f,
        everyday::{Attr, get_attribute_bool},
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        morytania::{
            creature_of_fenkenstrain::{
                self as cof, ATTRIBUTE_UNLOCKED_MEMORIAL, ATTRIBUTE_UNLOCKED_SHED,
                CREATURE_OF_FENKENSTRAIN,
            },
            fenkenstrain_files::{self as files, CofFile},
        },
    },
    dialogue::{self as d, Arg, Error, File, NodeHandle, Result},
    dialogue_dsl::{Dialogue, api},
    doors,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    player_walk::Node,
};
use std::collections::HashMap;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const LISTENER_CLASS: &str =
    "content.region.morytania.quest.creatureoffenkenstrain.CreatureOfFenkenstrainListeners";
pub const GHOST_DIALOGUE_CLASS: &str =
    "content.region.morytania.quest.creatureoffenkenstrain.GardenerGhostDialogue";
pub const GHOST_NPC_CLASS: &str =
    "content.region.morytania.quest.creatureoffenkenstrain.GardenerGhostNPC";

/// The ids the listeners name.
const SIGNPOST: i32 = 5164;
const GRAVES: [i32; 2] = [5168, 5169];
const BOOKCASE: i32 = 5166;
const MEMORIAL: i32 = 5167;
const CAVERN_ENTRANCE: i32 = 5170;
const CHEST: i32 = 5163;
const SHED_DOOR: i32 = 5174;
const CANES: i32 = 5158;
const CUPBOARD: i32 = 5157;
const FIREPLACE: i32 = 5165;
const LIGHTNING_CONDUCTOR: i32 = 5176;
const LIGHTNING_CONDUCTOR_FIXED: i32 = 5177;
const TOWER_DOOR: i32 = 5172;
const FENKENSTRAIN: i32 = 1670;
const ROAVAR: i32 = 1042;
/// The gardener ghost (`NPCs.GARDENER_GHOST_1675`).
pub const GARDENER_GHOST: i32 = 1675;
const SPADE: i32 = 952;
const ARMS: i32 = 4195;
const LEGS: i32 = 4196;
const TORSO: i32 = 4194;
const DECAPITATED_HEAD: i32 = 4197;
const DECAPITATED_HEAD_BRAINED: i32 = 4198;
const STAR_AMULET: i32 = 4183;
const CAVERN_KEY: i32 = 4184;
const TOWER_KEY: i32 = 4185;
const GARDEN_CANE: i32 = 4189;
const GARDEN_BRUSH: i32 = 4190;
const EXTENDED_BRUSHES: [i32; 3] = [4191, 4192, 4193];
const BRONZE_WIRE: i32 = 1794;
const CONDUCTOR_MOULD: i32 = 4200;
const CONDUCTOR: i32 = 4201;
const BRAIN_TABLE: [i32; 3] = [3492, 3474, 0];
/// GardenerGhostNPC's `graveLocation`.
const GHOST_GRAVE: [i32; 3] = [3608, 3490, 0];

/// A grave: its tile, the name read, and the body part dug up (with its message).
type Grave = ([i32; 2], &'static str, Option<(i32, &'static str)>);
/// The Graves enum: each grave's location, its name, and the item it gives (with its text).
const GRAVES_TABLE: [Grave; 23] = [
    ([3541, 3541], "Anton Hayes", None),
    ([3542, 3486], "Callum Elding", None),
    ([3585, 3497], "Domin O'Raleigh", None),
    (
        [3608, 3491],
        "Ed Lestwit",
        Some((DECAPITATED_HEAD, "...and you unearth a decapitated head.")),
    ),
    ([3588, 3472], "Elena Frey", None),
    ([3593, 3509], "Eryn Treforest", None),
    ([3594, 3491], "Isla Skye", None),
    ([3596, 3479], "Jayna Harrow", None),
    ([3604, 3466], "Jayne Corbo", None),
    ([3608, 3466], "Kandik Kludge", None),
    ([3616, 3478], "Korvic Frey", None),
    ([3619, 3469], "Marabella Kludge", None),
    ([3626, 3495], "Marcus Harrow", None),
    ([3629, 3483], "Petrik Corbo", None),
    ([3631, 3476], "Serra Alcanthric", None),
    ([3631, 3500], "Toran Alcanthric", None),
    ([3572, 3527], "Unknown", None),
    ([3576, 3526], "Unknown", None),
    ([3639, 3470], "Lord Rologray", None),
    ([3634, 3503], "Lord Rologarth", None),
    (
        [3502, 3576],
        "Lady Rolobrae",
        Some((TORSO, "...and you unearth a torso.")),
    ),
    (
        [3504, 3577],
        "Lord Rolomere",
        Some((ARMS, "...and you unearth a pair of arms.")),
    ),
    (
        [3506, 3576],
        "Lord Rolovanne",
        Some((LEGS, "...and you unearth a pair of legs.")),
    ),
];

/// `Graves.locationMap[node.location]`: the map is keyed by `Location(x, y)` (plane 0).
fn grave_at(at: [i32; 3]) -> Option<&'static Grave> {
    if at[2] != 0 {
        return None;
    }
    GRAVES_TABLE.iter().find(|(l, _, _)| *l == [at[0], at[1]])
}

/// The listeners' lambdas (the registry's values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Signpost,
    GraveRead,
    GraveDig,
    Bookcase,
    AmuletsCombine,
    AmuletOnMemorial,
    CavernOpen,
    CavernKey,
    Chest,
    BrainTake,
    BrainOnHead,
    MemorialSearch,
    MemorialPush,
    ShedOpen,
    ShedKey,
    Canes,
    Cupboard,
    BrushExtend,
    FireplaceExamine,
    BrushOnFireplace,
    Repair,
    TowerOpen,
    TowerKey,
    Pickpocket,
    /// GardenerGhostDialogue's handle (the module's deviations).
    GhostTalk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CofLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for CofLambda {}

/// One of the pulses the listeners run.
#[derive(Clone, Copy, Debug)]
enum Pulse {
    /// The dig's `Pulse(5)`: the grave's item, if any.
    Dig(Option<(i32, &'static str)>),
    /// The memorial's `Pulse(3)`: the teleport.
    Memorial([i32; 3]),
}

struct Run {
    player: P,
    pulse: Pulse,
    at: i32,
}

/// GardenerGhostNPC's fields, by NPC node.
struct Ghost {
    target: Node,
    ticks_left: i32,
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct FenkenstrainWorld {
    pulses: Vec<Run>,
    ghosts: HashMap<Node, Ghost>,
}

/// `secondsToTicks(seconds)`: `seconds / 0.6`, truncated.
fn seconds_to_ticks(seconds: i32) -> i32 {
    (f64::from(seconds) / 0.6) as i32
}

impl Live {
    /// The listeners of the scanned classes (and the ladder destination the listener class adds).
    pub fn install_creature_of_fenkenstrain(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let s = |e: listeners::Error| format!("{e:?}");
        let (item, scenery, npc, ground) = (
            listeners::Kind::Item.ordinal(),
            listeners::Kind::Scenery.ordinal(),
            listeners::Kind::Npc.ordinal(),
            listeners::Kind::GroundItem.ordinal(),
        );
        let on = |class: &'static str, ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            let f = Function::new(FunctionKind::On, class, CofLambda(l));
            registry.add_ids(&casing, ids, kind, &opts(o), f).map_err(s)
        };
        let use_with = |kind: i32, used: i32, with: &[i32], l: Lambda| {
            let f = Function::new(FunctionKind::UseWith, LISTENER_CLASS, CofLambda(l));
            registry.add_use_ids(kind, used, with, f).map_err(s)
        };
        if scanned.contains(&LISTENER_CLASS) {
            let c = LISTENER_CLASS;
            // defineListeners, in the source's order.
            self.global
                .ladders
                .get_or_insert_with(crate::world::global_handlers::climb::Ladders::original)
                .add([3504, 9970, 0], [3504, 3571, 0]);
            on(c, &[SIGNPOST], scenery, &["read"], Lambda::Signpost)?;
            on(c, &GRAVES, scenery, &["read"], Lambda::GraveRead)?;
            on(c, &GRAVES, scenery, &["dig"], Lambda::GraveDig)?;
            on(c, &[BOOKCASE], scenery, &["search"], Lambda::Bookcase)?;
            use_with(
                item,
                files::MARBLE_AMULET,
                &[files::OBSIDIAN_AMULET],
                Lambda::AmuletsCombine,
            )?;
            use_with(scenery, STAR_AMULET, &[MEMORIAL], Lambda::AmuletOnMemorial)?;
            on(
                c,
                &[CAVERN_ENTRANCE],
                scenery,
                &["open"],
                Lambda::CavernOpen,
            )?;
            use_with(scenery, CAVERN_KEY, &[CAVERN_ENTRANCE], Lambda::CavernKey)?;
            on(c, &[CHEST], scenery, &["search"], Lambda::Chest)?;
            on(
                c,
                &[files::PICKLED_BRAIN],
                ground,
                &["take"],
                Lambda::BrainTake,
            )?;
            use_with(
                item,
                files::PICKLED_BRAIN,
                &[DECAPITATED_HEAD],
                Lambda::BrainOnHead,
            )?;
            on(c, &[MEMORIAL], scenery, &["search"], Lambda::MemorialSearch)?;
            on(c, &[MEMORIAL], scenery, &["push"], Lambda::MemorialPush)?;
            on(c, &[SHED_DOOR], scenery, &["open"], Lambda::ShedOpen)?;
            use_with(scenery, files::SHED_KEY, &[SHED_DOOR], Lambda::ShedKey)?;
            on(c, &[CANES], scenery, &["take-from"], Lambda::Canes)?;
            on(c, &[CUPBOARD], scenery, &["search"], Lambda::Cupboard)?;
            for used in [GARDEN_BRUSH, EXTENDED_BRUSHES[0], EXTENDED_BRUSHES[1]] {
                use_with(item, used, &[GARDEN_CANE], Lambda::BrushExtend)?;
            }
            on(
                c,
                &[FIREPLACE],
                scenery,
                &["examine"],
                Lambda::FireplaceExamine,
            )?;
            use_with(
                scenery,
                EXTENDED_BRUSHES[2],
                &[FIREPLACE],
                Lambda::BrushOnFireplace,
            )?;
            on(
                c,
                &[LIGHTNING_CONDUCTOR],
                scenery,
                &["repair"],
                Lambda::Repair,
            )?;
            on(c, &[TOWER_DOOR], scenery, &["open"], Lambda::TowerOpen)?;
            use_with(scenery, TOWER_KEY, &[TOWER_DOOR], Lambda::TowerKey)?;
            on(c, &[FENKENSTRAIN], npc, &["pickpocket"], Lambda::Pickpocket)?;
        }
        if initializable.contains(&GHOST_DIALOGUE_CLASS) {
            on(
                GHOST_DIALOGUE_CLASS,
                &[GARDENER_GHOST],
                npc,
                &["talk-to"],
                Lambda::GhostTalk,
            )?;
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn creature_of_fenkenstrain_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err(
                "Creature of Fenkenstrain: a listener of a node that is not a player".into(),
            );
        };
        let p = P(player.clone());
        let result = self.cof_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Creature of Fenkenstrain {lambda:?}: {e:?}"))
    }

    /// A use-with lambda `(player, used, with)`.
    pub fn creature_of_fenkenstrain_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err(
                "Creature of Fenkenstrain: a listener of a node that is not a player".into(),
            );
        };
        let p = P(player.clone());
        let result = self.cof_use(lambda, &p, used, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Creature of Fenkenstrain {lambda:?}: {e:?}"))
    }

    fn cof_stage(&mut self, p: &NodeHandle) -> Result<i32> {
        quest_value(self, p, CREATURE_OF_FENKENSTRAIN, QuestCall::ApiStage)
    }
    fn cof_set_stage(&mut self, p: &NodeHandle, stage: i32) -> Result<()> {
        quest_value(
            self,
            p,
            CREATURE_OF_FENKENSTRAIN,
            QuestCall::ApiSetStage(stage),
        )
        .map(drop)
    }
    fn cof_location(&mut self, n: Node) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(n).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }
    /// ContentAPI `sendDialogueLines(player, vararg lines)`: `sendDialogue(*lines)`, the lines unsplit.
    fn cof_dialogue_lines(&mut self, p: &NodeHandle, l: &[&str]) -> Result<()> {
        let interpreter = d::Host::interpreter(self, p)?.ok_or(Error::Null)?;
        interpreter.send_dialogue(self, Some(&crate::world::content::java_plugin::lines(l)))?;
        Ok(())
    }
    /// ContentAPI `animateScenery(player, obj, id)`: `sendSceneryAnimation(obj, Animation(id), false)`, the
    /// AnimateObjectPacket to the player alone.
    fn cof_animate_scenery(&mut self, p: &P, object: &doors::Handle, animation: i32) -> Result<()> {
        let animated = {
            let o = object.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        let last = self
            .inner
            .canonical(p)
            .render
            .read()
            .last_scene
            .clone()
            .map(|l| l.coordinates());
        let frame = crate::world::command_packets::animate_object(animated, animation, last)
            .map_err(bind)?;
        let (origin, rest) = frame.payload.split_at(2);
        let (opcode, body) = rest.split_first().ok_or(Error::Null)?;
        self.inner.queue_native(
            p,
            rs09_protocol::game::Frame {
                opcode: frame.opcode,
                payload: origin.to_vec(),
            },
        );
        self.inner.queue_native(
            p,
            rs09_protocol::game::Frame {
                opcode: *opcode,
                payload: body.to_vec(),
            },
        );
        Ok(())
    }
    /// `player.animate(Animation(id))` / ContentAPI `animate(player, Animation(id))`.
    fn cof_animate(&mut self, p: &P, id: i32) -> Result<()> {
        self.api_animate(Actor::Player(&p.0), Anim::new(id), false)
            .map(drop)
    }
    /// ContentAPI `resetAnimator(player)`: `Animation(-1, Priority.VERY_HIGH)`.
    fn cof_reset_animator(&mut self, p: &P) -> Result<()> {
        self.entity_visualize(
            p,
            Some(Animation::with(
                -1,
                0,
                Some(crate::world::animation::Priority::VeryHigh),
            )),
            None,
        )
        .map_err(bind)
    }
    fn cof_remove(&mut self, p: &NodeHandle, id: i32) -> Result<bool> {
        self.api_remove_item(p, ItemArg::Id(id), ApiContainer::Inventory)
    }
    fn cof_open_file(&mut self, p: &NodeHandle, file: File<Live>, npc: Option<P>) -> Result<()> {
        let args: Vec<Arg<Live>> = npc.map(Arg::Npc).into_iter().collect();
        api::open_dialogue(self, p, &Dialogue::File(file), &args)?;
        Ok(())
    }

    fn cof_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        let pl = &p.0;
        match lambda {
            Lambda::Signpost => {
                if self.cof_stage(pl)? < 7 {
                    self.cof_dialogue_lines(
                        pl,
                        &[
                            "The signpost has a note pinned onto it. The note says:",
                            "'---- Braindead Butler Wanted ----",
                            " Gravedigging skills essential - Hunchback advantageous",
                            "See Dr Fenkenstrain at the castle NE of Canifis'",
                        ],
                    )?;
                } else {
                    self.cof_dialogue_lines(
                        pl,
                        &[
                            "The signpost has a note pinned onto it. The note says:",
                            "'AAARRGGGHHHHH!!!!!'",
                        ],
                    )?;
                }
                let ok = quest_value(
                    self,
                    pl,
                    CREATURE_OF_FENKENSTRAIN,
                    QuestCall::HasRequirements,
                )? == 1;
                if ok && self.cof_stage(pl)? == 0 {
                    self.cof_set_stage(pl, 1)?;
                }
                Ok(true)
            }
            Lambda::GraveRead => {
                let at = ListenerHost::scenery_location(self, &scenery_of(node)?)?;
                let name = grave_at(at).map_or("Unknown", |g| g.1);
                self.api_send_message(pl, "The grave says:")?;
                self.api_send_message(pl, &format!("  'Here lies {name} - REST IN PEACE'"))?;
                Ok(true)
            }
            Lambda::GraveDig => {
                if !self.api_in_inventory(pl, SPADE, 1)? {
                    self.api_send_message(pl, "You need a spade to do that.")?;
                    return Ok(true);
                }
                let at = ListenerHost::scenery_location(self, &scenery_of(node)?)?;
                let unearth = grave_at(at).and_then(|g| g.2);
                self.api_send_message(pl, "You start digging...")?;
                self.cof_animate(p, 831)?;
                self.cof_run(p, Pulse::Dig(unearth), 5);
                Ok(true)
            }
            Lambda::Bookcase => {
                let at = ListenerHost::scenery_location(self, &scenery_of(node)?)?;
                if at == [3555, 3558, 1] {
                    self.cof_open_file(pl, File::new(CofFile::BookcaseEast), None)?;
                } else if at == [3542, 3558, 1] {
                    self.cof_open_file(pl, File::new(CofFile::BookcaseWest), None)?;
                } else {
                    self.api_send_message(pl, "It is a bookcase full of books")?;
                }
                Ok(true)
            }
            Lambda::CavernOpen => {
                if self.api_in_inventory(pl, CAVERN_KEY, 1)? && self.cof_remove(pl, CAVERN_KEY)? {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&scenery_of(node)?))?;
                } else {
                    self.api_send_message(pl, "The door is locked.")?;
                }
                Ok(true)
            }
            Lambda::Chest => {
                f::send_item_dialogue(self, pl, CAVERN_KEY, "You take a key out of the chest.")?;
                self.api_add_item_or_drop(pl, CAVERN_KEY, 1)?;
                Ok(true)
            }
            Lambda::BrainTake => {
                let ground = ground_of(node)?;
                let at = ground
                    .read()
                    .location
                    .as_ref()
                    .ok_or(Error::Null)?
                    .coordinates();
                if at == BRAIN_TABLE {
                    // openDialogue(player, RoavarDialogueFile(2), findLocalNPC(player, NPCs.ROAVAR_1042)!!).
                    let roavar = self.find_local_npc(pl, ROAVAR)?.ok_or(Error::Null)?;
                    self.cof_open_file(pl, File::new(CofFile::Roavar(2)), Some(roavar))?;
                } else {
                    self.cof_pickup(p, &ground)?;
                }
                Ok(true)
            }
            Lambda::MemorialSearch | Lambda::MemorialPush => {
                let scenery = scenery_of(node)?;
                let unlocked = get_attribute_bool(self, pl, ATTRIBUTE_UNLOCKED_MEMORIAL, false)?
                    || self.cof_stage(pl)? > 2;
                let at = ListenerHost::scenery_location(self, &scenery)?;
                if unlocked {
                    self.cof_animate_scenery(p, &scenery, 1620)?;
                    // `scenery.location.equals(Location(x, y))`: plane 0.
                    let dest = if at == [3505, 3571, 0] {
                        Some([3504, 9969, 0])
                    } else if at == [3578, 3527, 0] {
                        Some([3577, 9927, 0])
                    } else {
                        None
                    };
                    if let Some(dest) = dest {
                        self.cof_run(p, Pulse::Memorial(dest), 3);
                    }
                } else if lambda == Lambda::MemorialPush {
                    self.api_send_message(
                        pl,
                        "The coffin is incredibly heavy, and does not budge.",
                    )?;
                } else if at == [3505, 3571, 0] {
                    self.api_send_message(
                        pl,
                        "You find a depression in the memorial stone in the shape of a six-pointed star.",
                    )?;
                } else {
                    self.api_send_message(
                        pl,
                        "You find nothing remarkable about the memorial stone.",
                    )?;
                }
                Ok(true)
            }
            Lambda::ShedOpen => {
                let door = scenery_of(node)?;
                if get_attribute_bool(self, pl, ATTRIBUTE_UNLOCKED_SHED, false)?
                    || self.cof_stage(pl)? >= 5
                {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&door))?;
                } else if self.api_in_inventory(pl, files::SHED_KEY, 1)? {
                    if self.cof_remove(pl, files::SHED_KEY)? {
                        ListenerHost::handle_autowalk_door(self, pl, Some(&door))?;
                        self.api_set_attribute(pl, ATTRIBUTE_UNLOCKED_SHED, Attr::Bool(true))?;
                    }
                } else {
                    self.api_send_message(pl, "The door is locked.")?;
                }
                Ok(true)
            }
            Lambda::Canes => {
                self.api_send_message(pl, "You take a garden cane from the pile.")?;
                self.api_add_item_or_drop(pl, GARDEN_CANE, 1)?;
                Ok(true)
            }
            Lambda::Cupboard => {
                f::send_item_dialogue(
                    self,
                    pl,
                    GARDEN_BRUSH,
                    "You find a garden brush in the cupboard.",
                )?;
                self.api_add_item_or_drop(pl, GARDEN_BRUSH, 1)?;
                Ok(true)
            }
            Lambda::FireplaceExamine => {
                if !self.api_in_inventory(pl, CONDUCTOR, 1)? {
                    self.api_send_message(pl, "You give the chimney a jolly good clean out.")?;
                    f::send_item_dialogue(
                        self,
                        pl,
                        CONDUCTOR_MOULD,
                        "A lightning conductor mould falls down out of the chimney.",
                    )?;
                    self.api_add_item_or_drop(pl, CONDUCTOR_MOULD, 1)?;
                    return Ok(true);
                }
                self.api_send_message(pl, "It looks like it needs a good sweep out.")?;
                Ok(true)
            }
            Lambda::Repair => {
                if !self.api_in_inventory(pl, CONDUCTOR, 1)? {
                    self.api_send_message(pl, "You need to repair it with a conductor.")?;
                    return Ok(true);
                }
                if self.cof_remove(pl, CONDUCTOR)? {
                    if self.cof_stage(pl)? == 4 {
                        self.cof_set_stage(pl, 5)?;
                    }
                    f::send_dialogue(
                        self,
                        pl,
                        "You repair the lightning conductor not one moment too soon - a tremendous bold of lightning melts the new lightning conductor, and power blazes throughout the castle, if only briefly.",
                    )?;
                    let scenery = scenery_of(node)?;
                    let at = ListenerHost::scenery_location(self, &scenery)?;
                    ListenerHost::replace_scenery(
                        self,
                        &scenery,
                        LIGHTNING_CONDUCTOR_FIXED,
                        3,
                        Some(at),
                    )?;
                    self.cof_animate_scenery(p, &scenery, 1632)?;
                }
                Ok(true)
            }
            Lambda::TowerOpen => {
                if self.api_in_inventory(pl, TOWER_KEY, 1)? || self.cof_stage(pl)? > 7 {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&scenery_of(node)?))?;
                } else {
                    self.api_send_message(pl, "The door is locked.")?;
                }
                Ok(true)
            }
            Lambda::Pickpocket => {
                let stage = self.cof_stage(pl)?;
                if stage == 7 {
                    self.api_send_message(pl, "You steal the Ring of Charos from Fenkenstrain.")?;
                    quest_value(self, pl, CREATURE_OF_FENKENSTRAIN, QuestCall::ApiFinish)?;
                } else if self.cof_stage(pl)? > 7
                    && self
                        .api_has_an_item(pl, &[cof::RING_OF_CHAROS], false, false)?
                        .is_none()
                {
                    self.api_add_item_or_drop(pl, cof::RING_OF_CHAROS, 1)?;
                    self.api_send_message(pl, "You steal the Ring of Charos from Fenkenstrain.")?;
                } else {
                    self.content_send_npc_dialogue(
                        p,
                        FENKENSTRAIN,
                        d::FacialExpression::Neutral,
                        false,
                        "What do you think you're doing???",
                    )?;
                }
                Ok(true)
            }
            Lambda::GhostTalk => {
                let super::items::Node::Npc(ghost) = node else {
                    return Err(Error::Cast);
                };
                self.cof_ghost_talk(p, &P(ghost.clone()))?;
                Ok(true)
            }
            _ => Err(Error::Binding(format!("{lambda:?} is a use-with lambda"))),
        }
    }

    fn cof_use(
        &mut self,
        lambda: Lambda,
        p: &P,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> Result<bool> {
        let pl = &p.0;
        match lambda {
            Lambda::AmuletsCombine => {
                if self.cof_remove(pl, files::MARBLE_AMULET)?
                    && self.cof_remove(pl, files::OBSIDIAN_AMULET)?
                {
                    f::send_item_dialogue(
                        self,
                        pl,
                        STAR_AMULET,
                        "The marble and obsidian amulets snap together tightly to form a six-pointed amulet.",
                    )?;
                    self.api_add_item_or_drop(pl, STAR_AMULET, 1)?;
                }
                Ok(true)
            }
            Lambda::AmuletOnMemorial => {
                if self.cof_remove(pl, STAR_AMULET)? {
                    f::send_item_dialogue(
                        self,
                        pl,
                        STAR_AMULET,
                        "The star amulet fits exactly into the depression on the coffin lid.",
                    )?;
                    self.api_set_attribute(pl, ATTRIBUTE_UNLOCKED_MEMORIAL, Attr::Bool(true))?;
                }
                Ok(true)
            }
            Lambda::CavernKey => {
                if self.cof_remove(pl, item_id(used)?)? {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&scenery_of(with)?))?;
                }
                Ok(true)
            }
            Lambda::BrainOnHead => {
                if self.cof_remove(pl, item_id(used)?)? && self.cof_remove(pl, item_id(with)?)? {
                    f::send_item_dialogue(
                        self,
                        pl,
                        DECAPITATED_HEAD_BRAINED,
                        "You squeeze the pickled brain into the decapitated head.",
                    )?;
                    self.api_add_item_or_drop(pl, DECAPITATED_HEAD_BRAINED, 1)?;
                }
                Ok(true)
            }
            Lambda::ShedKey => {
                let door = scenery_of(with)?;
                if get_attribute_bool(self, pl, ATTRIBUTE_UNLOCKED_SHED, false)?
                    || self.cof_stage(pl)? >= 5
                {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&door))?;
                } else if self.cof_remove(pl, item_id(used)?)? {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&door))?;
                    self.api_set_attribute(pl, ATTRIBUTE_UNLOCKED_SHED, Attr::Bool(true))?;
                }
                Ok(true)
            }
            Lambda::BrushExtend => {
                if !self.api_in_inventory(pl, BRONZE_WIRE, 1)? {
                    self.api_send_message(pl, "You need some bronze wire to tie them together.")?;
                    return Ok(true);
                }
                let used_id = item_id(used)?;
                if self.cof_remove(pl, BRONZE_WIRE)?
                    && self.cof_remove(pl, used_id)?
                    && self.cof_remove(pl, item_id(with)?)?
                {
                    self.api_send_message(pl, "You attach the cane to the brush.")?;
                    let next = match used_id {
                        GARDEN_BRUSH => Some(EXTENDED_BRUSHES[0]),
                        id if id == EXTENDED_BRUSHES[0] => Some(EXTENDED_BRUSHES[1]),
                        id if id == EXTENDED_BRUSHES[1] => Some(EXTENDED_BRUSHES[2]),
                        _ => None,
                    };
                    if let Some(next) = next {
                        self.api_add_item_or_drop(pl, next, 1)?;
                    }
                }
                Ok(true)
            }
            Lambda::BrushOnFireplace => {
                self.api_send_message(pl, "You give the chimney a jolly good clean out.")?;
                f::send_item_dialogue(
                    self,
                    pl,
                    CONDUCTOR_MOULD,
                    "A lightning conductor mould falls down out of the chimney.",
                )?;
                self.api_add_item_or_drop(pl, CONDUCTOR_MOULD, 1)?;
                Ok(true)
            }
            Lambda::TowerKey => {
                if self.api_in_inventory(pl, TOWER_KEY, 1)? {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&scenery_of(with)?))?;
                }
                Ok(true)
            }
            _ => Err(Error::Binding(format!("{lambda:?} is an on lambda"))),
        }
    }

    /// `PickupHandler.take(player, groundItem)`.
    fn cof_pickup(&mut self, p: &P, ground: &crate::world::ground_item::Handle) -> Result<()> {
        let taken = super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            crate::world::pickup::take(w, &manager, Some(&p.0), Some(ground))
        });
        self.inner.drain(p);
        taken.map(drop).map_err(bind)
    }

    fn cof_run(&mut self, p: &P, pulse: Pulse, delay: i32) {
        // `player.pulseManager.run(pulse)`: a new pulse of the player replaces the one they had.
        let node = p.node();
        self.content
            .fenkenstrain
            .pulses
            .retain(|r| r.player.node() != node);
        let at = self.inner.ticks + delay;
        self.content.fenkenstrain.pulses.push(Run {
            player: p.clone(),
            pulse,
            at,
        });
    }

    /// Runs the pulses due this tick, then the ghosts' follow bookkeeping.
    pub fn creature_of_fenkenstrain_pulses(&mut self) {
        let now = self.inner.ticks;
        let runs = std::mem::take(&mut self.content.fenkenstrain.pulses);
        for run in runs {
            if run.at > now {
                self.content.fenkenstrain.pulses.push(run);
                continue;
            }
            if !self.inner.players.contains_key(&run.player.node()) {
                continue;
            }
            let result = self.cof_pulse(&run);
            self.inner.drain(&run.player);
            if let Err(e) = result {
                self.inner
                    .log_line(format!("Creature of Fenkenstrain's pulse failed: {e:?}"));
            }
        }
    }

    fn cof_pulse(&mut self, run: &Run) -> Result<()> {
        let p = &run.player;
        let pl = &p.0;
        match run.pulse {
            Pulse::Dig(unearth) => {
                // `player.animate(Animation(-1))`.
                self.cof_animate(p, -1)?;
                let found = match unearth {
                    Some((id, _)) => self.api_has_an_item(pl, &[id], false, false)?.is_none(),
                    None => false,
                };
                match unearth {
                    Some((id, text)) if found => {
                        f::send_item_dialogue(self, pl, id, text)?;
                        self.api_add_item_or_drop(pl, id, 1)?;
                    }
                    _ => self.api_send_message(pl, "...but the grave is empty.")?,
                }
            }
            Pulse::Memorial(dest) => {
                self.cof_reset_animator(p)?;
                self.set_teleport_location_of(p.node(), dest)
                    .map_err(Error::Binding)?;
            }
        }
        Ok(())
    }

    /// A player leaves: their pulses go, and a ghost following them returns (its reset, as when its time runs out).
    pub fn creature_of_fenkenstrain_logout(&mut self, node: Node) {
        self.content
            .fenkenstrain
            .pulses
            .retain(|r| r.player.node() != node);
        let ghosts: Vec<Node> = self
            .content
            .fenkenstrain
            .ghosts
            .iter()
            .filter(|(_, g)| g.target == node)
            .map(|(n, _)| *n)
            .collect();
        for ghost in ghosts {
            if let Err(e) = self.cof_ghost_reset(ghost) {
                self.inner
                    .log_line(format!("GardenerGhostNPC's reset failed: {e:?}"));
            }
        }
    }

    /// GardenerGhostDialogue's handle.
    fn cof_ghost_talk(&mut self, p: &P, ghost: &P) -> Result<()> {
        let following = self
            .content
            .fenkenstrain
            .ghosts
            .get(&ghost.node())
            .is_some_and(|g| g.target == p.node());
        if following {
            let at = self.cof_location(ghost.node())?;
            if within(at, GHOST_GRAVE, 5) {
                self.api_send_chat(
                    Actor::Npc(ghost),
                    "Here is the place where I met me' maker.",
                    -1,
                )?;
            } else {
                let direction = derive_direction(at, GHOST_GRAVE);
                self.api_send_chat(Actor::Npc(ghost), &format!("Go {direction}, mate"), -1)?;
                self.cof_ghost_move(ghost, p)?;
            }
        } else {
            let file = files::gardener_file::<Live>()?;
            self.cof_open_file(&p.0, file, Some(ghost.clone()))?;
        }
        Ok(())
    }

    /// GardenerGhostNPC's MovementPulse to the player (the module's deviations).
    fn cof_ghost_move(&mut self, ghost: &P, p: &P) -> Result<()> {
        self.familiar_follow(ghost, Some(p)).map_err(bind)
    }

    /// GardenerGhostNPC's handleTickActions own part, for a ghost following a player.
    pub fn creature_of_fenkenstrain_npc_tick(
        &mut self,
        npc: &P,
    ) -> Option<crate::world::npc::Result<()>> {
        let node = npc.node();
        let target = self.content.fenkenstrain.ghosts.get(&node)?.target;
        let result = self.cof_ghost_tick(npc, target);
        Some(
            result
                .map_err(|e| crate::world::npc::Error::Binding(format!("GardenerGhostNPC: {e:?}"))),
        )
    }

    fn cof_ghost_tick(&mut self, npc: &P, target: Node) -> Result<()> {
        let node = npc.node();
        let at = self.cof_location(node)?;
        let there = self.cof_location(target)?;
        // `location.getDistance(target.location) > 10`: the Euclidean distance.
        let (dx, dy) = (f64::from(at[0] - there[0]), f64::from(at[1] - there[1]));
        if (dx * dx + dy * dy).sqrt() > 10.0 {
            self.set_teleport_location_of(node, there)
                .map_err(Error::Binding)?;
        }
        let Some(ghost) = self.content.fenkenstrain.ghosts.get_mut(&node) else {
            return Ok(());
        };
        if ghost.ticks_left > 0 {
            ghost.ticks_left -= 1;
        }
        let five = seconds_to_ticks(5);
        let four = seconds_to_ticks(4);
        if within(at, GHOST_GRAVE, 5) && ghost.ticks_left > five {
            ghost.ticks_left = four;
            self.api_send_chat(
                Actor::Npc(npc),
                "Here is the place where I met me' maker.",
                -1,
            )?;
        }
        let spawn = self.cof_spawn(node);
        let ticks_left = self
            .content
            .fenkenstrain
            .ghosts
            .get(&node)
            .map_or(0, |g| g.ticks_left);
        if spawn.is_some_and(|s| !within(s, there, 160)) && ticks_left > five {
            if let Some(g) = self.content.fenkenstrain.ghosts.get_mut(&node) {
                g.ticks_left = four;
            }
            self.api_send_chat(
                Actor::Npc(npc),
                "Fare thee well - oi must return to me' garden.",
                -1,
            )?;
        }
        let ticks_left = self
            .content
            .fenkenstrain
            .ghosts
            .get(&node)
            .map_or(0, |g| g.ticks_left);
        if ticks_left == five {
            self.api_send_chat(
                Actor::Npc(npc),
                "Fare thee well - oi must return to me' garden.",
                -1,
            )?;
        }
        if ticks_left == 0 {
            self.cof_ghost_reset(node)?;
        }
        Ok(())
    }

    fn cof_spawn(&self, node: Node) -> Option<[i32; 3]> {
        self.inner
            .npcs
            .rows
            .get(&node)
            .and_then(|r| r.brain.fields.read().spawn.clone())
            .map(|l| l.coordinates())
    }

    /// The reset when the time runs out: `target = null`, the STANDARD pulse cleared, the spawn teleport.
    fn cof_ghost_reset(&mut self, node: Node) -> Result<()> {
        self.content.fenkenstrain.ghosts.remove(&node);
        self.walk.familiar_follows.retain(|(_, n)| *n != node);
        self.with_walk(|world| world.clear_pulses(node))
            .map_err(bind)?;
        if let Some(spawn) = self.cof_spawn(node) {
            self.set_teleport_location_of(node, spawn)
                .map_err(Error::Binding)?;
        }
        Ok(())
    }

    /// GardenerGhostNPC.startFollowing(player).
    fn cof_start_following_ghost(&mut self, ghost: &P, p: &P) -> Result<()> {
        self.content.fenkenstrain.ghosts.insert(
            ghost.node(),
            Ghost {
                target: p.node(),
                ticks_left: seconds_to_ticks(120),
            },
        );
        self.cof_ghost_move(ghost, p)
    }
}

impl files::Host for Live {
    fn cof_chimney_book(&mut self, player: &NodeHandle) -> Result<()> {
        use crate::world::books;
        // ChimneySweepingOnABudgetBook's CONTENTS: one page set of two pages.
        const LEFT: [(&str, i32); 11] = [
            ("Page 26", 55),
            ("that sometimes a sweep", 56),
            ("may find themselves", 57),
            ("brushless and without the", 58),
            ("funds to purchase the", 59),
            ("one tool that is most", 60),
            ("essential to their trade.", 61),
            ("What is a chimney sweep", 62),
            ("without his or her brush?", 63),
            ("In this kind of situation", 64),
            ("any normal long-handled", 65),
        ];
        const RIGHT: [(&str, i32); 10] = [
            ("brush might be a suitable", 66),
            ("replacement, although", 67),
            ("when attaching extensions", 68),
            ("to the handle make sure", 69),
            ("to use something sturdy", 70),
            ("like wire, otherwise a", 71),
            ("sweep may find", 72),
            ("themselves losing their", 73),
            ("brush and livelyhood to", 74),
            ("the forces of gravity", 75),
        ];
        let page = |l: &[(&str, i32)]| -> books::Page {
            l.iter()
                .map(|(m, child)| books::BookLine {
                    message: (*m).to_owned(),
                    child: *child,
                })
                .collect()
        };
        let contents = vec![vec![page(&LEFT), page(&RIGHT)]];
        let mut host = super::waterfall_quest::BookHost { live: self };
        books::page_setup(
            &mut host,
            &P(player.clone()),
            files::FANCY_BOOK_3_49,
            files::CHIMNEY_BOOK_TITLE,
            &contents,
            true,
        )
        .map_err(bind)
    }
    fn cof_equipment_contains(&mut self, player: &NodeHandle, id: i32) -> Result<bool> {
        Ok(self.api_amount_in_equipment(player, id)? > 0)
    }
    fn cof_start_following(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        let is_ghost = self.inner.npcs.rows.get(&npc.node()).map(|r| r.id) == Some(GARDENER_GHOST);
        if !is_ghost {
            return Err(Error::Cast);
        }
        self.cof_start_following_ghost(npc, &P(player.clone()))
    }
}

/// `Location.withinDistance(other, dist)`: the same plane and the Euclidean distance at most `dist`.
fn within(a: [i32; 3], b: [i32; 3], dist: i32) -> bool {
    let (dx, dy) = (f64::from(a[0] - b[0]), f64::from(a[1] - b[1]));
    a[2] == b[2] && (dx * dx + dy * dy).sqrt() <= f64::from(dist)
}

/// `location.deriveDirection(other)!!.name.lowercase().replace('_', '-')`: Direction.get of the signs of the deltas.
fn derive_direction(from: [i32; 3], to: [i32; 3]) -> &'static str {
    let dx = (to[0] - from[0]).signum();
    let dy = (to[1] - from[1]).signum();
    match (dx, dy) {
        (-1, 1) => "north-west",
        (0, 1) => "north",
        (1, 1) => "north-east",
        (-1, 0) => "west",
        (1, 0) => "east",
        (-1, -1) => "south-west",
        (0, -1) => "south",
        (1, -1) => "south-east",
        // deriveDirection answers null for the same tile: the `!!` fails (never: not within 5 of the grave).
        _ => "null",
    }
}

fn item_id(node: &super::items::Node) -> Result<i32> {
    match node {
        super::items::Node::Item(i) => Ok(i.read().id()),
        _ => Err(Error::Cast),
    }
}

fn scenery_of(node: &super::items::Node) -> Result<doors::Handle> {
    match node {
        super::items::Node::Scenery(o) => Ok(o.clone()),
        _ => Err(Error::Null),
    }
}

fn ground_of(node: &super::items::Node) -> Result<crate::world::ground_item::Handle> {
    match node {
        super::items::Node::Ground(g) => Ok(g.clone()),
        _ => Err(Error::Null),
    }
}
