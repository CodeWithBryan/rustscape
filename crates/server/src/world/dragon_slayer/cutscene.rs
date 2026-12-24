//! `DragonSlayerCutscene` (a `CutscenePlugin`, "Dragon Slayer") and its
//! `DSNedDialogue` (dialogue 918): Ned on the Lady Lumbridge, who asks
//! whether the player is ready to depart once the ship is repaired, sails,
//! and plays the voyage to Crandor in a copy of region 7500; the crash
//! leaves the player on Crandor's beach at quest stage 40.
//!
//! The cutscene's overrides (`start`, `register`, `open`, `end`,
//! `getStartLocation`, `getSpawnLocation`, `configure`, `getStartPulse`)
//! and `bob` are functions over a [`Host`] whose framework calls
//! (`super.start`, `super.end()`, `setRegionBase()`, `registerRegion`,
//! `stop(fade)`) are the activity framework's (`world::activities`). The
//! cutscene's `bobinPulse` (BobingPulse) is a [`Bob`] the host keeps per
//! cutscene object; the dialogue's fields (`quest`, `cutscene`, `fires`,
//! `finished`) are [`Fields`], its `npc` and `stage` the dialogue plugin's
//! own fields. Every anonymous pulse is a [`Pulse`] value the host runs on
//! the world pulser; their bodies read the fields when they run, as the
//! inner classes do.
//!
//! Differential corpus: `fixtures/dragon-slayer-cutscene`
//! (oracle/dragon-slayer-cutscene).
use std::sync::{Arc, Mutex};

/// The activity's name (`super("Dragon Slayer", true)`).
pub const NAME: &str = "Dragon Slayer";
/// The cutscene's fade flag.
pub const FADE: bool = true;
pub const CLASS: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene";
pub const DIALOGUE_CLASS: &str =
    "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue";
/// DSNedDialogue's id (`getIds`): Ned on the ship.
pub const DIALOGUE: i32 = 918;
/// The second NPC on the cutscene's deck.
pub const JENKINS: i32 = 6085;
/// The region the cutscene copies (`DynamicRegion.create(7500)`).
pub const REGION: i32 = 7500;
/// `ANIMATION` (the player knocked out at the end).
pub const ANIMATION: i32 = 4191;
/// `DSNedDialogue.ANIMATIONS` and `FIRE`.
pub const ANIMATIONS: [i32; 3] = [2105, 4280, 6649];
pub const FIRE: i32 = 453;
/// `getSpawnLocation()`.
pub const SPAWN: Loc = [3047, 3203, 0];
/// `Ships.PORT_SARIM_TO_CRANDOR.getLocation()`.
pub const CRANDOR: Loc = [2849, 3238, 0];
/// The quest's stage the crash sets.
pub const LANDED: i32 = 40;

/// A location value.
pub type Loc = [i32; 3];

/// `Location.transform(dx, dy, dz)`: the plane is `(z + dz) % 4`,
/// normalised by the constructor to 0..3.
pub fn transform(l: Loc, dx: i32, dy: i32, dz: i32) -> Loc {
    let z = l[2].wrapping_add(dz) % 4;
    [
        l[0].wrapping_add(dx),
        l[1].wrapping_add(dy),
        (z % 4 + 4) % 4,
    ]
}
/// `Location.create(x, y, z)`.
fn create(x: i32, y: i32, z: i32) -> Loc {
    [x, y, (z % 4 + 4) % 4]
}

/// `CameraContext.CameraType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camera {
    Position,
    Rotation,
    Reset,
    Shake,
}
impl Camera {
    pub fn name(self) -> &'static str {
        match self {
            Self::Position => "POSITION",
            Self::Rotation => "ROTATION",
            Self::Reset => "RESET",
            Self::Shake => "SHAKE",
        }
    }
}

/// A CameraContext's values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct View {
    pub kind: Camera,
    pub x: i32,
    pub y: i32,
    pub height: i32,
    pub speed: i32,
    pub zoom: i32,
}
impl View {
    pub fn new(kind: Camera, x: i32, y: i32, height: i32, speed: i32, zoom: i32) -> Self {
        Self {
            kind,
            x,
            y,
            height,
            speed,
            zoom,
        }
    }
    /// `transform(heightOffset)`.
    pub fn raised(self, offset: i32) -> Self {
        Self {
            height: self.height.wrapping_add(offset),
            ..self
        }
    }
}
/// A CameraContext: its player and values.
#[derive(Clone, Debug)]
pub struct Context<N> {
    pub player: Option<N>,
    pub view: View,
}

/// BobingPulse's fields (and Pulse's `running`).
#[derive(Clone, Debug)]
pub struct Bob<N> {
    pub running: bool,
    pub alternate: bool,
    pub counter: i32,
    pub position: Option<Context<N>>,
    pub rotation: Option<Context<N>>,
}
impl<N> Default for Bob<N> {
    fn default() -> Self {
        Self {
            running: true,
            alternate: false,
            counter: 0,
            position: None,
            rotation: None,
        }
    }
}
/// One cutscene object's BobingPulse.
pub type SharedBob<N> = Arc<Mutex<Bob<N>>>;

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

