//! Goblin Diplomacy's content outside its quest class and Grubfoot's
//! dialogue: `GDiplomacyCutscene` ("Goblin Diplomacy Cutscene", a copy of
//! region 11830: Grubfoot tries on the armour for the generals), the Goblin
//! Diplomacy branches of its nested `GoblinGeneralDialogue` (Generals
//! Wartface, 4494, and Bentnoze, 4493: the arguments, the options, the
//! quest's start, the cutscene's script and the generals' verdicts),
//! `GoblinDiplomacyPlugin` (the crates' goblin armour, the armour too small
//! to wear), its `GoblinMailPlugin` (dyeing the armour, mixing dyes) and
//! `GrubFoot`.
//!
//! The dialogue's Lost Tribe branch and its Goblin Diplomacy complete branch
//! are the content port's (`content::goblinvillage::goblin_general_dialogue`,
//! corpus `goblin-general-dialogue`): that port runs `open`'s common start
//! (GrubFoot's varp, the random argument, the other general, the quests)
//! and refuses the branches this module ports; the live binding then runs
//! [`open_default`] and [`handle_default`] with what the start read.
//!
//! Differential corpus: `fixtures/goblin-diplomacy` (oracle/goblin-diplomacy),
//! replayed by `tests/goblin_diplomacy.rs`.
use crate::world::dragon_slayer::cutscene::{Camera, Loc, View, transform};
use std::sync::{Arc, Mutex};

pub const CUTSCENE_NAME: &str = "Goblin Diplomacy Cutscene";
/// `CutscenePlugin(name)`: fade on.
pub const FADE: bool = true;
pub const CUTSCENE_CLASS: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene";
pub const DIALOGUE_CLASS: &str = "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene$GoblinGeneralDialogue";
pub const PLUGIN_CLASS: &str =
    "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacyPlugin";
pub const MAIL_CLASS: &str = "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GoblinDiplomacyPlugin$GoblinMailPlugin";
pub const PULSE_CLASS: &str = "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GDiplomacyCutscene$GoblinGeneralDialogue$1";

pub const WARTFACE: i32 = 4494;
pub const BENTNOZE: i32 = 4493;
/// The region the cutscene copies.
pub const REGION: i32 = 11830;
/// `GOBLIN_MAIL`.
pub const GOBLIN_MAIL: i32 = 288;
/// The crates GoblinDiplomacyPlugin searches.
pub const CRATES: [i32; 4] = [16557, 16561, 16560, 16559];
/// GoblinMailPlugin's constructor ids (the dyes) and `GrubFoot.forConfig`'s varp.
pub const DYES: [i32; 9] = [1763, 1769, 1765, 1771, 1767, 1773, 4622, 11808, 6955];
pub const VARP: i32 = 62;
/// `DIALOGUES.length`.
pub const DIALOGUES: i32 = 4;
/// `UseWithHandler.ITEM_TYPE`.
pub const ITEM_TYPE: i32 = 0;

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

/// `GrubFoot`: Grubfoot's forms by armour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrubFoot {
    Normal,
    Orange,
    Blue,
    Brown,
}
impl GrubFoot {
    pub const VALUES: [GrubFoot; 4] = [Self::Normal, Self::Orange, Self::Blue, Self::Brown];
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::Orange => "ORANGE",
            Self::Blue => "BLUE",
            Self::Brown => "BROWN",
        }
    }
    /// `name().toLowerCase()`.
    pub fn lower(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Orange => "orange",
            Self::Blue => "blue",
            Self::Brown => "brown",
        }
    }
    pub fn id(self) -> i32 {
        match self {
            Self::Normal => 4495,
            Self::Orange => 4497,
            Self::Blue => 4498,
            Self::Brown => 4496,
        }
    }
    pub fn value(self) -> i32 {
        match self {
            Self::Normal => 1,
            Self::Orange => 4,
            Self::Blue => 5,
            Self::Brown => 6,
        }
    }
    pub fn mail(self) -> i32 {
        match self {
            Self::Normal | Self::Brown => 288,
            Self::Orange => 286,
            Self::Blue => 287,
        }
    }
    /// `forConfig`'s table walk over varp 62's value: the next form after
    /// the one whose value it is (Brown stays Brown), else Normal.
    pub fn for_value(config: i32) -> Self {
        for (i, foot) in Self::VALUES.iter().enumerate() {
            if foot.value() == config {
                return *Self::VALUES.get(i + 1).unwrap_or(&Self::Brown);
            }
        }
        Self::Normal
    }
    pub fn by_name(name: &str) -> Option<Self> {
        Self::VALUES.iter().copied().find(|f| f.name() == name)
    }
}

/// `GrubFoot.forConfig(player)`: `getVarp(player, 62)`, then the walk.
pub fn for_config<H: Host + ?Sized>(h: &mut H, player: &H::Node) -> Result<GrubFoot> {
    Ok(GrubFoot::for_value(h.get_varp(player, VARP)?))
}
/// `setConfig(player)`: `setVarp(player, 62, value)`.
pub fn set_config<H: Host + ?Sized>(h: &mut H, player: &H::Node, foot: GrubFoot) -> Result<()> {
    h.set_varp(player, VARP, foot.value())
}

/// The dialogue's own fields.
pub struct Fields<H: Host + ?Sized> {
    pub cutscene: Option<H::Cutscene>,
    /// `quest` was assigned (always the registered quest live).
    pub quest: bool,
    pub other: Option<H::Node>,
    pub grubfoot: Option<H::Node>,
    pub dial_index: i32,
    pub index: i32,
    pub kind: Option<GrubFoot>,
}
impl<H: Host + ?Sized> Default for Fields<H> {
    fn default() -> Self {
        Self {
            cutscene: None,
            quest: false,
            other: None,
            grubfoot: None,
            dial_index: 0,
            index: 0,
            kind: None,
        }
    }
}
pub type Shared<H> = Arc<Mutex<Fields<H>>>;

/// One argument of the dialogue's open.
pub enum Arg<N, C> {
    Npc(N),
    Cutscene(C),
    Null,
    Other,
}

/// Who speaks a line: an entity (`sendDialogues(entity, ...)`) or an id.
pub enum Speaker<'a, N> {
    Entity(Option<&'a N>),
    Id(i32),
}

