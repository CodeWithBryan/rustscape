//! The Dig Site in the live world (docs/the-dig-site.md, "The live
//! binding"): TheDigSiteListeners' lambdas (its "steal-from" excepted,
//! super::items::digsite_pickpocket) and DigsiteWorkmanDialogue's
//! invitation letter use, written over the live world's services with the
//! original's messages, ids, checks and their order. No corpus checks
//! these; each lambda is named at its [`Lambda`] variant, and what is left
//! out is named in docs/the-dig-site.md.
//!
//! - The queued scripts (panning, digging, the winch's bucket, the
//!   explosion) run on the player's script queue as [`Script`]s.
//! - The companion's six digging, specimen and panning tables are made
//!   (each weighted entry drawing its place) the first time one rolls, not
//!   with the class; its two workman tables are super::items::pickpocket's,
//!   made by that port on their own first roll.
use super::{P, host::Live, items::Node};
use crate::scripts::Strength;
use crate::world::{
    activities as act,
    animation::Animation,
    content::{
        self, Actor, ApiContainer, Attr, ItemArg, Services,
        digsite::{
            digsite_workman_dialogue as workman, ds, panning_guide_dialogue as guide,
            the_dig_site as q,
        },
        listener::ListenerHost,
    },
    dialogue::{self as d, FacialExpression as F, File, FileBody},
    dialogue_dsl::{
        Dialogue, api,
        builder::{self, Builder},
    },
    drop_tables::{self as tables, Looter, WeightBasedTable, WeightedItem},
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

/// A Dig Site script on a player's queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// The panning tray used on a panning point (`lock` while panning).
    TrayOnPoint,
    /// The panning point's "pan".
    Pan,
    /// A trowel dig: the table (0 training, 1 to 3 the levels).
    Dig(usize),
    /// A winch without its rope: the bucket's line.
    Bucket,
    /// The tinderbox on the brick: the explosion.
    Explosion,
}

