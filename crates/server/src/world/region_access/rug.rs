//! The desert rug merchants: `RugMerchantDialogue` (2291-2294, 2296, 2298,
//! 3020) with its `RugMerchantPlugin` ("travel"), its `RugDestination`
//! enum and the magic carpet ride (`travel` and its `Pulse(1, player)`).
//! Checked against the unchanged source by the region access corpus (its
//! `init`, `dialogue`, `talk`, `npcHandle`, `pulse`, `stop` and `logout`
//! cases, docs/region-access.md).
use super::{COINS, DialogueArgs, Error, Result, dialogues::TalkHost, keldagrim::CartHost};

pub const RUG_DIALOGUE_CLASS: &str = "content.region.desert.dialogue.RugMerchantDialogue";
/// The inner `RugMerchantPlugin` that `init()` defines.
pub const RUG_PLUGIN_CLASS: &str =
    "content.region.desert.dialogue.RugMerchantDialogue$RugMerchantPlugin";
/// `RugDestination.travel`'s anonymous pulse.
pub const CARPET_PULSE_CLASS: &str =
    "content.region.desert.dialogue.RugMerchantDialogue$RugDestination$1";
/// `new Pulse(1, player)`.
pub const CARPET_PULSE_DELAY: i32 = 1;
/// `IDS`.
pub const IDS: [i32; 7] = [2291, 2292, 2293, 2294, 2296, 2298, 3020];
/// `NPCDefinition.forId(id).getHandlers().put("option:travel", this)`.
pub const TRAVEL_KEY: &str = "option:travel";
/// What a ride costs.
pub const FARE: i32 = 200;
/// `Items.MAGIC_CARPET_5614`, worn in `EquipmentContainer.SLOT_WEAPON`.
pub const MAGIC_CARPET: i32 = 5614;
pub const SLOT_WEAPON: i32 = 3;
/// The carpet varp (0 grounded, 1 flying).
pub const CARPET_VARP: i32 = 499;
/// `removeTabs(0, 1, .., 13)`.
pub const TABS: [i32; 14] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
/// `sendInterfaceConfig(548, 69, hide)`.
pub const CONFIG_INTERFACE: i32 = 548;
pub const CONFIG_CHILD: i32 = 69;
/// `Sounds.CARPET_RISE_1196`, `Sounds.CARPET_DESCEND_1195`; the jingle.
pub const RISE_SOUND: i32 = 1196;
pub const DESCEND_SOUND: i32 = 1195;
pub const JINGLE: i32 = 132;
pub const LOGOUT_KEY: &str = "magic-carpet";
/// `getDisabledTicks` while flying: `GameWorld.getTicks() + 200`.
pub const DISABLED_TICKS: i32 = 200;
/// `FacialExpression.FRIENDLY` and `OLD_NORMAL` (`npc(..)`'s choice by id).
pub const FRIENDLY: i32 = 9844;
pub const OLD_NORMAL: i32 = 594;
pub const OPTIONS_TITLE: &str = "Select an Option";
pub const DESTINATION_TITLE: &str = "Select a Destination";
/// `colorize("%RYou must unequip all your weapons before you can fly on a
/// carpet.")`: RED, the text, `</col>` and a space.
pub const UNEQUIP: &str =
    "<col=ff0000>You must unequip all your weapons before you can fly on a carpet.</col> ";
/// The player's own lines are sent for the player (-1), no expression.
const PLAYER: i32 = -1;
const NONE: i32 = -1;

/// `RugDestination`, in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dest {
    ShantayPass,
    BedabinCamp,
    NorthPollnivneach,
    Uzer,
    Nardah,
    Sophanem,
    SouthPollnivneach,
}

