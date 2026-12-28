//! `PiratesTreasurePlugin`
//! (content/region/asgarnia/portsarim/quest/piratestreasure/PiratesTreasurePlugin.java),
//! which PiratesTreasure's `newInstance` defines: Hector's chest upstairs in
//! the Blue Moon Inn ("option:open" on 2079: locked), the pirate message's
//! "read" (433: interface 222 and `/save:pirate-read`), the casket's "open"
//! (7956: the treasure) and its `TreasureDigPlugin`, the DigAction at the
//! two spots in Falador park (at stage 20 the gardener made and set on the
//! player, or the quest's finish once `gardenerAttack` is saved).
//!
//! Checked against fixtures/redbeard-frank-dialogue
//! (oracle/redbeard-frank-dialogue compiles it unchanged with
//! RedbeardFrankDialogue and PiratesTreasure; docs/pirates-treasure.md).
//! Quest calls are the quest framework's (`rune_mysteries::Host::rune_quest`);
//! the scenery put is PriestInPerilOptionPlugin's, `NPC.create` Priest in
//! Peril's, `setRespawn` Vampire Slayer's and `player.lock` Rune Mysteries'; the rest is this module's [`Host`], with no
//! defaults.
use crate::world::{
    content::{
        self, Actor, Container, SceneryRef,
        draynor::vampire_slayer_plugin::Host as Npcs,
        lumbridge::rune_mysteries::{Host as Rm, QuestCall, quest_value},
        misthalin::{
            priest_in_peril_option_plugin::Host as Options,
            priest_in_peril_use_listener::Host as NpcCreate,
        },
        portsarim::pirates_treasure::{CASKET, PIRATE_MESSAGE, PIRATES_TREASURE},
        taverley::pikkupstix_dialogue::Host as Ground,
    },
    dialogue::{self as d, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// The class's name (PiratesTreasure's `definePlugin`).
pub const CLASS: &str =
    "content.region.asgarnia.portsarim.quest.piratestreasure.PiratesTreasurePlugin";
/// `getClass().getSimpleName()`.
pub const SIMPLE_NAME: &str = "PiratesTreasurePlugin";
/// `TreasureDigPlugin`'s name, as `Describe.value` gives it.
pub const DIG_SIMPLE_NAME: &str = "TreasureDigPlugin";
/// Hector's chest in the Blue Moon Inn.
pub const CHEST: i32 = 2079;
/// The gardener (GardenerNPC).
pub const GARDENER: i32 = 1217;
/// `MESSAGE_COMPONENT`.
pub const MESSAGE_COMPONENT: i32 = 222;
/// `TreasureDigPlugin.LOCATIONS`.
pub const DIG_SPOTS: [[i32; 3]; 2] = [[2999, 3383, 0], [3000, 3383, 0]];
/// `CASKET_REWARDS`: 450 coins, an emerald ring and an emerald.
pub const CASKET_REWARDS: [(i32, i32); 3] = [(995, 450), (1635, 1), (1605, 1)];

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `ItemDefinition.forId(id).getHandlers().put(key, this)`.
    fn pt_put_item_option_handler(&mut self, id: i32, key: &str, class: &'static str)
    -> Result<()>;
    /// `DigSpadeHandler.register(location, DIG_ACTION)`: false when the
    /// location already holds an action.
    fn pt_register_dig(&mut self, at: [i32; 3], class: &'static str) -> Result<bool>;
    /// `player.getSavedData().getQuestData().isGardenerAttack()`.
    fn pt_gardener_attack(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `npc.setAttribute("target", player)`.
    fn pt_npc_set_target(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `npc.init()` of the gardener.
    fn pt_npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn pt_npc_attack(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
    /// `player.getInterfaceManager().open(MESSAGE_COMPONENT)`: the class's
    /// static Component of interface 222.
    fn pt_open_message(&mut self, player: &NodeHandle) -> Result<()>;
    /// `HintIconManager.registerHintIcon(player, npc)`.
    fn pt_hint_icon(&mut self, player: &NodeHandle, npc: &Self::Npc) -> Result<i32>;
}

/// `newInstance(arg)`: the chest's, the message's and the casket's handler
/// puts, then the two dig spots.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Options::put_scenery_option_handler(host, CHEST, "option:open", CLASS)?;
    Host::pt_put_item_option_handler(host, PIRATE_MESSAGE, "option:read", CLASS)?;
    Host::pt_put_item_option_handler(host, CASKET, "option:open", CLASS)?;
    for at in DIG_SPOTS {
        Host::pt_register_dig(host, at, CLASS)?;
    }
    Ok(())
}

fn message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn string<H: content::Host>(host: &mut H, p: &NodeHandle, line: &str, child: i32) -> Result<()> {
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_string(host, dispatch, Some(text(line)), MESSAGE_COMPONENT, child)
}

/// `handle(player, node, option)` on a scenery: only "open" of the chest
/// does anything (the switch on the id, then on the option).
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    scenery: &SceneryRef,
    option: &str,
) -> Result<bool> {
    if scenery.id == CHEST && option == "open" {
        message(host, player, "The chest is locked.")?;
    }
    Ok(true)
}

/// `handle(player, node, option)` on an item (the id of `(Item) node`).
pub fn handle_item<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    option: &str,
) -> Result<bool> {
    match id {
        CASKET => {
            let casket = content::lumbridge::tutors::Host::constant_item(host, CASKET, 1)?;
            if content::Services::container_remove(host, player, Container::Inventory, &casket)? {
                for (id, amount) in CASKET_REWARDS {
                    let item = content::lumbridge::tutors::Host::constant_item(host, id, amount)?;
                    if !content::Services::container_add(host, player, Container::Inventory, &item)?
                    {
                        Ground::ground_create_player(host, player, &item)?;
                    }
                }
                let m = "You open the casket, and find One-Eyed Hector's treasure.";
                message(host, player, m)?;
            }
        }
        PIRATE_MESSAGE if option == "read" => {
            Host::pt_open_message(host, player)?;
            string(
                host,
                player,
                "Visit the city of the White Knights. In the park,",
                5,
            )?;
            string(
                host,
                player,
                "Saradomin points to the X which marks the spot.",
                6,
            )?;
            content::Services::put_attribute(
                host,
                player,
                "/save:pirate-read",
                content::Attr::Bool(true),
            )?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handle(player, node, option)` on an NPC: `newInstance` puts the handler
/// into no NPC definition; the original's `(Item) node` fails the cast.
pub fn handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}

/// `TreasureDigPlugin.run(player)`.
pub fn dig<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<()> {
    Rm::rune_quest(host, player, PIRATES_TREASURE, QuestCall::Get)?;
    Rm::lock_player(host, player, 2)?;
    if quest_value(host, player, PIRATES_TREASURE, QuestCall::Stage)? != 20 {
        return Ok(());
    }
    if Host::pt_gardener_attack(host, player)? {
        message(host, player, "You dig a hole in the ground...")?;
        message(host, player, "and find a little chest of treasure.")?;
        quest_value(host, player, PIRATES_TREASURE, QuestCall::Finish)?;
        return Ok(());
    }
    if dsl::Host::attribute_bool(host, player, "gardener-dug", false)? {
        return Ok(());
    }
    let here = dsl::Host::location(host, player)?.ok_or(Error::Null)?;
    let at = content::lumbridge::tutors::Host::transform(host, &here, 0, 1, 0);
    let npc = NpcCreate::pip_npc_create(host, GARDENER, Some(at))?;
    Host::pt_npc_set_target(host, &npc, player)?;
    Npcs::vs_npc_set_respawn(host, &npc, false)?;
    Host::pt_npc_init(host, &npc)?;
    content::Services::send_chat(
        host,
        Actor::Npc(&npc),
        "First moles, now this! Take this, vandal!",
    )?;
    Host::pt_npc_attack(host, &npc, player)?;
    Host::pt_hint_icon(host, player, &npc)?;
    content::Services::put_attribute(host, player, "gardener-dug", content::Attr::Bool(true))?;
    Ok(())
}
