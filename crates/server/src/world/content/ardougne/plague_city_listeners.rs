//! Plague City's listeners and the content they open:
//! `PlagueCityListeners` (content/region/kandarin/ardougne/quest/plaguecity/
//! PlagueCityListeners.kt) with its four dialogue files and the magic
//! scroll's, `MournerKidnapDialogue` and `MournerKidnapDialogueFile`
//! (dialogue/mourners/MournerKidnapDialogue.kt), `UndergroundCutscene`
//! (UndergroundCutscene.kt), and West Ardougne's `SarahsBox` and
//! `MournerHQDoors` (westardougne/handlers/).
//!
//! Every body is over [`World`], whose answers are the world's: the live
//! world's (world/live/plague_city.rs) or the corpus's recording world
//! (oracle/plague-city/native.rs). The registrations, handlers, queued
//! scripts, dialogue files and cutscene stages are checked against
//! fixtures/plague-city (docs/plague-city.md).

/// A location `[x, y, z]`.
pub type Loc = [i32; 3];
/// A scenery node `[id, x, y, z]`.
pub type Scen = [i32; 4];

/// What a body can fail with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException (`!!` on a null).
    Null,
    /// A ClassCastException (an attribute of the other type, `as`).
    ClassCast,
    /// Kotlin's UninitializedPropertyAccessException (the cutscene's
    /// `lateinit base` before `loadRegion`).
    Uninitialized,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scanned class names.
pub const LISTENERS_CLASS: &str =
    "content.region.kandarin.ardougne.quest.plaguecity.PlagueCityListeners";
pub const SARAHS_BOX_CLASS: &str =
    "content.region.kandarin.ardougne.westardougne.handlers.SarahsBox";
pub const MOURNER_HQ_CLASS: &str =
    "content.region.kandarin.ardougne.westardougne.handlers.MournerHQDoors";
/// UndergroundCutscene's class.
pub const CUTSCENE_CLASS: &str =
    "content.region.kandarin.ardougne.quest.plaguecity.UndergroundCutscene";
pub const KIDNAP_DIALOGUE_CLASS: &str =
    "content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerKidnapDialogue";
pub const QUEST: &str = "PLAGUE_CITY";

/// `PlagueCityListeners.BUCKET_USES_ATTRIBUTE`.
pub const BUCKET_USES: &str = "/save:elena:bucket";
/// `PlagueCityListeners.ARDOUGNE_TELE_ATTRIBUTE`.
pub const ARDOUGNE_TELE: &str = "/save:Ardougne:teleport";
pub const DIG_ATTRIBUTE: &str = "/save:elena:dig";

// org.rs09.consts.
pub const BILLY: i32 = 723;
pub const BRAVEK: i32 = 711;
pub const EDMOND: i32 = 714;
pub const TED: i32 = 721;
pub const ELENA: i32 = 3215;
pub const MOURNER_KIDNAP: i32 = 3216;
pub const MOURNER_HQ: i32 = 347;
pub const MANHOLE_CLOSED: i32 = 2543;
pub const MANHOLE_OPEN: i32 = 2544;
pub const MANHOLE_COVER: i32 = 2545;
pub const BRAVEK_DOOR: i32 = 2528;
pub const MUD_PILE: i32 = 2533;
pub const DUG_HOLE: i32 = 11417;
pub const KIDNAP_DOOR: i32 = 35991;
pub const WARDROBE: i32 = 2525;
pub const MUD_PATCH: i32 = 11418;
pub const GRILL: i32 = 11423;
pub const PIPE: i32 = 2542;
pub const TED_DOOR: i32 = 2537;
pub const BARREL: i32 = 2530;
pub const STAIRS_DOWN: i32 = 2522;
pub const STAIRS_UP: i32 = 2523;
pub const ELENA_DOOR: i32 = 2526;
pub const DOOR_2054: i32 = 2054;
pub const BOX_CLOSED: i32 = 2062;
pub const BOX_OPEN: i32 = 2063;
pub const HQ_DOOR: i32 = 2036;
pub const HQ_TRAPDOOR: i32 = 8783;
pub const MAGIC_SCROLL: i32 = 1505;
pub const SCRUFFY_NOTE: i32 = 1508;
pub const GAS_MASK: i32 = 1506;
pub const BUCKET_OF_WATER: i32 = 1929;
pub const BUCKET: i32 = 1925;
pub const SPADE: i32 = 952;
pub const ROPE: i32 = 954;
pub const BOOK: i32 = 1509;
pub const SMALL_KEY: i32 = 1507;
pub const HANGOVER_CURE: i32 = 1504;
pub const ASHES: i32 = 592;
pub const WARRANT: i32 = 1503;
pub const DOCTORS_GOWN: i32 = 430;
/// `Vars.VARBIT_QUEST_PLAGUE_CITY_EDMOND_TUNNELS` and `..._MUD_PILE`.
pub const VARBIT_EDMOND_TUNNELS: i32 = 1783;
pub const VARBIT_MUD_PILE: i32 = 1785;
/// `Vars.VARBIT_QUEST_PLAGUE_CITY_SEWER` (the grill: the rope tied, the grill removed).
pub const VARBIT_GRILL: i32 = 1787;
/// The dig's location (`onDig`).
pub const DIG_SPOT: Loc = [2566, 3332, 0];
/// `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;

/// The interaction types the classes register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Npc,
    Scenery,
    Item,
}
impl Type {
    pub fn name(self) -> &'static str {
        match self {
            Self::Npc => "NPC",
            Self::Scenery => "SCENERY",
            Self::Item => "ITEM",
        }
    }
}

