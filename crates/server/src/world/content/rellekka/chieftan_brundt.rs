//! `ChieftanBrundt` (content/region/fremennik/rellekka/quest/thefremenniktrials/ChieftanBrundtDialogue.kt, with
//! its file's `GenerateFremennikName` and `cleanupAttributes`). Chieftain Brundt (1294) in the Rellekka longhall:
//! The Fremennik Trials' start (the offer, `start`) and finish (seven votes: the Fremennik name drawn, the trial
//! attributes removed, `finish`), the vote count in between, his part of Sigmund's trade chain (the sales-tax
//! promise for Sigli's hunting map) and, after the quest, his topics and the seal of passage.
//!
//! Checked against fixtures/chieftan-brundt (oracle/chieftan-brundt compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). Quest calls are the quest framework's (`rune_mysteries::Host::rune_quest`);
//! `incrementAttribute` is GameAttributes' (`priest_in_peril_option_plugin::Host`); the name's two draws from
//! Kotlin's unseeded `Random.Default` are [`Host::ft_kotlin_random`].
use crate::world::{
    content::{
        self, ApiContainer, Attr, Container, ItemArg,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Result,
    },
};
use std::sync::OnceLock;

/// `getIds()`.
pub const BRUNDT: i32 = 1294;
/// `Quests.THE_FREMENNIK_TRIALS`, `Quests.LUNAR_DIPLOMACY`.
pub const TRIALS: &str = "THE_FREMENNIK_TRIALS";
pub const LUNAR_DIPLOMACY: &str = "LUNAR_DIPLOMACY";
/// Sigli's hunting map, Brundt's financial report, the seal of passage.
pub const HUNTING_MAP: i32 = 3701;
pub const REPORT: i32 = 3708;
pub const SEAL_OF_PASSAGE: i32 = 9083;

/// `GenerateFremennikName`'s tables.
pub const PREFIXES: [&str; 16] = [
    "Bal", "Bar", "Dal", "Dar", "Den", "Dok", "Jar", "Jik", "Lar", "Rak", "Ral", "Ril", "Sig",
    "Tal", "Thor", "Ton",
];
pub const SUFFIXES: [&str; 17] = [
    "dar", "dor", "dur", "kal", "kar", "kir", "kur", "lah", "lak", "lim", "lor", "rak", "rar",
    "tin", "ton", "tor", "vald",
];
/// `cleanupAttributes`' keys, in its order.
pub const CLEANUP: [&str; 17] = [
    "PeerStarted",
    "housepuzzlesolved",
    "fremtrials:peer-vote",
    "fremtrials:votes",
    "fremtrials:sigmund-vote",
    "fremtrials:manni-vote",
    "fremtrials:swensen-vote",
    "fremtrials:olaf-accepted",
    "fremtrials:lalli-talkedto",
    "fremtrials:askeladden-talkedto",
    "hasWool",
    "lyreConcertPlayed",
    "fremtrials:olaf-vote",
    "fremtrials:sigli-accepted",
    "fremtrials:thorvald-vote",
    "fremtrials:sigli-vote",
    "riddlesolved",
];

/// What ChieftanBrundtDialogue.kt calls that no shared service answers.
pub trait Host: content::Services {
    /// `kotlin.random.Random.nextInt(from, until)` (the companion object:
    /// Random.Default, an unseeded ThreadLocalRandom; a generator apart from
    /// RandomFunction.RANDOM).
    fn ft_kotlin_random(&mut self, from: i32, until: i32) -> Result<i32>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.ChieftanBrundt",
    topic: "chieftan-brundt",
    live: true,
};

/// `ChieftanBrundt`, the registered prototype (ClassScanner: `ChieftanBrundt()`, then `init()`): no player, so
/// "sister" and a null name.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    let body = ChieftanBrundt::default();
    let _ = body.fields.set(("sister".into(), None));
    Plugin::prototype(body)
}

