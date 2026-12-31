//! `ShieldofArrav` (content/region/misthalin/varrock/quest/shieldofarrav/ShieldofArrav.java):
//! Reldo's book tells of the Shield of Arrav, stolen by the Phoenix Gang;
//! the player joins the Phoenix Gang (Baraek, Straven, Jonny the Beard's
//! report) or the Black Arm Gang (Charlie the Tramp, Katrine, two Phoenix
//! crossbows), finds the gang's half of the shield, has the curator of
//! Varrock Museum write out half-certificates, joins them with a friend's
//! and claims King Roald's reward.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters (the ten plugins
//! its `newInstance` defines are compile-only stand-ins there).
//! docs/shield-of-arrav.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArrav";
/// `Quests.SHIELD_OF_ARRAV`.
pub const SHIELD_OF_ARRAV: &str = "SHIELD_OF_ARRAV";
/// The plugins `newInstance` defines (`ClassScanner.definePlugins`), in order.
pub const PLUGINS: [&str; 10] = [
    "content.region.misthalin.varrock.quest.shieldofarrav.CertificatePlugin",
    "content.region.misthalin.varrock.quest.shieldofarrav.CuratorHaigHalenDialogue",
    "content.region.misthalin.varrock.quest.shieldofarrav.JohnnyBeardNPC",
    "content.region.misthalin.varrock.quest.shieldofarrav.JonnytheBeardPlugin",
    "content.region.misthalin.varrock.quest.shieldofarrav.KatrineDialogue",
    "content.region.misthalin.varrock.dialogue.KingRoaldDialogue",
    "content.region.misthalin.varrock.quest.shieldofarrav.ReldoDialogue",
    "content.region.misthalin.varrock.quest.shieldofarrav.ShieldArravPlugin",
    "content.region.misthalin.varrock.quest.shieldofarrav.StravenDialogue",
    "content.region.misthalin.varrock.quest.shieldofarrav.WeaponsMasterDialogue",
];

/// `BOOK`, `INTEL_REPORT`, `KEY`, `PHOENIX_SHIELD`, `BLACKARM_SHIELD`.
pub const BOOK: i32 = 757;
pub const INTEL_REPORT: i32 = 761;
pub const KEY: i32 = 759;
pub const PHOENIX_SHIELD: i32 = 763;
pub const BLACKARM_SHIELD: i32 = 765;
/// `BLACKARM_CERTIFICATE` and `PHOENIX_CERTIFICATE` (`new Item(id, 2)`).
pub const BLACKARM_CERTIFICATE: i32 = 11174;
pub const PHOENIX_CERTIFICATE: i32 = 11173;
pub const CERTIFICATE_AMOUNT: i32 = 2;
/// The whole certificate (CertificatePlugin's `CERTIFICATE`).
pub const CERTIFICATE: i32 = 769;
/// The Phoenix crossbow (Katrine's `CROSSBOWS`: two).
pub const PHOENIX_CROSSBOW: i32 = 767;

/// The saved attributes (stored without "/save:").
pub const PHOENIX_GANG: &str = "phoenix-gang";
pub const BLACK_ARM_GANG: &str = "black-arm-gang";
pub const PHOENIX_MISSION: &str = "phoenix-mission";
pub const BLACKARM_MISSION: &str = "blackarm-mission";

/// The quest object: `Quest(Quests.SHIELD_OF_ARRAV, 29, 28, 1, 145, 0, 1,
/// 7)`; `newInstance` defines its ten plugins and answers itself.
pub struct ShieldofArrav {
    definition: Definition,
}

impl Default for ShieldofArrav {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(SHIELD_OF_ARRAV).expect("a Quests constant"),
                index: 29,
                button: 28,
                points: 1,
                configs: vec![145, 0, 1, 7],
            },
        }
    }
}

/// `isPhoenix(player)`: `player.getAttribute("phoenix-gang", false)`.
pub fn is_phoenix(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    h.attribute_bool(player, PHOENIX_GANG, false)
}
/// `isBlackArmMission(player)`.
pub fn is_black_arm_mission(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    h.attribute_bool(player, BLACKARM_MISSION, false)
}
/// `isPhoenixMission(player)`.
pub fn is_phoenix_mission(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    h.attribute_bool(player, PHOENIX_MISSION, false)
}

const READ: [&str; 2] = [
    "<str>I read about a valuable shield stolen long ago by a gang of",
    "<str>thieves with an outstanding reward upon it.",
];
const READ_BARAEK: [&str; 3] = [
    "<str>I read about a valuable shield stolen long ago by a gang of",
    "<str>thieves with an outstanding reward upon it. Baraek told me",
    "<str>the location of the Phoenix Gang hideout.",
];

fn lines(h: &mut dyn QuestHost, player: Player, from: i32, texts: &[&str]) -> Result<()> {
    for (at, text) in (from..).zip(texts) {
        quest::line(h, player, text, at + 7)?;
    }
    Ok(())
}

