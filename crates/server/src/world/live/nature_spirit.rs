//! Nature Spirit in the live world (docs/nature-spirit.md, "The live binding"): the dialogues' services
//! (world::content::morytania::nature_spirit::Host: the locks, the two-location projectiles and the four pulses,
//! run here as this module's pulses each tick). Written over the live world's services with the original's ids,
//! numbers, checks and their order; the dialogues have their corpora, the pulses' bodies none (the scenario
//! `tests/live_quests/nature_spirit.toml` walks them). Named deviations:
//!
//! - The individual pulses (NSDrezelDialogue's BlessingPulse, NSTarlockDialogue's `Pulse(4)`) run with the world
//!   pulses here rather than in the player's PulseManager: the player is locked for both, so nothing the player does
//!   can replace them. A player who leaves the world drops every pulse of theirs.
//! - SickleBlessPulse's `locs.random()` (Kotlin's unseeded Random) draws from the world's RandomFunction.
use super::{P, host::Live};
use crate::world::{
    content::{
        Actor, Anim, ApiContainer, Gfx, ItemArg, Services,
        ardougne::bravek_dialogue::Host as _,
        burthorpe::files as f,
        entrana::cave_monk::Host as _,
        everyday::{Attr, get_attribute_bool, get_attribute_int},
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        morytania::{
            nature_spirit::{self as ns, NATURE_SPIRIT, NsPulse},
            nature_spirit_files::NsFile,
        },
    },
    dialogue::{self as d, Arg, Error, File, NodeHandle, Result},
    dialogue_dsl::{Dialogue, api},
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
    interface_listeners::Callback,
    player_walk::Node,
};
use std::collections::HashMap;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `NPCs.NATURE_SPIRIT_1051`, `Items.SILVER_SICKLE_2961`, `Items.SILVER_SICKLEB_2963`.
const NATURE_SPIRIT_NPC: i32 = 1051;
const SILVER_SICKLE: i32 = 2961;
const SILVER_SICKLE_B: i32 = 2963;

/// One pulse in progress: its body, the player, its delay, its count of runs and its next tick.
struct Run {
    player: P,
    pulse: NsPulse<P>,
    /// SickleBlessPulse's `locs`, read when it is built.
    locs: Vec<[i32; 3]>,
    delay: i32,
    count: i32,
    at: i32,
}

/// NSUtils.activatePouch's world `Pulse()`: the ghast, its player and its run count.
struct GhastRun {
    player: P,
    ghast: P,
    count: i32,
    at: i32,
}

/// This binding's state in the live world.
#[derive(Default)]
pub struct NatureSpiritWorld {
    pulses: Vec<Run>,
    ghast_pulses: Vec<GhastRun>,
    /// FillimanTarlockNPC's `spawnedTicks`, by NPC node (the NPCs the grotto entrance makes).
    fillimans: HashMap<Node, i32>,
    /// MortMyreGhastNPC's `"woke"` attribute, by NPC node.
    woke: HashMap<Node, i32>,
    /// The player's `"swampgate"` attribute (the gate MorytaniaListeners stores), by player node.
    swamp_gates: HashMap<Node, doors::Handle>,
}

