//! `KatrineDialogue` (content/region/misthalin/varrock/quest/shieldofarrav/KatrineDialogue.java).
//! Katrine (642), the Black Arm Gang's leader: the crossbow mission given at
//! Shield of Arrav stages 50 and 60 (`setStage(60)`, `blackarm-mission`), the
//! two Phoenix crossbows taken (`setStage(70)`, `black-arm-gang`), a spit for
//! a Phoenix member and a nod for a member from 70 on, and her small talk.
//! Defined by ShieldofArrav's `newInstance`.
//!
//! Checked against fixtures/katrine-dialogue (oracle/katrine-dialogue);
//! docs/shield-of-arrav.md has the scope. Every call is a shared service
//! ([`super::arrav`]). At stage 100 a Black Arm member with Heroes' Quest
//! under way is handed to Heroes' Quest's KatrineDialogueFile
//! ([`crate::world::content::burthorpe::heroes_gang_files`]).
// The matches mirror the original's switch cases: a guard would fall through to the default arm.
#![allow(clippy::collapsible_match)]
use super::arrav::{self as a, npc, options, say};
use super::shield_of_arrav::{BLACK_ARM_GANG, BLACKARM_MISSION, PHOENIX_CROSSBOW};
use crate::world::{
    content::{self, lumbridge::rune_mysteries::QuestCall},
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Katrine.
pub const KATRINE: i32 = 642;
/// `CROSSBOWS`: `new Item(767, 2)`.
pub const CROSSBOWS: i32 = 2;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.KatrineDialogue",
    topic: "katrine-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::shield_of_arrav::CLASS;

/// `KatrineDialogue`, the registered prototype (ClassScanner: `KatrineDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(KatrineDialogue)
}

/// `KatrineDialogue`.
pub struct KatrineDialogue;

