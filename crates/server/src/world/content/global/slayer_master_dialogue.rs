//! `SlayerMasterDialogue` (content/global/skill/slayer/SlayerMasterDialogue.java).
//! The six Slayer masters' talk: the first task and its enchanted gem,
//! another assignment (Turael re-rolls a task he would not give), the tips,
//! the shop, Duradel's skillcape, Vannaka's Achievement Diary questions and
//! Turael's part in Animal Magnetism (the blessed axe).
//!
//! Checked against fixtures/slayer-master-dialogue (oracle/slayer-master-dialogue);
//! docs/slayer-master-dialogue.md has the scope and the services. Every
//! call outside the dialogue library is a required [`Host`],
//! [`tutors::Host`] or [`content::Services`] service with no default. The
//! quest calls go through the quest framework
//! ([`lumbridge_cook_dialogue::quest_call`] over a `quests::Host`).
use crate::world::{
    content::{
        self,
        lumbridge::{
            lumbridge_cook_dialogue::QuestCall,
            tutors::{self, Container},
        },
    },
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, Lines, NodeHandle, Plugin, PluginBody, Result,
    },
    slayer::Master,
};
use std::sync::Mutex;

/// `getIds()`: the masters and the NPC ids that share their dialogue.
pub const IDS: [i32; 10] = [70, 1598, 1596, 1597, 1599, 7780, 8275, 8273, 8274, 8649];
/// The enchanted gem.
pub const GEM: i32 = 4155;
/// The mithril axe.
pub const MITHRIL_AXE: i32 = 1355;
/// The holy symbol.
pub const HOLY_SYMBOL: i32 = 1718;
/// Coins (`COINS`, 99000: built, never used).
pub const COINS: i32 = 995;
/// The blessed axe Turael makes for Animal Magnetism.
pub const BLESSED_AXE: i32 = 10491;
/// Skills.SLAYER.
pub const SLAYER: i32 = 18;
/// The diary level the dialogue asks about (`level = 2`).
pub const DIARY_LEVEL: i32 = 2;
/// The quest the dialogue asks of the framework.
pub const ANIMAL_MAGNETISM: &str = "ANIMAL_MAGNETISM";

/// The AchievementDiary statics Vannaka calls (DiaryType.VARROCK, level 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiaryCall {
    /// `canClaimLevelRewards`.
    CanClaim,
    /// `canReplaceReward`.
    CanReplace,
    /// `grantReplacement` (its answer is discarded).
    GrantReplacement,
}

