//! `PikkupstixDialogue`
//! (content/region/asgarnia/taverley/dialogue/PikkupstixDialogue.java).
//! Pikkupstix (6971), the Summoning master in Taverley, and the Wolf
//! Whistle stages he drives: 0 (the story, `start`: stage 10), 10 (the
//! reminder), 20 (the wolpertinger explained: stage 30), 30 (the wolf bones
//! taken for the supplies and the trapdoor key: stage 40), 40 (the pouch and
//! the Howl scroll shown: stage 50; the key given again), 50 (the supplies
//! given again), 60 (the obelisk, `finish`) and after the quest (the
//! topics, the shop, the skillcapes and the cape purchase). The stages 10 to
//! 20 and 50 to 60 are the training room's cutscenes
//! (`world::summoning::training_room`).
//!
//! Checked against fixtures/pikkupstix-dialogue (oracle/pikkupstix-dialogue),
//! which compiles the class with the original Quest, QuestRepository and
//! WolfWhistle under the quest kit's overlay; docs/wolf-whistle.md has the
//! scope.
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{self as rm, QuestCall, quest_value},
        taverley::wolf_whistle::{SUMMONING, WOLF_WHISTLE},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Pikkupstix.
pub const PIKKUPSTIX: i32 = 6971;
/// `ITEMS`: the Skillcape of Summoning, the trimmed cape and the hood.
pub const ITEMS: [i32; 3] = [12169, 12170, 12171];
/// `COINS`: 99000 coins.
pub const COINS: (i32, i32) = (995, 99000);
/// `BONES`: two wolf bones.
pub const BONES: (i32, i32) = (2859, 2);
/// `WOLF_ITEMS`: the gold charms, the pouches, the spirit shards and the
/// trapdoor key.
pub const WOLF_ITEMS: [(i32, i32); 4] = [(12158, 2), (12155, 2), (12183, 14), (12528, 1)];
/// `HOWL_SCROLL`.
pub const HOWL_SCROLL: i32 = 12425;
/// `WOLF_POUCH`.
pub const WOLF_POUCH: i32 = 12047;
/// The trapdoor key.
pub const KEY: i32 = 12528;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.taverley.dialogue.PikkupstixDialogue",
    topic: "pikkupstix-dialogue",
    live: true,
};

/// The calls Pikkupstix makes that no shared service answers. Quest calls
/// are Rune Mysteries' (`rune_mysteries::Host::rune_quest`, any quest).
pub trait Host: rm::Host {
    /// `GroundItemManager.create(item, player)`: the item dropped where the
    /// player stands (`Container.add(item, player)` when the add fails).
    fn ground_create_player(&mut self, player: &NodeHandle, item: &Self::Item) -> Result<()>;
}

