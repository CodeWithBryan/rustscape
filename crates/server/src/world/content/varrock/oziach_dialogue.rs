//! `OziachDialogue` (content/region/misthalin/varrock/quest/dragonslayer/OziachDialogue.java).
//! Oziach (747), the rune armour maker west of Edgeville, and the Dragon
//! Slayer stages he drives: the quest given at 10 (`setStage(15)`), not yet
//! at 15 to 30, Elvarg's heads taken at 40 (`finish`), and after the quest
//! his shop, the topics and the dragonfire shield forged from the draconic
//! visage. Opened with a second argument (the Trade option,
//! DragonSlayerPlugin's `open(747, npc, true)`) he refuses to sell before the
//! dragon is slain.
//!
//! Checked against fixtures/oziach-dialogue (oracle/oziach-dialogue), which
//! compiles the class with the original Quest, QuestRepository and
//! DragonSlayer under the quest kit's overlay; docs/dragon-slayer.md has the
//! scope. Quest calls are Rune Mysteries' shared service
//! (`rune_mysteries::Host::rune_quest`).
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::dragon_slayer::{DRAGON_SLAYER, ELVARG_HEAD},
    },
    dialogue::{self as d, Arg, Error, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl,
};

/// `getIds()`: Oziach.
pub const OZIACH: i32 = 747;
/// The draconic visage.
pub const VISAGE: i32 = 11286;
/// The anti-dragon shield.
pub const ANTI_DRAGON_SHIELD: i32 = 1540;
/// The dragonfire shield, forged.
pub const DRAGONFIRE_SHIELD: i32 = 11283;
/// Coins and the forge's price.
pub const COINS: (i32, i32) = (995, 1_250_000);

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.dragonslayer.OziachDialogue",
    topic: "oziach-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): DragonSlayer's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";

/// `OziachDialogue`, the registered prototype (ClassScanner: `OziachDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(OziachDialogue)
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
/// `player.getInventory().remove(new Item(id, amount))`.
fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
    let item = dialogue_dsl::Host::new_item_amount(host, id, amount)?;
    content::Services::container_remove(host, p, Container::Inventory, &item)
}
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
    content::Services::container_contains(host, p, Container::Inventory, id, amount)
}

const MENU_100: [&str; 4] = [
    "Can I buy a rune platebody now, please?",
    "I'm not your friend.",
    "Yes, it's a very nice day.",
    "Can I have another key to Melzar's Maze?",
];

/// `OziachDialogue`.
pub struct OziachDialogue;

