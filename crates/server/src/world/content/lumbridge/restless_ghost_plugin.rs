//! The Restless Ghost's services and handlers outside its dialogues and its
//! NPC class, all in content/region/misthalin/lumbridge/quest/therestlessghost/:
//!
//! - `RestlessGhostPlugin`: the coffins' "open", "close" and "search" (the
//!   closed coffin 2145 opened to 15061, which shows the ghost for 100 ticks
//!   until the quest is complete), the altar's skull (15050 at stage 30: the
//!   skull, varp 728 = 5, stage 40 and the skeleton made to attack) and the
//!   other altar's spare skull (15051). The ghost (457) is made on the first
//!   handled option and kept for the world (the class's static `GHOST`).
//! - `RestlessGhostSkull`: the skull (964) used on a coffin: "Maybe I should
//!   open it first." on the closed one, otherwise the skull removed and the
//!   quest finished.
//! - `SkullDropPlugin`: the skull's "drop" refused with a message.
//!
//! Checked against fixtures/restless-ghost-dialogue
//! (oracle/restless-ghost-dialogue); docs/restless-ghost.md has the scope.
//! `RestlessGhostNPC` (the ghost's and the skeleton's class) is
//! `npc_classes::Class::RestlessGhost`.
use super::restless_ghost::{SKULL, THE_RESTLESS_GHOST};
use crate::world::{
    content::{
        self, Actor, Anim, ApiContainer, Container, ItemArg, SceneryRef,
        lumbridge::{
            rune_mysteries::{Host as Rm, QuestCall, quest_value},
            tutors::Host as Tutors,
        },
        misthalin::priest_in_peril_option_plugin::Host as Options,
        taverley::pikkupstix_dialogue::Host as Ground,
    },
    dialogue::{self as d, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// The game attribute Father Urhney sets (stored without "/save:").
pub const URHNEY_KEY: &str = "restless-ghost:urhney";
/// The key as Father Urhney sets it.
pub const SAVE_URHNEY_KEY: &str = "/save:restless-ghost:urhney";

/// RestlessGhostPlugin's class name (the class scan) and simple name.
pub const CLASS: &str =
    "content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostPlugin";
pub const SIMPLE_NAME: &str = "RestlessGhostPlugin";
/// RestlessGhostSkull's.
pub const SKULL_CLASS: &str =
    "content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostSkull";
pub const SKULL_SIMPLE_NAME: &str = "RestlessGhostSkull";
/// SkullDropPlugin's.
pub const DROP_CLASS: &str =
    "content.region.misthalin.lumbridge.quest.therestlessghost.SkullDropPlugin";
pub const DROP_SIMPLE_NAME: &str = "SkullDropPlugin";
/// RestlessGhostNPC's class name.
pub const NPC_CLASS: &str = "content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostPlugin$RestlessGhostNPC";

/// `COFFIN_IDS` and `OPTIONS`.
pub const COFFIN_IDS: [i32; 6] = [2145, 15061, 15052, 15053, 15050, 15051];
pub const OPTIONS: [&str; 3] = ["open", "close", "search"];
/// The closed and the open coffin.
pub const CLOSED_COFFIN: i32 = 2145;
pub const OPEN_COFFIN: i32 = 15061;
/// `OPEN_ANIM`, `CLOSE_ANIM`.
pub const OPEN_ANIM: i32 = 536;
pub const CLOSE_ANIM: i32 = 535;
/// The ghost `GHOST` is made as, and where.
pub const GHOST_ID: i32 = 457;
pub const GHOST_AT: [i32; 3] = [3250, 3195, 0];
/// The skeleton `sendSkeleton` makes, and where.
pub const SKELETON_ID: i32 = 459;
pub const SKELETON_AT: [i32; 3] = [3120, 9568, 0];
/// The ghost's showing: `Pulse(100, GHOST)`.
pub const SHOW_TICKS: i32 = 100;
/// RestlessGhostSkull's coffins (`addHandler(..., OBJECT_TYPE, this)`).
pub const SKULL_COFFINS: [i32; 3] = [2145, 15052, 15061];

/// The calls The Restless Ghost's classes make that no shared service
/// answers.
pub trait Host: content::Services {
    /// `player.getGameAttributes().getAttributes().containsKey(key)`.
    fn rg_game_attribute_present(&mut self, player: &NodeHandle, key: &str) -> Result<bool>;
    /// `player.getGameAttributes().setAttribute(key, value)` of a Boolean (a
    /// "/save:" key is stored without the prefix, and saved).
    fn rg_game_set_attribute_bool(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: bool,
    ) -> Result<()>;
    /// RestlessGhostPlugin's static `GHOST` (null until the first option).
    fn rg_ghost(&mut self) -> Result<Option<Self::Npc>>;
    /// `GHOST = new RestlessGhostNPC(id, Location.create(at))`: the NPC made,
    /// not initialised, and kept as `GHOST`.
    fn rg_new_ghost(&mut self, id: i32, at: [i32; 3]) -> Result<Self::Npc>;
    /// `npc.init()`.
    fn rg_npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.setInvisible(invisible)`.
    fn rg_npc_set_invisible(&mut self, npc: &Self::Npc, invisible: bool) -> Result<()>;
    /// `npc.isInvisible()`.
    fn rg_npc_invisible(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `GameWorld.getPulser().submit(new Pulse(100, GHOST) { ... })`:
    /// [`hide`] once, 100 ticks later (the pulse stops with the ghost).
    fn rg_submit_hide(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `SceneryBuilder.replace(object, object.transform(with))`.
    fn rg_scenery_replace(&mut self, scenery: &SceneryRef, with: i32) -> Result<()>;
    /// `NPC.create(id, Location.create(at))` (the registered class's
    /// `construct`), not initialised.
    fn rg_npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<Self::Npc>;
    /// `npc.setWalks(walks)`.
    fn rg_npc_set_walks(&mut self, npc: &Self::Npc, walks: bool) -> Result<()>;
    /// `npc.setRespawn(respawn)`.
    fn rg_npc_set_respawn(&mut self, npc: &Self::Npc, respawn: bool) -> Result<()>;
    /// `npc.setAttribute("player", player)`.
    fn rg_npc_set_player(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().setStyle(CombatStyle.MELEE)`.
    fn rg_npc_melee(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn rg_npc_attack(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `UseWithHandler.addHandler(id, OBJECT_TYPE, this)` of RestlessGhostSkull
    /// (its allowed node: the skull).
    fn rg_add_use_handler(&mut self, scenery: i32) -> Result<()>;
    /// `new RestlessGhostNPC().newInstance(arg)`: the class registered for
    /// its ids (`world::npc_classes::Class::RestlessGhost`).
    fn rg_define_npc_class(&mut self) -> Result<()>;
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn sends_dialogue<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
    interpreter.send_dialogue(host, Some(&content::java_plugin::lines(&[line])))?;
    Ok(())
}
fn quest<H: content::Host>(host: &mut H, player: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, player, THE_RESTLESS_GHOST, call)
}
fn complete<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<bool> {
    Ok(quest(host, player, QuestCall::RepositoryIsComplete)? != 0)
}

/// RestlessGhostPlugin's `newInstance(arg)`: the six coffins' and altars'
/// three options, then `new RestlessGhostNPC().newInstance(arg)` (the
/// class's ids registered: `npc_classes`).
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for coffin in COFFIN_IDS {
        for option in OPTIONS {
            Options::put_scenery_option_handler(host, coffin, &format!("option:{option}"), CLASS)?;
        }
    }
    Host::rg_define_npc_class(host)
}

/// The handler `handle` on an NPC: `(Scenery) node` fails the cast.
pub fn handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}

/// RestlessGhostPlugin's `handle(player, node, option)`.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
    option: &str,
) -> Result<bool> {
    if Host::rg_ghost(host)?.is_none() {
        let ghost = Host::rg_new_ghost(host, GHOST_ID, GHOST_AT)?;
        Host::rg_npc_init(host, &ghost)?;
        Host::rg_npc_set_invisible(host, &ghost, true)?;
    }
    let id = object.id;
    match option {
        // "open" has no break: it falls into "close".
        "open" | "close" => {
            if option == "open" {
                toggle_coffin(host, player, object)?;
            }
            if id == 15052 || id == 15053 {
                toggle_coffin(host, player, object)?;
            }
        }
        "search" => match id {
            15052 => message(
                host,
                player,
                "You search the coffin and find some human remains.",
            )?,
            15053 => sends_dialogue(
                host,
                player,
                "There's a nice and complete skeleton in here!",
            )?,
            15050 => search_altar(host, player, object)?,
            15051 => {
                if !complete(host, player)? {
                    let skull = Tutors::constant_item(host, SKULL, 1)?;
                    if !Tutors::contains_item(host, player, Container::Bank, &skull)?
                        && !Tutors::contains_item(host, player, Container::Inventory, &skull)?
                    {
                        content::Services::container_add(
                            host,
                            player,
                            Container::Inventory,
                            &skull,
                        )?;
                        message(host, player, "You find another skull.")?;
                    }
                }
                quest(host, player, QuestCall::SetStage(40))?;
            }
            CLOSED_COFFIN => toggle_coffin(host, player, object)?,
            _ => {}
        },
        _ => {}
    }
    Ok(true)
}

