//! Demon Slayer's content outside its quest class and its kit dialogues
//! (content/region/misthalin/varrock/quest/demonslayer/): `WallyCutscenePlugin`
//! ("Wally cutscene", a copy of region 12852: Gypsy Aris tells how Wally
//! trapped Delrith, and its fade starts the quest), `DemonSlayerCutscene`
//! ("Demon Slayer Cutscene", the same region: the dark wizards summon
//! Delrith, Denath flees, the fight) with its nested `DarkWizardNPC`,
//! `DelrithNPC` (Delrith's death weakens him: 879 becomes 880),
//! `DelrithDialoguePlugin` (8427322, the incantation that banishes him and
//! finishes the quest) and `DenathDialogue` (4662), `GypsyArisDialogue`
//! (882, [`gypsy`]) and `DSCutsceneTrigger` (the stone circle's MapArea,
//! [`trigger_enter`]). The incantation is DemonSlayer's static
//! `getIncantation`/`generateIncantation` ([`get_incantation`]).
//!
//! Differential corpus: `fixtures/demon-slayer-cutscene`
//! (oracle/demon-slayer-cutscene), replayed by
//! `tests/demon_slayer_cutscene.rs`. DSCutsceneTrigger is Kotlin and is
//! transcribed, not compiled there (its four reads are the cutscene's
//! `enter` check); the live scenario walks it.
use crate::world::dragon_slayer::cutscene::{Camera, Loc, View, transform};
use std::sync::{Arc, Mutex};

pub mod gypsy;

pub const CUTSCENE_NAME: &str = "Demon Slayer Cutscene";
pub const WALLY_NAME: &str = "Wally cutscene";
/// `CutscenePlugin(name)`: fade on (both).
pub const FADE: bool = true;
pub const CUTSCENE_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene";
pub const WALLY_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.WallyCutscenePlugin";
pub const GYPSY_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.GypsyArisDialogue";
pub const DELRITH_DIALOGUE_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene$DelrithDialoguePlugin";
pub const DENATH_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene$DenathDialogue";
pub const DARK_WIZARD_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene$DarkWizardNPC";
pub const DELRITH_NPC_CLASS: &str =
    "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene$DelrithNPC";

/// The region both cutscenes copy.
pub const REGION: i32 = 12852;
/// `DELRITH`, `WEAKENED_DELRITH`.
pub const DELRITH: i32 = 879;
pub const WEAKENED_DELRITH: i32 = 880;
/// The wizards of the summoning: the dark wizard (DarkWizardNPC's id),
/// Porazdir, Denath and Wizard 4660, in `start`'s order.
pub const DARK_WIZARD: i32 = 4658;
pub const WIZARDS: [(i32, i32, i32); 4] = [
    (DARK_WIZARD, 29, 43),
    (4659, 29, 40),
    (DENATH, 26, 40),
    (4660, 26, 43),
];
pub const DENATH: i32 = 4662;
pub const GYPSY_ARIS: i32 = 882;
pub const WALLY: i32 = 4664;
/// DelrithDialoguePlugin's id.
pub const INCANTATION_DIALOGUE: i32 = 8427322;
/// `WIZARD_ANIM`, Denath's `ANIMATION`.
pub const WIZARD_ANIM: i32 = 4617;
pub const SUMMON_ANIM: i32 = 4623;
/// The stone table the summoning puts up, and what it becomes.
pub const STONE_TABLE: i32 = 17437;
pub const BROKEN_TABLE: i32 = 17438;
pub const SILVERLIGHT: i32 = 2402;
/// DelrithDialoguePlugin's `WORDS`.
pub const WORDS: [&str; 5] = ["Carlem", "Aber", "Camerinthum", "Purchai", "Gabindo"];
/// The player's attributes.
pub const IN_CUTSCENE: &str = "demon-slayer:cutscene";
pub const INCANTATION: &str = "demon-slayer:incantation";
pub const SAVE_INCANTATION: &str = "/save:demon-slayer:incantation";
/// DSCutsceneTrigger's borders: (3222, 3364) to (3234, 3375).
pub const TRIGGER: [i32; 4] = [3222, 3364, 3234, 3375];
/// Varp 222's values.
pub const VARP: i32 = 222;
pub const SUMMONED: i32 = 14194946;
pub const BANISHED: i32 = 5653570;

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

fn poisoned<T>(_: T) -> Error {
    Error::Binding("fields poisoned".into())
}

/// Which dialogue class a dialogue object is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    Gypsy,
    Delrith,
    Denath,
}
impl Dialogue {
    pub fn class(self) -> &'static str {
        match self {
            Self::Gypsy => GYPSY_CLASS,
            Self::Delrith => DELRITH_DIALOGUE_CLASS,
            Self::Denath => DENATH_CLASS,
        }
    }
    /// `getIds()`.
    pub fn ids(self) -> &'static [i32] {
        match self {
            Self::Gypsy => &[GYPSY_ARIS],
            Self::Delrith => &[INCANTATION_DIALOGUE],
            Self::Denath => &[DENATH],
        }
    }
}

/// The NPC classes the cutscene's `register()` registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NpcClass {
    DarkWizard,
    Delrith,
}
impl NpcClass {
    pub fn class(self) -> &'static str {
        match self {
            Self::DarkWizard => DARK_WIZARD_CLASS,
            Self::Delrith => DELRITH_NPC_CLASS,
        }
    }
    /// `getIds()`.
    pub fn ids(self) -> &'static [i32] {
        match self {
            Self::DarkWizard => &[DARK_WIZARD],
            Self::Delrith => &[WEAKENED_DELRITH, DELRITH],
        }
    }
}

