//! The Grand Exchange in the live world (`world::grand_exchange`,
//! docs/grand-exchange.md): `GrandExchange.startup()` (GEDB over the world's
//! `paths.eco_data` directory, then `boot()`), GEAutoStock, StockMarket's and
//! ExchangeItemSets' InterfaceListeners, the GrandExchangeInterface
//! ComponentPlugin, PacketProcessor's `GESetOfferItem` branch, the
//! GrandExchangeRecords login listener and PersistPlayer hook, the
//! GrandExchangeTimer on every player, GrandExchangePlugin's NPC and booth
//! options, and the "GE Update Worker".
//!
//! [`GeHost`] is `grand_exchange::Host` over [`Inner`]. The one service that
//! needs the dialogue interpreter (`sendInputDialogue`) is recorded and made
//! by the live world right after the GE call returns ([`Pending`]).
//!
//! Differences from the original, all of them scheduling:
//! - The worker is not a thread: `exchange::run_worker` runs on the world
//!   thread right after each GE call that queued an offer (and once per tick
//!   while offers are queued), so an offer is matched before the call that
//!   placed it returns to the player.
//! - The GE's pulses (GrandExchangeInterface's one-tick pulse, the cheat
//!   pulse) run from the world's tick ([`Live::ge_tick`]), not from the
//!   world's pulse runner.
//! - GrandExchangeTimer runs every 500 ticks per player from the same tick
//!   hook, not from the player's TimerManager.
//! - ExchangeItemSets' inventory listener is marked by an inventory change
//!   made outside the GE and redrawn at the end of that tick.
use super::{P, host::Live, inner::Inner, now_millis};
use crate::{
    definitions::item::Registry as Items,
    inventory::{
        self as inv,
        container::{Container, Event, Factory},
        container_listener::Handle as Listener,
    },
    player::ironman,
    world::{
        component_objects::Plugin,
        drop_tables::LogLevel,
        grand_exchange::{
            self as ge, Error, Exchange, GuideType, InputScript, Kind, Offer, Param, Pulse,
            Records, Result, exchange, interface, records, sets_interface, stock_market,
        },
        input_prompt::InputType,
        interface_listeners::{self, Button, Callback},
        interfaces::{self, CloseEvent, Handle as Component, Manager},
        player_walk::NodeHandle,
    },
};
use rs09_protocol::game::Frame;
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// The class names the scan lists for the GE's hooks.
pub const RECORDS_CLASS: &str = "core.game.ge.GrandExchangeRecords";
pub const EXCHANGE_CLASS: &str = "core.game.ge.GrandExchange";
pub const AUTOSTOCK_CLASS: &str = "core.game.ge.GEAutoStock";
pub const PLUGIN_CLASS: &str = "content.region.misthalin.varrock.handlers.GrandExchangePlugin";
pub const NPC_PLUGIN_CLASS: &str =
    "content.region.misthalin.varrock.handlers.GrandExchangePlugin$GENPCPlugin";
/// `Repository.GE_NEWS_MUTE_ATTRIBUTE`.
const NEWS_MUTE: &str = "/save:ge:news-mute";
/// The Grand Exchange booth.
pub const BOOTH: i32 = 28089;
/// The clerks.
pub const CLERKS: [i32; 4] = [6528, 6529, 6530, 6531];
/// The guide price tutors, with their option and guide.
pub const GUIDES: [(i32, &str, GuideType); 5] = [
    (6527, "info-combat", GuideType::WeaponsAndArmour),
    (6526, "info-logs", GuideType::Logs),
    (6525, "info-runes", GuideType::Runes),
    (6524, "info-herbs", GuideType::Herbs),
    (6523, "info-ores", GuideType::Ores),
];

/// The PersistPlayer hook index of GrandExchangeRecords in the scan.
pub fn hook_index() -> Option<usize> {
    crate::startup::scan::section("listeners.persistPlayer")
        .iter()
        .position(|class| *class == RECORDS_CLASS)
}

/// A player's GE attributes ("ge-records", "ge-temp", "ge-index",
/// "guide-price", "container-key", "ge-listener").
#[derive(Default)]
pub struct Attributes {
    records: Option<Records>,
    temp: Option<Offer>,
    index: Option<i32>,
    guide: Option<GuideType>,
    container_key: Option<i32>,
    sets: Option<Listener>,
    /// The tick the player's GrandExchangeTimer runs next.
    timer: i32,
}

/// The GE state the live world keeps (in [`Inner`]).
#[derive(Default)]
pub struct GeState {
    /// `GrandExchange.startup()` ran.
    pub installed: bool,
    /// `ServerConstants` the GE reads.
    pub cheater: bool,
    pub bots_influence: bool,
    pub botstock_limit: i32,
    pub autostock: bool,
    pub data_path: Option<String>,
    /// `CS2Mapping.forId(1089)` (the item sets' descriptions).
    pub sets_mapping: Option<HashMap<i32, String>>,
    /// By player node.
    pub players: BTreeMap<usize, Attributes>,
    /// Submitted pulses: the tick they run next and the pulse.
    pub pulses: Vec<(i32, Pulse)>,
    /// The save file's "ge-history" section, parsed once the world is
    /// reachable (`parsePlayer` reads the database), by player node.
    pub pending_parse: BTreeMap<usize, rs09_game_core::java_json::Json>,
}

/// A service that needs the dialogue interpreter, made after the GE call.
pub enum Pending {
    Input(P, InputType, String, InputScript),
}

