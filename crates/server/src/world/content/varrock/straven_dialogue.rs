//! `StravenDialogue` (content/region/misthalin/varrock/quest/shieldofarrav/StravenDialogue.java).
//! Straven (644), at the Phoenix Gang's door: the Phoenix mission given at
//! Shield of Arrav stages 40 to 60 (`setStage(60)`, `phoenix-mission`), the
//! intelligence report taken for the weapons store key (`setStage(70)`,
//! `phoenix-gang`), the spare key and the gang member's small talk at 70 and
//! 100, and the VTAM brush-off otherwise. Defined by ShieldofArrav's
//! `newInstance`.
//!
//! Checked against fixtures/straven-dialogue (oracle/straven-dialogue),
//! which compiles the class with ShieldofArrav under the Shield of Arrav
//! overlay (oracle/shield-of-arrav/stand-ins); docs/shield-of-arrav.md has
//! the scope. Every call is a shared service ([`super::arrav`]). At stage 100
//! a Phoenix member with Heroes' Quest under way is handed to Heroes'
//! Quest's StravenDialogueFile
//! ([`crate::world::content::burthorpe::heroes_gang_files`]).
// The matches mirror the original's switch cases: a guard would fall through to the default arm.
#![allow(clippy::collapsible_match)]
use super::arrav::{self as a, npc, options, say};
use super::shield_of_arrav::{INTEL_REPORT, KEY, PHOENIX_GANG, PHOENIX_MISSION};
use crate::world::{
    content::{self, lumbridge::rune_mysteries::QuestCall},
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Straven.
pub const STRAVEN: i32 = 644;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.StravenDialogue",
    topic: "straven-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::shield_of_arrav::CLASS;

/// `StravenDialogue`, the registered prototype (ClassScanner: `StravenDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(StravenDialogue)
}

/// `StravenDialogue`.
pub struct StravenDialogue;

fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    a::stage(host, p)
}

