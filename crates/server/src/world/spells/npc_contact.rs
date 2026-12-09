//! `NPCContactInterface` (interface 429): the NPC Contact spell's contact
//! list. `onOpen` hides the heads of the contacts the original keeps hidden
//! (and Bert, Chaeldar and Cyrisus behind their gates), `onClose` drops the
//! spell's `contact-caller` lambda, and `on` maps a head to its contact,
//! calls the lambda (the spell's runes, experience and visuals:
//! [`super::lunar::contact_caller`]), closes the interface and opens the
//! contact's dialogue: Bert's `BertNPCContactDialogueFile`, every other
//! contact's own dialogue key with a new `NPC(id, Location(0, 0))`.
//!
//! A library over [`Host`]: the recording world of the modern-spells corpus
//! (contact- cases) and the live world (world/live/lunar_spells.rs) answer
//! it. [`Host::contact_ported`] is the live world's own gate, with no
//! counterpart in the original: it refuses by name, before the lambda takes
//! the runes, a contact whose dialogue has no port.
use super::modern::{Attr, Error, Result};

/// The interface.
pub const INTERFACE: i32 = 429;
/// The listener's class (the class scan's `scan.contentInterfaces`).
pub const CLASS: &str = "content.global.handlers.iface.NPCContactInterface";
/// `contactNPCs`, in the original's order.
pub const CONTACTS: [i32; 13] = [
    HONEST_JIMMY,
    BERT,
    ADVISOR_GHRIM,
    TURAEL,
    LANTHUS,
    SUMONA,
    MAZCHNA,
    DURADEL,
    VANNAKA,
    MURPHY,
    CHAELDAR,
    CYRISUS,
    LARRY,
];
pub const HONEST_JIMMY: i32 = 4362;
pub const BERT: i32 = 3108;
pub const ADVISOR_GHRIM: i32 = 1375;
pub const TURAEL: i32 = 8273;
pub const LANTHUS: i32 = 1526;
pub const SUMONA: i32 = 7780;
pub const MAZCHNA: i32 = 8274;
pub const DURADEL: i32 = 8275;
pub const VANNAKA: i32 = 1597;
pub const MURPHY: i32 = 464;
pub const CHAELDAR: i32 = 1598;
pub const CYRISUS: i32 = 432;
pub const LARRY: i32 = 5424;
/// `TheHandintheSand.ATTRIBUTE_BERT_POST_QUEST`, read by
/// `BertNPCContactDialogueFile.canContact`.
pub const BERT_ATTRIBUTE: &str = "/save:thehandinthesand_bert_post_quest";
/// Bert's dialogue file (`getContactDialogue`).
pub const BERT_FILE: &str = "BertNPCContactDialogueFile";
/// The attribute holding the spell's lambda.
pub const CALLER: &str = "contact-caller";
/// `Quests.LOST_CITY`'s name (Chaeldar's gate).
pub const LOST_CITY: &str = "Lost City";

/// What the interface's bodies reach outside themselves.
pub trait Host {
    /// `getAttribute(player, key, default)` and `player.getAttribute(key)`:
    /// the stored value ("getAttribute").
    fn contact_attribute(&mut self, key: &str) -> Result<Option<Attr>>;
    /// `removeAttribute(player, key)` ("removeAttribute").
    fn contact_remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `packetDispatch.sendInterfaceConfig(iface, child, hidden)`
    /// ("interfaceConfig").
    fn interface_config(&mut self, iface: i32, child: i32, hidden: bool) -> Result<()>;
    /// ContentAPI `isQuestComplete(player, quest)`: the quest's stage is 100
    /// ("isQuestComplete").
    fn quest_complete(&mut self, quest: &str) -> Result<bool>;
    /// The stored lambda's `invoke()` (LunarListeners' npcContact lambda).
    fn invoke_contact_caller(&mut self) -> Result<()>;
    /// `interfaceManager.close()` ("closeInterface").
    fn close_contact_interface(&mut self) -> Result<bool>;
    /// `dialogueInterpreter.open(file, NPC(npc))` ("openDialogueFile").
    fn open_contact_file(&mut self, file: &str, npc: i32) -> Result<()>;
    /// `dialogueInterpreter.open(npc, NPC(npc, Location(0, 0)))`
    /// ("openDialogue").
    fn open_contact_dialogue(&mut self, npc: i32) -> Result<()>;
    /// The live world's refusal of a contact whose dialogue has no port,
    /// asked before anything else happens; the recording world answers
    /// `Ok` and records nothing.
    fn contact_ported(&mut self, npc: i32) -> Result<()>;
}

