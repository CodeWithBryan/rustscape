//! Alfred Grimhand's Barcrawl (content/region/kandarin/barcrawl:
//! `BarcrawlManager`, `BarcrawlType`, `BarcrawlDialogue`) and the Barbarian
//! Outpost guard who starts and ends it (`BarbarianOutpostCourse`'s
//! `BarbarianGuardDialogue`, dialogue 384).
//!
//! The manager is the player's `started` flag and ten bars, saved under the
//! save file's `barCrawl` key (a PersistPlayer hook) and made by its login
//! listener. The guard resets it, sets it started and hands out the card;
//! each bartender in [`BARS`] (NPCTalkListener's barcrawl talk,
//! world::npc_classes::talk) opens "barcrawl dialogue" with its type: the
//! drink's lines, then, with the coins, the drink bought (the first message),
//! the coins taken, the bar completed, the player locked for 6 ticks and a
//! 6-tick pulse that sends the second message and the drink's effect. With
//! the ten done, the guard takes the card and lets the player through the
//! outpost gates (world::agility).
//!
//! The JVM corpus fixtures/barcrawl (oracle/barcrawl: the original classes
//! over the dialogue content kit) is replayed against this module by
//! tests/barcrawl.rs over the kit's recording host (docs/barcrawl.md).
use crate::world::{
    content::{self, Container, taverley::pikkupstix_dialogue},
    dialogue::{self as d, Arg, Entity, NodeHandle, Plugin, PluginBody, Registry, Result},
};
use rs09_game_core::java_json::Json;
use std::sync::Arc;

/// The manager's class (the login listener and the PersistPlayer hook).
pub const MANAGER_CLASS: &str = "content.region.kandarin.barcrawl.BarcrawlManager";
/// The barcrawl dialogue's class.
pub const DIALOGUE_CLASS: &str = "content.region.kandarin.barcrawl.BarcrawlDialogue";
/// The guard's dialogue class (defined by BarbarianOutpostCourse).
pub const GUARD_CLASS: &str = crate::world::agility::BARB_GUARD_CLASS;
/// `BarcrawlManager.BARCRAWL_CARD`.
pub const CARD: i32 = 455;
/// `BarcrawlManager.COMPONENT`.
pub const COMPONENT: i32 = 220;
/// The guard's dialogue id.
pub const GUARD: i32 = 384;
/// The coins every drink costs in.
pub const COINS: i32 = 995;
/// The save file's key.
pub const SAVE_KEY: &str = "barCrawl";
/// The dialogue key "barcrawl dialogue" names.
pub const DIALOGUE_KEY: &str = "barcrawl dialogue";

/// `BarcrawlManager.NAMES`.
pub const NAMES: [&str; 10] = [
    "BlueMoon Inn",
    "Blueberry's Bar",
    "Dead Man's Chest",
    "Dragon Inn",
    "Flying Horse Inn",
    "Foresters Arms",
    "Jolly Boar Inn",
    "Karamja Spirits bar",
    "Rising Sun Inn",
    "Rusty Anchor Inn",
];

/// Skill indices the effects drain (`Skills`).
pub mod skill {
    pub const ATTACK: i32 = 0;
    pub const DEFENCE: i32 = 1;
    pub const STRENGTH: i32 = 2;
    pub const HITPOINTS: i32 = 3;
    pub const RANGE: i32 = 4;
    pub const PRAYER: i32 = 5;
    pub const MAGIC: i32 = 6;
    pub const WOODCUTTING: i32 = 8;
    pub const FLETCHING: i32 = 9;
    pub const FIREMAKING: i32 = 11;
    pub const CRAFTING: i32 = 12;
    pub const SMITHING: i32 = 13;
    pub const MINING: i32 = 14;
    pub const HERBLORE: i32 = 15;
    pub const CONSTRUCTION: i32 = 22;
}

