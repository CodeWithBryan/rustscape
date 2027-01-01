//! `MerlinCrystal` (content/region/kandarin/seers/quest/merlinsquest/MerlinCrystal.java): King Arthur asks for
//! Merlin to be freed from the crystal. The stages run 10 (Arthur), 20 (Gawain), 30 and 40 (Lancelot, Arhein), 50
//! (Mordred slain), 60 (the Lady of the Lake), 70 (Excalibur), 80 (the incantation), 90 (Thrantax bound), 99 (Merlin
//! freed), 100 complete. The journal is one `line` per stage argument; `newInstance` defines the quest's fifteen
//! plugins.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/merlins-crystal.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, quest, repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.seers.quest.merlinsquest.MerlinCrystal";
/// `Quests.MERLINS_CRYSTAL`.
pub const MERLINS_CRYSTAL: &str = "MERLINS_CRYSTAL";
/// `Items.EXCALIBUR_35`.
pub const EXCALIBUR: i32 = 35;
/// What `newInstance` defines, in order.
pub const PLUGINS: [&str; 15] = [
    "content.region.kandarin.seers.quest.merlinsquest.CrateCutscenePlugin",
    "content.region.kandarin.seers.quest.merlinsquest.MerlinCrystalPlugin",
    "content.region.kandarin.seers.quest.merlinsquest.BeggarDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.CandleMakerDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.KingArthurDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.MerlinCrystalOptionPlugin",
    "content.region.kandarin.seers.quest.merlinsquest.SirKayDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.SirLancelotDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.SirLucan",
    "content.region.kandarin.seers.quest.merlinsquest.SirMordredNPC",
    "content.region.kandarin.seers.quest.merlinsquest.SirPalomedes",
    "content.region.kandarin.seers.quest.merlinsquest.SirGawainDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.TheLadyOfTheLake",
    "content.region.kandarin.seers.quest.merlinsquest.ThrantaxDialogue",
    "content.region.kandarin.seers.quest.merlinsquest.RenegadeKnightDialogue",
];

/// The quest object: `Quest(Quests.MERLINS_CRYSTAL, 87, 86, 6, 14, 0, 1, 7)`; `newInstance` answers itself.
pub struct MerlinCrystal {
    definition: Definition,
}

impl Default for MerlinCrystal {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(MERLINS_CRYSTAL).expect("a Quests constant"),
                index: 87,
                button: 86,
                points: 6,
                configs: vec![14, 0, 1, 7],
            },
        }
    }
}