/// The dialogues' own fields (each class reads its own).
pub struct Fields<H: Host + ?Sized> {
    /// GypsyArisDialogue's and DenathDialogue's `cutscene`; the cutscene
    /// DelrithDialoguePlugin's open read from the player's attribute.
    pub cutscene: Option<H::Cutscene>,
    /// GypsyArisDialogue's `quest` was assigned.
    pub quest: bool,
    /// GypsyArisDialogue's `wally`.
    pub wally: Option<H::Node>,
    /// DelrithDialoguePlugin's `counter` and `incantation`.
    pub counter: i32,
    pub incantation: String,
}
impl<H: Host + ?Sized> Default for Fields<H> {
    fn default() -> Self {
        Self {
            cutscene: None,
            quest: false,
            wally: None,
            counter: 0,
            incantation: String::new(),
        }
    }
}
pub type Shared<H> = Arc<Mutex<Fields<H>>>;

/// One argument of a dialogue's open.
pub enum Arg<N, C> {
    Npc(N),
    Cutscene(C),
    Null,
    Other,
}
impl<N: Clone, C: Clone> Clone for Arg<N, C> {
    fn clone(&self) -> Self {
        match self {
            Self::Npc(n) => Self::Npc(n.clone()),
            Self::Cutscene(c) => Self::Cutscene(c.clone()),
            Self::Null => Self::Null,
            Self::Other => Self::Other,
        }
    }
}

/// Who speaks a line: an entity (`sendDialogues(entity, ...)`) or an id.
pub enum Speaker<'a, N> {
    Entity(Option<&'a N>),
    Id(i32),
}

/// A value of `setAttribute`.
pub enum Value<'a, C> {
    Bool(bool),
    Loc(Loc),
    Text(&'a str),
    Cutscene(&'a C),
}

/// The anonymous pulses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PulseKind {
    /// DenathDialogue's `Pulse(1, player)` (the summoning).
    Summoning,
    /// GypsyArisDialogue's `Pulse(5)` (Wally's swing).
    WallySwing,
    /// GypsyArisDialogue's `Pulse(1)` (the vortex of Wally's fight).
    WallyFight,
    /// DelrithDialoguePlugin's `Pulse(10)` (Delrith banished).
    Banish,
}
impl PulseKind {
    /// The class name, the delay and whether the player is its node check.
    pub fn class(self) -> &'static str {
        match self {
            Self::Summoning => {
                "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene$DenathDialogue$1"
            }
            Self::WallySwing => {
                "content.region.misthalin.varrock.quest.demonslayer.GypsyArisDialogue$1"
            }
            Self::WallyFight => {
                "content.region.misthalin.varrock.quest.demonslayer.GypsyArisDialogue$2"
            }
            Self::Banish => {
                "content.region.misthalin.varrock.quest.demonslayer.DemonSlayerCutscene$DelrithDialoguePlugin$1"
            }
        }
    }
    pub fn delay(self) -> i32 {
        match self {
            Self::Summoning | Self::WallyFight => 1,
            Self::WallySwing => 5,
            Self::Banish => 10,
        }
    }
    /// `new Pulse(1, player)`: the player is checked.
    pub fn checks_player(self) -> bool {
        self == Self::Summoning
    }
}

/// A submitted pulse: its kind, its counter and its dialogue.
pub struct Pulse<H: Host + ?Sized> {
    pub kind: PulseKind,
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

/// What the cutscenes, the dialogues and the NPCs need from the world.
/// Getters the original reads as fields are unrecorded; every other call is
/// the original's, one for one.
pub trait Host {
    type Node: Clone + PartialEq;
    type Cutscene: Clone;
    type Dialogue: Clone;
    type Scenery: Clone;

