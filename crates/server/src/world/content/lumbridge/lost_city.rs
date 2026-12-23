//! `LostCity` (content/region/misthalin/lumbridge/quest/lostcity/LostCity.kt):
//! the quest that opens Zanaris. Its journal, its reward screen, its
//! `setStage` and its login listener, which hook `DramenTreeHook` (the
//! Tree Spirit that guards the Dramen tree, [`Hook::DramenTree`]) on the
//! player. The warrior in the swamp starts it (`warrior_dialogue`), Shamus
//! the leprechaun (`shamus_dialogue`, found by `shamus_tree_listener`) sends
//! the player to Entrana (stage 20), the Tree Spirit's death sets 21
//! (`world::npc_classes`, `Class::TreeSpirit`), and the shed door in the
//! swamp finishes it (`lost_city_listeners`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/lost-city.md has the scope.
use crate::world::quests::{
    self, Definition, Hook, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.lostcity.LostCity";
/// `Quests.LOST_CITY`.
pub const LOST_CITY: &str = "LOST_CITY";
/// `Items.DRAMEN_STAFF_772`.
pub const DRAMEN_STAFF: i32 = 772;
/// `Items.DRAMEN_BRANCH_771`.
pub const DRAMEN_BRANCH: i32 = 771;
/// `Skills.WOODCUTTING`.
pub const WOODCUTTING: i32 = 8;
/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// `Scenery.DRAMEN_TREE_1292`: the tree `DramenTreeHook` watches.
pub const DRAMEN_TREE: i32 = 1292;
/// `NPCs.TREE_SPIRIT_655`.
pub const TREE_SPIRIT: i32 = 655;
/// Where `DramenTreeHook` puts the Tree Spirit: `Location(2862, 9734, 0)`.
pub const SPIRIT_SPAWN: [i32; 3] = [2862, 9734, 0];
/// The attribute `DramenTreeHook` sets (and the spirit removes when its
/// target leaves).
pub const TREE_SPAWNED: &str = "treeSpawned";
/// What the spirit says when it appears.
pub const SPIRIT_CHAT: &str = "You must defeat me before touching the tree!";

/// The quest object: `Quest(Quests.LOST_CITY, 83, 82, 3, 147, 0, 1, 6)`;
/// `newInstance` adds the two `SkillRequirement`s to a list nothing reads
/// and answers itself.
pub struct LostCity {
    definition: Definition,
}

impl Default for LostCity {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(LOST_CITY).expect("a Quests constant"),
                index: 83,
                button: 82,
                points: 3,
                configs: vec![147, 0, 1, 6],
            },
        }
    }
}

const STAGE_10: &str = "<str>According to one of the adventurers in Lumbridge Swamp<br><br><str>the entrance to Zanaris is somewhere around there.<br><br><blue>Apparently there is a <red>leprechaun<blue> hiding in a <red>tree<blue> nearby<br><br><blue>who can tell me how to enter the <red>Lost City of Zanaris";
const STAGE_20: &str = "<str>According to one of the adventurers in Lumbridge Swamp<br><br><str>the entrance to Zanaris is somewhere around there.<br><br><str>I found the Leprechaun hiding in a nearby tree.<br><br><blue>He told me that the entrance to <red>Zanaris<blue> is in the <red>shed<blue> in<br><br><red>Lumbridge swamp<blue> but only if I am carrying a <red>Dramen Staff<br><br><blue>I can find a <red>Dramen Tree <blue>in a cave on <red>Entrana <blue>somewhere";
const STAGE_21_STAFF: &str = "<str>According to one of the adventurers in Lumbridge Swamp<br><br><str>the entrance to Zanaris is somewhere around there.<br><br><str>I found the Leprechaun hiding in a nearby tree.<br><br><str>He told me that the entrance to Zanaris is in the shed in<br><br><str>Lumbridge swamp but only if I am carrying a Dramen Staff.<br><br><str>The Dramen Tree was guarded by a powerful Tree Spirit.<br><br><str>I cut a branch from the tree and crafted a Dramen Staff.<br><br><blue>I should enter <red>Zanaris <blue>by going to the <red>shed <blue>in <red>Lumbridge<br><br><red>Swamp <blue>while keeping the <red>Dramen staff<blue> with me";
const STAGE_21: &str = "<str>According to one of the adventurers in Lumbridge Swamp<br><br><str>the entrance to Zanaris is somewhere around there.<br><br><str>I found the Leprechaun hiding in a nearby tree.<br><br><str>He told me that the entrance to Zanaris is in the shed in<br><br><str>Lumbridge swamp but only if I am carrying a Dramen Staff.<br><br><str>The Dramen Tree was guarded by a powerful Tree Spirit.<br><br><blue>With the <red>Spirit <blue>defeated I can cut a <red>branch <blue>from the tree";
const STAGE_100: &str = "<str>According to one of the adventurers in Lumbridge Swamp<br><br><str>the entrance to Zanaris is somewhere around there.<br><br><str>I found the Leprechaun hiding in a nearby tree.<br><br><str>He told me that the entrance to Zanaris is in the shed in<br><br><str>Lumbridge swamp but only if I am carrying a Dramen Staff.<br><br><str>The Dramen Tree was guarded by a powerful Tree Spirit.<br><br><str>I cut a branch from the tree and crafted a Dramen Staff.<br><br><str>With the mystical Dramen Staff in my possession I was<br><br><str>able to enter Zanaris through the shed in Lumbridge<br><br><str>swamp.<br><br><br><col=FF0000>QUEST COMPLETE!";

