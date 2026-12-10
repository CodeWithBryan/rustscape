//! The familiars' dialogues and option plugins in the live world
//! (`world::summoning::dialogues`, corpus `fixtures/summoning-dialogues`):
//! native DialoguePlugins whose bodies are the library's
//! (`FamiliarDialoguePlugin`, `DismissDialoguePlugin`, `LavaTitanDialogue`,
//! `SpiritKyattDialogue`, `SpiritGraahkDialogue`, `BeaverDialogue`,
//! `KittenInteractDialogue` with its chase pulse, `MacawNPC$MacawDialogue`,
//! `RemoteViewDialogue` with `RemoteViewer`'s pulses: [`Live::familiar_dialogue_pulses`]),
//! `SpiritGraahkDialogueFile` on the native DialogueLabeller, and the
//! option plugins' handlers on the NPC and scenery definitions
//! (`LavaTitanOptionPlugin`, `SpiritGraahkOptionPlugin`,
//! `SpiritKyattOptionPlugin`).
use super::super::{P, host::Live};
use crate::{
    definitions::option_handler,
    world::{
        combat_pulse as cp, combat_swing as cs,
        dialogue::{self as d, Arg, Entity, Plugin, PluginBody, text},
        dialogue_dsl::{
            self as dsl, api as dsl_api,
            labeller::{self, Conversation, Dsl},
            texts,
        },
        doors, familiars as fm,
        scenery::{self as builder, ReplaceMode},
        summoning::dialogues::{self as sd, Error, Result, Speaker, Step, Teleporter},
        teleport::{self as tp, TeleportType},
    },
};

/// The live familiar object (`world::familiars::Familiar` over [`Live`]).
type FamiliarObject = fm::Familiar<Live>;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Cast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(s) => d::Error::Binding(s),
    }
}

/// One plugin instance's calls.
struct Talk<'a> {
    live: &'a mut Live,
    this: &'a Plugin<Live>,
    /// The plugin's own `familiar` field (MacawDialogue, RemoteViewDialogue).
    held: &'a std::sync::Mutex<Option<P>>,
    /// RemoteViewer's own `familiar` field: the familiar object a view
    /// pulse keeps after the familiar is dismissed (it expired during the
    /// view), as the original's pulse still holds the object.
    viewed: Option<FamiliarObject>,
}
impl Talk<'_> {
    fn me(&self) -> Result<P> {
        self.this.player().map(P).ok_or(Error::Null)
    }
}

