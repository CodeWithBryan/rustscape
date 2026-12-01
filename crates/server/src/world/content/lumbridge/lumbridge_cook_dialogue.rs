//! `LumbridgeCookDialogue`
//! (content/region/misthalin/lumbridge/quest/cooksassistant/LumbridgeCookDialogue.kt).
//! The Lumbridge cook (278), the dialogue of Cook's Assistant: before the
//! quest the options and the start (`getQuest(COOKS_ASSISTANT).start`),
//! during it the hand-ins of milk, flour and egg (saved attributes and the
//! item's removal), the finish (`end()` then `getQuest(...).finish`, the
//! reward screen), after it the options, and The Lost Tribe's branch at its
//! stage 10 (which sets that quest's stage to 20).
//!
//! The first port of the quest-content kit (docs/quest-kit.md). Checked
//! against fixtures/cooks-assistant (oracle/cooks-assistant), which compiles
//! this class with the original Quest, QuestRepository and CooksAssistant;
//! docs/cooks-assistant.md has the scope. Every quest call goes through the
//! quest framework ([`quest_call`] over a [`quests::Host`]); a dialogue never
//! reads a stage from the save directly.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
    quests::{self, quest, repository},
};
use std::sync::atomic::{AtomicBool, Ordering};

/// `LumbridgeCookDialogue.getIds()`: the cook.
pub const COOK: i32 = 278;
/// The class's item fields.
pub const EMPTY_BUCKET: i32 = 1925;
pub const MILK: i32 = 1927;
pub const EMPTY_POT: i32 = 1931;
pub const FLOUR: i32 = 1933;
pub const EGG: i32 = 1944;
/// `Quests.COOKS_ASSISTANT`.
pub const COOKS_ASSISTANT: &str = "COOKS_ASSISTANT";
/// `Quests.THE_LOST_TRIBE`.
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.cooksassistant.LumbridgeCookDialogue",
    topic: "cooks-assistant",
    live: true,
};

/// A call on `player.questRepository.getQuest(quest)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestCall {
    /// `getStage(player)`.
    Stage,
    /// `setStage(player, stage)`.
    SetStage(i32),
    /// `start(player)`.
    Start,
    /// `finish(player)`.
    Finish,
}

/// The calls LumbridgeCookDialogue.kt makes outside the dialogue library
/// that no other content trait has. Attributes and the inventory are the
/// dialogue DSL host's `attribute_bool`, the dialogue host's `new_item` and
/// the Lumbridge tutors' `inventory_contains`/`inventory_remove`.
pub trait Host: content::Services {
    /// `player.questRepository.getQuest(quest)` (`quest` is the Quests
    /// constant's name) and `call` on it: `None` when `getQuest` answers
    /// null (nothing is called), else the stage for [`QuestCall::Stage`] and
    /// 0 for the others. Hosts answer it with [`quest_call`] over their quest
    /// framework host.
    fn cook_quest(
        &mut self,
        player: &NodeHandle,
        quest: &str,
        call: QuestCall,
    ) -> Result<Option<i32>>;
    /// `player.setAttribute("/save:" + key, value)`: GameAttributes stores
    /// the key without the prefix (and saves it).
    fn cook_saved_attribute(&mut self, player: &NodeHandle, key: &str, value: bool) -> Result<()>;
}

/// [`Host::cook_quest`] over the quest framework: `QuestRepository.getQuest`
/// (`QUESTS.get`), then the call on the quest object.
pub fn quest_call(
    h: &mut dyn quests::Host,
    me: quests::Player,
    quest: &str,
    call: QuestCall,
) -> quests::Result<Option<i32>> {
    let ordinal = quests::quest_ordinal(quest)
        .ok_or_else(|| quests::Error::Binding(format!("no Quests constant {quest}")))?;
    let Some(object) = repository::get_quest(h, ordinal) else {
        return Ok(None);
    };
    let definition = object.definition().clone();
    match call {
        // getStage is final in the original's use (no registered class
        // overrides it: quests::table), so it is the base body.
        QuestCall::Stage => quest::get_stage(h, &definition, me).map(Some),
        // setStage is virtual: a class's override (or a NotPorted object's
        // named refusal) runs, not the base body.
        QuestCall::SetStage(stage) => object.set_stage(h, me, stage).map(|()| Some(0)),
        QuestCall::Start => object.start(h, me).map(|()| Some(0)),
        QuestCall::Finish => object.finish(h, me).map(|()| Some(0)),
    }
}

