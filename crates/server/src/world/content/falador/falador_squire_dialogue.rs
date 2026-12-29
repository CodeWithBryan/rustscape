//! `FaladorSquireDialogue` (content/region/asgarnia/falador/dialogue/FaladorSquireDialogue.java).
//! The squire (606) in Falador Castle's courtyard: "Chat" walks The Knight's
//! Sword (the lost sword: Reldo named at stage 0, `setStage(10)` and the tab;
//! the progress at 10 to 50, the portrait asked for at 40: stage 50; the
//! blurite sword handed in at 60: `quest.finish`), "Talk about the Falador
//! Achievement Diary" the hard diary's (level 2) questions and rewards.
//!
//! Checked against fixtures/falador-squire-dialogue
//! (oracle/falador-squire-dialogue), which compiles the class with
//! TheKnightsSword under the quest kit's overlay; docs/the-knights-sword.md
//! has the scope. Quest calls are Rune Mysteries' shared service; the diary
//! statics are Redbeard Frank's (`redbeard_frank_dialogue::Host`, whose
//! `flagRewarded` and `grantReplacement` refuse live).
use super::the_knights_sword::{BLURITE_SWORD, PORTRAIT, THE_KNIGHTS_SWORD};
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        portsarim::redbeard_frank_dialogue::{DiaryCall, Host as Diary},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};
use std::sync::atomic::{AtomicBool, Ordering};

/// `getIds()`: the squire.
pub const SQUIRE: i32 = 606;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.falador.dialogue.FaladorSquireDialogue",
    topic: "falador-squire-dialogue",
    live: true,
};

/// The field `level`: never written, so 2.
const LEVEL: i32 = 2;

/// `FaladorSquireDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FaladorSquireDialogue::default())
}

/// `FaladorSquireDialogue`: its instance fields.
#[derive(Default)]
pub struct FaladorSquireDialogue {
    /// `useDiaryDialogueTree`.
    diary_tree: AtomicBool,
    /// `replacementReward`.
    replacement: AtomicBool,
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    quest_value(host, &me(this)?, THE_KNIGHTS_SWORD, call)
}
fn diary<H: content::Host>(host: &mut H, this: &Plugin<H>, call: DiaryCall) -> Result<bool> {
    Diary::frank_falador_diary(host, &me(this)?, call, LEVEL)
}
fn body<H: content::Host>(this: &Plugin<H>) -> Result<&FaladorSquireDialogue> {
    this.body::<FaladorSquireDialogue>().ok_or(Error::Null)
}
/// The static `BLURITE_SWORD` (`new Item(667)`).
fn sword<H: content::Host>(host: &mut H) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, BLURITE_SWORD, 1)
}

/// The shield's tower stage text (stages 150 and 203).
const TOWER: [&str; 4] = [
    "This is the final stage of the Falador shield: a tower",
    "shield. It grants you all the benefits fo the buckler",
    "and kiteshield did, full Prayer restore, and access to",
    "some interesting new seeds that my friend Wyson has",
];
const RESTORE: [&str; 2] = [
    "As before, Prayer restore can only be used once per",
    "day, but this time it restores all of your Prayer points!",
];
const SEEDS: [&str; 4] = [
    "The new seeds I mentioned were discovered by Wyson,",
    "who can be found in Falador Park. He'll give you some",
    "new seeds in return for the skin of the giant mole",
    "beneath Falador Park..",
];
const WIELD: [&str; 2] = [
    "He'll only offer them to you if you're wielding the",
    "Falador shield, though.",
];
const COMBAT: [&str; 2] = [
    "As well as all these features, the shield is pretty handy",
    "in combat, and gives you a big Prayer boost.",
];

