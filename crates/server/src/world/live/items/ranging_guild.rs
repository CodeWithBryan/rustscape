//! The Ranging Guild in the live world (`world::ranging_guild`, corpus
//! `fixtures/ranging-guild`): the rest of RangingGuildPlugin's
//! `newInstance` after its scenery handler (world::guild_doors puts that
//! on the definitions): the seven dialogue plugins it initialises, as
//! native DialoguePlugins of the interpreter's registry; WarningInterface
//! on component 564 (the tower ladder's warning); TowerArcher (688-691),
//! which overrides nothing, so those NPCs stay the plain NPCs; and
//! ArcheryCompetitionPulse, run on the player's pulse manager when the
//! guild door binding's "fire-at" passes its checks.
//!
//! [`Ranger`] answers the library's Host: the plugin's interpreter
//! (`sendDialogues`, `sendOptions`, `close`), `npc.openShop`,
//! `TanningProduct.open`, `Skillcape.isMaster`/`purchase`
//! (super::super::skillcapes), the canonical containers, the canonical
//! profile's archery fields, the Seers' Village diary, ClimbActionHandler,
//! the interface manager, `RegionManager.getLocalNPCs` and NPC chat, the
//! combat properties (attack speed, bonuses, the prayer's skill bonus),
//! `Projectile.transform(player, location)` and `send` over the combat
//! projectiles, the lock, the animator, the experience, the varps and the
//! world's shared generator.
//!
//! Not reproduced: the pulse sets its end height and location on
//! `Ammunition.get(882)`'s one shared projectile, which the original keeps
//! for every later bronze arrow; here the shot's projectile is a copy.
use super::super::{P, host::Live};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        action_locks,
        animation::Animation,
        combat_pulse as cp, combat_swing,
        content::{self, Container, Services as _},
        dialogue::{self as d, Arg, FacialExpression, Plugin, PluginBody},
        ranging_guild::{
            self as rg, CompetitionPulse, Dialogue, Error, Expr, Held, Host, OpenArg, Result,
            Speaker, Talk,
        },
    },
};
use std::{any::Any, sync::Mutex};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// WarningInterface on component 564.
#[derive(Clone, Copy, Debug)]
pub struct WarningPlugin;
impl crate::world::component_objects::NativeObject for WarningPlugin {}

/// `player.setAttribute("ladder", node)`: the ladder scenery.
pub struct Ladder(pub i32);
impl std::fmt::Display for Ladder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Scenery {}", self.0)
    }
}

/// The running competition pulses: the pulse object, its player's node
/// and the pulse's state.
#[derive(Default)]
pub struct RangingWorld {
    pub pulses: Vec<(pulses::Handle, usize, CompetitionPulse)>,
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Friendly => FacialExpression::Friendly,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
        Expr::OldNormal => FacialExpression::OldNormal,
    }
}

fn held(h: Held) -> Container {
    match h {
        Held::Inventory => Container::Inventory,
        Held::Equipment => Container::Equipment,
        Held::Bank => Container::Bank,
    }
}

/// `world::ranging_guild`'s host: the player and, in a dialogue, the plugin.
pub struct Ranger<'a> {
    pub live: &'a mut Live,
    pub p: Option<P>,
    pub plugin: Option<Plugin<Live>>,
}
impl Ranger<'_> {
    fn p(&self) -> Result<P> {
        self.p.clone().ok_or(Error::Null)
    }
    fn this(&self) -> Result<Plugin<Live>> {
        self.plugin.clone().ok_or(Error::Null)
    }
    fn item(&mut self, id: i32, amount: i32) -> Result<<Live as d::Host>::Item> {
        content::lumbridge::tutors::Host::constant_item(self.live, id, amount).map_err(fail)
    }
    fn drained<T>(&mut self, r: Result<T>) -> Result<T> {
        if let Some(p) = &self.p {
            self.live.inner.drain(p);
        }
        r
    }
}