/// `toggleCoffin(player, object)`.
fn toggle_coffin<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
) -> Result<()> {
    let open = object.id == CLOSED_COFFIN;
    Rm::lock_player(host, player, 2)?;
    let anim = if open { OPEN_ANIM } else { CLOSE_ANIM };
    content::Services::animate(host, Actor::Player(player), Anim::new(anim))?;
    Host::rg_scenery_replace(host, object, if open { OPEN_COFFIN } else { CLOSED_COFFIN })?;
    let word = if open { "open" } else { "close" };
    message(host, player, &format!("You {word} the coffin."))?;
    if open && !complete(host, player)? {
        send_ghost(host)?;
    }
    Ok(())
}

/// `sendGhost()`: shown, then hidden again by a pulse 100 ticks later.
fn send_ghost<H: content::Host>(host: &mut H) -> Result<()> {
    let ghost = Host::rg_ghost(host)?.ok_or(Error::Null)?;
    if !Host::rg_npc_invisible(host, &ghost)? {
        return Ok(());
    }
    Host::rg_npc_set_invisible(host, &ghost, false)?;
    Host::rg_submit_hide(host, &ghost)
}

/// The pulse `sendGhost` submits: `GHOST.setInvisible(true)`, then stop.
pub fn hide<H: content::Host>(host: &mut H) -> Result<bool> {
    let ghost = Host::rg_ghost(host)?.ok_or(Error::Null)?;
    Host::rg_npc_set_invisible(host, &ghost, true)?;
    Ok(true)
}