impl<H: content::Host> PluginBody<H> for FaladorSquireDialogue {
    fn class_name(&self) -> &str {
        "FaladorSquireDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SQUIRE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FaladorSquireDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        // `quest = getQuest(...)`: a null quest fails only at a read.
        content::lumbridge::rune_mysteries::Host::rune_quest(
            host,
            &me(this)?,
            THE_KNIGHTS_SWORD,
            QuestCall::Get,
        )?;
        let talk = ["Chat", "Talk about the Falador Achievement Diary"];
        content::java_plugin::options(host, this, "What do you want to do?", &talk)?;
        this.set_stage(-1);
        let replace = diary(host, this, DiaryCall::CanReplace)?;
        body(this)?.replacement.store(replace, Ordering::Relaxed);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let b = body(this)?;
        if b.diary_tree.load(Ordering::Relaxed) || (this.stage() == -1 && button == 2) {
            b.diary_tree.store(true, Ordering::Relaxed);
            return diary_tree(host, this, button, b.replacement.load(Ordering::Relaxed));
        }
        chat(host, this, button)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The Achievement Diary branch.
fn diary_tree<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    button: i32,
    replace: bool,
) -> Result<bool> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        -1 => {
            if replace {
                player(host, this, &["I seem to have lost my Falador shield..."])?;
                to(80);
            } else {
                npc(
                    host,
                    this,
                    &["How are you getting on with the Achievement Diary?"],
                )?;
                to(90);
            }
        }
        80 => {
            diary(host, this, DiaryCall::GrantReplacement)?;
            npc(
                host,
                this,
                &["Here's your replacement. Please be more careful."],
            )?;
            to(999);
        }
        90 => {
            options(
                host,
                this,
                &[
                    "I've come for my reward.",
                    "I'm doing good.",
                    "I have a question.",
                ],
            )?;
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
        106 | 107 => {
            // 107 has the shield's reminder first; 106's buttons are 107's shifted by one.
            let pick = match this.stage() {
                106 if (1..=4).contains(&button) => button + 1,
                106 => 0,
                _ => button,
            };
            match pick {
                1 => {
                    player(
                        host,
                        this,
                        &["Can you remind me what my Falador shield does, please?"],
                    )?;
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
            }
        }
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
                "speak to Redbeard the Pirate in Port Sarim, The Chemist",
                "in Rimmington, or myself.",
            ];
            npc(host, this, &l)?;
            to(105);
        }
        150 => {
            npc(host, this, &TOWER)?;
            to(151);
        }
        151 => {
            npc(host, this, &["found."])?;
            to(152);
        }
        152 => {
            npc(host, this, &RESTORE)?;
            to(153);
        }
        153 => {
            npc(host, this, &SEEDS)?;
            to(154);
        }
        154 => {
            npc(host, this, &WIELD)?;
            to(155);
        }
        155 => {
            npc(host, this, &COMBAT)?;
            to(105);
        }
        200 => {
            if diary(host, this, DiaryCall::HasClaimed)? {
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
        203 => {
            npc(host, this, &TOWER)?;
            diary(host, this, DiaryCall::FlagRewarded)?;
            to(204);
        }
        204 => {
            npc(host, this, &["found."])?;
            to(205);
        }
        205 => {
            npc(host, this, &RESTORE)?;
            to(206);
        }
        206 => {
            npc(host, this, &SEEDS)?;
            to(207);
        }
        207 => {
            npc(host, this, &WIELD)?;
            to(208);
        }
        208 => {
            npc(host, this, &COMBAT)?;
            to(209);
        }
        209 => {
            content::java_plugin::player(host, this, Some(F::Amazed), &lines(&["Wow, thanks!"]))?;
            to(210);
        }
        210 => {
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
        999 => this.end(host)?,
        _ => {}
    }
    Ok(true)
}

/// The "Chat" branch, by The Knight's Sword's stage.
fn chat<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<bool> {
    let to = |stage: i32| this.set_stage(stage);
    let p = me(this)?;
    const HOW: &str = "So how are you doing getting a sword?";
    match quest(host, this, QuestCall::Stage)? {
        100 => match this.stage() {
            -1 => {
                let l = [
                    "Hello friend! Many thanks for all of your help! Vyvin",
                    "never even realised it was a different sword, and I still",
                    "have my job!",
                ];
                npc(host, this, &l)?;
                to(0);
            }
            0 => this.end(host)?,
            _ => {}
        },
        60 => match this.stage() {
            -1 => {
                npc(host, this, &[HOW])?;
                to(0);
            }
            0 => {
                let s = sword(host)?;
                if !content::Services::container_contains_item(host, &p, Container::Inventory, &s)?
                {
                    let l = [
                        "I've found a dwarf who will make the sword, I've just",
                        "got to find the materials for it now!",
                    ];
                    player(host, this, &l)?;
                    to(1);
                } else {
                    player(host, this, &["I have retrieved your sword for you."])?;
                    to(2);
                }
            }
            1 => this.end(host)?,
            2 => {
                let l = [
                    "Thank you, thank you, thank you! I was seriously",
                    "worried I would have to own up to Sir Vyvin!",
                ];
                npc(host, this, &l)?;
                to(3);
            }
            3 => {
                let l = lines(&["You give the sword to the squire."]);
                this.interpreter()
                    .ok_or(Error::Null)?
                    .send_dialogue(host, Some(&l))?;
                to(4);
            }
            4 => {
                let s = sword(host)?;
                if content::Services::container_remove(host, &p, Container::Inventory, &s)? {
                    quest(host, this, QuestCall::Finish)?;
                    this.end(host)?;
                }
            }
            _ => {}
        },
        50 => match this.stage() {
            -1 => {
                npc(host, this, &[HOW])?;
                to(0);
            }
            0 => {
                if content::Services::container_contains(
                    host,
                    &p,
                    Container::Inventory,
                    PORTRAIT,
                    1,
                )? {
                    player(
                        host,
                        this,
                        &["I have the picture, I'll just take it to the dwarf now!"],
                    )?;
                    to(3);
                } else {
                    player(host, this, &["I didn't get the picture yet..."])?;
                    to(1);
                }
            }
            1 => {
                let l = [
                    "Please try and get it quickly... I am scared Sir Vyvin",
                    "will find out!",
                ];
                npc(host, this, &l)?;
                to(2);
            }
            2 => this.end(host)?,
            3 => {
                npc(host, this, &["Please hurry!"])?;
                to(2);
            }
            _ => {}
        },
        40 => match this.stage() {
            -1 => {
                npc(host, this, &[HOW])?;
                to(0);
            }
            0 => {
                let l = [
                    "I have found an Imcando dwarf but he needs a picture",
                    "of the sword before he can make it.",
                ];
                player(host, this, &l)?;
                to(1);
            }
            1 => {
                let l = [
                    "A picture eh? Hmmm.... The only one I can think of is",
                    "in a small portrait of Sir Vyvin's father... Sir Vyvin",
                    "keeps it in a cupboard in his room I think.",
                ];
                npc(host, this, &l)?;
                to(2);
            }
            2 => {
                player(host, this, &["Ok, I'll try to get that then."])?;
                to(3);
            }
            3 => {
                let l = [
                    "Please don't let him catch you! He MUSTN'T know",
                    "what happened!",
                ];
                npc(host, this, &l)?;
                to(4);
            }
            4 => {
                quest(host, this, QuestCall::SetStage(50))?;
                this.end(host)?;
            }
            _ => {}
        },
        30 => match this.stage() {
            -1 => {
                npc(host, this, &[HOW])?;
                to(0);
            }
            0 => {
                let l = [
                    "I have found an Imcando Dwarf named Thurgo!",
                    "I have given him Redberry pie, I hope he will",
                    "help me now.",
                ];
                player(host, this, &l)?;
                to(1);
            }
            1 => this.end(host)?,
            _ => {}
        },
        20 | 10 => match this.stage() {
            -1 => {
                npc(host, this, &[HOW])?;
                to(0);
            }
            0 => {
                player(
                    host,
                    this,
                    &["I'm still looking for Imcando dwarves to help me..."],
                )?;
                to(1);
            }
            1 => {
                let l = [
                    "Please try and find them quickly... I am scared Sir",
                    "Vyvin will find out!",
                ];
                npc(host, this, &l)?;
                to(2);
            }
            2 | 166 => this.end(host)?,
            _ => {}
        },
        0 => stage_zero(host, this, button)?,
        _ => {}
    }
    Ok(true)
}

/// The "Chat" branch before the quest.
fn stage_zero<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        -1 => {
            npc(host, this, &["Hello. I am the squire to Sir Vyvin."])?;
            this.increment();
        }
        0 => {
            let l = [
                "And how is life as a squire?",
                "Wouldn't you prefer to be a squire for me?",
            ];
            options(host, this, &l)?;
            to(1);
        }
        1 => match button {
            1 => {
                player(host, this, &["And how is life as a squire?"])?;
                to(10);
            }
            2 => {
                player(host, this, &["Wouldn't you prefer to be a squire for me?"])?;
                to(20);
            }
            _ => {}
        },
        10 => {
            let l = [
                "Well, Sir Vyvin is a good guy to work for, however,",
                "I'm in a spot of trouble today. I've gone and lost Sir",
                "Vyvin's sword!",
            ];
            npc(host, this, &l)?;
            to(11);
        }
        11 => {
            let l = [
                "Do you know where you lost it?",
                "I can make a new sword if you like...",
                "Is he angry?",
            ];
            options(host, this, &l)?;
            to(12);
        }
        12 => match button {
            1 => {
                player(host, this, &["Do you know where you lost it?"])?;
                to(100);
            }
            2 => {
                player(host, this, &["I can make a new sword if you like..."])?;
                to(120);
            }
            3 => {
                player(host, this, &["Is he angry?"])?;
                to(130);
            }
            _ => {}
        },
        20 => {
            npc(host, this, &["No, sorry, I'm loyal to Sir Vyvin."])?;
            to(999);
        }
        100 => {
            npc(
                host,
                this,
                &[
                    "Well now, if I knew THAT it wouldn't be lost, now",
                    "would it?",
                ],
            )?;
            to(999);
        }
        120 => {
            let l = [
                "Thanks for the offer. I'd be surprised if you could",
                "though.",
            ];
            npc(host, this, &l)?;
            to(121);
        }
        121 => {
            let l = [
                "The thing is, this sword is a family heirloom. It has been",
                "passed down through Vyvin's family for five",
                "generations! It was originally made by the Imcando",
                "dwarves, who were",
            ];
            npc(host, this, &l)?;
            to(122);
        }
        122 => {
            let l = [
                "a particularly skilled tribe of dwarven smiths. I doubt",
                "anyone could make it in the style they do.",
            ];
            npc(host, this, &l)?;
            to(123);
        }
        123 => {
            let l = [
                "So would these dwarves make another one?",
                "Well I hope you find it soon.",
            ];
            options(host, this, &l)?;
            to(134);
        }
        134 => match button {
            1 => {
                player(host, this, &["So would these dwarves make another one?"])?;
                to(160);
            }
            2 => {
                player(host, this, &["Well I hope you find it soon."])?;
                to(170);
            }
            _ => {}
        },
        160 => {
            // `GameWorld.getSettings().getName()`: no settings fail the call.
            let name = content::Services::settings_name(host)?.ok_or(Error::Null)?;
            let mut last = d::text("research on the races of ");
            last.extend(name);
            last.extend(d::text("."));
            let l = d::Lines::new(vec![
                Some(d::text("I'm not a hundred percent sure the Imcando tribe")),
                Some(d::text("exists anymore. I should think Reldo, the palace")),
                Some(d::text(
                    "librarian in Varrock, will know; he has done a lot of",
                )),
                Some(last),
            ]);
            this.npc_lines(host, &l)?;
            to(161);
        }
        161 => {
            let l = [
                "I don't suppose you could try and track down the",
                "Imcando dwarves for me? I've got so much work to",
                "do...",
            ];
            npc(host, this, &l)?;
            to(162);
        }
        162 => {
            let l = [
                "Ok, I'll give it a go.",
                "No, I've got lots of mining work to do.",
            ];
            options(host, this, &l)?;
            to(163);
        }
        163 => match button {
            1 => {
                player(host, this, &["Ok, I'll give it a go."])?;
                to(165);
            }
            2 => {
                player(host, this, &["No, I've got lots of mining work to do."])?;
                to(164);
            }
            _ => {}
        },
        164 => {
            npc(host, this, &["Oh man... I'm in such trouble..."])?;
            to(999);
        }
        165 => {
            let l = [
                "Thank you very much! As I say, the best place to start",
                "should be with Reldo...",
            ];
            npc(host, this, &l)?;
            to(999);
            quest(host, this, QuestCall::SetStage(10))?;
            quest(host, this, QuestCall::SyncTab)?;
        }
        170 => {
            let l = [
                "Yes, me too. I'm not looking forward to telling Vyvin",
                "I've lost it. He's going to want it for the parade next",
                "week as well.",
            ];
            npc(host, this, &l)?;
            to(999);
        }
        130 => {
            let l = [
                "He doesn't know yet. I was hoping I could think of",
                "something to do before he does find out, But I find",
                "myself at a loss.",
            ];
            npc(host, this, &l)?;
            to(999);
        }
        999 => this.end(host)?,
        _ => {}
    }
    Ok(())
}