/// sendGrubFoot's anonymous `Pulse(1, player)`: its counter, the form and
/// the end stage it captured, and its dialogue.
pub struct Pulse<H: Host + ?Sized> {
    pub counter: i32,
    pub foot: GrubFoot,
    pub end_stage: i32,
    pub dialogue: H::Dialogue,
}
impl<H: Host + ?Sized> Clone for Pulse<H> {
    fn clone(&self) -> Self {
        Self {
            counter: self.counter,
            foot: self.foot,
            end_stage: self.end_stage,
            dialogue: self.dialogue.clone(),
        }
    }
}

/// What the cutscene, the dialogue and the plugins need from the world.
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
    fn dialogue_player(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    fn fields(&mut self, d: &Self::Dialogue) -> Result<Shared<Self>>;
    fn stage(&mut self, d: &Self::Dialogue) -> Result<i32>;
    fn set_stage(&mut self, d: &Self::Dialogue, stage: i32) -> Result<()>;
    fn dialogue_npc(&mut self, d: &Self::Dialogue) -> Result<Option<Self::Node>>;
    fn set_dialogue_npc(&mut self, d: &Self::Dialogue, npc: Option<&Self::Node>) -> Result<()>;
    fn npc_id(&mut self, npc: &Self::Node) -> Result<i32>;
    /// `npc.getName()` (the definition's name).
    fn npc_name(&mut self, npc: &Self::Node) -> Result<String>;
    fn location(&mut self, entity: &Self::Node) -> Result<Loc>;
    /// `item.getName()` of `new Item(id)` (the definition's name).
    fn item_name(&mut self, id: i32) -> Result<String>;

    // ---- the activity framework
    fn start_base(&mut self, c: &Self::Cutscene, player: &Self::Node, login: bool) -> Result<bool>;
    fn cutscene_stop(&mut self, c: &Self::Cutscene, fade: bool) -> Result<()>;
    fn create_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<i32>;
    fn set_region_base(&mut self, c: &Self::Cutscene) -> Result<()>;
    fn register_region(&mut self, c: &Self::Cutscene, id: i32) -> Result<()>;
    /// `new GoblinGeneralDialogue().init()`: `DialogueInterpreter.add(id,
    /// plugin)` for each id.
    fn dialogue_add(&mut self, id: i32) -> Result<()>;
    /// `player.getDialogueInterpreter().open(id, npc, cutscene)`.
    fn interpreter_open(
        &mut self,
        player: &Self::Node,
        id: i32,
        npc: &Self::Node,
        cutscene: &Self::Cutscene,
    ) -> Result<bool>;
    /// `RandomFunction.random(max)`.
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `Repository.findNPC(id)`.
    fn find_npc(&mut self, id: i32) -> Result<Option<Self::Node>>;
    /// The Lost Tribe's stage (`getQuest(THE_LOST_TRIBE).getStage(player)`).
    fn tribe_stage(&mut self, player: &Self::Node) -> Result<i32>;
    fn activity_start(&mut self, player: &Self::Node, name: &str, login: bool) -> Result<bool>;

    // ---- players and NPCs
    fn lock(&mut self, entity: &Self::Node) -> Result<()>;
    fn set_direction_west(&mut self, npc: &Self::Node) -> Result<()>;
    fn face(&mut self, entity: &Self::Node, target: Option<&Self::Node>) -> Result<()>;
    fn face_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    fn npc_create(&mut self, id: i32, location: Loc) -> Result<Self::Node>;
    fn npc_init(&mut self, npc: &Self::Node) -> Result<()>;
    fn set_walks(&mut self, npc: &Self::Node, walks: bool) -> Result<()>;
    /// `npc.transform(id)`.
    fn transform(&mut self, npc: &Self::Node, id: i32) -> Result<()>;
    /// `getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `Pathfinder.find(entity, location).walk(entity)`.
    fn path_walk(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `PacketRepository.send(CameraViewPacket, context)`.
    fn camera(&mut self, player: Option<&Self::Node>, view: View) -> Result<()>;
    fn scenery_at(&mut self, location: Loc) -> Result<Option<Self::Scenery>>;
    /// `player.getPacketDispatch().sendSceneryAnimation(object, new
    /// Animation(id))` (the object is not null).
    fn scenery_animation(
        &mut self,
        player: &Self::Node,
        object: &Self::Scenery,
        id: i32,
    ) -> Result<()>;
    fn message(&mut self, player: &Self::Node, text: &str) -> Result<()>;
    /// `player.getAttribute(key, default)` (an Integer).
    fn attribute_int(&mut self, player: &Self::Node, key: &str, default: i32) -> Result<i32>;
    /// `player.setAttribute(key, value)` (an Integer).
    fn set_attribute_int(&mut self, player: &Self::Node, key: &str, value: i32) -> Result<()>;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// ContentAPI `getVarp(player, id)` and `setVarp(player, id, value)`.
    fn get_varp(&mut self, player: &Self::Node, id: i32) -> Result<i32>;
    fn set_varp(&mut self, player: &Self::Node, id: i32, value: i32) -> Result<()>;

    // ---- the quest
    fn quest_stage(&mut self, player: &Self::Node) -> Result<i32>;
    fn set_quest_stage(&mut self, player: &Self::Node, stage: i32) -> Result<()>;
    fn quest_start(&mut self, player: &Self::Node) -> Result<()>;
    fn quest_finish(&mut self, player: &Self::Node) -> Result<()>;

    // ---- the inventory
    /// `getInventory().containsItem(new Item(id))`.
    fn contains_item(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `getInventory().add(new Item(id))`.
    fn inventory_add(&mut self, player: &Self::Node, id: i32) -> Result<bool>;
    /// `getInventory().remove(items...)` (each item, then one answer).
    fn inventory_remove(&mut self, player: &Self::Node, ids: &[i32]) -> Result<bool>;
    /// `GroundItemManager.create(new Item(id), player)`.
    fn ground_create(&mut self, id: i32, player: &Self::Node) -> Result<()>;

    // ---- the dialogue interpreter
    fn send_dialogues(
        &mut self,
        d: &Self::Dialogue,
        speaker: Speaker<'_, Self::Node>,
        expression: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()>;
    fn send_options(&mut self, d: &Self::Dialogue, title: &str, options: &[&str]) -> Result<()>;
    /// `player.getDialogueInterpreter().sendItemMessage(id, messages)`.
    fn send_item_message_player(
        &mut self,
        player: &Self::Node,
        id: i32,
        lines: &[&str],
    ) -> Result<()>;
    /// `player.getDialogueInterpreter().sendPlainMessage(hide, messages)`.
    fn send_plain_message(&mut self, player: &Self::Node, hide: bool, lines: &[&str])
    -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end's body).
    fn close(&mut self, d: &Self::Dialogue) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self>) -> Result<()>;

    // ---- the plugins' registrations
    fn put_item_handler(&mut self, id: i32, key: &str, class: &'static str) -> Result<()>;
    fn put_scenery_handler(&mut self, id: i32, key: &str, class: &'static str) -> Result<()>;
    fn add_use_with(&mut self, id: i32, kind: i32, class: &'static str) -> Result<()>;
    fn define_plugin(&mut self, class: &'static str) -> Result<()>;
}

// ------------------------------------------------------------ the cutscene

pub fn spawn_location() -> Option<Loc> {
    None
}
/// `getStartLocation()`: `getBase().transform(13, 57, 0)`.
pub fn start_location<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<Loc> {
    let base = h.base(c)?.ok_or(Error::Null)?;
    Ok(transform(base, 13, 57, 0))
}
/// `configure()`.
pub fn configure<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<i32> {
    let id = h.create_region(c, REGION)?;
    h.set_region_base(c)?;
    h.register_region(c, id)?;
    Ok(id)
}
/// `register()`: `new GoblinGeneralDialogue().init()`.
pub fn register<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.dialogue_add(WARTFACE)?;
    h.dialogue_add(BENTNOZE)
}
/// `start(player, login, args)`: Grubfoot by the stage, the two generals,
/// all faced west and initialised; then `super.start`.
pub fn start<H: Host + ?Sized>(
    h: &mut H,
    c: &H::Cutscene,
    player: &H::Node,
    login: bool,
) -> Result<bool> {
    // The nested ternary reads the stage once per comparison.
    let id = if h.quest_stage(player)? == 10 {
        4495
    } else if h.quest_stage(player)? == 20 {
        4497
    } else if h.quest_stage(player)? == 30 {
        4498
    } else {
        4496
    };
    let base = |h: &mut H| h.base(c)?.ok_or(Error::Null);
    let at = transform(base(h)?, 10, 55, 0);
    let grubfoot = h.npc_create(id, at)?;
    h.set_walks(&grubfoot, false)?;
    h.npcs_add(c, &grubfoot)?;
    let at = transform(base(h)?, 14, 55, 0);
    let wartface = h.npc_create(WARTFACE, at)?;
    h.npcs_add(c, &wartface)?;
    let at = transform(base(h)?, 14, 56, 0);
    let bentnoze = h.npc_create(BENTNOZE, at)?;
    h.npcs_add(c, &bentnoze)?;
    for npc in h.npcs(c)? {
        h.set_direction_west(&npc)?;
        h.npc_init(&npc)?;
    }
    h.start_base(c, player, login)
}
/// `open()`: the dialogue opened with the cutscene, then the camera.
pub fn open<H: Host + ?Sized>(h: &mut H, c: &H::Cutscene) -> Result<()> {
    let player = h.cutscene_player(c)?.ok_or(Error::Null)?;
    let npcs = h.npcs(c)?;
    let general = npcs.get(1).ok_or(Error::Index)?.clone();
    h.interpreter_open(&player, WARTFACE, &general, c)?;
    let [x, y, _] = h.location(&player)?;
    let view = View::new(Camera::Position, x + 4, y + 1, 390, 1, 100);
    h.camera(Some(&player), view)?;
    let [x, y, _] = h.location(&player)?;
    let view = View::new(Camera::Rotation, x + 2, y, 390, 1, 100);
    h.camera(Some(&player), view)
}

// ------------------------------------------------------------ the dialogue

/// `DIALOGUES`: the four arguments (`@base`, `@other`, `@player` speakers;
/// `/n` splits lines).
pub const ARGUMENTS: [&[&str]; 4] = [
    &[
        "@base (@color) armour best.",
        "@other No it has to be @ocolor.",
        "@base Go away human, we busy.",
    ],
    &[
        "@base I tell all goblins in village to wear @color armour now!",
        "@other They not listen to you! I already tell them wear @ocolor /n armour!",
        "@base They listen to me not you! They know me bigger /n general!",
        "@other Me bigger general! They listen to me!",
        "@base Human! What colour armour they wearing out there?",
        "@player Half of them wearing red and half of them green.",
        "@base Shut up human! They wearing green armour really! /n Human lying because he scared of you!",
        "@other Human scared of me not you! THen you think me /n bigger general!",
        "@base What? Me mean...",
        "@base Shut up! Me bigger general!",
    ],
    &[
        "@base All goblins should wear @color armour!",
        "@other Not @ocolor! @ocolor make you look fat.",
        "@base Everything make YOU look fat!",
        "@other Shut up!",
        "@base Fatty!",
        "@other SHUT UP!",
        "@base Even this human think you look fat! Don't you, human?",
        "@player Um...",
        "@player No, he doesn't look fat.",
        "@base Shut up human! @oname fat and human stupid!",
        "@other Shut up @bname",
    ],
    &[
        "@other (@ocolor) armour best.",
        "@base No no @color every time.",
        "@other Go away human, we busy.",
    ],
];

struct Ctx<H: Host + ?Sized> {
    d: H::Dialogue,
    fields: Shared<H>,
}
impl<H: Host + ?Sized> Ctx<H> {
    fn new(h: &mut H, d: &H::Dialogue) -> Result<Self> {
        Ok(Self {
            d: d.clone(),
            fields: h.fields(d)?,
        })
    }
    fn player(&self, h: &mut H) -> Result<H::Node> {
        h.dialogue_player(&self.d)?.ok_or(Error::Null)
    }
    fn npc(&self, h: &mut H) -> Result<Option<H::Node>> {
        h.dialogue_npc(&self.d)
    }
    fn other(&self) -> Result<Option<H::Node>> {
        Ok(self.fields.lock().map_err(poisoned)?.other.clone())
    }
    fn grubfoot(&self) -> Result<Option<H::Node>> {
        Ok(self.fields.lock().map_err(poisoned)?.grubfoot.clone())
    }
    fn cutscene(&self) -> Result<Option<H::Cutscene>> {
        Ok(self.fields.lock().map_err(poisoned)?.cutscene.clone())
    }
    fn kind(&self) -> Result<GrubFoot> {
        // `type` is assigned by every open before any branch reads it.
        self.fields
            .lock()
            .map_err(poisoned)?
            .kind
            .ok_or(Error::Null)
    }
    fn to(&self, h: &mut H, stage: i32) -> Result<()> {
        h.set_stage(&self.d, stage)
    }
    /// The overridden `npc(messages...)`: `npc(OLD_NORMAL, messages)`; a
    /// null `npc` speaks as `getIds()[0]` (Wartface).
    fn npc_says(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        match self.npc(h)? {
            Some(n) => h.send_dialogues(
                &self.d,
                Speaker::Entity(Some(&n)),
                Some("OLD_NORMAL"),
                lines,
            ),
            None => h.send_dialogues(&self.d, Speaker::Id(WARTFACE), Some("OLD_NORMAL"), lines),
        }
    }
    /// `interpreter.sendDialogues(other, null, messages)`.
    fn other_says(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        let other = self.other()?;
        h.send_dialogues(&self.d, Speaker::Entity(other.as_ref()), None, lines)
    }
    /// `interpreter.sendDialogues(npc, null, messages)`.
    fn npc_null(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        let npc = self.npc(h)?;
        h.send_dialogues(&self.d, Speaker::Entity(npc.as_ref()), None, lines)
    }
    /// DialoguePlugin's `player(messages...)`.
    fn say(&self, h: &mut H, lines: &[&str]) -> Result<()> {
        let p = self.player(h)?;
        h.send_dialogues(&self.d, Speaker::Entity(Some(&p)), None, lines)
    }
    fn options(&self, h: &mut H, options: &[&str]) -> Result<()> {
        h.send_options(&self.d, "Select an Option", options)
    }
    fn end(&self, h: &mut H) -> Result<()> {
        h.close(&self.d)
    }
    fn npc_id(&self, h: &mut H) -> Result<i32> {
        let npc = self.npc(h)?.ok_or(Error::Null)?;
        h.npc_id(&npc)
    }
    fn other_id(&self, h: &mut H) -> Result<i32> {
        let other = self.other()?.ok_or(Error::Null)?;
        h.npc_id(&other)
    }
    fn face_npc(&self, h: &mut H, whom: Option<H::Node>) -> Result<()> {
        let p = self.player(h)?;
        h.face(&p, whom.as_ref())
    }
}

/// What `open`'s common start found: the branch the dialogue takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opened {
    /// The Lost Tribe at 43 (the content port's).
    Tribe,
    /// Goblin Diplomacy complete (the content port's).
    Complete,
    /// Goblin Diplomacy's other stages: [`open_default`].
    Default,
}

/// `open`'s common start, as the content port runs it live (the replay's
/// own use): the talker, GrubFoot's form, the random argument, the other
/// general and the quests.
pub fn open_start<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<Opened> {
    let ctx = Ctx::new(h, d)?;
    match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Npc(n)) => h.set_dialogue_npc(d, Some(n))?,
        Some(Arg::Null) => h.set_dialogue_npc(d, None)?,
        Some(Arg::Cutscene(_) | Arg::Other) => return Err(Error::ClassCast),
    }
    let p = ctx.player(h)?;
    let kind = for_config(h, &p)?;
    ctx.fields.lock().map_err(poisoned)?.kind = Some(kind);
    let dial_index = h.random(DIALOGUES)?;
    ctx.fields.lock().map_err(poisoned)?.dial_index = dial_index;
    let id = ctx.npc_id(h)?;
    let other = h.find_npc(if id == WARTFACE { BENTNOZE } else { WARTFACE })?;
    {
        let mut f = ctx.fields.lock().map_err(poisoned)?;
        f.other = other;
        f.quest = true;
    }
    if h.tribe_stage(&p)? == 43 {
        return Ok(Opened::Tribe);
    }
    Ok(if h.quest_stage(&p)? == 100 {
        Opened::Complete
    } else {
        Opened::Default
    })
}

/// `open(args)` up to its branches: [`open_start`], then [`open_default`];
/// the content port's branches are refused (no corpus case reaches them).
pub fn dialogue_open<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<bool> {
    match open_start(h, d, args)? {
        Opened::Default => open_default(h, d, args),
        _ => Err(Error::Binding("the content port's branch".into())),
    }
}

/// `handle(interfaceId, buttonId)` below stage 5000: Goblin Diplomacy's
/// stage read, then [`handle_default`] (stage 100's branch refused).
pub fn handle<H: Host + ?Sized>(h: &mut H, d: &H::Dialogue, button: i32) -> Result<bool> {
    if h.stage(d)? >= 5000 {
        return Err(Error::Binding("the content port's branch".into()));
    }
    let p = h.dialogue_player(d)?.ok_or(Error::Null)?;
    let quest = h.quest_stage(&p)?;
    if quest == 100 {
        return Err(Error::Binding("the content port's branch".into()));
    }
    handle_default(h, d, quest, button)
}

/// `open`'s default branch (Goblin Diplomacy below 100, The Lost Tribe not
/// at 43): the cutscene's script when two arguments are given, else the
/// drawn argument's first line. `args` are `open`'s arguments (the first
/// already cast to the `npc` field).
pub fn open_default<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<bool> {
    let ctx = Ctx::new(h, d)?;
    if args.len() >= 2 {
        set_up_cut_scene(h, &ctx, args)?;
        return Ok(true);
    }
    parse_dialogue(h, &ctx)?;
    Ok(true)
}

fn set_up_cut_scene<H: Host + ?Sized>(
    h: &mut H,
    ctx: &Ctx<H>,
    args: &[Arg<H::Node, H::Cutscene>],
) -> Result<()> {
    let p = ctx.player(h)?;
    h.lock(&p)?;
    let cutscene = match &args[1] {
        Arg::Cutscene(c) => Some(c.clone()),
        Arg::Null => None,
        Arg::Npc(_) | Arg::Other => return Err(Error::ClassCast),
    };
    ctx.fields.lock().map_err(poisoned)?.cutscene = cutscene.clone();
    let c = cutscene.ok_or(Error::Null)?;
    let npcs = h.npcs(&c)?;
    let other = npcs.get(2).ok_or(Error::Index)?.clone();
    ctx.fields.lock().map_err(poisoned)?.other = Some(other);
    let grubfoot = npcs.first().ok_or(Error::Index)?.clone();
    ctx.fields.lock().map_err(poisoned)?.grubfoot = Some(grubfoot);
    ctx.npc_says(h, &["Grubfoot!"])?;
    let npc = ctx.npc(h)?;
    ctx.face_npc(h, npc)?;
    ctx.to(h, 60)
}

/// `getColor`: green for Wartface, red otherwise; `getOtherColor`: red for
/// Bentnoze, green otherwise.
fn color<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<&'static str> {
    Ok(if ctx.npc_id(h)? == WARTFACE {
        "green"
    } else {
        "red"
    })
}
fn other_color<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<&'static str> {
    Ok(if ctx.other_id(h)? == BENTNOZE {
        "red"
    } else {
        "green"
    })
}
/// `StringUtils.formatDisplayName` of "green" or "red".
fn display(color: &str) -> String {
    let mut c = color.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// `parseDialogue(DIALOGUES[dialIndex])`: at `index == DIALOGUES.length -
/// 1` (3, whatever the argument's length) the options; else the line's
/// speaker and its substituted lines, and `index++`.
fn parse_dialogue<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<()> {
    let (index, dial_index) = {
        let f = ctx.fields.lock().map_err(poisoned)?;
        (f.index, f.dial_index)
    };
    let dialogue = ARGUMENTS.get(dial_index as usize).ok_or(Error::Index)?;
    if index == DIALOGUES - 1 {
        let p = ctx.player(h)?;
        if h.quest_stage(&p)? == 0 {
            let options = [
                "Why are you arguing about the colour of your armour?",
                "Wouldn't you prefer peace?",
                "Do you want me to pick an armour colour for you?",
            ];
            h.send_options(&ctx.d, "Select an Option", &options)?;
            ctx.to(h, 1)?;
        } else {
            let kind = ctx.kind()?;
            let third = if !h.contains_item(&p, kind.mail())? {
                format!("Where am I meant to get {} amour?", kind.lower())
            } else {
                format!("I have some {} armour here.", kind.lower())
            };
            ctx.options(
                h,
                &[
                    "Why are you arguing about the colour of your armour?",
                    "Wouldn't you prefer peace?",
                    &third,
                ],
            )?;
            ctx.to(h, 1)?;
        }
        return Ok(());
    }
    let line = *dialogue.get(index as usize).ok_or(Error::Index)?;
    // getSpeaker: @player, then @base, else the other general.
    let speaker = if line.contains("@player") {
        Some(ctx.player(h)?)
    } else if line.contains("@base") {
        ctx.npc(h)?
    } else {
        ctx.other()?
    };
    let mut lines = Vec::new();
    for part in line.split("/n") {
        // Every replace evaluates its colour, whether the line holds it or not.
        let mut l = part.replace("(@color)", &display(color(h, ctx)?));
        l = l.replace("(@ocolor)", &display(other_color(h, ctx)?));
        l = l.replace("@color", color(h, ctx)?);
        l = l.replace("@ocolor", other_color(h, ctx)?);
        let l = l
            .replace("@player", "")
            .replace("@base", "")
            .replace("@other", "")
            .trim()
            .to_string();
        lines.push(l.trim().to_string());
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    h.send_dialogues(&ctx.d, Speaker::Entity(speaker.as_ref()), None, &refs)?;
    ctx.fields.lock().map_err(poisoned)?.index = index + 1;
    Ok(())
}

/// `handle`'s branches for Goblin Diplomacy's stage `quest` (read by the
/// caller): 0 `handleStart`, 10 to 30 `handleDefault`; any other stage
/// does nothing (100 is the content port's).
pub fn handle_default<H: Host + ?Sized>(
    h: &mut H,
    d: &H::Dialogue,
    quest: i32,
    button: i32,
) -> Result<bool> {
    let ctx = Ctx::new(h, d)?;
    match quest {
        0 => handle_start(h, &ctx, button)?,
        10 | 20 | 30 => handle_diplomacy(h, &ctx, button)?,
        _ => {}
    }
    Ok(true)
}

fn default_options<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, button: i32) -> Result<()> {
    let stage = h.stage(&ctx.d)?;
    match stage {
        10 => {
            let l = [
                "We decide to celebrate goblin new century by changing",
                "colour of our armour, brown get boring after a bit.",
                "We want change.",
            ];
            ctx.npc_says(h, &l)?;
            ctx.to(h, 11)?;
        }
        11 => {
            ctx.other_says(h, &["Problem is they want different change to us."])?;
            ctx.to(h, 12)?;
        }
        12 | 22 | 37 | 48 => ctx.end(h)?,
        20 => {
            let l = [
                "Yeah peace is good as long as it peace wearing my",
                "armour.",
            ];
            ctx.other_says(h, &l)?;
            ctx.to(h, 21)?;
        }
        21 => {
            let l = [
                "But his color too ugly. Nearly make you look",
                "like an ugly goblin!",
            ];
            ctx.npc_says(h, &l)?;
            ctx.to(h, 22)?;
        }
        30 => {
            ctx.npc_says(h, &["Well first you get goblin armour..."])?;
            ctx.to(h, 31)?;
        }
        31 => {
            let line = format!("...And then you dye it {}!", ctx.kind()?.lower());
            ctx.other_says(h, &[&line])?;
            ctx.to(h, 32)?;
        }
        32 => {
            ctx.npc_says(h, &["Even human should be able to work that out!"])?;
            ctx.to(h, 33)?;
        }
        33 => {
            let options = [
                "But where do I get goblin armour?",
                "But where do I get dye?",
            ];
            h.send_options(&ctx.d, "Select an Option", &options)?;
            ctx.to(h, 34)?;
        }
        34 => match button {
            1 => {
                ctx.say(h, &["But where do I get goblin armour?"])?;
                ctx.to(h, 35)?;
            }
            2 => {
                ctx.say(h, &["But where do I get dye?"])?;
                ctx.to(h, 38)?;
            }
            _ => {}
        },
        35 => {
            let l = [
                "There some spare armour around village somewhere.",
                "You can take that.",
            ];
            ctx.npc_says(h, &l)?;
            ctx.to(h, 36)?;
        }
        36 => {
            let l = [
                "It in crates somewhere. Can't remember which crates",
                "now.",
            ];
            ctx.other_says(h, &l)?;
            ctx.to(h, 37)?;
        }
        38 => {
            let l = [
                "You go north of here into wilderness. There you find",
                "many ways to die!",
            ];
            ctx.other_says(h, &l)?;
            ctx.to(h, 40)?;
        }
        40 => {
            ctx.say(h, &["no, D-Y-E, not D-I-E."])?;
            ctx.to(h, 41)?;
        }
        41 => {
            let other = ctx.other()?.ok_or(Error::Null)?;
            let line = format!("Stupid {}, you not know how to spell!", h.npc_name(&other)?);
            ctx.npc_says(h, &[&line])?;
            ctx.to(h, 42)?;
        }
        42 => {
            let npc = ctx.npc(h)?.ok_or(Error::Null)?;
            let line = format!("Shut up {}!", h.npc_name(&npc)?);
            ctx.other_says(h, &[&line])?;
            ctx.to(h, 43)?;
        }
        43 => {
            ctx.say(h, &["Do you know where I can get dye though?"])?;
            ctx.to(h, 44)?;
        }
        44 => {
            ctx.other_says(h, &["Me not know where dye come from."])?;
            ctx.to(h, 45)?;
        }
        45 => {
            ctx.say(h, &["Well where did you get your red and green dye from?"])?;
            ctx.to(h, 46)?;
        }
        46 => {
            let l = [
                "Some goblin or other, he steal it. Say he steal it from",
                "old witch in Draynor Village.",
            ];
            ctx.npc_says(h, &l)?;
            ctx.to(h, 47)?;
        }
        47 => {
            ctx.other_says(h, &["Maybe you can get more dye from here?"])?;
            ctx.to(h, 48)?;
        }
        _ => {}
    }
    Ok(())
}

fn handle_diplomacy<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, button: i32) -> Result<()> {
    if h.stage(&ctx.d)? > 99 {
        handle_finish_dialogues(h, ctx)?;
    }
    let stage = h.stage(&ctx.d)?;
    match stage {
        0 => parse_dialogue(h, ctx)?,
        1 => match button {
            1 => {
                ctx.say(
                    h,
                    &["Why are you arguing about the colour of", "your armour?"],
                )?;
                ctx.to(h, 10)?;
            }
            2 => {
                ctx.say(h, &["Wouldn't you prefer peace?"])?;
                ctx.to(h, 20)?;
            }
            3 => {
                let p = ctx.player(h)?;
                let kind = ctx.kind()?;
                if !h.contains_item(&p, kind.mail())? {
                    let line = format!("Where am I meant to get {} armour?", kind.lower());
                    ctx.say(h, &[&line])?;
                    ctx.to(h, 30)?;
                } else {
                    let line = format!("I have some {} armour here.", kind.lower());
                    ctx.say(h, &[&line])?;
                    ctx.to(h, 50)?;
                }
            }
            _ => {}
        },
        50 => {
            ctx.end(h)?;
            let p = ctx.player(h)?;
            h.activity_start(&p, CUTSCENE_NAME, false)?;
        }
        60 => {
            let p = ctx.player(h)?;
            let grubfoot = ctx.grubfoot()?;
            h.face(&p, grubfoot.as_ref())?;
            h.send_dialogues(
                &ctx.d,
                Speaker::Entity(grubfoot.as_ref()),
                None,
                &["Yes General Wartface sir?"],
            )?;
            let g = grubfoot.ok_or(Error::Null)?;
            let npc = ctx.npc(h)?.ok_or(Error::Null)?;
            let at = transform(h.location(&npc)?, -1, 0, 0);
            h.path_walk(&g, at)?;
            ctx.to(h, 61)?;
        }
        61 => {
            ctx.npc_says(h, &["Put on this armour!"])?;
            let npc = ctx.npc(h)?;
            ctx.face_npc(h, npc)?;
            ctx.to(h, 62)?;
        }
        62 => send_grubfoot(h, ctx, ctx.kind()?, 100)?,
        39 => ctx.end(h)?,
        _ => default_options(h, ctx, button)?,
    }
    Ok(())
}