impl KatrineDialogue {
    /// Stage 60 with `stage >= 200`: the crossbows.
    fn crossbows<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
        match this.stage() {
            200 => {
                if !a::holds(host, p, PHOENIX_CROSSBOW, CROSSBOWS)? {
                    say(host, this, &["No, I haven't found them yet."])?;
                    this.set_stage(201);
                } else {
                    say(host, this, &["Yes, I have."])?;
                    this.set_stage(204);
                }
            }
            201 => {
                let l = [
                    "I need two crossbows stolen from the Phoenix Gang",
                    "weapons stash, which if you head east for a bit, is a",
                    "building on the south side of the road.",
                ];
                npc(host, this, &l)?;
                this.set_stage(202);
            }
            202 => {
                npc(host, this, &["Come back when you got 'em."])?;
                this.set_stage(203);
            }
            203 | 206 => this.end(host)?,
            204 => {
                a::message(host, this, &["You give the crossbows to Katrine."])?;
                this.set_stage(205);
            }
            205 => {
                if !a::holds(host, p, PHOENIX_CROSSBOW, CROSSBOWS)? {
                    this.end(host)?;
                    return Ok(());
                }
                if a::remove(host, p, PHOENIX_CROSSBOW, CROSSBOWS)? {
                    let l = [
                        "Ok. You can join our gang now. Feel free to enter",
                        "any of the rooms of the ganghouse.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(206);
                    a::quest(host, p, QuestCall::SetStage(70))?;
                    a::set_flag(host, p, BLACK_ARM_GANG)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Stages 50 and 60: the gang's business.
    fn business<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let to = |s: i32| this.set_stage(s);
        match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    &["It's a private business. Can I help you at all?"],
                )?;
                to(1);
            }
            1 => {
                let l = [
                    "I've heard you're the Black Arm Gang.",
                    "What sort of business?",
                    "I'm looking for fame and riches.",
                ];
                options(host, this, &l)?;
                to(2);
            }
            2 => match button {
                1 => {
                    say(host, this, &["I've heard you're the Black Arm Gang."])?;
                    to(100);
                }
                2 => {
                    say(host, this, &["What sort of business?"])?;
                    to(10);
                }
                3 => {
                    say(host, this, &["I'm looking for fame and riches."])?;
                    to(20);
                }
                _ => {}
            },
            100 => {
                npc(host, this, &["Who told you that?"])?;
                to(101);
            }
            101 => {
                let l = [
                    "I'd rather not reveal my sources.",
                    "It was Charlie, the tramp outside.",
                    "Everyone knows - it's no great secret.",
                ];
                options(host, this, &l)?;
                to(102);
            }
            102 => match button {
                1 => {
                    say(host, this, &["I'd rather not reveal my sources."])?;
                    to(110);
                }
                2 => {
                    say(host, this, &["It was Charlie, the tramp outside."])?;
                    to(120);
                }
                3 => {
                    say(host, this, &["Everyone knows - it's not great secret."])?;
                    to(130);
                }
                _ => {}
            },
            110 => {
                let l = [
                    "Yes, I can understand that. So what do you want with",
                    "us?",
                ];
                npc(host, this, &l)?;
                to(111);
            }
            111 => {
                let l = [
                    "I want to become a member of your gang.",
                    "I want some hints for becoming a thief.",
                    "I'm looking for the door out of here.",
                ];
                options(host, this, &l)?;
                to(112);
            }
            112 => match button {
                1 => {
                    say(host, this, &["I want to become a member of your gang."])?;
                    to(160);
                }
                2 => {
                    say(host, this, &["I want some hints for becoming a thief."])?;
                    to(113);
                }
                3 => {
                    say(host, this, &["I'm looking for the door out of here."])?;
                    to(115);
                }
                _ => {}
            },
            160 => {
                npc(host, this, &["How unusual."])?;
                to(161);
            }
            161 => {
                let l = [
                    "Normally we recruit for our gang by watching local",
                    "thugs and thieves in reward. People don't normally waltz",
                    "in here saying 'hello, can I play'.",
                ];
                npc(host, this, &l)?;
                to(162);
            }
            162 => {
                npc(host, this, &["How can I be sure you can be trusted?"])?;
                to(163);
            }
            163 => {
                let l = [
                    "Well, you can give me a try can't you?",
                    "Well, people tell me I have an honest face.",
                ];
                options(host, this, &l)?;
                to(164);
            }
            164 => match button {
                1 => {
                    say(host, this, &["Well, you can give me a try can't you?"])?;
                    to(167);
                }
                2 => {
                    say(host, this, &["Well, people tell me I have an honest face."])?;
                    to(165);
                }
                _ => {}
            },
            165 => {
                let l = [
                    "... How unusual. Someone honest wanting to join a",
                    "gang of thieves. Excuse me if I remain unconvinced.",
                ];
                npc(host, this, &l)?;
                to(166);
            }
            166 => {
                npc(
                    host,
                    this,
                    &["Thinking about it... I may have a solution actually."],
                )?;
                to(169);
            }
            167 => {
                npc(host, this, &["I'm not so sure."])?;
                to(166);
            }
            169 => {
                let l = [
                    "Our rival gang - the Phoenix Gang - has a weapons",
                    "stash a little east of here.",
                ];
                npc(host, this, &l)?;
                to(170);
            }
            170 => {
                let l = [
                    "We're fresh out of crossbows, so if you could steal a",
                    "couple of crossbows for us it would be very much",
                    "appreciated.",
                ];
                npc(host, this, &l)?;
                to(171);
            }
            171 => {
                npc(host, this, &["Then I'll be happy to call you a Black Arm."])?;
                to(172);
            }
            172 => {
                let l = [
                    "Sounds simple enough. Any particular reason you need",
                    "two of them?",
                ];
                say(host, this, &l)?;
                to(173);
            }
            173 => {
                let l = [
                    "I have an idea for framing a local merchant who is",
                    "refusing to pay our, very reasonable, 'keep-your-life-",
                    "pleasant' insurance rates. I need two phoenix crossbows;",
                    "one to kill somebody important with and the other to",
                ];
                npc(host, this, &l)?;
                to(174);
            }
            174 => {
                let l = [
                    "hide in the merchant's house where the local law can",
                    "find it! When they find it, they'll suspect him of",
                    "murdering the target for the Phoenix gang and",
                    "hopefully, arrest the whole gang! Leaving us as the only",
                ];
                npc(host, this, &l)?;
                to(175);
            }
            175 => {
                npc(host, this, &["thieves gang in Varrock! Brilliant, eh?"])?;
                to(176);
            }
            176 => {
                say(
                    host,
                    this,
                    &["Yeah, brilliant. So who are you planning to murder?"],
                )?;
                to(177);
            }
            177 => {
                let l = [
                    "I haven't decided yet, but it'll need to be somebody",
                    "important. Say, why you being so nosey? You aren't",
                    "with the law are you?",
                ];
                npc(host, this, &l)?;
                to(178);
            }
            178 => {
                say(host, this, &["No, no! Just curious."])?;
                to(179);
            }
            179 => {
                let l = [
                    "You'd better just keep your mouth shut about this plan,",
                    "or I'll make sure it stays shut for you. Now, are you",
                    "going to get those crossbows or not?",
                ];
                npc(host, this, &l)?;
                to(180);
            }
            180 => {
                let l = [
                    "Ok, no problem.",
                    "Sounds a little tricky. Got anything easier?",
                ];
                options(host, this, &l)?;
                to(181);
            }
            181 => match button {
                1 => {
                    say(host, this, &["Ok, no problem."])?;
                    to(184);
                }
                2 => {
                    say(
                        host,
                        this,
                        &["Sounds a little tricky. Got anything easier?"],
                    )?;
                    to(182);
                }
                _ => {}
            },
            182 => {
                let l = [
                    "If you're not up to a little bit of dager I don't think",
                    "you've got anything to offer our gang.",
                ];
                npc(host, this, &l)?;
                to(183);
            }
            183 | 185 | 114 | 117 | 121 | 134 | 11 | 21 => this.end(host)?,
            184 => {
                a::quest(host, p, QuestCall::SetStage(60))?;
                a::set_flag(host, p, BLACKARM_MISSION)?;
                let l = [
                    "Great! You'll find the Phoenix gang's weapon stash just",
                    "next to a temple, due east of here.",
                ];
                npc(host, this, &l)?;
                to(185);
            }
            113 => {
                let l = [
                    "Well, I'm sorry luv, I'm not giving away any of my",
                    "secrets.",
                ];
                npc(host, this, &l)?;
                to(114);
            }
            115 => {
                a::message(host, this, &["Katrine groans."])?;
                to(116);
            }
            116 => {
                npc(host, this, &["Try... the one you just came in?"])?;
                to(117);
            }
            120 => {
                let l = [
                    "Is that guy still out there? He's getting to be a",
                    "nuisance. Remind me to send someone to kill him.",
                ];
                npc(host, this, &l)?;
                to(121);
            }
            130 => {
                npc(host, this, &["I thought we were safe back here!"])?;
                to(131);
            }
            131 => {
                let l = [
                    "Oh no, not at all... It's so obvious! Even the town",
                    "guard have caught on...",
                ];
                say(host, this, &l)?;
                to(132);
            }
            132 => {
                let l = [
                    "Wow! We MUSE be obvious! I guess they'll be",
                    "expecting bribes again soon in that case.",
                ];
                npc(host, this, &l)?;
                to(133);
            }
            133 => {
                npc(host, this, &["Thanks for the information."])?;
                to(134);
            }
            10 => {
                npc(host, this, &BUSINESS)?;
                to(11);
            }
            20 => {
                npc(host, this, &RICHES)?;
                to(21);
            }
            _ => {}
        }
        Ok(())
    }
}

