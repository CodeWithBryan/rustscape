//! `PrinceAliRescue` (content/region/desert/alkharid/quest/princealirescue/
//! PrinceAliRescue.java): the quest class, its journal and its reward
//! screen. `newInstance` defines the quest's four plugins (Lady Keli's
//! dialogue and NPC, PrinceAliRescuePlugin and WigDyePlugin), which are
//! their own ports (`lady_keli_dialogue`, `world::prince_ali_rescue`); the
//! dialogues that drive the stages are Hassan's (start, finish), Osman's
//! (`world::sorceress_garden`), Leela's, Joe's and Prince Ali's
//! (`draynor`), with RopeOnLadyKeli (stage 50).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters.
//! docs/prince-ali-rescue.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.desert.alkharid.quest.princealirescue.PrinceAliRescue";
/// `Quests.PRINCE_ALI_RESCUE`.
pub const PRINCE_ALI_RESCUE: &str = "PRINCE_ALI_RESCUE";
/// The classes `newInstance` defines (`ClassScanner.definePlugins`), in its
/// order.
pub const DEFINES: [&str; 4] = [
    "content.region.desert.alkharid.quest.princealirescue.LadyKeliDialogue",
    "content.region.desert.alkharid.quest.princealirescue.LadyKeliNPC",
    "content.region.desert.alkharid.quest.princealirescue.PrinceAliRescuePlugin",
    "content.region.desert.alkharid.quest.princealirescue.WigDyePlugin",
];
/// `ROPE`, `PASTE`, `SKIRT`, `YELLOW_WIG`: the journal's items.
pub const ROPE: i32 = 954;
pub const SKIRT: i32 = 1013;
pub const YELLOW_WIG: i32 = 2419;
pub const PASTE: i32 = 2424;
/// `COINS`: 700 coins, the reward.
pub const COINS: i32 = 995;
pub const REWARD: i32 = 700;

/// The quest object: `super(Quests.PRINCE_ALI_RESCUE, 24, 23, 3, 273, 0, 1,
/// 110)`.
pub struct PrinceAliRescue {
    definition: Definition,
}

impl Default for PrinceAliRescue {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(PRINCE_ALI_RESCUE).expect("a Quests constant"),
                index: 24,
                button: 23,
                points: 3,
                configs: vec![273, 0, 1, 110],
            },
        }
    }
}

const B: &str = quest::BLUE;
const R: &str = quest::RED;

/// `line(player, text, at)`.
fn line(h: &mut dyn QuestHost, player: Player, text: &str, at: i32) -> Result<()> {
    quest::line(h, player, text, at)
}

/// `hasItem(player, item)`: `player.getInventory().containsItem(item)`,
/// which is `contains(id, amount)`.
fn has_item(h: &mut dyn QuestHost, player: Player, id: i32) -> Result<bool> {
    h.inventory_contains(player, id, 1)
}

/// The three struck lines every stage after 0 starts with (6 + 7 spelled
/// `<Str>` at stage 30).
fn started(h: &mut dyn QuestHost, player: Player, third: &str) -> Result<()> {
    line(
        h,
        player,
        "<str>I started this quest by speaking to Hassan in Al-Kharid",
        4 + 7,
    )?;
    line(
        h,
        player,
        "<str>Palace. He told me I should speak to Osman the spymaster.",
        5 + 7,
    )?;
    line(h, player, third, 6 + 7)
}

const OSMAN_STRUCK: &str = "<str>I should go and speak to Osman for details on the quest.";

/// Stages 20 and 30: the plan, from line 7 + 7 (`village` is
/// `draynor village. ` at stage 20, as the original spells it).
fn plan(h: &mut dyn QuestHost, player: Player, village: &str) -> Result<()> {
    line(
        h,
        player,
        &format!("{R}Prince Ali {B}has been {R}kidnapped {B}but luckily the spy {R}Leela {B}has"),
        7 + 7,
    )?;
    line(
        h,
        player,
        &format!("{B}found he is being held near {R}{village}{B}I will need to"),
        8 + 7,
    )?;
    line(
        h,
        player,
        &format!(
            "{R}disguise {B}the {R}Prince {B}and {R}tie {B}up his {R}captor {B}to {R}free {B}him from"
        ),
        9 + 7,
    )?;
    line(h, player, &format!("{B}their {R}clutches."), 10 + 7)?;
    line(h, player, &format!("{B}To do this I should:-"), 11 + 7)?;
    line(
        h,
        player,
        &format!("{B}Talk to {R}Leela {B}near {R}Draynor Village {B}for advice."),
        12 + 7,
    )
}

