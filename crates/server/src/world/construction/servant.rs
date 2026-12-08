//! House servants: `Servant`, HouseManager's `checkForAndSpawnServant` and
//! `spawnServant`, HouseServantDialogue (hiring at the guild, talking at
//! home, the bank and sawmill fetches with their return pulses, the wages,
//! greeting, cooking, firing) and HouseServantPlugin (logs used on a servant
//! open the dialogue for the sawmill).
//!
//! A servant's saved fields are the manager's [`Servant`]; the NPC itself,
//! its attributes ("con:lastfetch", "con:lastfetchtype"), pulses, locks and
//! visibility are the [`Servants`] host's. The dialogue's fields between its
//! screens are [`Talk`]. The original's bell-pull (a decoration) has no
//! handler: nothing calls a servant with it. Checked by
//! fixtures/construction-house (cases flagged `servants`).
use super::{
    Error, Result,
    house::Servant,
    rooms::Rooms,
    tables,
    visit::{self, House},
};

/// The servants' NPC ids, HouseServantDialogue.getIds() and
/// HouseServantPlugin's handlers.
pub const SERVANT_IDS: [i32; 5] = [4235, 4237, 4239, 4241, 4243];
/// HouseServantPlugin's items: logs, oak, teak and mahogany logs.
pub const USE_ITEMS: [i32; 4] = [1511, 1521, 6333, 6332];
/// The demon butler, who speaks with another expression.
pub const DEMON_BUTLER: i32 = 4243;
/// Items.COINS_995.
pub const COINS: i32 = 995;
/// SawmillPlankInterface.Plank: the log, the plank and the price.
pub const PLANKS: [(i32, i32, i32); 4] = [
    (1511, 960, 100),
    (1521, 8778, 250),
    (6333, 8780, 500),
    (6332, 8782, 1500),
];
/// The bank fetch menus' items (stage 60, 61 and 62).
const FETCH_60: [i32; 4] = [960, 8778, 8780, 8782];
const FETCH_61: [i32; 4] = [1761, 3420, 2353, 8790];
const FETCH_62: [i32; 3] = [4692, 8786, 8788];
const RICK: usize = 1;
const MAID: usize = 2;
/// DialoguePlugin.options' title.
const TITLE: &str = "Select an Option";

/// A FacialExpression the servant code names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expression {
    HalfGuilty,
    Happy,
}
impl Expression {
    pub fn name(self) -> &'static str {
        match self {
            Self::HalfGuilty => "HALF_GUILTY",
            Self::Happy => "HAPPY",
        }
    }
}

/// Who `interpreter.sendDialogues(entity, ...)` names: the dialogue's `npc`
/// or the manager's servant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker<N> {
    Npc(N),
    Servant,
}

/// The fetch a servant remembers ("con:lastfetchtype").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fetch {
    Bank,
    Sawmill,
}
impl Fetch {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bank => "bank",
            Self::Sawmill => "sawmill",
        }
    }
}

/// A servant's return pulse (`HouseServantDialogue$1` and `$2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Return {
    /// sawmillRun's pulse, with the logs' id.
    Sawmill(i32),
    /// bankFetch's pulse, with the item's id.
    Bank(i32),
}

