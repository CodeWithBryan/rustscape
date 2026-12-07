//! DigUpPatchDialogue in the live world (`world::farming::dig`, corpus
//! `fixtures/farming`): a native DialoguePlugin (67984003) registered when
//! `scan.initializable` names it, opened by UseWithPatchHandler's spade on a
//! living patch with the patch (`Arg::Object("Patch", FarmingPatch)`), and
//! its script a WEAK script of the player's ScriptProcessor
//! (`Script::DigUp`). [`DigTalk`] is answered by the patch handlers' host
//! with the plugin being handled: the interpreter's `sendOptions` and the
//! plugin's `end()`. The spade's use opens the plugin once its patch map is
//! put back (the plugin's `open` reads that map).
use super::{
    super::{P, host::Live},
    farming::Farm,
};
use crate::world::{
    content::java_plugin::lines,
    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody},
    farming::{
        Error, FarmingPatch, Result,
        dig::{self, DigTalk, DigUp},
    },
};
use std::sync::{Arc, Mutex, PoisonError};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl DigTalk for Farm<'_, '_> {
    fn options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        // `player.dialogueInterpreter.sendOptions(title, *options)`.
        let p = self.farm.p.clone();
        let live = &mut *self.farm.live;
        let interpreter = live.interpreter_of(&p);
        interpreter
            .send_options(live, Some(d::text(title)), &lines(options))
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        let plugin = self
            .farm
            .live
            .round
            .farming
            .plugin
            .clone()
            .ok_or(Error::Null)?;
        plugin.end(self.farm.live).map_err(fail)
    }
}

/// DigUpPatchDialogue: its `patch` and `stage`.
pub struct DigPlugin {
    state: Mutex<DigUp>,
}
impl DigPlugin {
    fn new() -> Self {
        Self {
            state: Mutex::new(DigUp::default()),
        }
    }
    fn with<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        body: impl FnOnce(&mut DigUp, &mut Farm<'_, '_>, &mut crate::world::farming::Crops) -> Result<T>,
    ) -> d::Result<T> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut state = *self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let before = host.round.farming.plugin.replace(this.clone());
        let result = host.with_farm(&p, None, |h, crops| body(&mut state, h, crops));
        host.round.farming.plugin = before;
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = state;
        result.map_err(|e| d::Error::Binding(format!("{}: {e:?}", dig::SIMPLE_NAME)))
    }
}
impl PluginBody<Live> for DigPlugin {
    fn class_name(&self) -> &str {
        dig::SIMPLE_NAME
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![dig::DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, Self::new()).map(Some)
    }
    /// `open(args)`: `args[0] as Patch`.
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let fp = match args.first().ok_or(d::Error::Index)? {
            Arg::Object(_, object) => *object
                .clone()
                .downcast::<FarmingPatch>()
                .map_err(|_| d::Error::Cast)?,
            Arg::Null => return Err(d::Error::Null),
            _ => return Err(d::Error::Cast),
        };
        self.with(host, this, |state, h, crops| state.open(h, crops, fp))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.with(host, this, |state, h, _| state.handle(h, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// DigUpPatchDialogue's registration (`scan.initializable`).
    pub fn install_dig_up_dialogue(&mut self) -> std::result::Result<(), String> {
        if crate::startup::scan::section("scan.initializable").contains(&dig::CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(DigPlugin::new())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", dig::CLASS))?;
        }
        Ok(())
    }
    /// `openDialogue(player, 67984003, patch)` once the patch map is back.
    pub(super) fn open_dig_up(&mut self, p: &P) -> Result<()> {
        let Some(fp) = self.round.farming.dig.take() else {
            return Ok(());
        };
        let interpreter = self.interpreter_of(p);
        let opened = interpreter
            .open(self, dig::DIALOGUE, &[Arg::Object("Patch", Arc::new(fp))])
            .map(|_| ())
            .map_err(fail);
        self.inner.drain(p);
        opened
    }
}