/// Stages 20 and 30: the four items, from line 14 + 7.
fn equipment(h: &mut dyn QuestHost, player: Player) -> Result<()> {
    let rope = if has_item(h, player, ROPE)? {
        "<str>I have some rope with me.".to_owned()
    } else {
        format!("{B}Get some {R}rope {B}to tie up the Princes' {R}kidnapper.")
    };
    line(h, player, &rope, 14 + 7)?;
    let paste = if has_item(h, player, PASTE)? {
        "<str>I have some skin paste suitable for disguise with me.".to_owned()
    } else {
        format!("{B}Get something to {R}colour {B}the {R}Princes' skin {B}as a {R}disguise.")
    };
    line(h, player, &paste, 15 + 7)?;
    let skirt = if has_item(h, player, SKIRT)? {
        "<str>I have a skirt suitable for a disguise with me.".to_owned()
    } else {
        format!("{B}Get a {R}skirt {B}similar to his {R}kidnapper {B}as {R}disguise.")
    };
    line(h, player, &skirt, 16 + 7)?;
    let wig = if has_item(h, player, YELLOW_WIG)? {
        "<str>I have a wig suitable for disguise with me.".to_owned()
    } else {
        format!("{B}Get a {R}Wig {B}to {R}help disguise {B}the {R}prince.")
    };
    line(h, player, &wig, 17 + 7)
}

/// The struck story of stages 50 and on, lines 7 + 7 to 11 + 7 (two lines
/// each at 10 + 7 and 11 + 7, as the original numbers them).
const STORY: [(&str, i32); 7] = [
    (
        "<str>Prince Ali has been kidnapped but luckily the spy Leela has",
        7 + 7,
    ),
    (
        "<str>found he is being held near Draynor Village. I will need to",
        8 + 7,
    ),
    (
        "<str>disguise the Prince and tie up his captor to free him from",
        9 + 7,
    ),
    ("<str>their clutches.", 10 + 7),
    (
        "<str>I also had to prevent the Guard from seeing that I was up",
        10 + 7,
    ),
    ("<str>to, by getting him drunk.", 11 + 7),
    (
        "<str>With the guard disposed of, I used my rope to tie up Lady",
        11 + 7,
    ),
];
const TIED: (&str, i32) = (
    "<str>Keli in a cupboard, so I could disguise the Prince.",
    12 + 7,
);
const ESCAPED: [(&str, i32); 3] = [
    (
        "<str>I then used a wig, and some skin paste to make the",
        13 + 7,
    ),
    (
        "<str>prince look like Lady Keli so he could escape to his",
        14 + 7,
    ),
    (
        "<str>freedom with Leela after unlocking his cell door.",
        15 + 7,
    ),
];

fn rows(h: &mut dyn QuestHost, player: Player, rows: &[(&str, i32)]) -> Result<()> {
    for (text, at) in rows {
        line(h, player, text, *at)?;
    }
    Ok(())
}

