//! `LalliDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/LalliDialogue.kt). Lalli (1270),
//! the troll with the golden fleece, part of Olaf's trial in The Fremennik Trials: the stone soup (the stew's
//! `lalliStew*Added` attributes, then `lalliEatStew`) for the golden fleece (3693, `hasWool`); after the quest,
//! the fleece for 1,000 coins.
//!
//! Checked against fixtures/lalli-dialogue (oracle/lalli-dialogue compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). He never sets the plugin's `npc`, so his first id speaks. `open` prints
//! `lalliEatStew` to standard output first (the read and its cast are kept; the print is not).
use super::trials::{self as t, Say::*, dialogue, npcl, options, player_of, playerl};
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`.
pub const LALLI: i32 = 1270;
/// The golden fleece and coins.
pub const FLEECE: i32 = 3693;
pub const COINS: i32 = 995;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.LalliDialogue",
    topic: "lalli-dialogue",
    live: true,
};

/// `LalliDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LalliDialogue)
}

/// `LalliDialogue`: no state of its own.
pub struct LalliDialogue;

/// The stages that only say a line and move on, in the original's order.
const SCRIPT: &[(i32, t::Say, i32)] = &[
    (
        0,
        Nx(
            F::OldSneaky,
            &[
                "Bah! Puny humans always try steal Lalli's golden",
                "apples! You go away now!",
            ],
        ),
        1,
    ),
    (
        1,
        Px(
            F::Annoyed,
            &[
                "Actually, I'm not after your golden apples. I was",
                "wondering if I could have some golden wool, I need it",
                "to string a lyre.",
            ],
        ),
        2,
    ),
    (
        2,
        Nx(
            F::OldSneaky,
            &[
                "Ha! You not fool me human! Me am smart! Other",
                "trolls so jealous of how brainy I are, they kick me out",
                "of camp and make me live down here in cave! But me",
                "have last funny!",
            ],
        ),
        3,
    ),
    (
        3,
        Nx(
            F::OldSneaky,
            &[
                "Me find golden apples on tree and me build wall to stop",
                "anyone who not Lalli eating lovely golden apples! Did",
                "me not tell you I are smart?",
            ],
        ),
        4,
    ),
    (
        4,
        P(&[
            "Yes, yes, you are incredibly clever. Now please can I",
            "have some golden wool?",
        ]),
        5,
    ),
    (
        5,
        Nx(
            F::OldSneaky,
            &[
                "Hmm, me think you not really think I are clever. Me",
                "think you is trying to trick Lalli. Me not like you as much",
                "as other human. He give me present. I give him wool.",
            ],
        ),
        6,
    ),
    (
        10,
        Nx(
            F::OldSneaky,
            &[
                "Human call itself Askeladden! It not trick Lalli. Lalli do",
                "good deal with human! Stupid human get some dumb",
                "wool, but did not get golden apples!",
            ],
        ),
        11,
    ),
    (
        20,
        Nx(F::OldSneaky, &["Me no believe you tell truth. Go away."]),
        1000,
    ),
    (30, Nx(F::OldSneaky, &["Me think about that."]), 1000),
    (
        50,
        Nx(
            F::OldSneaky,
            &[
                "Bah! Puny humans always try steal Lalli's golden",
                "apples! You go away now!",
            ],
        ),
        51,
    ),
    (
        51,
        P(&[
            "Wait! I have something that might interest you... a pet",
            "rock!",
        ]),
        52,
    ),
    (
        52,
        Nx(
            F::OldLaugh2,
            &[
                "Hah! You think me stupid or something human? Me",
                "already got one! Me don't want lots of baby rocks either,",
                "so me don't want another one around the place!",
            ],
        ),
        53,
    ),
    (
        53,
        Px(
            F::HalfCrying,
            &["Please... all I want is some of your golden wool..."],
        ),
        54,
    ),
    (
        54,
        Nx(
            F::OldSneaky,
            &[
                "Stupid human think he can trick me into giving away",
                "some golden apples! Hah! Golden apples is all me got to",
                "eat. you not get them. no way!",
            ],
        ),
        55,
    ),
    (
        55,
        Px(
            F::HalfThinking,
            &[
                "Hmm... So you're hungry? I think I will have the",
                "perfect thing for you to eat... I just need to get myself",
                "an onion, a potato, and a cabbage...",
            ],
        ),
        56,
    ),
    (58, Pl(F::Neutral, "Not just yet..."), 1000),
    (60, Pl(F::Happy, "Indeed it is. Try it and see."), 61),
    (
        61,
        Nl(
            F::OldHappy,
            "Hmm... YUM! That are delicious! Me never know human know to make soup out of stone? It some special stone?",
        ),
        62,
    ),
    (
        62,
        Pl(F::Neutral, "Indeed it is. But I'm willing to trade it."),
        63,
    ),
    (
        65,
        Nl(
            F::OldHappy,
            "Your soup very tasty, human! But me still not want trade golden apples for your stone. Me think pet rock get jealous.",
        ),
        66,
    ),
    (
        66,
        Pl(
            F::Angry,
            "I. DON'T. WANT. ANY. GOLDEN. APPLES. ALL. I. WANT. IS. A. GOLDEN. FLEECE.",
        ),
        67,
    ),
    (
        68,
        Nl(
            F::OldNormal,
            "Me would give you golden fleece if me think you have enough room in your inventory.",
        ),
        1000,
    ),
    (
        70,
        Nl(
            F::OldHappy,
            "Here you go. Hah! Me trick you Human! All you got is worthless golden fleece! Me got very rare soup-making stone!",
        ),
        71,
    ),
    (
        75,
        Nl(
            F::OldHappy,
            "Hah! How you like worthless golden fleece! Me very like rare soup-making stone!",
        ),
        76,
    ),
    (
        76,
        Pl(
            F::Happy,
            "Oh it's great, thank you again for the fleece Lalli, I hope you're enjoying your soup",
        ),
        1000,
    ),
    (
        100,
        Nl(
            F::OldHappy,
            "Ha! Stupid human! You no get any golden apples! Even though me much like stone soup!",
        ),
        101,
    ),
    (
        101,
        Pl(F::Asking, "Can I please have some more golden wool?"),
        102,
    ),
    (
        102,
        Nl(
            F::OldHappy,
            "Me will sell you some golden wool, but me no sell you any golden apples!",
        ),
        103,
    ),
    (103, Pl(F::Happy, "How much for the golden wool?"), 104),
    (
        107,
        Nl(
            F::OldHappy,
            "Ha! Stupid human think he buy golden apples, but he actually get stupid wool! Hahaha!",
        ),
        1000,
    ),
    (
        115,
        Pl(F::Thinking, "I don't even have that much cash on me..."),
        116,
    ),
    (
        116,
        Nl(
            F::OldNormal,
            "Well stupid bad trade human don't get no wool then! Or any golden apples!",
        ),
        1000,
    ),
];

