//! `PeerTheSeerDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/PeerTheSeerDialogue.kt).
//! Peer the Seer (1288) outside his house in Rellekka, a councillor of The Fremennik Trials: his trial's start
//! (`PeerStarted`, the riddle `PeerRiddle` drawn from Kotlin's `Random.nextInt(0, 3)`), the banking spell that
//! dumps the inventory and the equipment into the bank, his link of Sigmund's trade chain (the bodyguard contract
//! 3710 for the weather forecast 3705) and, after the quest, the deposit service for sea-boot wearers and the
//! predictions.
//!
//! Checked against fixtures/peer-the-seer-dialogue (oracle/peer-the-seer-dialogue compiles it unchanged under the
//! quest kit's overlay; docs/fremennik-trials.md). The constructor draws seven `RandomFunction.getRandom` values
//! (`(int) (Math.random() * (max + 1))`): six prediction words and the prediction's index. The prototype draws its
//! seven at `init` (ClassScanner constructs it just before), each instance at `newInstance`, after DialoguePlugin's constructor. Quirks kept: stage 8
//! (`sigmund-steps` 10) has no handler, so the dialogue stays open on its first line; stage 26 moves to 27, which
//! has none either; riddle 3 is never drawn (`nextInt(0, 3)` is 0..2).
use super::trials::{self as t, Say::*, options, player_of};
use crate::world::{
    content::{self, Attr, Container},
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Registry, Result,
    },
};

/// `getIds()`.
pub const PEER: i32 = 1288;
/// Thorvald's contract and the weather forecast.
pub const CONTRACT: i32 = 3710;
pub const FORECAST: i32 = 3705;
/// The Fremennik sea boots 1, 2 and 3.
pub const SEA_BOOTS: [i32; 3] = [14571, 14572, 14573];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.PeerTheSeerDialogue",
    topic: "peer-the-seer-dialogue",
    live: true,
};

/// What Peer's dialogue calls outside the dialogue library and the shared services.
pub trait Host: d::Host {
    /// `Math.random()` (RandomFunction.getRandom's draw).
    fn peer_math_random(&mut self) -> Result<f64>;
    /// `container.isEmpty` (the inventory or the equipment).
    fn peer_container_is_empty(
        &mut self,
        player: &NodeHandle,
        container: Container,
    ) -> Result<bool>;
    /// `container.itemCount()`.
    fn peer_item_count(&mut self, player: &NodeHandle, container: Container) -> Result<i32>;
    /// ContentAPI `dumpContainer(player, container)`: the number of items moved into the bank.
    fn peer_dump_container(&mut self, player: &NodeHandle, container: Container) -> Result<i32>;
    /// `player.bank.openDepositBox()`.
    fn peer_open_deposit_box(&mut self, player: &NodeHandle) -> Result<()>;
    /// ContentAPI `hasIronmanRestriction(player, IronmanMode.ULTIMATE)`.
    fn peer_ultimate_ironman(&mut self, player: &NodeHandle) -> Result<bool>;
}

/// `predictionOne` .. `predictionSix`, with the bound each is drawn with.
const WORDS: [(&[&str], i32); 6] = [
    (
        &[
            "one", "two", "three", "four", "five", "six", "seven", "eight", "ten",
        ],
        8,
    ),
    (
        &[
            "black", "blue", "brown", "cyan", "green", "pink", "purple", "red", "yellow",
        ],
        8,
    ),
    (
        &[
            "fire giant",
            "ghosts",
            "giant",
            "goblin",
            "green dragon",
            "hobgoblin",
            "lesser demon",
            "moss giant",
            "ogre",
            "zombie",
        ],
        9,
    ),
    (
        &[
            "Al Kharid",
            "Ardougne",
            "Burthorpe",
            "Canifis",
            "Catherby",
            "Falador",
            "Karamja",
            "Varrock",
            "The Wilderness",
            "Yanille",
        ],
        9,
    ),
    (
        &[
            "battleaxe",
            "crossbow",
            "dagger",
            "javelin",
            "long sword",
            "mace",
            "scimitar",
            "spear",
            "warhammer",
        ],
        8,
    ),
    (
        &[
            "Agility",
            "Cooking",
            "Crafting",
            "Fishing",
            "Fletching",
            "Herblore",
            "Mining",
            "Runecrafting",
            "Thieving",
        ],
        8,
    ),
];

