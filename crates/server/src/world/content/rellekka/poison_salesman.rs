//! `PoisonSalesman` (content/region/fremennik/rellekka/quest/thefremenniktrials/PoisonSalesman.kt). The poison
//! salesman (820) in Seers' Village: his Murder Mystery talk (the poison clue) and, for The Fremennik Trials, the
//! low-alcohol keg (3712) for 250 coins, part of Manni's trial.
//!
//! Checked against fixtures/poison-salesman (oracle/poison-salesman compiles it unchanged under the quest kit's
//! overlay, with a compile-only stand-in for MurderMystery's companion constant; docs/fremennik-trials.md). Both
//! stages are read from the repository at every `handle`, before the stage, as in the original. He never sets the
//! plugin's `npc`, so his first id speaks.
use super::trials::{self as t, Say::*, dialogue, npc, options, player, player_of};
use crate::world::{
    content::{
        self, Attr, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, Target,
        Topic, TopicData,
    },
};

/// `getIds()`.
pub const SALESMAN: i32 = 820;
/// The low-alcohol keg, coins and the pungent pot.
pub const LOW_ALCOHOL_KEG: i32 = 3712;
pub const COINS: i32 = 995;
pub const PUNGENT_POT: i32 = 1812;
/// `MurderMystery.attributePoisonClue`.
pub const POISON_CLUE: &str = "/save:quest:murdermystery-poisonclue";
const END: i32 = 1_000_000;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.PoisonSalesman",
    topic: "poison-salesman",
    live: true,
};

/// `PoisonSalesman`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PoisonSalesman)
}

/// `PoisonSalesman`: no state of its own.
pub struct PoisonSalesman;

