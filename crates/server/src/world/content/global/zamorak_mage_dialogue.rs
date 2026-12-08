//! `ZamorakMageDialogue` (content/global/skill/runecrafting/abyss/ZamorakMageDialogue.java).
//! The Zamorak mages' Enter the Abyss miniquest: varp 492 is its stage
//! (0 to 4). The Varrock mage (2260, 2261) hands out the scrying orb, takes
//! it back charged and rewards the player (the research notes, the small
//! pouch, 1000 Runecrafting experience) at stage 4, from which the
//! Edgeville mage (2257) shows as the teleporting mage (2259) and AbyssPlugin
//! offers its teleport. Every mage refuses to talk before Rune Mysteries is
//! complete (the quest framework's `isComplete`).
//!
//! Checked against fixtures/zamorak-mage-dialogue (oracle/zamorak-mage-dialogue);
//! docs/zamorak-mage-dialogue.md has the scope and the services (all of
//! them shared: see [`Host`]).
use super::super::lumbridge::rune_mysteries::{QuestCall, RUNE_MYSTERIES, quest_value};
use crate::world::{
    content::{self, Container, java_plugin as j},
    dialogue::{self as d, Arg, Error, NodeHandle, Plugin, PluginBody, Result, text},
};
use std::sync::atomic::{AtomicBool, Ordering};

/// `getIds()`: the Edgeville mage (2257), the wilderness mages (2258, 2259)
/// and the Varrock mages (2260, 2261).
pub const IDS: [i32; 5] = [2257, 2258, 2259, 2260, 2261];
/// `ORBS`: the scrying orb and the charged scrying orb.
pub const ORB: i32 = 5519;
pub const CHARGED_ORB: i32 = 5518;
/// The reward: the abyssal research notes and the small pouch.
pub const NOTES: i32 = 5520;
pub const SMALL_POUCH: i32 = 5509;
/// The miniquest's varp.
pub const VARP: i32 = 492;
/// `Skills.RUNECRAFTING`.
const RUNECRAFTING: i32 = 20;

/// ZamorakMageDialogue's calls outside the dialogue library are all shared:
/// the quest framework (`rune_mysteries::quest_value`), the content
/// services, `player.hasItem` (`slayer_master_dialogue::Host::player_has_item`)
/// and `GroundItemManager.create(item, player)`
/// (`pikkupstix_dialogue::Host::ground_create_player`).
pub trait Host: content::Services {}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.runecrafting.abyss.ZamorakMageDialogue",
    topic: "zamorak-mage-dialogue",
    live: true,
};
/// AbyssPlugin's `defineListeners` defines this class.
pub const DEFINED_BY: &str = "content.global.skill.runecrafting.abyss.AbyssPlugin";

/// `ZamorakMageDialogue`, the registered prototype (ClassScanner: `ZamorakMageDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ZamorakMageDialogue::default())
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `npc(String...)`: FRIENDLY (the ids are below 8591).
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &j::lines(lines)).map(drop)
}

/// `player(String...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &j::lines(lines)).map(drop)
}

/// `getStage()`: `getVarp(player, 492)`.
fn get_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    host.get_varp(p, VARP)
}

/// `setStage(stage)`: `setVarp(player, 492, stage, true)`.
fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    host.set_varp(p, VARP, stage, true)
}

/// `player.getInventory().add(item, player)`: the add, else
/// `GroundItemManager.create(item, player)`.
fn add_or_drop<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    if host.container_add(p, Container::Inventory, item)? {
        return Ok(true);
    }
    host.ground_create_player(p, item)?;
    Ok(false)
}

/// `ZamorakMageDialogue`.
#[derive(Default)]
pub struct ZamorakMageDialogue {
    /// `varrockMage`.
    varrock: AtomicBool,
}

