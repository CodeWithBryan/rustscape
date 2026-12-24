//! `DragonSlayer` (content/region/misthalin/varrock/quest/dragonslayer/DragonSlayer.kt):
//! the quest that gates the rune platebody, Crandor and the anti-dragon
//! shield. Its journal, its reward screen, its `setStage` (the two event
//! hooks added at stage 20), its `login` (the same hooks at stage 20) and
//! its `newInstance` (the eighteen plugins it defines). The dialogues that
//! drive it are the Guildmaster's (`guildmaster_dialogue`: the start, 15 to
//! 20) and Oziach's (`oziach_dialogue`: 10 to 15, the finish).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! Guildmaster and Oziach corpora under the quest kit's overlay.
//! docs/dragon-slayer.md has the scope.
use crate::world::quests::{
    self, Definition, Hook, Host as QuestHost, Player, Quest, Result, quest,
    quest::{BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";
/// `Quests.DRAGON_SLAYER`.
pub const DRAGON_SLAYER: &str = "DRAGON_SLAYER";
/// `Skills.DEFENCE`, `Skills.STRENGTH`.
pub const DEFENCE: i32 = 1;
pub const STRENGTH: i32 = 2;

/// The companion's items.
pub const MAZE_KEY: i32 = 1542;
pub const RED_KEY: i32 = 1543;
pub const ORANGE_KEY: i32 = 1544;
pub const YELLOW_KEY: i32 = 1545;
pub const BLUE_KEY: i32 = 1546;
pub const PURPLE_KEY: i32 = 1547;
pub const GREEN_KEY: i32 = 1548;
pub const MAZE_PIECE: i32 = 1535;
pub const MAGIC_PIECE: i32 = 1537;
pub const WORMBRAIN_PIECE: i32 = 1536;
pub const SHIELD: i32 = 1540;
pub const CRANDOR_MAP: i32 = 1538;
/// `NAILS = Item(1539, 30)`.
pub const NAILS: (i32, i32) = (1539, 30);
pub const PLANK: i32 = 960;
pub const HAMMER: i32 = 2347;
pub const ELVARG_HEAD: i32 = 11279;
/// `MAP_COMPONENT = Component(547)`.
pub const MAP_COMPONENT: i32 = 547;

/// The classes `newInstance` defines (`definePlugins(...)`), in order.
pub const DEFINED: [&str; 18] = [
    "content.region.misthalin.varrock.quest.dragonslayer.CrandorMapPlugin",
    "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerPlugin",
    "content.region.misthalin.varrock.quest.dragonslayer.DSMagicDoorPlugin",
    "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene",
    "content.region.misthalin.varrock.quest.dragonslayer.MazeDemonNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.MazeGhostNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.MazeSkeletonNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.MazeZombieNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.MeldarMadNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.WormbrainNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.ZombieRatNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.DSChestDialogue",
    "content.region.misthalin.varrock.quest.dragonslayer.GuildmasterDialogue",
    "content.region.misthalin.varrock.quest.dragonslayer.ElvargNPC",
    "content.region.misthalin.varrock.quest.dragonslayer.WormbrainDialogue",
    "content.region.misthalin.varrock.quest.dragonslayer.OziachDialogue",
    "content.region.misthalin.varrock.quest.dragonslayer.NedDialogue",
    "content.region.misthalin.lumbridge.dialogue.DukeHoracioDialogue",
];

/// The quest object: `Quest(Quests.DRAGON_SLAYER, 18, 17, 2, 176, 0, 1, 10)`
/// (varp 176: 0, 1 started, 10 done; no `getConfig` override).
pub struct DragonSlayer {
    definition: Definition,
}

impl Default for DragonSlayer {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(DRAGON_SLAYER).expect("a Quests constant"),
                index: 18,
                button: 17,
                points: 2,
                configs: vec![176, 0, 1, 10],
            },
        }
    }
}

/// `line(player, text, n + 7)` for each `(n, text)`.
fn lines(h: &mut dyn QuestHost, player: Player, rows: &[(i32, &str)]) -> Result<()> {
    for &(n, text) in rows {
        quest::line(h, player, text, n + 7)?;
    }
    Ok(())
}

