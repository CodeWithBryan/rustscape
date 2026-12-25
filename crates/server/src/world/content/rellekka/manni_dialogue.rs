//! `ManniDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/ManniDialogue.kt). Manni the
//! Reveller (1286) in the longhall, a councillor of The Fremennik Trials: his trial (the drinking contest,
//! `fremtrials:manni-accepted`, with a keg 3712 or 3711; the contest is the class's `DrinkingPulse`) and his link of
//! Sigmund's trade chain (his champion's token 3706 for Thora's legendary cocktail 3707).
//!
//! Checked against fixtures/manni-dialogue (oracle/manni-dialogue compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). He never sets the plugin's `npc`, so his first id speaks; `curNPC` (the
//! first `open` argument as an NPC, else null) goes to the pulse. Submitting the pulse is [`Host`]'s: the oracle
//! records it ("submitPulse", its delay 1) and never runs it; the live world runs it with the trials' world pulses
//! (world/live/fremennik_trials.rs).
use super::trials::{self as t, Say::*, npc, options, player, player_of, playerl};
use crate::world::{
    content,
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`.
pub const MANNI: i32 = 1286;
/// The legendary cocktail, the champion's token, the kegs and a beer.
pub const COCKTAIL: i32 = 3707;
pub const TOKEN: i32 = 3706;
pub const LOW_ALCOHOL_KEG: i32 = 3712;
pub const KEG: i32 = 3711;
pub const BEER: i32 = 1917;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.ManniDialogue",
    topic: "manni-dialogue",
    live: true,
};

/// What Manni's dialogue calls outside the dialogue library and the shared services.
pub trait Host: d::Host {
    /// `GameWorld.submit(DrinkingPulse(player, curNPC, lowAlcohol))` (its delay 1).
    fn manni_submit_drinking_pulse(
        &mut self,
        player: &NodeHandle,
        npc: Option<&Self::Npc>,
        low_alcohol: bool,
    ) -> Result<()>;
}

/// `ManniDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ManniDialogue::<H>::default())
}

/// `ManniDialogue`: `curNPC`. The constructor's `NPC(0, Location(0, 0, 0))` is never initialised and is replaced
/// by `open` before anything reads it; natively nothing is made.
pub struct ManniDialogue<H: d::Host> {
    cur_npc: std::sync::Mutex<Option<H::Npc>>,
}
impl<H: d::Host> Default for ManniDialogue<H> {
    fn default() -> Self {
        Self {
            cur_npc: std::sync::Mutex::new(None),
        }
    }
}