/// Every lambda the three listener classes register, in source order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lambda {
    Billy,
    ManholeOpen,
    ManholeClose,
    ManholeDown,
    BravekDoor,
    MudPile,
    DugHole,
    ReadScroll,
    ReadNote,
    KidnapDoor,
    Wardrobe,
    WaterOnPatch,
    Dig,
    SpadeOnPatch,
    Grill,
    Pipe,
    RopeOnPipe,
    RopeOnGrill,
    TedDoor,
    Barrel,
    StairsDown,
    StairsUp,
    KeyOnElenaDoor,
    ElenaDoor,
    CureOnBravek,
    Door2054,
    DestGrill,
    DestPipe,
    DestManhole,
    BoxOpen,
    BoxSearch,
    BoxClose,
    HqDoor,
    HqTrapdoor,
}
impl Lambda {
    /// The Kotlin lambda's class (the registry's label).
    pub fn label(self) -> &'static str {
        use Lambda::*;
        match self {
            Billy => "PlagueCityListeners$defineListeners$1",
            ManholeOpen => "PlagueCityListeners$defineListeners$2",
            ManholeClose => "PlagueCityListeners$defineListeners$3",
            ManholeDown => "PlagueCityListeners$defineListeners$4",
            BravekDoor => "PlagueCityListeners$defineListeners$5",
            MudPile => "PlagueCityListeners$defineListeners$6",
            DugHole => "PlagueCityListeners$defineListeners$7",
            ReadScroll => "PlagueCityListeners$defineListeners$8",
            ReadNote => "PlagueCityListeners$defineListeners$9",
            KidnapDoor => "PlagueCityListeners$defineListeners$10",
            Wardrobe => "PlagueCityListeners$defineListeners$11",
            WaterOnPatch => "PlagueCityListeners$defineListeners$12",
            Dig => "PlagueCityListeners$defineListeners$13",
            SpadeOnPatch => "PlagueCityListeners$defineListeners$14",
            Grill => "PlagueCityListeners$defineListeners$15",
            Pipe => "PlagueCityListeners$defineListeners$16",
            RopeOnPipe => "PlagueCityListeners$defineListeners$17",
            RopeOnGrill => "PlagueCityListeners$defineListeners$18",
            TedDoor => "PlagueCityListeners$defineListeners$19",
            Barrel => "PlagueCityListeners$defineListeners$20",
            StairsDown => "PlagueCityListeners$defineListeners$21",
            StairsUp => "PlagueCityListeners$defineListeners$22",
            KeyOnElenaDoor => "PlagueCityListeners$defineListeners$23",
            ElenaDoor => "PlagueCityListeners$defineListeners$24",
            CureOnBravek => "PlagueCityListeners$defineListeners$25",
            Door2054 => "PlagueCityListeners$defineListeners$26",
            DestGrill => "PlagueCityListeners$defineDestinationOverrides$1",
            DestPipe => "PlagueCityListeners$defineDestinationOverrides$2",
            DestManhole => "PlagueCityListeners$defineDestinationOverrides$3",
            BoxOpen => "SarahsBox$defineListeners$1",
            BoxSearch => "SarahsBox$defineListeners$2",
            BoxClose => "SarahsBox$defineListeners$3",
            HqDoor => "MournerHQDoors$defineListeners$1",
            HqTrapdoor => "MournerHQDoors$defineListeners$2",
        }
    }
}

/// One registration (`on`, `onUseWith`, `onDig`, `setDest`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Registration {
    On {
        id: i32,
        ty: Type,
        options: &'static [&'static str],
        lambda: Lambda,
    },
    UseWith {
        ty: Type,
        used: i32,
        with: i32,
        lambda: Lambda,
    },
    Dig {
        at: Loc,
        lambda: Lambda,
    },
    Dest {
        ty: Type,
        id: i32,
        options: &'static [&'static str],
        lambda: Lambda,
    },
}

/// The node a handler receives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node<E> {
    Npc(E),
    Scenery(Scen),
    Item(i32, i32),
}
impl<E> Node<E> {
    /// `node.asScenery()` / `node as Scenery`.
    fn scenery(&self) -> Result<Scen> {
        match self {
            Self::Scenery(s) => Ok(*s),
            _ => Err(Error::ClassCast),
        }
    }
    fn location(&self) -> Option<Loc> {
        match self {
            Self::Scenery([_, x, y, z]) => Some([*x, *y, *z]),
            _ => None,
        }
    }
}

/// What an entity faces (ContentAPI `face(entity, node)`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Face<E> {
    Entity(E),
    Loc(Loc),
}

/// An attribute value as the classes read and write them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attr {
    Bool(bool),
    Int(i32),
}

/// The dialogue files the classes open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// The scroll's anonymous DialogueFile.
    Scroll,
    KidnapDoor,
    TedDoors,
    ElenaDoor,
    MournerKidnap,
    MournerHq,
}
impl FileKind {
    /// The class's simple name, as `openDialogue` names it.
    pub fn class(self) -> &'static str {
        match self {
            Self::Scroll => "PlagueCityListeners$defineListeners$8$1",
            Self::KidnapDoor => "PlagueCityListeners$defineListeners$KidnapDoorDialogue",
            Self::TedDoors => "PlagueCityListeners$defineListeners$TedRehnisonDoors",
            Self::ElenaDoor => "PlagueCityListeners$defineListeners$ElenaDoorDialogue",
            Self::MournerKidnap => "MournerKidnapDialogueFile",
            Self::MournerHq => "MournerHQDoors$defineListeners$MournerHQDialogue",
        }
    }
}

/// A topic of `showTopics` (`Topic(text, stage)`: ASKING, not skipped).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Topic {
    pub text: &'static str,
    pub to_stage: i32,
}

/// The queued scripts' bodies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Script<E> {
    MudPile,
    Dig,
    Pipe,
    Rope,
    /// The kidnap mourners' script, queued on `queue` (the far mourner
    /// from the east, else the close one).
    Mourners {
        queue: E,
    },
}

/// The facial expressions the classes name.
pub mod expr {
    pub const FRIENDLY: &str = "FRIENDLY";
    pub const NEUTRAL: &str = "NEUTRAL";
    pub const CRYING: &str = "CRYING";
    pub const SAD: &str = "SAD";
    pub const WORRIED: &str = "WORRIED";
    pub const THINKING: &str = "THINKING";
    pub const HALF_WORRIED: &str = "HALF_WORRIED";
    pub const ASKING: &str = "ASKING";
    pub const ANNOYED: &str = "ANNOYED";
}

