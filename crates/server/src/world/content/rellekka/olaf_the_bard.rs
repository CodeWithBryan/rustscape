//! `OlafTheBard` (content/region/fremennik/rellekka/quest/thefremenniktrials/OlafTheBard.kt). Olaf the Bard
//! (1269), a councillor of The Fremennik Trials: his trial (the lyre and the longhall concert,
//! `fremtrials:olaf-accepted`; `lyreConcertPlayed` for his vote) and his link of Sigmund's trade chain (his love
//! ballad 3699 for Yrsa's sturdy boots 3700).
//!
//! Checked against fixtures/olaf-the-bard (oracle/olaf-the-bard compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). He never sets the plugin's `npc`, so his first id speaks.
use super::trials::{self as t, Say::*, npc, npcl, options, player, player_of, playerl};
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`.
pub const OLAF: i32 = 1269;
/// The sturdy boots and the love ballad.
pub const BOOTS: i32 = 3700;
pub const BALLAD: i32 = 3699;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.OlafTheBard",
    topic: "olaf-the-bard",
    live: true,
};

/// `OlafTheBard`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(OlafTheBard)
}

/// `OlafTheBard`: no state of its own.
pub struct OlafTheBard;

const SCRIPT: &[(i32, t::Say, i32)] = &[
    (0, P(&["Are you a member of the council?"]), 1),
    (
        1,
        N(&[
            "Why, indeed I am, outerlander! My talents as an",
            "exemplary musician made it difficult for them not to",
            "accept me! Why do you wish to know this?",
        ]),
        2,
    ),
    (
        2,
        P(&[
            "Well, I ask because I am currently doing the",
            "Fremennik trials so as to join you clan. I need seven",
            "of the twelve council of elders to vote for me.",
        ]),
        3,
    ),
    (
        3,
        N(&[
            "Ahhh... and you wish to earn my vote? I will gladly",
            "accept you as a Fremennik should you be able to prove",
            "yourself to have a little musical ability!",
        ]),
        4,
    ),
    (4, P(&["So how would I do that?"]), 5),
    (
        5,
        N(&[
            "Why, by playing in our longhall! All you need to do is",
            "impress the revellers there with a few verses of an epic",
            "of your own creation!",
        ]),
        6,
    ),
    (
        6,
        N(&[
            "So what say you outerlander? Are you up for the",
            "challenge?",
        ]),
        7,
    ),
    (10, P(&["So how would I go about writing this epic?"]), 11),
    (
        11,
        N(&[
            "Well, first of all you are going to need an instrument.",
            "Like all true bards you are going to have to make this",
            "yourself.",
        ]),
        12,
    ),
    (12, P(&["How do I make an instrument?"]), 13),
    (
        13,
        N(&[
            "Well, it is a long and drawn-out process. Just east of",
            "this village there is an unusually musical tree that can",
            "be used to make very high quality instruments.",
        ]),
        14,
    ),
    (
        14,
        N(&[
            "Cut a piece from it, and then carve it into a special",
            "shape that will allow you to string it. Using a knife as",
            "you would craft any other wooden object would be best",
            "for this.",
        ]),
        15,
    ),
    (15, P(&["Then what do I need to do?"]), 16),
    (
        16,
        N(&[
            "Next you will need to string your lyre. There is a troll",
            "to the South-east who has some golden wool. I would",
            "not recommend using anything else to string your lyre",
            "with.",
        ]),
        17,
    ),
    (17, P(&["Anything else?"]), 18),
    (
        18,
        N(&[
            "Well, when you have crafted your lyre you will need",
            "the blessing of the Fossegrimen to tune your lyre to",
            "perfection before you even consider a public",
            "performance.",
        ]),
        19,
    ),
    (19, P(&["Who or what is Fossegrimen?"]), 20),
    (
        20,
        N(&[
            "Fossegrimen is a lake spirit that lives just a little way",
            "South-west of this village. Make her an offering of fish,",
            "and you will then be ready for your performance.",
        ]),
        21,
    ),
    (
        21,
        N(&[
            "Make sure you give her a suitable offering however. If",
            "the offering is found to be unworthy, then you may",
            "find yourself unable to play your lyre with any skill at",
            "all!",
        ]),
        22,
    ),
    (22, P(&["So what would be a worthy offering?"]), 23),
    (
        23,
        N(&[
            "A raw shark, manta ray, or sea turtle should be",
            "sufficient as an offering.",
        ]),
        24,
    ),
    (24, P(&["Ok, what else do I need to do?"]), 25),
    (
        25,
        N(&[
            "When you have crafted your lyre and been blessed by",
            "Fossegrimen, then you will finally be ready to make",
            "your performance to the revellers at the longhall.",
        ]),
        26,
    ),
    (
        26,
        N(&[
            "Head past the bouncers and onto the stage, and then",
            "begin to play. If all goes well, you should find the music",
            "spring to your mind and sing your own epic on the",
            "spot",
        ]),
        27,
    ),
    (
        27,
        N(&[
            "I will observe both you and the audience, and if you",
            "show enough talent, I will happily vote in your favour at",
            "the council of elders.",
        ]),
        28,
    ),
    (
        28,
        N(&[
            "Is that clear enough, outerlander? Would you like me",
            "to repeat anything?",
        ]),
        29,
    ),
    (29, P(&["No thanks. I think I've got it."]), 1000),
    (
        40,
        Nl(
            F::Happy,
            "You have a truly poetic soul! Anyone who can compose such a beautiful epic, and then perform it so flawlessly can only bring good to our clan!",
        ),
        41,
    ),
    (41, Pl(F::Thinking, "Erm... so that's a yes, then?"), 42),
    (
        50,
        Nl(
            F::Happy,
            " Well, as official Fremennik bard, it falls within my remit to compose all music for the tribe. I am fully versed in all the various types of romantic music.",
        ),
        51,
    ),
    (51, Pl(F::Happy, "Great! Can you write me one then?"), 52),
    (
        52,
        Nl(
            F::Thinking,
            "Well... Normally I would be thrilled at the chance to show my skill as a poet in composing a seductively romantic ballad...",
        ),
        53,
    ),
    (
        53,
        Pl(F::Annoyed, "Let me guess; Here comes the 'but'."),
        54,
    ),
    (
        54,
        Nl(
            F::Sad,
            "...but unfortunately I cannot concentrate fully upon my work recently.",
        ),
        55,
    ),
    (55, Pl(F::Asking, "Why is that then?"), 56),
    (
        56,
        Nl(
            F::Neutral,
            "It is these old worn out shoes of mine... As a bard I am expected to wander the lands, singing of the glorious battles of our warriors.",
        ),
        57,
    ),
    (
        60,
        Nl(
            F::Annoyed,
            "I'm sorry outerlander... If I did, I would not trouble you to go and find them for me, would I?",
        ),
        1000,
    ),
    (
        65,
        Nl(
            F::Happy,
            "That depends outerlander... Do you have some new boots for me? My feet get so tired roaming the land...",
        ),
        66,
    ),
    (
        67,
        Nl(
            F::Happy,
            "Oh! Superb! Those are great! They're just what I was looking for! Here, take this song with my compliments! It is one of my finest works yet!",
        ),
        1000,
    ),
    (
        70,
        Nl(
            F::Happy,
            "Ahhh.... outerlander... it is the most beautiful romantic ballad I have ever been inspired to write...",
        ),
        71,
    ),
    (
        71,
        Nl(
            F::Happy,
            "Only a woman with a heart of icy stone could fail be to be moved by its beauty!",
        ),
        72,
    ),
    (72, Pl(F::Happy, "Thanks! That sounds perfect!"), 1000),
    (75, Nl(F::Happy, "Only if it's a new pair of boots."), 1000),
    (
        100,
        Nl(
            F::Happy,
            "Well that is an interesting question. Let me let you into a little secret. If you make another offering to the Fossegrimen you will learn a secret melody.",
        ),
        101,
    ),
    (101, Pl(F::Asking, "What kind of melody?"), 102),
    (
        102,
        Nl(
            F::Happy,
            "It is the song of Rellekka. When you play it, it will bring you back to this town where you are in this world.",
        ),
        103,
    ),
    (
        103,
        Nl(
            F::Happy,
            "We often go adventuring with bards for precisely this reason. No matter where we have ended up we can return safe and sound to home.",
        ),
        104,
    ),
    (104, Pl(F::Happy, "Thanks, Olaf!"), 1000),
    (
        150,
        Nl(
            F::Happy,
            "I am afraid I cannot speak to outerlanders. Besides, I am busy composing an epic.",
        ),
        1000,
    ),
];

impl<H: content::Host> PluginBody<H> for OlafTheBard {
    fn class_name(&self) -> &str {
        "OlafTheBard"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![OLAF])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, OlafTheBard).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        if t::holds(host, &p, BOOTS)? {
            let l = "Hello Olaf. Do you have a beautiful love song written for me?";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(65);
        } else if t::holds(host, &p, BALLAD)? {
            playerl(
                host,
                this,
                F::Asking,
                "So you think this song is pretty good then?",
            )?;
            this.set_stage(70);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            playerl(
                host,
                this,
                F::Asking,
                "I've got a trade item; is it for you?",
            )?;
            this.set_stage(75);
        } else if t::attr_is(host, &p, "sigmund-steps", 3)? {
            let l = "I don't suppose you have any idea where I could find some custom sturdy boots, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(60);
        } else if t::attr_is(host, &p, "sigmund-steps", 2)? {
            let l = "I don't suppose you have any idea where I could find a love ballad, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(50);
        } else if t::attr_bool(host, &p, "lyreConcertPlayed")? {
            let l = "So can I rely on your vote with the council of elders in my favour?";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(40);
        } else if t::attr_bool(host, &p, "fremtrials:olaf-accepted")? {
            npc(host, this, &["I can't wait to see your performance."])?;
            this.set_stage(1000);
        } else if t::complete(host, &p)? {
            let name = t::attr_show(host, &p, "fremennikname", "schlonko")?;
            let l = format!(
                "Hello again to you, {name}. Us bards should stick together, what can I do for you?"
            );
            npcl(host, this, F::Happy, &l)?;
            this.set_stage(98);
        } else if t::api_stage(host, &p)? > 0 {
            npc(host, this, &["Hello? Yes? You want something outerlander?"])?;
            this.set_stage(0);
        } else {
            playerl(host, this, F::Happy, "Hello there. So you're a bard?")?;
            this.set_stage(150);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            7 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(8);
            }
            8 => match button {
                1 => {
                    player(
                        host,
                        this,
                        &[
                            "Sure! This certainly sounds pretty easy to accomplish.",
                            "I'll have your vote in no time!",
                        ],
                    )?;
                    this.set_stage(9);
                }
                2 => {
                    player(host, this, &["No, that sounds like too much work."])?;
                    this.set_stage(1000);
                }
                _ => {}
            },
            9 => {
                npc(
                    host,
                    this,
                    &[
                        "That is great news outerlander! We always need more",
                        "music lovers here!",
                    ],
                )?;
                this.set_stage(10);
                let p = player_of(this)?;
                t::set_true(host, &p, "/save:fremtrials:olaf-accepted")?;
            }
            42 => {
                let l =
                    "Absolutely! We must collaborate together on a duet sometime, don't you think?";
                npcl(host, this, F::Happy, l)?;
                // ContentAPI `setAttribute` and `getAttribute`.
                let p = player_of(this)?;
                api_vote(host, &p)?;
                this.set_stage(1000);
            }
            57 => {
                let l = "If you can find me a pair of sturdy boots to replace these old worn out ones of mine, I will be happy to spend the time on composing you a romantic ballad.";
                npcl(host, this, F::Neutral, l)?;
                let p = player_of(this)?;
                t::increment(host, &p, "sigmund-steps")?;
                this.set_stage(1000);
            }
            66 => {
                playerl(host, this, F::Happy, "As a matter of fact - I do!")?;
                let p = player_of(this)?;
                t::api_remove(host, &p, BOOTS)?;
                t::api_add(host, &p, BALLAD)?;
                this.set_stage(67);
            }
            98 => {
                options(host, this, &["I was wondering...", "I forget now..."])?;
                this.set_stage(99);
            }
            99 => match button {
                1 => {
                    let l = "I was wondering... Can I learn to play my lyre again?";
                    playerl(host, this, F::Asking, l)?;
                    this.set_stage(100);
                }
                2 => {
                    playerl(host, this, F::Thinking, "I forget now...")?;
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

/// ContentAPI `setAttribute(player, "/save:fremtrials:olaf-vote", true)`, then
/// `setAttribute(player, "/save:fremtrials:votes", getAttribute(player, "fremtrials:votes", 0) + 1)`.
fn api_vote<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    use crate::world::content::Attr;
    content::Services::api_set_attribute(host, p, "/save:fremtrials:olaf-vote", Attr::Bool(true))?;
    let votes = match content::Services::api_get_attribute(
        host,
        p,
        "fremtrials:votes",
        Some(Attr::Int(0)),
    )? {
        Some(Attr::Int(n)) => n,
        _ => return Err(crate::world::dialogue::Error::Cast),
    };
    content::Services::api_set_attribute(
        host,
        p,
        "/save:fremtrials:votes",
        Attr::Int(votes.wrapping_add(1)),
    )
}