impl OziachDialogue {
    fn stage_100<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            0 => {
                options(host, this, &MENU_100)?;
                next(1);
            }
            1 => {
                let (text, to) = match button {
                    1 => ("Can I buy a rune platebody now, please?", 10),
                    2 => ("I'm not your friend.", 20),
                    3 => ("Yes, it's a very nice day.", 30),
                    4 => ("Can I have another key to Melzar's Maze?", 40),
                    5 => ("Here you go.", 44),
                    _ => return Ok(()),
                };
                say(host, this, &[text])?;
                next(to);
            }
            10 => {
                this.end(host)?;
                let npc = this.npc().ok_or(Error::Null)?;
                content::Services::open_shop(host, &npc, p)?;
            }
            20 | 30 | 41 => this.end(host)?,
            40 => {
                let l = [
                    "It's the Guildmaster in the Champions' Guild who hands",
                    "those keys out now. Go talk to him. No need to bother",
                    "me if you don't need armour.",
                ];
                npc(host, this, &l)?;
                next(41);
            }
            42 => {
                let l = [
                    "Ye've got... Ye've found a draconic visage! Could I look at",
                    "it?",
                ];
                npc(host, this, &l)?;
                next(43);
            }
            43 => {
                let mut l = MENU_100.to_vec();
                l.push("Here you go");
                options(host, this, &l)?;
                next(1);
            }
            44 => {
                npc(
                    host,
                    this,
                    &["Amazin'! Ye can almost feel it pulsin with draconic power!"],
                )?;
                next(45);
            }
            45 => {
                let l = [
                    "Now, if ye want me to, I could attach this to yer anti-",
                    "dragonbreath shield and make something pretty special.",
                ];
                npc(host, this, &l)?;
                next(46);
            }
            46 => {
                let l = [
                    "The shield won't be easy to weild though; ye'll need level",
                    "75 Defence.",
                ];
                npc(host, this, &l)?;
                next(47);
            }
            47 => {
                npc(
                    host,
                    this,
                    &["I'll charge 1,250,000 coins to construct it. What d'ye say?"],
                )?;
                next(48);
            }
            48 => {
                options(
                    host,
                    this,
                    &["Yes, please!", "No, thanks.", "That's a bit expensive!"],
                )?;
                next(49);
            }
            49 => {
                let (text, to) = match button {
                    1 => ("Yes please!", 50),
                    2 => ("No thanks.", 52),
                    3 => ("That's a bit expensive!", 53),
                    _ => return Ok(()),
                };
                say(host, this, &[text])?;
                next(to);
            }
            50 => self.forge(host, this, p)?,
            51 => {
                let l = [
                    "There ye go. Now, the more dragonfire your shield",
                    "absorbs, the more powerful it'll become.",
                ];
                npc(host, this, &l)?;
                next(41);
            }
            52 => {
                let l = [
                    "Talk to me again if ye change your mind",
                    "mighty dragon slayer.",
                ];
                npc(host, this, &l)?;
                next(41);
            }
            53 => {
                npc(
                    host,
                    this,
                    &["It's the price ye pay to make such a magnificent shield."],
                )?;
                next(41);
            }
            _ => {}
        }
        Ok(())
    }

    /// Stage 100's 50: the visage, the coins and the shield checked in that
    /// order, then removed (shield, visage, coins) and the new shield added.
    fn forge<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        if !holds(host, p, VISAGE, 1)? {
            let l = [
                "Ye need the draconic visage for me to attach.",
                "Talk to me again once you have it.",
            ];
            npc(host, this, &l)?;
        } else if !holds(host, p, COINS.0, COINS.1)? {
            let l = [
                "I don't seem to have enough coins tho,",
                "I will return once I do.",
            ];
            say(host, this, &l)?;
        } else if !holds(host, p, ANTI_DRAGON_SHIELD, 1)? {
            let l = [
                "Ye need an anti-dragonbreath shield for me to",
                "attach this onto, talk to me again once you do.",
            ];
            npc(host, this, &l)?;
        } else {
            remove(host, p, ANTI_DRAGON_SHIELD, 1)?;
            remove(host, p, VISAGE, 1)?;
            remove(host, p, COINS.0, COINS.1)?;
            let shield = dialogue_dsl::Host::new_item_amount(host, DRAGONFIRE_SHIELD, 1)?;
            content::Services::container_add(host, p, Container::Inventory, &shield)?;
            let interpreter = d::Host::interpreter(host, p)?.ok_or(Error::Null)?;
            let l = ["Oziach skillfully forges the shield and visage into a new shield."];
            interpreter.send_item_message_id(host, DRAGONFIRE_SHIELD, &lines(&l))?;
            this.set_stage(51);
            return Ok(());
        }
        this.set_stage(41);
        Ok(())
    }

    fn stage_40<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            -1 => this.end(host)?,
            0 => {
                let head = content::lumbridge::tutors::Host::constant_item(host, ELVARG_HEAD, 1)?;
                if !content::Services::container_contains_item(
                    host,
                    p,
                    Container::Inventory,
                    &head,
                )? {
                    say(host, this, &["Nope, not yet."])?;
                    next(-1);
                    return Ok(());
                }
                say(host, this, &["Yes, I have!"])?;
                next(2);
            }
            2 => {
                say(host, this, &["I have its head here."])?;
                next(3);
            }
            3 => {
                npc(host, this, &["You actually did it?"])?;
                next(4);
            }
            4 => {
                npc(
                    host,
                    this,
                    &["I underestimated ye, adventurer. I apologize."],
                )?;
                next(5);
            }
            5 => {
                let l = [
                    "Yer a true hero, and I'd be happy to sell ye rune",
                    "platebodies.",
                ];
                npc(host, this, &l)?;
                next(6);
            }
            6 => {
                this.end(host)?;
                let head = content::lumbridge::tutors::Host::constant_item(host, ELVARG_HEAD, 1)?;
                let heads = dialogue_dsl::Host::inventory_amount(host, p, &head)?;
                if remove(host, p, ELVARG_HEAD, heads)?
                    && quest_value(host, p, DRAGON_SLAYER, QuestCall::IsCompleted)? == 0
                {
                    quest_value(host, p, DRAGON_SLAYER, QuestCall::Finish)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_15<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            -1 | 3 => this.end(host)?,
            0 | 1 => {
                say(host, this, &["Um... no."])?;
                this.set_stage(2);
            }
            2 => {
                npc(host, this, &["Be off with ye then."])?;
                this.set_stage(3);
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_10<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            -1 => {
                say(host, this, &["Can you sell me a rune platebody?"])?;
                next(0);
            }
            0 => {
                npc(host, this, &["So, how does thee know I 'ave some?"])?;
                next(2);
            }
            2 => {
                say(
                    host,
                    this,
                    &["The Guildmaster of the Champions' Guild told me."],
                )?;
                next(3);
            }
            3 => {
                let l = [
                    "Yes, I suppose he would, wouldn't he? He's always",
                    "sending you fancy-pants 'heroes' up to bother me.",
                    "Telling me I'll give them a quest or sommat like that.",
                ];
                npc(host, this, &l)?;
                next(4);
            }
            4 => {
                let l = [
                    "Well, I'm not going to let just anyone wear my rune",
                    "platemail. It's only for heroes. So, leave me alone.",
                ];
                npc(host, this, &l)?;
                next(5);
            }
            5 => {
                say(
                    host,
                    this,
                    &["I thought you were going to give me a quest."],
                )?;
                next(6);
            }
            6 => {
                npc(host, this, &["*Sigh*"])?;
                next(7);
            }
            7 => {
                let l = [
                    "All right, I'll give ye a quest. I'll let ye wear my rune",
                    "platemail if ye...",
                ];
                npc(host, this, &l)?;
                next(8);
            }
            8 => {
                npc(host, this, &["Slay the dragon of Crandor!"])?;
                next(9);
            }
            9 => {
                let l = [
                    "A dragon, that sounds like fun.",
                    "I may be a champion, but I don't think I'm up to dragon-killing yet.",
                ];
                options(host, this, &l)?;
                next(10);
            }
            10 => match button {
                1 => {
                    say(host, this, &["A dragon, that sounds like fun!"])?;
                    next(100);
                }
                2 => {
                    let l = [
                        "I may be a champion, but I don't think I'm up to",
                        "dragon-killing yet.",
                    ];
                    say(host, this, &l)?;
                    next(200);
                }
                _ => {}
            },
            100 => {
                let l = [
                    "Hah, yes, you are a typical reckless adventurer, aren't",
                    "you? Now go kill the dragon and get out of my face.",
                ];
                npc(host, this, &l)?;
                next(101);
            }
            101 => {
                say(host, this, &["But how can I defeat the dragon?"])?;
                next(102);
            }
            102 => {
                let l = [
                    "Go talk to the Guildmaster in the Champions' Guild. He'll",
                    "help ye out if yer so keen on doing a quest. I'm not",
                    "going to be handholding any adventurers.",
                ];
                npc(host, this, &l)?;
                next(103);
            }
            103 => {
                quest_value(host, p, DRAGON_SLAYER, QuestCall::SetStage(15))?;
                this.end(host)?;
            }
            200 => {
                npc(host, this, &["Yes, I can understand that. Yer a coward."])?;
                next(201);
            }
            201 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    fn before<H: content::Host>(&self, host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            0 => {
                options(
                    host,
                    this,
                    &["I'm not your friend.", "Yes, it's a very nice day."],
                )?;
                next(1);
            }
            1 => match button {
                1 => {
                    say(host, this, &["I'm not your friend."])?;
                    next(10);
                }
                2 => {
                    say(host, this, &["Yes, it's a very nice day."])?;
                    next(20);
                }
                _ => {}
            },
            10 => {
                let l = [
                    "I'm surprised if you're anyone's friend with those kind",
                    "of manners.",
                ];
                npc(host, this, &l)?;
                next(11);
            }
            20 => {
                let l = ["Aye, may the gods walk by yer side. Now leave me", "alone."];
                npc(host, this, &l)?;
                next(21);
            }
            11 | 21 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for OziachDialogue {
    fn class_name(&self) -> &str {
        "OziachDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![OZIACH])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, OziachDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = (NPC) args[0]`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        // `quest = getQuest(DRAGON_SLAYER)`; `player.debug("" + quest.getStage(player))`.
        let at = stage(host, &p)?;
        dialogue_dsl::Host::debug(host, &p, at.to_string().encode_utf16().collect())?;
        let trade = args.len() > 1;
        match stage(host, &p)? {
            100 => {
                npc(
                    host,
                    this,
                    &["Aye, 'tis a fair day, my mighty dragon-slaying friend."],
                )?;
                let visage = d::Host::new_item(host, VISAGE)?;
                if content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &visage,
                )? {
                    this.set_stage(42);
                } else {
                    this.set_stage(0);
                }
            }
            15 | 20 | 30 | 40 => {
                if trade {
                    let l = [
                        "I'm not selling' ye anything till you've slayed that",
                        "dragon! Now be off wi' ye.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(-1);
                    return Ok(true);
                }
                npc(host, this, &["Have ye slayed that dragon yet?"])?;
                this.set_stage(0);
            }
            10 => {
                if trade {
                    say(host, this, &["Can you sell me a rune platebody?"])?;
                    this.set_stage(0);
                } else {
                    npc(host, this, &["Aye, 'tis a fair day my friend."])?;
                    this.set_stage(-1);
                }
            }
            _ => {
                npc(host, this, &["Aye, 'tis a fair day my friend."])?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        match stage(host, &p)? {
            30 | 20 => this.end(host)?,
            100 => self.stage_100(host, this, &p, button)?,
            40 => self.stage_40(host, this, &p)?,
            15 => self.stage_15(host, this)?,
            10 => self.stage_10(host, this, &p, button)?,
            _ => self.before(host, this, button)?,
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
