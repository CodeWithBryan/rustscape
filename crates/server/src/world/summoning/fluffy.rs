//! `SummoningTrainingRoom.FluffyCutscene` (a `CutscenePlugin`) and its
//! `FluffyDialogue` (dialogue 392932): the giant wolpertinger upstairs in
//! Pikkupstix's house, which takes Wolf Whistle from stage 10 to 20 (the
//! player sees it and runs) and from 50 to 60 (the spirit wolf's howl
//! scares it off).
//!
//! The cutscene's overrides (`open`, `end`, `getSpawnLocation`,
//! `getStartLocation`, `configure`, `register`) are functions over a
//! [`Host`] whose framework calls (`super.end()`, `setRegionBase()`,
//! `registerRegion`, `stop(fade)`) are the activity framework's
//! (`world::activities`). The dialogue's fields (the cutscene, the giant
//! wolpertinger and the wolf) are [`Fields`]; its `stage` is the dialogue
//! plugin's own field ([`Host::stage`]). Its six anonymous pulses are
//! [`Pulse`] values the host runs on the world pulser; their bodies read the
//! dialogue's fields when they run, as the inner classes do.
//!
//! Differential corpus: `fixtures/fluffy-cutscene` (oracle/fluffy-cutscene).
use std::sync::{Arc, Mutex};

/// The activity's name (`super("fluffy cutscene")`).
pub const NAME: &str = "fluffy cutscene";
/// FluffyCutscene's class name.
pub const CLASS: &str = "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene";
/// FluffyDialogue's class name.
pub const DIALOGUE_CLASS: &str =
    "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue";
/// FluffyDialogue's id (`getIds`).
pub const DIALOGUE: i32 = 392932;
/// The giant wolpertinger.
pub const FLUFFY: i32 = 6990;
/// The region the cutscene copies (`DynamicRegion.create(11573)`).
pub const REGION: i32 = 11573;
/// `HOWL_SCROLL`.
pub const HOWL_SCROLL: (i32, i32) = (12425, 1);
/// `Skills.SUMMONING`.
pub const SUMMONING: i32 = 23;
/// `SCARED_ANIMATION`, `SHUDDER_ANIMATION`, `DEATH_ANIMATION`.
pub const SCARED: i32 = 2836;
pub const SHUDDER: i32 = 8506;
pub const DEATH: i32 = 8507;
/// `GRAPHIC` (the wolpertinger's).
pub const GRAPHIC: i32 = 1522;
/// The tab FluffyDialogue opens for the pouch (`new Component(149)`).
pub const INVENTORY_TAB: i32 = 149;

/// `CameraContext.CameraType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camera {
    Position,
    Rotation,
    Reset,
}
impl Camera {
    pub fn name(self) -> &'static str {
        match self {
            Self::Position => "POSITION",
            Self::Rotation => "ROTATION",
            Self::Reset => "RESET",
        }
    }
}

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

/// The errors of the original the corpus observes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// java.lang.NullPointerException.
    Null,
    /// java.lang.ClassCastException.
    ClassCast,
    /// java.lang.ArrayIndexOutOfBoundsException.
    Index,
    /// A failure of a service.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// FluffyDialogue's own fields.
pub struct Fields<H: Host + ?Sized> {
    pub cutscene: Option<H::Cutscene>,
    pub fluffy: Option<H::Node>,
    pub wolf: Option<H::Node>,
    /// Whether `quest` was assigned (`open` got past the cast of
    /// `args[0]`); `handle` reads `quest.getStage` through it.
    pub quest: bool,
}
impl<H: Host + ?Sized> Default for Fields<H> {
    fn default() -> Self {
        Self {
            cutscene: None,
            fluffy: None,
            wolf: None,
            quest: false,
        }
    }
}
/// The fields of one FluffyDialogue object, shared by its pulses.
pub type Shared<H> = Arc<Mutex<Fields<H>>>;

/// `args[0]` of FluffyDialogue.open.
pub enum Arg<C> {
    Cutscene(C),
    /// Another object (the cast fails).
    Other,
}

