//! `KlarenseDialogue` (content/region/asgarnia/portsarim/dialogue/KlarenseDialogue.java).
//! Klarense (744), Port Sarim's docks: the Lady Lumbridge's topics before
//! Dragon Slayer, the ship sold for 2,000 coins at stage 20 (the saved quest
//! data's "ship" attribute), the greeting once the ship is bought, the ship
//! disowned at 100, and with a second argument (PortsObjectPlugin's
//! gangplank) "Hey, stay off my ship!".
//!
//! Checked against fixtures/klarense-dialogue (oracle/klarense-dialogue), the
//! class compiled with the original Quest, QuestRepository and DragonSlayer
//! under the quest kit's overlay; docs/dragon-slayer.md has the scope. The
//! saved quest data is world::content::varrock::ds_data's service.
use crate::world::{
    content::{
        self, Container,
        java_plugin::{self, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::{dragon_slayer::DRAGON_SLAYER, ds_data},
    },
    dialogue::{self as d, Arg, Error, FacialExpression as F, Plugin, PluginBody, Result},
};

/// `getIds()`: Klarense.
pub const KLARENSE: i32 = 744;
/// `COINS`: 2,000 coins.
pub const COINS: (i32, i32) = (995, 2000);

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.portsarim.dialogue.KlarenseDialogue",
    topic: "klarense-dialogue",
    live: true,
};

/// `KlarenseDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(KlarenseDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, l: &[&str]) -> Result<()> {
    java_plugin::npc(host, this, Some(e), &lines(l))
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, l: &[&str]) -> Result<()> {
    java_plugin::player(host, this, Some(e), &lines(l))
}
fn stage<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, DRAGON_SLAYER, QuestCall::Stage)
}

/// `KlarenseDialogue`.
pub struct KlarenseDialogue;