/// DSNedDialogue's own fields.
pub struct Fields<H: Host + ?Sized> {
    /// Whether `quest` was assigned (`open` got past the cast of `args[0]`).
    pub quest: bool,
    pub cutscene: Option<H::Cutscene>,
    pub fires: Vec<Loc>,
    pub finished: bool,
}
impl<H: Host + ?Sized> Default for Fields<H> {
    fn default() -> Self {
        Self {
            quest: false,
            cutscene: None,
            fires: Vec::new(),
            finished: false,
        }
    }
}
/// The fields of one DSNedDialogue object, shared by its pulses.
pub type Shared<H> = Arc<Mutex<Fields<H>>>;

/// One argument of DSNedDialogue.open.
pub enum Arg<N, C> {
    Npc(N),
    Cutscene(C),
    /// A null reference (every cast succeeds).
    Null,
    /// Another object (every cast fails).
    Other,
}

/// The anonymous pulses and BobingPulse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// getStartPulse's `new Pulse(1)`.
    Start,
    /// BobingPulse.
    Bob,
    /// Stage 503: `Pulse(6, player)`, the storm.
    Clouds,
    /// Stage 505: `Pulse(2, player)`, "Did you see that?".
    Flash,
    /// Stage 508: `Pulse(1, player)`, the first fires noted.
    Fires,
    /// Stage 509: `Pulse(1, player)`, the attack.
    Attack,
    /// Stage 10: `Pulse(17)`, the cutscene started after the sail.
    Depart,
    /// startFires: `Pulse(2, player)`, the fires redrawn.
    Burn,
}
impl Kind {
    /// The class's binary name.
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Start => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$1"
            }
            Self::Bob => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$BobingPulse"
            }
            Self::Clouds => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue$1"
            }
            Self::Flash => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue$2"
            }
            Self::Fires => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue$3"
            }
            Self::Attack => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue$4"
            }
            Self::Depart => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue$5"
            }
            Self::Burn => {
                "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerCutscene$DSNedDialogue$6"
            }
        }
    }
}

/// One pulse: its class, its `counter` field and the object it belongs
/// to (the cutscene for the start pulse and BobingPulse, the dialogue for
/// the others).
pub struct Pulse<H: Host + ?Sized> {
    pub kind: Kind,
    pub counter: i32,
    pub cutscene: Option<H::Cutscene>,
    pub dialogue: Option<H::Dialogue>,
}
impl<H: Host + ?Sized> Clone for Pulse<H> {
    fn clone(&self) -> Self {
        Self {
            kind: self.kind,
            counter: self.counter,
            cutscene: self.cutscene.clone(),
            dialogue: self.dialogue.clone(),
        }
    }
}

/// What the cutscene and its dialogue need from the world. Getters the
/// original reads as fields are unrecorded; every other call is the
/// original's, one for one.
pub trait Host {
    /// A player or an NPC.
    type Node: Clone;
    /// A DragonSlayerCutscene object.
    type Cutscene: Clone;
    /// A DSNedDialogue object (a dialogue plugin).
    type Dialogue: Clone;