/// The stages that only say a line and move on, in the original's order.
const SCRIPT: &[(i32, t::Say, i32)] = &[
    (11, P(&["Didn't you used to sell poison?"]), 12),
    (
        12,
        N(&[
            "That I did indeed! Peter Potter's Patented",
            "Multipurpose poison! A miracle of modern apothecarys!",
            "My exclusive concoction has been tested on...",
        ]),
        13,
    ),
    (
        13,
        P(&["Uh, yeah. I've already heard the sales pitch."]),
        14,
    ),
    (14, N(&["Sorry stranger, old habits die hard I guess."]), 15),
    (15, P(&["So you don't sell poison anymore?"]), 16),
    (
        16,
        N(&[
            "Well I would, but I ran out of stock. Business wasn't",
            "helped with that stuff that happened up at the Sinclair",
            "Mansion much either, I'll be honest.",
        ]),
        17,
    ),
    (
        17,
        N(&[
            "So, being the man of enterprise that I am I decided to",
            "branch out a little bit!",
        ]),
        18,
    ),
    (18, P(&["Into alcohol?"]), 19),
    (
        19,
        N(&[
            "Absolutely! The basic premise between alcohol and poison",
            "is pretty much the same, after all! The difference is that",
            "my alcohol has a unique property others do not!",
        ]),
        20,
    ),
    (20, P(&["And what is that?"]), 21),
    (
        22,
        N(&[
            "Ever been too drunk to find your own home? Ever",
            "wished that you could party away all night long, and",
            "still wake up fresh as a daisy the next morning?",
        ]),
        23,
    ),
    (
        23,
        N(&[
            "Thanks to the miracles of modern magic we have come",
            "up with just the solution you need! Peter Potter's",
            "Patented Party Potions!",
        ]),
        24,
    ),
    (
        24,
        N(&[
            "It looks just like beer! It tastes just like beer! It smells",
            "just like beer! But... it's not beer!",
        ]),
        25,
    ),
    (
        25,
        N(&[
            "Our mages have mused for many moments to bring",
            "you this miracle of modern magic! It has all the great",
            "tastes you'd expect, but contains absolutely no alcohol!",
        ]),
        26,
    ),
    (
        26,
        N(&[
            "That's right! You can drink Peter Potter's Patented",
            "Party Potion as much as you want, and suffer",
            "absolutely no ill effects whatsoever!",
        ]),
        27,
    ),
    (
        27,
        N(&[
            "The clean fresh taste you know you can trust, from",
            "the people who brought you: Peter Potters Patented",
            "multipurpose poison, Pete Potters peculiar paint packs",
        ]),
        28,
    ),
    (
        28,
        N(&[
            "and Peter Potters paralyzing panic pins. Available now",
            "from all good stockists! Ask your local bartender now,",
            "and experience the taste revolution of the century!",
        ]),
        29,
    ),
    (30, P(&["So.. when you say 'all good stockists'..."]), 31),
    (31, N(&["Yes?"]), 32),
    (32, P(&["How many inns actually sell this stuff?"]), 33),
    (
        33,
        N(&[
            "Well.. nobody has actually bought any yet. Everyone I",
            "try and sell it to always asks me what exactly the point",
            "of beer that has absolutely no effect on you is.",
        ]),
        34,
    ),
    (34, P(&["So what is the point?"]), 35),
    (
        35,
        N(&["Well... Um... Er... Hmmm. You, er, don't get drunk."]),
        36,
    ),
    (36, P(&["I see..."]), 37),
    (
        37,
        N(&[
            "Aw man.. you don't want any now do you? I've really",
            "tried to push this product, but I just don't think the",
            "world is ready for beer that doesn't get you drunk.",
        ]),
        38,
    ),
    (
        38,
        N(&[
            "I'm a man ahead of my time I tell you! It's not that",
            "my products are bad, it's that they're too good for the",
            "market!",
        ]),
        39,
    ),
    (
        39,
        P(&["Actually, I would like some. How much do you want for it?"]),
        40,
    ),
    (
        40,
        N(&[
            "Y-you would??? Um, okay! I knew I still had the old",
            "salesmans skills going on!",
        ]),
        41,
    ),
    (
        41,
        N(&[
            "I will sell you a keg of it for only 250 gold pieces! So",
            "What do you say?",
        ]),
        42,
    ),
    (45, N(&["Well come back when you do!"]), 1000000),
    (
        50,
        Nl(
            F::Neutral,
            "There was a murder at the Sinclair house??? That's terrible! And I was only there the other day too! They bought the last of my Patented Multi Purpose Poison!",
        ),
        51,
    ),
    (
        52,
        Nl(F::Neutral, "Aaaaah... a miracle of modern apothecaries!"),
        53,
    ),
    (
        53,
        Nl(
            F::Neutral,
            "This exclusive concoction has been tested on all known forms of life and been proven to kill them all in varying dilutions from cockroaches to king dragons!",
        ),
        54,
    ),
    (
        54,
        Nl(
            F::Neutral,
            "So incredibly versatile, it can be used as pest control, a cleansing agent, drain cleaner, metal polish and washes whiter than white,",
        ),
        55,
    ),
    (
        55,
        Nl(
            F::Neutral,
            "all with our uniquely fragrant concoction that is immediately recognisable across the land as Peter Potter's Patented Poison potion!!!",
        ),
        56,
    ),
    (
        57,
        Nl(
            F::Neutral,
            "I'd love to sell you some but I've sold out recently. That's just how good it is! Three hundred and twenty eight people in this area alone cannot be wrong!",
        ),
        58,
    ),
    (
        58,
        Nl(
            F::Neutral,
            "Nine out of Ten poisoners prefer it in controlled tests!",
        ),
        59,
    ),
    (
        59,
        Nl(
            F::Neutral,
            "Can I help you with anything else? Perhaps I can take your name and add it to our mailing list of poison users? We will only send you information related to the use of poison and other Peter Potter Products!",
        ),
        60,
    ),
    (60, Pl(F::Neutral, "Uh... no, it's ok. Really."), 1000000),
    (
        61,
        Nl(
            F::Happy,
            "Well, Peter Potter's Patented Multi Purpose Poison is a product of such obvious quality that I am glad to say I managed to sell a bottle to each of the Sinclairs!",
        ),
        62,
    ),
    (
        62,
        Nl(
            F::Happy,
            "Anna, Bob, Carol, David, Elizabeth and Frank all bought a bottle! In fact they bought the last of my supplies!",
        ),
        63,
    ),
    (
        63,
        Nl(
            F::Happy,
            "Maybe I can take your name and address and I will personally come and visit you when stocks return?",
        ),
        64,
    ),
    (
        65,
        Nl(
            F::Neutral,
            "I'm afraid I am totally out of stock at the moment after my successful trip to the Sinclairs' House the other day.",
        ),
        66,
    ),
    (
        66,
        Nl(
            F::Neutral,
            "But don't worry! Our factories are working overtime to produce Peter Potter's Patented Multi Purpose Poison!",
        ),
        67,
    ),
    (
        67,
        Nl(
            F::Neutral,
            "Possibly the finest multi purpose poison and cleaner yet available to the general market.",
        ),
        68,
    ),
    (
        68,
        Nl(
            F::Neutral,
            "And its unique fragrance makes it the number one choice for cleaners and exterminators the whole country over!",
        ),
        1000000,
    ),
    (
        70,
        Nl(
            F::Thinking,
            "Hmmm... yes, that smells exactly like my Patented Multi Purpose Poison, but I don't see how it could be. It quite clearly says on the label of all bottles",
        ),
        71,
    ),
    (
        71,
        Nl(
            F::Thinking,
            "'Not to be taken internally - EXTREMELY POISONOUS'.",
        ),
        72,
    ),
    (
        72,
        Pl(F::Thinking, "Perhaps someone else put it in his wine?"),
        73,
    ),
    (
        73,
        Nl(F::Thinking, "Yes... I suppose that could have happened..."),
        1000000,
    ),
];