fn service(e: impl std::fmt::Debug) -> Error {
    Error::Service(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Service(format!(
        "not ported in the live world: {what}"
    )))
}

pub struct GeHost<'a> {
    pub inner: &'a mut Inner,
    pub pending: Vec<Pending>,
}

impl<'a> GeHost<'a> {
    pub fn new(inner: &'a mut Inner) -> Self {
        Self {
            inner,
            pending: Vec::new(),
        }
    }
    fn p(&self, owner: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&owner.node) {
            Ok(P(owner.clone()))
        } else {
            Err(Error::ClassCast)
        }
    }
    fn attrs(&mut self, owner: &NodeHandle) -> Result<&mut Attributes> {
        self.p(owner)?;
        Ok(self.inner.ge.players.entry(owner.node).or_default())
    }
    fn attrs_ref(&self, owner: &NodeHandle) -> Option<&Attributes> {
        self.inner.ge.players.get(&owner.node)
    }
    /// An interface manager service with the player as the context's current.
    fn ui<T>(
        &mut self,
        owner: &NodeHandle,
        f: impl FnOnce(&mut Inner) -> interfaces::Result<T>,
    ) -> Result<T> {
        let p = self.p(owner)?;
        let previous = self.inner.current.replace(p);
        let result = f(self.inner);
        self.inner.current = previous;
        result.map_err(Into::into)
    }
    fn active_player(&self, uid: i32) -> Option<NodeHandle> {
        self.inner
            .players
            .values()
            .find(|slot| slot.uid == uid && slot.active)
            .map(|slot| slot.canonical.owner.clone())
    }
}