/// What the cutscene and its dialogue need from the world. Getters the
/// original reads as fields are unrecorded; every other call is the
/// original's, one for one.
pub trait Host {
    /// A player or an NPC.
    type Node: Clone;
    /// A CutscenePlugin object.
    type Cutscene: Clone;
    /// A FluffyDialogue object (a dialogue plugin).
    type Dialogue: Clone;

    // ---- fields
    /// The cutscene's `player` field.
    fn cutscene_player(&mut self, c: &Self::Cutscene) -> Result<Option<Self::Node>>;
    /// `cutscene.getBase()`.
    fn base(&mut self, c: &Self::Cutscene) -> Result<Option<Loc>>;
    /// The dialogue's `player` field.
    fn dialogue_player(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    /// The dialogue's own fields.
    fn fields(&mut self, d: &Self::Dialogue) -> Result<Shared<Self>>;
    /// The dialogue plugin's `stage` field.
    fn stage(&mut self, d: &Self::Dialogue) -> Result<i32>;
    fn set_stage(&mut self, d: &Self::Dialogue, stage: i32) -> Result<()>;
    /// `entity.getLocation()`.
    fn location(&mut self, entity: &Self::Node) -> Result<Loc>;

    // ---- the cutscene framework
    /// `player.getDialogueInterpreter().open(id, cutscene)`.
    fn dialogue_open(&mut self, player: &Self::Node, id: i32, c: &Self::Cutscene) -> Result<bool>;
    /// `player.getDialogueInterpreter().getDialogue()`.
    fn interpreter_dialogue(&mut self, player: &Self::Node) -> Result<Option<Self::Dialogue>>;
    /// `player.getDialogueInterpreter().setDialogue(dialogue)`.
    fn set_interpreter_dialogue(&mut self, player: &Self::Node, d: &Self::Dialogue) -> Result<()>;
    /// `player.setAttribute("wolf-dial", dialogue)` (null for none).
    fn set_wolf_dialogue(&mut self, player: &Self::Node, d: Option<&Self::Dialogue>) -> Result<()>;
    /// `player.setAttribute("in-cutscene", cutscene)`.
    fn set_in_cutscene(&mut self, player: &Self::Node, c: &Self::Cutscene) -> Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, player: &Self::Node, key: &str) -> Result<()>;
    /// CutscenePlugin.end (`super.end()`).
    fn cutscene_end_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    /// `cutscene.stop(fade)`.
    fn cutscene_stop(&mut self, c: &Self::Cutscene, fade: bool) -> Result<()>;
    /// `DynamicRegion.create(id)`, stored in the protected `region` field;
    /// the answer is the region's `getId()`.
    fn create_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<i32>;
    /// `setRegionBase()`.
    fn set_region_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    /// `registerRegion(id)`.
    fn register_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<()>;
    /// `ClassScanner.definePlugin(new FluffyDialogue())`.
    fn define_dialogue(&mut self) -> Result<()>;