/// A failure of the quest framework as the dialogue library's.
pub fn dialogue_error(error: quests::Error) -> Error {
    match error {
        quests::Error::Null => Error::Null,
        quests::Error::Cast => Error::Cast,
        quests::Error::Binding(m) => Error::Binding(m),
        other => Error::Binding(format!("{other:?}")),
    }
}

/// `LumbridgeCookDialogue`, the registered prototype (ClassScanner:
/// `LumbridgeCookDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeCookDialogue::default())
}

/// `LumbridgeCookDialogue` and its `gave` field (`leftoverItems` is always
/// "" when stage 151 reads it: Kotlin's `leftoverItems = "".also { ... }`
/// assigns after the block).
#[derive(Default)]
pub struct LumbridgeCookDialogue {
    gave: AtomicBool,
}

/// `player?.questRepository?.getQuest(quest)?.getStage(player)`.
fn stage<H: content::Host>(host: &mut H, this: &Plugin<H>, quest: &str) -> Result<Option<i32>> {
    match this.player() {
        Some(p) => host.cook_quest(&p, quest, QuestCall::Stage),
        None => Ok(None),
    }
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `player.getAttribute(key, false)`.
fn attr<H: content::Host>(host: &mut H, this: &Plugin<H>, key: &str) -> Result<bool> {
    let p = player_of(this)?;
    host.attribute_bool(&p, key, false)
}

/// `player.inventory.contains(id, 1)`.
fn holds<H: content::Host>(host: &mut H, this: &Plugin<H>, id: i32) -> Result<bool> {
    let p = player_of(this)?;
    content::lumbridge::tutors::Host::inventory_contains(host, &p, id, 1)
}

/// `player.inventory.remove(Item(id))`.
fn remove<H: content::Host>(host: &mut H, this: &Plugin<H>, id: i32) -> Result<()> {
    let p = player_of(this)?;
    let item = d::Host::new_item(host, id)?;
    content::lumbridge::tutors::Host::inventory_remove(host, &p, &item)?;
    Ok(())
}

const KNOW: &str = "Actually, I know where to find this stuff.";
const THANKS: &str = "I've got all the information I need. Thanks.";
const SAVED: [&str; 2] = [
    "You've brought me everything I need! I am saved!",
    "Thank you!",
];
const WORRIED: [&str; 3] = [
    "Thanks for the ingredients you have got so far, please get",
    "the rest quickly. I'm running out of time! The Duke",
    "will throw me into the streets!",
];
const REMIND: [&str; 2] = [
    "I'll get right on it.",
    "Can you remind me how to find these things again?",
];

/// DialoguePlugin's `player(String...)` (`None`) and `player(FacialExpression, String...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, e: Option<F>, l: &[&str]) -> Result<()> {
    match e {
        None => this.player_lines(host, &j::lines(l))?,
        Some(_) => this.player_expr(host, e, &j::lines(l))?,
    };
    Ok(())
}
/// DialoguePlugin's `npc(String...)` (`None`) and `npc(FacialExpression, String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, e: Option<F>, l: &[&str]) -> Result<()> {
    match e {
        None => this.npc_lines(host, &j::lines(l))?,
        Some(_) => this.npc_expr(host, e, &j::lines(l))?,
    };
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &j::lines(l))?;
    Ok(())
}