const BUSINESS: [&str; 2] = [
    "A small, family business. We give financial advice to",
    "other companies.",
];
const RICHES: [&str; 2] = [
    "And you expect to find it up the back streets of",
    "Varrock?",
];

impl<H: content::Host> PluginBody<H> for KatrineDialogue {
    fn class_name(&self) -> &str {
        "KatrineDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KATRINE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, KatrineDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = a::player_of(this)?;
        a::quest(host, &p, QuestCall::Get)?;
        let member = |host: &mut H| -> Result<()> {
            if a::is_phoenix(host, &p)? {
                npc(
                    host,
                    this,
                    &["You've got some guts coming here, Phoenix guy!"],
                )?;
                this.set_stage(200);
            } else {
                say(host, this, &["Hey."])?;
                this.set_stage(0);
            }
            Ok(())
        };
        match a::stage(host, &p)? {
            100 => {
                if a::is_black_arm(host, &p)? {
                    let heroes = a::heroes_stage(host, &p)?;
                    if 0 < heroes && a::quest_stage_again(host, &p, a::HEROES_QUEST)? < 100 {
                        // `openDialogue(player, new KatrineDialogueFile(), npc)`, then `break`.
                        let file =
                            crate::world::content::burthorpe::heroes_gang_files::katrine_file::<H>(
                            )?;
                        crate::world::content::burthorpe::heroes_gang_files::open(
                            host, this, file,
                        )?;
                        return Ok(true);
                    }
                }
                member(host)?;
            }
            90 | 80 | 70 => member(host)?,
            60 => {
                if a::is_black_arm_mission(host, &p)? {
                    npc(host, this, &["Have you got those crossbows for me yet?"])?;
                    this.set_stage(200);
                } else {
                    say(host, this, &["What is this place?"])?;
                    this.set_stage(0);
                }
            }
            _ => {
                say(host, this, &["What is this place?"])?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = a::player_of(this)?;
        if a::stage(host, &p)? == 60 && this.stage() >= 200 {
            Self::crossbows(host, this, &p)?;
            return Ok(true);
        }
        match a::stage(host, &p)? {
            80 | 90 | 100 | 70 => match this.stage() {
                0 => {
                    npc(host, this, &["Hey."])?;
                    this.set_stage(1);
                }
                1 | 202 | 206 => this.end(host)?,
                200 => {
                    a::message(host, this, &["Katrine spits."])?;
                    this.set_stage(201);
                }
                201 => {
                    npc(host, this, &["Now get lost!"])?;
                    this.set_stage(202);
                }
                _ => {}
            },
            60 | 50 => Self::business(host, this, &p, button)?,
            _ => match this.stage() {
                0 => {
                    npc(
                        host,
                        this,
                        &["It's a private business. Can I help you at all?"],
                    )?;
                    this.set_stage(1);
                }
                1 => {
                    let l = ["What sort of business?", "I'm looking for fame and riches."];
                    options(host, this, &l)?;
                    this.set_stage(2);
                }
                2 => match button {
                    1 => {
                        say(host, this, &["What sort of business?"])?;
                        this.set_stage(10);
                    }
                    2 => {
                        say(host, this, &["I'm looking for fame and riches."])?;
                        this.set_stage(20);
                    }
                    _ => {}
                },
                10 => {
                    npc(host, this, &BUSINESS)?;
                    this.set_stage(11);
                }
                11 | 21 => this.end(host)?,
                20 => {
                    npc(host, this, &RICHES)?;
                    this.set_stage(21);
                }
                _ => {}
            },
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
