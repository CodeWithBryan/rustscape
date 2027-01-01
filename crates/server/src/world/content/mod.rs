//! Ported content: the original's region, NPC and item content classes,
//! each written against the native library it runs on (the dialogue DSLs,
//! InteractionListeners, ...) and checked against its own JVM corpus. See
//! docs/content-porting.md for the recipe and `tools/content_scaffold.py`
//! for the generator that lays a port out.
//!
//! Every call a port makes outside its library is a required service with
//! no default: shared ones on [`Services`] (and the shared traits beside it,
//! such as `lumbridge::tutors::Host`), a port's own on its module's `Host`
//! trait. A host that cannot answer refuses (it never fabricates a success).
//!
//! The registry is generated (crates/server/build.rs): every module with a
//! `pub const PORT: Port` is in [`PORTS`] and [`dialogue_plugin`], and has a
//! replay test; every module with a `pub trait Host` is in [`Host`]. A port
//! adds its own files and one `pub mod` line in its area's `mod.rs`, nothing
//! else here. The live world registers the [`PORTS`] marked `live`, in the
//! class scan's order among themselves (world/live/ported).
use crate::world::{
    dialogue::{self, Plugin},
    dialogue_dsl,
};

pub mod alkharid;
pub mod apeatoll;
pub mod ardougne;
pub mod asgarnia;
pub mod bandits;
pub mod barbarianoutpost;
pub mod barbvillage;
pub mod brimhaven;
pub mod burghderott;
pub mod burthorpe;
pub mod canifis;
pub mod catherby;
pub mod desert;
pub mod dialogue_files;
pub mod digsite;
pub mod dorgeshuun;
pub mod draynor;
pub mod dwarfmine;
pub mod edgeville;
pub mod entrana;
pub mod etceteria;
pub mod everyday;
pub mod falador;
pub mod feldip;
pub mod global;
pub mod gnomestronghold;
pub mod goblinvillage;
pub mod jatizso;
pub mod java_plugin;
pub mod kandarin;
pub mod karamja;
pub mod keldagrim;
pub mod lighthouse;
pub mod listener;
pub mod lumbridge;
pub mod lunarisle;
pub mod minigame;
pub mod miscellania;
pub mod misthalin;
pub mod morytania;
pub mod mosle;
pub mod nardah;
pub mod neitiznot;
pub mod phas;
pub mod piratecove;
pub mod pisc;
pub mod pollniv;
pub mod portsarim;
pub mod probe;
pub mod rellekka;
pub mod rimmington;
pub mod seers;
pub mod shilo;
pub mod sophanem;
pub mod taverley;
pub mod tirranwn;
pub mod trollheim;
pub mod tutisland;
pub mod varrock;
pub mod wilderness;
pub mod witchhaven;
pub mod wiztower;
pub mod yanille;
pub mod zanaris;

pub use everyday::{Actor, Anim, ApiContainer, Attr, Container, Gfx, ItemArg};

/// Services content in general reads, beyond the dialogue DSLs' host and
/// the shared `lumbridge::tutors::Host`. The kit's stand-ins
/// (oracle/content-kit/stand-ins) record and answer each, the recording host
/// (oracle/content-kit/hosts.rs) replays it, the live world answers it
/// (world/live/ported/mod.rs). A member is added here, once, for every call
/// more than one dialogue makes (docs/lumbridge-census.md lists them), so a
/// port of a plain dialogue changes no shared trait.
pub trait Services: dialogue_dsl::Host {
    /// `GameWorld.settings?.name`: `None` when there are no settings.
    fn settings_name(&mut self) -> dialogue_dsl::Result<Option<dialogue_dsl::Text>>;
    /// `ServerConstants.SERVER_NAME`: a static field read (not recorded,
    /// it cannot fail in the original).
    fn server_name(&mut self) -> dialogue::Result<dialogue::Text>;
    /// `RandomFunction.RANDOM.nextInt(bound)`: one draw of the world's shared
    /// generator (RandomFunction.random(a, b) and random(max) are ported in
    /// `random_between`/`random_below`).
    fn random_next_int(&mut self, bound: i32) -> dialogue::Result<i32>;
    /// `npc.openShop(player)`: NPC.openShop's whole body (an assistant's
    /// keeper found nearby, the NPC's shop opened, the open dialogue ended).
    fn open_shop(
        &mut self,
        npc: &Self::Npc,
        player: &dialogue::NodeHandle,
    ) -> dialogue::Result<bool>;
    /// `player.getAchievementDiaryManager().getDiary(type).isComplete(level, index)`.
    fn diary_is_complete(
        &mut self,
        player: &dialogue::NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
    ) -> dialogue::Result<bool>;
    /// `player.getAchievementDiaryManager().getDiary(type).updateTask(player, level, index, complete)`.
    fn diary_update_task(
        &mut self,
        player: &dialogue::NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
        complete: bool,
    ) -> dialogue::Result<()>;