/// One `BarcrawlType` constant.
#[derive(Debug)]
pub struct Bar {
    pub constant: &'static str,
    pub npcs: &'static [i32],
    pub coins: i32,
    pub name: &'static str,
    pub dialogue: &'static [&'static [&'static str]],
}

/// `BarcrawlType.values()`, in ordinal order.
pub const BARS: [Bar; 10] = [
    Bar {
        constant: "BLUE_MOON",
        npcs: &[733],
        coins: 50,
        name: "Uncle Humphrey's Gutrot",
        dialogue: &[
            &[
                "Oh no not another of you guys. These barbarian",
                "barcrawls cause too much damage to my bar.",
            ],
            &[
                "You're going to have to pay me 50 gold for the Uncle",
                "Humphrey's Gutrot.",
            ],
        ],
    },
    Bar {
        constant: "BLUEBERRY_BAR",
        npcs: &[848],
        coins: 10,
        name: "Fire Toad Blast",
        dialogue: &[&[
            "Ah, you've come to the best stop on your list! I'll give",
            "you my famous Fire Toad last! It'll cost you 10",
            "coins.",
        ]],
    },
    Bar {
        constant: "DEADMAN_CHEST",
        npcs: &[735],
        coins: 15,
        name: "Supergrog",
        dialogue: &[&[
            "Haha time to be breaking out the old Supergrog. That'll",
            "be 15 coins please.",
        ]],
    },
    Bar {
        constant: "DRAGON_INN",
        npcs: &[739],
        coins: 12,
        name: "Fire Brandy",
        dialogue: &[&[
            "I suppose you'll be wanting some Fire Brandy. That'll",
            "cost you 12 coins.",
        ]],
    },
    Bar {
        constant: "FLYING_HORSE_INN",
        npcs: &[737],
        coins: 8,
        name: "Heart Stopper",
        dialogue: &[&[
            "Fancy a bit of Heart Stopper then do you? It'll only be",
            "8 coins.",
        ]],
    },
    Bar {
        constant: "FORESTERS_ARMS",
        npcs: &[738],
        coins: 18,
        name: "Liverbane Ale",
        dialogue: &[&[
            "Oh you're a barbarian then. Now which of these barrels",
            "contained the Liverbane Ale? That'll be 18 coins please.",
        ]],
    },
    Bar {
        constant: "JOLLY_BOAR",
        npcs: &[731],
        coins: 10,
        name: "Olde Suspiciouse",
        dialogue: &[&[
            "Ah, there seems to be a fair few doing that one these",
            "days. My supply of Olde suspiciouse is starting to run",
            "low, it'll cost you 10 coins.",
        ]],
    },
    Bar {
        constant: "KARAMJA_SPIRITS",
        npcs: &[568],
        coins: 7,
        name: "Ape Bite Liqueur",
        dialogue: &[&[
            "Ah, you'll be wanting some Ape Bite Liqueur then. It's",
            "got a lovely bannana taste, and it'll only cost you 7",
            "coins.",
        ]],
    },
    Bar {
        constant: "RISING_SUNN_INN",
        npcs: &[3217, 736],
        coins: 70,
        name: "Hand of Death Cocktail",
        dialogue: &[
            &["Heehee, this'll be fun!"],
            &[
                "You'll be after our Hand of Death cocktail, then. Lots",
                "of expensive parts to the cocktail, though, so it will cost",
                "you 70 coins.",
            ],
        ],
    },
    Bar {
        constant: "RUSTY_ANCHOR_INN",
        npcs: &[734],
        coins: 8,
        name: "Black Skull Ale",
        dialogue: &[&["Okay, one Black Skull Ale coming up. Eight coins, please."]],
    },
];

/// `BarcrawlType.forId(id)`: the ordinal of the first constant listing it.
pub fn for_id(id: i32) -> Option<usize> {
    BARS.iter().position(|b| b.npcs.contains(&id))
}
/// The ordinal of a constant name (`BarcrawlType.valueOf`).
pub fn ordinal_of(constant: &str) -> Option<usize> {
    BARS.iter().position(|b| b.constant == constant)
}

/// `StringUtils.isPlusN(name)`: lowercased, it starts with a vowel, or
/// with an h not followed by an e.
pub fn is_plus_n(name: &str) -> bool {
    let s: Vec<char> = name.to_lowercase().chars().collect();
    match s.first() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => true,
        Some('h') => s.len() > 1 && s[1] != 'e',
        _ => false,
    }
}