/// `ChieftanBrundt`: its two constructor fields, read once the base constructor has run.
#[derive(Default)]
pub struct ChieftanBrundt {
    /// `gender` ("brother" or "sister") and `fName` (`getAttribute("fremennikname", "bringle")`).
    fields: OnceLock<(String, Option<String>)>,
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&d::text(msg))).map(drop)
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&d::text(msg))).map(drop)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l)).map(drop)
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l)).map(drop)
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l)).map(drop)
}
fn trials<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, TRIALS, call)
}
/// `player.getAttribute(key, default)` read as an Int (a stored value of another type fails the cast).
fn attr_int<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(default),
        Some(Attr::Int(n)) => Ok(n),
        Some(_) => Err(Error::Cast),
    }
}
/// `player?.getAttribute(key, false) == true`.
fn attr_true<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    Ok(matches!(
        content::Services::attribute(host, p, key)?,
        Some(Attr::Bool(true))
    ))
}
/// `player.getAttribute(key, default)` read as a String.
fn attr_text<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: &str,
) -> Result<String> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(default.to_string()),
        Some(Attr::Text(t)) => Ok(t),
        Some(_) => Err(Error::Cast),
    }
}

/// `GenerateFremennikName()`: `Random.nextInt(0, 15)` for the prefix (the last prefix is never drawn) and
/// `Random.nextInt(0, 16)` for the suffix (nor the last suffix).
pub fn generate_name<H: Host>(host: &mut H) -> Result<String> {
    let prefix = host.ft_kotlin_random(0, 15)?;
    let suffix = host.ft_kotlin_random(0, 16)?;
    let prefix = PREFIXES.get(prefix as usize).ok_or(Error::Index)?;
    let suffix = SUFFIXES.get(suffix as usize).ok_or(Error::Index)?;
    Ok(format!("{prefix}{suffix}"))
}

/// `cleanupAttributes(player)`.
pub fn cleanup_attributes<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    for key in CLEANUP {
        content::Services::remove_attribute_key(host, p, key)?;
    }
    Ok(())
}

impl ChieftanBrundt {
    fn fields<H: content::Host>(this: &Plugin<H>) -> Result<(String, String)> {
        let body = this.body::<ChieftanBrundt>().ok_or(Error::Null)?;
        let (gender, name) = body.fields.get().ok_or(Error::Null)?;
        // A null fName reads "null" in a string template.
        Ok((
            gender.clone(),
            name.clone().unwrap_or_else(|| "null".into()),
        ))
    }
}