    // ---- players and NPCs
    fn lock(&mut self, entity: &Self::Node) -> Result<()>;
    fn unlock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getLocks().lockMovement(ticks)`.
    fn lock_movement(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    /// `player.getFamiliarManager().dismiss()`.
    fn familiar_manager_dismiss(&mut self, player: &Self::Node) -> Result<()>;
    fn has_familiar(&mut self, player: &Self::Node) -> Result<bool>;
    /// `getFamiliarManager().getFamiliar()`.
    fn familiar(&mut self, player: &Self::Node) -> Result<Option<Self::Node>>;
    /// `Familiar.dismiss()`.
    fn familiar_dismiss(&mut self, familiar: &Self::Node) -> Result<()>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, location: Loc) -> Result<Self::Node>;
    /// `npc.init()`.
    fn npc_init(&mut self, npc: &Self::Node) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: &Self::Node) -> Result<()>;
    fn face_temporary(
        &mut self,
        entity: &Self::Node,
        target: &Self::Node,
        ticks: i32,
    ) -> Result<()>;
    /// `entity.face(target)`.
    fn face(&mut self, entity: &Self::Node, target: &Self::Node) -> Result<()>;
    fn face_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    fn send_chat(&mut self, entity: &Self::Node, text: &str) -> Result<()>;
    /// `entity.graphics(new Graphics(id))`.
    fn graphics(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `entity.animate(animation)` (every animation here is MID, delay 0).
    fn animate(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    /// `Pathfinder.find(mover, destination).walk(mover)`.
    fn walk(&mut self, mover: &Self::Node, destination: Loc) -> Result<()>;
    /// `Projectile.magic(source, victim, gfx, start, end, delay, angle).send()`.
    fn projectile_magic(
        &mut self,
        source: &Self::Node,
        victim: &Self::Node,
        spec: [i32; 5],
    ) -> Result<()>;
    /// `player.getSkills().updateLevel(skill, amount, maximum)`.
    fn update_level(
        &mut self,
        player: &Self::Node,
        skill: i32,
        amount: i32,
        maximum: i32,
    ) -> Result<i32>;
    /// `player.getInventory().remove(item)`.
    fn inventory_remove(&mut self, player: &Self::Node, item: (i32, i32)) -> Result<bool>;
    /// `getInterfaceManager().openTab(new Component(id))`.
    fn open_tab(&mut self, player: &Self::Node, id: i32) -> Result<()>;
    /// `PacketRepository.send(CameraViewPacket, new CameraContext(...))`.
    #[allow(clippy::too_many_arguments)]
    fn camera(
        &mut self,
        player: &Self::Node,
        kind: Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> Result<()>;
    /// `PacketRepository.send(MinimapState, new MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, player: &Self::Node, state: i32) -> Result<()>;

    // ---- the quest and the dialogue plugin
    /// `quest.getStage(player)` for Wolf Whistle.
    fn quest_stage(&mut self, player: &Self::Node) -> Result<i32>;
    /// `quest.setStage(player, stage)`.
    fn set_quest_stage(&mut self, player: &Self::Node, stage: i32) -> Result<()>;
    /// DialoguePlugin.player(messages...): `interpreter.sendDialogues(player,
    /// null, messages)`.
    fn player_dialogue(&mut self, d: &Self::Dialogue, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogue(messages...)`.
    fn send_dialogue(&mut self, d: &Self::Dialogue, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin.close().
    fn close(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// DialoguePlugin.end() (`interpreter.close()`).
    fn end_base(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`: `checks` are the pulse's
    /// node checks (`None` for a pulse made without any).
    fn submit(
        &mut self,
        delay: i32,
        checks: Option<Vec<Option<Self::Node>>>,
        pulse: Pulse<Self>,
    ) -> Result<()>;
}

// ------------------------------------------------------------ FluffyCutscene

/// `getSpawnLocation()`: null.
pub fn spawn_location() -> Option<Loc> {
    None
}

/// `getStartLocation()`: `base.transform(46, 50, 1)`.
pub fn start_location<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<Loc> {
    let base = h.base(c)?.ok_or(Error::Null)?;
    Ok(transform(base, 46, 50, 1))
}

/// `configure()`: a copy of region 11573, the base, and the region
/// registered.
pub fn configure<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let id = h.create_region(c, REGION)?;
    h.set_region_base(c)?;
    h.register_region(c, id)
}

/// `register()`: FluffyDialogue defined.
pub fn register<H: Host>(h: &mut H) -> Result<()> {
    h.define_dialogue()
}

/// `open()`: the dialogue opened with this cutscene, kept as "wolf-dial",
/// "in-cutscene" set and the player locked.
pub fn open<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.dialogue_open(&player, DIALOGUE, c)?;
    let dialogue = h.interpreter_dialogue(&player)?;
    h.set_wolf_dialogue(&player, dialogue.as_ref())?;
    h.set_in_cutscene(&player, c)?;
    h.lock(&player)
}