// ------------------------------------------------------------------ manager

/// One player's `BarcrawlManager`: `started` and the ten bars.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manager {
    pub started: bool,
    pub bars: [bool; 10],
}

/// A save hook failure: `ClassCastException` (a value of another type),
/// `NullPointerException` (a missing `started` or `bars`) or
/// `ArrayIndexOutOfBoundsException` (more than ten bars).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    Cast,
    Null,
    Index,
}

impl Manager {
    /// `isCompleted(index)`.
    pub fn is_completed(&self, index: usize) -> bool {
        self.bars[index]
    }
    /// `isFinished()`: every bar completed.
    pub fn is_finished(&self) -> bool {
        (0..self.bars.len()).all(|i| self.is_completed(i))
    }
    /// `complete(index)`.
    pub fn complete(&mut self, index: usize) {
        self.bars[index] = true;
    }
    /// `reset()`: not started, every bar cleared.
    pub fn reset(&mut self) {
        self.started = false;
        self.bars = [false; 10];
    }
    /// `savePlayer`: `"barCrawl": {"started": bool, "bars": [bool x 10]}`.
    pub fn save(&self, root: &mut Json) -> std::result::Result<(), SaveError> {
        let mut crawl = Json::object();
        crawl
            .put("started", Json::Bool(self.started))
            .map_err(|_| SaveError::Cast)?;
        let bars = self.bars.iter().map(|b| Json::Bool(*b)).collect();
        crawl
            .put("bars", Json::Array(bars))
            .map_err(|_| SaveError::Cast)?;
        root.put(SAVE_KEY, crawl)
            .map(|_| ())
            .map_err(|_| SaveError::Cast)
    }
    /// `parsePlayer`: nothing without `barCrawl`; otherwise `started`, then
    /// each saved bar in order (a failure keeps the earlier writes).
    pub fn parse(&mut self, root: &Json) -> std::result::Result<(), SaveError> {
        self.parse_with(root, || Ok::<(), SaveError>(()))
    }
    /// [`Manager::parse`], with `instance` called where the original calls
    /// `getInstance(player)` (after the `barCrawl` and `bars` casts, before
    /// `started` is read).
    pub fn parse_with<E: From<SaveError>>(
        &mut self,
        root: &Json,
        instance: impl FnOnce() -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        let data = match root.get(SAVE_KEY) {
            None | Some(Json::Null) => return Ok(()),
            Some(o @ Json::Object(_)) => o,
            Some(_) => return Err(SaveError::Cast.into()),
        };
        // `(JSONArray) bcData.get("bars")` is read before `started`.
        let bars = match data.get("bars") {
            None | Some(Json::Null) => None,
            Some(Json::Array(values)) => Some(values),
            Some(_) => return Err(SaveError::Cast.into()),
        };
        instance()?;
        self.started = match data.get("started") {
            Some(Json::Bool(b)) => *b,
            None | Some(Json::Null) => return Err(SaveError::Null.into()),
            Some(_) => return Err(SaveError::Cast.into()),
        };
        let bars = bars.ok_or(SaveError::Null)?;
        for (i, value) in bars.iter().enumerate() {
            let visited = match value {
                Json::Bool(b) => *b,
                Json::Null => return Err(SaveError::Null.into()),
                _ => return Err(SaveError::Cast.into()),
            };
            *self.bars.get_mut(i).ok_or(SaveError::Index)? = visited;
        }
        Ok(())
    }
    /// `drawCompletions()`'s strings: (child, text) on interface 220.
    pub fn completions(&self) -> Vec<(i32, String)> {
        let mut out = vec![(
            1,
            "<col=0000FF>The Official Alfred Grimhand Barcrawl!".to_owned(),
        )];
        for (i, done) in self.bars.iter().enumerate() {
            let (colour, state) = if *done {
                ("<col=00FF00>", "Complete!")
            } else {
                ("<col=FF0000>", "Not Completed...")
            };
            out.push((3 + i as i32, format!("{colour}{} - {state}", NAMES[i])));
        }
        out
    }
}

// ------------------------------------------------------------- the effects