/// The registries a class's `defineListeners` writes to.
pub trait Listen {
    fn listen(&mut self, class: &'static str, r: Registration) -> Result<()>;
}

/// The world the bodies run over. `E` is an entity (the player or an NPC).
pub trait World: Listen {
    type E: Clone + PartialEq;
    /// The acting player.
    fn player(&self) -> Self::E;
    /// `entity.location` (recorded).
    fn location(&mut self, e: &Self::E) -> Result<Loc>;
    /// `npc.id` (not recorded).
    fn npc_id(&mut self, e: &Self::E) -> Result<i32>;
    fn message(&mut self, text: &str) -> Result<()>;
    fn send_dialogue(&mut self, text: &str) -> Result<()>;
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()>;
    fn send_item_dialogue(&mut self, item: i32, text: &str) -> Result<()>;
    fn send_player_dialogue(&mut self, text: &str, expr: &str, hide: bool) -> Result<()>;
    fn send_npc_dialogue(&mut self, npc: i32, text: &str, expr: &str, hide: bool) -> Result<()>;
    /// `openDialogue(player, id, args...)`.
    fn open_dialogue_id(&mut self, id: i32) -> Result<()>;
    /// `openDialogue(player, file, args...)`: `args` the NPC arguments
    /// (`[None]` a null one).
    fn open_dialogue_file(&mut self, file: FileKind, args: &[Option<Self::E>]) -> Result<()>;
    fn open_interface(&mut self, id: i32) -> Result<()>;
    fn set_interface_text(&mut self, text: &str, iface: i32, child: i32) -> Result<()>;
    fn quest_stage(&mut self) -> Result<i32>;
    fn set_quest_stage(&mut self, stage: i32) -> Result<()>;
    fn quest_complete(&mut self) -> Result<bool>;
    fn handle_autowalk_door(&mut self, e: &Self::E, door: Option<Scen>) -> Result<bool>;
    fn replace_scenery(&mut self, s: Scen, with: i32, ticks: i32, loc: Option<Loc>) -> Result<()>;
    fn add_scenery(&mut self, id: i32, at: Loc, rotation: i32, ty: i32) -> Result<Scen>;
    fn remove_scenery(&mut self, s: Scen) -> Result<()>;
    fn get_scenery(&mut self, at: Loc) -> Result<Option<Scen>>;
    fn teleport(&mut self, e: &Self::E, to: Loc, ty: &str) -> Result<bool>;
    fn face(&mut self, e: &Self::E, to: Face<Self::E>) -> Result<()>;
    fn reset_face(&mut self, e: &Self::E) -> Result<()>;
    fn animate(&mut self, e: &Self::E, anim: i32, forced: bool) -> Result<()>;
    fn animate_scenery(&mut self, s: Scen, anim: i32, global: bool) -> Result<()>;
    fn send_chat(&mut self, e: &Self::E, text: &str, delay: i32) -> Result<()>;
    fn send_graphics(&mut self, id: i32, height: i32, at: Loc) -> Result<()>;
    fn impact(&mut self, e: &Self::E, amount: i32, ty: &str) -> Result<()>;
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    fn force_walk(&mut self, e: &Self::E, to: Loc, ty: &str) -> Result<()>;
    #[allow(clippy::too_many_arguments)]
    fn force_move(
        &mut self,
        start: Loc,
        dest: Loc,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<&str>,
        anim: i32,
        callback: bool,
    ) -> Result<()>;
    fn queue_script(
        &mut self,
        e: &Self::E,
        delay: i32,
        strength: &str,
        persist: bool,
        script: Script<Self::E>,
    ) -> Result<()>;
    fn delay_script(&mut self, e: &Self::E, ticks: i32) -> Result<bool>;
    fn stop_executing(&mut self, e: &Self::E) -> Result<bool>;
    /// `getAttribute(entity, key, default)`.
    fn get_attribute(&mut self, key: &str, default: Attr) -> Result<Attr>;
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()>;
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `player.incrementAttribute(key, amount)` (an Int attribute).
    fn increment_attribute(&mut self, key: &str, amount: i32) -> Result<()>;
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `hasAnItem(player, id).exists()`.
    fn has_an_item(&mut self, id: i32) -> Result<bool>;
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn free_slots(&mut self) -> Result<i32>;
    /// `NPC(id)`.
    fn npc_new(&mut self, id: i32) -> Result<Self::E>;
    /// `RegionManager.getLocalNPCs(location, distance)`.
    fn local_npcs(&mut self, at: Loc, distance: i32) -> Result<Vec<Self::E>>;
    /// MournerKidnapDialogueFile's companion (shared by every dialogue).
    fn kidnap_shared(&mut self) -> &mut KidnapShared<Self::E>;
    // The dialogue file's helpers (the open file's speaker `npc`).
    fn npcl(&mut self, npc: Option<&Self::E>, expr: &str, text: &str) -> Result<()>;
    fn npc_lines(&mut self, npc: Option<&Self::E>, expr: &str, lines: &[&str]) -> Result<()>;
    fn playerl(&mut self, expr: &str, text: &str) -> Result<()>;
    fn file_end(&mut self) -> Result<()>;
    fn options(&mut self, options: &[&str]) -> Result<()>;
    /// `showTopics(topics...)`: its answer is not read.
    fn show_topics(&mut self, topics: &[Topic]) -> Result<()>;
    // The player's run setting.
    fn run_toggled(&mut self) -> Result<bool>;
    fn toggle_run(&mut self) -> Result<()>;
    // The Kotlin Cutscene utility's members (UndergroundCutscene's `this`).
    fn cs_set_exit(&mut self, at: Loc) -> Result<()>;
    fn cs_load_region(&mut self, region: i32) -> Result<()>;
    /// `base` (lateinit: [`Error::Uninitialized`] before loadRegion).
    fn cs_base(&mut self) -> Result<Loc>;
    fn cs_add_npc(&mut self, id: i32, rx: i32, ry: i32, dir: &str, plane: i32) -> Result<()>;
    fn cs_get_npc(&mut self, id: i32) -> Result<Option<Self::E>>;
    fn cs_fade_to_black(&mut self) -> Result<()>;
    fn cs_fade_from_black(&mut self) -> Result<()>;
    fn cs_teleport(&mut self, e: &Self::E, rx: i32, ry: i32, plane: i32) -> Result<()>;
    fn cs_move(&mut self, e: &Self::E, rx: i32, ry: i32) -> Result<()>;
    /// `dialogueUpdate(npc, expr, message, hide = hide)`: its continue
    /// action the default (`incrementStage()`).
    fn cs_dialogue_update(&mut self, npc: i32, expr: &str, text: &str, hide: bool) -> Result<()>;
    fn cs_timed_update(&mut self, ticks: i32, new_stage: i32) -> Result<()>;
    /// `end { setQuestStage(player, PLAGUE_CITY, 7) }` ([`cutscene_end_actions`]).
    fn cs_end(&mut self) -> Result<()>;
    fn cs_move_camera(&mut self, rx: i32, ry: i32, height: i32, speed: i32) -> Result<()>;
    fn cs_rotate_camera(&mut self, rx: i32, ry: i32, height: i32, speed: i32) -> Result<()>;
}

/// MournerKidnapDialogueFile's companion fields.
#[derive(Clone, Debug)]
pub struct KidnapShared<E> {
    pub close: Option<E>,
    pub far: Option<E>,
    pub east: bool,
}
impl<E> Default for KidnapShared<E> {
    fn default() -> Self {
        Self {
            close: None,
            far: None,
            east: false,
        }
    }
}

/// `MournerKidnapDialogueFile.eDoor`, `wDoor`.
pub const EAST_DOOR: Loc = [2540, 3273, 0];
pub const WEST_DOOR: Loc = [2533, 3273, 0];

/// PlagueCityListeners' `defineListeners` then `defineDestinationOverrides`.
pub fn define_listeners<W: Listen + ?Sized>(w: &mut W) -> Result<()> {
    use Lambda::*;
    use Registration::*;
    use Type::*;
    let c = LISTENERS_CLASS;
    let on = |id, ty, options, lambda| On {
        id,
        ty,
        options,
        lambda,
    };
    let regs = [
        on(BILLY, Npc, &["talk-to"][..], Billy),
        on(MANHOLE_CLOSED, Scenery, &["open"], ManholeOpen),
        on(MANHOLE_COVER, Scenery, &["close"], ManholeClose),
        on(MANHOLE_OPEN, Scenery, &["climb-down"], ManholeDown),
        on(BRAVEK_DOOR, Scenery, &["open"], BravekDoor),
        on(MUD_PILE, Scenery, &["climb"], MudPile),
        on(DUG_HOLE, Scenery, &["Climb-down"], DugHole),
        on(MAGIC_SCROLL, Item, &["read"], ReadScroll),
        on(SCRUFFY_NOTE, Item, &["read"], ReadNote),
        on(KIDNAP_DOOR, Scenery, &["open"], KidnapDoor),
        on(WARDROBE, Scenery, &["search"], Wardrobe),
        UseWith {
            ty: Scenery,
            used: BUCKET_OF_WATER,
            with: MUD_PATCH,
            lambda: WaterOnPatch,
        },
        Registration::Dig {
            at: DIG_SPOT,
            lambda: Lambda::Dig,
        },
        UseWith {
            ty: Scenery,
            used: SPADE,
            with: MUD_PATCH,
            lambda: SpadeOnPatch,
        },
        on(GRILL, Scenery, &["open"], Grill),
        on(PIPE, Scenery, &["climb-up"], Pipe),
        UseWith {
            ty: Scenery,
            used: ROPE,
            with: PIPE,
            lambda: RopeOnPipe,
        },
        UseWith {
            ty: Scenery,
            used: ROPE,
            with: GRILL,
            lambda: RopeOnGrill,
        },
        on(TED_DOOR, Scenery, &["open"], TedDoor),
        on(BARREL, Scenery, &["search"], Barrel),
        on(STAIRS_DOWN, Scenery, &["walk-down"], StairsDown),
        on(STAIRS_UP, Scenery, &["walk-up"], StairsUp),
        UseWith {
            ty: Scenery,
            used: SMALL_KEY,
            with: ELENA_DOOR,
            lambda: KeyOnElenaDoor,
        },
        on(ELENA_DOOR, Scenery, &["open"], ElenaDoor),
        UseWith {
            ty: Npc,
            used: HANGOVER_CURE,
            with: BRAVEK,
            lambda: CureOnBravek,
        },
        on(DOOR_2054, Scenery, &["open"], Door2054),
        Dest {
            ty: Scenery,
            id: GRILL,
            options: &["open"],
            lambda: DestGrill,
        },
        Dest {
            ty: Scenery,
            id: PIPE,
            options: &["climb-up"],
            lambda: DestPipe,
        },
        Dest {
            ty: Scenery,
            id: MANHOLE_OPEN,
            options: &["climb-down"],
            lambda: DestManhole,
        },
    ];
    for r in regs {
        w.listen(c, r)?;
    }
    Ok(())
}

/// SarahsBox's `defineListeners`.
pub fn define_sarahs_box<W: Listen + ?Sized>(w: &mut W) -> Result<()> {
    use Registration::On;
    let c = SARAHS_BOX_CLASS;
    w.listen(
        c,
        On {
            id: BOX_CLOSED,
            ty: Type::Scenery,
            options: &["open"],
            lambda: Lambda::BoxOpen,
        },
    )?;
    w.listen(
        c,
        On {
            id: BOX_OPEN,
            ty: Type::Scenery,
            options: &["search"],
            lambda: Lambda::BoxSearch,
        },
    )?;
    w.listen(
        c,
        On {
            id: BOX_OPEN,
            ty: Type::Scenery,
            options: &["close"],
            lambda: Lambda::BoxClose,
        },
    )
}

/// MournerHQDoors' `defineListeners`.
pub fn define_mourner_hq<W: Listen + ?Sized>(w: &mut W) -> Result<()> {
    use Registration::On;
    let c = MOURNER_HQ_CLASS;
    w.listen(
        c,
        On {
            id: HQ_DOOR,
            ty: Type::Scenery,
            options: &["open"],
            lambda: Lambda::HqDoor,
        },
    )?;
    w.listen(
        c,
        On {
            id: HQ_TRAPDOOR,
            ty: Type::Scenery,
            options: &["open"],
            lambda: Lambda::HqTrapdoor,
        },
    )
}

fn bool_attr(a: Attr) -> Result<bool> {
    match a {
        Attr::Bool(b) => Ok(b),
        Attr::Int(_) => Err(Error::ClassCast),
    }
}
fn int_attr(a: Attr) -> Result<i32> {
    match a {
        Attr::Int(i) => Ok(i),
        Attr::Bool(_) => Err(Error::ClassCast),
    }
}

/// An `on(...)` handler `(player, node)`.
pub fn on<W: World + ?Sized>(w: &mut W, lambda: Lambda, node: &Node<W::E>) -> Result<bool> {
    use Lambda::*;
    let p = w.player();
    match lambda {
        Billy => {
            w.message("Billy isn't interested in talking.")?;
        }
        ManholeOpen => {
            let s = node.scenery()?;
            w.replace_scenery(s, MANHOLE_OPEN, -1, None)?;
            w.add_scenery(MANHOLE_COVER, [s[1], s[2] - 1, 0], 0, 10)?;
            w.message("You pull back the manhole cover.")?;
        }
        ManholeClose => {
            let s = node.scenery()?;
            w.remove_scenery(s)?;
            if let Some(m) = w.get_scenery([s[1], s[2] + 1, 0])? {
                w.replace_scenery(m, MANHOLE_CLOSED, -1, None)?;
            }
            w.message("You close the manhole cover.")?;
        }
        ManholeDown => {
            w.teleport(&p, [2514, 9739, 0], "INSTANT")?;
            w.face(&p, Face::Loc([2514, 9740, 0]))?;
            w.message("You climb down through the manhole.")?;
        }
        BravekDoor => {
            if w.quest_stage()? >= 13 {
                w.handle_autowalk_door(&p, Some(node.scenery()?))?;
            } else {
                w.send_npc_dialogue(
                    BRAVEK,
                    "Go away, I'm busy! I'm... Umm... In a meeting!",
                    expr::NEUTRAL,
                    false,
                )?;
                w.message("The door won't open")?;
            }
        }
        MudPile => {
            w.animate(&p, 828, false)?;
            w.queue_script(&p, 2, "WEAK", false, Script::MudPile)?;
        }
        DugHole => {
            w.teleport(&p, [2518, 9759, 0], "INSTANT")?;
            w.send_dialogue("You climb down the tunnel into the sewer.")?;
        }
        ReadScroll => {
            let Node::Item(id, amount) = node else {
                return Err(Error::Binding(
                    "removeItem of a node that is not an item".into(),
                ));
            };
            if !w.remove_item(*id, *amount)? {
                return Ok(false);
            }
            if bool_attr(w.get_attribute(ARDOUGNE_TELE, Attr::Bool(false))?)? {
                let at = w.location(&p)?;
                w.send_graphics(157, 96, at)?;
                w.impact(&p, 0, "NORMAL")?;
                w.message("The scroll explodes.")?;
                w.add_item(ASHES, 1)?;
            } else {
                w.set_attribute(ARDOUGNE_TELE, Attr::Bool(true))?;
                w.open_dialogue_file(FileKind::Scroll, &[])?;
            }
        }
        ReadNote => {
            w.message("You guess it really says something slightly different.")?;
            w.open_interface(222)?;
            w.set_interface_text(&SCRUFFY_NOTES.join("<br>"), 222, 4)?;
        }
        KidnapDoor => {
            if w.quest_stage()? > 16 {
                w.handle_autowalk_door(&p, Some(node.scenery()?))?;
            } else {
                let at = node.location().ok_or(Error::Null)?;
                w.force_walk(&p, [at[0], at[1], 0], "smart")?;
                w.open_dialogue_file(FileKind::KidnapDoor, &[])?;
            }
        }
        Wardrobe => {
            if w.quest_stage()? >= 2 && !w.has_an_item(GAS_MASK)? {
                if w.free_slots()? == 0 {
                    w.send_item_dialogue(
                        GAS_MASK,
                        "You find a protective mask but you don't have enough room to take it.",
                    )?;
                } else {
                    w.send_item_dialogue(GAS_MASK, "You find a protective mask.")?;
                    w.add_item(GAS_MASK, 1)?;
                }
                return Ok(true);
            }
            w.message("You search the wardrobe but you find nothing.")?;
            return Ok(false);
        }
        Grill => {
            if w.quest_stage()? == 4 {
                w.send_dialogue("The grill is too secure. You can't pull it off alone.")?;
                w.animate(&p, 3192, false)?;
                w.set_quest_stage(5)?;
            } else {
                w.send_dialogue("There is a grill blocking your way")?;
            }
        }
        Pipe => {
            if w.quest_stage()? >= 7 {
                if w.in_equipment(GAS_MASK, 1)? {
                    w.animate(&p, 10580, true)?;
                    w.queue_script(&p, 3, "SOFT", false, Script::Pipe)?;
                    w.force_move(
                        [2514, 9739, 0],
                        [2514, 9734, 0],
                        0,
                        5,
                        Some("SOUTH"),
                        819,
                        false,
                    )?;
                } else {
                    w.send_npc_dialogue(
                        EDMOND,
                        "I can't let you enter the city without your gas mask on.",
                        expr::NEUTRAL,
                        false,
                    )?;
                }
            } else {
                w.send_dialogue("There is a grill blocking your way")?;
            }
        }
        TedDoor => {
            if w.quest_stage()? >= 9 {
                w.handle_autowalk_door(&p, Some(node.scenery()?))?;
            } else {
                w.open_dialogue_file(FileKind::TedDoors, &[])?;
            }
        }
        Barrel => {
            if w.in_inventory(SMALL_KEY, 1)? {
                w.message("You don't find anything interesting.")?;
                return Ok(true);
            }
            w.send_item_dialogue(SMALL_KEY, "You find a small key in the barrel.")?;
            // The lambda's value is the else branch's: addItem's answer.
            return w.add_item(SMALL_KEY, 1);
        }
        StairsDown => {
            w.message("You walk down the stairs...")?;
            w.teleport(&p, [2537, 9671, 0], "INSTANT")?;
        }
        StairsUp => {
            w.teleport(&p, [2536, 3271, 0], "INSTANT")?;
            w.message("You walk up the stairs...")?;
        }
        ElenaDoor => {
            if w.quest_stage()? >= 99 || w.has_an_item(SMALL_KEY)? {
                w.handle_autowalk_door(&p, Some(node.scenery()?))?;
            } else {
                w.open_dialogue_file(FileKind::ElenaDoor, &[])?;
            }
        }
        Door2054 => {
            if w.quest_complete()? {
                w.handle_autowalk_door(&p, Some(node.scenery()?))?;
            } else {
                w.message("This door is locked")?;
            }
        }
        BoxOpen => {
            w.replace_scenery(node.scenery()?, BOX_OPEN, -1, None)?;
        }
        BoxSearch => {
            if w.quest_complete()?
                && w.has_space_for(DOCTORS_GOWN, 1)?
                && !w.has_an_item(DOCTORS_GOWN)?
            {
                w.message("You find a medical gown in the box.")?;
                w.add_item(DOCTORS_GOWN, 1)?;
                return Ok(true);
            }
            w.message("You search the box but find nothing")?;
        }
        BoxClose => {
            w.replace_scenery(node.scenery()?, BOX_CLOSED, -1, None)?;
        }
        HqDoor => {
            if w.quest_complete()? {
                w.handle_autowalk_door(&p, Some(node.scenery()?))?;
            } else {
                w.open_dialogue_file(FileKind::MournerHq, &[])?;
            }
        }
        HqTrapdoor => {
            w.teleport(&p, [2044, 4649, 0], "INSTANT")?;
        }
        other => return Err(Error::Binding(format!("{other:?} is not an on handler"))),
    }
    Ok(true)
}

/// The scruffy note's lines (`scruffyNote`).
pub const SCRUFFY_NOTES: [&str; 5] = [
    "Got a bncket of nnilk",
    "Tlen qrind sorne lhoculate",
    "vnith a pestal and rnortar",
    "ald the grourd dlocolate to tho milt",
    "fnales add 5cme snape gras5",
];

/// An `onUseWith(...)` handler `(player, used, with)`.
pub fn use_with<W: World + ?Sized>(w: &mut W, lambda: Lambda, with: &Node<W::E>) -> Result<bool> {
    use Lambda::*;
    let p = w.player();
    match lambda {
        WaterOnPatch => {
            if (0..=2).contains(&int_attr(w.get_attribute(BUCKET_USES, Attr::Int(0))?)?)
                && w.remove_item(BUCKET_OF_WATER, 1)?
            {
                w.animate(&p, 2283, false)?;
                w.send_dialogue_lines(&[
                    "You pour water onto the soil.",
                    "The soil softens slightly.",
                ])?;
                w.increment_attribute(BUCKET_USES, 1)?;
                w.add_item(BUCKET, 1)?;
                return Ok(true);
            } else if int_attr(w.get_attribute(BUCKET_USES, Attr::Int(0))?)? == 3
                && w.remove_item(BUCKET_OF_WATER, 1)?
            {
                w.animate(&p, 2283, false)?;
                w.increment_attribute(BUCKET_USES, 1)?;
                w.send_dialogue_lines(&[
                    "You pour water onto the soil.",
                    "The soil is now soft enough to dig into.",
                ])?;
                w.set_attribute(DIG_ATTRIBUTE, Attr::Bool(true))?;
                w.add_item(BUCKET, 1)?;
            } else {
                w.send_dialogue(
                    "You don't need to pour on any more water the soil is soft enough already.",
                )?;
            }
        }
        SpadeOnPatch => dig(w)?,
        RopeOnPipe => {
            w.send_player_dialogue("Maybe I should try opening it first.", expr::NEUTRAL, false)?;
        }
        RopeOnGrill => {
            if w.remove_item(ROPE, 1)? {
                w.queue_script(&p, 1, "WEAK", false, Script::Rope)?;
                return Ok(true);
            }
            w.message("Nothing interesting happens.")?;
        }
        KeyOnElenaDoor => {
            w.handle_autowalk_door(&p, Some(with.scenery()?))?;
            w.send_dialogue("You unlock the door.")?;
        }
        CureOnBravek => {
            w.open_dialogue_id(BRAVEK)?;
        }
        other => {
            return Err(Error::Binding(format!(
                "{other:?} is not a use-with handler"
            )));
        }
    }
    Ok(true)
}

/// The dig (`dig(player)`): the `onDig` handler and the spade on the patch.
pub fn dig<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let p = w.player();
    if bool_attr(w.get_attribute(DIG_ATTRIBUTE, Attr::Bool(false))?)? {
        w.remove_attribute(BUCKET_USES)?;
        w.queue_script(&p, 1, "WEAK", false, Script::Dig)
    } else {
        w.message("Nothing interesting happens.")
    }
}

