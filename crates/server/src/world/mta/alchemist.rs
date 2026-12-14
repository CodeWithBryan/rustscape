//! `impl/AlchemistZone`: the Alchemists' Playground (its zone, the
//! cupboards and their per-player session, the coin chute, the price
//! shuffle pulse).
use super::{Cont, Error, Host, MAGIC, Result, Room, Type, WorldPulse, increment_points};

pub const CLASS: &str = "content.minigame.mta.impl.AlchemistZone";
pub const NAME: &str = "Alchemists' Playground";
/// `COINS`: the playground's own coins.
pub const COINS: i32 = 8890;
/// The zone's items (cleaned on leave).
pub const ITEMS: [i32; 6] = [8890, 6893, 6894, 6895, 6896, 6897];
/// `configure`'s borders: x1, y1, x2, y2, plane.
pub const BORDERS: [i32; 5] = [3341, 9618, 3393, 9654, 2];
/// The coin collector, the guardian (and where to find it).
pub const COLLECTOR: i32 = 10734;
pub const GUARDIAN: i32 = 3099;
pub const GUARDIAN_AT: super::Loc = [3363, 9627, 2];
/// The pulse's delay (15 in dev mode).
pub const PULSE_DELAY: i32 = 53;
pub const DEV_PULSE_DELAY: i32 = 15;
/// The interface the room's prices and free item are on.
pub const INTERFACE: i32 = 194;
/// The cupboards' closed ids, in `getItem`'s order (each opens to id + 1).
pub const CUPBOARDS: [i32; 8] = [10797, 10795, 10793, 10791, 10789, 10787, 10785, 10783];
/// The attributes.
pub const SESSION: &str = "alchemist-session";
pub const EARN: &str = "alch-earn";

/// `AlchemistItem`, in ordinal order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    LeatherBoots,
    AdamantKiteshield,
    AdamantHelm,
    Emerald,
    RuneLongsword,
}
impl Item {
    pub const ALL: [Item; 5] = [
        Item::LeatherBoots,
        Item::AdamantKiteshield,
        Item::AdamantHelm,
        Item::Emerald,
        Item::RuneLongsword,
    ];
    pub fn id(self) -> i32 {
        6893 + self as i32
    }
    pub fn ordinal(self) -> usize {
        self as usize
    }
    /// `getChild()`.
    pub fn child(self) -> i32 {
        14 + self as i32
    }
    /// `forItem(id)`.
    pub fn for_item(id: i32) -> Option<Item> {
        Self::ALL.into_iter().find(|i| i.id() == id)
    }
}

/// The room's statics.
#[derive(Clone, Debug)]
pub struct Statics<P, N> {
    pub players: Vec<P>,
    pub guardian: Option<N>,
    /// `freeConvert`.
    pub free: Option<Item>,
    /// Each AlchemistItem's `cost`.
    pub costs: [i32; 5],
    /// The players' sessions: their `indexer`.
    pub sessions: Vec<(P, i32)>,
}
impl<P, N> Default for Statics<P, N> {
    fn default() -> Self {
        Self {
            players: Vec::new(),
            guardian: None,
            free: None,
            costs: [0; 5],
            sessions: Vec::new(),
        }
    }
}

fn st<H: Host>(h: &mut H) -> &mut Statics<H::P, H::N> {
    &mut h.statics().alchemist
}

/// `configure()`: prices shuffled, the pulse stopped, the borders.
pub fn configure<H: Host>(h: &mut H) -> Result<()> {
    shuffle_prices(h)?;
    h.pulse_stop(WorldPulse::Alchemist)?;
    h.register_borders(Room::Alchemist, BORDERS, false)
}

/// `shufflePrices()`: `Collections.shuffle` of {1, 5, 8, 10, 15, 20, 30},
/// the first five as the items' costs.
pub fn shuffle_prices<H: Host>(h: &mut H) -> Result<()> {
    st(h).costs = shuffled_costs(|bound| h.shuffle_draw(bound))?;
    Ok(())
}

/// The costs `shufflePrices` draws, each `Collections.shuffle` draw
/// answered by `draw(bound)`.
pub fn shuffled_costs(mut draw: impl FnMut(i32) -> Result<i32>) -> Result<[i32; 5]> {
    let mut list = [1, 5, 8, 10, 15, 20, 30];
    for i in (2..=list.len()).rev() {
        let other = draw(i as i32)? as usize;
        list.swap(i - 1, other);
    }
    let mut costs = [0; 5];
    costs.copy_from_slice(&list[..5]);
    Ok(costs)
}