impl ge::Host for GeHost<'_> {
    fn exchange(&mut self) -> Result<Exchange> {
        Ok(self.inner.interface_container.exchange.clone())
    }
    fn definitions(&mut self) -> Result<Arc<Items>> {
        Ok(self.inner.items.clone())
    }
    fn definition_order(&mut self) -> Result<Vec<i32>> {
        Ok(ge::db::definition_map_order(
            self.inner.items.definitions().keys().copied().collect(),
        ))
    }
    fn factory(&mut self) -> Result<Factory> {
        Ok(Factory {
            null_item: self.inner.factory.null_item.clone(),
        })
    }
    fn now(&mut self) -> Result<i64> {
        Ok(now_millis())
    }
    fn cheater(&mut self) -> Result<bool> {
        Ok(self.inner.ge.cheater)
    }
    fn bots_influence_price_index(&mut self) -> Result<bool> {
        Ok(self.inner.ge.bots_influence)
    }
    fn botstock_limit(&mut self) -> Result<i32> {
        Ok(self.inner.ge.botstock_limit)
    }
    fn autostock_enabled(&mut self) -> Result<bool> {
        Ok(self.inner.ge.autostock)
    }
    fn data_path(&mut self) -> Result<Option<String>> {
        Ok(self.inner.ge.data_path.clone())
    }
    fn read_file(&mut self, path: &str) -> Result<String> {
        std::fs::read_to_string(path).map_err(|_| Error::File)
    }
    fn log(&mut self, level: LogLevel, message: &str) -> Result<()> {
        self.inner
            .log_line(format!("[GrandExchange] {level:?} {message}"));
        Ok(())
    }
    fn log_ge(&mut self, message: &str) -> Result<()> {
        self.inner.log_line(format!("[GE] {message}"));
        Ok(())
    }
    fn statement(&mut self, _: Kind, _: &str, _: &[Param]) -> Result<()> {
        Ok(())
    }
    fn interface_listeners(&mut self) -> Result<interface_listeners::Registry> {
        Ok(self.inner.interface_listeners.clone())
    }
    fn start_worker(&mut self) -> Result<()> {
        // The worker runs on the world thread (the module's notes).
        Ok(())
    }
    fn submit_pulse(&mut self, pulse: Pulse) -> Result<()> {
        let due = self.inner.ticks + pulse.delay();
        self.inner.ge.pulses.push((due, pulse));
        Ok(())
    }
    fn news(&mut self, text: &str) -> Result<()> {
        // Repository.sendGrandExchangeNews: every player without the mute
        // attribute, when global chat is enabled.
        if !self.inner.settings.global_chat {
            return Ok(());
        }
        let players: Vec<P> = self
            .inner
            .players
            .values()
            .filter(|slot| slot.active)
            .map(|slot| P(slot.canonical.owner.clone()))
            .collect();
        let line = format!("<img=12><col=CC6600>News: {text}");
        for p in players {
            let muted = self
                .inner
                .canonical(&p)
                .player
                .attributes()
                .boolean(NEWS_MUTE, false)
                .unwrap_or(false);
            if !muted {
                self.inner.message(&p, &line).map_err(service)?;
            }
        }
        Ok(())
    }
    fn discord_new_offer(&mut self, _: bool, _: i32, _: i32, _: i32, _: &str) -> Result<()> {
        // Discord.postNewOffer: no webhook is configured in this world, so
        // the original returns at its URL check.
        Ok(())
    }
    fn details_uid(&mut self, username: &str) -> Result<i32> {
        refuse(&format!(
            "PlayerDetails.getDetails({username}) (artificial players' shared account)"
        ))
    }
    fn player_by_uid(&mut self, uid: i32) -> Result<Option<NodeHandle>> {
        Ok(self.active_player(uid))
    }
    fn player_by_account(&mut self, uid: i32) -> Result<Option<NodeHandle>> {
        Ok(self.active_player(uid))
    }
    fn examine(&mut self, id: i32) -> Result<String> {
        let definition = self.inner.items.for_id(id);
        crate::world::packet_handlers::examine::item_examine_text(&definition, |s| s.to_lowercase())
            .map_err(service)
    }
    fn cs2_mapping(&mut self, mapping: i32, key: i32) -> Result<Option<Option<String>>> {
        if mapping != 1089 {
            return refuse(&format!("CS2Mapping.forId({mapping})"));
        }
        Ok(self
            .inner
            .ge
            .sets_mapping
            .as_ref()
            .map(|map| map.get(&key).cloned()))
    }
    fn uid(&mut self, p: &NodeHandle) -> Result<i32> {
        let p = self.p(p)?;
        Ok(self.inner.slot(&p).uid)
    }
    fn username(&mut self, p: &NodeHandle) -> Result<String> {
        let p = self.p(p)?;
        Ok(self.inner.slot(&p).name.clone())
    }
    fn artificial(&mut self, p: &NodeHandle) -> Result<bool> {
        self.p(p)?;
        Ok(false)
    }
    fn inventory(&mut self, p: &NodeHandle) -> Result<Container> {
        let p = self.p(p)?;
        Ok(self.inner.canonical(&p).player.inventory())
    }
    fn ironman(&mut self, p: &NodeHandle) -> Result<ironman::Manager> {
        let p = self.p(p)?;
        Ok(self.inner.canonical(&p).player.ironman())
    }
    fn interface_manager(&mut self, p: &NodeHandle) -> Result<Manager> {
        let p = self.p(p)?;
        Ok(self.inner.canonical(&p).player.manager())
    }
    fn pin_unlocked(&mut self, p: &NodeHandle) -> Result<bool> {
        let p = self.p(p)?;
        Ok(self.inner.canonical(&p).player.bank_pin().is_unlocked())
    }
    fn pin_open(&mut self, _: &NodeHandle, _: i32) -> Result<()> {
        refuse("the bank PIN entry interface (BankPinManager.openType)")
    }
    fn records(&mut self, p: &NodeHandle) -> Result<Option<Records>> {
        Ok(self.attrs_ref(p).and_then(|a| a.records.clone()))
    }
    fn set_records(&mut self, p: &NodeHandle, records: Records) -> Result<()> {
        self.attrs(p)?.records = Some(records);
        Ok(())
    }
    fn temp_offer(&mut self, p: &NodeHandle) -> Result<Option<Offer>> {
        Ok(self.attrs_ref(p).and_then(|a| a.temp.clone()))
    }
    fn set_temp_offer(&mut self, p: &NodeHandle, offer: Offer) -> Result<()> {
        self.attrs(p)?.temp = Some(offer);
        Ok(())
    }
    fn remove_temp_offer(&mut self, p: &NodeHandle) -> Result<()> {
        self.attrs(p)?.temp = None;
        Ok(())
    }
    fn ge_index(&mut self, p: &NodeHandle, default: i32) -> Result<i32> {
        Ok(self.attrs_ref(p).and_then(|a| a.index).unwrap_or(default))
    }
    fn set_ge_index(&mut self, p: &NodeHandle, index: i32) -> Result<()> {
        self.attrs(p)?.index = Some(index);
        Ok(())
    }
    fn guide_price(&mut self, p: &NodeHandle) -> Result<Option<GuideType>> {
        Ok(self.attrs_ref(p).and_then(|a| a.guide))
    }
    fn set_guide_price(&mut self, p: &NodeHandle, kind: GuideType) -> Result<()> {
        self.attrs(p)?.guide = Some(kind);
        Ok(())
    }
    fn container_key(&mut self, p: &NodeHandle, default: i32) -> Result<i32> {
        Ok(self
            .attrs_ref(p)
            .and_then(|a| a.container_key)
            .unwrap_or(default))
    }
    fn set_container_key(&mut self, p: &NodeHandle, key: i32) -> Result<()> {
        self.attrs(p)?.container_key = Some(key);
        Ok(())
    }
    fn remove_container_key(&mut self, p: &NodeHandle) -> Result<()> {
        self.attrs(p)?.container_key = None;
        Ok(())
    }
    fn sets_listener(&mut self, p: &NodeHandle) -> Result<Option<Listener>> {
        Ok(self.attrs_ref(p).and_then(|a| a.sets.clone()))
    }
    fn set_sets_listener(&mut self, p: &NodeHandle, listener: Listener) -> Result<()> {
        self.attrs(p)?.sets = Some(listener);
        Ok(())
    }
    fn remove_sets_listener(&mut self, p: &NodeHandle) -> Result<()> {
        self.attrs(p)?.sets = None;
        Ok(())
    }
    fn message(&mut self, p: &NodeHandle, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.inner.message(&p, text).map_err(service)
    }
    fn content_message(&mut self, p: &NodeHandle, text: &str) -> Result<()> {
        // ContentAPI.sendMessage: player.sendMessages(*splitLines(message, 86)).
        let p = self.p(p)?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let lines = crate::world::plain_dialogue::split_lines(&units, 86).map_err(service)?;
        for line in lines {
            self.inner
                .message(&p, &String::from_utf16_lossy(&line))
                .map_err(service)?;
        }
        Ok(())
    }
    fn notify(&mut self, p: &NodeHandle, text: &str) -> Result<()> {
        // ContentAPI.notify: sendMessage with the notification prefix.
        let p = self.p(p)?;
        self.inner
            .message(&p, &format!("<col=8B0000>{text}"))
            .map_err(service)
    }
    fn send(&mut self, p: &NodeHandle, frame: Frame) -> Result<()> {
        let p = self.p(p)?;
        self.inner.queue_native(&p, frame);
        Ok(())
    }
    fn set_varp(&mut self, p: &NodeHandle, id: i32, value: i32) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::set_varp(inner, id, value))
    }
    fn audio(&mut self, p: &NodeHandle, id: i32) -> Result<()> {
        // playAudio(player, id): delay 0, one loop.
        let p = self.p(p)?;
        self.inner
            .queue_native(&p, rs09_protocol::game::updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn jingle(&mut self, p: &NodeHandle, id: i32) -> Result<()> {
        // ContentAPI.playJingle: the secondary MusicPacket.
        let p = self.p(p)?;
        self.inner
            .queue_native(&p, super::tabs::music_frame(id, true));
        Ok(())
    }
    fn input_dialogue(
        &mut self,
        p: &NodeHandle,
        kind: InputType,
        prompt: &str,
        script: InputScript,
    ) -> Result<()> {
        let p = self.p(p)?;
        self.pending
            .push(Pending::Input(p, kind, prompt.into(), script));
        Ok(())
    }
    fn listener_update(
        &mut self,
        listener: Listener,
        container: &mut Container,
        event: Event,
    ) -> Result<()> {
        let Some(receiver) = listener.value::<inv::listener::Listener>() else {
            return refuse("a container listener other than the inventory's and the GE's");
        };
        let owner = receiver.owner().ok_or(Error::Null)?;
        let p = self.p(&owner)?;
        let player = self.inner.canonical(&p).player.clone();
        let inner = &mut *self.inner;
        let result = player.apply(
            &mut inner.state,
            &mut inner.frames,
            now_millis,
            |_, _, context| receiver.update_event(context, container, Some(&event)),
        );
        inner.drain(&p);
        result.map_err(Into::into)
    }
    fn listener_refresh(&mut self, listener: Listener, container: &mut Container) -> Result<()> {
        let Some(receiver) = listener.value::<inv::listener::Listener>() else {
            return refuse("a container listener other than the inventory's and the GE's");
        };
        let owner = receiver.owner().ok_or(Error::Null)?;
        let p = self.p(&owner)?;
        let player = self.inner.canonical(&p).player.clone();
        let inner = &mut *self.inner;
        let result = player.apply(
            &mut inner.state,
            &mut inner.frames,
            now_millis,
            |_, _, context| receiver.refresh(context, container),
        );
        inner.drain(&p);
        result.map_err(Into::into)
    }
    fn other_listener(
        &mut self,
        p: &NodeHandle,
        callback: Callback,
        component: &Component,
        _: Option<Button>,
    ) -> Result<bool> {
        // An open or close listener of another class reached through the
        // GE's interface context: BankInterface's and the shop's run; any
        // other is refused, never skipped.
        self.ui(p, |inner| {
            if let Some(result) = inner.bank_open_listener(&callback, component) {
                return result;
            }
            if let Some(result) = inner.shop_open_listener(&callback) {
                return result;
            }
            Err(interfaces::Error::Binding(format!(
                "not ported in the live world: an interface listener of {} through the GE's interface context",
                component.read().id
            )))
        })
    }
    fn ui_validate(&mut self, p: &NodeHandle, m: &Manager) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::validate_manager(inner, m))
    }
    fn ui_component(&mut self, p: &NodeHandle, id: i32) -> Result<Component> {
        self.ui(p, |inner| interfaces::Context::component(inner, id))
    }
    fn ui_resizable(&mut self, p: &NodeHandle) -> Result<bool> {
        self.ui(p, interfaces::Context::resizable)
    }
    fn ui_log(&mut self, p: &NodeHandle, text: String) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::log(inner, text))
    }
    fn ui_plugin_open(&mut self, p: &NodeHandle, plugin: Plugin, c: &Component) -> Result<()> {
        self.ui(p, |inner| {
            interfaces::Context::plugin_open(inner, plugin, c)
        })
    }
    fn ui_close_event(&mut self, p: &NodeHandle, event: CloseEvent, c: &Component) -> Result<bool> {
        self.ui(p, |inner| interfaces::Context::close_event(inner, event, c))
    }
    fn ui_dispatch_open(&mut self, p: &NodeHandle, c: Component) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::dispatch_open(inner, c))
    }
    fn ui_dispatch_close(&mut self, p: &NodeHandle, c: Option<Component>) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::dispatch_close(inner, c))
    }
    fn ui_set_varp(&mut self, p: &NodeHandle, id: i32, value: i32) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::set_varp(inner, id, value))
    }
    fn ui_weapon_extension(&mut self, p: &NodeHandle) -> Result<Option<Component>> {
        self.ui(p, interfaces::Context::weapon_extension)
    }
    fn ui_create_weapon(&mut self, p: &NodeHandle) -> Result<Component> {
        self.ui(p, interfaces::Context::create_weapon)
    }
    fn ui_add_weapon(&mut self, p: &NodeHandle, c: Component) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::add_weapon(inner, c))
    }
    fn ui_spellbook(&mut self, p: &NodeHandle) -> Result<i32> {
        self.ui(p, interfaces::Context::spellbook)
    }
    fn ui_has_familiar(&mut self, p: &NodeHandle) -> Result<bool> {
        self.ui(p, interfaces::Context::has_familiar)
    }
    fn ui_friends_component(&mut self, p: &NodeHandle) -> Result<Component> {
        self.ui(p, interfaces::Context::friends_component)
    }
    fn ui_autocast(&mut self, p: &NodeHandle) -> Result<Option<usize>> {
        self.ui(p, interfaces::Context::autocast)
    }
    fn ui_auto_spell_id(
        &mut self,
        p: &NodeHandle,
        weapon: &Component,
        spell: usize,
    ) -> Result<i32> {
        self.ui(p, |inner| {
            interfaces::Context::auto_spell_id(inner, weapon, spell)
        })
    }
    fn ui_select_auto_spell(&mut self, p: &NodeHandle, weapon: &Component, id: i32) -> Result<()> {
        self.ui(p, |inner| {
            interfaces::Context::select_auto_spell(inner, weapon, id)
        })
    }
    fn ui_window_mode(&mut self, p: &NodeHandle) -> Result<i32> {
        self.ui(p, interfaces::Context::window_mode)
    }
    fn ui_set_window_mode(&mut self, p: &NodeHandle, mode: i32) -> Result<()> {
        self.ui(p, |inner| interfaces::Context::set_window_mode(inner, mode))
    }
    fn ui_tutorial_complete(&mut self, p: &NodeHandle) -> Result<bool> {
        self.ui(p, interfaces::Context::tutorial_complete)
    }
    fn ui_tutorial_tabs(&mut self, p: &NodeHandle) -> Result<()> {
        self.ui(p, interfaces::Context::tutorial_tabs)
    }
    fn ui_has_runscript(&mut self, p: &NodeHandle) -> Result<bool> {
        self.ui(p, interfaces::Context::has_runscript)
    }
    fn ui_remove_runscript(&mut self, p: &NodeHandle) -> Result<()> {
        self.ui(p, interfaces::Context::remove_runscript)
    }
    fn ui_set_unclosable(&mut self, p: &NodeHandle, value: bool) -> Result<()> {
        self.ui(p, |inner| {
            interfaces::Context::set_unclosable_attribute(inner, value)
        })
    }
    fn ui_unclosable(&mut self, p: &NodeHandle) -> Result<bool> {
        self.ui(p, interfaces::Context::unclosable_attribute)
    }
}