    // The everyday calls (docs/content-porting.md, "Shared services"). Two
    // kinds: a call on another class (`player.getInventory().add(item)`,
    // `npc.sendChat`, `npc.animate`, `player.setAttribute`: Java content) and
    // a ContentAPI function (`addItem(player, ...)`: Kotlin content), the
    // `api_*` members and the varp members. Live, a ContentAPI member runs
    // the ported ContentAPI body (world/content_api, checked by
    // content-api-oracle) over the live world; the recording host records it
    // as one ContentAPI call.

    /// `container.add(item)`: `add(item, true, -1)`.
    fn container_add(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        item: &Self::Item,
    ) -> dialogue::Result<bool>;
    /// `container.remove(item)`: the item's first slot, the update sent.
    fn container_remove(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        item: &Self::Item,
    ) -> dialogue::Result<bool>;
    /// `container.contains(id, amount)`.
    fn container_contains(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        id: i32,
        amount: i32,
    ) -> dialogue::Result<bool>;
    /// `container.containsItem(item)`.
    fn container_contains_item(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        item: &Self::Item,
    ) -> dialogue::Result<bool>;
    /// `container.freeSlots()`.
    fn container_free_slots(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
    ) -> dialogue::Result<i32>;
    /// `container.hasSpaceFor(item)`.
    fn container_has_space_for(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        item: &Self::Item,
    ) -> dialogue::Result<bool>;
    /// `container.getAmount(id)`.
    fn container_amount(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        id: i32,
    ) -> dialogue::Result<i32>;
    /// `container.get(slot)`: `None` for an empty slot or one outside the
    /// container.
    fn container_get(
        &mut self,
        player: &dialogue::NodeHandle,
        container: Container,
        slot: i32,
    ) -> dialogue::Result<Option<Self::Item>>;
    /// `entity.sendChat(text)`: the ForceChat mask.
    fn send_chat(&mut self, entity: Actor<'_, Self::Npc>, text: &str) -> dialogue::Result<bool>;
    /// `entity.animate(animation)`: `animator.animate(animation)`.
    fn animate(&mut self, entity: Actor<'_, Self::Npc>, animation: Anim) -> dialogue::Result<bool>;
    /// `entity.getAnimator().forceAnimation(animation)`.
    fn force_animation(
        &mut self,
        entity: Actor<'_, Self::Npc>,
        animation: Anim,
    ) -> dialogue::Result<()>;
    /// `entity.graphics(graphics)`: `animator.graphics(graphics)`.
    fn graphics(&mut self, entity: Actor<'_, Self::Npc>, graphics: Gfx) -> dialogue::Result<bool>;
    /// `entity.visualize(animation, graphics)` (either may be null).
    fn visualize(
        &mut self,
        entity: Actor<'_, Self::Npc>,
        animation: Option<Anim>,
        graphics: Option<Gfx>,
    ) -> dialogue::Result<bool>;
    /// `player.getAttribute(key)`: `None` when nothing is stored (a
    /// `"/save:"` prefix is ignored when reading). A value of another class
    /// (a location, an object) is `Cast`.
    fn attribute(
        &mut self,
        player: &dialogue::NodeHandle,
        key: &str,
    ) -> dialogue::Result<Option<Attr>>;
    /// `player.setAttribute(key, value)`: a `"/save:"` key is saved.
    fn put_attribute(
        &mut self,
        player: &dialogue::NodeHandle,
        key: &str,
        value: Attr,
    ) -> dialogue::Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute_key(
        &mut self,
        player: &dialogue::NodeHandle,
        key: &str,
    ) -> dialogue::Result<()>;
    /// `player.getSkills().addExperience(skill, experience)` (not a player
    /// modifier).
    fn add_experience(
        &mut self,
        player: &dialogue::NodeHandle,
        skill: i32,
        experience: f64,
    ) -> dialogue::Result<()>;

    /// ContentAPI `addItem(player, id, amount, container)`.
    fn api_add_item(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        amount: i32,
        container: ApiContainer,
    ) -> dialogue::Result<bool>;
    /// ContentAPI `removeItem(player, item, container)` (an `Item` or an id;
    /// the bank falls through to the secondary bank).
    fn api_remove_item(
        &mut self,
        player: &dialogue::NodeHandle,
        item: ItemArg<'_, Self::Item>,
        container: ApiContainer,
    ) -> dialogue::Result<bool>;
    /// ContentAPI `addItemOrDrop(player, id, amount)`.
    fn api_add_item_or_drop(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        amount: i32,
    ) -> dialogue::Result<()>;
    /// ContentAPI `inInventory(player, id, amount)`.
    fn api_in_inventory(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        amount: i32,
    ) -> dialogue::Result<bool>;
    /// ContentAPI `amountInInventory(player, id)`.
    fn api_amount_in_inventory(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
    ) -> dialogue::Result<i32>;
    /// ContentAPI `inBank(player, id, amount)`.
    fn api_in_bank(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        amount: i32,
    ) -> dialogue::Result<bool>;
    /// ContentAPI `amountInBank(player, id, includeSecondary)`.
    fn api_amount_in_bank(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        include_secondary: bool,
    ) -> dialogue::Result<i32>;
    /// ContentAPI `inEquipment(player, id, amount)`.
    fn api_in_equipment(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        amount: i32,
    ) -> dialogue::Result<bool>;
    /// ContentAPI `amountInEquipment(player, id)`.
    fn api_amount_in_equipment(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
    ) -> dialogue::Result<i32>;
    /// ContentAPI `hasAnItem(player, ids, checkInactiveBank, checkPOH)`: the
    /// found id (`ContainerisedItem.itemId` with a container, so
    /// `exists()`), or `None` for `ContainerisedItem(null, -1)`. The
    /// container itself is not handed back (no port removes through it yet).
    fn api_has_an_item(
        &mut self,
        player: &dialogue::NodeHandle,
        ids: &[i32],
        check_inactive_bank: bool,
        check_poh: bool,
    ) -> dialogue::Result<Option<i32>>;
    /// ContentAPI `freeSlots(player)`.
    fn api_free_slots(&mut self, player: &dialogue::NodeHandle) -> dialogue::Result<i32>;
    /// ContentAPI `hasSpaceFor(player, item)`.
    fn api_has_space_for(
        &mut self,
        player: &dialogue::NodeHandle,
        item: &Self::Item,
    ) -> dialogue::Result<bool>;
    /// ContentAPI `sendChat(entity, message, delay)` (a delay above -1
    /// queues a script).
    fn api_send_chat(
        &mut self,
        entity: Actor<'_, Self::Npc>,
        message: &str,
        delay: i32,
    ) -> dialogue::Result<()>;
    /// ContentAPI `animate(entity, anim, forced)`.
    fn api_animate(
        &mut self,
        entity: Actor<'_, Self::Npc>,
        animation: Anim,
        forced: bool,
    ) -> dialogue::Result<()>;
    /// ContentAPI `visualize(entity, anim, gfx)`.
    fn api_visualize(
        &mut self,
        entity: Actor<'_, Self::Npc>,
        animation: Anim,
        graphics: Gfx,
    ) -> dialogue::Result<()>;
    /// ContentAPI `getAttribute(entity, attribute, default)`: the stored
    /// value, else the default (`None`: null).
    fn api_get_attribute(
        &mut self,
        player: &dialogue::NodeHandle,
        key: &str,
        default: Option<Attr>,
    ) -> dialogue::Result<Option<Attr>>;
    /// ContentAPI `setAttribute(entity, attribute, value)`.
    fn api_set_attribute(
        &mut self,
        player: &dialogue::NodeHandle,
        key: &str,
        value: Attr,
    ) -> dialogue::Result<()>;
    /// ContentAPI `removeAttribute(entity, attribute)` (without `"/save:"`).
    fn api_remove_attribute(
        &mut self,
        player: &dialogue::NodeHandle,
        key: &str,
    ) -> dialogue::Result<()>;
    /// ContentAPI `getVarp(player, index)`.
    fn get_varp(&mut self, player: &dialogue::NodeHandle, index: i32) -> dialogue::Result<i32>;
    /// ContentAPI `setVarp(player, index, value, save)`.
    fn set_varp(
        &mut self,
        player: &dialogue::NodeHandle,
        index: i32,
        value: i32,
        save: bool,
    ) -> dialogue::Result<()>;
    /// ContentAPI `getVarbit(player, id)`.
    fn get_varbit(&mut self, player: &dialogue::NodeHandle, id: i32) -> dialogue::Result<i32>;
    /// ContentAPI `setVarbit(player, id, value, save)` (an unknown varbit is
    /// logged and ignored, as in the original).
    fn set_varbit(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
        value: i32,
        save: bool,
    ) -> dialogue::Result<()>;
    /// ContentAPI `openInterface(player, id)`.
    fn api_open_interface(
        &mut self,
        player: &dialogue::NodeHandle,
        id: i32,
    ) -> dialogue::Result<()>;
    /// ContentAPI `closeInterface(player)`.
    fn api_close_interface(&mut self, player: &dialogue::NodeHandle) -> dialogue::Result<()>;
    /// ContentAPI `sendMessage(player, message)` (split at 86).
    fn api_send_message(
        &mut self,
        player: &dialogue::NodeHandle,
        message: &str,
    ) -> dialogue::Result<()>;
    /// ContentAPI `rewardXP(player, skill, amount)`.
    fn api_reward_xp(
        &mut self,
        player: &dialogue::NodeHandle,
        skill: i32,
        amount: f64,
    ) -> dialogue::Result<()>;
    /// ContentAPI `getStatLevel(entity, skill)` of a player.
    fn api_get_stat_level(
        &mut self,
        player: &dialogue::NodeHandle,
        skill: i32,
    ) -> dialogue::Result<i32>;
    /// ContentAPI `getDynLevel(entity, skill)` of a player.
    fn api_get_dyn_level(
        &mut self,
        player: &dialogue::NodeHandle,
        skill: i32,
    ) -> dialogue::Result<i32>;
    /// ContentAPI `openNpcShop(player, npc)`.
    fn api_open_npc_shop(
        &mut self,
        player: &dialogue::NodeHandle,
        npc: i32,
    ) -> dialogue::Result<bool>;
}

/// `RandomFunction.random(maxValue)`: 0 for a bound of 0 or less, otherwise
/// one draw of `RANDOM.nextInt(maxValue)`.
pub fn random_below<H: Services>(host: &mut H, max: i32) -> dialogue::Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    host.random_next_int(max)
}

/// `RandomFunction.random(a, b)`: `Math.min(a, b) + random(|b - a|)`, the
/// difference wrapping as Java's int arithmetic does (`Math.abs` of
/// `Integer.MIN_VALUE` stays negative, so `random` answers 0).
pub fn random_between<H: Services>(host: &mut H, a: i32, b: i32) -> dialogue::Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    let drawn = if n == 0 { 0 } else { random_below(host, n)? };
    Ok(a.min(b).wrapping_add(drawn))
}

/// What every named refusal's message starts with: a call into a system
/// with no port that the live world refuses (docs/content-porting.md,
/// "Dead ends"). The live world closes a dialogue that reaches one
/// (`Live::end_refused_dialogue`).
pub const REFUSED: &str = "not ported in the live world: ";

/// The message of the failure DialoguePlugin's reflective `newInstance`
/// prints (`InvocationTargetException`, the constructor's failure wrapped)
/// for a class that does not override it.
pub const INVOCATION_TARGET: &str = "InvocationTargetException";

/// A named refusal: `what` is the original call and what it needs
/// (`"Skillcape.purchase (skillcape content)"`). Never answer such a call
/// with a fabricated success.
pub fn refused(what: &str) -> dialogue::Error {
    dialogue::Error::Binding(format!("{REFUSED}{what}"))
}

/// One ported scanned plugin class: what a module declares as
/// `pub const PORT: Port` (the generated registry reads it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port {
    /// The scanned class name (`scan.initializable`).
    pub class: &'static str,
    /// Its corpus: `oracle/<topic>` and `fixtures/<topic>`, checked by
    /// `cargo xtask <topic>-oracle --check` (CI: `oracle/ci.d/<topic>.toml`).
    pub topic: &'static str,
    /// Registered by the live world (`Live::install_ported`). Set by hand
    /// once the bodies are ported, the corpus has designed cases and
    /// replays, and the live Host answers are written
    /// (docs/content-porting.md, step 6): until then Talk-to keeps the named
    /// not_ported answer. The scaffold writes `false`, and the
    /// content_registry test fails while a live port's module keeps a "not
    /// ported yet" stub.
    pub live: bool,
}