/// A registered lambda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// The certificates' "look-at" (their interface).
    Certificate(i32),
    /// The purple student's "pickpocket".
    StudentPickpocket,
    /// The wrong bush's "search".
    Bush,
    /// The right bush's "search": the teddy.
    TeddyBush,
    /// The cup of tea used on the panning guide.
    Tea,
    /// The panning tray used on a panning point.
    TrayOnPoint,
    /// The panning point's "pan".
    Pan,
    /// The empty tray's "search".
    EmptyTray,
    /// The full tray's "search".
    FullTray,
    /// The trowel used on the soil.
    Soil,
    /// A winch's "operate" (true: the west one).
    Winch(bool),
    /// The rope used on a winch.
    Rope(bool),
    /// A shaft's rope "climb-up" (to its winch).
    ClimbUp([i32; 3]),
    /// The invitation letter's "read".
    ReadLetter,
    /// The brick's "search".
    Brick,
    /// The locked chest's "search".
    LockedChest,
    /// The chest key used on the locked chest.
    ChestKey,
    /// The specimen tray's "search".
    SpecimenTray,
    /// The open chest's "search".
    OpenChest,
    /// A vial used on the open barrel.
    Vial,
    /// The shut barrel's "search"/"open".
    ShutBarrel,
    /// The trowel used on the shut barrel.
    TrowelOnBarrel,
    /// The open barrel's "search".
    OpenBarrel,
    /// One of the three mixes ([`MIXES`]).
    Mix(usize),
    /// The compound used on the brick.
    Compound,
    /// The tinderbox used on the brick.
    Tinderbox,
    /// The stone tablet's "take".
    TakeTablet,
    /// The stone tablet's "read".
    ReadTablet,
    /// The unidentified liquid's "empty".
    EmptyLiquid,
    /// One of the explosive liquids' "drop" ([`DROPS`]).
    Drop(usize),
    /// The museum gates' "open".
    Gate,
    /// A cupboard's or the sacks' "search": (the item, its line).
    Find(i32, &'static str),
    /// The bookcase's "search".
    Bookcase,
    /// A signpost's "read".
    Signpost(&'static str),
    /// DigsiteWorkmanDialogue's listener: the invitation letter on a workman.
    WorkmanLetter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DigLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for DigLambda {}

const LISTENERS: &str = "content.region.misthalin.digsite.quest.thedigsite.TheDigSiteListeners";
const WORKMAN_CLASS: &str =
    "content.region.misthalin.digsite.quest.thedigsite.DigsiteWorkmanDialogue";
const LABEL: &str = "content.region.misthalin.digsite.quest.thedigsite";

const BENDING_DOWN: i32 = 827;
const TROWEL_ANIMATION: i32 = 2272;
const PANNING_ANIMATION: i32 = 4593;
const TEDDY: i32 = 673;
const CUP_OF_TEA: i32 = guide::CUP_OF_TEA;
const PANNING_GUIDE: i32 = 620;
const PANNING_TRAY: i32 = 677;
const PANNING_TRAY_NUGGETS: i32 = 678;
const PANNING_TRAY_FULL: i32 = 679;
const PANNING_POINT: i32 = 2363;
const TROWEL: i32 = ds::TROWEL;
const ROPE: i32 = 954;
const WORKMAN: i32 = 613;
const CHEST_KEY: i32 = 709;
const SPECIMEN_JAR: i32 = 669;
const CHEMICAL_POWDER: i32 = 700;
const VIAL: i32 = 229;
const UNIDENTIFIED_LIQUID: i32 = 702;
const CHEMICAL_COMPOUND: i32 = 707;
const TINDERBOX: i32 = 590;
const STONE_TABLET: i32 = 699;
const BOOK_ON_CHEMICALS: i32 = 711;
const COINS: i32 = 995;
const NUGGETS: i32 = 680;
const OYSTER: i32 = 407;
const UNCUT_OPAL: i32 = 1625;
const UNCUT_JADE: i32 = 1627;
const SPECIAL_CUP: i32 = 672;
const MUSEUM_GUARD: i32 = 5942;

/// The three mixes: (used, with, product, the two messages).
const MIXES: [(i32, i32, i32, [&str; 2]); 3] = [
    (
        701,
        703,
        705,
        [
            "You mix the nitrate powder into the liquid.",
            "It has produced a foul mixture.",
        ],
    ),
    (
        705,
        704,
        706,
        [
            "You mix the charcoal into the liquid.",
            "It has produced an even fouler mixture.",
        ],
    ),
    (
        706,
        708,
        707,
        [
            "You mix the root into the mixture.",
            "You produce a potentially explosive compound.",
        ],
    ),
];
/// The explosive liquids' drops: (item, damage, chat).
const DROPS: [(i32, i32, &str); 5] = [
    (702, 25, "Ow! The liquid exploded!"),
    (703, 35, "Ow! The nitroglycerin exploded!"),
    (705, 45, "Ow! The liquid exploded!"),
    (706, 55, "Ow! The liquid exploded!"),
    (707, 65, "Ow! The liquid exploded!"),
];

const fn e(id: i32, amount: i32, weight: f64) -> WeightedItem {
    WeightedItem::new(id, amount, amount, weight, false)
}
/// The companion's tables' `create` arguments, in declaration order (the
/// two workman tables between the specimen tray's and the panning one are
/// super::items::pickpocket's); id 0 (`DWARF_REMAINS_0`) is nothing.
const TRAINING_DIG: [WeightedItem; 6] = [
    e(0, 0, 8.0),
    e(995, 1, 1.0),
    e(973, 1, 1.0),
    e(687, 1, 1.0),
    e(674, 1, 1.0),
    e(710, 1, 1.0),
];
const LEVEL_1_DIG: [WeightedItem; 11] = [
    e(0, 0, 2.0),
    e(688, 1, 1.0),
    e(710, 1, 1.0),
    e(436, 1, 1.0),
    e(1061, 1, 1.0),
    e(1609, 1, 1.0),
    e(695, 1, 1.0),
    e(1984, 1, 1.0),
    e(1469, 1, 1.0),
    e(686, 1, 1.0),
    e(526, 1, 1.0),
];
const LEVEL_2_DIG: [WeightedItem; 13] = [
    e(0, 0, 3.0),
    e(526, 1, 2.0),
    e(697, 1, 1.0),
    e(1061, 1, 1.0),
    e(1923, 1, 1.0),
    e(689, 1, 1.0),
    e(698, 1, 1.0),
    e(1627, 1, 1.0),
    e(1469, 1, 1.0),
    e(1935, 1, 1.0),
    e(1931, 1, 1.0),
    e(434, 1, 1.0),
    e(1625, 1, 1.0),
];
const LEVEL_3_DIG: [WeightedItem; 19] = [
    e(0, 0, 1.0),
    e(995, 10, 2.0),
    e(681, 1, 1.0),
    e(684, 1, 2.0),
    e(1151, 1, 1.0),
    e(526, 1, 1.0),
    e(698, 1, 1.0),
    e(687, 1, 1.0),
    e(689, 1, 1.0),
    e(1237, 1, 1.0),
    e(688, 1, 1.0),
    e(694, 1, 1.0),
    e(434, 1, 1.0),
    e(697, 1, 1.0),
    e(863, 1, 1.0),
    e(1061, 1, 1.0),
    e(1733, 1, 1.0),
    e(695, 1, 1.0),
    e(2313, 1, 1.0),
];
const SPECIMEN_TRAY: [WeightedItem; 9] = [
    e(0, 0, 2.0),
    e(526, 1, 2.0),
    e(995, 1, 1.0),
    e(1203, 1, 1.0),
    e(973, 1, 1.0),
    e(687, 1, 1.0),
    e(1469, 1, 1.0),
    e(694, 1, 1.0),
    e(674, 1, 1.0),
];
const PANNING: [WeightedItem; 7] = [
    e(0, 0, 20.0),
    e(995, 1, 4.0),
    e(680, 1, 4.0),
    e(407, 1, 3.0),
    e(1625, 1, 3.0),
    e(1627, 1, 3.0),
    e(672, 1, 3.0),
];
const TABLES: [&[WeightedItem]; 6] = [
    &TRAINING_DIG,
    &LEVEL_1_DIG,
    &LEVEL_2_DIG,
    &LEVEL_3_DIG,
    &SPECIMEN_TRAY,
    &PANNING,
];
/// [`TABLES`] indices.
const T_SPECIMEN: usize = 4;
const T_PANNING: usize = 5;

/// The soil's dig zones: (the table, the stage it needs, its borders).
const DIG_ZONES: [(usize, i32, &[[i32; 4]]); 4] = [
    (3, 6, &[[3370, 3437, 3377, 3442], [3350, 3404, 3357, 3412]]),
    (2, 5, &[[3350, 3424, 3363, 3430]]),
    (1, 4, &[[3360, 3402, 3363, 3414], [3367, 3403, 3372, 3414]]),
    (0, 3, &[[3352, 3396, 3357, 3400], [3367, 3397, 3372, 3400]]),
];

type R<T> = std::result::Result<T, String>;

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}
fn serr(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("The Dig Site: {e:?}"))
}