    // ---- fields
    fn cutscene_player(&mut self, c: &Self::Cutscene) -> Result<Option<Self::Node>>;
    fn base(&mut self, c: &Self::Cutscene) -> Result<Option<Loc>>;
    fn npcs(&mut self, c: &Self::Cutscene) -> Result<Vec<Self::Node>>;
    fn npcs_add(&mut self, c: &Self::Cutscene, npc: &Self::Node) -> Result<()>;
    /// `getNPCS().remove(npc)`.
    fn npcs_remove(&mut self, c: &Self::Cutscene, npc: &Self::Node) -> Result<()>;
    fn npcs_clear(&mut self, c: &Self::Cutscene) -> Result<()>;
    /// DemonSlayerCutscene's `delrith` and `stoneTable` fields.
    fn delrith(&mut self, c: &Self::Cutscene) -> Result<Option<Self::Node>>;
    fn set_delrith(&mut self, c: &Self::Cutscene, npc: &Self::Node) -> Result<()>;
    fn stone_table(&mut self, c: &Self::Cutscene) -> Result<Option<Self::Scenery>>;
    fn set_stone_table(&mut self, c: &Self::Cutscene, object: &Self::Scenery) -> Result<()>;
    fn dialogue_player(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    fn fields(&mut self, d: &Self::Dialogue) -> Result<Shared<Self>>;
    fn stage(&mut self, d: &Self::Dialogue) -> Result<i32>;
    fn set_stage(&mut self, d: &Self::Dialogue, stage: i32) -> Result<()>;
    fn dialogue_npc(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    fn set_dialogue_npc(&mut self, d: &Self::Dialogue, npc: Option<&Self::Node>) -> Result<()>;
    fn npc_id(&mut self, npc: &Self::Node) -> Result<i32>;
    /// `entity.getLocation()`.
    fn location(&mut self, entity: &Self::Node) -> Result<Loc>;
    /// Whether a node is a player (`entity instanceof Player`).
    fn is_player(&mut self, entity: &Self::Node) -> Result<bool>;

    // ---- the activity framework
    fn start_base(&mut self, c: &Self::Cutscene, player: &Self::Node, login: bool) -> Result<bool>;
    /// `super.end()` (CutscenePlugin.end).
    fn end_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    /// `super.enter(entity)`, `super.leave(entity, logout)`,
    /// `super.locationUpdate(entity, last)`.
    fn enter_base(&mut self, c: &Self::Cutscene, entity: &Self::Node) -> Result<bool>;
    fn leave_base(&mut self, c: &Self::Cutscene, entity: &Self::Node, logout: bool)
    -> Result<bool>;
    fn location_update_base(&mut self, c: &Self::Cutscene, entity: &Self::Node) -> Result<()>;
    fn cutscene_stop(&mut self, c: &Self::Cutscene, fade: bool) -> Result<()>;
    /// `cutscene.end()` of a cutscene object (its own override).
    fn cutscene_end(&mut self, c: &Self::Cutscene) -> Result<()>;
    fn create_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<i32>;
    fn set_region_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    fn register_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<()>;
    /// `new <Dialogue>().init()`: `DialogueInterpreter.add(id, plugin)`
    /// for each id.
    fn dialogue_add(&mut self, dialogue: Dialogue) -> Result<()>;
    /// `new <NPC class>().newInstance(null)`: the class registered for its
    /// ids.
    fn npc_class_add(&mut self, class: NpcClass) -> Result<()>;
    /// `player.getDialogueInterpreter().open(id, args...)`.
    fn interpreter_open(
        &mut self,
        player: &Self::Node,
        id: i32,
        args: &[Arg<Self::Node, Self::Cutscene>],
    ) -> Result<bool>;
    /// `Repository.findNPC(id)`.
    fn find_npc(&mut self, id: i32) -> Result<Option<Self::Node>>;
    fn activity_start(&mut self, player: &Self::Node, name: &str, login: bool) -> Result<bool>;
    /// `nextInt(bound)` of `Collections.shuffle(List)`'s generator.
    fn shuffle_int(&mut self, bound: i32) -> Result<i32>;

    // ---- players and NPCs
    fn lock(&mut self, entity: &Self::Node) -> Result<()>;
    fn unlock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getLocks().lockMovement(ticks)`.
    fn lock_movement(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    fn face(&mut self, entity: &Self::Node, target: Option<&Self::Node>) -> Result<()>;
    fn face_location(&mut self, entity: &Self::Node, location: Option<Loc>) -> Result<()>;
    /// `setDirection(Direction.<name>)`.
    fn set_direction(&mut self, entity: &Self::Node, direction: &'static str) -> Result<()>;
    fn animate(&mut self, entity: &Self::Node, id: i32) -> Result<()>;
    fn send_chat(&mut self, entity: &Self::Node, text: &str) -> Result<()>;
    fn npc_create(&mut self, id: i32, location: Loc) -> Result<Self::Node>;
    fn npc_init(&mut self, npc: &Self::Node) -> Result<()>;
    fn set_walks(&mut self, npc: &Self::Node, walks: bool) -> Result<()>;
    fn transform(&mut self, npc: &Self::Node, id: i32) -> Result<()>;
    fn re_transform(&mut self, npc: &Self::Node) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: &Self::Node) -> Result<()>;
    /// `npc.moveStep()`.
    fn move_step(&mut self, npc: &Self::Node) -> Result<()>;
    /// `getWalkingQueue().reset()`.
    fn walk_reset(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, entity: &Self::Node, location: Option<Loc>) -> Result<()>;
    /// `player.setLocation(location)`.
    fn set_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `Pathfinder.find(entity, location).walk(entity)`.
    fn path_walk(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `PacketRepository.send(CameraViewPacket, context)`.
    fn camera(&mut self, player: &Self::Node, view: View) -> Result<()>;
    /// `PacketRepository.send(MinimapState, context)`.
    fn minimap_state(&mut self, player: &Self::Node, state: i32) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(id, location))`.
    fn scenery_add(&mut self, id: i32, location: Loc) -> Result<Self::Scenery>;
    /// `SceneryBuilder.replace(object, object.transform(id))`.
    fn scenery_replace(&mut self, object: &Self::Scenery, id: i32) -> Result<()>;
    fn open_overlay(&mut self, player: &Self::Node, id: i32) -> Result<()>;
    fn close_overlay(&mut self, player: &Self::Node) -> Result<()>;
    /// `getInterfaceManager().close()`.
    fn interface_close(&mut self, player: &Self::Node) -> Result<()>;
    fn restore_tabs(&mut self, player: &Self::Node) -> Result<()>;
    /// `getProperties().getCombatPulse().attack(victim)`.
    fn attack(&mut self, attacker: &Self::Node, victim: &Self::Node) -> Result<()>;
    /// `getSkills().setLevel(Skills.MAGIC, level)`.
    fn set_magic_level(&mut self, npc: &Self::Node, level: i32) -> Result<()>;
    fn set_respawn(&mut self, npc: &Self::Node, respawn: bool) -> Result<()>;
    fn set_respawn_tick(&mut self, npc: &Self::Node, tick: i32) -> Result<()>;
    /// `getProperties().setAutocastSpell(SpellBook.MODERN.getSpell(4))`
    /// then `getCombatPulse().setStyle(CombatStyle.MAGIC)`.
    fn autocast_wind_strike(&mut self, npc: &Self::Node) -> Result<()>;
    /// `super.init()`, `super.tick()`, `super.finalizeDeath(killer)` of
    /// AbstractNPC.
    fn super_init(&mut self, npc: &Self::Node) -> Result<()>;
    fn super_tick(&mut self, npc: &Self::Node) -> Result<()>;
    fn super_finalize_death(&mut self, npc: &Self::Node, killer: Option<&Self::Node>)
    -> Result<()>;

    // ---- attributes
    fn attribute_bool(&mut self, entity: &Self::Node, key: &str, default: bool) -> Result<bool>;
    /// `getAttribute(key, default)` of a String.
    fn attribute_text(&mut self, player: &Self::Node, key: &str, default: &str) -> Result<String>;
    /// `getAttribute("cutscene", null)`.
    fn attribute_cutscene(&mut self, player: &Self::Node) -> Result<Option<Self::Cutscene>>;
    fn set_attribute(
        &mut self,
        entity: &Self::Node,
        key: &str,
        value: Value<'_, Self::Cutscene>,
    ) -> Result<()>;
    fn remove_attribute(&mut self, entity: &Self::Node, key: &str) -> Result<()>;

    // ---- the quest and the containers
    /// `getQuestRepository().getQuest(Quests.DEMON_SLAYER) != null` (a map
    /// read).
    fn has_quest(&mut self, player: &Self::Node) -> Result<bool>;
    /// The quest's `getStage(player)` (a missing quest: [`Error::Null`]).
    fn quest_stage(&mut self, player: &Self::Node) -> Result<i32>;
    fn quest_start(&mut self, player: &Self::Node) -> Result<()>;
    fn quest_finish(&mut self, player: &Self::Node) -> Result<()>;
    /// ContentAPI `setVarp(player, id, value, save)`.
    fn set_varp(&mut self, player: &Self::Node, id: i32, value: i32, save: bool) -> Result<()>;
    /// `getInventory().containsItem(item)` and `getEquipment()...`.
    fn inventory_contains(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;
    fn equipment_contains(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `getInventory().remove(item)`.
    fn inventory_remove(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;

    // ---- the dialogue interpreter
    fn send_dialogues(
        &mut self,
        d: &Self::Dialogue,
        speaker: Speaker<'_, Self::Node>,
        expression: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()>;
    fn send_options(&mut self, d: &Self::Dialogue, title: &str, options: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogue(messages)`.
    fn send_dialogue(&mut self, d: &Self::Dialogue, lines: &[&str]) -> Result<()>;
    fn send_plain_message(&mut self, d: &Self::Dialogue, hide: bool, lines: &[&str]) -> Result<()>;
    /// `DialoguePlugin.close()`.
    fn close(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end's body).
    fn interpreter_close(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self>) -> Result<()>;
}

/// `Location.getDistance(other)`: the Euclidean distance.
pub fn distance(a: Loc, b: Loc) -> f64 {
    let dx = f64::from(a[0] - b[0]);
    let dy = f64::from(a[1] - b[1]);
    (dx * dx + dy * dy).sqrt()
}

// ------------------------------------------------------------ the incantation

/// DemonSlayer's private `generateIncantation()`: the five words shuffled
/// (`Collections.shuffle`), joined by `"... "`.
pub fn shuffled<H: Host + ?Sized>(h: &mut H) -> Result<String> {
    let mut words = crate::world::content::varrock::demon_slayer::INCANTATIONS.to_vec();
    for i in (2..=words.len()).rev() {
        let other = h.shuffle_int(i as i32)? as usize;
        if other >= words.len() {
            return Err(Error::Index);
        }
        words.swap(i - 1, other);
    }
    Ok(words.join("... "))
}
/// `DemonSlayer.generateIncantation(player)`: the saved incantation or a
/// new one (shuffled either way: the default is evaluated first), saved.
pub fn generate_incantation<H: Host + ?Sized>(h: &mut H, player: &H::Node) -> Result<String> {
    let fresh = shuffled(h)?;
    let incantation = h.attribute_text(player, INCANTATION, &fresh)?;
    h.set_attribute(player, SAVE_INCANTATION, Value::Text(&incantation))?;
    Ok(incantation)
}
/// `DemonSlayer.getIncantation(player)`.
pub fn get_incantation<H: Host + ?Sized>(h: &mut H, player: &H::Node) -> Result<String> {
    let generated = generate_incantation(h, player)?;
    h.attribute_text(player, INCANTATION, &generated)
}

// ------------------------------------------------------------ WallyCutscenePlugin

/// `getSpawnLocation()`.
pub fn wally_spawn_location() -> Option<Loc> {
    Some([3203, 3423, 0])
}
/// `getStartLocation()`: `base.transform(26, 38, 0)`.
pub fn wally_start_location<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<Loc> {
    let base = h.base(c)?.ok_or(Error::Null)?;
    Ok(transform(base, 26, 38, 0))
}
/// `configure()` (both cutscenes').
pub fn configure<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<i32> {
    let id = h.create_region(c, REGION)?;
    h.set_region_base(c)?;
    h.register_region(c, id)?;
    Ok(id)
}
/// WallyCutscenePlugin's `open()`: the player locked, the camera, then
/// Gypsy Aris's dialogue with the cutscene.
pub fn wally_open<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.lock(&player)?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Position, x + 2, y + 3, 305, 1, 35),
    )?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Rotation, x + 10, y + 12, 305, 1, 35),
    )?;
    open_gypsy(h, &player, c)
}
fn open_gypsy<H: Host + ?Sized>(h: &mut H, player: &H::Node, c: &H::Cutscene) -> Result<()> {
    let gypsy = h.find_npc(GYPSY_ARIS)?;
    let args = [gypsy.map_or(Arg::Null, Arg::Npc), Arg::Cutscene(c.clone())];
    h.interpreter_open(player, GYPSY_ARIS, &args)?;
    Ok(())
}
/// WallyCutscenePlugin's `end()`: the player unlocked (not super's).
pub fn wally_end<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.unlock(&player)
}
/// WallyCutscenePlugin's `fade()`: the quest started, then Gypsy Aris's
/// dialogue again.
pub fn wally_fade<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.quest_start(&player)?;
    open_gypsy(h, &player, c)
}

// ------------------------------------------------------------ DemonSlayerCutscene

/// `getStartLocation()`: `base.transform(29, 47, 0)`.
pub fn start_location<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<Loc> {
    let base = h.base(c)?.ok_or(Error::Null)?;
    Ok(transform(base, 29, 47, 0))
}
/// `getSpawnLocation()`: null.
pub fn spawn_location() -> Option<Loc> {
    None
}
/// `register()`: the two NPC classes and the two dialogues (a failure is
/// printed and ends the registrations: [`Host`]'s caller logs it).
pub fn register<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.npc_class_add(NpcClass::DarkWizard)?;
    h.npc_class_add(NpcClass::Delrith)?;
    h.dialogue_add(Dialogue::Delrith)?;
    h.dialogue_add(Dialogue::Denath)
}
/// `start(player, login, args)`: the four wizards made, each initialised,
/// faced to the circle's centre and listed; the player locked; then
/// `super.start`.
pub fn start<H: Host + ?Sized>(
    h: &mut H,
    c: &H::Cutscene,
    player: &H::Node,
    login: bool,
) -> Result<bool> {
    let mut made = Vec::new();
    for (id, dx, dy) in WIZARDS {
        let base = h.base(c)?.ok_or(Error::Null)?;
        made.push(h.npc_create(id, transform(base, dx, dy, 0))?);
    }
    for n in &made {
        h.npc_init(n)?;
        let base = h.base(c)?.ok_or(Error::Null)?;
        h.face_location(n, Some(transform(base, 27, 42, 0)))?;
        h.npcs_add(c, n)?;
    }
    h.lock(player)?;
    h.start_base(c, player, login)
}
/// `open()`: the return locations, the wizards' animation, the camera, the
/// player locked, then Denath's dialogue with the fourth wizard and the
/// cutscene.
pub fn open<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.set_attribute(
        &player,
        "cutscene:original-loc",
        Value::Loc([3221, 3373, 0]),
    )?;
    h.set_attribute(&player, "real-end", Value::Loc([3221, 3373, 0]))?;
    for n in h.npcs(c)? {
        h.animate(&n, WIZARD_ANIM)?;
    }
    let [x, y, _] = h.location(&player)?;
    h.camera(&player, View::new(Camera::Position, x, y, 450, 1, 100))?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Rotation, x - 15, y - 55, 450, 1, 100),
    )?;
    h.lock(&player)?;
    let npcs = h.npcs(c)?;
    let fourth = npcs.get(3).ok_or(Error::Index)?.clone();
    h.interpreter_open(
        &player,
        DENATH,
        &[Arg::Npc(fourth), Arg::Cutscene(c.clone())],
    )?;
    Ok(())
}
/// `end()`: `super.end()`, then the player unlocked.
pub fn end<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    h.end_base(c)?;
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    h.unlock(&player)
}
/// `enter(entity)`.
pub fn enter<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene, entity: &H::Node) -> Result<bool> {
    if !h.is_player(entity)? {
        return Ok(true);
    }
    // `in` is read before the stage; Silverlight worn is looked for first.
    let inside = h.attribute_bool(entity, IN_CUTSCENE, false)?;
    if h.quest_stage(entity)? == 30
        && !inside
        && (h.equipment_contains(entity, SILVERLIGHT)?
            || h.inventory_contains(entity, SILVERLIGHT, 1)?)
    {
        h.activity_start(entity, CUTSCENE_NAME, false)?;
        h.set_attribute(entity, IN_CUTSCENE, Value::Bool(true))?;
    }
    h.enter_base(c, entity)
}
/// `locationUpdate(entity, last)`: a player in the cutscene more than 8
/// tiles from the circle's centre stops it.
pub fn location_update<H: Host + ?Sized>(
    h: &mut H,
    c: &H::Cutscene,
    entity: &H::Node,
) -> Result<()> {
    if !h.is_player(entity)? {
        return h.location_update_base(c, entity);
    }
    if let Some(base) = h.base(c)?
        && h.attribute_bool(entity, IN_CUTSCENE, false)?
        && distance(h.location(entity)?, transform(base, 27, 42, 0)) > 8.0
    {
        h.cutscene_stop(c, true)?;
    }
    h.location_update_base(c, entity)
}
/// `leave(entity, logout)`: more than 13 tiles from the centre clears the
/// player's cutscene flag.
pub fn leave<H: Host + ?Sized>(
    h: &mut H,
    c: &H::Cutscene,
    entity: &H::Node,
    logout: bool,
) -> Result<bool> {
    if !h.is_player(entity)? {
        return Ok(true);
    }
    if h.attribute_bool(entity, IN_CUTSCENE, false)?
        && let Some(base) = h.base(c)?
        && distance(h.location(entity)?, transform(base, 27, 42, 0)) > 13.0
    {
        h.remove_attribute(entity, IN_CUTSCENE)?;
    }
    h.leave_base(c, entity, logout)
}

// ------------------------------------------------------------ DSCutsceneTrigger

/// DSCutsceneTrigger's `areaEnter(entity)` (Kotlin, transcribed): the
/// cutscene's check, but Silverlight carried is looked for first and both
/// reads come before the stage's.
pub fn trigger_enter<H: Host + ?Sized>(h: &mut H, entity: &H::Node) -> Result<()> {
    if !h.is_player(entity)? {
        return Ok(());
    }
    let inside = h.attribute_bool(entity, IN_CUTSCENE, false)?;
    let silverlight = h.inventory_contains(entity, SILVERLIGHT, 1)?
        || h.equipment_contains(entity, SILVERLIGHT)?;
    if h.quest_stage(entity)? == 30 && !inside && silverlight {
        h.activity_start(entity, CUTSCENE_NAME, false)?;
        h.set_attribute(entity, IN_CUTSCENE, Value::Bool(true))?;
    }
    Ok(())
}
/// Whether a tile is inside DSCutsceneTrigger's borders (ZoneBorders:
/// inclusive, any plane).
pub fn in_trigger(at: Loc) -> bool {
    let [x1, y1, x2, y2] = TRIGGER;
    (x1..=x2).contains(&at[0]) && (y1..=y2).contains(&at[1])
}

// ------------------------------------------------------------ the NPCs

/// DarkWizardNPC's `init()`.
pub fn dark_wizard_init<H: Host + ?Sized>(h: &mut H, npc: &H::Node) -> Result<()> {
    h.super_init(npc)?;
    h.set_magic_level(npc, 11)?;
    h.set_respawn(npc, false)
}
/// DarkWizardNPC's `tick()`.
pub fn dark_wizard_tick<H: Host + ?Sized>(h: &mut H, npc: &H::Node) -> Result<()> {
    h.super_tick(npc)?;
    h.autocast_wind_strike(npc)
}
/// DelrithNPC's `finalizeDeath(killer)`: Delrith (879) is weakened in place
/// (no drop, no respawn, the walking queue reset, movement locked for 10
/// ticks, 880, no teleport, locked); the weakened Delrith dies as an NPC.
pub fn delrith_finalize_death<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::Node,
    killer: Option<&H::Node>,
) -> Result<()> {
    if h.npc_id(npc)? != DELRITH {
        return h.super_finalize_death(npc, killer);
    }
    h.set_attribute(npc, "disable:drop", Value::Bool(true))?;
    h.super_finalize_death(npc, killer)?;
    h.set_respawn_tick(npc, -1)?;
    h.walk_reset(npc)?;
    h.lock_movement(npc, 10)?;
    h.transform(npc, WEAKENED_DELRITH)?;
    h.teleport(npc, None)?;
    h.lock(npc)
}

// ------------------------------------------------------------ the dialogues' helpers

pub(crate) struct Ctx<H: Host + ?Sized> {
    pub d: H::Dialogue,
    pub fields: Shared<H>,
    pub kind: Dialogue,
}
impl<H: Host + ?Sized> Ctx<H> {
    pub fn new(h: &mut H, d: &H::Dialogue, kind: Dialogue) -> Result<Self> {
        Ok(Self {
            d: d.clone(),
            fields: h.fields(d)?,
            kind,
        })
    }
    pub fn player(&self, h: &mut H) -> Result<H::Node> {
        h.dialogue_player(&self.d)?.ok_or(Error::Null)
    }
    pub fn npc(&self, h: &mut H) -> Result<Option<H::Node>> {
        h.dialogue_npc(&self.d)
    }
    pub fn cutscene(&self) -> Result<Option<H::Cutscene>> {
        Ok(self.fields.lock().map_err(poisoned)?.cutscene.clone())
    }
    pub fn set_cutscene(&self, c: Option<H::Cutscene>) -> Result<()> {
        self.fields.lock().map_err(poisoned)?.cutscene = c;
        Ok(())
    }
    pub fn stage(&self, h: &mut H) -> Result<i32> {
        h.stage(&self.d)
    }
    pub fn to(&self, h: &mut H, stage: i32) -> Result<()> {
        h.set_stage(&self.d, stage)
    }
    /// DialoguePlugin's `npc(messages...)`: FRIENDLY (OLD_NORMAL for an
    /// id above 8591, the NPC's or, for a null `npc`, `getIds()[0]`'s, who
    /// then speaks).
    pub fn npc_says(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        let old = |id: i32| if id > 8591 { "OLD_NORMAL" } else { "FRIENDLY" };
        match self.npc(h)? {
            Some(n) => {
                let id = h.npc_id(&n)?;
                h.send_dialogues(&self.d, Speaker::Entity(Some(&n)), Some(old(id)), lines)
            }
            None => {
                let first = self.kind.ids()[0];
                h.send_dialogues(&self.d, Speaker::Id(first), Some(old(first)), lines)
            }
        }
    }
    /// DialoguePlugin's `player(messages...)`.
    pub fn say(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        let p = self.player(h)?;
        h.send_dialogues(&self.d, Speaker::Entity(Some(&p)), None, lines)
    }
    /// DialoguePlugin's `options(options...)`.
    pub fn options(&self, h: &mut H, options: &[&str]) -> Result<()> {
        h.send_options(&self.d, "Select an Option", options)
    }
    /// DialoguePlugin's `end()`.
    pub fn end(&self, h: &mut H) -> Result<()> {
        h.interpreter_close(&self.d)
    }
}

/// `npc = (NPC) args[0]`.
fn npc_arg<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<()> {
    match args.first() {
        None => Err(Error::Index),
        Some(Arg::Npc(n)) => h.set_dialogue_npc(d, Some(n)),
        Some(Arg::Null) => h.set_dialogue_npc(d, None),
        Some(Arg::Cutscene(_) | Arg::Other) => Err(Error::ClassCast),
    }
}
/// `(CutscenePlugin) args[i]` (an `(DemonSlayerCutscene)` cast alike).
fn cutscene_arg<H: Host + ?Sized>(
    args: &[Arg<H::Node, H::Cutscene>],
    i: usize,
) -> Result<Option<H::Cutscene>> {
    match args.get(i) {
        None => Err(Error::Index),
        Some(Arg::Cutscene(c)) => Ok(Some(c.clone())),
        Some(Arg::Null) => Ok(None),
        Some(Arg::Npc(_) | Arg::Other) => Err(Error::ClassCast),
    }
}

// ------------------------------------------------------------ DenathDialogue

/// DenathDialogue's `open(args)`.
pub fn denath_open<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<bool> {
    let ctx = Ctx::new(h, d, Dialogue::Denath)?;
    npc_arg(h, d, args)?;
    let c = cutscene_arg::<H>(args, 1)?;
    ctx.set_cutscene(c)?;
    ctx.npc_says(
        h,
        &[
            "Arise, O mighty Delrith! Bring destruction to this soft,",
            "weak city!",
        ],
    )?;
    ctx.to(h, 0)?;
    Ok(true)
}
/// DenathDialogue's `handle(interfaceId, buttonId)`.
pub fn denath_handle<H: Host + ?Sized>(h: &mut H, d: &H::Dialogue) -> Result<bool> {
    let ctx = Ctx::new(h, d, Dialogue::Denath)?;
    let c = || ctx.cutscene()?.ok_or(Error::Null);
    match ctx.stage(h)? {
        0 => {
            let c = c()?;
            let first = h.npcs(&c)?.first().cloned().ok_or(Error::Index)?;
            h.send_dialogues(d, Speaker::Entity(Some(&first)), None, &["Arise, Delrith!"])?;
            for n in h.npcs(&c)? {
                h.send_chat(&n, "Arise, Delrith!")?;
            }
            ctx.to(h, 1)?;
        }
        1 => {
            let c = c()?;
            let p = ctx.player(h)?;
            let base = |h: &mut H| h.base(&c)?.ok_or(Error::Null);
            let at = transform(base(h)?, 28, 35, 0);
            h.teleport(&p, Some(at))?;
            let at = transform(base(h)?, 27, 41, 0);
            let table = h.scenery_add(STONE_TABLE, at)?;
            h.set_stone_table(&c, &table)?;
            let [x, y, _] = h.location(&p)?;
            h.camera(&p, View::new(Camera::Position, x - 1, y + 2, 380, 1, 98))?;
            let [x, y, _] = h.location(&p)?;
            h.camera(&p, View::new(Camera::Rotation, x + 19, y - 55, 380, 1, 98))?;
            h.send_plain_message(d, true, &["The wizards cast an evil spell..."])?;
            h.submit(Pulse {
                kind: PulseKind::Summoning,
                counter: 0,
                dialogue: d.clone(),
            })?;
        }
        2 => {
            let c = c()?;
            let first = h.npcs(&c)?.first().cloned().ok_or(Error::Index)?;
            h.send_dialogues(d, Speaker::Entity(Some(&first)), None, &["Who's that?"])?;
            let p = ctx.player(h)?;
            for n in h.npcs(&c)? {
                h.animate(&n, -1)?;
                h.face(&n, Some(&p))?;
            }
            ctx.to(h, 3)?;
        }
        3 => {
            let c = c()?;
            let third = h.npcs(&c)?.get(2).cloned().ok_or(Error::Index)?;
            h.set_dialogue_npc(d, Some(&third))?;
            ctx.npc_says(h, &["Noo! Not Silverlight! Delrith is not ready yet!"])?;
            ctx.to(h, 4)?;
        }
        4 => {
            ctx.npc_says(h, &["I've got to get out of here..."])?;
            let npc = ctx.npc(h)?.ok_or(Error::Null)?;
            h.face_location(&npc, None)?;
            h.face(&npc, None)?;
            let c = c()?;
            let base = h.base(&c)?.ok_or(Error::Null)?;
            h.path_walk(&npc, transform(base, 18, 40, 0))?;
            ctx.to(h, 5)?;
        }
        5 => denath_release(h, &ctx)?,
        _ => {}
    }
    Ok(true)
}
/// Stage 5: Denath gone, the cutscene's interface undone and the fight
/// begun (three dark wizards, the first attacking).
fn denath_release<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<()> {
    let c = ctx.cutscene()?.ok_or(Error::Null)?;
    let p = ctx.player(h)?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    h.teleport(&p, Some(transform(base, 24, 42, 0)))?;
    let npc = ctx.npc(h)?.ok_or(Error::Null)?;
    h.npc_clear(&npc)?;
    h.npcs_remove(&c, &npc)?;
    ctx.end(h)?;
    let delrith = h.delrith(&c)?.ok_or(Error::Null)?;
    h.move_step(&delrith)?;
    h.set_walks(&delrith, true)?;
    h.unlock(&p)?;
    h.restore_tabs(&p)?;
    h.interface_close(&p)?;
    h.minimap_state(&p, 0)?;
    let [x, y, _] = h.location(&p)?;
    h.camera(&p, View::new(Camera::Reset, x, y, 390, 1, 100))?;
    for n in h.npcs(&c)? {
        h.npc_clear(&n)?;
    }
    h.npcs_clear(&c)?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    for (dx, dy) in [(29, 40), (26, 40), (26, 43)] {
        let n = h.npc_create(DARK_WIZARD, transform(base, dx, dy, 0))?;
        h.npcs_add(&c, &n)?;
    }
    for n in h.npcs(&c)? {
        h.npc_init(&n)?;
        h.set_walks(&n, true)?;
        h.unlock(&n)?;
    }
    h.camera(&p, View::new(Camera::Reset, 0, 0, 0, 0, 0))?;
    let first = h.npcs(&c)?.first().cloned().ok_or(Error::Index)?;
    h.attack(&first, &p)?;
    h.set_attribute(&p, "cutscene", Value::Cutscene(&c))
}

// ------------------------------------------------------------ DelrithDialoguePlugin

/// DelrithDialoguePlugin's `open(args)`.
pub fn delrith_open<H: Host + ?Sized>(h: &mut H, d: &H::Dialogue) -> Result<bool> {
    let ctx = Ctx::new(h, d, Dialogue::Delrith)?;
    let p = ctx.player(h)?;
    let c = h.attribute_cutscene(&p)?;
    ctx.set_cutscene(c)?;
    ctx.say(h, &["Now what was that incantation again?"])?;
    ctx.to(h, 0)?;
    Ok(true)
}
/// DelrithDialoguePlugin's `handle(interfaceId, buttonId)`.
pub fn delrith_handle<H: Host + ?Sized>(h: &mut H, d: &H::Dialogue, button: i32) -> Result<bool> {
    let ctx = Ctx::new(h, d, Dialogue::Delrith)?;
    match ctx.stage(h)? {
        0 => {
            h.send_options(d, "Select a word", &WORDS)?;
            ctx.to(h, 1)?;
        }
        1 => {
            let word = usize::try_from(button - 1)
                .ok()
                .and_then(|i| WORDS.get(i))
                .ok_or(Error::Index)?;
            let counter = ctx.fields.lock().map_err(poisoned)?.counter;
            let text = format!("{word}{}", if counter != 4 { "..." } else { "!" });
            {
                let mut f = ctx.fields.lock().map_err(poisoned)?;
                if text.contains('!') {
                    let bare = text.replace('!', "");
                    f.incantation.push_str(&bare);
                } else {
                    f.incantation.push_str(&format!("{text} "));
                }
            }
            let p = ctx.player(h)?;
            h.send_chat(&p, &text)?;
            ctx.say(h, &[&text])?;
            if counter == 4 {
                let given = ctx.fields.lock().map_err(poisoned)?.incantation.clone();
                let wanted = get_incantation(h, &p)?;
                let right = given == wanted.trim();
                ctx.to(h, if right { 4 } else { 2 })?;
            } else {
                ctx.to(h, 0)?;
            }
            ctx.fields.lock().map_err(poisoned)?.counter += 1;
        }
        2 => {
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            let delrith = h.delrith(&c)?.ok_or(Error::Null)?;
            h.re_transform(&delrith)?;
            h.animate(&delrith, 4620)?;
            h.unlock(&delrith)?;
            h.send_dialogue(
                d,
                &["The vortex collapses. That was the wrong incantation."],
            )?;
            ctx.to(h, 3)?;
        }
        3 => ctx.end(h)?,
        4 => {
            h.send_plain_message(d, true, &["Delrith is sucked into the vortex..."])?;
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            let delrith = h.delrith(&c)?.ok_or(Error::Null)?;
            h.animate(&delrith, 4624)?;
            let p = ctx.player(h)?;
            h.lock(&p)?;
            h.submit(Pulse {
                kind: PulseKind::Banish,
                counter: 0,
                dialogue: d.clone(),
            })?;
        }
        _ => {}
    }
    Ok(true)
}

// ------------------------------------------------------------ the pulses

/// A submitted pulse's `pulse()`.
pub fn pulse<H: Host + ?Sized>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    match p.kind {
        PulseKind::Summoning => summoning(h, p),
        PulseKind::WallySwing => {
            let ctx = Ctx::new(h, &p.dialogue, Dialogue::Gypsy)?;
            let wally = ctx.fields.lock().map_err(poisoned)?.wally.clone();
            h.animate(&wally.ok_or(Error::Null)?, 4603)?;
            Ok(true)
        }
        PulseKind::WallyFight => gypsy::wally_fight(h, p),
        PulseKind::Banish => {
            let d = p.dialogue.clone();
            let ctx = Ctx::new(h, &d, Dialogue::Delrith)?;
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            let delrith = h.delrith(&c)?.ok_or(Error::Null)?;
            h.npc_clear(&delrith)?;
            h.send_dialogue(&d, &["...back into the dark dimension from which he came."])?;
            let player = ctx.player(h)?;
            h.unlock(&player)?;
            h.cutscene_end(&c)?;
            let delrith = h.delrith(&c)?.ok_or(Error::Null)?;
            h.npc_clear(&delrith)?;
            h.set_varp(&player, VARP, BANISHED, true)?;
            h.quest_finish(&player)?;
            ctx.end(h)?;
            Ok(true)
        }
    }
}
/// DenathDialogue's `Pulse(1, player)`: at its sixth run Delrith rises.
fn summoning<H: Host + ?Sized>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let counter = p.counter;
    p.counter += 1;
    if counter != 5 {
        return Ok(false);
    }
    let d = p.dialogue.clone();
    let ctx = Ctx::new(h, &d, Dialogue::Denath)?;
    let c = ctx.cutscene()?.ok_or(Error::Null)?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    let delrith = h.npc_create(DELRITH, transform(base, 27, 40, 0))?;
    h.set_delrith(&c, &delrith)?;
    h.npc_init(&delrith)?;
    h.animate(&delrith, SUMMON_ANIM)?;
    let player = ctx.player(h)?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    h.teleport(&player, Some(transform(base, 26, 48, 0)))?;
    let base = h.base(&c)?.ok_or(Error::Null)?;
    h.set_location(&player, transform(base, 26, 48, 0))?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Position, x - 1, y - 3, 390, 1, 100),
    )?;
    let [x, y, _] = h.location(&player)?;
    h.camera(
        &player,
        View::new(Camera::Rotation, x + 30, y - 55, 390, 1, 100),
    )?;
    h.set_varp(&player, VARP, SUMMONED, true)?;
    let table = h.stone_table(&c)?.ok_or(Error::Null)?;
    h.scenery_replace(&table, BROKEN_TABLE)?;
    ctx.npc_says(
        h,
        &[
            "Ha ha ha! At last you are free, my demonic brother!",
            "Rest now, and then have your revenge on this pitiful",
            "city!",
        ],
    )?;
    ctx.to(h, 2)?;
    Ok(true)
}