    // ---- fields
    /// The cutscene's `player` field.
    fn cutscene_player(&mut self, c: &Self::Cutscene) -> Result<Option<Self::Node>>;
    /// `cutscene.getBase()`.
    fn base(&mut self, c: &Self::Cutscene) -> Result<Option<Loc>>;
    /// The cutscene's `npcs` list (`getNPCS()`).
    fn npcs(&mut self, c: &Self::Cutscene) -> Result<Vec<Self::Node>>;
    /// `npcs.add(npc)`.
    fn npcs_add(&mut self, c: &Self::Cutscene, npc: &Self::Node) -> Result<()>;
    /// The cutscene's `bobinPulse`.
    fn bob(&mut self, c: &Self::Cutscene) -> Result<SharedBob<Self::Node>>;
    /// The dialogue's `player` field.
    fn dialogue_player(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    /// The dialogue's own fields.
    fn fields(&mut self, d: &Self::Dialogue) -> Result<Shared<Self>>;
    /// The dialogue plugin's `stage` field.
    fn stage(&mut self, d: &Self::Dialogue) -> Result<i32>;
    fn set_stage(&mut self, d: &Self::Dialogue, stage: i32) -> Result<()>;
    /// The dialogue plugin's `npc` field.
    fn dialogue_npc(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    fn set_dialogue_npc(&mut self, d: &Self::Dialogue, npc: Option<&Self::Node>) -> Result<()>;
    /// `npc.getId()`.
    fn npc_id(&mut self, npc: &Self::Node) -> Result<i32>;
    /// `entity.getLocation()`.
    fn location(&mut self, entity: &Self::Node) -> Result<Loc>;

    // ---- the activity framework
    /// CutscenePlugin.start (`super.start(player, login, args)`).
    fn start_base(&mut self, c: &Self::Cutscene, player: &Self::Node, login: bool) -> Result<bool>;
    /// CutscenePlugin.end (`super.end()`).
    fn end_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    /// `cutscene.stop(fade)`.
    fn cutscene_stop(&mut self, c: &Self::Cutscene, fade: bool) -> Result<()>;
    /// `DynamicRegion.create(id)`, stored in the protected `region` field;
    /// the answer is the region's `getId()`.
    fn create_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<i32>;
    fn set_region_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    fn register_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<()>;
    /// `getMapState()` and `getRemovedTabs()` (CutscenePlugin's).
    fn map_state(&mut self, c: &Self::Cutscene) -> Result<i32>;
    fn removed_tabs(&mut self, c: &Self::Cutscene) -> Result<Vec<i32>>;
    /// `DialogueInterpreter.add(id, new DSNedDialogue())` (DialoguePlugin.init).
    fn dialogue_add(&mut self, id: i32) -> Result<()>;
    /// `ActivityManager.start(player, name, login)`.
    fn activity_start(&mut self, player: &Self::Node, name: &str, login: bool) -> Result<bool>;
    /// `Ships.PORT_SARIM_TO_CRANDOR.sail(player)`.
    fn sail(&mut self, player: &Self::Node) -> Result<()>;

    // ---- players and NPCs
    fn lock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `entity.lock(ticks)`.
    fn lock_ticks(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    fn unlock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getLocks().lockMovement(ticks)` and `unlockMovement()`.
    fn lock_movement(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    fn unlock_movement(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getWalkingQueue().reset()`.
    fn walking_reset(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, entity: &Self::Node, location: Option<Loc>) -> Result<()>;
    /// `entity.face(target)`.
    fn face(&mut self, entity: &Self::Node, target: Option<&Self::Node>) -> Result<()>;
    fn face_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `entity.animate(new Animation(id))` (MID, delay 0).
    fn animate(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, location: Loc) -> Result<Self::Node>;
    fn npc_init(&mut self, npc: &Self::Node) -> Result<()>;
    fn set_walks(&mut self, npc: &Self::Node, walks: bool) -> Result<()>;
    /// `npc.getImpactHandler().manualHit(source, hit, HitsplatType.NORMAL)`.
    fn manual_hit(&mut self, npc: &Self::Node, source: Option<&Self::Node>, hit: i32)
    -> Result<()>;
    /// `getInterfaceManager().open(new Component(id))`, `close()`,
    /// `closeOverlay()` and `removeTabs(tabs)`.
    fn interface_open(&mut self, player: &Self::Node, id: i32) -> Result<()>;
    fn interface_close(&mut self, player: &Self::Node) -> Result<()>;
    fn close_overlay(&mut self, player: &Self::Node) -> Result<()>;
    fn remove_tabs(&mut self, player: &Self::Node, tabs: &[i32]) -> Result<()>;
    /// `PacketRepository.send(CameraViewPacket, context)`.
    fn camera(&mut self, player: Option<&Self::Node>, view: View) -> Result<()>;
    /// `PacketRepository.send(MinimapState, new MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, player: Option<&Self::Node>, state: i32) -> Result<()>;
    /// `getPacketDispatch().sendPositionedGraphic(id, height, delay, location)`
    /// (and sendPositionedGraphics with the graphic's values).
    fn positioned_graphic(
        &mut self,
        player: &Self::Node,
        id: i32,
        height: i32,
        delay: i32,
        location: Loc,
    ) -> Result<()>;
    /// `player.setAttribute(key, location)`.
    fn set_attribute_location(&mut self, player: &Self::Node, key: &str, l: Loc) -> Result<()>;

    // ---- the quest and its saved data
    /// `quest.getStage(player)` for Dragon Slayer.
    fn quest_stage(&mut self, player: &Self::Node) -> Result<i32>;
    fn set_quest_stage(&mut self, player: &Self::Node, stage: i32) -> Result<()>;
    /// `getSavedData().getQuestData().getDragonSlayerAttribute(key)`.
    fn ds_attribute(&mut self, player: &Self::Node, key: &str) -> Result<bool>;
    fn set_ds_attribute(&mut self, player: &Self::Node, key: &str, value: bool) -> Result<()>;
    /// `setDragonSlayerPlanks(planks)`.
    fn set_ds_planks(&mut self, player: &Self::Node, planks: i32) -> Result<()>;
    /// ContentAPI `setVarp(player, varp, value)` (save false).
    fn set_varp(&mut self, player: &Self::Node, varp: i32, value: i32) -> Result<()>;

    // ---- the dialogue interpreter and the dialogue plugin
    /// `player.getDialogueInterpreter().open(id, npc, cutscene)`.
    fn dialogue_open(
        &mut self,
        player: &Self::Node,
        id: i32,
        npc: &Self::Node,
        c: &Self::Cutscene,
    ) -> Result<bool>;
    /// `player.getDialogueInterpreter().close()`.
    fn interpreter_close(&mut self, player: &Self::Node) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(messages)`.
    fn interpreter_send_dialogue(&mut self, player: &Self::Node, lines: &[&str]) -> Result<()>;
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
    /// `interpreter.sendPlainMessage(hideContinue, messages)`.
    fn send_plain_message(&mut self, d: &Self::Dialogue, hide: bool, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin.close().
    fn close(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`: `checks` are the pulse's node
    /// checks (`None` for a pulse made without any).
    fn submit(
        &mut self,
        delay: i32,
        checks: Option<Vec<Option<Self::Node>>>,
        pulse: Pulse<Self>,
    ) -> Result<()>;
}

fn poisoned<T>(_: T) -> Error {
    Error::Binding("fields poisoned".into())
}

// ------------------------------------------------------------ DragonSlayerCutscene

/// `getSpawnLocation()`.
pub fn spawn_location() -> Loc {
    SPAWN
}

/// `getStartLocation()`: `base.transform(38, 5, 1)`.
pub fn start_location<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<Loc> {
    let base = h.base(c)?.ok_or(Error::Null)?;
    Ok(transform(base, 38, 5, 1))
}

/// `configure()`: a copy of region 7500, the base, and the region
/// registered.
pub fn configure<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let id = h.create_region(c, REGION)?;
    h.set_region_base(c)?;
    h.register_region(c, id)
}

/// `register()`: `new DSNedDialogue().init()`.
pub fn register<H: Host>(h: &mut H) -> Result<()> {
    h.dialogue_add(DIALOGUE)
}

/// `start(player, login, args)`: Ned and the cabin boy placed on the
/// deck, neither walking, the player locked, then CutscenePlugin.start.
pub fn start<H: Host>(h: &mut H, c: &H::Cutscene, player: &H::Node, login: bool) -> Result<bool> {
    for (id, dy) in [(DIALOGUE, 6), (JENKINS, 7)] {
        let base = h.base(c)?.ok_or(Error::Null)?;
        let npc = h.npc_create(id, transform(base, 39, dy, 1))?;
        h.npcs_add(c, &npc)?;
    }
    for npc in h.npcs(c)? {
        h.set_walks(&npc, false)?;
        h.npc_init(&npc)?;
    }
    h.lock(player)?;
    h.start_base(c, player, login)
}

/// `getStartPulse()`: the minimap state and the tabs at once, then a
/// pulse that teleports the player on its second run and opens on its
/// third.
pub fn start_pulse<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<Pulse<H>> {
    let player = h.cutscene_player(c)?;
    let state = h.map_state(c)?;
    h.minimap_state(player.as_ref(), state)?;
    let player = player.ok_or(Error::Null)?;
    let tabs = h.removed_tabs(c)?;
    h.remove_tabs(&player, &tabs)?;
    Ok(Pulse {
        kind: Kind::Start,
        counter: 0,
        cutscene: Some(c.clone()),
        dialogue: None,
    })
}

/// `open()`: Ned's dialogue opened with the cutscene, movement unlocked
/// and the camera placed and bobbing.
pub fn open<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.lock(&player)?;
    let npc = h.npcs(c)?.first().cloned().ok_or(Error::Index)?;
    h.dialogue_open(&player, DIALOGUE, &npc, c)?;
    h.unlock_movement(&player)?;
    let l = h.location(&player)?;
    let p = Some(&player);
    h.camera(
        p,
        View::new(Camera::Position, l[0] + 11, l[1] + 1, 190, 1, 100),
    )?;
    h.camera(p, View::new(Camera::Rotation, l[0] + 3, l[1], 190, 1, 100))?;
    bob(
        h,
        c,
        &player,
        View::new(Camera::Position, l[0] + 7, l[1] - 3, 250, 1, 1),
        View::new(Camera::Rotation, l[0] + 4, l[1], 210, 1, 1),
    )
}

/// `end()`: CutscenePlugin.end, the bobbing stopped, the player on
/// Crandor's beach knocked out, quest stage 40, the ship's repair undone.
pub fn end<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    h.end_base(c)?;
    let bob_pulse = h.bob(c)?;
    bob_pulse.lock().map_err(poisoned)?.running = false;
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.teleport(&player, Some(CRANDOR))?;
    h.interface_close(&player)?;
    h.animate(&player, ANIMATION)?;
    h.interpreter_close(&player)?;
    h.interpreter_send_dialogue(
        &player,
        &[
            "You are knocked unconscious and later awake on an ash-strewn",
            "beach.",
        ],
    )?;
    h.set_quest_stage(&player, LANDED)?;
    h.set_ds_attribute(&player, "repaired", false)?;
    h.set_varp(&player, 177, 8257540)?;
    h.set_varp(&player, 176, 8)?;
    h.set_ds_planks(&player, 0)?;
    h.minimap_state(Some(&player), 0)?;
    let l = h.location(&player)?;
    h.camera(
        Some(&player),
        View::new(Camera::Reset, l[0] + 13, l[1] - 3, 250, 1, 100),
    )?;
    h.lock_ticks(&player, 3)
}