/// A destination override `(entity, node)`.
pub fn dest<E>(lambda: Lambda, node: &Node<E>) -> Result<Loc> {
    match lambda {
        Lambda::DestGrill | Lambda::DestPipe => Ok([2514, 9739, 0]),
        Lambda::DestManhole => {
            let at = node.location().ok_or(Error::Null)?;
            Ok([at[0], at[1] + 1, 0])
        }
        other => Err(Error::Binding(format!(
            "{other:?} is not a destination override"
        ))),
    }
}

/// A queued script's body at `stage`: its answer.
pub fn script<W: World + ?Sized>(w: &mut W, s: &Script<W::E>, stage: i32) -> Result<bool> {
    let p = w.player();
    match s {
        Script::MudPile => {
            w.teleport(&p, [2566, 3332, 0], "INSTANT")?;
            w.send_dialogue("You climb up the mud pile.")?;
            Ok(true)
        }
        Script::Dig => {
            match stage {
                0 => w.send_item_dialogue(
                    SPADE,
                    "You dig deep into the soft soil... Suddenly it crumbles away!",
                )?,
                1 => w.animate(&p, 830, false)?,
                3 => {
                    w.teleport(&p, [2518, 9759, 0], "INSTANT")?;
                    w.set_quest_stage(4)?;
                    w.set_varbit(VARBIT_EDMOND_TUNNELS, 1, false)?;
                    w.set_varbit(VARBIT_MUD_PILE, 1, false)?;
                    w.send_dialogue_lines(&[
                        "You fall through...",
                        "...you land in the sewer.",
                        "Edmond follows you down the hole.",
                    ])?;
                    w.remove_attribute(DIG_ATTRIBUTE)?;
                    return w.stop_executing(&p);
                }
                _ => {}
            }
            w.delay_script(&p, 1)
        }
        Script::Pipe => {
            w.teleport(&p, [2529, 3304, 0], "INSTANT")?;
            w.send_dialogue("You climb up through the sewer pipe.")?;
            w.stop_executing(&p)
        }
        Script::Rope => {
            match stage {
                0 => w.force_walk(&p, [2514, 9740, 0], "SMART")?,
                2 => w.face(&p, Face::Loc([2514, 9739, 0]))?,
                3 => {
                    w.animate(&p, 3191, false)?;
                    w.set_varbit(VARBIT_GRILL, 5, true)?;
                }
                4 => {
                    w.set_quest_stage(6)?;
                    w.send_item_dialogue(
                        ROPE,
                        "You tie the end of the rope to the sewer pipe's grill.",
                    )?;
                    return w.stop_executing(&p);
                }
                _ => {}
            }
            w.delay_script(&p, 1)
        }
        Script::Mourners { queue } => mourners_script(w, queue, stage),
    }
}

