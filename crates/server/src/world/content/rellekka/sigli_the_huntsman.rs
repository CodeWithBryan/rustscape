//! `SigliTheHuntsman` (content/region/fremennik/rellekka/quest/thefremenniktrials/SigliTheHuntsman.kt). Sigli the
//! Huntsman (1281), a councillor of The Fremennik Trials: his trial (the hunter's talisman 3696 to track the
//! draugen; the charged talisman 3697 for his vote) and his link of Sigmund's trade chain (the tracking map 3701
//! for Skulgrimen's custom bowstring 3702).
//!
//! Checked against fixtures/sigli-the-huntsman (oracle/sigli-the-huntsman compiles it unchanged under the quest
//! kit's overlay; docs/fremennik-trials.md). He never sets the plugin's `npc`, so his lines are spoken by his first
//! id, as in the original.
use super::trials::{self as t, npc, npcl, options, player, player_of, playerl};
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`.
pub const SIGLI: i32 = 1281;
/// The custom bowstring, the tracking map, the talisman and the charged talisman.
pub const BOWSTRING: i32 = 3702;
pub const TRACKING_MAP: i32 = 3701;
pub const TALISMAN: i32 = 3696;
pub const CHARGED_TALISMAN: i32 = 3697;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.SigliTheHuntsman",
    topic: "sigli-the-huntsman",
    live: true,
};

/// `SigliTheHuntsman`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SigliTheHuntsman)
}

/// `SigliTheHuntsman`: no state of its own.
pub struct SigliTheHuntsman;

impl<H: content::Host> PluginBody<H> for SigliTheHuntsman {
    fn class_name(&self) -> &str {
        "SigliTheHuntsman"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SIGLI])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SigliTheHuntsman).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        if t::holds(host, &p, BOWSTRING)? {
            npcl(host, this, F::Happy, "Greetings outerlander.")?;
            this.set_stage(165);
        } else if t::holds(host, &p, TRACKING_MAP)? {
            let l = "So you really don't mind giving this away to me?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(170);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            playerl(host, this, F::Asking, "I have an item to trade.")?;
            this.set_stage(175);
        } else if t::attr_is(host, &p, "sigmund-steps", 6)? {
            npcl(host, this, F::Happy, "Greetings outerlander.")?;
            this.set_stage(160);
        } else if t::attr_is(host, &p, "sigmund-steps", 5)? {
            npcl(host, this, F::Happy, "Greetings outerlander.")?;
            this.set_stage(150);
        } else if t::api_stage(host, &p)? > 0 && t::attr_bool(host, &p, "fremtrials:sigli-vote")? {
            npc(host, this, &["You have my vote!"])?;
            this.set_stage(1000);
        } else if t::attr_bool(host, &p, "fremtrials:draugen-killed")? {
            npc(
                host,
                this,
                &[
                    "I saw the entire hunt. Let me take that talisman from",
                    "you, I would be honored to speak out for you to our",
                    "council of elders after such a hunt, outerlander.",
                ],
            )?;
            this.set_stage(100);
        } else if t::complete(host, &p)? {
            playerl(host, this, F::Happy, "Hello again Sigli.")?;
            this.set_stage(180);
        } else if t::api_stage(host, &p)? > 0 {
            npc(host, this, &["What do you want outerlander?"])?;
            this.set_stage(0);
        } else {
            let l = "I do not speak to outerlanders. If you have anything of import to say, go and speak to the Chieftain.";
            npcl(host, this, F::Happy, l)?;
            this.set_stage(1000);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        let next = |s: i32| this.set_stage(s);
        match stage {
            0 => {
                player(host, this, &["Are you a member of the council?"])?;
                next(1);
            }
            1 => {
                npc(
                    host,
                    this,
                    &[
                        "The Fremennik council of elders? I am pleased to say",
                        "that I am. My value as a huntsman is recognized by",
                        "my position there.",
                    ],
                )?;
                next(2);
            }
            2 => {
                player(
                    host,
                    this,
                    &[
                        "I was wondering if I could persuade you to vouch for",
                        "me as a member of your clan?",
                    ],
                )?;
                next(3);
            }
            3 => {
                npc(
                    host,
                    this,
                    &[
                        "You? ... well... I am not totally against the idea",
                        "outerlander. If you can demonstrate some hunting skills",
                        "then perhaps I may offer my vote.",
                    ],
                )?;
                next(4);
            }
            4 => {
                player(
                    host,
                    this,
                    &[
                        "How can I prove my hunting skills to you? I can go",
                        "kill, like, a hundred chickens for you right now!",
                    ],
                )?;
                next(5);
            }
            5 => {
                npc(host, this, &["Chickens? You think that would impress me?"])?;
                next(6);
            }
            6 => {
                player(
                    host,
                    this,
                    &[
                        "Cows then? I can kill cows until, er, the cows come",
                        "home.",
                    ],
                )?;
                next(7);
            }
            7 => {
                npc(
                    host,
                    this,
                    &[
                        "No. The prey I have in mind for you to prove your",
                        "worth to me is something far more dangerous. Far",
                        "more difficult. Far more deadly.",
                    ],
                )?;
                next(8);
            }
            8 => {
                player(host, this, &["Not... Giant Rats?!?!"])?;
                next(9);
            }
            9 => {
                npc(
                    host,
                    this,
                    &[
                        "I suspect you are mocking me outerlander. You will",
                        "need to prove your skill as a hunter to me by tracking",
                        "and defeating... The Draugen.",
                    ],
                )?;
                next(10);
            }
            10 => {
                options(host, this, &["What's a Draugen?", "Forget it."])?;
                next(11);
            }
            11 => match button {
                1 => {
                    player(
                        host,
                        this,
                        &[
                            "What's a Draugen? Some kind of cheap rip-",
                            "off of a dragon?",
                        ],
                    )?;
                    next(12);
                }
                2 => {
                    player(host, this, &["Forget it."])?;
                    next(1000);
                }
                _ => {}
            },
            12 => {
                npc(
                    host,
                    this,
                    &[
                        "Hmmm.. No, the words are slightly similar I suppose,",
                        "but they are very different creatures.",
                    ],
                )?;
                next(13);
            }
            13 => {
                npc(
                    host,
                    this,
                    &[
                        "The Draugen is an evil ghost from Fremennik",
                        "mythology, that devours souls of those brave",
                        "warriors who meet their ends at sea.",
                    ],
                )?;
                next(14);
            }
            14 => {
                npc(
                    host,
                    this,
                    &[
                        "It stalks the coastlines, invisible to all. It brings us bad",
                        "fortunes, and curses our journeys across the seas. It is",
                        "also unkillable by normal means.",
                    ],
                )?;
                next(15);
            }
            15 => {
                player(
                    host,
                    this,
                    &[
                        "...Let me get this straight; You want me to hunt an",
                        "unkillable, invincible, and invisible enemy? How am I",
                        "supposed to do that?",
                    ],
                )?;
                next(16);
            }
            16 => {
                npc(
                    host,
                    this,
                    &[
                        "Well outerlander, should you accept my challenge I will",
                        "show you a special hunter's trick that will help you. Do",
                        "you accept the challenge?",
                    ],
                )?;
                next(17);
            }
            17 => {
                options(host, this, &["Yes", "No"])?;
                next(18);
            }
            18 => match button {
                1 => {
                    player(
                        host,
                        this,
                        &[
                            "Well, I need every vote I can get in the council of",
                            "elders, but this certainly sounds impossible to do...",
                        ],
                    )?;
                    next(19);
                }
                2 => {
                    player(host, this, &["No, I don't think I will."])?;
                    next(1000);
                }
                _ => {}
            },
            19 => {
                npc(
                    host,
                    this,
                    &[
                        "Not at all outerlander. The Draugen is indeed",
                        "impossible to kill but that is not the same as being",
                        "impossible to fight against.",
                    ],
                )?;
                next(20);
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "Every time he takes a Fremennik life, he gains in",
                        "power, so to keep it from becoming too powerful we",
                        "hunters hunt it and steal its life force.",
                    ],
                )?;
                next(21);
            }
            21 => {
                npc(
                    host,
                    this,
                    &[
                        "We do this with a special talisman. Here, take it, it will",
                        "let you track the Draugen while it's invisible, and when",
                        "you defeat it will absorb its essence.",
                    ],
                )?;
                next(22);
                let p = player_of(this)?;
                t::inv_add(host, &p, TALISMAN)?;
            }
            22 => {
                npc(
                    host,
                    this,
                    &[
                        "I want you to track the Draugen, defeat it, and store",
                        "its essence in that talisman for me. If you can do this",
                        "important task for my clan, I will vote for you.",
                    ],
                )?;
                next(23);
            }
            23 => {
                npc(
                    host,
                    this,
                    &[
                        "Take care of the talisman, and see me when you have",
                        "completed this task.",
                    ],
                )?;
                next(1000);
                let p = player_of(this)?;
                t::set_true(host, &p, "/save:fremtrials:sigli-accepted")?;
            }
            100 => {
                player(host, this, &["Thanks!"])?;
                let p = player_of(this)?;
                if t::inv_remove(host, &p, CHARGED_TALISMAN)? {
                    t::remove(host, &p, "fremtrials:draugen-killed")?;
                    t::give_vote(host, &p, "/save:fremtrials:sigli-vote")?;
                }
                next(1000);
            }
            150..=158 => {
                let (npc_says, x, l) = match stage {
                    150 => (
                        false,
                        F::Asking,
                        "I don't suppose you have any idea where I could find a map to unspoiled hunting grounds, do you?",
                    ),
                    151 => (
                        true,
                        F::Happy,
                        "Well, of course I do. I wouldn't be much of a huntsman if I didn't know where to find my prey now, would I outerlander?",
                    ),
                    152 => (false, F::Asking, "No, I guess not. So can I have it?"),
                    153 => (
                        true,
                        F::Annoyed,
                        "Directions to my hunting grounds could mean the end of my livelihood. The only way I would be prepared to give them up would be...",
                    ),
                    154 => (false, F::Thinking, "What? Power? Money? Women? Wine?"),
                    155 => (
                        true,
                        F::Happy,
                        "...a new string for my hunting bow. Not just any bowstring; I need a custom bowstring, balanced for my bow precisely to keep my hunt competitive.",
                    ),
                    156 => (
                        true,
                        F::Happy,
                        "Only in this way would I allow the knowledge of my hunting grounds to be passed on to strangers.",
                    ),
                    157 => (false, F::Thinking, "So where would I get that?"),
                    _ => (
                        true,
                        F::Happy,
                        "I have no idea. But then again, I'm happy with my old bowstring and being the only person who knows where my hunting ground is.",
                    ),
                };
                if npc_says {
                    npcl(host, this, x, l)?;
                } else {
                    playerl(host, this, x, l)?;
                }
                if stage == 158 {
                    let p = player_of(this)?;
                    t::increment(host, &p, "sigmund-steps")?;
                    next(1000);
                } else {
                    next(stage + 1);
                }
            }
            160 => {
                let l = "I don't suppose you have any idea where I could find a finely balanced custom bowstring, do you?";
                playerl(host, this, F::Asking, l)?;
                next(161);
            }
            161 => {
                let l = "If I knew I would not have asked you to go and get me one, now would I?";
                npcl(host, this, F::Annoyed, l)?;
                next(1000);
            }
            165 => {
                let l = "Here. I have your bowstring. Give me your map to the hunting grounds.";
                playerl(host, this, F::Happy, l)?;
                let p = player_of(this)?;
                if t::api_remove(host, &p, BOWSTRING)? {
                    t::api_add(host, &p, TRACKING_MAP)?;
                    next(166);
                }
            }
            166 => {
                let l = "Well met, outerlander. I see some hunting potential within you. Here, take my map, I was getting too dependent on it for my skill anyway.";
                npcl(host, this, F::Happy, l)?;
                next(1000);
            }
            170 => {
                let l = "No outerlander... it is hard to explain. That map makes my role as huntsman too easy. I fear my skills are becoming dulled.";
                npcl(host, this, F::Happy, l)?;
                next(171);
            }
            171 => {
                let l = "Now I must track my prey once more. To begin again from scratch... I feel this may keep me sharp.";
                npcl(host, this, F::Happy, l)?;
                next(1000);
            }
            175 => {
                npcl(host, this, F::Annoyed, "Not the one I want, outerlander.")?;
                next(1000);
            }
            180 => {
                let p = player_of(this)?;
                let name = t::attr_show(host, &p, "fremennikname", "spinky")?;
                let l = format!("Hello again to you {name}. How goes the hunt?");
                npcl(host, this, F::Happy, &l)?;
                next(181);
            }
            181 => {
                let l = "They hunt? I've already done your task! That's why I'm a Fremennik now!";
                playerl(host, this, F::Asking, l)?;
                next(182);
            }
            182 => {
                let l = "You think so do you? The Draugen is always out there, just as I and my hunters are always on its trail to keep it at bay. The hunt will never end until I do.";
                npcl(host, this, F::Happy, l)?;
                next(1000);
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
