//! All Fired Up's beacon network in the live world (`world::all_fired_up`,
//! corpus `fixtures/all-fired-up`): AFUBeaconListeners' "add-logs" and
//! "light" on any scenery with those options, its three queued scripts
//! ([`super::super::scripts::Queued::AllFiredUp`]), the AFUTimer
//! (`timers::content::Kind::AfuTimer`, run through
//! [`Live::afu_timer_run`]), AFURepairClimbHandler's "repair" and "climb",
//! BeaconTenderDialogue (8065 to 8076) and KingRoaldDialogue (648, 2590,
//! 5838) with KingRoaldAFUMiniDialogue, each if the class scans name it
//! (KingRoaldDialogue: ShieldofArrav's `newInstance` defines it).
//!
//! [`Afu`] answers the library's Host over this world. Refused by name: the
//! two quest files King Roald opens that are not ported (KingRoaldAFUDialogue,
//! KingRoaldArravDialogue: the quests' dialogues are
//! not ported). The tender speaks as the child its morphing NPC shows the
//! player (`getShownNPC`, [`TenderDialogue`]). King Roald's
//! DialogueFile is kept in the plugin's fields ([`afu::Roald`]); the
//! interpreter's END_DIALOGUE check reads the plugin's stage, which
//! [`RoaldDialogue`] sets to END_DIALOGUE when the file or the plugin ends.
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    player::attributes::AttributeValue,
    world::{
        action_locks,
        all_fired_up::{
            self as afu, Error, Expr, Held, Host, Level, Loc, Quest, QuestFile, Result, Script,
            Speaker,
        },
        animation::Animation,
        component_objects::NativeObject,
        dialogue::{self as d, Arg, FacialExpression, Lines, Plugin, PluginBody},
        force_movement as fm,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container,
    },
};
use std::sync::Mutex;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// The listeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// AFUBeaconListeners' `on(SCENERY, "add-logs", "light")`.
    Beacon,
    /// AFURepairClimbHandler's "repair".
    Repair,
    /// AFURepairClimbHandler's "climb".
    Climb,
}
impl NativeObject for Lambda {}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Thinking => FacialExpression::Thinking,
        Expr::Angry => FacialExpression::Angry,
        Expr::Amazed => FacialExpression::Amazed,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
        Expr::Friendly => FacialExpression::Friendly,
        Expr::OldNormal => FacialExpression::OldNormal,
    }
}

/// `all_fired_up::Host` over the live world; the last ForceMovement run
/// (its `endAnimation` is set right after).
pub struct Afu<'a> {
    pub live: &'a mut Live,
    movement: Option<fm::Handle>,
    /// The tender's NPC and the child it shows the player
    /// (`(args[0] as NPC).getShownNPC(player)`), its speaker.
    shown: Option<(i32, i32)>,
}

impl<'a> Afu<'a> {
    pub fn new(live: &'a mut Live) -> Self {
        Self {
            live,
            movement: None,
            shown: None,
        }
    }
    fn container(&mut self, p: &P, held: Held) -> Result<crate::inventory::container::Container> {
        let held = match held {
            Held::Inventory => Container::Inventory,
            Held::Bank => Container::Bank,
            Held::Equipment => Container::Equipment,
        };
        Ctx(self.live)
            .container(&Node::Player(p.0.clone()), held)
            .map_err(fail)
    }
    fn ordinal(quest: Quest) -> Result<i32> {
        super::super::quests::ordinal(quest.name()).map_err(fail)
    }
}

