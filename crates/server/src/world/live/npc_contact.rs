//! `NPCContactInterface` (interface 429, `world::spells::npc_contact`) in
//! the live world: its `onOpen` and `onClose` run inside the interface
//! manager's open and close (super::inner `listener_open`/`listener_close`,
//! where only `Inner` is at hand: [`ContactUi`]), its `on(429)` from the
//! button packet with the whole world (super::buttons, [`ModernHost`]).
//!
//! The contacts' dialogues: the five slayer masters (Turael 8273, Mazchna
//! 8274, Duradel 8275, Vannaka 1597, Chaeldar 1598) open the ported
//! `SlayerMasterDialogue` (world/content/global/slayer_master_dialogue.rs)
//! with a new `NPC(id, Location(0, 0))` that only the dialogue holds. Bert
//! (`BertNPCContactDialogueFile`: The Hand in the Sand and `ServerStore`'s
//! daily sand) and Larry (`LarryHandler`: Penguin Hide and Seek's
//! `PenguinManager` and the experience lamp) have no port: their heads are
//! refused by name before the spell's lambda takes the runes. The other
//! six contacts are hidden and inert in the original.
use super::{P, host::Live, inner::Inner, modern_spells::ModernHost};
use crate::world::{
    dialogue::Arg,
    doors::Location,
    interface_listeners::{Button, Callback},
    spells::{
        lunar as l,
        modern::{self as m, Attr, Error, Result},
        npc_contact::{self as nc, Host},
        plugins as p,
    },
};
use rs09_protocol::game::updates;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// `onOpen(429)` and `onClose(429)`'s lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactListener {
    Open,
    Close,
}
impl crate::world::component_objects::NativeObject for ContactListener {}
/// `on(429)`'s lambda.
pub struct ContactButtons;
impl crate::world::component_objects::NativeObject for ContactButtons {}

/// `packetDispatch.sendInterfaceConfig(iface, child, hidden)` over `Inner`.
fn interface_config(inner: &mut Inner, p: &P, iface: i32, child: i32, hidden: bool) {
    let counter = inner.canonical(p).player.manager().packet_count(1);
    let frame = updates::interface_hidden(hidden, counter, iface.wrapping_shl(16) | child);
    inner.queue_native(p, frame);
}

/// The attribute as the spell library reads it.
fn attribute(inner: &mut Inner, p: &P, key: &str) -> Result<Option<Attr>> {
    use crate::player::attributes::AttributeValue;
    Ok(match inner.canonical(p).player.attributes().get(key) {
        None => None,
        Some(AttributeValue::Int(v)) => Some(Attr::Int(v)),
        Some(AttributeValue::Bool(v)) => Some(Attr::Bool(v)),
        Some(AttributeValue::Text(v)) => Some(Attr::Str(v)),
        Some(_) => return Err(Error::Cast),
    })
}

/// ContentAPI `isQuestComplete(player, quest)`: `getStage(quest) == 100`.
fn quest_complete(inner: &mut Inner, p: &P, quest: &str) -> Result<bool> {
    let constant = match quest {
        nc::LOST_CITY => "LOST_CITY",
        _ => return refuse("isQuestComplete of a quest NPCContactInterface never names"),
    };
    let ordinal = crate::world::quests::quest_ordinal(constant).ok_or(Error::Null)?;
    let stage = super::quests::QuestHost::run(inner, p, None, |h, me| {
        crate::world::quests::repository::stage_of(h, me, ordinal)
    });
    inner.drain(p);
    Ok(stage.map_err(bind)? == 100)
}

/// The interface's open and close over `Inner` (inside the interface
/// manager's call). The button's services are never reached from there.
pub struct ContactUi<'a> {
    pub inner: &'a mut Inner,
    pub p: P,
}

impl Host for ContactUi<'_> {
    fn contact_attribute(&mut self, key: &str) -> Result<Option<Attr>> {
        attribute(self.inner, &self.p, key)
    }
    fn contact_remove_attribute(&mut self, key: &str) -> Result<()> {
        self.inner
            .canonical(&self.p)
            .player
            .attributes()
            .remove(key);
        Ok(())
    }
    fn interface_config(&mut self, iface: i32, child: i32, hidden: bool) -> Result<()> {
        interface_config(self.inner, &self.p, iface, child, hidden);
        Ok(())
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        quest_complete(self.inner, &self.p, quest)
    }
    fn invoke_contact_caller(&mut self) -> Result<()> {
        refuse("NPCContactInterface's button from the interface manager")
    }
    fn close_contact_interface(&mut self) -> Result<bool> {
        refuse("NPCContactInterface's button from the interface manager")
    }
    fn open_contact_file(&mut self, _: &str, _: i32) -> Result<()> {
        refuse("NPCContactInterface's button from the interface manager")
    }
    fn open_contact_dialogue(&mut self, _: i32) -> Result<()> {
        refuse("NPCContactInterface's button from the interface manager")
    }
    fn contact_ported(&mut self, _: i32) -> Result<()> {
        refuse("NPCContactInterface's button from the interface manager")
    }
}

