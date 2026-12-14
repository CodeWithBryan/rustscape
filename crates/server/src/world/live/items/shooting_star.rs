//! Shooting stars in the live world (`world::shooting_star`, corpus
//! `fixtures/shooting-star`): ShootingStarPlugin's tick listener, login
//! message, listeners (the noticeboard's "read", the stars' "mine" and
//! "prospect", the ring's "rub" and "operate") and commands (`::tostar`,
//! `::submit`, `::resetsprite`), ShootingStarMiningPulse on the player's
//! pulse manager, StarSpriteDialogue (NPC 8091), the ring's DialogueFile,
//! the StarBonus timer (`timers::content::Kind::StarBonus`) and
//! StarChartPlugin's "look-at" on the six charts.
//!
//! The library's `Host` is this world itself. Answered differently, by
//! name (docs/shooting-stars.md):
//! - ServerStore: the three archives the classes use ("shooting-star",
//!   "daily-star-ring", "daily-shooting-star") are this world's, in memory:
//!   they start empty (the live world reads no start-up store) and are
//!   never saved (archive writes are not ported), so a restart starts a new
//!   first star.
//! - The star sprite: `NPC(8091)` is one object in the original, moved and
//!   re-initialised for every star; here each spawn makes a new runtime NPC
//!   at the star's location and each clear removes it.
//! - ShootingStarBot (the bots are not ported): `ShootingStarBot.new()` is
//!   a named skip and the three bots of a star are placeholders that are
//!   never idle and never mining, so nothing activates or sleeps them.
//! - StarChartPlugin's ComponentPlugin on interface 104 (its `handle`
//!   answers true for every button and does nothing) is not installed.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    player::attributes::AttributeValue,
    pulses,
    world::{
        animation::{Animation, Priority},
        content::java_plugin::lines,
        dialogue::{self as d, Arg, FacialExpression, File, FileBody, Plugin, PluginBody, text},
        doors::{self, Location},
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container as Held,
        player_walk::NodeHandle,
        scenery::{self as builder, ReplaceMode},
        shooting_star::{
            self as ss, Attr, Error, Expr, Loc, MiningPulse, Result, RingDialogue, Stars, Stored,
            sprite,
        },
    },
};
use std::collections::BTreeMap;

/// The classes the scans name.
pub const PLUGIN_CLASS: &str = "content.global.activity.shootingstar.ShootingStarPlugin";
pub const SPRITE_CLASS: &str = "content.global.activity.shootingstar.StarSpriteDialogue";
pub const CHART_CLASS: &str = "content.global.activity.shootingstar.StarChartPlugin";
const CHART_OPTIONS_CLASS: &str =
    "content.global.activity.shootingstar.StarChartPlugin$StarChartOptions";
/// ShootingStarMiningPulse.
const PULSE_CLASS: &str = "content.global.activity.shootingstar.ShootingStarMiningPulse";
/// The `on` lambdas of `defineListeners`, in source order.
const READ_LAMBDA: &str =
    "content.global.activity.shootingstar.ShootingStarPlugin$defineListeners$1";
const MINE_LAMBDA: &str =
    "content.global.activity.shootingstar.ShootingStarPlugin$defineListeners$2";
const PROSPECT_LAMBDA: &str =
    "content.global.activity.shootingstar.ShootingStarPlugin$defineListeners$3";
const RING_LAMBDA: &str =
    "content.global.activity.shootingstar.ShootingStarPlugin$defineListeners$4";
/// The ring's DialogueFile (a local class of the ring's lambda).
const RING_CLASS: &str = "RingDialogue";

/// One of ShootingStarPlugin's `on` lambdas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StarOn {
    Read,
    Mine,
    Prospect,
    Ring,
}
impl crate::world::component_objects::NativeObject for StarOn {}

/// One `on` registration: the ids, the type, the options, the lambda and
/// its handler.
type ListenerRow<'a> = (&'a [i32], i32, Vec<Vec<u16>>, &'a str, StarOn);

/// StarChartOptions on the charts' definitions.
pub struct StarChartOptions;
impl option_handler::NativeOptionHandler for StarChartOptions {}

