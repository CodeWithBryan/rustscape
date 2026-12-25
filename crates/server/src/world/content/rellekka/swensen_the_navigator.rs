//! `SwensenTheNavigator` (content/region/fremennik/rellekka/quest/thefremenniktrials/SwensenTheNavigator.kt).
//! Swensen the Navigator (1283), a councillor of The Fremennik Trials: his trial (the maze below his house,
//! `fremtrials:swensen-accepted`; `fremtrials:maze-complete` for his vote) and his link of Sigmund's trade chain
//! (the sea fishing map 3704 for the seer's weather forecast 3705).
//!
//! Checked against fixtures/swensen-the-navigator (oracle/swensen-the-navigator compiles it unchanged under the
//! quest kit's overlay; docs/fremennik-trials.md). He never sets the plugin's `npc`, so his first id speaks.
use super::trials::{self as t, Say::*, npc, npcl, options, player, player_of, playerl};
use crate::world::{
    content::{self, Attr},
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};
use std::sync::OnceLock;

/// `getIds()`.
pub const SWENSEN: i32 = 1283;
/// The weather forecast and the sea fishing map.
pub const FORECAST: i32 = 3705;
pub const FISHING_MAP: i32 = 3704;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.SwensenTheNavigator",
    topic: "swensen-the-navigator",
    live: true,
};

/// `SwensenTheNavigator`, the registered prototype (no player: "sister" and a null name).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    let body = SwensenTheNavigator::default();
    let _ = body.fields.set(("sister".into(), None));
    Plugin::prototype(body)
}

/// `SwensenTheNavigator`: its constructor fields, read once the base constructor has run.
#[derive(Default)]
pub struct SwensenTheNavigator {
    /// `gender` ("brother" or "sister") and `fName`.
    fields: OnceLock<(String, Option<String>)>,
}