/// `PikkupstixDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PikkupstixDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `npc(FacialExpression, String...)`.
fn npc_x<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(FacialExpression, String...)`.
fn say_x<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(x), &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogue(String...)`.
fn message<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
/// `interpreter.sendDialogues(getIds()[0], FacialExpression.FURIOUS, ...)`.
fn furious<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    let id = *this.ids(host)?.first().ok_or(Error::Index)?;
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogues(host, id, F::Furious.animation_id(), false, &lines(l))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getUsername()` in a string concatenation (null reads "null").
fn username<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<String> {
    Ok(d::Host::username(host, p)?
        .map_or_else(|| "null".to_string(), |u| String::from_utf16_lossy(&u)))
}
/// `quest.getStage(player)`.
fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, WOLF_WHISTLE, QuestCall::Stage)
}
/// A static `Item` field of the class.
fn item<H: content::Host>(host: &mut H, (id, amount): (i32, i32)) -> Result<H::Item> {
    host.constant_item(id, amount)
}
/// `container.containsItem(item)` of a static item.
fn holds<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    c: Container,
    it: (i32, i32),
) -> Result<bool> {
    let item = item(host, it)?;
    content::Services::container_contains_item(host, p, c, &item)
}
/// `player.getInventory().add(item, player)`: the add, or the item dropped
/// for the player.
fn give<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    if content::Services::container_add(host, p, Container::Inventory, item)? {
        return Ok(true);
    }
    Host::ground_create_player(host, p, item)?;
    Ok(false)
}
fn summoning_levels<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<(i32, i32)> {
    let level = host.skill_level(p, SUMMONING)?;
    Ok((level, host.static_level(p, SUMMONING)?))
}

/// `PikkupstixDialogue`.
pub struct PikkupstixDialogue;

const ABOUT_FAMILIARS: [&str; 4] = [
    "Summoned familiars are at the very core of Summoning.",
    "Each familiar is different, and the more powerful the",
    "summoner, the more powerful the familiar they can",
    "summon.",
];
const ABOUT_SPECIALS: [&str; 4] = [
    "Well, if a Summoning pouch is split apart at an obelisk,",
    "then the energy it contained will reconstitute itself -",
    "transform - into a scroll. This scroll can then be used to",
    "make your familiar perform its special move.",
];
const ABOUT_PETS: [&str; 2] = [
    "Well, these are not really an element of the skill, as such,",
    "but more like a side-effect of training.",
];

impl PikkupstixDialogue {
    fn open_stage<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        match stage(host, p)? {
            0 => npc(
                host,
                this,
                &[
                    "You there! What are you doing here, as if I didn't have",
                    "enough troubles?",
                ],
            )?,
            10 => {
                npc(host, this, &["Have you met the monster upstairs?"])?;
                this.set_stage(0);
            }
            20 => {
                say(host, this, &["The teeth!"])?;
                this.set_stage(0);
            }
            30 => {
                if !holds(host, p, Container::Inventory, BONES)? {
                    let l = [
                        "You need to bring two lots of wolf bones. I can provide",
                        "the other items you will need.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(0);
                } else {
                    say(host, this, &["I have the wolf bones right here."])?;
                    this.set_stage(1);
                }
            }
            40 => {
                if holds(host, p, Container::Inventory, (WOLF_POUCH, 1))?
                    && holds(host, p, Container::Inventory, (HOWL_SCROLL, 1))?
                {
                    say(host, this, &["Here is the pouch and scroll."])?;
                    this.set_stage(1);
                    return Ok(());
                }
                if !content::Services::container_contains(host, p, Container::Inventory, KEY, 1)?
                    && !content::Services::container_contains(host, p, Container::Bank, KEY, 1)?
                    && !host.attribute_bool(p, "has-key", false)?
                {
                    let key = host.new_item_amount(KEY, 1)?;
                    give(host, p, &key)?;
                }
                if !holds(host, p, Container::Inventory, (WOLF_POUCH, 1))?
                    || !holds(host, p, Container::Inventory, (HOWL_SCROLL, 1))?
                {
                    npc(
                        host,
                        this,
                        &["You need to bring me a wolf pouch and a howl scroll."],
                    )?;
                    this.set_stage(0);
                }
            }
            50 => {
                if !holds(host, p, Container::Inventory, (WOLF_POUCH, 1))?
                    || !holds(host, p, Container::Inventory, (HOWL_SCROLL, 1))?
                {
                    for it in WOLF_ITEMS {
                        if it.0 == 12183 {
                            continue;
                        }
                        if !holds(host, p, Container::Inventory, it)?
                            && !holds(host, p, Container::Bank, it)?
                            && content::Services::attribute(host, p, "taken-summoning-supplies")?
                                .is_none()
                        {
                            if it.0 == KEY && content::Services::get_varp(host, p, 1178)? == 2 << 11
                            {
                                continue;
                            }
                            content::Services::put_attribute(
                                host,
                                p,
                                "taken-summoning-supplies",
                                content::Attr::Bool(true),
                            )?;
                            let it = item(host, it)?;
                            give(host, p, &it)?;
                        }
                    }
                }
                npc(
                    host,
                    this,
                    &["Hurry up! Go remove the wolpertinger at last!"],
                )?;
            }
            60 => {
                let (level, base) = summoning_levels(host, p)?;
                if level < base {
                    npc(host, this, &["So, how did it go?"])?;
                } else {
                    let (level, base) = summoning_levels(host, p)?;
                    if level >= base {
                        npc(host, this, &["Feeling refreshed?"])?;
                        this.set_stage(20);
                    }
                }
            }
            100 => {
                if host.static_level(p, SUMMONING)? == 99 {
                    let l = [
                        "Why, I've never seen such raw Summoning power",
                        "before! If anyone has the right to own a Skillcape of",
                        "Summoning, then it is you!",
                    ];
                    npc_x(host, this, F::Amazed, &l)?;
                } else {
                    npc(
                        host,
                        this,
                        &["Welcome to my humble abode. How can I help", "you?"],
                    )?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Stage 0 of the quest: the story (stages 0 .. 33).
    fn story<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        at: i32,
    ) -> Result<()> {
        let next = match at {
            0 => {
                say(host, this, &["I'm just a passing adventurer. Who are you?"])?;
                1
            }
            1 => {
                let l = [
                    "Who am I? My dear boy, I just so happen to be one",
                    "of the most important druids in this village!",
                ];
                npc(host, this, &l)?;
                2
            }
            2 => {
                say(host, this, &["Wow, I don't meet that many celebrities."])?;
                3
            }
            3 => {
                say(host, this, &["What do you do here?"])?;
                4
            }
            4 => {
                npc(host, this, &["Well, firstly, I-"])?;
                5
            }
            5 => {
                let l = [
                    "There is a loud crash from upstairs, followed by the tinkling of",
                    "broken glass.",
                ];
                message(host, this, &l)?;
                6
            }
            6 => {
                furious(host, this, &["Confound you, lapine menace!"])?;
                7
            }
            7 => {
                say(host, this, &["What was that?"])?;
                8
            }
            8 => {
                let l = [
                    "That was the sound of my carefully arranged room",
                    "being destroyed by a fluffy typhoon of wickedness!",
                ];
                npc(host, this, &l)?;
                9
            }
            9 => {
                say(host, this, &["What?"])?;
                10
            }
            10 => {
                let l = [
                    "Wait, I'm good with monsters. Do you want me to go",
                    "kill it for you?",
                ];
                say(host, this, &l)?;
                11
            }
            11 => {
                let l = ["Well, yes, but it's a little more complicated than that."];
                npc(host, this, &l)?;
                12
            }
            12 => {
                say(host, this, &["How complicated can it be?"])?;
                13
            }
            13 => {
                message(host, this, &["A resounding crash comes from upstairs."])?;
                14
            }
            14 => {
                let l = [
                    "Complicated enough for me to waste time explaining it",
                    "to you.",
                ];
                npc(host, this, &l)?;
                15
            }
            15 => {
                npc(host, this, &["Tell me, have you ever heard of Summoning?"])?;
                16
            }
            16 => {
                say(host, this, &["Not really."])?;
                17
            }
            17 => {
                let l = [
                    "Well, some of the concepts I am about to discuss might",
                    "go over your head, so I'll stick to the basics.",
                ];
                npc(host, this, &l)?;
                18
            }
            18 => {
                let l = ["There is a series of loud crunches from upstairs."];
                message(host, this, &l)?;
                19
            }
            19 => {
                furious(host, this, &["Gah! That better not be my wardrobe!"])?;
                20
            }
            20 => {
                let l = [
                    "Summoners are able to call upon animal familiars for a",
                    "number of uses. These familiars can help the summoner",
                    "practice their skills, fight on the battlefield, or offer any",
                    "number of other benefits.",
                ];
                npc(host, this, &l)?;
                21
            }
            21 => {
                let l = [
                    "Beneath this house is a monument - an obelisk - that",
                    "allows us druids to trap this Summoning power.",
                ];
                npc(host, this, &l)?;
                22
            }
            22 => {
                message(host, this, &["A loud gnawing begins upstairs."])?;
                23
            }
            23 => {
                let l = [
                    "I chased it upstairs, but I didn't have the necessary",
                    "Summoning pouch to banish it.",
                ];
                npc(host, this, &l)?;
                24
            }
            24 => {
                let l = [
                    "I sent my assistant, Stikklebrix, out to bring me what I",
                    "needed, but he was not returned.",
                ];
                npc(host, this, &l)?;
                25
            }
            25 => {
                let l = [
                    "If I leave this house, it will come down here, potentially",
                    "even getting to the obelisk. If that happens, it could call",
                    "another familiar through and multiply.",
                ];
                npc(host, this, &l)?;
                26
            }
            26 => {
                message(host, this, &["The gnawing stops. There is a crash."])?;
                27
            }
            27 => {
                say(host, this, &["How fast can it multiply?"])?;
                28
            }
            28 => {
                npc(host, this, &["Like a rabbit, because it is-"])?;
                29
            }
            29 => {
                say(host, this, &["A rabbit!"])?;
                30
            }
            30 => {
                npc(host, this, &["Well yes, rabbit-like, but-"])?;
                31
            }
            31 => {
                let l = [
                    "Oh, don't worry, I'll deal with this myself. One rabbit",
                    "stew coming right up.",
                ];
                say(host, this, &l)?;
                32
            }
            32 => {
                let l = [
                    "Very well, young fool. You go see how well you do",
                    "against it.",
                ];
                furious(host, this, &l)?;
                33
            }
            33 => {
                this.end(host)?;
                quest_value(host, p, WOLF_WHISTLE, QuestCall::Start)?;
                return Ok(());
            }
            _ => return Ok(()),
        };
        this.set_stage(next);
        Ok(())
    }

    /// Stage 10 (the reminder) and stage 20 (the wolpertinger: stage 30).
    fn early<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        quest: i32,
        at: i32,
    ) -> Result<()> {
        let mut end = false;
        let next = match (quest, at) {
            (10, 0) => {
                say(host, this, &["No, not yet."])?;
                1
            }
            (10, 1) => {
                let l = [
                    "What are you waiting for? I need to get",
                    "that monster out of my room.",
                ];
                npc(host, this, &l)?;
                2
            }
            (10, 2) => {
                say(host, this, &["Sorry, I'll go right now."])?;
                3
            }
            (10, 3) => {
                end = true;
                0
            }
            (20, 0) => {
                let l = [
                    "So, you finally saw what you're against, eh? Not as",
                    "harmless as you assumed, I take it?",
                ];
                npc(host, this, &l)?;
                1
            }
            (20, 1) => {
                say(host, this, &["Horns! Teeth!"])?;
                2
            }
            (20, 2) => {
                let l = [
                    "Are you prepared to treat this situation with the gravity",
                    "it deserves, now?",
                ];
                npc(host, this, &l)?;
                3
            }
            (20, 3) => {
                say(host, this, &["What IS it?"])?;
                4
            }
            (20, 4) => {
                npc(
                    host,
                    this,
                    &["A wolpertinger, and a pretty big one at that."],
                )?;
                5
            }
            (20, 5) => {
                let l = [
                    "They are spirits that tend to be on the energetic and",
                    "destructive side when they manifest here, but are a little",
                    "less violent on the spiritual plane.",
                ];
                npc(host, this, &l)?;
                6
            }
            (20, 6) => {
                let l = ["So, what can be done about it? Can't you banish it?"];
                say(host, this, &l)?;
                7
            }
            (20, 7) => {
                let l = [
                    "Well, I could, but in order to do so, I'd need a spirit",
                    "wolf pouch.",
                ];
                npc(host, this, &l)?;
                8
            }
            (20, 8) => {
                let l = [
                    "Wolpertingers are generally afraid of wolves; that's the",
                    "rabbity-side of them. A spirit wolf will scare it and banish",
                    "it.",
                ];
                npc(host, this, &l)?;
                9
            }
            (20, 9) => {
                let l = [
                    "The problem is that I don't have any of the necessary",
                    "spirit wolf pouches, and the only thing keeping the giant",
                    "wolpertingers upstairs is my presence. If I were to leave,",
                    "it would amble downstairs to bring more of its kind.",
                ];
                npc(host, this, &l)?;
                10
            }
            (20, 10) => {
                npc(host, this, &["thought, as I said before."])?;
                11
            }
            (20, 11) => {
                let l = [
                    "Well, what if I were to bring you the elements you",
                    "needed? Would that work?",
                ];
                say(host, this, &l)?;
                12
            }
            (20, 12) => {
                let l = [
                    "Not really; I would need to go down to the obelisk in",
                    "my cellar and use the necessary ingredients to make a",
                    "spirit wolf pouch and some Howl scrolls, but it may slip",
                    "out of the front door.",
                ];
                npc(host, this, &l)?;
                13
            }
            (20, 13) => {
                let l = [
                    "You could infuse the pouch yourself, though. Would",
                    "you like to learn the secrets of Summoning? I can",
                    "sense the spark within you, urging you to master the",
                    "art.",
                ];
                npc(host, this, &l)?;
                14
            }
            (20, 14) => {
                say(host, this, &["Certainly!"])?;
                15
            }
            (20, 15) => {
                say(host, this, &["What do you need me to bring?"])?;
                16
            }
            (20, 16) => {
                npc(host, this, &["That's wonderful!"])?;
                17
            }
            (20, 17) => {
                let l = [
                    "You need to bring two lots of wolf bones. I can provide",
                    "the other items you will need.",
                ];
                npc(host, this, &l)?;
                18
            }
            (20, 18) => {
                say(host, this, &["I'll get right on it."])?;
                19
            }
            (20, 19) => {
                this.end(host)?;
                quest_value(host, p, WOLF_WHISTLE, QuestCall::SetStage(30))?;
                return Ok(());
            }
            _ => return Ok(()),
        };
        if end {
            return this.end(host);
        }
        this.set_stage(next);
        Ok(())
    }

    /// Stages 30 and 40: the supplies (stage 40), the obelisk explained, the
    /// pouch and scroll (stage 50).
    fn supplies<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        quest: i32,
        at: i32,
    ) -> Result<()> {
        let next = match (quest, at) {
            (30, 0) | (40, 0) | (40, 31) => return this.end(host),
            (30, 1) => {
                npc(host, this, &["Splendid, dear boy."])?;
                2
            }
            (30, 2) => {
                quest_value(host, p, WOLF_WHISTLE, QuestCall::SetStage(40))?;
                for it in WOLF_ITEMS {
                    let it = item(host, it)?;
                    give(host, p, &it)?;
                }
                let l = [
                    "Here are the pouches, spirit shards and charms you will",
                    "need to make the spirit wolf pouch and Howl scrolls.",
                    "This key is to the trapdoor over there, which leads to",
                    "the obelisk.",
                ];
                npc(host, this, &l)?;
                20
            }
            (40, 1) => {
                let l = [
                    "Wonderful! Now, all you have to do is go upstairs and",
                    "summon the spirit wolf, then the Howl effect.",
                ];
                npc(host, this, &l)?;
                2
            }
            (40, 2) => {
                say(host, this, &["That's it?"])?;
                3
            }
            (40, 3) => {
                let l = [
                    "It's that simple. The spirit wolf will, when you use the",
                    "Howl scroll, chase away the giant wolpertinger and then",
                    "disappear. Under normal circumstances, the spirit wolf",
                    "would follow you around, defend you in combat and",
                ];
                npc(host, this, &l)?;
                4
            }
            (40, 4) => {
                npc(host, this, &["often lend you its powers."])?;
                5
            }
            (40, 5) => {
                say(host, this, &["What sort of powers?"])?;
                6
            }
            (40, 6) => {
                let l = [
                    "Well, for a start, it has the ability to perform a",
                    "Summoning scroll that forces the opponents to flee. That is",
                    "what it will use on the giant wolpertinger, with the",
                    "difference being that the giant wolpertinger will be so",
                ];
                npc(host, this, &l)?;
                7
            }
            (40, 7) => {
                let l = [
                    "scared that it will retreat to its spiritual plane, rather",
                    "than face the spirit wolf.",
                ];
                npc(host, this, &l)?;
                8
            }
            (40, 8) => {
                let l = [
                    "Great! So, how will I make it perform that Summoning",
                    "scroll?",
                ];
                say(host, this, &l)?;
                9
            }
            (40, 9) => {
                let l = [
                    "All you need to do is use the special move button in",
                    "your Summoning interface, and aim it at the giant",
                    "wolpertinger, once the spirit wolf has been summoned.",
                    "The spirit wolf will then perform its special ability.",
                ];
                npc(host, this, &l)?;
                10
            }
            (40, 10) => {
                say(host, this, &["What a relief!"])?;
                11
            }
            (40, 11) => {
                let l = [
                    "Well, I think that I have talked enough. Now you have",
                    "to put it into practice.",
                ];
                npc(host, this, &l)?;
                12
            }
            (40, 12) => {
                say(host, this, &["Wish me luck!"])?;
                13
            }
            (40, 13) => {
                quest_value(host, p, WOLF_WHISTLE, QuestCall::SetStage(50))?;
                return this.end(host);
            }
            (40, 20) => {
                say(host, this, &["What are these things?"])?;
                21
            }
            (40, 21) => {
                let l = [
                    "Well, the wolf bones, spirit shards and gold charms are",
                    "all ingredients to go into the pouch.",
                ];
                npc(host, this, &l)?;
                22
            }
            (40, 22) => {
                let l = [
                    "The wolf bones give a solidity to the spirit, the charm",
                    "attracts the type of familiar that you desire - in this",
                    "case a gold charm - and that shards are the spirit's",
                    "focus.",
                ];
                npc(host, this, &l)?;
                23
            }
            (40, 23) => {
                let l = [
                    "You will first need to make two Summoning pouches:",
                    "one that can be used to summon the spirit wolf, and",
                    "another to tear open at the obelisk, creating some Howl",
                    "scrolls. These Howl scrolls will help make the spirit wolf",
                ];
                npc(host, this, &l)?;
                24
            }
            (40, 24) => {
                npc(host, this, &["perform a fear-inducing Howl special move."])?;
                25
            }
            (40, 25) => {
                let l = [
                    "Okay, I think I understood that. So, how do I get the",
                    "obelisk to work?",
                ];
                say(host, this, &l)?;
                26
            }
            (40, 26) => {
                let l = [
                    "Well, you stand before the obelisk with the charms,",
                    "pouches, shards and bones necessary to complete two",
                    "Summoning pouches. You should then 'use' your empty",
                    "pouch on the obelisk. Your ingredients will be added to",
                ];
                npc(host, this, &l)?;
                27
            }
            (40, 27) => {
                let l = [
                    "the pouch, mixing with the spirits of a familiar to create a",
                    "spirit wolf pouch.",
                ];
                npc(host, this, &l)?;
                28
            }
            (40, 28) => {
                let l = [
                    "Creating a scroll is a similar process. By using a",
                    "Summoning pouch on an obelisk and breaking it open,",
                    "you are allowing the spirit energy to transform into a",
                    "different form - some scrolls.",
                ];
                npc(host, this, &l)?;
                29
            }
            (40, 29) => {
                let l = [
                    "Once you have a spirit wolf pouch and some Howl",
                    "scrolls, you can come upstairs to see me, to find out",
                    "what must be done with the giant wolpertinger.",
                ];
                npc(host, this, &l)?;
                30
            }
            (40, 30) => {
                say(host, this, &["It all sounds simple enough."])?;
                31
            }
            _ => return Ok(()),
        };
        this.set_stage(next);
        Ok(())
    }

    /// Stage 60: the obelisk explained, then `finish`.
    fn reward<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        at: i32,
    ) -> Result<()> {
        let next = match at {
            0 => {
                say(host, this, &["The spirit wolf scared it away!"])?;
                1
            }
            1 => {
                npc(host, this, &["My dear boy, you've done it!"])?;
                2
            }
            2 => {
                npc(
                    host,
                    this,
                    &["I just hope the damage to my room isn't too bad."],
                )?;
                3
            }
            3 => {
                say(host, this, &["All in a day's..."])?;
                4
            }
            4 => {
                say(host, this, &["Woah, I feel a little dizzy."])?;
                5
            }
            5 => {
                let l = [
                    "Well, that Summoning was a drain on your rather",
                    "untrained reserves.",
                ];
                npc(host, this, &l)?;
                6
            }
            6 => {
                let l = [
                    "Go downstairs to the obelisk, as it will renew your",
                    "energy.",
                ];
                npc(host, this, &l)?;
                7
            }
            7 => {
                let l = [
                    "You should do that immediately - you'll be cut off from",
                    "Summoning while you have no Summoning skill points",
                    "remaining.",
                ];
                npc(host, this, &l)?;
                8
            }
            8 => {
                say(host, this, &["Woooooah..."])?;
                9
            }
            9 => {
                let name = format!("at the obelisk, {}.", username(host, p)?);
                let l = [
                    "You really need to renew your Summoning skill points",
                    name.as_str(),
                ];
                npc(host, this, &l)?;
                10
            }
            10 | 32 => {
                this.end(host)?;
                if at == 32 {
                    quest_value(host, p, WOLF_WHISTLE, QuestCall::Finish)?;
                }
                return Ok(());
            }
            20 => {
                say(host, this, &["Yeah, that does feel a lot better!"])?;
                21
            }
            21 => {
                say(host, this, &["Won't my energy renew on its own?"])?;
                22
            }
            22 => {
                let l = [
                    "Not really. Your Summoning skill points need to be",
                    "renewed at the obelisks or mini obelisks scattered",
                    "around the world, while your special move bar will",
                    "recharge slowly over time.",
                ];
                npc(host, this, &l)?;
                23
            }
            23 => {
                let l = [
                    "The special move bar is like your special attack bar, not",
                    "only because it is useful when attacking, but because it",
                    "recharges slowly overtime.",
                ];
                npc(host, this, &l)?;
                24
            }
            24 => {
                let l = [
                    "To help you on your way, I can tell you that I know",
                    "of two other obelisks you can use.",
                ];
                npc(host, this, &l)?;
                25
            }
            25 => {
                let l = [
                    "One is guarded by the ogres in Gu'Tanoth, and the",
                    "other is on the coast near Brimhaven. There will be",
                    "others, however.",
                ];
                npc(host, this, &l)?;
                26
            }
            26 => {
                say(host, this, &["Thanks for the information."])?;
                27
            }
            27 => {
                npc(host, this, &["My dear boy, it was nothing."])?;
                28
            }
            28 => {
                let l = [
                    "Well, from your actions, you have proved yourself",
                    "worthy to learn the secrets of Summoning.",
                ];
                npc(host, this, &l)?;
                29
            }
            29 => {
                let l = [
                    "Speak to me on the subject if you wish to learn more",
                    "about it. In the meantime, I will use my power to grant",
                    "you access to the skill.",
                ];
                npc(host, this, &l)?;
                30
            }
            30 => {
                let l = [
                    "Here is a little something to help you start your",
                    "Summoning training.",
                ];
                npc(host, this, &l)?;
                31
            }
            31 => {
                say(host, this, &["Thanks!"])?;
                32
            }
            _ => return Ok(()),
        };
        this.set_stage(next);
        Ok(())
    }

    /// After the quest: the topics, the shop and the skillcapes.
    fn after<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        at: i32,
        button: i32,
    ) -> Result<()> {
        let next = match at {
            0 => {
                if host.static_level(p, SUMMONING)? == 99 {
                    let l = [
                        "Yes, please sell me a Skillcape of Summoning.",
                        "So, what's Summoning all about then?",
                        "Can I buy some Summoning supplies?",
                        "Please tell me about skillcapes.",
                    ];
                    options(host, this, &l)?;
                    600
                } else {
                    let l = [
                        "So, what's Summoning all about, then?",
                        "Can I buy some Summoning supplies?",
                        "Please tell me about skillcapes.",
                    ];
                    options(host, this, &l)?;
                    1
                }
            }
            1 => match button {
                1 => {
                    say(host, this, &["So, what's summoning all about, then?"])?;
                    10
                }
                2 => {
                    say(host, this, &["Can I buy some summoning supplies, please?"])?;
                    34
                }
                3 => {
                    say(host, this, &["Please tell me about skillcapes."])?;
                    400
                }
                _ => return Ok(()),
            },
            10 => {
                let l = ["In general? Or did you have a specific topic in mind?"];
                npc(host, this, &l)?;
                11
            }
            11 => {
                let l = [
                    "In general.",
                    "Tell me about summoning familiars.",
                    "Tell me about special moves.",
                    "Tell me about pets.",
                ];
                options(host, this, &l)?;
                12
            }
            12 => match button {
                1 => {
                    let l = [
                        "Well, you already know about Summoning in general;",
                        "otherwise, we would not be having this conversation!",
                    ];
                    npc(host, this, &l)?;
                    100
                }
                2 => {
                    npc(host, this, &ABOUT_FAMILIARS)?;
                    20001
                }
                3 => {
                    npc(host, this, &ABOUT_SPECIALS)?;
                    2001
                }
                4 => {
                    npc(host, this, &ABOUT_PETS)?;
                    2001
                }
                _ => return Ok(()),
            },
            100 => {
                let l = [
                    "Effectively, the skill can be broken into two main parts:",
                    "summoned familiars, and pets.",
                ];
                npc(host, this, &l)?;
                101
            }
            101 => {
                let l = [
                    "Summoned familiars are spiritual animals that can be",
                    "called to you from the spirit plane, to serve you for a",
                    "period of time.",
                ];
                npc(host, this, &l)?;
                102
            }
            102 => {
                let l = [
                    "These animals can also perform a special move, which is",
                    "specific to the species. For example, a spirit wolf can",
                    "perform the Howl special move if you are holding the",
                    "correct Howl scroll.",
                ];
                npc(host, this, &l)?;
                103
            }
            103 => {
                let l = [
                    "The last part of Summoning: the pets. The more",
                    "you practice the skill, the more you will comprehend the",
                    "natural world around you.",
                ];
                npc(host, this, &l)?;
                104
            }
            104 => {
                let name = String::from_utf16_lossy(&content::Services::server_name(host)?);
                let third = format!("some of {name}'s more exotic animals, such as the lizards");
                let l = [
                    "This is reflected in your increased ability to raise animals",
                    "as pets. It takes a skilled summoner to be able to raise",
                    third.as_str(),
                    "of Karamja, or even dragons!",
                ];
                npc(host, this, &l)?;
                105
            }
            105 => {
                let l = [
                    "Now that I've given you this overview, do you want to",
                    "know about anything specific?",
                ];
                npc(host, this, &l)?;
                106
            }
            106 => {
                let l = [
                    "Tell me about summoning familiars.",
                    "Tell me about special moves.",
                    "Tell me about pets.",
                ];
                options(host, this, &l)?;
                107
            }
            107 => match button {
                1 => {
                    npc(host, this, &ABOUT_FAMILIARS)?;
                    20001
                }
                2 => {
                    npc(host, this, &ABOUT_SPECIALS)?;
                    2001
                }
                3 => {
                    npc(host, this, &ABOUT_PETS)?;
                    2001
                }
                _ => return Ok(()),
            },
            2001 | 20001 | 604 => return this.end(host),
            2000 => {
                npc(host, this, &ABOUT_FAMILIARS)?;
                20001
            }
            34 => {
                npc(host, this, &["If you like! It's good to see you training."])?;
                35
            }
            35 => {
                this.end(host)?;
                let n = this.npc().ok_or(Error::Null)?;
                content::Services::open_shop(host, &n, p)?;
                return Ok(());
            }
            400 => {
                let l = [
                    "Of course. Skillcapes are a symbol of achievement. Only",
                    "people who have mastered a skill and reached level 99 can",
                    "get their hands on them and gain the benefits they carry.",
                    "Is there something else I can help you with perhaps?",
                ];
                npc(host, this, &l)?;
                401
            }
            401 => {
                let l = [
                    "So, what's Summoning all about, then?",
                    "Can I buy some Summoning supplies?",
                    "Please tell me about skillcapes.",
                ];
                content::java_plugin::options(host, this, "Choose an option:", &l)?;
                1
            }
            600 => match button {
                1 => {
                    let l = ["May I buy a Skillcape of Summoning, please?"];
                    say_x(host, this, F::Asking, &l)?;
                    599
                }
                2 => {
                    say(host, this, &["So, what's summoning all about, then?"])?;
                    10
                }
                3 => {
                    say(host, this, &["Can I buy some summoning supplies, please?"])?;
                    34
                }
                4 => {
                    say(host, this, &["Please tell me about skillcapes."])?;
                    400
                }
                _ => return Ok(()),
            },
            599 => {
                let second = format!(
                    "skills, {}. You'll have to pay a fee of 99000 coins",
                    username(host, p)?
                );
                let l = [
                    "That is a pretty tall order, even for someone with your",
                    second.as_str(),
                    "to get the cape.",
                ];
                npc_x(host, this, F::Neutral, &l)?;
                601
            }
            601 => {
                options(host, this, &["99000 coins? I think not!", "I'll take one!"])?;
                602
            }
            602 => match button {
                1 => {
                    say_x(host, this, F::Amazed, &["99000 coins? I think not!"])?;
                    605
                }
                2 => {
                    say_x(host, this, F::Happy, &["I'll take one!"])?;
                    603
                }
                _ => return Ok(()),
            },
            603 => {
                if content::Services::container_free_slots(host, p, Container::Inventory)? < 2 {
                    let l = ["Sorry, I don't seem to have enough inventory space."];
                    say(host, this, &l)?;
                    604
                } else if !holds(host, p, Container::Inventory, COINS)? {
                    return this.end(host);
                } else {
                    let coins = item(host, COINS)?;
                    if !content::Services::container_remove(host, p, Container::Inventory, &coins)?
                    {
                        let l = [
                            "Sorry, I don't seem to have enough coins",
                            "with me at this time.",
                        ];
                        say(host, this, &l)?;
                        604
                    } else {
                        // add(ITEMS[...], ITEMS[2]): each in turn, stopping at
                        // the first that does not fit.
                        let cape = if host.mastered_skills(p)? > 1 {
                            ITEMS[1]
                        } else {
                            ITEMS[0]
                        };
                        let mut added = true;
                        for id in [cape, ITEMS[2]] {
                            let it = item(host, (id, 1))?;
                            if !content::Services::container_add(
                                host,
                                p,
                                Container::Inventory,
                                &it,
                            )? {
                                added = false;
                                break;
                            }
                        }
                        if !added {
                            return Ok(());
                        }
                        let l = ["Excellent! Wear that cape with pride my friend."];
                        npc_x(host, this, F::Happy, &l)?;
                        604
                    }
                }
            }
            605 => {
                let l = [
                    "Well, keep that in mind the next time you ask. These",
                    "things are not cheap to make you know!",
                ];
                npc_x(host, this, F::Neutral, &l)?;
                604
            }
            _ => return Ok(()),
        };
        this.set_stage(next);
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for PikkupstixDialogue {
    fn class_name(&self) -> &str {
        "PikkupstixDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![PIKKUPSTIX])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, PikkupstixDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        self.open_stage(host, this, &p)?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let quest = stage(host, &p)?;
        let at = this.stage();
        match quest {
            0 => self.story(host, this, &p, at)?,
            10 | 20 => self.early(host, this, &p, quest, at)?,
            30 | 40 => self.supplies(host, this, &p, quest, at)?,
            50 => this.end(host)?,
            60 => self.reward(host, this, &p, at)?,
            100 => self.after(host, this, &p, at, button)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