impl Live {
    fn ns_location_of(&mut self, e: &NodeHandle) -> Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node).map_err(bind)?;
        Ok(at.ok_or(Error::Null)?.coordinates())
    }

    fn ns_unlock(&mut self, p: &NodeHandle) -> Result<()> {
        self.inner.state.locks(p).map_err(bind)?.unlock();
        Ok(())
    }

    /// ContentAPI `spawnProjectile(source, dest, projectile, startHeight, endHeight, delay, speed, angle)` of two
    /// locations: the distance `source.getDistance(dest).toInt()`.
    fn ns_projectile(&mut self, from: [i32; 3], to: [i32; 3], args: [i32; 6]) -> Result<()> {
        let [id, start_height, end_height, start_delay, speed, angle] = args;
        let (dx, dy) = (f64::from(from[0] - to[0]), f64::from(from[1] - to[1]));
        let distance = (dx * dx + dy * dy).sqrt() as i32;
        self.projectile_send(crate::world::live::combat::projectiles::Projectile {
            source_location: Some(Location::new(from[0], from[1], from[2])),
            victim: None,
            end_location: Some(Location::new(to[0], to[1], to[2])),
            id,
            start_height,
            end_height,
            start_delay,
            speed,
            angle,
            distance,
        })
        .map_err(bind)
    }

    /// `openDialogue(player, NPCs.NATURE_SPIRIT_1051, findLocalNPC(player, NPCs.NATURE_SPIRIT_1051) as NPC)`.
    fn ns_open_spirit(&mut self, p: &NodeHandle) -> Result<()> {
        let spirit = self
            .find_local_npc(p, NATURE_SPIRIT_NPC)?
            .ok_or(Error::Null)?;
        api::open_dialogue(
            self,
            p,
            &Dialogue::Key(NATURE_SPIRIT_NPC),
            &[Arg::Npc(spirit)],
        )?;
        Ok(())
    }

    /// Runs the pulses due this tick.
    pub fn nature_spirit_pulses(&mut self) {
        let now = self.inner.ticks;
        let runs = std::mem::take(&mut self.content.nature_spirit.pulses);
        for mut run in runs {
            if run.at > now {
                self.content.nature_spirit.pulses.push(run);
                continue;
            }
            if !self.inner.players.contains_key(&run.player.node()) {
                continue;
            }
            let result = self.ns_pulse(&mut run);
            let result = match result {
                Ok(true) => self.ns_stop(&run).map(|_| true),
                other => other,
            };
            self.inner.drain(&run.player);
            match result {
                Ok(false) => {
                    run.count += 1;
                    run.at = now + run.delay;
                    self.content.nature_spirit.pulses.push(run);
                }
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("Nature Spirit's pulse failed: {e:?}")),
            }
        }
    }

    /// One run of a pulse's `pulse()`: true when it is done.
    fn ns_pulse(&mut self, run: &mut Run) -> Result<bool> {
        let p = run.player.0.clone();
        match (&run.pulse, run.count) {
            // SickleBlessPulse: `when (ticks++)`.
            (NsPulse::SickleBless { spirit }, 0) => {
                self.api_animate(Actor::Npc(spirit), Anim::new(812), false)?;
                Ok(false)
            }
            (NsPulse::SickleBless { .. }, 1) => {
                for _ in 0..4 {
                    // `locs.random()`: Kotlin's throws on an empty list (never: eight tiles, four draws).
                    let i = self.random_next_int(run.locs.len() as i32)? as usize;
                    let loc = run.locs.remove(i);
                    let at = self.ns_location_of(&p)?;
                    self.ns_projectile(loc, at, [268, 0, 400, 0, 125, 180])?;
                    self.api_animate(Actor::Player(&p), Anim::new(9021), false)?;
                }
                Ok(false)
            }
            (NsPulse::SickleBless { .. }, 4) => {
                if self.api_remove_item(&p, ItemArg::Id(SILVER_SICKLE), ApiContainer::Inventory)? {
                    self.api_add_item(&p, SILVER_SICKLE_B, 1, ApiContainer::Inventory)?;
                    self.ns_unlock(&p)?;
                    quest_value(self, &p, NATURE_SPIRIT, QuestCall::SetStage(70))?;
                    self.ns_open_spirit(&p)?;
                    self.api_send_message(
                        &p,
                        "Your sickle has been blessed! You can bless a new sickle by dipping it into the grotto waters.",
                    )?;
                }
                Ok(false)
            }
            (NsPulse::SickleBless { .. }, 6) => Ok(true),
            // BlessingPulse: `when (ticks)`, then `ticks++`.
            (NsPulse::Blessing { drezel }, 0) => {
                self.api_animate(Actor::Npc(drezel), Anim::new(1162), false)?;
                // spawnProjectile(drezel, player, 268): Projectile.create(source, victim, id).
                let sent = self
                    .projectile_speed_based(drezel, &run.player, 268, 40, 36, 41, 5, 5.0)
                    .map_err(bind)?;
                self.projectile_send(sent).map_err(bind)?;
                // playAudio(player, Sounds.PRAYER_RECHARGE_2674): delay 0, one loop.
                self.inner.queue_native(
                    &run.player,
                    rs09_protocol::game::updates::synth_sound(2674, 1, 0),
                );
                Ok(false)
            }
            (NsPulse::Blessing { .. }, 2) => {
                // visualize(player, Animation(645), Graphics(267, 100)).
                let gfx = Gfx {
                    id: 267,
                    height: 100,
                    delay: 0,
                };
                self.api_visualize(Actor::Player(&p), Anim::new(645), gfx)?;
                Ok(false)
            }
            (NsPulse::Blessing { .. }, 4) => {
                self.ns_unlock(&p)?;
                quest_value(self, &p, NATURE_SPIRIT, QuestCall::SetStage(40))?;
                Ok(true)
            }
            // NSTarlockDialogue's `object : Pulse(4)`: its first run.
            (NsPulse::TarlockSpell { .. }, _) => {
                self.content_send_npc_dialogue(
                    &run.player,
                    ns::FILLIMAN_TARLOCK,
                    d::FacialExpression::Neutral,
                    false,
                    "Aha, everything seems to be in place! You can come through now into the grotto for the final section of my transformation.",
                )?;
                quest_value(self, &p, NATURE_SPIRIT, QuestCall::SetStage(55))?;
                self.ns_unlock(&p)?;
                Ok(true)
            }
            // CompleteSpellPulse (`Pulse(2)`): `when (counter++)`.
            (NsPulse::CompleteSpell, 0) => {
                const LOCATIONS: [[i32; 3]; 6] = [
                    [3444, 9740, 0],
                    [3439, 9740, 0],
                    [3439, 9737, 0],
                    [3444, 9737, 0],
                    [3444, 9735, 0],
                    [3438, 9735, 0],
                ];
                for loc in LOCATIONS {
                    self.ns_projectile(loc, [3441, 9738, 0], [268, 0, 1000, 0, 40, 20])?;
                }
                Ok(false)
            }
            (NsPulse::CompleteSpell, 1) => {
                quest_value(self, &p, NATURE_SPIRIT, QuestCall::SetStage(60))?;
                Ok(false)
            }
            (NsPulse::CompleteSpell, 2) => {
                // player.teleport(player.location.transform(0, 0, 1)).
                let [x, y, z] = self.ns_location_of(&p)?;
                crate::world::content::entrana::cave_monk::Host::set_teleport_location(
                    self,
                    &p,
                    [x, y, z + 1],
                )?;
                Ok(false)
            }
            (NsPulse::CompleteSpell, 3) => {
                self.ns_open_spirit(&p)?;
                self.ns_unlock(&p)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// A pulse's `stop()`, run when it is done.
    fn ns_stop(&mut self, run: &Run) -> Result<()> {
        match &run.pulse {
            // BlessingPulse.stop: `openDialogue(player, NSDrezelDialogue(), drezel)`.
            NsPulse::Blessing { drezel } => {
                let file = crate::world::content::morytania::nature_spirit_files::drezel();
                api::open_dialogue(
                    self,
                    &run.player.0,
                    &Dialogue::File(file),
                    &[Arg::Npc(drezel.clone())],
                )?;
                Ok(())
            }
            // Tarlock's pulse's stop: `visualize(npc, -1, Graphics(266, 80))`.
            NsPulse::TarlockSpell { filliman } => {
                let gfx = Gfx {
                    id: 266,
                    height: 80,
                    delay: 0,
                };
                self.api_visualize(Actor::Npc(filliman), Anim::new(-1), gfx)
            }
            _ => Ok(()),
        }
    }

    /// A departed player's pulses.
    pub fn nature_spirit_logout(&mut self, node: crate::world::player_walk::Node) {
        self.content
            .nature_spirit
            .pulses
            .retain(|r| r.player.node() != node);
        self.content.nature_spirit.swamp_gates.remove(&node);
    }
}

impl ns::Host for Live {
    fn ns_lock(&mut self, player: &NodeHandle, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(player).map_err(bind)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn ns_lock_all(&mut self, player: &NodeHandle) -> Result<()> {
        // Entity.lock(): `lock(Integer.MAX_VALUE - GameWorld.getTicks())`.
        let state = &mut self.inner.state;
        let locks = state.locks(player).map_err(bind)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn ns_projectile_at(&mut self, from: [i32; 3], to: [i32; 3], args: [i32; 6]) -> Result<()> {
        self.ns_projectile(from, to, args)
    }
    fn ns_submit(&mut self, player: &NodeHandle, pulse: NsPulse<P>) -> Result<()> {
        let locs = match pulse {
            // `player.location.surroundingTiles`, in Direction order.
            NsPulse::SickleBless { .. } => surrounding(self.ns_location_of(player)?).to_vec(),
            _ => Vec::new(),
        };
        let delay = match pulse {
            NsPulse::CompleteSpell => 2,
            NsPulse::TarlockSpell { .. } => 4,
            _ => 1,
        };
        let at = self.inner.ticks + delay;
        self.content.nature_spirit.pulses.push(Run {
            player: P(player.clone()),
            pulse,
            locs,
            delay,
            count: 0,
            at,
        });
        Ok(())
    }
}

/// The scanned classes this module installs.
pub const LISTENER_CLASS: &str = "content.region.morytania.quest.naturespirit.NSListeners";
pub const MORYTANIA_CLASS: &str = "content.region.morytania.handlers.MorytaniaListeners";
pub const WARNING_CLASS: &str = "content.region.morytania.handlers.warningInterface";
pub const SICKLE_CLASS: &str = "content.global.handlers.item.SilverSicklePlugin";

/// NSListeners' ids: the grotto tree, entrance and altar, the nature altar, the three stones, the wishing well.
const GROTTO_TREE: i32 = 3517;
const GROTTO_ENTRANCE: i32 = 3516;
const GROTTO_ALTAR: i32 = 3520;
const NATURE_ALTAR: i32 = 3521;
const NATURE_STONE: i32 = 3527;
const FAITH_STONE: i32 = 3528;
const FREELY_GIVEN_STONE: i32 = 3529;
const WISHING_WELL: i32 = 28715;
/// `Items.JOURNAL_2967`, `WASHING_BOWL_2964`, `MIRROR_2966`, `DRUIDIC_SPELL_2968`, `A_USED_SPELL_2969`,
/// `MORT_MYRE_STEM_2972`, `MORT_MYRE_PEAR_2974`, `DRUID_POUCH_2958`, `DRUID_POUCH_2957`, `SECATEURS_5329`,
/// `ROTTEN_FOOD_2959`.
const JOURNAL: i32 = 2967;
const WASHING_BOWL: i32 = 2964;
const MIRROR: i32 = 2966;
const SPELLCARD: i32 = 2968;
const USED_SPELLCARD: i32 = 2969;
const STEM: i32 = 2972;
const PEAR: i32 = 2974;
const DRUID_POUCH: i32 = 2958;
const DRUID_POUCH_EMPTY: i32 = 2957;
const SECATEURS: i32 = 5329;
const ROTTEN_FOOD: i32 = 2959;
const MIRROR_TAKEN: &str = "/save:ns:mirror_taken";
const GROTTO_SEARCHED: &str = "/save:ns:grotto_searched";
/// `NPCs.GHAST_1052`, `GHAST_1053`, `ULIZIUS_1054`.
pub const GHAST: i32 = 1052;
pub const GHAST_AWAKE: i32 = 1053;
const ULIZIUS: i32 = 1054;
/// MorytaniaListeners' ids: the swamp gates, the grotto exit, the bridge; `outside`.
const SWAMP_GATES: [i32; 2] = [3506, 3507];
const GROTTO_EXIT: [i32; 2] = [3525, 3526];
const GROTTO_BRIDGE: i32 = 3522;
const OUTSIDE: [i32; 3] = [3439, 3337, 0];
/// `Components.CWS_WARNING_20_580`.
const WARNING: i32 = 580;
/// `Skills.PRAYER`.
const PRAYER: i32 = 5;

/// The listeners' lambdas (the registry's values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    TreeLook,
    TreeSearch,
    GrottoEnter,
    AltarSearch,
    /// A stone's "search": its message.
    Stone(&'static str),
    Well,
    Journal,
    BowlTake,
    MirrorTake,
    SpellCast,
    PouchFill,
    SickleOnAltar,
    PouchOnGhast,
    Secateurs,
    OnStone,
    /// MorytaniaListeners'.
    Gate,
    GrottoExit,
    Bridge,
    /// SilverSicklePlugin's "cast bloom".
    CastBloom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NsLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for NsLambda {}

/// warningInterface's `on(580)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NsWarning;
impl crate::world::component_objects::NativeObject for NsWarning {}

type R<T> = std::result::Result<T, String>;

impl Live {
    /// The listeners of the scanned classes.
    pub fn install_nature_spirit(&mut self) -> R<()> {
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
            let f = Function::new(FunctionKind::On, class, NsLambda(l));
            registry.add_ids(&casing, ids, kind, &opts(o), f).map_err(s)
        };
        let use_with = |kind: i32, used: i32, with: &[i32], l: Lambda| {
            let f = Function::new(FunctionKind::UseWith, LISTENER_CLASS, NsLambda(l));
            registry.add_use_ids(kind, used, with, f).map_err(s)
        };
        if scanned.contains(&MORYTANIA_CLASS) {
            let c = MORYTANIA_CLASS;
            on(c, &SWAMP_GATES, scenery, &["open"], Lambda::Gate)?;
            on(c, &GROTTO_EXIT, scenery, &["exit"], Lambda::GrottoExit)?;
            on(c, &[GROTTO_BRIDGE], scenery, &["jump"], Lambda::Bridge)?;
        }
        if scanned.contains(&WARNING_CLASS) {
            self.listeners
                .add(WARNING, None, Callback::button(NsWarning))
                .map_err(|e| format!("{e:?}"))?;
        }
        if scanned.contains(&LISTENER_CLASS) {
            let c = LISTENER_CLASS;
            // defineListeners, in the source's order.
            on(c, &[GROTTO_TREE], scenery, &["look-at"], Lambda::TreeLook)?;
            on(c, &[GROTTO_TREE], scenery, &["search"], Lambda::TreeSearch)?;
            on(
                c,
                &[GROTTO_ENTRANCE],
                scenery,
                &["enter"],
                Lambda::GrottoEnter,
            )?;
            on(
                c,
                &[GROTTO_ALTAR],
                scenery,
                &["search"],
                Lambda::AltarSearch,
            )?;
            let stones = [
                (
                    NATURE_STONE,
                    "You search the stone and find that it has some sort of nature symbol scratched into it.",
                ),
                (
                    FAITH_STONE,
                    "You search the stone and find that it has some sort of faith symbol scratched into it.",
                ),
                (
                    FREELY_GIVEN_STONE,
                    "You search the stone and find it has some sort of spirit symbol scratched into it.",
                ),
            ];
            for (id, message) in stones {
                on(c, &[id], scenery, &["search"], Lambda::Stone(message))?;
            }
            on(c, &[WISHING_WELL], scenery, &["make-wish"], Lambda::Well)?;
            on(c, &[JOURNAL], item, &["read"], Lambda::Journal)?;
            on(c, &[WASHING_BOWL], ground, &["take"], Lambda::BowlTake)?;
            on(c, &[MIRROR], ground, &["take"], Lambda::MirrorTake)?;
            on(c, &[SPELLCARD], item, &["cast"], Lambda::SpellCast)?;
            on(
                c,
                &[DRUID_POUCH, DRUID_POUCH_EMPTY],
                item,
                &["fill"],
                Lambda::PouchFill,
            )?;
            use_with(
                scenery,
                SILVER_SICKLE,
                &[NATURE_ALTAR],
                Lambda::SickleOnAltar,
            )?;
            use_with(npc, DRUID_POUCH, &[GHAST], Lambda::PouchOnGhast)?;
            use_with(npc, SECATEURS, &[NATURE_SPIRIT_NPC], Lambda::Secateurs)?;
            let stones = [NATURE_STONE, FAITH_STONE, FREELY_GIVEN_STONE];
            for used in [USED_SPELLCARD, ns::MORT_MYRE_FUNGUS] {
                use_with(scenery, used, &stones, Lambda::OnStone)?;
            }
        }
        // SilverSicklePlugin's "option:cast bloom" (an OptionHandler; here an item listener: the module's deviations).
        if initializable.contains(&SICKLE_CLASS) {
            on(
                SICKLE_CLASS,
                &[SILVER_SICKLE_B],
                item,
                &["cast bloom"],
                Lambda::CastBloom,
            )?;
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn nature_spirit_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Nature Spirit: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.ns_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Nature Spirit {lambda:?}: {e:?}"))
    }

    /// A use-with lambda `(player, used, with)`.
    pub fn nature_spirit_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Nature Spirit: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.ns_use(lambda, &p, used, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Nature Spirit {lambda:?}: {e:?}"))
    }

    fn ns_stage(&mut self, p: &P) -> Result<i32> {
        quest_value(self, &p.0, NATURE_SPIRIT, QuestCall::RepositoryStage)
    }

    fn ns_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        let pl = &p.0;
        match lambda {
            Lambda::TreeLook => {
                self.api_send_message(
                    pl,
                    "It looks like a tree on a large rock with roots trailing down to the ground.",
                )?;
                Ok(true)
            }
            Lambda::TreeSearch => {
                let searched = get_attribute_bool(self, pl, GROTTO_SEARCHED, false)?;
                let held =
                    self.api_in_inventory(pl, JOURNAL, 1)? || self.api_in_bank(pl, JOURNAL, 1)?;
                if !searched || !held {
                    f::send_item_dialogue(
                        self,
                        pl,
                        JOURNAL,
                        "You search the strange rock. You find a knot and inside of it you discover a small tome. The words on the front are a bit vague, but you can make out the words 'Tarlock' and 'journal'.",
                    )?;
                    self.api_add_item_or_drop(pl, JOURNAL, 1)?;
                    self.api_set_attribute(pl, GROTTO_SEARCHED, Attr::Bool(true))?;
                    return Ok(true);
                }
                Ok(false)
            }
            Lambda::GrottoEnter => {
                let stage = quest_value(self, pl, NATURE_SPIRIT, QuestCall::Stage)?;
                if stage < 55 {
                    // NPC.create(FILLIMAN_TARLOCK_1050, Location(3440, 3336, 0)).init(): FillimanTarlockNPC.
                    let npc = self
                        .npc_construct_transient(
                            ns::FILLIMAN_TARLOCK,
                            Some(Location::new(3440, 3336, 0)),
                            None,
                        )
                        .map_err(bind)?;
                    let node = npc.node;
                    if let Some(row) = self.inner.npcs.rows.get(&node) {
                        // The class's `init` block: isNeverWalks, isWalks false.
                        let mut fields = row.brain.fields.write();
                        fields.never_walks = true;
                        fields.walks = false;
                    }
                    self.content.nature_spirit.fillimans.insert(node, 0);
                    self.npc_init(node).map_err(bind)?;
                } else if stage < 60 {
                    self.set_teleport_location(pl, [3442, 9734, 0])?;
                } else {
                    self.set_teleport_location(pl, [3442, 9734, 1])?;
                }
                Ok(true)
            }
            Lambda::AltarSearch => {
                if self.ns_stage(p)? == 55 {
                    // openDialogue(player, FillimanCompletionDialogue(), NPC(FILLIMAN_TARLOCK_1050)).
                    let npc = self
                        .npc_new_transient(ns::FILLIMAN_TARLOCK, None, None)
                        .map_err(bind)?;
                    api::open_dialogue(
                        self,
                        pl,
                        &Dialogue::File(File::new(NsFile::Completion)),
                        &[Arg::Npc(P(npc))],
                    )?;
                    return Ok(true);
                }
                Ok(false)
            }
            Lambda::Stone(message) => {
                f::send_dialogue(self, pl, message)?;
                Ok(true)
            }
            Lambda::Well => {
                let done = |live: &mut Live, quest: &str| -> Result<bool> {
                    Ok(quest_value(live, pl, quest, QuestCall::RepositoryIsComplete)? == 1)
                };
                if done(self, NATURE_SPIRIT)? && done(self, "WOLF_WHISTLE")? {
                    self.shop_call(None, |h| {
                        crate::world::shops::controller::open_id(h, pl, 241)
                    })
                    .map_err(bind)?;
                } else {
                    f::send_dialogue(self, pl, "You can't do that yet.")?;
                }
                Ok(true)
            }
            Lambda::Journal => {
                // player.dialogueInterpreter.open(NSJournalDialogue()).
                api::open_dialogue(self, pl, &Dialogue::File(File::new(NsFile::Journal)), &[])?;
                Ok(true)
            }
            Lambda::BowlTake => {
                let ground = ground_of(node)?;
                let at = ground
                    .read()
                    .location
                    .as_ref()
                    .ok_or(Error::Null)?
                    .coordinates();
                let mirror = d::Host::new_item(self, MIRROR)?;
                ListenerHost::ground_create(self, Some(pl), &mirror, at)?;
                self.ns_pickup(p, &ground)?;
                Ok(true)
            }
            Lambda::MirrorTake => {
                let ground = ground_of(node)?;
                if get_attribute_bool(self, pl, MIRROR_TAKEN, false)?
                    && (self.api_in_inventory(pl, MIRROR, 1)? || self.api_in_bank(pl, MIRROR, 1)?)
                {
                    f::send_dialogue(self, pl, "I don't need another one of these.")?;
                    return Ok(true);
                }
                self.api_set_attribute(pl, MIRROR_TAKEN, Attr::Bool(true))?;
                self.ns_pickup(p, &ground)?;
                Ok(true)
            }
            Lambda::SpellCast => {
                if self.ns_cast_bloom(p)?
                    && self.api_remove_item(pl, ItemArg::Id(SPELLCARD), ApiContainer::Inventory)?
                {
                    self.api_add_item(pl, USED_SPELLCARD, 1, ApiContainer::Inventory)?;
                }
                Ok(true)
            }
            Lambda::PouchFill => {
                let super::items::Node::Item(item) = node else {
                    return Err(Error::Cast);
                };
                let id = item.read().id();
                if self.ns_stage(p)? >= 75 {
                    let fills = [(PEAR, 9), (STEM, 6), (ns::MORT_MYRE_FUNGUS, 3)];
                    let mut filled = false;
                    for (from, charges) in fills {
                        if self.api_amount_in_inventory(pl, from)? >= 3 {
                            if id != DRUID_POUCH {
                                self.api_remove_item(pl, ItemArg::Id(id), ApiContainer::Inventory)?;
                            }
                            // removeItem(player, Item(from, 3)): three unstackable items, counted above.
                            for _ in 0..3 {
                                self.api_remove_item(
                                    pl,
                                    ItemArg::Id(from),
                                    ApiContainer::Inventory,
                                )?;
                            }
                            self.api_add_item(pl, DRUID_POUCH, charges, ApiContainer::Inventory)?;
                            filled = true;
                            break;
                        }
                    }
                    if !filled {
                        f::send_dialogue(self, pl, "You need 3 fungus before you can do that.")?;
                    }
                } else {
                    f::send_dialogue(self, pl, "I don't know how to use that yet.")?;
                }
                Ok(true)
            }
            Lambda::Gate => {
                let gate = scenery_of(node)?;
                let y = self.ns_location_of(pl)?[1];
                if y == 3457 {
                    ListenerHost::handle_autowalk_door(self, pl, Some(&gate))?;
                    self.api_send_message(pl, "You skip gladly out of murky Mort Myre.")?;
                    // removeTimer<SwampDecayTimer>(player): its "swampdecay" identifier.
                    super::timers::remove_timer(self, pl, "swampdecay").map_err(bind)?;
                    if let Some(ulizius) = self.find_local_npc(pl, ULIZIUS)? {
                        self.api_send_chat(Actor::Npc(&ulizius), "Oh my! You're still alive!", 2)?;
                    }
                } else if quest_value(self, pl, NATURE_SPIRIT, QuestCall::RepositoryHasStarted)?
                    == 1
                {
                    self.content
                        .nature_spirit
                        .swamp_gates
                        .insert(p.node(), gate);
                    self.api_open_interface(pl, WARNING)?;
                } else {
                    self.content_send_npc_dialogue(
                        p,
                        ULIZIUS,
                        d::FacialExpression::Neutral,
                        false,
                        "I'm sorry, but I'm afraid it's too dangerous to let you through this gate right now.",
                    )?;
                }
                Ok(true)
            }
            Lambda::GrottoExit => {
                self.set_teleport_location(pl, OUTSIDE)?;
                Ok(true)
            }
            Lambda::Bridge => Err(crate::world::content::refused(
                "MorytaniaListeners' grotto bridge \"jump\" (AgilityHandler's jump and fall into the swamp)",
            )),
            Lambda::CastBloom => {
                if quest_value(self, pl, NATURE_SPIRIT, QuestCall::Stage)? >= 75 {
                    // packetDispatch.sendAnimation(9021).
                    self.api_animate(Actor::Player(pl), Anim::new(9021), false)?;
                    self.ns_cast_bloom(p)?;
                } else {
                    f::send_dialogue(self, pl, "You must complete Nature Spirit to use this.")?;
                }
                Ok(true)
            }
            _ => Err(Error::Binding(format!("{lambda:?} is a use-with lambda"))),
        }
    }

    fn ns_use(
        &mut self,
        lambda: Lambda,
        p: &P,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> Result<bool> {
        let pl = &p.0;
        match lambda {
            Lambda::SickleOnAltar => {
                f::send_item_dialogue(
                    self,
                    pl,
                    SILVER_SICKLE_B,
                    "You dump the sickle into the waters.",
                )?;
                if self.api_remove_item(pl, ItemArg::Id(SILVER_SICKLE), ApiContainer::Inventory)? {
                    self.api_add_item(pl, SILVER_SICKLE_B, 1, ApiContainer::Inventory)?;
                }
                Ok(true)
            }
            Lambda::PouchOnGhast => {
                let super::items::Node::Npc(ghast) = with else {
                    return Err(Error::Cast);
                };
                self.ns_activate_pouch(p, &P(ghast.clone()))
            }
            Lambda::Secateurs => Err(crate::world::content::refused(
                "NSListeners' secateurs on the nature spirit (Fairytale I - Growing Pains's requirement)",
            )),
            Lambda::OnStone => {
                let used_id = match used {
                    super::items::Node::Item(i) => i.read().id(),
                    _ => return Err(Error::Cast),
                };
                let with_id = ListenerHost::scenery_id(self, &scenery_of(with)?)?;
                let (stone, absorbed, flag) = match used_id {
                    USED_SPELLCARD => (
                        FREELY_GIVEN_STONE,
                        "The stone seems to absorb the used spell scroll.",
                        ns::CARD_PLACED_SAVE,
                    ),
                    ns::MORT_MYRE_FUNGUS => (
                        NATURE_STONE,
                        "The stone seems to absorb the used fungus.",
                        ns::FUNGUS_PLACED_SAVE,
                    ),
                    _ => return Ok(true),
                };
                if with_id == stone {
                    if self.api_remove_item(pl, ItemArg::Id(used_id), ApiContainer::Inventory)? {
                        self.content_send_npc_dialogue(
                            p,
                            ns::FILLIMAN_TARLOCK,
                            d::FacialExpression::Neutral,
                            false,
                            "Aha, yes, that seems right well done!",
                        )?;
                        self.api_send_message(pl, absorbed)?;
                        self.api_set_attribute(pl, flag, Attr::Bool(true))?;
                    }
                } else {
                    self.api_send_message(
                        pl,
                        "You try to put the item on the stone, but it just moves off.",
                    )?;
                }
                Ok(true)
            }
            _ => Err(Error::Binding(format!("{lambda:?} is an on lambda"))),
        }
    }

    /// `PickupHandler.take(player, groundItem)`.
    fn ns_pickup(&mut self, p: &P, ground: &crate::world::ground_item::Handle) -> Result<()> {
        let taken = super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            crate::world::pickup::take(w, &manager, Some(&p.0), Some(ground))
        });
        self.inner.drain(p);
        taken.map(drop).map_err(bind)
    }

    /// The players within `distance` of `at` (RegionManager.getLocalPlayers), in node order.
    fn ns_local_players(&mut self, at: [i32; 3], distance: i32) -> Result<Vec<P>> {
        let mut near = Vec::new();
        let nodes: Vec<Node> = self.inner.players.keys().copied().collect();
        for node in nodes {
            let Some(loc) = self.inner.state.node_location(node).map_err(bind)? else {
                continue;
            };
            let [x, y, z] = loc.coordinates();
            if z == at[2]
                && (x - at[0]).abs() <= distance
                && (y - at[1]).abs() <= distance
                && let Some(p) = self.player_of(node)
            {
                near.push(p);
            }
        }
        Ok(near)
    }

    /// NSUtils.castBloom: false without a prayer point; handleVisuals, then each surrounding tile's rotting log,
    /// rotting branch or small bush within two tiles replaced by its fungus-bearing form.
    fn ns_cast_bloom(&mut self, p: &P) -> Result<bool> {
        let pl = &p.0;
        if self.prayer_points(pl)? < 1.0 {
            self.api_send_message(pl, "You don't have enough prayer points to do this.")?;
            return Ok(false);
        }
        // handleVisuals: decrementPrayerPoints(random(1, 3)), playAudio(CAST_BLOOM_1493), then
        // sendGlobalPositionGraphic(263, tile) on each surrounding tile.
        let drain = crate::world::content::random_between(self, 1, 3)?;
        self.decrement_prayer_points(pl, f64::from(drain))?;
        self.inner
            .queue_native(p, rs09_protocol::game::updates::synth_sound(1493, 1, 0));
        let at = self.ns_location_of(pl)?;
        let tiles = surrounding(at);
        for tile in tiles {
            for viewer in self.ns_local_players(tile, 15)? {
                self.send_positioned_graphic(&viewer, [263, 0, 0], tile);
                self.inner.drain(&viewer);
            }
        }
        let mut success = false;
        for tile in tiles {
            let Some(object) = ListenerHost::get_scenery(self, tile)? else {
                continue;
            };
            let id = ListenerHost::scenery_id(self, &object)?;
            let name = self.walk.scene.definitions.for_id(id).read().name.clone();
            let with = [
                ("Rotting log", 3509),
                ("Rotting branch", 3511),
                ("A small bush", 3513),
            ];
            for (wanted, replacement) in with {
                if name
                    .as_deref()
                    .is_some_and(|n| n.eq_ignore_ascii_case(wanted))
                    && self.prayer_points(pl)? >= 1.0
                {
                    let loc = ListenerHost::scenery_location(self, &object)?;
                    let within = loc[2] == at[2]
                        && (loc[0] - at[0]).abs() <= 2
                        && (loc[1] - at[1]).abs() <= 2;
                    if within {
                        ListenerHost::replace_scenery(self, &object, replacement, -1, None)?;
                        success = true;
                    }
                }
            }
        }
        Ok(success)
    }

    /// NSUtils.activatePouch(player, attacker).
    fn ns_activate_pouch(&mut self, p: &P, ghast: &P) -> Result<bool> {
        let pl = &p.0;
        let amount = self.api_amount_in_inventory(pl, DRUID_POUCH)?;
        if amount > 0
            && self.api_remove_item(pl, ItemArg::Id(DRUID_POUCH), ApiContainer::Inventory)?
        {
            if amount == 1 {
                self.api_add_item_or_drop(pl, DRUID_POUCH_EMPTY, 1)?;
            }
            // spawnProjectile(player, attacker, 268).
            let sent = self
                .projectile_speed_based(p, ghast, 268, 40, 36, 41, 5, 5.0)
                .map_err(bind)?;
            self.projectile_send(sent).map_err(bind)?;
            // submitWorldPulse(Pulse()): its first run is the next tick.
            let at = self.inner.ticks + 1;
            self.content.nature_spirit.ghast_pulses.push(GhastRun {
                player: p.clone(),
                ghast: ghast.clone(),
                count: 0,
                at,
            });
            return Ok(true);
        }
        Ok(false)
    }

    /// Runs the pouch pulses due this tick (`when (ticks++)`: 2 the graphic, 3 the ghast wakes).
    pub fn nature_spirit_ghast_pulses(&mut self) {
        let now = self.inner.ticks;
        let runs = std::mem::take(&mut self.content.nature_spirit.ghast_pulses);
        for mut run in runs {
            if run.at > now {
                self.content.nature_spirit.ghast_pulses.push(run);
                continue;
            }
            if !self.inner.node_active(run.ghast.node()) {
                continue;
            }
            let result = (|| -> Result<bool> {
                match run.count {
                    2 => {
                        let gfx = Gfx {
                            id: 269,
                            height: 125,
                            delay: 0,
                        };
                        self.api_visualize(Actor::Npc(&run.ghast), Anim::new(-1), gfx)?;
                        Ok(false)
                    }
                    3 => {
                        let id = self
                            .inner
                            .npcs
                            .rows
                            .get(&run.ghast.node())
                            .map(|r| r.id)
                            .ok_or(Error::Null)?;
                        self.npc_transform(run.ghast.node(), id + 1).map_err(bind)?;
                        if self.inner.players.contains_key(&run.player.node()) {
                            self.combat_attack(&run.ghast, &run.player).map_err(bind)?;
                            self.inner.drain(&run.player);
                        }
                        let now = self.inner.ticks;
                        self.content
                            .nature_spirit
                            .woke
                            .insert(run.ghast.node(), now);
                        Ok(true)
                    }
                    _ => Ok(false),
                }
            })();
            match result {
                Ok(false) => {
                    run.count += 1;
                    run.at = now + 1;
                    self.content.nature_spirit.ghast_pulses.push(run);
                }
                Ok(true) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("Nature Spirit's pouch pulse failed: {e:?}")),
            }
        }
    }

    /// The handleTickActions own parts of FillimanTarlockNPC (its poofClear after 100 ticks) and MortMyreGhastNPC
    /// (the life siphon, the return to sleep); `None` for another NPC. The kernel's tick is their super call.
    pub fn nature_spirit_npc_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let node = npc.node();
        if let Some(ticks) = self.content.nature_spirit.fillimans.get_mut(&node) {
            let spawned = *ticks;
            *ticks += 1;
            if spawned > 100 {
                self.content.nature_spirit.fillimans.remove(&node);
                self.walk.hunter.implings.poofs.push((node, 0));
            }
            return Some(Ok(()));
        }
        let id = self.inner.npcs.rows.get(&node).map(|r| r.id)?;
        // The class is the spawn's (MortMyreGhastNPC for 1052), whatever id it has been transformed to: a
        // double transformation (1052 -> 1053 -> Ulizius 1054, the pouch race) still ticks and returns to sleep.
        let original = self
            .content
            .spawning
            .original
            .get(&node)
            .copied()
            .unwrap_or(id);
        if original != GHAST && id != GHAST && id != GHAST_AWAKE {
            return None;
        }
        let result = self.ns_ghast_tick(npc, id);
        Some(
            result
                .map_err(|e| crate::world::npc::Error::Binding(format!("MortMyreGhastNPC: {e:?}"))),
        )
    }

    fn ns_ghast_tick(&mut self, npc: &P, id: i32) -> Result<()> {
        if id == GHAST && crate::world::content::everyday::roll(self, 35)? {
            let at = self.ns_location_of(&npc.0)?;
            let mut players = Vec::new();
            for p in self.ns_local_players(at, 5)? {
                if !crate::world::npc_behaviour::combat::in_combat(self, &p).map_err(bind)? {
                    players.push(p);
                }
            }
            if !players.is_empty() {
                let i = self.random_next_int(players.len() as i32)? as usize;
                let player = players.swap_remove(i);
                // The MovementPulse's body (the walk to the player is not run: the module's deviations).
                self.api_animate(Actor::Npc(npc), Anim::new(1093), false)?;
                let result = self.ns_life_siphon(&player, npc);
                self.inner.drain(&player);
                result?;
            }
        } else {
            let woke = self
                .content
                .nature_spirit
                .woke
                .get(&npc.node())
                .copied()
                .unwrap_or(0);
            let transformed = self.inner.ticks - woke;
            if !crate::world::npc_behaviour::combat::in_combat(self, npc).map_err(bind)?
                && transformed > 10
            {
                self.ns_re_transform(npc)?;
            }
        }
        Ok(())
    }

    /// NPC.reTransform(): back to the ghast's original id (1052) unless already it.
    fn ns_re_transform(&mut self, npc: &P) -> Result<()> {
        if self.inner.npcs.rows.get(&npc.node()).map(|r| r.id) != Some(GHAST) {
            self.npc_transform(npc.node(), GHAST).map_err(bind)?;
        }
        Ok(())
    }

    /// MortMyreGhastNPC.attemptLifeSiphon(player).
    fn ns_life_siphon(&mut self, p: &P, ghast: &P) -> Result<()> {
        let pl = &p.0;
        if self.ns_activate_pouch(p, ghast)? {
            return Ok(());
        }
        let mut has_food = false;
        let items: Vec<i32> = {
            let items = self.inner.canonical(p).player.inventory().items();
            let items = items.read();
            items.iter().flatten().map(|i| i.read().id()).collect()
        };
        let table = self.round.eat.table.clone();
        for id in items {
            use crate::world::consumables::Kind;
            let food = table.lookup(id).is_some_and(|row| {
                matches!(
                    table.rows[row].consumable.kind,
                    Kind::Food | Kind::Cake | Kind::HalfableFood
                )
            });
            if food {
                has_food = true;
                if self.api_remove_item(pl, ItemArg::Id(id), ApiContainer::Inventory)? {
                    self.api_add_item(pl, ROTTEN_FOOD, 1, ApiContainer::Inventory)?;
                }
                self.api_send_message(
                    pl,
                    "You feel something attacking your backpack, and smell a terrible stench.",
                )?;
                break;
            }
        }
        // playAudio(player, Sounds.GHAST_ATTACK_433).
        self.inner
            .queue_native(p, rs09_protocol::game::updates::synth_sound(433, 1, 0));
        if !has_food && crate::world::content::everyday::roll(self, 3)? {
            self.api_send_message(pl, "An attacking Ghast just misses you.")?;
        } else if !has_food {
            let hit = crate::world::content::random_between(self, 3, 6)?;
            crate::world::combat_pulse::impact::manual_hit(
                self,
                p,
                Some(p),
                hit,
                Some(crate::world::combat_pulse::HitsplatType::Normal),
            )
            .map_err(bind)?;
            self.api_send_message(pl, "A supernatural force draws energy from you.")?;
        }
        Ok(())
    }

    /// MortMyreGhastNPC.finalizeDeath after NPC's: for 1053, reTransform, and for a player killer the ghast count,
    /// 30 Prayer experience and the `woke` attribute removed. `None` for another NPC.
    pub fn nature_spirit_ghast_death(&mut self, npc: &P, killer: &P) -> Option<Result<()>> {
        if self.inner.npcs.rows.get(&npc.node()).map(|r| r.id) != Some(GHAST_AWAKE) {
            return None;
        }
        let result = (|| {
            self.ns_re_transform(npc)?;
            if self.inner.is_player_node(killer.node()) {
                let k = &killer.0;
                let kc = get_attribute_int(self, k, ns::GHASTS_KILLED, 0)? + 1;
                self.api_set_attribute(k, ns::GHASTS_KILLED_SAVE, Attr::Int(kc))?;
                let message = match get_attribute_int(self, k, ns::GHASTS_KILLED, 0)? {
                    1 => "That's one down, two more to go.",
                    2 => "Two down, only one more to go.",
                    3 => "That's it! I've killed all 3 Ghasts!",
                    _ => "",
                };
                if !message.is_empty() {
                    self.api_send_message(k, message)?;
                }
                self.api_reward_xp(k, PRAYER, 30.0)?;
                self.content.nature_spirit.woke.remove(&npc.node());
                self.inner.drain(killer);
            }
            Ok(())
        })();
        Some(result)
    }

    /// warningInterface's `on(580)`: `None` for another callback.
    pub fn nature_spirit_warning_button(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: i32,
    ) -> Option<R<bool>> {
        callback.value::<NsWarning>()?;
        let p = P(owner.clone());
        let result = (|| -> Result<bool> {
            match button {
                17 => {
                    let gate = self
                        .content
                        .nature_spirit
                        .swamp_gates
                        .get(&p.node())
                        .cloned();
                    if let Some(gate) = gate {
                        ListenerHost::handle_autowalk_door(self, owner, Some(&gate))?;
                        self.api_send_message(
                            owner,
                            "You walk into the gloomy atmosphere of Mort Myre.",
                        )?;
                    }
                    self.api_close_interface(owner)?;
                }
                18 => self.api_close_interface(owner)?,
                _ => {}
            }
            self.content.nature_spirit.swamp_gates.remove(&p.node());
            Ok(true)
        })();
        self.inner.drain(&p);
        Some(result.map_err(|e| format!("warningInterface: {e:?}")))
    }
}

/// `location.surroundingTiles`.
fn surrounding([x, y, z]: [i32; 3]) -> [[i32; 3]; 8] {
    [
        (-1, -1),
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
    ]
    .map(|(dx, dy)| [x + dx, y + dy, z])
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