impl Host for Afu<'_> {
    type P = P;
    fn level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self.live, p, skill).map_err(fail)
    }
    fn static_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::static_level(self.live, p, skill).map_err(fail)
    }
    fn location(&mut self, p: &P) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn amount(&mut self, p: &P, held: Held, id: i32) -> Result<i32> {
        let container = self.container(p, held)?;
        let items = self.live.inner.items.clone();
        Ok(container.amount_id(id, &items))
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(p.0.clone());
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(p);
        removed.map_err(fail)
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(p.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn ground_create(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        // GroundItemManager.create(Item(id, amount), player).
        let item = Everyday(Ctx(self.live)).native(id, amount);
        let dropped = self.live.content_drop(&item, &p.0).map_err(fail);
        self.live.inner.drain(p);
        dropped
    }
    fn item_message(&mut self, p: &P, id: i32, texts: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_item_message_id(self.live, id, &lines(texts));
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn quest_finish(&mut self, p: &P, quest: Quest) -> Result<()> {
        // questRepository.getQuest(quest).finish(player) over the world's registry.
        let ordinal = Self::ordinal(quest)?;
        let finished = self
            .live
            .inner
            .quest_call(p, |h, me| {
                let object = crate::world::quests::repository::get_quest(h, ordinal)
                    .ok_or(crate::world::quests::Error::Null)?;
                object.finish(h, me)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        finished
    }
    fn attribute_int(&mut self, p: &P, key: &str) -> Result<Option<i32>> {
        match self.live.inner.canonical(p).player.attributes().get(key) {
            None => Ok(None),
            Some(AttributeValue::Int(v)) => Ok(Some(v)),
            Some(other) => Err(Error::Binding(format!(
                "ClassCastException: {key} is {}",
                other.java_string()
            ))),
        }
    }
    fn attribute_bool(&mut self, p: &P, key: &str) -> Result<Option<bool>> {
        match self.live.inner.canonical(p).player.attributes().get(key) {
            None => Ok(None),
            Some(AttributeValue::Bool(v)) => Ok(Some(v)),
            Some(other) => Err(Error::Binding(format!(
                "ClassCastException: {key} is {}",
                other.java_string()
            ))),
        }
    }
    fn set_attribute_int(&mut self, p: &P, key: &str, value: i32) -> Result<()> {
        self.live
            .inner
            .canonical(p)
            .player
            .attributes()
            .set_integer(key, value);
        Ok(())
    }
    fn set_attribute_bool(&mut self, p: &P, key: &str, value: bool) -> Result<()> {
        self.live
            .inner
            .canonical(p)
            .player
            .attributes()
            .set_boolean(key, value);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        // GameAttributes.removeAttribute(key): the raw key, so a "/save:"
        // key removes nothing (the stored key has no prefix).
        self.live.inner.canonical(p).player.attributes().remove(key);
        Ok(())
    }
    fn varbit(&mut self, p: &P, id: i32) -> Result<i32> {
        self.live
            .inner
            .variables(p, |ctx, owner| {
                crate::player::variables::get_varbit(ctx, Some(owner), id)
            })
            .map_err(fail)
    }
    fn set_varbit(&mut self, p: &P, id: i32, value: i32, save: bool) -> Result<()> {
        let set = self
            .live
            .inner
            .variables(p, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), id, value, save)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        set
    }
    fn quest_stage(&mut self, p: &P, quest: Quest) -> Result<i32> {
        let ordinal = Self::ordinal(quest)?;
        self.live
            .inner
            .quest_call(p, |h, me| {
                crate::world::quests::repository::stage_of(h, me, ordinal)
            })
            .map_err(fail)
    }
    fn set_quest_stage(&mut self, p: &P, quest: Quest, stage: i32) -> Result<()> {
        // setQuestStage's `QUESTS[quest]!!.setStage(player, stage)`.
        use crate::world::quests::repository as r;
        let ordinal = Self::ordinal(quest)?;
        let set = self
            .live
            .inner
            .quest_call(p, |h, me| {
                let object = r::get_quest(h, ordinal).ok_or(crate::world::quests::Error::Null)?;
                r::set_stage(h, me, object.definition(), stage)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        set
    }
    fn sync_quest_tab(&mut self, p: &P) -> Result<()> {
        let synced = self
            .live
            .inner
            .quest_call(p, |h, me| {
                crate::world::quests::repository::syncronize_tab(h, me)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        synced
    }
    fn has_requirement(&mut self, p: &P, quest: Quest) -> Result<bool> {
        let ordinal = Self::ordinal(quest)?;
        let result = self
            .live
            .inner
            .quest_call(p, |h, me| {
                crate::world::quests::api::has_requirement(h, me, ordinal, true)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        result
    }
    fn debug(&mut self, p: &P, text: &str) -> Result<()> {
        // Player.debug: a message when the "debug" attribute is set.
        if d::Host::is_debug(self.live, &p.0).map_err(fail)? {
            self.message(p, text)?;
        }
        Ok(())
    }
    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.live.inner.message(p, text).map_err(fail)?;
        self.live.inner.drain(p);
        Ok(())
    }
    fn dialogue(&mut self, p: &P, texts: &[String]) -> Result<()> {
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(&texts)));
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn entity_dialogue(
        &mut self,
        p: &P,
        who: Speaker,
        expr: Option<Expr>,
        texts: &[&str],
    ) -> Result<()> {
        // sendDialogues(entity, expression, lines): a player speaks as -1;
        // an NPC as `getShownNPC(player).getId()`. The tender's NPC is the
        // child its world NPC shows the player (already shown: a child has
        // no children); a `NPC(id)` made here was never initialised, so
        // its children are null and it shows itself.
        let id = match who {
            Speaker::Player => -1,
            Speaker::Npc(id) => match self.shown {
                Some((npc, shown)) if npc == id => shown,
                _ => id,
            },
        };
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_dialogues(
            self.live,
            id,
            FacialExpression::or_unset(expr.map(expression)),
            false,
            &lines(texts),
        );
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let sent = interpreter.send_options(self.live, Some(d::text(title)), &lines(options));
        self.live.inner.drain(p);
        sent.map(drop).map_err(fail)
    }
    fn close(&mut self, p: &P) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(p);
        closed.map(drop).map_err(fail)
    }
    fn shown_npc(&mut self, _: &P, _: i32) -> Result<()> {
        // The shown NPC is resolved where it speaks (entity_dialogue).
        Ok(())
    }
    fn load_file(&mut self, _: &P, _: &str) -> Result<()> {
        // The file is the plugin's field (afu::Roald::file).
        Ok(())
    }
    fn quest_file_handle(&mut self, _: &P, file: QuestFile, _: i32, _: i32) -> Result<()> {
        refuse(match file {
            QuestFile::AllFiredUp(_) => "KingRoaldAFUDialogue (All Fired Up's quest dialogue)",
            // Ported in world::all_fired_up (`arrav_handle`, `pip_handle`):
            // never routed here.
            QuestFile::Arrav => "KingRoaldArravDialogue through the host (it is ported natively)",
            QuestFile::PriestInPeril(_) => {
                "KingRoaldPIPDialogue through the host (it is ported natively)"
            }
        })
    }
    fn lock(&mut self, p: &P, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn animate(&mut self, p: &P, anim: i32) -> Result<()> {
        let shown = self
            .live
            .entity_visualize(p, Some(Animation::new(anim)), None)
            .map_err(fail);
        self.live.inner.drain(p);
        shown
    }
    fn animation_duration(&mut self, anim: i32) -> Result<i32> {
        Ok(Animation::new(anim).duration(&mut self.live.walk.animations))
    }
    fn queue_script(&mut self, p: &P, delay: i32, script: Script) -> Result<()> {
        use super::super::scripts::{Queued, ScriptCall};
        let function = Function::new(
            FunctionKind::Void,
            script.class(),
            Queued::AllFiredUp(script),
        );
        self.live
            .script_call(
                p,
                ScriptCall::Queue(function, delay, crate::scripts::Strength::Soft, false),
            )
            .map(drop)
            .map_err(fail)
    }
    fn delay_script(&mut self, p: &P, ticks: i32) -> Result<bool> {
        use super::super::scripts::ScriptCall;
        self.live
            .script_call(p, ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn stop_executing(&mut self, p: &P) -> Result<bool> {
        use super::super::scripts::ScriptCall;
        self.live.script_call(p, ScriptCall::Stop).map_err(fail)
    }
    fn add_experience(&mut self, p: &P, skill: i32, xp: f64) -> Result<()> {
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, p, skill, xp, false);
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn timer(&mut self, p: &P) -> Result<Option<[i32; 14]>> {
        use crate::timers::content::{self as t, Kind, State};
        self.live
            .with_timers(p, |natives, manager| {
                let Some(timer) = t::get(manager, Kind::AfuTimer)? else {
                    return Ok(None);
                };
                natives
                    .fields(&timer, |s| match s {
                        State::Afu { burn } => *burn,
                        _ => [0; 14],
                    })
                    .map(Some)
            })
            .map_err(fail)
    }
    fn start_timer(&mut self, p: &P) -> Result<()> {
        use crate::timers::content::{self as t, Kind};
        let started = self
            .live
            .with_timers(p, |natives, manager| {
                t::get_or_start(natives, manager, Kind::AfuTimer, &[]).map(drop)
            })
            .map_err(fail);
        self.live.inner.drain(p);
        started
    }
    fn set_timer(&mut self, p: &P, ticks: [i32; 14]) -> Result<()> {
        use crate::timers::content::{self as t, Kind, State};
        self.live
            .with_timers(p, |natives, manager| {
                let timer = t::get(manager, Kind::AfuTimer)?
                    .ok_or_else(|| crate::timers::Error::Binding("no AFU timer".into()))?;
                natives.fields(&timer, |s| {
                    if let State::Afu { burn } = s {
                        *burn = ticks;
                    }
                })
            })
            .map_err(fail)
    }
    fn force_movement(
        &mut self,
        p: &P,
        start: Loc,
        destination: Loc,
        start_anim: i32,
        anim: i32,
        direction: &str,
        speed: i32,
    ) -> Result<()> {
        let direction = match direction {
            "EAST" => fm::Direction::East,
            "WEST" => fm::Direction::West,
            other => return Err(Error::Binding(format!("Direction.{other}"))),
        };
        let handle = self
            .live
            .force_movement_anims(p, start, destination, start_anim, anim, direction, speed)
            .map_err(fail)?;
        self.movement = Some(handle);
        Ok(())
    }
    fn force_end_animation(&mut self, _: &P, anim: i32) -> Result<()> {
        let movement = self.movement.as_ref().ok_or(Error::Null)?;
        movement.write().end_animation = Some(fm::create_animation(anim));
        Ok(())
    }
    fn log(&mut self, origin: &str, level: Level, text: &str) -> Result<()> {
        self.live
            .inner
            .log_line(format!("[{origin}] {level:?} {text}"));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.inner.items.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
}

fn dialogue_error(class: &str, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Index => d::Error::Index,
        other => d::Error::Binding(format!("{class}: {other:?}")),
    }
}

fn plugin_npc(args: &[Arg<Live>], this: &Plugin<Live>, live: &mut Live) -> d::Result<i32> {
    // `npc = args[0] as NPC`.
    let npc = match args.first() {
        Some(Arg::Npc(npc)) => npc.clone(),
        Some(_) => return Err(d::Error::Cast),
        None => return Err(d::Error::Index),
    };
    this.set_npc(Some(npc.clone()));
    d::Host::npc_id(live, &npc)
}

/// BeaconTenderDialogue with its instance's fields and the NPC it shows
/// (`npc = (args[0] as NPC).getShownNPC(player)`): (original id, shown id).
#[derive(Default)]
struct TenderDialogue(Mutex<afu::Tender>, Mutex<Option<(i32, i32)>>);
impl TenderDialogue {
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Afu<'_>, &P, &mut afu::Tender) -> Result<T>,
    ) -> d::Result<T> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut fields = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let shown = *self.1.lock().map_err(|_| d::Error::Null)?;
        let mut afu = Afu::new(host);
        afu.shown = shown;
        let result = f(&mut afu, &p, &mut fields);
        *self.0.lock().map_err(|_| d::Error::Null)? = fields;
        host.inner.drain(&p);
        result.map_err(|e| dialogue_error("BeaconTenderDialogue", e))
    }
}
impl PluginBody<Live> for TenderDialogue {
    fn class_name(&self) -> &str {
        "BeaconTenderDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        // getIds(): 8065 to 8076.
        Ok((8065..=8076).collect())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, TenderDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `npc = (args[0] as NPC).getShownNPC(player)`; the index is the
        // original's (`originalId`).
        let npc = match args.first() {
            Some(Arg::Npc(npc)) => npc.clone(),
            Some(_) => return Err(d::Error::Cast),
            None => return Err(d::Error::Index),
        };
        let player = this.player();
        let shown = d::Host::shown_npc(host, &npc, player.as_ref())?;
        this.set_npc(Some(shown.clone()));
        let id = d::Host::npc_id(host, &npc)?;
        let shown_id = d::Host::npc_id(host, &shown)?;
        *self.1.lock().map_err(|_| d::Error::Null)? = Some((id, shown_id));
        self.run(host, this, |h, p, t| afu::tender_open(h, p, t, id))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, p, t| afu::tender_handle(h, p, t, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// KingRoaldDialogue with its instance's fields (and its loaded file).
struct RoaldDialogue(Mutex<afu::Roald>);
impl RoaldDialogue {
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Afu<'_>, &P, &mut afu::Roald) -> Result<T>,
    ) -> d::Result<T> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut fields = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let result = f(&mut Afu::new(host), &p, &mut fields);
        // The interpreter's END_DIALOGUE check reads the plugin's stage.
        this.set_stage(if fields.closing() {
            afu::END_DIALOGUE
        } else {
            fields.stage
        });
        *self.0.lock().map_err(|_| d::Error::Null)? = fields;
        host.inner.drain(&p);
        result.map_err(|e| dialogue_error("KingRoaldDialogue", e))
    }
}
impl PluginBody<Live> for RoaldDialogue {
    fn class_name(&self) -> &str {
        "KingRoaldDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(afu::ROALD_IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RoaldDialogue(Mutex::default())).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let npc = plugin_npc(args, this, host)?;
        self.run(host, this, |h, p, r| afu::roald_open(h, p, r, npc))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, p, r| afu::roald_handle(h, p, r, button))
            .map(|handled| handled.unwrap_or(true))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// AFUBeaconListeners' and AFURepairClimbHandler's `defineListeners`
    /// (scan.contentInterfaces), BeaconTenderDialogue's `init()`
    /// (scan.initializable) and KingRoaldDialogue's (defined by
    /// ShieldofArrav's `newInstance`, scan.initializable).
    pub fn install_all_fired_up(&mut self) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let scenery = listeners::Kind::Scenery.ordinal();
        let option = |o: &str| -> Vec<u16> { o.encode_utf16().collect() };
        if content.contains(&afu::LISTENER_CLASS) {
            registry
                .add_generics(
                    &casing,
                    &[option("add-logs"), option("light")],
                    scenery,
                    Function::new(FunctionKind::On, afu::BEACON_LAMBDA, Lambda::Beacon),
                )
                .map_err(|e| format!("{}: {e:?}", afu::LISTENER_CLASS))?;
        }
        if content.contains(&afu::REPAIR_CLASS) {
            let fail = |e: listeners::Error| format!("{}: {e:?}", afu::REPAIR_CLASS);
            registry
                .add_ids(
                    &casing,
                    &afu::REPAIR_IDS,
                    scenery,
                    &[option("repair")],
                    Function::new(FunctionKind::On, afu::REPAIR_LAMBDA, Lambda::Repair),
                )
                .map_err(fail)?;
            registry
                .add_ids(
                    &casing,
                    &afu::CLIMB_IDS,
                    scenery,
                    &[option("climb")],
                    Function::new(FunctionKind::On, afu::CLIMB_LAMBDA, Lambda::Climb),
                )
                .map_err(fail)?;
        }
        let talk = self.round.talk.registry.clone();
        if initializable.contains(&afu::TENDER_CLASS) {
            Plugin::prototype(TenderDialogue::default())
                .init(self, &talk)
                .map_err(|e| format!("{}: {e:?}", afu::TENDER_CLASS))?;
        }
        if initializable.contains(&afu::ROALD_DEFINED_BY) {
            Plugin::prototype(RoaldDialogue(Mutex::default()))
                .init(self, &talk)
                .map_err(|e| format!("{}: {e:?}", afu::ROALD_CLASS))?;
        }
        Ok(())
    }

    /// A listener lambda `(player, node)`.
    pub fn all_fired_up_on(
        &mut self,
        lambda: Lambda,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("All Fired Up: a node that is not a player".into());
        };
        let p = P(player.clone());
        let at = match node {
            Node::Scenery(object) => object.read().location.coordinates(),
            _ => return Err("All Fired Up: a node that is not scenery".into()),
        };
        let mut host = Afu::new(self);
        let handled = match lambda {
            Lambda::Beacon => afu::beacon_option(&mut host, &p, at),
            Lambda::Repair => afu::repair_option(&mut host, &p),
            Lambda::Climb => afu::climb_option(&mut host, &p, at),
        };
        self.inner.drain(&p);
        handled.map_err(|e| format!("All Fired Up: {e:?}"))
    }

    /// A beacon script queued by the listeners, at `stage`.
    pub fn all_fired_up_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let result = afu::script(&mut Afu::new(self), p, script, stage);
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("{}: {e:?}", script.class())))
    }

    /// AFUTimer.run(player) past its player check.
    pub fn afu_timer_run(
        &mut self,
        p: &P,
        burn: &mut [i32; 14],
    ) -> std::result::Result<bool, String> {
        let result = afu::timer_run(&mut Afu::new(self), p, burn);
        self.inner.drain(p);
        result.map_err(|e| format!("AFUTimer.run: {e:?}"))
    }
}