/// Declares [`Host`], everything the ported content calls ([`Services`]
/// and each module's own `Host` trait), with its blanket implementation.
macro_rules! hosts {
    ($($port:path),* $(,)?) => {
        /// Everything the ported content calls: [`Services`] and each
        /// module's own `Host` trait.
        pub trait Host: Services $(+ $port)* {}
        impl<T: Services $(+ $port)*> Host for T {}
    };
}
include!(concat!(env!("OUT_DIR"), "/content_registry.rs"));

/// The dialogue plugins the live world registers: the classes of the
/// [`PORTS`] marked `live`.
pub fn live_dialogues() -> impl Iterator<Item = &'static str> {
    PORTS.iter().filter(|p| p.live).map(|p| p.class)
}

/// The live dialogue classes that the scanned class `scanned` registers from
/// its `newInstance` (`ClassScanner.definePlugin`, [`DEFINED_BY`]), in
/// module path order.
pub fn live_defined_by(scanned: &str) -> impl Iterator<Item = &'static str> + '_ {
    DEFINED_BY
        .iter()
        .filter(move |(class, by)| *by == scanned && live_dialogues().any(|c| c == *class))
        .map(|(class, _)| *class)
}

/// The InteractionListener classes the live world registers (the listener
/// kit): the classes of the [`LISTENERS`] marked `live`.
pub fn live_listeners() -> impl Iterator<Item = &'static str> {
    LISTENERS.iter().filter(|p| p.live).map(|p| p.class)
}

