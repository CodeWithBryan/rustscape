//! Shield of Arrav's two handlers outside its dialogues, both defined by
//! ShieldofArrav's `newInstance` (content/region/misthalin/varrock/quest/shieldofarrav/):
//!
//! - `ShieldArravPlugin` (ShieldArravPlugin.java): the palace bookcase's
//!   "search" (2402: ReldoDialogue's "book" at stage 10), the gangs' doors
//!   (2397: the Phoenix hideout's; 2399: the Black Arm's; 2398: the Phoenix
//!   weapon store's, the key at stages 60 and 70), the Phoenix chest
//!   (2403/2404) and the Black Arm cupboard (2400/2401) with the shield
//!   halves at stage 70, the hideout's ladder (24356), the intelligence
//!   report's and the three certificates' "read" and a Phoenix crossbow's
//!   "take" (767: the weapons master stops anyone but a Phoenix).
//! - `CertificatePlugin` (CertificatePlugin.java): the two certificate
//!   halves (11173 on 11174) made into the whole certificate (769).
//!
//! Checked against fixtures/weapons-master-dialogue
//! (oracle/weapons-master-dialogue); docs/shield-of-arrav.md has the scope.
//! The definition puts are Priest in Peril's and Pirate's Treasure's, the
//! scenery replace The Restless Ghost's, the climbs the
//! manor's and Black Knights' Fortress's, the doors Wydin's, the local NPCs
//! the fortress guards', `Repository.findNPC` the goblin generals', the
//! interfaces Elnock's; the rest is this module's [`Host`].
// The matches mirror the original's switch cases: a guard would fall through to the default arm.
#![allow(clippy::collapsible_match)]
use super::{
    arrav as a,
    shield_of_arrav::{
        BLACKARM_CERTIFICATE, BLACKARM_SHIELD, BOOK, CERTIFICATE, INTEL_REPORT, KEY,
        PHOENIX_CERTIFICATE, PHOENIX_CROSSBOW, PHOENIX_SHIELD,
    },
    weapons_master_dialogue::WEAPONS_MASTER,
};
use crate::world::{
    content::{
        self, Container, SceneryRef,
        draynor::draynor_manor_plugin::Host as Manor,
        falador::{bk_fortress_plugin::Host as Ladders, fortress_guard_dialogue::Host as Guards},
        goblinvillage::goblin_general_dialogue::Host as Find,
        lumbridge::restless_ghost_plugin::Host as Ghost,
        minigame::elnock_inquisitor_dialogue::Host as Interfaces,
        misthalin::priest_in_peril_option_plugin::Host as Options,
        pisc::mathias_flaconry_dialogue::Host as Remove,
        portsarim::{pirates_treasure_plugin::Host as Items, wydin_dialogue::Host as Wydin},
    },
    dialogue::{self as d, Arg, Error, NodeHandle, Result, text},
};

/// ShieldArravPlugin's class name and simple name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.shieldofarrav.ShieldArravPlugin";
pub const SIMPLE_NAME: &str = "ShieldArravPlugin";
/// CertificatePlugin's.
pub const CERTIFICATE_CLASS: &str =
    "content.region.misthalin.varrock.quest.shieldofarrav.CertificatePlugin";
pub const CERTIFICATE_SIMPLE_NAME: &str = "CertificatePlugin";

/// `newInstance`'s definition puts, in order: (true for an item, id, key).
pub const PUTS: [(bool, i32, &str); 16] = [
    (false, 2402, "option:search"),
    (false, 2397, "option:open"),
    (false, 2399, "option:open"),
    (false, 2398, "option:open"),
    (true, INTEL_REPORT, "option:read"),
    (false, 2403, "option:open"),
    (false, 2404, "option:close"),
    (false, 2404, "option:search"),
    (true, PHOENIX_CROSSBOW, "option:take"),
    (false, 24356, "option:climb-up"),
    (false, 2400, "option:open"),
    (false, 2401, "option:search"),
    (false, 2401, "option:shut"),
    (true, PHOENIX_CERTIFICATE, "option:read"),
    (true, BLACKARM_CERTIFICATE, "option:read"),
    (true, CERTIFICATE, "option:read"),
];
/// The intelligence report's interface (`MESSAGE_COMPONENT`).
pub const REPORT_INTERFACE: i32 = 222;
/// Reldo, whose dialogue the bookcase opens with "book".
pub const RELDO: i32 = 2660;
/// The hideout ladder's fixed destination (from x 3188).
pub const LADDER_X: i32 = 3188;
pub const LADDER_TO: [i32; 3] = [3188, 3392, 1];
/// `new Animation(828)`.
pub const CLIMB_ANIM: i32 = 828;