/// `RandomFunction.getRandom(max)`: `(int) (Math.random() * (max + 1))`.
fn get_random<H: content::Host>(host: &mut H, max: i32) -> Result<i32> {
    let r = host.peer_math_random()?;
    Ok((r * f64::from(max + 1)) as i32)
}

/// The constructor's `PREDICTIONS` and `prediction`, drawn in the original's order.
fn draw<H: content::Host>(host: &mut H) -> Result<(Vec<String>, i32)> {
    let mut w = Vec::with_capacity(6);
    for (words, max) in WORDS {
        let i = get_random(host, max)?;
        w.push(*words.get(i as usize).ok_or(Error::Index)?);
    }
    let predictions = vec![
        format!("You will find luck today with the number {}.", w[0]),
        format!("The colour {} will bring you luck this day.", w[1]),
        format!("The enemy called {} is your lucky totem this day.", w[2]),
        format!(
            "The place called {} will be worth your time to visit.",
            w[3]
        ),
        format!(
            "The stars tell me that you should use a {} in combat today.",
            w[4]
        ),
        format!("You would be wise to train the skill {}", w[5]),
    ];
    let prediction = get_random(host, 5)?;
    Ok((predictions, prediction))
}

/// `PeerTheSeerDialogue`, the registered prototype (its draws are made at `init`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PeerTheSeerDialogue::default())
}

/// `PeerTheSeerDialogue`: `PREDICTIONS` and `prediction`.
#[derive(Default)]
pub struct PeerTheSeerDialogue {
    drawn: std::sync::Mutex<Option<(Vec<String>, i32)>>,
}