impl sd::Host for Talk<'_> {
    type Node = P;
    fn player(&mut self) -> Result<P> {
        self.me()
    }
    fn stage(&mut self) -> i32 {
        self.this.stage()
    }
    fn set_stage(&mut self, stage: i32) {
        self.this.set_stage(stage);
    }
    fn npc(&mut self) -> Option<P> {
        self.this.npc()
    }
    fn set_npc(&mut self, npc: Option<P>) {
        self.this.set_npc(npc);
    }
    fn is_familiar(&mut self, node: &P) -> Result<bool> {
        Ok(self.live.familiar_of_npc(node.node()).is_some())
    }
    fn owner(&mut self, familiar: &P) -> Result<Option<P>> {
        let familiar = self
            .live
            .familiar_of_npc(familiar.node())
            .ok_or(Error::Cast)?;
        Ok(familiar.owner())
    }
    fn same(&mut self, a: &P, b: &P) -> bool {
        a == b
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        let p = self.me()?;
        self.live.inner.message(&p, text).map_err(fail)
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        // Player.sendMessage: the packet dispatch's message.
        self.packet_message(text)
    }
    fn send_dialogues(
        &mut self,
        speaker: Speaker<P>,
        expression: Option<d::FacialExpression>,
        lines: &[&str],
    ) -> Result<()> {
        let entity = match speaker {
            Speaker::Player => Entity::Player(self.me()?.0),
            Speaker::Npc(npc) => Entity::Npc(npc),
        };
        let lines = crate::world::content::java_plugin::lines(lines);
        self.this
            .send_normal_dialogue(self.live, Some(&entity), expression, &lines)
            .map_err(fail)
    }
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        let lines = crate::world::content::java_plugin::lines(options);
        let interpreter = self.this.interpreter().ok_or(Error::Null)?;
        interpreter
            .send_options(self.live, Some(text(title)), &lines)
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        self.this.end(self.live).map_err(fail)
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        fm::Host::random_range(self.live, a, b).map_err(fail)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        fm::Host::random(self.live, max).map_err(fail)
    }
    fn familiar(&mut self) -> Result<Option<P>> {
        let p = self.me()?;
        Ok(self.live.familiar_of_player(p.node()).map(|f| f.npc()))
    }
    fn start_following(&mut self, familiar: &P) -> Result<()> {
        let familiar = self
            .live
            .familiar_of_npc(familiar.node())
            .ok_or(Error::Null)?;
        familiar.start_following(self.live).map_err(fail)
    }
    fn is_pet(&mut self, familiar: &P) -> Result<bool> {
        Ok(self
            .live
            .familiar_of_npc(familiar.node())
            .is_some_and(|f| f.is_pet()))
    }
    fn pet_item_id(&mut self, pet: &P) -> Result<i32> {
        let pet = self.live.familiar_of_npc(pet.node()).ok_or(Error::Null)?;
        pet.pet_item_id().map_err(fail)
    }
    fn remove_details(&mut self, item_id: i32) -> Result<()> {
        let p = self.me()?;
        let manager = self.live.familiar_manager(&p).map_err(fail)?;
        manager.remove_details(item_id).map_err(fail)
    }
    fn dismiss(&mut self) -> Result<()> {
        let p = self.me()?;
        let manager = self.live.familiar_manager(&p).map_err(fail)?;
        manager.dismiss(self.live).map_err(fail)
    }
    fn check_teleport(&mut self, level: i32) -> Result<bool> {
        let p = self.me()?;
        let allowed = crate::world::wilderness_zone::check_teleport(self.live, &p.0, level);
        self.live.inner.drain(&p);
        allowed.map_err(fail)
    }
    fn teleport_normal(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        let p = self.me()?;
        let location = doors::Location::new(x, y, z);
        let sent = self.live.with_teleports(|h| {
            let manager = tp::Host::teleporter(h, &p)?;
            manager.send_type(h, Some(&location), Some(TeleportType::Normal))
        });
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        let p = self.me()?;
        cs::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn open_graahk_file(&mut self, npc: Option<P>) -> Result<()> {
        let p = self.me()?;
        let file = labeller::file(GraahkFile);
        let arg = npc.map_or(Arg::Null, Arg::Npc);
        let opened = dsl_api::open_dialogue(self.live, &p.0, &dsl::Dialogue::File(file), &[arg]);
        self.live.inner.drain(&p);
        opened.map_err(fail)
    }
}