/// `sendGrubFoot(type, endStage)`: Grubfoot walked four tiles west, then
/// the changing-room pulse.
fn send_grubfoot<H: Host + ?Sized>(
    h: &mut H,
    ctx: &Ctx<H>,
    foot: GrubFoot,
    end_stage: i32,
) -> Result<()> {
    let g = ctx.grubfoot()?.ok_or(Error::Null)?;
    let at = transform(h.location(&g)?, -4, 0, 0);
    h.path_walk(&g, at)?;
    h.submit(Pulse {
        counter: 0,
        foot,
        end_stage,
        dialogue: ctx.d.clone(),
    })
}

/// The changing-room pulse's `pulse()`: `switch (++counter)`.
pub fn pulse<H: Host + ?Sized>(h: &mut H, p: &mut Pulse<H>) -> Result<bool> {
    let ctx = Ctx::new(h, &p.dialogue)?;
    p.counter = p.counter.wrapping_add(1);
    let player = |h: &mut H| ctx.player(h);
    match p.counter {
        1 => {
            let pl = player(h)?;
            h.send_plain_message(&pl, true, &["Grubfoot goes into the changing room..."])?;
        }
        7 | 11 => {
            let g = ctx.grubfoot()?.ok_or(Error::Null)?;
            if p.counter == 7 {
                h.transform(&g, p.foot.id())?;
                let at = transform(h.location(&g)?, -1, 0, 0);
                h.teleport(&g, at)?;
            } else {
                let at = transform(h.location(&g)?, 1, 0, 0);
                h.teleport(&g, at)?;
            }
            let pl = player(h)?;
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            let base = h.base(&c)?.ok_or(Error::Null)?;
            let object = h.scenery_at(transform(base, 9, 55, 0))?;
            let object = object.ok_or(Error::Null)?;
            h.scenery_animation(&pl, &object, 24)?;
        }
        12 => {
            let pl = player(h)?;
            let line = format!("...And emerges wearing {} armour.", ctx.kind()?.lower());
            h.send_plain_message(&pl, true, &[&line])?;
        }
        13 => {
            let g = ctx.grubfoot()?.ok_or(Error::Null)?;
            let npc = ctx.npc(h)?.ok_or(Error::Null)?;
            let at = transform(h.location(&npc)?, -1, 0, 0);
            h.path_walk(&g, at)?;
        }
        16 => {
            ctx.to(h, p.end_stage)?;
            let pl = player(h)?;
            let g = ctx.grubfoot()?;
            let at = h.location(g.as_ref().ok_or(Error::Null)?)?;
            h.face_location(&pl, at)?;
            h.send_dialogues(
                &ctx.d,
                Speaker::Entity(g.as_ref()),
                None,
                &["What do you think?"],
            )?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

fn handle_start<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>, button: i32) -> Result<()> {
    let stage = h.stage(&ctx.d)?;
    match stage {
        0 => parse_dialogue(h, ctx)?,
        1 => match button {
            1 => {
                ctx.say(
                    h,
                    &["Why are you arguing about the colour of", "your armour?"],
                )?;
                ctx.to(h, 10)?;
            }
            2 => {
                ctx.say(h, &["Wouldn't you prefer peace?"])?;
                ctx.to(h, 20)?;
            }
            3 => {
                ctx.say(h, &["Do you want me to pick an armour colour for you?"])?;
                ctx.to(h, 30)?;
            }
            _ => {}
        },
        30 => {
            let pick = if ctx.npc_id(h)? == WARTFACE {
                "green"
            } else {
                "red"
            };
            ctx.npc_says(h, &[&format!("Yes as long as you pick {pick}.")])?;
            ctx.to(h, 31)?;
        }
        31 => {
            let pick = if ctx.npc_id(h)? == BENTNOZE {
                "green"
            } else {
                "red"
            };
            ctx.other_says(h, &[&format!("No you have to pick {pick}!")])?;
            ctx.to(h, 32)?;
        }
        32 => {
            ctx.say(h, &["What about a different colour? Not green or red?"])?;
            ctx.to(h, 33)?;
        }
        33 => {
            let other = ctx.other()?.ok_or(Error::Null)?;
            let second = format!("{} not right!", h.npc_name(&other)?);
            ctx.npc_says(h, &["That would mean me wrong... but at least", &second])?;
            ctx.to(h, 34)?;
        }
        34 => {
            let l = [
                "Me dunno what that look like. Have to see armour",
                "before we decide.",
            ];
            ctx.other_says(h, &l)?;
            ctx.to(h, 35)?;
        }
        35 => {
            ctx.npc_says(h, &["Human! You bring us armour in new colour!"])?;
            ctx.to(h, 36)?;
        }
        36 => {
            ctx.other_says(h, &["What colour we try?"])?;
            ctx.to(h, 37)?;
        }
        37 => {
            ctx.npc_says(h, &["Orange armour might be good."])?;
            ctx.to(h, 38)?;
        }
        38 => {
            let p = ctx.player(h)?;
            h.quest_start(&p)?;
            ctx.other_says(h, &["Yes bring us orange armour."])?;
            ctx.to(h, 39)?;
        }
        _ => default_options(h, ctx, button)?,
    }
    Ok(())
}

fn handle_finish_dialogues<H: Host + ?Sized>(h: &mut H, ctx: &Ctx<H>) -> Result<()> {
    let stage = h.stage(&ctx.d)?;
    let p = ctx.player(h)?;
    if stage == 120 {
        let kind = ctx.kind()?;
        if h.inventory_remove(&p, &[kind.mail()])? {
            let now = h.quest_stage(&p)?;
            h.set_quest_stage(&p, now.wrapping_add(10))?;
        }
        ctx.end(h)?;
        let c = ctx.cutscene()?.ok_or(Error::Null)?;
        h.cutscene_stop(&c, true)?;
        return set_config(h, &p, kind);
    }
    let face = |h: &mut H, whom: Option<H::Node>| h.face(&p, whom.as_ref());
    let next = |h: &mut H, s: i32| ctx.to(h, s);
    match (h.quest_stage(&p)?, stage) {
        (10, 100) => {
            ctx.npc_null(h, &["No I don't like that much."])?;
            let n = ctx.npc(h)?;
            face(h, n)?;
            next(h, 101)?;
        }
        (10, 101) => {
            ctx.other_says(h, &["It clashes with skin colour."])?;
            let n = ctx.other()?;
            face(h, n)?;
            next(h, 102)?;
        }
        (10, 102) => {
            ctx.npc_null(h, &["We need darker colour, like blue."])?;
            let n = ctx.npc(h)?;
            face(h, n)?;
            next(h, 103)?;
        }
        (10, 103) => {
            ctx.other_says(h, &["Yeah blue might be good."])?;
            let n = ctx.other()?;
            face(h, n)?;
            next(h, 104)?;
        }
        (10, 104) => {
            ctx.npc_null(h, &["Human! Get us blue armour!"])?;
            let n = ctx.npc(h)?;
            face(h, n)?;
            next(h, 120)?;
        }
        (20, 100) => {
            ctx.other_says(h, &["That not right. Not goblin colour at all."])?;
            let n = ctx.other()?;
            face(h, n)?;
            next(h, 101)?;
        }
        (20, 101) => {
            ctx.npc_null(h, &["Goblins wear dark earthy colours like brown."])?;
            let n = ctx.npc(h)?;
            face(h, n)?;
            next(h, 102)?;
        }
        (20, 102) => {
            ctx.other_says(h, &["Yeah brown might be good."])?;
            let n = ctx.other()?;
            face(h, n)?;
            next(h, 103)?;
        }
        (20, 103) => {
            ctx.npc_null(h, &["Human! Get us brown armour!"])?;
            let n = ctx.npc(h)?;
            face(h, n)?;
            next(h, 104)?;
        }
        (20, 104) => {
            let l = [
                "I thought that was the armour you were changing",
                "from. Never mind, anything is worth a try.",
            ];
            h.send_dialogues(&ctx.d, Speaker::Entity(Some(&p)), None, &l)?;
            next(h, 120)?;
        }
        (30, 100) => {
            ctx.npc_null(
                h,
                &["That colour quite nice. Me can see myself wearing", "that."],
            )?;
            let n = ctx.npc(h)?;
            face(h, n)?;
            next(h, 101)?;
        }
        (30, 101) => {
            ctx.other_says(h, &["It a deal then. Brown armour it is."])?;
            let n = ctx.other()?;
            face(h, n)?;
            next(h, 102)?;
        }
        (30, 102) => {
            let l = [
                "Thank you for sorting out our argument. Take this",
                "gold bar as reward!",
            ];
            ctx.npc_null(h, &l)?;
            let npc = ctx.npc(h)?.ok_or(Error::Null)?;
            h.face(&npc, Some(&p))?;
            let other = ctx.other()?.ok_or(Error::Null)?;
            h.face(&other, Some(&p))?;
            next(h, 103)?;
        }
        (30, 103) => {
            ctx.end(h)?;
            let c = ctx.cutscene()?.ok_or(Error::Null)?;
            h.cutscene_stop(&c, true)?;
            if h.inventory_remove(&p, &[GrubFoot::Brown.mail()])? {
                h.quest_finish(&p)?;
                set_config(h, &p, GrubFoot::Brown)?;
            }
        }
        _ => {}
    }
    Ok(())
}

// ------------------------------------------------------------ the plugins

/// `GoblinDiplomacyPlugin.newInstance`: the handlers, then GoblinMailPlugin
/// defined (`definePlugin`: no manifest, so `newInstance(null)`).
pub fn plugin_new_instance<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.put_item_handler(GOBLIN_MAIL, "option:wear", PLUGIN_CLASS)?;
    for object in CRATES {
        h.put_scenery_handler(object, "option:search", PLUGIN_CLASS)?;
    }
    for (_, product) in MAILS {
        h.put_item_handler(product, "option:wear", PLUGIN_CLASS)?;
    }
    h.define_plugin(MAIL_CLASS)?;
    mail_new_instance(h)
}
/// `GoblinMailPlugin.newInstance`.
pub fn mail_new_instance<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.add_use_with(GOBLIN_MAIL, ITEM_TYPE, MAIL_CLASS)?;
    for id in DYES {
        h.add_use_with(id, ITEM_TYPE, MAIL_CLASS)?;
    }
    Ok(())
}

