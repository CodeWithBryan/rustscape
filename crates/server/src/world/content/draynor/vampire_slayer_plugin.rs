//! `VampireSlayerPlugin`
//! (content/region/misthalin/draynor/quest/vampire/VampireSlayerPlugin.java):
//! Vampire Slayer's scenery. `newInstance` stores the handler under the
//! garlic cupboard's and the coffin's "option:open" (33502, 2614) and
//! Draynor Manor's basement stairs ("option:walk-down" on 32835,
//! "option:walk-up" on 32836); `handle` runs the option: the coffin (a
//! pillow once the quest is complete; at stage 30, with a stake or a hammer,
//! Count Draynor (757) made where the player stands and set on them, unless
//! the player's "count" is still active), the cupboard's clove of garlic and
//! the stairs' teleports.
//!
//! Checked against fixtures/morgan-dialogue (oracle/morgan-dialogue
//! compiles it unchanged with MorganDialogue and the VampireSlayer quest
//! class; docs/vampire-slayer.md). Quest calls are the quest
//! framework's (`rune_mysteries::Host::rune_quest`); the definition puts and
//! the teleport are PriestInPerilOptionPlugin's services, the vampire's
//! calls this module's [`Host`], with no defaults.
use crate::world::{
    content::{
        self, Container, SceneryRef,
        draynor::vampire_slayer::{STAKE, VAMPIRE_SLAYER},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        misthalin::{
            priest_in_peril_option_plugin::Host as Options,
            priest_in_peril_use_listener::Host as NpcCreate,
        },
    },
    dialogue::{self as d, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// The scanned class name.
pub const CLASS: &str = "content.region.misthalin.draynor.quest.vampire.VampireSlayerPlugin";
/// `getClass().getSimpleName()`.
pub const SIMPLE_NAME: &str = "VampireSlayerPlugin";
/// Count Draynor (VampireSlayerNPC's id).
pub const COUNT_DRAYNOR: i32 = 757;
/// `HAMMER`.
pub const HAMMER: i32 = 2347;
/// The clove of garlic the cupboard gives.
pub const GARLIC: i32 = 1550;
/// The coffin.
pub const COFFIN: i32 = 2614;
/// The garlic cupboard, in Morgan's house.
pub const CUPBOARD: i32 = 33502;
/// `BASEMENT`, where "walk-down" goes.
pub const BASEMENT: [i32; 3] = [3077, 9770, 0];
/// `GROUND_FLOOR`, where "walk-up" goes.
pub const GROUND_FLOOR: [i32; 3] = [3115, 3356, 0];

/// The definition puts of `newInstance`, in order.
pub const SCENERY_KEYS: [(i32, &str); 4] = [
    (CUPBOARD, "option:open"),
    (COFFIN, "option:open"),
    (32835, "option:walk-down"),
    (32836, "option:walk-up"),
];

/// The vampire's calls, which no shared service answers. The recording host
/// (oracle/content-kit/hosts.rs) records each as the plugin's stand-ins do
/// (oracle/vampire-slayer-plugin/stand-ins); the live world
/// (world/live/ported/vampire_slayer_plugin.rs) answers each.
pub trait Host: content::Services {
    /// `player.getAttribute("count", null)` as an NPC (another stored type
    /// fails the cast).
    fn vs_count(&mut self, player: &NodeHandle) -> Result<Option<Self::Npc>>;
    /// `player.setAttribute("count", npc)`.
    fn vs_set_count(&mut self, player: &NodeHandle, npc: &Self::Npc) -> Result<()>;
    /// `npc.isActive()`.
    fn vs_npc_active(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `npc.setRespawn(respawn)`.
    fn vs_npc_set_respawn(&mut self, npc: &Self::Npc, respawn: bool) -> Result<()>;
    /// `npc.setAttribute("player", player)`.
    fn vs_npc_set_player(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `npc.init()`.
    fn vs_npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn vs_npc_attack(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
}

/// `newInstance(arg)`: the four definition puts.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for (id, key) in &SCENERY_KEYS {
        Options::put_scenery_option_handler(host, *id, key, CLASS)?;
    }
    Ok(())
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}

/// `player.getInventory().containsItem(item)` of a static Item field.
fn holds<H: content::Host>(host: &mut H, player: &NodeHandle, id: i32) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, id, 1)?;
    content::Services::container_contains_item(host, player, Container::Inventory, &item)
}

/// `final Quest quest = player.getQuestRepository().getQuest(...)`: a null
/// quest is no error until a read of it.
fn quest_get<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    content::lumbridge::rune_mysteries::Host::rune_quest(
        host,
        player,
        VAMPIRE_SLAYER,
        QuestCall::Get,
    )?;
    Ok(())
}