impl Quest for ShieldofArrav {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: `ClassScanner.definePlugins(...)` of its ten plugins.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        for plugin in PLUGINS {
            h.define_plugin(plugin)?;
        }
        Ok(())
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage; stage 0's lines are PacketDispatch strings, the others `line`
    /// at `n + 7`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let l = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n + 7);
        match stage {
            0 => {
                let texts = [
                    format!(
                        "{BLUE}I can start this quest by speaking to {RED}Reldo {BLUE}in {RED}Varrock's"
                    ),
                    format!(
                        "{RED}Palace Library{BLUE}, or by speaking to {RED}Charlie the Tramp{BLUE} near"
                    ),
                    format!("{BLUE}the {RED}Blue Moon Inn {BLUE}in {RED}Varrock."),
                    format!("{BLUE}I will need a friend to help me and some combat experience"),
                    format!("{BLUE}may be an advantage."),
                ];
                for (n, text) in (4..).zip(&texts) {
                    h.send_string(player, text, 275, n + 7)?;
                }
            }
            10 => {
                l(
                    h,
                    &format!(
                        "{RED}Reldo {BLUE}says there is a {RED}quest {BLUE}hidden in one of the books in"
                    ),
                    4,
                )?;
                l(
                    h,
                    &format!(
                        "{BLUE}his {RED}library{BLUE} somewhere. I should look for it and see."
                    ),
                    5,
                )?;
            }
            20 => {
                lines(h, player, 4, &READ)?;
                l(
                    h,
                    &format!(
                        "{BLUE}I should ask {RED}Reldo {BLUE}if he knows anything more about this."
                    ),
                    6,
                )?;
            }
            30 => {
                lines(h, player, 4, &READ)?;
                l(
                    h,
                    &format!(
                        "{BLUE}Reldo told me that the fur trader in {RED}Varrock{BLUE}, named"
                    ),
                    6,
                )?;
                l(
                    h,
                    &format!(
                        "{RED}Baraek{BLUE}, knows about the {RED}Phoenix Gang.{BLUE} I should speak to"
                    ),
                    7,
                )?;
                l(h, &format!("{BLUE}him next."), 8)?;
            }
            40 | 50 => {
                lines(h, player, 4, &READ)?;
                l(
                    h,
                    &format!(
                        "{BLUE}Baraek told me that the {RED}'Phoenix Gang' {BLUE}have a hideout in"
                    ),
                    6,
                )?;
                l(
                    h,
                    &format!(
                        "{BLUE}the {RED}south-eastern part of Varrock{BLUE}, disguising themselves"
                    ),
                    7,
                )?;
                l(
                    h,
                    &format!(
                        "{BLUE}as the {RED}VTAM Corporation{BLUE}. I should find them and join."
                    ),
                    8,
                )?;
                if stage == 50 {
                    l(h, "<str>I also spoke to Charlie the tramp in Varrock.", 9)?;
                    l(
                        h,
                        &format!(
                            "{BLUE}According to him there is a criminal organisation known as"
                        ),
                        10,
                    )?;
                    l(
                        h,
                        &format!(
                            "{BLUE}the {RED}'Black Arm Gang' {BLUE}down an alley near to him. I should"
                        ),
                        11,
                    )?;
                    l(
                        h,
                        &format!("{BLUE}speak to their {RED}leader, Katrine{BLUE}, about joining."),
                        12,
                    )?;
                }
            }
            60 => self.journal_60(h, player)?,
            70 => self.journal_70(h, player)?,
            100 => {
                lines(h, player, 4, &READ_BARAEK)?;
                let helped = [
                    "<str>With the help of my friend in the rival gang, I was able to",
                    "<str>retrieve both parts of the fabled Shield of Arrav and",
                    "<str>return it to the Museum of Varrock. In Recognition of my",
                    "<str>efforts, King Roald paid me the reward set by his",
                    "<str>ancestor.",
                ];
                let reward =
                    format!("{RED}I received a reward of 600 coins and got 1 quest point.");
                if !is_phoenix(h, player)? {
                    lines(h, player, 8, &CROSSBOWS_DONE)?;
                    lines(h, player, 12, &helped)?;
                    l(h, "<col=FF00000>QUEST COMPLETE!", 18)?;
                    l(h, &reward, 19)?;
                } else {
                    lines(h, player, 7, &JOINED_PHOENIX)?;
                    lines(h, player, 10, &helped)?;
                    l(h, "<col=FF00000>QUEST COMPLETE!", 16)?;
                    l(h, &reward, 17)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, both mission attributes removed, the
    /// reward lines and the crossbow's model.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.remove_attribute(player, BLACKARM_MISSION)?;
        h.remove_attribute(player, PHOENIX_MISSION)?;
        h.send_string(player, "1 Quests Points", 277, 8 + 2)?;
        h.send_string(player, "600 Coins", 277, 9 + 2)?;
        h.item_zoom_amount(player, PHOENIX_CROSSBOW, 1, 230, 277, 3 + 2)
    }
}

const CROSSBOWS_DONE: [&str; 3] = [
    "<str>With the help of a friend, I managed to obtain two Phoenix",
    "<str>Crossbows from the Phoenix Gang's weapons store, and",
    "<str>Katrine welcomes me as a Black Arm Gang member.",
];
const JOINED_PHOENIX: [&str; 2] = [
    "<str>I killed Jonny the Beard and was welcomed into the Phoenix",
    "<str>Gang. Straven gave me a key to the weapons room.",
];

impl ShieldofArrav {
    /// Stage 60: the leads struck out, then the missions under way.
    fn journal_60(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let l = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n + 7);
        lines(h, player, 4, &READ_BARAEK)?;
        l(h, "<str>I also spoke to Charlie the tramp in Varrock.", 7)?;
        l(
            h,
            "<str>According to him there is a criminal organisation known as",
            8,
        )?;
        let alley = format!("<str>the {RED}'Black Arm Gang'{BLUE}down the alley near to him.");
        l(h, &alley, 9)?;
        let jonny = [
            format!(
                "{BLUE}If I want to join the {RED}Phoenix Gang {BLUE}I need to kill{RED} Jonny The"
            ),
            format!(
                "{RED}Beard {BLUE}in the {RED}Blue Moon Inn {BLUE}and retrieve his {RED}report."
            ),
        ];
        let tramp = [
            format!("{BLUE}have to steal {RED}two Phoenix crossbows {BLUE}from the rival gang."),
            format!("{BLUE}Maybe {RED}Charlie the tramp {BLUE}can give me some ideas about"),
            format!("{BLUE}how to do this."),
        ];
        if is_phoenix_mission(h, player)? && is_black_arm_mission(h, player)? {
            lines(h, player, 4, &READ_BARAEK)?;
            l(
                h,
                "<str>To start this quest, I spoke to Charlie the tramp in Varrock.",
                7,
            )?;
            l(
                h,
                "<str>He gave me the location of the Black Arm gang HQ.",
                8,
            )?;
            l(
                h,
                "<str>According to him there is a criminal organisation known as",
                9,
            )?;
            l(h, &alley, 10)?;
            l(h, &jonny[0], 11)?;
            l(h, &jonny[1], 12)?;
            let katrine = format!(
                "{RED}Katrine {BLUE}said if I wanted to join the {RED}Black Arm Gang,{BLUE} I'd"
            );
            l(h, &katrine, 13)?;
            for (n, text) in (14..).zip(&tramp) {
                l(h, text, n)?;
            }
        } else if is_phoenix_mission(h, player)? {
            l(h, &jonny[0], 10)?;
            l(h, &jonny[1], 11)?;
            l(
                h,
                &format!(
                    "{BLUE}Alternatively, if I want to join the {RED}Blackarm gang {BLUE}I should"
                ),
                12,
            )?;
            l(
                h,
                &format!("{BLUE}speak to their {RED}leader, Katrine, {BLUE}about joining."),
                13,
            )?;
        } else if is_black_arm_mission(h, player)? {
            let katrine = format!(
                "{RED}Katrine {BLUE}said if I wanted to join the {RED}Black Arm Gang{BLUE}, I'd"
            );
            l(h, &katrine, 10)?;
            for (n, text) in (11..).zip(&tramp) {
                l(h, text, n)?;
            }
        }
        Ok(())
    }

    /// Stage 70: the gang joined, the shield half found or not.
    fn journal_70(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let l = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n + 7);
        if is_phoenix(h, player)? {
            lines(h, player, 4, &READ_BARAEK)?;
            lines(h, player, 7, &JOINED_PHOENIX)?;
            let held = h.inventory_contains(player, PHOENIX_SHIELD, 1)?
                || h.bank_contains(player, PHOENIX_SHIELD, 1)?;
            if !held {
                l(
                    h,
                    &format!(
                        "{BLUE}I need to search the {RED}Phoenix Gang's hideout {BLUE}to find half"
                    ),
                    10,
                )?;
                l(h, &format!("{BLUE}of the {RED}Shield of Arrav."), 11)?;
            } else {
                l(
                    h,
                    &format!(
                        "{BLUE}I found half of the {RED}Shield of Arrav {BLUE}in the {RED}Phoenix Gang's"
                    ),
                    10,
                )?;
                l(h, &format!("{RED}hideout."), 11)?;
            }
            l(
                h,
                &format!("{BLUE}The second half of the {RED}shield{BLUE} belongs to a rival gang"),
                12,
            )?;
            l(
                h,
                &format!(
                    "{BLUE}known as the {RED}Black Arm Gang. {BLUE}I will need {RED}a friend's help {BLUE}to"
                ),
                13,
            )?;
            l(
                h,
                &format!("{BLUE}retreive it before claiming the {RED}reward {BLUE}for it."),
                14,
            )?;
        } else {
            lines(h, player, 4, &READ_BARAEK)?;
            lines(h, player, 8, &CROSSBOWS_DONE)?;
            l(
                h,
                &format!(
                    "{BLUE}With {RED}my friend's help{BLUE}, I can get both pieces of the shield"
                ),
                12,
            )?;
            l(
                h,
                &format!("{BLUE}and return it to {RED}King Roald {BLUE}for my {RED}reward."),
                13,
            )?;
        }
        Ok(())
    }
}