impl sd::KittenHost for Talk<'_> {
    fn face(&mut self, entity: &P, target: &P) -> Result<()> {
        fm::Host::face(self.live, entity, Some(target)).map_err(fail)
    }
    fn animate(&mut self, entity: &P, id: i32) -> Result<()> {
        fm::Host::animate(self.live, entity, id).map_err(fail)
    }
    fn send_chat(&mut self, entity: &P, text: &str) -> Result<()> {
        if self.live.inner.players.contains_key(&entity.node()) {
            // `player.sendChat(text)`: the ForceChat mask.
            return self
                .live
                .inner
                .canonical(entity)
                .player
                .masks()
                .force_chat(text)
                .map(|_| ())
                .map_err(fail);
        }
        self.live
            .npc_chat(entity.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn location(&mut self, entity: &P) -> Result<[i32; 3]> {
        let at = self
            .live
            .inner
            .state
            .node_location(entity.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(at.coordinates())
    }
    fn local_npcs(&mut self, [x, y, z]: [i32; 3], distance: i32) -> Result<Vec<P>> {
        let nodes = self
            .live
            .local(
                doors::Location::new(x, y, z),
                distance,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(fail)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn name(&mut self, npc: &P) -> Result<String> {
        fm::Host::name(self.live, npc)
            .map_err(fail)?
            .ok_or(Error::Null)
    }
    fn walk_to(&mut self, mover: &P, destination: &P) -> Result<()> {
        // Pathfinder.find(mover, destination) (SMART, near), then walk.
        let (from, to) = (mover.node(), destination.node());
        self.live
            .with_walk(|world| {
                let path = world.find_node_path(from, to)?;
                world.walk_path(from, path)
            })
            .map_err(fail)
    }
    fn submit_vermin_pulse(&mut self) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(5) {...}): due five ticks on.
        let p = self.me()?;
        let due = self.live.inner.ticks + sd::VERMIN_DELAY;
        self.live
            .inner
            .familiars
            .dialogue_pulses
            .push((p, due, Pending::Vermin));
        Ok(())
    }
    fn dismiss_familiar(&mut self, familiar: &P) -> Result<()> {
        let familiar = self
            .live
            .familiar_of_npc(familiar.node())
            .ok_or(Error::Null)?;
        familiar.dismiss(self.live).map_err(fail)
    }
    fn call(&mut self, familiar: &P) -> Result<bool> {
        // A viewer's familiar is the object its pulse holds, registered or
        // not (Familiar.call() on a dismissed familiar).
        let familiar = self
            .live
            .familiar_of_npc(familiar.node())
            .or_else(|| {
                self.viewed
                    .clone()
                    .filter(|f| f.npc().node() == familiar.node())
            })
            .ok_or(Error::Null)?;
        familiar.call(self.live).map_err(fail)
    }
}

impl sd::ViewHost for Talk<'_> {
    fn held(&mut self) -> Option<P> {
        self.held.lock().map(|h| h.clone()).unwrap_or(None)
    }
    fn set_held(&mut self, familiar: Option<P>) {
        if let Ok(mut held) = self.held.lock() {
            *held = familiar;
        }
    }
    fn send_npc_id_dialogue(
        &mut self,
        npc_id: i32,
        expression: d::FacialExpression,
        lines: &[&str],
    ) -> Result<()> {
        // interpreter.sendDialogues(npcId, expression, messages).
        let lines = crate::world::content::java_plugin::lines(lines);
        let interpreter = self.this.interpreter().ok_or(Error::Null)?;
        interpreter
            .send_dialogues(
                self.live,
                npc_id,
                d::FacialExpression::or_unset(Some(expression)),
                false,
                &lines,
            )
            .map(|_| ())
            .map_err(fail)
    }
    fn open_named(&mut self, name: &str, familiar: &P) -> Result<()> {
        let p = self.me()?;
        let interpreter = self.live.interpreter_of(&p);
        let name: Vec<u16> = name.encode_utf16().collect();
        let opened = interpreter.open_named(self.live, Some(&name), &[Arg::Npc(familiar.clone())]);
        self.live.inner.drain(&p);
        opened.map(|_| ()).map_err(fail)
    }
    fn is_burden_beast(&mut self, familiar: &P) -> Result<bool> {
        Ok(self
            .live
            .familiar_of_npc(familiar.node())
            .is_some_and(|f| f.is_burden_beast()))
    }
    fn open_interface(&mut self, familiar: &P) -> Result<()> {
        let familiar = self
            .live
            .familiar_of_npc(familiar.node())
            .ok_or(Error::Null)?;
        familiar.open_interface(self.live).map_err(fail)
    }
    fn view_animation(&mut self, familiar: &P) -> Result<Option<i32>> {
        // Familiar.getViewAnimation(): null but for MacawNPC's override.
        let familiar = self
            .live
            .familiar_of_npc(familiar.node())
            .ok_or(Error::Null)?;
        let macaw = matches!(
            familiar.class(),
            super::Class::Content(crate::world::summoning::specials::Class::Macaw)
        );
        Ok(macaw.then_some(sd::MACAW_VIEW_ANIMATION))
    }
    fn lock(&mut self, entity: &P) -> Result<()> {
        // Entity.lock(): locks.lock() (Integer.MAX_VALUE - ticks).
        let state = &mut self.live.inner.state;
        let locks = state.locks(&entity.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, entity: &P) -> Result<()> {
        let state = &mut self.live.inner.state;
        state.locks(&entity.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn is_active(&mut self, familiar: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(familiar.node()))
    }
    fn camera(
        &mut self,
        player: &P,
        kind: sd::Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> Result<()> {
        use crate::world::command_packets as packets;
        let kind = match kind {
            sd::Camera::Position => packets::CameraType::Position,
            sd::Camera::Rotation => packets::CameraType::Rotation,
            sd::Camera::Reset => packets::CameraType::Reset,
        };
        let counter = self
            .live
            .inner
            .canonical(player)
            .player
            .manager()
            .packet_count(1);
        let last_scene = self
            .live
            .inner
            .state
            .actor(player.node())
            .map_err(fail)?
            .queue
            .state
            .read()
            .entity
            .last_scene
            .as_ref()
            .map(doors::Location::coordinates);
        let frame = packets::camera(
            packets::Camera {
                kind,
                x,
                y,
                height,
                speed,
                zoom_speed,
            },
            counter,
            last_scene,
        )
        .map_err(fail)?;
        self.live.inner.queue_native(player, frame);
        Ok(())
    }
    fn submit_view_pulse(&mut self, delay: i32, pulse: sd::ViewPulse<P>) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(delay) {...}).
        let p = self.me()?;
        let due = self.live.inner.ticks + delay;
        let (sd::ViewPulse::View(viewer) | sd::ViewPulse::Reset(viewer)) = &pulse;
        let viewed = self
            .viewed
            .clone()
            .filter(|f| f.npc().node() == viewer.familiar.node())
            .or_else(|| self.live.familiar_of_npc(viewer.familiar.node()));
        self.live
            .inner
            .familiars
            .dialogue_pulses
            .push((p, due, Pending::View(pulse, viewed)));
        Ok(())
    }
}

/// A world pulse a familiar dialogue submitted.
pub enum Pending {
    /// KittenInteractDialogue's chase `Pulse(5)`.
    Vermin,
    /// RemoteViewer's `Pulse(5)` (view) or `Pulse(13)` (reset), with the
    /// viewer's familiar object (kept past its dismissal).
    View(sd::ViewPulse<P>, Option<FamiliarObject>),
}

/// `SpiritGraahkDialogueFile` on the native DialogueLabeller.
pub struct GraahkFile;
impl Conversation<Live> for GraahkFile {
    fn class_name(&self) -> &str {
        "SpiritGraahkDialogueFile"
    }
    fn add_conversation(&self, host: &mut Live, c: &Dsl<'_, Live>) -> dsl::Result<()> {
        for step in sd::GRAAHK_FILE {
            match *step {
                Step::Exec => c.exec(host, |h, player, _| {
                    // RandomFunction.random(4), then loadLabel.
                    let draw = fm::Host::random(h, 4)
                        .map_err(|e| dsl::Error::Binding(format!("{e:?}")))?;
                    if let Some(label) = sd::graahk_label(draw) {
                        c.load_label(player, label);
                    }
                    Ok(())
                })?,
                Step::Label(name) => c.label(&[name]),
                Step::Player(expression, lines) => {
                    c.player_lines(host, expression, &texts(lines), false)?;
                }
                Step::Npc(expression, lines) => {
                    c.npc_lines(host, expression, &texts(lines), false)?;
                }
            }
        }
        Ok(())
    }
}

/// Which of the library's dialogues a plugin is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Familiar,
    Dismiss,
    Teleporter(Teleporter),
    Beaver,
    Kitten,
    Macaw,
    RemoteView,
}
impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Familiar,
        Kind::Dismiss,
        Kind::Teleporter(Teleporter::LavaTitan),
        Kind::Teleporter(Teleporter::Kyatt),
        Kind::Teleporter(Teleporter::Graahk),
        Kind::Beaver,
        Kind::Kitten,
        Kind::Macaw,
        Kind::RemoteView,
    ];
    pub fn class(self) -> &'static str {
        match self {
            Kind::Familiar => sd::FAMILIAR_DIALOGUE_CLASS,
            Kind::Dismiss => sd::DISMISS_CLASS,
            Kind::Teleporter(Teleporter::LavaTitan) => sd::LAVA_TITAN_CLASS,
            Kind::Teleporter(Teleporter::Kyatt) => sd::KYATT_CLASS,
            Kind::Teleporter(Teleporter::Graahk) => sd::GRAAHK_CLASS,
            Kind::Beaver => sd::BEAVER_CLASS,
            Kind::Kitten => sd::KITTEN_CLASS,
            Kind::Macaw => sd::MACAW_CLASS,
            Kind::RemoteView => sd::REMOTE_VIEW_CLASS,
        }
    }
    fn simple(self) -> &'static str {
        // getSimpleName(): an inner class's own name.
        let name = self.class().rsplit('.').next().unwrap_or("");
        name.rsplit('$').next().unwrap_or(name)
    }
    /// The class whose scan entry registers the dialogue: MacawDialogue is
    /// defined by `MacawNPC.newInstance`.
    fn scanned(self) -> &'static str {
        match self {
            Kind::Macaw => sd::MACAW_NPC_CLASS,
            other => other.class(),
        }
    }
    fn ids(self) -> Vec<i32> {
        match self {
            Kind::Familiar => sd::FAMILIAR_DIALOGUE_IDS.to_vec(),
            Kind::Dismiss => vec![sd::dialogue_key(sd::DISMISS_DIALOGUE)],
            Kind::Teleporter(Teleporter::LavaTitan) => sd::LAVA_TITAN_DIALOGUE.to_vec(),
            Kind::Teleporter(Teleporter::Kyatt) => sd::KYATT_DIALOGUE.to_vec(),
            Kind::Teleporter(Teleporter::Graahk) => sd::GRAAHK_DIALOGUE.to_vec(),
            Kind::Beaver => sd::BEAVER_DIALOGUE.to_vec(),
            Kind::Kitten => sd::KITTEN_DIALOGUE.to_vec(),
            Kind::Macaw => sd::MACAW_DIALOGUE.to_vec(),
            Kind::RemoteView => vec![sd::dialogue_key(sd::REMOTE_VIEW_DIALOGUE)],
        }
    }
}