/// The stages that only say a line and move on, in the original's order.
const SCRIPT: &[(i32, t::Say, i32)] = &[
    (
        0,
        N(&[
            "Hello outerlander. I overheard your conversation with",
            "Brundt just now. You wish to become a member of the",
            "Fremennik?",
        ]),
        1,
    ),
    (1, P(&["That's right! Why, are you on the counsel?"]), 2),
    (
        2,
        N(&[
            "Do not let my drink-ssussed appearance fool you, I",
            "earnt my place on the council many years past.I am",
            "always glad to see new blood enter our tribe, and will",
            "happily vote for you.",
        ]),
        3,
    ),
    (3, P(&["Great!"]), 4),
    (
        4,
        N(&[
            "Providing you can pass a little test for me. As a",
            "Fremennik, you will need to show cunning, stamina,",
            "fastitude, and an iron constitution. I know of only one",
            "way to test all of these.",
        ]),
        5,
    ),
    (5, P(&["And what's that?"]), 6),
    (6, N(&["Why, a drinking contest!"]), 7),
    (
        7,
        N(&[
            "The task is simple enough! You versus me, a stiff drink",
            "each, last man standing wins the trial. So what say you?",
        ]),
        8,
    ),
    (
        10,
        N(&[
            "When you are ready to begin, go and pick up a keg",
            "from that table over there, and come back here.",
        ]),
        11,
    ),
    (12, N(&["That's a shame."]), 1000),
    (
        103,
        N(&[
            "As you wish outerlander; I will drink first, then you will",
            "drink.",
        ]),
        104,
    ),
    (
        150,
        Nl(
            F::Happy,
            "As a matter of fact, I do. I have one right here. I earnt my place here at the longhall for surviving over 5000 battles and raiding parties.",
        ),
        151,
    ),
    (
        151,
        Nl(
            F::Happy,
            "Due to my contribution to the tribe, I am now permitted to spend my days here in the longhall listening to the epic tales of the bard, and drinking beer.",
        ),
        152,
    ),
    (
        152,
        Pl(
            F::Happy,
            "Cool. That sounds pretty sweet! So I guess you don't want to give it away?",
        ),
        153,
    ),
    (
        153,
        Nl(
            F::Sad,
            "I think it sounds better than it actually is outerlander. I miss my glory days of combat on the battlefield.",
        ),
        154,
    ),
    (
        154,
        Nl(
            F::Sad,
            "And to tell you the truth, the beer here isn't great, and the bards' music is lousy. I would happily give up my token if it were not for the one thing that keeps me here.",
        ),
        155,
    ),
    (
        155,
        Nl(
            F::Happy,
            "Our barkeep is one of the best in the world, and has worked in taverns across the land. When she was younger, she experimented a lot with her drinks",
        ),
        156,
    ),
    (
        156,
        Nl(
            F::Happy,
            "and invented a cocktail so alcoholic and tasty that it has become something of a legend to all who enjoy a drink.",
        ),
        157,
    ),
    (
        157,
        Nl(
            F::Sad,
            "Unfortunately, she decided that cocktails were not a suitable drink for Fremennik warriors, and vowed to never again make it.",
        ),
        158,
    ),
    (
        158,
        Nl(
            F::Sad,
            "I have been here every day since she returned, hoping that someday she might change her mind and I might try this legendary cocktail for myself. Alas, it has never come to pass...",
        ),
        159,
    ),
    (
        159,
        Nl(
            F::Sad,
            "If you can persuade her to make me her legendary cocktail, I will be happy to never let another drop of alcohol pass my lips, and will give you my champions token.",
        ),
        160,
    ),
    (160, Pl(F::Thinking, "That's all?"), 161),
    (
        162,
        Nl(
            F::Annoyed,
            "Uh... yes, the longhall barkeep has it. So could you get me my drink now please?",
        ),
        1000,
    ),
    (165, Nl(F::Annoyed, "Not me, no."), 1000),
    (
        171,
        Nl(
            F::Happy,
            "Here outerlander, you may take my token. I will happily give up my place at the longhalls table of champions just for a taste of this exquisite beverage!",
        ),
        172,
    ),
    (172, Pl(F::Asking, "It's just a drink..."), 173),
    (
        173,
        Nl(
            F::Happy,
            "No, it is an artform. A drink such as this should be appreciated, and admired.",
        ),
        174,
    ),
    (
        174,
        Nl(
            F::Happy,
            "It is like a fine painting, or a tasteful sculpture. If what I hear is true, then all other drinks become like unpalatable water in comparison to this!",
        ),
        175,
    ),
    (
        175,
        Pl(F::Happy, "I guess you're happy with the trade then!"),
        1000,
    ),
    (
        180,
        Nl(
            F::Happy,
            "Ah, but it was not just any drink... It was the finest cocktail ever created! Now that I have tasted it, I need never drink again, for my tastebuds will never be so excited!",
        ),
        181,
    ),
    (181, Pl(F::Asking, "So it was nice?"), 182),
    (182, Nl(F::Happy, "It was... exquisite!"), 183),
    (183, Pl(F::Asking, "What did it taste of, then?"), 184),
    (184, Nl(F::Happy, "Mostly tomato juice."), 1000),
    (
        191,
        Nl(
            F::Happy,
            "There ya go! Anyone who can drink like you earns my respect!",
        ),
        1000,
    ),
    (
        200,
        Nl(
            F::Happy,
            "Do not think me rude outerlander, but our customs forbid me talking to you. All contact with outerlanders must be vetted by our chieftain, Brundt.",
        ),
        201,
    ),
    (201, Pl(F::Asking, "Where is this Brundt?"), 202),
    (
        202,
        Nl(
            F::Happy,
            "He is standing just over there. He will speak for the tribe.",
        ),
        1000,
    ),
];