/// The dialogue being handled while the library speaks: the sprite's
/// plugin or the ring's file.
#[derive(Clone)]
enum Talking {
    Plugin(Plugin<Live>),
    File(File<Live>),
}

/// The shooting stars' state in this world.
#[derive(Default)]
pub struct StarWorld {
    /// ShootingStarPlugin's companion (none until installed).
    pub stars: Option<Stars<Live>>,
    /// The ServerStore archives the classes use, in memory.
    pub archives: BTreeMap<String, BTreeMap<String, Stored>>,
    /// The star sprite's location (`npc.location = ...`) and its NPC while
    /// spawned.
    pub sprite_at: Option<Loc>,
    pub sprite: Option<NodeHandle>,
    /// The running mining pulses: the pulse object, the player's node and
    /// the pulse.
    pub pulses: Vec<(pulses::Handle, usize, MiningPulse<Live>)>,
    /// `ServerConstants.SHOOTING_STAR_RING`.
    pub ring_enabled: bool,
    talking: Option<Talking>,
    /// The ring's DialogueFile `ring` asked to open (the player and the
    /// warning flag): opened once the companion is back, since the file's
    /// first handler reads the star.
    pending_ring: Option<(P, bool)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Neutral => FacialExpression::Neutral,
        Expr::HalfAsking => FacialExpression::HalfAsking,
        Expr::Asking => FacialExpression::Asking,
        Expr::Friendly => FacialExpression::Friendly,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
    }
}

impl Live {
    fn star_player(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn star_inventory<T>(
        &mut self,
        p: &P,
        held: Held,
        f: impl FnOnce(
            &crate::inventory::container::Container,
            &crate::definitions::item::Registry,
        ) -> T,
    ) -> Result<T> {
        let node = Self::star_player(p);
        let container = Ctx(self).container(&node, held).map_err(fail)?;
        let items = self.inner.items.clone();
        Ok(f(&container, &items))
    }
    fn star_api<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> crate::world::content_api::Result<T>,
    ) -> Result<T> {
        let node = self.content_api_player(&p.0).map_err(fail)?;
        let result = self.with_content_api(|h| f(h, &node)).map_err(fail);
        self.inner.drain(p);
        result
    }
    fn talking(&self) -> Result<Talking> {
        self.round
            .stars
            .talking
            .clone()
            .ok_or_else(|| Error::Binding("a dialogue sender outside a dialogue".into()))
    }
    /// The companion, taken out for one call and put back.
    fn with_stars<T>(
        &mut self,
        f: impl FnOnce(&mut Stars<Live>, &mut Live) -> Result<T>,
    ) -> Result<T> {
        let mut stars = self
            .round
            .stars
            .stars
            .take()
            .ok_or_else(|| Error::Binding("ShootingStarPlugin's companion is in use".into()))?;
        let result = f(&mut stars, self);
        self.round.stars.stars = Some(stars);
        // `openDialogue(player, file)` runs the file's first handler
        // synchronously, and that handler reads the companion: open it now
        // that the companion is back (`ring` opens it as its last step).
        let pending = self.round.stars.pending_ring.take();
        let value = result?;
        if let Some((p, should_warn)) = pending {
            self.open_ring_file(&p, should_warn)?;
        }
        Ok(value)
    }
    fn open_ring_file(&mut self, p: &P, should_warn: bool) -> Result<()> {
        let file = File::new(RingFile { should_warn });
        let interpreter = self.interpreter_of(p);
        let opened = interpreter
            .open_file(self, Some(&file), &[])
            .map(|_| ())
            .map_err(fail);
        self.inner.drain(p);
        opened
    }
    fn quest_ordinal(quest: &str) -> Result<i32> {
        crate::world::live::quests::ordinal(quest).map_err(fail)
    }
}

impl ss::Host for Live {
    type Obj = doors::Handle;
    type Npc = ();
    type Bot = ();
    type Player = P;