/// `ZoneBorders(x1, y1, x2, y2).insideBorder(location)`: inclusive, any plane.
fn inside(b: [i32; 4], at: [i32; 3]) -> bool {
    at[0] >= b[0] && at[0] <= b[2] && at[1] >= b[1] && at[1] <= b[3]
}

impl Live {
    /// TheDigSiteListeners' and DigsiteWorkmanDialogue's registrations, each
    /// class only when the scan names it.
    pub fn install_dig_site(&mut self) -> R<()> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, class: &'static str, l: Lambda| {
            Function::new(kind, class, DigLambda(l))
        };
        let (item, scenery, npc) = (
            listeners::Kind::Item.ordinal(),
            listeners::Kind::Scenery.ordinal(),
            listeners::Kind::Npc.ordinal(),
        );
        let s = |e: listeners::Error| format!("{e:?}");
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(
                    &casing,
                    ids,
                    kind,
                    &opts(o),
                    f(FunctionKind::On, LISTENERS, l),
                )
                .map_err(s)
        };
        let use_with = |kind: i32, used: i32, with: &[i32], l: Lambda| {
            registry
                .add_use_ids(kind, used, with, f(FunctionKind::UseWith, LISTENERS, l))
                .map_err(s)
        };
        if interfaces.contains(&LISTENERS) {
            on(&[691], item, &["look-at"], Lambda::Certificate(440))?;
            on(&[692], item, &["look-at"], Lambda::Certificate(441))?;
            on(&[693], item, &["look-at"], Lambda::Certificate(444))?;
            on(&[617], npc, &["pickpocket"], Lambda::StudentPickpocket)?;
            on(&[2357], scenery, &["search"], Lambda::Bush)?;
            on(&[2358], scenery, &["search"], Lambda::TeddyBush)?;
            use_with(npc, CUP_OF_TEA, &[PANNING_GUIDE], Lambda::Tea)?;
            use_with(scenery, PANNING_TRAY, &[PANNING_POINT], Lambda::TrayOnPoint)?;
            on(&[PANNING_POINT], scenery, &["pan"], Lambda::Pan)?;
            on(&[PANNING_TRAY], item, &["search"], Lambda::EmptyTray)?;
            on(&[PANNING_TRAY_FULL], item, &["search"], Lambda::FullTray)?;
            use_with(scenery, TROWEL, &[2376, 2377, 2378], Lambda::Soil)?;
            on(&[2350], scenery, &["operate"], Lambda::Winch(false))?;
            use_with(scenery, ROPE, &[2350], Lambda::Rope(false))?;
            on(
                &[2352],
                scenery,
                &["climb-up"],
                Lambda::ClimbUp([3370, 3427, 0]),
            )?;
            on(&[2351], scenery, &["operate"], Lambda::Winch(true))?;
            use_with(scenery, ROPE, &[2351], Lambda::Rope(true))?;
            on(
                &[2353],
                scenery,
                &["climb-up"],
                Lambda::ClimbUp([3354, 3417, 0]),
            )?;
            on(
                &[workman::INVITATION_LETTER],
                item,
                &["read"],
                Lambda::ReadLetter,
            )?;
            on(&[2362], scenery, &["search"], Lambda::Brick)?;
            on(&[2361], scenery, &["search"], Lambda::LockedChest)?;
            use_with(scenery, CHEST_KEY, &[2361], Lambda::ChestKey)?;
            on(&[2375], scenery, &["search"], Lambda::SpecimenTray)?;
            on(&[2360], scenery, &["search"], Lambda::OpenChest)?;
            use_with(scenery, VIAL, &[17297], Lambda::Vial)?;
            on(&[17296], scenery, &["search", "open"], Lambda::ShutBarrel)?;
            use_with(scenery, TROWEL, &[17296], Lambda::TrowelOnBarrel)?;
            on(&[17297], scenery, &["search"], Lambda::OpenBarrel)?;
            for (i, (used, with, _, _)) in MIXES.iter().enumerate() {
                use_with(item, *used, &[*with], Lambda::Mix(i))?;
            }
            use_with(scenery, CHEMICAL_COMPOUND, &[2362], Lambda::Compound)?;
            use_with(scenery, TINDERBOX, &[2362], Lambda::Tinderbox)?;
            on(&[17367], scenery, &["take"], Lambda::TakeTablet)?;
            on(&[STONE_TABLET], item, &["read"], Lambda::ReadTablet)?;
            on(
                &[UNIDENTIFIED_LIQUID],
                item,
                &["empty"],
                Lambda::EmptyLiquid,
            )?;
            for (i, (id, _, _)) in DROPS.iter().enumerate() {
                on(&[*id], item, &["drop"], Lambda::Drop(i))?;
            }
            on(&[24560, 24561], scenery, &["open"], Lambda::Gate)?;
            on(
                &[17303],
                scenery,
                &["search"],
                Lambda::Find(SPECIMEN_JAR, "You find a specimen jar."),
            )?;
            on(
                &[35223],
                scenery,
                &["search"],
                Lambda::Find(675, "You find a rock pick."),
            )?;
            on(
                &[2354, 2355, 2356],
                scenery,
                &["search"],
                Lambda::Find(SPECIMEN_JAR, "You find a specimen jar."),
            )?;
            on(&[35224], scenery, &["search"], Lambda::Bookcase)?;
            for (id, text) in [
                (2366, "This site is for training purposes only."),
                (2367, "Level 1 digs only."),
                (2368, "Level 2 digs only."),
                (2369, "Level 3 digs only."),
                (2370, "Private dig."),
                (2371, "Digsite educational centre."),
            ] {
                on(&[id], scenery, &["read"], Lambda::Signpost(text))?;
            }
        }
        if interfaces.contains(&WORKMAN_CLASS) {
            registry
                .add_use_ids(
                    npc,
                    workman::INVITATION_LETTER,
                    &workman::WORKMEN,
                    f(FunctionKind::UseWith, WORKMAN_CLASS, Lambda::WorkmanLetter),
                )
                .map_err(s)?;
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn dig_site_on(&mut self, lambda: Lambda, player: &Node, node: &Node) -> R<bool> {
        let Node::Player(player) = player else {
            return Err("The Dig Site: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.dig_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("The Dig Site {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn dig_site_use(
        &mut self,
        lambda: Lambda,
        player: &Node,
        used: &Node,
        with: &Node,
    ) -> R<bool> {
        let Node::Player(player) = player else {
            return Err("The Dig Site: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.dig_use(lambda, &p, used, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("The Dig Site {lambda:?}: {e:?}"))
    }

    fn dig_msg(&mut self, p: &P, text: &str) -> d::Result<()> {
        self.inner.message(p, text).map_err(bind)
    }
    fn dig_tele(&mut self, p: &P, at: [i32; 3]) -> d::Result<()> {
        self.set_teleport_location_of(p.node(), at).map_err(bind)
    }
    fn dig_holds(&mut self, p: &P, id: i32) -> d::Result<bool> {
        self.api_in_inventory(&p.0, id, 1)
    }
    fn dig_take(&mut self, p: &P, id: i32) -> d::Result<bool> {
        self.api_remove_item(&p.0, ItemArg::Id(id), ApiContainer::Inventory)
    }
    fn dig_take_node(&mut self, p: &P, node: &Node) -> d::Result<bool> {
        let Node::Item(item) = node else {
            return Err(d::Error::Cast);
        };
        self.api_remove_item(&p.0, ItemArg::Item(item), ApiContainer::Inventory)
    }
    fn dig_give(&mut self, p: &P, id: i32) -> d::Result<()> {
        self.api_add_item_or_drop(&p.0, id, 1)
    }
    fn dig_stage(&mut self, p: &P) -> d::Result<i32> {
        ds::stage(self, &p.0)
    }
    fn dig_attr(&mut self, p: &P, key: &str) -> d::Result<bool> {
        ds::attr(self, &p.0, key)
    }
    /// `sendPlayerDialogue(player, msg, expr)`.
    fn dig_player_says(&mut self, p: &P, message: &str, expr: F) -> d::Result<()> {
        let interpreter = self.interpreter_of(p);
        let split = crate::world::content_api::ui::split_lines(message, 54).map_err(bind)?;
        let lines = d::Lines::new(split.iter().map(|l| Some(d::text(l))).collect());
        interpreter
            .send_dialogues_for(
                self,
                Some(&d::Entity::Player(p.0.clone())),
                d::FacialExpression::or_unset(Some(expr)),
                &lines,
            )
            .map(|_| ())
    }
    /// `sendItemDialogue(player, item, message)`.
    fn dig_item_says(&mut self, p: &P, item: i32, message: &str) -> d::Result<()> {
        let item = d::Host::new_item(self, item)?;
        self.content_send_item_dialogue(p, &item, message)
    }
    fn dig_animate(&mut self, p: &P, animation: i32) -> d::Result<()> {
        let animator = self.inner.canonical(p).animator.clone();
        animator
            .animate(
                &mut self.walk.animations,
                Some(Animation::new(animation)),
                None,
            )
            .map(|_| ())
            .map_err(bind)
    }
    fn dig_duration(&mut self, animation: i32) -> i32 {
        Animation::new(animation).duration(&mut self.walk.animations)
    }
    fn dig_lock(&mut self, p: &P, ticks: i32) -> d::Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&p.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map(|_| ())
            .map_err(bind)
    }
    fn dig_unlock(&mut self, p: &P) -> d::Result<()> {
        let state = &mut self.inner.state;
        state.locks(&p.0).map_err(bind)?.unlock();
        Ok(())
    }
    fn dig_location(&mut self, p: &P) -> d::Result<[i32; 3]> {
        let at = self.inner.state.node_location(p.node()).map_err(bind)?;
        Ok(at.ok_or(d::Error::Null)?.coordinates())
    }
    /// `Repository.findNPC(id)`: the first active NPC of the type.
    fn dig_find_npc(&mut self, id: i32) -> d::Result<Option<P>> {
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
    fn dig_open(&mut self, p: &P, file: File<Live>, npc: Option<P>) -> d::Result<()> {
        let args: Vec<d::Arg<Live>> = npc.into_iter().map(d::Arg::Npc).collect();
        api::open_dialogue(self, &p.0, &Dialogue::File(file), &args)
    }
    /// `table.roll()` (no receiver, once) of one of [`TABLES`], the
    /// companion's tables made (each weighted entry drawing its place) the
    /// first time one rolls. The first item rolled, if any.
    fn dig_roll(&mut self, table: usize) -> d::Result<Option<(i32, i32)>> {
        if self.content.dig_site_tables.is_none() {
            let generators = &mut self.inner.generators;
            let made = TABLES
                .iter()
                .map(|t| WeightBasedTable::create(generators, t.to_vec()))
                .collect();
            self.content.dig_site_tables = Some(made);
        }
        let t = self
            .content
            .dig_site_tables
            .as_ref()
            .and_then(|all| all.get(table))
            .cloned()
            .ok_or(d::Error::Null)?;
        let mut log = super::combat::death::RollLog::default();
        let inner = &mut self.inner;
        let rolled = {
            let mut ctx = tables::Context::new(
                &mut inner.generators,
                &mut inner.combat.shared_tables,
                &mut log,
            );
            t.roll(&mut ctx, Looter::None, 1)
        };
        for line in log.lines {
            self.inner.log_line(line);
        }
        let rolled = rolled.map_err(bind)?;
        Ok(rolled.first().map(|item| (item.id, item.amount)))
    }
    fn dig_queue(&mut self, p: &P, script: Script, delay: i32) -> d::Result<()> {
        let body = super::scripts::Queued::DigSite(script);
        let function = Function::new(FunctionKind::Void, LABEL, body);
        self.script_call(
            p,
            super::scripts::ScriptCall::Queue(function, delay, Strength::Normal, false),
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn dig_delay(&mut self, p: &P, ticks: i32) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Delay(ticks))
    }
    fn dig_stop(&mut self, p: &P) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Stop)
    }
    /// `impact(player, amount)`: a normal hit from the player, then the hurt sound.
    fn dig_impact(&mut self, p: &P, amount: i32) -> d::Result<()> {
        let kind = crate::world::combat_pulse::HitsplatType::Normal;
        crate::world::combat_pulse::impact::manual_hit(self, p, Some(p), amount, Some(kind))
            .map_err(bind)?;
        self.content_hurt_audio(p, 0);
        Ok(())
    }
    fn dig_workman_refusal(&mut self, p: &P) -> d::Result<()> {
        self.dig_open(p, File::new(WinchRefusal), None)
    }

    fn dig_on(&mut self, lambda: Lambda, p: &P, node: &Node) -> d::Result<bool> {
        match lambda {
            Lambda::Certificate(id) => {
                ds::certificate(self, &p.0, id)?;
            }
            Lambda::StudentPickpocket => {
                self.content_send_dialogue(
                    p,
                    "I don't think I should try to steal from this poor student.",
                )?;
            }
            Lambda::Bush => {
                self.dig_msg(p, "You search the bush... You find nothing of interest.")?;
            }
            Lambda::TeddyBush => {
                self.dig_open(p, File::new(TeddyFound), None)?;
            }
            Lambda::Pan => {
                if self.dig_attr(p, q::PANNING_GUIDE_TEA)? {
                    if self.dig_holds(p, PANNING_TRAY)? {
                        self.dig_queue(p, Script::Pan, 0)?;
                    } else if self.dig_holds(p, PANNING_TRAY_FULL)? {
                        self.dig_player_says(
                            p,
                            "I already have a full panning tray; perhaps I should search it first.",
                            F::Neutral,
                        )?;
                    } else {
                        self.dig_msg(p, "I need a panning tray to pan the panning point.")?;
                    }
                } else {
                    self.dig_cannot_pan(p)?;
                }
            }
            Lambda::EmptyTray => {
                self.dig_msg(p, "The panning tray is empty.")?;
            }
            Lambda::FullTray => {
                self.dig_msg(p, "You search the contents of the tray.")?;
                if self.dig_take_node(p, node)? {
                    self.dig_give(p, PANNING_TRAY)?;
                    match self.dig_roll(T_PANNING)? {
                        Some((id, _)) => {
                            self.dig_give(p, id)?;
                            let (shown, line) = match id {
                                COINS => (COINS, "You find some coins within the mud."),
                                NUGGETS => (
                                    PANNING_TRAY_NUGGETS,
                                    "You find some gold nuggets within the mud.",
                                ),
                                OYSTER => (OYSTER, "You find an oyster within the mud."),
                                UNCUT_OPAL => (UNCUT_OPAL, "You find a gem within the mud!"),
                                UNCUT_JADE => (UNCUT_JADE, "You find a gem within the mud!"),
                                _ => (SPECIAL_CUP, "You find a shiny cup covered in mud."),
                            };
                            self.dig_item_says(p, shown, line)?;
                        }
                        None => {
                            self.dig_item_says(
                                p,
                                PANNING_TRAY_FULL,
                                "The tray contains only plain mud.",
                            )?;
                        }
                    }
                }
            }
            Lambda::Winch(west) => {
                let stage = self.dig_stage(p)?;
                let (rope, top, bottom) = if west {
                    (q::ROPE_WEST_WINCH, [3352, 9753, 0], [3352, 9818, 0])
                } else {
                    (q::ROPE_NORTH_EAST_WINCH, [3369, 9763, 0], [3369, 9827, 0])
                };
                if stage >= 11 {
                    self.dig_msg(p, "You try to climb down the rope...")?;
                    self.dig_msg(p, "You lower yourself into the shaft...")?;
                    self.dig_tele(p, top)?;
                    self.dig_msg(p, "You find yourself in a cavern...")?;
                } else if stage >= 8 {
                    if self.dig_attr(p, rope)? {
                        self.dig_msg(p, "You try to climb down the rope...")?;
                        self.dig_msg(p, "You lower yourself into the shaft...")?;
                        self.dig_tele(p, bottom)?;
                        self.dig_msg(p, "You find yourself in a cavern...")?;
                    } else {
                        self.dig_msg(p, "You operate the winch...")?;
                        self.dig_queue(p, Script::Bucket, 2)?;
                    }
                } else {
                    self.dig_workman_refusal(p)?;
                }
            }
            Lambda::ClimbUp(to) => {
                self.dig_tele(p, to)?;
            }
            Lambda::ReadLetter => {
                self.dig_player_says(
                    p,
                    "It says, 'I give permission for the bearer... to use the mine shafts on site. - signed Terrance Balando, Archaeological Expert, City of Varrock.",
                    F::Neutral,
                )?;
            }
            Lambda::Brick => {
                let line = "Hmmm, there's a room past these bricks. If I could move them out of the way then I could find out what's inside. Maybe there's someone around here who can help...";
                if self.dig_stage(p)? == 8 {
                    self.dig_player_says(p, line, F::Thinking)?;
                    ds::set_stage(self, &p.0, 9)?;
                }
                if self.dig_stage(p)? == 9 {
                    self.dig_player_says(p, line, F::Thinking)?;
                }
                if self.dig_stage(p)? == 10 {
                    self.dig_player_says(
                        p,
                        "The brick is covered with the chemicals I made.",
                        F::Thinking,
                    )?;
                }
            }
            Lambda::LockedChest => {
                self.dig_msg(p, "The chest is locked.")?;
            }
            Lambda::SpecimenTray => {
                if self.dig_holds(p, SPECIMEN_JAR)? {
                    self.dig_msg(p, "You sift through the earth in the tray.")?;
                    self.dig_animate(p, BENDING_DOWN)?;
                    if let Some((id, _)) = self.dig_roll(T_SPECIMEN)? {
                        self.dig_give(p, id)?;
                    }
                } else {
                    self.dig_msg(
                        p,
                        "You need to have a specimen jar when you are searching the tray.",
                    )?;
                }
            }
            Lambda::OpenChest => {
                self.dig_give(p, CHEMICAL_POWDER)?;
                self.dig_item_says(p, CHEMICAL_POWDER, "You find some unusual powder inside...")?;
            }
            Lambda::ShutBarrel => {
                self.dig_player_says(
                    p,
                    "Mmmm... The lid is shut tight; I'll have to find something to lever it off.",
                    F::Thinking,
                )?;
            }
            Lambda::OpenBarrel => {
                self.dig_player_says(
                    p,
                    "I can't pick this up with my bare hands! I'll need something to put it in. It looks and smells rather dangerous though, so it'll need to be something small and capable of containing dangerous chemicals.",
                    F::Thinking,
                )?;
            }
            Lambda::TakeTablet => {
                content::Services::set_varbit(self, &p.0, q::TABLET_VARBIT, 1, false)?;
                self.dig_give(p, STONE_TABLET)?;
                self.dig_msg(p, "You pick the stone tablet up.")?;
            }
            Lambda::ReadTablet => {
                self.dig_player_says(
                    p,
                    "It says: Tremble mortal, before the altar of our dread lord Zaros.",
                    F::Neutral,
                )?;
            }
            Lambda::EmptyLiquid => {
                if self.dig_take_node(p, node)? {
                    self.dig_give(p, VIAL)?;
                }
                self.api_send_chat(
                    Actor::Player(&p.0),
                    "You very carefully empty out the liquid.",
                    -1,
                )?;
            }
            Lambda::Drop(i) => {
                let (_, damage, chat) = DROPS[i];
                if !self.dig_take_node(p, node)? {
                    return Ok(false);
                }
                self.dig_impact(p, damage)?;
                self.api_send_chat(Actor::Player(&p.0), chat, -1)?;
                self.dig_msg(p, "You were injured by the burning liquid.")?;
            }
            Lambda::Gate => {
                self.dig_msg(
                    p,
                    "You can't go through there, it's for Dig Site workmen only.",
                )?;
                // `sendChat(findNPC(MUSEUM_GUARD_5942) as Entity, ...)`: the cast
                // of a missing guard fails.
                let guard = self.dig_find_npc(MUSEUM_GUARD)?.ok_or(d::Error::Null)?;
                self.api_send_chat(Actor::Npc(&guard), "Sorry - workman's gate only.", -1)?;
            }
            Lambda::Find(id, line) => {
                self.dig_item_says(p, id, line)?;
                self.dig_give(p, id)?;
            }
            Lambda::Bookcase => {
                self.dig_msg(p, "You search through the bookcase...")?;
                self.dig_item_says(p, BOOK_ON_CHEMICALS, "You find a book on chemicals.")?;
                self.dig_give(p, BOOK_ON_CHEMICALS)?;
            }
            Lambda::Signpost(text) => {
                self.dig_msg(p, text)?;
            }
            other => return Err(bind(format!("{other:?} is not an `on` lambda"))),
        }
        Ok(true)
    }

    /// `openDialogue(player, PanningGuideCannotPanDialogueFile(), findNPC(PANNING_GUIDE_620)!!)`.
    fn dig_cannot_pan(&mut self, p: &P) -> d::Result<()> {
        let npc = self.dig_find_npc(PANNING_GUIDE)?.ok_or(d::Error::Null)?;
        let file = guide::cannot_pan_file::<Live>()?;
        self.dig_open(p, file, Some(npc))
    }

    fn dig_use(&mut self, lambda: Lambda, p: &P, used: &Node, with: &Node) -> d::Result<bool> {
        match lambda {
            Lambda::Tea => {
                if self.dig_take_node(p, used)? {
                    self.content_send_npc_dialogue(
                        p,
                        PANNING_GUIDE,
                        F::Neutral,
                        false,
                        "Ah! Lovely! You can't beat a good cuppa! You're free to pan all you want.",
                    )?;
                    self.api_set_attribute(&p.0, q::PANNING_GUIDE_TEA, Attr::Bool(true))?;
                }
            }
            Lambda::TrayOnPoint => {
                if self.dig_attr(p, q::PANNING_GUIDE_TEA)? {
                    self.dig_queue(p, Script::TrayOnPoint, 0)?;
                } else {
                    self.dig_cannot_pan(p)?;
                }
            }
            Lambda::Soil => {
                let at = self.dig_location(p)?;
                for (table, needed, zones) in DIG_ZONES {
                    if !zones.iter().any(|&b| inside(b, at)) {
                        continue;
                    }
                    if self.dig_stage(p)? >= needed {
                        self.dig_queue(p, Script::Dig(table), 0)?;
                    } else if table != 0 {
                        // The training zones have no refusal.
                        self.content_send_npc_dialogue(
                            p,
                            WORKMAN,
                            F::Angry,
                            false,
                            "Oi! What do you think you're doing? There's fragile specimens around here!",
                        )?;
                    }
                }
            }
            Lambda::Rope(west) => {
                if self.dig_take_node(p, used)? {
                    if self.dig_stage(p)? >= 8 {
                        let key = if west {
                            q::ROPE_WEST_WINCH
                        } else {
                            q::ROPE_NORTH_EAST_WINCH
                        };
                        self.api_set_attribute(&p.0, key, Attr::Bool(true))?;
                        self.dig_msg(p, "You tie the rope to the bucket.")?;
                    } else {
                        self.dig_workman_refusal(p)?;
                    }
                }
            }
            Lambda::ChestKey => {
                if !self.dig_take_node(p, used)? {
                    return Ok(false);
                }
                self.dig_msg(p, "You use the key in the chest.")?;
                self.dig_animate(p, 536)?;
                let Node::Scenery(chest) = with else {
                    return Err(d::Error::Cast);
                };
                ListenerHost::replace_scenery(self, chest, 2360, 100, None)?;
            }
            Lambda::Vial => {
                if self.dig_take_node(p, used)? {
                    self.dig_give(p, UNIDENTIFIED_LIQUID)?;
                    self.dig_open(p, vial_file()?, None)?;
                    self.dig_msg(
                        p,
                        "You put the lid back on the barrel just in case it's dangerous.",
                    )?;
                    content::Services::set_varbit(self, &p.0, q::BARREL_VARBIT, 0, false)?;
                }
            }
            Lambda::TrowelOnBarrel => {
                self.dig_player_says(p, "Great! It's opened it.", F::Neutral)?;
                content::Services::set_varbit(self, &p.0, q::BARREL_VARBIT, 1, false)?;
            }
            Lambda::Mix(i) => {
                let (_, _, product, [first, second]) = MIXES[i];
                if self.api_get_stat_level(&p.0, q::HERBLORE)? < 10 {
                    self.dig_msg(p, "You need level 10 Herblore to combine the chemicals.")?;
                    return Ok(true);
                }
                self.dig_msg(p, first)?;
                self.dig_msg(p, second)?;
                if i == 2 {
                    self.dig_player_says(p, "Excellent! This looks just right!", F::Happy)?;
                }
                if self.dig_take_node(p, used)? && self.dig_take_node(p, with)? {
                    self.dig_give(p, product)?;
                }
            }
            Lambda::Compound => {
                if self.dig_stage(p)? == 9 && self.dig_take_node(p, used)? {
                    self.dig_give(p, VIAL)?;
                    self.dig_msg(p, "You pour the compound over the bricks...")?;
                    self.dig_player_says(
                        p,
                        "Ok, the mixture is all over the bricks. I need some way to ignite this compound.",
                        F::Thinking,
                    )?;
                    ds::set_stage(self, &p.0, 10)?;
                }
            }
            Lambda::Tinderbox => {
                if self.dig_stage(p)? == 10 {
                    ds::set_stage(self, &p.0, 11)?;
                    self.dig_lock(p, 15)?;
                    self.dig_queue(p, Script::Explosion, 0)?;
                }
            }
            Lambda::WorkmanLetter => {
                let Node::Npc(npc) = with else {
                    return Err(d::Error::Cast);
                };
                let file = workman::letter_file::<Live>()?;
                self.dig_open(p, file, Some(P(npc.clone())))?;
                return Ok(false);
            }
            other => return Err(bind(format!("{other:?} is not a use-with lambda"))),
        }
        Ok(true)
    }

    /// `PlayerCamera(player)`: a new camera of the player's for one call
    /// (a cutscene's own camera, if one runs, is kept aside meanwhile).
    fn dig_camera(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Live) -> crate::world::activities::Result<()>,
    ) -> crate::world::activities::Result<()> {
        let kept = self.round.activities.cameras.remove(&p.node());
        let result = act::Host::camera_new(self, &p.0).and_then(|_| f(self));
        match kept {
            Some(camera) => {
                self.round.activities.cameras.insert(p.node(), camera);
            }
            None => {
                self.round.activities.cameras.remove(&p.node());
            }
        }
        result
    }

    /// One stage of a queued [`Script`].
    pub fn dig_site_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let result = self.dig_script(p, script, stage);
        self.inner.drain(p);
        result
    }

    fn dig_script(&mut self, p: &P, script: Script, stage: i32) -> crate::scripts::Result<bool> {
        match (script, stage) {
            (Script::TrayOnPoint, 0) => {
                self.dig_animate(p, PANNING_ANIMATION).map_err(serr)?;
                let ticks = self.dig_duration(PANNING_ANIMATION);
                self.dig_lock(p, ticks).map_err(serr)?;
                self.dig_delay(p, ticks)
            }
            (Script::Pan, 0) => {
                self.dig_animate(p, PANNING_ANIMATION).map_err(serr)?;
                let ticks = self.dig_duration(PANNING_ANIMATION);
                self.dig_delay(p, ticks)
            }
            (Script::TrayOnPoint | Script::Pan, 1) => {
                let line = if script == Script::Pan {
                    "You lift the full tray from the water."
                } else {
                    "You lift the full tray from the water"
                };
                self.dig_item_says(p, PANNING_TRAY_FULL, line)
                    .map_err(serr)?;
                if self.dig_take(p, PANNING_TRAY).map_err(serr)? {
                    self.dig_give(p, PANNING_TRAY_FULL).map_err(serr)?;
                }
                self.dig_stop(p)
            }
            (Script::Dig(_), 0) => {
                self.dig_msg(p, "You dig through the earth.")
                    .map_err(serr)?;
                self.dig_animate(p, TROWEL_ANIMATION).map_err(serr)?;
                let ticks = self.dig_duration(TROWEL_ANIMATION);
                self.dig_lock(p, ticks).map_err(serr)?;
                self.dig_delay(p, ticks)
            }
            (Script::Dig(table), 1) => {
                let rolled = self.dig_roll(table).map_err(serr)?;
                if let Some((id, _)) = rolled {
                    // `addItemOrDrop(player, tableRoll[0].id)`: one, whatever the roll's amount.
                    self.dig_give(p, id).map_err(serr)?;
                }
                // The training dig cleans only a find; the others always.
                if rolled.is_some() || table != 0 {
                    self.dig_msg(p, "You carefully clean your find with the specimen brush.")
                        .map_err(serr)?;
                }
                self.dig_stop(p)
            }
            (Script::Bucket, _) => {
                self.dig_player_says(
                    p,
                    "Hey, I think I could fit down here. I need something to help me get all the way down.",
                    F::Neutral,
                )
                .map_err(serr)?;
                self.dig_msg(p, "The bucket descends, but does not reach the bottom.")
                    .map_err(serr)?;
                self.dig_stop(p)
            }
            (Script::Explosion, 0) => {
                self.dig_animate(p, BENDING_DOWN).map_err(serr)?;
                self.dig_msg(p, "You strike the tinderbox...")
                    .map_err(serr)?;
                self.dig_delay(p, 2)
            }
            (Script::Explosion, 1) => {
                self.dig_msg(p, "Fizz..").map_err(serr)?;
                self.dig_player_says(
                    p,
                    "Woah! This is going to blow! I'd better run!",
                    F::ExtremelyShocked,
                )
                .map_err(serr)?;
                let ticks = self.dig_duration(BENDING_DOWN);
                self.dig_delay(p, ticks)
            }
            (Script::Explosion, 2) => {
                // walkingQueue.reset(), then addPath(3366, 9830).
                let node = p.node();
                self.with_walk(|world| {
                    crate::world::movement::Context::walk_reset(world, None, node, None)
                })
                .map_err(serr)?;
                self.with_walk(|world| world.queue_add_run(node, 3366, 9830, false))
                    .map_err(serr)?;
                self.dig_delay(p, 8)
            }
            (Script::Explosion, 3) => {
                // PlayerCamera(player).shake(0, 20, 8, 128, 40).
                self.dig_camera(p, |live| {
                    act::Host::camera_shake(live, &p.0, 0, 20, 8, 128, 40)
                })
                .map_err(serr)?;
                self.dig_delay(p, 4)
            }
            (Script::Explosion, 4) => {
                // PlayerCamera(player).reset().
                self.dig_camera(p, |live| act::Host::camera_reset(live, &p.0))
                    .map_err(serr)?;
                self.dig_tele(p, [3366, 9766, 0]).map_err(serr)?;
                self.dig_unlock(p).map_err(serr)?;
                self.dig_player_says(
                    p,
                    "Wow, that was a big explosion! What's that noise I can hear? Sounds like bones moving or something...",
                    F::ExtremelyShocked,
                )
                .map_err(serr)?;
                self.dig_stop(p)
            }
            _ => self.dig_stop(p),
        }
    }
}

/// The vial on the barrel's `object : DialogueBuilderFile()`.
fn vial_file() -> d::Result<File<Live>> {
    use crate::world::content::desert::dt::Chain;
    builder::file("", |b: &mut Builder<Live>| {
        b.on_predicate(|_, _| Ok(true))
            .item(
                UNIDENTIFIED_LIQUID,
                &[d::text("You fill the vial with the liquid.")],
            )?
            .p(&[
                "I'm not sure what this stuff is. I had better be VERY",
                "careful with it; I had better not drop it either...",
            ])?;
        Ok(())
    })
}

/// The right bush's `object : DialogueFile()`: the teddy.
struct TeddyFound;
impl FileBody<Live> for TeddyFound {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        match this.stage(host)? {
            0 => {
                let line = d::text("Hey, something has been dropped here...");
                this.playerl_plain(host, Some(&line))?;
                let p = P(this.player().ok_or(d::Error::Null)?);
                host.dig_give(&p, TEDDY)?;
                this.set_stage(host, 1)
            }
            1 => {
                let p = P(this.player().ok_or(d::Error::Null)?);
                host.dig_item_says(&p, TEDDY, "You find... something.")?;
                this.set_stage(host, d::END_DIALOGUE)
            }
            _ => Ok(()),
        }
    }
}

/// The winches' and ropes' `object : DialogueFile()` before stage 8.
struct WinchRefusal;
impl FileBody<Live> for WinchRefusal {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        match this.stage(host)? {
            0 => {
                let lines = content::java_plugin::lines(&[
                    "Sorry; this area is private. The only way you'll get to",
                    "use these is by impressing the archaeological expert up",
                    "at the center.",
                ]);
                this.npc_id(host, WORKMAN, &lines)?;
                this.set_stage(host, 1)
            }
            1 => {
                let lines = content::java_plugin::lines(&[
                    "Find something worthwhile and he might let you use the",
                    "winches. Until then, get lost!",
                ]);
                this.npc_id(host, WORKMAN, &lines)?;
                this.set_stage(host, d::END_DIALOGUE)
            }
            _ => Ok(()),
        }
    }
}