impl LumbridgeCookDialogue {
    /// Stage 100's hand-in of one ingredient.
    fn hand_in<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        key: &str,
        line: &str,
        id: i32,
    ) -> Result<()> {
        let p = player_of(this)?;
        host.cook_saved_attribute(&p, key, true)?;
        say(host, this, Some(F::Happy), &[line])?;
        remove(host, this, id)?;
        self.gave.store(true, Ordering::Relaxed);
        this.set_stage(100);
        Ok(())
    }

    /// "You've brought me everything I need!", all_submitted and stage 200.
    fn all_submitted<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        npc(host, this, Some(F::Happy), &SAVED)?;
        let p = player_of(this)?;
        host.cook_saved_attribute(&p, "cooks_assistant:all_submitted", true)?;
        this.set_stage(200);
        Ok(())
    }

    /// `handle` while The Lost Tribe is at stage 10.
    fn lost_tribe<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<bool> {
        match this.stage() {
            0 => {
                let l = [
                    "Last night I was in the kitchen and I heard a noise",
                    "from the cellar. I opened the trapdoor and saw a",
                    "creature dart into a hole in the wall.",
                ];
                npc(host, this, None, &l)?;
                this.increment();
            }
            1 => {
                let l = [
                    "It looked a bit like a goblin, but it had big bulging eyes.",
                    "It wasn't wearing armour, but it had this odd helmet",
                    "with a light on it.",
                ];
                npc(host, this, None, &l)?;
                this.increment();
            }
            2 => {
                let l = [
                    "The tunnel was too dark for me to follow it, so I went",
                    "to tell the Duke. But when we went down to the cellar",
                    "the hole had been blocked up, and no one believes me.",
                ];
                npc(host, this, None, &l)?;
                this.increment();
            }
            3 => {
                say(host, this, None, &["I believe you."])?;
                this.increment();
            }
            4 => {
                // The template reads player.username before the dialogue.
                let p = player_of(this)?;
                let name = d::Host::username(host, &p)?
                    .map_or_else(|| "null".to_string(), |u| String::from_utf16_lossy(&u));
                let first = format!("Thank you, {name}! If you can convince the Duke");
                let l = [
                    first.as_str(),
                    "I'm telling the truth then we can get to the bottom of",
                    "this mystery.",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(1000);
                host.cook_quest(&p, THE_LOST_TRIBE, QuestCall::SetStage(20))?
                    .ok_or(Error::Null)?;
            }
            // Unreachable in the original (stage 4 goes to 1000, which this
            // branch does not handle), kept as written.
            5 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }

    /// The menu of stages 60 and 80.
    fn where_menu<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        last: &str,
    ) -> Result<()> {
        let l = [
            "Where do I find some flour?",
            "How about milk?",
            "And eggs? Where are they found?",
            last,
        ];
        options(host, this, &l)?;
        this.increment();
        Ok(())
    }

    /// Its answers (stages 61 and 81).
    fn where_answer<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        button: i32,
        last: &str,
    ) -> Result<()> {
        let n = Some(F::Neutral);
        match button {
            1 => {
                let l = [
                    "There is a Mill fairly close, go North and then West.",
                    "Mill Lane Mill is just off the road to Draynor. I",
                    "usually get my flour from there.",
                ];
                npc(host, this, n, &l)?;
                this.set_stage(70);
            }
            2 => {
                let l = [
                    "There is a cattle field on the other side of the river,",
                    "just across the road from the Groats' Farm.",
                ];
                npc(host, this, n, &l)?;
                this.set_stage(71);
            }
            3 => {
                let l = [
                    "I normally get my eggs from the Groats' farm, on the",
                    "other side of the river.",
                ];
                npc(host, this, n, &l)?;
                this.set_stage(73);
            }
            4 => {
                say(host, this, n, &[last])?;
                this.set_stage(1000);
            }
            _ => {}
        }
        Ok(())
    }

    /// Stage 100: hand in what the player holds, then the cook's answer.
    fn check<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        if !attr(host, this, "cooks_assistant:milk_submitted")? && holds(host, this, MILK)? {
            let key = "cooks_assistant:milk_submitted";
            return self.hand_in(host, this, key, "Here's a bucket of milk.", MILK);
        }
        if !attr(host, this, "cooks_assistant:flour_submitted")? && holds(host, this, FLOUR)? {
            let key = "cooks_assistant:flour_submitted";
            return self.hand_in(host, this, key, "Here's a pot of flour.", FLOUR);
        }
        if !attr(host, this, "cooks_assistant:egg_submitted")? && holds(host, this, EGG)? {
            let key = "cooks_assistant:egg_submitted";
            return self.hand_in(host, this, key, "Here's a fresh egg.", EGG);
        }
        if self.gave.load(Ordering::Relaxed) {
            let some = "cooks_assistant:submitted_some_items";
            if !attr(host, this, some)? {
                let p = player_of(this)?;
                host.cook_saved_attribute(&p, some, true)?;
            }
            if attr(host, this, "cooks_assistant:milk_submitted")?
                && attr(host, this, "cooks_assistant:flour_submitted")?
                && attr(host, this, "cooks_assistant:egg_submitted")?
            {
                self.all_submitted(host, this)?;
            } else {
                npc(host, this, Some(F::Worried), &WORRIED)?;
                this.set_stage(151);
            }
        } else if !attr(host, this, "cooks_assistant:submitted_some_items")? {
            let l = ["I haven't gotten any of them yet, I'm still looking."];
            say(host, this, Some(F::Neutral), &l)?;
            this.set_stage(155);
        } else {
            options(host, this, &REMIND)?;
            this.set_stage(161);
        }
        Ok(())
    }

    /// Stage 151: what is still missing.
    fn leftover<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        let mut leftover = String::new();
        if !attr(host, this, "cooks_assistant:milk_submitted")? {
            leftover += "A bucket of milk. ";
        }
        if !attr(host, this, "cooks_assistant:flour_submitted")? {
            leftover += "A pot of flour. ";
        }
        if !attr(host, this, "cooks_assistant:egg_submitted")? {
            leftover += "An egg.";
        }
        if leftover.is_empty() {
            return self.all_submitted(host, this);
        }
        let l = j::lines(&["You still need to get:", &leftover]);
        this.send_dialogue(host, Some(&l))?;
        this.set_stage(160);
        Ok(())
    }

    /// The stages before the quest (0 to 51) and the ingredients' menu.
    fn before<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let (sad, happy, neutral, asking) = (
            Some(F::Sad),
            Some(F::Happy),
            Some(F::Neutral),
            Some(F::Asking),
        );
        let next = match this.stage() {
            0 => {
                let l = [
                    "What's wrong?",
                    "Can you make me a cake?",
                    "You don't look very happy.",
                    "Nice hat!",
                ];
                options(host, this, &l)?;
                1
            }
            1 => match button {
                1 => {
                    say(host, this, neutral, &["What's wrong?"])?;
                    10
                }
                2 => {
                    let l = ["You're a cook, why don't you bake me a cake?"];
                    say(host, this, asking, &l)?;
                    20
                }
                3 => {
                    say(host, this, neutral, &["You don't look very happy."])?;
                    30
                }
                4 => {
                    say(host, this, happy, &["Nice hat!"])?;
                    40
                }
                _ => return Ok(()),
            },
            10 => {
                let l = [
                    "Oh dear, oh dear, oh dear, I'm in a terrible terrible",
                    "mess! It's the Duke's birthday today, and I should be",
                    "making him a lovely big birthday cake.",
                ];
                npc(host, this, Some(F::Scared), &l)?;
                11
            }
            11 => {
                let l = [
                    "I've forgotten to buy the ingredients. I'll never get",
                    "them in time now. He'll sack me! What will I do? I have",
                    "four children and a goat to look after. Would you help",
                    "me? Please?",
                ];
                npc(host, this, sad, &l)?;
                12
            }
            12 => {
                let l = [
                    "I'm always happy to help a cook in distress.",
                    "I can't right now, Maybe later.",
                ];
                options(host, this, &l)?;
                13
            }
            13 => match button {
                1 => {
                    say(host, this, happy, &["Yes, I'll help you."])?;
                    50
                }
                2 => {
                    let l = ["No, I don't feel like it. Maybe later."];
                    say(host, this, Some(F::Annoyed), &l)?;
                    14
                }
                _ => return Ok(()),
            },
            14 => {
                let l = [
                    "Fine. I always knew you Adventurer types were callous",
                    "beasts. Go on your merry way!",
                ];
                npc(host, this, sad, &l)?;
                1000
            }
            20 => {
                npc(
                    host,
                    this,
                    sad,
                    &["*sniff* Don't talk to me about cakes..."],
                )?;
                21
            }
            21 => {
                say(host, this, neutral, &["What's wrong?"])?;
                10
            }
            30 => {
                let l = [
                    "No, I'm not. The world is caving in around me - I am",
                    "overcome by dark feelings of impending doom.",
                ];
                npc(host, this, sad, &l)?;
                31
            }
            31 => {
                let l = [
                    "What's wrong?",
                    "I'd take the rest of the day off if I were you.",
                ];
                options(host, this, &l)?;
                32
            }
            32 => match button {
                1 => {
                    say(host, this, neutral, &["What's wrong?"])?;
                    10
                }
                2 => {
                    let l = ["I'd take the rest of the day off if I were you."];
                    say(host, this, neutral, &l)?;
                    33
                }
                _ => return Ok(()),
            },
            33 => {
                let l = [
                    "No, that's the worst thing I could do. I'd get in terrible",
                    "trouble.",
                ];
                npc(host, this, sad, &l)?;
                34
            }
            34 => {
                say(
                    host,
                    this,
                    asking,
                    &["Well maybe you need to take a holiday..."],
                )?;
                35
            }
            35 => {
                let l = [
                    "That would be nice, but the Duke doesn't allow holidays",
                    "for core staff",
                ];
                npc(host, this, sad, &l)?;
                36
            }
            36 => {
                let l = [
                    "Hmm, why not run away to the sea and start a new",
                    "life as a Pirate?",
                ];
                say(host, this, Some(F::Suspicious), &l)?;
                37
            }
            37 => {
                let l = [
                    "My wife gets sea sick, and I have an irrational fear of",
                    "eyepatches. I don't see it working myself.",
                ];
                npc(host, this, sad, &l)?;
                38
            }
            38 => {
                say(host, this, neutral, &["I'm afraid I've run out of ideas."])?;
                39
            }
            39 => {
                npc(host, this, sad, &["I know I'm doomed."])?;
                21
            }
            40 => {
                let l = ["Er, thank you. It's a pretty ordinary cook's hat, really."];
                npc(host, this, sad, &l)?;
                41
            }
            41 => {
                let l = ["Still, it suits you. The trousers are pretty special too."];
                say(host, this, happy, &l)?;
                42
            }
            42 => {
                npc(
                    host,
                    this,
                    sad,
                    &["It's all standard-issue cook's uniform."],
                )?;
                43
            }
            43 => {
                let l = [
                    "The whole hat, apron, stripy trousers ensemble. It",
                    "works. It makes you looks like a real cook.",
                ];
                say(host, this, happy, &l)?;
                44
            }
            44 => {
                let l = [
                    "I AM a real cook! I haven't got time to be chatting",
                    "about culinary fashion. I'm in desperate need of help!",
                ];
                npc(host, this, Some(F::Angry), &l)?;
                21
            }
            50 => {
                let l = [
                    "Oh thank you, thank you. I need milk, an egg and",
                    "flour. I'd be very grateful if you can get them for me.",
                ];
                npc(host, this, happy, &l)?;
                // `player?.questRepository?.getQuest(COOKS_ASSISTANT)?.start(player!!)`.
                host.cook_quest(p, COOKS_ASSISTANT, QuestCall::Start)?;
                51
            }
            51 => {
                let l = ["So where do I find these ingredients then?"];
                say(host, this, neutral, &l)?;
                60
            }
            _ => return self.ingredients(host, this, button),
        };
        this.set_stage(next);
        Ok(())
    }

    /// Where to find the ingredients (stages 60 to 81).
    fn ingredients<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        button: i32,
    ) -> Result<()> {
        let (neutral, suspicious) = (Some(F::Neutral), Some(F::Suspicious));
        match this.stage() {
            60 => self.where_menu(host, this, KNOW)?,
            61 => self.where_answer(host, this, button, KNOW)?,
            70 => {
                // The pot check is evaluated before the dialogue is sent.
                let pot = if holds(host, this, EMPTY_POT)? {
                    "you've got one on you already."
                } else {
                    "there should be one on the table in here."
                };
                let third = format!("though, {pot}");
                let l = [
                    "Talk to Millie, she'll help, she's a lovely girl and a fine",
                    "Miler. Make sure you take a pot with you for the flour",
                    third.as_str(),
                ];
                npc(host, this, suspicious, &l)?;
                this.set_stage(80);
            }
            71 => {
                let l = [
                    "Talk to Gillie Groats, she looks after the Dairy cows -",
                    "she'll tell you everything you need to know about",
                    "milking cows!",
                ];
                npc(host, this, suspicious, &l)?;
                this.increment();
            }
            72 => {
                if holds(host, this, EMPTY_BUCKET)? {
                    let l = [
                        "You'll need an empty bucket for the milk itself. I do see",
                        "you've got a bucket with you already luckily!",
                    ];
                    npc(host, this, neutral, &l)?;
                } else {
                    let l = [
                        "You'll need an empty bucket for the milk itself. The",
                        "general store just north of the castle will sell you one",
                        "for a couple of coins.",
                    ];
                    npc(host, this, neutral, &l)?;
                }
                this.set_stage(80);
            }
            73 => {
                npc(host, this, neutral, &["But any chicken should lay eggs."])?;
                this.set_stage(80);
            }
            80 => self.where_menu(host, this, THANKS)?,
            81 => self.where_answer(host, this, button, THANKS)?,
            _ => {}
        }
        Ok(())
    }

    /// The stages during the quest, its finish, and after it (100 on).
    fn after<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let (sad, happy, neutral, asking) = (
            Some(F::Sad),
            Some(F::Happy),
            Some(F::Neutral),
            Some(F::Asking),
        );
        let next = match this.stage() {
            100 => return self.check(host, this),
            150 => {
                npc(host, this, Some(F::Worried), &WORRIED)?;
                151
            }
            151 => return self.leftover(host, this),
            155 => {
                let l = [
                    "Please get the ingredients quickly. I'm running out of",
                    "time! The Duke will throw me into the streets!",
                ];
                npc(host, this, Some(F::Worried), &l)?;
                156
            }
            156 => {
                let l = j::lines(&[
                    "You still need to get:",
                    "A bucket of milk. A pot of flour. An egg.",
                ]);
                this.send_dialogue(host, Some(&l))?;
                160
            }
            160 => {
                options(host, this, &REMIND)?;
                161
            }
            161 => match button {
                1 => {
                    say(host, this, neutral, &["I'll get right on it."])?;
                    1000
                }
                2 => {
                    let l = ["Can you remind me how to find these things again?"];
                    say(host, this, asking, &l)?;
                    60
                }
                _ => return Ok(()),
            },
            200 => {
                say(
                    host,
                    this,
                    happy,
                    &["So do I get to go to the Duke's Party?"],
                )?;
                201
            }
            201 => {
                let l = [
                    "I'm afraid not, only the big cheeses get to dine with the",
                    "Duke.",
                ];
                npc(host, this, sad, &l)?;
                202
            }
            202 => {
                let l = [
                    "Well, maybe one day I'll be important enough to sit on",
                    "the Duke's table.",
                ];
                say(host, this, neutral, &l)?;
                203
            }
            203 => {
                npc(
                    host,
                    this,
                    neutral,
                    &["Maybe, but I won't be holding my breath."],
                )?;
                204
            }
            204 => {
                this.end(host)?;
                // `player?.questRepository?.getQuest(COOKS_ASSISTANT)?.finish(player!!)`.
                host.cook_quest(p, COOKS_ASSISTANT, QuestCall::Finish)?;
                return Ok(());
            }
            300 => {
                let lost = host
                    .cook_quest(p, THE_LOST_TRIBE, QuestCall::Stage)?
                    .ok_or(Error::Null)?;
                if lost == 10 {
                    let l = ["Do you know what happened in the castle cellar?"];
                    say(host, this, None, &l)?;
                    600
                } else {
                    let l = [
                        "I am getting strong and mighty.",
                        "I keep on dying.",
                        "Can I use your range?",
                    ];
                    options(host, this, &l)?;
                    301
                }
            }
            301 => match button {
                1 => {
                    let l = ["I am getting strong and mighty. Grrr"];
                    say(host, this, happy, &l)?;
                    310
                }
                2 => {
                    say(host, this, sad, &["I keep on dying."])?;
                    320
                }
                3 => {
                    say(host, this, asking, &["Can I use your range?"])?;
                    330
                }
                _ => return Ok(()),
            },
            310 => {
                npc(host, this, happy, &["Glad to hear it!"])?;
                1000
            }
            320 => {
                let l = ["Ah, well, at least you keep coming back to life too!"];
                npc(host, this, happy, &l)?;
                1000
            }
            330 => {
                let l = [
                    "Go ahead! It's a very good range; it's better than most",
                    "other ranges.",
                ];
                npc(host, this, happy, &l)?;
                331
            }
            331 => {
                let l = [
                    "It's called the Cook-o-Matic 100 and it uses a combination",
                    "of state-of-the-art temperature regulation and magic.",
                ];
                npc(host, this, neutral, &l)?;
                332
            }
            332 => {
                let l = ["Will it mean my food will burn less often?"];
                say(host, this, asking, &l)?;
                333
            }
            333 => {
                let l = ["Well, that's what the salesman told us anyway..."];
                npc(host, this, neutral, &l)?;
                334
            }
            334 => {
                say(host, this, Some(F::Thinking), &["Thanks?"])?;
                1000
            }
            1000 => {
                this.end(host)?;
                return Ok(());
            }
            _ => return Ok(()),
        };
        this.set_stage(next);
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for LumbridgeCookDialogue {
    fn class_name(&self) -> &str {
        "LumbridgeCookDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![COOK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeCookDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        if stage(host, this, THE_LOST_TRIBE)? == Some(10) {
            let l = ["Did you see what happened in the cellar?"];
            say(host, this, None, &l)?;
            this.set_stage(0);
            return Ok(true);
        }
        // `getQuest(COOKS_ASSISTANT)!!.getStage(player)`, read for each test.
        if stage(host, this, COOKS_ASSISTANT)?.ok_or(Error::Null)? <= 0 {
            npc(host, this, Some(F::Sad), &["What am I to do?"])?;
            this.set_stage(0);
            return Ok(true);
        }
        if (10..=99).contains(&stage(host, this, COOKS_ASSISTANT)?.ok_or(Error::Null)?) {
            let all = attr(host, this, "cooks_assistant:all_submitted")?
                || (attr(host, this, "cooks_assistant:milk_submitted")?
                    && attr(host, this, "cooks_assistant:flour_submitted")?
                    && attr(host, this, "cooks_assistant:egg_submitted")?);
            if all {
                npc(host, this, Some(F::Happy), &SAVED)?;
                this.set_stage(200);
            } else {
                let l = ["How are you getting on with finding the ingredients?"];
                npc(host, this, Some(F::Sad), &l)?;
                self.gave.store(false, Ordering::Relaxed);
                this.set_stage(100);
            }
            return Ok(true);
        }
        let l = ["Hello friend, how is the adventuring going?"];
        npc(host, this, Some(F::Happy), &l)?;
        this.set_stage(300);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // `player.questRepository.getQuest(THE_LOST_TRIBE).getStage(player)`
        // with no null check.
        let p = player_of(this)?;
        let lost = host
            .cook_quest(&p, THE_LOST_TRIBE, QuestCall::Stage)?
            .ok_or(Error::Null)?;
        if lost == 10 {
            return self.lost_tribe(host, this);
        }
        if this.stage() < 100 {
            self.before(host, this, &p, button)?;
        } else {
            self.after(host, this, &p, button)?;
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
