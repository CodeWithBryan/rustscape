//! The live world's answers to `world::content::varrock::reldo_dialogue::Host`
//! (content/region/misthalin/varrock/quest/shieldofarrav/ReldoDialogue.java):
//! the Varrock diary statics refuse by name (diary rewards are not ported;
//! docs/live-world.md), as Vannaka's do.
use super::super::host::Live;
use crate::world::{
    content::{self, varrock::reldo_dialogue},
    dialogue::{NodeHandle, Result},
};

impl reldo_dialogue::Host for Live {
    fn reldo_varrock_diary(
        &mut self,
        _: &NodeHandle,
        call: reldo_dialogue::DiaryCall,
    ) -> Result<bool> {
        use reldo_dialogue::DiaryCall;
        let what = match call {
            DiaryCall::CanClaim => "AchievementDiary.canClaimLevelRewards (diary rewards)",
            DiaryCall::CanReplace => "AchievementDiary.canReplaceReward (diary rewards)",
            DiaryCall::FlagRewarded => "AchievementDiary.flagRewarded (diary rewards)",
            DiaryCall::GrantReplacement => "AchievementDiary.grantReplacement (diary rewards)",
        };
        Err(content::refused(what))
    }
}