impl Inner {
    /// `InterfaceListeners.runOpen`/`runClose` for one of the GE's callbacks
    /// (`onOpen`/`onClose` of 105 and 389, `onClose(645)`); `None` for
    /// another's.
    pub fn ge_open_listener(&mut self, callback: &Callback) -> Option<interfaces::Result<bool>> {
        enum Which {
            MarketOpen,
            MarketClose,
            SearchOpen,
            SearchClose,
            SetsClose,
        }
        let which = if callback.value::<ge::MarketOpen>().is_some() {
            Which::MarketOpen
        } else if callback.value::<ge::MarketClose>().is_some() {
            Which::MarketClose
        } else if callback.value::<ge::SearchOpen>().is_some() {
            Which::SearchOpen
        } else if callback.value::<ge::SearchClose>().is_some() {
            Which::SearchClose
        } else if callback.value::<ge::SetsClose>().is_some() {
            Which::SetsClose
        } else {
            return None;
        };
        let p = self.current.clone()?;
        let owner = p.0.clone();
        let mut host = GeHost::new(self);
        let result = match which {
            Which::MarketOpen => stock_market::market_open(&mut host, &owner),
            Which::MarketClose => stock_market::market_close(&mut host, &owner),
            Which::SearchOpen => stock_market::search_open(&mut host, &owner),
            Which::SearchClose => stock_market::search_close(&mut host, &owner),
            Which::SetsClose => sets_interface::sets_close(&mut host, &owner),
        };
        if !host.pending.is_empty() {
            return Some(Err(interfaces::Error::Binding(
                "a GE open or close listener asked for an input dialogue".into(),
            )));
        }
        Some(result.map_err(Into::into))
    }
}