/// The certificates' text.
pub const CERTIFICATE_TEXT: &str = "The bearer of this certificate has brought both halves of the legendary Shield of Arrav to me, Halg Halen, Curator of the Varrock Museum. I have examined the shield and am satisfied as to its authenticity. I recommend to His Majesty, King Roald III, that the bearer is rewarded as per Proclamation 262 of the year 143 of the 5th Age, by King Roald II.";

/// The intelligence report's lines and their children of 222.
pub const REPORT: [(&str, i32); 9] = [
    ("Intelligence Report", 1),
    ("There is an archeologist hanging around the", 1),
    ("statue outside of the city, with mining equipment", 2),
    ("Could she be onto a hidden treasure buried near", 3),
    ("the statue?", 4),
    ("There is a new channel being dug and a barge", 5),
    ("being assembled near the digsite. The Varrock", 6),
    ("museum seems to be paying for it. Could they", 7),
    ("have information about new treasures?", 8),
];

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// The class initialiser: `MESSAGE_COMPONENT = new Component(222)`,
    /// once, when the class first loads (before its `newInstance`).
    fn arrav_load_class(&mut self) -> Result<()>;
    /// `npc.isInvisible()` of a local NPC.
    fn arrav_npc_invisible(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `player.getInterfaceManager().open(MESSAGE_COMPONENT)`.
    fn arrav_open_report(&mut self, player: &NodeHandle) -> Result<()>;
    /// `PickupHandler.take(player, (GroundItem) node)` of the crossbow the
    /// option was chosen on.
    fn arrav_take_crossbow(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `addHandler(11174, ITEM_TYPE, this)` of CertificatePlugin (its
    /// allowed node: 11173).
    fn arrav_add_certificate_handler(&mut self) -> Result<()>;
}

fn send_string<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    line: &str,
    interface: i32,
    child: i32,
) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    d::Host::send_string(host, dispatch, Some(text(line)), interface, child)
}
fn interpreter<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<d::Interpreter<H>> {
    d::Host::interpreter(host, player)?.ok_or(Error::Null)
}
fn sends_dialogue<H: content::Host>(host: &mut H, player: &NodeHandle, l: &[&str]) -> Result<()> {
    interpreter(host, player)?.send_dialogue(host, Some(&a::lines(l)))?;
    Ok(())
}
fn item_message<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    line: &str,
) -> Result<()> {
    interpreter(host, player)?.send_item_message_id(host, id, &a::lines(&[line]))?;
    Ok(())
}

/// ShieldArravPlugin's `newInstance`.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Host::arrav_load_class(host)?;
    for (item, id, key) in PUTS {
        if item {
            Items::pt_put_item_option_handler(host, id, key, CLASS)?;
        } else {
            Options::put_scenery_option_handler(host, id, key, CLASS)?;
        }
    }
    Ok(())
}

/// `isWalk(player, node)`: scenery and ground items are walked to, an
/// inventory item is not.
pub const WALKS_TO_SCENERY: bool = true;

/// The shield half of the chest or the cupboard at stage 70.
fn find_shield<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    shield: i32,
    empty: &str,
) -> Result<()> {
    if !a::holds(host, player, shield, 1)? && !a::banks(host, player, shield, 1)? {
        a::add_or_drop(host, player, shield, 1)?;
        item_message(
            host,
            player,
            shield,
            "You find half of a shield, which you take.",
        )
    } else {
        sends_dialogue(host, player, &[empty])
    }
}