/// `Topic(text, stage)` (ASKING) or `IfTopic(text, stage, condition)`.
fn topic<H: d::Host>(message: &str, stage: i32, condition: Option<bool>) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: d::text(message),
        to_stage: Target::Stage(stage),
        skip_player: false,
        show_condition: condition,
    })
}

impl<H: content::Host> PluginBody<H> for PoisonSalesman {
    fn class_name(&self) -> &str {
        "PoisonSalesman"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SALESMAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, PoisonSalesman).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        options(
            host,
            this,
            &[
                "Talk about the Murder Mystery Quest",
                "Talk about the The Fremennik Trials",
            ],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let murder = quest_value(host, &p, "MURDER_MYSTERY", QuestCall::RepositoryStage)?;
        let trials = t::repo_stage(host, &p)?;
        let stage = this.stage();
        match stage {
            0 => match button {
                1 => match murder {
                    0 => {
                        let l = "I'm afraid I'm all sold out of poison at the moment. People know a bargain when they see it!";
                        t::npcl(host, this, F::Neutral, l)?;
                        this.set_stage(END);
                    }
                    1 => {
                        let l = "I'm investigating the murder at the Sinclair house.";
                        t::playerl(host, this, F::Neutral, l)?;
                        this.set_stage(50);
                    }
                    100 => {
                        let l = "I hear you're pretty smart to have solved the Sinclair Murder!";
                        t::npcl(host, this, F::Neutral, l)?;
                        this.set_stage(END);
                    }
                    _ => {}
                },
                2 => {
                    player(host, this, &["Hello."])?;
                    this.set_stage(10);
                }
                _ => {}
            },
            10 => {
                if trials == 0 {
                    npc(
                        host,
                        this,
                        &["Come see me if you ever need low-alcohol beer!"],
                    )?;
                    this.set_stage(END);
                } else if trials > 30 {
                    npc(
                        host,
                        this,
                        &["Thanks for buying out all that low-alcohol beer!"],
                    )?;
                    this.set_stage(END);
                } else if trials > 0 {
                    npc(
                        host,
                        this,
                        &[
                            "Howdy! You seem like someone with discerning taste!",
                            "Howsabout you try my brand new range of alcohol?",
                        ],
                    )?;
                    this.set_stage(11);
                }
            }
            21 => {
                dialogue(host, this, &["The salesman takes a deep breath."])?;
                this.set_stage(22);
            }
            29 => {
                dialogue(
                    host,
                    this,
                    &["He seems to have finished for the time being."],
                )?;
                this.set_stage(30);
            }
            42 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(43);
            }
            43 => match button {
                1 => {
                    player(host, this, &["Yes please!"])?;
                    this.set_stage(44);
                }
                2 => {
                    player(host, this, &["No, thanks."])?;
                    this.set_stage(END);
                }
                _ => {}
            },
            44 => {
                let coins = crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, 250)?;
                if content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &coins,
                )? {
                    let coins =
                        crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, 250)?;
                    content::Services::container_remove(host, &p, Container::Inventory, &coins)?;
                    t::inv_add(host, &p, LOW_ALCOHOL_KEG)?;
                    npc(host, this, &["Here you go."])?;
                    this.set_stage(END);
                } else {
                    player(host, this, &["I don't seem to have enough."])?;
                    this.set_stage(45);
                }
            }
            51 => {
                let pot = content::Services::api_in_inventory(host, &p, PUNGENT_POT, 1)?;
                let topics = [
                    topic("Patented Multi Purpose Poison?", 52, None),
                    topic("Who did you sell Poison to at the house?", 61, None),
                    topic("Can I buy some Poison?", 65, None),
                    topic(
                        "I have this pot I found at the murder scene...",
                        69,
                        Some(pot),
                    ),
                ];
                this.show_topics(host, &topics)?;
            }
            56 => {
                dialogue(host, this, &["The salesman stops for breath."])?;
                this.set_stage(57);
            }
            64 => {
                t::playerl(host, this, F::Thinking, "Uh...no, it's ok.")?;
                content::Services::api_set_attribute(host, &p, POISON_CLUE, Attr::Int(1))?;
                this.set_stage(END);
            }
            69 => {
                dialogue(
                    host,
                    this,
                    &[
                        "You show the poison salesman the pot you found at the murder",
                        "scene with the unusual smell.",
                    ],
                )?;
                this.set_stage(70);
            }
            END => this.end(host)?,
            _ => {
                t::script(host, this, stage, SCRIPT)?;
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
