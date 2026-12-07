//! The live world's answers to `world::content::global::slayer_master_dialogue::Host`
//! (content/global/skill/slayer/SlayerMasterDialogue.java).
//!
//! - Animal Magnetism runs through the world's quest framework
//!   (`inner.quest_call`, world/live/quests.rs): it is a `NotPorted` quest,
//!   so its stage is the save's and `setStage` refuses by name.
//! - The SlayerManager and Master calls run `world::slayer` on the player's
//!   manager with the live slayer host (live/slayer.rs): `generate` draws
//!   from the world's shared generator and sets the task varp.
//! - `hasItem` asks the inventory, the bank and the equipment in that
//!   order; `remove(Item...)` removes each without an update, then updates
//!   the inventory once.
//! - Refused by name: the Varrock Achievement Diary statics (no diary
//!   rewards in this world). `Skillcape.purchase` is the shared tutors
//!   service's refusal.
use super::super::{P, host::Live, slayer::dialogue_error};
use crate::world::{
    content::{
        self,
        global::slayer_master_dialogue::{self as smd, DiaryCall},
        lumbridge::{lumbridge_cook_dialogue as cook, tutors::Container},
    },
    dialogue::{Error, NodeHandle, Result},
    slayer::{Master, manager},
};

impl Live {
    fn slayer_master_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
}

impl smd::Host for Live {
    fn slayer_master_quest(
        &mut self,
        player: &NodeHandle,
        call: cook::QuestCall,
    ) -> Result<Option<i32>> {
        let p = self.slayer_master_player(player)?;
        self.inner
            .quest_call(&p, |h, me| {
                cook::quest_call(h, me, smd::ANIMAL_MAGNETISM, call)
            })
            .map_err(cook::dialogue_error)
    }
    fn slayer_has_started(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.slayer_master_player(player)?;
        self.with_slayer(&p, None, |m, _| Ok(m.has_started()))
            .map_err(dialogue_error)
    }
    fn slayer_has_task(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.slayer_master_player(player)?;
        self.with_slayer(&p, None, |m, _| Ok(m.has_task()))
            .map_err(dialogue_error)
    }
    fn slayer_generate(&mut self, player: &NodeHandle, master: Master) -> Result<()> {
        let p = self.slayer_master_player(player)?;
        self.slayer_generate(&p, master).map_err(dialogue_error)
    }
    fn slayer_task_name(&mut self, player: &NodeHandle) -> Result<String> {
        let p = self.slayer_master_player(player)?;
        self.with_slayer(&p, None, |m, h| m.task_name(h))
            .map_err(dialogue_error)
    }
    fn slayer_amount(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.slayer_master_player(player)?;
        self.with_slayer(&p, None, |m, _| Ok(m.amount()))
            .map_err(dialogue_error)
    }
    fn slayer_tip(&mut self, player: &NodeHandle) -> Result<Vec<String>> {
        let p = self.slayer_master_player(player)?;
        let task = self
            .with_slayer(&p, None, |m, _| m.flags.task())
            .map_err(dialogue_error)?;
        Ok(task
            .row()
            .info
            .iter()
            .map(|line| (*line).to_owned())
            .collect())
    }
    fn master_has_requirements(&mut self, player: &NodeHandle, master: Master) -> Result<bool> {
        let p = self.slayer_master_player(player)?;
        self.with_slayer(&p, None, |_, h| manager::has_requirements(h, master))
            .map_err(dialogue_error)
    }
    fn master_has_same_task(&mut self, player: &NodeHandle, master: Master) -> Result<bool> {
        let p = self.slayer_master_player(player)?;
        self.with_slayer(&p, None, |m, h| manager::has_same_task(m, h, master))
            .map_err(dialogue_error)
    }
    fn player_has_item(
        &mut self,
        player: &NodeHandle,
        item: &crate::inventory::item::Handle,
    ) -> Result<bool> {
        for c in [Container::Inventory, Container::Bank, Container::Equipment] {
            if content::Services::container_contains_item(self, player, c, item)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn inventory_remove_all(
        &mut self,
        player: &NodeHandle,
        items: &[crate::inventory::item::Handle],
    ) -> Result<bool> {
        self.content_container(player, Container::Inventory, |c, defs, ctx| {
            let mut all = true;
            for item in items {
                if !c.remove(Some(item), None, false, defs, ctx)? {
                    all = false;
                }
            }
            c.update(None, defs, ctx)?;
            Ok(all)
        })
    }
    fn varrock_diary(&mut self, _: &NodeHandle, call: DiaryCall) -> Result<bool> {
        let what = match call {
            DiaryCall::CanClaim => "AchievementDiary.canClaimLevelRewards (diary rewards)",
            DiaryCall::CanReplace => "AchievementDiary.canReplaceReward (diary rewards)",
            DiaryCall::GrantReplacement => "AchievementDiary.grantReplacement (diary rewards)",
        };
        Err(content::refused(what))
    }
}