impl Quest for PrinceAliRescue {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance(object)`: `ClassScanner.definePlugins(new
    /// LadyKeliDialogue(), new LadyKeliNPC(), new PrinceAliRescuePlugin(),
    /// new WigDyePlugin())`, then itself.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        for class in DEFINES {
            h.define_plugin(class)?;
        }
        Ok(())
    }

    /// `drawJournal(player, stage)`: the base body, then the block of the
    /// `stage` argument (a switch on it: no other stage draws more).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        match stage {
            0 => {
                let first = format!(
                    "{B}I can start this quest by speaking to {R}Hassan {B}at the palace"
                );
                h.send_string(player, &first, 275, 4 + 7)?;
                let second = format!("{B}in{R} Al-Kharid.");
                h.send_string(player, &second, 275, 5 + 7)?;
            }
            10 => {
                started(
                    h,
                    player,
                    &format!(
                        "{B}I should go and speak to {R}Osman {B}for details on the quest."
                    ),
                )?;
            }
            20 => {
                started(h, player, OSMAN_STRUCK)?;
                plan(h, player, "draynor village. ")?;
                let key = format!(
                    "{B}Get a {R}duplicate {B}of the {R}key {B}that is {R}imprisoning {B}the {R}prince."
                );
                line(h, player, &key, 13 + 7)?;
                equipment(h, player)?;
            }
            30 => {
                started(
                    h,
                    player,
                    "<Str>I should go and speak to Osman for details on the quest.",
                )?;
                plan(h, player, "Draynor Village. ")?;
                let key = format!("{B}I have duplicated a key, I need to get it from {R}Leela.");
                line(h, player, &key, 13 + 7)?;
                equipment(h, player)?;
            }
            40 => {
                started(h, player, OSMAN_STRUCK)?;
                if h.attribute_bool(player, "guard-drunk", false)? {
                    rows(h, player, &STORY[..6])?;
                    let next = [
                        (
                            format!(
                                "{B}With the guard out of the way, all I have to do now is use"
                            ),
                            11 + 7,
                        ),
                        (
                            format!(
                                "{B}the {R}Skin Potion{B}, {R}Pink Skirt{B}, {R}Rope{B}, {R}Blonde Wig {B}and {R}Cell Key {B}to"
                            ),
                            12 + 7,
                        ),
                        (
                            format!("{B}free {R}Prince Ali {B}from his cell somehow."),
                            13 + 7,
                        ),
                    ];
                    for (text, at) in next {
                        line(h, player, &text, at)?;
                    }
                } else {
                    let next = [
                        (
                            format!("{B}Do something to prevent {R}Joe the Guard {B}seeing the"),
                            7 + 7,
                        ),
                        (format!("{B}escape."), 8 + 7),
                        (
                            format!(
                                "{B}Use the {R}Skin Potion{B}, {R}Pink Skirt{B}, {R}Rope{B}, {R}Blonde Wig {B}and {R}Cell"
                            ),
                            9 + 7,
                        ),
                        (
                            format!("{R}Key{B} to free {R}Prince Ali {B}from his cell somehow."),
                            10 + 7,
                        ),
                    ];
                    for (text, at) in next {
                        line(h, player, &text, at)?;
                    }
                }
            }
            50 => {
                started(h, player, OSMAN_STRUCK)?;
                rows(h, player, &STORY)?;
                rows(h, player, &[TIED])?;
                let next = [
                    (
                        format!(
                            "{B}I need to {R}unlock the cell door {B}and then give the Prince the"
                        ),
                        13 + 7,
                    ),
                    (
                        format!(
                            "{R}Pink Skirt{B}, the {R}Skin Paste {B}and the {R}Blonde Wig {B}so that they"
                        ),
                        14 + 7,
                    ),
                    (
                        format!("{B}can safely {R}escape {B}disguised as {R}Lady Keli."),
                        15 + 7,
                    ),
                ];
                for (text, at) in next {
                    line(h, player, &text, at)?;
                }
            }
            60 => {
                started(h, player, OSMAN_STRUCK)?;
                rows(h, player, &STORY)?;
                rows(h, player, &[TIED])?;
                rows(h, player, &ESCAPED)?;
                let next = format!("{B}I should return to {R}Hassan {B}to claim my reward.");
                line(h, player, &next, 16 + 7)?;
            }
            100 => {
                started(h, player, OSMAN_STRUCK)?;
                rows(h, player, &STORY)?;
                rows(h, player, &[TIED])?;
                rows(h, player, &ESCAPED)?;
                rows(
                    h,
                    player,
                    &[
                        (
                            "<str>Hassan the chancellor rewarded me for all of my help.",
                            16 + 7,
                        ),
                        (
                            "<str>I am now a friend of Al-Kharid and may pass through the",
                            17 + 7,
                        ),
                        (
                            "<str>gate leading between Lumbridge and Al-Kharid for free.",
                            18 + 7,
                        ),
                        ("<col=FF0000>QUEST COMPLETE!", 19 + 7),
                    ],
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the chancellor's message, the
    /// reward screen's texts and the coins' model (amount 20, zoom 230),
    /// the 700 coins (`inventory.add(COINS)`, else
    /// `GroundItemManager.create(COINS, player)`) and the "guard-drunk"
    /// attribute removed.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.packet_message(player, "The chancellor pays you 700 coins.")?;
        h.send_string(player, "3 Quests Points", 277, 8 + 2)?;
        h.send_string(player, "700 Coins", 277, 9 + 2)?;
        h.send_string(
            player,
            "You have completed the Prince Ali Rescue Quest!",
            277,
            2 + 2,
        )?;
        h.item_zoom_amount(player, COINS, 20, 230, 277, 3 + 2)?;
        if !h.inventory_add_item(player, COINS, REWARD)? {
            h.ground_create(player, COINS, REWARD)?;
        }
        h.remove_attribute(player, "guard-drunk")
    }
}