/// What `BarcrawlType.message` and `effect` and the card's `read` call on
/// the player.
pub trait Effects {
    type Error;
    /// `player.getPacketDispatch().sendMessage(text)` (`sendMessages` sends
    /// each in turn).
    fn message(&mut self, text: &str) -> std::result::Result<(), Self::Error>;
    /// `player.getPacketDispatch().sendMessages(texts...)`: each message in
    /// turn, through one `getPacketDispatch()`.
    fn messages(&mut self, texts: &[&str]) -> std::result::Result<(), Self::Error> {
        for t in texts {
            self.message(t)?;
        }
        Ok(())
    }
    /// `player.sendChat(text)`.
    fn chat(&mut self, text: &str) -> std::result::Result<(), Self::Error>;
    /// `player.getImpactHandler().manualHit(player, amount, NORMAL)`.
    fn hit(&mut self, amount: i32) -> std::result::Result<(), Self::Error>;
    /// `player.getSkills().getLevel(skill)`.
    fn level(&mut self, skill: i32) -> std::result::Result<i32, Self::Error>;
    /// `player.getSkills().updateLevel(skill, amount, maximum)`.
    fn update_level(
        &mut self,
        skill: i32,
        amount: i32,
        maximum: i32,
    ) -> std::result::Result<(), Self::Error>;
    /// `getDialogueInterpreter().sendDialogues(player, null, text)`.
    fn player_dialogue(&mut self, text: &str) -> std::result::Result<(), Self::Error>;
    /// `CameraViewPacket` with `CameraContext(player, SHAKE, 4, 4, 1, 4,
    /// 4)`, then a 3-tick pulse sending the RESET one.
    fn shake_camera(&mut self) -> std::result::Result<(), Self::Error>;
    /// `getInterfaceManager().open(new Component(220))`.
    fn open_card(&mut self) -> std::result::Result<(), Self::Error>;
    /// `getPacketDispatch().sendString(text, 220, child)`.
    fn card_string(&mut self, text: &str, child: i32) -> std::result::Result<(), Self::Error>;
}

/// `addBonus(player, amount, skills...)`: each skill's level lowered by
/// `amount`, not below 0 (`updateLevel(skill, -amount, 0)`).
fn add_bonus<E: Effects>(
    e: &mut E,
    amount: i32,
    skills: &[i32],
) -> std::result::Result<(), E::Error> {
    for &s in skills {
        e.update_level(s, -amount, 0)?;
    }
    Ok(())
}

fn messages<E: Effects>(e: &mut E, texts: &[&str]) -> std::result::Result<(), E::Error> {
    e.messages(texts)
}

