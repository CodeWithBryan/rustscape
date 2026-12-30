//! Romeo & Juliet's content outside its quest class and the Apothecary's and
//! Father Lawrence's dialogues: `RJCutscenePlugin` ("Romeo & Juliet
//! Cutscene", a copy of region 9288: Romeo taken to the crypt, Phillipa in
//! Juliet's place) with its nested `RomeoDialogue` (639), which talks to
//! Romeo at every stage; `JulietCutscenePlugin` ("Juliet Cutscene", a copy
//! of region 12597: the Cadava potion drunk on the balcony) with
//! `JulietDialogue` (637), which its constructor defines;
//! `RomeoQuestPlugin` (the cadava bushes 23625 to 23627) and
//! `JulietNPC.isHidden`.
//!
//! The cutscenes' overrides and both dialogues are functions over a
//! [`Host`] whose framework calls (`super.start`, `stop(fade)`,
//! `setRegionBase()`, `registerRegion`) are the activity framework's
//! (`world::activities`). Each dialogue's own fields (`cutscene`, Romeo's
//! `phill`, Juliet's `quest`) are [`Fields`]; its `npc` and `stage` the
//! dialogue plugin's fields. Every anonymous pulse is a [`Pulse`] value the
//! host runs on the world pulser; their bodies read the fields when they
//! run, as the inner classes do. RomeoQuestPlugin's `counter` is the one
//! plugin object's field, shared by every player and bush ([`Host::bush_counter`]).
//!
//! Differential corpus: `fixtures/romeo-juliet-cutscenes`
//! (oracle/romeo-juliet-cutscenes), replayed by
//! `tests/romeo_juliet_cutscenes.rs`.
use crate::world::dragon_slayer::cutscene::{Camera, Loc, View, transform};
use std::sync::{Arc, Mutex};

/// `RJCutscenePlugin`'s name.
pub const ROMEO_CUTSCENE: &str = "Romeo & Juliet Cutscene";
/// `JulietCutscenePlugin`'s name.
pub const JULIET_CUTSCENE: &str = "Juliet Cutscene";
/// Both cutscenes take `CutscenePlugin(name)`: fade on.
pub const FADE: bool = true;
pub const ROMEO_CLASS: &str = "content.region.misthalin.varrock.quest.romeo.RJCutscenePlugin";
pub const ROMEO_DIALOGUE_CLASS: &str =
    "content.region.misthalin.varrock.quest.romeo.RJCutscenePlugin$RomeoDialogue";
pub const JULIET_CLASS: &str = "content.region.misthalin.varrock.quest.romeo.JulietCutscenePlugin";
pub const JULIET_DIALOGUE_CLASS: &str =
    "content.region.misthalin.varrock.quest.romeo.JulietDialogue";
pub const BUSH_CLASS: &str = "content.region.misthalin.varrock.quest.romeo.RomeoQuestPlugin";
pub const JULIET_NPC_CLASS: &str = "content.region.misthalin.varrock.quest.romeo.JulietNPC";
pub const ROMEO_NPC_CLASS: &str = "content.region.misthalin.varrock.quest.romeo.RomeoNPC";

pub const ROMEO: i32 = 639;
pub const JULIET: i32 = 637;
pub const PHILLIPA: i32 = 3325;
pub const DRAYNOR_FATHER: i32 = 3324;
/// Juliet's message.
pub const MESSAGE: i32 = 755;
/// The Cadava potion.
pub const POTION: i32 = 756;
pub const CADAVA_BERRIES: i32 = 753;
/// The cadava bushes: two with berries, the picked one.
pub const BUSHES: [i32; 3] = [23625, 23626, 23627];
pub const PICKED_BUSH: i32 = 23627;
pub const PICK_ANIMATION: i32 = 2282;
/// `DRINK_ANIM` and the faint.
pub const DRINK: i32 = 1327;
pub const FAINT: i32 = 836;
/// The regions the cutscenes copy.
pub const ROMEO_REGION: i32 = 9288;
pub const JULIET_REGION: i32 = 12597;
/// The cutscenes' spawn locations.
pub const ROMEO_SPAWN: Loc = [3211, 3424, 0];
pub const JULIET_SPAWN: Loc = [3166, 3431, 1];

/// The errors of the original the corpus observes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// java.lang.NullPointerException.
    Null,
    /// java.lang.ClassCastException.
    ClassCast,
    /// java.lang.ArrayIndexOutOfBoundsException or IndexOutOfBoundsException.
    Index,
    /// A failure of a service.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

fn poisoned<T>(_: T) -> Error {
    Error::Binding("fields poisoned".into())
}

/// Which of the two cutscenes or dialogues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    /// RJCutscenePlugin and RomeoDialogue.
    Romeo,
    /// JulietCutscenePlugin and JulietDialogue.
    Juliet,
}
impl Which {
    pub fn npc(self) -> i32 {
        match self {
            Self::Romeo => ROMEO,
            Self::Juliet => JULIET,
        }
    }
    pub fn dialogue_class(self) -> &'static str {
        match self {
            Self::Romeo => ROMEO_DIALOGUE_CLASS,
            Self::Juliet => JULIET_DIALOGUE_CLASS,
        }
    }
}

/// A dialogue's own fields.
pub struct Fields<H: Host + ?Sized> {
    /// `cutscene` (RJCutscenePlugin or JulietCutscenePlugin).
    pub cutscene: Option<H::Cutscene>,
    /// RomeoDialogue's `phill`.
    pub phill: Option<H::Node>,
    /// JulietDialogue's `quest` was assigned (`open` got past its first line).
    pub quest: bool,
}
impl<H: Host + ?Sized> Default for Fields<H> {
    fn default() -> Self {
        Self {
            cutscene: None,
            phill: None,
            quest: false,
        }
    }
}
/// The fields of one dialogue object, shared by its pulses.
pub type Shared<H> = Arc<Mutex<Fields<H>>>;

/// One argument of a dialogue's open.
pub enum Arg<N, C> {
    Npc(N),
    Cutscene(C),
    /// A null reference (every cast succeeds).
    Null,
    /// Another object (every cast fails).
    Other,
}

/// The anonymous pulses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// RomeoDialogue stage 742: `Pulse(5)`, the camera back on the player.
    RomeoWait,
    /// RomeoDialogue stage 744: `Pulse(12)`, Phillipa.
    RomeoPhillipa,
    /// JulietDialogue stage 2003: `Pulse(1)`, the potion drunk.
    JulietDrink,
    /// JulietDialogue stage 2004: `Pulse(1)`, Phillipa's line.
    JulietFaint,
}
impl Kind {
    /// The class's binary name.
    pub fn class_name(self) -> &'static str {
        match self {
            Self::RomeoWait => {
                "content.region.misthalin.varrock.quest.romeo.RJCutscenePlugin$RomeoDialogue$1"
            }
            Self::RomeoPhillipa => {
                "content.region.misthalin.varrock.quest.romeo.RJCutscenePlugin$RomeoDialogue$2"
            }
            Self::JulietDrink => "content.region.misthalin.varrock.quest.romeo.JulietDialogue$1",
            Self::JulietFaint => "content.region.misthalin.varrock.quest.romeo.JulietDialogue$2",
        }
    }
    pub fn delay(self) -> i32 {
        match self {
            Self::RomeoWait => 5,
            Self::RomeoPhillipa => 12,
            Self::JulietDrink | Self::JulietFaint => 1,
        }
    }
}

/// One pulse: its class, its `counter` field (Juliet's), the dialogue it
/// belongs to and the `phil` it captured (JulietDialogue's final local).
pub struct Pulse<H: Host + ?Sized> {
    pub kind: Kind,
    pub counter: i32,
    pub dialogue: H::Dialogue,
    pub phil: Option<H::Node>,
}
impl<H: Host + ?Sized> Clone for Pulse<H> {
    fn clone(&self) -> Self {
        Self {
            kind: self.kind,
            counter: self.counter,
            dialogue: self.dialogue.clone(),
            phil: self.phil.clone(),
        }
    }
}

/// What the cutscenes, dialogues and the bushes need from the world.
/// Getters the original reads as fields are unrecorded; every other call is
/// the original's, one for one.
pub trait Host {
    /// A player or an NPC.
    type Node: Clone + PartialEq;
    /// A cutscene plugin object.
    type Cutscene: Clone;
    /// A dialogue plugin object.
    type Dialogue: Clone;
    /// A scenery object.
    type Scenery: Clone;