/// `inventory.containsItem(item) || bank.containsItem(item)`, the inventory
/// first and the bank only when it is not there.
fn held(h: &mut dyn QuestHost, player: Player, item: i32) -> Result<bool> {
    Ok(h.inventory_contains(player, item, 1)? || h.bank_contains(player, item, 1)?)
}

/// The struck lines every stage from 30 on begins with (4 to 20).
const SHARED: [(i32, &str); 17] = [
    (
        4,
        "<str>The Guildmaster of the Champions' Guild said I could earn",
    ),
    (
        5,
        "<str>the right to wear rune armour if I went on a quest for",
    ),
    (6, "<str>Oziach, who makes the armour."),
    (
        7,
        "<str>I spoke to Oziach in Edgeville. He told me to slay the",
    ),
    (8, "<str>dragon of Crandor island."),
    (
        9,
        "<str>The Champions' Guild Guildmaster told me I had to find",
    ),
    (
        10,
        "<str>three pieces of a map to Crandor, a ship, a captain to take",
    ),
    (
        11,
        "<str>me there and a shield to protect me from the dragon's",
    ),
    (12, "<str>breath."),
    (
        13,
        "<str>I found the piece of the map that was hidden in Melzar's",
    ),
    (14, "<str>Maze."),
    (
        15,
        "<str>I found the piece of the map that was hidden beneath Ice",
    ),
    (16, "<str>Mountain."),
    (
        17,
        "<str>I found the piece of the map that the goblin, Wormbrain,",
    ),
    (18, "<str>stole."),
    (
        19,
        "<str>The Duke of Lumbridge gave me an anti-dragonbreath",
    ),
    (20, "<str>shield."),
];

impl DragonSlayer {
    fn journal_20(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        lines(
            h,
            player,
            &[
                (
                    4,
                    "<str>The Guildmaster of the Champions' Guild said I could earn",
                ),
                (
                    5,
                    "<str>the right to wear rune armour if I went on a quest for",
                ),
                (6, "<str>Oziach, who makes the armour."),
                (
                    7,
                    "<str>I spoke to Oziach in Edgeville. He told me to slay the",
                ),
                (8, "<str>dragon of Crandor island."),
                (
                    9,
                    "<str>The Champions' Guild Guildmaster gave me more detailed",
                ),
                (10, "<str>instructions."),
            ],
        )?;
        let route = format!(
            "{BLUE}To defeat the dragon I will need to find a {RED}map {BLUE}to Crandor, a"
        );
        let ship =
            format!("{RED}ship{BLUE}, a {RED}captain {BLUE}to take me there and some kind of");
        let breath = format!("{RED}protection {BLUE}against the dragon's breath.");
        lines(h, player, &[(11, &route), (12, &ship), (13, &breath)])?;
        if !held(h, player, MAZE_PIECE)? {
            let maze = format!("{BLUE}One-third of the map is in {RED}Melzar's Maze{BLUE}, near");
            let rim = format!("{RED}Rimmington.");
            lines(h, player, &[(14, &maze), (15, &rim)])?;
        } else {
            lines(
                h,
                player,
                &[
                    (
                        14,
                        "<str>I found the piece of the map that was hidden in Melzar's",
                    ),
                    (15, "<str>Maze."),
                ],
            )?;
        }
        if !held(h, player, MAGIC_PIECE)? {
            let hidden = format!(
                "{BLUE}One-third of the map is hidden and only the {RED}Oracle {BLUE}on {RED}Ice"
            );
            let mountain = format!("{RED}Mountain{BLUE} will know where it is.");
            lines(h, player, &[(16, &hidden), (17, &mountain)])?;
        } else {
            // "Mountain." is drawn at 18 + 7, where the next block draws too.
            lines(
                h,
                player,
                &[
                    (
                        16,
                        "<str>I found the piece of the map that was hidden beneath Ice",
                    ),
                    (18, "<str>Mountain."),
                ],
            )?;
        }
        if !held(h, player, WORMBRAIN_PIECE)? {
            let stolen =
                format!("{BLUE}One-third of the map was stolen by a {RED}goblin {BLUE}from the");
            let village = format!("{RED}Goblin Village.");
            lines(h, player, &[(18, &stolen), (19, &village)])?;
        } else {
            lines(
                h,
                player,
                &[
                    (
                        18,
                        "<str>I found the piece of the map that the goblin, Wormbrain,",
                    ),
                    (19, "<str>stole."),
                ],
            )?;
        }
        if !held(h, player, SHIELD)? {
            let duke =
                format!("{BLUE}I should ask the {RED}Duke of Lumbridge {BLUE}for an {RED}anti-");
            let shield = format!("{RED}dragonbreath shield.");
            lines(h, player, &[(20, &duke), (21, &shield)])?;
        } else {
            lines(
                h,
                player,
                &[
                    (
                        20,
                        "<str>The Duke of Lumbridge gave me an anti-dragonbreath",
                    ),
                    (21, "<str>shield."),
                ],
            )?;
        }
        if !h.dragon_slayer_attribute(player, "ship")? {
            let sale = format!(
                "{BLUE}I should see if there is a {RED}ship {BLUE}for sale in {RED}Port Sarim"
            );
            lines(h, player, &[(22, &sale)])?;
        } else {
            lines(
                h,
                player,
                &[(
                    22,
                    "<str>I bought a ship in Port Sarim called the Lady Lumbridge.",
                )],
            )?;
            if !h.dragon_slayer_attribute(player, "repaired")? {
                lines(
                    h,
                    player,
                    &[(23, "<str>I need to repair the hole in bottom of the ship.")],
                )?;
            } else {
                lines(
                    h,
                    player,
                    &[
                        (
                            23,
                            "<str>I have repaired my ship using wooden planks and steel",
                        ),
                        (24, "<str>nails."),
                    ],
                )?;
            }
        }
        Ok(())
    }