const SCRIPT: &[(i32, t::Say, i32)] = &[
    (
        0,
        P(&[
            "I am trying to become a member of the Fremennik",
            "clan! The Chieftan told me that I may be able to gain",
            "your vote at the council of elders?",
        ]),
        1,
    ),
    (
        1,
        N(&[
            "You wish to stop being an outerlander? I can",
            "understand that! I have no reason why I would prevent",
            "you becoming a Fremennik...",
        ]),
        2,
    ),
    (
        2,
        N(&[
            "...but you must first pass a little test for me to prove",
            "you are worthy.",
        ]),
        3,
    ),
    (3, P(&["What kind of test?"]), 4),
    (
        4,
        N(&[
            "Well, I serve our clan as a navigator. The seas can be",
            "a fearful place when you know not where you are",
            "heading.",
        ]),
        5,
    ),
    (
        5,
        N(&[
            "Should something happen to me, all members of our",
            "tribe have some basic sense of direction so that they",
            "may always return safely home.",
        ]),
        6,
    ),
    (
        6,
        N(&[
            "If you are able to demonstrate to me that you too have",
            "a good sense of direction then I will recommend you to",
            "the rest of the council of elders immediately.",
        ]),
        7,
    ),
    (7, P(&["Well, how would I go about showing that?"]), 8),
    (
        8,
        N(&[
            "Ah, a simple task! Below this building I have constructed",
            "a maze; should you be able to walk from one side to the",
            "other that will be proof to me.",
        ]),
        9,
    ),
    (9, N(&["You wish to try my challenge?"]), 10),
    (
        12,
        N(&[
            "I will warn you outerlander, this maze was designed by",
            "myself, and is of the most fiendish complexity!",
        ]),
        13,
    ),
    (
        100,
        P(&[
            "So does that mean I can rely on your vote at the",
            "council of elders to allow me into your village?",
        ]),
        101,
    ),
    (
        101,
        N(&[
            "Of course outerlander! I am nothing if not a man of",
            "my word!",
        ]),
        102,
    ),
    (
        105,
        Pl(
            F::Asking,
            "I don't suppose you have any idea where I could find a map of deep sea fishing spots do you?",
        ),
        106,
    ),
    (
        106,
        Nl(
            F::Happy,
            "Hmmm? Why of course! As the navigator for the Fremennik I keep all of our maps secure right here.",
        ),
        107,
    ),
    (107, Pl(F::Happy, "Great! Can I have it?"), 108),
    (
        108,
        Nl(
            F::Annoyed,
            "Have it? Just like that? I think not outerlander. This map shows all of the prime fishing locations nearby. It is very valuable to our clan. I am afraid I can not just give it away.",
        ),
        109,
    ),
    (
        109,
        Pl(F::Thinking, "Perhaps I can trade you something for it?"),
        110,
    ),
    (
        110,
        Nl(
            F::Annoyed,
            "A trade? For a map of the best fishing spots in a hundred leagues? I will trade it for no less than a weather forecast from our Seer.",
        ),
        111,
    ),
    (
        111,
        Nl(
            F::Thinking,
            "As a navigator, the weather is extremely important for plotting the best course. Unfortunately the Seer is always too busy to help me with a forecast.",
        ),
        112,
    ),
    (
        112,
        Pl(F::Asking, "Where could I get a weather forecast from then?"),
        113,
    ),
    (
        115,
        Pl(
            F::Thinking,
            "I don't suppose you have any idea where I could find a weather forecast from the Fremennik Seer do you?",
        ),
        116,
    ),
    (116, Nl(F::Annoyed, "Uh... from the Seer perhaps?"), 1000),
    (
        120,
        Nl(
            F::Annoyed,
            "I have already told you outerlander; I will not exchange it for anything other than a divination on the weather from our seer himself!",
        ),
        121,
    ),
    (121, Pl(F::Happy, "What, like this one I have here?"), 122),
    (
        122,
        Nl(F::Amazed, "W-what...? I don't believe it! How did you...?"),
        123,
    ),
    (
        124,
        Nl(
            F::Happy,
            "Here, outerlander; you may take my map of local fishing patterns with my gratitude!",
        ),
        1000,
    ),
    (
        125,
        Nl(
            F::Happy,
            "Hmmm? Well, firstly it will be of value to our entire clan, so I have lost nothing from giving it to you.",
        ),
        126,
    ),
    (
        126,
        Nl(
            F::Happy,
            "The other reason is of course that I have already memorised it, so I can make myself another copy whenever I want!",
        ),
        1000,
    ),
    (130, Nl(F::Annoyed, "It isn't for me, I'm afraid."), 1000),
    (
        141,
        Pl(F::Happy, "I am fine thanks Swensen. How are you doing?"),
        142,
    ),
    (142, Nl(F::Happy, "I am fine too!"), 1000),
    (
        145,
        Nl(
            F::Happy,
            "Hello outerlander. This is my home, I would be grateful if you would leave.",
        ),
        146,
    ),
    (146, Pl(F::Thinking, "Oh. Okay."), 147),
    (
        147,
        Nl(
            F::Happy,
            "I am sorry outerlander, I will not offer you hospitality until my Chieftain has vouched for your honesty. This is our way.",
        ),
        1000,
    ),
];