impl Host for Ranger<'_> {
    type Npc = P;
    fn scenery_handler(&mut self, _: i32, _: &str) -> Result<()> {
        // world::guild_doors' install put RangingGuildPlugin's handler on
        // these keys (Live::install_guild_doors).
        Ok(())
    }
    fn add_dialogue(&mut self, _: i32, dialogue: Dialogue) -> Result<()> {
        let registry = self.live.round.talk.registry.clone();
        Plugin::prototype(RangerDialogue::new(dialogue))
            .init(self.live, &registry)
            .map_err(fail)
    }
    fn warning_plugin(&mut self, id: i32) -> Result<()> {
        self.live.inner.registry.for_id(id).write().plugin =
            Some(crate::world::component_objects::Plugin::new(WarningPlugin));
        Ok(())
    }
    fn define_tower_archer(&mut self, _: &[i32]) -> Result<()> {
        // TowerArcher overrides nothing of AbstractNPC: the NPCs it claims
        // are constructed as the plain NPCs they already are.
        Ok(())
    }
    fn send_dialogues(&mut self, who: Speaker, expr: Option<Expr>, lines: &[&str]) -> Result<()> {
        let this = self.this()?;
        let text = content::java_plugin::lines(lines);
        let sent = match who {
            Speaker::Player => {
                content::java_plugin::player(self.live, &this, expr.map(expression), &text)
            }
            Speaker::Npc(_) => {
                content::java_plugin::npc(self.live, &this, expr.map(expression), &text)
            }
            Speaker::Id(id) => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                interpreter
                    .send_dialogues(
                        self.live,
                        id,
                        FacialExpression::or_unset(expr.map(expression)),
                        false,
                        &text,
                    )
                    .map(|_| ())
            }
        };
        self.drained(sent.map_err(fail))
    }
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        let this = self.this()?;
        let sent = content::java_plugin::options(self.live, &this, title, options).map_err(fail);
        self.drained(sent)
    }
    fn close(&mut self) -> Result<()> {
        let this = self.this()?;
        let closed = this.end(self.live).map_err(fail);
        self.drained(closed)
    }
    fn open_shop(&mut self, _: i32) -> Result<()> {
        let this = self.this()?;
        let npc = this.npc().ok_or(Error::Null)?;
        let p = self.p()?;
        let opened = self.live.open_shop(&npc, &p.0).map(|_| ()).map_err(fail);
        self.drained(opened)
    }
    fn tanning_open(&mut self, npc: i32) -> Result<()> {
        let p = self.p()?;
        let opened = content::global::tanners::Host::tanning_product_open(self.live, &p.0, npc)
            .map_err(fail);
        self.drained(opened)
    }
    fn is_master(&mut self, skill: i32) -> Result<bool> {
        // Skillcape.isMaster: the static level is 99.
        let p = self.p()?;
        let level = combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)?;
        Ok(level == 99)
    }
    fn purchase(&mut self, skill: i32) -> Result<bool> {
        let p = self.p()?;
        let bought = self.live.purchase_skillcape(&p, skill).map_err(fail);
        self.drained(bought)
    }
    fn amount(&mut self, h: Held, id: i32) -> Result<i32> {
        let p = self.p()?;
        self.live.container_amount(&p.0, held(h), id).map_err(fail)
    }
    fn add(&mut self, h: Held, id: i32, amount: i32) -> Result<bool> {
        let p = self.p()?;
        let item = self.item(id, amount)?;
        let added = self.live.container_add(&p.0, held(h), &item).map_err(fail);
        self.drained(added)
    }
    fn remove(&mut self, h: Held, id: i32, amount: i32) -> Result<bool> {
        let p = self.p()?;
        if h == Held::Equipment {
            // The equipment's listener is the EquipmentListener: the change
            // goes through its context (super::super::equipment).
            let item = Shared::new(crate::inventory::item::Item::new(
                id,
                amount,
                1000,
                &self.live.inner.items,
            ));
            let removed = super::super::equipment::remove(self.live, &p, &item).map_err(fail);
            return self.drained(removed);
        }
        let item = self.item(id, amount)?;
        let removed = self
            .live
            .container_remove(&p.0, held(h), &item)
            .map_err(fail);
        self.drained(removed)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        let p = self.p()?;
        let sent = self.live.inner.message(&p, text).map_err(fail);
        self.drained(sent)
    }
    fn dispatch_message(&mut self, text: &str) -> Result<()> {
        self.message(text)
    }
    fn archery_targets(&mut self) -> Result<i32> {
        let p = self.p()?;
        self.live
            .inner
            .with_profile(&p, |f| f.flags.archery_targets)
            .map_err(fail)
    }
    fn set_archery_targets(&mut self, value: i32) -> Result<()> {
        let p = self.p()?;
        self.live
            .inner
            .with_profile(&p, |f| f.flags.archery_targets = value)
            .map_err(fail)
    }
    fn archery_total(&mut self) -> Result<i32> {
        let p = self.p()?;
        self.live
            .inner
            .with_profile(&p, |f| f.flags.archery_total)
            .map_err(fail)
    }
    fn set_archery_total(&mut self, value: i32) -> Result<()> {
        let p = self.p()?;
        self.live
            .inner
            .with_profile(&p, |f| f.flags.archery_total = value)
            .map_err(fail)
    }
    fn diary_completed(&mut self, level: i32, task: i32) -> Result<bool> {
        let p = self.p()?;
        self.live
            .diary_is_complete(&p.0, "SEERS_VILLAGE", level, task)
            .map_err(fail)
    }
    fn diary_finish(&mut self, level: i32, task: i32) -> Result<()> {
        let p = self.p()?;
        let done = self
            .live
            .diary_finish_task(&p, "SEERS_VILLAGE", level, task)
            .map_err(fail);
        self.drained(done)
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        let p = self.p()?;
        combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn climb(&mut self, destination: [i32; 3]) -> Result<()> {
        let p = self.p()?;
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            None,
            destination,
            &[],
        );
        self.drained(climbed.map_err(fail))
    }
    fn close_interface(&mut self) -> Result<()> {
        let p = self.p()?;
        let closed = crate::world::player_death::Host::close_interface(self.live, &p.0)
            .map(|_| ())
            .map_err(fail);
        self.drained(closed)
    }
    fn local_npcs(&mut self, at: [i32; 3]) -> Result<Vec<(P, i32)>> {
        // RegionManager.getLocalNPCs(location): MapDistance.RENDERING, 15.
        let location = crate::world::doors::Location::new(at[0], at[1], at[2]);
        let npcs = crate::world::zone_impls::Host::local_npcs(self.live, Some(&location), 15)
            .map_err(fail)?;
        Ok(npcs
            .into_iter()
            .filter_map(|n| {
                let id = self.live.inner.npcs.rows.get(&n.node).map(|r| r.id)?;
                Some((P(n), id))
            })
            .collect())
    }
    fn npc_chat(&mut self, npc: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(npc.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn attack_speed(&mut self) -> Result<i32> {
        let p = self.p()?;
        cp::Host::attack_speed(self.live, &p).map_err(fail)
    }
    fn range_strength(&mut self) -> Result<i32> {
        let p = self.p()?;
        let bonuses = combat_swing::Host::bonuses(self.live, &p).map_err(fail)?;
        bonuses
            .and_then(|b| b.get(14).copied())
            .ok_or_else(|| Error::Binding("Properties.getBonuses()[14]".into()))
    }
    fn prayer_bonus(&mut self, skill: i32) -> Result<f64> {
        let p = self.p()?;
        combat_swing::Host::prayer_skill_bonus(self.live, &p, skill).map_err(fail)
    }
    fn fire_projectile(&mut self, ammo: i32, at: [i32; 3], height: i32) -> Result<()> {
        let p = self.p()?;
        let template = self
            .live
            .inner
            .combat
            .ranged
            .ammunition
            .get(&ammo)
            .map(|a| a.projectile)
            .ok_or(Error::Null)?;
        let location = crate::world::doors::Location::new(at[0], at[1], at[2]);
        let mut projectile = self
            .live
            .projectile_to_location(&template, &p, location)
            .ok_or(Error::Null)?;
        projectile.end_height = height;
        self.live.projectile_send(projectile).map_err(fail)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        let p = self.p()?;
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let p = self.p()?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn add_experience(&mut self, skill: i32, experience: f64) -> Result<()> {
        let p = self.p()?;
        let added = cp::Host::add_experience(self.live, &p, skill, experience, true).map_err(fail);
        self.drained(added)
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        // Player.debug: a message to a debugging administrator.
        let p = self.p()?;
        if d::Host::is_debug(self.live, &p.0).map_err(fail)? {
            self.message(text)?;
        }
        Ok(())
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        Ok(crate::world::drop_tables::random::random(
            &mut self.live.inner.generators,
            max,
        ))
    }
    fn random_sign(&mut self, value: i32) -> Result<i32> {
        let keep = crate::world::drop_tables::random::Source::next_boolean(
            &mut self.live.inner.generators,
        );
        Ok(if keep { value } else { -value })
    }
    fn open_component(&mut self, id: i32) -> Result<()> {
        let p = self.p()?;
        let opened = crate::world::player_death::Host::open_component(self.live, &p.0, id)
            .map(|_| ())
            .map_err(fail);
        self.drained(opened)
    }
    fn set_varp(&mut self, index: i32, value: i32) -> Result<()> {
        let p = self.p()?;
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, false)
            })
            .map(|_| ())
            .map_err(fail);
        self.drained(set)
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        let p = self.p()?;
        let sent = self
            .live
            .inner
            .text(&p, text, interface, child)
            .map_err(fail);
        self.drained(sent)
    }
}

