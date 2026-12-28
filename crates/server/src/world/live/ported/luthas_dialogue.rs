//! The live world's answers to `world::content::karamja::luthas_dialogue::Host`
//! (LuthasDialogue, WydinDialogue): the saved GlobalData fields of the
//! player's profile (`profile.saved.global`).
use super::super::{P, host::Live};
use crate::world::{
    content::karamja::luthas_dialogue::{self, Global},
    dialogue::{Error, NodeHandle, Result},
};

impl luthas_dialogue::Host for Live {
    fn global_get(&mut self, player: &NodeHandle, field: Global) -> Result<i32> {
        self.inner
            .with_profile(&P(player.clone()), |profile| {
                let g = &profile.saved.global;
                match field {
                    Global::LuthasTask => g.luthas_task as i32,
                    Global::KaramjaBananas => g.karamja_bananas,
                    Global::WydinEmployee => g.wydin_employee as i32,
                }
            })
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
    fn global_set(&mut self, player: &NodeHandle, field: Global, value: i32) -> Result<()> {
        self.inner
            .with_profile(&P(player.clone()), |profile| {
                let g = &mut profile.saved.global;
                match field {
                    Global::LuthasTask => g.luthas_task = value != 0,
                    Global::KaramjaBananas => g.karamja_bananas = value,
                    Global::WydinEmployee => g.wydin_employee = value != 0,
                }
            })
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
}