/// The pulse's `pulse()`.
pub fn pulse<H: Host>(h: &mut H) -> Result<bool> {
    if st(h).players.is_empty() {
        return Ok(true);
    }
    shuffle_prices(h)?;
    let mut chat = "The costs are changing!".to_string();
    if st(h).free.is_none() && h.random(3)? < 3 {
        let pick = Item::ALL[h.random(5)? as usize];
        st(h).free = Some(pick);
        let name = h.item_name(pick.id())?.to_lowercase();
        let verb = if pick == Item::LeatherBoots {
            "are"
        } else {
            "is"
        };
        chat = format!("The {name} {verb} free to convert!");
    } else if st(h).free.is_some() {
        st(h).free = None;
    }
    let guardian = st(h).guardian.clone().ok_or(Error::Null)?;
    h.npc_chat(&guardian, &chat)?;
    let players = st(h).players.clone();
    for p in players {
        if !h.is_active(&p)? {
            continue;
        }
        let mut indexer = get_session(h, &p)?;
        indexer = shuffle(indexer);
        set_indexer(h, &p, indexer);
        update_interface(h, &p)?;
    }
    Ok(false)
}

/// `AlchemistSession.shuffleObjects()`.
fn shuffle(indexer: i32) -> i32 {
    let next = indexer + 1;
    if next > 7 { 0 } else { next }
}

fn set_indexer<H: Host>(h: &mut H, p: &H::P, indexer: i32) {
    let sessions = &mut st(h).sessions;
    match sessions.iter_mut().find(|(q, _)| q == p) {
        Some(s) => s.1 = indexer,
        None => sessions.push((p.clone(), indexer)),
    }
}

/// `setSession(player)`: a new session (its constructor shuffles once).
pub fn set_session<H: Host>(h: &mut H, p: &H::P) -> Result<i32> {
    let indexer = shuffle(0);
    h.set_alch_session(p, indexer)?;
    set_indexer(h, p, indexer);
    Ok(indexer)
}

/// `getSession(player)`: its indexer.
pub fn get_session<H: Host>(h: &mut H, p: &H::P) -> Result<i32> {
    if h.alch_session(p)? {
        if let Some((_, i)) = st(h).sessions.iter().find(|(q, _)| q == p) {
            return Ok(*i);
        }
        return Err(Error::Binding(
            "a session attribute without its session".into(),
        ));
    }
    set_session(h, p)
}

/// `AlchemistSession.getItem(id)`.
pub fn session_item(indexer: i32, id: i32) -> Option<Item> {
    let index = CUPBOARDS
        .iter()
        .position(|&c| c == id || c + 1 == id)
        .unwrap_or(0) as i32;
    let mut alch = indexer + index;
    if indexer != 0 {
        if indexer >= 4 && index < 4 {
            if indexer == 4 && indexer - index < 4 {
                return None;
            }
            if indexer == 4 {
                return Some(Item::LeatherBoots);
            }
            return match (indexer, index) {
                (6, 0) => Some(Item::AdamantHelm),
                (6, 1) => Some(Item::AdamantKiteshield),
                (6, 2) => Some(Item::LeatherBoots),
                (7, 0) => Some(Item::Emerald),
                (7, 1) => Some(Item::AdamantHelm),
                (7, 2) => Some(Item::AdamantKiteshield),
                (7, 3) => Some(Item::LeatherBoots),
                (5, 0) => Some(Item::AdamantKiteshield),
                (5, 1) => Some(Item::LeatherBoots),
                _ => None,
            };
        }
        alch -= indexer + indexer;
    }
    let last = Item::ALL.len() as i32 - 1;
    let i = last - alch;
    if i > last || i < 0 {
        return None;
    }
    Some(Item::ALL[i as usize])
}

/// `updateInterface(player)`.
pub fn update_interface<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    for i in Item::ALL {
        let free = st(h).free;
        let hidden = match free {
            None => true,
            Some(f) => f != i,
        };
        h.send_interface_config(p, INTERFACE, i.child(), hidden)?;
        let cost = st(h).costs[i.ordinal()];
        h.send_string(p, &cost.to_string(), INTERFACE, 9 + i.ordinal() as i32)?;
    }
    Ok(())
}

/// `enter(entity)` for a player (then MTAZone's).
pub fn enter<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    if st(h).guardian.is_none() {
        let g = h.find_npc(GUARDIAN_AT, GUARDIAN, 20)?;
        st(h).guardian = g;
    }
    if !st(h).players.contains(p) {
        st(h).players.push(p.clone());
        if !h.pulse_running(WorldPulse::Alchemist)? {
            h.pulse_start(WorldPulse::Alchemist)?;
        }
        h.remove_attr(p, EARN)?;
        set_session(h, p)?;
        update_interface(h, p)?;
    }
    super::zone_enter(h, p, Room::Alchemist)
}