/// `end()`: CutscenePlugin.end, "in-cutscene" removed and the familiar
/// dismissed.
pub fn end<H: Host>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    h.cutscene_end_base(c)?;
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.remove_attribute(&player, "in-cutscene")?;
    h.familiar_manager_dismiss(&player)
}

// ------------------------------------------------------------ FluffyDialogue

/// The dialogue's anonymous pulses, by the original's order in the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Stage 10, case 0: the player faces the wolpertinger, "Gigantic...".
    Gigantic,
    /// Stage 10, case 4: "Mrooowr?", "What is that thing?".
    Notice,
    /// Stage 10, case 6: it walks over and roars; the fear.
    Roar,
    /// Stage 10, case 8: `Pulse(2)`, the player kneels (827).
    Kneel,
    /// Stage 50, case 6: the wolf growls, the wolpertinger whines.
    Growl,
    /// Stage 50, case 7: the howl, the wolpertinger dies.
    Howl,
}
impl Kind {
    /// The anonymous class's binary name.
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Gigantic => {
                "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue$1"
            }
            Self::Notice => {
                "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue$2"
            }
            Self::Roar => {
                "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue$3"
            }
            Self::Kneel => {
                "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue$4"
            }
            Self::Growl => {
                "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue$5"
            }
            Self::Howl => {
                "content.global.skill.summoning.SummoningTrainingRoom$FluffyCutscene$FluffyDialogue$6"
            }
        }
    }
}

/// One of the dialogue's pulses: its class, its `counter` field and the
/// dialogue object it belongs to.
pub struct Pulse<H: Host + ?Sized> {
    pub kind: Kind,
    pub counter: i32,
    pub dialogue: H::Dialogue,
}
impl<H: Host + ?Sized> Clone for Pulse<H> {
    fn clone(&self) -> Self {
        Self {
            kind: self.kind,
            counter: self.counter,
            dialogue: self.dialogue.clone(),
        }
    }
}

fn player_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    h.dialogue_player(d)?.ok_or(Error::Null)
}
/// The dialogue's `cutscene`, `fluffy` and `wolf` fields.
type Read<H> = (
    Option<<H as Host>::Cutscene>,
    Option<<H as Host>::Node>,
    Option<<H as Host>::Node>,
);
fn read<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Read<H>> {
    let shared = h.fields(d)?;
    let f = shared
        .lock()
        .map_err(|_| Error::Binding("fields poisoned".into()))?;
    Ok((f.cutscene.clone(), f.fluffy.clone(), f.wolf.clone()))
}
fn cutscene<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Cutscene> {
    read(h, d)?.0.ok_or(Error::Null)
}
fn fluffy<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    read(h, d)?.1.ok_or(Error::Null)
}
fn wolf<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<H::Node> {
    read(h, d)?.2.ok_or(Error::Null)
}
fn base_of<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Loc> {
    let c = cutscene(h, d)?;
    h.base(&c)?.ok_or(Error::Null)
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
            dialogue: d.clone(),
        },
    )
}
/// `new Pulse(1, player, fluffy)`.
fn player_and_fluffy<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<Option<Vec<Option<H::Node>>>> {
    let player = h.dialogue_player(d)?;
    let fluffy = read(h, d)?.1;
    Ok(Some(vec![player, fluffy]))
}

/// `open(args)`: the cutscene kept, the giant wolpertinger made, the camera
/// placed and the stage's first line.
pub fn dialogue_open<H: Host>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Cutscene>],
) -> Result<bool> {
    let c = match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Other) => return Err(Error::ClassCast),
        Some(Arg::Cutscene(c)) => c.clone(),
    };
    let shared = h.fields(d)?;
    {
        let mut f = shared
            .lock()
            .map_err(|_| Error::Binding("fields poisoned".into()))?;
        f.cutscene = Some(c.clone());
        f.quest = true;
    }
    let base = h.base(&c)?.ok_or(Error::Null)?;
    let npc = h.npc_create(FLUFFY, transform(base, 41, 52, 1))?;
    shared
        .lock()
        .map_err(|_| Error::Binding("fields poisoned".into()))?
        .fluffy = Some(npc.clone());
    h.npc_init(&npc)?;
    let player = player_of(h, d)?;
    h.face_temporary(&npc, &player, 1)?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    let b = transform(base, 42, 50, 0);
    h.camera(&player, Camera::Position, b[0], b[1], 244, 1, 100)?;
    h.camera(&player, Camera::Rotation, b[0] + 1, b[1], 244, 1, 100)?;
    match h.quest_stage(&player)? {
        10 => h.player_dialogue(d, &["Come on then little, fluffy..."])?,
        50 => h.player_dialogue(
            d,
            &[
                "Mustn't look round, bunny will eat me.",
                "Mustn't look round, bunny will eat me.",
                "Mustn't look round, bunny will eat me.",
            ],
        )?,
        _ => {}
    }
    Ok(true)
}