/// `bob(position, rotation)`: both sent, the bobbing pulse submitted when
/// it holds no pair yet, then the pair kept.
pub fn bob<H: Host>(
    h: &mut H,
    c: &H::Cutscene,
    player: &H::Node,
    position: View,
    rotation: View,
) -> Result<()> {
    h.camera(Some(player), position)?;
    h.camera(Some(player), rotation)?;
    let shared = h.bob(c)?;
    let idle = {
        let b = shared.lock().map_err(poisoned)?;
        b.position.is_none() || b.rotation.is_none()
    };
    if idle {
        h.submit(
            1,
            None,
            Pulse {
                kind: Kind::Bob,
                counter: 0,
                cutscene: Some(c.clone()),
                dialogue: None,
            },
        )?;
    }
    let mut b = shared.lock().map_err(poisoned)?;
    b.position = Some(Context {
        player: Some(player.clone()),
        view: position,
    });
    b.rotation = Some(Context {
        player: Some(player.clone()),
        view: rotation,
    });
    Ok(())
}

// ------------------------------------------------------------ DSNedDialogue

fn player_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    h.dialogue_player(d)?.ok_or(Error::Null)
}
fn cutscene_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Option<H::Cutscene>> {
    let shared = h.fields(d)?;
    let c = shared.lock().map_err(poisoned)?.cutscene.clone();
    Ok(c)
}
fn cutscene<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Cutscene> {
    cutscene_of(h, d)?.ok_or(Error::Null)
}
fn base_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Loc> {
    let c = cutscene(h, d)?;
    h.base(&c)?.ok_or(Error::Null)
}
fn npc_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    h.dialogue_npc(d)?.ok_or(Error::Null)
}
/// `cutscene.getNPCS().get(1)`.
fn second_npc<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    let c = cutscene(h, d)?;
    h.npcs(&c)?.get(1).cloned().ok_or(Error::Index)
}
fn with_player<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Option<Vec<Option<H::Node>>>> {
    Ok(Some(vec![h.dialogue_player(d)?]))
}
fn submit<H: Host>(
    h: &mut H,
    d: &H::Dialogue,
    delay: i32,
    checks: Option<Vec<Option<H::Node>>>,
    kind: Kind,
) -> Result<()> {
    h.submit(
        delay,
        checks,
        Pulse {
            kind,
            counter: 0,
            cutscene: None,
            dialogue: Some(d.clone()),
        },
    )
}
/// `((DragonSlayerCutscene) cutscene).bob(position, rotation)` with the
/// dialogue's player.
fn bob_of<H: Host>(h: &mut H, d: &H::Dialogue, position: View, rotation: View) -> Result<()> {
    let c = cutscene(h, d)?;
    let player = player_of(h, d)?;
    bob(h, &c, &player, position, rotation)
}
/// DialoguePlugin.npc(messages): Ned (or the dialogue's first id), with
/// OLD_NORMAL past id 8591 and FRIENDLY otherwise.
fn npc_line<H: Host>(h: &mut H, d: &H::Dialogue, lines: &[&str]) -> Result<()> {
    let expression = |id: i32| if id > 8591 { "OLD_NORMAL" } else { "FRIENDLY" };
    match h.dialogue_npc(d)? {
        None => h.send_dialogues_id(d, DIALOGUE, Some(expression(DIALOGUE)), lines),
        Some(npc) => {
            let id = h.npc_id(&npc)?;
            h.send_dialogues(d, Some(&npc), Some(expression(id)), lines)
        }
    }
}
/// DialoguePlugin.player(messages).
fn player_line<H: Host>(h: &mut H, d: &H::Dialogue, lines: &[&str]) -> Result<()> {
    let player = h.dialogue_player(d)?;
    h.send_dialogues(d, player.as_ref(), None, lines)
}
/// DialoguePlugin.end(): the interpreter closed.
pub fn dialogue_end<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<()> {
    let player = player_of(h, d)?;
    h.interpreter_close(&player)
}
fn ready<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<()> {
    npc_line(
        h,
        d,
        &[
            "Ah, it's good to be on board a ship again! No matter",
            "how long I live on land, a ship will always seem better.",
            "Are you ready to depart?",
        ],
    )?;
    h.set_stage(d, 0)
}