/// The NPC option handler plugins the live world registers
/// (`Live::install_ported`, ClassScanner's OPTION_HANDLER branch:
/// `newInstance(null)`), by scanned class name.
pub const LIVE_NPC_OPTION_HANDLERS: &[&str] = &[
    lumbridge::game_instructor::CLASS,
    misthalin::priest_in_peril_option_plugin::CLASS,
    draynor::vampire_slayer_plugin::CLASS,
    portsarim::port_sarim_plugin::CLASS,
    portsarim::wydin_dialogue::DOOR_CLASS,
    lumbridge::restless_ghost_plugin::CLASS,
    lumbridge::restless_ghost_plugin::SKULL_CLASS,
    lumbridge::restless_ghost_plugin::DROP_CLASS,
    draynor::draynor_manor_plugin::CLASS,
    draynor::draynor_manor_plugin::LEVER_CLASS,
    global::fishfood_plugin::CLASS,
    falador::falador_node_plugin::CLASS,
];

/// The option handler plugins a ported quest class defines from its
/// `newInstance` (`ClassScanner.definePlugin`): the live world runs their
/// `newInstance(null)` once the class scan is done (`Live::install_ported`).
pub const LIVE_QUEST_OPTION_HANDLERS: &[&str] = &[
    portsarim::pirates_treasure_plugin::CLASS,
    falador::bk_fortress_plugin::CABBAGE_CLASS,
    falador::bk_fortress_plugin::CLASS,
    varrock::shield_arrav_plugin::CLASS,
    varrock::shield_arrav_plugin::CERTIFICATE_CLASS,
    varrock::demon_slayer_plugin::CLASS,
    varrock::demon_slayer_plugin::DRAIN_CLASS,
];

