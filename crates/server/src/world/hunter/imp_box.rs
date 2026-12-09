//! ImpBoxListener (`content/global/skill/hunter/ImpBoxListener.kt`): the
//! imp-in-a-box that banks items. Its InteractionListener registrations (an
//! item used on either box, the boxes' "bank" and "talk-to"), its
//! InterfaceListener on the release interface (478: `onOpen` sends the
//! slot settings, `on` deposits or examines the clicked inventory slot),
//! `bankItem` with ImpBoxRefusal and `decrementBox`, `setText`, and
//! ImpBoxDialogueFile's conversation as data ([`CONVERSATION`]) with its
//! three execs.
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter, group 11). Every
//! outside call is a [`Host`] method, in the original's order.
use super::Result;

pub const CLASS: &str = "content.global.skill.hunter.ImpBoxListener";
/// `RELEASE_IFACE`.
pub const RELEASE_IFACE: i32 = 478;
const TEXT_CHILD: i32 = 13;
const CLICK_ITEM_BUTTON: i32 = 14;
const DEPOSIT_OPCODE: i32 = 155;
const EXAMINE_OPCODE: i32 = 196;
/// `Items.IMP_IN_A_BOX2_10027`.
pub const BOX_TWO: i32 = 10027;
/// `Items.IMP_IN_A_BOX1_10028`.
pub const BOX_ONE: i32 = 10028;
/// `BOXES`.
pub const BOXES: [i32; 2] = [BOX_TWO, BOX_ONE];
/// `Items.MAGIC_BOX_10025`.
pub const MAGIC_BOX: i32 = 10025;
/// `NPCs.IMP_1531`.
pub const IMP: i32 = 1531;
/// `IfaceSettingsBuilder().enableOptions(0, 1).build()`.
pub const SETTINGS: i32 = 6;

/// The registrations `defineListeners` and `defineInterfaceListeners` make,
/// in order: (kind, option, ids, the Kotlin lambda's name).
pub const REGISTRATIONS: [(&str, &str, &[i32], &str); 5] = [
    ("useAny.ITEM", "", &BOXES, "defineListeners$1"),
    ("listener.ITEM", "bank", &BOXES, "defineListeners$2"),
    ("listener.ITEM", "talk-to", &BOXES, "defineListeners$3"),
    (
        "iface.open",
        "",
        &[RELEASE_IFACE],
        "defineInterfaceListeners$1",
    ),
    (
        "iface.on",
        "",
        &[RELEASE_IFACE],
        "defineInterfaceListeners$2",
    ),
];

/// `IronmanMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IronmanMode {
    None,
    Standard,
    Hardcore,
    Ultimate,
}

/// An inventory item: its id and amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: i32,
    pub amount: i32,
}