/// `BertNPCContactDialogueFile.canContact(player)`.
fn bert_can_contact<H: Host>(h: &mut H) -> Result<bool> {
    match h.contact_attribute(BERT_ATTRIBUTE)? {
        None => Ok(false),
        Some(Attr::Bool(b)) => Ok(b),
        Some(_) => Err(Error::Cast),
    }
}

/// `canContact(player, index)`.
pub fn can_contact<H: Host>(h: &mut H, index: usize) -> Result<bool> {
    let npc = *CONTACTS.get(index).ok_or(Error::Index)?;
    match npc {
        // Hidden until their required content is implemented.
        HONEST_JIMMY | ADVISOR_GHRIM | LANTHUS | SUMONA | MURPHY | CYRISUS => Ok(false),
        BERT => bert_can_contact(h),
        CHAELDAR => h.quest_complete(LOST_CITY),
        _ => Ok(true),
    }
}

/// `onOpen(429)`.
pub fn on_open<H: Host>(h: &mut H) -> Result<bool> {
    // Honest Jimmy: Trouble Brewing.
    h.interface_config(INTERFACE, 10, true)?;
    h.interface_config(INTERFACE, 38, true)?;
    // Bert the Sandman: The Hand in the Sand.
    let show_bert = bert_can_contact(h)?;
    h.interface_config(INTERFACE, 11, !show_bert)?;
    h.interface_config(INTERFACE, 39, !show_bert)?;
    // Advisor Ghrim, Lanthus, Sumona, Murphy.
    for (a, b) in [(12, 40), (17, 43), (27, 42), (30, 47)] {
        h.interface_config(INTERFACE, a, true)?;
        h.interface_config(INTERFACE, b, true)?;
    }
    let show_chaeldar = can_contact(h, 10)?;
    h.interface_config(INTERFACE, 29, !show_chaeldar)?;
    h.interface_config(INTERFACE, 48, !show_chaeldar)?;
    let show_cyrisus = can_contact(h, 11)?;
    h.interface_config(INTERFACE, 32, !show_cyrisus)?;
    h.interface_config(INTERFACE, 33, !show_cyrisus)?;
    Ok(true)
}

/// `onClose(429)`.
pub fn on_close<H: Host>(h: &mut H) -> Result<bool> {
    h.contact_remove_attribute(CALLER)?;
    Ok(true)
}

/// The contact a head (either of its two children) names.
pub fn index_of(button: i32) -> Option<usize> {
    Some(match button {
        10 | 38 => 0,
        11 | 39 => 1,
        12 | 40 => 2,
        13 | 41 => 3,
        17 | 43 => 4,
        27 | 42 => 5,
        18 | 44 => 6,
        23 | 45 => 7,
        28 | 46 => 8,
        30 | 47 => 9,
        29 | 48 => 10,
        32 | 33 => 11,
        34 | 49 => 12,
        _ => return None,
    })
}

/// `on(429)`: a button of the interface.
pub fn on_button<H: Host>(h: &mut H, button: i32) -> Result<bool> {
    let Some(index) = index_of(button) else {
        // "Random" (Dream Mentor): nothing.
        return Ok(true);
    };
    if !can_contact(h, index)? {
        return Ok(true);
    }
    let npc = CONTACTS[index];
    h.contact_ported(npc)?;
    // getContactDialogue(index): Bert's file; DialogueFiles is empty, so
    // every other contact has none.
    let file = (npc == BERT).then_some(BERT_FILE);
    // player.getAttribute<() -> Unit>("contact-caller"): the cast to the
    // function type is made on the stored value.
    let caller = match h.contact_attribute(CALLER)? {
        None => false,
        Some(Attr::Str(class)) if class == super::lunar::CONTACT_LAMBDA => true,
        Some(_) => return Err(Error::Cast),
    };
    h.contact_remove_attribute(CALLER)?;
    if caller {
        h.invoke_contact_caller()?;
    }
    h.close_contact_interface()?;
    match file {
        Some(file) => h.open_contact_file(file, npc)?,
        None => h.open_contact_dialogue(npc)?,
    }
    Ok(true)
}