/// A ported NPC option handler plugin (an OptionHandler whose
/// `newInstance` writes itself into NPC definitions): its registration and
/// its `handle(player, npc, option)`.
pub struct NpcOptionHandler<H: Host> {
    /// `getClass().getSimpleName()`.
    pub simple_name: &'static str,
    pub new_instance: fn(&mut H) -> dialogue::Result<()>,
    pub handle: fn(&mut H, &dialogue::NodeHandle, &H::Npc, &str) -> dialogue::Result<bool>,
}

/// The native port of a scanned NPC option handler class.
pub fn npc_option_handler<H: Host>(class: &str) -> Option<NpcOptionHandler<H>> {
    match class {
        lumbridge::game_instructor::CLASS => Some(NpcOptionHandler {
            simple_name: lumbridge::game_instructor::SIMPLE_NAME,
            new_instance: lumbridge::game_instructor::new_instance::<H>,
            handle: lumbridge::game_instructor::handle::<H>,
        }),
        misthalin::priest_in_peril_option_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: misthalin::priest_in_peril_option_plugin::SIMPLE_NAME,
            new_instance: misthalin::priest_in_peril_option_plugin::new_instance::<H>,
            handle: misthalin::priest_in_peril_option_plugin::handle_npc::<H>,
        }),
        draynor::vampire_slayer_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: draynor::vampire_slayer_plugin::SIMPLE_NAME,
            new_instance: draynor::vampire_slayer_plugin::new_instance::<H>,
            handle: draynor::vampire_slayer_plugin::handle_npc::<H>,
        }),
        portsarim::port_sarim_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: portsarim::port_sarim_plugin::SIMPLE_NAME,
            new_instance: portsarim::port_sarim_plugin::new_instance::<H>,
            handle: portsarim::port_sarim_plugin::handle_npc::<H>,
        }),
        portsarim::wydin_dialogue::DOOR_CLASS => Some(NpcOptionHandler {
            simple_name: portsarim::wydin_dialogue::DOOR_SIMPLE_NAME,
            new_instance: portsarim::wydin_dialogue::door_new_instance::<H>,
            handle: portsarim::wydin_dialogue::door_handle_npc::<H>,
        }),
        portsarim::pirates_treasure_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: portsarim::pirates_treasure_plugin::SIMPLE_NAME,
            new_instance: portsarim::pirates_treasure_plugin::new_instance::<H>,
            handle: portsarim::pirates_treasure_plugin::handle_npc::<H>,
        }),
        falador::falador_node_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: falador::falador_node_plugin::SIMPLE_NAME,
            new_instance: falador::falador_node_plugin::new_instance::<H>,
            handle: falador::falador_node_plugin::handle_npc::<H>,
        }),
        falador::bk_fortress_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: falador::bk_fortress_plugin::SIMPLE_NAME,
            new_instance: falador::bk_fortress_plugin::new_instance::<H>,
            handle: falador::bk_fortress_plugin::handle_npc::<H>,
        }),
        varrock::shield_arrav_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: varrock::shield_arrav_plugin::SIMPLE_NAME,
            new_instance: varrock::shield_arrav_plugin::new_instance::<H>,
            handle: varrock::shield_arrav_plugin::handle_npc::<H>,
        }),
        varrock::shield_arrav_plugin::CERTIFICATE_CLASS => Some(NpcOptionHandler {
            simple_name: varrock::shield_arrav_plugin::CERTIFICATE_SIMPLE_NAME,
            new_instance: varrock::shield_arrav_plugin::certificate_new_instance::<H>,
            handle: varrock::shield_arrav_plugin::certificate_handle_npc::<H>,
        }),
        varrock::demon_slayer_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: varrock::demon_slayer_plugin::SIMPLE_NAME,
            new_instance: varrock::demon_slayer_plugin::new_instance::<H>,
            handle: varrock::demon_slayer_plugin::handle_npc::<H>,
        }),
        // A UseWithHandler: its newInstance adds its use handler.
        varrock::demon_slayer_plugin::DRAIN_CLASS => Some(NpcOptionHandler {
            simple_name: varrock::demon_slayer_plugin::DRAIN_SIMPLE_NAME,
            new_instance: varrock::demon_slayer_plugin::drain_new_instance::<H>,
            handle: varrock::demon_slayer_plugin::drain_handle_npc::<H>,
        }),
        falador::bk_fortress_plugin::CABBAGE_CLASS => Some(NpcOptionHandler {
            simple_name: falador::bk_fortress_plugin::CABBAGE_SIMPLE_NAME,
            new_instance: falador::bk_fortress_plugin::cabbage_new_instance::<H>,
            handle: falador::bk_fortress_plugin::cabbage_handle_npc::<H>,
        }),
        lumbridge::restless_ghost_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: lumbridge::restless_ghost_plugin::SIMPLE_NAME,
            new_instance: lumbridge::restless_ghost_plugin::new_instance::<H>,
            handle: lumbridge::restless_ghost_plugin::handle_npc::<H>,
        }),
        // A UseWithHandler: its newInstance adds its use handlers.
        lumbridge::restless_ghost_plugin::SKULL_CLASS => Some(NpcOptionHandler {
            simple_name: lumbridge::restless_ghost_plugin::SKULL_SIMPLE_NAME,
            new_instance: lumbridge::restless_ghost_plugin::skull_new_instance::<H>,
            handle: lumbridge::restless_ghost_plugin::handle_npc::<H>,
        }),
        lumbridge::restless_ghost_plugin::DROP_CLASS => Some(NpcOptionHandler {
            simple_name: lumbridge::restless_ghost_plugin::DROP_SIMPLE_NAME,
            new_instance: lumbridge::restless_ghost_plugin::drop_new_instance::<H>,
            handle: lumbridge::restless_ghost_plugin::drop_handle_npc::<H>,
        }),
        // Scenery-only option handlers: their newInstance puts scenery
        // handlers (an NPC never reaches them).
        draynor::draynor_manor_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: draynor::draynor_manor_plugin::SIMPLE_NAME,
            new_instance: draynor::draynor_manor_plugin::new_instance::<H>,
            handle: draynor::draynor_manor_plugin::handle_npc::<H>,
        }),
        draynor::draynor_manor_plugin::LEVER_CLASS => Some(NpcOptionHandler {
            simple_name: draynor::draynor_manor_plugin::LEVER_SIMPLE_NAME,
            new_instance: draynor::draynor_manor_plugin::lever_new_instance::<H>,
            handle: draynor::draynor_manor_plugin::handle_npc::<H>,
        }),
        // A UseWithHandler of items on items: its newInstance adds them.
        global::fishfood_plugin::CLASS => Some(NpcOptionHandler {
            simple_name: global::fishfood_plugin::SIMPLE_NAME,
            new_instance: global::fishfood_plugin::new_instance::<H>,
            handle: draynor::draynor_manor_plugin::handle_npc::<H>,
        }),
        _ => None,
    }
}

