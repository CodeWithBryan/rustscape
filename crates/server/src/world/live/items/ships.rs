//! Ship travel in the live world (`world::ships`, corpus `fixtures/ships`):
//! SeamanDialoguePlugin, CustomsOfficerDialogue and MonkOfEntranaDialogue
//! as native DialoguePlugins of the interpreter's registry;
//! CaptainBarnabyDialogue and EntranaListeners' armour-check file as native
//! DialogueFiles; SeamanListener's, CaptainBarnabyListener's and
//! EntranaListeners' `on` handlers in the InteractionListeners registry;
//! CustomsOfficerPlugin's "option:pay-fare" on NPCs 380 and 381;
//! PortsObjectPlugin's scenery handlers; ShipTravelPulse on the player's
//! pulse manager.
//!
//! [`Sail`] answers the library's Host: the plugin's or file's interpreter
//! (`sendDialogues` by the NPC's id, `sendDialogue`, `sendOptions`,
//! `open`, `close`), the quest repository, the saved Dragon Slayer data
//! (refused by name: no QuestData port), the Karamja and Falador diaries
//! (world::player_managers::diary), the inventory and equipment through
//! ContentAPI's ported bodies (`containsItem`, `contains` and `getAmount` of
//! one unnoted id answer as `inInventory`/`amountInInventory`), the
//! location, the jingle, the lock, the interfaces, the minimap state, the
//! varp, the teleport, ClimbActionHandler and `ItemDefinition.canEnterEntrana`
//! (world::entrana).
use super::super::{P, host::Live};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    pulses,
    world::{
        action_locks, content_api as api,
        dialogue::{
            self as d, Arg, FacialExpression, File as DFile, FileBody, Plugin, PluginBody, text,
        },
        interaction_listeners::{Function, FunctionKind, Kind as LKind},
        player_managers::diary,
        ships::{
            self as sh, DiaryType, Error, Expr, File, Host, Listener, Registration, Result, Ship,
            Speaker, Talk, TravelPulse,
        },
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

fn expression(e: Option<Expr>) -> i32 {
    FacialExpression::or_unset(e.map(|e| match e {
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
        Expr::Friendly => FacialExpression::Friendly,
        Expr::OldNormal => FacialExpression::OldNormal,
    }))
}

fn diary_kind(d: DiaryType) -> usize {
    match d {
        DiaryType::Karamja => 0,
        DiaryType::Falador => 3,
    }
}

/// A listener of these classes, stored in the InteractionListeners registry.
#[derive(Clone, Copy, Debug)]
pub struct ShipListener(pub Listener);
impl crate::world::component_objects::NativeObject for ShipListener {}

/// PortsObjectPlugin's handler object on the scenery definitions.
pub struct PortsPlugin;
impl option_handler::NativeOptionHandler for PortsPlugin {}

/// The running ship pulses: the pulse object, its player's node and state.
#[derive(Default)]
pub struct ShipsWorld {
    pub pulses: Vec<(pulses::Handle, usize, TravelPulse)>,
}

/// `world::ships`' host: the player and, in a dialogue, the plugin or file;
/// `npc` is the interacted (or found) NPC an `open` passes.
pub struct Sail<'a> {
    pub live: &'a mut Live,
    pub p: P,
    pub plugin: Option<Plugin<Live>>,
    pub file: Option<DFile<Live>>,
    pub npc: Option<P>,
}

impl Sail<'_> {
    pub fn new(live: &mut Live, p: P) -> Sail<'_> {
        Sail {
            live,
            p,
            plugin: None,
            file: None,
            npc: None,
        }
    }
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(&self.p);
        result
    }
    fn drained<T>(&mut self, r: Result<T>) -> Result<T> {
        self.live.inner.drain(&self.p);
        r
    }
    fn diaries<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::super::subclasses::Diaries<'_>,
            &P,
        ) -> crate::world::player_managers::Result<T>,
    ) -> Result<T> {
        let p = self.p.clone();
        super::super::subclasses::with_diaries(self.live, &p, f).map_err(fail)
    }
    fn quest<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::world::live::quests::QuestHost<'_>,
            crate::world::quests::Player,
        ) -> crate::world::quests::Result<T>,
    ) -> Result<T> {
        let p = self.p.clone();
        self.live.inner.quest_call(&p, f).map_err(fail)
    }
    fn call(&mut self, call: super::agility::PlayerCall) -> Result<()> {
        let p = self.p.clone();
        self.live
            .content_player_call(&p, call)
            .map_err(Error::Binding)
    }
}