/// `open(args)`: Ned kept; from the cutscene its first line, otherwise
/// the question of departing (stage 30, or 40 with the ship repaired) or
/// the hole in the hull.
pub fn dialogue_open<H: Host>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<bool> {
    let npc = match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Npc(n)) => Some(n.clone()),
        Some(Arg::Null) => None,
        Some(_) => return Err(Error::ClassCast),
    };
    h.set_dialogue_npc(d, npc.as_ref())?;
    let shared = h.fields(d)?;
    shared.lock().map_err(poisoned)?.quest = true;
    if args.len() > 1 {
        let c = match &args[1] {
            Arg::Cutscene(c) => Some(c.clone()),
            Arg::Null => None,
            _ => return Err(Error::ClassCast),
        };
        shared.lock().map_err(poisoned)?.cutscene = c;
        npc_line(
            h,
            d,
            &[
                "Ah it's good to feel that salt spray on my face once",
                "again!",
            ],
        )?;
        h.set_stage(d, 500)?;
        return Ok(true);
    }
    let player = player_of(h, d)?;
    match h.quest_stage(&player)? {
        40 => {
            if !h.ds_attribute(&player, "repaired")? {
                npc_line(
                    h,
                    d,
                    &[
                        "The ship's in a sorry state. You'd better fix up the hole",
                        "in the hull before we can go anywhere.",
                    ],
                )?;
                h.set_stage(d, 100)?;
            } else {
                ready(h, d)?;
            }
        }
        30 => ready(h, d)?,
        _ => {}
    }
    Ok(true)
}