/// `enter(entity)` for an NPC: only the guardian lookup.
pub fn enter_npc<H: Host>(h: &mut H) -> Result<bool> {
    if st(h).guardian.is_none() {
        let g = h.find_npc(GUARDIAN_AT, GUARDIAN, 20)?;
        st(h).guardian = g;
    }
    Ok(true)
}

/// `leave(entity, logout)` for a player.
pub fn leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<bool> {
    if let Some(i) = st(h).players.iter().position(|q| q == p) {
        st(h).players.remove(i);
        if logout && h.contains_item(p, Cont::Inventory, COINS, 1)? {
            let deposit = h.amount(p, Cont::Inventory, COINS)?;
            let val = deposit / 100;
            let earn = if val < 1 { 0 } else { val };
            increment_points(h, p, Room::Alchemist, Type::Alchemists.ordinal(), earn)?;
            h.remove(p, Cont::Inventory, COINS, 1)?;
        }
        h.remove_attr(p, SESSION)?;
        st(h).sessions.retain(|(q, _)| q != p);
    }
    super::zone_leave(h, p, Room::Alchemist, logout)
}

/// What `interact` does with a target: the collector, an arena item (not
/// "drop" or "take"), a target named "Cupboard", else MTAZone's.
pub fn interact<H: Host>(
    h: &mut H,
    p: &H::P,
    target: i32,
    target_name: Option<&str>,
    option: &str,
    scenery: Option<&H::S>,
) -> Result<bool> {
    if target == COLLECTOR {
        deposit(h, p)?;
        return Ok(true);
    }
    if (6893..=6897).contains(&target) && option != "drop" && option != "take" {
        h.send_dialogue(
            p,
            &["This item isn't yours to wield, it belongs to the arena!"],
        )?;
        return Ok(true);
    }
    // `target.getName().equals("Cupboard")`: a null name throws.
    if target_name.ok_or(Error::Null)? == "Cupboard" {
        // `target.asScenery()`: a cupboard that is not a scenery is null.
        let object = scenery.ok_or(Error::Null)?;
        search(h, p, object)?;
        return Ok(true);
    }
    super::zone_interact(h, p, Room::Alchemist, target)
}

/// `search(player, object)`.
fn search<H: Host>(h: &mut H, p: &H::P, object: &H::S) -> Result<()> {
    let indexer = get_session(h, p)?;
    let id = h.scenery_id(object)?;
    let item = session_item(indexer, id);
    if id % 2 != 0 {
        h.animate(p, 3032)?;
        h.replace_scenery(object, id + 1, 35)?;
    }
    let Some(item) = item else {
        return h.message(p, "The cupboard is empty.");
    };
    if h.free_slots(p)? < 1 {
        return h.message(p, "You have no free space to hold any more items.");
    }
    h.lock(p, 1)?;
    h.add(p, Cont::Inventory, item.id(), 1)?;
    let name = h.item_name(item.id())?;
    h.message(p, &format!("You found: {name}"))
}

/// `deposit(player)`.
fn deposit<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    if !h.contains_item(p, Cont::Inventory, COINS, 1)? {
        return h.send_dialogue(p, &["You don't have any coins to deposit."]);
    }
    let deposit = h.amount(p, Cont::Inventory, COINS)?;
    if deposit >= 12000 {
        h.teleport(p, super::HALL)?;
        return h.send_dialogue(
            p,
            &[
                "You have been ejected from the arena! You were warned",
                "not to deposit more than 12000 coins at once.",
            ],
        );
    }
    if h.remove(p, Cont::Inventory, COINS, deposit)? {
        let val = deposit / 100;
        let earn = if val < 1 { 0 } else { val };
        let exp = deposit.wrapping_mul(2);
        let mut taking = h.attr_int(p, EARN, 0)?;
        let add = if val > 0 { (deposit / 100) * 10 } else { 0 };
        if add != 0 {
            taking += add;
        }
        if earn != 0 {
            increment_points(h, p, Room::Alchemist, Type::Alchemists.ordinal(), earn)?;
        }
        if taking != 0 {
            h.set_attr_int(p, EARN, taking)?;
        }
        h.add_experience(p, MAGIC, exp as f64, true)?;
        h.send_dialogue(
            p,
            &[
                &format!(
                    "You've just deposited {deposit} coins, earning you {earn} Alchemist Pizazz"
                ),
                &format!("Points and {exp} magic XP. So far you're taking {taking} coins as a"),
                "a reward when you leave!",
            ],
        )?;
    }
    Ok(())
}