impl LostCity {
    /// `drawQuestRequirements(player)`: the two texts, then both levels read
    /// (`hasLevel`: the static level; Woodcutting checked against 35 while
    /// the text says 36), the heading at line 6, each requirement crossed
    /// when met from line 14, and the spirit line.
    fn draw_quest_requirements(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let mut line = 7 + 7;
        let texts = ["Level 31 Crafting", "Level 36 Woodcutting"];
        let met = [
            h.static_level(player, CRAFTING)? >= 31,
            h.static_level(player, WOODCUTTING)? >= 35,
        ];
        let heading = format!("{}To complete this quest I will need:", quest::BLUE);
        quest::line(h, player, &heading, 6)?;
        for i in 0..2 {
            quest::line_crossed(h, player, texts[i], line, met[i])?;
            line += 1;
        }
        let spirit = format!(
            "{}and be able to defeat a {}Level 101 Spirit without weapons",
            quest::BLUE,
            quest::RED
        );
        quest::line(h, player, &spirit, line)
    }
}

/// `player.hasItem(item)`: the inventory's, the bank's, then the
/// equipment's `containsItem` (`contains(id, amount)`), short-circuiting.
fn has_item(h: &mut dyn QuestHost, player: Player, id: i32, amount: i32) -> Result<bool> {
    Ok(h.inventory_contains(player, id, amount)?
        || h.bank_contains(player, id, amount)?
        || h.equipment_contains(player, id, amount)?)
}

impl Quest for LostCity {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the block of the
    /// argument (`when (stage)`); stage 21 reads whether the player has a
    /// Dramen staff anywhere.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        match stage {
            0 => {
                let first = format!(
                    "{}I can start this quest by speaking to the Adventurers in",
                    quest::BLUE
                );
                quest::line(h, player, &first, 4 + 7)?;
                let second = format!("{}the Swamp just south of Lumbridge.", quest::BLUE);
                quest::line(h, player, &second, 5 + 7)?;
                self.draw_quest_requirements(h, player)
            }
            10 => quest::line(h, player, STAGE_10, 4 + 7),
            20 => quest::line(h, player, STAGE_20, 4 + 7),
            21 => {
                if has_item(h, player, DRAMEN_STAFF, 1)? {
                    quest::line(h, player, STAGE_21_STAFF, 4 + 7)
                } else {
                    quest::line(h, player, STAGE_21, 4 + 7)
                }
            }
            100 => quest::line(h, player, STAGE_100, 4 + 7),
            _ => Ok(()),
        }
    }

    /// `finish(player)`: the base body, the Dramen staff's model at zoom
    /// 235, the two reward lines from line 10, then the tab again.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, DRAMEN_STAFF, 235, 277, 3 + 2)?;
        quest::draw_reward(h, player, "3 Quest points", 10)?;
        quest::draw_reward(h, player, "Access to Zanaris", 11)?;
        quests::repository::syncronize_tab(h, player)
    }

    /// `setStage(player, stage)`: the base body; at 20 or below the hook
    /// (again: `Entity.hook` adds the same object once more), at 21 it is
    /// removed. Only a direct `quest.setStage` reaches this: `start`,
    /// `finish` and ContentAPI `setQuestStage` write the repository.
    fn set_stage(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::set_stage(h, &self.definition, player, stage)?;
        if stage <= 20 {
            h.hook(player, Hook::DramenTree)?;
        }
        if stage == 21 {
            h.unhook(player, Hook::DramenTree)?;
        }
        Ok(())
    }
}

/// `login(player)` (LoginListener): the hook for a player at stage 20 or
/// below (ContentAPI `getQuestStage`), a new player included.
pub fn login(this: &LostCity, h: &mut dyn QuestHost, player: Player) -> Result<()> {
    if api::get_quest_stage(h, player, this.definition.quest)? <= 20 {
        h.hook(player, Hook::DramenTree)?;
    }
    Ok(())
}

/// What `DramenTreeHook.process` reaches.
pub trait HookHost {
    type Error;
    /// ContentAPI `getQuestStage(player, LOST_CITY)`.
    fn quest_stage(&mut self) -> std::result::Result<i32, Self::Error>;
    /// `player.getAttribute("treeSpawned", false)`.
    fn tree_spawned(&mut self) -> std::result::Result<bool, Self::Error>;
    /// `TreeSpiritNPC(655, Location(2862, 9734, 0))`, `spirit.target =
    /// player`, `spirit.init()`, `spirit.attack(player)`: the spirit made,
    /// aimed at the player, put in the world and set on the player.
    fn spawn_spirit(&mut self) -> std::result::Result<(), Self::Error>;
    /// `player.setAttribute("treeSpawned", true)`.
    fn set_tree_spawned(&mut self) -> std::result::Result<(), Self::Error>;
    /// `spirit.sendChat(text)`.
    fn spirit_chat(&mut self, text: &str) -> std::result::Result<(), Self::Error>;
}

/// `DramenTreeHook.process(entity, event)`: an interaction with the Dramen
/// tree's "chop down" at stage 20 brings the Tree Spirit out, once until
/// the attribute is removed.
pub fn dramen_tree_hook<H: HookHost>(
    h: &mut H,
    target: i32,
    option: &str,
) -> std::result::Result<(), H::Error> {
    if target != DRAMEN_TREE || option != "chop down" {
        return Ok(());
    }
    if h.quest_stage()? == 20 {
        if h.tree_spawned()? {
            return Ok(());
        }
        h.spawn_spirit()?;
        h.set_tree_spawned()?;
        h.spirit_chat(SPIRIT_CHAT)?;
    }
    Ok(())
}
