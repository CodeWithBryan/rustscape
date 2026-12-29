//! `RedbeardFrankDialogue` (content/region/asgarnia/portsarim/dialogue/RedbeardFrankDialogue.java).
//! Redbeard Frank (375), in Port Sarim: he starts Pirate's Treasure (the
//! rum asked for, `quest.start`), takes the Karamjan rum for Hector's chest
//! key at stage 10 (to 20), replaces a lost key at 20, and answers the
//! Falador Achievement Diary's questions and rewards (level 0).
//!
//! Checked against fixtures/redbeard-frank-dialogue
//! (oracle/redbeard-frank-dialogue), which compiles the class with
//! PiratesTreasure and PiratesTreasurePlugin under the quest kit's overlay;
//! docs/pirates-treasure.md has the scope. Quest calls are Rune Mysteries'
//! shared service (`rune_mysteries::Host::rune_quest`); the key dropped when
//! the pack is full is Pikkupstix's `GroundItemManager.create(item,
//! player)`; the diary statics are this module's [`Host`].
use crate::world::{
    content::{
        self, Container,
        alkharid::par::attr_bool,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        portsarim::pirates_treasure::{KARAMJAN_RUM, KEY, PIRATES_TREASURE},
        taverley::pikkupstix_dialogue::Host as Ground,
    },
    dialogue::{
        self as d, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Result, text,
    },
};

/// `getIds()`: Redbeard Frank.
pub const REDBEARD_FRANK: i32 = 375;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.portsarim.dialogue.RedbeardFrankDialogue",
    topic: "redbeard-frank-dialogue",
    live: true,
};

/// The `AchievementDiary` statics Frank calls, each with
/// `(player, DiaryType.FALADOR, level)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiaryCall {
    /// `canReplaceReward`.
    CanReplace,
    /// `hasClaimedLevelRewards`.
    HasClaimed,
    /// `hasCompletedLevel`.
    HasCompleted,
    /// `flagRewarded`.
    FlagRewarded,
    /// `grantReplacement`.
    GrantReplacement,
}

/// The calls Frank makes that no shared service answers.
pub trait Host: content::Services {
    /// `AchievementDiary.<call>(player, DiaryType.FALADOR, level)`.
    fn frank_falador_diary(
        &mut self,
        player: &NodeHandle,
        call: DiaryCall,
        level: i32,
    ) -> Result<bool>;
}

/// `RedbeardFrankDialogue`, the registered prototype (ClassScanner: `RedbeardFrankDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RedbeardFrankDialogue)
}