/// FluffyDialogue.end(): DialoguePlugin.end, then the familiar dismissed.
pub fn dialogue_end<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<()> {
    h.end_base(d)?;
    let player = player_of(h, d)?;
    if h.has_familiar(&player)? {
        let familiar = h.familiar(&player)?.ok_or(Error::Null)?;
        h.familiar_dismiss(&familiar)?;
    }
    Ok(())
}

/// `handle(interfaceId, buttonId)`: the stage of the quest picks the
/// cutscene, the dialogue's stage the step.
pub fn handle<H: Host>(h: &mut H, d: &H::Dialogue) -> Result<bool> {
    let quest = h
        .fields(d)?
        .lock()
        .map_err(|_| Error::Binding("fields poisoned".into()))?
        .quest;
    if !quest {
        return Err(Error::Null);
    }
    let player = player_of(h, d)?;
    match h.quest_stage(&player)? {
        10 => first(h, d, &player)?,
        50 => second(h, d, &player)?,
        _ => {}
    }
    Ok(true)
}

fn first<H: Host>(h: &mut H, d: &H::Dialogue, player: &H::Node) -> Result<()> {
    match h.stage(d)? {
        0 => {
            h.close(d)?;
            let checks = player_and_fluffy(h, d)?;
            submit(h, d, 1, checks, Kind::Gigantic)?;
        }
        1 => {
            h.player_dialogue(d, &["scary-looking..."])?;
            h.set_stage(d, 2)?;
        }
        2 => {
            h.player_dialogue(d, &["razor-fanged..."])?;
            h.set_stage(d, 3)?;
        }
        3 => {
            h.player_dialogue(d, &["bunny..."])?;
            h.set_stage(d, 4)?;
        }
        4 => {
            h.close(d)?;
            let here = h.location(player)?;
            let (x, y, height) = (here[0] + 1, here[1] - 1, 300);
            h.camera(player, Camera::Position, x, y, height, 1, 100)?;
            h.camera(player, Camera::Rotation, x + 1000, y + 13, height, 1, 100)?;
            let base = base_of(h, d)?;
            h.face_location(player, transform(base, 44, 50, 1))?;
            let checks = player_and_fluffy(h, d)?;
            submit(h, d, 1, checks, Kind::Notice)?;
        }
        5 => {
            h.player_dialogue(d, &["Maybe, if I leave quitely, it won't notice me."])?;
            h.set_stage(d, 6)?;
        }
        6 => {
            h.close(d)?;
            let checks = player_and_fluffy(h, d)?;
            submit(h, d, 1, checks, Kind::Roar)?;
        }
        7 => {
            h.player_dialogue(d, &["It's coming to get me!"])?;
            h.animate(player, SCARED)?;
            h.send_chat(player, "It's coming to get me!")?;
            h.set_stage(d, 8)?;
        }
        8 => {
            dialogue_end(h, d)?;
            submit(h, d, 2, None, Kind::Kneel)?;
            let c = cutscene(h, d)?;
            h.cutscene_stop(&c, true)?;
            h.set_quest_stage(player, 20)?;
        }
        _ => {}
    }
    Ok(())
}