fn binding(e: Error) -> d::Error {
    match e {
        Error::Cast => d::Error::Cast,
        Error::Null => d::Error::Null,
        Error::Binding(text) => d::Error::Binding(text),
    }
}

/// One of RangingGuildPlugin's dialogue classes as a native DialoguePlugin:
/// its class and its `stage`/`npc` fields.
pub struct RangerDialogue {
    dialogue: Dialogue,
    talk: Mutex<Talk>,
}
impl RangerDialogue {
    fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            talk: Mutex::new(Talk::new(dialogue)),
        }
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Talk, &mut Ranger<'_>) -> Result<T>,
    ) -> d::Result<T> {
        let p = this.player().map(P);
        let mut talk = *self.talk.lock().map_err(|_| d::Error::Null)?;
        let mut ranger = Ranger {
            live: host,
            p: p.clone(),
            plugin: Some(this.clone()),
        };
        let result = f(&mut talk, &mut ranger);
        if let Some(p) = &p {
            host.inner.drain(p);
        }
        *self.talk.lock().map_err(|_| d::Error::Null)? = talk;
        this.set_stage(talk.stage);
        result.map_err(binding)
    }
}
impl PluginBody<Live> for RangerDialogue {
    fn class_name(&self) -> &str {
        self.dialogue.class_name()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(self.dialogue.ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RangerDialogue::new(self.dialogue)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let arg = match args.first() {
            Some(Arg::Npc(npc)) => {
                let id = d::Host::npc_id(host, npc)?;
                OpenArg::Npc(id)
            }
            Some(Arg::Int(key)) => OpenArg::Key(*key),
            Some(_) => return Err(d::Error::Cast),
            None => return Err(d::Error::Index),
        };
        if matches!(arg, OpenArg::Npc(_))
            && matches!(
                self.dialogue,
                Dialogue::Doorman | Dialogue::Armour | Dialogue::Tribal | Dialogue::Bows
            )
        {
            // `npc = (NPC) args[0]`.
            content::java_plugin::npc_arg(this, args)?;
        }
        self.run(host, this, |talk, h| talk.open(h, arg))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |talk, h| talk.handle(h, button))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    /// RangingGuildPlugin's `newInstance` after its scenery lines (those are
    /// world::guild_doors'), if the class scan names it.
    pub fn install_ranging_guild(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&rg::CLASS) {
            return Ok(());
        }
        let mut host = Ranger {
            live: self,
            p: None,
            plugin: None,
        };
        rg::new_instance(&mut host).map_err(|e| format!("{}: {e:?}", rg::CLASS))
    }

