//! `EntranceGuardianDialogue` (content/minigame/mta/EntranceGuardianDialogue.java).
//! The Entrance Guardian (3097) of the Mage Training Arena: the arena's
//! story, the Pizazz Progress Hat (given once, which starts the arena, and
//! again when the player has none), the portals and the four rooms.
//!
//! Checked against fixtures/entrance-guardian-dialogue
//! (oracle/entrance-guardian-dialogue); docs/mta-dialogues.md has the scope.
//! Its calls outside the dialogue library are [`mta_dialogues::Host`]'s and
//! the shared services. `open` does not read its arguments: the plugin's
//! `npc` stays null and every `npc(...)` line is spoken by `getIds()[0]`.
use super::mta_dialogues::{PROGRESS_HAT, add_or_drop, constant, has_item, npc, player, player_of};
use crate::world::{
    content,
    dialogue::{Arg, Error, Lines, NodeHandle, Plugin, PluginBody, Result, text},
};

/// An NPC id of getIds.
pub const NPC_3097: i32 = 3097;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.EntranceGuardianDialogue",
    topic: "entrance-guardian-dialogue",
    live: true,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `EntranceGuardianDialogue`, the registered prototype (ClassScanner: `EntranceGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EntranceGuardianDialogue)
}

/// `EntranceGuardianDialogue`.
pub struct EntranceGuardianDialogue;
impl<H: content::Host> PluginBody<H> for EntranceGuardianDialogue {
    fn class_name(&self) -> &str {
        "EntranceGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3097])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, EntranceGuardianDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        player(host, this, &["Hi."])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                npc(host, this, &["Greetings. What wisdom do you seek?"])?;
                // `stage++` comes before the read: a failing read leaves stage 1.
                this.set_stage(1);
                if host.mta_started(&player_of(this)?)? {
                    30
                } else {
                    1
                }
            }
            1 => {
                this.options(
                    host,
                    &content::java_plugin::lines(&[
                        "I'm new to this place. Where am I?",
                        "None, I don't really care.",
                    ]),
                )?;
                2
            }
            2 => {
                if button != 1 {
                    this.end(host)?;
                    return Ok(true);
                }
                player(host, this, &["I'm new to this place. Where am I?"])?;
                3
            }
            3 => {
                npc(
                    host,
                    this,
                    &[
                        "Well young one, you have entered the Magic Training",
                        "Arena. It was built at the start of the Fifth Age, when",
                        "runestones were first discovered. It was made because",
                        "of the many pointless accidents caused by inexperienced",
                    ],
                )?;
                4
            }
            4 => {
                npc(host, this, &["mages."])?;
                5
            }
            5 => {
                player(host, this, &["Who created it?"])?;
                6
            }
            6 => {
                npc(
                    host,
                    this,
                    &[
                        "Good question. It was originally made by the ancestors",
                        "of the wizards in the Wizards Tower. However, it was",
                        "destroyed by melee and ranged warriors who took",
                        "offence at the use of this new 'Magic Art'. Recently",
                    ],
                )?;
                7
            }
            7 => {
                npc(
                    host,
                    this,
                    &[
                        "the current denizens of the Wizards Tower have",
                        "resurrected the arena including various Guardians you",
                        "will see as you look around. We are here to help and to",
                        "ensure things run smoothly.",
                    ],
                )?;
                8
            }
            8 => {
                player(host, this, &["Interesting. So what can I do here?"])?;
                9
            }
            9 => {
                npc(
                    host,
                    this,
                    &[
                        "You may train up your skills in the magic arts by",
                        "travelling through one of the portals at the back of this",
                        "entrance hall. By training up in one of these areas you",
                        "will be awarded special Pizazz Points unique to each.",
                    ],
                )?;
                10
            }
            10 => {
                npc(
                    host,
                    this,
                    &[
                        "room. With these points you may claim a variety of",
                        "items from my fellow guardian up the stairs.",
                    ],
                )?;
                11
            }
            11 => {
                player(host, this, &["How do you record the points I have earned?"])?;
                12
            }
            12 => {
                if host.mta_started(&player_of(this)?)? {
                    npc(
                        host,
                        this,
                        &["With the Pizazz Progress Hat I gave you, of course."],
                    )?;
                    40
                } else {
                    let l = [
                        "You really are full of questions! You will need a special",
                        "Pizzaz Progress Hat! I can give you one if you so",
                        "wish to train here.",
                    ];
                    npc(host, this, &l)?;
                    13
                }
            }
            13 => {
                player(host, this, &["Yes Please!"])?;
                14
            }
            14 => {
                let p = player_of(this)?;
                host.mta_set_started(&p, true)?;
                let p = player_of(this)?;
                let hat = constant(host, PROGRESS_HAT)?;
                add_or_drop(host, &p, &hat)?;
                npc(
                    host,
                    this,
                    &[
                        "Here you go. Talk to the hat to find out your current",
                        "Pizzaz Points totals.",
                    ],
                )?;
                15
            }
            15 => {
                player(host, this, &["Talk to it?"])?;
                16
            }
            16 => {
                npc(
                    host,
                    this,
                    &[
                        "Well of course, it's a magic Pizazz Progress Hat! Mind",
                        "your manners though, hats have feelings too!",
                    ],
                )?;
                17
            }
            17 => {
                player(host, this, &["Er... if you insist."])?;
                18
            }
            18 => {
                npc(
                    host,
                    this,
                    &[
                        "Oh, and a word of warning: should you decide to leave",
                        "the rooms by any method other than the exit portals,",
                        "you will be teleported to the entrance and have any",
                        "items that you picked up in the room removed.",
                    ],
                )?;
                19
            }
            19 => {
                player(host, this, &["Okay. Thanks!"])?;
                20
            }
            20 => {
                this.end(host)?;
                return Ok(true);
            }
            30 => {
                this.options(
                    host,
                    &content::java_plugin::lines(&[
                        "Can you tell me about this place again?",
                        "Can you explain the different portals?",
                        "About the progress hat...",
                        "Thanks, bye!",
                    ]),
                )?;
                31
            }
            31 => match button {
                1 => {
                    player(host, this, &["Can you tell me about this place again?"])?;
                    3
                }
                2 => {
                    player(host, this, &["Can you explain the different portals?"])?;
                    50
                }
                3 => {
                    player(host, this, &["About the progress hat..."])?;
                    100
                }
                4 => {
                    this.end(host)?;
                    return Ok(true);
                }
                _ => return Ok(true),
            },
            100 => {
                let p = player_of(this)?;
                let hat = constant(host, PROGRESS_HAT)?;
                if !has_item(host, &p, &hat)? {
                    npc(host, this, &["You want another one don't you."])?;
                    110
                } else {
                    npc(host, this, &["Which you have stored somewhere I'm sure."])?;
                    101
                }
            }
            101 => {
                player(host, this, &["Yes. What's it for?"])?;
                102
            }
            102 => {
                npc(
                    host,
                    this,
                    &[
                        "Collect Pizazz Points from the various areas and the",
                        "hat will remember your totals. Talk to the hat at any",
                        "time to find out what points you have. Go upstairs and",
                        "talk to the Rewards Guardian to claim items for the",
                    ],
                )?;
                103
            }
            103 => {
                npc(host, this, &["points."])?;
                30
            }
            110 => {
                player(host, this, &["Sorry, can I?"])?;
                111
            }
            111 => {
                let p = player_of(this)?;
                let hat = constant(host, PROGRESS_HAT)?;
                add_or_drop(host, &p, &hat)?;
                npc(
                    host,
                    this,
                    &[
                        "Here you go. Talk to the hat to find out your current",
                        "Pizazz Point totals.",
                    ],
                )?;
                30
            }
            40 => {
                player(host, this, &["OK."])?;
                41
            }
            41 => {
                npc(
                    host,
                    this,
                    &[
                        "Oh, and a word of warning: should you decide to log",
                        "out whilst in any of the rooms in the arena, you will be",
                        "teleported to the entrance and have any items that you",
                        "picked up in the room removed.",
                    ],
                )?;
                30
            }
            50 => {
                npc(
                    host,
                    this,
                    &[
                        "They lead to four areas to train your magic: The",
                        "Telekinetic Theatre, The Alchemists' Playground, The",
                        "Enchanting Chamber, and The Creature Graveyard.",
                    ],
                )?;
                51
            }
            51 => {
                this.options(
                    host,
                    &content::java_plugin::lines(&[
                        "What's the Telekinetic Theatre?",
                        "What's the Alchemists' Playground?",
                        "What's the Enchanting CHamber?",
                        "What's the Creature Gaveyard?",
                        "Thanks, bye!",
                    ]),
                )?;
                52
            }
            52 => match button {
                1 => {
                    player(host, this, &["What's the Telekinetic Theatre?"])?;
                    60
                }
                2 => {
                    player(host, this, &["What's the Alchemists' Playground?"])?;
                    70
                }
                3 => {
                    player(host, this, &["What's the Enchanting Chamber?"])?;
                    80
                }
                4 => {
                    player(host, this, &["What's the Creature Gaveyard?"])?;
                    90
                }
                5 => {
                    this.end(host)?;
                    return Ok(true);
                }
                _ => return Ok(true),
            },
            60 => {
                npc(
                    host,
                    this,
                    &[
                        "In there you can earn Telekinetic Pizazz Points for",
                        "trde upstairs.",
                    ],
                )?;
                61
            }
            61 => {
                player(host, this, &["What will I be doing in there?"])?;
                62
            }
            62 => {
                npc(
                    host,
                    this,
                    &[
                        "That depends on how much of a time-waster you are!",
                        "You are required to use the Telekinetic Grab spell in",
                        "order to move a statue throuhh a maze. Casting the",
                        "spell will move the statue towards you until it reaches a",
                    ],
                )?;
                63
            }
            63 => {
                npc(
                    host,
                    this,
                    &[
                        "wall. So by standing on the different sides of the maze",
                        "you can move the statue Nort, East, South or West.",
                        "You will be rewarded Pizazz Points for each maze",
                        "successfully solved.",
                    ],
                )?;
                51
            }
            70 => {
                npc(
                    host,
                    this,
                    &[
                        "In the playground you can earn Alchemist Pizazz",
                        "Points for trading with the rewards guardian upstairs.",
                    ],
                )?;
                71
            }
            71 => {
                player(host, this, &["What's in there?"])?;
                72
            }
            72 => {
                npc(
                    host,
                    this,
                    &[
                        "You'll find eight cupboards containing items you can",
                        "turn to gold using the low and high alchemy spells. The",
                        "money you earn will be taken from you upon leaving",
                        "the playground to pay for the upkeep of this training",
                    ],
                )?;
                73
            }
            73 => {
                let name = host.settings_name()?.ok_or(Error::Null)?;
                let mut first = text("arena and to help fund magic shops around ");
                first.extend(name);
                first.extend(text("."));
                let mut l = vec![Some(first)];
                for line in [
                    "You will be rewarded with 1 Pizazz Point for every",
                    "100 coins deposited and a percentage of the money you",
                    "create. Keep in mind that you will not be able to take",
                ] {
                    l.push(Some(text(line)));
                }
                this.npc_lines(host, &Lines::new(l))?;
                74
            }
            74 => {
                npc(host, this, &["more than 1000 coins back out with you."])?;
                75
            }
            75 => {
                player(host, this, &["Sounds simple."])?;
                51
            }
            80 => {
                npc(
                    host,
                    this,
                    &[
                        "In here you will be able to earn Enchantment Pizazz",
                        "Points for trade upstairs.",
                    ],
                )?;
                81
            }
            81 => {
                player(host, this, &["What will I have to do?"])?;
                82
            }
            82 => {
                npc(
                    host,
                    this,
                    &[
                        "You will find yourself amongst various piles of shapes.",
                        "You can pick up these shapes and use on of your",
                        "enchanting spells upon it to morph it into an orb. You'll",
                        "also see a hole in the centre of the room; put the orbs",
                    ],
                )?;
                83
            }
            83 => {
                npc(
                    host,
                    this,
                    &[
                        "in here and for every 20 we will credit you with a gift,",
                        "You will get Pizazz Points for every 10 shapes that",
                        "you convert and the amount of points depends on the",
                        "spell you use.",
                    ],
                )?;
                51
            }
            90 => {
                npc(
                    host,
                    this,
                    &[
                        "In here you will be able to earn Graveyard Pizazz",
                        "Points for trade upstairs.",
                    ],
                )?;
                91
            }
            91 => {
                player(host, this, &["But what do I have to do in there?"])?;
                92
            }
            92 => {
                npc(
                    host,
                    this,
                    &[
                        "Patience young one. A great many creatures die in",
                        "this world and much of their remainds can cause clutter.",
                        "We have taken it upon ourselves to teleport many",
                        "bones from these creatures into this graveyard for a",
                    ],
                )?;
                93
            }
            93 => {
                npc(
                    host,
                    this,
                    &[
                        "use. It's up to you to practice your bones to bannanas",
                        "spell in order to put these bones into immediate use -",
                        "nutritious food for monsters! Just convert the bones",
                        "and put them in the holes in the walls. There is a",
                    ],
                )?;
                94
            }
            94 => {
                npc(
                    host,
                    this,
                    &[
                        "drawback to this room however, the bones often fall on",
                        "people so you may want to eat some of those bannas",
                        "to stay alive. When people die we confiscate Pizazz",
                        "Points for the effort of teleporting incompetent mages.",
                    ],
                )?;
                51
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