impl<H: content::Host> PluginBody<H> for SwensenTheNavigator {
    fn class_name(&self) -> &str {
        "SwensenTheNavigator"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SWENSEN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player.clone(), SwensenTheNavigator::default())?;
        let fields = match &player {
            Some(p) => {
                let gender = if d::Host::is_male(host, p)? {
                    "brother"
                } else {
                    "sister"
                };
                let name = match content::Services::attribute(host, p, "fremennikname")? {
                    None => "doug hug'em".to_string(),
                    Some(Attr::Text(t)) => t,
                    Some(_) => return Err(Error::Cast),
                };
                (gender.to_string(), Some(name))
            }
            None => ("sister".to_string(), None),
        };
        let body = plugin.body::<SwensenTheNavigator>().ok_or(Error::Null)?;
        let _ = body.fields.set(fields);
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        if t::holds(host, &p, FORECAST)? {
            playerl(
                host,
                this,
                F::Happy,
                "I would like your map of fishing spots.",
            )?;
            this.set_stage(120);
        } else if t::holds(host, &p, FISHING_MAP)? {
            let l = "If this map of fishing spots is so valuable, why did you give it away to me so easily?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(125);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            playerl(host, this, F::Asking, "I have a trade item here.")?;
            this.set_stage(130);
        } else if t::attr_is(host, &p, "sigmund-steps", 9)? {
            npcl(host, this, F::Happy, "Greetings outerlander.")?;
            this.set_stage(115);
        } else if t::attr_is(host, &p, "sigmund-steps", 8)? {
            npcl(host, this, F::Happy, "Greetings outerlander.")?;
            this.set_stage(105);
        } else if t::attr_true(host, &p, "fremtrials:maze-complete")? {
            npc(
                host,
                this,
                &[
                    "Outerlander! You have finished my maze!",
                    "I am genuinely impressed!",
                ],
            )?;
            this.set_stage(100);
        } else if t::attr_true(host, &p, "fremtrials:swensen-vote")? {
            npc(host, this, &["You have my vote!"])?;
            this.set_stage(1000);
        } else if t::complete(host, &p)? {
            playerl(host, this, F::Happy, "Hello!")?;
            this.set_stage(140);
        } else if t::api_stage(host, &p)? > 0 {
            player(host, this, &["Hello!"])?;
            this.set_stage(0);
        } else {
            playerl(host, this, F::Happy, "Hello!")?;
            this.set_stage(145);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            10 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(11);
            }
            11 => match button {
                1 => {
                    player(
                        host,
                        this,
                        &["A maze? Is that all? Sure, it sounds simple enough."],
                    )?;
                    this.set_stage(12);
                }
                2 => {
                    player(host, this, &["No, that sounds too hard."])?;
                    this.set_stage(1000);
                }
                _ => {}
            },
            13 => {
                player(host, this, &["Oh really? Watch and learn..."])?;
                this.set_stage(1000);
                let p = player_of(this)?;
                t::set_true(host, &p, "/save:fremtrials:swensen-accepted")?;
            }
            102 => {
                player(host, this, &["Thanks!"])?;
                let p = player_of(this)?;
                t::remove(host, &p, "fremtrials:maze-complete")?;
                t::remove(host, &p, "fremtrials:swensen-accepted")?;
                t::give_vote(host, &p, "/save:fremtrials:swensen-vote")?;
                this.set_stage(1000);
            }
            113 => {
                let l = "I just told you: from the Seer. You will need to persuade him to take the time to make a forecast somehow.";
                npcl(host, this, F::Annoyed, l)?;
                let p = player_of(this)?;
                t::increment(host, &p, "sigmund-steps")?;
                this.set_stage(1000);
            }
            123 => {
                let l = "I suppose it doesn't matter, you have my gratitude outerlander! With this forecast I will be able to plan a safe course for our next raiding expedition!";
                npcl(host, this, F::Happy, l)?;
                let p = player_of(this)?;
                if t::api_remove(host, &p, FORECAST)? && t::api_add(host, &p, FISHING_MAP)? {
                    this.set_stage(124);
                }
            }
            140 => {
                let body = this.body::<SwensenTheNavigator>().ok_or(Error::Null)?;
                let (gender, name) = body.fields.get().ok_or(Error::Null)?;
                // A null fName reads "null" in a string template.
                let name = name.clone().unwrap_or_else(|| "null".into());
                let l = format!("Greetings to you {gender} {name}. How fare you today?");
                npcl(host, this, F::Happy, &l)?;
                this.set_stage(141);
            }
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