/// The field `level`: never written, so 0.
const LEVEL: i32 = 0;

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogues(player, FacialExpression.AMAZED, line)`.
fn amazed<H: content::Host>(host: &mut H, this: &Plugin<H>, line: &str) -> Result<()> {
    content::java_plugin::player(host, this, Some(F::Amazed), &lines(&[line]))
}
/// `interpreter.sendItemMessage(KEY.getId(), message)`.
fn key_message<H: content::Host>(host: &mut H, this: &Plugin<H>, m: &str) -> Result<()> {
    content::java_plugin::item(host, this, KEY, m)
}
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `quest.<call>` of the field `quest` (`getQuest(Quests.PIRATES_TREASURE)`).
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    quest_value(host, &me(this)?, PIRATES_TREASURE, call)
}
fn diary<H: content::Host>(host: &mut H, this: &Plugin<H>, call: DiaryCall) -> Result<bool> {
    Host::frank_falador_diary(host, &me(this)?, call, LEVEL)
}
/// `container.containsItem(<static Item>)`.
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container, id: i32) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
    content::Services::container_contains_item(host, p, c, &item)
}
/// `if (!player.getInventory().add(KEY)) GroundItemManager.create(KEY, player)`.
fn give_key<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    let key = content::lumbridge::tutors::Host::constant_item(host, KEY, 1)?;
    if !content::Services::container_add(host, p, Container::Inventory, &key)? {
        Ground::ground_create_player(host, p, &key)?;
    }
    Ok(())
}

/// `RedbeardFrankDialogue`.
pub struct RedbeardFrankDialogue;
impl<H: content::Host> PluginBody<H> for RedbeardFrankDialogue {
    fn class_name(&self) -> &str {
        "RedbeardFrankDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![REDBEARD_FRANK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, RedbeardFrankDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        // `quest = getQuest(...)`: a null quest fails only at a read.
        let p = me(this)?;
        content::lumbridge::rune_mysteries::Host::rune_quest(
            host,
            &p,
            PIRATES_TREASURE,
            QuestCall::Get,
        )?;
        npc(host, this, &["Arr, Matey!"])?;
        this.set_stage(0);
        // `replacementReward`: never read.
        diary(host, this, DiaryCall::CanReplace)?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        let p = me(this)?;
        match this.stage() {
            0 => {
                if quest(host, this, QuestCall::Stage)? == 20
                    && !holds(host, &p, Container::Inventory, KEY)?
                    && !holds(host, &p, Container::Bank, KEY)?
                {
                    player(host, this, &["I seem to have lost my chest key..."])?;
                    to(700);
                    return Ok(true);
                }
                if quest(host, this, QuestCall::Stage)? == 10 {
                    npc(
                        host,
                        this,
                        &["Have ye brought some rum for yer ol' mate Frank?"],
                    )?;
                    to(20);
                } else if quest(host, this, QuestCall::Stage)? == 0 {
                    let l = [
                        "I'm in search of treasure.",
                        "Arr!",
                        "Do you have anything for trade?",
                        "Tell me about the Falador Achievement Diary.",
                    ];
                    options(host, this, &l)?;
                    to(11);
                } else {
                    let l = [
                        "Arr!",
                        "Do you have anything for trade?",
                        "Tell me about the Falador Achievement Diary.",
                    ];
                    options(host, this, &l)?;
                    to(10);
                }
            }
            10 => match button {
                1 => {
                    player(host, this, &["Arr!"])?;
                    to(12);
                }
                2 => {
                    player(host, this, &["Do you have anything for trade?"])?;
                    to(13);
                }
                3 => {
                    player(
                        host,
                        this,
                        &["Tell me about the Falador Achievement Diary."],
                    )?;
                    to(80);
                }
                _ => {}
            },
            11 => match button {
                1 => {
                    player(host, this, &["I'm in search of treasure."])?;
                    to(40);
                }
                2 => {
                    player(host, this, &["Arr!"])?;
                    to(12);
                }
                3 => {
                    player(host, this, &["Do you have anything for trade?"])?;
                    to(13);
                }
                4 => {
                    player(
                        host,
                        this,
                        &["Tell me about the Falador Achievement Diary."],
                    )?;
                    to(80);
                }
                _ => {}
            },
            12 => {
                npc(host, this, &["Arr!"])?;
                to(0);
            }
            13 => {
                let l = [
                    "Nothin' at the moment, but then again the Customs",
                    "Agents are on the warpath right now.",
                ];
                npc(host, this, &l)?;
                to(999);
            }
            20 => {
                if !holds(host, &p, Container::Inventory, KARAMJAN_RUM)? {
                    player(host, this, &["No, not yet."])?;
                    to(21);
                } else {
                    player(host, this, &["Yes, I've got some."])?;
                    to(31);
                }
            }
            21 => {
                npc(
                    host,
                    this,
                    &["Not suprising, tis no easy task to get it off Karamja."],
                )?;
                to(22);
            }
            22 | 48 => {
                player(host, this, &["What do you mean?"])?;
                to(if this.stage() == 22 { 23 } else { 49 });
            }
            23 | 49 => {
                let l = [
                    "The Customs office has been clampin' down on the",
                    "export of spirits. You seem like a resourceful young lad,",
                    "I'm sure ye'll be able to find a way to slip the stuff past",
                    "them.",
                ];
                npc(host, this, &l)?;
                to(if this.stage() == 23 { 24 } else { 50 });
            }
            24 => {
                player(host, this, &["Well I'll give it another shot."])?;
                to(25);
            }
            999 => this.end(host)?,
            31 => {
                let l = [
                    "Now a deal's a deal, I'll tell ye about the treasure. I",
                    "used to serve under a pirate captain called One-Eyed",
                    "Hector.",
                ];
                npc(host, this, &l)?;
                to(32);
            }
            32 => {
                let l = [
                    "Hector were very successful and became very rich.",
                    "But about a year ago we were boarded by the Customs",
                    "and Excise Agents.",
                ];
                npc(host, this, &l)?;
                to(33);
            }
            33 => {
                let l = [
                    "Hector were killed along with many of the crew, I were",
                    "one of the few to escape and I escaped with this.",
                ];
                npc(host, this, &l)?;
                to(34);
            }
            34 => {
                let rum = content::lumbridge::tutors::Host::constant_item(host, KARAMJAN_RUM, 1)?;
                if content::Services::container_remove(host, &p, Container::Inventory, &rum)? {
                    give_key(host, &p)?;
                    quest(host, this, QuestCall::SetStage(20))?;
                    key_message(
                        host,
                        this,
                        "Frank happily takes the rum... ... and hands you a key",
                    )?;
                    to(35);
                }
            }
            35 => {
                let l = [
                    "This be Hector's key. I believe it opens his chest in his",
                    "old room in the Blue Moon Inn in Varrock.",
                ];
                npc(host, this, &l)?;
                to(36);
            }
            36 => {
                npc(
                    host,
                    this,
                    &["With any luck his treasure will be in there."],
                )?;
                to(37);
            }
            37 => {
                player(host, this, &["Ok thanks, I'll go and get it."])?;
                to(999);
            }
            40 => {
                let l = [
                    "Arr, treasure you be after eh? Well I might be able to",
                    "tell you where to find some... For a price...",
                ];
                npc(host, this, &l)?;
                to(41);
            }
            41 => {
                player(host, this, &["What sort of price?"])?;
                to(42);
            }
            42 => {
                let l = [
                    "Well for example if you go and get me a bottle of rum...",
                    "Not just any rum mind...",
                ];
                npc(host, this, &l)?;
                to(43);
            }
            43 => {
                let l = [
                    "I'd like some rum made on Karamja Island. There's no",
                    "rum like Karamaja Rum!",
                ];
                npc(host, this, &l)?;
                to(44);
            }
            44 => {
                options(
                    host,
                    this,
                    &["Ok, I will bring you some rum.", "Not right now."],
                )?;
                to(45);
            }
            45 => match button {
                1 => {
                    quest(host, this, QuestCall::Start)?;
                    player(host, this, &["Ok, I will bring you some rum."])?;
                    to(47);
                }
                2 => {
                    player(host, this, &["Not right now."])?;
                    to(46);
                }
                _ => {}
            },
            46 => {
                let l = [
                    "Fair enough. I'll still be here and thirsty whenever you",
                    "feel like helpin' out.",
                ];
                npc(host, this, &l)?;
                to(999);
            }
            47 => {
                let l = [
                    "Yer a saint, although it'll take a miracle to get it off",
                    "Karamja.",
                ];
                npc(host, this, &l)?;
                to(48);
            }
            50 => {
                player(host, this, &["Well I'll give it a shot."])?;
                to(51);
            }
            51 => {
                npc(host, this, &["Arr, that's the spirit!"])?;
                to(999);
            }
            700 => {
                let l = [
                    "Arr, silly you. Fortunately I took the precaution to have",
                    "another one made.",
                ];
                npc(host, this, &l)?;
                to(701);
            }
            701 => {
                key_message(host, this, "Frank hands you a chest key.")?;
                to(702);
            }
            702 => {
                this.end(host)?;
                give_key(host, &p)?;
            }
            80 => {
                if attr_bool(host, &p, "falador-diary-talk-first-time", false)? {
                    let l = [
                        "So you're interested in exploring Falador and it's",
                        "surrounding areas, eh?",
                    ];
                    npc(host, this, &l)?;
                    content::Services::put_attribute(
                        host,
                        &p,
                        "/save:falador-diary-talk-first-time",
                        content::Attr::Bool(true),
                    )?;
                    to(100);
                } else {
                    npc(
                        host,
                        this,
                        &["How are you getting on with the Achievement Diary?"],
                    )?;
                    to(90);
                }
            }
            90 => {
                let l = [
                    "I've come for my reward.",
                    "I'm doing good.",
                    "I have a question.",
                ];
                options(host, this, &l)?;
                to(91);
            }
            91 => match button {
                1 => {
                    player(host, this, &["I've come for my reward."])?;
                    to(200);
                }
                2 => {
                    player(host, this, &["I'm doing good."])?;
                    to(220);
                }
                3 => {
                    player(host, this, &["I have a question."])?;
                    to(105);
                }
                _ => {}
            },
            100 => {
                player(host, this, &["Er... I guess."])?;
                to(101);
            }
            101 => {
                let l = [
                    "Arrr! That's the spirit! Soon ye'll be exploring",
                    "underground caverns, sailin' the high seas and",
                    "plundering booty!",
                ];
                npc(host, this, &l)?;
                to(102);
            }
            102 => {
                amazed(host, this, "Plundering booty?")?;
                to(103);
            }
            103 => {
                npc(
                    host,
                    this,
                    &["Arrr! Nay, that be a lie, I be getting carried away."],
                )?;
                to(104);
            }
            104 => {
                npc(host, this, &["Have you got any questions?"])?;
                to(105);
            }
            105 => {
                if !diary(host, this, DiaryCall::HasClaimed)? {
                    let l = [
                        "What is the Achievement Diary?",
                        "What are the rewards?",
                        "How do I claim the rewards?",
                        "See you later.",
                    ];
                    options(host, this, &l)?;
                    to(106);
                } else {
                    let l = [
                        "Can you remind me what my Falador shield does, please?",
                        "What is the Achievement Diary?",
                        "What are the rewards?",
                        "How do I claim the rewards?",
                        "See you later.",
                    ];
                    options(host, this, &l)?;
                    to(107);
                }
            }
            106 => match button {
                1 => {
                    player(host, this, &["What is the Achievement Diary?"])?;
                    to(110);
                }
                2 => {
                    player(host, this, &["What are the rewards?"])?;
                    to(120);
                }
                3 => {
                    player(host, this, &["How do I claim the rewards?"])?;
                    to(130);
                }
                4 => {
                    player(host, this, &["See you later."])?;
                    to(999);
                }
                _ => {}
            },
            107 => match button {
                1 => {
                    let l = ["Can you remind me what my Falador shield does, please?"];
                    player(host, this, &l)?;
                    to(150);
                }
                2 => {
                    player(host, this, &["What is the Achievement Diary?"])?;
                    to(110);
                }
                3 => {
                    player(host, this, &["What are the rewards?"])?;
                    to(120);
                }
                4 => {
                    player(host, this, &["How do I claim the rewards?"])?;
                    to(130);
                }
                5 => {
                    player(host, this, &["See you later."])?;
                    to(999);
                }
                _ => {}
            },
            110 => {
                let l = [
                    "Ah, well, it's a diary that helps you keep track of",
                    "particular achievements you've made here on Gielinor.",
                ];
                npc(host, this, &l)?;
                to(111);
            }
            111 => {
                let l = [
                    "If you manage to complete a particular set of tasks,",
                    "you will be rewarded for your explorative efforts.",
                ];
                npc(host, this, &l)?;
                to(112);
            }
            112 => {
                let l = [
                    "You can access your Achievement Diary by going to",
                    "the Quest Journal, then clicking on the green star icon",
                    "in the top-right hand corner.",
                ];
                npc(host, this, &l)?;
                to(105);
            }
            120 => {
                let l = [
                    "Ah, well there are different rewards for each",
                    "Achievement Diary. For completing each stage of the",
                    "Falador diary, you are presented with a Falador shield.",
                ];
                npc(host, this, &l)?;
                to(121);
            }
            121 => {
                let l = [
                    "There are three shields available, one for each difficulty",
                    "level.",
                ];
                npc(host, this, &l)?;
                to(122);
            }
            122 => {
                let l = [
                    "When you are presented with your rewards, you will",
                    "be told of their uses.",
                ];
                npc(host, this, &l)?;
                to(105);
            }
            130 => {
                let l = [
                    "You need to complete all of the tasks in a particular",
                    "difficulty, then you can claim your reward.",
                ];
                npc(host, this, &l)?;
                to(131);
            }
            131 => {
                let l = [
                    "Some of Falador's tasks are simple, some will require",
                    "certain skill levels, and some might require quests to be",
                    "started or completed.",
                ];
                npc(host, this, &l)?;
                to(132);
            }
            132 => {
                let l = [
                    "To claim your Falador Achievement Diary rewards,",
                    "speak to the chemist in Rimmington, Sir Vyvin's squire",
                    "in the White Knight's Castle, or myself.",
                ];
                npc(host, this, &l)?;
                to(105);
            }
            150 | 203 => {
                let l = [
                    "This is the first stage fo the Falador shield: a buckler. It",
                    "grants you access to a Prayer restore ability and an",
                    "emote.",
                ];
                if this.stage() == 150 {
                    npc(host, this, &l)?;
                    to(151);
                } else {
                    let mut l = l;
                    l[0] = "This is the first stage of the Falador shield: a buckler. It";
                    npc(host, this, &l)?;
                    diary(host, this, DiaryCall::FlagRewarded)?;
                    to(204);
                }
            }
            151 | 204 => {
                let l = [
                    "Each of these features can be triggered while wielding",
                    "the shield by selecting the 'Operate' option. The Prayer",
                    "restore can also be activated from your inventory.",
                ];
                npc(host, this, &l)?;
                to(this.stage() + 1);
            }
            152 | 205 => {
                let l = [
                    "The Prayer restore ability can only be used once per",
                    "day, and gives you back a quarter of your Prayer",
                    "points.",
                ];
                npc(host, this, &l)?;
                to(this.stage() + 1);
            }
            153 | 206 => {
                let l = [
                    "As well as all of these features, the shield is pretty",
                    "handy in combat, and gives you a small Prayer boost.",
                ];
                npc(host, this, &l)?;
                to(if this.stage() == 153 { 105 } else { 207 });
            }
            200 => {
                if diary(host, this, DiaryCall::CanReplace)? {
                    let m = text("I seem to have lost my shield...");
                    this.playerl(host, Some(F::HalfGuilty), Some(&m))?;
                    to(250);
                } else if diary(host, this, DiaryCall::HasClaimed)? {
                    npc(host, this, &["But you've already gotten yours!"])?;
                    to(105);
                } else if diary(host, this, DiaryCall::HasCompleted)? {
                    let l = [
                        "So, you've finished. Well done! I believe congratulations",
                        "are in order.",
                    ];
                    npc(host, this, &l)?;
                    to(201);
                } else {
                    npc(host, this, &["But you haven't finished!"])?;
                    to(105);
                }
            }
            201 => {
                player(host, this, &["I believe rewards are in order."])?;
                to(202);
            }
            202 => {
                npc(host, this, &["Right you are."])?;
                to(203);
            }
            207 => {
                let l = [
                    "I've even thrown in a bit of booty I found on my",
                    "travels.",
                ];
                npc(host, this, &l)?;
                to(208);
            }
            208 => {
                amazed(host, this, "Wow, thanks!")?;
                to(209);
            }
            209 => {
                let l = [
                    "If you should lose your shield, come back and see me",
                    "for another one.",
                ];
                npc(host, this, &l)?;
                to(105);
            }
            220 => {
                npc(host, this, &["Keep it up!"])?;
                to(105);
            }
            250 => {
                let m = text("Alright, matey, I'll give ye a new one.");
                this.npcl(host, Some(F::Laugh), Some(&m))?;
                to(251);
            }
            251 => {
                diary(host, this, DiaryCall::GrantReplacement)?;
                let m = text("Be more careful this time, aye?");
                this.npcl(host, Some(F::Friendly), Some(&m))?;
                to(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
