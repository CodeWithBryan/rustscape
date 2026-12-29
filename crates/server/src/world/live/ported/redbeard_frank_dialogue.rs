//! The live world's answers to `world::content::portsarim::redbeard_frank_dialogue::Host`
//! (content/region/asgarnia/portsarim/dialogue/RedbeardFrankDialogue.java):
//! the Falador Achievement Diary statics over the player's persisted diary
//! (`world::player_managers::diary` through `subclasses::with_diaries`).
//! `canReplaceReward`, `hasClaimedLevelRewards` and `hasCompletedLevel` read
//! it; `flagRewarded` and `grantReplacement` refuse by name (diary rewards
//! are not ported in this world, as for Reldo and Vannaka).
use super::super::{P, host::Live, subclasses::with_diaries};
use crate::world::{
    content::portsarim::redbeard_frank_dialogue::{self as rf, DiaryCall},
    dialogue::{Error, NodeHandle, Result},
    player_managers::{diary, diary_data::TYPES},
};

impl rf::Host for Live {
    fn frank_falador_diary(
        &mut self,
        player: &NodeHandle,
        call: DiaryCall,
        level: i32,
    ) -> Result<bool> {
        let kind = TYPES
            .iter()
            .position(|t| t.constant == "FALADOR")
            .ok_or(Error::Index)?;
        let p = P(player.clone());
        let result = with_diaries(self, &p, |h, owner| match call {
            DiaryCall::CanReplace => diary::can_replace_reward(h, owner, kind, level),
            DiaryCall::HasClaimed => diary::has_claimed_level_rewards(h, owner, kind, level),
            DiaryCall::HasCompleted => diary::has_completed_level(h, owner, kind, level),
            DiaryCall::FlagRewarded => Err(crate::world::player_managers::Error::Binding(
                "not ported in the live world: AchievementDiary.flagRewarded (diary rewards)"
                    .into(),
            )),
            DiaryCall::GrantReplacement => Err(crate::world::player_managers::Error::Binding(
                "not ported in the live world: AchievementDiary.grantReplacement (diary rewards)"
                    .into(),
            )),
        });
        result.map_err(|e| Error::Binding(format!("{e:?}")))
    }
}