/// A scenery node as a ported option handler receives it: the scenery's id
/// and location (the original's Scenery object; the live world finds the
/// object again by both).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneryRef {
    pub id: i32,
    pub at: [i32; 3],
}

/// A ported option handler plugin's scenery side: `handle(player, scenery,
/// option)` for the handler its `newInstance` put into scenery definitions
/// (the registration is its [`NpcOptionHandler`]'s `new_instance`, which
/// writes both kinds of definition).
pub struct SceneryOptionHandler<H: Host> {
    /// `getClass().getSimpleName()`.
    pub simple_name: &'static str,
    pub handle: fn(&mut H, &dialogue::NodeHandle, &SceneryRef, &str) -> dialogue::Result<bool>,
}

/// The native scenery side of a scanned option handler class.
pub fn scenery_option_handler<H: Host>(class: &str) -> Option<SceneryOptionHandler<H>> {
    match class {
        misthalin::priest_in_peril_option_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: misthalin::priest_in_peril_option_plugin::SIMPLE_NAME,
            handle: misthalin::priest_in_peril_option_plugin::handle_scenery::<H>,
        }),
        draynor::vampire_slayer_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: draynor::vampire_slayer_plugin::SIMPLE_NAME,
            handle: draynor::vampire_slayer_plugin::handle_scenery::<H>,
        }),
        portsarim::port_sarim_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: portsarim::port_sarim_plugin::SIMPLE_NAME,
            handle: portsarim::port_sarim_plugin::handle_scenery::<H>,
        }),
        portsarim::wydin_dialogue::DOOR_CLASS => Some(SceneryOptionHandler {
            simple_name: portsarim::wydin_dialogue::DOOR_SIMPLE_NAME,
            handle: portsarim::wydin_dialogue::door_handle_scenery::<H>,
        }),
        portsarim::pirates_treasure_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: portsarim::pirates_treasure_plugin::SIMPLE_NAME,
            handle: portsarim::pirates_treasure_plugin::handle_scenery::<H>,
        }),
        falador::falador_node_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: falador::falador_node_plugin::SIMPLE_NAME,
            handle: falador::falador_node_plugin::handle_scenery::<H>,
        }),
        varrock::shield_arrav_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: varrock::shield_arrav_plugin::SIMPLE_NAME,
            handle: varrock::shield_arrav_plugin::handle_scenery::<H>,
        }),
        varrock::demon_slayer_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: varrock::demon_slayer_plugin::SIMPLE_NAME,
            handle: varrock::demon_slayer_plugin::handle_scenery::<H>,
        }),
        falador::bk_fortress_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: falador::bk_fortress_plugin::SIMPLE_NAME,
            handle: falador::bk_fortress_plugin::handle_scenery::<H>,
        }),
        lumbridge::restless_ghost_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: lumbridge::restless_ghost_plugin::SIMPLE_NAME,
            handle: lumbridge::restless_ghost_plugin::handle_scenery::<H>,
        }),
        draynor::draynor_manor_plugin::CLASS => Some(SceneryOptionHandler {
            simple_name: draynor::draynor_manor_plugin::SIMPLE_NAME,
            handle: draynor::draynor_manor_plugin::handle_scenery::<H>,
        }),
        draynor::draynor_manor_plugin::LEVER_CLASS => Some(SceneryOptionHandler {
            simple_name: draynor::draynor_manor_plugin::LEVER_SIMPLE_NAME,
            handle: draynor::draynor_manor_plugin::lever_handle_scenery::<H>,
        }),
        _ => None,
    }
}