/// The journal's text for a stage argument (the original's `switch`; no other stage draws a line).
pub fn journal_text(stage: i32) -> Option<&'static str> {
    match stage {
        0 => Some(
            "<blue>I can start this quest by speaking to <red>King Arthur<blue> at<n> <red>Camelot Castle<blue>, just <red>North West of Catherby<n><blue>I must be able to defeat a <red>level 37 enemy",
        ),
        10 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><blue> I should ask the<red> other Knights<blue> if they have any <red>advice<blue> for<n><blue>me on how I should go about doing this.",
        ),
        20 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><blue>Gawain told me it was the work of <red>Morgan Le Faye<blue>.",
        ),
        30 | 40 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><blue>There might be a way to enter with a <red>delivery by sea...",
        ),
        50 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><str>There might be a way to enter with a delivery by sea...<n><blue>I have broken into <red>Keep Le Faye<blue> and slain <red>Sir Mordred<blue>.<n><red>Morgan Le Faye<blue> disclosed the secret of how to free <red>Merlin<blue>.<n><blue> I'll need the sword <red>Excalibur<blue> and a <red>lit black candle<blue> first.<n><blue>According to Morgan, the <red>Lady of the Lake<blue> has the<n><red>sword<blue> that can be used to free Merlin.",
        ),
        60 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><str>There might be a way to enter with a delivery by sea...<n><str>I have broken into Keep Le Faye and slain Sir Mordred.<n><str>Morgan Le Faye disclosed the secret of how to free Merlin.<n><str>I'll need the sword Excalibur and a lit black candle.<n><red>The Lady of the Lake<blue> told me she had the <red>Excalibur<n><blue> but I'd have to meet her in the <red>jewellery store<blue> in <red>Port Sarim<n><blue>before she'd give it to me.",
        ),
        70 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><str>There might be a way to enter with a delivery by sea...<n><str>I have broken into Keep Le Faye and slain Sir Mordred.<n><str>Morgan Le Faye disclosed the secret of how to free Merlin.<n><str>I'll need the sword Excalibur and a lit black candle.<n><str>The Lady of the Lake told me she had the Excalibur<n> <str>but I'd have to visit the jewellery store in Port Sarim first.</str><n><blue>I have the sword <red>Excalibur<blue> and can free <red>Merlin<blue> from the crystal.<n><blue>I must now memorize an incantation inscribed on a <red>Chaos altar<n><blue>that is located somewhere in the world in order to banish<n><blue>the spirit.<n><blue>I will also need to find some <red>bat bones<blue> and drop them<n><blue>on the magical symbol to the <red>North East of Camelot<blue>.<n><blue>after I have learned the incantation.",
        ),
        80 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><str>There might be a way to enter with a delivery by sea...<n><str>I have broken into Keep Le Faye and slain Sir Mordred.<n><str>Morgan Le Faye disclosed the secret of how to free Merlin.<n><str>I'll need the sword Excalibur and a lit black candle.<n><str>The Lady of the Lake told me she had the Excalibur<n> <str>but I'd have to visit the jewellery store in Port Sarim first.<n><str>I have the sword Excalibur and can free Merlin from the crystal.<n><str>I must now memorize an incantation inscribed on a Chaos altar<n><str>that is located somewhere in the world in order to banish<n><str>the spirit.<n><blue> I managed to find the <red>Chaos Altar<blue> that Morgan described.<n><blue>The incantation is 'Snarthon Candtrick Termanto'.<n><blue>I now need to find some <red>bat bones<blue> and drop them<n><blue>on the magical symbol to the <red>North East of Camelot<blue>.",
        ),
        90 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><str>There might be a way to enter with a delivery by sea...<n><str>I have broken into Keep Le Faye and slain Sir Mordred.<n><str>Morgan Le Faye disclosed the secret of how to free Merlin.<n><str>I'll need the sword Excalibur and a lit black candle.<n><str>The Lady of the Lake told me she had the Excalibur<n> <str>but I'd have to visit the jewellery store in Port Sarim first.<n><str>I have the sword Excalibur and can free Merlin from the crystal.<n><str>I must now memorize an incantation inscribed on a Chaos altar<n><str>that is located somewhere in the world in order to banish<n><str>the spirit.<n><blue>Now is your time to free <red>Merlin!",
        ),
        99 => Some(
            "<str>I spoke to King Arthur and he said I would be worthy of <n><str>becoming a Knight of the Round Table if I could free Merlin<n><str>from a giant crystal that he has been trapped in.</str><n><str>Gawain told me it was the work of Morgan Le Faye.<n><str>I told Lancelot of Gawain's suspicions, and he told me that<n><str>Mordred's Fortress is not completely impenetrable.<n><str>There might be a way to enter with a delivery by sea...<n><str>I have broken into Keep Le Faye and slain Sir Mordred.<n><str>Morgan Le Faye disclosed the secret of how to free Merlin.<n><str>I'll need the sword Excalibur and a lit black candle.<n><str>The Lady of the Lake told me she had the Excalibur<n> <str>but I'd have to visit the jewellery store in Port Sarim first.<n><str>I have the sword Excalibur and can free Merlin from the crystal.<n><str>I must now memorize an incantation inscribed on a Chaos altar<n><str>that is located somewhere in the world in order to banish<n><str>the spirit.<n><blue>Speak to <red>King Arthur<blue> for a reward.",
        ),
        100 => Some(
            "<str>You helped King Arthur free Merlin from the crystal.<n><n><col=FF0000>QUEST COMPLETE!</col>",
        ),
        _ => None,
    }
}

impl Quest for MerlinCrystal {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        for plugin in PLUGINS {
            h.define_plugin(plugin)?;
        }
        Ok(())
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's text from line 11.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        match journal_text(stage) {
            Some(text) => quest::line(h, player, text, 11),
            None => Ok(()),
        }
    }

    /// `finish(player)`: the base body, the reward lines and Excalibur's model (PacketDispatch), then
    /// `syncronizeTab`.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "6 Quest Points", 277, 8 + 2)?;
        h.send_string(player, "Excalibur", 277, 9 + 2)?;
        h.item_zoom(player, EXCALIBUR, 235, 277, 3 + 2)?;
        repository::syncronize_tab(h, player)
    }

    /// `hasRequirements(player)`: always true.
    fn has_requirements(&self, _h: &mut dyn QuestHost, _player: Player) -> Result<bool> {
        Ok(true)
    }
}