/// Everything ImpBoxListener reaches outside its file.
pub trait Host {
    type Player;
    /// ContentAPI `sendMessage`.
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// ContentAPI `setInterfaceText`.
    fn interface_text(
        &mut self,
        p: &Self::Player,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// ContentAPI `openInterface`.
    fn open_interface(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// ContentAPI `closeInterface`.
    fn close_interface(&mut self, p: &Self::Player) -> Result<()>;
    /// `openDialogue(player, ImpBoxDialogueFile(box), NPC(NPCs.IMP_1531))`.
    fn open_box_dialogue(&mut self, p: &Self::Player, box_id: i32) -> Result<()>;
    /// `packetDispatch.sendIfaceSettings(settings, child, iface, from, to)`.
    fn iface_settings(
        &mut self,
        p: &Self::Player,
        settings: i32,
        child: i32,
        iface: i32,
        from: i32,
        to: i32,
    ) -> Result<()>;
    /// `player.inventory[slot]`.
    fn inventory_slot(&mut self, p: &Self::Player, slot: i32) -> Result<Option<Item>>;
    /// `item.definition.examine`.
    fn examine(&mut self, id: i32) -> Result<String>;
    /// `player.isTeleBlocked`.
    fn teleblocked(&mut self, p: &Self::Player) -> Result<bool>;
    /// `item.definition.getConfiguration(ItemConfigParser.BANKABLE, true)`.
    fn bankable(&mut self, id: i32) -> Result<bool>;
    /// `player.ironmanManager.mode`.
    fn ironman_mode(&mut self, p: &Self::Player) -> Result<IronmanMode>;
    /// `player.inCombat()`.
    fn in_combat(&mut self, p: &Self::Player) -> Result<bool>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `player.skullManager.level`.
    fn skull_level(&mut self, p: &Self::Player) -> Result<i32>;
    /// ContentAPI `sendNPCDialogue(player, npc, msg, FacialExpression.OLD_DEFAULT)`.
    fn npc_dialogue(&mut self, p: &Self::Player, npc: i32, message: &str) -> Result<()>;
    /// ContentAPI `unnote(item).id`.
    fn unnote(&mut self, id: i32) -> Result<i32>;
    /// `addItem(player, id, amount, Container.BANK)`.
    fn bank_add(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `removeItem(player, item)` (the inventory).
    fn remove_item(&mut self, p: &Self::Player, item: Item) -> Result<bool>;
    /// `removeItem(player, item, Container.BANK)`.
    fn bank_remove(&mut self, p: &Self::Player, item: Item) -> Result<bool>;
    /// `PlayerMonitor.log(player, LogType.DUPE_ALERT, details)`.
    fn dupe_alert(&mut self, p: &Self::Player, details: &str) -> Result<()>;
    /// ContentAPI `amountInInventory`.
    fn amount_in_inventory(&mut self, p: &Self::Player, id: i32) -> Result<i32>;
    /// `addItem(player, id)` (the inventory; its answer is not read).
    fn add_item(&mut self, p: &Self::Player, id: i32) -> Result<()>;
}

/// `setText(player, box, selfBank)`.
pub fn set_text<H: Host>(h: &mut H, p: &H::Player, box_id: i32, self_bank: bool) -> Result<()> {
    let line1 = if self_bank {
        "The imp won't lock himself away in your bank account."
    } else {
        "Select an item or stack of items to deposit."
    };
    let line2 = if box_id == BOX_TWO {
        "You can deposit up to 2 items or stacks."
    } else {
        "You can deposit 1 more item."
    };
    h.interface_text(p, &format!("{line1}<br>{line2}"), RELEASE_IFACE, TEXT_CHILD)
}

/// `onUseAnyWith(ITEM, *BOXES)`'s handler (always true).
pub fn use_with<H: Host>(h: &mut H, p: &H::Player, used: Item) -> Result<bool> {
    if BOXES.contains(&used.id) {
        h.message(p, "The imp won't lock himself away in your bank account.")?;
        return Ok(true);
    }
    bank_item(h, p, Some(used))?;
    Ok(true)
}

/// `on(BOXES, ITEM, "bank")` (always true).
pub fn bank<H: Host>(h: &mut H, p: &H::Player, box_id: i32) -> Result<bool> {
    h.open_interface(p, RELEASE_IFACE)?;
    set_text(h, p, box_id, false)?;
    Ok(true)
}

/// `on(BOXES, ITEM, "talk-to")` (always true).
pub fn talk_to<H: Host>(h: &mut H, p: &H::Player, box_id: i32) -> Result<bool> {
    h.open_box_dialogue(p, box_id)?;
    Ok(true)
}

/// `onOpen(RELEASE_IFACE)` (always true).
pub fn on_open<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    h.iface_settings(p, SETTINGS, 14, RELEASE_IFACE, 0, 28)?;
    Ok(true)
}

/// `on(RELEASE_IFACE)` (always true). An empty slot's deposit or examine
/// is a NullPointerException.
pub fn on_button<H: Host>(
    h: &mut H,
    p: &H::Player,
    opcode: i32,
    button: i32,
    slot: i32,
) -> Result<bool> {
    let item = h.inventory_slot(p, slot)?;
    if button == CLICK_ITEM_BUTTON {
        match opcode {
            DEPOSIT_OPCODE => bank_item(h, p, Some(item.ok_or(super::Error::Null)?))?,
            EXAMINE_OPCODE => {
                let item = item.ok_or(super::Error::Null)?;
                let text = h.examine(item.id)?;
                h.message(p, &text)?;
            }
            _ => {}
        }
    }
    Ok(true)
}

/// `ImpBoxRefusal`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Teleblocked,
    PohItem,
    LightSource,
    BloatedToad,
    BookOfKnowledge,
    GlowingFungus,
    Gnomeball,
    KaramjanRum,
    MonkeyBones,
    Stick,
    Lamp,
    UnholySymbol,
    AnaBarrel,
}

/// `LightSource.values().map { it.product.id }`.
pub const LIGHT_PRODUCTS: [i32; 10] = [33, 32, 594, 4531, 4524, 4539, 4550, 4702, 9065, 5013];
/// The items of `Lamps` (`Lamps.forItem(item) != null`).
pub const LAMPS: [i32; 23] = [
    2528, 12627, 12628, 13227, 4447, 11137, 11139, 11141, 11753, 11754, 11755, 11185, 11186, 11187,
    14580, 14581, 14582, 14574, 14575, 14576, 14633, 14634, 14635,
];

impl Refusal {
    pub const ALL: [Refusal; 13] = [
        Refusal::Teleblocked,
        Refusal::PohItem,
        Refusal::LightSource,
        Refusal::BloatedToad,
        Refusal::BookOfKnowledge,
        Refusal::GlowingFungus,
        Refusal::Gnomeball,
        Refusal::KaramjanRum,
        Refusal::MonkeyBones,
        Refusal::Stick,
        Refusal::Lamp,
        Refusal::UnholySymbol,
        Refusal::AnaBarrel,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Refusal::Teleblocked => "TELEBLOCKED",
            Refusal::PohItem => "POH_ITEM",
            Refusal::LightSource => "LIGHT_SOURCE",
            Refusal::BloatedToad => "BLOATED_TOAD",
            Refusal::BookOfKnowledge => "BOOK_OF_KNOWLEDGE",
            Refusal::GlowingFungus => "GLOWING_FUNGUS",
            Refusal::Gnomeball => "GNOMEBALL",
            Refusal::KaramjanRum => "KARAMJAN_RUM",
            Refusal::MonkeyBones => "MONKEY_BONES",
            Refusal::Stick => "STICK",
            Refusal::Lamp => "LAMP",
            Refusal::UnholySymbol => "UNHOLY_SYMBOL",
            Refusal::AnaBarrel => "ANA_BARREL",
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Refusal::Teleblocked => {
                "Sorry, guv'nor, I seem to 'ave caught meself; I can't do nuffink right now."
            }
            Refusal::PohItem => {
                "What use would that be in a bank? You'd be better off leaving it in yer house."
            }
            Refusal::LightSource => "Ow! That's hot! Put it in yer bank yerself!",
            Refusal::BloatedToad => "Nope, between me and you, that toad doesn't look stable.",
            Refusal::BookOfKnowledge => {
                "What good is banking that book? Just read it or throw it away!"
            }
            Refusal::GlowingFungus => {
                "I'm no expert, but when a mushroom glows that much, I'm guessing it's dangerous. Keep it away from me."
            }
            Refusal::Gnomeball => {
                "I'm not touching a gnome ball; that's a vicious game! I might die!"
            }
            Refusal::KaramjanRum => {
                "Don't you know? You can get into trouble for giving alcohol to minors, and I'm pretty small, it has to be said."
            }
            Refusal::MonkeyBones => {
                "There's something weird about those bones; I ain't touching them."
            }
            Refusal::Stick => {
                "It's a flipping stick; why bother banking that? You humans are crazy sometimes."
            }
            Refusal::Lamp => {
                "I know what lamps like that contain; I'm not touching it. I might get hurt."
            }
            Refusal::UnholySymbol => {
                "Sorry, I'm not going to risk upsetting someone by bundling random holy symbols I don't recognise into bank vaults."
            }
            Refusal::AnaBarrel => {
                "Hey, if she wants to use the bank, why can't she use her own two legs? Besides, she's too big."
            }
        }
    }
    fn matches<H: Host>(self, h: &mut H, p: &H::Player, id: i32) -> Result<bool> {
        Ok(match self {
            Refusal::Teleblocked => h.teleblocked(p)?,
            Refusal::PohItem => (7688..=7755).contains(&id),
            Refusal::LightSource => LIGHT_PRODUCTS.contains(&id),
            Refusal::BloatedToad => id == 2875,
            Refusal::BookOfKnowledge => id == 11640,
            Refusal::GlowingFungus => id == 4075,
            Refusal::Gnomeball => id == 751,
            Refusal::KaramjanRum => id == 431,
            Refusal::MonkeyBones => id == 3187,
            Refusal::Stick => id == 4179,
            Refusal::Lamp => LAMPS.contains(&id),
            Refusal::UnholySymbol => id == 4683,
            Refusal::AnaBarrel => id == 1842,
        })
    }
}