impl Live {
    /// A GE call with the live world, the worker over what it queued, then
    /// what it asked of the dialogue interpreter.
    pub fn ge_call<T>(&mut self, f: impl FnOnce(&mut GeHost<'_>) -> Result<T>) -> Result<T> {
        if !self.inner.ge.installed {
            return Err(Error::Service(
                "not ported in the live world: the Grand Exchange is not started".into(),
            ));
        }
        let mut host = GeHost::new(&mut self.inner);
        let result = f(&mut host);
        // The "GE Update Worker": the offers this call queued.
        let worker = run_worker(&mut host);
        let pending = std::mem::take(&mut host.pending);
        self.drain_all();
        if let Err(e) = worker {
            self.inner
                .log_line(format!("GE Update Worker stopped: {e:?}"));
        }
        let value = result?;
        for request in pending {
            match request {
                Pending::Input(p, kind, prompt, script) => {
                    self.ge_prompt(&p, kind, &prompt, script)
                        .map_err(service)?;
                }
            }
        }
        Ok(value)
    }

    /// A 105 or 107 button (`on(105)`, `on(107)`).
    pub fn ge_button(
        &mut self,
        callback: &Callback,
        owner: &NodeHandle,
        button: Button,
    ) -> Option<interfaces::Result<bool>> {
        let market = callback.value::<ge::MarketButtons>().is_some();
        let side = callback.value::<ge::SideButtons>().is_some();
        if !market && !side {
            return None;
        }
        let result = self.ge_call(|host| {
            if market {
                stock_market::market_button(host, owner, button)
            } else {
                stock_market::side_button(host, owner, button)
            }
        });
        Some(result.map_err(Into::into))
    }

    /// GrandExchangeInterface.handle on 109, 389, 642, 644 and 645.
    pub fn ge_plugin_button(
        &mut self,
        owner: &NodeHandle,
        component: &Component,
        b: Button,
    ) -> interfaces::Result<bool> {
        self.ge_call(|host| {
            interface::handle(
                host,
                interface::ButtonPulse {
                    player: owner.clone(),
                    component: component.clone(),
                    opcode: b.opcode,
                    button: b.button,
                    slot: b.slot,
                    item: b.item,
                },
            )
        })
        .map_err(Into::into)
    }

    /// PacketProcessor's `GESetOfferItem` branch.
    pub fn ge_set_offer_item(&mut self, p: &P, item: i32) -> std::result::Result<(), String> {
        let owner = p.0.clone();
        self.ge_call(|host| stock_market::set_offer_item(host, &owner, item))
            .map_err(|e| format!("GESetOfferItem: {e:?}"))
    }

    /// A GE input prompt's answer (`stock_market::run_input`).
    pub fn ge_input(
        &mut self,
        script: &InputScript,
        value: &crate::world::input_prompt::Response,
    ) -> Result<()> {
        self.ge_call(|host| stock_market::run_input(host, script, value))
    }

    /// `StockMarket.openFor(player)`.
    pub fn ge_open_stock_market(&mut self, p: &P) -> std::result::Result<(), String> {
        let owner = p.0.clone();
        self.ge_call(|host| stock_market::open_for(host, &owner))
            .map_err(|e| format!("StockMarket.openFor: {e:?}"))
    }
    /// `GrandExchangeRecords.getInstance(player).openCollectionBox()`.
    pub fn ge_open_collection_box(&mut self, p: &P) -> std::result::Result<(), String> {
        let owner = p.0.clone();
        self.ge_call(|host| {
            let records = records::get_instance(host, Some(&owner))?;
            records::open_collection_box(host, &records)
        })
        .map_err(|e| format!("openCollectionBox: {e:?}"))
    }
    /// `GrandExchangeRecords.getInstance(player).openHistoryLog(player)`.
    pub fn ge_open_history_log(&mut self, p: &P) -> std::result::Result<(), String> {
        let owner = p.0.clone();
        self.ge_call(|host| {
            let records = records::get_instance(host, Some(&owner))?;
            records::open_history_log(host, &records, &owner)
        })
        .map_err(|e| format!("openHistoryLog: {e:?}"))
    }
    /// `ExchangeItemSets.openFor(player)`.
    pub fn ge_open_item_sets(&mut self, p: &P) -> std::result::Result<(), String> {
        let owner = p.0.clone();
        self.ge_call(|host| sets_interface::open_for(host, &owner))
            .map_err(|e| format!("ExchangeItemSets.openFor: {e:?}"))
    }
    /// `GEGuidePrice.open(player, type)`.
    pub fn ge_open_guide(&mut self, p: &P, kind: GuideType) -> std::result::Result<(), String> {
        let owner = p.0.clone();
        self.ge_call(|host| ge::guide_price::open(host, &owner, kind))
            .map_err(|e| format!("GEGuidePrice.open: {e:?}"))
    }
    /// ContentAPI `hasAwaitingGrandExchangeCollections(player)`.
    pub fn ge_awaiting_collections(&mut self, p: &P) -> std::result::Result<bool, String> {
        if !self.inner.ge.installed {
            return Ok(false);
        }
        let owner = p.0.clone();
        self.ge_call(|host| records::has_awaiting_collections(host, &owner))
            .map_err(|e| format!("hasAwaitingGrandExchangeCollections: {e:?}"))
    }

    /// GrandExchangePlugin.handle(player, node, option) and
    /// GENPCPlugin.handle: false when the option is not the plugin's.
    pub fn ge_option(&mut self, p: &P, npc: Option<i32>, option: &str) -> std::result::Result<bool, String> {
        eprintln!("GEDEBUG option {npc:?} {option}");
        let option = option.to_lowercase();
        // GENPCPlugin's options (6528/6529/6533/6535 "talk-to", 6535
        // "bank", 6533 "collect").
        if let Some(id) = npc
            && !CLERKS.contains(&id)
            && GUIDES.iter().all(|(g, _, _)| *g != id)
        {
            return match option.as_str() {
                "collect" => self.ge_open_collection_box(p).map(|_| true),
                _ => Ok(false),
            };
        }
        // getIronmanManager().checkRestriction() for every option but sets.
        if option != "sets" {
            let manager = self.inner.canonical(p).player.ironman();
            let restricted = manager
                .check(&mut super::bank::BankUi::new(&mut self.inner), None)
                .map_err(|e| format!("{e:?}"))?;
            self.inner.drain(p);
            if restricted {
                return Ok(true);
            }
        }
        match option.as_str() {
            "exchange" => self.ge_open_stock_market(p)?,
            "history" => self.ge_open_history_log(p)?,
            "collect" => self.ge_open_collection_box(p)?,
            "sets" => self.ge_open_item_sets(p)?,
            other => match GUIDES.iter().find(|(_, o, _)| *o == other) {
                Some((_, _, kind)) => self.ge_open_guide(p, *kind)?,
                None => return Ok(false),
            },
        }
        Ok(true)
    }

    /// Runs the submitted pulses that are due, GrandExchangeTimer for every
    /// player whose interval passed, the worker over queued offers, and the
    /// item sets listener of a player whose inventory changed.
    pub fn ge_tick(&mut self) -> Result<()> {
        if !self.inner.ge.installed {
            return Ok(());
        }
        let ticks = self.inner.ticks;
        // Players who left.
        let present: Vec<usize> = self.inner.players.keys().copied().collect();
        self.inner
            .ge
            .players
            .retain(|node, _| present.contains(node));
        self.inner
            .ge
            .pending_parse
            .retain(|node, _| present.contains(node));
        // Pulses.
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.inner.ge.pulses)
            .into_iter()
            .partition(|(at, _)| *at <= ticks);
        self.inner.ge.pulses = later;
        for (_, pulse) in due {
            match self.ge_call(|host| ge::run_pulse(host, &pulse)) {
                Ok(true) => {}
                Ok(false) => {
                    let next = self.inner.ticks + pulse.delay();
                    self.inner.ge.pulses.push((next, pulse));
                }
                Err(e) => self.inner.log_line(format!("GE pulse failed: {e:?}")),
            }
        }
        // GrandExchangeTimer.
        let timers: Vec<usize> = self
            .inner
            .ge
            .players
            .iter()
            .filter(|(_, a)| a.records.is_some() && a.timer <= ticks)
            .map(|(node, _)| *node)
            .collect();
        for node in timers {
            if let Some(a) = self.inner.ge.players.get_mut(&node) {
                a.timer = ticks + ge::timer::INTERVAL;
            }
            let Some(p) = self.player_of(node) else {
                continue;
            };
            let owner = p.0.clone();
            if let Err(e) = self.ge_call(|host| ge::timer::run(host, Some(&owner))) {
                self.inner
                    .log_line(format!("GrandExchangeTimer failed: {e:?}"));
            }
        }
        // ExchangeItemSets' inventory listener.
        let dirty: Vec<(usize, Arc<sets_interface::SetsListener>)> = self
            .inner
            .ge
            .players
            .iter()
            .filter_map(|(node, a)| {
                let l = a.sets.as_ref()?.value::<sets_interface::SetsListener>()?;
                l.take_dirty().then_some((*node, l))
            })
            .collect();
        for (_, listener) in dirty {
            if let Err(e) = self.ge_call(|host| sets_interface::listener_update(host, &listener)) {
                self.inner
                    .log_line(format!("ExchangeItemSets listener failed: {e:?}"));
            }
        }
        // The worker over offers queued outside a GE call.
        if !self.inner.interface_container.exchange.pending().is_empty() {
            self.ge_call(|_| Ok(()))?;
        }
        Ok(())
    }

