//! Demon Slayer's two handlers outside its dialogues and cutscenes, both
//! defined by DemonSlayer's `newInstance`
//! (content/region/misthalin/varrock/quest/demonslayer/):
//!
//! - `DemonSlayerPlugin` (DemonSlayerPlugin.java): the castle drain's
//!   "search" (17424: Sir Prysin's "key" line at stage 20), the rusty key's
//!   "take" in the sewer (17429), Delrith's "attack" (879: Silverlight must be
//!   wielded) and the weakened Delrith's "banish" (880: the incantation's
//!   dialogue, 8427322), with its `getDestination` (two tiles east of an
//!   NPC; the drain's fixed tile).
//! - `DSlayerDrainPlugin` (DSlayerDrainPlugin.java): a bucket of water
//!   (1929) poured down the drain; at stage 20 without the key it washes the
//!   key into the sewer (the saved `demonSlayer[0]` flag, varp 222).
//!
//! Checked against fixtures/sir-prysin-dialogue (oracle/sir-prysin-dialogue);
//! docs/demon-slayer.md has the scope. The definition puts are Priest in
//! Peril's and the Lumbridge tutors'; the rest is this module's [`Host`] and
//! Sir Prysin's (`sp_player_face`).
use super::{
    demon_slayer::{DEMON_SLAYER, FIRST_KEY, SILVERLIGHT},
    sir_prysin_dialogue::{Host as Prysin, PRYSIN},
};
use crate::world::{
    content::{
        self, Actor, Anim, Attr, Container, SceneryRef,
        lumbridge::{
            rune_mysteries::{QuestCall, quest_value},
            tutors::Host as Npcs,
        },
        misthalin::priest_in_peril_option_plugin::Host as Options,
    },
    dialogue::{self as d, Arg, Error, NodeHandle, Result, text},
    dialogue_dsl as dsl,
};

/// DemonSlayerPlugin's class name and simple name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerPlugin";
pub const SIMPLE_NAME: &str = "DemonSlayerPlugin";
/// DSlayerDrainPlugin's.
pub const DRAIN_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DSlayerDrainPlugin";
pub const DRAIN_SIMPLE_NAME: &str = "DSlayerDrainPlugin";

/// `DRAIN_ID`: the castle drain; 17429 the rusty key in the sewer.
pub const DRAIN_ID: i32 = 17424;
pub const SEWER_KEY: i32 = 17429;
/// `DemonSlayerCutscene.DELRITH` and `WEAKENED_DELRITH`.
pub const DELRITH: i32 = 879;
pub const WEAKENED_DELRITH: i32 = 880;
/// DelrithDialoguePlugin's id (the incantation).
pub const INCANTATION_DIALOGUE: i32 = 8427322;
/// The bucket of water poured and the bucket left.
pub const BUCKET_OF_WATER: i32 = 1929;
pub const BUCKET: i32 = 1925;
/// The pour's `ANIMATION`.
pub const POUR: i32 = 827;
/// Varp 222's values: the key taken, the key washed down.
pub const VARP: i32 = 222;
pub const KEY_TAKEN: i32 = 4757762;
pub const KEY_WASHED: i32 = 2660610;
pub const POURED: &str = "demon-slayer:poured";
pub const JUST_POURED: &str = "demon-slayer:just-poured";
/// DemonSlayerPlugin's `getDestination` of the drain, DSlayerDrainPlugin's.
pub const DRAIN_DESTINATION: [i32; 3] = [3226, 3496, 0];
pub const POUR_DESTINATION: [i32; 3] = [3225, 3495, 0];

/// `newInstance`'s definition puts, in order: (true for an NPC, id, key).
pub const PUTS: [(bool, i32, &str); 4] = [
    (false, DRAIN_ID, "option:search"),
    (false, SEWER_KEY, "option:take"),
    (true, DELRITH, "option:attack"),
    (true, WEAKENED_DELRITH, "option:banish"),
];

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// `player.getProperties().getCombatPulse().attack(npc)`.
    fn dp_attack(&mut self, player: &NodeHandle, npc: &Self::Npc) -> Result<()>;
    /// `addHandler(17424, OBJECT_TYPE, this)` of DSlayerDrainPlugin (its
    /// allowed node: the bucket of water).
    fn dp_add_drain_handler(&mut self) -> Result<()>;
    /// `player.getSavedData().getQuestData().getDemonSlayer()[0]`.
    fn dp_poured(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `getDemonSlayer()[0] = value` (the getter, then the array written).
    fn dp_set_poured(&mut self, player: &NodeHandle, value: bool) -> Result<()>;
}