fn second<H: Host>(h: &mut H, d: &H::Dialogue, player: &H::Node) -> Result<()> {
    match h.stage(d)? {
        0 => {
            let npc = fluffy(h, d)?;
            let base = base_of(h, d)?;
            h.face_location(&npc, transform(base, 40, 53, 1))?;
            h.player_dialogue(
                d,
                &["Okay, I have the spirit wolf pouch, so it can't hurt me..."],
            )?;
            h.set_stage(d, 1)?;
        }
        1 => {
            h.player_dialogue(d, &["...I hope."])?;
            h.set_stage(d, 2)?;
        }
        2 => {
            let here = h.location(player)?;
            let (x, y, height) = (here[0] + 1, here[1] - 1, 300);
            h.camera(player, Camera::Position, x, y, height, 1, 100)?;
            h.camera(player, Camera::Rotation, x + 1000, y + 13, height, 1, 100)?;
            let base = base_of(h, d)?;
            h.face_location(player, transform(base, 44, 50, 1))?;
            h.close(d)?;
            h.player_dialogue(d, &["Oh, good. It's too busy gnawing to notice me."])?;
            h.set_stage(d, 3)?;
        }
        3 => {
            let npc = fluffy(h, d)?;
            h.face_temporary(&npc, player, 1)?;
            h.send_chat(&npc, "Raaaarw!")?;
            h.player_dialogue(d, &["I spoke too soon!"])?;
            h.set_stage(d, 4)?;
        }
        4 => {
            h.player_dialogue(d, &["I'll use the spirit wolf pouch. I hope this works."])?;
            h.set_stage(d, 5)?;
        }
        5 => {
            h.camera(player, Camera::Reset, 1000, 13, 0, 1, 100)?;
            h.minimap_state(player, 0)?;
            h.unlock(player)?;
            h.lock_movement(player, 10_000_000)?;
            h.open_tab(player, INVENTORY_TAB)?;
            h.set_stage(d, -5)?;
        }
        -5 => {
            let c = cutscene(h, d)?;
            h.set_in_cutscene(player, &c)?;
            h.close(d)?;
            h.set_stage(d, 6)?;
        }
        6 => {
            let base = base_of(h, d)?;
            let l = transform(base, 46, 50, 0);
            let (x, y, height) = (l[0] + 1, l[1] - 2, 440);
            h.lock(player)?;
            h.lock_movement(player, 100_000)?;
            h.camera(player, Camera::Position, x, y, height, 1, 95)?;
            h.camera(player, Camera::Rotation, x + 1000, y + 17, height, 1, 95)?;
            let familiar = h.familiar(player)?;
            let shared = h.fields(d)?;
            shared
                .lock()
                .map_err(|_| Error::Binding("fields poisoned".into()))?
                .wolf = familiar;
            let checks = player_and_fluffy(h, d)?;
            submit(h, d, 1, checks, Kind::Growl)?;
        }
        7 => {
            h.lock_movement(player, 1_000_000)?;
            h.lock(player)?;
            h.close(d)?;
            let npc = fluffy(h, d)?;
            h.animate(&npc, SHUDDER)?;
            if h.inventory_remove(player, HOWL_SCROLL)? {
                h.set_interpreter_dialogue(player, d)?;
                let current = h.interpreter_dialogue(player)?.ok_or(Error::Null)?;
                h.set_stage(&current, 8)?;
                let (_, fluffy, wolf) = read(h, d)?;
                let p = h.dialogue_player(d)?;
                submit(h, d, 1, Some(vec![p, fluffy, wolf]), Kind::Howl)?;
            }
        }
        8 => {
            h.player_dialogue(d, &["Come on, let's go tell Pikkupstix."])?;
            h.set_stage(d, 9)?;
        }
        9 => {
            let w = wolf(h, d)?;
            h.npc_clear(&w)?;
            h.player_dialogue(
                d,
                &[
                    "They both vanished! I'm sure Pikkupstix will be able to",
                    "explain this to me.",
                ],
            )?;
            h.set_stage(d, 10)?;
        }
        10 => {
            dialogue_end(h, d)?;
            h.set_quest_stage(player, 60)?;
            let c = cutscene(h, d)?;
            h.cutscene_stop(&c, true)?;
        }
        _ => {}
    }
    Ok(())
}