    fn kotlin_random(&mut self, bound: i32) -> Result<i32> {
        Ok(self.inner.combat.kotlin_random(bound))
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        self.inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| fail("RandomFunction.RANDOM.nextInt"))
    }
    fn math_random(&mut self) -> Result<f64> {
        Ok(self.inner.generators.math_random())
    }

    fn store_get(&mut self, archive: &str, key: &str) -> Result<Option<Stored>> {
        Ok(self
            .round
            .stars
            .archives
            .get(archive)
            .and_then(|a| a.get(key))
            .cloned())
    }
    fn store_put(&mut self, archive: &str, key: &str, value: Stored) -> Result<()> {
        self.round
            .stars
            .archives
            .entry(archive.to_owned())
            .or_default()
            .insert(key.to_owned(), value);
        Ok(())
    }
    fn store_is_empty(&mut self, archive: &str) -> Result<bool> {
        Ok(self
            .round
            .stars
            .archives
            .get(archive)
            .is_none_or(BTreeMap::is_empty))
    }

    fn new_scenery(&mut self, id: i32, at: Option<Loc>) -> Result<doors::Handle> {
        let [x, y, z] = at.ok_or(Error::Null)?;
        // new Scenery(id, location): type 10, rotation 0.
        crate::world::scenery_node::construct(
            &mut self.walk.scene.definitions,
            id,
            Location::new(x, y, z),
            10,
            0,
            false,
        )
        .map_err(fail)
    }
    fn scenery_add(&mut self, object: &doors::Handle) -> Result<()> {
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::add(&mut world, Some(object), -1, None)
            .map(|_| ())
            .map_err(fail)
    }
    fn scenery_remove(&mut self, object: &doors::Handle) -> Result<bool> {
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::remove(&mut world, Some(object)).map_err(fail)
    }
    fn scenery_replace(&mut self, old: &doors::Handle, new: &doors::Handle) -> Result<bool> {
        let walk = &mut self.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(&mut world, Some(old), Some(new), ReplaceMode::default()).map_err(fail)
    }
    fn scenery_active(&mut self, object: &doors::Handle) -> Result<bool> {
        Ok(object.read().active)
    }

    fn new_npc(&mut self, _: i32) -> Result<()> {
        // `NPC(8091)`: made at each spawn (npc_init).
        Ok(())
    }
    fn npc_set_location(&mut self, _: &(), at: Option<Loc>) -> Result<()> {
        self.round.stars.sprite_at = at;
        Ok(())
    }
    fn npc_init(&mut self, _: &()) -> Result<()> {
        let [x, y, z] = self.round.stars.sprite_at.ok_or(Error::Null)?;
        let npc = self
            .npc_new_transient(ss::STAR_SPRITE, Some(Location::new(x, y, z)), None)
            .map_err(fail)?;
        self.npc_init(npc.node).map_err(fail)?;
        self.round.stars.sprite = Some(npc);
        Ok(())
    }
    fn npc_clear(&mut self, _: &()) -> Result<()> {
        if let Some(npc) = self.round.stars.sprite.take() {
            Live::npc_clear(self, &npc).map_err(fail)?;
        }
        Ok(())
    }

    fn new_bot(&mut self) -> Result<()> {
        self.inner
            .not_ported
            .skip("ShootingStarBot.new (the shooting star's bots: bot scripts are not ported)");
        Ok(())
    }
    fn bot_is_idle(&mut self, _: &()) -> Result<bool> {
        Ok(false)
    }
    fn bot_is_mining(&mut self, _: &()) -> Result<bool> {
        Ok(false)
    }
    fn bot_activate(&mut self, _: &(), _: bool) -> Result<()> {
        Err(Error::Binding(
            "not ported in the live world: ShootingStarBot.activate".into(),
        ))
    }
    fn bot_sleep(&mut self, _: &()) -> Result<()> {
        Err(Error::Binding(
            "not ported in the live world: ShootingStarBot.sleep".into(),
        ))
    }

    fn news(&mut self, text: &str) -> Result<()> {
        let repository = self.repository.clone();
        repository.send_default_news(self, text).map_err(fail)
    }
    fn dev_mode(&mut self) -> Result<bool> {
        Ok(self.inner.settings.dev_mode)
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.inner.ticks)
    }
    fn ring_enabled(&mut self) -> Result<bool> {
        Ok(self.round.stars.ring_enabled)
    }
    fn log_fine(&mut self, class: &str, text: &str) -> Result<()> {
        self.inner.log_line(format!("[{class}] FINE {text}"));
        Ok(())
    }

    fn username(&mut self, p: &P) -> Result<String> {
        Ok(self.inner.slot(p).name.clone())
    }
    fn is_artificial(&mut self, _: &P) -> Result<bool> {
        // Only the bots (not ported) are artificial.
        Ok(false)
    }
    fn static_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::static_level(self, p, skill).map_err(fail)
    }
    fn level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self, p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &P, skill: i32, xp: f64) -> Result<()> {
        let added = crate::world::combat_pulse::Host::add_experience(self, p, skill, xp, false);
        self.inner.drain(p);
        added.map_err(fail)
    }
    fn pickaxe(&mut self, p: &P) -> Result<Option<crate::world::gathering::tools::Tool>> {
        use super::woodcutting::{PLAYER, Target};
        self.gather_at(p, Target::None, "mining", |g| {
            crate::world::gathering::tools::get_pickaxe(g, PLAYER)
        })
        .map_err(fail)
    }
    fn animate(&mut self, p: &P, id: i32) -> Result<()> {
        // `Animation(id)` (MID), or SkillPulse.stop's `Animation(-1, HIGH)`.
        let animation = if id == -1 {
            Animation::with(-1, 0, Some(Priority::High))
        } else {
            Animation::new(id)
        };
        self.entity_visualize(p, Some(animation), None)
            .map_err(fail)
    }
    fn familiar_boost(&mut self, p: &P, skill: i32) -> Result<i32> {
        Ok(self
            .familiar_of_player(p.node())
            .map_or(0, |f| f.get_boost(skill)))
    }
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(fail)
    }
    fn send_dialogue(&mut self, p: &P, text_lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter_of(p);
        let sent = interpreter
            .send_dialogue(self, Some(&lines(text_lines)))
            .map(|_| ());
        self.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.interpreter_of(p);
        let sent = interpreter
            .send_options(self, Some(text(title)), &lines(options))
            .map(|_| ());
        self.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_item_message(&mut self, p: &P, item: i32, text_lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter_of(p);
        let sent = interpreter
            .send_item_message_id(self, item, &lines(text_lines))
            .map(|_| ());
        self.inner.drain(p);
        sent.map_err(fail)
    }
    fn api_dialogue(&mut self, p: &P, message: &str) -> Result<()> {
        self.content_send_dialogue(p, message).map_err(fail)
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        self.star_inventory(p, Held::Inventory, |c, _| c.free_slots())
    }
    fn contains(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        self.star_inventory(p, Held::Inventory, |c, _| c.contains(id, amount))
    }
    fn amount(&mut self, p: &P, id: i32) -> Result<i32> {
        self.star_inventory(p, Held::Inventory, |c, items| c.amount_id(id, items))
    }
    fn bank_amount(&mut self, p: &P, id: i32) -> Result<i32> {
        self.star_inventory(p, Held::Bank, |c, items| c.amount_id(id, items))
    }
    fn inventory_add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Self::star_player(p);
        Everyday(Ctx(self))
            .add_to_inventory(&node, id, amount)
            .map_err(fail)
    }
    fn inventory_add_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        // Container.add(item, player): `add(item, true, -1)`, else
        // `GroundItemManager.create(item, player)`; answers true.
        let node = Self::star_player(p);
        let mut everyday = Everyday(Ctx(self));
        if everyday.add_to_inventory(&node, id, amount).map_err(fail)? {
            return Ok(true);
        }
        let item = everyday.native(id, amount);
        let at = self.inner.state.node_location(p.node()).map_err(fail)?;
        self.ground_create(item, at, Some(p.0.clone()))
            .map_err(fail)?;
        Ok(true)
    }
    fn inventory_remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Self::star_player(p);
        let mut everyday = Everyday(Ctx(self));
        let item = everyday.native(id, amount);
        everyday.remove_from_inventory(&node, &item).map_err(fail)
    }
    fn has_an_item(&mut self, p: &P, id: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| api::items::has_an_item(h, n, &[id], false, false))
            .map(|found| found.container.is_some())
    }
    fn add_item_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| api::items::add_item_or_drop(h, n, id, amount))
    }
    fn in_inventory(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| api::items::in_inventory(h, n, id, amount))
    }
    fn in_bank(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| api::items::in_bank(h, n, id, amount))
    }
    fn in_equipment(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| api::items::in_equipment(h, n, id, amount))
    }
    fn remove_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, n, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn add_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        use crate::world::content_api as api;
        self.star_api(p, |h, n| {
            api::items::add_item(h, n, id, amount, api::Container::Inventory)
        })
    }
    fn attribute(&mut self, p: &P, key: &str, default: Attr) -> Result<Attr> {
        let attributes = self.inner.canonical(p).player.attributes();
        let key = key.strip_prefix("/save:").unwrap_or(key);
        match attributes.get(key) {
            None => Ok(default),
            Some(AttributeValue::Int(v)) => Ok(Attr::Int(v)),
            Some(AttributeValue::Bool(v)) => Ok(Attr::Bool(v)),
            Some(other) => Err(Error::Cast(other.java_string())),
        }
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: Attr) -> Result<()> {
        let attributes = self.inner.canonical(p).player.attributes();
        attributes.set_value(
            key,
            Some(match value {
                Attr::Int(v) => AttributeValue::Int(v),
                Attr::Bool(v) => AttributeValue::Bool(v),
            }),
        );
        Ok(())
    }
    fn increment_attribute(&mut self, p: &P, key: &str, amount: i32) -> Result<()> {
        // `setAttribute(key, getAttribute(key, 0) + amount)`.
        let attributes = self.inner.canonical(p).player.attributes();
        let read = key.strip_prefix("/save:").unwrap_or(key);
        let current = attributes
            .integer(read, 0)
            .map_err(|_| Error::Cast(read.to_owned()))?;
        attributes.set_value(key, Some(AttributeValue::Int(current.wrapping_add(amount))));
        Ok(())
    }
    fn interface_text(&mut self, p: &P, value: &str, iface: i32, child: i32) -> Result<()> {
        let sent = self.inner.text(p, value, iface, child).map_err(fail);
        self.inner.drain(p);
        sent
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        // ContentAPI openInterface: `interfaceManager.open(Component(id))`.
        self.open_component(p, id)
    }
    fn open_component(&mut self, p: &P, id: i32) -> Result<()> {
        let opened = crate::world::player_death::Host::open_component(self, &p.0, id).map_err(fail);
        self.inner.drain(p);
        opened
    }
    fn teleport(&mut self, p: &P, [x, y, z]: Loc, minigame: bool) -> Result<bool> {
        let location = Location::new(x, y, z);
        if !minigame {
            // INSTANT: `properties.teleportLocation = loc`.
            let actor = self.inner.state.actor(p.node()).map_err(fail)?;
            actor.queue.state.write().entity.teleport_location = Some(location);
            return Ok(true);
        }
        use crate::world::teleport::{self as tp, TeleportType};
        let sent = self
            .with_teleports(|h| {
                let manager = tp::Host::teleporter(h, p)?;
                manager.send_type(h, Some(&location), Some(TeleportType::Minigame))
            })
            .map_err(fail);
        self.inner.drain(p);
        sent
    }
    fn require_quest(&mut self, p: &P, quest: &str, message: &str) -> Result<bool> {
        let ordinal = Self::quest_ordinal(quest)?;
        let result = self
            .inner
            .quest_call(p, |h, me| {
                crate::world::quests::api::require_quest(h, me, ordinal, message)
            })
            .map_err(fail);
        self.inner.drain(p);
        result
    }
    fn has_requirement(&mut self, p: &P, quest: &str) -> Result<bool> {
        let ordinal = Self::quest_ordinal(quest)?;
        let result = self
            .inner
            .quest_call(p, |h, me| {
                crate::world::quests::api::has_requirement(h, me, ordinal, true)
            })
            .map_err(fail);
        self.inner.drain(p);
        result
    }
    fn open_ring_dialogue(&mut self, p: &P, file: RingDialogue) -> Result<()> {
        // Opened by with_stars once the companion is put back.
        self.round.stars.pending_ring = Some((p.clone(), file.should_warn));
        Ok(())
    }
    fn set_star_sprite_delay(&mut self, p: &P, value: i64) -> Result<()> {
        self.inner
            .with_profile(p, |profile| profile.saved.global.star_sprite_delay = value)
            .map_err(fail)
    }

    fn bonus_get_or_start(&mut self, p: &P) -> Result<()> {
        use crate::timers::content::{self as t, Kind};
        let started = self
            .with_timers(p, |natives, manager| {
                t::get_or_start(natives, manager, Kind::StarBonus, &[]).map(|_| ())
            })
            .map_err(fail);
        self.inner.drain(p);
        started
    }
    fn bonus_ticks(&mut self, p: &P) -> Result<i32> {
        use crate::timers::content::{self as t, Kind, State};
        self.with_timers(p, |natives, manager| {
            let timer = t::get(manager, Kind::StarBonus)?
                .ok_or_else(|| crate::timers::Error::Binding("no StarBonus timer".into()))?;
            natives.fields(&timer, |s| match s {
                State::StarBonus { ticks_left } => *ticks_left,
                _ => 0,
            })
        })
        .map_err(fail)
    }
    fn set_bonus_ticks(&mut self, p: &P, ticks: i32) -> Result<()> {
        use crate::timers::content::{self as t, Kind, State};
        self.with_timers(p, |natives, manager| {
            let timer = t::get(manager, Kind::StarBonus)?
                .ok_or_else(|| crate::timers::Error::Binding("no StarBonus timer".into()))?;
            natives.fields(&timer, |s| {
                if let State::StarBonus { ticks_left } = s {
                    *ticks_left = ticks;
                }
            })
        })
        .map_err(fail)
    }

    fn npc(&mut self, p: &P, text_lines: &[&str]) -> Result<()> {
        let sent = match self.talking()? {
            Talking::Plugin(plugin) => plugin.npc_lines(self, &lines(text_lines)),
            Talking::File(file) => file.npc_lines(self, &lines(text_lines)),
        };
        self.inner.drain(p);
        sent.map(|_| ()).map_err(fail)
    }
    fn player_lines(&mut self, p: &P, text_lines: &[&str]) -> Result<()> {
        let sent = match self.talking()? {
            Talking::Plugin(plugin) => plugin.player_lines(self, &lines(text_lines)),
            Talking::File(file) => file.player_lines(self, &lines(text_lines)),
        };
        self.inner.drain(p);
        sent.map(|_| ()).map_err(fail)
    }
    fn options(&mut self, p: &P, options: &[&str]) -> Result<()> {
        let sent = match self.talking()? {
            Talking::Plugin(plugin) => plugin.options(self, &lines(options)).map(|_| ()),
            Talking::File(file) => file.options(self, &lines(options), None),
        };
        self.inner.drain(p);
        sent.map_err(fail)
    }
    fn npcl(&mut self, p: &P, expr: Expr, message: &str) -> Result<()> {
        let (e, m) = (Some(expression(expr)), text(message));
        let sent = match self.talking()? {
            Talking::Plugin(plugin) => plugin.npcl(self, e, Some(&m)),
            Talking::File(file) => file.npcl(self, e, Some(&m)),
        };
        self.inner.drain(p);
        sent.map(|_| ()).map_err(fail)
    }
    fn playerl(&mut self, p: &P, expr: Expr, message: &str) -> Result<()> {
        let (e, m) = (Some(expression(expr)), text(message));
        let sent = match self.talking()? {
            Talking::Plugin(plugin) => plugin.playerl(self, e, Some(&m)),
            Talking::File(file) => file.playerl(self, e, Some(&m)),
        };
        self.inner.drain(p);
        sent.map(|_| ()).map_err(fail)
    }
    fn end(&mut self, p: &P) -> Result<()> {
        let ended = match self.talking()? {
            Talking::Plugin(plugin) => plugin.end(self),
            Talking::File(file) => file.end(self),
        };
        self.inner.drain(p);
        ended.map_err(fail)
    }
}

fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("shooting star dialogue: {other:?}")),
    }
}

/// StarSpriteDialogue on the native interpreter (key 8091).
pub struct SpriteDialogue;
impl SpriteDialogue {
    fn run<T>(
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Live, &P) -> Result<T>,
    ) -> d::Result<T> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let previous = host
            .round
            .stars
            .talking
            .replace(Talking::Plugin(this.clone()));
        let result = f(host, &p);
        host.round.stars.talking = previous;
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
}
impl PluginBody<Live> for SpriteDialogue {
    fn class_name(&self) -> &str {
        "StarSpriteDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![ss::STAR_SPRITE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, SpriteDialogue).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `npc = args[0] as NPC`.
        match args.first() {
            Some(Arg::Npc(npc)) => this.set_npc(Some(npc.clone())),
            Some(_) => return Err(d::Error::Cast),
            None => return Err(d::Error::Index),
        }
        let stage = Self::run(host, this, sprite::open)?;
        this.set_stage(stage);
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let mut stage = this.stage();
        Self::run(host, this, |live, p| {
            sprite::handle(live, p, &mut stage, button)
        })?;
        this.set_stage(stage);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The ring's DialogueFile: the warning flag taken when it was made; its
/// stage is the file's.
pub struct RingFile {
    should_warn: bool,
}
impl FileBody<Live> for RingFile {
    fn class_name(&self) -> &str {
        RING_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut ring = RingDialogue {
            stage: this.stage(host)?,
            should_warn: self.should_warn,
        };
        let previous = host
            .round
            .stars
            .talking
            .replace(Talking::File(this.clone()));
        let result = host.with_stars(|stars, live| ring.handle(stars, live, &p, button));
        host.round.stars.talking = previous;
        host.inner.drain(&p);
        result.map_err(dialogue_error)?;
        // The stage the handler left, unless it ended the file.
        if this.stage(host)? != ss::sprite::END_DIALOGUE {
            this.set_stage(host, ring.stage)?;
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// ShootingStarPlugin's companion (`ShootingStar()` and the tick
    /// delay), its listeners and StartupListener, StarSpriteDialogue's
    /// `init()` and StarChartPlugin's `newInstance`, each if the class
    /// scans name it.
    pub fn install_shooting_stars(&mut self, ring: bool) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        self.round.stars.ring_enabled = ring;
        if content.contains(&PLUGIN_CLASS) {
            let stars = Stars::new(self).map_err(|e| format!("{PLUGIN_CLASS}: {e:?}"))?;
            self.round.stars.stars = Some(stars);
            self.with_stars(|stars, live| stars.startup(live))
                .map_err(|e| format!("{PLUGIN_CLASS}.startup: {e:?}"))?;
            let casing = super::super::global::RootCasing;
            let registry = self.item_actions.listeners.clone();
            let option = |o: &str| -> Vec<u16> { o.encode_utf16().collect() };
            let scenery = listeners::Kind::Scenery.ordinal();
            let item = listeners::Kind::Item.ordinal();
            let rows: [ListenerRow<'_>; 4] = [
                (
                    &[ss::NOTICEBOARD],
                    scenery,
                    vec![option("read")],
                    READ_LAMBDA,
                    StarOn::Read,
                ),
                (
                    &ss::star_ids(),
                    scenery,
                    vec![option("mine")],
                    MINE_LAMBDA,
                    StarOn::Mine,
                ),
                (
                    &ss::star_ids(),
                    scenery,
                    vec![option("prospect")],
                    PROSPECT_LAMBDA,
                    StarOn::Prospect,
                ),
                (
                    &[ss::RING],
                    item,
                    vec![option("rub"), option("operate")],
                    RING_LAMBDA,
                    StarOn::Ring,
                ),
            ];
            for (ids, kind, options, lambda, on) in rows {
                registry
                    .add_ids(
                        &casing,
                        ids,
                        kind,
                        &options,
                        Function::new(FunctionKind::On, lambda, on),
                    )
                    .map_err(|e| format!("{PLUGIN_CLASS}: {e:?}"))?;
            }
        }
        if initializable.contains(&SPRITE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(SpriteDialogue)
                .init(self, &registry)
                .map_err(|e| format!("{SPRITE_CLASS}: {e:?}"))?;
        }
        if initializable.contains(&CHART_CLASS) {
            // StarChartOptions.newInstance: "option:look-at" on the charts.
            let plugin = option_handler::Handler::new(CHART_OPTIONS_CLASS, StarChartOptions);
            for id in ss::CHARTS {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    "option:look-at".to_owned(),
                    Property::OptionHandler(plugin.clone()),
                );
            }
            self.inner.not_ported.skip(
                "StarChartPlugin's ComponentPlugin on interface 104 (its handle does nothing)",
            );
        }
        Ok(())
    }

    /// ShootingStarPlugin.tick (the first of the scan's tick listeners).
    pub fn shooting_star_tick(&mut self) -> std::result::Result<(), String> {
        if self.round.stars.stars.is_none() {
            return Ok(());
        }
        self.with_stars(|stars, live| stars.tick(live))
            .map_err(|e| format!("ShootingStarPlugin.tick: {e:?}"))
    }

    /// ShootingStarPlugin.login.
    pub fn shooting_star_login(&mut self, p: &P) -> std::result::Result<(), String> {
        if self.round.stars.stars.is_none() {
            return Ok(());
        }
        let result = self
            .with_stars(|stars, live| stars.login(live, p))
            .map_err(|e| format!("ShootingStarPlugin.login: {e:?}"));
        self.inner.drain(p);
        result
    }

    /// `ShootingStarPlugin.getStar().ticks` (the telescope).
    pub fn shooting_star_ticks(&self) -> Option<i32> {
        self.round.stars.stars.as_ref().map(|s| s.star.ticks)
    }

    /// One of ShootingStarPlugin's `on` lambdas.
    pub fn shooting_star_on(&mut self, on: StarOn, player: &Node, node: &Node) -> Result<bool> {
        let Node::Player(player) = player else {
            return Err(Error::Cast("the player of a shooting star listener".into()));
        };
        let p = P(player.clone());
        let result = match on {
            StarOn::Read => self.with_stars(|stars, live| stars.read(live, &p)),
            StarOn::Prospect => self.with_stars(|stars, live| {
                stars.star.prospect(live, &p)?;
                Ok(true)
            }),
            StarOn::Ring => self.with_stars(|stars, live| stars.ring(live, &p)),
            StarOn::Mine => {
                let Node::Scenery(_) = node else {
                    return Err(Error::Cast("a star that is not scenery".into()));
                };
                self.run_star_pulse(&p).map(|()| true)
            }
        };
        self.inner.drain(&p);
        result
    }

    /// `star.mine(player)`: `player.pulseManager.run(
    /// ShootingStarMiningPulse(player, starObject, star))`.
    fn run_star_pulse(&mut self, p: &P) -> Result<()> {
        let mut pulse = self.with_stars(|stars, _| Ok(stars.star.mine(p)))?;
        // SkillPulse(player, node): `Pulse(1, player, node)`; the star's
        // active flag is read by the body below, the player leaving stops
        // the pulse (super::super::round).
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            PULSE_CLASS.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                started = live.with_stars(|stars, live| pulse.start(stars, live));
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round.stars.pulses.push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// A mining pulse by identity: `Some` with whether the runner drops it.
    /// `Pulse.update`: an inactive star stops the pulse before its body; a
    /// body that finishes or throws stops it.
    pub fn star_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.stars.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let done = self.with_stars(|stars, live| task.update(stars, live));
        match done {
            Ok(false) => {
                self.round.stars.pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            finished => {
                pulses::stop_base(&handle);
                Some(finished.map(|_| true))
            }
        }
    }

    /// A mining pulse a pulse manager stopped: its `stop()`.
    pub fn star_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Result<()>> {
        let pulses = &mut self.round.stars.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (_, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        Some(self.with_stars(|stars, live| task.stop(stars, live)))
    }

    /// The commands' bodies (`ShootingStarPlugin$defineCommands$1..3`).
    pub fn shooting_star_command(&mut self, lambda: u32, p: &P) -> Result<()> {
        let result = match lambda {
            1 => self.with_stars(|stars, live| stars.to_star(live, p)),
            2 => self.with_stars(|stars, live| stars.submit(live)),
            3 => self.with_stars(|stars, live| stars.reset_sprite(live, p)),
            other => Err(Error::Binding(format!("no command lambda {other}"))),
        };
        self.inner.drain(p);
        result
    }

    /// StarChartOptions.handle: `interfaceManager.open(Component(104))`.
    pub fn star_chart_handle(&mut self, p: &P) -> Result<bool> {
        ss::Host::open_component(self, p, ss::CHART_INTERFACE)?;
        Ok(true)
    }
}