/// `ImpBoxRefusal.getRefusal(player, item)`.
pub fn refusal<H: Host>(h: &mut H, p: &H::Player, id: i32) -> Result<Option<Refusal>> {
    for r in Refusal::ALL {
        if r.matches(h, p, id)? {
            return Ok(Some(r));
        }
    }
    Ok(None)
}

const CAUGHT: &str = "Sorry, guv'nor, I seem to 'ave caught meself; I can't do nuffink right now.";

/// `bankItem(player, item)`.
pub fn bank_item<H: Host>(h: &mut H, p: &H::Player, item: Option<Item>) -> Result<()> {
    let Some(item) = item else {
        return Ok(());
    };
    if let Some(r) = refusal(h, p, item.id)? {
        return h.npc_dialogue(p, IMP, r.message());
    }
    if !h.bankable(item.id)? {
        return h.message(p, "The imp seems uneasy about teleporting that.");
    }
    if h.ironman_mode(p)? == IronmanMode::Ultimate {
        return h.message(p, "A magical force prevents you from banking this item.");
    }
    if BOXES.contains(&item.id) {
        return set_text(h, p, item.id, true);
    }
    if h.in_combat(p)? {
        return h.message(p, "You can't use this while in combat.");
    }
    // RandomFunction.roll(10): random(10) == 1.
    if h.random(10)? == 1 || h.skull_level(p)? > 20 {
        return h.npc_dialogue(p, IMP, CAUGHT);
    }
    let unnoted = h.unnote(item.id)?;
    if h.bank_add(p, unnoted, item.amount)? {
        if h.remove_item(p, item)? {
            decrement_box(h, p)?;
        } else if h.bank_remove(p, item)? {
            h.dupe_alert(
                p,
                "Successfully recovered from potential dupe attempt involving the imp-in-a-box.",
            )?;
        } else {
            h.dupe_alert(
                p,
                "Failed to recover from potential dupe attempt involving the imp-in-a-box.",
            )?;
        }
    } else {
        h.message(p, "There is not enough space left in your bank.")?;
    }
    Ok(())
}