/// A ported option handler plugin's item side: `handle(player, item,
/// option)` for the handler its `newInstance` put into item definitions
/// (the item passed by its id).
pub struct ItemOptionHandler<H: Host> {
    /// `getClass().getSimpleName()`.
    pub simple_name: &'static str,
    pub handle: fn(&mut H, &dialogue::NodeHandle, i32, &str) -> dialogue::Result<bool>,
}

/// The native item side of a scanned or defined option handler class.
pub fn item_option_handler<H: Host>(class: &str) -> Option<ItemOptionHandler<H>> {
    match class {
        portsarim::pirates_treasure_plugin::CLASS => Some(ItemOptionHandler {
            simple_name: portsarim::pirates_treasure_plugin::SIMPLE_NAME,
            handle: portsarim::pirates_treasure_plugin::handle_item::<H>,
        }),
        varrock::shield_arrav_plugin::CLASS => Some(ItemOptionHandler {
            simple_name: varrock::shield_arrav_plugin::SIMPLE_NAME,
            handle: varrock::shield_arrav_plugin::handle_item::<H>,
        }),
        falador::bk_fortress_plugin::CLASS => Some(ItemOptionHandler {
            simple_name: falador::bk_fortress_plugin::SIMPLE_NAME,
            handle: falador::bk_fortress_plugin::handle_item::<H>,
        }),
        lumbridge::restless_ghost_plugin::DROP_CLASS => Some(ItemOptionHandler {
            simple_name: lumbridge::restless_ghost_plugin::DROP_SIMPLE_NAME,
            handle: lumbridge::restless_ghost_plugin::drop_handle::<H>,
        }),
        _ => None,
    }
}