impl Dest {
    pub const ALL: [Dest; 7] = [
        Dest::ShantayPass,
        Dest::BedabinCamp,
        Dest::NorthPollnivneach,
        Dest::Uzer,
        Dest::Nardah,
        Dest::Sophanem,
        Dest::SouthPollnivneach,
    ];
    /// `getNpc()`.
    pub fn npc(self) -> i32 {
        match self {
            Dest::ShantayPass => 2291,
            Dest::BedabinCamp => 2292,
            Dest::NorthPollnivneach => 2294,
            Dest::Uzer => 2293,
            Dest::Nardah => 2296,
            Dest::Sophanem => 2298,
            Dest::SouthPollnivneach => 3020,
        }
    }
    /// `getLocation()`.
    pub fn location(self) -> [i32; 3] {
        match self {
            Dest::ShantayPass => [3308, 3110, 0],
            Dest::BedabinCamp => [3180, 3045, 0],
            Dest::NorthPollnivneach => [3349, 3003, 0],
            Dest::Uzer => [3469, 3113, 0],
            Dest::Nardah => [3401, 2916, 0],
            Dest::Sophanem => [3285, 2813, 0],
            Dest::SouthPollnivneach => [3351, 2942, 0],
        }
    }
    /// `getName()`.
    pub fn name(self) -> &'static str {
        match self {
            Dest::ShantayPass => "Shantay Pass",
            Dest::BedabinCamp => "Bedabin Camp",
            Dest::NorthPollnivneach => "North Pollnivneach",
            Dest::Uzer => "Uzer",
            Dest::Nardah => "Nardah",
            Dest::Sophanem => "Sophanem",
            Dest::SouthPollnivneach => "South Pollnivneach",
        }
    }
    /// `getLocData()`: the waypoints from the merchant's launch tile.
    pub fn loc_data(self) -> &'static [[i32; 3]] {
        match self {
            Dest::ShantayPass | Dest::SouthPollnivneach => &[],
            Dest::BedabinCamp => &[
                [3305, 3107, 0],
                [3299, 3107, 0],
                [3285, 3088, 0],
                [3285, 3073, 0],
                [3268, 3073, 0],
                [3263, 3068, 0],
                [3246, 3068, 0],
                [3246, 3057, 0],
                [3232, 3057, 0],
                [3215, 3057, 0],
                [3200, 3057, 0],
                [3179, 3057, 0],
                [3179, 3047, 0],
                [3180, 3045, 0],
            ],
            Dest::NorthPollnivneach => &[
                [3308, 3096, 0],
                [3308, 3079, 0],
                [3308, 3066, 0],
                [3311, 3057, 0],
                [3319, 3042, 0],
                [3332, 3033, 0],
                [3341, 3020, 0],
                [3350, 3009, 0],
                [3351, 3003, 0],
                [3349, 3003, 0],
            ],
            Dest::Uzer => &[
                [3308, 3105, 0],
                [3325, 3105, 0],
                [3332, 3105, 0],
                [3332, 3080, 0],
                [3341, 3080, 0],
                [3341, 3082, 0],
                [3358, 3082, 0],
                [3370, 3082, 0],
                [3382, 3082, 0],
                [3396, 3082, 0],
                [3432, 3082, 0],
                [3432, 3093, 0],
                [3440, 3093, 0],
                [3454, 3107, 0],
                [3469, 3107, 0],
                [3469, 3113, 0],
            ],
            Dest::Nardah => &[
                [3351, 2942, 0],
                [3350, 2936, 0],
                [3362, 2936, 0],
                [3380, 2928, 0],
                [3392, 2920, 0],
                [3397, 2916, 0],
                [3401, 2916, 0],
            ],
            Dest::Sophanem => &[
                [3351, 2934, 0],
                [3351, 2928, 0],
                [3351, 2919, 0],
                [3346, 2902, 0],
                [3339, 2884, 0],
                [3328, 2877, 0],
                [3328, 2862, 0],
                [3328, 2845, 0],
                [3318, 2838, 0],
                [3307, 2828, 0],
                [3292, 2817, 0],
                [3285, 2818, 0],
                [3285, 2813, 0],
            ],
        }
    }
    /// `RugDestination.forId(id)`: the first whose NPC is `id`.
    pub fn for_id(id: i32) -> Option<Dest> {
        Dest::ALL.into_iter().find(|d| d.npc() == id)
    }
    /// The quest `handleDefault` asks of this destination, if any.
    fn quest(self) -> Option<&'static str> {
        match self {
            Dest::Uzer => Some("THE_GOLEM"),
            Dest::BedabinCamp => Some("THE_TOURIST_TRAP"),
            Dest::Sophanem => Some("ICTHLARINS_LITTLE_HELPER"),
            _ => None,
        }
    }
}

