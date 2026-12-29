//! Waterfall Quest in the live world (docs/waterfall-quest.md, "The live
//! binding"): the quest's InteractionListener lambdas and destination
//! overrides (`WaterfallListeners`), Hudon's talk-to, the scripts Golrie's
//! file queues (`GolrieDialogueFile`'s `afterClose` bodies, through
//! [`golrie_dialogue::Host`]) and the Book on Baxtorian's read
//! (`BaxtorianBook`), written over the live world's services with the
//! original's messages, ids, checks and their order. No corpus checks them;
//! the scenario `tests/live_quests/waterfall_quest.toml` walks them. Named
//! deviations:
//!
//! - `removeScenery(Scenery(ROPE_1998, loc, 10, 0))` (a new object, never in
//!   the world) removes the rope the world holds at that tile (what
//!   SceneryBuilder.remove finds there); the rope bridge's ropes and river
//!   tile are cleared at once when their thrower logs out mid-crossing (the
//!   original leaves them in the world).
//! - The Book on Baxtorian opens on its first page set (`openBook`'s page 0,
//!   `pageSetup` with pagination) and sets the stage; its page-turning
//!   buttons (BookInterface's component listener and the stored
//!   `::display` callback) are not ported, and `storeBookInHouse` (POH
//!   storage) answers false.
//!
//! Not ported (refused by name): `MithrilSeedsListener` (planting the
//! reward's mithril seeds).
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::scripts::Strength;
use crate::world::{
    books,
    content::{
        self, Actor, ApiContainer, ItemArg, Services,
        kandarin::{
            golrie_dialogue::{self, GolrieDialogueFile, GolrieScript},
            hudon_dialogue_file::{self, HudonDialogueFile},
            waterfall_quest as q,
        },
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, NodeHandle, Result},
    dialogue_dsl::{Dialogue, labeller},
    doors::{self, Location},
    entity_regions::Select,
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn serr(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("Waterfall Quest: {e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const LISTENERS_CLASS: &str = "content.region.kandarin.quest.waterfall.WaterfallListeners";
pub const BOOK_CLASS: &str = "content.region.kandarin.quest.waterfall.BaxtorianBook";
pub const SEEDS_CLASS: &str = "content.region.kandarin.quest.waterfall.MithrilSeedsListener";
const LABEL: &str = "content.region.kandarin.quest.waterfall";
const QUEST: &str = "WATERFALL_QUEST";

/// `ATTRIBUTE_RUNES`.
const ATTRIBUTE_RUNES: &str = "waterfall:runes-placed";

// Locations.
const ISLAND_AFTER_RAFT: [i32; 3] = [2512, 3481, 0];
const ISLAND_BEFORE_ROCK: [i32; 3] = [2512, 3476, 0];
const SWIMMING_GOAL: [i32; 3] = [2512, 3471, 0];
const IN_FRONT_OF_ROCK: [i32; 3] = [2512, 3470, 0];
const ROCK: [i32; 3] = [2512, 3468, 0];
const WATERFALL_LEDGE: [i32; 3] = [2511, 3463, 0];
const DOWNSTREAM: [i32; 3] = [2527, 3413, 0];
const TOP_OF_STAIRS: [i32; 3] = [2518, 3431, 1];
const INSIDE_TOMB: [i32; 3] = [2555, 9844, 0];
const IN_WATERFALL_CAVE: [i32; 3] = [2575, 9861, 0];
const DOOR_SOUTH: [i32; 3] = [2568, 9893, 0];
const DOOR_NORTH: [i32; 3] = [2566, 9901, 0];
const DOOR_CHAMBER: [i32; 3] = [2604, 9900, 0];
const BEFORE_FLOODED_STATUE: [i32; 3] = [2539, 9914, 0];
const BEFORE_FINAL_STATUE: [i32; 3] = [2603, 9914, 0];
const ROPE_Y_SPAN: [i32; 7] = [3469, 3470, 3471, 3472, 3473, 3474, 3475];
const PEDESTALS: [[i32; 3]; 6] = [
    [2562, 9914, 0],
    [2562, 9912, 0],
    [2562, 9910, 0],
    [2569, 9914, 0],
    [2569, 9912, 0],
    [2569, 9910, 0],
];
const PUZZLE_RUNES: [i32; 3] = [555, 556, 557];
const ANY_RUNES: [i32; 20] = [
    554, 555, 556, 557, 558, 559, 560, 561, 562, 563, 564, 565, 566, 9075, 4694, 4695, 4696, 4697,
    4698, 4699,
];

// Scenery.
const LOG_RAFT: i32 = 1987;
const ROCK_1996: i32 = 1996;
const ROCK_1997: i32 = 1997;
const RIVER: i32 = 10283;
const ROPE_1998: i32 = 1998;
const DEAD_TREE: i32 = 2020;
const BARREL: i32 = 2022;
const STAIRCASE: i32 = 1738;
const BOOKCASES: [i32; 2] = [380, 381];
const BOOKCASE: i32 = 1989;
const CRATE_KEY: i32 = 1990;
const GNOME_DOOR: i32 = 1991;
const TOMBSTONE: i32 = 1992;
const CLOSED_CHEST: i32 = 33046;
const OPEN_CHEST: i32 = 33047;
const TOMB: i32 = 33066;
const LEDGE: i32 = 37247;
const CAVE_EXIT: i32 = 32711;
const CAVE_CRATE: i32 = 1999;
const INNER_DOOR: i32 = 2002;
const PILLAR: i32 = 2004;
const STATUE: i32 = 2006;
const CHALICE: i32 = 2014;
// Items.
const ROPE: i32 = 954;

/// A WaterfallListeners (or BaxtorianBook, MithrilSeedsListener) lambda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Hudon,
    Raft,
    Swim,
    RopeOnRock,
    TreeClimb,
    RopeOnTree,
    Barrel,
    Stairs,
    WrongBookcase,
    Bookcase,
    KeyCrate,
    GnomeDoor,
    GnomeDoorKey,
    TombstoneRead,
    TombstonePebble,
    ChestOpen,
    ChestSearch,
    ChestClose,
    Tomb,
    Ledge,
    CaveExit,
    CaveCrate,
    InnerDoor,
    InnerDoorKey,
    Pillar,
    Statue,
    ChaliceTake,
    ChaliceUrn,
    /// BaxtorianBook's "read".
    Book,
    /// MithrilSeedsListener's "plant" (not ported: refused by name).
    Seeds,
}

/// A registered lambda (the registry's value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaterfallLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for WaterfallLambda {}

/// A `setDest` override's fixed location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaterfallDest(pub [i32; 3]);
impl crate::world::component_objects::NativeObject for WaterfallDest {}

/// A Waterfall Quest script on a player's queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Raft,
    Swim,
    Rope,
    TreeRope,
    Barrel,
    WrongBookcase,
    KeyCrate,
    /// The gnome cave's gate after the key: the gate's location.
    GnomeGate([i32; 3]),
    Tombstone,
    PebbleNothing,
    PebbleEnter,
    Coffin,
    Ledge,
    CaveCrate,
    /// A rune's puff of smoke on the pedestal at the location.
    RuneSmoke([i32; 3]),
    StatueRocks,
    StatueRise,
    Flood,
    Treasure,
    /// GolrieDialogueFile's `afterClose` scripts.
    Golrie(GolrieScript),
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct WaterfallWorld {
    /// The player (node) whose rope crossing holds the ropes in the river.
    pub rope_owner: Option<usize>,
}

impl golrie_dialogue::Host for Live {
    fn golrie_queue_script(&mut self, player: &NodeHandle, script: GolrieScript) -> Result<()> {
        let p = self.wf_player(player)?;
        self.wf_queue(&p, Script::Golrie(script), script.delay(), Strength::Normal)
    }
}

/// BookInterface's services for the Book on Baxtorian's first page.
struct BookHost<'a> {
    live: &'a mut Live,
}
fn berr(e: impl std::fmt::Debug) -> books::Error {
    books::Error::Binding(format!("{e:?}"))
}
impl books::Host for BookHost<'_> {
    type Node = P;
    fn close_interface(&mut self, player: &P) -> books::Result<bool> {
        self.live.api_close_interface(&player.0).map_err(berr)?;
        Ok(true)
    }
    fn open_interface(&mut self, player: &P, id: i32) -> books::Result<()> {
        self.live.api_open_interface(&player.0, id).map_err(berr)
    }
    fn get_attribute(&mut self, player: &P, key: &str) -> books::Result<Option<AttributeValue>> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        Ok(attributes.get(key))
    }
    fn set_attribute(&mut self, player: &P, key: &str, value: AttributeValue) -> books::Result<()> {
        self.live
            .inner
            .canonical(player)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn send_string(&mut self, player: &P, text: &str, iface: i32, child: i32) -> books::Result<()> {
        self.live
            .inner
            .text(player, text, iface, child)
            .map_err(berr)
    }
    fn send_interface_config(
        &mut self,
        player: &P,
        iface: i32,
        child: i32,
        hidden: bool,
    ) -> books::Result<()> {
        d::Host::send_interface_config(&mut *self.live, player.clone(), iface, child, hidden)
            .map_err(berr)
    }
    fn send_model_on_interface(
        &mut self,
        _: &P,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) -> books::Result<()> {
        Err(books::Error::Binding(
            "not ported in the live world: a model on the Book on Baxtorian".into(),
        ))
    }
    fn send_angle_on_interface(
        &mut self,
        _: &P,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) -> books::Result<()> {
        Err(books::Error::Binding(
            "not ported in the live world: a model on the Book on Baxtorian".into(),
        ))
    }
    fn send_item_on_interface(
        &mut self,
        _: &P,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) -> books::Result<()> {
        Err(books::Error::Binding(
            "not ported in the live world: an item on the Book on Baxtorian".into(),
        ))
    }
    fn store_book_in_house(&mut self, _: &P, _: &P) -> books::Result<bool> {
        Ok(false)
    }
    fn settings_name(&mut self) -> books::Result<Option<String>> {
        Ok(None)
    }
    fn server_name(&mut self) -> books::Result<String> {
        Ok(String::new())
    }
    fn book_tables(&mut self) -> &mut books::Tables {
        &mut self.live.content.waterfall_books
    }
}