fn close<W: World + ?Sized>(w: &mut W) -> Result<W::E> {
    w.kidnap_shared().close.clone().ok_or(Error::Null)
}
fn far<W: World + ?Sized>(w: &mut W) -> Result<W::E> {
    w.kidnap_shared().far.clone().ok_or(Error::Null)
}

fn mourners_script<W: World + ?Sized>(w: &mut W, queue: &W::E, stage: i32) -> Result<bool> {
    let p = w.player();
    match stage {
        0 => {
            w.file_end()?;
            let east = w.kidnap_shared().east;
            w.force_walk(&p, if east { EAST_DOOR } else { WEST_DOOR }, "smart")?;
            let (c, f) = (close(w)?, far(w)?);
            w.face(&c, Face::Entity(f))?;
            w.send_chat(
                &c,
                "Hay... I got someone here with a warrant from Bravek, what should we do?",
                -1,
            )?;
            if w.quest_stage()? < 17 {
                w.set_quest_stage(17)?;
            }
            return w.delay_script(queue, 1);
        }
        3 => {
            let (c, f) = (close(w)?, far(w)?);
            w.face(&f, Face::Entity(c))?;
            w.send_chat(&f, "Well you can't let them in...", -1)?;
            return w.delay_script(queue, 1);
        }
        5 => {
            w.reset_face(&p)?;
            return w.delay_script(queue, 1);
        }
        6 => {
            if w.location(&p)?[1] > 3272 {
                let east = w.kidnap_shared().east;
                let door = w.get_scenery(if east { EAST_DOOR } else { WEST_DOOR })?;
                w.handle_autowalk_door(&p, door)?;
            }
            w.send_dialogue(
                "You wait until the mourner's back is turned and sneak into the building.",
            )?;
            let c = close(w)?;
            w.reset_face(&c)?;
            let f = far(w)?;
            w.reset_face(&f)?;
            return w.delay_script(queue, 1);
        }
        10 => {
            let c = close(w)?;
            let cx = w.location(&c)?[0];
            w.face(&c, Face::Loc([cx, 3275, 0]))?;
            let f = far(w)?;
            let fx = w.location(&f)?[0];
            w.face(&f, Face::Loc([fx, 3275, 0]))?;
            return w.stop_executing(queue);
        }
        _ => {}
    }
    w.delay_script(queue, 1)
}

