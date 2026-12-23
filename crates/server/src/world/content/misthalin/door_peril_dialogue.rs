//! `DoorPerilDialogue` (content/region/misthalin/quest/priestinperil/DoorPerilDialogue.java).
//! The voice behind the Paterdomus temple's door (key 54584), which
//! PriestInPerilOptionPlugin's knock opens with the door: at stage 10 the
//! monks' ruse that sends the player after the dog (stage 11), at 12 their
//! laughter, and from 13 the door swinging open (`handleDoor`).
//!
//! Checked against fixtures/door-peril-dialogue (oracle/door-peril-dialogue
//! compiles it unchanged with the option handler and the PriestInPeril quest
//! class under the quest kit's overlay; docs/priest-in-peril.md). Quest calls
//! are the quest framework's (`rune_mysteries::Host::rune_quest`); the door
//! is `priest_in_peril_option_plugin::Host::pip_handle_door`.
use std::sync::Mutex;

use crate::world::{
    content::{
        self, SceneryRef,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        misthalin::{
            priest_in_peril::PRIEST_IN_PERIL, priest_in_peril_option_plugin::Host as Doors,
        },
    },
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `getIds()`: the dialogue's key (no NPC has it).
pub const KEY: i32 = 54584;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.quest.priestinperil.DoorPerilDialogue",
    topic: "door-peril-dialogue",
    live: true,
};

/// `DoorPerilDialogue`, the registered prototype (ClassScanner: `DoorPerilDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DoorPerilDialogue::default())
}

/// `DoorPerilDialogue`, with its `door` field (null until `open`).
#[derive(Default)]
pub struct DoorPerilDialogue {
    door: Mutex<Option<SceneryRef>>,
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogue(lines...)`.
fn plain<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
/// `interpreter.sendDialogues(player, HALF_GUILTY, lines...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(F::HalfGuilty), &lines(l))?;
    Ok(())
}
fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, PRIEST_IN_PERIL, call)
}

impl<H: content::Host> PluginBody<H> for DoorPerilDialogue {
    fn class_name(&self) -> &str {
        "DoorPerilDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KEY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DoorPerilDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // door = (Scenery) args[0].
        let door = match args.first().ok_or(Error::Index)? {
            Arg::Null => None,
            Arg::Object("Scenery", value) => {
                Some(*value.downcast_ref::<SceneryRef>().ok_or(Error::Cast)?)
            }
            _ => return Err(Error::Cast),
        };
        *self.door.lock().unwrap() = door;
        let p = player_of(this)?;
        if quest(host, &p, QuestCall::Stage)? == 10 {
            let l = [
                "You knock at the door...You hear a voice from inside.",
                "Who are you, and what do you want?",
            ];
            plain(host, this, &l)?;
            this.set_stage(0);
        }
        if quest(host, &p, QuestCall::Stage)? == 12 {
            let l = [
                "You knock at the door...You hear a voice from inside.",
                "You again?",
                "What do you want now?",
            ];
            plain(host, this, &l)?;
            this.set_stage(11);
        }
        if quest(host, &p, QuestCall::Stage)? >= 13 {
            let l = ["You knock at the door...The door swings open as you knock."];
            plain(host, this, &l)?;
            this.set_stage(20);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                say(host, this, &["Ummmm....."])?;
                this.set_stage(1);
            }
            1 => {
                say(host, this, &["Roald sent me to check on Drezel."])?;
                this.set_stage(2);
            }
            2 => {
                let l = [
                    "(Psst... Hey... Who's Roald? Who's Drezel?)(Uh... isn't Drezel that",
                    "dude upstairs? Oh, wait, Roald's the King of Varrock right?)(He is???",
                    "Aw man... Hey, you deal with this okay?) He's just coming! Wait a",
                    "second!Hello, my name is Drevil. (Drezel!) I mean Drezel.",
                ];
                plain(host, this, &l)?;
                this.set_stage(3);
            }
            3 => {
                let l = [
                    "Well, as I say, the King sent me to make sure",
                    "everything's okay with you.",
                ];
                say(host, this, &l)?;
                this.set_stage(4);
            }
            4 => {
                let l = ["And, uh, what would you do if everything wasn't okay with me?"];
                plain(host, this, &l)?;
                this.set_stage(5);
            }
            5 => {
                let l = ["I'm not sure. Ask you what help you need I suppose."];
                say(host, this, &l)?;
                this.set_stage(6);
            }
            6 => {
                let l = [
                    "Ah, good, well, I don't think... (Psst... hey... the dog!) OH! Yes, of",
                    "course! Will you do me a favour adventurer?",
                ];
                plain(host, this, &l)?;
                this.set_stage(7);
            }
            7 => {
                say(host, this, &["Sure. I'm a helpful person!"])?;
                this.set_stage(8);
            }
            8 => {
                let l = [
                    "HAHAHAHA! Really? Thanks buddy! You see that mausoleum out",
                    "there? There's a horrible big dog underneath it that I'd like you to",
                    "kill for me! It's been really bugging me! Barking all the time and",
                    "stuff! Please kill it for me buddy!",
                ];
                plain(host, this, &l)?;
                this.set_stage(9);
            }
            9 => {
                say(host, this, &["Okey-dokey, one dead dog coming up."])?;
                this.set_stage(10);
            }
            10 => {
                let p = player_of(this)?;
                quest(host, &p, QuestCall::SetStage(11))?;
                this.end(host)?;
            }
            11 => {
                say(host, this, &["I killed that dog for you."])?;
                this.set_stage(12);
            }
            12 => {
                let l = [
                    "HAHAHAHAHA! Really? Hey, that's great! Yeah thanks a lot buddy!",
                    "HAHAHAHAHAHA",
                ];
                plain(host, this, &l)?;
                this.set_stage(13);
            }
            13 => {
                say(host, this, &["What's so funny?"])?;
                this.set_stage(14);
            }
            14 => {
                let l = [
                    "HAHAHAHA nothing buddy! We're just so grateful to you!",
                    "HAHAHA Yeah, maybe you should go tell the King what a great job",
                    "you did buddy! HAHAHA",
                ];
                plain(host, this, &l)?;
                this.set_stage(15);
            }
            15 => this.end(host)?,
            20 => {
                this.end(host)?;
                let p = player_of(this)?;
                let door = (*self.door.lock().unwrap()).ok_or(Error::Null)?;
                Doors::pip_handle_door(host, &p, &door)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