/// `handle(player, node, option)` of a scenery.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
    option: &str,
) -> Result<bool> {
    let p = player;
    match object.id {
        2400 => Ghost::rg_scenery_replace(host, object, 2401)?,
        2401 => match option {
            "search" => {
                if a::stage(host, p)? == 70 && a::is_black_arm(host, p)? {
                    find_shield(host, p, BLACKARM_SHIELD, "The cupboard is bare.")?;
                }
            }
            "shut" => Ghost::rg_scenery_replace(host, object, 2400)?,
            _ => {}
        },
        24356 => {
            if object.at[0] == LADDER_X {
                Manor::dm_climb(host, p, CLIMB_ANIM, LADDER_TO)?;
            } else {
                Ladders::bk_climb_ladder(host, p, object, option)?;
                return Ok(true);
            }
        }
        2403 => Ghost::rg_scenery_replace(host, object, 2404)?,
        2404 => match option {
            "close" => Ghost::rg_scenery_replace(host, object, 2403)?,
            "search" => {
                if a::stage(host, p)? == 70 && a::is_phoenix(host, p)? {
                    find_shield(host, p, PHOENIX_SHIELD, "The chest is empty.")?;
                }
            }
            _ => {}
        },
        2398 => {
            if a::stage(host, p)? == 60
                && a::is_black_arm_mission(host, p)?
                && !a::holds(host, p, KEY, 1)?
            {
                let l = [
                    "This is the door to the weapon stash you were looking for. Maybe if",
                    "you can find another adventurer who happens to be a member of the",
                    "Phoenix Gang, they could help you.",
                ];
                sends_dialogue(host, p, &l)?;
                return Ok(true);
            } else if a::stage(host, p)? == 60 && a::holds(host, p, KEY, 1)? {
                Wydin::wydin_autowalk_door(host, p, object)?;
                return Ok(true);
            }
            if a::stage(host, p)? == 70 && a::holds(host, p, KEY, 1)? {
                // `!containsItem(KEY) && y > 3385` is never true here.
                a::holds(host, p, KEY, 1)?;
                Wydin::wydin_autowalk_door(host, p, object)?;
                return Ok(true);
            }
            a::dispatch_message(host, p, "The door is securely locked.")?;
        }
        2399 => {
            if !a::is_black_arm(host, p)? {
                a::dispatch_message(host, p, "This door seems to be locked from the inside.")?;
            } else {
                Wydin::wydin_autowalk_door(host, p, object)?;
            }
        }
        2397 => {
            if a::is_phoenix(host, p)? {
                a::dispatch_message(host, p, "The door automatically opens for you.")?;
                Wydin::wydin_autowalk_door(host, p, object)?;
                return Ok(true);
            }
            a::dispatch_message(host, p, "The door is securely locked.")?;
        }
        2402 => {
            if a::stage(host, p)? != 10 {
                a::dispatch_message(host, p, "A large collection of books.")?;
            } else if !a::holds(host, p, BOOK, 1)? && !a::banks(host, p, BOOK, 1)? {
                // getDialogueInterpreter() is read before findNPC, its argument.
                let interpreter = interpreter(host, p)?;
                let reldo = Find::general_find_npc(host, RELDO)?;
                let args = [reldo.map_or(Arg::Null, Arg::Npc), Arg::Text(text("book"))];
                interpreter.open(host, RELDO, &args)?;
            } else {
                a::dispatch_message(
                    host,
                    p,
                    "You already own 'The Shield of Arrav', the book that was kept here.",
                )?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `handle(player, node, option)` of an item (the crossbow's "take" is of
/// a ground item).
pub fn handle_item<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    _: &str,
) -> Result<bool> {
    let p = player;
    let certificate = |host: &mut H, interface: i32| -> Result<()> {
        Interfaces::open_component(host, p, interface)?;
        send_string(host, p, CERTIFICATE_TEXT, interface, 2)
    };
    match id {
        CERTIFICATE => certificate(host, 526)?,
        PHOENIX_CERTIFICATE => certificate(host, 525)?,
        BLACKARM_CERTIFICATE => certificate(host, 529)?,
        PHOENIX_CROSSBOW => {
            let mut master = None;
            for npc in Guards::fg_local_npcs(host, p)? {
                if d::Host::npc_id(host, &npc)? == WEAPONS_MASTER {
                    master = Some(npc);
                    break;
                }
            }
            let Some(master) = master else {
                return Ok(true);
            };
            if !a::is_phoenix(host, p)? && !Host::arrav_npc_invisible(host, &master)? {
                let args = [Arg::Npc(master), Arg::Bool(true)];
                interpreter(host, p)?.open(host, WEAPONS_MASTER, &args)?;
            } else {
                return Host::arrav_take_crossbow(host, p);
            }
        }
        INTEL_REPORT => {
            for (line, child) in REPORT {
                send_string(host, p, line, REPORT_INTERFACE, child)?;
            }
            Host::arrav_open_report(host, p)?;
        }
        _ => {}
    }
    Ok(true)
}

/// Never put on an NPC (its id matches no case).
pub fn handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Ok(true)
}

/// CertificatePlugin's `newInstance`.
pub fn certificate_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Host::arrav_add_certificate_handler(host)
}

/// CertificatePlugin's `handle(event)`: both halves removed (one of each,
/// `Container.remove(Item...)`), then the certificate added.
pub fn certificate_handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    used: i32,
    with: i32,
) -> Result<bool> {
    let used = crate::world::dialogue_dsl::Host::new_item_amount(host, used, 1)?;
    let with = crate::world::dialogue_dsl::Host::new_item_amount(host, with, 1)?;
    let mut removed = true;
    for item in [used, with] {
        if !Remove::container_remove_fire(host, player, Container::Inventory, &item, false)? {
            removed = false;
        }
    }
    Remove::container_update(host, player, Container::Inventory)?;
    if removed {
        let certificate = a::constant(host, CERTIFICATE, 1)?;
        content::Services::container_add(host, player, Container::Inventory, &certificate)?;
    }
    Ok(true)
}

/// CertificatePlugin on an NPC: never put there.
pub fn certificate_handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}