const STEW: [&str; 4] = [
    "lalliStewCabbageAdded",
    "lalliStewOnionAdded",
    "lalliStewPotatoAdded",
    "lalliStewRockAdded",
];

impl<H: content::Host> PluginBody<H> for LalliDialogue {
    fn class_name(&self) -> &str {
        "LalliDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![LALLI])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LalliDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        // `player?.let { ... }`: nothing without a player.
        let Some(p) = this.player() else {
            return Ok(true);
        };
        // `println(it.getAttribute("lalliEatStew", false))`: println(Boolean), so a stored non-Boolean fails the
        // cast; the print itself is standard output.
        t::attr_bool(host, &p, "lalliEatStew")?;
        if t::complete(host, &p)? {
            playerl(host, this, F::Neutral, "Hello there.")?;
            this.set_stage(100);
            return Ok(true);
        }
        let mut all = true;
        for key in STEW {
            if !t::attr_bool(host, &p, key)? {
                all = false;
                break;
            }
        }
        if all {
            npcl(host, this, F::OldNormal, "It am ready now?")?;
            this.set_stage(60);
            return Ok(true);
        }
        let mut any = false;
        for key in STEW {
            if t::attr_bool(host, &p, key)? {
                any = true;
                break;
            }
        }
        if any {
            npcl(host, this, F::OldNormal, "It am ready now?")?;
            this.set_stage(58);
            return Ok(true);
        }
        if t::attr_bool(host, &p, "lalliEatStew")? {
            playerl(host, this, F::Neutral, "Hello there.")?;
            this.set_stage(65);
            return Ok(true);
        }
        if t::attr_bool(host, &p, "hasWool")? {
            playerl(host, this, F::Neutral, "Hello there.")?;
            this.set_stage(75);
            return Ok(true);
        }
        if t::attr_bool(host, &p, "fremtrials:askeladden-talkedto")? {
            t::player(host, this, &["Hello there."])?;
            this.set_stage(50);
            return Ok(true);
        }
        if t::complete(host, &p)? {
            playerl(host, this, F::Happy, "Hello there.")?;
            this.set_stage(100);
            return Ok(true);
        }
        if t::repo_stage(host, &p)? > 0 {
            t::player(host, this, &["Hello there."])?;
            this.set_stage(0);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            6 => {
                options(
                    host,
                    this,
                    &[
                        "Other human?",
                        "No, honest, you're REALLY clever.",
                        "Can I give you a present?",
                    ],
                )?;
                this.set_stage(7);
            }
            7 => match button {
                1 => {
                    t::player(
                        host,
                        this,
                        &[
                            "Other human? You mean someone else has been here",
                            "and you gave them wool?",
                        ],
                    )?;
                    this.set_stage(10);
                }
                2 => {
                    t::player(host, this, &["No, honest, you're REALLY clever!"])?;
                    this.set_stage(20);
                }
                3 => {
                    t::player(host, this, &["Can I give you a present."])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            11 => {
                t::player(host, this, &["I see... okay, well, bye!"])?;
                let p = player_of(this)?;
                t::set_true(host, &p, "/save:fremtrials:lalli-talkedto")?;
                this.set_stage(1000);
            }
            56 => {
                dialogue(
                    host,
                    this,
                    &[
                        "You have a cunning plan to trick this troll. You need your pet rock,",
                        "a cabbage, a potato and an onion.",
                    ],
                )?;
                // The original's key, doubled prefix and all.
                let p = player_of(this)?;
                t::remove(host, &p, "fremtrials:fremtrials:lalli-talkedto")?;
                this.set_stage(1000);
            }
            63 => {
                npcl(
                    host,
                    this,
                    F::OldSneaky,
                    "Let me think about that, me like to think.",
                )?;
                let p = player_of(this)?;
                t::set_true(host, &p, "/save:lalliEatStew")?;
                for key in [
                    "lalliStewOnionAdded",
                    "lalliStewPotatoAdded",
                    "lalliStewCabbageAdded",
                    "lalliStewRockAdded",
                ] {
                    t::remove(host, &p, key)?;
                }
                this.set_stage(1000);
            }
            67 => {
                let l = "Gee, sorry human, all you have do is ask, me not need you to shout. You act like you think Lalli am stupid or something...";
                npcl(host, this, F::OldAlmostCrying, l)?;
                let p = player_of(this)?;
                // `inventory.isFull`: `freeSlots() < 1`.
                let full = content::Services::container_free_slots(
                    host,
                    &p,
                    content::Container::Inventory,
                )? < 1;
                this.set_stage(if full { 68 } else { 70 });
            }
            71 => {
                playerl(host, this, F::Happy, "Glad you're happy Lalli!")?;
                let p = player_of(this)?;
                t::inv_add(host, &p, FLEECE)?;
                t::set_true(host, &p, "/save:hasWool")?;
                t::remove(host, &p, "lalliEatStew")?;
                this.set_stage(1000);
            }
            104 => {
                npcl(
                    host,
                    this,
                    F::OldHappy,
                    "Me want 1000 coins! You pay or go!",
                )?;
                let p = player_of(this)?;
                let paid = content::Services::api_in_inventory(host, &p, COINS, 1000)?;
                this.set_stage(if paid { 105 } else { 115 });
            }
            105 => {
                options(host, this, &["Pay", "Don't pay"])?;
                this.set_stage(106);
            }
            106 => match button {
                1 => {
                    playerl(host, this, F::Happy, "Is that all? Here you go!")?;
                    let p = player_of(this)?;
                    let coins =
                        crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, 1000)?;
                    content::Services::api_remove_item(
                        host,
                        &p,
                        content::ItemArg::Item(&coins),
                        content::ApiContainer::Inventory,
                    )?;
                    t::api_add(host, &p, FLEECE)?;
                    this.set_stage(107);
                }
                2 => {
                    let l = "You no pay, then you go! You no get any golden apples!";
                    npcl(host, this, F::OldHappy, l)?;
                    this.set_stage(1000);
                }
                _ => {}
            },
            1000 => this.end(host)?,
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