    fn journal_40(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        lines(h, player, &SHARED)?;
        let kill = format!("{BLUE}Now all I need to do is kill the {RED}dragon{BLUE}!");
        let slain = format!("{BLUE}I have slain the dragon! Now I just need to tell {RED}Oziach.");
        if !h.attribute_bool(player, "demon-slayer:memorize", false)? {
            if !h.inventory_contains(player, ELVARG_HEAD, 1)? {
                lines(h, player, &[(21, &kill)])
            } else {
                lines(h, player, &[(21, &slain)])
            }
        } else {
            lines(
                h,
                player,
                &[
                    (
                        21,
                        "<str>I have found a secret passage leading from Karamja to",
                    ),
                    (
                        22,
                        "<str>Crandor, so I no longer need to worry about finding a",
                    ),
                    (23, "<str>seaworthy ship and captain to take me there."),
                ],
            )?;
            if !h.inventory_contains(player, ELVARG_HEAD, 1)? {
                lines(h, player, &[(24, &kill)])
            } else {
                lines(h, player, &[(24, &slain)])
            }
        }
    }

    /// `player.hook(Event.SpellCast, SpellCastHook)`, then
    /// `player.hook(Event.PickedUp, PickedUpHook)`.
    fn hook_both(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.hook(player, Hook::SpellCast)?;
        h.hook(player, Hook::PickedUp)
    }
}