fn interpreter<H: content::Host>(host: &mut H, player: &NodeHandle) -> Result<d::Interpreter<H>> {
    d::Host::interpreter(host, player)?.ok_or(Error::Null)
}
fn dispatch_message<H: content::Host>(host: &mut H, player: &NodeHandle, line: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, player)?;
    dsl::Host::dispatch_message(host, dispatch, text(line))
}
fn constant<H: content::Host>(host: &mut H, id: i32) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, 1)
}
/// `player.hasItem(item)`: the inventory, the bank, the equipment.
fn has_item<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    for c in [Container::Inventory, Container::Bank, Container::Equipment] {
        let item = constant(host, id)?;
        if content::Services::container_contains_item(host, p, c, &item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// DemonSlayerPlugin's `newInstance`.
pub fn new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    for (npc, id, key) in PUTS {
        if npc {
            Npcs::put_npc_option_handler(host, id, key, CLASS)?;
        } else {
            Options::put_scenery_option_handler(host, id, key, CLASS)?;
        }
    }
    Ok(())
}

/// `handle(player, node, option)` of a scenery.
pub fn handle_scenery<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    object: &SceneryRef,
    _: &str,
) -> Result<bool> {
    let p = player;
    get_quest(host, p)?;
    match object.id {
        DRAIN_ID => {
            if quest_value(host, p, DEMON_SLAYER, QuestCall::Stage)? == 20 {
                let args = [Arg::Int(PRYSIN), Arg::Text(text("key"))];
                interpreter(host, p)?.open(host, PRYSIN, &args)?;
                return Ok(true);
            }
            d::Host::send_message(
                host,
                p,
                text("You search the castle drain and find nothing of value."),
            )?;
        }
        SEWER_KEY => {
            let key = constant(host, FIRST_KEY)?;
            if quest_value(host, p, DEMON_SLAYER, QuestCall::Stage)? == 20
                && content::Services::container_add(host, p, Container::Inventory, &key)?
            {
                content::Services::set_varp(host, p, VARP, KEY_TAKEN, true)?;
                content::Services::remove_attribute_key(host, p, POURED)?;
                content::Services::remove_attribute_key(host, p, JUST_POURED)?;
                let l = content::java_plugin::lines(&["You pick up an old rusty key."]);
                interpreter(host, p)?.send_item_message_id(host, FIRST_KEY, &l)?;
            } else if content::Services::container_free_slots(host, p, Container::Inventory)? == 0 {
                dispatch_message(host, p, "Not enough inventory space.")?;
                return Ok(true);
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `handle(player, node, option)` of an NPC: Delrith and the weakened
/// Delrith.
pub fn handle_npc<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    npc: &H::Npc,
    _: &str,
) -> Result<bool> {
    let p = player;
    get_quest(host, p)?;
    match d::Host::npc_id(host, npc)? {
        WEAKENED_DELRITH => {
            interpreter(host, p)?.open(host, INCANTATION_DIALOGUE, &[])?;
        }
        DELRITH => {
            let silverlight = constant(host, SILVERLIGHT)?;
            if !content::Services::container_contains_item(
                host,
                p,
                Container::Equipment,
                &silverlight,
            )? {
                dispatch_message(host, p, "I'd better wield Silverlight first.")?;
                return Ok(true);
            }
            Prysin::sp_player_face(host, p, npc)?;
            Host::dp_attack(host, p, npc)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(true)
}

/// `getDestination(node, n)` of an NPC: two tiles east of it.
pub fn npc_destination(at: [i32; 3]) -> [i32; 3] {
    [at[0] + 2, at[1], at[2]]
}
/// `getDestination(node, n)` of a scenery: the drain's tile, else null.
pub fn scenery_destination(id: i32) -> Option<[i32; 3]> {
    (id == DRAIN_ID).then_some(DRAIN_DESTINATION)
}

/// DSlayerDrainPlugin's `newInstance`.
pub fn drain_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Host::dp_add_drain_handler(host)
}

/// DSlayerDrainPlugin's `handle(event)`: the bucket of water poured.
pub fn drain_handle<H: content::Host>(
    host: &mut H,
    player: &NodeHandle,
    _: &SceneryRef,
) -> Result<bool> {
    let p = player;
    get_quest(host, p)?;
    let water = constant(host, BUCKET_OF_WATER)?;
    if content::Services::container_remove(host, p, Container::Inventory, &water)? {
        let bucket = constant(host, BUCKET)?;
        content::Services::container_add(host, p, Container::Inventory, &bucket)?;
        content::Services::animate(host, Actor::Player(p), Anim::new(POUR))?;
        dispatch_message(host, p, "You pour the liquid down the drain.")?;
        if stage_only(host, p)? != 20 {
            return Ok(true);
        }
        match content::Services::attribute(host, p, JUST_POURED)? {
            Some(Attr::Bool(true)) => return Ok(true),
            None | Some(Attr::Bool(false)) => {}
            Some(_) => return Err(Error::Cast),
        }
        if !has_item(host, p, FIRST_KEY)? {
            Host::dp_set_poured(host, p, false)?;
        }
        if stage_only(host, p)? == 20
            && !has_item(host, p, FIRST_KEY)?
            && !Host::dp_poured(host, p)?
        {
            let l = content::java_plugin::lines(&[
                "OK, I think I've washed the key down into the sewer.",
                "I'd better go down and get it!",
            ]);
            let entity = d::Entity::Player(p.clone());
            interpreter(host, p)?.send_dialogues_for(
                host,
                Some(&entity),
                d::FacialExpression::or_unset(None),
                &l,
            )?;
            Host::dp_set_poured(host, p, true)?;
            content::Services::set_varp(host, p, VARP, KEY_WASHED, true)?;
            content::Services::put_attribute(host, p, JUST_POURED, Attr::Bool(true))?;
            return Ok(true);
        }
    }
    Ok(true)
}

/// `player.getQuestRepository().getQuest(Quests.DEMON_SLAYER)`: a quest
/// whose registration failed is null, read only where a branch asks its
/// stage (then the NullPointerException of [`stage_only`]'s Null).
fn get_quest<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    content::lumbridge::rune_mysteries::Host::rune_quest(host, p, DEMON_SLAYER, QuestCall::Get)
        .map(|_| ())
}

/// `quest.getStage(player)` of the quest field (got once at the start).
fn stage_only<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, DEMON_SLAYER, QuestCall::Stage)
}

/// DSlayerDrainPlugin on an NPC: never put there.
pub fn drain_handle_npc<H: content::Host>(
    _: &mut H,
    _: &NodeHandle,
    _: &H::Npc,
    _: &str,
) -> Result<bool> {
    Err(Error::Cast)
}