/// A ported UseWithHandler's `handle(event)` of an item used on a scenery:
/// the player, the used item's id and the scenery.
pub type UseWithScenery<H> =
    fn(&mut H, &dialogue::NodeHandle, i32, &SceneryRef) -> dialogue::Result<bool>;

/// The native side of a ported UseWithHandler class (items on scenery).
pub fn use_with_handler<H: Host>(class: &str) -> Option<UseWithScenery<H>> {
    match class {
        lumbridge::restless_ghost_plugin::SKULL_CLASS => {
            Some(|h, p, _, with| lumbridge::restless_ghost_plugin::skull_handle::<H>(h, p, with))
        }
        falador::bk_fortress_plugin::CABBAGE_CLASS => {
            Some(falador::bk_fortress_plugin::cabbage_handle::<H>)
        }
        varrock::demon_slayer_plugin::DRAIN_CLASS => {
            Some(|h, p, _, with| varrock::demon_slayer_plugin::drain_handle::<H>(h, p, with))
        }
        _ => None,
    }
}

/// A ported UseWithHandler's `handle(event)` of an item used on an item:
/// the player, the used item's id and the base item's id.
pub type UseWithItem<H> = fn(&mut H, &dialogue::NodeHandle, i32, i32) -> dialogue::Result<bool>;

/// The native side of a ported UseWithHandler class (items on items).
pub fn use_item_handler<H: Host>(class: &str) -> Option<UseWithItem<H>> {
    match class {
        global::fishfood_plugin::CLASS => Some(global::fishfood_plugin::handle::<H>),
        varrock::shield_arrav_plugin::CERTIFICATE_CLASS => {
            Some(varrock::shield_arrav_plugin::certificate_handle::<H>)
        }
        _ => None,
    }
}

/// The `DigAction` (DigSpadeHandler's registry) a ported option handler
/// class registers, by that class: its `run(player)`.
pub fn dig_action<H: Host>(
    class: &str,
) -> Option<fn(&mut H, &dialogue::NodeHandle) -> dialogue::Result<()>> {
    match class {
        portsarim::pirates_treasure_plugin::CLASS => {
            Some(portsarim::pirates_treasure_plugin::dig::<H>)
        }
        _ => None,
    }
}

/// A ported ComponentPlugin a ported class defines (`ClassScanner.definePlugin`):
/// its `newInstance(null)` (which sets it on its component definitions) and
/// its `handle(player, component, opcode, button, slot, itemId)`.
pub struct ComponentPluginPort<H: Host> {
    pub new_instance: fn(&mut H) -> dialogue::Result<()>,
    /// `handle(player, component, opcode, button, slot, itemId)`: the
    /// component's id and the other arguments in order.
    #[allow(clippy::type_complexity)]
    pub handle: fn(&mut H, &dialogue::NodeHandle, [i32; 5]) -> dialogue::Result<bool>,
}

/// The native port of a ComponentPlugin class, by class name.
pub fn component_plugin<H: Host>(class: &str) -> Option<ComponentPluginPort<H>> {
    match class {
        minigame::elnock_inquisitor_dialogue::HANDLER_CLASS => Some(ComponentPluginPort {
            new_instance: minigame::elnock_inquisitor_dialogue::handler_new_instance::<H>,
            handle: |h, p, [_, _, button, _, _]| {
                minigame::elnock_inquisitor_dialogue::handler_handle(h, p, button)
            },
        }),
        _ => None,
    }
}