impl ZamorakMageDialogue {
    fn open_mage<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        let stage = get_stage(host, p)?;
        if !self.varrock.load(Ordering::Relaxed) {
            return match stage {
                0 => npc(
                    host,
                    this,
                    &[
                        "Meet me in Varrock's Chaos Temple.",
                        "Here is not the place to talk.",
                    ],
                ),
                1..=3 => npc(
                    host,
                    this,
                    &[
                        "I already told you!",
                        "meet me in the Varrock Chaos Temple!",
                    ],
                ),
                4 => npc(
                    host,
                    this,
                    &[
                        "This is no place to talk!",
                        "Meet me at the Varrock Chaos Temple!",
                    ],
                ),
                _ => Ok(()),
            };
        }
        match stage {
            0 => npc(host, this, &["I am in no mood to talk to you", "stranger!"]),
            1 => npc(
                host,
                this,
                &[
                    "Ah, you again.",
                    "What was it you wanted?",
                    "The wilderness is hardly the appropriate place for a",
                    "conversation now, is it?",
                ],
            ),
            2 => npc(
                host,
                this,
                &[
                    "Well?",
                    "Have you managed to use my scrying orb to obtain the",
                    "information yet?",
                ],
            ),
            3 => player(
                host,
                this,
                &[
                    "So... that's my end of the deal upheld.",
                    "What do I get in return?",
                ],
            ),
            4 => j::options(
                host,
                this,
                "Select an Option",
                &[
                    "So what is this 'abyss' stuff?",
                    "Is this abyss dangerous?",
                    "Can you teleport me there now?",
                ],
            ),
            _ => Ok(()),
        }
    }
}