/// `handle(interfaceId, buttonId)`.
pub fn handle<H: Host>(h: &mut H, d: &H::Dialogue, button: i32) -> Result<bool> {
    let quest = h.fields(d)?.lock().map_err(poisoned)?.quest;
    if !quest {
        return Err(Error::Null);
    }
    let player = player_of(h, d)?;
    if matches!(h.quest_stage(&player)?, 30 | 40) {
        step(h, d, &player, button)?;
    }
    Ok(true)
}

fn step<H: Host>(h: &mut H, d: &H::Dialogue, player: &H::Node, button: i32) -> Result<()> {
    let p = Some(player);
    match h.stage(d)? {
        500 => {
            let l = h.location(player)?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 6, l[1] - 3, 350, 1, 1),
                View::new(Camera::Rotation, l[0] + 2, l[1], 190, 1, 1),
            )?;
            npc_line(
                h,
                d,
                &[
                    "And this is a mighty fine ship. She don't look much, but",
                    "she handles like a dream.",
                ],
            )?;
            h.set_stage(d, 501)?;
        }
        501 => {
            let l = h.location(player)?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 5, l[1] - 3, 350, 1, 1),
                View::new(Camera::Rotation, l[0] + 1, l[1], 350, 1, 1),
            )?;
            let npc = h.dialogue_npc(d)?;
            h.face(player, npc.as_ref())?;
            let npc = npc.ok_or(Error::Null)?;
            h.face(&npc, p)?;
            player_line(h, d, &["How much longer until we reach Crandor?"])?;
            h.set_stage(d, 502)?;
        }
        502 => {
            npc_line(
                h,
                d,
                &[
                    "Not long now! According to the chart, we'd be able to",
                    "see Crandor if it wasn't for those clouds on the horizon.",
                ],
            )?;
            h.set_stage(d, 503)?;
        }
        503 => {
            h.interface_open(player, 543)?;
            h.send_plain_message(d, true, &["Clouds surround the ship."])?;
            let checks = with_player(h, d)?;
            submit(h, d, 6, checks, Kind::Clouds)?;
        }
        504 => {
            let l = h.location(player)?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] - 2, l[1] + 14, 1000, 1, 1),
                View::new(Camera::Rotation, l[0] - 2, l[1] - 50, 1000, 1, 1),
            )?;
            npc_line(
                h,
                d,
                &["Oh, well. The weather has been so good up until now."],
            )?;
            h.set_stage(d, 505)?;
        }
        505 => {
            h.interface_open(player, 545)?;
            let checks = with_player(h, d)?;
            submit(h, d, 2, checks, Kind::Flash)?;
        }
        506 => {
            npc_line(h, d, &["See what?"])?;
            h.set_stage(d, 507)?;
        }
        507 => {
            player_line(h, d, &["I thought I saw something up above us."])?;
            h.set_stage(d, 508)?;
        }
        508 => {
            let l = h.location(player)?;
            h.camera(
                p,
                View::new(Camera::Position, l[0] + 7, l[1] + 2, 400, 1, 100),
            )?;
            h.camera(p, View::new(Camera::Rotation, l[0] - 3, l[1], 400, 1, 100))?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 8, l[1] + 5, 400, 1, 1),
                View::new(Camera::Rotation, l[0] - 3, l[1], 400, 1, 1),
            )?;
            h.close(d)?;
            for (dx, delay) in [(37, 1), (36, 2), (35, 3)] {
                let base = base_of(h, d)?;
                h.positioned_graphic(player, 446, 70, delay, transform(base, dx, 5, 1))?;
            }
            let checks = with_player(h, d)?;
            submit(h, d, 1, checks, Kind::Fires)?;
            start_fires(h, d)?;
            let npc = npc_of(h, d)?;
            h.animate(&npc, ANIMATIONS[0])?;
            let second = second_npc(h, d)?;
            h.animate(&second, ANIMATIONS[1])?;
            npc_line(h, d, &["It's the dragon!"])?;
            let npc = npc_of(h, d)?;
            h.face(&npc, p)?;
            h.face(player, Some(&npc))?;
            h.set_stage(d, 509)?;
        }
        509 => {
            h.close(d)?;
            h.interface_open(player, 546)?;
            let checks = with_player(h, d)?;
            submit(h, d, 1, checks, Kind::Attack)?;
        }
        510 => {
            player_line(h, d, &["Look! Land ahead!"])?;
            let l = h.location(player)?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 2, l[1] + 3, 350, 1, 1),
                View::new(Camera::Rotation, l[0] + 70, l[1] - 30, 350, 1, 1),
            )?;
            let npc = h.dialogue_npc(d)?;
            h.face(player, npc.as_ref())?;
            h.set_stage(d, 511)?;
        }
        511 => {
            let npc = npc_of(h, d)?;
            let l = h.location(&npc)?;
            h.face_location(&npc, transform(l, -1, 0, 0))?;
            let l = h.location(player)?;
            h.face_location(player, transform(l, -1, 0, 0))?;
            npc_line(h, d, &["We're going to crash!"])?;
            h.set_stage(d, 512)?;
        }
        512 => {
            h.set_attribute_location(player, "real-end", CRANDOR)?;
            h.set_attribute_location(player, "cutscene:original-loc", CRANDOR)?;
            h.camera(p, View::new(Camera::Shake, 4, 4, 1200, 4, 4))?;
            h.send_plain_message(d, true, &["<col=8A0808>CRASH!"])?;
            let c = cutscene(h, d)?;
            h.cutscene_stop(&c, true)?;
            h.fields(d)?.lock().map_err(poisoned)?.finished = true;
        }
        0 => {
            h.send_options(
                d,
                "Select an Option",
                &["Yes, let's go!", "No, I'm not quite ready yet."],
            )?;
            h.set_stage(d, 1)?;
        }
        1 => match button {
            1 => {
                player_line(h, d, &["Yes, let's go!"])?;
                h.set_stage(d, 10)?;
            }
            2 => {
                player_line(h, d, &["No, I'm not quite ready yet."])?;
                h.set_stage(d, 30)?;
            }
            _ => {}
        },
        10 => {
            dialogue_end(h, d)?;
            h.sail(player)?;
            submit(h, d, 17, None, Kind::Depart)?;
        }
        20 | 30 | 100 => dialogue_end(h, d)?,
        _ => {}
    }
    Ok(())
}