/// `getDestination(npcId)`.
pub fn destinations(npc: i32) -> &'static [Dest] {
    match npc {
        2291 => &[Dest::Uzer, Dest::BedabinCamp, Dest::NorthPollnivneach],
        2292..=2294 => &[Dest::ShantayPass],
        3020 => &[Dest::Nardah, Dest::Sophanem],
        _ => &[Dest::SouthPollnivneach],
    }
}

/// An `Object... args` entry of `open`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg {
    /// An NPC, by id.
    Npc(i32),
    Null,
    /// Anything else (`true`).
    Other,
}

/// A dialogue instance's fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rug {
    pub stage: i32,
    /// `npc`, by id.
    pub npc: Option<i32>,
    pub current: Option<Dest>,
    /// `options` (null until sent).
    pub options: Option<Vec<Dest>>,
    pub destination: Option<Dest>,
}

/// The carpet pulse's fields: `count`, `index`, `locs`, and what `travel`
/// was called with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carpet {
    pub dest: Dest,
    pub current: Option<Dest>,
    pub count: i32,
    pub index: usize,
    pub locs: Vec<[i32; 3]>,
}

/// What the dialogue and the ride ask beyond the region access hosts.
pub trait RugHost: CartHost {
    /// `player.getEquipment().get(SLOT_WEAPON) != null`.
    fn weapon_equipped(&mut self) -> Result<bool>;
    /// `equipment.replace(item, slot)` (`None`: null).
    fn equipment_replace(&mut self, item: Option<i32>, slot: i32) -> Result<()>;
    /// ContentAPI `removeItem(player, id, Container.EQUIPMENT)`.
    fn equipment_remove(&mut self, id: i32) -> Result<bool>;
    /// ContentAPI `setVarp(player, index, value)` (not saved).
    fn set_varp(&mut self, index: i32, value: i32) -> Result<()>;
    /// `GameWorld.getTicks()`.
    fn game_ticks(&mut self) -> Result<i32>;
    /// `impactHandler.setDisabledTicks(ticks)`.
    fn set_disabled_ticks(&mut self, ticks: i32) -> Result<()>;
    /// `interfaceManager.removeTabs(tabs...)`.
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()>;
    /// `interfaceManager.restoreTabs()`.
    fn restore_tabs(&mut self) -> Result<()>;
    /// `packetDispatch.sendInterfaceConfig(interface, child, hide)`.
    fn send_interface_config(&mut self, interface: i32, child: i32, hide: bool) -> Result<()>;
    /// ContentAPI `playJingle(player, id)`.
    fn play_jingle(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `registerLogoutListener(player, key, ..)`: the listener is
    /// [`logout`].
    fn register_logout_listener(&mut self, key: &str) -> Result<()>;
    /// ContentAPI `clearLogoutListener(player, key)`.
    fn clear_logout_listener(&mut self, key: &str) -> Result<()>;
    /// `AgilityHandler.walk(player, -1, start, end, null, 0.0, null, true)`.
    fn agility_walk_run(&mut self, start: [i32; 3], end: [i32; 3]) -> Result<()>;
    /// `player.animate(new Animation(-1))`.
    fn animate_reset(&mut self) -> Result<()>;
    /// `player.moveStep()`.
    fn move_step(&mut self) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(1, player) {..})`: its
    /// `pulse()` is [`carpet_pulse`], its `stop()` [`carpet_stop`].
    fn submit_carpet_pulse(&mut self, carpet: Carpet) -> Result<()>;
}

/// `getIds()`.
pub fn ids() -> &'static [i32] {
    &IDS
}

/// `RugMerchantPlugin.handle(player, node, option)`: the dialogue opened
/// with `(node, true, true)`; true.
pub fn travel_option<H: RugHost + ?Sized>(h: &mut H, npc: i32) -> Result<bool> {
    h.open_dialogue_with(npc, DialogueArgs::NpcTrueTrue(npc))?;
    Ok(true)
}

/// `npc(messages)`: the NPC's id, FRIENDLY up to 8591 (the first id when
/// there is no NPC).
fn npc<H: RugHost + ?Sized>(h: &mut H, rug: &Rug, lines: &[&str]) -> Result<()> {
    let id = rug.npc.unwrap_or(IDS[0]);
    let expression = if id > 8591 { OLD_NORMAL } else { FRIENDLY };
    h.send_dialogues(id, expression, false, lines)
}

fn player<H: RugHost + ?Sized>(h: &mut H, lines: &[&str]) -> Result<()> {
    h.send_dialogues(PLAYER, NONE, false, lines)
}

/// `sendOptions(destinations)`: one destination asks to travel back (stage
/// 8), more are the destination options.
fn send_destinations<H: RugHost + ?Sized>(h: &mut H, rug: &mut Rug, dests: &[Dest]) -> Result<()> {
    if dests.len() == 1 {
        let line = format!("Travel back to {}?", dests[0].name());
        npc(h, rug, &[&line])?;
        rug.stage = 8;
        return Ok(());
    }
    let names: Vec<&str> = dests.iter().map(|d| d.name()).collect();
    h.send_options(DESTINATION_TITLE, &names)
}

/// `open(args)`: `args[0]` is the NPC (an empty array throws, a null NPC
/// throws at `getId()`); two arguments or more send the destinations and
/// set stage 11 (over sendOptions' 8), else the player's "Hello.".
pub fn open<H: RugHost + ?Sized>(h: &mut H, rug: &mut Rug, args: &[Arg]) -> Result<bool> {
    match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Npc(id)) => rug.npc = Some(*id),
        Some(Arg::Null) => rug.npc = None,
        Some(Arg::Other) => return Err(Error::Binding("ClassCastException".into())),
    }
    let id = rug.npc.ok_or(Error::Null)?;
    rug.current = Dest::for_id(id);
    if args.len() >= 2 {
        let dests = destinations(id);
        rug.options = Some(dests.to_vec());
        send_destinations(h, rug, dests)?;
        rug.stage = 11;
        return Ok(true);
    }
    player(h, &["Hello."])?;
    Ok(true)
}

/// `handle(interfaceId, buttonId)` (`handleDefault`): always true.
pub fn handle<H: RugHost + ?Sized>(h: &mut H, rug: &mut Rug, button: i32) -> Result<bool> {
    match rug.stage {
        0 => {
            npc(
                h,
                rug,
                &[
                    "Greetings, desert traveller. Do you require the services",
                    "of Ali Morrisane's flying carpet fleet?",
                ],
            )?;
            rug.stage += 1;
        }
        1 => {
            h.send_options(OPTIONS_TITLE, &["Yes, please.", "No thanks."])?;
            rug.stage += 1;
        }
        2 => match button {
            1 => {
                player(h, &["Yes, please."])?;
                rug.stage = 10;
            }
            2 => {
                player(h, &["No thanks."])?;
                rug.stage = 20;
            }
            _ => {}
        },
        8 => {
            h.send_options(OPTIONS_TITLE, &["Yes.", "No."])?;
            rug.stage += 1;
        }
        9 => {
            if button == 2 {
                h.end()?;
            } else {
                let options = rug.options.as_ref().ok_or(Error::Null)?;
                rug.destination = Some(*options.first().ok_or(Error::Index)?);
                player(h, &["Yes, please."])?;
                rug.stage = 11;
            }
        }
        10 => {
            let id = rug.npc.ok_or(Error::Null)?;
            let dests = destinations(id);
            rug.options = Some(dests.to_vec());
            send_destinations(h, rug, dests)?;
            rug.stage = 11;
        }
        11 => fly(h, rug, button)?,
        20 => h.end()?,
        _ => {}
    }
    Ok(true)
}

/// Stage 11: the fare, the destination, its quest, the weapon, the ride.
fn fly<H: RugHost + ?Sized>(h: &mut H, rug: &mut Rug, button: i32) -> Result<()> {
    if !h.inventory_contains(COINS, FARE)? {
        npc(
            h,
            rug,
            &["A travel on one of my rugs costs 200 gold", "coins."],
        )?;
        rug.stage = 20;
        return Ok(());
    }
    h.end()?;
    let options = rug.options.as_ref().ok_or(Error::Null)?;
    let dest = if options.len() == 1 {
        options[0]
    } else {
        usize::try_from(button - 1)
            .ok()
            .and_then(|i| options.get(i).copied())
            .ok_or(Error::Index)?
    };
    rug.destination = Some(dest);
    if let Some(quest) = dest.quest()
        && !h.has_requirement(quest)?
    {
        return Ok(());
    }
    if h.weapon_equipped()? {
        h.message(UNEQUIP)?;
    } else if h.inventory_remove(COINS, FARE)? {
        travel(h, dest, rug.current)?;
    }
    Ok(())
}

/// `RugDestination.travel(current, player)`.
pub fn travel<H: RugHost + ?Sized>(h: &mut H, dest: Dest, current: Option<Dest>) -> Result<()> {
    h.lock_forever()?;
    h.set_varp(CARPET_VARP, 0)?;
    let ticks = h.game_ticks()?;
    h.set_disabled_ticks(ticks.wrapping_add(DISABLED_TICKS))?;
    h.remove_tabs(&TABS)?;
    h.equipment_replace(Some(MAGIC_CARPET), SLOT_WEAPON)?;
    h.send_interface_config(CONFIG_INTERFACE, CONFIG_CHILD, true)?;
    h.play_audio(RISE_SOUND, 0)?;
    h.play_jingle(JINGLE)?;
    h.register_logout_listener(LOGOUT_KEY)?;
    h.submit_carpet_pulse(Carpet {
        dest,
        current,
        count: 0,
        index: 0,
        locs: dest.loc_data().to_vec(),
    })
}

/// The magic carpet listener registered at take-off: the carpet out of the
/// equipment.
pub fn logout<H: RugHost + ?Sized>(h: &mut H) -> Result<()> {
    h.equipment_remove(MAGIC_CARPET).map(drop)
}

/// The carpet pulse's `pulse()`: true when the ride is over.
pub fn carpet_pulse<H: RugHost + ?Sized>(h: &mut H, c: &mut Carpet) -> Result<bool> {
    c.count += 1;
    match c.count {
        1 => {
            if matches!(c.dest, Dest::ShantayPass | Dest::SouthPollnivneach) {
                let current = c.current.ok_or(Error::Null)?;
                let mut locs: Vec<[i32; 3]> = current.loc_data().iter().rev().copied().collect();
                locs.push(c.dest.location());
                c.locs = locs;
            }
            let current = c.current.ok_or(Error::Null)?;
            h.face(current.location())?;
        }
        2 => {
            let current = c.current.ok_or(Error::Null)?;
            let here = h.player_location()?;
            h.agility_walk(-1, here, current.location(), None, 0.0)?;
        }
        3 => h.face(c.dest.location())?,
        4 => h.set_varp(CARPET_VARP, 1)?,
        200 => {}
        901 => {
            h.equipment_replace(None, SLOT_WEAPON)?;
            h.restore_tabs()?;
            h.send_interface_config(CONFIG_INTERFACE, CONFIG_CHILD, false)?;
            h.set_disabled_ticks(0)?;
            h.unlock()?;
            h.animate_reset()?;
            h.set_varp(CARPET_VARP, 0)?;
            h.play_audio(DESCEND_SOUND, 0)?;
            h.clear_logout_listener(LOGOUT_KEY)?;
        }
        902 => {
            h.move_step()?;
            return Ok(true);
        }
        _ => {
            if c.index >= c.locs.len() {
                c.count = 900;
                return Ok(false);
            }
            if c.index == 0 || h.player_location()? == c.locs[c.index - 1] {
                let here = h.player_location()?;
                let end = c.locs[c.index];
                c.index += 1;
                h.agility_walk_run(here, end)?;
            }
        }
    }
    Ok(false)
}

/// The carpet pulse's `stop()`: `super.stop()`, then `player.unlock()`.
pub fn carpet_stop<H: TalkHost + ?Sized>(h: &mut H) -> Result<()> {
    h.unlock()
}