/// A familiar dialogue plugin: its kind and its own `familiar` field.
pub struct FamiliarTalk(pub Kind, pub std::sync::Mutex<Option<P>>);
impl FamiliarTalk {
    pub fn new(kind: Kind) -> Self {
        FamiliarTalk(kind, std::sync::Mutex::new(None))
    }
}
impl PluginBody<Live> for FamiliarTalk {
    fn class_name(&self) -> &str {
        self.0.simple()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(self.0.ids())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, FamiliarTalk::new(self.0)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        if matches!(self.0, Kind::Kitten | Kind::Dismiss) {
            // KittenInteractDialogue and DismissDialoguePlugin read no
            // argument (opened without one, the interpreter hands them the
            // key).
            let mut talk = Talk {
                live: host,
                this,
                held: &self.1,
                viewed: None,
            };
            return match self.0 {
                Kind::Kitten => sd::kitten_open(&mut talk),
                _ => sd::dismiss_open(&mut talk),
            }
            .map_err(dialogue_error);
        }
        // `(NPC) args[i]`: an NPC argument (another kind is the cast's
        // ClassCastException; a null one is not passed by this world).
        let mut npcs = vec![];
        for arg in args {
            match arg {
                Arg::Npc(p) => npcs.push(p.clone()),
                Arg::Null => {
                    return Err(d::Error::Binding(
                        "a familiar dialogue opened with a null argument".into(),
                    ));
                }
                _ => return Err(d::Error::Cast),
            }
        }
        let mut talk = Talk {
            live: host,
            this,
            held: &self.1,
            viewed: None,
        };
        match self.0 {
            Kind::Familiar => sd::familiar_open(&mut talk, &npcs),
            Kind::Dismiss => sd::dismiss_open(&mut talk),
            Kind::Teleporter(t) => sd::teleporter_open(&mut talk, t, &npcs),
            Kind::Beaver => sd::beaver_open(&mut talk, &npcs),
            Kind::Kitten => sd::kitten_open(&mut talk),
            Kind::Macaw => sd::macaw_open(&mut talk, &npcs),
            Kind::RemoteView => sd::remote_view_open(&mut talk, &npcs),
        }
        .map_err(dialogue_error)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let mut talk = Talk {
            live: host,
            this,
            held: &self.1,
            viewed: None,
        };
        match self.0 {
            Kind::Familiar => sd::familiar_handle(&mut talk),
            Kind::Dismiss => sd::dismiss_handle(&mut talk, button),
            Kind::Teleporter(t) => sd::teleporter_handle(&mut talk, t, button),
            Kind::Beaver => sd::beaver_handle(&mut talk),
            Kind::Kitten => sd::kitten_handle(&mut talk, button),
            Kind::Macaw => sd::macaw_handle(&mut talk, button),
            Kind::RemoteView => sd::remote_view_handle(&mut talk, button),
        }
        .map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// SpiritKyattOptionPlugin's handler object on its scenery definitions.
pub struct KyattPlugin;
impl option_handler::NativeOptionHandler for KyattPlugin {}

/// A node an option plugin is handed.
#[derive(Clone)]
pub enum OptionNode {
    Npc(P),
    Scenery(doors::Handle),
}

struct Options<'a> {
    live: &'a mut Live,
    p: P,
}
impl sd::OptionHost for Options<'_> {
    type Node = OptionNode;
    fn open_dialogue(&mut self, id: i32, npc: &OptionNode) -> Result<bool> {
        let OptionNode::Npc(npc) = npc else {
            return Err(Error::Cast);
        };
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(self.live, id, &[Arg::Npc(npc.clone())]);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn as_npc(&mut self, node: &OptionNode) -> Result<OptionNode> {
        match node {
            OptionNode::Npc(_) => Ok(node.clone()),
            OptionNode::Scenery(_) => Err(Error::Cast),
        }
    }
    fn id(&mut self, node: &OptionNode) -> Result<i32> {
        match node {
            OptionNode::Npc(p) => self
                .live
                .inner
                .npcs
                .rows
                .get(&p.node())
                .map(|row| row.id)
                .ok_or(Error::Null),
            OptionNode::Scenery(object) => Ok(object.read().id),
        }
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        let animation = crate::world::animation::Animation::new(id);
        cp::Host::animate(self.live, &self.p, Some(&animation))
            .map(|_| ())
            .map_err(fail)
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        // Entity.teleport(location): `properties.teleportLocation = location`.
        let actor = self.live.inner.state.actor(self.p.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(doors::Location::new(x, y, z));
        Ok(())
    }
    fn inventory_add(&mut self, id: i32) -> Result<bool> {
        let node = super::super::items::Node::Player(self.p.0.clone());
        let added = super::super::items::everyday::Everyday(super::super::items::Ctx(self.live))
            .add_to_inventory(&node, id, 1)
            .map_err(fail);
        self.live.inner.drain(&self.p);
        added
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn replace_scenery(&mut self, scenery: &OptionNode, id: i32, ticks: i32) -> Result<()> {
        // SceneryBuilder.replace(remove, remove.transform(id), ticks):
        // replace(remove, construct, ticks, true).
        let OptionNode::Scenery(remove) = scenery else {
            return Err(Error::Cast);
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::transform(
            &mut walk.scene.definitions,
            remove,
            id,
            None,
            None,
            None,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(remove),
            Some(&construct),
            ReplaceMode::Temporary { clip: true, ticks },
        )
        .map(|_| ())
        .map_err(fail)
    }
}

impl Live {
    /// The familiar dialogue classes the start-up scan names, registered
    /// (`DialoguePlugin.init`), then the option plugins' `newInstance`.
    pub fn install_familiar_dialogues(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let registry = self.round.talk.registry.clone();
        for kind in Kind::ALL {
            if !scanned.contains(&kind.scanned()) {
                continue;
            }
            Plugin::prototype(FamiliarTalk::new(kind))
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", kind.class()))?;
        }
        for (class, npcs) in [
            (sd::LAVA_TITAN_OPTION_CLASS, &sd::LAVA_TITAN_OPTIONS[..]),
            (sd::GRAAHK_OPTION_CLASS, &sd::GRAAHK_OPTIONS[..]),
            (sd::KYATT_OPTION_CLASS, &sd::KYATT_NPC_OPTIONS[..]),
        ] {
            if !scanned.contains(&class) {
                continue;
            }
            for (id, key) in npcs {
                self.put_content_npc_handler(*id, key, class);
            }
            if class == sd::KYATT_OPTION_CLASS {
                let plugin = option_handler::Handler::new(class, KyattPlugin);
                for (id, key) in sd::KYATT_SCENERY_OPTIONS {
                    let definition = self.walk.scene.definitions.for_id(id);
                    let handlers = definition.read().handlers.clone();
                    handlers.write().insert(
                        key.to_owned(),
                        crate::definitions::property::Property::OptionHandler(plugin.clone()),
                    );
                }
            }
        }
        Ok(())
    }

    /// The familiar dialogues' world pulses due this tick:
    /// KittenInteractDialogue's chase `Pulse(5)` (the familiar is called
    /// back and the rat gets away) and RemoteViewer's view and reset. A
    /// player gone drops the pulse; a failing body is logged.
    pub fn familiar_dialogue_pulses(&mut self) {
        let now = self.inner.ticks;
        let (due, later): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.inner.familiars.dialogue_pulses)
                .into_iter()
                .partition(|(_, at, _)| *at <= now);
        self.inner.familiars.dialogue_pulses.extend(later);
        for (p, _, pending) in due {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let kind = match pending {
                Pending::Vermin => Kind::Kitten,
                Pending::View(..) => Kind::RemoteView,
            };
            let held = std::sync::Mutex::new(None);
            let (pending, viewed) = match pending {
                Pending::View(pulse, viewed) => (Pending::View(pulse, None), viewed),
                other => (other, None),
            };
            let result = match Plugin::new(self, Some(p.0.clone()), FamiliarTalk::new(kind)) {
                Ok(this) => {
                    let mut talk = Talk {
                        live: self,
                        this: &this,
                        held: &held,
                        viewed,
                    };
                    match pending {
                        Pending::Vermin => sd::kitten_vermin_pulse(&mut talk).map(|_| ()),
                        Pending::View(pulse, _) => sd::view_pulse(&mut talk, pulse).map(|_| ()),
                    }
                }
                Err(e) => Err(fail(e)),
            };
            self.inner.drain(&p);
            if let Err(e) = result {
                self.inner
                    .log_line(format!("{} pulse: {e:?}", kind.simple()));
            }
        }
    }

    /// Whether a content NPC handler class is one of these option plugins.
    pub fn is_familiar_option_plugin(class: &str) -> bool {
        [
            sd::LAVA_TITAN_OPTION_CLASS,
            sd::GRAAHK_OPTION_CLASS,
            sd::KYATT_OPTION_CLASS,
        ]
        .contains(&class)
    }

    /// The option plugin's `handle(player, npc, option)` on an NPC.
    pub fn familiar_option_plugin(&mut self, p: &P, npc: &P, class: &str) -> Result<bool> {
        let node = OptionNode::Npc(npc.clone());
        let mut host = Options {
            live: self,
            p: p.clone(),
        };
        let handled = match class {
            sd::LAVA_TITAN_OPTION_CLASS => sd::lava_titan_option(&mut host, &node),
            sd::GRAAHK_OPTION_CLASS => sd::graahk_option(&mut host, &node),
            _ => sd::kyatt_option(&mut host, &node),
        };
        self.inner.drain(p);
        handled
    }

    /// `SpiritKyattOptionPlugin.handle(player, scenery, option)`.
    pub fn kyatt_scenery_option(&mut self, p: &P, object: &doors::Handle) -> Result<bool> {
        let node = OptionNode::Scenery(object.clone());
        let mut host = Options {
            live: self,
            p: p.clone(),
        };
        let handled = sd::kyatt_option(&mut host, &node);
        self.inner.drain(p);
        handled
    }
}
