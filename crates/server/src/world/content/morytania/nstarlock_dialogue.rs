//! `NSTarlockDialogue` (content/region/morytania/quest/naturespirit/NSTarlockDialogue.kt): the spirit of Filliman
//! Tarlock (1050) in the Mort Myre camp. Without the ghost speak amulet past stage 10 he only moans (stage 15); with it
//! he denies being dead (20) until the mirror shows him (25), asks for his journal (30), gives the bloom spell (35),
//! hears of the fungus (45 to 50) and, with the three components placed and the player on the faith stone, casts the
//! spell: the lock, three projectiles and a `Pulse(4)` that sets stage 55.
//!
//! Checked against fixtures/nstarlock-dialogue (oracle/nstarlock-dialogue); docs/nature-spirit.md has the scope.
use super::nature_spirit::{self as ns, CARD_PLACED, FUNGUS_PLACED, NATURE_SPIRIT, NsPulse};
use crate::world::{
    content::{
        self, Actor, Anim, ApiContainer, ItemArg,
        everyday::get_attribute_bool,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Result, text,
    },
    dialogue_dsl,
};

/// `NPCs.FILLIMAN_TARLOCK_1050`.
pub const FILLIMAN: i32 = ns::FILLIMAN_TARLOCK;
/// `Items.GHOSTSPEAK_AMULET_552`, `MIRROR_2966`, `JOURNAL_2967`, `DRUIDIC_SPELL_2968`.
pub const GHOSTSPEAK: i32 = 552;
pub const MIRROR: i32 = 2966;
pub const JOURNAL: i32 = 2967;
pub const DRUIDIC_SPELL: i32 = 2968;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.morytania.quest.naturespirit.NSTarlockDialogue",
    topic: "nstarlock-dialogue",
    live: true,
};

/// `NSTarlockDialogue()`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(NSTarlockDialogue)
}

/// `NSTarlockDialogue(player)` (its `questStage` field is only read in `open`).
pub struct NSTarlockDialogue;

fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l))?;
    Ok(())
}
fn send_dialogue<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&content::java_plugin::lines(l)))?;
    Ok(())
}
/// `setQuest(stage)`: `getQuest(NATURE_SPIRIT).setStage(player, stage)`.
fn set_quest<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    quest_value(host, p, NATURE_SPIRIT, QuestCall::SetStage(stage)).map(drop)
}
/// `inInventory(player, id) || inBank(player, id)`.
fn spell_held<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    Ok(host.api_in_inventory(p, DRUIDIC_SPELL, 1)? || host.api_in_bank(p, DRUIDIC_SPELL, 1)?)
}