    /// `WarningInterface.handle(player, component, opcode, button, slot,
    /// itemId)`.
    pub fn ranging_warning_button(&mut self, p: &P, button: i32) -> Result<bool> {
        let mut host = Ranger {
            live: self,
            p: Some(p.clone()),
            plugin: None,
        };
        let handled = rg::warning_button(&mut host, button);
        self.inner.drain(p);
        handled
    }

    /// `player.setAttribute("ladder", node)`.
    pub fn ranging_ladder_attribute(&mut self, p: &P, id: i32) {
        self.inner.canonical(p).player.attributes().set_value(
            "ladder",
            Some(crate::player::attributes::AttributeValue::Object(
                std::sync::Arc::new(Ladder(id)),
            )),
        );
    }

    /// `player.getPulseManager().run(new ArcheryCompetitionPulse(player,
    /// target))`: `Pulse(1, player, object)`.
    pub fn run_archery_pulse(&mut self, p: &P, target: [i32; 3]) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            "content.region.kandarin.seers.handlers.RangingGuildPlugin$ArcheryCompetitionPulse"
                .into(),
        ));
        let submitted = self
            .run_content_pulse(p, handle.clone(), |_| true)
            .map_err(Error::Binding)?;
        if submitted {
            let owner = p.node();
            self.round
                .ranging
                .pulses
                .push((handle, owner, CompetitionPulse::new(target)));
        }
        Ok(())
    }

    /// A competition pulse by identity: `Some` with whether the runner
    /// drops it.
    pub fn ranging_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.ranging.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            // The player left: the pulse ends.
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(fail(e))),
        };
        let mut host = Ranger {
            live: self,
            p: Some(p.clone()),
            plugin: None,
        };
        let result = task.pulse(&mut host);
        self.inner.drain(&p);
        match result {
            Ok(false) => self.round.ranging.pulses.push((handle, owner, task)),
            _ => pulses::stop_base(&handle),
        }
        Some(result)
    }
}
