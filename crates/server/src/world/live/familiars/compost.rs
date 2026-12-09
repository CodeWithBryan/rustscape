//! `CompostMoundNPC.configureFamiliar`'s dialogue in the live world
//! (`world::summoning::specials::scenery`, corpus `fixtures/familiar-specials`;
//! its `CompostBucketPlugin` is one of `sp::plugins`' use-with handlers):
//! `CompostMoundDialogue`, the mound's "Interact" dialogue, registered for
//! its ids unless the interpreter already holds 6872 (a native
//! DialoguePlugin whose body is the library's).
use super::super::{P, host::Live};
use super::specials::SpecialHost;
use crate::world::{
    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody},
    summoning::specials::{self as sp, Host as _, scenery},
};

fn fail(e: impl std::fmt::Debug) -> sp::Error {
    sp::Error::Binding(format!("{e:?}"))
}
fn dialogue_error(e: sp::Error) -> d::Error {
    match e {
        sp::Error::Null => d::Error::Null,
        sp::Error::Cast => d::Error::Cast,
        sp::Error::Index => d::Error::Index,
        sp::Error::Binding(s) => d::Error::Binding(s),
    }
}

/// The dialogue's calls over one plugin.
struct Talk<'a> {
    live: &'a mut Live,
    this: &'a Plugin<Live>,
}
impl Talk<'_> {
    fn special(&mut self) -> SpecialHost<'_> {
        SpecialHost {
            live: self.live,
            familiar: None,
            removed: None,
            handler: None,
        }
    }
}

impl scenery::Dialogue for Talk<'_> {
    type Node = P;
    fn player(&mut self) -> sp::Result<P> {
        self.this.player().map(P).ok_or(sp::Error::Null)
    }
    fn options(&mut self, options: &[&str]) -> sp::Result<()> {
        // options(...): sendOptions("Select an Option", options).
        let lines = crate::world::content::java_plugin::lines(options);
        self.this
            .options(self.live, &lines)
            .map(|_| ())
            .map_err(fail)
    }
    fn npc(&mut self, lines: &[&str]) -> sp::Result<()> {
        // npc(...) of a plugin whose npc is null: getIds()[0] speaks.
        let lines = crate::world::content::java_plugin::lines(lines);
        self.this
            .npc_lines(self.live, &lines)
            .map(|_| ())
            .map_err(fail)
    }
    fn say(&mut self, lines: &[&str]) -> sp::Result<()> {
        let lines = crate::world::content::java_plugin::lines(lines);
        self.this
            .player_lines(self.live, &lines)
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self) -> sp::Result<()> {
        self.this.end(self.live).map_err(fail)
    }
    fn open_forager_interface(&mut self) -> sp::Result<()> {
        // ((Forager) player.getFamiliarManager().getFamiliar()).openInterface().
        let p = scenery::Dialogue::player(self)?;
        let familiar = self
            .live
            .familiar_of_player(p.node())
            .ok_or(sp::Error::Null)?;
        match familiar.class() {
            super::Class::Content(class) if class.is_forager() => familiar
                .open_interface(self.live)
                .map_err(super::specials::framework_error),
            _ => Err(sp::Error::Cast),
        }
    }
    fn level(&mut self, player: &P, skill: i32) -> sp::Result<i32> {
        self.special().level(player, skill)
    }
    fn static_level(&mut self, player: &P, skill: i32) -> sp::Result<i32> {
        self.special().static_level(player, skill)
    }
    fn update_level_by(&mut self, player: &P, skill: i32, amount: i32) -> sp::Result<()> {
        self.special().update_level_by(player, skill, amount)
    }
    fn message(&mut self, player: &P, text: &str) -> sp::Result<()> {
        self.special().message(player, text)
    }
}

/// `CompostMoundDialogue`.
pub struct CompostMoundDialogue;
impl PluginBody<Live> for CompostMoundDialogue {
    fn class_name(&self) -> &str {
        "CompostMoundDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(scenery::COMPOST_MOUND.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, CompostMoundDialogue).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        let mut talk = Talk { live: host, this };
        scenery::compost_dialogue_open(&mut talk).map_err(dialogue_error)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let stage = this.stage();
        let mut talk = Talk { live: host, this };
        let next =
            scenery::compost_dialogue_handle(&mut talk, stage, button).map_err(dialogue_error)?;
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// The end of `CompostMoundNPC.configureFamiliar()` (its
    /// `CompostBucketPlugin` is `sp::plugins`'): the dialogue unless 6872
    /// already has one.
    pub(super) fn configure_compost_dialogue(&mut self) -> std::result::Result<(), String> {
        let registry = self.round.talk.registry.clone();
        if !registry.contains(scenery::COMPOST_MOUND[1]) {
            Plugin::prototype(CompostMoundDialogue)
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", scenery::COMPOST_DIALOGUE))?;
        }
        Ok(())
    }
}