/// The calls SlayerMasterDialogue makes outside the dialogue library and
/// the shared services.
pub trait Host: content::Services {
    /// `player.getQuestRepository().getQuest(Quests.ANIMAL_MAGNETISM)` and
    /// `call` on it: `None` when `getQuest` answers null.
    fn slayer_master_quest(&mut self, player: &NodeHandle, call: QuestCall) -> Result<Option<i32>>;
    /// `SlayerManager.getInstance(player).hasStarted()`.
    fn slayer_has_started(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `SlayerManager.getInstance(player).hasTask()`.
    fn slayer_has_task(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `SlayerManager.getInstance(player).generate(master)`.
    fn slayer_generate(&mut self, player: &NodeHandle, master: Master) -> Result<()>;
    /// `SlayerManager.getInstance(player).getTaskName()`.
    fn slayer_task_name(&mut self, player: &NodeHandle) -> Result<String>;
    /// `SlayerManager.getInstance(player).getAmount()`.
    fn slayer_amount(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `SlayerManager.getInstance(player).getTask().getTip()`.
    fn slayer_tip(&mut self, player: &NodeHandle) -> Result<Vec<String>>;
    /// `master.hasRequirements(player)`.
    fn master_has_requirements(&mut self, player: &NodeHandle, master: Master) -> Result<bool>;
    /// `Master.hasSameTask(master, player)`.
    fn master_has_same_task(&mut self, player: &NodeHandle, master: Master) -> Result<bool>;
    /// `player.hasItem(item)`: the inventory, the bank or the equipment.
    fn player_has_item(&mut self, player: &NodeHandle, item: &Self::Item) -> Result<bool>;
    /// `player.getInventory().remove(items...)`: each removed when held;
    /// true when all were.
    fn inventory_remove_all(&mut self, player: &NodeHandle, items: &[Self::Item]) -> Result<bool>;
    /// `AchievementDiary.<call>(player, DiaryType.VARROCK, 2)`.
    fn varrock_diary(&mut self, player: &NodeHandle, call: DiaryCall) -> Result<bool>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.slayer.SlayerMasterDialogue",
    topic: "slayer-master-dialogue",
    live: true,
};

/// `SlayerMasterDialogue`, the registered prototype (ClassScanner: `SlayerMasterDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SlayerMasterDialogue::default())
}

/// `SlayerMasterDialogue`, with its `master` and `isDiary` fields (`quest`
/// is asked of the framework at each use).
#[derive(Default)]
pub struct SlayerMasterDialogue {
    fields: Mutex<(Option<Master>, bool)>,
}

fn lines(values: &[&str]) -> Lines {
    content::java_plugin::lines(values)
}

fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `getExpression(master)`.
fn expression(master: Option<Master>) -> F {
    if master == Some(Master::CHAELDAR) {
        F::OldNormal
    } else {
        F::HalfGuilty
    }
}

/// `interpreter.sendDialogues(npcId, expression, messages...)`.
fn send<H: d::Host>(
    host: &mut H,
    this: &Plugin<H>,
    npc: i32,
    e: F,
    messages: &Lines,
) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogues(host, npc, F::or_unset(Some(e)), false, messages)?;
    Ok(())
}

fn npc_of(master: Option<Master>) -> Result<i32> {
    Ok(master.ok_or(Error::Null)?.row().npc)
}

/// `interpreter.sendDialogues(master.getNpc(), getExpression(master), ...)`.
fn says<H: d::Host>(
    host: &mut H,
    this: &Plugin<H>,
    master: Option<Master>,
    messages: &[&str],
) -> Result<()> {
    let npc = npc_of(master)?;
    send(host, this, npc, expression(master), &lines(messages))
}

fn player<H: d::Host>(host: &mut H, this: &Plugin<H>, messages: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(messages))?;
    Ok(())
}

fn npc<H: d::Host>(host: &mut H, this: &Plugin<H>, messages: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(messages))?;
    Ok(())
}

fn options<H: d::Host>(host: &mut H, this: &Plugin<H>, options: &[&str]) -> Result<()> {
    this.options(host, &lines(options))?;
    Ok(())
}

fn quest_stage<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p = player_of(this)?;
    host.slayer_master_quest(&p, QuestCall::Stage)?
        .ok_or(Error::Null)
}

impl SlayerMasterDialogue {
    fn master(&self) -> Option<Master> {
        self.fields.lock().unwrap().0
    }

