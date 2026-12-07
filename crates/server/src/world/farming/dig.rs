//! `DigUpPatchDialogue` (the DialoguePlugin 67984003 that UseWithPatchHandler
//! opens for a spade used on a living patch) and its queued script, over
//! [`DigTalk`]. The plugin's `patch` field is the patch's `FarmingPatch`;
//! the script looks the patch up again, as the other farming scripts do.
use super::{
    Crops, Error, FarmingPatch, PatchType, Plantable, Result,
    actions::{Actions, DIGSPADE, SPADE_DIG_ANIM, Script},
};

/// `getIds()`.
pub const DIALOGUE: i32 = 67_984_003;
pub const CLASS: &str = "content.global.skill.farming.DigUpPatchDialogue";
pub const SIMPLE_NAME: &str = "DigUpPatchDialogue";

/// The calls the dialogue makes besides the handlers' services.
pub trait DigTalk: Actions {
    /// `sendDialogueOptions(player, title, *options)`.
    fn options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// The plugin's `end()`.
    fn end(&mut self) -> Result<()>;
}

/// The plugin's fields: `patch` and its `stage`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DigUp {
    pub patch: Option<FarmingPatch>,
    pub stage: i32,
}

impl DigUp {
    /// `open(args)`: `args[0] as Patch`.
    pub fn open(
        &mut self,
        h: &mut impl DigTalk,
        crops: &mut Crops,
        fp: FarmingPatch,
    ) -> Result<bool> {
        self.patch = Some(fp);
        let i = crops.get_patch(fp, true).expect("an added patch");
        let p = crops.patches[i].1.clone();
        if p.is_weedy(h)? || p.is_empty_and_weeded(h)? {
            h.dialogue("There aren't any crops in this patch to dig up.")?;
            self.stage = 1000;
            return Ok(true);
        }
        let kind = fp.patch_type();
        if kind == PatchType::TreePatch {
            let row = p.plantable.ok_or(Error::Null)?.row();
            let stump = p.current_state(h)? == row.value.wrapping_add(row.stages).wrapping_add(2);
            if p.is_grown() && !stump {
                h.message("You need to chop this tree down first.")?;
                self.stage = 1000;
                return Ok(true);
            }
        }
        if kind == PatchType::FruitTreePatch {
            let row = p.plantable.ok_or(Error::Null)?.row();
            let stump = p.current_state(h)? == row.value.wrapping_add(25);
            if p.is_grown() && !stump {
                h.message("You need to chop this tree down first.")?;
                self.stage = 1000;
                return Ok(true);
            }
        }
        h.options(
            "Are you sure you want to dig up this patch?",
            &[
                "Yes, I want to clear it for new crops.",
                "No, I want to leave it as it is.",
            ],
        )?;
        self.stage = 0;
        Ok(true)
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle(&mut self, h: &mut impl DigTalk, button: i32) -> Result<bool> {
        match self.stage {
            0 => {
                if button == 1 {
                    h.end()?;
                    h.message("You start digging the farming patch...")?;
                    h.queue(Script::DigUp { patch: self.patch })?;
                } else {
                    h.end()?;
                }
            }
            1000 => h.end()?,
            _ => {}
        }
        Ok(true)
    }
}

/// The queued script's stages.
pub fn script(
    h: &mut impl Actions,
    crops: &mut Crops,
    patch: Option<FarmingPatch>,
    stage: i32,
) -> Result<bool> {
    match stage {
        0 | 1 => {
            h.animate(SPADE_DIG_ANIM)?;
            h.audio(DIGSPADE)?;
            let d = h.animation_duration(SPADE_DIG_ANIM)?;
            h.delay_script(d.wrapping_add(if stage == 0 { 2 } else { 1 }))
        }
        2 => {
            if let Some(fp) = patch {
                let i = crops.get_patch(fp, true).expect("an added patch");
                let p = crops.patches[i].1.clone();
                let row = p.plantable.map(|p| p.row());
                if fp.patch_type() == PatchType::TreePatch {
                    let value = row.map_or(0, |r| r.value);
                    let stages = row.map_or(0, |r| r.stages);
                    if p.current_state(h)? == value.wrapping_add(stages).wrapping_add(2)
                        && !p.is_weedy(h)?
                        && !p.is_empty_and_weeded(h)?
                    {
                        h.add_item_or_drop(row.map_or(0, |r| r.harvest_item), 1)?;
                    }
                }
                if p.plantable == Some(Plantable::SCARECROW) {
                    h.add_item_or_drop(row.map_or(0, |r| r.harvest_item), 1)?;
                }
                crops.patches[i].1.clear(h)?;
            }
            h.message("You have successfully cleared this patch for new crops.")?;
            h.stop_executing()
        }
        _ => h.stop_executing(),
    }
}
