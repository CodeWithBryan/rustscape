//! `GuildmasterDialogue` (content/region/misthalin/varrock/quest/dragonslayer/GuildmasterDialogue.java).
//! The Guildmaster (198) of the Champions' Guild and the Dragon Slayer
//! stages he drives: the quest offered and started (0 to 10), the reminder
//! (10), Oziach's quest told (15 to 20), the topics and Melzar's maze key
//! (20), and another key after the quest (100). Below 32 quest points he
//! says nothing.
//!
//! Checked against fixtures/guildmaster-dialogue (oracle/guildmaster-dialogue),
//! which compiles the class with the original Quest, QuestRepository and
//! DragonSlayer under the quest kit's overlay; docs/dragon-slayer.md has the
//! scope. Quest calls are Rune Mysteries' shared service
//! (`rune_mysteries::Host::rune_quest`), the dropped key Pikkupstix's
//! (`pikkupstix_dialogue::Host::ground_create_player`).
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        taverley::pikkupstix_dialogue,
        varrock::dragon_slayer::{DRAGON_SLAYER, MAZE_KEY},
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the Guildmaster.
pub const GUILDMASTER: i32 = 198;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.dragonslayer.GuildmasterDialogue",
    topic: "guildmaster-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): DragonSlayer's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";

/// `GuildmasterDialogue`, the registered prototype (ClassScanner: `GuildmasterDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GuildmasterDialogue::default())
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `quest.getStage(player)` of the `quest` field.
fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, DRAGON_SLAYER, QuestCall::Stage)
}
/// `container.containsItem(DragonSlayer.MAZE_KEY)`.
fn holds_key<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container) -> Result<bool> {
    let key = content::lumbridge::tutors::Host::constant_item(host, MAZE_KEY, 1)?;
    content::Services::container_contains_item(host, p, c, &key)
}
/// `if (!inventory.add(MAZE_KEY)) GroundItemManager.create(MAZE_KEY, player)`,
/// then `interpreter.sendItemMessage(MAZE_KEY.getId(), "The Guildmaster hands you a key.")`.
fn hand_key<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    let key = content::lumbridge::tutors::Host::constant_item(host, MAZE_KEY, 1)?;
    if !content::Services::container_add(host, p, Container::Inventory, &key)? {
        pikkupstix_dialogue::Host::ground_create_player(host, p, &key)?;
    }
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_item_message_id(
        host,
        MAZE_KEY,
        &lines(&["The Guildmaster hands you a key."]),
    )?;
    Ok(())
}

const DESCRIPTION: &[&str] = &[
    "This is the Champions' Guild. Only adventurers who",
    "have proved themselves worthy by gaining influence",
    "from quests are allowed in here.",
];
const ON_A_QUEST: &[&str] = &[
    "You're already on a quest for me, if I recall correctly.",
    "Have you talked to Oziach yet?",
];
const GET_TO_CRANDOR: &[&str] = &[
    "If you're serious about taking on Elvarg, first you'll",
    "need to get to Crandor. The island is surrounded by",
    "dangerous reefs, so you'll need a ship capable of getting",
    "through them and a map to show you the way.",
];
const PROTECTION: &[&str] = &[
    "When you reach Crandor, you'll also need some kind of",
    "protection against the dragon's breath.",
];
const ADVENTURER: &[&str] = &[
    "One of their adventurers went too far, however. He",
    "descended into the volcano in the centre of Crandor",
    "and woke the dragon Elvarg.",
];
const SCAR: &[&str] = &[
    "He must have fought valiantly against the dragon",
    "because they say that, to this day, she has a scar down",
    "her side,",
];
const WASTE: &[&str] = &[
    "but the dragon still won the fight. She emerged and laid",
    "waste to the whole of Crandor with her fire breath!",
];
const REFUGEES: &[&str] = &[
    "Some refugees managed to escape in fishing boats.",
    "They landed on the coast, north of Rimmington, and",
    "set up camp but the dragon followed them and burned",
    "the camp to the ground.",
];

/// `GuildmasterDialogue`. `quest` is whether the `quest` field was set
/// (`open` past the points check); `handle` on a null field throws.
#[derive(Default)]
pub struct GuildmasterDialogue {
    quest: std::sync::atomic::AtomicBool,
}