/// `startFires()`: every fire drawn, then a pulse redrawing them every
/// other tick until the crash.
fn start_fires<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<()> {
    let player = player_of(h, d)?;
    let fires = h.fields(d)?.lock().map_err(poisoned)?.fires.clone();
    for fire in fires {
        h.positioned_graphic(&player, FIRE, 0, 1, fire)?;
    }
    let checks = with_player(h, d)?;
    submit(h, d, 2, checks, Kind::Burn)
}

/// A pulse's `pulse()`: true when it is done. BobingPulse never ends
/// itself; [`Bob::running`] is its `running` flag (the host stops it).
pub fn pulse<H: Host>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    match p.kind {
        Kind::Start => start_step(h, p),
        Kind::Bob => bob_step(h, p),
        _ => {
            let d = p.dialogue.clone().ok_or(Error::Null)?;
            dialogue_pulse(h, p, &d)
        }
    }
}

fn start_step<H: Host>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let c = p.cutscene.clone().ok_or(Error::Null)?;
    let counter = p.counter;
    p.counter = p.counter.wrapping_add(1);
    match counter {
        1 => {
            let player = h.cutscene_player(&c)?.ok_or(Error::Null)?;
            let at = start_location(h, &c)?;
            h.teleport(&player, Some(at))?;
        }
        2 => {
            let player = h.cutscene_player(&c)?.ok_or(Error::Null)?;
            h.interface_close(&player)?;
            h.unlock(&player)?;
            h.walking_reset(&player)?;
            h.lock_movement(&player, 1_000_000)?;
            open(h, &c)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

fn bob_step<H: Host>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let c = p.cutscene.clone().ok_or(Error::Null)?;
    let shared = h.bob(&c)?;
    let (counter, alternate, position, rotation) = {
        let b = shared.lock().map_err(poisoned)?;
        (
            b.counter,
            b.alternate,
            b.position.clone(),
            b.rotation.clone(),
        )
    };
    if counter == 3 {
        let position = position.ok_or(Error::Null)?;
        if alternate {
            h.camera(position.player.as_ref(), position.view)?;
            let rotation = rotation.ok_or(Error::Null)?;
            h.camera(rotation.player.as_ref(), rotation.view)?;
            shared.lock().map_err(poisoned)?.alternate = false;
        } else {
            h.camera(position.player.as_ref(), position.view.raised(840))?;
            shared.lock().map_err(poisoned)?.alternate = true;
        }
        shared.lock().map_err(poisoned)?.counter = 0;
    }
    let mut b = shared.lock().map_err(poisoned)?;
    b.counter = b.counter.wrapping_add(1);
    Ok(false)
}

fn dialogue_pulse<H: Host>(h: &mut H, p: &mut Pulse<H>, d: &H::Dialogue) -> Result<bool> {
    match p.kind {
        Kind::Clouds => {
            let player = player_of(h, d)?;
            h.interface_close(&player)?;
            h.send_dialogues_id(
                d,
                JENKINS,
                None,
                &[
                    "Looks like theres a storm coming up, cap'n. Soon we",
                    "won't be able to see anything!",
                ],
            )?;
            h.set_stage(d, 504)?;
            let l = h.location(&player)?;
            let pl = Some(&player);
            h.camera(
                pl,
                View::new(Camera::Position, l[0] + 8, l[1] + 15, 1200, 1, 100),
            )?;
            h.camera(pl, View::new(Camera::Rotation, l[0], l[1], 1200, 1, 100))?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 5, l[1] + 18, 1200, 1, 1),
                View::new(Camera::Rotation, l[0] - 2, l[1], 1200, 1, 1),
            )?;
            Ok(true)
        }
        Kind::Flash => {
            player_line(h, d, &["Did you see that?"])?;
            h.set_stage(d, 506)?;
            let player = player_of(h, d)?;
            h.interface_close(&player)?;
            Ok(true)
        }
        Kind::Fires => {
            let shared = h.fields(d)?;
            let mut f = shared.lock().map_err(poisoned)?;
            f.fires
                .extend([create(37, 5, 1), create(36, 5, 1), create(35, 5, 1)]);
            Ok(true)
        }
        Kind::Burn => {
            let player = player_of(h, d)?;
            let (fires, _) = {
                let shared = h.fields(d)?;
                let f = shared.lock().map_err(poisoned)?;
                (f.fires.clone(), f.finished)
            };
            for fire in fires {
                h.positioned_graphic(&player, FIRE, 0, 1, fire)?;
            }
            let finished = h.fields(d)?.lock().map_err(poisoned)?.finished;
            Ok(finished)
        }
        Kind::Depart => {
            let player = player_of(h, d)?;
            h.interface_open(&player, 317)?;
            h.activity_start(&player, NAME, false)?;
            h.close_overlay(&player)?;
            h.interface_open(&player, 317)?;
            Ok(true)
        }
        Kind::Attack => attack(h, p, d),
        Kind::Start | Kind::Bob => Err(Error::Binding("not a dialogue pulse".into())),
    }
}