    /// GrandExchangeRecords.login (a login listener).
    pub fn ge_login(&mut self, p: &P) -> std::result::Result<(), String> {
        if !self.inner.ge.installed {
            self.inner
                .not_ported
                .skip("GrandExchangeRecords.login (the Grand Exchange did not start)");
            return Ok(());
        }
        let owner = p.0.clone();
        let ticks = self.inner.ticks;
        self.ge_call(|host| records::login(host, &owner))
            .map_err(|e| format!("GrandExchangeRecords.login: {e:?}"))?;
        // addAutoTimers: GrandExchangeTimer's first run after its interval.
        if let Some(a) = self.inner.ge.players.get_mut(&p.node()) {
            a.timer = ticks + ge::timer::INTERVAL;
        }
        Ok(())
    }

    /// GrandExchangeRecords.parsePlayer of the save's data, kept by the save
    /// host while the file was parsed.
    pub fn ge_parse_player(&mut self, p: &P) -> std::result::Result<(), String> {
        let Some(data) = self.inner.ge.pending_parse.remove(&p.node()) else {
            return Ok(());
        };
        let owner = p.0.clone();
        self.ge_call(|host| {
            let hook = ge::Host::exchange(host)?.hook();
            records::parse_player(host, &hook, &owner, &data)
        })
        .map_err(|e| format!("GrandExchangeRecords.parsePlayer: {e:?}"))
    }