/// `BarcrawlType.message(player, start)`.
pub fn message<E: Effects>(
    e: &mut E,
    ordinal: usize,
    start: bool,
) -> std::result::Result<(), E::Error> {
    use skill::*;
    let _ = (ATTACK, HITPOINTS);
    let bar = &BARS[ordinal];
    let default = |e: &mut E| {
        if start {
            let article = if is_plus_n(bar.name) { "an" } else { "a" };
            e.message(&format!("You buy a {article} {}.", bar.name))
        } else {
            e.message("The bartender signs your card.")
        }
    };
    match (bar.constant, start) {
        ("BLUE_MOON", false) => messages(
            e,
            &[
                "Your insides feel terrible.",
                "The bartender signs your card.",
            ],
        ),
        ("BLUE_MOON", true) => {
            let buy = format!("You buy some {}.", bar.name);
            let drink = format!("You drink the {}.", bar.name);
            messages(e, &[&buy, &drink])
        }
        ("BLUEBERRY_BAR", false) => e.message("Blueberry signs your card."),
        ("BLUEBERRY_BAR", true) => {
            default(e)?;
            e.message("Your mouth and throat burns as you gulp it down.")
        }
        ("DEADMAN_CHEST", false) => messages(
            e,
            &[
                "You stagger backwards.",
                "You think you see 2 bartenders signing 2 barcrawl cards.",
            ],
        ),
        ("DEADMAN_CHEST", true) => messages(
            e,
            &[
                "The bartender serves you a glass of strange thick dark liquid.",
                "You wince and drink it.",
            ],
        ),
        ("DRAGON_INN", false) => messages(
            e,
            &[
                "Your vision blurs and you stagger slightly.",
                "You can just about make out the bartender signing your barcrawl card.",
            ],
        ),
        ("DRAGON_INN", true) => messages(
            e,
            &[
                "The bartender hands you a small glass and sets light to the contents.",
                "You blow out the flame and drink it.",
            ],
        ),
        ("FLYING_HORSE_INN", false) => messages(
            e,
            &[
                "You clutch your chest.",
                "Through your tears you see the bartender...",
                "signing your barcrawl card.",
            ],
        ),
        ("FLYING_HORSE_INN", true) => messages(
            e,
            &[
                "The bartender hands you a shot of Heart Stopper.",
                "You grimace and drink it.",
            ],
        ),
        ("FORESTERS_ARMS", false) => messages(
            e,
            &[
                "The room seems to be swaying.",
                "The bartender scrawls his signature on your card.",
            ],
        ),
        ("FORESTERS_ARMS", true) => messages(
            e,
            &[
                "The bartender gives you a glass of Liverbane Ale.",
                "You gulp it down.",
            ],
        ),
        ("JOLLY_BOAR", false) => messages(
            e,
            &["Your head is spinning.", "The bartender signs your card."],
        ),
        ("JOLLY_BOAR", true) => messages(
            e,
            &["You buy a pint of Olde Suspiciouse.", "You gulp it down."],
        ),
        ("KARAMJA_SPIRITS", false) => {
            messages(e, &["Zamo signs your card."])?;
            e.player_dialogue("Mmmmm, dat was luverly...")
        }
        ("KARAMJA_SPIRITS", true) => messages(
            e,
            &[
                "You buy some Ape Bite liqueur.",
                "You swirl it around and swallow it.",
            ],
        ),
        ("RISING_SUNN_INN", false) => {
            messages(e, &["The barmaid giggles.", "The barmaid signs your card."])
        }
        ("RISING_SUNN_INN", true) => {
            e.shake_camera()?;
            messages(
                e,
                &[
                    "You buy a Hand of Death cocktail.",
                    "You drink the cocktail.",
                    "You stumble around the room.",
                ],
            )
        }
        ("RUSTY_ANCHOR_INN", false) => default(e),
        ("RUSTY_ANCHOR_INN", true) => messages(
            e,
            &[
                "You buy a Black Skull Ale...",
                "You drink your Black Skull Ale...",
                "Your vision blurs.",
            ],
        ),
        _ => default(e),
    }
}

/// `BarcrawlType.effect(player)`.
pub fn effect<E: Effects>(e: &mut E, ordinal: usize) -> std::result::Result<(), E::Error> {
    use skill::*;
    match BARS[ordinal].constant {
        "BLUE_MOON" => {
            e.chat("Blearrgh!")?;
            e.hit(1)?;
            add_bonus(e, 1, &[ATTACK, DEFENCE, STRENGTH, SMITHING])
        }
        "BLUEBERRY_BAR" => e.hit(1),
        "DEADMAN_CHEST" => add_bonus(e, 1, &[ATTACK, DEFENCE, HERBLORE, CONSTRUCTION, PRAYER]),
        "DRAGON_INN" => add_bonus(e, 1, &[ATTACK, DEFENCE]),
        "FLYING_HORSE_INN" => {
            // (int) (getLevel(HITPOINTS) * 0.15)
            let level = e.level(HITPOINTS)?;
            e.hit((level as f64 * 0.15) as i32)
        }
        // addBonus(player, Skills.ATTACK, ...): the amount is ATTACK (0),
        // so nothing is lowered; the four skills are DEFENCE, FLETCHING,
        // FIREMAKING and WOODCUTTING.
        "FORESTERS_ARMS" => add_bonus(e, ATTACK, &[DEFENCE, FLETCHING, FIREMAKING, WOODCUTTING]),
        "JOLLY_BOAR" => {
            add_bonus(e, 1, &[ATTACK, DEFENCE, STRENGTH, MINING, CRAFTING, MAGIC])?;
            e.hit(1)?;
            e.player_dialogue("Thanksh very mush...")
        }
        "KARAMJA_SPIRITS" => add_bonus(e, 1, &[ATTACK, DEFENCE]),
        "RISING_SUNN_INN" => {
            add_bonus(e, 1, &[ATTACK, DEFENCE, RANGE, FIREMAKING])?;
            e.hit(1)
        }
        "RUSTY_ANCHOR_INN" => e.chat("Hiccup!"),
        _ => Ok(()),
    }
}