/// `quest.getStage(player)` (a null quest fails).
fn stage<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<i32> {
    quest_value(host, player, VAMPIRE_SLAYER, QuestCall::Stage)
}

/// The coffin at stage 30: the stake and hammer checked, then Count Draynor
/// made and set on the player unless the player's "count" is active.
fn coffin<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    if !holds(host, player, STAKE)? && !holds(host, player, HAMMER)? {
        let m = "You must have a stake and hammer with you to kill the vampire.";
        return message(host, player, m);
    }
    let old = Host::vs_count(host, player)?;
    let active = match &old {
        None => false,
        Some(npc) => Host::vs_npc_active(host, npc)?,
    };
    if !active {
        let at = dsl::Host::location(host, player)?;
        let vampire = NpcCreate::pip_npc_create(host, COUNT_DRAYNOR, at)?;
        Host::vs_npc_set_respawn(host, &vampire, false)?;
        Host::vs_npc_set_player(host, &vampire, player)?;
        Host::vs_npc_init(host, &vampire)?;
        Host::vs_npc_attack(host, &vampire, player)?;
        Host::vs_set_count(host, player, &vampire)?;
    }
    Ok(())
}

/// `handle(player, node, option)`: the quest read first (`getQuest`), then
/// the option's switch and, for "open", the scenery's id.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    scenery: &SceneryRef,
    option: &str,
) -> Result<bool> {
    quest_get(host, player)?;
    match option {
        "open" => match scenery.id {
            COFFIN => {
                if stage(host, player)? == 100 {
                    let interpreter = d::Host::interpreter(host, player)?.ok_or(Error::Null)?;
                    let lines = content::java_plugin::lines(&["There's only a pillow in here.."]);
                    interpreter.send_dialogue(host, Some(&lines))?;
                } else if stage(host, player)? == 30 {
                    coffin(host, player)?;
                }
            }
            CUPBOARD => {
                message(
                    host,
                    player,
                    "The cupboard contains garlic. You take a clove.",
                )?;
                let garlic = dsl::Host::new_item_amount(host, GARLIC, 1)?;
                if !content::Services::container_add(host, player, Container::Inventory, &garlic)? {
                    message(host, player, "Not enough inventory space.")?;
                }
            }
            _ => {}
        },
        "walk-down" => {
            Options::pip_teleport(host, player, BASEMENT)?;
            message(host, player, "You walk down the stairs...")?;
        }
        "walk-up" => Options::pip_teleport(host, player, GROUND_FLOOR)?,
        _ => {}
    }
    Ok(true)
}

/// `handle(player, node, option)` on an NPC: `newInstance` puts the handler
/// into no NPC definition, so nothing reaches it; the original casts the
/// node to Scenery for "open" (an NPC fails the cast) and teleports for the
/// stairs' options.
pub fn handle_npc<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    _: &H::Npc,
    option: &str,
) -> Result<bool> {
    quest_get(host, player)?;
    match option {
        "open" => Err(Error::Cast),
        "walk-down" => {
            Options::pip_teleport(host, player, BASEMENT)?;
            message(host, player, "You walk down the stairs...")?;
            Ok(true)
        }
        "walk-up" => {
            Options::pip_teleport(host, player, GROUND_FLOOR)?;
            Ok(true)
        }
        _ => Ok(true),
    }
}