fn attack<H: Host>(h: &mut H, p: &mut Pulse<H>, d: &H::Dialogue) -> Result<bool> {
    let counter = p.counter;
    p.counter = p.counter.wrapping_add(1);
    match counter {
        2 => {
            let player = player_of(h, d)?;
            let l = h.location(&player)?;
            let pl = Some(&player);
            h.camera(
                pl,
                View::new(Camera::Position, l[0] + 5, l[1] + 2, 400, 1, 100),
            )?;
            h.camera(pl, View::new(Camera::Rotation, l[0] - 3, l[1], 400, 1, 100))?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 7, l[1] + 2, 400, 1, 1),
                View::new(Camera::Rotation, l[0] - 3, l[1], 400, 1, 1),
            )?;
            for (dx, dy, delay) in [(38, 7, 2), (37, 7, 1), (38, 6, 2), (36, 6, 1)] {
                let base = base_of(h, d)?;
                h.positioned_graphic(&player, 446, 20, delay, transform(base, dx, dy, 1))?;
            }
            for (dx, dy) in [(39, 7), (38, 7), (37, 7), (38, 6), (36, 6)] {
                let base = base_of(h, d)?;
                h.fields(d)?
                    .lock()
                    .map_err(poisoned)?
                    .fires
                    .push(transform(base, dx, dy, 1));
            }
            h.interface_close(&player)?;
            let npc = npc_of(h, d)?;
            h.animate(&npc, ANIMATIONS[1])?;
            let second = second_npc(h, d)?;
            h.animate(&second, ANIMATIONS[0])?;
        }
        4 => {
            let second = second_npc(h, d)?;
            h.animate(&second, ANIMATIONS[2])?;
        }
        5 => {
            let player = player_of(h, d)?;
            let npc = npc_of(h, d)?;
            let l = h.location(&npc)?;
            h.positioned_graphic(&player, 446, 20, 1, l)?;
        }
        6 => {
            let player = player_of(h, d)?;
            let second = second_npc(h, d)?;
            let l = h.location(&second)?;
            h.positioned_graphic(&player, FIRE, 0, 0, l)?;
            let second = second_npc(h, d)?;
            h.animate(&second, 836)?;
            let second = second_npc(h, d)?;
            h.manual_hit(&second, Some(&player), 10)?;
        }
        10 => {
            let player = player_of(h, d)?;
            let l = h.location(&player)?;
            let pl = Some(&player);
            h.camera(
                pl,
                View::new(Camera::Position, l[0] + 13, l[1] + 2, 400, 1, 40),
            )?;
            h.camera(pl, View::new(Camera::Rotation, l[0] - 3, l[1], 400, 1, 40))?;
            bob_of(
                h,
                d,
                View::new(Camera::Position, l[0] + 2, l[1] + 2, 400, 1, 1),
                View::new(Camera::Rotation, l[0] - 4, l[1], 400, 1, 1),
            )?;
            npc_line(h, d, &["We're going to sink!"])?;
            h.set_stage(d, 510)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