/// `MournerKidnapDialogue.handle`: the file opened with the plugin's NPC.
pub fn kidnap_dialogue_handle<W: World + ?Sized>(w: &mut W, npc: Option<W::E>) -> Result<bool> {
    // `openDialogue(player, file, npc)`: `args` is `vararg Any`, and the
    // plugin's `npc` is a Java platform type, so a null speaker fails
    // Kotlin's null check before the file opens.
    let npc = npc.ok_or(Error::Null)?;
    w.open_dialogue_file(FileKind::MournerKidnap, &[Some(npc)])?;
    Ok(true)
}

/// `MournerKidnapDialogue.getIds`.
pub const KIDNAP_IDS: [i32; 1] = [MOURNER_KIDNAP];

/// A dialogue file's `handle(componentID, buttonID)`: `npc` is the file's
/// speaker field (a file that assigns its own sets it), `stage` its stage.
pub fn file_handle<W: World + ?Sized>(
    w: &mut W,
    kind: FileKind,
    npc: &mut Option<W::E>,
    stage: &mut i32,
    button: i32,
) -> Result<()> {
    use expr::*;
    let p = w.player();
    match kind {
        FileKind::Scroll => match *stage {
            0 => {
                w.send_item_dialogue(MAGIC_SCROLL, "You memorise what is written on the scroll.")?;
                *stage += 1;
            }
            1 => {
                w.send_dialogue(
                    "You can now cast the Ardougne Teleport spell provided you have the required runes and magic level.",
                )?;
                *stage = END_DIALOGUE;
            }
            _ => {}
        },
        FileKind::KidnapDoor => match *stage {
            0 => {
                let x = w.location(&p)?[0];
                w.face(&p, Face::Loc([x, 3270, 0]))?;
                w.send_dialogue("The door won't open. You notice a black cross on the door.")?;
                *stage += 1;
            }
            1 => {
                let m = w.npc_new(MOURNER_KIDNAP)?;
                w.open_dialogue_file(FileKind::MournerKidnap, &[Some(m)])?;
            }
            _ => {}
        },
        FileKind::TedDoors => {
            *npc = Some(w.npc_new(TED)?);
            let n = npc.clone();
            match *stage {
                0 => {
                    w.npcl(n.as_ref(), FRIENDLY, "Go away. We don't want any.")?;
                    *stage = if w.has_an_item(BOOK)? {
                        *stage + 1
                    } else {
                        END_DIALOGUE
                    };
                }
                1 => {
                    w.playerl(
                        NEUTRAL,
                        "I'm a friend of Jethick's, I have come to return a book he borrowed.",
                    )?;
                    *stage += 1;
                }
                2 => {
                    w.npc_lines(
                        n.as_ref(),
                        FRIENDLY,
                        &["Oh... why didn't you say, come in then."],
                    )?;
                    *stage += 1;
                }
                3 => {
                    w.send_item_dialogue(BOOK, "You hand the book to Ted as you enter.")?;
                    let door = w.get_scenery([2531, 3328, 0])?;
                    w.handle_autowalk_door(&p, door)?;
                    w.set_quest_stage(9)?;
                    w.remove_item(BOOK, 1)?;
                    *stage += 1;
                }
                4 => {
                    w.npcl(n.as_ref(), NEUTRAL, "Thanks, I've been missing that.")?;
                    *stage = END_DIALOGUE;
                }
                _ => {}
            }
        }
        FileKind::ElenaDoor => {
            *npc = Some(w.npc_new(ELENA)?);
            let n = npc.clone();
            match *stage {
                0 => {
                    w.send_dialogue("The door is locked.")?;
                    *stage += 1;
                }
                1 => {
                    w.npcl(n.as_ref(), CRYING, "Hey get me out of here please!")?;
                    *stage += 1;
                }
                2 => {
                    w.playerl(FRIENDLY, "I would do but I don't have a key.")?;
                    *stage += 1;
                }
                3 => {
                    w.npcl(
                        n.as_ref(),
                        SAD,
                        "I think there may be one around somewhere. I'm sure I heard them stashing it somewhere.",
                    )?;
                    *stage += 1;
                }
                4 => {
                    w.options(&["Have you caught the plague?", "Okay, I'll look for it."])?;
                    *stage += 1;
                }
                5 => match button {
                    1 => {
                        w.playerl(WORRIED, "Have you caught the plague?")?;
                        *stage = 6;
                    }
                    2 => {
                        w.playerl(NEUTRAL, "Okay, I'll look for it.")?;
                        *stage = END_DIALOGUE;
                    }
                    _ => {}
                },
                6 => {
                    w.npcl(n.as_ref(), HALF_WORRIED, "No, I have none of the symptoms.")?;
                    *stage += 1;
                }
                7 => {
                    w.playerl(
                        THINKING,
                        "Strange, I was told this house was plague infected.",
                    )?;
                    *stage += 1;
                }
                8 => {
                    w.npcl(
                        n.as_ref(),
                        THINKING,
                        "I suppose that was a cover up by the kidnappers.",
                    )?;
                    *stage = END_DIALOGUE;
                }
                _ => {}
            }
        }
        FileKind::MournerHq => {
            *npc = Some(w.npc_new(MOURNER_HQ)?);
            if *stage == 0 {
                w.npcl(npc.as_ref(), ANNOYED, "Who are you? Go away!")?;
                *stage = END_DIALOGUE;
            }
        }
        FileKind::MournerKidnap => mourner_kidnap_file(w, npc.as_ref(), stage)?,
    }
    Ok(())
}