impl Quest for DragonSlayer {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance(null)`: `definePlugins(...)` of the eighteen plugins,
    /// then `this`.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        for class in DEFINED {
            h.define_plugin(class)?;
        }
        Ok(())
    }

    /// `drawJournal(player, stage)`: the base body with the argument, then
    /// the block of `getStage(player)` (read again).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        match quest::get_stage(h, &self.definition, player)? {
            0 => {
                let start = format!(
                    "{BLUE}I can start this quest by speaking to the {RED}Guildmaster {BLUE}in"
                );
                h.send_string(player, &start, 275, 11)?;
                let guild =
                    format!("{BLUE}the {RED}Champions' Guild{BLUE} , south-west of Varrock.");
                h.send_string(player, &guild, 275, 12)?;
                let dragon =
                    format!("{BLUE}I will need to be able to defeat a {RED}level 83 dragon.");
                h.send_string(player, &dragon, 275, 13)?;
                if h.repository(player)?.points < 32 {
                    let need =
                        format!("{BLUE}To enter the Champions' Guild I need{RED} 32 Quest Points.");
                    h.send_string(player, &need, 275, 14)
                } else {
                    let done = "<str>To enter the Champions' Guild I need 32 Quest Points.";
                    h.send_string(player, done, 275, 14)
                }
            }
            10 => {
                let oziach = format!(
                    "{BLUE}I should speak to {RED}Oziach{BLUE}, who lives by the cliffs to the"
                );
                let west = format!("{BLUE}west of {RED}Edgeville.");
                lines(h, player, &SHARED[..3])?;
                lines(h, player, &[(7, &oziach), (8, &west)])
            }
            15 => {
                let back = format!(
                    "{BLUE}I should return to the {RED}Champions' Guild Guildmaster {BLUE}for"
                );
                let more = format!("{BLUE}more detailed instructions.");
                lines(h, player, &SHARED[..5])?;
                lines(h, player, &[(9, &back), (10, &more)])
            }
            20 => self.journal_20(h, player),
            30 => {
                lines(h, player, &SHARED)?;
                let set_sail = format!(
                    "{BLUE}Now I should go to my ship in {RED}Port Sarim {BLUE}and set sail for"
                );
                let crandor = format!("{RED}Crandor{BLUE}!");
                lines(
                    h,
                    player,
                    &[
                        (
                            21,
                            "<str>I bought a ship in Port Sarim called the Lady Lumbridge",
                        ),
                        (
                            22,
                            "<str>I have repaired my ship using wooden planks and steel",
                        ),
                        (23, "<str>nails."),
                        (
                            24,
                            "<str>Captain Ned from Draynor Village has agreed to sail the",
                        ),
                        (25, "<str>ship to Crandor for me."),
                        (26, &set_sail),
                        (27, &crandor),
                    ],
                )
            }
            40 => self.journal_40(h, player),
            100 => {
                lines(h, player, &SHARED)?;
                let gained = format!(
                    "{BLUE}I gained {RED}2 Quest Points{BLUE}, {RED}18,650 Strength XP{BLUE}, {RED}18,650"
                );
                let platebodies =
                    format!("{RED}Defence XP {BLUE}and the right to wear {RED}rune platebodies.");
                lines(
                    h,
                    player,
                    &[
                        (
                            21,
                            "<str>I have found a secret passage leading from Karamja to",
                        ),
                        (
                            22,
                            "<str>Crandor, so I no longer need to worry about finding a",
                        ),
                        (23, "<str>seaworthy ship and captain to take me there."),
                        (
                            24,
                            "<str>I sailed to Crandor and killed the dragon. I am not a true",
                        ),
                        (
                            25,
                            "<str>champion and have proved myself worthy to wear rune",
                        ),
                        (26, "<str>platemail!"),
                        (27, "<col=FF0000>QUEST COMPLETE!</col>"),
                        (28, &gained),
                        (29, &platebodies),
                    ],
                )
            }
            _ => Ok(()),
        }
    }

    /// `finish(player)`: the base body, the four reward lines (277:10 to
    /// 13), the completion text again, Elvarg's head at zoom 230, 18,650
    /// Strength then Defence experience, and both hooks removed.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "2 Quests Points", 277, 10)?;
        h.send_string(player, "Ability to wear rune platebody", 277, 11)?;
        h.send_string(player, "18,650 Strength XP", 277, 12)?;
        h.send_string(player, "18,650 Defence XP", 277, 13)?;
        h.send_string(
            player,
            "You have completed the Dragon Slayer Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, ELVARG_HEAD, 230, 277, 5)?;
        h.add_experience(player, STRENGTH, 18650.0)?;
        h.add_experience(player, DEFENCE, 18650.0)?;
        h.unhook(player, Hook::SpellCast)?;
        h.unhook(player, Hook::PickedUp)
    }

    /// `setStage(player, stage)`: the base body, then at 20 the two hooks.
    fn set_stage(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::set_stage(h, &self.definition, player, stage)?;
        if stage == 20 {
            self.hook_both(h, player)?;
        }
        Ok(())
    }
}

/// `login(player)` (LoginListener): at stage 20 (ContentAPI
/// `getQuestStage`) the two hooks.
pub fn login(this: &DragonSlayer, h: &mut dyn QuestHost, player: Player) -> Result<()> {
    if quests::api::get_quest_stage(h, player, this.definition.quest)? == 20 {
        this.hook_both(h, player)?;
    }
    Ok(())
}