impl<H: content::Host> PluginBody<H> for ChieftanBrundt {
    fn class_name(&self) -> &str {
        "ChieftanBrundt"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BRUNDT])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player.clone(), ChieftanBrundt::default())?;
        let (gender, name) = match &player {
            Some(p) => {
                let male = d::Host::is_male(host, p)?;
                let gender = if male { "brother" } else { "sister" };
                (
                    gender.to_string(),
                    Some(attr_text(host, p, "fremennikname", "bringle")?),
                )
            }
            None => ("sister".to_string(), None),
        };
        let body = plugin.body::<ChieftanBrundt>().ok_or(Error::Null)?;
        let _ = body.fields.set((gender, name));
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        let inv = Container::Inventory;
        if content::Services::container_contains(host, &p, inv, HUNTING_MAP, 1)? {
            playerl(host, this, F::Happy, "I got Sigli's hunting map for you.")?;
            this.set_stage(515);
            return Ok(true);
        }
        if content::Services::container_contains(host, &p, inv, REPORT, 1)? {
            let l = "So cutting sales tax isn't going to ruin your economy here or anything?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(520);
            return Ok(true);
        }
        if attr_true(host, &p, "sigmundreturning")? {
            playerl(
                host,
                this,
                F::Asking,
                "I've got this trade item. Is it for you?",
            )?;
            this.set_stage(525);
            return Ok(true);
        }
        if attr_int(host, &p, "sigmund-steps", 0)? == 5 {
            let l = "I don't suppose you have any idea where I could find a map to unspoiled hunting grounds, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(510);
            return Ok(true);
        }
        if attr_int(host, &p, "sigmund-steps", 0)? == 4 {
            let l = "I don't suppose you have any idea where I could find a guarantee of a reduction on sales taxes, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(500);
            return Ok(true);
        }
        let greeting = " Greetings again outerlander! How goes your attempts to gain votes with the council of elders?";
        if trials(host, &p, QuestCall::ApiStage)? > 0
            && attr_int(host, &p, "fremtrials:votes", 0)? >= 7
        {
            npcl(host, this, F::Happy, greeting)?;
            this.set_stage(545);
            return Ok(true);
        }
        if trials(host, &p, QuestCall::ApiStage)? > 0
            && (3..=6).contains(&attr_int(host, &p, "fremtrials:votes", 0)?)
        {
            npcl(host, this, F::Happy, greeting)?;
            this.set_stage(540);
            return Ok(true);
        }
        if trials(host, &p, QuestCall::ApiStage)? > 0
            && attr_int(host, &p, "fremtrials:votes", 0)? == 1
        {
            npcl(host, this, F::Happy, greeting)?;
            this.set_stage(535);
            return Ok(true);
        }
        if trials(host, &p, QuestCall::ApiStage)? > 0
            && attr_int(host, &p, "fremtrials:votes", -1)? == 0
        {
            npcl(host, this, F::Happy, greeting)?;
            this.set_stage(530);
            return Ok(true);
        }
        if trials(host, &p, QuestCall::RepositoryIsComplete)? != 0 {
            let (gender, name) = Self::fields(this)?;
            let l = format!(
                "Hello again, {gender} {name}. I hope your travels have brought you wealth and joy! What compels you to visit me on this day?"
            );
            npcl(host, this, F::Happy, &l)?;
            this.set_stage(600);
            return Ok(true);
        }
        if trials(host, &p, QuestCall::RepositoryStage)? == 0 {
            npc(host, this, &["Greetings outerlander!"])?;
            this.set_stage(0);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        let next = || this.set_stage(stage + 1);
        match stage {
            0 => {
                let l = [
                    "What is this place?",
                    "Why will no-one talk to me?",
                    "Do you have any quests?",
                    "Nice hat!",
                ];
                options(host, this, &l)?;
                next();
            }
            1 => match button {
                1 => {
                    playerl(host, this, F::Happy, "What is this place?")?;
                    next();
                }
                2 => {
                    playerl(host, this, F::Asking, "Why will no-one talk to me?")?;
                    this.set_stage(5);
                }
                3 => {
                    say(host, this, &["Do you have any quests?"])?;
                    this.set_stage(300);
                }
                4 => {
                    playerl(host, this, F::Happy, "Nice hat!")?;
                    this.set_stage(15);
                }
                _ => {}
            },
            2 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "This place? Why, this is Relleka! Homeland of all Fremennik! I do not recognise your face outerlander; Where do you come from?",
                )?;
                next();
            }
            3 => {
                playerl(
                    host,
                    this,
                    F::Happy,
                    "Hmmm... I will not press the issue then outerlander. How may my tribe and I help you?",
                )?;
                this.set_stage(0);
            }
            5..=11 => {
                let (x, l, to) = match stage {
                    5 => (
                        F::Happy,
                        "Do not take it personally, outerlander! We are a simple people, and it is our experience that keeping ourselves to ourselves is best.",
                        6,
                    ),
                    6 => (
                        F::Happy,
                        "This is why speaking to outerlanders is forbidden.",
                        7,
                    ),
                    7 => (
                        F::Happy,
                        "We do not wish to enter war with the outerlanders and their strange magics, so we limit all unauthorised communication.",
                        8,
                    ),
                    8 => (F::Asking, "Then how come you're talking to me?", 9),
                    9 => (
                        F::Happy,
                        "Ah, this is because I am the chieftan. I am the one who authorised contact. You will not find many of my tribe so forthcoming with you, as I.",
                        10,
                    ),
                    10 => (
                        F::Asking,
                        "Is there a way for you to authorise your tribe to talk to me then?",
                        11,
                    ),
                    _ => (
                        F::Happy,
                        "Well, there is one way... but I doubt it is of any interest to you.",
                        0,
                    ),
                };
                if stage == 8 || stage == 10 {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                this.set_stage(to);
            }
            15 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Don't mock me outerlander; this helm has saved my life more times than I care to recall right now.",
                )?;
                this.set_stage(1000);
            }
            300 => {
                npc(
                    host,
                    this,
                    &[
                        "Quests, you say outerlander? Well, I would not call it a",
                        "quest as such, but if you are brave of heart and strong",
                        "of body, perhaps...",
                    ],
                )?;
                next();
            }
            301 => {
                npc(
                    host,
                    this,
                    &[
                        "No, you would not be interested. Forget I said",
                        "anything, outerlander.",
                    ],
                )?;
                next();
            }
            302 => {
                options(
                    host,
                    this,
                    &["Yes, I am interested.", "No, I'm not interested."],
                )?;
                next();
            }
            303 => match button {
                1 => {
                    say(
                        host,
                        this,
                        &[
                            "Actually, I would be very interested to hear what you",
                            "have to offer.",
                        ],
                    )?;
                    this.set_stage(310);
                }
                2 => {
                    say(host, this, &["No, I'm not interested."])?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            310 => {
                npc(
                    host,
                    this,
                    &[
                        "You would? These are unusual sentiments to hear from",
                        "an outerlander! My suggestion was going to be that if",
                        "you crave adventure and battle,",
                    ],
                )?;
                next();
            }
            311 => {
                npc(
                    host,
                    this,
                    &[
                        "and your heart sings for glory, then perhaps you would",
                        "be interested in joining our clan, and becoming a",
                        "Fremennik yourself?",
                    ],
                )?;
                next();
            }
            312 => {
                say(host, this, &["What would that involve exactly?"])?;
                next();
            }
            313 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, there are two ways to become a member of our",
                        "clan and call yourself a Fremennik: be born a",
                        "Fremennik, or be voted in by our council of elders.",
                    ],
                )?;
                next();
            }
            314 => {
                say(
                    host,
                    this,
                    &[
                        "Well, I think I've missed the first way, but how can I",
                        "get the council of elders to vote to let me join your",
                        "clan?",
                    ],
                )?;
                next();
            }
            315 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, that I cannot answer myself. You will need to",
                        "speak to each of them and see what they require of you",
                        "as proof of your dedication.",
                    ],
                )?;
                next();
            }
            316 => {
                npc(
                    host,
                    this,
                    &[
                        "There are twelve council members around this village;",
                        "you will need to gain a majority vote of at least seven",
                        "councillors in your favor.",
                    ],
                )?;
                next();
            }
            317 => {
                npc(
                    host,
                    this,
                    &[
                        "So, what say you? Give me the word and I will tell all",
                        "of my tribe of your intentions, be they yes or nay.",
                    ],
                )?;
                next();
            }
            318 => {
                options(
                    host,
                    this,
                    &[
                        "I want to become a Fremennik!",
                        "I don't want to become a Fremennik.",
                    ],
                )?;
                next();
            }
            319 => match button {
                1 => {
                    say(
                        host,
                        this,
                        &[
                            "I think I would enjoy the challenge of becoming an",
                            "honorary Fremennik. Where and how do I start?",
                        ],
                    )?;
                    this.set_stage(320);
                }
                2 => {
                    say(host, this, &["That sounds too complicated to me."])?;
                    this.set_stage(322);
                }
                _ => {}
            },
            320 => {
                npc(
                    host,
                    this,
                    &[
                        "As I say outerlander, you must find and speak to the",
                        "twelve members of the council of elders, and see what",
                        "tasks they might set you.",
                    ],
                )?;
                next();
            }
            321 => {
                npc(
                    host,
                    this,
                    &[
                        "If you can gain the support of seven of the twelve, then",
                        "you will be accepted as one of us without question.",
                    ],
                )?;
                this.set_stage(1000);
                // `player?.questRepository?.getQuest(...)?.start(player)`: nothing for a null quest.
                let p = player_of(this)?;
                host.rune_quest(&p, TRIALS, QuestCall::Start)?;
            }
            322 => {
                npc(
                    host,
                    this,
                    &["Well, that's what I expect from an outerlander."],
                )?;
                this.set_stage(1000);
            }
            // `340 -> TODO("Not implemented yet")`: no branch sets stage 340.
            340 => {
                return Err(Error::Binding(
                    "ChieftanBrundt stage 340: kotlin.NotImplementedError (TODO)".into(),
                ));
            }
            500..=508 => {
                let (x, l) = match stage {
                    500 => (
                        F::Thinking,
                        "A reduction on sales taxes? Why, I am the only one in the Fremennik who may authorise such a thing. What does an outerlander want with that?",
                    ),
                    501 => (
                        F::Happy,
                        "Actually, it's not for me. I need to get it as part of my trials",
                    ),
                    502 => (
                        F::Thinking,
                        "Hmmm. Interesting. Your trials seem to be very different to those I took as a young lad.",
                    ),
                    503 => (
                        F::Neutral,
                        "Well, I am not adverse in principle to giving a slight tax break to our shops.",
                    ),
                    504 => (
                        F::Thinking,
                        "There will of course be a shortfall in the tribe's income, that will need to be made up for elsewhere, however.",
                    ),
                    505 => (
                        F::Asking,
                        "How about this. For many years Sigli has been the only one in the tribe who knows the locations of the best hunting grounds where game is easiest to catch.",
                    ),
                    506 => (
                        F::Asking,
                        "If you can persuade him to let the entire tribe know these hunting grounds, then we can increase productivity within the tribe, and any shortfall caused by lowering sales taxes will be covered.",
                    ),
                    507 => (
                        F::Happy,
                        "I think this is a more than fair arrangement to make, dont you?",
                    ),
                    _ => (F::Happy, "Yeah, that sounds very fair."),
                };
                if stage == 501 || stage == 508 {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                next();
            }
            509 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Speak to Sigli then, and you may have my promise to reduce our sales taxes. And best of luck with the rest of your trials.",
                )?;
                // `player?.incrementAttribute("sigmund-steps", 1)`: the GameAttributes object's read and write.
                let p = player_of(this)?;
                let steps = host.pip_game_attribute_int(&p, "sigmund-steps", 0)?;
                host.pip_game_set_attribute_int(&p, "sigmund-steps", steps.wrapping_add(1))?;
                this.set_stage(1000);
            }
            510 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Ah, outerlander... if you wish to become a Fremennik you should try and pay more attention to what people tell you... ",
                )?;
                next();
            }
            511 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Sigli the hunter is the only one who knows of such hunting grounds. Go and request his knowledge.",
                )?;
                this.set_stage(1000);
            }
            515 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Excellent work outerlander! And so quickly, too! Here, you may take my financial report promising reduced sales taxes on all goods.",
                )?;
                let p = player_of(this)?;
                content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(HUNTING_MAP),
                    ApiContainer::Inventory,
                )?;
                content::Services::api_add_item(host, &p, REPORT, 1, ApiContainer::Inventory)?;
                this.set_stage(1000);
            }
            520 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Not at all outerlander; now that we have Sigli's map we can increase the amount of hunts we run, and make up any shortfall that way.",
                )?;
                this.set_stage(1000);
            }
            525 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Not unless it's a map of the hunting grounds.",
                )?;
                this.set_stage(1000);
            }
            530 => {
                playerl(host, this, F::Happy, "I don't have any votes yet.")?;
                next();
            }
            531 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Go and speak to the twelve members of the council of elders who live in this village. I am sure at least a few will be prepared to vote for you.",
                )?;
                this.set_stage(550);
            }
            535 => {
                playerl(host, this, F::Happy, "I only have one vote so far.")?;
                next();
            }
            536 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Hmmm... well that is certainly a good start I would say. Keep up the good work!",
                )?;
                next();
            }
            537 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Remember: You need to get at least seven council votes to be accepted as a member of the Fremennik.",
                )?;
                this.set_stage(550);
            }
            540 => {
                let p = player_of(this)?;
                let votes = attr_int(host, &p, "fremtrials:votes", 0)?;
                playerl(
                    host,
                    this,
                    F::Happy,
                    &format!("I only have {votes} votes so far."),
                )?;
                next();
            }
            541 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Hmmm... you are doing very well so far, outerlander. Keep up the good work!",
                )?;
                this.set_stage(537);
            }
            545 => {
                playerl(
                    host,
                    this,
                    F::Happy,
                    "I have seven members of the council prepared to vote in my favour now!",
                )?;
                next();
            }
            546 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "I know outerlander, for I have been closely monitoring your progress so far!",
                )?;
                next();
            }
            547 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Then let us put the formality aside, and let me personally welcome you into the Fremennik! May you bring us honour!",
                )?;
                let p = player_of(this)?;
                let name = generate_name(host)?;
                content::Services::put_attribute(
                    host,
                    &p,
                    "/save:fremennikname",
                    Attr::Text(name),
                )?;
                this.set_stage(560);
            }
            550 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "If you need any help with your trials, I suggest you speak to Askeladden. He is currently doing his own trials of manhood to become a true Fremennik.",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            560 => {
                let p = player_of(this)?;
                let name = attr_text(host, &p, "fremennikname", "how did u break this")?;
                let l = format!(
                    "From this day onward, you are outerlander no more! In honour of your acceptance into the Fremennik, you gain a new name: {name}."
                );
                npcl(host, this, F::Happy, &l)?;
                cleanup_attributes(host, &p)?;
                quest_value(host, &p, TRIALS, QuestCall::Finish)?;
                this.set_stage(1000);
            }
            600 => {
                options(
                    host,
                    this,
                    &[
                        "I just came to say hello.",
                        "Do you have any quests?",
                        "Nice hat!",
                        "Can I hear the history of your people?",
                        "Can I have a seal of passage?",
                    ],
                )?;
                next();
            }
            601 => match button {
                1 => {
                    playerl(host, this, F::Happy, "I just came by to say hello.")?;
                    next();
                }
                2 => {
                    playerl(host, this, F::Asking, "Do you have any quests?")?;
                    this.set_stage(605);
                }
                3 => {
                    playerl(host, this, F::Happy, "Nice hat!")?;
                    this.set_stage(610);
                }
                4 => {
                    playerl(
                        host,
                        this,
                        F::Asking,
                        "Can I hear the history of your people?",
                    )?;
                    this.set_stage(615);
                }
                5 => {
                    playerl(host, this, F::Happy, "Can I have a seal of passage?")?;
                    this.set_stage(1200);
                }
                _ => {}
            },
            602 | 605 | 610 | 615 | 632 | 636 => {
                let (gender, name) = Self::fields(this)?;
                let (l, to) = match stage {
                    602 => (
                        format!(
                            "Well met, {gender} {name}. it is always good to see your face in glorious Rellekka once more!"
                        ),
                        1000,
                    ),
                    605 => (
                        format!(
                            "Not at the moment, {name}. Rest assured, should your services to the Fremennik be required, I will call upon you"
                        ),
                        1000,
                    ),
                    610 => (
                        format!(
                            "Aye that it is, {gender} {name}. Should you desire one of your own, you should go to Skulgrimen's shop and see what they have available!"
                        ),
                        1000,
                    ),
                    615 => (
                        format!(
                            "Why, of course, {name}! Do not say 'your people' like that, for you are now a Fremennik yourself! What did you want to hear of?"
                        ),
                        616,
                    ),
                    632 => (
                        format!("So, {name}, was there anything more you wished to hear?"),
                        616,
                    ),
                    _ => (
                        format!(
                            "So my knowledge is not great, but I will happily share what little I do know with you, {name}. North of this town the atmosphere becomes bitterly cold."
                        ),
                        637,
                    ),
                };
                npcl(host, this, F::Happy, &l)?;
                this.set_stage(to);
            }
            616 => {
                options(
                    host,
                    this,
                    &[
                        "Tell me of the finding of Koschei",
                        "Tell me of the lands to the North",
                        "Tell me of the outerlanders",
                        "Don't tell me anything",
                    ],
                )?;
                next();
            }
            617 => match button {
                1 => {
                    playerl(
                        host,
                        this,
                        F::Happy,
                        "I'm interested in finding out about that mysterious warrior I fought as part of Thorvalds' combat trial. His name is Koschei I believe.",
                    )?;
                    next();
                }
                2 => {
                    playerl(
                        host,
                        this,
                        F::Happy,
                        "I would like to hear of the lands across the ocean to the North.",
                    )?;
                    this.set_stage(635);
                }
                3 => {
                    playerl(
                        host,
                        this,
                        F::Happy,
                        "I would like to hear a little of the history between the Fremenniks and the outerlanders.",
                    )?;
                    this.set_stage(645);
                }
                4 => {
                    playerl(
                        host,
                        this,
                        F::Happy,
                        "Actually, history isn't really my thing.",
                    )?;
                    this.set_stage(665);
                }
                _ => {}
            },
            621 => {
                playerl(host, this, F::Asking, "So how exactly did you find him?")?;
                next();
            }
            618..=631 | 635 | 637..=643 | 645..=662 | 665 => {
                let (l, to) = lore(stage);
                npcl(host, this, F::Happy, l)?;
                this.set_stage(to);
            }
            1200 => {
                npcl(
                    host,
                    this,
                    F::HalfThinking,
                    "Well, I ought not to give you such things lightly...",
                )?;
                next();
            }
            1201 => {
                npcl(
                    host,
                    this,
                    F::HalfThinking,
                    "I suppose I can grant you one temporarily, provided you meet certain requirements.",
                )?;
                next();
            }
            1202 => {
                let (_, name) = Self::fields(this)?;
                let l = format!(
                    "Very well, {name}! Let me look you over and see if you're strong enough for this boon."
                );
                npcl(host, this, F::Happy, &l)?;
                next();
            }
            1203 => {
                let p = player_of(this)?;
                let refused =
                    quest_value(host, &p, LUNAR_DIPLOMACY, QuestCall::ApiHasRequirement)? == 0 || {
                        // `player!!.hasItem(Item(SEAL_OF_PASSAGE_9083))`: the inventory, the bank, the equipment.
                        let seal = d::Host::new_item(host, SEAL_OF_PASSAGE)?;
                        content::Services::container_contains_item(
                            host,
                            &p,
                            Container::Inventory,
                            &seal,
                        )? || content::Services::container_contains_item(
                            host,
                            &p,
                            Container::Bank,
                            &seal,
                        )? || content::Services::container_contains_item(
                            host,
                            &p,
                            Container::Equipment,
                            &seal,
                        )?
                    };
                let (_, name) = Self::fields(this)?;
                if refused {
                    let l = format!(
                        "I'm sorry, {name}. You just don't have the experience needed for this gift. Please come back when you've learned more."
                    );
                    npcl(host, this, F::HalfGuilty, &l)?;
                    this.set_stage(END_DIALOGUE);
                } else {
                    let l = "Yes, yes... I see it. You've got the strength and wisdom for this gift. Please, take this. For now.";
                    npcl(host, this, F::Happy, l)?;
                    next();
                }
            }
            1204 => {
                // ContentAPI `sendItemDialogue(player, id, message)`: `Item(id)`, then the message split at 54.
                let p = player_of(this)?;
                let message = d::text("Chieftan Brundt hands you a Seal of Passage.");
                let item = d::Host::new_item(host, SEAL_OF_PASSAGE)?;
                let interpreter = d::Host::interpreter(host, &p)?.ok_or(Error::Null)?;
                let split = crate::world::plain_dialogue::split_lines(&message, 54)
                    .map_err(|e| Error::Binding(format!("splitLines: {e:?}")))?;
                let split = d::Lines::new(split.into_iter().map(Some).collect());
                interpreter.send_item_message(host, &item, &split)?;
                content::Services::api_add_item(
                    host,
                    &p,
                    SEAL_OF_PASSAGE,
                    1,
                    ApiContainer::Inventory,
                )?;
                this.set_stage(END_DIALOGUE);
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Brundt's histories (stages 618 to 665, HAPPY): the line and the next stage.
fn lore(stage: i32) -> (&'static str, i32) {
    match stage {
        618 => (
            "Ah... the deathless one... We do not even know if Koschei is his name, when we found him he had no memory,",
            619,
        ),
        619 => (
            "he was simply repeating that single word. Whatever happened to him must have rattled his soul so hard that his memory ran away from him,",
            620,
        ),
        620 => ("and he has not yet found its hiding place.", 621),
        622 => (
            "Well, it was a raiding party like any other. We had just struck one of the smaller northern islands to harvest supplies by combat, as our laws allow,",
            623,
        ),
        623 => (
            "when we saw a figure in the icey waters. As we were at least a 3 week sail from any port, and saw no other ships nearby, he must have been there some time.",
            624,
        ),
        624 => (
            "We could not leave someone to the cold death of the ocean, even an outerlander, so we fished him aboard. He muttered continually, but his words made no sense.",
            625,
        ),
        625 => (
            "He had no clothes or possessions with him, and seemed to have been burnt somehow before he had landed in the water. I cannot help but wonder what burnt him,",
            626,
        ),
        626 => (
            "for as you may have seen, he is incredibly powerful and resistant to damage by any means I know of! Anyway, we decided to bring him back to Rellekka,",
            627,
        ),
        627 => (
            "for he did not seem of good health or sound mind, and simply repeated the word Koschei over and over. Yrsa tended to him for many weeks, until one day it was as though a new soul had entered his burnt and broken body.",
            628,
        ),
        628 => (
            "He suddenly left her house one day, fully healed, and able to speak to us as though nothing had happened to him.",
            629,
        ),
        629 => (
            "He still had no recollection of how he had come to be in the icey ocean, or of who he was, or where he had come from, but this did not matter to us or him.",
            630,
        ),
        630 => (
            "He took his trials of adulthood, as you did, and has been a boon to our clan ever since. Someday I fear he may regain his memory, and leave us for his past...",
            631,
        ),
        631 => (
            "But I will always respect any decision he decides to make should that day ever come upon us. Until then, he is more than welcome to stay here.",
            632,
        ),
        635 => (
            "Well, I think the best thing for you would be to go to the docks and ask to join one of our longboats on a journey. My affairs are concentrated mostly on Rellekka,",
            636,
        ),
        637 => (
            "There are a number of small inhabited islands that we have sea routes with. The largest of these is possibly Miscellania,",
            638,
        ),
        638 => (
            "Although I hear that there has been some recent incident with their monarch, but I don't know the details.",
            639,
        ),
        639 => (
            "There is also of course the island of the moon clan, who change with the tides. They are our bitterest enemies, and we are currently at war with them.",
            640,
        ),
        640 => (
            "They are an evil people, equally cursed and blessed by the magic in their blood. Beyond those islands, there is the large frozen wasteland we call Acheron.",
            641,
        ),
        641 => (
            "It is an inhospitable land, and you will need an agile and sturdy body just to keep alive in its perils.",
            642,
        ),
        642 => (
            "As I say, my knowledge outside of this town is rather limited, and I know no more than this.",
            643,
        ),
        643 => ("Was there anything else you wished to hear tell of?", 616),
        645 => (
            "Ah, now that is something I know a great deal about. Believe it or not, all outerlanders were once originally Fremenniks.",
            646,
        ),
        646 => (
            "When first man came to these lands all were Fremenniks, and followed our ways. We lived a happy life, and never settled in one place for long.",
            647,
        ),
        647 => (
            "We travelled by boat along the coastlines, never taking more from the land than could be regrown by the same time in the following year.",
            648,
        ),
        648 => (
            "However, many moons past, some of our tribesmen were weary of constantly travelling the lands, and decided to build themselves permanent homes.",
            649,
        ),
        649 => (
            "Unfortunately, the other races that had also migrated here did not like this. They waged war against us at every opportunity.",
            650,
        ),
        650 => (
            "We were driven mostly to the coastlines, where we could escape by boat when attacked. Remember, at this time we had no real way to defend against constant attack.",
            651,
        ),
        651 => (
            "Then one day one of our Seers, whose full name has been lost in the telling of this tale, discovered a cave full of strange rocks.",
            652,
        ),
        652 => (
            "This rock would never be consumed, no matter how much we took, and sparkled at its peak, and broke off in small and regular sized chunks when mined.",
            653,
        ),
        653 => (
            "Stranger than this, we found that these rocks would become filled with power when taken to certain places across this land! There was a terrible argument in our tribe!",
            654,
        ),
        654 => (
            "Some said that we should take as many of these rocks as we could, and use them in defending against our enemies' attacks!",
            655,
        ),
        655 => (
            "Others said that we had found a place that belonged only to the gods, and that should we steal what was not ours we would find only torment and misery.",
            656,
        ),
        656 => (
            "We voted on this, and decided that it was in the best interests of the tribe to leave these strange rocks where they lay, for the gods can be spiteful and cruel,",
            657,
        ),
        657 => (
            "especially to those who do not treat them with the respect they desire. Some of our number refused to accept this ruling by our council however.",
            658,
        ),
        658 => (
            "They began to mine these rocks, and set up transport systems to the various places of power that enchanted them. They even created temples at each of these places!",
            659,
        ),
        659 => (
            "This was going too far! We had no choice, but to expel them from our tribe forever!",
            660,
        ),
        660 => (
            "We turned our backs upon them, and let them know they would never be welcome back to our tribes until they had released themselves from the rocks.",
            661,
        ),
        661 => (
            "This is the tale of how the outerlanders came about; through stealing from the gods, and from betraying our ideals. This is why we show them no trust.",
            662,
        ),
        662 => ("Was there something else you wished to hear?", 616),
        _ => (
            "Well let me know should you wish to hear our lore and histories. We value them highly.",
            1000,
        ),
    }
}