impl<H: content::Host> PluginBody<H> for NSTarlockDialogue {
    fn class_name(&self) -> &str {
        "NSTarlockDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FILLIMAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, NSTarlockDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = this.player().ok_or(Error::Null)?;
        let quest_stage = quest_value(host, &p, NATURE_SPIRIT, QuestCall::Stage)?;
        if quest_stage > 10 && !host.api_in_equipment(&p, GHOSTSPEAK, 1)? {
            npcl(host, this, F::HalfGuilty, "OooOOOOOOoooOoOOoOOOo")?;
            set_quest(host, &p, 15)?;
            return Ok(false);
        }
        match quest_stage {
            10 | 15 => {
                send_dialogue(
                    host,
                    this,
                    &["A shifting apparition appears in front of you."],
                )?;
                this.set_stage(1000);
            }
            20 => npcl(
                host,
                this,
                F::HalfGuilty,
                "Oh, hello there, do you still think I'm dead? It's hard to see how I could be dead when I'm still in the world. I can see everything quite clearly. And nothing of what you say reflects the truth.",
            )?,
            25 => {
                npcl(
                    host,
                    this,
                    F::HalfGuilty,
                    "Oh, hello... Sorry, you've caught me at a bad time, it's just that I've had a sign you see and I need to find my journal.",
                )?;
                this.set_stage(7);
            }
            30 => {
                npcl(
                    host,
                    this,
                    F::HalfGuilty,
                    "Thanks for the journal, I've been reading it. It looks like I came to a violent and bitter end but that's not really important. I just have to figure out what I am going to do now?",
                )?;
                this.set_stage(14);
            }
            35 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "Hello there, have you been blessed yet?",
                )?;
                this.set_stage(60);
            }
            45 => {
                if host.api_in_inventory(&p, ns::MORT_MYRE_FUNGUS, 1)? {
                    npcl(
                        host,
                        this,
                        F::Neutral,
                        "Did you manage to get something from nature?",
                    )?;
                    this.set_stage(80);
                } else {
                    playerl(
                        host,
                        this,
                        F::Neutral,
                        "Hello, I've been blessed but I don't know what to do now.",
                    )?;
                    this.set_stage(70);
                }
            }
            50 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    " Hello again! I don't suppose you've found out what the other components of the Nature spell are have you?",
                )?;
                this.set_stage(90);
            }
            _ => {
                npcl(host, this, F::Neutral, ".......")?;
                this.set_stage(END_DIALOGUE);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        let n = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            npcl(host, this, x, m)?;
            this.set_stage(to);
            Ok(())
        };
        let pl = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            playerl(host, this, x, m)?;
            this.set_stage(to);
            Ok(())
        };
        let stage = this.stage();
        let next = stage.wrapping_add(1);
        use F::{Friendly, HalfGuilty, Neutral};
        match stage {
            0 => {
                if host.api_in_inventory(&p, MIRROR, 1)? {
                    send_dialogue(
                        host,
                        this,
                        &[
                            "You use the mirror on the spirit",
                            "of the dead Filliman Tarlock.",
                        ],
                    )?;
                    this.set_stage(next);
                } else {
                    pl(
                        host,
                        Neutral,
                        "Yes, I do think you're dead and I'll prove it somehow.",
                        1002,
                    )?;
                }
            }
            1 => pl(
                host,
                Neutral,
                "Here take a look at this, perhaps you can see that you're utterly transparent now!",
                next,
            )?,
            2 => {
                send_dialogue(
                    host,
                    this,
                    &["The spirit of Filliman reaches forwards and takes the mirror."],
                )?;
                this.set_stage(next);
            }
            3 => n(
                host,
                HalfGuilty,
                "Well, that is the most peculiar thing I've ever experienced. Strange how well it reflects the stagnant swamp behind me, but there is nothing of my own visage apparent.",
                next,
            )?,
            4 => pl(
                host,
                Neutral,
                "That's because you're dead! Dead as a door nail... Deader in fact... You bear a remarkable resemblance to wormbait! Err... No offence...",
                next,
            )?,
            5 => n(
                host,
                HalfGuilty,
                "I think you might be right my friend, though I still feel very much alive. It is strange how I still come to be here and yet I've not turned into a Ghast.",
                next,
            )?,
            6 => n(
                host,
                HalfGuilty,
                " It must be a sign... Yes a sign... I must try to find out what it means. Now, where did I put my journal?",
                next,
            )?,
            7 => {
                if !host.api_in_inventory(&p, JOURNAL, 1)? {
                    pl(host, Neutral, "Where did you put it?", next)?;
                    set_quest(host, &p, 25)?;
                } else {
                    send_dialogue(host, this, &["You give the journal to Filliman Tarlock"])?;
                    host.api_remove_item(&p, ItemArg::Id(JOURNAL), ApiContainer::Inventory)?;
                    this.set_stage(10);
                    set_quest(host, &p, 30)?;
                }
            }
            8 => n(
                host,
                HalfGuilty,
                "Well, if I knew that, I wouldn't still be looking for it. However, I do remember something about a knot? Perhaps I was meant to tie a knot or something?",
                END_DIALOGUE,
            )?,
            10 => pl(
                host,
                Neutral,
                "Here, I found this, maybe you can use it?",
                next,
            )?,
            11 => n(
                host,
                Friendly,
                "My journal! That should help to collect my thoughts.",
                next,
            )?,
            12 => {
                send_dialogue(
                    host,
                    this,
                    &[
                        "~ The spirit starts leafing through the journal. ~",
                        "~ He seems quite distant as he regards the pages. ~",
                        "~ After some time the druid faces you again. ~",
                    ],
                )?;
                this.set_stage(next);
            }
            13 => n(
                host,
                HalfGuilty,
                "It's all coming back to me now. It looks like I came to a violent and bitter end but that's not important now. I just have to figure out what I am going to do now?",
                next,
            )?,
            14 => {
                options(
                    host,
                    this,
                    &[
                        "Being dead, what options do you think you have?",
                        "So, what's your plan?",
                        "Well, good luck with that.",
                        "How can I help?",
                        "Ok thanks.",
                    ],
                )?;
                this.set_stage(next);
            }
            15 => match button {
                1 => pl(
                    host,
                    Neutral,
                    "Being dead, what options do you think you have? I'm not trying to be rude or anything, but it's not like you have many options is it? I mean, it's either up or down for you isn't it?",
                    20,
                )?,
                2 => pl(host, Neutral, "So, what's your plan?", 30)?,
                3 => pl(host, Neutral, "Well, good luck with that.", 40)?,
                4 => pl(host, Neutral, "How can I help?", 50)?,
                5 => pl(host, Neutral, "Ok thanks.", END_DIALOGUE)?,
                _ => {}
            },
            20 => n(
                host,
                HalfGuilty,
                "Hmm, well you're a poetic one aren't you. Your material world logic stands you in good stead... If you're standing in the material world...",
                14,
            )?,
            30 => n(
                host,
                HalfGuilty,
                "In my former incarnation I was Filliman Tarlock, a great druid of some power. I spent many years in this place, which was once a forest and I would wish to protect it as a nature spirit.",
                14,
            )?,
            40 => n(
                host,
                HalfGuilty,
                "Won't you help me to become a nature spirit? I could really use your help!",
                14,
            )?,
            50 => n(
                host,
                HalfGuilty,
                "Will you help me to become a nature spirit? The directions for becoming one are a bit vague, I need three things but I know how to get one of them. Perhaps you can help collect the rest?",
                next,
            )?,
            51 => pl(
                host,
                Neutral,
                "I might be interested, what's involved?",
                next,
            )?,
            52 => n(
                host,
                HalfGuilty,
                "Well, the book says, that I need, and I quote:- 'Something with faith', 'something from nature' and the 'spirit-to-become' freely given'. Hmm, I know how to get something from nature.",
                next,
            )?,
            53 => pl(host, Neutral, "Well, that does seem a bit vague.", next)?,
            54 => n(
                host,
                HalfGuilty,
                "Hmm, it does and I could understand if you didn't want to help. However, if you could perhaps at least get the item from nature, that would be a start. Perhaps we can figure out the rest as we go along.",
                next,
            )?,
            55 => {
                // sendDialogue(*splitLines(...)).
                let lines = crate::world::plain_dialogue::split_lines(
                    &text("The druid produces a small sheet of papyrus with some writing on it."),
                    54,
                )
                .map_err(|e| Error::Binding(format!("splitLines: {e:?}")))?;
                this.send_dialogue(
                    host,
                    Some(&d::Lines::new(lines.into_iter().map(Some).collect())),
                )?;
                host.api_add_item_or_drop(&p, DRUIDIC_SPELL, 1)?;
                set_quest(host, &p, 35)?;
                this.set_stage(next);
            }
            56 => n(
                host,
                Neutral,
                "This spell needs to be cast in the swamp after you have been blessed. I'm afraid you'll need to go to the temple to the North and ask a member of the clergy to bless you.",
                next,
            )?,
            57 => pl(host, Neutral, "Blessed, what does that do?", next)?,
            58 => n(
                host,
                Neutral,
                "It is required if you're to cast this druid spell. Once you've cast the spell, you should find something from nature. Bring it back to me and then we'll try to figure out the other things we need.",
                END_DIALOGUE,
            )?,
            60 => pl(host, Neutral, "No, not yet.", next)?,
            61 => n(host, Neutral, "Well, hurry up!", next)?,
            62 => {
                if spell_held(host, &p)? {
                    this.end(host)?;
                } else {
                    pl(
                        host,
                        Neutral,
                        "Could I have another bloom scroll please?",
                        next,
                    )?;
                }
            }
            63 => n(host, Neutral, "Sure, but please look after this one.", next)?,
            64 => {
                send_dialogue(
                    host,
                    this,
                    &["The spirit of Filliman Tarlock gives you another bloom spell."],
                )?;
                host.api_add_item_or_drop(&p, DRUIDIC_SPELL, 1)?;
                this.set_stage(END_DIALOGUE);
            }
            70 => n(
                host,
                Neutral,
                "Well, you need to bring 'something from nature', 'something with faith' and 'something of the spirit-to- become freely given.'",
                next,
            )?,
            71 => pl(host, Neutral, "Yeah, but what does that mean?", next)?,
            72 => n(
                host,
                Neutral,
                "Hmm, it is a conundrum, however, if you use that spell I gave you, you should be able to get from nature. Once you have that, we may be puzzle the rest out.",
                next,
            )?,
            73 => {
                if !host.api_in_inventory(&p, DRUIDIC_SPELL, 1)?
                    && !host.api_in_bank(&p, DRUIDIC_SPELL, 1)?
                {
                    pl(
                        host,
                        Neutral,
                        "Could I have another bloom scroll please?",
                        next,
                    )?;
                } else {
                    this.end(host)?;
                }
            }
            74 => n(host, Neutral, "Sure, but please look after this one.", next)?,
            75 => {
                send_dialogue(
                    host,
                    this,
                    &[
                        "The spirit of Filliman Tarlock gives you",
                        "another bloom spell.",
                    ],
                )?;
                host.api_add_item_or_drop(&p, DRUIDIC_SPELL, 1)?;
                this.set_stage(END_DIALOGUE);
            }
            80 => {
                send_dialogue(host, this, &["You show the fungus to Filliman."])?;
                this.set_stage(next);
            }
            81 => pl(
                host,
                Neutral,
                "Yes, I have a fungus here that I picked.",
                next,
            )?,
            82 => {
                n(
                    host,
                    Neutral,
                    "Wonderful, the mushroom represents 'something from nature'. Now we need to work out what the other components of the spell are!",
                    90,
                )?;
                set_quest(host, &p, 50)?;
            }
            90 => {
                options(
                    host,
                    this,
                    &[
                        "What are the things that are needed?",
                        "What should I do when I have those things?",
                        "I think I've solved the puzzle!",
                        "Could I have another bloom scroll please?",
                        "Ok, thanks.",
                    ],
                )?;
                this.set_stage(next);
            }
            91 => match button {
                1 => pl(host, Neutral, "What are the things that are needed?", 100)?,
                2 => pl(
                    host,
                    Neutral,
                    "What should I do when I have those things?",
                    110,
                )?,
                3 => pl(host, Friendly, "I think I've solved the puzzle!", 120)?,
                4 => pl(
                    host,
                    Friendly,
                    "Can I have another bloom scroll please?",
                    130,
                )?,
                5 => pl(host, Neutral, "Ok, thanks.", END_DIALOGUE)?,
                _ => {}
            },
            100 => n(
                host,
                Neutral,
                "The three things are: 'Something with faith', 'something from nature' and 'something of the spirit-to-become freely given'.",
                next,
            )?,
            101 => pl(
                host,
                Friendly,
                " Ok, and 'something from nature' is the mushroom from the bloom spell you gave me?",
                next,
            )?,
            102 => n(
                host,
                Friendly,
                "Yes, that's correct, that seems right to me. The other things we need are 'something with faith' and 'something of the spirit-to-become freely given.",
                next,
            )?,
            103 => pl(
                host,
                Neutral,
                "Do you have any ideas what those things are?",
                next,
            )?,
            104 => n(host, HalfGuilty, "I'm sorry my friend, but I do not.", 90)?,
            110 => n(
                host,
                Neutral,
                "It says,.. 'to arrange upon three rocks around the spirit-to-become...'. Then I must cast a spell. As you can see, I've already placed the rocks.",
                next,
            )?,
            111 => pl(
                host,
                Neutral,
                "Can we just place the components on any rock?",
                next,
            )?,
            112 => n(
                host,
                Neutral,
                "Well, the only thing the journal says is that 'something with faith stands south of the spirit-to-become', but I'm so confused now I don't really know what that means.",
                90,
            )?,
            120 => n(
                host,
                Neutral,
                "Oh really.. Have you placed all the items on the stones? Ok, well, let's try!",
                next,
            )?,
            121 => {
                send_dialogue(host, this, &["~ The druid attempts to cast a spell. ~"])?;
                this.set_stage(next);
            }
            122 => {
                let npc = this.npc().ok_or(Error::Null)?;
                host.api_animate(Actor::Npc(&npc), Anim::new(812), false)?;
                // NSUtils.hasPlacedCard && hasPlacedFungus && onStone (`player.location.equals(3440, 3335, 0)`).
                let solved = get_attribute_bool(host, &p, CARD_PLACED, false)?
                    && get_attribute_bool(host, &p, FUNGUS_PLACED, false)?
                    && match dialogue_dsl::Host::location(host, &p)? {
                        Some(at) => host.location_equals(&at, ns::FAITH_STONE_TILE)?,
                        None => return Err(Error::Null),
                    };
                if solved {
                    this.end(host)?;
                    ns::Host::ns_lock_all(host, &p)?;
                    let from = [[3439, 3336, 0], [3441, 3336, 0], [3440, 3335, 0]];
                    for at in from {
                        ns::Host::ns_projectile_at(
                            host,
                            at,
                            [3440, 3336, 0],
                            [268, 0, 35, 0, 100, 20],
                        )?;
                    }
                    ns::Host::ns_submit(host, &p, NsPulse::TarlockSpell { filliman: npc })?;
                } else {
                    npcl(
                        host,
                        this,
                        Neutral,
                        "Hmm, something still doesn't seem right. I think we need something more before we can continue.",
                    )?;
                }
                this.set_stage(END_DIALOGUE);
            }
            130 => {
                if spell_held(host, &p)? {
                    n(host, Neutral, "No, you've already got one!", END_DIALOGUE)?;
                } else {
                    npcl(host, this, Neutral, "Sure, but look after this one.")?;
                    host.api_add_item_or_drop(&p, DRUIDIC_SPELL, 1)?;
                    this.set_stage(END_DIALOGUE);
                }
            }
            1000 => pl(host, F::HalfAsking, "Hello?", next)?,
            1001 => {
                if host.api_in_equipment(&p, GHOSTSPEAK, 1)? {
                    n(
                        host,
                        F::ExtremelyShocked,
                        "Oh, I understand you! At last, someone who doesn't just mumble. I understand what you're saying!",
                        next,
                    )?;
                } else {
                    npcl(host, this, HalfGuilty, "OooOOoOOoOOOOo.")?;
                }
            }
            1002 => {
                options(
                    host,
                    this,
                    &[
                        "I'm wearing an amulet of ghost speak!",
                        "How long have you been a ghost?",
                        "What's it like being a ghost?",
                        "Ok, thanks.",
                    ],
                )?;
                this.set_stage(next);
            }
            1003 => match button {
                1 => {
                    pl(host, Neutral, "I'm wearing an amulet of ghost speak!", 1010)?;
                    set_quest(host, &p, 20)?;
                }
                2 => {
                    pl(host, Neutral, "How long have you been a ghost?", 1020)?;
                    set_quest(host, &p, 20)?;
                }
                3 => {
                    pl(host, Neutral, "What's it like being a ghost?", 1030)?;
                    set_quest(host, &p, 20)?;
                }
                4 => pl(host, Neutral, "Ok, thanks.", END_DIALOGUE)?,
                _ => {}
            },
            1010 => n(
                host,
                HalfGuilty,
                "Why you poor fellow, have you passed away and you want to send a message back to a loved one?",
                next,
            )?,
            1011 => pl(host, F::HalfThinking, "Err.. Not exactly...", next)?,
            1012 => n(
                host,
                HalfGuilty,
                "You have come to haunt my dreams until I pass on your message to a dearly loved one. I understand. Pray, tell me who would you like me to pass a message on to?",
                next,
            )?,
            1013 => pl(
                host,
                Neutral,
                "Ermm, you don't understand... It's just that...",
                next,
            )?,
            1014 => n(host, HalfGuilty, "Yes!", next)?,
            1015 => pl(
                host,
                Neutral,
                "Well please don't be upset or anything... But you're the ghost!",
                next,
            )?,
            1016 => n(
                host,
                HalfGuilty,
                "Don't be silly now! That in no way reflects the truth!",
                1002,
            )?,
            1020 => n(
                host,
                HalfGuilty,
                "What?! Don't be preposterous! I'm not a ghost! How could you say something like that?",
                next,
            )?,
            1021 => pl(
                host,
                Neutral,
                "But it's true, you're a ghost... well, at least that is to say, you're sort of not alive anymore.",
                next,
            )?,
            1022 => n(
                host,
                HalfGuilty,
                "Don't be silly, I can see you. I can see that tree. If I were dead, I wouldn't be able to see anything. What you say just doesn't reflect the truth. You'll have to try harder to put one over on me!",
                1002,
            )?,
            1030 => n(
                host,
                HalfGuilty,
                "Oh, it's quite.... Oh... Trying to catch me out were you! Anyone can clearly see that I am not a ghost!",
                next,
            )?,
            1031 => pl(
                host,
                Neutral,
                "But you are a ghost, look at yourself! I can see straight through you! You're as dead as this swamp! Err... No offence or anything...",
                next,
            )?,
            1032 => n(
                host,
                HalfGuilty,
                "No I won't take offence because I'm not dead and I'm afraid you'll have to come up with some pretty conclusive proof before I believe it. What a strange dream this is.",
                1002,
            )?,
            _ => {}
        }
        Ok(true)
    }
}