/// What `handle(player, node, option)` was given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Item(i32),
    Scenery(i32),
}
/// `isWalk(player, node)`: not for an item.
pub fn is_walk(target: Target) -> bool {
    !matches!(target, Target::Item(_))
}

/// `GoblinDiplomacyPlugin.handle`.
pub fn plugin_handle<H: Host + ?Sized>(
    h: &mut H,
    player: &H::Node,
    target: Target,
    option: &str,
) -> Result<bool> {
    let id = match target {
        Target::Item(id) | Target::Scenery(id) => id,
    };
    if option == "wear" {
        h.message(player, "That armour is to small for a human.")?;
    }
    if CRATES.contains(&id) {
        let key = format!("crate:{id}");
        if h.attribute_int(player, &key, 0)? < h.ticks()? {
            let until = h.ticks()?.wrapping_add(500);
            h.set_attribute_int(player, &key, until)?;
            if !h.inventory_add(player, GOBLIN_MAIL)? {
                h.ground_create(GOBLIN_MAIL, player)?;
            }
            h.send_item_message_player(player, GOBLIN_MAIL, &["You find some goblin armour."])?;
            return Ok(true);
        }
        h.message(player, "You search the crate but find nothing.")?;
    }
    Ok(true)
}

/// `GoblinMail`: (dye, product) in the enum's order, and its names.
pub const MAILS: [(i32, i32); 9] = [
    (1763, 9054),
    (1769, 286),
    (1765, 9056),
    (1771, 9057),
    (1767, 287),
    (1773, 9058),
    (4622, 9055),
    (11808, 11791),
    (6955, 9059),
];
pub const MAIL_NAMES: [&str; 9] = [
    "red", "orange", "yellow", "green", "blue", "purple", "black", "white", "pink",
];
/// `Dyes`: (product, materials) in the enum's order.
pub const MIXES: [(i32, [i32; 2]); 3] = [
    (1769, [1763, 1765]),
    (1771, [1765, 1767]),
    (1773, [1767, 1763]),
];