/// `BarcrawlManager.read()`: too drunk once finished, otherwise the card
/// (220) and its completions.
pub fn read<E: Effects>(e: &mut E, manager: &Manager) -> std::result::Result<(), E::Error> {
    if manager.is_finished() {
        return e.message("You are too drunk to be able to read the barcrawl card.");
    }
    e.open_card()?;
    for (child, text) in manager.completions() {
        e.card_string(&text, child)?;
    }
    Ok(())
}

// ------------------------------------------------------------- dialogues

/// The calls the two dialogues make on the player's manager, the bar
/// type's message and the pulse.
pub trait BarcrawlHost: content::Host + pikkupstix_dialogue::Host {
    /// `BarcrawlManager.getInstance(player)`'s manager (a fresh one for a
    /// player its login listener never reached).
    fn barcrawl(&mut self, player: &NodeHandle) -> Result<Manager>;
    /// Writes the player's manager back (dropped for a fresh one).
    fn set_barcrawl(&mut self, player: &NodeHandle, manager: Manager) -> Result<()>;
    /// `type.message(player, start)`.
    fn barcrawl_message(&mut self, player: &NodeHandle, ordinal: usize, start: bool) -> Result<()>;
    /// `player.lock(6)` and `GameWorld.getPulser().submit(new Pulse(6,
    /// player) { message(false); effect(); })`.
    fn barcrawl_drink(&mut self, player: &NodeHandle, ordinal: usize) -> Result<()>;
}

/// The bar type a talk passes to "barcrawl dialogue" (`Arg::Object`).
#[derive(Clone, Copy, Debug)]
pub struct TypeArg(pub usize);

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `BarcrawlDialogue`'s state: `npcId` and `type` (a null type is kept:
/// the first stage that reads it fails).
#[derive(Default)]
pub struct BarcrawlDialogue {
    state: std::sync::Mutex<Option<(i32, Option<usize>)>>,
}

/// `BarcrawlDialogue`, the registered prototype.
pub fn dialogue_prototype<H: BarcrawlHost>() -> Plugin<H> {
    Plugin::prototype(BarcrawlDialogue::default())
}