const KIDNAP: i32 = 10;
const FEAR: i32 = 30;
const CLEARANCE: i32 = 40;
const PLAGUE_LINE: &str =
    " I'd stand away from there. That black cross means that house has been touched by the plague.";

fn mourner_kidnap_file<W: World + ?Sized>(
    w: &mut W,
    npc: Option<&W::E>,
    stage: &mut i32,
) -> Result<()> {
    use expr::*;
    let p = w.player();
    if *stage == 0 {
        let at = w.location(&p)?;
        for it in w.local_npcs(at, 2)? {
            if w.npc_id(&it)? == MOURNER_KIDNAP {
                w.kidnap_shared().close = Some(it.clone());
                w.reset_face(&it)?;
                w.face(&it, Face::Entity(p.clone()))?;
                w.face(&p, Face::Entity(it))?;
            }
        }
        let east = w.location(&p)?[0] > 2537;
        w.kidnap_shared().east = east;
    }
    if w.has_an_item(WARRANT)? {
        match *stage {
            0 => {
                w.npcl(npc, NEUTRAL, PLAGUE_LINE)?;
                *stage += 1;
            }
            1 => {
                w.playerl(FRIENDLY, " I have a warrant from Bravek to enter here.")?;
                *stage += 1;
            }
            2 => {
                w.npcl(
                    npc,
                    HALF_WORRIED,
                    " This is highly irregular. Please wait...",
                )?;
                *stage += 1;
            }
            3 => {
                let at = w.location(&p)?;
                for it in w.local_npcs(at, 10)? {
                    let close = w.kidnap_shared().close.clone();
                    if w.npc_id(&it)? == MOURNER_KIDNAP && Some(&it) != close.as_ref() {
                        w.kidnap_shared().far = Some(it.clone());
                        w.reset_face(&it)?;
                    }
                }
                let shared = w.kidnap_shared();
                let queue = if shared.east {
                    shared.far.clone()
                } else {
                    shared.close.clone()
                };
                let queue = queue.ok_or(Error::Null)?;
                w.queue_script(&queue.clone(), 1, "WEAK", false, Script::Mourners { queue })?;
            }
            _ => {}
        }
        return Ok(());
    }
    match *stage {
        0 => {
            w.npcl(npc, NEUTRAL, PLAGUE_LINE)?;
            *stage = if w.quest_stage()? == 11 {
                *stage + 1
            } else {
                END_DIALOGUE
            };
        }
        1 => w.show_topics(&[
            Topic {
                text: "But I think a kidnap victim is in here.",
                to_stage: KIDNAP,
            },
            Topic {
                text: "I fear not a mere plague.",
                to_stage: FEAR,
            },
            Topic {
                text: "Thanks for the warning.",
                to_stage: END_DIALOGUE,
            },
        ])?,
        KIDNAP => {
            w.npcl(
                npc,
                NEUTRAL,
                "Sounds unlikely, even kidnappers wouldn't go in there. Even if someone is in there, they're probably dead by now.",
            )?;
            *stage += 1;
        }
        11 => w.show_topics(&[
            Topic {
                text: "Good point.",
                to_stage: END_DIALOGUE,
            },
            Topic {
                text: "I want to check anyway.",
                to_stage: KIDNAP + 2,
            },
        ])?,
        12 => {
            w.npcl(npc, NEUTRAL, "You don't have clearance to go in there.")?;
            *stage = CLEARANCE;
        }
        FEAR => {
            w.npcl(
                npc,
                NEUTRAL,
                " That's irrelevant. You don't have clearance to go in there.",
            )?;
            *stage = CLEARANCE;
        }
        CLEARANCE => {
            w.playerl(ASKING, " How do I get clearance?")?;
            *stage += 1;
        }
        41 => {
            w.npcl(
                npc,
                NEUTRAL,
                " Well you'd need to apply to the head mourner, or I suppose Bravek the city warder.",
            )?;
            *stage += 1;
        }
        42 => {
            w.npcl(npc, NEUTRAL, " I wouldn't get your hopes up though.")?;
            *stage = END_DIALOGUE;
            w.set_quest_stage(12)?;
        }
        _ => {}
    }
    Ok(())
}

