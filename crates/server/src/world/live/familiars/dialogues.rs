//! The familiars' dialogues and option plugins in the live world
//! (`world::summoning::dialogues`, corpus `fixtures/summoning-dialogues`):
//! native DialoguePlugins whose bodies are the library's
//! (`FamiliarDialoguePlugin`, `DismissDialoguePlugin`, `LavaTitanDialogue`,
//! `SpiritKyattDialogue`, `SpiritGraahkDialogue`, `BeaverDialogue`),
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
}
impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Familiar,
        Kind::Dismiss,
        Kind::Teleporter(Teleporter::LavaTitan),
        Kind::Teleporter(Teleporter::Kyatt),
        Kind::Teleporter(Teleporter::Graahk),
        Kind::Beaver,
    ];
    pub fn class(self) -> &'static str {
        match self {
            Kind::Familiar => sd::FAMILIAR_DIALOGUE_CLASS,
            Kind::Dismiss => sd::DISMISS_CLASS,
            Kind::Teleporter(Teleporter::LavaTitan) => sd::LAVA_TITAN_CLASS,
            Kind::Teleporter(Teleporter::Kyatt) => sd::KYATT_CLASS,
            Kind::Teleporter(Teleporter::Graahk) => sd::GRAAHK_CLASS,
            Kind::Beaver => sd::BEAVER_CLASS,
        }
    }
    fn simple(self) -> &'static str {
        self.class().rsplit('.').next().unwrap_or("")
    }
    fn ids(self) -> Vec<i32> {
        match self {
            Kind::Familiar => sd::FAMILIAR_DIALOGUE_IDS.to_vec(),
            Kind::Dismiss => vec![sd::dialogue_key(sd::DISMISS_DIALOGUE)],
            Kind::Teleporter(Teleporter::LavaTitan) => sd::LAVA_TITAN_DIALOGUE.to_vec(),
            Kind::Teleporter(Teleporter::Kyatt) => sd::KYATT_DIALOGUE.to_vec(),
            Kind::Teleporter(Teleporter::Graahk) => sd::GRAAHK_DIALOGUE.to_vec(),
            Kind::Beaver => sd::BEAVER_DIALOGUE.to_vec(),
        }
    }
}

/// A familiar dialogue plugin.
pub struct FamiliarTalk(pub Kind);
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
        Plugin::new(host, player, FamiliarTalk(self.0)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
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
        let mut talk = Talk { live: host, this };
        match self.0 {
            Kind::Familiar => sd::familiar_open(&mut talk, &npcs),
            Kind::Dismiss => sd::dismiss_open(&mut talk),
            Kind::Teleporter(t) => sd::teleporter_open(&mut talk, t, &npcs),
            Kind::Beaver => sd::beaver_open(&mut talk, &npcs),
        }
        .map_err(dialogue_error)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let mut talk = Talk { live: host, this };
        match self.0 {
            Kind::Familiar => sd::familiar_handle(&mut talk),
            Kind::Dismiss => sd::dismiss_handle(&mut talk, button),
            Kind::Teleporter(t) => sd::teleporter_handle(&mut talk, t, button),
            Kind::Beaver => sd::beaver_handle(&mut talk),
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
            if !scanned.contains(&kind.class()) {
                continue;
            }
            Plugin::prototype(FamiliarTalk(kind))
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