impl<H: BarcrawlHost> PluginBody<H> for BarcrawlDialogue {
    fn class_name(&self) -> &str {
        "BarcrawlDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        let key: Vec<u16> = DIALOGUE_KEY.encode_utf16().collect();
        Ok(vec![Registry::<H>::dialogue_key(&key)])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BarcrawlDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `(Integer) args[0]`, `(BarcrawlType) args[1]`.
        let npc = match args.first() {
            Some(Arg::Int(id)) => *id,
            Some(Arg::Null) | None => return Err(d::Error::Null),
            Some(_) => return Err(d::Error::Cast),
        };
        let ordinal = match args.get(1) {
            Some(Arg::Object(_, o)) => Some(o.downcast_ref::<TypeArg>().ok_or(d::Error::Cast)?.0),
            // `(BarcrawlType) null` is null.
            Some(Arg::Null) => None,
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        *self.state.lock().unwrap() = Some((npc, ordinal));
        this.player_lines(host, &lines(&["I'm doing Alfred Grimhand's Barcrawl."]))?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let (npc, ordinal) = (*self.state.lock().unwrap()).ok_or(d::Error::Null)?;
        // `type.…` on a null type: a NullPointerException where it is read.
        let bar = || ordinal.map(|o| &BARS[o]).ok_or(d::Error::Null);
        let interpreter = this.interpreter().ok_or(d::Error::Null)?;
        match this.stage() {
            0 => {
                let bar = bar()?;
                interpreter.send_dialogues(host, npc, -1, false, &lines(bar.dialogue[0]))?;
                this.set_stage(if bar.dialogue.len() > 1 { 1 } else { 2 });
            }
            1 => {
                let bar = bar()?;
                interpreter.send_dialogues(host, npc, -1, false, &lines(bar.dialogue[1]))?;
                this.set_stage(2);
            }
            2 => {
                this.end(host)?;
                let (bar, ordinal) = (bar()?, ordinal.unwrap_or_default());
                let p = player_of(this)?;
                // `type.getCoins()`: the constant's Item (unrecorded).
                let coins =
                    content::lumbridge::tutors::Host::constant_item(host, COINS, bar.coins)?;
                if !content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &coins,
                )? {
                    return Ok(true);
                }
                host.barcrawl_message(&p, ordinal, true)?;
                content::Services::container_remove(host, &p, Container::Inventory, &coins)?;
                // `BarcrawlManager.getInstance(player).complete(type.ordinal())`.
                let mut manager = host.barcrawl(&p)?;
                manager.complete(ordinal);
                host.set_barcrawl(&p, manager)?;
                host.barcrawl_drink(&p, ordinal)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `BarbarianGuardDialogue` (384).
pub struct BarbarianGuardDialogue;

/// `BarbarianGuardDialogue`, the prototype BarbarianOutpostCourse defines.
pub fn guard_prototype<H: BarcrawlHost>() -> Plugin<H> {
    Plugin::prototype(BarbarianGuardDialogue)
}

impl<H: BarcrawlHost> PluginBody<H> for BarbarianGuardDialogue {
    fn class_name(&self) -> &str {
        "BarbarianGuardDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![GUARD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BarbarianGuardDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        // The Kotlin open never reads its args: the course opens 384 with
        // none, so the interpreter passes `[384]` and no NPC is set (the
        // first id speaks).
        // Each `BarcrawlManager.getInstance(player)` reads the player's
        // attribute again.
        let p = player_of(this)?;
        if !host.barcrawl(&p)?.started {
            this.npc_lines(host, &lines(&["O, waddya want?"]))?;
        } else if host.barcrawl(&p)?.is_finished() && !host.barcrawl(&p)?.started {
            // Unreachable: the first test answers every not-started player.
            this.npc_lines(host, &lines(&["'Ello friend."]))?;
            this.set_stage(50);
        } else {
            this.npc_lines(host, &lines(&["So, how's the Barcrawl coming along?"]))?;
            this.set_stage(20);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let npc = |host: &mut H, l: &[&str]| this.npc_lines(host, &lines(l)).map(|_| ());
        let say = |host: &mut H, l: &[&str]| this.player_lines(host, &lines(l)).map(|_| ());
        match this.stage() {
            0 => {
                this.options(
                    host,
                    &lines(&["I want to come through this gate.", "I want some money."]),
                )?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    say(host, &["I want to come through this gate."])?;
                    this.set_stage(5);
                }
                2 => {
                    say(host, &["I want some money."])?;
                    this.set_stage(3);
                }
                _ => {}
            },
            3 => {
                npc(host, &["Do I look like a bank to you?"])?;
                this.set_stage(4);
            }
            4 | 13 | 22 | 50 => this.end(host)?,
            5 => {
                if host.barcrawl(&p)?.is_finished() {
                    npc(
                        host,
                        &["You may pass if you like. You are a true", "barbarian now."],
                    )?;
                    this.set_stage(4);
                } else {
                    npc(
                        host,
                        &[
                            "Barbarians only. Are you a barbarian? You don't look",
                            "like one.",
                        ],
                    )?;
                    this.set_stage(6);
                }
            }
            6 => {
                let l = [
                    "Hmm, yep you've got me there.",
                    "Looks can be deceiving, I am in fact a barbarian.",
                ];
                this.options(host, &lines(&l))?;
                this.set_stage(7);
            }
            7 => match button {
                1 => {
                    say(host, &["Hmm, yep you've got me there."])?;
                    this.set_stage(4);
                }
                2 => {
                    say(host, &["Looks can be deceiving, I am in fact a barbarian."])?;
                    this.set_stage(8);
                }
                _ => {}
            },
            8 => {
                npc(
                    host,
                    &[
                        "If you're a barbarian you need to be able to drink like",
                        "one. We barbarians like a good drink.",
                    ],
                )?;
                this.set_stage(9);
            }
            9 => {
                npc(
                    host,
                    &[
                        "I have the perfect challenge for you... the Alfred",
                        "Grimhand Barcrawl! First completed by Alfred",
                        "Grimhand.",
                    ],
                )?;
                this.set_stage(10);
            }
            10 => {
                // getInstance(player).reset(), then getInstance(player)
                // .setStarted(true).
                let mut m = host.barcrawl(&p)?;
                m.reset();
                host.set_barcrawl(&p, m)?;
                let mut m = host.barcrawl(&p)?;
                m.started = true;
                host.set_barcrawl(&p, m)?;
                // player.inventory.add(BARCRAWL_CARD, player)
                let card = content::lumbridge::tutors::Host::constant_item(host, CARD, 1)?;
                if !content::Services::container_add(host, &p, Container::Inventory, &card)? {
                    pikkupstix_dialogue::Host::ground_create_player(host, &p, &card)?;
                }
                let interpreter = this.interpreter().ok_or(d::Error::Null)?;
                interpreter.send_dialogue(
                    host,
                    Some(&lines(&["The guard hands you a Barcrawl card."])),
                )?;
                this.set_stage(11);
            }
            11 => {
                npc(
                    host,
                    &[
                        "Take that card to each of the bards named on it. The",
                        "bartenders will know what it means. We're kinda well",
                        "known.",
                    ],
                )?;
                this.set_stage(12);
            }
            12 => {
                npc(
                    host,
                    &[
                        "They'll give you their strongest drink and sign your",
                        "card. When you've done all that, we'll be happy to let",
                        "you in.",
                    ],
                )?;
                this.set_stage(13);
            }
            20 => {
                // getInstance(player).hasCard(): the inventory, then the bank
                // (a fresh manager's null player is never reached: it is not
                // started).
                host.barcrawl(&p)?;
                let card = content::lumbridge::tutors::Host::constant_item(host, CARD, 1)?;
                let has = content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &card,
                )? || content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Bank,
                    &card,
                )?;
                if !has {
                    say(host, &["I've lost my barcrawl card..."])?;
                    this.set_stage(23);
                } else if host.barcrawl(&p)?.is_finished() {
                    say(
                        host,
                        &["I tink I jusht 'bout done dem all... but I losht count..."],
                    )?;
                    this.set_stage(24);
                } else {
                    say(host, &["I haven't finished it yet."])?;
                    this.set_stage(21);
                }
            }
            21 => {
                npc(host, &["Well come back when you have, you lightweight."])?;
                this.set_stage(22);
            }
            23 => {
                npc(
                    host,
                    &[
                        "What are you like? You're gonna have to start all over",
                        "now.",
                    ],
                )?;
                this.set_stage(10);
            }
            24 => {
                let card = content::lumbridge::tutors::Host::constant_item(host, CARD, 1)?;
                if !content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &card,
                )? {
                    this.end(host)?;
                }
                let mut m = host.barcrawl(&p)?;
                m.started = false;
                host.set_barcrawl(&p, m)?;
                content::Services::container_remove(host, &p, Container::Bank, &card)?;
                content::Services::container_remove(host, &p, Container::Inventory, &card)?;
                let interpreter = this.interpreter().ok_or(d::Error::Null)?;
                interpreter
                    .send_dialogue(host, Some(&lines(&["You give the card to the barbarian."])))?;
                this.set_stage(25);
            }
            25 => {
                npc(
                    host,
                    &[
                        "Yep that seems fine, you can come in now. I never",
                        "learned to read, but you look like you've drunk plenty.",
                    ],
                )?;
                this.set_stage(22);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The dialogue plugin arguments of a barcrawl talk: the NPC id and its
/// type.
pub fn talk_args<H: d::Host>(npc: i32, ordinal: usize) -> Vec<Arg<H>> {
    vec![
        Arg::Int(npc),
        Arg::Object("BarcrawlType", Arc::new(TypeArg(ordinal))),
    ]
}

/// The player entity for `sendDialogues(player, null, text)`.
pub fn player_entity<H: d::Host>(p: &NodeHandle) -> Entity<H> {
    Entity::Player(p.clone())
}