/// `decrementBox(player)`.
pub fn decrement_box<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    let one = Item {
        id: BOX_ONE,
        amount: 1,
    };
    let two = Item {
        id: BOX_TWO,
        amount: 1,
    };
    if h.amount_in_inventory(p, BOX_ONE)? > 0 {
        if h.remove_item(p, one)? {
            h.add_item(p, MAGIC_BOX)?;
            h.message(
                p,
                "The imp teleports away, taking the item to your bank account.",
            )?;
            h.close_interface(p)?;
            return Ok(true);
        }
    } else if h.amount_in_inventory(p, BOX_TWO)? > 0 {
        if h.remove_item(p, two)? {
            h.add_item(p, BOX_ONE)?;
            set_text(h, p, BOX_ONE, false)?;
            h.message(p, "The imp teleports the item to your bank account.")?;
            return Ok(true);
        }
    } else {
        h.message(p, "ERROR: No valid imp boxes found. Please report this.")?;
        return Ok(false);
    }
    Ok(true)
}

/// ImpBoxDialogueFile's `exec` callbacks, in the order `addConversation`
/// makes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exec {
    /// `loadLabel(player, if box == 10027 "two start" else "one start")`.
    Start,
    /// "ok2" (and "ok1"): open the release interface with the text of a
    /// two-item (one-item) box, then `end()`.
    Open(i32),
}

/// One call of ImpBoxDialogueFile's `addConversation`.
#[derive(Clone, Copy, Debug)]
pub enum Step {
    Exec(Exec),
    Label(&'static str),
    Goto(&'static str),
    /// `player(messages)` (NEUTRAL).
    Player(&'static [&'static str]),
    /// `npc(FacialExpression.OLD_DEFAULT, messages)`.
    Npc(&'static [&'static str]),
    /// `options(...)`: (goto, option, spoken text) each, NEUTRAL, not
    /// skipped, the default title.
    Options(&'static [(&'static str, &'static str, &'static str)]),
}

const NO: (&str, &str, &str) = (
    "no",
    "No, I'm going to keep you in there.",
    "No, I'm going to keep you in there. I might keep you as a pet.",
);
const WISH: (&str, &str, &str) = (
    "wish",
    "Don't I get three wishes?",
    "Don't I get three wishes?",
);
const OK2: (&str, &str, &str) = ("ok2", "Okay, that sounds fair.", "Okay, that sounds fair.");
const NOTHING: (&str, &str, &str) = (
    "nothing",
    "I've got nothing I need banking right now.",
    "I've got nothing I need banking right now.",
);