/// The stages that only say a line and move on, in the original's order.
const SCRIPT: &[(i32, t::Say, i32)] = &[
    (
        1,
        Nl(F::Annoyed, "Er.... Yes, because I AM the Fremennik Seer."),
        2,
    ),
    (
        2,
        Pl(F::Asking, "Can I have a weather forecast then please?"),
        3,
    ),
    (
        3,
        Nl(
            F::Thinking,
            "You require a divination of the weather? This is a simple matter for me, but I will require something in return from you for this small service.",
        ),
        4,
    ),
    (4, Pl(F::Asking, "I knew you were going to say that..."), 5),
    (
        5,
        Nl(
            F::Happy,
            "Do not fret, outerlander; it is a fairly simple matter. I require a bodyguard for protection. Find someone willing to offer me this service.",
        ),
        6,
    ),
    (6, Pl(F::Asking, "That's all?"), 7),
    (
        10,
        Nl(
            F::Annoyed,
            "If I did, then I would simply have asked them myself now, wouldn't I, outerlander?",
        ),
        1000,
    ),
    (
        15,
        Nl(
            F::Annoyed,
            "I have already told you outerlander; You may have a reading from me when I have a signed contract from a warrior guaranteeing my protection.",
        ),
        16,
    ),
    (
        17,
        Nl(
            F::Amazed,
            "You have not only persuaded one of the Fremennik to act as a servant to me, but you have enlisted the aid of mighty Thorvald himself???",
        ),
        18,
    ),
    (
        18,
        Nl(
            F::Happy,
            "You may take this forecast with my blessing outerlander. You have offered me the greatest security I can imagine.",
        ),
        1000,
    ),
    (20, Nl(F::Thinking, "Yes, outerlander?"), 21),
    (
        21,
        Pl(
            F::Asking,
            "I still don't know why you didn't just let me have one anyway in the first place. Surely it means nothing to you?",
        ),
        22,
    ),
    (
        22,
        Nl(
            F::Thinking,
            "That is not true, outerlander. Although I see glimpses of the future all of the time, using my powers brings the attention of the gods to me.",
        ),
        23,
    ),
    (
        23,
        Nl(
            F::Thinking,
            "Some of the gods are spiteful and cruel, and I fear if I use my powers too much then I will meet with unpredictable accidents.",
        ),
        24,
    ),
    (24, Nl(F::Happy, "This is why I needed protection."), 25),
    (
        25,
        Pl(F::Thinking, "Okay... I... think I understand..."),
        1000,
    ),
    (26, Nl(F::Annoyed, "Not me, I'm afraid."), 27),
    // The Seer's Trial.
    (50, Nl(F::Amazed, "!"), 51),
    (
        51,
        Nl(
            F::Happy,
            "Ahem, sorry about that. Hello outerlander. What do you want?",
        ),
        52,
    ),
    (
        52,
        Pl(
            F::Asking,
            "Hello. I'm looking for members of the council of elders to vote for me to become a Fremennik.",
        ),
        53,
    ),
    (
        53,
        Nl(
            F::Thinking,
            "Are you now? Well that is interesting. Usually outerlanders do not concern themselves with our ways like that.",
        ),
        54,
    ),
    (
        54,
        Nl(
            F::Happy,
            "I am one of the members of the council of elders, and should you be able to prove to me that you have something to offer my clan I will vote in your favour at the next meeting.",
        ),
        55,
    ),
    (55, Pl(F::Asking, "How can I prove that to you?"), 56),
    (
        56,
        Nl(
            F::Happy,
            "Well, I have but a simple test. This building behind me is my house. Inside I have constructed a puzzle.",
        ),
        57,
    ),
    (
        57,
        Nl(
            F::Happy,
            "As a Seer to the clan, I value intelligence very highly, so you may think of it as an intelligence test of sorts.",
        ),
        58,
    ),
    (
        58,
        Pl(
            F::Thinking,
            "An intelligence test? I thought barbarians were stupid!",
        ),
        59,
    ),
    (
        59,
        Nl(
            F::Annoyed,
            "That is the opinion that outerlanders usually hold of my people, it is true. But that is because people often confuse knowledge with wisdom.",
        ),
        60,
    ),
    (
        60,
        Nl(
            F::Annoyed,
            "My puzzle tests not what you know, but what you can work out. All members of our clan have been tested when they took their trials.",
        ),
        61,
    ),
    (
        61,
        Pl(
            F::Asking,
            "So what exactly does this puzzle consist of, then?",
        ),
        62,
    ),
    (
        62,
        Nl(
            F::Happy,
            "Well, firstly you must enter my house with no items, weapons or armour. Then it is a simple matter of entering through one door and leaving by the other.",
        ),
        63,
    ),
    (
        63,
        Pl(F::Asking, "I can't take anything in there with me?"),
        64,
    ),
    (
        64,
        Nl(
            F::Happy,
            "That is correct outerlander. Everything you need to complete the puzzle you will find inside the building. Nothing more.",
        ),
        65,
    ),
    (
        65,
        Nl(
            F::Happy,
            "So what say you outerlander? You think you have the wit to earn yourself my vote?",
        ),
        66,
    ),
    (68, Nl(F::Happy, "As you wish, outerlander."), 1000),
    (70, Nl(F::Asking, "Yes outerlander?"), 71),
    (
        71,
        Pl(
            F::Thinking,
            "Well... you say I can bring nothing with me when I enter your house...",
        ),
        72,
    ),
    (72, Nl(F::Annoyed, "Yes outerlander??"), 73),
    (73, Pl(F::Thinking, "Well..."), 74),
    (74, Nl(F::Angry, "Yes, outerlander???"), 75),
    (75, Pl(F::Asking, "Where is the nearest bank?"), 76),
    (
        76,
        Nl(
            F::Happy,
            "Ah, I see your problem outerlander. The nearest bank to here is the place known to outerlanders as the Seers Village.",
        ),
        77,
    ),
    (
        77,
        Nl(
            F::Happy,
            "It is some way South. I do however have an alternative, should you wish to take it.",
        ),
        78,
    ),
    (78, Pl(F::Asking, "And what is that?"), 79),
    (
        79,
        Nl(
            F::Happy,
            "I can store all the weapons, armour and items that you have upon you directly into your bank account.",
        ),
        80,
    ),
    (
        80,
        Nl(
            F::Happy,
            "This will tax what little magic I possess however, so you will have to travel to the bank to withdraw them again.",
        ),
        81,
    ),
    (
        81,
        Nl(
            F::Happy,
            "What say you outerlander? Do you wish me to do this for you?",
        ),
        82,
    ),
    (
        84,
        Nl(
            F::Happy,
            "As you wish, outerlander. You may attempt my little task when you have deposited your equipment in the bank.",
        ),
        1000,
    ),
    (
        90,
        Nl(
            F::Sad,
            "I am sorry outerlander, the spell is not working. I believe you may have some objects that you cannot bank with you.",
        ),
        1000,
    ),
    // Returning after accepting with items.
    (100, Nl(F::Amazed, "!"), 101),
    (
        101,
        Nl(
            F::Happy,
            "Ahem, sorry about that. Hello outerlander. What do you want?",
        ),
        102,
    ),
    (
        102,
        Pl(
            F::Asking,
            "So I can bring nothing with me when I enter your house?",
        ),
        103,
    ),
    (
        103,
        Nl(
            F::Happy,
            "That is correct outerlander, but as I say, I can use my small skill in magic to send your items directly into your bank account from here.",
        ),
        104,
    ),
    (
        104,
        Nl(
            F::Happy,
            "You will need to manually go to the bank to withdraw them again however.",
        ),
        105,
    ),
    (
        105,
        Nl(
            F::Happy,
            "Would you like me to perform this small spell upon you, outerlander?",
        ),
        82,
    ),
    // Returning after accepting without items.
    (110, Nl(F::Amazed, "!"), 111),
    (
        111,
        Nl(
            F::Happy,
            "Ahem, sorry about that. Hello outerlander. What do you want?",
        ),
        112,
    ),
    (
        112,
        Pl(
            F::Asking,
            "So I just have to enter by one door of your house, and leave by the other?",
        ),
        113,
    ),
    (
        113,
        Nl(
            F::Happy,
            "That is correct outerlander. Be warned it is not as easy as it may at first sound...",
        ),
        1000,
    ),
    // After completing the Seer's Trial.
    (120, Nl(F::Amazed, "!"), 121),
    (121, Nl(F::Happy, "Ahem, sorry about that."), 122),
    (
        122,
        Pl(F::Happy, "So you will vote for me at the council?"),
        123,
    ),
    (
        123,
        Nl(
            F::Happy,
            "Absolutely, outerlander. Your wisdom in passing my test marks you as worthy in my eyes.",
        ),
        1000,
    ),
    // After The Fremennik Trials.
    (150, Nl(F::Amazed, "!"), 151),
    (152, Pl(F::Happy, "Hello Peer."), 153),
    (
        156,
        Nl(
            F::Happy,
            "Ah, you would like a prediction? I do not see that that would be so difficult... Wait a moment...",
        ),
        157,
    ),
    (160, Nl(F::Happy, "Well, hello to you too!"), 1000),
    (300, Nx(F::Neutral, &["!"]), 301),
    (
        301,
        Nl(
            F::Neutral,
            "Ahem, sorry about that. I have no interest in talking to you just now outerlander.",
        ),
        END_DIALOGUE,
    ),
];