/// The Book on Baxtorian's first page set (`CONTENTS[0]`) and its title.
const BOOK_TITLE: &str = "Book on Baxtorian";
const BOOK_FIRST: [[&str; 11]; 2] = [
    [
        "<col=8A0808>The missing relics",
        "",
        "Many artefacts of elven",
        "history were lost after the",
        "fourth age, following the",
        "departure of the elven",
        "colonies from these lands.",
        "The greatest loss to our",
        "collections of elf history",
        "were the hidden treasures",
        "of Baxtorian. Some",
    ],
    [
        "believe these treasures",
        "are still unclaimed, but it",
        "is more commonly",
        "believed that dwarf miners",
        "recovered the treasure",
        "early in the 5th Age.",
        "",
        "Another great loss was",
        "Glarial's pebble, a key",
        "which allowed her family",
        "to visit her tomb.",
    ],
];
/// The book's page-set count (`CONTENTS.size`), for its pagination.
const BOOK_SETS: usize = 5;

impl Live {
    fn wf_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }

    /// The listeners of the scanned classes.
    pub fn install_waterfall_quest(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, l: Lambda| {
            Function::new(kind, LISTENERS_CLASS, WaterfallLambda(l))
        };
        let s = |e: listeners::Error| format!("{e:?}");
        let scenery = listeners::Kind::Scenery.ordinal();
        let npc = listeners::Kind::Npc.ordinal();
        let item = listeners::Kind::Item.ordinal();
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(FunctionKind::On, l))
                .map_err(s)
        };
        let use_with = |used: i32, with: &[i32], l: Lambda| {
            registry
                .add_use_ids(scenery, used, with, f(FunctionKind::UseWith, l))
                .map_err(s)
        };
        if scanned.contains(&LISTENERS_CLASS) {
            on(
                &[hudon_dialogue_file::HUDON],
                npc,
                &["talk-to"],
                Lambda::Hudon,
            )?;
            on(&[LOG_RAFT], scenery, &["board"], Lambda::Raft)?;
            on(
                &[ROCK_1996, ROCK_1997, RIVER],
                scenery,
                &["swim to", "swim"],
                Lambda::Swim,
            )?;
            use_with(ROPE, &[ROCK_1996, ROCK_1997], Lambda::RopeOnRock)?;
            on(&[DEAD_TREE], scenery, &["climb"], Lambda::TreeClimb)?;
            use_with(ROPE, &[DEAD_TREE], Lambda::RopeOnTree)?;
            on(&[BARREL], scenery, &["get in"], Lambda::Barrel)?;
            on(&[STAIRCASE], scenery, &["climb-up"], Lambda::Stairs)?;
            on(&BOOKCASES, scenery, &["search"], Lambda::WrongBookcase)?;
            on(&[BOOKCASE], scenery, &["search"], Lambda::Bookcase)?;
            on(&[CRATE_KEY], scenery, &["search"], Lambda::KeyCrate)?;
            on(&[GNOME_DOOR], scenery, &["open"], Lambda::GnomeDoor)?;
            use_with(q::A_KEY, &[GNOME_DOOR], Lambda::GnomeDoorKey)?;
            on(&[TOMBSTONE], scenery, &["read"], Lambda::TombstoneRead)?;
            use_with(q::GLARIALS_PEBBLE, &[TOMBSTONE], Lambda::TombstonePebble)?;
            on(&[CLOSED_CHEST], scenery, &["open"], Lambda::ChestOpen)?;
            on(&[OPEN_CHEST], scenery, &["search"], Lambda::ChestSearch)?;
            on(&[OPEN_CHEST], scenery, &["close"], Lambda::ChestClose)?;
            on(&[TOMB], scenery, &["search"], Lambda::Tomb)?;
            on(&[LEDGE], scenery, &["open"], Lambda::Ledge)?;
            on(&[CAVE_EXIT], scenery, &["open"], Lambda::CaveExit)?;
            on(&[CAVE_CRATE], scenery, &["search"], Lambda::CaveCrate)?;
            on(&[INNER_DOOR], scenery, &["open"], Lambda::InnerDoor)?;
            use_with(q::A_KEY_CAVE, &[INNER_DOOR], Lambda::InnerDoorKey)?;
            for rune in PUZZLE_RUNES {
                use_with(rune, &[PILLAR], Lambda::Pillar)?;
            }
            use_with(q::GLARIALS_AMULET, &[STATUE], Lambda::Statue)?;
            on(&[CHALICE], scenery, &["take treasure"], Lambda::ChaliceTake)?;
            use_with(q::GLARIALS_URN, &[CHALICE], Lambda::ChaliceUrn)?;
            // defineDestinationOverrides.
            let dest = |at: [i32; 3]| {
                Function::new(
                    FunctionKind::Destination,
                    LISTENERS_CLASS,
                    WaterfallDest(at),
                )
            };
            registry
                .add_destination(npc, hudon_dialogue_file::HUDON, dest(ISLAND_AFTER_RAFT))
                .map_err(s)?;
            registry
                .add_destinations(
                    &casing,
                    scenery,
                    Some(&[ROCK_1996, ROCK_1997]),
                    &opts(&["swim to", "use"]),
                    dest(ISLAND_BEFORE_ROCK),
                )
                .map_err(s)?;
        }
        if scanned.contains(&BOOK_CLASS) {
            let f = Function::new(FunctionKind::On, BOOK_CLASS, WaterfallLambda(Lambda::Book));
            registry
                .add_ids(&casing, &[q::BOOK_ON_BAXTORIAN], item, &opts(&["read"]), f)
                .map_err(s)?;
        }
        if scanned.contains(&SEEDS_CLASS) {
            let f = Function::new(
                FunctionKind::On,
                SEEDS_CLASS,
                WaterfallLambda(Lambda::Seeds),
            );
            registry
                .add_ids(&casing, &[q::MITHRIL_SEEDS], item, &opts(&["plant"]), f)
                .map_err(s)?;
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn waterfall_quest_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Waterfall Quest: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.wf_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Waterfall Quest {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn waterfall_quest_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Waterfall Quest: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.wf_use(lambda, &p, used, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Waterfall Quest {lambda:?}: {e:?}"))
    }

    /// A player left the world: a rope crossing they hold is cleared from
    /// the river (the ropes, the river tile, the rock's form).
    pub fn waterfall_quest_logout(&mut self, node: usize) {
        if self.content.waterfall_quest.rope_owner != Some(node) {
            return;
        }
        self.content.waterfall_quest.rope_owner = None;
        for y in ROPE_Y_SPAN {
            let _ = self.wf_remove_at([ROCK[0], y, 0], ROPE_1998);
        }
        let _ = self.wf_remove_at([ROCK[0], ROPE_Y_SPAN[6], 0], RIVER);
        if let Ok(Some(rock)) = ListenerHost::get_scenery(self, ROCK) {
            if rock.read().id == ROCK_1997 {
                let _ = ListenerHost::replace_scenery(self, &rock, ROCK_1996, -1, None);
            }
        }
    }

    // The services, as ContentAPI names them.

    fn wf_msg(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }
    fn wf_quest(&mut self, p: &P, call: QuestCall) -> Result<i32> {
        quest_value(self, &p.0, QUEST, call)
    }
    fn wf_stage(&mut self, p: &P) -> Result<i32> {
        self.wf_quest(p, QuestCall::ApiStage)
    }
    fn wf_complete(&mut self, p: &P) -> Result<bool> {
        Ok(self.wf_quest(p, QuestCall::ApiIsComplete)? != 0)
    }
    fn wf_location(&mut self, e: &P) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node()).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }
    fn wf_animate(&mut self, p: &P, animation: i32) -> Result<()> {
        let animator = self.inner.canonical(p).animator.clone();
        animator
            .animate(
                &mut self.walk.animations,
                Some(crate::world::animation::Animation::new(animation)),
                None,
            )
            .map(|_| ())
            .map_err(bind)
    }
    fn wf_lock(&mut self, p: &P, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&p.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map(|_| ())
            .map_err(bind)
    }
    /// `teleport(entity, loc)`: INSTANT, `setTeleportLocation`.
    fn wf_tele(&mut self, p: &P, at: [i32; 3]) -> Result<()> {
        self.set_teleport_location_of(p.node(), at).map_err(bind)
    }
    fn wf_graphics(&mut self, id: i32, height: i32, at: [i32; 3]) -> Result<()> {
        self.send_graphics_at([id, height, 0], at).map_err(bind)
    }
    /// `impact(entity, amount, NORMAL)`: manualHit, then the hurt sound.
    fn wf_impact(&mut self, p: &P, amount: i32) -> Result<()> {
        crate::world::combat_pulse::impact::manual_hit(
            self,
            p,
            Some(p),
            amount,
            Some(crate::world::combat_pulse::HitsplatType::Normal),
        )
        .map_err(bind)?;
        self.content_hurt_audio(p, 0);
        Ok(())
    }
    fn wf_face(&mut self, p: &P, at: [i32; 3]) -> Result<()> {
        let [x, y, z] = at;
        self.inner
            .canonical(p)
            .player
            .masks()
            .face_location(Some(Location::new(x, y, z)))
            .map(|_| ())
            .map_err(bind)
    }
    fn wf_render(&mut self, p: &P, animation: Option<i32>) -> Result<()> {
        // renderAnimation(player, id), or resetRenderAnimation(player).
        let set = match animation {
            Some(id) => super::appearance::set_render(&self.inner, p, id),
            None => super::appearance::set_animations(&self.inner, p)
                .and_then(|_| super::appearance::sync(&self.inner, p)),
        };
        self.inner.drain(p);
        set.map_err(bind)
    }
    /// `AgilityHandler.walk(player, -1, player.location, end, anim, 0.0, null)`.
    fn wf_walk(&mut self, p: &P, end: [i32; 3], animation: Option<i32>) -> Result<()> {
        let start = self.wf_location(p)?;
        let walk = crate::world::agility::Walk {
            course_index: -1,
            start,
            end,
            animation,
            experience: 0.0,
            message: None,
            infinite_run: false,
        };
        self.agility_walk(p, walk).map_err(bind)
    }
    fn wf_scenery(&mut self, at: [i32; 3]) -> Result<Option<doors::Handle>> {
        ListenerHost::get_scenery(self, at)
    }
    fn wf_replace(&mut self, at: [i32; 3], with: i32) -> Result<()> {
        let object = self.wf_scenery(at)?.ok_or(Error::Null)?;
        ListenerHost::replace_scenery(self, &object, with, -1, None)
    }
    /// `addScenery(Scenery(id, loc, type, rotation))`: SceneryBuilder.add.
    fn wf_add(&mut self, id: i32, at: [i32; 3], ty: i32, rotation: i32) -> Result<()> {
        let [x, y, z] = at;
        let walk = &mut self.walk;
        let object = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            Location::new(x, y, z),
            ty,
            rotation,
            false,
        )
        .map_err(bind)?;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::add(&mut world, Some(&object), -1, None).map_err(bind)?;
        Ok(())
    }
    /// SceneryBuilder.remove of the object of the id the world holds at the
    /// tile (see the module's deviations).
    fn wf_remove_at(&mut self, at: [i32; 3], id: i32) -> Result<()> {
        let Some(object) = self.wf_scenery(at)? else {
            return Ok(());
        };
        if object.read().id != id {
            return Ok(());
        }
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        crate::world::scenery::remove(&mut world, Some(&object))
            .map(|_| ())
            .map_err(bind)
    }
    fn wf_door(&mut self, p: &P, door: &doors::Handle) -> Result<bool> {
        ListenerHost::handle_autowalk_door(self, &p.0, Some(door))
    }
    fn wf_scenery_of(node: &super::items::Node) -> Result<doors::Handle> {
        match node {
            super::items::Node::Scenery(o) => Ok(o.clone()),
            _ => Err(Error::Null),
        }
    }
    /// `queueScript(player, delay, strength) { ... }`.
    fn wf_queue(&mut self, p: &P, script: Script, delay: i32, strength: Strength) -> Result<()> {
        let body = super::scripts::Queued::Waterfall(script);
        let function = Function::new(FunctionKind::Void, LABEL, body);
        self.script_call(
            p,
            super::scripts::ScriptCall::Queue(function, delay, strength, false),
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn wf_stop(&mut self, p: &P) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Stop)
    }
    fn wf_delay(&mut self, p: &P, ticks: i32) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Delay(ticks))
    }
    fn wf_keep(&mut self, p: &P) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::KeepRunning)
    }
    /// ContentAPI `findLocalNPC(entity, id)`: the first of the id among the
    /// NPCs within RENDERING distance (15).
    fn wf_find_local_npc(&mut self, p: &P, id: i32) -> Result<Option<P>> {
        let [x, y, z] = self.wf_location(p)?;
        for npc in self
            .local(Location::new(x, y, z), 15, Select::Npcs)
            .map_err(bind)?
        {
            if self.inner.npcs.rows.get(&npc.node).map(|r| r.id) == Some(id) {
                return Ok(Some(P(npc)));
            }
        }
        Ok(None)
    }
    /// `Repository.findNPC(id)`: the first active NPC of the id.
    fn wf_find_npc(&mut self, id: i32) -> Result<Option<P>> {
        let node = self
            .inner
            .npcs
            .rows
            .iter()
            .find(|(_, row)| row.id == id && row.active)
            .map(|(node, _)| *node);
        match node {
            None => Ok(None),
            Some(node) => self
                .inner
                .state
                .retain_node(node)
                .map(|h| Some(P(h)))
                .map_err(bind),
        }
    }
    /// `DialogueLabeller.open(player, GolrieDialogueFile(start), npc)`.
    fn wf_golrie(&mut self, p: &P, start: &str, npc: &P) -> Result<()> {
        let file = labeller::file(GolrieDialogueFile {
            start: Some(start.to_owned()),
        });
        labeller::open(self, &p.0, &Dialogue::File(file), npc)
    }
    fn wf_runes(&mut self, p: &P) -> Result<i32> {
        match self
            .inner
            .canonical(p)
            .player
            .attributes()
            .get(ATTRIBUTE_RUNES)
        {
            None => Ok(0),
            Some(AttributeValue::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn wf_set_runes(&mut self, p: &P, value: Option<i32>) {
        let attributes = self.inner.canonical(p).player.attributes();
        match value {
            Some(v) => attributes.set_value(ATTRIBUTE_RUNES, Some(AttributeValue::Int(v))),
            None => {
                attributes.remove(ATTRIBUTE_RUNES);
            }
        }
    }
    fn wf_in_inventory(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api_in_inventory(&p.0, id, 1)
    }
    fn wf_in_equipment_or_inventory(&mut self, p: &P, id: i32) -> Result<bool> {
        Ok(self.api_in_inventory(&p.0, id, 1)? || self.api_in_equipment(&p.0, id, 1)?)
    }
    fn wf_remove(&mut self, p: &P, id: i32) -> Result<bool> {
        self.api_remove_item(&p.0, ItemArg::Id(id), ApiContainer::Inventory)
    }

    fn wf_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::Hudon => {
                let super::items::Node::Npc(npc) = node else {
                    return Err(Error::Cast);
                };
                self.wf_msg(p, "Hudon is refusing to leave the waterfall")?;
                let file = labeller::file(HudonDialogueFile);
                labeller::open(self, &p.0, &Dialogue::File(file), &P(npc.clone()))?;
                Ok(true)
            }
            Lambda::Raft => {
                if self.wf_stage(p)? >= 10 {
                    self.wf_lock(p, 8)?;
                    self.wf_queue(p, Script::Raft, 2, Strength::Strong)?;
                } else {
                    self.content_send_dialogue(p, "You have no reason to board this raft.")?;
                }
                Ok(true)
            }
            Lambda::Swim => {
                self.wf_msg(
                    p,
                    "It looks like a long distance, but you swim out into the water.",
                )?;
                let at = self.wf_location(p)?;
                self.wf_graphics(68, 0, at)?;
                self.wf_walk(p, SWIMMING_GOAL, Some(164))?;
                self.wf_lock(p, 6)?;
                self.wf_queue(p, Script::Swim, 3, Strength::Soft)?;
                Ok(true)
            }
            Lambda::TreeClimb => {
                self.wf_msg(p, "You slip and tumble over the water fall.")?;
                self.api_send_chat(Actor::Player(&p.0), "Ouch!", -1)?;
                self.wf_tele(p, DOWNSTREAM)?;
                self.wf_face(p, [DOWNSTREAM[0], DOWNSTREAM[1] + 1, 0])?;
                self.wf_impact(p, 8)?;
                Ok(true)
            }
            Lambda::Barrel => {
                self.wf_msg(p, "You get in the barrel and start rocking.")?;
                self.wf_queue(p, Script::Barrel, 1, Strength::Strong)?;
                Ok(true)
            }
            Lambda::Stairs => {
                let [x, y, z] = self.wf_location(p)?;
                let [tx, ty, tz] = TOP_OF_STAIRS;
                // withinDistance(top.transform(0, 0, -1), 5): the same plane
                // and both deltas within 5.
                if z == tz - 1 && (x - tx).abs() <= 5 && (y - ty).abs() <= 5 {
                    self.wf_tele(p, TOP_OF_STAIRS)?;
                } else {
                    let stairs = Self::wf_scenery_of(node)?;
                    let climbed = crate::world::global_handlers::climb::climb_ladder(
                        &mut super::global::GHost { live: self },
                        &super::global::GNode::Entity(p.clone()),
                        Some(&super::global::GNode::Scenery(stairs)),
                        Some("climb-up"),
                    );
                    self.inner.drain(p);
                    climbed.map_err(bind)?;
                }
                Ok(true)
            }
            Lambda::WrongBookcase => {
                self.wf_msg(p, "You search the books...")?;
                self.wf_queue(p, Script::WrongBookcase, 2, Strength::Normal)?;
                Ok(true)
            }
            Lambda::Bookcase => {
                if self.wf_in_inventory(p, q::BOOK_ON_BAXTORIAN)? || self.wf_stage(p)? != 20 {
                    self.wf_msg(p, "You search the bookcase and find nothing of interest.")?;
                } else {
                    self.wf_msg(p, "You search the bookcase...")?;
                    self.wf_msg(p, "You find a book named 'Book on Baxtorian'")?;
                    self.api_add_item_or_drop(&p.0, q::BOOK_ON_BAXTORIAN, 1)?;
                }
                Ok(true)
            }
            Lambda::KeyCrate => {
                if self.wf_in_inventory(p, q::A_KEY)? || self.wf_stage(p)? < 30 {
                    self.wf_msg(p, "You search the crate and find nothing.")?;
                } else {
                    self.wf_msg(p, "You search the crate...")?;
                    self.wf_queue(p, Script::KeyCrate, 2, Strength::Weak)?;
                }
                Ok(true)
            }
            Lambda::GnomeDoor => {
                let door = Self::wf_scenery_of(node)?;
                let door_y = door.read().location.coordinates()[1];
                if self.wf_location(p)?[1] > door_y {
                    self.wf_msg(p, "You open the gate and walk through.")?;
                    self.wf_door(p, &door)?;
                    return Ok(true);
                }
                self.wf_msg(p, "The gate is locked.")?;
                let start = if self.wf_stage(p)? >= 30 {
                    "door_on_quest"
                } else {
                    "door_no_business_here"
                };
                let Some(golrie) = self.wf_find_local_npc(p, golrie_dialogue::GOLRIE)? else {
                    return Ok(true);
                };
                self.wf_golrie(p, start, &golrie)?;
                Ok(true)
            }
            Lambda::TombstoneRead => {
                self.wf_lock(p, 16)?;
                self.wf_queue(p, Script::Tombstone, 1, Strength::Normal)?;
                Ok(true)
            }
            Lambda::ChestOpen => {
                self.wf_animate(p, 536)?;
                let chest = Self::wf_scenery_of(node)?;
                ListenerHost::replace_scenery(self, &chest, OPEN_CHEST, -1, None)?;
                Ok(true)
            }
            Lambda::ChestSearch => {
                if self.wf_stage(p)? >= 30 {
                    if self.wf_in_equipment_or_inventory(p, q::GLARIALS_AMULET)? {
                        self.wf_msg(p, "You search the chest and find nothing.")?;
                    } else {
                        self.wf_msg(p, "You search the chest and find a small amulet.")?;
                        self.api_add_item_or_drop(&p.0, q::GLARIALS_AMULET, 1)?;
                    }
                }
                Ok(true)
            }
            Lambda::ChestClose => {
                self.wf_animate(p, 535)?;
                let chest = Self::wf_scenery_of(node)?;
                ListenerHost::replace_scenery(self, &chest, CLOSED_CHEST, -1, None)?;
                Ok(true)
            }
            Lambda::Tomb => {
                if self.wf_stage(p)? >= 30 {
                    if self.wf_in_inventory(p, q::GLARIALS_URN)? {
                        self.wf_msg(p, "You search the coffin and find nothing.")?;
                    } else {
                        self.wf_msg(p, "You search the coffin")?;
                        self.wf_queue(p, Script::Coffin, 2, Strength::Weak)?;
                    }
                }
                Ok(true)
            }
            Lambda::Ledge => {
                self.wf_msg(p, "The door begins to open.")?;
                self.wf_queue(p, Script::Ledge, 2, Strength::Strong)?;
                Ok(true)
            }
            Lambda::CaveExit => {
                self.wf_tele(p, WATERFALL_LEDGE)?;
                Ok(true)
            }
            Lambda::CaveCrate => {
                if self.api_in_inventory(&p.0, q::A_KEY_CAVE, 1)? || self.wf_stage(p)? < 30 {
                    self.wf_msg(p, "You search the crate and find nothing.")?;
                } else {
                    self.wf_msg(p, "You search the crate")?;
                    self.wf_queue(p, Script::CaveCrate, 2, Strength::Weak)?;
                }
                Ok(true)
            }
            Lambda::InnerDoor => {
                let door = Self::wf_scenery_of(node)?;
                let at = door.read().location.coordinates();
                if at == DOOR_SOUTH || at == DOOR_NORTH {
                    let [x, y, z] = DOOR_NORTH;
                    if self.wf_location(p)? != [x, y + 1, z] {
                        self.wf_msg(p, "The door is locked.")?;
                    } else {
                        self.wf_door(p, &door)?;
                    }
                } else if at == DOOR_CHAMBER {
                    self.wf_tele(p, DOOR_NORTH)?;
                    self.wf_set_runes(p, None);
                } else {
                    return Ok(false);
                }
                Ok(true)
            }
            Lambda::ChaliceTake => {
                if !self.wf_complete(p)? {
                    self.wf_msg(p, "You hear the gushing of water.")?;
                    self.wf_set_runes(p, None);
                    self.wf_lock(p, 18)?;
                    self.wf_queue(p, Script::Flood, 2, Strength::Soft)?;
                } else {
                    self.wf_msg(p, "The chalice only contains some old ashes.")?;
                }
                Ok(true)
            }
            Lambda::Book => {
                self.wf_msg(p, "The book is old with many pages missing.")?;
                self.wf_msg(p, "A few are translated from elven into common tongue.")?;
                self.wf_read_book(p)?;
                Ok(true)
            }
            Lambda::Seeds => Err(content::refused(
                "MithrilSeedsListener (planting the mithril seeds)",
            )),
            _ => Err(Error::Binding(format!("{lambda:?} is a use-with lambda"))),
        }
    }

    /// BookInterface.openBook(player, FANCY_BOOK_3_49, ::display): the
    /// interface closed, page 0 stored, the book opened, then display's
    /// pageSetup and the stage.
    fn wf_read_book(&mut self, p: &P) -> Result<()> {
        let contents: Vec<books::PageSet> = (0..BOOK_SETS)
            .map(|i| {
                let pages: &[[&str; 11]] = if i == 0 { &BOOK_FIRST } else { &[] };
                pages
                    .iter()
                    .map(|page| {
                        page.iter()
                            .zip(55..)
                            .map(|(m, child)| books::BookLine {
                                message: (*m).to_owned(),
                                child,
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        {
            let mut host = BookHost { live: self };
            books::Host::close_interface(&mut host, p).map_err(bind)?;
            books::Host::set_attribute(
                &mut host,
                p,
                books::CURRENT_PAGE_ATTRIBUTE,
                AttributeValue::Int(0),
            )
            .map_err(bind)?;
            books::Host::open_interface(&mut host, p, books::FANCY_BOOK_3_49).map_err(bind)?;
            books::page_setup(
                &mut host,
                p,
                books::FANCY_BOOK_3_49,
                BOOK_TITLE,
                &contents,
                true,
            )
            .map_err(bind)?;
        }
        if self.wf_stage(p)? == 20 {
            self.wf_quest(p, QuestCall::ApiSetStage(30))?;
        }
        Ok(())
    }

    fn wf_use(
        &mut self,
        lambda: Lambda,
        p: &P,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> Result<bool> {
        match lambda {
            Lambda::RopeOnRock => {
                self.wf_animate(p, 774)?;
                self.wf_graphics(67, 0, [ROCK[0], ROPE_Y_SPAN[3], 0])?;
                self.wf_lock(p, 9)?;
                self.wf_queue(p, Script::Rope, 1, Strength::Soft)?;
                Ok(true)
            }
            Lambda::RopeOnTree => {
                self.wf_msg(p, "You tie the rope to the tree")?;
                self.wf_queue(p, Script::TreeRope, 1, Strength::Strong)?;
                Ok(true)
            }
            Lambda::GnomeDoorKey => {
                let at = Self::wf_scenery_of(with)?.read().location.coordinates();
                self.wf_msg(p, "The key fits the gate.")?;
                self.wf_lock(p, 3)?;
                self.wf_queue(p, Script::GnomeGate(at), 3, Strength::Strong)?;
                Ok(true)
            }
            Lambda::TombstonePebble => {
                let entrana =
                    super::items::runecrafting::can_enter_entrana(self, p).map_err(bind)?;
                let runes = self.wf_any_in_inventory(p, &ANY_RUNES)?;
                self.wf_msg(p, "You place the pebble in the gravestone's small indent.")?;
                self.wf_msg(p, "It fits perfectly.")?;
                if !entrana || runes {
                    self.wf_lock(p, 3)?;
                    self.wf_queue(p, Script::PebbleNothing, 3, Strength::Normal)?;
                } else {
                    self.wf_lock(p, 10)?;
                    self.wf_queue(p, Script::PebbleEnter, 3, Strength::Normal)?;
                }
                Ok(true)
            }
            Lambda::InnerDoorKey => {
                let door = Self::wf_scenery_of(with)?;
                let [x, y, z] = DOOR_CHAMBER;
                let in_chamber = [x, y + 1, z];
                self.wf_msg(p, "You open the door and walk through.")?;
                let at = self.wf_location(p)?;
                if at == in_chamber {
                    self.wf_tele(p, DOOR_NORTH)?;
                    self.wf_set_runes(p, None);
                    return Ok(true);
                }
                if self.wf_complete(p)? && at == DOOR_NORTH {
                    self.wf_tele(p, in_chamber)?;
                } else {
                    self.wf_door(p, &door)?;
                }
                Ok(true)
            }
            Lambda::Pillar => {
                let at = Self::wf_scenery_of(with)?.read().location.coordinates();
                let rune = match used {
                    super::items::Node::Item(i) => i.read().id(),
                    _ => return Err(Error::Cast),
                };
                let Some(p_index) = PEDESTALS.iter().position(|l| *l == at) else {
                    return Ok(false);
                };
                let r_index = PUZZLE_RUNES
                    .iter()
                    .position(|r| *r == rune)
                    .ok_or(Error::Index)?;
                let active = (p_index * PUZZLE_RUNES.len() + r_index) as u32;
                let state = self.wf_runes(p)?;
                if state & (1 << active) == 0 {
                    if self.wf_remove(p, rune)? {
                        self.wf_msg(p, "You place the rune on the stand.")?;
                        self.wf_lock(p, 1)?;
                        self.wf_queue(p, Script::RuneSmoke(at), 1, Strength::Soft)?;
                        self.wf_set_runes(p, Some(state | (1 << active)));
                    }
                } else {
                    self.wf_msg(p, "Nothing interesting happens.")?;
                }
                Ok(true)
            }
            Lambda::Statue => {
                if self.wf_complete(p)? || self.wf_location(p)? == BEFORE_FINAL_STATUE {
                    return Ok(false);
                }
                if self.wf_runes(p)? != !(-1 << 18) {
                    self.wf_msg(p, "You place the amulet around the neck of the statue.")?;
                    self.wf_lock(p, 4)?;
                    self.wf_queue(p, Script::StatueRocks, 3, Strength::Soft)?;
                    return Ok(true);
                }
                let item = match used {
                    super::items::Node::Item(i) => i.clone(),
                    _ => return Err(Error::Cast),
                };
                if self.api_remove_item(&p.0, ItemArg::Item(&item), ApiContainer::Inventory)? {
                    self.wf_msg(p, "You place the amulet around the neck of the statue.")?;
                    self.wf_lock(p, 5)?;
                    self.wf_queue(p, Script::StatueRise, 2, Strength::Soft)?;
                    return Ok(true);
                }
                Ok(false)
            }
            Lambda::ChaliceUrn => {
                if self.wf_complete(p)? {
                    self.wf_msg(p, "The chalice only contains some old ashes.")?;
                    return Ok(true);
                }
                if self.api_free_slots(&p.0)? < 5 {
                    self.wf_msg(
                        p,
                        "You do not have enough space for the reward, you will need 5 free slots to accept it.",
                    )?;
                    return Ok(true);
                }
                let item = match used {
                    super::items::Node::Item(i) => i.clone(),
                    _ => return Err(Error::Cast),
                };
                if self.api_remove_item(&p.0, ItemArg::Item(&item), ApiContainer::Inventory)? {
                    self.api_add_item_or_drop(&p.0, q::GLARIALS_URN_EMPTY, 1)?;
                    self.wf_msg(p, "You carefully pour the ashes into the chalice")?;
                    self.wf_lock(p, 10)?;
                    self.wf_queue(p, Script::Treasure, 3, Strength::Soft)?;
                }
                Ok(true)
            }
            _ => Err(Error::Binding(format!(
                "{lambda:?} is not a use-with lambda"
            ))),
        }
    }
    fn wf_any_in_inventory(&mut self, p: &P, ids: &[i32]) -> Result<bool> {
        for id in ids {
            if self.wf_in_inventory(p, *id)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// A queued script's body at its stage.
    pub fn waterfall_quest_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let r = self.wf_queued(p, script, stage);
        r.map_err(serr)?
    }

    fn wf_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> Result<crate::scripts::Result<bool>> {
        // Each arm answers the script's return (delayScript, keepRunning or
        // stopExecuting).
        Ok(match script {
            Script::Raft => match stage {
                0 => {
                    self.wf_msg(p, "You board the small raft")?;
                    self.wf_delay(p, 2)
                }
                1 => {
                    self.wf_msg(p, "and push off down stream.")?;
                    self.wf_delay(p, 2)
                }
                2 => {
                    self.wf_msg(p, "The raft is pulled down stream by strong currents.")?;
                    self.wf_delay(p, 2)
                }
                3 => {
                    self.wf_msg(p, "You crash into a small land mound")?;
                    self.wf_tele(p, ISLAND_AFTER_RAFT)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Swim => match stage {
                0 => {
                    self.wf_msg(
                        p,
                        "The current is too strong, you feel yourself being pulled under",
                    )?;
                    self.wf_delay(p, 3)
                }
                1 => {
                    self.wf_msg(p, "You are washed downstream but feel lucky to be alive.")?;
                    self.wf_tele(p, DOWNSTREAM)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Rope => match stage {
                0 => {
                    self.content.waterfall_quest.rope_owner = Some(p.node());
                    self.wf_replace(ROCK, ROCK_1997)?;
                    for y in ROPE_Y_SPAN {
                        let at = [ROCK[0], y, 0];
                        if self.wf_scenery(at)?.map(|o| o.read().id) != Some(ROPE_1998) {
                            self.wf_add(ROPE_1998, at, 10, 0)?;
                        }
                    }
                    self.wf_face(p, ROCK)?;
                    self.wf_render(p, Some(273))?;
                    self.wf_walk(p, IN_FRONT_OF_ROCK, None)?;
                    self.wf_keep(p)
                }
                1..=6 => {
                    let y = ROPE_Y_SPAN[7 - stage as usize];
                    self.wf_remove_at([ROCK[0], y, 0], ROPE_1998)?;
                    let last = [ROCK[0], ROPE_Y_SPAN[6], 0];
                    if stage == 1 && self.wf_scenery(last)?.is_none() {
                        self.wf_add(RIVER, last, 22, 0)?;
                    }
                    self.wf_keep(p)
                }
                7 => {
                    let [x, y, z] = IN_FRONT_OF_ROCK;
                    self.wf_walk(p, [x + 1, y - 1, z], None)?;
                    self.wf_replace(ROCK, ROCK_1996)?;
                    self.wf_remove_at([ROCK[0], ROPE_Y_SPAN[0], 0], ROPE_1998)?;
                    if self.content.waterfall_quest.rope_owner == Some(p.node()) {
                        self.content.waterfall_quest.rope_owner = None;
                    }
                    self.wf_keep(p)
                }
                8 => {
                    self.wf_render(p, None)?;
                    // forceMove(player, player.location, front.transform(1, -2, 0), 0, 30).
                    let from = self.wf_location(p)?;
                    let [x, y, z] = IN_FRONT_OF_ROCK;
                    let to = [x + 1, y - 2, z];
                    self.wf_force_move(p, from, to)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::TreeRope => {
                self.wf_msg(p, "and let your self down on to the ledge.")?;
                self.wf_tele(p, WATERFALL_LEDGE)?;
                self.wf_stop(p)
            }
            Script::Barrel => {
                self.wf_msg(p, "The barrel falls off the ledge.")?;
                self.wf_tele(p, DOWNSTREAM)?;
                self.wf_stop(p)
            }
            Script::WrongBookcase => {
                self.wf_msg(p, "You find nothing of interest to you.")?;
                self.wf_stop(p)
            }
            Script::KeyCrate => {
                self.wf_msg(p, "and find a large key.")?;
                self.api_add_item_or_drop(&p.0, q::A_KEY, 1)?;
                self.wf_stop(p)
            }
            Script::GnomeGate(at) => {
                self.wf_msg(p, "You open the gate and walk through.")?;
                let door = self.wf_scenery(at)?.ok_or(Error::Null)?;
                self.wf_door(p, &door)?;
                self.wf_stop(p)
            }
            Script::Tombstone => {
                const LINES: [(&str, i32); 6] = [
                    ("The grave is covered in elven script.", 2),
                    ("Some of the writing is in common tongue, it reads:", 3),
                    ("Here lies Glarial, wife of Baxtorian,", 3),
                    ("true friend of nature in life and death.", 3),
                    ("May she now rest knowing", 3),
                    ("only visitors with peaceful intent can enter.", 0),
                ];
                match LINES.get(stage as usize) {
                    Some((line, delay)) => {
                        self.wf_msg(p, line)?;
                        if stage == 5 {
                            self.wf_stop(p)
                        } else {
                            self.wf_delay(p, *delay)
                        }
                    }
                    None => self.wf_stop(p),
                }
            }
            Script::PebbleNothing => {
                self.wf_msg(p, "But nothing happens.")?;
                self.wf_stop(p)
            }
            Script::PebbleEnter => match stage {
                0 => {
                    self.wf_msg(p, "You hear a loud creak.")?;
                    self.wf_delay(p, 3)
                }
                1 => {
                    self.wf_msg(p, "The stone slab slides back revealing a ladder down.")?;
                    self.wf_delay(p, 4)
                }
                2 => {
                    self.wf_msg(p, "You climb down to an underground passage.")?;
                    self.with_skills(p, |skills, ctx| skills.set_prayer(0.0, ctx))
                        .map_err(bind)?
                        .map_err(bind)?;
                    self.wf_tele(p, INSIDE_TOMB)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Coffin => match stage {
                0 => {
                    self.wf_msg(p, "Inside you find an urn full of ashes.")?;
                    self.wf_delay(p, 2)
                }
                1 => {
                    self.wf_msg(p, "You take the urn and close the coffin.")?;
                    self.api_add_item_or_drop(&p.0, q::GLARIALS_URN, 1)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Ledge => match stage {
                0 => {
                    if self.wf_in_equipment_or_inventory(p, q::GLARIALS_AMULET)?
                        || self.wf_complete(p)?
                    {
                        self.wf_delay(p, 2)
                    } else {
                        self.wf_msg(p, "The cave floods and washes you away!")?;
                        self.wf_tele(p, DOWNSTREAM)?;
                        self.wf_stop(p)
                    }
                }
                1 => {
                    self.wf_msg(p, "You walk through the door.")?;
                    self.wf_tele(p, IN_WATERFALL_CAVE)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::CaveCrate => {
                self.wf_msg(p, "and find a large key")?;
                self.api_add_item_or_drop(&p.0, q::A_KEY_CAVE, 1)?;
                self.wf_stop(p)
            }
            Script::RuneSmoke(at) => {
                self.wf_msg(p, "The rune stone disappears in a puff of smoke.")?;
                self.wf_graphics(86, 100, at)?;
                self.wf_stop(p)
            }
            Script::StatueRocks => {
                self.wf_msg(p, "Rocks fall from the ceiling and hit you in the head.")?;
                let at = self.wf_location(p)?;
                self.wf_graphics(74, 0, at)?;
                self.wf_impact(p, 20)?;
                self.wf_stop(p)
            }
            Script::StatueRise => match stage {
                0 => {
                    self.wf_msg(p, "You hear a loud rumble from beneath...")?;
                    self.wf_delay(p, 2)
                }
                1 => {
                    self.wf_msg(p, "The ground raises up before you!")?;
                    self.wf_tele(p, BEFORE_FINAL_STATUE)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Flood => match stage {
                0 => {
                    self.wf_msg(p, "Water floods into the cavern.")?;
                    self.wf_animate(p, 765)?;
                    self.wf_tele(p, BEFORE_FLOODED_STATUE)?;
                    self.wf_keep(p)
                }
                1 => {
                    self.wf_render(p, Some(163))?;
                    let [x, y, z] = self.wf_location(p)?;
                    self.wf_walk(p, [x, y - 2, z], None)?;
                    self.wf_delay(p, 2)
                }
                2 => {
                    let [x, y, z] = self.wf_location(p)?;
                    self.wf_walk(p, [x + 1, y - 1, z], None)?;
                    self.wf_keep(p)
                }
                3 => {
                    self.wf_render(p, Some(847))?;
                    self.wf_delay(p, 12)
                }
                4 => {
                    self.wf_msg(p, "You are washed downstream, but feel lucky to be alive.")?;
                    self.wf_render(p, None)?;
                    self.wf_tele(p, DOWNSTREAM)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Treasure => match stage {
                0 => {
                    self.wf_msg(p, "as you remove the Treasure of Baxtorian.")?;
                    self.wf_delay(p, 3)
                }
                1 => {
                    self.wf_msg(p, "The chalice remains standing.")?;
                    self.wf_msg(p, "Inside you find a mithril case")?;
                    self.wf_msg(p, "containing 40 seeds,")?;
                    self.wf_msg(p, "two diamonds and two gold bars.")?;
                    self.wf_delay(p, 2)
                }
                2 => {
                    self.wf_quest(p, QuestCall::ApiFinish)?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Golrie(GolrieScript::Search) => match stage {
                0 => {
                    self.wf_lock(p, 4)?;
                    self.wf_msg(p, "You look amongst the junk on the floor")?;
                    self.wf_delay(p, 2)
                }
                1 => {
                    let found = self.api_has_an_item(&p.0, &[q::GLARIALS_PEBBLE], false, false)?;
                    if found.is_some() {
                        self.wf_msg(p, "You find nothing of interest.")?;
                        self.wf_stop(p)
                    } else {
                        self.wf_msg(
                            p,
                            "Mixed with the junk on the floor you find Glarial's pebble.",
                        )?;
                        self.wf_delay(p, 2)
                    }
                }
                2 => {
                    self.wf_golrie_again(p, "got_pebble")?;
                    self.wf_stop(p)
                }
                _ => self.wf_stop(p),
            },
            Script::Golrie(GolrieScript::Thanks) => {
                self.wf_golrie_again(p, "thanks")?;
                self.wf_stop(p)
            }
        })
    }

    /// `DialogueLabeller.open(player, GolrieDialogueFile(start),
    /// findLocalNPC(player, GOLRIE) ?: findNPC(GOLRIE)!!)`.
    fn wf_golrie_again(&mut self, p: &P, start: &str) -> Result<()> {
        let golrie = match self.wf_find_local_npc(p, golrie_dialogue::GOLRIE)? {
            Some(npc) => npc,
            None => self
                .wf_find_npc(golrie_dialogue::GOLRIE)?
                .ok_or(Error::Null)?,
        };
        self.wf_golrie(p, start, &golrie)
    }

    /// `forceMove(player, start, dest, 0, ticksToCycles(1))`: the default
    /// direction (the larger delta's) and animation 819.
    fn wf_force_move(&mut self, p: &P, from: [i32; 3], to: [i32; 3]) -> Result<()> {
        use crate::world::force_movement as fm;
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let direction = if dx.abs() > dy.abs() {
            if dx > 0 {
                fm::Direction::East
            } else {
                fm::Direction::West
            }
        } else if dy > 0 {
            fm::Direction::North
        } else {
            fm::Direction::South
        };
        self.force_movement_direction(p, from, to, 819, 819, direction)
            .map_err(bind)
    }
}