impl KlarenseDialogue {
    fn stage_100<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            0 | 3 => this.end(host)?,
            -1 => {
                let l = [
                    "No, it's not. It may, to the untrained eye, at first",
                    "appear to be the Lady Lumbridge, but it is definitely",
                    "not. It's my new ship. It just happens to look slightly",
                    "similar, is all.",
                ];
                npc(host, this, F::Suspicious, &l)?;
                this.set_stage(1);
            }
            1 => {
                let l = [
                    "It has Lady Lumbridge pained out and 'Klarense's",
                    "Cruiser' painted over it!",
                ];
                say(host, this, F::Annoyed, &l)?;
                this.set_stage(2);
            }
            2 => {
                let l = ["Nope, you're mistaken. It's my new boat."];
                npc(host, this, F::Suspicious, &l)?;
                this.set_stage(3);
            }
            _ => {}
        }
        Ok(())
    }

    fn stage_20<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<bool> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            0 | 12 => this.end(host)?,
            1 => {
                let l = ["Would you take me to Crandor when she's ready?"];
                say(host, this, F::Asking, &l)?;
                next(2);
            }
            2 => {
                let l = ["Crandor? You're joking, right?"];
                npc(host, this, F::ExtremelyShocked, &l)?;
                next(3);
            }
            3 => {
                say(host, this, F::Neutral, &["No. I want to go to Crandor."])?;
                next(4);
            }
            4 => {
                npc(host, this, F::Worried, &["Then you must be crazy."])?;
                next(5);
            }
            5 => {
                let l = [
                    "That island is surrounded by reefs that would rip this",
                    "ship to shreds. Even if you found a map, you'd need",
                    "an experienced captain to stand a chance of getting",
                    "through",
                ];
                npc(host, this, F::Neutral, &l)?;
                next(6);
            }
            6 => {
                let l = [
                    "even if you gould get to it, there's no way I'm going",
                    "any closer to that dragon than I have to. They say it",
                    "can destroy whole ships with one bite.",
                ];
                npc(host, this, F::Neutral, &l)?;
                next(7);
            }
            7 => {
                say(host, this, F::Neutral, &["I'd like to buy her."])?;
                next(8);
            }
            8 => {
                let l = [
                    "Of course! I'm sure the work needed to do on it",
                    "wouldn't be too expensive.",
                ];
                npc(host, this, F::Happy, &l)?;
                next(9);
            }
            9 => {
                let l = [
                    "How does, 2,000 gold sound? I'll even throw in my",
                    "cabin boy, Jenkins, for free! He'll swab the decks and",
                    "splice the mainsails for you!",
                ];
                npc(host, this, F::Happy, &l)?;
                next(10);
            }
            10 => {
                say(host, this, F::Happy, &["Yep, sounds good."])?;
                next(11);
            }
            11 => {
                let p = this.player().ok_or(Error::Null)?;
                let coins =
                    content::lumbridge::tutors::Host::constant_item(host, COINS.0, COINS.1)?;
                let inv = Container::Inventory;
                if !content::Services::container_contains_item(host, &p, inv, &coins)? {
                    let l = ["...except I don't have that kind of money on me..."];
                    say(host, this, F::HalfGuilty, &l)?;
                    next(12);
                } else {
                    if !content::Services::container_contains_item(host, &p, inv, &coins)? {
                        this.end(host)?;
                        return Ok(false);
                    }
                    if content::Services::container_remove(host, &p, inv, &coins)? {
                        npc(host, this, F::Happy, &["Okey dokey, she's all yours!"])?;
                        ds_data::Host::set_ds_attribute(host, &p, "ship", true)?;
                        next(12);
                    }
                }
            }
            _ => {}
        }
        Ok(true)
    }

    fn topics<H: content::Host>(&self, host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            0 | 11 | 24 | 30 | 400 => this.end(host)?,
            1 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let o = [
                    "Do you know when she will be seaworthy?",
                    "Why is she damaged?",
                    "Ah, well, never mind.",
                ];
                interpreter.send_options(host, Some(d::text("Select an Option")), &lines(&o))?;
                next(2);
            }
            2 => match button {
                1 => {
                    let l = ["Do you know when she will be seaworthy?"];
                    say(host, this, F::Asking, &l)?;
                    next(10);
                }
                2 => {
                    say(host, this, F::Asking, &["Why is she damaged?"])?;
                    next(20);
                }
                3 => {
                    say(host, this, F::HalfGuilty, &["Ah, well, never mind."])?;
                    next(30);
                }
                _ => {}
            },
            10 => {
                let l = [
                    "No, not really. Port Sarim's shipbuilders aren't very",
                    "efficient so it could be quite a while.",
                ];
                npc(host, this, F::HalfGuilty, &l)?;
                next(11);
            }
            20 => {
                let l = [
                    "Oh, there was no particular accident. It's just years of",
                    "wear and tear.",
                ];
                npc(host, this, F::HalfGuilty, &l)?;
                next(21);
            }
            21 => {
                let l = [
                    "The Lady Lumbridge is an old Crandorian fishing ship -",
                    "the last one of her kind, as far as I know. That kind of",
                    "ship was always mightily manoeuvrable, but not too",
                    "tough.",
                ];
                npc(host, this, F::Neutral, &l)?;
                next(22);
            }
            22 => {
                let l = [
                    "She happened to be somewhere else when Crandor was",
                    "destroyed, and she's had several owners since then. Not",
                    "all of them have looked after her too well,",
                ];
                npc(host, this, F::Neutral, &l)?;
                next(23);
            }
            23 => {
                let l = ["but once she's patched up, she'll be good as new!"];
                npc(host, this, F::Neutral, &l)?;
                next(24);
            }
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for KlarenseDialogue {
    fn class_name(&self) -> &str {
        "KlarenseDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KLARENSE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, KlarenseDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        java_plugin::npc_arg(this, args)?;
        // `quest = player.getQuestRepository().getQuest(DRAGON_SLAYER)`.
        let p = this.player().ok_or(Error::Null)?;
        content::lumbridge::rune_mysteries::Host::rune_quest(
            host,
            &p,
            DRAGON_SLAYER,
            QuestCall::Get,
        )?;
        if args.len() > 1 {
            let l = ["Hey, stay off my ship! That's private property!"];
            npc(host, this, F::Angry, &l)?;
            this.set_stage(0);
            return Ok(true);
        }
        if stage(host, this)? == 100 {
            this.player_lines(host, &lines(&["Hey, that's my ship!"]))?;
            this.set_stage(-1);
            return Ok(true);
        }
        if ds_data::Host::ds_attribute(host, &p, "ship")? {
            let l = [
                "Hello, captain! Here to inspect your new ship? Just a",
                "little work and she'll be seaworthy again.",
            ];
            npc(host, this, F::Neutral, &l)?;
            this.set_stage(400);
            return Ok(true);
        }
        let l = [
            "So, are you interested in buying the Lady Lumbridge?",
            "Now, I'll be straight with you: she's not quite seaworthy",
            "right now, but give her a bit of work and she'll be the",
            "nippiest ship this side of Port Khazard.",
        ];
        npc(host, this, F::Neutral, &l)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        if this.stage() == 400 {
            this.end(host)?;
            return Ok(true);
        }
        match stage(host, this)? {
            100 => self.stage_100(host, this)?,
            20 => return self.stage_20(host, this),
            _ => self.topics(host, this, button)?,
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