impl GuildmasterDialogue {
    /// `handleDescription(buttonId)`.
    fn description<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match button {
            1 => {
                if stage(host, p)? == 10 {
                    npc(host, this, ON_A_QUEST)?;
                    this.set_stage(20);
                    return Ok(());
                }
                npc(host, this, DESCRIPTION)?;
                this.set_stage(99);
            }
            2 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    fn stage_100<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            1 => {
                let l = [
                    "What is this place?",
                    "Can I have another key to Melzar's Maze?",
                ];
                options(host, this, &l)?;
                this.set_stage(2);
            }
            2 => match button {
                1 => self.description(host, this, p, button)?,
                2 => {
                    say(host, this, &["Can I have another key to Melzar's Maze?"])?;
                    this.set_stage(20);
                }
                _ => {}
            },
            99 | 21 => this.end(host)?,
            20 => {
                if !holds_key(host, p, Container::Inventory)?
                    && !holds_key(host, p, Container::Bank)?
                {
                    hand_key(host, this, p)?;
                    this.set_stage(21);
                    return Ok(());
                }
                npc(host, this, &["I think you've already got a key."])?;
                this.set_stage(21);
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_20<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            1 => {
                say(host, this, &["About my quest to kill the dragon..."])?;
                next(2);
            }
            2 => {
                npc(host, this, GET_TO_CRANDOR)?;
                next(3);
            }
            3 => {
                npc(host, this, PROTECTION)?;
                next(18);
            }
            18 => {
                let l = [
                    "How can I find the route to Crandor?",
                    "Where can I find the right ship?",
                    "How can I protect myself from the dragon's breath?",
                    "What's so special about this dragon?",
                    "Okay, I'll get going.",
                ];
                options(host, this, &l)?;
                next(19);
            }
            19 => {
                let (text, to) = match button {
                    1 => ("How can I find the route to Crandor?", 100),
                    2 => ("Where can I find the right ship?", 110),
                    3 => ("How can I protect myself from the dragon's breath?", 120),
                    4 => ("What's so special about this dragon?", 130),
                    5 => ("Okay, I'll get going.", 140),
                    _ => return Ok(()),
                };
                say(host, this, &[text])?;
                next(to);
            }
            100 => {
                let l = [
                    "Only one map exists that shows the route through the",
                    "reefs of Crandor. That map was split into three pieces",
                    "by Melzar, Thalzar and Lozar, the wizards who escaped",
                    "from the dragon. Each of them took one piece.",
                ];
                npc(host, this, &l)?;
                next(101);
            }
            101 => {
                let l = [
                    "Where is Melzar's map piece?",
                    "Where is Thalzar's map piece?",
                    "Where is Lozar's map piece?",
                ];
                options(host, this, &l)?;
                next(102);
            }
            102 => {
                let (text, to) = match button {
                    1 => ("Where is Melzar's map piece?", 1000),
                    2 => ("Where is Thalzar's map piece?", 1020),
                    3 => ("Where is Lozar's map piece?", 1030),
                    _ => return Ok(()),
                };
                say(host, this, &[text])?;
                next(to);
            }
            1000 => {
                let l = [
                    "Melzar built a castle on the site of the Crandorian",
                    "refugee camp, north of Rimmington. He's locked himself",
                    "in there and no one's seen him for years.",
                ];
                npc(host, this, &l)?;
                next(1001);
            }
            1001 => {
                let l = [
                    "The inside of his castle is like a maze, and is populated",
                    "by undead monsters. Maybe, if you could get all the",
                    "way through the maze, you could find his piece of the",
                    "map.",
                ];
                npc(host, this, &l)?;
                if holds_key(host, p, Container::Inventory)? || holds_key(host, p, Container::Bank)?
                {
                    next(1004);
                    return Ok(());
                }
                next(1002);
            }
            1002 => {
                let l = [
                    "Adventurers sometimes go in there to prove themselves,",
                    "so I can give you this key to Melzar's Maze.",
                ];
                npc(host, this, &l)?;
                next(1003);
            }
            1003 => {
                hand_key(host, this, p)?;
                next(1004);
            }
            1020 => {
                let l = [
                    "Thalzar was the most paranoid of the three wizards. He",
                    "hid his map piece and took the secret of its location to",
                    "his grave.",
                ];
                npc(host, this, &l)?;
                next(1021);
            }
            1021 => {
                let l = [
                    "I don't think you'll be able to find out where it is by",
                    "ordinary means. You'll need to talk to the Oracle on",
                    "Ice Mountain.",
                ];
                npc(host, this, &l)?;
                next(1022);
            }
            1030 => {
                let l = [
                    "A few weeks ago, I'd have told you to speak to Lozar",
                    "herself, in her house across the river from Lumbridge.",
                ];
                npc(host, this, &l)?;
                next(1031);
            }
            1031 => {
                let l = [
                    "Unfortunately, goblin raiders killed her and stole",
                    "everything. One of the goblins from the Goblin Village",
                    "probably has the map piece now.",
                ];
                npc(host, this, &l)?;
                next(1032);
            }
            110 => {
                let l = [
                    "Even if you find the right route, only a ship made to",
                    "the old crandorian design would be able to navigate",
                    "through the reefs to the island.",
                ];
                npc(host, this, &l)?;
                next(111);
            }
            111 => {
                let l = [
                    "If there's still one in existence, it's probably in Port",
                    "Sarim.",
                ];
                npc(host, this, &l)?;
                next(112);
            }
            112 => {
                let l = [
                    "Then, of course, you'll need to find a captain willing to",
                    "sail to Crandor, and I'm not sure where you'd find one",
                    "of them!",
                ];
                npc(host, this, &l)?;
                next(113);
            }
            120 => {
                let l = [
                    "That part shouldn't be too different, actually. I believe",
                    "the Duke of Lumbridge has a special shield in his",
                    "armoury that is enchanted against dragon's breath.",
                ];
                npc(host, this, &l)?;
                next(121);
            }
            130 => {
                let l = [
                    "Thirty years ago, Candor was a thriving community",
                    "with a great tradition of mages and adventurers. Many",
                    "Crandorians even earned the right to be part of the",
                    "Champions' Guild!",
                ];
                npc(host, this, &l)?;
                next(131);
            }
            131 => {
                npc(host, this, ADVENTURER)?;
                next(132);
            }
            132 => {
                npc(host, this, SCAR)?;
                next(133);
            }
            133 => {
                npc(host, this, WASTE)?;
                next(134);
            }
            134 => {
                npc(host, this, REFUGEES)?;
                next(135);
            }
            135 => {
                let l = [
                    "Out of all the people of Crandor there were only three",
                    "survivors: a trio of wizards who used magic to escape.",
                    "Their names were Thalzar, Lozar and Melzar.",
                ];
                npc(host, this, &l)?;
                next(140);
            }
            136 => {
                npc(host, this, GET_TO_CRANDOR)?;
                next(17);
            }
            1004 | 1022 | 1032 | 113 | 121 | 140 | 99 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    fn stage_15<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            1 => {
                options(
                    host,
                    this,
                    &["What is this place?", "I talked to Oziach..."],
                )?;
                next(2);
            }
            2 => match button {
                1 => self.description(host, this, p, button)?,
                2 => {
                    say(host, this, &["I talked to Oziach and he gave me a quest."])?;
                    next(3);
                }
                _ => {}
            },
            3 => {
                npc(host, this, &["Oh? What did he tell you to do?"])?;
                next(4);
            }
            4 => {
                say(host, this, &["Defeat the dragon of Crandor."])?;
                next(5);
            }
            5 => {
                npc(host, this, &["The dragon of Crandor?"])?;
                next(7);
            }
            7 => {
                say(host, this, &["Um, yes..."])?;
                next(8);
            }
            8 => {
                npc(
                    host,
                    this,
                    &["Goodness, he hasn't given you an easy job, has he?"],
                )?;
                next(9);
            }
            9 => {
                say(host, this, &["What's so special about this dragon?"])?;
                next(10);
            }
            10 => {
                let l = [
                    "Thirty years ago, Crandor was a thriving community",
                    "with a great tradition of mages and adventurers. Many",
                    "Crandorians even earned the right to be part of the",
                    "Champion's Guild!",
                ];
                npc(host, this, &l)?;
                next(11);
            }
            11 => {
                npc(host, this, ADVENTURER)?;
                next(12);
            }
            12 => {
                npc(host, this, SCAR)?;
                next(13);
            }
            13 => {
                npc(host, this, WASTE)?;
                next(14);
            }
            14 => {
                npc(host, this, REFUGEES)?;
                next(15);
            }
            15 => {
                let l = [
                    "Out of all the people of Crandor there were only three",
                    "surviors: a trio of wizards who used the magic to escape.",
                    "Their names were Thalzar, Lozar and Melzar.",
                ];
                npc(host, this, &l)?;
                next(16);
            }
            16 => {
                npc(host, this, GET_TO_CRANDOR)?;
                next(17);
            }
            17 => {
                npc(host, this, PROTECTION)?;
                next(19);
            }
            19 => {
                say(host, this, &["Okay, I'll get going."])?;
                next(20);
            }
            20 => {
                quest_value(host, p, DRAGON_SLAYER, QuestCall::SetStage(20))?;
                this.end(host)?;
            }
            99 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    fn stage_10<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            18 | 4 => this.end(host)?,
            0 => {
                npc(host, this, &["Have you gone to talk to Oziach yet?"])?;
                next(1);
            }
            1 => {
                say(host, this, &["No, not yet."])?;
                next(2);
            }
            2 => {
                let l = [
                    "You can only begin your journey once you've",
                    "spoken to Oziach who is located near Edgeville.",
                ];
                npc(host, this, &l)?;
                next(3);
            }
            3 => {
                say(host, this, &["Okay, thanks."])?;
                next(4);
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_0<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            1 => {
                options(host, this, &["What is this place?", "Can I have a quest?"])?;
                next(10);
            }
            10 => match button {
                1 => self.description(host, this, p, button)?,
                2 => {
                    say(host, this, &["Can I have a quest?"])?;
                    next(13);
                }
                _ => {}
            },
            11 => {
                if stage(host, p)? == 10 {
                    npc(host, this, ON_A_QUEST)?;
                    next(20);
                    return Ok(());
                }
                npc(host, this, DESCRIPTION)?;
                next(12);
            }
            12 | 18 | 23 | 99 => this.end(host)?,
            13 => {
                npc(host, this, &["Aha!"])?;
                next(14);
            }
            14 => {
                let l = [
                    "Yes! A mighty and perilous quest fit only for the most",
                    "powerful champion! And, at the end of it, you will earn",
                    "the right to wear the legendary rune platebody!",
                ];
                npc(host, this, &l)?;
                next(15);
            }
            15 => {
                say(host, this, &["So, what is this quest?"])?;
                next(16);
            }
            16 => {
                let l = [
                    "You'll have to speak to Oziach, the maker of rune",
                    "armour. He sets the quests that champions must",
                    "complete in order to wear it.",
                ];
                npc(host, this, &l)?;
                next(17);
            }
            17 => {
                let l = [
                    "Oziach lives in a hut, by the cliffs to the west of",
                    "Edgeville. he can be a little...odd...sometimes, though.",
                ];
                npc(host, this, &l)?;
                next(18);
                quest_value(host, p, DRAGON_SLAYER, QuestCall::Start)?;
            }
            20 => {
                say(host, this, &["No, not yet."])?;
                next(21);
            }
            21 => {
                let l = [
                    "Well, he's the only one who can grant you the right to",
                    "wear rune platemail. He lives in a hut, by the cliffs west",
                    "of Edgeville.",
                ];
                npc(host, this, &l)?;
                next(22);
            }
            22 => {
                say(host, this, &["Okay, I'll go and talk to him."])?;
                next(23);
            }
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for GuildmasterDialogue {
    fn class_name(&self) -> &str {
        "GuildmasterDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![GUILDMASTER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GuildmasterDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        // `npc = (NPC) args[0]`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if quest_value(host, &p, DRAGON_SLAYER, QuestCall::RepositoryPoints)? < 32 {
            return Ok(true);
        }
        // `quest = getQuest(DRAGON_SLAYER)`.
        self.quest.store(true, std::sync::atomic::Ordering::Relaxed);
        npc(host, this, &["Greetings!"])?;
        if stage(host, &p)? == 10 {
            this.set_stage(0);
        } else {
            this.set_stage(1);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        if !self.quest.load(std::sync::atomic::Ordering::Relaxed) {
            // `quest.getStage(player)` on the unset field.
            return Err(Error::Null);
        }
        match stage(host, &p)? {
            30 | 40 => this.end(host)?,
            100 => self.stage_100(host, this, &p, button)?,
            20 => self.stage_20(host, this, &p, button)?,
            15 => self.stage_15(host, this, &p, button)?,
            10 => self.stage_10(host, this)?,
            0 => self.stage_0(host, this, &p, button)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