    /// `sendDiaryDialogue()`.
    fn send_diary<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        self.fields.lock().unwrap().1 = true;
        let p = player_of(this)?;
        if host.varrock_diary(&p, DiaryCall::CanClaim)? {
            let l = [
                "I've completed all the hard tasks in my Varrock",
                "Achievement Diary and, let me tell you, it wasn't an",
                "easy job.",
            ];
            player(host, this, &l)?;
            this.set_stage(440);
            return Ok(());
        }
        let p = player_of(this)?;
        if host.varrock_diary(&p, DiaryCall::CanReplace)? {
            player(host, this, &["I've seemed to have lost my armour..."])?;
            this.set_stage(460);
            return Ok(());
        }
        let o = [
            "What is the Achievement Diary?",
            "What are the rewards?",
            "How do I claim the rewards?",
            "See you later.",
        ];
        options(host, this, &o)?;
        this.set_stage(0);
        Ok(())
    }

    /// `handle` while `isDiary`.
    fn diary<H: content::Host>(&self, host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        let stage = this.stage();
        let next = |n: i32| this.set_stage(n);
        match stage {
            999 | 50 => this.end(host)?,
            -1 => {
                let o = [
                    "What is the Achievement Diary?",
                    "What are the rewards?",
                    "How do I claim the rewards?",
                    "See you later.",
                ];
                options(host, this, &o)?;
                next(stage.wrapping_add(1));
            }
            0 => match button {
                1 => {
                    player(host, this, &["What is the Achievement Diary?"])?;
                    next(410);
                }
                2 => {
                    player(host, this, &["What are the rewards?"])?;
                    next(420);
                }
                3 => {
                    player(host, this, &["How do I claim the rewards?"])?;
                    next(430);
                }
                4 => {
                    player(host, this, &["See you later."])?;
                    next(999);
                }
                _ => {}
            },
            440 => {
                let l = [
                    "I can imagine! I expect you'll be wanting a reward for",
                    "your hard efforts, eh?",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            441 => {
                player(host, this, &["Yes, please."])?;
                next(stage + 1);
            }
            442 => {
                let p = player_of(this)?;
                host.varrock_diary(&p, DiaryCall::GrantReplacement)?;
                let l = [
                    "I'm happy to say that you've done well, so I will reward",
                    "you suitably for your work.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            443 => {
                player(host, this, &["Great! Thanks."])?;
                next(stage + 1);
            }
            444 => {
                let l = [
                    "Vannaka takes the Varrock armour and carves some symbols into it.",
                    "He waves his hands over the symbols and the armour appears to glow",
                    "brilliantly.",
                ];
                this.send_dialogue(host, Some(&lines(&l)))?;
                next(stage + 1);
            }
            450 => {
                let p = player_of(this)?;
                host.varrock_diary(&p, DiaryCall::GrantReplacement)?;
                npc(host, this, &["You better be more careful this time."])?;
                next(41);
            }
            410 => {
                let l = [
                    "It's a diary that helps you keep track of particular",
                    "achievements. Here in Varrock it can help you",
                    "discover some quite useful things. Eventually, with",
                    "enough exploration, the people of Varrock will reward",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            411 => {
                npc(host, this, &["you."])?;
                next(stage + 1);
            }
            412 => {
                let l = [
                    "You can see what tasks you have listed by clicking on",
                    "the green button in the Quest List.",
                ];
                npc(host, this, &l)?;
                next(41);
            }
            420 => {
                let l = [
                    "Well, there's three different levels of Varrock Armour,",
                    "which match up with the three levels of difficulty. Each",
                    "has the same rewards as the previous level, and an",
                    "additional one too... but I won't spoil your surprise.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            421 => {
                let l = [
                    "Rest assured, the people of Varrock are happy to see",
                    "you visiting the land.",
                ];
                npc(host, this, &l)?;
                next(41);
            }
            430 => {
                let l = [
                    "Just complete the tasks so they're all ticked off, then",
                    "you can claim your reward. Most of them are",
                    "straightforward; you might find some require quests to",
                    "be started, if not finished.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            431 => {
                let l = [
                    "To claim the different Varrock Armour, speak to Vannaka",
                    "Rat Burgis, and myself.",
                ];
                npc(host, this, &l)?;
                next(41);
            }
            _ => {}
        }
        Ok(())
    }

    /// The four options after the greeting of a player who has started.
    fn assignment_options<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        fourth: Option<&str>,
    ) -> Result<()> {
        let mut o = vec![
            "I need another assignment.",
            "Do you have anything for trade?",
            "Er...nothing...",
        ];
        o.extend(fourth);
        options(host, this, &o)
    }

    /// Stage 701: another assignment.
    fn assign<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        master: Option<Master>,
    ) -> Result<()> {
        let p = player_of(this)?;
        if !host.master_has_requirements(&p, master.ok_or(Error::Null)?)? {
            let l = ["Sorry, but you're not strong enough to be taught by", "me."];
            says(host, this, master, &l)?;
            this.set_stage(999);
            return Ok(());
        }
        let p = player_of(this)?;
        let has_task = host.slayer_has_task(&p)?;
        let reroll = has_task && master == Some(Master::TURAEL) && {
            let p = player_of(this)?;
            !host.master_has_same_task(&p, Master::TURAEL)?
        };
        if !has_task || reroll {
            let p = player_of(this)?;
            host.slayer_generate(&p, master.ok_or(Error::Null)?)?;
            let npc = npc_of(master)?;
            let p = player_of(this)?;
            let amount = host.slayer_amount(&p)?;
            let p = player_of(this)?;
            let name = host.slayer_task_name(&p)?;
            let second = format!(
                "{amount} {}.",
                crate::world::slayer::manager::pluralise(&name)
            );
            let l = lines(&[
                "Excellent, you're doing great. Your new task is to kill",
                &second,
            ]);
            send(host, this, npc, expression(master), &l)?;
            this.set_stage(844);
            return Ok(());
        }
        let l = [
            "You're still hunting something. Come back when you've",
            "finished your task.",
        ];
        says(host, this, master, &l)?;
        this.set_stage(d::END_DIALOGUE);
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for SlayerMasterDialogue {
    fn class_name(&self) -> &str {
        "SlayerMasterDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SlayerMasterDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        let first = args.first().ok_or(Error::Index)?;
        if let Arg::Npc(npc) = first {
            this.set_npc(Some(npc.clone()));
        }
        let id = match first {
            Arg::Npc(npc) => host.npc_id(npc)?,
            Arg::Int(v) => *v,
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        };
        let master = Master::for_id(id);
        self.fields.lock().unwrap().0 = master;
        // quest = player.getQuestRepository().getQuest(...): asked at each use.
        player_of(this)?;
        if master == Some(Master::DURADEL) {
            let p = player_of(this)?;
            if tutors::Host::static_level(host, &p, SLAYER)? == 99 {
                options(host, this, &["Ask about Skillcape", "Something else"])?;
                this.set_stage(900);
                return Ok(true);
            }
        }
        says(
            host,
            this,
            master,
            &["'Ello, and what are you after, then?"],
        )?;
        this.set_stage(if master == Some(Master::VANNAKA) {
            -1
        } else {
            0
        });
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        if self.fields.lock().unwrap().1 {
            self.diary(host, this, button)?;
            return Ok(true);
        }
        let master = self.master();
        let stage = this.stage();
        let next = |n: i32| this.set_stage(n);
        match stage {
            999 => this.end(host)?,
            -1 => {
                let p = player_of(this)?;
                let diary = Some("I have a question about my Achievement Diary.");
                if !host.slayer_has_started(&p)? {
                    let o = [
                        "Who are you?",
                        "Do you have anything for trade?",
                        "Er...nothing...",
                        "I have a question about my Achievement Diary.",
                    ];
                    options(host, this, &o)?;
                    next(1);
                } else {
                    self.assignment_options(host, this, diary)?;
                    next(690);
                }
            }
            0 => {
                if master == Some(Master::TURAEL) {
                    if quest_stage(host, this)? == 30 {
                        self.assignment_options(host, this, Some("I'm here about a quest."))?;
                        next(700);
                        return Ok(true);
                    } else if quest_stage(host, this)? == 31 {
                        let fourth = Some("Hello, I'm here about those trees again.");
                        self.assignment_options(host, this, fourth)?;
                        next(700);
                        return Ok(true);
                    }
                }
                let p = player_of(this)?;
                if !host.slayer_has_started(&p)? {
                    options(
                        host,
                        this,
                        &[
                            "Who are you?",
                            "Do you have anything for trade?",
                            "Er...nothing...",
                        ],
                    )?;
                    next(1);
                } else {
                    self.assignment_options(host, this, None)?;
                    next(700);
                }
            }
            1 => match button {
                1 => {
                    player(host, this, &["Who are you?"])?;
                    next(10);
                }
                2 => {
                    player(host, this, &["Do you have anything for trade?"])?;
                    next(20);
                }
                3 => {
                    player(host, this, &["Er...nothing..."])?;
                    next(999);
                }
                4 => {
                    player(
                        host,
                        this,
                        &["I have a question about my Achievement Diary."],
                    )?;
                    next(691);
                }
                _ => {}
            },
            10 => {
                let npc = npc_of(master)?;
                let e = expression(master);
                let turael = npc_of(master)? == 8273;
                let first = if turael {
                    "I'm the lowest level Slayer Master available."
                } else {
                    "I'm one of the elite Slayer Masters."
                };
                let second = if npc_of(master)? == 8273 {
                    "The other Slayer Masters are spread around the world."
                } else {
                    "I can teach you about the ways of the Slayer."
                };
                send(host, this, npc, e, &lines(&[first, second]))?;
                next(11);
            }
            11 => {
                options(host, this, &["What's a Slayer?", "Never heard of you..."])?;
                next(12);
            }
            12 => match button {
                1 => {
                    player(host, this, &["What's a Slayer?"])?;
                    next(100);
                }
                2 => {
                    player(host, this, &["Never heard of you..."])?;
                    next(2000);
                }
                _ => {}
            },
            20 => {
                says(
                    host,
                    this,
                    master,
                    &["I have a wide selection of Slayer equipment; take a look!"],
                )?;
                next(21);
            }
            21 => {
                this.end(host)?;
                if let Some(npc) = this.npc() {
                    let p = player_of(this)?;
                    host.open_shop(&npc, &p)?;
                }
            }
            100 => {
                says(
                    host,
                    this,
                    master,
                    &["Oh dear, what do they teach you in school?"],
                )?;
                next(101);
            }
            101 => {
                player(host, this, &["Well....er..."])?;
                next(102);
            }
            102 => {
                let l = [
                    "I suppose I'll have to educate you, then. A Slayer is",
                    "someone who is trained to fight specific creatures. They",
                    "know those creatures' every weakenss and strength. As",
                    "you can guess, it makes killing those creatures a lot",
                ];
                says(host, this, master, &l)?;
                next(103);
            }
            103 => {
                says(host, this, master, &["easier."])?;
                next(104);
            }
            104 => {
                options(
                    host,
                    this,
                    &["Wow, can you teach me?", "Sounds useless to me."],
                )?;
                next(105);
            }
            105 => match button {
                1 => {
                    player(host, this, &["Wow, can you teach me?"])?;
                    next(500);
                }
                2 => {
                    player(host, this, &["Sounds useless to me."])?;
                    next(1000);
                }
                _ => {}
            },
            500 => {
                says(host, this, master, &["Hmmm, well, I'm not so sure..."])?;
                next(501);
            }
            501 => {
                player(host, this, &["Pleeeaasssse! I'll be your best friend!"])?;
                next(502);
            }
            502 => {
                let p = player_of(this)?;
                if !host.master_has_requirements(&p, master.ok_or(Error::Null)?)? {
                    let l = ["Sorry, but you're not strong enough to be taught by", "me."];
                    says(host, this, master, &l)?;
                    next(999);
                    return Ok(true);
                }
                let l = [
                    "Oh, okay then; you twisted my arm. You'll have to",
                    "train against specific groups of creatures.",
                ];
                says(host, this, master, &l)?;
                next(503);
            }
            503 => {
                player(host, this, &["Okay then, what's first?"])?;
                next(504);
            }
            504 => {
                let p = player_of(this)?;
                if tutors::Host::free_slots(host, &p, Container::Inventory)? != 0 {
                    let p = player_of(this)?;
                    let gem = tutors::Host::constant_item(host, GEM, 1)?;
                    tutors::Host::add_item(host, &p, Container::Inventory, &gem)?;
                    let p = player_of(this)?;
                    host.slayer_generate(&p, master.ok_or(Error::Null)?)?;
                    let npc = npc_of(master)?;
                    let e = expression(master);
                    let p = player_of(this)?;
                    let name = host.slayer_task_name(&p)?;
                    let first = format!(
                        "We'll start you off hunting {}, you'll need to",
                        crate::world::slayer::manager::pluralise(&name)
                    );
                    let p = player_of(this)?;
                    let second = format!("kill {} of them.", host.slayer_amount(&p)?);
                    send(host, this, npc, e, &lines(&[&first, &second]))?;
                    next(510);
                } else {
                    let p = player_of(this)?;
                    if tutors::Host::free_slots(host, &p, Container::Inventory)? == 0 {
                        player(host, this, &["Sorry, I don't have enough inventory space."])?;
                        next(999);
                    }
                }
            }
            510 => {
                let l = [
                    "You'll also need this enchanted gem. It allows Slayer",
                    "Masters like myself to contact you and update you on",
                    "your progress. Don't worry if you lose it; you can buy",
                    "another from any Slayer Master.",
                ];
                says(host, this, master, &l)?;
                next(511);
            }
            511 => {
                player(host, this, &["Okay, great!"])?;
                next(999);
            }
            1000 => {
                says(host, this, master, &["That's what you think.."])?;
                next(999);
            }
            2000 => {
                says(
                    host,
                    this,
                    master,
                    &["I am one of the greatest Slayer masters!"],
                )?;
                next(999);
            }
            690 | 700 => match button {
                1 => {
                    player(host, this, &["I need another assignment."])?;
                    next(701);
                }
                2 => {
                    player(host, this, &["Do you have anything for trade?"])?;
                    next(20);
                }
                3 => {
                    player(host, this, &["Er...nothing..."])?;
                    next(30);
                }
                4 if stage == 690 => {
                    player(
                        host,
                        this,
                        &["I have a question about my Achievement Diary."],
                    )?;
                    next(691);
                }
                4 => {
                    if quest_stage(host, this)? == 30 {
                        let l = [
                            "I'm here about a quest. Ava said she saw you hanging",
                            "around the moving trees near Draynor Manor.",
                        ];
                        player(host, this, &l)?;
                        next(8000);
                    } else if quest_stage(host, this)? == 31 {
                        player(host, this, &["Hello, I'm here about those trees again."])?;
                        next(8006);
                    }
                }
                _ => {}
            },
            691 => self.send_diary(host, this)?,
            8000 => {
                let l = [
                    "Ahh, you came to the right man, odd things, those trees.",
                    "What is it you are needing exactly?",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            8001 => {
                let l = [
                    "I think I need some of the wood from them, but my",
                    "axe just bounced off the trunk.",
                ];
                player(host, this, &l)?;
                next(stage + 1);
            }
            8002 => {
                let l = [
                    "Sounds like you need a blessed axe. No one really",
                    "makes them, though these days.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            8003 => {
                let l = [
                    "If you can give me a mithril axe and a holy symbol of",
                    "Saradomin I can let you have my axe. I'll make myself",
                    "a new one when no one is pestering me for Slayer",
                    "tasks.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            8004 => {
                let l = [
                    "Okay, so I'll see whether I can spare an axe and a",
                    "symbol. Thanks.",
                ];
                player(host, this, &l)?;
                next(stage + 1);
            }
            8005 => {
                let p = player_of(this)?;
                host.slayer_master_quest(&p, QuestCall::SetStage(31))?
                    .ok_or(Error::Null)?;
                this.end(host)?;
            }
            8006 => {
                let p = player_of(this)?;
                let axe = host.new_item(BLESSED_AXE)?;
                if host.player_has_item(&p, &axe)? {
                    npc(host, this, &["You already have an axe."])?;
                    next(999);
                    return Ok(true);
                }
                let l = [
                    "I can make an axe for you now, if you wish.",
                    "Remember, it will be no use for normal wooducutting",
                    "after I have added the silver edge.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            8007 => {
                player(host, this, &["I'd love one, thanks."])?;
                next(stage + 1);
            }
            8008 => {
                let p = player_of(this)?;
                let axe = tutors::Host::constant_item(host, MITHRIL_AXE, 1)?;
                if !tutors::Host::contains_item(host, &p, Container::Inventory, &axe)? {
                    let l = [
                        "You'll need to hand over both a mithril axe and a holy",
                        "symbol of Saradomin. You don't have an axe in your",
                        "pack, so I'm not able to help.",
                    ];
                    npc(host, this, &l)?;
                    next(999);
                    return Ok(true);
                }
                let p = player_of(this)?;
                let symbol = tutors::Host::constant_item(host, HOLY_SYMBOL, 1)?;
                if !tutors::Host::contains_item(host, &p, Container::Inventory, &symbol)? {
                    let l = [
                        "You'll need to hand over both a mithril axe and a holy",
                        "symbol of Saradomin. You don't have a holy symbol in",
                        "your pack, so I'm not able to help.",
                    ];
                    npc(host, this, &l)?;
                    next(999);
                    return Ok(true);
                }
                let p = player_of(this)?;
                if host.inventory_remove_all(&p, &[axe, symbol])? {
                    let p = player_of(this)?;
                    let blessed = host.new_item(BLESSED_AXE)?;
                    tutors::Host::add_item(host, &p, Container::Inventory, &blessed)?;
                    npc(host, this, &["Here's a new axe; may it serve you well."])?;
                    next(999);
                }
            }
            701 => self.assign(host, this, master)?,
            844 => {
                options(host, this, &["Got any tips for me?", "Okay, great!"])?;
                next(stage + 1);
            }
            845 => match button {
                1 => {
                    let npc = npc_of(master)?;
                    let e = expression(master);
                    let p = player_of(this)?;
                    let tip = host.slayer_tip(&p)?;
                    let tip: Vec<&str> = tip.iter().map(String::as_str).collect();
                    send(host, this, npc, e, &lines(&tip))?;
                    next(860);
                }
                2 => {
                    player(host, this, &["Okay, great!"])?;
                    next(999);
                }
                _ => {}
            },
            860 => {
                player(host, this, &["Great, thanks!"])?;
                next(999);
            }
            900 => match button {
                1 => {
                    player(host, this, &["Can I buy a Skillcape of Slayer?"])?;
                    next(901);
                }
                2 => {
                    let npc = npc_of(master)?;
                    send(
                        host,
                        this,
                        npc,
                        F::HalfGuilty,
                        &lines(&["'Ello, and what are you after, then?"]),
                    )?;
                    next(0);
                }
                _ => {}
            },
            901 => {
                let l = lines(&["Certainly! Right when you give me 99000 coins."]);
                send(host, this, Master::DURADEL.row().npc, F::HalfGuilty, &l)?;
                next(902);
            }
            902 => {
                options(host, this, &["Okay, here you go.", "No, thanks."])?;
                next(903);
            }
            903 => match button {
                1 => {
                    player(host, this, &["Okay, here you go."])?;
                    next(904);
                }
                2 => this.end(host)?,
                _ => {}
            },
            904 => {
                let p = player_of(this)?;
                if tutors::Host::skillcape_purchase(host, &p, SLAYER)? {
                    let l = lines(&["There you go! Enjoy."]);
                    send(host, this, Master::DURADEL.row().npc, F::HalfGuilty, &l)?;
                }
                next(999);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