const DARK: &str = "Uuuh... What was that dark presence I felt?";

impl<H: content::Host> PluginBody<H> for PeerTheSeerDialogue {
    fn class_name(&self) -> &str {
        "PeerTheSeerDialogue"
    }
    fn init(&self, host: &mut H, this: &Plugin<H>, registry: &Registry<H>) -> Result<()> {
        // ClassScanner's constructor call, just before `init()`: the prototype's seven draws.
        let drawn = draw(host)?;
        *self.drawn.lock().map_err(|_| Error::Null)? = Some(drawn);
        this.base_init(host, registry)
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![PEER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // DialoguePlugin's constructor (the interpreter read) runs before the field initialisers' draws.
        let plugin = Plugin::new(host, player, PeerTheSeerDialogue::default())?;
        let drawn = draw(host)?;
        let body = plugin.body::<PeerTheSeerDialogue>().ok_or(Error::Null)?;
        *body.drawn.lock().map_err(|_| Error::Null)? = Some(drawn);
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        let (inv, eq) = (Container::Inventory, Container::Equipment);
        if t::holds(host, &p, CONTRACT)? {
            t::playerl(
                host,
                this,
                F::Happy,
                "Can I have a weather forecast now please?",
            )?;
            this.set_stage(15);
        } else if t::holds(host, &p, FORECAST)? {
            t::playerl(host, this, F::Asking, "So, about this forecast...")?;
            this.set_stage(20);
        } else if t::attr_true(host, &p, "sigmundreturning")? {
            let l = "I've got an item to trade but I don't know if it's for you.";
            t::playerl(host, this, F::Asking, l)?;
            this.set_stage(26);
        } else if t::attr_is(host, &p, "sigmund-steps", 10)? {
            let l = "I don't suppose you have any idea where I could find a brave and powerful warrior to act as a bodyguard?";
            t::playerl(host, this, F::Asking, l)?;
            this.set_stage(8);
        } else if t::attr_is(host, &p, "sigmund-steps", 9)? {
            let l = "I don't suppose you have any idea where I could find a weather forecast from the Fremennik Seer do you?";
            t::playerl(host, this, F::Asking, l)?;
            this.set_stage(1);
        } else if t::attr_bool(host, &p, "PeerStarted")?
            && !(host.peer_container_is_empty(&p, inv)? && host.peer_container_is_empty(&p, eq)?)
        {
            t::npcl(host, this, F::Sad, DARK)?;
            this.set_stage(100);
        } else if t::attr_bool(host, &p, "PeerStarted")?
            && host.peer_container_is_empty(&p, inv)?
            && host.peer_container_is_empty(&p, eq)?
        {
            t::npcl(host, this, F::Sad, DARK)?;
            this.set_stage(110);
        } else if t::api_stage(host, &p)? > 0 && t::attr_bool(host, &p, "fremtrials:peer-vote")? {
            t::npcl(host, this, F::Sad, DARK)?;
            this.set_stage(120);
        } else if t::complete(host, &p)? {
            t::npcl(host, this, F::Sad, DARK)?;
            this.set_stage(150);
        } else if t::api_stage(host, &p)? > 0 {
            t::npcl(host, this, F::Sad, DARK)?;
            this.set_stage(50);
        } else if t::api_stage(host, &p)? == 0 {
            t::npc_x(host, this, F::Sad, &[DARK])?;
            this.set_stage(300);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            7 => {
                t::npcl(host, this, F::Happy, "That is all.")?;
                let p = player_of(this)?;
                t::increment(host, &p, "sigmund-steps")?;
                this.set_stage(1000);
            }
            16 => {
                let l = "Yeah, I know; I have one right here from Thorvald.";
                t::playerl(host, this, F::Happy, l)?;
                let p = player_of(this)?;
                t::api_remove(host, &p, CONTRACT)?;
                t::api_add(host, &p, FORECAST)?;
                this.set_stage(17);
            }
            66 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(67);
            }
            67 => match button {
                1 => {
                    let l = "Yes, I accept your challenge, I have one small question, however...";
                    t::playerl(host, this, F::Happy, l)?;
                    let p = player_of(this)?;
                    t::set_true(host, &p, "/save:PeerStarted")?;
                    let riddle = host.ft_kotlin_random(0, 3)?;
                    content::Services::put_attribute(
                        host,
                        &p,
                        "/save:PeerRiddle",
                        Attr::Int(riddle),
                    )?;
                    this.set_stage(70);
                }
                2 => {
                    let l = "No, thinking about stuff isn't really my 'thing'. I'd rather go kill something. I'll find someone else to vote for me";
                    t::playerl(host, this, F::Happy, l)?;
                    this.set_stage(68);
                }
                _ => {}
            },
            82 => {
                options(host, this, &["Yes", "No"])?;
                this.set_stage(83);
            }
            83 => match button {
                1 => {
                    let p = player_of(this)?;
                    let (inv, eq) = (Container::Inventory, Container::Equipment);
                    let slots = host
                        .peer_item_count(&p, inv)?
                        .wrapping_add(host.peer_item_count(&p, eq)?);
                    let done = slots
                        < content::Services::container_free_slots(host, &p, Container::Bank)?
                        && slots
                            == host
                                .peer_dump_container(&p, inv)?
                                .wrapping_add(host.peer_dump_container(&p, eq)?);
                    if done {
                        let l = "The task is done. I wish you luck with your test, outerlander.";
                        t::npcl(host, this, F::Happy, l)?;
                    } else {
                        let l = "I am sorry outerlander, the spell is not working. I believe you may have some objects that you cannot bank with you.";
                        t::npcl(host, this, F::Sad, l)?;
                    }
                    this.set_stage(1000);
                }
                2 => {
                    let l = "No thanks. Nobody touches my stuff but me!";
                    t::playerl(host, this, F::Happy, l)?;
                    this.set_stage(84);
                }
                _ => {}
            },
            151 => {
                t::npcl(host, this, F::Happy, "Ahem, sorry about that.")?;
                let p = player_of(this)?;
                let mut boots = false;
                for id in SEA_BOOTS {
                    if content::Services::api_in_equipment(host, &p, id, 1)? {
                        boots = true;
                        break;
                    }
                }
                let deposit = boots && !host.peer_ultimate_ironman(&p)?;
                this.set_stage(if deposit { 200 } else { 152 });
            }
            153 => {
                let p = player_of(this)?;
                let name = t::attr_show(host, &p, "fremennikname", "dingle")?;
                let l =
                    format!("Greetings to you, brother {name}! What brings you to see me again?");
                t::npcl(host, this, F::Happy, &l)?;
                this.set_stage(154);
            }
            154 => {
                options(host, this, &["Can you tell my future?", "Nothing really."])?;
                this.set_stage(155);
            }
            155 => match button {
                1 => {
                    let l = "I was wondering if you could give me a reading on my future...?";
                    t::playerl(host, this, F::Asking, l)?;
                    this.set_stage(156);
                }
                2 => {
                    let l = "Nothing really, I just stopped by to say hello";
                    t::playerl(host, this, F::Happy, l)?;
                    this.set_stage(160);
                }
                _ => {}
            },
            157 => {
                let line = {
                    let drawn = self.drawn.lock().map_err(|_| Error::Null)?;
                    let (predictions, i) = drawn.as_ref().ok_or(Error::Null)?;
                    predictions.get(*i as usize).ok_or(Error::Index)?.clone()
                };
                let l = format!("Here is your prediction: {line}");
                t::npcl(host, this, F::Happy, &l)?;
                this.set_stage(1000);
            }
            200 => {
                options(
                    host,
                    this,
                    &[
                        "Deposit service",
                        "Can you tell my future?",
                        "Nothing really.",
                    ],
                )?;
                this.set_stage(201);
            }
            201 => match button {
                1 => {
                    let l = "Could you deposit some things for me, please?";
                    t::playerl(host, this, F::Happy, l)?;
                    this.set_stage(202);
                }
                2 => {
                    let l = "I was wondering if you could give me a reading on my future...?";
                    t::playerl(host, this, F::Asking, l)?;
                    this.set_stage(156);
                }
                3 => {
                    let l = "Nothing really, I just stopped by to say hello";
                    t::playerl(host, this, F::Happy, l)?;
                    this.set_stage(160);
                }
                _ => {}
            },
            202 => {
                let p = player_of(this)?;
                let name = t::attr_show(host, &p, "fremennikname", "dingle")?;
                let l = format!(
                    "Of course, {name}. I am always happy to aid those who have earned the right to wear Fremennik sea boots."
                );
                t::npcl(host, this, F::Happy, &l)?;
                host.peer_open_deposit_box(&p)?;
                this.set_stage(1000);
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