/// A pulse's `pulse()`: `++counter`, then its step; true when it is done.
pub fn pulse<H: Host>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let d = p.dialogue.clone();
    if p.kind == Kind::Kneel {
        let player = player_of(h, &d)?;
        h.animate(&player, 827)?;
        return Ok(true);
    }
    p.counter = p.counter.wrapping_add(1);
    let counter = p.counter;
    match (p.kind, counter) {
        (Kind::Gigantic, 2) => {
            let player = player_of(h, &d)?;
            let npc = fluffy(h, &d)?;
            h.face(&player, &npc)?;
        }
        (Kind::Gigantic, 5) => {
            h.player_dialogue(&d, &["Gigantic..."])?;
            h.set_stage(&d, 1)?;
            return Ok(true);
        }
        (Kind::Notice, 3) => {
            let npc = fluffy(h, &d)?;
            h.send_chat(&npc, "Mrooowr?")?;
        }
        (Kind::Notice, 6) => {
            h.player_dialogue(&d, &["What is that thing?"])?;
            h.set_stage(&d, 5)?;
            return Ok(true);
        }
        (Kind::Roar, 2) => {
            let npc = fluffy(h, &d)?;
            let base = base_of(h, &d)?;
            h.walk(&npc, transform(base, 41, 51, 1))?;
        }
        (Kind::Roar, 4) => {
            let npc = fluffy(h, &d)?;
            let player = player_of(h, &d)?;
            h.face(&npc, &player)?;
            h.graphics(&npc, GRAPHIC)?;
        }
        (Kind::Roar, 5) => {
            let npc = fluffy(h, &d)?;
            h.send_chat(&npc, "Raaaarw!")?;
        }
        (Kind::Roar, 8) => {
            let player = player_of(h, &d)?;
            let here = h.location(&player)?;
            let (x, y, height) = (here[0] - 4, here[1], 270);
            h.camera(&player, Camera::Position, x, y, height, 1, 100)?;
            h.camera(&player, Camera::Rotation, x + 1, y, height, 1, 100)?;
            h.send_dialogue(&d, &["A chilling, unnatural fear envelops you!"])?;
            h.set_stage(&d, 7)?;
            return Ok(true);
        }
        (Kind::Growl, 1) => {
            let w = wolf(h, &d)?;
            h.send_chat(&w, "Grrrrrrrrrrrrrrrr...")?;
        }
        (Kind::Growl, 2) => {
            let npc = fluffy(h, &d)?;
            h.send_chat(&npc, "Whiiiiiine!")?;
        }
        (Kind::Growl, 4) => {
            h.player_dialogue(&d, &["Get that thing!"])?;
            h.set_stage(&d, 7)?;
            return Ok(true);
        }
        (Kind::Howl, 2) => {
            let w = wolf(h, &d)?;
            h.animate(&w, 8293)?;
            let npc = fluffy(h, &d)?;
            h.projectile_magic(&w, &npc, [1333, 40, 36, 50, 5])?;
            let player = player_of(h, &d)?;
            h.update_level(&player, SUMMONING, -2, 0)?;
        }
        (Kind::Howl, 5) => {
            let npc = fluffy(h, &d)?;
            h.animate(&npc, DEATH)?;
        }
        (Kind::Howl, 12) => {
            let npc = fluffy(h, &d)?;
            h.npc_clear(&npc)?;
            let w = wolf(h, &d)?;
            let player = player_of(h, &d)?;
            h.face(&w, &player)?;
            h.face(&player, &player)?;
            h.player_dialogue(
                &d,
                &[
                    "Well, that certainly seems to have got rid of the giant",
                    "wolpertinger.",
                ],
            )?;
            h.set_stage(&d, 8)?;
            h.set_interpreter_dialogue(&player, &d)?;
            let current = h.interpreter_dialogue(&player)?.ok_or(Error::Null)?;
            h.set_stage(&current, 8)?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