impl<H: content::Host> PluginBody<H> for ManniDialogue<H> {
    fn class_name(&self) -> &str {
        "ManniDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MANNI])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ManniDialogue::<H>::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `curNPC = args[0] as? NPC`.
        let cur = match args.first().ok_or(d::Error::Index)? {
            Arg::Npc(npc) => Some(npc.clone()),
            _ => None,
        };
        *self.cur_npc.lock().map_err(|_| d::Error::Null)? = cur;
        let p = player_of(this)?;
        if t::repo_stage(host, &p)? <= 0 {
            playerl(host, this, F::Happy, "Hello there!")?;
            this.set_stage(200);
            return Ok(true);
        }
        if t::holds(host, &p, COCKTAIL)? {
            playerl(host, this, F::Happy, "Hey. I got your cocktail for you.")?;
            this.set_stage(170);
        } else if t::holds(host, &p, TOKEN)? {
            let l = "So it doesn't bother you at all that you just gave up your place here for one drink?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(180);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            playerl(host, this, F::Asking, "Is this trade item for you?")?;
            this.set_stage(165);
        } else if t::attr_is(host, &p, "sigmund-steps", 12)? {
            let l = "I don't suppose you have any idea where I could find the longhall barkeeps' legendary cocktail, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(162);
        } else if t::attr_is(host, &p, "sigmund-steps", 11)? {
            let l = "I don't suppose you have any idea where I could find a token to allow a seat at the champions table, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(150);
        } else if t::attr_true(host, &p, "fremtrials:manni-accepted")? {
            let inv = content::Container::Inventory;
            let low = d::Host::new_item(host, LOW_ALCOHOL_KEG)?;
            let has = content::Services::container_contains_item(host, &p, inv, &low)? || {
                let keg = d::Host::new_item(host, KEG)?;
                content::Services::container_contains_item(host, &p, inv, &keg)?
            };
            if has {
                npc(
                    host,
                    this,
                    &[
                        "Ah, I see you have your keg of beer. Are ye ready to",
                        "drink against each other?",
                    ],
                )?;
                this.set_stage(101);
            } else {
                npc(
                    host,
                    this,
                    &["Come back when you're ready to begin", "the contest."],
                )?;
                this.set_stage(1000);
            }
        } else if t::api_stage(host, &p)? > 0 && t::attr_true(host, &p, "fremtrials:manni-vote")? {
            npc(host, this, &["Ye have my vote!"])?;
            this.set_stage(1000);
        } else if t::complete(host, &p)? {
            playerl(host, this, F::Happy, "Howdy!")?;
            this.set_stage(190);
        } else {
            player(host, this, &["Hello there!"])?;
            this.set_stage(0);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            8 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(9);
            }
            9 => match button {
                1 => {
                    player(
                        host,
                        this,
                        &[
                            "A drinking contest? Easy. Set them up, and I'll knock",
                            "them back.",
                        ],
                    )?;
                    this.set_stage(10);
                }
                2 => {
                    player(host, this, &["I don't like the sound of that."])?;
                    this.set_stage(12);
                }
                _ => {}
            },
            11 => {
                npc(
                    host,
                    this,
                    &[
                        "We start when you have your keg of beer with you",
                        "and finish when one of us can drink no more and",
                        "yields.",
                    ],
                )?;
                this.set_stage(1000);
                let p = player_of(this)?;
                t::set_true(host, &p, "/save:fremtrials:manni-accepted")?;
            }
            101 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(102);
            }
            102 => match button {
                1 => {
                    player(host, this, &["Yes, let's start this drinking contest!"])?;
                    this.set_stage(103);
                }
                2 => {
                    player(host, this, &["No, I don't think I am."])?;
                    this.set_stage(1000);
                }
                _ => {}
            },
            104 => {
                let p = player_of(this)?;
                // `player?.getAttribute("fremtrials:keg-mixed", false)` passed as the pulse's `Boolean?`.
                let low = t::attr_bool(host, &p, "fremtrials:keg-mixed")?;
                let cur = self.cur_npc.lock().map_err(|_| d::Error::Null)?.clone();
                host.manni_submit_drinking_pulse(&p, cur.as_ref(), low)?;
                this.end(host)?;
            }
            161 => {
                t::npcl(host, this, F::Neutral, "That is all.")?;
                let p = player_of(this)?;
                t::increment(host, &p, "sigmund-steps")?;
                this.set_stage(1000);
            }
            170 => {
                let l = "...It is true! The legendary cocktail! I have waited for this day ever since I first started drinking!";
                t::npcl(host, this, F::Amazed, l)?;
                let p = player_of(this)?;
                t::api_remove(host, &p, COCKTAIL)?;
                t::api_add(host, &p, TOKEN)?;
                this.set_stage(171);
            }
            190 => {
                let p = player_of(this)?;
                let name = t::attr_show(host, &p, "fremennikname", "clyde smilers")?;
                let l = format!("Hey! It's {name}! Let me buy you a drink!");
                t::npcl(host, this, F::Happy, &l)?;
                t::api_add(host, &p, BEER)?;
                this.set_stage(191);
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