/// `GoblinMailPlugin.handle(event)`.
pub fn mail_handle<H: Host + ?Sized>(
    h: &mut H,
    player: &H::Node,
    used: i32,
    with: i32,
) -> Result<bool> {
    let mail = MAILS.iter().position(|(dye, _)| *dye == used);
    let dye = MIXES
        .iter()
        .find(|(_, m)| (m[0] == used && m[1] == with) || (m[0] == with && m[1] == used));
    if let Some((product, materials)) = dye
        && (used != GOBLIN_MAIL || with != GOBLIN_MAIL)
    {
        if h.inventory_remove(player, materials)? {
            h.inventory_add(player, *product)?;
        }
        let name = h.item_name(*product)?.to_lowercase().replace("dye", "");
        let name = name.trim();
        let article = if is_plus_n(name) { "an " } else { "a " };
        let text = format!("You mix the two dyes and make {article}{name} one.");
        h.message(player, &text)?;
        return Ok(true);
    }
    let Some(i) = mail else {
        return Ok(false);
    };
    if used != GOBLIN_MAIL && with != GOBLIN_MAIL {
        return Ok(false);
    }
    let (dye, product) = MAILS[i];
    if h.inventory_remove(player, &[dye, with])? {
        h.inventory_add(player, product)?;
        let text = format!("You dye the goblin armour {}.", MAIL_NAMES[i]);
        h.message(player, &text)?;
    }
    Ok(true)
}

/// `StringUtils.isPlusN(word)` (a null word is false; an empty one fails
/// its `charAt(0)`, never reached: every dye's name has a colour).
fn is_plus_n(word: &str) -> bool {
    let s: Vec<char> = word.to_lowercase().chars().collect();
    match s.first() {
        Some('a' | 'e' | 'i' | 'o' | 'u') => true,
        Some('h') => s.len() > 1 && s[1] != 'e',
        _ => false,
    }
}