/// UndergroundCutscene's `setup()`.
pub fn cutscene_setup<W: World + ?Sized>(w: &mut W) -> Result<()> {
    w.cs_set_exit([2514, 9740, 0])?;
    if w.run_toggled()? {
        w.toggle_run()?;
    }
    w.cs_load_region(10136)?;
    w.cs_add_npc(EDMOND, 18, 13, "SOUTH", 0)
}

fn transform(base: Loc, dx: i32, dy: i32) -> Loc {
    [base[0] + dx, base[1] + dy, base[2]]
}

/// UndergroundCutscene's `runStage(stage)`.
pub fn cutscene_stage<W: World + ?Sized>(w: &mut W, stage: i32) -> Result<()> {
    let p = w.player();
    let edmond = |w: &mut W| -> Result<W::E> { w.cs_get_npc(EDMOND)?.ok_or(Error::Null) };
    let scenery = |w: &mut W, dy: i32| -> Result<Scen> {
        let base = w.cs_base()?;
        w.get_scenery(transform(base, 18, dy))?.ok_or(Error::Null)
    };
    match stage {
        0 => {
            w.cs_fade_to_black()?;
            w.cs_timed_update(5, -1)?;
        }
        1 => {
            w.cs_teleport(&p, 18, 12, 0)?;
            w.set_varbit(VARBIT_GRILL, 2, true)?;
            w.cs_timed_update(1, -1)?;
        }
        2 => {
            w.cs_move(&p, 18, 12)?;
            let base = w.cs_base()?;
            w.face(&p, Face::Loc(transform(base, 18, 11)))?;
            for dy in [11, 12, 13] {
                let s = scenery(w, dy)?;
                w.remove_scenery(s)?;
            }
            for (id, dy) in [(11416, 11), (11412, 12), (11414, 13)] {
                let base = w.cs_base()?;
                w.add_scenery(id, transform(base, 18, dy), 2, 10)?;
            }
            w.cs_fade_from_black()?;
            w.cs_move_camera(21, 16, 300, 100)?;
            w.cs_rotate_camera(18, 13, 300, 100)?;
            w.cs_timed_update(4, -1)?;
        }
        3 => {
            let e = edmond(w)?;
            w.animate(&e, 3187, false)?;
            w.animate(&p, 3187, false)?;
            for (dy, anim) in [(11, 3189), (12, 3188), (13, 3188)] {
                let s = scenery(w, dy)?;
                w.animate_scenery(s, anim, false)?;
            }
            w.send_chat(&p, "1... 2... 3... Pull!", -1)?;
            w.cs_timed_update(6, -1)?;
        }
        4 => {
            let e = edmond(w)?;
            let at = w.location(&e)?;
            w.face(&p, Face::Loc(at))?;
            w.cs_timed_update(2, -1)?;
        }
        5 => {
            w.cs_dialogue_update(
                EDMOND,
                expr::FRIENDLY,
                "Once you're in the city look for a man called Jethick, he's an old friend and should help you. Send",
                true,
            )?;
            let e = edmond(w)?;
            w.send_chat(&e, "Once you're in the city", -1)?;
            w.cs_timed_update(4, -1)?;
        }
        6 | 7 | 8 | 10 | 11 => {
            let text = match stage {
                6 => "look for a man called",
                7 => "Jethick, he's an old friend",
                8 => "and should help you. Send",
                10 => "seen him since before",
                _ => "Elena was born.",
            };
            let e = edmond(w)?;
            w.send_chat(&e, text, -1)?;
            w.cs_timed_update(4, -1)?;
        }
        9 => {
            w.cs_dialogue_update(
                EDMOND,
                expr::FRIENDLY,
                "him my regards, I haven't seen him since before Elena was born.",
                true,
            )?;
            let e = edmond(w)?;
            w.send_chat(&e, "him my regards, I haven't", -1)?;
            w.cs_timed_update(4, -1)?;
        }
        12 => {
            w.send_chat(&p, "Alright, thanks I will.", -1)?;
            w.send_player_dialogue("Alright, thanks I will.", expr::NEUTRAL, false)?;
            w.cs_timed_update(2, -1)?;
        }
        13 => w.cs_end()?,
        _ => {}
    }
    Ok(())
}

/// The end actions of stage 13: `setQuestStage(player, PLAGUE_CITY, 7)`.
pub fn cutscene_end_actions<W: World + ?Sized>(w: &mut W) -> Result<()> {
    w.set_quest_stage(7)
}