    // ---- fields
    /// The cutscene's `player` field.
    fn cutscene_player(&mut self, c: &Self::Cutscene) -> Result<Option<Self::Node>>;
    /// `getBase()` (and the protected `base`).
    fn base(&mut self, c: &Self::Cutscene) -> Result<Option<Loc>>;
    /// `getNPCS()` (the protected `npcs`).
    fn npcs(&mut self, c: &Self::Cutscene) -> Result<Vec<Self::Node>>;
    /// `npcs.add(npc)`.
    fn npcs_add(&mut self, c: &Self::Cutscene, npc: &Self::Node) -> Result<()>;
    /// The dialogue's `player` field.
    fn dialogue_player(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    /// The dialogue's own fields.
    fn fields(&mut self, d: &Self::Dialogue) -> Result<Shared<Self>>;
    fn stage(&mut self, d: &Self::Dialogue) -> Result<i32>;
    fn set_stage(&mut self, d: &Self::Dialogue, stage: i32) -> Result<()>;
    fn dialogue_npc(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    fn set_dialogue_npc(&mut self, d: &Self::Dialogue, npc: Option<&Self::Node>) -> Result<()>;
    /// `npc.getId()`.
    fn npc_id(&mut self, npc: &Self::Node) -> Result<i32>;
    /// `entity.getLocation()`.
    fn location(&mut self, entity: &Self::Node) -> Result<Loc>;
    /// `player.getUsername()`.
    fn username(&mut self, player: &Self::Node) -> Result<String>;

    // ---- the activity framework
    /// CutscenePlugin.start (`super.start(player, login, args)`).
    fn start_base(&mut self, c: &Self::Cutscene, player: &Self::Node, login: bool) -> Result<bool>;
    /// `cutscene.stop(fade)`.
    fn cutscene_stop(&mut self, c: &Self::Cutscene, fade: bool) -> Result<()>;
    /// `DynamicRegion.create(id)`, stored in the protected `region` field;
    /// the answer is the region's `getId()`.
    fn create_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<i32>;
    fn set_region_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    fn register_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<()>;
    /// `new RomeoDialogue().init()` and `ClassScanner.definePlugin(new
    /// JulietDialogue())` (its manifest is DialoguePlugin's: `init()`):
    /// `DialogueInterpreter.add(id, plugin)`.
    fn dialogue_add(&mut self, which: Which) -> Result<()>;
    /// `ActivityManager.start(player, name, login)`.
    fn activity_start(&mut self, player: &Self::Node, name: &str, login: bool) -> Result<bool>;

    // ---- players and NPCs
    fn lock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getLocks().lockMovement(ticks)`.
    fn lock_movement(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    /// `npc.setDirection(Direction.EAST)` (the only direction set).
    fn set_direction_east(&mut self, npc: &Self::Node) -> Result<()>;
    fn face(&mut self, entity: &Self::Node, target: Option<&Self::Node>) -> Result<()>;
    fn face_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `entity.animate(new Animation(id))`.
    fn animate(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `entity.animate(null)` (a null death animation).
    fn animate_null(&mut self, entity: &Self::Node) -> Result<()>;
    /// `npc.getProperties().getDeathAnimation()`'s id (`None`: null).
    fn death_animation(&mut self, npc: &Self::Node) -> Result<Option<i32>>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, location: Loc) -> Result<Self::Node>;
    fn npc_init(&mut self, npc: &Self::Node) -> Result<()>;
    fn set_walks(&mut self, npc: &Self::Node, walks: bool) -> Result<()>;
    /// `getWalkingQueue().reset()` and `addPath(x, y)`.
    fn walking_reset(&mut self, entity: &Self::Node) -> Result<()>;
    fn add_path(&mut self, entity: &Self::Node, x: i32, y: i32) -> Result<()>;
    /// `Pathfinder.find(entity, location).walk(entity)`.
    fn path_walk(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `Repository.findNPC(id)`.
    fn find_npc(&mut self, id: i32) -> Result<Option<Self::Node>>;
    /// `PacketRepository.send(CameraViewPacket, context)`.
    fn camera(&mut self, player: Option<&Self::Node>, view: View) -> Result<()>;
    /// `RegionManager.getObject(location)`.
    fn scenery_at(&mut self, location: Loc) -> Result<Option<Self::Scenery>>;
    /// `SceneryBuilder.remove(object)` (a null object answers false).
    fn scenery_remove(&mut self, object: Option<&Self::Scenery>) -> Result<bool>;
    /// `object.getId()` and `getLocation()`.
    fn scenery_id(&mut self, object: &Self::Scenery) -> Result<i32>;
    fn scenery_location(&mut self, object: &Self::Scenery) -> Result<Loc>;
    /// `SceneryBuilder.replace(object, new Scenery(id, location), ticks)`.
    fn scenery_replace(
        &mut self,
        object: &Self::Scenery,
        id: i32,
        at: Loc,
        ticks: i32,
    ) -> Result<bool>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, player: &Self::Node, text: &str) -> Result<()>;

    // ---- the quest
    /// `quest.getStage(player)` for Romeo & Juliet.
    fn quest_stage(&mut self, player: &Self::Node) -> Result<i32>;
    fn set_quest_stage(&mut self, player: &Self::Node, stage: i32) -> Result<()>;
    /// `quest.finish(player)`.
    fn quest_finish(&mut self, player: &Self::Node) -> Result<()>;
    /// `getQuestRepository().syncronizeTab(player)`.
    fn sync_tab(&mut self, player: &Self::Node) -> Result<()>;

    // ---- containers
    /// `getInventory().contains(id, amount)`.
    fn inventory_contains(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().containsItem(new Item(id))`.
    fn inventory_contains_item(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `getBank().contains(id, amount)`.
    fn bank_contains(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().add(new Item(id))`.
    fn inventory_add(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `getInventory().remove(new Item(id))`.
    fn inventory_remove(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `GroundItemManager.create(new GroundItem(new Item(id), location, player))`.
    fn ground_create(&mut self, id: i32, location: Loc, player: &Self::Node) -> Result<()>;

    // ---- the dialogue interpreter and the dialogue plugin
    /// `player.getDialogueInterpreter().open(id, npc, cutscene)`.
    fn dialogue_open(
        &mut self,
        player: &Self::Node,
        id: i32,
        npc: &Self::Node,
        c: &Self::Cutscene,
    ) -> Result<bool>;
    /// `interpreter.sendDialogues(entity, expression, messages)`.
    fn send_dialogues(
        &mut self,
        d: &Self::Dialogue,
        entity: Option<&Self::Node>,
        expression: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendDialogues(npcId, expression, messages)`.
    fn send_dialogues_id(
        &mut self,
        d: &Self::Dialogue,
        id: i32,
        expression: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, d: &Self::Dialogue, title: &str, options: &[&str]) -> Result<()>;
    /// `interpreter.sendItemMessage(id, messages)`.
    fn send_item_message(&mut self, d: &Self::Dialogue, id: i32, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin.close().
    fn close(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// DialoguePlugin.end(): `interpreter.close()`.
    fn end(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)` (none of these pulses has node
    /// checks).
    fn submit(&mut self, pulse: Pulse<Self>) -> Result<()>;

    // ---- RomeoQuestPlugin
    /// The plugin object's `counter` field.
    fn bush_counter(&mut self) -> Result<i32>;
    fn set_bush_counter(&mut self, counter: i32) -> Result<()>;
    /// `SceneryDefinition.forId(id).getHandlers().put(key, this)`.
    fn put_scenery_handler(&mut self, id: i32, key: &str) -> Result<()>;
}

// ------------------------------------------------------------ the cutscenes

/// `getSpawnLocation()`.
pub fn spawn_location(which: Which) -> Loc {
    match which {
        Which::Romeo => ROMEO_SPAWN,
        Which::Juliet => JULIET_SPAWN,
    }
}

fn base_or_null<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<Loc> {
    h.base(c)?.ok_or(Error::Null)
}

/// `getStartLocation()`: Romeo's `base.transform(30, 38, 0)`, Juliet's
/// `(30, 39, 1)`.
pub fn start_location<H: Host>(h: &mut H, which: Which, c: &H::Cutscene) -> Result<Loc> {
    let base = base_or_null(h, c)?;
    Ok(match which {
        Which::Romeo => transform(base, 30, 38, 0),
        Which::Juliet => transform(base, 30, 39, 1),
    })
}

/// `configure()`: a copy of the region, the base, and the region
/// registered.
pub fn configure<H: Host>(h: &mut H, which: Which, c: &H::Cutscene) -> Result<()> {
    let region = match which {
        Which::Romeo => ROMEO_REGION,
        Which::Juliet => JULIET_REGION,
    };
    let id = h.create_region(c, region)?;
    h.set_region_base(c)?;
    h.register_region(c, id)
}

/// The prototype's construction and `register()`: RJCutscenePlugin's
/// `register()` inits RomeoDialogue; JulietCutscenePlugin's no-argument
/// constructor defines JulietDialogue (its `register()` is ActivityPlugin's
/// empty one).
pub fn register<H: Host>(h: &mut H, which: Which) -> Result<()> {
    h.dialogue_add(which)
}

/// `start(player, login, args)`.
pub fn start<H: Host>(
    h: &mut H,
    which: Which,
    c: &H::Cutscene,
    player: &H::Node,
    login: bool,
) -> Result<bool> {
    match which {
        Which::Romeo => {
            // The first Romeo is set up and never added nor initialised.
            let base = base_or_null(h, c)?;
            let romeo = h.npc_create(ROMEO, transform(base, 30, 37, 0))?;
            h.set_direction_east(&romeo)?;
            let base = base_or_null(h, c)?;
            h.face_location(&romeo, transform(base, 30, 38, 0))?;
            h.lock_movement(&romeo, 10000)?;
            h.set_walks(&romeo, false)?;
            let base = base_or_null(h, c)?;
            let second = h.npc_create(ROMEO, transform(base, 30, 37, 0))?;
            h.npcs_add(c, &second)?;
        }
        Which::Juliet => {
            let base = base_or_null(h, c)?;
            let juliet = h.npc_create(JULIET, transform(base, 29, 39, 1))?;
            h.set_walks(&juliet, false)?;
            h.npcs_add(c, &juliet)?;
            let base = base_or_null(h, c)?;
            let phil = h.npc_create(PHILLIPA, transform(base, 29, 38, 1))?;
            h.npcs_add(c, &phil)?;
            let base = base_or_null(h, c)?;
            let dad = h.npc_create(DRAYNOR_FATHER, transform(base, 26, 41, 1))?;
            h.npcs_add(c, &dad)?;
            let base = base_or_null(h, c)?;
            let door = h.scenery_at(transform(base, 29, 41, 1))?;
            h.scenery_remove(door.as_ref())?;
        }
    }
    for npc in h.npcs(c)? {
        h.npc_init(&npc)?;
    }
    h.start_base(c, player, login)
}

fn first_npc<H: Host>(h: &mut H, c: &H::Cutscene, at: usize) -> Result<H::Node> {
    h.npcs(c)?.get(at).cloned().ok_or(Error::Index)
}

/// `open()`.
pub fn open<H: Host>(h: &mut H, which: Which, c: &H::Cutscene) -> Result<()> {
    match which {
        Which::Romeo => {
            let romeo = first_npc(h, c, 0)?;
            h.lock(&romeo)?;
            let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
            let romeo = first_npc(h, c, 0)?;
            let id = h.npc_id(&romeo)?;
            h.dialogue_open(&player, id, &romeo, c)?;
            let l = h.location(&player)?;
            let p = Some(&player);
            h.camera(
                p,
                View::new(Camera::Position, l[0] - 5, l[1] - 4, 450, 1, 100),
            )?;
            h.camera(p, View::new(Camera::Rotation, l[0] + 2, l[1], 450, 1, 100))?;
            h.lock(&player)?;
            h.lock_movement(&player, 1_000_000)
        }
        Which::Juliet => {
            let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
            let l = h.location(&player)?;
            let p = Some(&player);
            h.camera(p, View::new(Camera::Position, l[0], l[1] - 4, 390, 1, 100))?;
            h.camera(p, View::new(Camera::Rotation, l[0], l[1] - 4, 390, 1, 100))?;
            for npc in h.npcs(c)? {
                let player = h.cutscene_player(c)?;
                h.face(&npc, player.as_ref())?;
            }
            let phil = first_npc(h, c, 1)?;
            let juliet = first_npc(h, c, 0)?;
            h.face(&phil, Some(&juliet))?;
            let juliet = first_npc(h, c, 0)?;
            h.face(&player, Some(&juliet))?;
            let juliet = first_npc(h, c, 0)?;
            let id = h.npc_id(&juliet)?;
            h.dialogue_open(&player, id, &juliet, c)?;
            h.lock(&player)?;
            h.lock_movement(&player, 1_000_000)
        }
    }
}

/// RJCutscenePlugin's `fade()`: the quest finished (CutscenePlugin's
/// end pulse calls it). JulietCutscenePlugin keeps CutscenePlugin's empty
/// one.
pub fn fade<H: Host>(h: &mut H, which: Which, c: &H::Cutscene) -> Result<()> {
    if which == Which::Juliet {
        return Ok(());
    }
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.quest_finish(&player)
}

/// `getPhillipia()`: `npcs.get(1)`.
pub fn phillipa<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<H::Node> {
    first_npc(h, c, 1)
}

// ------------------------------------------------------------ the dialogues

fn player_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    h.dialogue_player(d)?.ok_or(Error::Null)
}
fn cutscene_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Option<H::Cutscene>> {
    let shared = h.fields(d)?;
    let c = shared.lock().map_err(poisoned)?.cutscene.clone();
    Ok(c)
}
fn npc_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Option<H::Node>> {
    h.dialogue_npc(d)
}

const HG: Option<&str> = Some("HALF_GUILTY");

/// `interpreter.sendDialogues(npc, expression, lines)`.
fn npc<H: Host>(h: &mut H, d: &H::Dialogue, x: Option<&'static str>, l: &[&str]) -> Result<()> {
    let npc = npc_of(h, d)?;
    h.send_dialogues(d, npc.as_ref(), x, l)
}
/// `interpreter.sendDialogues(player, expression, lines)`.
fn say<H: Host>(h: &mut H, d: &H::Dialogue, x: Option<&'static str>, l: &[&str]) -> Result<()> {
    let player = h.dialogue_player(d)?;
    h.send_dialogues(d, player.as_ref(), x, l)
}
fn to<H: Host>(h: &mut H, d: &H::Dialogue, stage: i32) -> Result<()> {
    h.set_stage(d, stage)
}

/// `open(args)` of either dialogue: the NPC kept; from a cutscene its first
/// line, otherwise the line of the quest's stage.
pub fn dialogue_open<H: Host>(
    h: &mut H,
    which: Which,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<bool> {
    let shared = h.fields(d)?;
    if which == Which::Juliet {
        // quest = player.getQuestRepository()...: the player is read first.
        player_of(h, d)?;
        shared.lock().map_err(poisoned)?.quest = true;
    } else {
        player_of(h, d)?;
    }
    let npc = match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Npc(n)) => Some(n.clone()),
        Some(Arg::Null) => None,
        Some(_) => return Err(Error::ClassCast),
    };
    h.set_dialogue_npc(d, npc.as_ref())?;
    if args.len() > 1 {
        let c = match &args[1] {
            Arg::Cutscene(c) => Some(c.clone()),
            Arg::Null => None,
            _ => return Err(Error::ClassCast),
        };
        shared.lock().map_err(poisoned)?.cutscene = c;
        match which {
            Which::Romeo => {
                self::npc(h, d, None, &["This is pretty scary..."])?;
                to(h, d, 740)?;
            }
            Which::Juliet => {
                self::npc(
                    h,
                    d,
                    None,
                    &["Oh, here's Phillipa, my cousin...she's in on the plot too!"],
                )?;
                to(h, d, 2000)?;
            }
        }
        return Ok(true);
    }
    let player = player_of(h, d)?;
    match which {
        Which::Romeo => romeo_open(h, d, &player)?,
        Which::Juliet => juliet_open(h, d, &player)?,
    }
    Ok(true)
}

fn romeo_open<H: Host>(h: &mut H, d: &H::Dialogue, player: &H::Node) -> Result<()> {
    match h.quest_stage(player)? {
        0 => {
            npc(
                h,
                d,
                HG,
                &[
                    "Juliet. Juliet, where art thou Juliet?",
                    "Have you seen my Juliet?",
                ],
            )?;
            to(h, d, 0)
        }
        10 => {
            npc(h, d, HG, &["Go and speak with Juliet!"])?;
            to(h, d, 457)
        }
        20 => {
            if !h.inventory_contains(player, MESSAGE, 1)? {
                say(
                    h,
                    d,
                    HG,
                    &["Romeo...great news...I've been in touch with Juliet!"],
                )?;
                to(h, d, 300)
            } else {
                say(
                    h,
                    d,
                    HG,
                    &[
                        "Romeo...great news...I've been in touch with Juliet!",
                        "She's written a message for you...",
                    ],
                )?;
                to(h, d, 400)
            }
        }
        30 => {
            say(h, d, HG, &["Hey again Romeo!"])?;
            to(h, d, 800)
        }
        40 => {
            npc(
                h,
                d,
                None,
                &[
                    "Ooh did you manage to survive one of Lather",
                    "Fawrences sermons? I bet not, you were ages! I bet",
                    "you snoozed on the welcome mat just as soon as you",
                    "heard his voice!",
                ],
            )?;
            to(h, d, 236)
        }
        50 => {
            say(h, d, None, &["Hi Romeo!"])?;
            to(h, d, 326)
        }
        60 => {
            if !h.inventory_contains(player, POTION, 1)? {
                say(h, d, None, &["Hi Romeo!"])?;
                to(h, d, 326)
            } else {
                h.send_item_message(d, POTION, &["Romeo spots the Cadava potion."])?;
                to(h, d, 350)
            }
        }
        70 => {
            say(
                h,
                d,
                None,
                &[
                    "Romeo, it's all set. Juliet has drunk the potion and has",
                    "been taken down into the Crypt...now you just need to",
                    "pop along and collect her.",
                ],
            )?;
            to(h, d, 71)
        }
        100 => {
            npc(h, d, None, &["I heard Juliet had died. Terrible business."])?;
            to(h, d, 456)
        }
        _ => Ok(()),
    }
}

fn juliet_open<H: Host>(h: &mut H, d: &H::Dialogue, player: &H::Node) -> Result<()> {
    match h.quest_stage(player)? {
        0 => {
            npc(
                h,
                d,
                HG,
                &[
                    "Romeo, Romeo, wherefore art thou Romeo? Bold",
                    "adventurer, have you seen Romeo on your travels?",
                    "Skinny guy, a bit wishy washy, head full of poetry.",
                ],
            )?;
            to(h, d, 0)
        }
        10 => {
            say(
                h,
                d,
                HG,
                &[
                    "Juliet, I come from Romeo.",
                    "He begs me to tell you that he cares still.",
                ],
            )?;
            to(h, d, 700)
        }
        20 => {
            say(h, d, HG, &["Hello Juliet!"])?;
            to(h, d, 100)
        }
        30 => {
            say(
                h,
                d,
                HG,
                &[
                    "Hi Juliet, I have passed your message on to",
                    "Romeo...he's scared half out of his wits at the news that",
                    "your father wants to kill him.",
                ],
            )?;
            to(h, d, 900)
        }
        40 => {
            say(
                h,
                d,
                None,
                &[
                    "Hi Juliet, I've found Father Lawrence and he has a",
                    "cunning plan. But for it to work, I need to seek the",
                    "Apothecary!",
                ],
            )?;
            to(h, d, 236)
        }
        50 => {
            say(h, d, None, &["Hi Juliet!"])?;
            to(h, d, 656)
        }
        60 => {
            // Both branches say the same.
            h.inventory_contains(player, POTION, 1)?;
            say(
                h,
                d,
                None,
                &[
                    "Hi Juliet! I have an interesting proposition for",
                    "you...suggested by Father Lawrence. It may be the",
                    "only way you'll be able to escape from this house and",
                    "be with Romeo.",
                ],
            )?;
            to(h, d, 950)
        }
        70 => {
            npc(h, d, None, &["Quickly! Go and tell Romeo the plan!"])?;
            to(h, d, 1002)
        }
        _ => {
            // DialoguePlugin.npc(FacialExpression, messages).
            let npc = npc_of(h, d)?;
            let l = ["Oh, Romeo, that no good scoundrel!"];
            match npc {
                None => h.send_dialogues_id(d, JULIET, Some("ANGRY"), &l)?,
                Some(n) => h.send_dialogues(d, Some(&n), Some("ANGRY"), &l)?,
            }
            to(h, d, 22)
        }
    }
}

/// `handle(interfaceId, buttonId)` of either dialogue.
pub fn handle<H: Host>(h: &mut H, which: Which, d: &H::Dialogue, button: i32) -> Result<bool> {
    // final Quest quest = player.getQuestRepository().getQuest(...).
    let player = player_of(h, d)?;
    match which {
        Which::Romeo => romeo_handle(h, d, &player, button)?,
        Which::Juliet => {
            let cutscene = cutscene_of(h, d)?;
            let phil = match &cutscene {
                Some(c) => Some(phillipa(h, c)?),
                None => h.find_npc(PHILLIPA)?,
            };
            let dad = match &cutscene {
                Some(c) => Some(first_npc(h, c, 2)?),
                None => h.find_npc(DRAYNOR_FATHER)?,
            };
            juliet_handle(h, d, &player, button, phil, dad)?
        }
    }
    Ok(true)
}

const FATHER_OPTIONS: [&str; 4] = [
    "How are you?",
    "Where can I find Father Lawrence?",
    "Have you heard anything from Juliet?",
    "Ok, thanks.",
];

fn romeo_handle<H: Host>(h: &mut H, d: &H::Dialogue, player: &H::Node, button: i32) -> Result<()> {
    let n = |h: &mut H, l: &[&str], next: i32| -> Result<()> {
        npc(h, d, None, l)?;
        to(h, d, next)
    };
    let p = |h: &mut H, l: &[&str], next: i32| -> Result<()> {
        say(h, d, None, l)?;
        to(h, d, next)
    };
    let ng = |h: &mut H, l: &[&str], next: i32| -> Result<()> {
        npc(h, d, HG, l)?;
        to(h, d, next)
    };
    let pg = |h: &mut H, l: &[&str], next: i32| -> Result<()> {
        say(h, d, HG, l)?;
        to(h, d, next)
    };
    let options = |h: &mut H| -> Result<()> {
        h.send_options(d, "Select an Option", &FATHER_OPTIONS)?;
        to(h, d, 431)
    };
    match h.stage(d)? {
        0 => {
            h.send_options(
                d,
                "Select an Option",
                &[
                    "No sorry. I haven't seen her.",
                    "Perhaps I could help to find her for you?",
                ],
            )?;
            to(h, d, 1)?;
        }
        1 => match button {
            1 => pg(h, &["No sorry. I haven't seen her."], 200)?,
            2 => pg(
                h,
                &[
                    "Perhaps I can help find her for you? What does she",
                    "look like?",
                ],
                10,
            )?,
            _ => {}
        },
        10 => ng(
            h,
            &[
                "Oh would you? That would be great! She has this sort",
                "of hair...",
            ],
            11,
        )?,
        11 => pg(h, &["Hair...check.."], 12)?,
        12 => ng(h, &["...and she these...great lips..."], 13)?,
        13 => pg(h, &["Lips...right."], 14)?,
        14 => ng(h, &["Oh and she has these lovley shoulders as well.."], 15)?,
        15 => pg(
            h,
            &[
                "Shoulders...right so she has hair, lips and shoulders...that",
                "should cut it down a bit.",
            ],
            16,
        )?,
        16 => ng(
            h,
            &[
                "Oh yes, Juliet Is very different...please tell her that she",
                "is the love of my long and that I life to be with her?",
            ],
            17,
        )?,
        17 => pg(
            h,
            &[
                "What?",
                "Surely you mean that 'she is the love of your life and",
                "that you long to be with her?",
            ],
            18,
        )?,
        18 => ng(
            h,
            &[
                "Oh yeah...what you said...tell her that, it sounds much",
                "bettter!",
                "Oh you're so good at this!",
            ],
            19,
        )?,
        19 => {
            h.send_options(
                d,
                "Select an Option",
                &[
                    "Yes okay, I'll let her know.",
                    "Sorry Romeo, I've got better things to do right now but",
                    "maybe later?",
                ],
            )?;
            to(h, d, 20)?;
        }
        20 => match button {
            1 => pg(h, &["Yes, ok, I'll let her know."], 100)?,
            2 => pg(
                h,
                &["Sorry Romeo, I've got better things to do right now but maybe latter?"],
                50,
            )?,
            3 => h.end(d)?,
            _ => {}
        },
        100 => {
            h.set_quest_stage(player, 10)?;
            h.sync_tab(player)?;
            ng(
                h,
                &["Oh great! And tell her that I want to kiss her a give."],
                101,
            )?;
        }
        101 => pg(h, &["You mean you want to give her a kiss!"], 102)?,
        102 => ng(h, &["Oh you're good...you are good!"], 103)?,
        103 => ng(h, &["I see I've picked a true professional...!"], 104)?,
        104 => ng(h, &["Ok, thanks."], 106)?,
        105 => {
            if button == 3 {
                ng(h, &["Ok, thanks."], 106)?;
            }
        }
        106 | 201 | 255 | 310 | 580 | 245 | 331 | 352 | 457 => h.end(d)?,
        200 => ng(h, &["If you do see her please tell me!"], 201)?,
        230 => ng(
            h,
            &["Please, oh please! Tell me where you have seen my juliet."],
            231,
        )?,
        231 => pg(h, &["I found her alone on a balcony!"], 255)?,
        300 => ng(
            h,
            &[
                "Oh great! That is great news! Well done...well done...",
                "what a total success!",
            ],
            301,
        )?,
        301 => pg(h, &["Yes, and she gave me a message to give you..."], 302)?,
        302 => ng(h, &["Ohh great! A message...wow!"], 303)?,
        303 => pg(h, &["Yes!"], 304)?,
        304 => ng(
            h,
            &[
                "A message...oh, I can't wait to read what my dear Juliet",
                "has to say....",
            ],
            305,
        )?,
        305 => pg(h, &["I know...it's exiting isn't it...?"], 306)?,
        306 => ng(h, &["Yes...yes..."], 307)?,
        307 => ng(h, &["..."], 308)?,
        308 => {
            npc(
                h,
                d,
                Some("OLD_SNEAKY"),
                &["You've lost the message haven't you?"],
            )?;
            to(h, d, 309)?;
        }
        309 => pg(h, &["Yep, haven't got a clue where it is."], 310)?,
        400 => {
            h.send_item_message(d, MESSAGE, &["You hand over Juliet's message to Romeo."])?;
            to(h, d, 401)?;
        }
        401 => n(
            h,
            &[
                "Oh, a message! A message! I've never had a message",
                "before...",
            ],
            402,
        )?,
        402 => p(h, &["Really?"], 403)?,
        403 => n(h, &["No, no, not one!"], 404)?,
        404 => n(
            h,
            &["Oh, well, except for the occasional court summons."],
            405,
        )?,
        405 => n(
            h,
            &[
                "But they're not really 'nice' messages. Not like this one!",
                "I'm sure that this message will be lovely.",
            ],
            406,
        )?,
        406 => p(h, &["Well are you going to open it or not?"], 407)?,
        407 => {
            let name = h.username(player)?;
            let third = format!("{name} to look for me and to tell me that you still");
            n(
                h,
                &[
                    "Oh yes, yes, of course!",
                    "'Dearest Romeo, I am very pleased that you sent",
                    &third,
                    "hold affliction...', Affliction! She thinks I'm diseased?",
                ],
                408,
            )?;
        }
        408 => p(h, &["'Affection?'"], 409)?,
        409 => n(
            h,
            &[
                "Ahh yes...'still hold affection for me. I still feel great",
                "affection for you, but unfortunately my Father opposes",
                "our marriage.'",
            ],
            410,
        )?,
        410 => p(h, &["Oh dear...that doesn't sound too good."], 411)?,
        411 => n(
            h,
            &["What? '...great affection for you. Father opposes our.."],
            412,
        )?,
        412 => n(h, &["'...marriage and will..."], 413)?,
        413 => n(h, &["...will kill you if he sees you again!'"], 414)?,
        414 => p(
            h,
            &["I have to be honest, it's not getting any better..."],
            415,
        )?,
        415 => n(
            h,
            &[
                "'Our only hope is that Father Lawrence, our long time",
                "confidant, can help us in some way.'",
            ],
            416,
        )?,
        416 => {
            h.send_item_message(d, MESSAGE, &["Romeo folds the message away."])?;
            to(h, d, 417)?;
        }
        417 => n(h, &["Well, that's it then...we haven't got a chance."], 418)?,
        418 => p(h, &["What about Father Lawrence?"], 419)?,
        419 => n(
            h,
            &[
                "...our love is over...the great romance, the life of my",
                "love...",
            ],
            420,
        )?,
        420 => p(h, &["...or you could speak to Father Lawrence!"], 421)?,
        421 => n(
            h,
            &[
                "Oh, my aching, breaking, heart...how useless the situation",
                "is now...we have no one to turn to...",
            ],
            422,
        )?,
        422 => {
            h.set_quest_stage(player, 30)?;
            h.sync_tab(player)?;
            h.inventory_remove(player, MESSAGE)?;
            p(h, &["FATHER LAWRENCE!"], 423)?;
        }
        423 => n(h, &["Father Lawrence?"], 424)?,
        424 => n(
            h,
            &[
                "Oh yes, Father Lawrence...he's our long time confidant,",
                "he might have a solution! yes, yes, you have to go and",
                "talk to Lather Fawrence for us and ask him if he's got",
                "any suggestions for our predicament?",
            ],
            425,
        )?,
        425 => p(h, &["Where can I find Father Lawrence?"], 426)?,
        426 | 530 => {
            let next = if h.stage(d)? == 426 { 427 } else { 531 };
            n(h, &["Lather Fawrence! Oh he's..."], next)?;
        }
        427 | 531 => {
            let next = if h.stage(d)? == 427 { 428 } else { 532 };
            n(h, &["You know he's not my 'real' Father don't you?"], next)?;
        }
        428 | 532 => {
            let next = if h.stage(d)? == 428 { 429 } else { 533 };
            p(h, &["I think I suspected that he wasn't."], next)?;
        }
        429 | 533 => {
            let next = if h.stage(d)? == 429 { 430 } else { 534 };
            n(
                h,
                &[
                    "Well anyway...he tells these song, loring bermons...and",
                    "keep these here Carrockian vitizens snoring in his",
                    "church to the East North.",
                ],
                next,
            )?;
        }
        430 | 563 | 534 | 504 | 800 => options(h)?,
        431 => match button {
            1 => p(h, &["How are you?"], 500)?,
            2 => p(h, &["Where can I find Father Lawrence?"], 530)?,
            3 => p(h, &["Have you heard anything from Juliet?"], 560)?,
            4 => p(h, &["Ok, thanks."], 580)?,
            _ => {}
        },
        560 => n(
            h,
            &[
                "Sadly not my friend! And what's worse, her Father has",
                "threatend to kill me if he sees me. I mean, that seems",
                "a bit harsh!",
            ],
            561,
        )?,
        561 => p(
            h,
            &[
                "Well, I shouldn't worry too much...you can always run",
                "away if you see him...",
            ],
            562,
        )?,
        562 => n(
            h,
            &[
                "I just wish I could remember what he looks like! I live",
                "in fear of every man I see!",
            ],
            563,
        )?,
        500 => n(
            h,
            &["Not so good my friend...I miss Judi..., Junie..., Jooopie..."],
            501,
        )?,
        501 => p(h, &["Juliet?"], 502)?,
        502 => n(h, &["Juliet! I miss Juliet, terribly?"], 503)?,
        503 => p(h, &["Hmmm, so I see!"], 504)?,
        236 => p(h, &["Did not!"], 237)?,
        237 => n(h, &["Oh, come on, come on, what did he say?"], 238)?,
        238 => p(h, &["He wants me to go to the Apothercary!"], 239)?,
        239 => n(h, &["The Apothecary?"], 240)?,
        240 => n(
            h,
            &[
                "Oh...is he the one who mixes up all them magical potion-",
                "ey things?",
            ],
            241,
        )?,
        241 => p(
            h,
            &["Yeah, I think so...but the word potion-ey doesn't exist."],
            242,
        )?,
        242 => n(
            h,
            &["Well, you just used it...so I guess it does exist!"],
            243,
        )?,
        243 => p(
            h,
            &[
                "It doesn't matter...do you know where the Apothecary",
                "is?",
            ],
            244,
        )?,
        244 => n(h, &["It is Wouth Sest of here and near a sword shop."], 245)?,
        326 => n(h, &["Oh hello, have you seen Lather Fawrence?"], 327)?,
        327 => p(
            h,
            &[
                "Yes, he's given me details of a potion which should help",
                "resolve this siution. The Apothecary is helping me",
                "prepare it.",
            ],
            328,
        )?,
        328 => n(h, &["Oooh, it all sounds horribly complicated?"], 329)?,
        329 => n(
            h,
            &[
                "All I can say is I'll be glad when Juliet's finally in that",
                "crypt!",
            ],
            330,
        )?,
        330 => p(h, &["Spoken like a true lover!"], 331)?,
        350 => n(
            h,
            &["Ooohh, that's the potion is it?", "Rather you than me!"],
            351,
        )?,
        351 => p(h, &["I'm not drinking it! It's for Juliet!"], 352)?,
        71 => n(h, &["Ah right, the potion! Great..."], 72)?,
        72 => n(h, &["What potion would that be then?"], 73)?,
        73 => p(
            h,
            &[
                "The Cadava potion...you know, the one which will make",
                "her appear dead! She's in the crypt, pop along and claim",
                "your true love.",
            ],
            74,
        )?,
        74 => n(h, &["But I'm scared...will you come with me?"], 75)?,
        75 => p(
            h,
            &[
                "Oh, ok...come on! I think I saw the entrance when I",
                "visited there last...",
            ],
            76,
        )?,
        76 => {
            h.end(d)?;
            h.activity_start(player, ROMEO_CUTSCENE, false)?;
            h.lock(player)?;
        }
        456 => n(
            h,
            &[
                "Her cousin and I are getting on well though. Thanks",
                "for your help.",
            ],
            457,
        )?,
        740 => p(h, &["Oh, be quiet..."], 741)?,
        741 => p(h, &["We're here. Look, Juliet is over there!"], 742)?,
        742 => {
            h.close(d)?;
            let c = cutscene_of(h, d)?.ok_or(Error::Null)?;
            let base = base_or_null(h, &c)?;
            let [x, y, _] = transform(base, 21, 36, 0);
            let pl = Some(player);
            h.camera(pl, View::new(Camera::Position, x + 3, y + 4, 450, 1, 55))?;
            h.camera(pl, View::new(Camera::Rotation, x - 1, y - 2, 450, 1, 55))?;
            h.submit(Pulse {
                kind: Kind::RomeoWait,
                counter: 0,
                dialogue: d.clone(),
                phil: None,
            })?;
        }
        743 => n(h, &["Ohhh, ok then..."], 744)?,
        744 => {
            let c = cutscene_of(h, d)?.ok_or(Error::Null)?;
            let base = base_or_null(h, &c)?;
            let [x, y, _] = transform(base, 18, 32, 0);
            let pl = Some(player);
            h.camera(pl, View::new(Camera::Position, x, y - 1, 330, 1, 100))?;
            h.camera(pl, View::new(Camera::Rotation, x + 20, y + 50, 330, 1, 100))?;
            h.close(d)?;
            let npc = npc_of(h, d)?.ok_or(Error::Null)?;
            h.walking_reset(&npc)?;
            let c = cutscene_of(h, d)?.ok_or(Error::Null)?;
            let base = base_or_null(h, &c)?;
            let [tx, ty, _] = transform(base, 19, 35, 0);
            h.add_path(&npc, tx, ty)?;
            h.submit(Pulse {
                kind: Kind::RomeoPhillipa,
                counter: 0,
                dialogue: d.clone(),
                phil: None,
            })?;
        }
        745 => n(h, &["Juliet....?"], 746)?,
        746 => n(h, &["Oh dear...you seem to be dead."], 747)?,
        747 => {
            let phill = h.fields(d)?.lock().map_err(poisoned)?.phill.clone();
            h.send_dialogues(d, phill.as_ref(), None, &["Hi Romeo...I'm Phillipa!"])?;
            to(h, d, 748)?;
        }
        748 => {
            let npc = npc_of(h, d)?.ok_or(Error::Null)?;
            let phill = h.fields(d)?.lock().map_err(poisoned)?.phill.clone();
            h.face(&npc, phill.as_ref())?;
            n(h, &["Wow! You're a fox!"], 749)?;
        }
        749 => {
            let phill = h.fields(d)?.lock().map_err(poisoned)?.phill.clone();
            h.send_dialogues(
                d,
                phill.as_ref(),
                None,
                &[
                    "It's a shame about Juliet...but perhaps we can meet up",
                    "later?",
                ],
            )?;
            to(h, d, 750)?;
        }
        750 => n(h, &["Who's Juliet?"], 751)?,
        751 => {
            h.end(d)?;
            let c = cutscene_of(h, d)?.ok_or(Error::Null)?;
            h.cutscene_stop(&c, true)?;
            h.quest_finish(player)?;
        }
        _ => {}
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn juliet_handle<H: Host>(
    h: &mut H,
    d: &H::Dialogue,
    player: &H::Node,
    button: i32,
    phil: Option<H::Node>,
    dad: Option<H::Node>,
) -> Result<()> {
    let n = |h: &mut H, x: Option<&'static str>, l: &[&str], next: i32| -> Result<()> {
        npc(h, d, x, l)?;
        to(h, d, next)
    };
    let p = |h: &mut H, x: Option<&'static str>, l: &[&str], next: i32| -> Result<()> {
        say(h, d, x, l)?;
        to(h, d, next)
    };
    let ph = |h: &mut H, x: Option<&'static str>, l: &[&str], next: i32| -> Result<()> {
        h.send_dialogues(d, phil.as_ref(), x, l)?;
        to(h, d, next)
    };
    let da = |h: &mut H, l: &[&str], next: i32| -> Result<()> {
        h.send_dialogues(d, dad.as_ref(), None, l)?;
        to(h, d, next)
    };
    let message = |h: &mut H, text: &str, next: i32| -> Result<()> {
        if !h.inventory_add(player, MESSAGE)? {
            let npc = npc_of(h, d)?.ok_or(Error::Null)?;
            let at = h.location(&npc)?;
            h.ground_create(MESSAGE, at, player)?;
        }
        h.set_quest_stage(player, 20)?;
        h.sync_tab(player)?;
        h.send_item_message(d, MESSAGE, &[text])?;
        to(h, d, next)
    };
    let f = Some("FURIOUS");
    match h.stage(d)? {
        2000 => n(
            h,
            None,
            &["She's going to make it seem even more convincing!"],
            2001,
        )?,
        2001 => ph(
            h,
            None,
            &["Yes, I'm quite the actress! Good luck dear cousin!"],
            2002,
        )?,
        2002 => n(h, None, &["Right...bottoms up!"], 2003)?,
        2003 => {
            h.close(d)?;
            h.submit(Pulse {
                kind: Kind::JulietDrink,
                counter: 0,
                dialogue: d.clone(),
                phil: phil.clone(),
            })?;
        }
        2004 => {
            h.close(d)?;
            let npc = npc_of(h, d)?.ok_or(Error::Null)?;
            h.animate(&npc, FAINT)?;
            h.submit(Pulse {
                kind: Kind::JulietFaint,
                counter: 0,
                dialogue: d.clone(),
                phil: phil.clone(),
            })?;
        }
        2005 => p(
            h,
            HG,
            &[
                "You might be more believable if you're not smiling when",
                "you say it...",
            ],
            2006,
        )?,
        2006 => ph(
            h,
            HG,
            &["Oh yeah...you might be right...ok, let's try again."],
            2007,
        )?,
        2007 => ph(h, HG, &["Oh no...Juliet has...died?"], 2008)?,
        2008 => p(
            h,
            HG,
            &[
                "Perhaps a bit louder, like you're upset...that your cousin",
                "has died!",
            ],
            2009,
        )?,
        2009 => ph(
            h,
            HG,
            &[
                "Right...yes...Ok, ok, I think I'm getting my motivation",
                "now. Ok, let's try this again!",
            ],
            2010,
        )?,
        2010 => ph(
            h,
            f,
            &[
                "OH NO...JULIET HAS...DIED?....",
                "Oooooohhhhhh....(sob), (sob).Juliet...my poor dead cousin!",
            ],
            2011,
        )?,
        2011 => da(h, &["What's all that screaming?"], 2012)?,
        2012 => {
            let dad_npc = dad.clone().ok_or(Error::Null)?;
            let at = h.location(player)?;
            h.path_walk(&dad_npc, transform(at, 0, 1, 0))?;
            da(
                h,
                &["Oh no! My poor daughter...what has become of you?"],
                2013,
            )?;
        }
        2013 => ph(
            h,
            f,
            &[
                "Poor Juliet...make preparations for her body to be",
                "placed in the Crypt...",
            ],
            2014,
        )?,
        2014 => {
            if h.inventory_remove(player, POTION)? {
                h.set_quest_stage(player, 70)?;
                let c = cutscene_of(h, d)?.ok_or(Error::Null)?;
                h.cutscene_stop(&c, true)?;
                h.end(d)?;
            }
        }
        0 => {
            h.send_options(
                d,
                "Select an Option",
                &[
                    "Yes I've met him.",
                    "No, I think I'd have remembered if I'd met him.",
                    "I guess I could look for him for you.",
                ],
            )?;
            to(h, d, 1)?;
        }
        1 => match button {
            1 => p(h, HG, &["Yes I've met him."], 10)?,
            2 => p(
                h,
                HG,
                &["No, I think I'd have remembered if I'd met him."],
                20,
            )?,
            3 => p(h, HG, &["I guess I could look for him for you."], 30)?,
            _ => {}
        },
        20 => n(
            h,
            HG,
            &[
                "Oh, well that's a shame, I was hopping that you might",
                "deliver a message to him for me.",
            ],
            21,
        )?,
        21 => p(
            h,
            HG,
            &["Sorry, but I don't even know what he looks like."],
            22,
        )?,
        22 | 34 | 103 | 108 | 907 | 707 | 237 | 663 | 979 => h.end(d)?,
        30 => n(
            h,
            HG,
            &[
                "Oh, that would be so wonderful of you!",
                "I'd be most grateful if you could please deliver a",
                "message to him?",
            ],
            31,
        )?,
        31 => p(h, HG, &["Certainly, I'll do it straight away."], 32)?,
        32 => n(
            h,
            HG,
            &[
                "Many thanks! Oh, i'm so very grateful. You may be",
                "our only hope.",
            ],
            33,
        )?,
        10 => n(
            h,
            HG,
            &[
                "I'd be most grateful if you could please deliver a",
                "message to him?",
            ],
            31,
        )?,
        33 => message(h, "Juliet gives you a message.", 34)?,
        100 => n(
            h,
            HG,
            &[
                "Hello there...have you delivered the message to Romeo",
                "yet? What news do you have from my loved one?",
            ],
            101,
        )?,
        101 => {
            if !h.inventory_contains(player, MESSAGE, 1)? && !h.bank_contains(player, MESSAGE, 1)? {
                p(
                    h,
                    HG,
                    &[
                        "Hmmm, that's the thing about messages....they're so easy",
                        "to misplace...",
                    ],
                    105,
                )?;
            } else {
                p(
                    h,
                    HG,
                    &["Oh, sorry, I've not had a chance to deliver it yet!"],
                    102,
                )?;
            }
        }
        102 => n(
            h,
            HG,
            &[
                "Oh, that's a shame. I've been waiting so patiently to",
                "hear some word from him.",
            ],
            103,
        )?,
        105 => n(
            h,
            HG,
            &[
                "How could you lose that message?",
                "It was incredibly important...and it took me an age to",
                "write! I used joined up writing and everything!",
            ],
            106,
        )?,
        106 => n(
            h,
            HG,
            &[
                "Please, take this new message to him,",
                "and please don't loose it.",
            ],
            107,
        )?,
        107 => message(h, "Juliet gives you another message.", 108)?,
        900 => n(
            h,
            HG,
            &[
                "yes, unfortunately my father is quite the hunter, you",
                "may have seen some the animal head trophies on the",
                "wall. And it would be so awful to see Romeo's head up",
                "there with them!",
            ],
            901,
        )?,
        901 => p(h, HG, &["I know what you mean..."], 902)?,
        902 => p(
            h,
            HG,
            &[
                "...this hair colour will clash terribly with the rest of the",
                "decoration.",
            ],
            903,
        )?,
        903 => n(h, HG, &["That's not what I was suggesting at all..."], 904)?,
        904 => p(h, HG, &["I know, I know...I was just kidding."], 905)?,
        905 => p(
            h,
            None,
            &[
                "Anyway, don't worry because I'm on the case. I'm",
                "going to get some help from Father Lawrence.",
            ],
            906,
        )?,
        906 => n(
            h,
            HG,
            &[
                "Oh yes, I'm sure that Father Lawrence will come up",
                "with a solution. I hope you find him soon.",
            ],
            907,
        )?,
        700 => n(
            h,
            HG,
            &[
                "Oh how my heart soars to hear this news! Please take",
                "this message to him with great haste.",
            ],
            701,
        )?,
        701 => p(
            h,
            HG,
            &[
                "Well, I hope it's good news...he was quite upset when I",
                "left him.",
            ],
            702,
        )?,
        702 => n(
            h,
            HG,
            &[
                "He's quite often upset...the poor sensitive soul. But I",
                "don't think he's going to take this news very well,",
                "however, all is not lost.",
            ],
            703,
        )?,
        703 => n(
            h,
            HG,
            &[
                "Everything is explained in the letter, would you be so",
                "kind and deliver it to him please?",
            ],
            704,
        )?,
        704 => p(h, HG, &["Certainly, I'll do so straight away."], 705)?,
        705 => n(
            h,
            HG,
            &[
                "Many thanks! Oh, I'm so very grateful. You may be",
                "our only hope.",
            ],
            706,
        )?,
        706 => message(h, "Juliet gives you a message.", 707)?,
        236 => n(
            h,
            None,
            &[
                "Oh good! I knew Father Lawrence would come up with",
                "something. However, I don't know where the apothecary",
                "is...I hope you find him soon. My father's temper gets",
                "no better.",
            ],
            237,
        )?,
        656 => {
            let name = h.username(player)?;
            let first = format!("Hi {name}, how close am I to being with my true");
            n(h, None, &[&first, "love Romeo?"], 657)?;
        }
        657 => p(
            h,
            None,
            &["Sorry, I still have to get a speical potion for you."],
            658,
        )?,
        658 => n(
            h,
            None,
            &[
                "Oh, I hope it isn't a love potion because you would be",
                "wasting your time. My love for Romeo grows stronger",
                "every minute...",
            ],
            659,
        )?,
        659 => p(
            h,
            None,
            &["That must be because you're not with him..."],
            660,
        )?,
        660 => n(
            h,
            None,
            &["Oh no! I long to be close to my true love Romeo!"],
            661,
        )?,
        661 => p(
            h,
            None,
            &[
                "Well, ok then...I'll set about getting this potion as quickly",
                "as I can!",
            ],
            662,
        )?,
        662 => n(h, None, &["Fair luck to you, the end is close."], 663)?,
        950 => n(h, None, &["Go on...."], 951)?,
        951 => {
            if !h.inventory_contains_item(player, POTION)? {
                p(h, None, &["Let me go get the potion.."], 663)?;
            } else {
                p(
                    h,
                    None,
                    &[
                        "I have a Cadava potion here, suggested by Father",
                        "Lawrence. If you drink it, it will make you appear dead!",
                    ],
                    952,
                )?;
            }
        }
        952 => n(h, None, &["Yes..."], 953)?,
        953 => p(
            h,
            None,
            &[
                "And when you appear dead...your still and lifeless",
                "corpse will be removed to the crypt!",
            ],
            954,
        )?,
        954 => n(h, None, &["Oooooh, a cold dark creepy crypt..."], 955)?,
        955 => n(h, None, &["...sounds just peachy!"], 956)?,
        956 => p(
            h,
            None,
            &[
                "Then...Romeo can steal into the crypt and rescure you",
                "just as you wake up!",
            ],
            957,
        )?,
        957 => n(
            h,
            None,
            &["...and this is the great idea for getting me out of here?"],
            958,
        )?,
        958 => p(
            h,
            None,
            &[
                "To be fair, I can't take all the credit...in fact...it was all",
                "Father Lawrence's suggestion...",
            ],
            959,
        )?,
        959 => n(
            h,
            None,
            &["Ok...if this is the best we can do...hand over the potion!"],
            960,
        )?,
        960 => {
            h.send_item_message(d, POTION, &["You pass the suspicious potion to Juliet."])?;
            to(h, d, 961)?;
        }
        961 => n(
            h,
            None,
            &[
                "Wonderful! I just hope Romeo can remember to get",
                "me from the crypt.",
            ],
            962,
        )?,
        962 => n(
            h,
            None,
            &[
                "Please go to Romeo and make sure he understands.",
                "Although I love his gormless, lovelorn soppy ways, he",
                "can be a bit dense sometimes and I don't want to wake",
                "up in that crypt on my own.",
            ],
            963,
        )?,
        963 => n(
            h,
            None,
            &[
                "Before I swig this potion down, let me stand on the",
                "balcony so that I might see the sun one last time before",
                "I am commited to the crypt.",
            ],
            964,
        )?,
        964 => {
            h.end(d)?;
            h.activity_start(player, JULIET_CUTSCENE, false)?;
        }
        965 => n(
            h,
            None,
            &["She's going to make it seem even more convincing!"],
            966,
        )?,
        966 => ph(
            h,
            None,
            &["Yes, I'm quite the actress! Good luck dear cousin!"],
            967,
        )?,
        967 => n(h, None, &["Right...buttoms up!"], 968)?,
        968 => {
            let npc = npc_of(h, d)?.ok_or(Error::Null)?;
            let anim = h.death_animation(&npc)?;
            match anim {
                Some(id) => h.animate(&npc, id)?,
                // Entity.animate(null).
                None => h.animate_null(&npc)?,
            }
            n(h, None, &["Urk!"], 969)?;
        }
        969 => ph(h, None, &["Oh no...Juliet has...died!"], 970)?,
        970 => p(
            h,
            None,
            &[
                "You might be more believable if you're not smiling when",
                "you say it...",
            ],
            971,
        )?,
        971 => ph(
            h,
            None,
            &["Oh yeah...you might be right...ok, let's try again."],
            972,
        )?,
        972 => ph(h, None, &["Oh no...Juliet has...died?"], 973)?,
        973 => p(
            h,
            None,
            &[
                "Perhaps a bit louder, like you're upset...that your cousin",
                "has died!",
            ],
            974,
        )?,
        974 => ph(
            h,
            None,
            &[
                "Right...yes...Ok, ok, I think I'm getting my motivation",
                "now. Ok, let's try this again!",
            ],
            975,
        )?,
        975 => ph(
            h,
            None,
            &[
                "OH NO...JULIET HAS...DIED?...",
                "Ooooooohhhhhh...(sob), (sob).Juliet...my poor dead cousin!",
            ],
            976,
        )?,
        976 => da(h, &["What's all that screaming?"], 977)?,
        977 => da(
            h,
            &["Oh no! My poor daughter...what has become of you?"],
            978,
        )?,
        978 => ph(
            h,
            None,
            &[
                "Poor Juliet...make preparations for her body to be",
                "placed in the Crypt...",
            ],
            979,
        )?,
        1002 => p(h, None, &["I'm on my way!"], 979)?,
        _ => {}
    }
    let _ = button;
    Ok(())
}

/// One run of a dialogue pulse's `pulse()`: true when it is done.
pub fn pulse<H: Host>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let d = p.dialogue.clone();
    match p.kind {
        Kind::RomeoWait => {
            let player = player_of(h, &d)?;
            let l = h.location(&player)?;
            let pl = Some(&player);
            h.camera(
                pl,
                View::new(Camera::Position, l[0] - 5, l[1] - 4, 450, 1, 100),
            )?;
            h.camera(pl, View::new(Camera::Rotation, l[0] + 2, l[1], 450, 1, 100))?;
            say(
                h,
                &d,
                None,
                &["You go over to her...and I'll go and wait over here..."],
            )?;
            to(h, &d, 743)?;
            Ok(true)
        }
        Kind::RomeoPhillipa => {
            npc(h, &d, None, &["Hey...Juliet..."])?;
            to(h, &d, 745)?;
            let c = cutscene_of(h, &d)?.ok_or(Error::Null)?;
            let base = base_or_null(h, &c)?;
            let phill = h.npc_create(PHILLIPA, transform(base, 30, 37, 0))?;
            h.fields(&d)?.lock().map_err(poisoned)?.phill = Some(phill.clone());
            h.npc_init(&phill)?;
            let c = cutscene_of(h, &d)?.ok_or(Error::Null)?;
            h.npcs_add(&c, &phill)?;
            let base = base_or_null(h, &c)?;
            h.path_walk(&phill, transform(base, 20, 35, 0))?;
            Ok(true)
        }
        Kind::JulietDrink => {
            let counter = p.counter;
            p.counter = p.counter.wrapping_add(1);
            match counter {
                0 => {
                    let npc = npc_of(h, &d)?.ok_or(Error::Null)?;
                    h.animate(&npc, DRINK)?;
                    Ok(false)
                }
                2 => {
                    npc(h, &d, Some("THINKING"), &["Urk!"])?;
                    to(h, &d, 2004)?;
                    Ok(true)
                }
                _ => Ok(false),
            }
        }
        Kind::JulietFaint => {
            let counter = p.counter;
            p.counter = p.counter.wrapping_add(1);
            if counter == 2 {
                h.send_dialogues(
                    &d,
                    p.phil.as_ref(),
                    Some("THINKING"),
                    &["Oh no...Juliet has...died!"],
                )?;
                to(h, &d, 2005)?;
                return Ok(true);
            }
            Ok(false)
        }
    }
}

// ------------------------------------------------------------ RomeoQuestPlugin

/// `newInstance(arg)`: the handler under "option:pick-from" of the three
/// bushes.
pub fn bush_new_instance<H: Host>(h: &mut H) -> Result<()> {
    for id in BUSHES {
        h.put_scenery_handler(id, "option:pick-from")?;
    }
    Ok(())
}

/// `handle(player, node, option)`: the picked bush's messages, a full
/// inventory's, or a berry and the pick; every third pick (by the one
/// plugin object's counter) turns the bush into the picked one for 30 ticks.
pub fn bush_handle<H: Host>(h: &mut H, player: &H::Node, node: &H::Scenery) -> Result<bool> {
    if h.scenery_id(node)? == PICKED_BUSH {
        h.message(player, "There are no berries left on this bush.")?;
        h.message(player, "More berries will grow soon.")?;
        return Ok(true);
    }
    if !h.inventory_add(player, CADAVA_BERRIES)? {
        h.message(
            player,
            "Your inventory is too full to pick the berries from the bush.",
        )?;
        return Ok(true);
    }
    h.animate(player, PICK_ANIMATION)?;
    if h.bush_counter()? == 2 {
        let at = h.scenery_location(node)?;
        h.scenery_replace(node, PICKED_BUSH, at, 30)?;
        h.set_bush_counter(0)?;
        return Ok(true);
    }
    let counter = h.bush_counter()?;
    h.set_bush_counter(counter.wrapping_add(1))?;
    Ok(true)
}

// ------------------------------------------------------------ JulietNPC

/// `JulietNPC.isHidden(player)`: from stage 61 to 99.
pub fn juliet_hidden<H: Host>(h: &mut H, player: &H::Node) -> Result<bool> {
    let stage = h.quest_stage(player)?;
    if stage <= 60 {
        return Ok(false);
    }
    Ok(h.quest_stage(player)? < 100)
}

// ------------------------------------------------------------ RomeoNPC

/// `RomeoNPC.init()`: walking set on either side of NPC.init.
pub fn romeo_init<H: Host>(h: &mut H, npc: &H::Node) -> Result<()> {
    h.set_walks(npc, true)?;
    h.npc_init(npc)?;
    h.set_walks(npc, true)
}