impl<H: content::Host> PluginBody<H> for ZamorakMageDialogue {
    fn class_name(&self) -> &str {
        "ZamorakMageDialogue"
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
        Plugin::new(host, player, ZamorakMageDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        let mage = match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => npc.clone(),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        };
        this.set_npc(Some(mage.clone()));
        // `npc.getId() == 2261 || npc.getId() == 2260`: two reads unless the first is 2261.
        let varrock =
            d::Host::npc_id(host, &mage)? == 2261 || d::Host::npc_id(host, &mage)? == 2260;
        self.varrock.store(varrock, Ordering::Relaxed);
        let p = player_of(this)?;
        if quest_value(host, &p, RUNE_MYSTERIES, QuestCall::RepositoryIsComplete)? == 0 {
            this.end(host)?;
            d::Host::send_message(
                host,
                &p,
                text("The mage doesn't seem interested in talking to you."),
            )?;
            return Ok(true);
        }
        self.open_mage(host, this, &p)?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let quest = get_stage(host, &p)?;
        if !self.varrock.load(Ordering::Relaxed) {
            match quest {
                0 => {
                    set_stage(host, &p, 1)?;
                    this.end(host)?;
                }
                1..=4 => this.end(host)?,
                _ => {}
            }
            return Ok(true);
        }
        let next = match quest {
            0 => {
                this.end(host)?;
                None
            }
            1 => self.stage_one(host, this, &p, button)?,
            2 => self.stage_two(host, this, &p)?,
            3 => self.stage_three(host, this, &p)?,
            4 => self.stage_four(host, this, button)?,
            _ => None,
        };
        if let Some(stage) = next {
            this.set_stage(stage);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl ZamorakMageDialogue {
    /// `getStage() == 1`: the runes, the chain that ends with the orb.
    fn stage_one<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<Option<i32>> {
        let stage = this.stage();
        let n = |host: &mut H, lines: &[&str]| npc(host, this, lines);
        let pl = |host: &mut H, lines: &[&str]| player(host, this, lines);
        let next = stage + 1;
        Ok(match stage {
            0 => {
                let options = [
                    "I'd like to buy some runes!",
                    "Where do you get your runes from?",
                    "All hail Zamorak!",
                    "Nothing, thanks.",
                ];
                j::options(host, this, "Select an Option", &options)?;
                Some(next)
            }
            1 => match button {
                1 => {
                    pl(host, &["I'd like to buy some runes!"])?;
                    Some(10)
                }
                2 => {
                    pl(
                        host,
                        &[
                            "Where do you get your runes from?",
                            "No offence, but people around here don't exactly like",
                            "'your type'.",
                        ],
                    )?;
                    Some(20)
                }
                3 => {
                    pl(
                        host,
                        &[
                            "All hail Zamorak!",
                            "He's the man!",
                            "If he can't do it, maybe some other guy can!",
                        ],
                    )?;
                    Some(30)
                }
                4 => {
                    pl(
                        host,
                        &[
                            "I didn't really want anything, thanks.",
                            "I just like talking to random people I meet around the",
                            "world.",
                        ],
                    )?;
                    Some(40)
                }
                _ => None,
            },
            10 => {
                n(
                    host,
                    &[
                        "I do not conduct business in this pathetic city.",
                        "Speak to me in the wilderness if you desire to purchase",
                        "runes from me.",
                    ],
                )?;
                Some(next)
            }
            11 | 30 | 41 => {
                this.end(host)?;
                None
            }
            20 => {
                n(host, &["My 'type' Explain."])?;
                Some(next)
            }
            21 => {
                pl(
                    host,
                    &[
                        "You know...",
                        "Scary bearded men in dark clothing with unhealthy",
                        "obsessions with destruction and stuff.",
                    ],
                )?;
                Some(next)
            }
            22 => {
                n(
                    host,
                    &[
                        "Hmmm.",
                        "Well, you may be right, the foolish Saradominists that",
                        "own this pathetic city don't appreciate loyal Zamorakians,",
                        "it is true.",
                    ],
                )?;
                Some(next)
            }
            23 => {
                pl(
                    host,
                    &[
                        "So you can't be getting your runes anywhere around",
                        "here...",
                    ],
                )?;
                Some(next)
            }
            24 => {
                n(
                    host,
                    &[
                        "That is correct stranger.",
                        "My mysteries of manufacturing Runes is a closely",
                        "guarded secret of the Zamorakian brotherhood.",
                    ],
                )?;
                Some(next)
            }
            25 => {
                pl(
                    host,
                    &[
                        "Oh, you mean the whole teleporting to the Rune",
                        "essence mine, mining some essence, then using the",
                        "talismans to locate the Rune Temples, then binding",
                        "runes there?",
                    ],
                )?;
                Some(next)
            }
            26 => {
                pl(host, &["I know all about it..."])?;
                Some(next)
            }
            27 => {
                n(host, &["WHAT?", "I... but... you..."])?;
                Some(next)
            }
            28 => {
                n(
                    host,
                    &[
                        "Tell me, this is important:",
                        "You know of the ancient temples?",
                        "You have been to a place where this 'rune essence'",
                        "material is freely available?",
                    ],
                )?;
                Some(next)
            }
            29 => {
                n(host, &["How did you get to such place?"])?;
                Some(200)
            }
            200 => {
                pl(
                    host,
                    &[
                        "Well, I helped deliver some research notes to Sedridor",
                        "at the Wizards Tower, and he teleported me to a huge",
                        "mine he said was hidden off to the North somewhere",
                        "where I could mine essence.",
                    ],
                )?;
                Some(next)
            }
            201 => {
                n(
                    host,
                    &[
                        "And there is an abundant supply of this 'essence' there",
                        "you say?",
                    ],
                )?;
                Some(next)
            }
            202 => {
                pl(
                    host,
                    &[
                        "Yes, but I thought you said that you knew how to make",
                        "runes?",
                        "All this stuff is fairly basic knowledge I thought.",
                    ],
                )?;
                Some(next)
            }
            203 => {
                n(host, &["No.", "No, not at all."])?;
                Some(next)
            }
            204 => {
                n(
                    host,
                    &[
                        "We occasionally manage to plunder small samples of this",
                        "'essence' and we have recently discovered these temples",
                        "you speak of, but I have never ever heard of these talismans",
                        "before, and I was certainly not aware that this 'essence'",
                    ],
                )?;
                Some(next)
            }
            205 => {
                n(
                    host,
                    &[
                        "substance is a heavily stockpiled resource at the Wizards",
                        "Tower.",
                    ],
                )?;
                Some(next)
            }
            206 => {
                n(host, &["This changes everything."])?;
                Some(next)
            }
            207 => {
                pl(host, &["How do you mean?"])?;
                Some(next)
            }
            208 => {
                n(
                    host,
                    &[
                        "For many years there has been a struggle for power",
                        "on this world.",
                        "You may dispute the morality of each side as you wish,",
                        "but the stalemate that exists between my Lord Zamorak",
                    ],
                )?;
                Some(next)
            }
            209 => {
                n(
                    host,
                    &[
                        "and that pathetic meddling fool Saradomin has meant",
                        "that our struggle have become more secretive.",
                        "We exist in a 'cold war' if you will, each side fearful of",
                        "letting the other gain too much power, and each side",
                    ],
                )?;
                Some(next)
            }
            210 => {
                n(
                    host,
                    &[
                        "equally fearful of entering into open warfare for fear of",
                        "bringing our struggles to the attention of... other",
                        "beings.",
                    ],
                )?;
                Some(next)
            }
            211 => {
                pl(host, &["You mean Guthix?"])?;
                Some(next)
            }
            212 => {
                n(
                    host,
                    &[
                        "Indeed.",
                        "Amongst others.",
                        "But you now tell me that the Saradominist Wizards",
                        "have the capability to mass produce runes, I can only",
                    ],
                )?;
                Some(next)
            }
            213 => {
                n(
                    host,
                    &[
                        "conclude that they have been doing so secretly for some",
                        "time now.",
                    ],
                )?;
                Some(next)
            }
            214 => {
                n(
                    host,
                    &[
                        "I implore you adventurer, you may or may not agree",
                        "with my aims, but you cannot allow such a one-sided",
                        "shift in the balance of power to occur.",
                    ],
                )?;
                Some(next)
            }
            215 => {
                n(
                    host,
                    &[
                        "Will you help me and my fellow Zamorakians to access",
                        "this 'essence' mine?",
                        "In return I will share with you the research we have",
                        "gathered.",
                    ],
                )?;
                Some(next)
            }
            216 => {
                pl(host, &["Okay, I'll help you.", "What can I do?"])?;
                Some(next)
            }
            217 => {
                n(
                    host,
                    &[
                        "All I need from you is the spell that will teleport me to",
                        "this essence mine.",
                        "That should be sufficient for the armies of Zamorak to",
                        "once more begin stockpiling magic for war.",
                    ],
                )?;
                Some(next)
            }
            218 => {
                pl(
                    host,
                    &["Oh.", "Erm...", "I don't actually know that spell."],
                )?;
                Some(next)
            }
            219 => {
                n(host, &["What?", "Then how do you access this location?"])?;
                Some(next)
            }
            220 => {
                pl(
                    host,
                    &[
                        "Oh, well, people who do know the spell teleport me there",
                        "directly.",
                        "Apparently they wouldn't teach it to me to try and keep",
                        "the location secret.",
                    ],
                )?;
                Some(next)
            }
            221 => {
                n(
                    host,
                    &[
                        "Hmmm.",
                        "Yes, yes I see.",
                        "Very well then, you may still assist us in finding this",
                        "mysterious essence mine.",
                    ],
                )?;
                Some(next)
            }
            222 => {
                pl(host, &["How would I do that?"])?;
                Some(next)
            }
            223 => {
                set_stage(host, p, 2)?;
                let orb = host.constant_item(ORB, 1)?;
                add_or_drop(host, p, &orb)?;
                n(
                    host,
                    &[
                        "Here, take this scrying orb.",
                        "I have cast a standard cypher spell upon it, so that it",
                        "will absorb mystical energies that it is exposed to.",
                    ],
                )?;
                Some(next)
            }
            40 => {
                n(
                    host,
                    &[
                        "...I see.",
                        "Well, in the future, do not waste my time, or you will",
                        "feel the wrath of Zamorak upon you.",
                    ],
                )?;
                Some(next)
            }
            _ => None,
        })
    }

    /// `getStage() == 2`: the orb (and the rest of stage 1's explanation,
    /// which runs here once the varp is 2).
    fn stage_two<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<Option<i32>> {
        let stage = this.stage();
        let n = |host: &mut H, lines: &[&str]| npc(host, this, lines);
        let pl = |host: &mut H, lines: &[&str]| player(host, this, lines);
        let next = stage + 1;
        Ok(match stage {
            0 => {
                let orb = host.constant_item(ORB, 1)?;
                let charged = host.constant_item(CHARGED_ORB, 1)?;
                if !host.player_has_item(p, &orb)?
                    && !host.container_contains_item(p, Container::Inventory, &charged)?
                {
                    pl(
                        host,
                        &[
                            "Uh...",
                            "No...",
                            "I kinda lost that orb thingy that you gave me.",
                        ],
                    )?;
                    Some(next)
                } else if !host.container_contains_item(p, Container::Inventory, &charged)? {
                    pl(
                        host,
                        &["No...", "Actually, I had something I wanted to ask you..."],
                    )?;
                    Some(3)
                } else {
                    pl(host, &["Yes I have! I've got it right here!"])?;
                    Some(50)
                }
            }
            1 => {
                let orb = host.constant_item(ORB, 1)?;
                add_or_drop(host, p, &orb)?;
                n(
                    host,
                    &[
                        "What?",
                        "Incompetent fool. Take this.",
                        "And do not make me regret allying myself with you.",
                    ],
                )?;
                Some(next)
            }
            2 | 6 | 230 => {
                this.end(host)?;
                None
            }
            3 => {
                n(
                    host,
                    &[
                        "I assume the task to be self-explanatory.",
                        "What is it you wish to know?",
                    ],
                )?;
                Some(next)
            }
            4 => {
                pl(
                    host,
                    &[
                        "Please excuse me, I have a very bad short term",
                        "memory.",
                        "What exactly am I supposed to be doing again?",
                    ],
                )?;
                Some(next)
            }
            5 => {
                n(
                    host,
                    &[
                        "All I wish for you to do is to teleport to this 'rune",
                        "essence' location from three different locations while",
                        "carrying the scrying orb I gave you.",
                        "It will collect the data as you teleport.",
                    ],
                )?;
                Some(next)
            }
            224 => {
                n(
                    host,
                    &[
                        "Bring it with you and teleport to the rune essence",
                        "location, and it will absorb the mechanics of the spell and",
                        "allow us to reverse-engineer the magic behind it.",
                    ],
                )?;
                Some(next)
            }
            225 => {
                n(
                    host,
                    &[
                        "The important part is that you must teleport to the",
                        "essence location from three entirely seperate locations.",
                    ],
                )?;
                Some(next)
            }
            226 => {
                n(
                    host,
                    &[
                        "More than three may be helpful to us, but we need a",
                        "minimum of three in order to triangulate the position of",
                        "this essence mine.",
                    ],
                )?;
                Some(next)
            }
            227 => {
                n(host, &["Is that all clear, stranger?"])?;
                Some(next)
            }
            228 => {
                pl(host, &["Yeah, I think so."])?;
                Some(next)
            }
            229 => {
                n(
                    host,
                    &[
                        "Good.",
                        "If you encounter any difficulties speak to me again.",
                    ],
                )?;
                Some(next)
            }
            50 => {
                n(
                    host,
                    &[
                        "Excellent.",
                        "Give it here, and I shall examine the findings.",
                        "Speak to me in a small while.",
                    ],
                )?;
                Some(next)
            }
            51 => {
                set_stage(host, p, 3)?;
                let charged = host.constant_item(CHARGED_ORB, 1)?;
                host.container_remove(p, Container::Inventory, &charged)?;
                this.end(host)?;
                None
            }
            _ => None,
        })
    }

    /// `getStage() == 3`: the reward.
    fn stage_three<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<Option<i32>> {
        let stage = this.stage();
        let n = |host: &mut H, lines: &[&str]| npc(host, this, lines);
        let next = stage + 1;
        Ok(match stage {
            0 => {
                n(host, &["Indeed, a deal is always a deal."])?;
                Some(next)
            }
            1 => {
                n(
                    host,
                    &[
                        "I offer you three things as a reward for your efforts on",
                        "behalf of my Lord Zamorak;",
                    ],
                )?;
                Some(next)
            }
            2 => {
                n(
                    host,
                    &[
                        "The first is knowledge.",
                        "I offer you my collected research on the abyss.",
                        "I also offer you 1000 points of experience in",
                        "RuneCrafting for your trouble.",
                    ],
                )?;
                Some(next)
            }
            3 => {
                n(
                    host,
                    &[
                        "Your second gift is convenience.",
                        "Here you may take this pouch I discovered amidst my",
                        "research.",
                        "You will find it to have certain... interesting properties.",
                    ],
                )?;
                Some(next)
            }
            4 => {
                n(
                    host,
                    &[
                        "Your final gift is that of movement",
                        "I will from now on offer you a teleport to the abyss",
                        "whenever you should require it.",
                    ],
                )?;
                Some(next)
            }
            5 => {
                set_stage(host, p, 4)?;
                let notes = host.new_item_amount(NOTES, 1)?;
                add_or_drop(host, p, &notes)?;
                let pouch = host.new_item_amount(SMALL_POUCH, 1)?;
                add_or_drop(host, p, &pouch)?;
                host.add_experience(p, RUNECRAFTING, 1000.0)?;
                player(
                    host,
                    this,
                    &[
                        "Huh?",
                        "Abyss?",
                        "What are you talking about?",
                        "You told me that you would help me with",
                    ],
                )?;
                Some(next)
            }
            _ => None,
        })
    }

    /// `getStage() == 4`: the questions (and the end of the reward, which
    /// runs here once the varp is 4).
    fn stage_four<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        button: i32,
    ) -> Result<Option<i32>> {
        let n = |host: &mut H, lines: &[&str]| npc(host, this, lines);
        let pl = |host: &mut H, lines: &[&str]| player(host, this, lines);
        Ok(match this.stage() {
            0 => match button {
                1 => {
                    pl(
                        host,
                        &[
                            "Uh...",
                            "I really don't see how this talk about an 'abyss' relates",
                            "to RuneCrafting in the slightest...",
                        ],
                    )?;
                    Some(10)
                }
                2 => {
                    pl(
                        host,
                        &["So...", "This 'abyss' place...", "Is it dangerous?"],
                    )?;
                    Some(20)
                }
                3 => {
                    pl(
                        host,
                        &[
                            "Well, I reckon I'm prepared to go there now.",
                            "Beam me there, or whatever it is that you do!",
                        ],
                    )?;
                    Some(30)
                }
                _ => None,
            },
            10 => {
                n(
                    host,
                    &[
                        "My primary research responsibility was not towards the",
                        "manufacture of runes, this is true.",
                    ],
                )?;
                Some(8)
            }
            20 => {
                n(
                    host,
                    &["Well, the creatures there ARE particularly offensive..."],
                )?;
                Some(8)
            }
            30 => {
                n(
                    host,
                    &[
                        "No, not from here.",
                        "The use of my Lord Zamorak magic in this land will",
                        "draw too much attention to myself.",
                    ],
                )?;
                Some(8)
            }
            6 => {
                pl(host, &["RuneCrafting!"])?;
                Some(7)
            }
            7 => {
                n(
                    host,
                    &[
                        "And so I have done.",
                        "Read my research notes, they may enlighten you",
                        "somewhat.",
                    ],
                )?;
                Some(8)
            }
            8 => {
                this.end(host)?;
                None
            }
            _ => None,
        })
    }
}