/// The servant calls beyond the room dialogues.
pub trait Servants: Rooms {
    /// An NPC as the dialogue holds it.
    type Npc: Clone;
    /// `npc.getId()`.
    fn npc_id(&mut self, npc: &Self::Npc) -> Result<i32>;
    /// `getIronmanManager().checkRestriction(IronmanMode.ULTIMATE)`.
    fn ultimate_restricted(&mut self, player: &Self::P) -> Result<bool>;
    /// `interpreter.sendDialogues(entity, expression, lines...)`.
    fn npc_says(
        &mut self,
        player: &Self::P,
        house: &House,
        speaker: Speaker<Self::Npc>,
        expression: Option<Expression>,
        lines: &[&str],
    ) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogues(npcId, expression,
    /// lines...)` (the greeting).
    fn npc_id_says(
        &mut self,
        player: &Self::P,
        id: i32,
        expression: Option<Expression>,
        lines: &[&str],
    ) -> Result<()>;
    /// DialoguePlugin.player(lines...).
    fn player_says(&mut self, player: &Self::P, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogue(lines...)`.
    fn plain_dialogue(&mut self, player: &Self::P, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin.end(): the interpreter closes the open dialogue.
    fn end_dialogue(&mut self, player: &Self::P) -> Result<()>;
    /// `getAppearance().isMale()`.
    fn is_male(&mut self, player: &Self::P) -> Result<bool>;
    /// `getInventory().freeSlots()`.
    fn free_slots(&mut self, player: &Self::P) -> Result<i32>;
    /// `getInventory().getAmount(id)`.
    fn amount(&mut self, player: &Self::P, id: i32) -> Result<i32>;
    /// `getInventory().add(new Item(id, amount))`.
    fn add(&mut self, player: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `getBank().containsItem(item)`, `getAmount(id)`, `remove(item)`.
    fn bank_amount(&mut self, player: &Self::P, id: i32) -> Result<i32>;
    fn bank_remove(&mut self, player: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `Item.getName()`.
    fn servant_item_name(&mut self, id: i32) -> Result<String>;
    /// `new Servant(type)`: the NPC object (not in the world until init).
    fn new_servant(&mut self, house: &House, kind: usize) -> Result<()>;
    /// The servant's attributes "con:lastfetch" (an item id) and
    /// "con:lastfetchtype".
    fn last_fetch(&mut self, house: &House) -> Result<Option<(i32, Fetch)>>;
    fn set_last_fetch(&mut self, house: &House, item: i32, fetch: Fetch) -> Result<()>;
    /// `npc.getPulseManager().run(new MovementPulse(npc, player,
    /// Pathfinder.SMART) { pulse() false }, STANDARD)` on the servant.
    fn servant_follow(&mut self, house: &House, player: &Self::P) -> Result<()>;
    /// `getPulseManager().isMovingPulse()` and `clear(PulseType.STANDARD)`.
    fn servant_moving(&mut self, house: &House) -> Result<bool>;
    fn servant_stop(&mut self, house: &House) -> Result<()>;
    fn servant_invisible(&mut self, house: &House, invisible: bool) -> Result<()>;
    /// `getLocks().lockMovement(ticks)` and `unlockMovement()`.
    fn servant_lock_movement(&mut self, house: &House, ticks: i32) -> Result<()>;
    fn servant_unlock_movement(&mut self, house: &House) -> Result<()>;
    /// `clear()` then `setLocation(new Location(0, 0))`.
    fn servant_dismiss(&mut self, house: &House) -> Result<()>;
    /// spawnServant: `setLocation(location)`, `setWalkRadius(radius)`,
    /// `setWalks(true)`, `init()`.
    fn servant_spawn(
        &mut self,
        house: &House,
        location: Option<crate::world::doors::Location>,
        radius: i32,
    ) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(delay) {...})`.
    fn submit_return(
        &mut self,
        player: &Self::P,
        house: &House,
        delay: i32,
        pulse: Return,
    ) -> Result<()>;
    /// `interpreter.open(servant.getId(), servant)`.
    fn open_servant(&mut self, player: &Self::P, house: &House) -> Result<()>;
}

/// `player.getHouseManager().getHouseRegion() !=
/// player.getLocation().getRegion()`: the region of the player's location
/// (RegionManager.forId) is the house region only when its id is.
fn outside_own_house<S: Servants>(host: &mut S, player: &S::P) -> Result<bool> {
    let own = host.own_house(player)?;
    let Some(region) = own.regions().house else {
        return Ok(true);
    };
    let [x, y, _] = host.location(player)?.ok_or(Error::Null)?.coordinates();
    Ok(region.read().id() != (x >> 6) << 8 | (y >> 6))
}

/// `servant.getId() == 4243 ? HALF_GUILTY : null`.
fn expression(id: i32, face: Expression) -> Option<Expression> {
    (id == DEMON_BUTLER).then_some(face)
}

fn servant_of(house: &House) -> Result<Servant> {
    house.manager.read().servant.clone().ok_or(Error::Null)
}
fn kind_of(s: &Servant) -> &'static super::types::ServantType {
    &tables::SERVANTS[s.kind]
}
fn set_servant(house: &House, f: impl FnOnce(&mut Servant)) -> Result<()> {
    let mut m = house.manager.write();
    f(m.servant.as_mut().ok_or(Error::Null)?);
    Ok(())
}
/// `servant.getItem()`'s amount (`getItem()` is never null after `open`).
fn item_amount(s: &Servant) -> Result<i32> {
    s.item.map(|(_, a)| a).ok_or(Error::Null)
}
/// `ServantType.forId(id)`.
fn kind_for(id: i32) -> Option<usize> {
    tables::SERVANTS.iter().position(|s| s.npc_id == id)
}
/// `(int) (timer / 0.6)`.
fn return_delay(timer: i32) -> i32 {
    (timer as f64 / 0.6) as i32
}

/// `servant says(...)`: the manager's servant speaking.
fn servant_says<S: Servants>(
    host: &mut S,
    player: &S::P,
    house: &House,
    lines: &[&str],
) -> Result<()> {
    let id = kind_of(&servant_of(house)?).npc_id;
    host.npc_says(
        player,
        house,
        Speaker::Servant,
        expression(id, Expression::HalfGuilty),
        lines,
    )
}

/// checkForAndSpawnServant's pulse: spawnServant, then the greeting.
pub fn spawn<S: Servants>(host: &mut S, player: &S::P, house: &House) -> Result<()> {
    let location = visit::enter_location(host, house)?;
    let radius = house.manager.read().room_amount() * 2;
    host.servant_spawn(house, location, radius)?;
    let s = servant_of(house)?;
    if s.greet {
        let id = kind_of(&s).npc_id;
        host.npc_id_says(player, id, expression(id, Expression::Happy), &["Welcome."])?;
    }
    Ok(())
}

/// HouseServantPlugin.handle: logs used on a servant.
pub fn use_with<S: Servants>(
    host: &mut S,
    npc: Option<&S::Npc>,
    item: Option<i32>,
    open: impl FnOnce(&mut S, i32, &S::Npc, i32) -> Result<()>,
) -> Result<bool> {
    let (Some(npc), Some(item)) = (npc, item) else {
        return Ok(true);
    };
    let id = host.npc_id(npc)?;
    open(host, id, npc, item)?;
    Ok(true)
}

/// HouseServantDialogue's fields between screens.
#[derive(Clone, Debug)]
pub struct Talk<N> {
    pub npc: N,
    pub stage: i32,
    pub sawmill: bool,
    /// The logs HouseServantPlugin passed.
    pub logs: Option<(i32, i32)>,
}

impl<N: Clone> Talk<N> {
    /// `open(args)`: `npc = args[0]`; from the use-with handler, `sawmill =
    /// args[1]` and `logs = args[2]`. Always answers true.
    pub fn open<S: Servants<Npc = N>>(
        host: &mut S,
        player: &S::P,
        npc: N,
        used: Option<(bool, Option<(i32, i32)>)>,
    ) -> Result<Self> {
        let mut talk = Talk {
            npc: npc.clone(),
            stage: 0,
            sawmill: false,
            logs: None,
        };
        let house = host.own_house(player)?;
        let in_house = visit::is_in_house(host, &house, player)?;
        if let Some((sawmill, logs)) = used {
            talk.sawmill = sawmill;
            talk.logs = logs;
        }
        if host.ultimate_restricted(player)? {
            host.message(player, "Ultimate Ironmen cannot hire butlers.")?;
            return Ok(talk);
        }
        let id = host.npc_id(&npc)?;
        let face = expression(id, Expression::HalfGuilty);
        if !house.manager.read().has_house() && in_house {
            host.npc_says(
                player,
                &house,
                Speaker::Npc(npc.clone()),
                face,
                &[
                    "You don't have a house that I can work in.",
                    "I'll be waiting here if you decide to buy a house.",
                ],
            )?;
            talk.stage = 100;
            return Ok(talk);
        }
        let servant = house.manager.read().servant.clone();
        let Some(servant) = servant else {
            let kind = &tables::SERVANTS[kind_for(id).ok_or(Error::Null)?];
            if host.level(player, super::CONSTRUCTION)? >= kind.level {
                let offer = format!("want a good cook for {} coins?", kind.cost);
                host.npc_says(
                    player,
                    &house,
                    Speaker::Npc(npc.clone()),
                    face,
                    &[
                        "You're not aristocracy, but I suppose you'd do. Do you",
                        &offer,
                    ],
                )?;
                talk.stage = 0;
                return Ok(talk);
            }
            let need = format!(
                "You need a Construction level of {} and you must not",
                kind.level
            );
            host.npc_says(
                player,
                &house,
                Speaker::Npc(npc.clone()),
                face,
                &[
                    &need,
                    "currently have another person working for you",
                    "in order to hire me.",
                ],
            )?;
            talk.stage = 100;
            return Ok(talk);
        };
        if servant.item.is_none() {
            set_servant(&house, |s| s.item = Some((0, 0)))?;
        }
        let servant_id = kind_of(&servant).npc_id;
        if in_house {
            host.servant_follow(&house, player)?;
            if talk.sawmill {
                servant_says(
                    host,
                    player,
                    &house,
                    &[
                        "Very well, I will take these logs to the mill and",
                        "have them converted into planks.",
                    ],
                )?;
                talk.stage = 110;
                return Ok(talk);
            }
            let held = item_amount(&servant_of(&house)?)?;
            if held > 0 {
                if host.free_slots(player)? < 1 {
                    let wait = format!("with these {held} items until you are ready.");
                    servant_says(
                        host,
                        player,
                        &house,
                        &[
                            "I have returned with what you asked me to",
                            "retrieve. As I see your inventory is full, I shall wait",
                            &wait,
                        ],
                    )?;
                    talk.stage = 100;
                    return Ok(talk);
                }
                servant_says(
                    host,
                    player,
                    &house,
                    &["I have returned with what you asked me to", "retrieve."],
                )?;
                talk.stage = 150;
                return Ok(talk);
            }
            let title = if host.is_male(player)? {
                "sir"
            } else {
                "ma'am"
            };
            let first = format!("Yes, {title}?");
            let uses = format!(
                "You have {} uses of my services remaining.",
                8 - servant_of(&house)?.uses
            );
            servant_says(host, player, &house, &[&first, &uses])?;
            talk.stage = 50;
        } else if id != servant_id {
            host.npc_says(
                player,
                &house,
                Speaker::Npc(npc.clone()),
                face,
                &[
                    "You already have someone working for you.",
                    "Fire them first before hiring me.",
                ],
            )?;
            talk.stage = 100;
        }
        Ok(talk)
    }

    /// `handle(interfaceId, buttonId)`; always answers true.
    pub fn handle<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        button: i32,
    ) -> Result<()> {
        let house = host.own_house(player)?;
        let npc_id = host.npc_id(&self.npc)?;
        let face = expression(npc_id, Expression::HalfGuilty);
        let hire_kind = kind_for(npc_id);
        match self.stage {
            0 => {
                host.send_options(
                    player,
                    TITLE,
                    &[
                        "What can you do?",
                        "Tell me about your previous jobs.",
                        "You're hired!",
                    ],
                )?;
                self.stage += 1;
            }
            1 => {
                if button == 3 {
                    host.player_says(player, &["You're hired!"])?;
                    self.stage = 2;
                }
            }
            2 => {
                let title = if host.is_male(player)? {
                    "sir"
                } else {
                    "ma'am"
                };
                let line = format!("Alright, {title}. I can start work immediately.");
                host.npc_says(
                    player,
                    &house,
                    Speaker::Npc(self.npc.clone()),
                    face,
                    &[&line],
                )?;
                self.stage += 1;
            }
            3 => {
                if let Some(kind) = hire_kind {
                    let cost = tables::SERVANTS[kind].cost;
                    if host.amount(player, COINS)? >= cost && host.remove(player, COINS, cost)? {
                        host.new_servant(&house, kind)?;
                        house.manager.write().servant = Some(Servant {
                            kind,
                            uses: 0,
                            item: None,
                            greet: false,
                        });
                        host.plain_dialogue(player, &["The servant heads to your house."])?;
                        self.stage = 100;
                        return Ok(());
                    }
                }
                host.plain_dialogue(
                    player,
                    &["You don't have enough money to pay the servant's hiring fee."],
                )?;
                self.stage = 100;
            }
            50 => {
                host.send_options(
                    player,
                    TITLE,
                    &[
                        "Go to the bank/sawmill...",
                        "Misc...",
                        "Stop following me.",
                        "You're fired!",
                    ],
                )?;
                self.stage += 1;
            }
            51 => {
                let servant = servant_of(&house)?;
                let kind = kind_of(&servant);
                match button {
                    1 => {
                        let last = host.last_fetch(&house)?;
                        let first = match last {
                            None => "Repeat last fetch task".to_owned(),
                            Some((item, fetch)) => format!(
                                "Fetch another {} x {} ({})",
                                kind.capacity,
                                host.servant_item_name(item)?.to_lowercase(),
                                fetch.name()
                            ),
                        };
                        let pay = format!("Pay wages ({}/8 uses)", servant.uses);
                        host.send_options(
                            player,
                            TITLE,
                            &[&first, "Go to the bank", "Go to the sawmill", &pay],
                        )?;
                        self.stage += 1;
                    }
                    2 => {
                        host.send_options(player, TITLE, &["Greet guests", "Cook me something"])?;
                        self.stage = 56;
                    }
                    3 => {
                        host.player_says(player, &["Stop following me."])?;
                        if host.servant_moving(&house)? {
                            host.servant_stop(&house)?;
                        }
                        self.stage = 100;
                    }
                    4 => {
                        host.player_says(player, &["You're fired!"])?;
                        self.stage = 75;
                    }
                    _ => {}
                }
            }
            52 => self.fetch_menu(host, player, &house, hire_kind, button)?,
            56 => {
                match button {
                    1 => {
                        set_servant(&house, |s| s.greet = !s.greet)?;
                        let greet = servant_of(&house)?.greet;
                        let line = format!(
                            "Please {} all new guests upon arrival.",
                            if greet { "greet" } else { "do not greet" }
                        );
                        host.player_says(player, &[&line])?;
                        self.stage += 1;
                    }
                    2 => {
                        // `type` is ServantType.forId(npc.getId()) here;
                        // `type.getFood() == null` never holds (a varargs array).
                        let food = tables::SERVANTS[hire_kind.ok_or(Error::Null)?].food;
                        if food.len() > 1 {
                            let (a, b) = (
                                host.servant_item_name(food[0].0)?,
                                host.servant_item_name(food[1].0)?,
                            );
                            host.send_options(player, TITLE, &[&a, &b, "Nevermind."])?;
                            self.stage = 58;
                        } else {
                            let a = host.servant_item_name(food.first().ok_or(Error::Index)?.0)?;
                            host.send_options(player, TITLE, &[&a, "Nevermind."])?;
                            self.stage = 59;
                        }
                    }
                    _ => {}
                }
            }
            57 => {
                servant_says(host, player, &house, &["Whatever you command."])?;
                self.stage = 50;
            }
            58 | 59 => self.cook(host, player, &house, hire_kind, button)?,
            60 => {
                if button == 5 {
                    host.send_options(
                        player,
                        TITLE,
                        &[
                            "Soft clay",
                            "Limestone bricks",
                            "Steel bars",
                            "Cloth",
                            "More options",
                        ],
                    )?;
                    self.stage += 1;
                } else if (1..=4).contains(&button) {
                    self.bank_fetch(host, player, &house, FETCH_60[button as usize - 1])?;
                    if button <= 2 {
                        self.stage = 100;
                    }
                }
            }
            61 => {
                if button == 5 {
                    host.send_options(
                        player,
                        TITLE,
                        &["Gold leaves", "Marble blocks", "Magic stones"],
                    )?;
                    self.stage += 1;
                } else if (1..=4).contains(&button) {
                    self.bank_fetch(host, player, &house, FETCH_61[button as usize - 1])?;
                }
            }
            62 => {
                if (1..=3).contains(&button) {
                    self.bank_fetch(host, player, &house, FETCH_62[button as usize - 1])?;
                }
            }
            75 => {
                servant_says(
                    host,
                    player,
                    &house,
                    &[
                        "Very well. I will return to the Guild of the Servants",
                        "in Ardougne if you wish to re-hire me.",
                    ],
                )?;
                self.stage += 1;
            }
            76 => {
                host.end_dialogue(player)?;
                dismiss(host, &house)?;
            }
            100 => host.end_dialogue(player)?,
            110 => {
                host.end_dialogue(player)?;
                let logs = self.logs;
                self.sawmill_run(host, player, &house, logs)?;
            }
            150 => self.hand_over(host, player, &house)?,
            _ => {}
        }
        Ok(())
    }

    /// Stage 52: the fetch menu.
    fn fetch_menu<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        house: &House,
        npc_kind: Option<usize>,
        button: i32,
    ) -> Result<()> {
        // `type` is ServantType.forId(npc.getId()) here, not the servant's.
        let servant = servant_of(house)?;
        match button {
            1 => match host.last_fetch(house)? {
                None => {
                    servant_says(
                        host,
                        player,
                        house,
                        &[
                            "I haven't recently fetched anything from the bank or",
                            "sawmill for you.",
                        ],
                    )?;
                    self.stage = 50;
                }
                Some((item, Fetch::Bank)) => self.bank_fetch(host, player, house, item)?,
                Some((item, Fetch::Sawmill)) => {
                    host.end_dialogue(player)?;
                    self.sawmill_run(host, player, house, Some((item, 1)))?;
                }
            },
            2 => {
                host.send_options(
                    player,
                    TITLE,
                    &[
                        "Planks",
                        "Oak planks",
                        "Teak planks",
                        "Mahogany planks",
                        "More options",
                    ],
                )?;
                self.stage = 60;
            }
            3 => {
                let kind = npc_kind.ok_or(Error::Null)?;
                if kind == MAID || kind == RICK {
                    servant_says(
                        host,
                        player,
                        house,
                        &["I am unable to travel to the sawmill for you."],
                    )?;
                } else {
                    servant_says(
                        host,
                        player,
                        house,
                        &[
                            "Hand the logs to me and I will take them to the",
                            "sawmill for you.",
                        ],
                    )?;
                }
                self.stage = 100;
            }
            4 => {
                self.stage = 100;
                if servant.uses < 1 {
                    servant_says(
                        host,
                        player,
                        house,
                        &[
                            "You have no need to pay me yet, I haven't performed",
                            "any of my services for you.",
                        ],
                    )?;
                    return Ok(());
                }
                let cost = tables::SERVANTS[npc_kind.ok_or(Error::Null)?].cost;
                if !host.contains(player, COINS, cost)? {
                    let require =
                        format!("money to pay me. I require {cost} coins every eight uses");
                    servant_says(
                        host,
                        player,
                        house,
                        &[
                            "Thanks for the kind gesture, but you don't have enough",
                            &require,
                            "of my services.",
                        ],
                    )?;
                    return Ok(());
                }
                if host.remove(player, COINS, cost)? {
                    servant_says(host, player, house, &["Thank you very much."])?;
                    set_servant(house, |s| s.uses = 0)?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Stages 58 and 59: the food.
    fn cook<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        house: &House,
        npc_kind: Option<usize>,
        button: i32,
    ) -> Result<()> {
        let two = self.stage == 58;
        if host.free_slots(player)? < 1 {
            let lines: [&str; 2] = if two {
                [
                    "I would love to share my fine cooking with you,",
                    "but your hands are currently full.",
                ]
            } else {
                [
                    "I would love to share my fine cooking with",
                    "you, but you have no space to take anything.",
                ]
            };
            servant_says(host, player, house, &lines)?;
            self.stage = if two { 100 } else { 50 };
            return Ok(());
        }
        if !self.prereqs(host, player, house, false)? {
            host.end_dialogue(player)?;
            return Ok(());
        }
        let after = if two { 50 } else { 100 };
        let nevermind = if two { 3 } else { 2 };
        if button == nevermind {
            host.player_says(player, &["Nevermind."])?;
            self.stage = 100;
            return Ok(());
        }
        if button == 1 || (two && button == 2) {
            let kind = &tables::SERVANTS[npc_kind.ok_or(Error::Null)?];
            let (id, amount) = *kind.food.get(button as usize - 1).ok_or(Error::Index)?;
            host.add(player, id, amount)?;
            self.stage = after;
        }
        set_servant(house, |s| s.uses += 1)?;
        servant_says(
            host,
            player,
            house,
            &["Luckily for you, I already have some made. Here you", "go."],
        )?;
        self.stage = after;
        Ok(())
    }

    /// Stage 150: the fetched items handed over.
    fn hand_over<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        house: &House,
    ) -> Result<()> {
        let servant = servant_of(house)?;
        let Some((id, amount)) = servant.item else {
            host.end_dialogue(player)?;
            return Ok(());
        };
        let mut left = amount;
        if left < 1 {
            servant_says(host, player, house, &["I don't have any items left."])?;
            self.stage = 100;
            return Ok(());
        }
        let mut flag = false;
        let free = host.free_slots(player)?;
        if left > free {
            left = free;
            flag = true;
        }
        set_servant(house, |s| s.item = Some((id, amount - left)))?;
        host.add(player, id, left)?;
        if flag {
            let still = format!(
                "I still have {} left for you to take from me.",
                amount - left
            );
            servant_says(host, player, house, &[&still])?;
            self.stage = 100;
        } else {
            host.end_dialogue(player)?;
        }
        Ok(())
    }

    /// `prereqs(player, item, sawmill)`.
    fn prereqs<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        house: &House,
        sawmill: bool,
    ) -> Result<bool> {
        if !sawmill && host.free_slots(player)? < 1 {
            servant_says(
                host,
                player,
                house,
                &["You don't have any space in your inventory."],
            )?;
            self.stage = 100;
            return Ok(false);
        }
        let servant = servant_of(house)?;
        if servant.uses >= 8 {
            host.message(
                player,
                "<col=CC0000>The servant has left your service due to a lack of payment.</col>",
            )?;
            dismiss(host, house)?;
            host.end_dialogue(player)?;
            return Ok(false);
        }
        if item_amount(&servant)? > 0 {
            servant_says(
                host,
                player,
                house,
                &[
                    "You can't send me off again, I'm still holding some of",
                    "your previous items.",
                ],
            )?;
            return Ok(false);
        }
        Ok(true)
    }

    /// `sawmillRun(player, item)`.
    fn sawmill_run<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        house: &House,
        item: Option<(i32, i32)>,
    ) -> Result<()> {
        let servant = servant_of(house)?;
        let Some((log, _)) = item else {
            return Ok(());
        };
        if !self.prereqs(host, player, house, true)? {
            return Ok(());
        }
        let kind = kind_of(&servant);
        if servant.kind == MAID || servant.kind == RICK {
            servant_says(
                host,
                player,
                house,
                &["I am unable to take planks to the sawmill."],
            )?;
            return Ok(());
        }
        let mut amount = host.amount(player, log)?;
        if amount < 1 {
            servant_says(
                host,
                player,
                house,
                &["You don't have any more of that type of log."],
            )?;
            return Ok(());
        }
        let Some(&(_, plank, price)) = PLANKS.iter().find(|(l, ..)| *l == log) else {
            return Ok(());
        };
        if amount > kind.capacity {
            amount = kind.capacity;
        }
        if !host.contains(player, COINS, price * amount)? {
            let hold = format!(
                "I can hold {} logs and each of this type of log",
                kind.capacity
            );
            let cost = format!("costs {price} coins each to convert into plank form.");
            servant_says(
                host,
                player,
                house,
                &[
                    "You don't have enough coins for me to do that.",
                    &hold,
                    &cost,
                ],
            )?;
            return Ok(());
        }
        host.end_dialogue(player)?;
        if host.remove(player, log, amount)? && host.remove(player, COINS, amount * price)? {
            set_servant(house, |s| s.item = Some((plank, amount)))?;
            host.servant_invisible(house, true)?;
            host.servant_lock_movement(house, 100)?;
            host.submit_return(
                player,
                house,
                return_delay(kind.timer),
                Return::Sawmill(log),
            )?;
        }
        Ok(())
    }

    /// `bankFetch(player, item)`.
    fn bank_fetch<S: Servants<Npc = N>>(
        &mut self,
        host: &mut S,
        player: &S::P,
        house: &House,
        item: i32,
    ) -> Result<()> {
        let servant = servant_of(house)?;
        if !self.prereqs(host, player, house, false)? {
            return Ok(());
        }
        if host.bank_amount(player, item)? < 1 {
            servant_says(
                host,
                player,
                house,
                &["You don't seem to have any of those in the bank."],
            )?;
            self.stage = 100;
            return Ok(());
        }
        host.end_dialogue(player)?;
        host.servant_invisible(house, true)?;
        host.servant_lock_movement(house, 100)?;
        let delay = return_delay(kind_of(&servant).timer);
        host.submit_return(player, house, delay, Return::Bank(item))
    }
}

/// Firing (stage 76) and leaving unpaid (prereqs): the held item emptied,
/// the uses reset, the NPC cleared and moved to (0, 0), the manager's
/// servant gone.
fn dismiss<S: Servants>(host: &mut S, house: &House) -> Result<()> {
    let mut held = servant_of(house)?;
    held.item.as_mut().ok_or(Error::Null)?.1 = 0;
    held.uses = 0;
    set_servant(house, |s| *s = held)?;
    host.servant_dismiss(house)?;
    house.manager.write().servant = None;
    Ok(())
}

/// A return pulse's body (`HouseServantDialogue$1`, `$2`); answers true (the
/// pulse ends).
pub fn returned<S: Servants>(
    host: &mut S,
    player: &S::P,
    house: &House,
    pulse: Return,
) -> Result<bool> {
    match pulse {
        Return::Sawmill(log) => {
            host.servant_invisible(house, false)?;
            host.servant_unlock_movement(house)?;
            host.set_last_fetch(house, log, Fetch::Sawmill)?;
            host.open_servant(player, house)?;
        }
        Return::Bank(item) => {
            if outside_own_house(host, player)? {
                return Ok(true);
            }
            let mut amount = host.bank_amount(player, item)?;
            if amount < 1 {
                return Ok(true);
            }
            let capacity = kind_of(&servant_of(house)?).capacity;
            if amount > capacity {
                amount = capacity;
            }
            host.servant_invisible(house, false)?;
            host.servant_unlock_movement(house)?;
            if host.bank_remove(player, item, amount)? {
                set_servant(house, |s| s.item = Some((item, amount)))?;
                host.open_servant(player, house)?;
            }
            host.set_last_fetch(house, item, Fetch::Bank)?;
            set_servant(house, |s| s.uses += 1)?;
            host.servant_follow(house, player)?;
        }
    }
    Ok(true)
}
