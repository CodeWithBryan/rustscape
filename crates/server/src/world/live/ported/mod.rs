//! Ported content in the live world (`world::content`): the live world as
//! its host and the registration of the ported classes. The class scan's
//! `scan.initializable` is walked in the original's order; a class of a
//! `content::PORTS` entry marked `live` goes through ClassScanner's branch for its plugin type
//! (DIALOGUE: `init()`, which adds its ids to `DialogueInterpreter.PLUGINS`).
//! Every other scanned class stays not ported, as before. See
//! docs/content-porting.md.
use super::{P, host::Live};
use crate::world::{
    content,
    dialogue::{Error, NodeHandle, Result, Text},
};

mod harlan_dialogue;
pub mod listeners;
mod lumbridge_cook_dialogue;
mod lumbridge_guide_dialogue;
mod magic_tutor_dialogue;
mod npc_options;
mod ranged_tutor_dialogue;
mod tutors;

fn utf16(text: &str) -> Text {
    text.encode_utf16().collect()
}

impl content::Services for Live {
    fn settings_name(&mut self) -> crate::world::dialogue::Result<Option<Text>> {
        // The live world always has its settings (GameSettings.name is
        // ServerConstants.SERVER_NAME).
        Ok(Some(utf16(&self.inner.constants.server_name)))
    }
    fn server_name(&mut self) -> Result<Text> {
        Ok(utf16(&self.inner.constants.server_name))
    }
    fn random_next_int(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.RANDOM, the world's shared generator (Random.nextInt
        // throws IllegalArgumentException for a bound below 1).
        self.inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::IllegalArgument("bound must be positive".into()))
    }
    fn open_shop(&mut self, npc: &P, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.npc_open_shop(npc, &p)
            .map_err(|e| Error::Binding(format!("NPC.openShop: {e:?}")))
    }
    fn diary_is_complete(&mut self, _: &NodeHandle, diary: &str, _: i32, _: i32) -> Result<bool> {
        // Only ManDialoguePlugin's cider branch calls it, which no caller of
        // the pinned source reaches (it needs an Item argument to open).
        Err(content::refused(&format!(
            "AchievementDiary.isComplete of {diary} from content (diaries from dialogues are not joined)"
        )))
    }
    fn diary_update_task(
        &mut self,
        _: &NodeHandle,
        diary: &str,
        _: i32,
        _: i32,
        _: bool,
    ) -> Result<()> {
        Err(content::refused(&format!(
            "AchievementDiary.updateTask of {diary} from content (diaries from dialogues are not joined)"
        )))
    }
}

impl Live {
    /// Registers the ported content of [`content::live_dialogues`], walking
    /// `scan.initializable` so those classes keep the original's order among
    /// themselves. Called once at boot after the install round and the other
    /// installs (the original registers every scanned plugin in one pass; the
    /// native world installs its libraries first, so ported content comes
    /// last). As in ClassScanner.definePlugin, a failing `init()` is printed
    /// and the scan goes on: it does not stop the boot.
    pub fn install_ported(&mut self) -> std::result::Result<(), String> {
        let registry = self.round.talk.registry.clone();
        for name in crate::startup::scan::section("scan.initializable") {
            if content::LIVE_NPC_OPTION_HANDLERS.contains(&name) {
                // ClassScanner's OPTION_HANDLER branch: newInstance(null).
                let Some(handler) = content::npc_option_handler::<Live>(name) else {
                    return Err(format!(
                        "{name} is in LIVE_NPC_OPTION_HANDLERS without an npc_option_handler arm"
                    ));
                };
                if let Err(e) = (handler.new_instance)(self) {
                    self.inner
                        .log_line(format!("printStackTrace {name}.newInstance: {e:?}"));
                }
                continue;
            }
            if !content::live_dialogues().any(|class| class == name) {
                continue;
            }
            let Some(plugin) = content::dialogue_plugin::<Live>(name) else {
                return Err(format!(
                    "{name} is a live content::PORTS class without a dialogue_plugin"
                ));
            };
            if let Err(e) = plugin.init(self, &registry) {
                // definePlugin's catch: e.printStackTrace(), no log line.
                self.inner
                    .log_line(format!("printStackTrace {name}.init: {e:?}"));
            }
        }
        Ok(())
    }
}