/// ImpBoxDialogueFile's `addConversation`, in order.
pub const CONVERSATION: &[Step] = &[
    Step::Exec(Exec::Start),
    Step::Label("one start"),
    Step::Player(&["Hey imp, are you still there?"]),
    Step::Npc(&[
        "An who's fault is that, eh? EH? I got betta fings to do dan sit ere waitin' for ya. 'Ave ya made up ya mind what else I'm luggin about?",
    ]),
    Step::Options(&[
        ("ok1", "Yes I have.", "Yes I have."),
        (
            "no escape",
            "No, I'm afraid you're going to have to wait a bit longer.",
            "No, I'm afraid you're going to have to wait a bit longer.",
        ),
    ]),
    Step::Label("no escape"),
    Step::Npc(&[
        "Dat's alright guv'nor. I'll get back to me luvverly dream about beads. Big shiny beads. Love it!",
    ]),
    Step::Goto("end"),
    Step::Label("two start"),
    Step::Player(&["Hey imp, can you hear me?"]),
    Step::Npc(&[
        "Of course I can hear ya, ya great big ape. You know,",
        "'veres not even enuf space to swing Bob about in 'ere.",
        "How about a breather? You know, stretch me pins for a",
        "bit?",
    ]),
    Step::Options(&[
        NO,
        (
            "not bad",
            "It's not that bad.",
            "It's not that bad. You've got four big windows, charming company...er...",
        ),
        WISH,
    ]),
    Step::Label("no"),
    Step::Npc(&[
        "Pet!! Nah mate. I fink you'd find dat you'd be my pet!! We is not makin good pets.",
    ]),
    Step::Player(&["Really? Why not?"]),
    Step::Npc(&["Coz...errr..."]),
    Step::Npc(&["We bite! Yeah we is biting and...and...er..."]),
    Step::Npc(&[
        "We is fire risk! Yeah dat's it! We be burning down your housey and stealin' all ya shiny gems. Oh, and da beads!! Mmmm, beads.",
    ]),
    Step::Player(&["Fire risk? How does that work?"]),
    Step::Npc(&["Is those wizzies. Dey don't like de imps so dey make us go BOOOM!!"]),
    Step::Goto("end"),
    Step::Label("not bad"),
    Step::Npc(&[
        "Yeah, we's love tiny, crampt space. It be magical. But I is a busy imp, innit? Dragons needin' ticklin', shiny relics needin' stealin', you know how it goes.",
    ]),
    Step::Npc(&["So, if you's know whas good for ya, you'd be lettin' me go, right?"]),
    Step::Options(&[NO, WISH]),
    Step::Label("wish"),
    Step::Npc(&["Nah, mate. Dunno what you're chirpin' about."]),
    Step::Player(&[
        "Well, you're a magical creature aren't you? Surely I",
        "get some wishes for capturing you, or releasing you, or",
        "something?",
    ]),
    Step::Npc(&[
        "I'm finking dat you be a bit confoosed. I is an imp, not",
        "some namby-pamby genie or some kinda fairy. Ye can",
        "tell by the horns.",
    ]),
    Step::Npc(&[
        "Sayin' dat, I don't fancy being cooped up like one of",
        "me uncle's pigeons. Tell you what, is there anything",
        "you need deliverin' to the bank? I may not be no",
        "cunjerer or sommink like dat, but I can get about nice",
    ]),
    Step::Npc(&[
        "an quick like. If you let me scarper, I'll take a couple of",
        "fings to the bank for ya. You game?",
    ]),
    Step::Options(&[
        OK2,
        (
            "three",
            "Surely it should be three items?",
            "Surely it should be three items? Then it's one item per wish.",
        ),
        NOTHING,
    ]),
    Step::Label("ok2"),
    Step::Exec(Exec::Open(BOX_TWO)),
    Step::Label("ok1"),
    Step::Exec(Exec::Open(BOX_ONE)),
    Step::Label("three"),
    Step::Npc(&[
        "I've already told ya, I ain't no bloomin' fairy. Besides, you know wot dey say, three's a crowd innit? I don't fink I can hop about carryin' more dan 2 fings.",
    ]),
    Step::Options(&[OK2, NOTHING]),
    Step::Label("nothing"),
    Step::Npc(&[
        "Great, just blinkin great, dat is. I'll just sit about",
        "countin' zombie sheep then. One...two...two and a",
        "bit...three and a bit more... I don't fink sheep 'ave dat",
        "many legs...",
    ]),
    Step::Goto("end"),
];

/// The start label [`Exec::Start`] loads for a box.
pub fn start_label(box_id: i32) -> &'static str {
    if box_id == BOX_TWO {
        "two start"
    } else {
        "one start"
    }
}

/// [`Exec::Open`]'s body before `end()`: `openInterface(player,
/// RELEASE_IFACE)` and `setText(player, box)`.
pub fn exec_open<H: Host>(h: &mut H, p: &H::Player, box_id: i32) -> Result<()> {
    h.open_interface(p, RELEASE_IFACE)?;
    set_text(h, p, box_id, false)
}