/// `searchAltar(player, object)`: `hasSkull` is `id == 15051`, never true
/// here (only 15050 searches the altar).
fn search_altar<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
) -> Result<()> {
    let has_skull = object.id == 15051;
    if quest(host, player, QuestCall::Stage)? != 30 {
        return message(host, player, "You search the altar and find nothing.");
    }
    if !has_skull {
        let skull = Tutors::constant_item(host, SKULL, 1)?;
        if !content::Services::container_add(host, player, Container::Inventory, &skull)? {
            Ground::ground_create_player(host, player, &skull)?;
        }
        content::Services::set_varp(host, player, 728, 5, true)?;
        quest(host, player, QuestCall::SetStage(40))?;
        message(
            host,
            player,
            "The skeleton in the corner suddenly comes to life!",
        )?;
        send_skeleton(host, player)?;
    }
    Ok(())
}

/// `sendSkeleton(player)`.
fn send_skeleton<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    let skeleton = Host::rg_npc_create(host, SKELETON_ID, SKELETON_AT)?;
    Host::rg_npc_set_walks(host, &skeleton, false)?;
    Host::rg_npc_set_respawn(host, &skeleton, false)?;
    Host::rg_npc_set_player(host, &skeleton, player)?;
    Host::rg_npc_init(host, &skeleton)?;
    Host::rg_npc_melee(host, &skeleton)?;
    Host::rg_npc_attack(host, &skeleton, player)
}

/// RestlessGhostSkull's `newInstance(arg)`: its handler on the three
/// coffins.
pub fn skull_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for coffin in SKULL_COFFINS {
        Host::rg_add_use_handler(host, coffin)?;
    }
    Ok(())
}

/// RestlessGhostSkull's `handle(event)`: the skull used on `object`.
pub fn skull_handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
) -> Result<bool> {
    if object.id == CLOSED_COFFIN {
        sends_dialogue(host, player, "Maybe I should open it first.")?;
        return Ok(true);
    }
    if content::Services::api_remove_item(
        host,
        player,
        ItemArg::Id(SKULL),
        ApiContainer::Inventory,
    )? {
        message(host, player, "You put the skull in the coffin.")?;
        quest(host, player, QuestCall::Finish)?;
    }
    Ok(true)
}

/// SkullDropPlugin's `newInstance(arg)`: "option:drop" on the skull.
pub fn drop_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    use content::portsarim::pirates_treasure_plugin::Host as Items;
    Items::pt_put_item_option_handler(host, SKULL, "option:drop", DROP_CLASS)
}

/// SkullDropPlugin's `handle(player, node, option)` (`isWalk()` false).
pub fn drop_handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    _: i32,
    _: &str,
) -> Result<bool> {
    message(host, player, "You can't drop this! Return it to the ghost.")?;
    Ok(true)
}

/// SkullDropPlugin on an NPC or scenery: never put there.
pub fn drop_handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}