impl Host for Sail<'_> {
    fn send_dialogues(&mut self, who: Speaker, expr: Option<Expr>, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = match who {
            Speaker::Player => interpreter
                .send_dialogues_for(
                    self.live,
                    Some(&d::Entity::Player(self.p.0.clone())),
                    expression(expr),
                    &lines,
                )
                .map(|_| ()),
            Speaker::Npc(id) => {
                // `sendDialogues(npc, ...)` shows `npc.getShownNPC(player)`:
                // its own id for an NPC without child ids.
                let definition = self.live.npc_definition(id).map_err(fail)?;
                if definition.read().child_npc_ids.is_some() {
                    return refuse("NPC.getShownNPC of a morphing NPC");
                }
                interpreter
                    .send_dialogues(self.live, id, expression(expr), false, &lines)
                    .map(|_| ())
            }
        };
        self.drained(sent.map_err(fail))
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.drained(sent.map_err(fail))
    }
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let lines = crate::world::content::java_plugin::lines(options);
        let sent = interpreter
            .send_options(self.live, Some(text(title)), &lines)
            .map(|_| ());
        self.drained(sent.map_err(fail))
    }
    fn close(&mut self) -> Result<()> {
        let ended = match self.plugin.clone() {
            // DialoguePlugin.end: `interpreter.close()`.
            Some(plugin) => plugin.end(self.live).map_err(fail),
            None => {
                let interpreter = self.live.interpreter_of(&self.p);
                interpreter.close(self.live).map(|_| ()).map_err(fail)
            }
        };
        self.drained(ended)
    }
    fn open(&mut self, key: i32, npc: Option<i32>, fare: bool) -> Result<()> {
        let mut args: Vec<Arg<Live>> = vec![match (npc, &self.npc) {
            (Some(_), Some(n)) => Arg::Npc(n.clone()),
            (Some(_), None) => return Err(Error::Null),
            (None, _) => Arg::Null,
        }];
        if fare {
            args.push(Arg::Bool(true));
        }
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(self.live, key, &args).map(|_| ());
        self.drained(opened.map_err(fail))
    }
    fn npcl(&mut self, msg: &str) -> Result<()> {
        let file = self.file.clone().ok_or(Error::Null)?;
        let sent = file.npcl_plain(self.live, Some(&text(msg))).map(|_| ());
        self.drained(sent.map_err(fail))
    }
    fn playerl(&mut self, msg: &str) -> Result<()> {
        let file = self.file.clone().ok_or(Error::Null)?;
        let sent = file.playerl_plain(self.live, Some(&text(msg))).map(|_| ());
        self.drained(sent.map_err(fail))
    }
    fn open_file(&mut self, file: File, npc: Option<i32>) -> Result<()> {
        // ContentAPI openDialogue: `dialogueInterpreter.close()`, then
        // `open(file, args)`.
        let args: Vec<Arg<Live>> = match (npc, &self.npc) {
            (Some(_), Some(n)) => vec![Arg::Npc(n.clone())],
            (Some(_), None) => return Err(Error::Null),
            (None, _) => Vec::new(),
        };
        let interpreter = self.live.interpreter_of(&self.p);
        interpreter.close(self.live).map_err(fail)?;
        let file = DFile::new(ShipFile(file));
        let opened = interpreter.open_file(self.live, Some(&file), &args);
        self.drained(opened.map_err(fail))
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| crate::world::quests::repository::is_complete(h, me, ordinal))
    }
    fn quest_stage(&mut self, quest: &str) -> Result<i32> {
        // `getQuest(quest).getStage(player)`: null for an unregistered quest.
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        self.quest(|h, me| {
            if crate::world::quests::repository::get_quest(h, ordinal).is_none() {
                return Err(crate::world::quests::Error::Null);
            }
            crate::world::quests::repository::stage_of(h, me, ordinal)
        })
    }
    fn dragon_slayer_attribute(&mut self, name: &str) -> Result<bool> {
        refuse(&format!(
            "QuestData.getDragonSlayerAttribute(\"{name}\") (Dragon Slayer's saved quest data)"
        ))
    }
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>> {
        let node = super::Node::Player(self.p.0.clone());
        let container = super::Ctx(self.live)
            .container(&node, super::Container::Equipment)
            .map_err(fail)?;
        Ok(container.get(slot).map(|item| item.read().id()))
    }
    fn diary_level_complete(&mut self, d: DiaryType, level: i32) -> Result<bool> {
        let kind = diary_kind(d);
        self.diaries(|h, owner| {
            use diary::Host as _;
            let found = h
                .diaries(owner)?
                .diaries
                .iter()
                .find(|x| x.kind == kind)
                .cloned()
                .ok_or(crate::world::player_managers::Error::Null)?;
            diary::level_complete(&found, level)
        })
    }
    fn diary_task_complete(&mut self, d: DiaryType, level: i32, index: i32) -> Result<bool> {
        let kind = diary_kind(d);
        self.diaries(|h, owner| diary::has_completed_task(h, owner, Some(kind), level, index))
    }
    fn diary_update(&mut self, d: DiaryType, level: i32, index: i32, complete: bool) -> Result<()> {
        let kind = diary_kind(d);
        self.diaries(|h, owner| diary::update_task(h, owner, owner, kind, level, index, complete))
    }
    fn diary_finish(&mut self, d: DiaryType, level: i32, index: i32) -> Result<()> {
        let kind = diary_kind(d);
        self.diaries(|h, owner| diary::finish_task(h, owner, owner, Some(kind), level, index))
    }
    fn karamja_glove(&mut self) -> Result<i32> {
        self.diaries(|h, owner| diary::karamja_glove(h, owner))
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_inventory(h, p, id, amount))
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_inventory(h, p, id, amount))
    }
    fn get_amount(&mut self, id: i32) -> Result<i32> {
        self.api(|h, p| api::items::amount_in_inventory(h, p, id))
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api_remove_item(id, amount)
    }
    fn api_remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, p, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn dispatch_message(&mut self, text: &str) -> Result<()> {
        let sent = self.live.inner.message(&self.p, text).map_err(fail);
        self.drained(sent)
    }
    fn api_send_message(&mut self, text: &str) -> Result<()> {
        let text = text.to_owned();
        self.api(move |h, p| api::ui::send_message(h, p, &text))
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        self.live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn play_jingle(&mut self, id: i32) -> Result<()> {
        // ContentAPI.playJingle: the secondary MusicPacket.
        let p = self.p.clone();
        self.live
            .inner
            .queue_native(&p, super::super::tabs::music_frame(id, true));
        Ok(())
    }
    fn run_pulse(&mut self, ship: Ship) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            sh::PULSE_CLASS.into(),
        ));
        let p = self.p.clone();
        let submitted = self
            .live
            .run_content_pulse(&p, handle.clone(), |_| true)
            .map_err(Error::Binding)?;
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live
                .round
                .ships
                .pulses
                .push((handle, p.node(), TravelPulse::new(ship)));
        }
        Ok(())
    }
    fn can_enter_entrana(&mut self) -> Result<bool> {
        let p = self.p.clone();
        super::runecrafting::can_enter_entrana(self.live, &p).map_err(|e| match e {
            crate::world::entrana::Error::Null => Error::Null,
            other => Error::Binding(format!("canEnterEntrana: {other:?}")),
        })
    }
    fn teleport(&mut self, at: [i32; 3]) -> Result<()> {
        self.live
            .set_teleport_location_of(self.p.node(), at)
            .map_err(Error::Binding)
    }
    fn climb(&mut self, anim: i32, at: [i32; 3]) -> Result<()> {
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(anim),
            at,
            &[],
        );
        self.drained(climbed.map_err(fail))
    }
    fn find_npc(&mut self, id: i32) -> Result<bool> {
        // Repository.findNPC(id): the first NPC of the world's list with the id.
        let node = self
            .live
            .inner
            .npcs
            .rows
            .iter()
            .filter(|(_, row)| row.id == id)
            .map(|(node, _)| *node)
            .min();
        self.npc = match node {
            Some(node) => Some(P(self.live.inner.state.retain_node(node).map_err(fail)?)),
            None => None,
        };
        Ok(self.npc.is_some())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self) -> Result<()> {
        self.live
            .inner
            .state
            .locks(&self.p.0)
            .map_err(fail)?
            .unlock();
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.api(|h, p| api::ui::open_interface(h, p, id))
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.call(super::agility::PlayerCall::OpenOverlay(id))
    }
    fn close_interface(&mut self) -> Result<()> {
        self.call(super::agility::PlayerCall::CloseInterface)
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.call(super::agility::PlayerCall::MinimapState(state))
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        let p = self.p.clone();
        let set = self
            .live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, save)
            })
            .map(|_| ())
            .map_err(fail);
        self.drained(set)
    }
}