    /// The `ge-history` section GrandExchangeRecords.savePlayer writes for
    /// the player, made before the save host runs.
    pub fn ge_saved(inner: &mut Inner, p: &P) -> Option<rs09_game_core::java_json::Json> {
        if !inner.ge.installed {
            return None;
        }
        let owner = p.0.clone();
        let mut host = GeHost::new(inner);
        let mut save = rs09_game_core::java_json::Json::object();
        match records::save_player(&mut host, &owner, &mut save) {
            Ok(()) => save.get("ge-history").cloned(),
            Err(e) => {
                host.inner
                    .log_line(format!("GrandExchangeRecords.savePlayer: {e:?}"));
                None
            }
        }
    }

    /// `GrandExchange.startup()` (GEDB.init and boot), GEAutoStock's
    /// startup, the class scan's StockMarket/ExchangeItemSets listeners and
    /// GrandExchangeInterface plugin, and GrandExchangePlugin's handlers.
    pub fn install_grand_exchange(
        &mut self,
        enums: Option<&rs09_cache::archive::Archive>,
    ) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if !crate::startup::scan::section("listeners.startup").contains(&EXCHANGE_CLASS) {
            return Ok(());
        }
        // CS2Mapping.forId(1089) from the enum archive.
        let id = 1089u32;
        if let Some(archive) = enums
            && let Ok(Some(data)) = archive.file(id >> 8, id & 0xff, [0; 4])
        {
            self.inner.ge.sets_mapping = super::items::summoning::decode_cs2(&data);
        }
        // The database's directory (SQLite creates the file, not its
        // directories).
        if let Some(path) = &self.inner.ge.data_path {
            std::fs::create_dir_all(path).map_err(|e| format!("{path}: {e}"))?;
        }
        if interfaces.contains(&"content.global.handlers.iface.ge.StockMarket") {
            stock_market::define_interface_listeners(&self.listeners)
                .map_err(|e| format!("StockMarket: {e:?}"))?;
        }
        if interfaces.contains(&"content.global.handlers.iface.ge.ExchangeItemSets") {
            sets_interface::define_interface_listeners(&self.listeners)
                .map_err(|e| format!("ExchangeItemSets: {e:?}"))?;
        }
        if scanned.contains(&"content.global.handlers.iface.ge.GrandExchangeInterface") {
            interface::new_instance(&mut self.inner.registry);
        }
        self.inner.ge.installed = true;
        let started = self.ge_call(|host| exchange::startup(host));
        if let Err(e) = started {
            self.inner.ge.installed = false;
            return Err(format!("GrandExchange.startup: {e:?}"));
        }
        if crate::startup::scan::section("listeners.startup").contains(&AUTOSTOCK_CLASS)
            && let Err(e) = self.ge_call(|host| ge::auto_stock::autostock(host))
        {
            self.inner.log_line(format!("GEAutoStock.startup: {e:?}"));
        }
        if scanned.contains(&PLUGIN_CLASS) {
            self.install_ge_plugin();
        }
        Ok(())
    }

    /// GrandExchangePlugin.newInstance and GENPCPlugin.newInstance: the
    /// booth's options and the clerks', tutors' and bankers' NPC options.
    fn install_ge_plugin(&mut self) {
        let booth = self.walk.scene.definitions.for_id(BOOTH);
        let plugin = crate::definitions::option_handler::Handler::new(PLUGIN_CLASS, BoothPlugin);
        let property = crate::definitions::property::Property::OptionHandler(plugin);
        let handlers = booth.read().handlers.clone();
        for key in ["use", "exchange", "collect", "history", "sets"] {
            handlers
                .write()
                .insert(format!("option:{key}"), property.clone());
        }
        for id in CLERKS {
            for key in ["exchange", "history", "sets"] {
                self.put_content_npc_handler(id, &format!("option:{key}"), PLUGIN_CLASS);
            }
        }
        for (id, option, _) in GUIDES {
            self.put_content_npc_handler(id, &format!("option:{option}"), PLUGIN_CLASS);
        }
        // GENPCPlugin: 6533's "collect" (6528/6529/6533/6535 "talk-to" and
        // 6535 "bank" are the dialogue and bank listeners already installed).
        self.put_content_npc_handler(6533, "option:collect", NPC_PLUGIN_CLASS);
    }

    /// GrandExchangePlugin on booth 28089: "use" opens the clerk's dialogue
    /// (6528), the other options as the NPCs'.
    pub fn ge_booth_option(&mut self, p: &P, option: &str) -> std::result::Result<bool, String> {
        if option.eq_ignore_ascii_case("use") {
            // getDialogueInterpreter().open(6528, NPC.create(6528,
            // player.getLocation())): a new NPC, never initialised; only the
            // dialogue holds it.
            let at = self.inner.slot(p).location.clone();
            let clerk = self
                .npc_new_transient(CLERKS[0], Some(at), None)
                .map_err(|e| format!("{e:?}"))?;
            let interpreter = self.interpreter_of(p);
            let opened = interpreter.open(
                self,
                CLERKS[0],
                &[crate::world::dialogue::Arg::Npc(P(clerk))],
            );
            self.inner.drain(p);
            return match opened {
                Ok(true) => Ok(true),
                Ok(false) => Err("GrandExchangeClerk is not registered".into()),
                Err(e) => {
                    self.end_refused_dialogue(p, &format!("{e:?}"));
                    Err(format!("{e:?}"))
                }
            };
        }
        self.ge_option(p, None, option)
    }
}

/// `GrandExchange.addBotOffer(id, amount)` from a host that holds only
/// [`Inner`] (the shops' player stock clear); nothing it calls asks for the
/// dialogue interpreter.
pub fn add_bot_offer(inner: &mut Inner, item: i32, amount: i32) -> Result<bool> {
    let mut host = GeHost::new(inner);
    let added = exchange::add_bot_offer(&mut host, item, amount)?;
    run_worker(&mut host)?;
    Ok(added)
}

/// The GE's handler object on the booth's definition.
pub struct BoothPlugin;
impl crate::definitions::option_handler::NativeOptionHandler for BoothPlugin {}

/// The "GE Update Worker" over the queued offers; its death is the
/// original's (later offers stay queued).
fn run_worker(host: &mut GeHost<'_>) -> Result<()> {
    let exchange = host.inner.interface_container.exchange.clone();
    if exchange.pending().is_empty() || exchange.worker() != ge::Worker::Waiting {
        return Ok(());
    }
    exchange::run_worker(host)
}