impl Host for ModernHost<'_> {
    fn contact_attribute(&mut self, key: &str) -> Result<Option<Attr>> {
        attribute(&mut self.live.inner, &self.p, key)
    }
    fn contact_remove_attribute(&mut self, key: &str) -> Result<()> {
        m::Host::remove_attribute(self, key)
    }
    fn interface_config(&mut self, iface: i32, child: i32, hidden: bool) -> Result<()> {
        interface_config(&mut self.live.inner, &self.p, iface, child, hidden);
        Ok(())
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        quest_complete(&mut self.live.inner, &self.p, quest)
    }
    fn invoke_contact_caller(&mut self) -> Result<()> {
        l::contact_caller(self)
    }
    fn close_contact_interface(&mut self) -> Result<bool> {
        p::Host::close_interface(self)
    }
    fn open_contact_file(&mut self, file: &str, _: i32) -> Result<()> {
        refuse(&format!(
            "{file} (The Hand in the Sand and ServerStore's daily sand)"
        ))
    }
    fn open_contact_dialogue(&mut self, npc: i32) -> Result<()> {
        // dialogueInterpreter.open(npc, NPC(npc, Location(0, 0))): a new
        // NPC facing south, never initialised; only the dialogue holds it
        // (reclaimed with the other transient NPCs once it lets go).
        let contact = self
            .live
            .npc_new_transient(
                npc,
                Some(Location::new(0, 0, 0)),
                Some(rs09_game_core::direction::Direction::South),
            )
            .map_err(bind)?;
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, npc, &[Arg::Npc(P(contact))]);
        self.live.inner.drain(&p);
        match opened {
            Ok(true) => Ok(()),
            Ok(false) => refuse(&format!(
                "the dialogue of NPC {npc} (no ported dialogue plugin)"
            )),
            Err(e) => {
                self.live.end_refused_dialogue(&p, &format!("{e:?}"));
                Err(bind(e))
            }
        }
    }
    fn contact_ported(&mut self, npc: i32) -> Result<()> {
        match npc {
            nc::BERT => refuse(
                "Bert's NPC Contact dialogue (BertNPCContactDialogueFile: The Hand in the Sand and ServerStore)",
            ),
            nc::LARRY => refuse(
                "Larry's NPC Contact dialogue (LarryHandler: Penguin Hide and Seek's PenguinManager)",
            ),
            _ => Ok(()),
        }
    }
}

impl Live {
    /// `NPCContactInterface.defineInterfaceListeners` if the class scan
    /// names it: onOpen, onClose and on(429).
    pub fn install_npc_contact(&mut self) -> std::result::Result<(), String> {
        if !crate::startup::scan::section("scan.contentInterfaces").contains(&nc::CLASS) {
            return Ok(());
        }
        let listeners = self.listeners.clone();
        let err = |e| format!("{}: {e:?}", nc::CLASS);
        listeners
            .add_open(nc::INTERFACE, Callback::open(ContactListener::Open))
            .map_err(err)?;
        listeners
            .add_close(nc::INTERFACE, Callback::open(ContactListener::Close))
            .map_err(err)?;
        listeners
            .add(nc::INTERFACE, None, Callback::button(ContactButtons))
            .map_err(err)
    }

    /// `on(429)` for a button of the interface, if the callback is its.
    pub fn npc_contact_button(
        &mut self,
        callback: &Callback,
        p: &P,
        button: Button,
    ) -> Option<std::result::Result<bool, String>> {
        callback.value::<ContactButtons>()?;
        let mut host = ModernHost {
            live: self,
            p: p.clone(),
        };
        let result = nc::on_button(&mut host, button.button);
        self.inner.drain(p);
        Some(result.map_err(|e| format!("NPCContactInterface: {e:?}")))
    }
}

impl Inner {
    /// `onOpen(429)` or `onClose(429)`, if the callback is one of them.
    pub fn npc_contact_listener(
        &mut self,
        callback: &Callback,
        p: &P,
    ) -> Option<crate::world::interfaces::Result<bool>> {
        let which = *callback.value::<ContactListener>()?;
        let mut ui = ContactUi {
            inner: self,
            p: p.clone(),
        };
        let result = match which {
            ContactListener::Open => nc::on_open(&mut ui),
            ContactListener::Close => nc::on_close(&mut ui),
        };
        Some(result.map_err(|e| {
            crate::world::interfaces::Error::Binding(format!("NPCContactInterface: {e:?}"))
        }))
    }
}