fn binding(class: &str, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Binding(text) => d::Error::Binding(format!("{class}: {text}")),
    }
}

/// One of the three dialogue plugins with its `stage` and `npc` fields.
pub struct ShipTalk {
    plugin: sh::Plugin,
    talk: Mutex<Talk>,
}
impl ShipTalk {
    fn new(plugin: sh::Plugin) -> Self {
        Self {
            plugin,
            talk: Mutex::new(Talk::new(plugin)),
        }
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        npc: Option<P>,
        f: impl FnOnce(&mut Talk, &mut Sail<'_>) -> Result<T>,
    ) -> d::Result<T> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut talk = *self.talk.lock().map_err(|_| d::Error::Null)?;
        let mut sail = Sail {
            live: host,
            p: p.clone(),
            plugin: Some(this.clone()),
            file: None,
            npc,
        };
        let result = f(&mut talk, &mut sail);
        host.inner.drain(&p);
        *self.talk.lock().map_err(|_| d::Error::Null)? = talk;
        this.set_stage(talk.stage);
        result.map_err(|e| binding(self.plugin.class(), e))
    }
}
impl PluginBody<Live> for ShipTalk {
    fn class_name(&self) -> &str {
        self.plugin.class()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(self.plugin.ids().to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ShipTalk::new(self.plugin)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `npc = (NPC) args[0]`; a second argument is the fare's.
        let npc = match args.first() {
            Some(Arg::Npc(n)) => n.clone(),
            Some(Arg::Null) | None => return Err(d::Error::Null),
            Some(_) => return Err(d::Error::Cast),
        };
        this.set_npc(Some(npc.clone()));
        let id = host.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id);
        let fare = args.len() > 1;
        self.run(host, this, Some(P(npc.0.clone())), |talk, h| {
            talk.open(h, id, fare)
        })
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, None, |talk, h| talk.handle(h, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// CaptainBarnabyDialogue or EntranaListeners' file as a native
/// DialogueFile.
pub struct ShipFile(pub File);
impl FileBody<Live> for ShipFile {
    fn class_name(&self) -> &str {
        self.0.class()
    }
    fn handle(&self, host: &mut Live, this: &DFile<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut stage = this.stage(host)?;
        let mut sail = Sail {
            live: host,
            p: p.clone(),
            plugin: None,
            file: Some(this.clone()),
            npc: None,
        };
        let result = sh::file_handle(&mut sail, self.0, &mut stage, button);
        host.inner.drain(&p);
        this.set_stage(host, stage)?;
        result.map_err(|e| binding(self.0.class(), e))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// The ship classes' registrations, each when the class scan names it:
    /// the listeners in scan.contentInterfaces, the dialogue plugins and
    /// option handlers in scan.initializable.
    pub fn install_ships(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        for class in interfaces.iter().chain(initializable.iter()) {
            let Some(registrations) = sh::registrations(class) else {
                continue;
            };
            for r in registrations {
                self.register_ship(class, r)
                    .map_err(|e| format!("{class}: {e}"))?;
            }
        }
        Ok(())
    }

    fn register_ship(&mut self, class: &str, r: Registration) -> std::result::Result<(), String> {
        // One lambda class per `on` in the source (a loop's lambda is one).
        let function = |l: Listener| {
            let n = match l {
                Listener::SeamanPayFare | Listener::BarnabyTalk | Listener::TakeBoatHome => 1,
                Listener::BarnabyPay | Listener::TakeBoatEntrana(_) => 2,
            };
            Function::new(
                FunctionKind::On,
                format!("{class}$defineListeners${n}"),
                ShipListener(l),
            )
        };
        let kind = |k: sh::Kind| match k {
            sh::Kind::Npc => LKind::Npc.ordinal(),
            sh::Kind::Scenery => LKind::Scenery.ordinal(),
        };
        match r {
            // init() registers every id at once: once, at the first.
            Registration::Dialogue(id, plugin) if plugin.ids()[0] == id => {
                let registry = self.round.talk.registry.clone();
                Plugin::prototype(ShipTalk::new(plugin))
                    .init(self, &registry)
                    .map_err(|e| format!("{e:?}"))?;
            }
            Registration::Dialogue(..) => {}
            Registration::On(k, id, option, l) => {
                let registry = self.item_actions.listeners.clone();
                let f = function(l);
                registry
                    .add_ids(
                        &super::Ctx(self),
                        &[id],
                        kind(k),
                        &[option.encode_utf16().collect()],
                        f,
                    )
                    .map_err(|e| format!("{e:?}"))?;
            }
            Registration::OnOption(k, option, l) => {
                let registry = self.item_actions.listeners.clone();
                let f = function(l);
                registry
                    .add_generics(
                        &super::Ctx(self),
                        &[option.encode_utf16().collect()],
                        kind(k),
                        f,
                    )
                    .map_err(|e| format!("{e:?}"))?;
            }
            Registration::SceneryHandler(id, key) => {
                let plugin = option_handler::Handler::new(sh::PORTS_CLASS, PortsPlugin);
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers
                    .write()
                    .insert(key.to_owned(), Property::OptionHandler(plugin));
            }
            Registration::NpcHandler(id, key) => {
                self.put_content_npc_handler(id, key, sh::CUSTOMS_PLUGIN_CLASS)
            }
        }
        Ok(())
    }

    /// A listener of these classes at its arrival.
    pub fn ships_on(
        &mut self,
        listener: Listener,
        player: &super::Node,
        node: &super::Node,
    ) -> std::result::Result<bool, String> {
        let (super::Node::Player(player), super::Node::Npc(npc)) = (player, node) else {
            return Err("ship listener: not a player on an NPC".into());
        };
        let p = P(player.clone());
        let npc = P(npc.clone());
        let id = self.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id);
        let mut host = Sail::new(self, p.clone());
        host.npc = Some(npc);
        let result = sh::listener(&mut host, listener, id);
        self.inner.drain(&p);
        result.map_err(|e| self.ship_error(&p, e))
    }

    /// CustomsOfficerPlugin.handle(player, npc, "pay-fare").
    pub fn ships_customs_option(&mut self, p: &P, npc: &P) -> std::result::Result<bool, String> {
        let id = self.inner.npcs.rows.get(&npc.node()).map_or(-1, |r| r.id);
        let mut host = Sail::new(self, p.clone());
        host.npc = Some(npc.clone());
        let result = sh::customs_option(&mut host, id);
        self.inner.drain(p);
        result.map_err(|e| self.ship_error(p, e))
    }

    /// PortsObjectPlugin.handle(player, scenery, option).
    pub fn ships_ports_handle(
        &mut self,
        p: &P,
        id: i32,
        option: &str,
    ) -> std::result::Result<bool, String> {
        let mut host = Sail::new(self, p.clone());
        let result = sh::ports_handle(&mut host, id, &option.to_lowercase());
        self.inner.drain(p);
        result.map_err(|e| self.ship_error(p, e))
    }

    fn ship_error(&mut self, p: &P, e: Error) -> String {
        let text = format!("{e:?}");
        self.end_refused_dialogue(p, &text);
        text
    }

    /// A ShipTravelPulse by identity: `Some` with whether the runner drops it.
    pub fn ships_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let list = &mut self.round.ships.pulses;
        let at = list.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, mut task) = list.remove(at);
        if !self.inner.players.contains_key(&owner) {
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(format!("{e:?}"))),
        };
        let result = task.pulse(&mut Sail::new(self, p.clone()));
        self.inner.drain(&p);
        match result {
            Ok(false) => self.round.ships.pulses.push((handle, owner, task)),
            _ => pulses::stop_base(&handle),
        }
        Some(result.map_err(|e| format!("{}.pulse: {e:?}", sh::PULSE_CLASS)))
    }

    /// A ShipTravelPulse stopped by its pulse manager: no `stop()` override.
    pub fn ships_pulse_stopped(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<(), String>> {
        let list = &mut self.round.ships.pulses;
        let at = list.iter().position(|(h, _, _)| h.same(pulse))?;
        list.remove(at);
        Some(Ok(()))
    }
}