impl StravenDialogue {
    /// `handleDefault(buttonId)`.
    fn handle_default<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            0 => {
                npc(host, this, &VTAM)?;
                this.set_stage(1);
            }
            1 => {
                say(host, this, &["Ok, sorry."])?;
                this.set_stage(2);
            }
            2 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    /// The mission's report (stage 60, `stage >= 200`).
    fn report<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
        match this.stage() {
            200 => {
                if !a::holds(host, p, INTEL_REPORT, 1)? {
                    say(host, this, &["I haven't managed to find the report yet..."])?;
                    this.set_stage(201);
                } else {
                    say(host, this, &["I have the intelligence report!"])?;
                    this.set_stage(204);
                }
            }
            201 => {
                let l = [
                    "You need to kill Johnny the Beard, who should be in the",
                    "Blue Moon Inn.",
                ];
                npc(host, this, &l)?;
                this.set_stage(202);
            }
            202 => {
                let l = [
                    "...I would guess. Not being a member of the Phoenix",
                    "Gang and all.",
                ];
                npc(host, this, &l)?;
                this.set_stage(203);
            }
            203 => this.end(host)?,
            204 => {
                npc(host, this, &["Let's see it then."])?;
                this.set_stage(205);
            }
            205 => {
                a::message(
                    host,
                    this,
                    &["You hand over the report. The man reads the report."],
                )?;
                this.set_stage(206);
            }
            206 => {
                npc(host, this, &["Yes. Yes, this is very good."])?;
                this.set_stage(207);
            }
            207 => {
                let l = [
                    "Ok! You can join the Phoenix Gang! I am Straven, one",
                    "of the gang leaders.",
                ];
                npc(host, this, &l)?;
                this.set_stage(208);
            }
            208 => {
                say(host, this, &["Nice to meet you."])?;
                this.set_stage(209);
            }
            209 => {
                npc(host, this, &["Take this key."])?;
                this.set_stage(210);
            }
            210 => {
                if a::remove(host, p, INTEL_REPORT, 1)? {
                    a::add_or_drop(host, p, KEY, 1)?;
                    a::item_message(host, this, KEY, "Straven hands you a key.")?;
                    a::quest(host, p, QuestCall::SetStage(70))?;
                    a::set_flag(host, p, PHOENIX_GANG)?;
                    this.set_stage(211);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Stages 70 and 100: the gang member.
    fn member<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        match this.stage() {
            10 => {
                if !a::holds(host, p, KEY, 1)? && !a::banks(host, p, KEY, 1)? {
                    say(host, this, &["I'm afraid I've lost the key you gave me..."])?;
                    this.set_stage(80);
                } else {
                    let l = [
                        "I've heard you've got some cool treasure in this place.",
                        "Any suggestions for where I can go thieving?",
                        "Where's the Black Arm Gang hideout?",
                    ];
                    options(host, this, &l)?;
                    this.set_stage(11);
                }
            }
            80 => {
                let l = [
                    "You really need to be more careful. We don't want",
                    "that key falling into the wrong hands. Ah well... Have",
                    "this spare. Don't lose THIS one.",
                ];
                npc(host, this, &l)?;
                this.set_stage(81);
            }
            81 => {
                a::add_or_drop(host, p, KEY, 1)?;
                a::item_message(host, this, KEY, "Straven hands you a key.")?;
                this.set_stage(82);
            }
            82 | 131 | 121 | 113 | 212 => this.end(host)?,
            11 => match button {
                1 => {
                    say(
                        host,
                        this,
                        &["I've heard you've got some cool treasures in this place..."],
                    )?;
                    this.set_stage(110);
                }
                2 => {
                    say(host, this, &["Any suggestions on where I can go thieving?"])?;
                    this.set_stage(120);
                }
                3 => {
                    let l = [
                        "Where's the Black Arm Gang hideout? I wanna go",
                        "sabotage 'em!",
                    ];
                    say(host, this, &l)?;
                    this.set_stage(130);
                }
                _ => {}
            },
            130 => {
                let l = [
                    "That would be a little tricky; their security is pretty",
                    "good.",
                ];
                npc(host, this, &l)?;
                this.set_stage(131);
            }
            120 => {
                let l = [
                    "You can always try the marketplace in Ardougne.",
                    "LOTS of opportunity there!",
                ];
                npc(host, this, &l)?;
                this.set_stage(121);
            }
            110 => {
                let l = [
                    "Oh yeah, we've all stolen some stuff in our time. Those",
                    "candelsticks down here, for example, were quite a",
                    "challenge to get out of the palace.",
                ];
                npc(host, this, &l)?;
                this.set_stage(111);
            }
            111 => {
                say(
                    host,
                    this,
                    &["And the shield of Arrav? I heard you got that!"],
                )?;
                this.set_stage(112);
            }
            112 => {
                let l = [
                    "Woah... thats a blast from the past! We stole that years",
                    "and years ago! We don't even have all the shield",
                    "anymore.",
                ];
                npc(host, this, &l)?;
                this.set_stage(113);
            }
            211 => {
                let l = [
                    "This key will give you access to our weapons supply",
                    "depot round the front of this building.",
                ];
                npc(host, this, &l)?;
                this.set_stage(212);
            }
            _ => Self::handle_default(host, this)?,
        }
        Ok(())
    }

    /// Stages 40 to 60: the mission offered.
    fn mission<H: content::Host>(
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let to = |s: i32| this.set_stage(s);
        match this.stage() {
            0 => {
                npc(host, this, &VTAM)?;
                to(1);
            }
            1 => {
                let l = [
                    "I know who you are!",
                    "How do I get a job with the VTAM corporation?",
                    "Why not?",
                ];
                options(host, this, &l)?;
                to(2);
            }
            2 => match button {
                1 => {
                    say(host, this, &["I know who you are!"])?;
                    to(10);
                }
                2 => {
                    say(
                        host,
                        this,
                        &["How do I get a job with the VTAM corporation?"],
                    )?;
                    to(20);
                }
                3 => {
                    say(host, this, &["Why not?"])?;
                    to(30);
                }
                _ => {}
            },
            10 => {
                npc(host, this, &["Really?"])?;
                to(11);
            }
            11 => {
                npc(host, this, &["Well?"])?;
                to(12);
            }
            12 => {
                npc(host, this, &["Who are we then?"])?;
                to(13);
            }
            13 => {
                let l = [
                    "This is the headquarters of the Phoenix Gang, the most",
                    "powerful crime syndicate this city has ever seen!",
                ];
                say(host, this, &l)?;
                to(14);
            }
            14 => {
                let l = [
                    "No, this is a legitimate business run by legitimate",
                    "businessmen.",
                ];
                npc(host, this, &l)?;
                to(15);
            }
            15 => {
                let l = [
                    "Supposing we were this crime gang however, what would",
                    "you want with us?",
                ];
                npc(host, this, &l)?;
                to(16);
            }
            16 => {
                let l = [
                    "I'd like to offer you my services.",
                    "I want nothing. I was just making sure you were them.",
                ];
                options(host, this, &l)?;
                to(17);
            }
            17 => match button {
                1 => {
                    say(host, this, &["I'd like to offer you my services."])?;
                    to(41);
                }
                2 => {
                    say(
                        host,
                        this,
                        &["I want nothing. I was just making sure you were them."],
                    )?;
                    to(18);
                }
                _ => {}
            },
            18 => {
                npc(
                    host,
                    this,
                    &["Well then get lost and stop wasting my time."],
                )?;
                to(19);
            }
            19 => {
                npc(host, this, &["...if you know what's good for you."])?;
                to(40);
            }
            40 | 21 | 31 => this.end(host)?,
            41 => {
                npc(
                    host,
                    this,
                    &["You mean you'd like to join the Phoenix Gang?"],
                )?;
                to(42);
            }
            42 => {
                let l = [
                    "well obviously I can't speak for them, but the Phoenix",
                    "Gang doesn't let people join just like that.",
                ];
                npc(host, this, &l)?;
                to(43);
            }
            43 => {
                npc(host, this, &["You can't be too careful, you understand."])?;
                to(44);
            }
            44 => {
                let l = [
                    "Generally someone has to prove their loyalty before",
                    "they can join.",
                ];
                npc(host, this, &l)?;
                to(45);
            }
            45 => {
                say(host, this, &["How would I go about doing that?"])?;
                to(46);
            }
            46 => {
                npc(host, this, &["Obviously, I would have no idea about that."])?;
                to(47);
            }
            47 => {
                let l = [
                    "Although having said that, a rival gang of ours, er,",
                    "theirs, called the Black Arm Gang is supposedly meeting",
                    "a contact from Port Sarim today in the Blue Moon",
                    "Inn.",
                ];
                npc(host, this, &l)?;
                to(48);
            }
            48 => {
                let l = [
                    "The Blue Moon Inn is just by the south entrance to",
                    "this city, and supposedly the name of the contact is",
                    "Jonny the Beard.",
                ];
                npc(host, this, &l)?;
                to(49);
            }
            49 => {
                let l = [
                    "OBVIOUSLY I know NOTHING about the dealing",
                    "of the Phoenix Gang, but I bet if SOMEBODY were",
                    "to kill him and bring back his intelligence report, they",
                    "would be considered loyal enough to join.",
                ];
                npc(host, this, &l)?;
                to(50);
            }
            50 => {
                say(host, this, &["Ok, I'll get right on it."])?;
                to(51);
            }
            51 => {
                a::quest(host, p, QuestCall::SetStage(60))?;
                a::set_flag(host, p, PHOENIX_MISSION)?;
                this.end(host)?;
            }
            20 => {
                let l = [
                    "Get a copy of the Varrock Herald. If we have any",
                    "positions right now, they'll be advertised in there.",
                ];
                npc(host, this, &l)?;
                to(21);
            }
            30 => {
                npc(host, this, &["Sorry. That's classified information."])?;
                to(31);
            }
            _ => Self::handle_default(host, this)?,
        }
        Ok(())
    }
}

const VTAM: [&str; 2] = [
    "Hey! You can't go in there. Only authories personnel",
    "of the VTAM Corporation are allowed beyond this point.",
];

impl<H: content::Host> PluginBody<H> for StravenDialogue {
    fn class_name(&self) -> &str {
        "StravenDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![STRAVEN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, StravenDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = a::player_of(this)?;
        a::quest(host, &p, QuestCall::Get)?;
        let s = stage(host, &p)?;
        let gang = |host: &mut H| -> Result<()> {
            if a::is_phoenix(host, &p)? {
                npc(host, this, &["Greetings fellow gang member."])?;
                this.set_stage(10);
            } else {
                a::dispatch_message(host, &p, "I wouldn't talk to him if I was you.")?;
                this.end(host)?;
            }
            Ok(())
        };
        match s {
            100 => {
                if a::is_phoenix(host, &p)? {
                    let heroes = a::heroes_stage(host, &p)?;
                    if 0 < heroes && a::quest_stage_again(host, &p, a::HEROES_QUEST)? < 100 {
                        // `openDialogue(player, new StravenDialogueFile(), npc)`, then `break`.
                        let file =
                            crate::world::content::burthorpe::heroes_gang_files::straven_file::<H>(
                            )?;
                        crate::world::content::burthorpe::heroes_gang_files::open(
                            host, this, file,
                        )?;
                        return Ok(true);
                    }
                }
                gang(host)?;
            }
            70 => gang(host)?,
            60 => {
                if a::is_phoenix_mission(host, &p)? {
                    npc(host, this, &["How's your little mission going?"])?;
                    this.set_stage(200);
                } else {
                    say(host, this, &["What's through the door?"])?;
                    this.set_stage(100);
                }
            }
            _ => say(host, this, &["What's through the door?"])?,
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = a::player_of(this)?;
        if stage(host, &p)? == 60 && this.stage() >= 200 {
            Self::report(host, this, &p)?;
            return Ok(true);
        }
        match stage(host, &p)? {
            100 | 70 => Self::member(host, this, &p, button)?,
            60 | 50 | 40 => Self::mission(host, this, &p, button)?,
            _ => match this.stage() {
                0 => {
                    npc(host, this, &VTAM)?;
                    this.set_stage(1);
                }
                1 => {
                    say(host, this, &["Ok, sorry."])?;
                    this.set_stage(2);
                }
                2 => this.end(host)?,
                _ => {}
            },
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
