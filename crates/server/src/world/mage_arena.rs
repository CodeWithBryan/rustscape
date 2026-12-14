//! The Mage Arena (`content/minigame/magearena`, with `content/data/GodType`):
//! MageArenaPlugin (the pools, the god statues, the god capes' "take" and
//! "drop", its destinations), MageArenaZone ("mage arena": the session's
//! close on leaving, magic-only combat), KolodionSession, KolodionNPC (its
//! hooks, the swing handler's impact and KolodionType's transformation
//! pulse), MageArenaNPC (the battle mages' hooks) and the three dialogues
//! (KolodionDialogue, LundailDialogue, ChamberGuardianDialogue).
//!
//! A player's KolodionSession extension is an index into
//! [`Arena::sessions`], kept by the host ([`Host::session_of`]); each
//! KolodionNPC's fields are in [`Arena::kolodions`] by NPC.
//!
//! Corpus: `fixtures/mage-arena` (`cargo xtask mage-arena-oracle`).

/// A tile: x, y, plane.
pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    /// A ClassCastException.
    Cast,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub const PLUGIN_CLASS: &str = "content.minigame.magearena.MageArenaPlugin";
pub const ZONE_NAME: &str = "mage arena";
pub const KOLODION_DIALOGUE: i32 = 905;
pub const LUNDAIL_DIALOGUE: i32 = 903;
pub const GUARDIAN_DIALOGUE: i32 = 904;
pub const POOLS: [i32; 2] = [2878, 2879];
pub const STATUES: [i32; 3] = [2873, 2874, 2875];
pub const CAPES: [i32; 3] = [2412, 2413, 2414];
/// `POOL_DESTINATIONS`, indexed by `2879 - id`.
pub const POOL_DESTINATIONS: [Loc; 2] = [[2542, 4718, 0], [2509, 4689, 0]];
/// The modern spell ids of the three god spells.
pub const GOD_SPELLS: [i32; 3] = [41, 42, 43];
/// Where Kolodion appears.
pub const KOLODION_SPAWN: Loc = [3106, 3934, 0];

/// KolodionNPC's `getIds()`.
pub const KOLODION_IDS: [i32; 5] = [907, 908, 909, 910, 911];
/// MageArenaNPC's `getIds()` (Saradomin, Zamorak, Guthix).
pub const MAGE_IDS: [i32; 3] = [913, 912, 914];
/// MageArenaPlugin.newInstance's dialogue definitions, in order.
pub const DIALOGUES: [i32; 3] = [LUNDAIL_DIALOGUE, KOLODION_DIALOGUE, GUARDIAN_DIALOGUE];

/// MageArenaPlugin.newInstance's handler registrations, in order: item or
/// scenery, id, option.
pub fn handlers() -> Vec<(&'static str, i32, &'static str)> {
    let mut out = Vec::new();
    for option in ["option:drop", "option:take"] {
        for id in CAPES {
            out.push(("item", id, option));
        }
    }
    for id in STATUES {
        out.push(("scenery", id, "option:pray at"));
    }
    for id in [2878, 2879] {
        out.push(("scenery", id, "option:step-into"));
    }
    out
}

/// MageArenaZone.configure's borders, in register order: south-west x, y,
/// north-east x, y as given (one has its x corners reversed: 3120 to 2125).
pub fn zone_borders() -> Vec<[i32; 4]> {
    let mut out = vec![
        [3093, 3914, 3115, 3952],
        [3084, 3923, 3086, 3942],
        [3118, 3924, 3126, 3941],
        [3082, 3921, 3096, 3942],
    ];
    for i in 0..7 {
        out.push([3089 - i, 3914 + i, 3089 - i, 3949 - i]);
    }
    out.extend([
        [3119, 3942, 3123, 3945],
        [3115, 3944, 3119, 3949],
        [3119, 3942, 3119, 3952],
        [3120, 3940, 2125, 3945],
        [3114, 3944, 3120, 3949],
        [3114, 3942, 3117, 3952],
    ]);
    for i in 0..7 {
        out.push([3118 + i, 3914 + i, 3118 + i, 3950 - i]);
    }
    out.extend([
        [3107, 3931, 3118, 3947],
        [3108, 3919, 3123, 3932],
        [3108, 3921, 3123, 3932],
        [3104, 3933, 3117, 3948],
        [3106, 3920, 3117, 3937],
        [3115, 3928, 3120, 3942],
    ]);
    out
}

/// Pulse class names.
pub const POOL_PULSE: &str = "content.minigame.magearena.MageArenaPlugin$2";
pub const ENTER_POOL_PULSE: &str = "content.minigame.magearena.MageArenaPlugin$3";
pub const WET_POOL_PULSE: &str = "content.minigame.magearena.MageArenaPlugin$4";
pub const PRAY_PULSE: &str = "content.data.GodType$1$1";
pub const LEAVE_PULSE: &str = "content.minigame.magearena.MageArenaZone$1";
pub const SESSION_PULSE: &str = "content.minigame.magearena.KolodionSession$1";
pub const TRANSFORM_PULSE: &str = "content.minigame.magearena.KolodionNPC$KolodionType$1";

/// `GodType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum God {
    Saradomin,
    Guthix,
    Zamorak,
}

impl God {
    pub const ALL: [God; 3] = [God::Saradomin, God::Guthix, God::Zamorak];
    pub fn ordinal(self) -> i32 {
        self as i32
    }
    pub fn cape(self) -> i32 {
        [2412, 2413, 2414][self as usize]
    }
    pub fn staff(self) -> i32 {
        [2415, 2416, 2417][self as usize]
    }
    pub fn statue(self) -> i32 {
        [2873, 2875, 2874][self as usize]
    }
    pub fn npc(self) -> i32 {
        [913, 914, 912][self as usize]
    }
    pub fn drop_message(self) -> &'static str {
        [
            "The cape disappears in a flash of light as it touches the ground.",
            "The cape disintegrates as it touches the earth.",
            "The cape ignites and burns up as it touches the ground.",
        ][self as usize]
    }
    /// `getName()`: `StringUtils.formatDisplayName(name().toLowerCase())`.
    pub fn name(self) -> &'static str {
        ["Saradomin", "Guthix", "Zamorak"][self as usize]
    }
    pub fn for_object(id: i32) -> Option<God> {
        Self::ALL.into_iter().find(|g| g.statue() == id)
    }
    pub fn for_cape(id: i32) -> Option<God> {
        Self::ALL.into_iter().find(|g| g.cape() == id)
    }
    pub fn for_npc(id: i32) -> Option<God> {
        Self::ALL.into_iter().find(|g| g.npc() == id)
    }
}

/// `Direction` of the pool's attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    North,
    South,
    East,
    West,
}
impl Dir {
    fn delta(self) -> (i32, i32) {
        match self {
            Dir::North => (0, 1),
            Dir::South => (0, -1),
            Dir::East => (1, 0),
            Dir::West => (-1, 0),
        }
    }
}

/// `CombatStyle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Melee,
    Range,
    Magic,
}

/// An entity: a player or an NPC.
#[derive(Debug, Clone, PartialEq)]
pub enum Who<P, N> {
    Player(P),
    Npc(N),
}

/// `KolodionType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Human,
    Ogre,
    Spider,
    Ghost,
    Demon,
    End,
}
impl Form {
    pub const ALL: [Form; 6] = [
        Form::Human,
        Form::Ogre,
        Form::Spider,
        Form::Ghost,
        Form::Demon,
        Form::End,
    ];
    pub fn ordinal(self) -> i32 {
        self as i32
    }
    pub fn npc(self) -> i32 {
        [907, 908, 909, 910, 911, 906][self as usize]
    }
    pub fn appear_animation(self) -> Option<i32> {
        [None, None, Some(5324), Some(715), Some(4623), None][self as usize]
    }
    pub fn graphic(self) -> i32 {
        [-1, 188, 190, 188, 190, 188][self as usize]
    }
    pub fn appear_message(self) -> Option<&'static str> {
        [
            Some("You must prove yourself... now!"),
            Some("This is only the beginning; you can't beat me!"),
            Some("Foolish mortal; I am unstoppable."),
            Some("Now you feel it.. The dark energy."),
            Some("Aaaaaaaarrgghhhh! The power!"),
            None,
        ][self as usize]
    }
    pub fn for_id(id: i32) -> Option<Form> {
        Self::ALL.into_iter().find(|f| f.npc() == id)
    }
    /// `next()`: `values()[ordinal() + 1]`.
    pub fn next(self) -> Result<Form> {
        Self::ALL
            .get(self as usize + 1)
            .copied()
            .ok_or(Error::Index)
    }
}

/// A KolodionNPC's own fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Kolodion {
    pub session: Option<usize>,
    pub form: Option<Form>,
    pub commenced: bool,
}

/// A KolodionSession.
#[derive(Debug, Clone, PartialEq)]
pub struct Session<P, N> {
    pub player: P,
    pub kolodion: N,
}

/// The arena's state: the sessions and the KolodionNPCs' fields.
#[derive(Debug, Clone)]
pub struct Arena<P, N> {
    pub sessions: Vec<Session<P, N>>,
    pub kolodions: Vec<(N, Kolodion)>,
}
impl<P, N> Default for Arena<P, N> {
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            kolodions: Vec::new(),
        }
    }
}

/// A pulse on `GameWorld.Pulser`.
#[derive(Debug, Clone, PartialEq)]
pub enum Pulse<P, N> {
    /// MageArenaPlugin.handle's `Pulse(1, player)` (a pool, Kolodion alive).
    Pool { player: P, dest: Loc, pool: Obj },
    /// handlePool's entering pulse.
    Enter {
        player: P,
        middle: Loc,
        dest: Loc,
        counter: i32,
    },
    /// handlePool's wet-boots pulse.
    Wet { player: P, start: Loc },
    /// GodType.pray's `Pulse(3, player)`.
    Pray { player: P, god: God, statue: Loc },
    /// MageArenaZone.leave's `Pulse(1, e)`.
    Leave { player: P },
    /// KolodionSession.start's pulse.
    Session { session: usize, count: i32 },
    /// KolodionType.transform's pulse.
    Transform {
        kolodion: N,
        player: P,
        form: Form,
        counter: i32,
    },
}

impl<P, N> Pulse<P, N> {
    pub fn class(&self) -> &'static str {
        match self {
            Pulse::Pool { .. } => POOL_PULSE,
            Pulse::Enter { .. } => ENTER_POOL_PULSE,
            Pulse::Wet { .. } => WET_POOL_PULSE,
            Pulse::Pray { .. } => PRAY_PULSE,
            Pulse::Leave { .. } => LEAVE_PULSE,
            Pulse::Session { .. } => SESSION_PULSE,
            Pulse::Transform { .. } => TRANSFORM_PULSE,
        }
    }
    pub fn delay(&self) -> i32 {
        match self {
            Pulse::Pray { .. } => 3,
            _ => 1,
        }
    }
}

/// A scenery: id and location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Obj {
    pub id: i32,
    pub at: Loc,
}

/// A dialogue's DialogueAction.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// MageArenaPlugin.handle's pool action.
    Pool { dest: Loc, pool: Obj },
    /// GodType.pray's action.
    Pray { god: God, statue: Loc },
}

/// The node MageArenaPlugin handles.
#[derive(Debug, Clone, PartialEq)]
pub enum Target<G> {
    Scenery(Obj),
    /// A ground item (the "take" of a cape).
    Ground {
        item: G,
        id: i32,
    },
    /// An inventory item (the "drop" of a cape).
    Item {
        id: i32,
    },
}

/// The services the arena's classes call. Reads (`location`, levels,
/// saved data, containers, attributes, zones) record nothing in the corpus.
pub trait Host {
    type P: Clone + PartialEq;
    type N: Clone + PartialEq;
    type G: Clone;
    fn state(&mut self) -> &mut Arena<Self::P, Self::N>;
    /// `GameWorld.Pulser.submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self::P, Self::N>) -> Result<()>;
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `dialogueInterpreter.sendDialogue(lines)`.
    fn dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.addAction(action)`.
    fn add_action(&mut self, p: &Self::P, action: Action) -> Result<()>;
    /// DialoguePlugin `npc(lines)`: FRIENDLY (ids below 8592).
    fn npc_says(&mut self, p: &Self::P, npc: &Self::N, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin `player(lines)`: no expression.
    fn player_says(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// DialoguePlugin `options(...)`: "Select an Option".
    fn options(&mut self, p: &Self::P, options: &[&str]) -> Result<()>;
    /// DialoguePlugin `end()`.
    fn end(&mut self, p: &Self::P) -> Result<()>;
    /// `interpreter.sendItemMessage(item, text)`.
    fn item_message(&mut self, p: &Self::P, item: i32, text: &str) -> Result<()>;
    /// `npc.openShop(player)`.
    fn open_shop(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
    /// `GameWorld.getSettings().getName()`.
    fn server_name(&mut self) -> Result<String>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    /// `player.lock()`.
    fn lock_forever(&mut self, p: &Self::P) -> Result<()>;
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `player.animate(Animation.create(id))`.
    fn animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `player.visualize(Animation.create(anim), Graphics.create(gfx, height))`.
    fn visualize(&mut self, p: &Self::P, anim: i32, gfx: i32, height: i32) -> Result<()>;
    /// `player.getAnimator().reset()`.
    fn animator_reset(&mut self, p: &Self::P) -> Result<()>;
    /// `properties.teleportLocation = loc`.
    fn teleport(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `entity.teleport(loc, ticks)`.
    fn teleport_delayed(&mut self, p: &Self::P, at: Loc, ticks: i32) -> Result<()>;
    /// `player.setLocation(loc)`.
    fn set_location(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    fn is_active(&mut self, p: &Self::P) -> Result<bool>;
    /// `packetDispatch.sendPositionedGraphic(id, height, delay, loc)`.
    fn positioned_graphic(
        &mut self,
        p: &Self::P,
        id: i32,
        height: i32,
        delay: i32,
        at: Loc,
    ) -> Result<()>;
    /// `player.hasItem(Item(id))`: inventory, bank or equipment.
    fn has_item(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn inventory_contains(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn equipment_contains(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn inventory_remove(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn inventory_add(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn has_space_for(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `GroundItemManager.get(id, loc, player) != null`.
    fn ground_exists(&mut self, id: i32, at: Loc, p: &Self::P) -> Result<bool>;
    /// `GroundItemManager.create(Item(id), loc, player)`.
    fn ground_create(&mut self, id: i32, at: Loc, p: &Self::P) -> Result<()>;
    fn ground_destroy(&mut self, item: &Self::G) -> Result<()>;
    /// `PickupHandler.take(player, item)`.
    fn pickup(&mut self, p: &Self::P, item: &Self::G) -> Result<()>;
    fn kolodion_stage(&mut self, p: &Self::P) -> Result<i32>;
    fn set_kolodion_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    fn kolodion_boss(&mut self, p: &Self::P) -> Result<i32>;
    fn set_kolodion_boss(&mut self, p: &Self::P, boss: i32) -> Result<()>;
    fn magic_level(&mut self, p: &Self::P) -> Result<i32>;
    fn location_attribute(&mut self, p: &Self::P, key: &str) -> Result<Option<Loc>>;
    fn set_location_attribute(&mut self, p: &Self::P, key: &str, at: Loc) -> Result<()>;
    fn direction_attribute(&mut self, p: &Self::P, key: &str) -> Result<Option<Dir>>;
    fn set_direction_attribute(&mut self, p: &Self::P, key: &str, dir: Dir) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `AgilityHandler.walk(player, -1, start, end, Animation(anim), xp, message)`.
    fn agility_walk(
        &mut self,
        p: &Self::P,
        start: Loc,
        end: Loc,
        anim: i32,
        message: Option<&str>,
    ) -> Result<()>;
    fn default_animations(&mut self, p: &Self::P) -> Result<()>;
    fn sync(&mut self, p: &Self::P) -> Result<()>;
    fn in_zone(&mut self, p: &Self::P, name: &str) -> Result<bool>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// The KolodionSession extension of a player.
    fn session_of(&mut self, p: &Self::P) -> Result<Option<usize>>;
    fn set_session(&mut self, p: &Self::P, session: Option<usize>) -> Result<()>;
    /// An AbstractNPC's constructor `(id, loc)`.
    fn npc_new(&mut self, id: i32, at: Loc) -> Result<Self::N>;
    fn npc_id(&mut self, n: &Self::N) -> Result<i32>;
    /// `npc.getLocation()`.
    fn npc_location(&mut self, n: &Self::N) -> Result<Loc>;
    fn npc_walks(&mut self, n: &Self::N, walks: bool) -> Result<()>;
    fn npc_respawn(&mut self, n: &Self::N, respawn: bool) -> Result<()>;
    /// `super.init()` (AbstractNPC / NPC).
    fn npc_init(&mut self, n: &Self::N) -> Result<()>;
    /// `super.handleTickActions()`.
    fn npc_tick(&mut self, n: &Self::N) -> Result<()>;
    /// `super.startDeath(killer)`.
    fn npc_start_death(&mut self, n: &Self::N, killer: &Who<Self::P, Self::N>) -> Result<()>;
    /// MagicSwingHandler's `impact(entity, victim, state)`.
    fn magic_impact(&mut self, n: &Self::N, victim: &Who<Self::P, Self::N>) -> Result<()>;
    fn npc_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    /// `combatPulse.attack(player)`.
    fn npc_attack(&mut self, n: &Self::N, p: &Self::P) -> Result<()>;
    fn npc_is_attacking(&mut self, n: &Self::N) -> Result<bool>;
    fn npc_in_combat(&mut self, n: &Self::N) -> Result<bool>;
    fn npc_face_temporary(&mut self, n: &Self::N, p: &Self::P, ticks: i32) -> Result<()>;
    fn npc_clear(&mut self, n: &Self::N) -> Result<()>;
    /// `npc.animate(Animation.create(id))`.
    fn npc_animate(&mut self, n: &Self::N, id: i32) -> Result<()>;
    /// `getAnimator().forceAnimation(properties.getDeathAnimation())`.
    fn npc_death_animation(&mut self, n: &Self::N) -> Result<()>;
    fn npc_lock(&mut self, n: &Self::N) -> Result<()>;
    fn npc_unlock(&mut self, n: &Self::N) -> Result<()>;
    fn npc_pulse_clear(&mut self, n: &Self::N) -> Result<()>;
    fn npc_walk_reset(&mut self, n: &Self::N) -> Result<()>;
    fn npc_disabled_ticks(&mut self, n: &Self::N, ticks: i32) -> Result<()>;
    fn npc_animator_reset(&mut self, n: &Self::N) -> Result<()>;
    fn npc_full_restore(&mut self, n: &Self::N) -> Result<()>;
    fn npc_transform(&mut self, n: &Self::N, id: i32) -> Result<()>;
    /// `setSpell` and `setAutocastSpell` of `SpellBook.MODERN.getSpell(id)`.
    fn npc_spell(&mut self, n: &Self::N, spell: i32) -> Result<()>;
    /// `combatPulse.setStyle(CombatStyle.MAGIC)`.
    fn npc_style_magic(&mut self, n: &Self::N) -> Result<()>;
}

fn transform([x, y, z]: Loc, dx: i32, dy: i32) -> Loc {
    [x.wrapping_add(dx), y.wrapping_add(dy), z]
}

// --- GodType -------------------------------------------------------------

/// `GodType.hasAny(player)`.
pub fn has_any<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    for god in God::ALL {
        if h.has_item(p, god.cape())? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `GodType.getCape(player)`: the equipment or the inventory.
pub fn get_cape<H: Host>(h: &mut H, p: &H::P) -> Result<Option<God>> {
    for god in God::ALL {
        if h.equipment_contains(p, god.cape())? || h.inventory_contains(p, god.cape())? {
            return Ok(Some(god));
        }
    }
    Ok(None)
}

/// `isFriendly(player)`.
pub fn is_friendly<H: Host>(h: &mut H, god: God, p: &H::P) -> Result<bool> {
    h.equipment_contains(p, god.cape())
}

/// `GodType.pray(player, statue)`.
pub fn pray<H: Host>(h: &mut H, p: &H::P, god: God, statue: Loc) -> Result<()> {
    let chant = format!("You kneel and begin to chant to {}...", god.name());
    if has_any(h, p)? {
        h.lock(p, 3)?;
        h.animate(p, 645)?;
        h.message(p, &chant)?;
        h.message(p, "...but there is no response.")?;
        return Ok(());
    }
    h.dialogue(p, &[&chant])?;
    h.add_action(p, Action::Pray { god, statue })
}

/// A DialogueAction's `handle(player, buttonId)`.
pub fn action<H: Host>(h: &mut H, p: &H::P, action: &Action) -> Result<()> {
    match action {
        Action::Pool { dest, pool } => handle_pool(h, p, true, *dest, *pool),
        Action::Pray { god, statue } => {
            h.lock_forever(p)?;
            h.animate(p, 645)?;
            h.submit(Pulse::Pray {
                player: p.clone(),
                god: *god,
                statue: *statue,
            })
        }
    }
}

// --- MageArenaPlugin -----------------------------------------------------

/// `handle(player, node, option)`: by the node's id.
pub fn handle<H: Host>(h: &mut H, p: &H::P, target: &Target<H::G>, option: &str) -> Result<bool> {
    let id = match target {
        Target::Scenery(obj) => obj.id,
        Target::Ground { id, .. } | Target::Item { id } => *id,
    };
    if POOLS.contains(&id) || STATUES.contains(&id) {
        // `(Scenery) node`.
        let Target::Scenery(obj) = target else {
            return Err(Error::Cast);
        };
        if STATUES.contains(&id) {
            let god = God::for_object(id).ok_or(Error::Null)?;
            pray(h, p, god, obj.at)?;
            return Ok(true);
        }
        let dest = POOL_DESTINATIONS[(2879 - id) as usize];
        if h.kolodion_stage(p)? >= 2 {
            h.dialogue(
                p,
                &[
                    "You step into the pool of sparkling water. You feel energy rush",
                    "through your veins.",
                ],
            )?;
            h.add_action(p, Action::Pool { dest, pool: *obj })?;
            return Ok(true);
        }
        h.lock(p, 1)?;
        h.submit(Pulse::Pool {
            player: p.clone(),
            dest,
            pool: *obj,
        })?;
        return Ok(true);
    }
    if !CAPES.contains(&id) {
        return Ok(true);
    }
    // `GodType.forCape((Item) node)`: a scenery is no Item.
    if matches!(target, Target::Scenery(_)) {
        return Err(Error::Cast);
    }
    if option.to_lowercase() == "take" {
        // `(GroundItem) node`.
        let Target::Ground { item, .. } = target else {
            return Err(Error::Cast);
        };
        if has_any(h, p)? {
            h.ground_destroy(item)?;
            h.message(p, "You may only possess one sacred cape at a time.")?;
            h.message(p, "The conflicting powers of the capes drive them apart.")?;
        } else {
            h.pickup(p, item)?;
        }
        return Ok(true);
    }
    drop_cape(h, p, id)?;
    Ok(true)
}

fn drop_cape<H: Host>(h: &mut H, p: &H::P, id: i32) -> Result<()> {
    if let Some(god) = God::for_cape(id) {
        h.message(p, god.drop_message())?;
        h.inventory_remove(p, god.cape())?;
    }
    Ok(())
}

/// `isWalk(player, node)`: a ground item or a non-item.
pub fn is_walk<G>(target: &Target<G>) -> bool {
    !matches!(target, Target::Item { .. })
}

/// `getDestination(node, n)`: the player and the target's id and location.
pub fn destination<H: Host>(h: &mut H, p: &H::P, id: i32, at: Loc) -> Result<Option<Loc>> {
    match id {
        2878 => {
            let (dest, dir) = pool_destination(h.location(p)?);
            h.set_location_attribute(p, "mb-loc", dest)?;
            h.set_direction_attribute(p, "mb-dir", dir)?;
            Ok(Some(dest))
        }
        2873..=2875 => Ok(Some(transform(at, 0, -2))),
        _ => Ok(None),
    }
}

/// The pool 2878's `getDestination` from the player's location: the tile
/// ("mb-loc") and the direction ("mb-dir") of the step into it.
pub fn pool_destination([x, y, _]: Loc) -> (Loc, Dir) {
    if y <= 4718 {
        ([2542, 4718, 0], Dir::North)
    } else if y == 4722 {
        ([2542, 4722, 0], Dir::South)
    } else if x <= 2541 {
        ([2540, 4720, 0], Dir::East)
    } else {
        ([2544, 4720, 0], Dir::West)
    }
}

/// `handlePool(player, enter, dest, object)`.
pub fn handle_pool<H: Host>(h: &mut H, p: &H::P, enter: bool, dest: Loc, pool: Obj) -> Result<()> {
    let here = h.location(p)?;
    let start = h.location_attribute(p, "mb-loc")?.unwrap_or(here);
    let dir = h.direction_attribute(p, "mb-dir")?.unwrap_or(Dir::North);
    let (dx, dy) = dir.delta();
    let end = transform(h.location(p)?, dx, dy);
    // "mc-loc": the original's key; "mb-loc" stays.
    h.remove_attribute(p, "mc-loc")?;
    h.remove_attribute(p, "mb-dir")?;
    if enter {
        let middle = if pool.id == 2879 {
            [2509, 4687, 0]
        } else {
            [2542, 4720, 0]
        };
        h.lock_forever(p)?;
        h.agility_walk(p, start, middle, 1426, None)?;
        return h.submit(Pulse::Enter {
            player: p.clone(),
            middle,
            dest,
            counter: 0,
        });
    }
    h.message(p, "You step into the pool.")?;
    h.agility_walk(p, start, end, 1426, Some("Your boots get wet."))?;
    h.submit(Pulse::Wet {
        player: p.clone(),
        start,
    })
}

// --- MageArenaZone ---------------------------------------------------------

/// `leave(e, logout)` of a player (another entity: `super.leave`, true).
pub fn zone_leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<bool> {
    if !logout {
        h.submit(Pulse::Leave { player: p.clone() })?;
        return Ok(true);
    }
    if let Some(s) = h.session_of(p)? {
        session_close(h, s)?;
    }
    if h.session_of(p)?.is_some() {
        h.set_location(p, [2540, 4717, 0])?;
    }
    Ok(true)
}

/// `continueAttack(e, target, style, message)`.
pub fn continue_attack<H: Host>(
    h: &mut H,
    attacker: &Who<H::P, H::N>,
    target: &Who<H::P, H::N>,
    style: Style,
) -> Result<bool> {
    if style != Style::Magic {
        return Ok(false);
    }
    if let Who::Player(t) = target
        && h.session_of(t)?.is_some()
    {
        let kolodion = match attacker {
            Who::Npc(n) => kolodion_index(h, n).is_some(),
            Who::Player(_) => false,
        };
        if !kolodion {
            return Ok(false);
        }
    }
    Ok(true)
}

// --- KolodionSession -------------------------------------------------------

/// `new KolodionNPC(id, loc, session)`.
pub fn kolodion_construct<H: Host>(
    h: &mut H,
    id: i32,
    at: Loc,
    session: Option<usize>,
) -> Result<H::N> {
    let n = h.npc_new(id, at)?;
    h.npc_walks(&n, true)?;
    h.npc_respawn(&n, false)?;
    h.state().kolodions.push((
        n.clone(),
        Kolodion {
            session,
            form: Form::for_id(id),
            commenced: false,
        },
    ));
    Ok(n)
}

/// `new MageArenaNPC(id, loc)`.
pub fn mage_construct<H: Host>(h: &mut H, id: i32, at: Loc) -> Result<H::N> {
    let n = h.npc_new(id, at)?;
    h.npc_walks(&n, true)?;
    Ok(n)
}

/// `KolodionSession.create(player)`.
pub fn session_create<H: Host>(h: &mut H, p: &H::P) -> Result<usize> {
    let boss = h.kolodion_boss(p)?;
    let form = *Form::ALL.get(boss as usize).ok_or(Error::Index)?;
    let index = h.state().sessions.len();
    let n = kolodion_construct(h, form.npc(), KOLODION_SPAWN, Some(index))?;
    h.state().sessions.push(Session {
        player: p.clone(),
        kolodion: n,
    });
    h.set_session(p, Some(index))?;
    Ok(index)
}

fn session<H: Host>(h: &mut H, s: usize) -> Result<Session<H::P, H::N>> {
    h.state().sessions.get(s).cloned().ok_or(Error::Null)
}

fn kolodion_index<H: Host>(h: &mut H, n: &H::N) -> Option<usize> {
    h.state().kolodions.iter().position(|(k, _)| k == n)
}

fn kolodion<'a, H: Host>(h: &'a mut H, n: &H::N) -> Result<&'a mut Kolodion> {
    let at = kolodion_index(h, n).ok_or(Error::Null)?;
    Ok(&mut h.state().kolodions[at].1)
}

/// `start()`.
pub fn session_start<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let session_ = session(h, s)?;
    let form = kolodion(h, &session_.kolodion)?.form.ok_or(Error::Null)?;
    if form.ordinal() > 0 {
        kolodion_init(h, &session_.kolodion)?;
        h.npc_chat(&session_.kolodion, "Let us continue with our battle.")?;
        h.npc_attack(&session_.kolodion, &session_.player)?;
        h.unlock(&session_.player)?;
        return h.animator_reset(&session_.player);
    }
    h.submit(Pulse::Session {
        session: s,
        count: 0,
    })
}

/// `close()`.
pub fn session_close<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let session_ = session(h, s)?;
    h.npc_clear(&session_.kolodion)?;
    h.set_session(&session_.player, None)
}

// --- KolodionNPC -------------------------------------------------------------

/// `init()`: `super.init()`, then `setRandomSpell()`.
pub fn kolodion_init<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    h.npc_init(n)?;
    set_random_spell(h, n)
}

/// `setRandomSpell()`.
pub fn set_random_spell<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    let draw = h.random(GOD_SPELLS.len() as i32)?;
    let spell = *GOD_SPELLS.get(draw as usize).ok_or(Error::Index)?;
    h.npc_spell(n, spell)
}

/// `handleTickActions()`.
pub fn kolodion_tick<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    h.npc_tick(n)?;
    let Some(s) = kolodion(h, n)?.session else {
        return Ok(());
    };
    let session_ = session(h, s)?;
    if !h.is_active(&session_.player)? {
        return h.npc_clear(n);
    }
    if kolodion(h, n)?.commenced && !h.npc_is_attacking(n)? {
        h.npc_attack(n, &session_.player)?;
    }
    Ok(())
}

/// `startDeath(killer)`.
pub fn kolodion_start_death<H: Host>(h: &mut H, n: &H::N, killer: &Who<H::P, H::N>) -> Result<()> {
    let s = kolodion(h, n)?.session.ok_or(Error::Null)?;
    let session_ = session(h, s)?;
    if *killer == Who::Player(session_.player.clone()) {
        let form = kolodion(h, n)?.form.ok_or(Error::Null)?;
        return form_transform(h, form, n, &session_.player);
    }
    h.npc_start_death(n, killer)
}

/// The swing handler's `impact(entity, victim, state)`.
pub fn kolodion_impact<H: Host>(h: &mut H, n: &H::N, victim: &Who<H::P, H::N>) -> Result<()> {
    h.magic_impact(n, victim)?;
    if h.random(10)? < 4 {
        set_random_spell(h, n)?;
    }
    Ok(())
}

/// `isAttackable(entity, style, message)`.
pub fn kolodion_attackable<H: Host>(
    h: &mut H,
    n: &H::N,
    entity: &Who<H::P, H::N>,
    style: Style,
) -> Result<bool> {
    if style != Style::Magic {
        return Ok(false);
    }
    let Some(s) = kolodion(h, n)?.session else {
        return Ok(false);
    };
    let session_ = session(h, s)?;
    Ok(*entity == Who::Player(session_.player))
}

/// `canSelectTarget(target)`.
pub fn kolodion_can_select<H: Host>(h: &mut H, n: &H::N, target: &Who<H::P, H::N>) -> Result<bool> {
    if let Who::Player(p) = target {
        let s = kolodion(h, n)?.session.ok_or(Error::Null)?;
        if session(h, s)?.player != *p {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `KolodionType.transform(kolodion, player)`.
pub fn form_transform<H: Host>(h: &mut H, form: Form, n: &H::N, p: &H::P) -> Result<()> {
    let next = form.next()?;
    h.npc_lock(n)?;
    h.npc_pulse_clear(n)?;
    h.npc_walk_reset(n)?;
    h.npc_disabled_ticks(n, 50)?;
    h.set_kolodion_boss(p, next.ordinal())?;
    if next == Form::End {
        h.lock_forever(p)?;
    }
    h.lock(p, 2)?;
    h.submit(Pulse::Transform {
        kolodion: n.clone(),
        player: p.clone(),
        form: next,
        counter: 0,
    })
}

// --- MageArenaNPC -------------------------------------------------------------

/// `init()`.
pub fn mage_init<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    h.npc_init(n)?;
    let id = h.npc_id(n)?;
    let god = God::for_npc(id).ok_or(Error::Null)?;
    h.npc_spell(n, 41 + god.ordinal())?;
    h.npc_style_magic(n)
}

/// `handleTickActions()`.
pub fn mage_tick<H: Host>(h: &mut H, n: &H::N) -> Result<()> {
    h.npc_tick(n)?;
    let id = h.npc_id(n)?;
    let god = God::for_npc(id).ok_or(Error::Null);
    if h.npc_is_attacking(n)? && h.random(20)? < 6 {
        h.npc_chat(n, &format!("Feel the wrath of {}.", god?.name()))?;
    } else if h.npc_in_combat(n)? && h.random(60)? < 10 {
        h.npc_chat(n, &format!("Hail {}!", god?.name()))?;
    }
    Ok(())
}

/// `canSelectTarget(target)`.
pub fn mage_can_select<H: Host>(h: &mut H, n: &H::N, target: &Who<H::P, H::N>) -> Result<bool> {
    if let Who::Player(p) = target {
        let id = h.npc_id(n)?;
        let god = God::for_npc(id).ok_or(Error::Null)?;
        if is_friendly(h, god, p)? {
            return Ok(false);
        }
        if h.in_zone(p, ZONE_NAME)? && h.session_of(p)?.is_some() {
            return Ok(false);
        }
    }
    Ok(true)
}

// --- the pulses ------------------------------------------------------------------

/// A pulse's `pulse()`: true when done.
pub fn pulse<H: Host>(h: &mut H, pulse: &mut Pulse<H::P, H::N>) -> Result<bool> {
    match pulse {
        Pulse::Pool { player, dest, pool } => {
            let (player, dest, pool) = (player.clone(), *dest, *pool);
            handle_pool(h, &player, false, dest, pool)?;
            Ok(true)
        }
        Pulse::Enter {
            player,
            middle,
            dest,
            counter,
        } => {
            *counter = counter.wrapping_add(1);
            match *counter {
                3 => h.positioned_graphic(player, 68, 1, 0, *middle)?,
                4 => {
                    h.unlock(player)?;
                    h.teleport(player, *dest)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Pulse::Wet { player, start } => {
            h.default_animations(player)?;
            h.sync(player)?;
            h.teleport(player, *start)?;
            Ok(true)
        }
        Pulse::Pray {
            player,
            god,
            statue,
        } => {
            let at = transform(*statue, 0, -1);
            if !h.ground_exists(god.cape(), at, player)? {
                h.ground_create(god.cape(), at, player)?;
            }
            h.positioned_graphic(player, 86, 0, 0, at)?;
            h.unlock(player)?;
            Ok(true)
        }
        Pulse::Leave { player } => {
            if !h.in_zone(player, ZONE_NAME)?
                && let Some(s) = h.session_of(player)?
            {
                session_close(h, s)?;
            }
            Ok(true)
        }
        Pulse::Session { session: s, count } => {
            let session_ = session(h, *s)?;
            *count = count.wrapping_add(1);
            match *count {
                3 => h.animator_reset(&session_.player)?,
                5 => h.positioned_graphic(&session_.player, 86, 1, 0, KOLODION_SPAWN)?,
                6 => {
                    kolodion_init(h, &session_.kolodion)?;
                    h.npc_face_temporary(&session_.kolodion, &session_.player, 1)?;
                }
                7 => h.npc_chat(&session_.kolodion, "You must prove yourself... now!")?,
                9 => {
                    h.unlock(&session_.player)?;
                    kolodion(h, &session_.kolodion)?.commenced = true;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Pulse::Transform {
            kolodion: n,
            player,
            form,
            counter,
        } => {
            *counter = counter.wrapping_add(1);
            let (n, player, form) = (n.clone(), player.clone(), *form);
            match *counter {
                1 => {
                    if form != Form::Ghost {
                        h.npc_death_animation(&n)?;
                    }
                }
                3 => {
                    if form == Form::Ghost {
                        h.npc_death_animation(&n)?;
                    }
                }
                4 => {
                    let at = h.npc_location(&n)?;
                    h.positioned_graphic(&player, form.graphic(), 0, 0, at)?;
                    if let Some(anim) = form.appear_animation() {
                        h.npc_animate(&n, anim)?;
                    }
                }
                5 => {
                    h.npc_unlock(&n)?;
                    h.npc_animator_reset(&n)?;
                    h.npc_full_restore(&n)?;
                    kolodion(h, &n)?.form = Some(form);
                    h.npc_transform(&n, form.npc())?;
                    h.npc_disabled_ticks(&n, 1)?;
                    if form != Form::End {
                        h.npc_attack(&n, &player)?;
                    }
                }
                6 => {
                    if let Some(text) = form.appear_message() {
                        h.npc_chat(&n, text)?;
                    }
                    return Ok(form != Form::End);
                }
                7 => {
                    h.unlock(&player)?;
                    h.set_kolodion_stage(&player, 2)?;
                    h.teleport(&player, [2540, 4717, 0])?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
    }
}

// --- the dialogues ------------------------------------------------------------

/// A dialogue plugin's instance: its key (905, 903 or 904), stage, NPC and
/// ChamberGuardianDialogue's god.
#[derive(Debug, Clone, PartialEq)]
pub struct Dialogue<N> {
    pub key: i32,
    pub stage: i32,
    pub npc: Option<N>,
    pub god: Option<God>,
}

impl<N> Dialogue<N> {
    pub fn new(key: i32) -> Self {
        Self {
            key,
            stage: 0,
            npc: None,
            god: None,
        }
    }
}

fn npc_of<N: Clone>(d: &Dialogue<N>) -> Result<N> {
    d.npc.clone().ok_or(Error::Null)
}

/// `open(args)`: `npc = (NPC) args[0]`.
pub fn dialogue_open<H: Host>(
    h: &mut H,
    p: &H::P,
    d: &mut Dialogue<H::N>,
    npc: Option<H::N>,
) -> Result<bool> {
    d.npc = Some(npc.ok_or(Error::Index)?);
    let stage = h.kolodion_stage(p)?;
    match d.key {
        KOLODION_DIALOGUE => {
            if stage == 1 {
                h.player_says(p, &["Hi."])?;
            } else if stage >= 2 {
                h.player_says(p, &["Hello, Kolodion."])?;
            } else {
                h.player_says(p, &["Hello there. What is this place?"])?;
            }
            Ok(true)
        }
        LUNDAIL_DIALOGUE => {
            let n = npc_of(d)?;
            h.npc_says(p, &n, &["Hello sir."])?;
            d.stage = 1;
            Ok(true)
        }
        GUARDIAN_DIALOGUE => {
            if stage == 3 {
                h.player_says(p, &["Hello again."])?;
            } else if stage >= 2 {
                let n = npc_of(d)?;
                h.npc_says(p, &n, &["Hello adventurer, have you made your choice?"])?;
            } else {
                let n = npc_of(d)?;
                h.npc_says(p, &n, &["YOU SHOULD NOT BE IN HERE!"])?;
            }
            Ok(true)
        }
        other => Err(Error::Binding(format!("no mage arena dialogue {other}"))),
    }
}

/// `handle(interfaceId, buttonId)`.
pub fn dialogue_handle<H: Host>(
    h: &mut H,
    p: &H::P,
    d: &mut Dialogue<H::N>,
    button: i32,
) -> Result<bool> {
    match d.key {
        KOLODION_DIALOGUE => kolodion_handle(h, p, d, button),
        LUNDAIL_DIALOGUE => lundail_handle(h, p, d, button),
        GUARDIAN_DIALOGUE => guardian_handle(h, p, d, button),
        other => Err(Error::Binding(format!("no mage arena dialogue {other}"))),
    }
}

fn says<H: Host>(h: &mut H, p: &H::P, d: &Dialogue<H::N>, lines: &[&str]) -> Result<()> {
    let n = npc_of(d)?;
    h.npc_says(p, &n, lines)
}

fn kolodion_handle<H: Host>(
    h: &mut H,
    p: &H::P,
    d: &mut Dialogue<H::N>,
    button: i32,
) -> Result<bool> {
    let stage = h.kolodion_stage(p)?;
    if stage == 1 {
        match d.stage {
            0 => {
                says(
                    h,
                    p,
                    d,
                    &[
                        "You return, young conjurer. You obviously have a",
                        "taste for the dark side of magic.",
                    ],
                )?;
                d.stage += 1;
            }
            1 => {
                start_fight(h, p, d)?;
                h.end(p)?;
            }
            _ => {}
        }
        return Ok(true);
    }
    if stage == 3 {
        match d.stage {
            0 => {
                says(
                    h,
                    p,
                    d,
                    &["Hey there, how are you? Are you enjoying the", "bloodshed?"],
                )?;
                d.stage += 1;
            }
            1 => {
                h.player_says(p, &["I think I've had enough for now."])?;
                d.stage += 1;
            }
            2 => {
                says(
                    h,
                    p,
                    d,
                    &[
                        "A shame. You're a good battle mage. I hope",
                        "to see you soon.",
                    ],
                )?;
                d.stage += 1;
            }
            3 => h.end(p)?,
            _ => {}
        }
        return Ok(true);
    } else if stage >= 2 {
        match d.stage {
            0 => {
                says(h, p, d, &["Hello, you mage. You're a tough one."])?;
                d.stage += 1;
            }
            1 => {
                h.player_says(p, &["What now?"])?;
                d.stage += 1;
            }
            2 => {
                says(
                    h,
                    p,
                    d,
                    &[
                        "Step into the magic pool. It will take you to a chamber.",
                        "There, you must decide which god you will represent in",
                        "the arena.",
                    ],
                )?;
                d.stage += 1;
            }
            3 => {
                h.player_says(p, &["Thanks, Kolodion."])?;
                d.stage += 1;
            }
            4 => {
                says(h, p, d, &["That's what I'm here for."])?;
                d.stage += 1;
            }
            5 => h.end(p)?,
            _ => {}
        }
        return Ok(true);
    }
    match d.stage {
        0 => {
            if h.magic_level(p)? < 60 {
                says(
                    h,
                    p,
                    d,
                    &[
                        "Do not waste my time with trivial questions. I am the",
                        "Great Kolodion, master of battle magic. I have an arena",
                        "to run.",
                    ],
                )?;
                d.stage += 1;
            } else {
                let name = h.server_name()?;
                let last = format!("{name} to fight here.");
                says(
                    h,
                    p,
                    d,
                    &[
                        "I am the great Kolodion, master of battle magic, and",
                        "this is my battle arena. Top wizards travel from all over",
                        &last,
                    ],
                )?;
                d.stage = 4;
            }
        }
        1 => {
            h.player_says(p, &["Can I enter?"])?;
            d.stage += 1;
        }
        2 => {
            says(h, p, d, &["Hah! A wizard of your level? Don't be absurd."])?;
            d.stage += 1;
        }
        3 => h.end(p)?,
        4 => {
            h.options(
                p,
                &[
                    "Can I fight here?",
                    "What's the point of that?",
                    "That's barbaric!",
                ],
            )?;
            d.stage += 1;
        }
        5 => match button {
            1 => {
                h.player_says(p, &["Can I fight here?"])?;
                d.stage = 10;
            }
            2 => {
                h.player_says(p, &["What's the point of that?"])?;
                d.stage = 20;
            }
            3 => {
                h.player_says(p, &["That's barbaric!"])?;
                d.stage = 30;
            }
            _ => {}
        },
        10 => {
            says(
                h,
                p,
                d,
                &[
                    "My arena is open to any high level wizard, but this is",
                    "no game. Many wizards fall in this arena, never to rise",
                    "again. The strongest mages have been destroyed.",
                ],
            )?;
            d.stage += 1;
        }
        11 => {
            says(h, p, d, &["If you're sure you want in?"])?;
            d.stage += 1;
        }
        12 => {
            h.options(p, &["Yes indeedy.", "No I don't."])?;
            d.stage += 1;
        }
        13 => match button {
            1 => {
                h.player_says(p, &["Yes indeedy."])?;
                d.stage += 1;
            }
            2 => h.end(p)?,
            _ => {}
        },
        14 => {
            says(
                h,
                p,
                d,
                &["Good, good. You have a healthy sense of competition."],
            )?;
            d.stage += 1;
        }
        15 => {
            let name = h.server_name()?;
            let last = format!("amongst the most powerful in all of {name}.");
            says(
                h,
                p,
                d,
                &[
                    "Remember, traveller - in my arena, hand-to-hand",
                    "combat is useless. Your strength will diminish as you",
                    "enter the arena, but the spells you can learn are",
                    &last,
                ],
            )?;
            d.stage += 1;
        }
        16 => {
            says(h, p, d, &["Before I can accept you in, we must duel."])?;
            d.stage += 1;
        }
        17 => {
            h.options(p, &["Okay, let's fight.", "No thanks."])?;
            d.stage += 1;
        }
        18 => match button {
            1 => {
                h.player_says(p, &["Okay, let's fight."])?;
                d.stage += 1;
            }
            2 => h.end(p)?,
            _ => {}
        },
        19 => {
            says(h, p, d, &["I must first check that you are up to scratch."])?;
            d.stage = 40;
        }
        40 => {
            h.player_says(p, &["You don't need to worry about that."])?;
            d.stage += 1;
        }
        41 => {
            says(
                h,
                p,
                d,
                &[
                    "Not just any magician can enter - only the most",
                    "powerful and most feared. Before you can use the",
                    "power of this arena, you must prove yourself against",
                    "me.",
                ],
            )?;
            d.stage += 1;
        }
        42 => {
            start_fight(h, p, d)?;
            h.end(p)?;
        }
        20 => {
            let name = h.server_name()?;
            let last = format!("mage in all of {name}!");
            says(h, p, d, &["They want to crown themselves the best", &last])?;
            d.stage = 30;
        }
        30 => h.end(p)?,
        _ => {}
    }
    Ok(true)
}

/// KolodionDialogue's `startFight(player)`.
fn start_fight<H: Host>(h: &mut H, p: &H::P, d: &Dialogue<H::N>) -> Result<()> {
    h.set_kolodion_stage(p, 1)?;
    h.lock_forever(p)?;
    let n = npc_of(d)?;
    h.npc_animate(&n, 811)?;
    h.teleport_delayed(p, [3105, 3934, 0], 3)?;
    h.visualize(p, 1816, 301, 100)?;
    let s = session_create(h, p)?;
    session_start(h, s)
}

fn lundail_handle<H: Host>(
    h: &mut H,
    p: &H::P,
    d: &mut Dialogue<H::N>,
    button: i32,
) -> Result<bool> {
    match d.stage {
        1 => {
            says(h, p, d, &["How can I help you, brave adventurer?"])?;
            d.stage += 1;
        }
        2 => {
            h.options(
                p,
                &[
                    "What are you selling?",
                    "What's that big old building above us?",
                ],
            )?;
            d.stage += 1;
        }
        3 => match button {
            1 => {
                h.player_says(p, &["What are you selling?"])?;
                d.stage = 10;
            }
            2 => {
                h.player_says(p, &["What's that big old building above us?"])?;
                d.stage = 20;
            }
            _ => {}
        },
        10 => {
            says(
                h,
                p,
                d,
                &[
                    "I sell rune stones. I've got some good stuff, some really",
                    "powerful little rocks. Take a look.",
                ],
            )?;
            d.stage += 1;
        }
        11 => {
            let n = npc_of(d)?;
            h.open_shop(&n, p)?;
            h.end(p)?;
        }
        20 => {
            let name = h.server_name()?;
            let last = format!("come from all over {name} to compete in the arena.");
            says(
                h,
                p,
                d,
                &["That, my friend is the mage battle arena. Top mages", &last],
            )?;
            d.stage += 1;
        }
        21 => {
            h.player_says(p, &["Wow."])?;
            d.stage += 1;
        }
        22 => {
            says(h, p, d, &["Few return, most get fried, hence the smell."])?;
            d.stage += 1;
        }
        23 => {
            h.player_says(p, &["Hmmm... I did notice."])?;
            d.stage += 1;
        }
        24 => h.end(p)?,
        _ => {}
    }
    Ok(true)
}

fn guardian_handle<H: Host>(
    h: &mut H,
    p: &H::P,
    d: &mut Dialogue<H::N>,
    button: i32,
) -> Result<bool> {
    let stage = h.kolodion_stage(p)?;
    if stage == 3 {
        match d.stage {
            0 => {
                says(
                    h,
                    p,
                    d,
                    &["Hello adventurer, are you looking for another staff?"],
                )?;
                d.stage += 1;
            }
            1 => {
                h.options(p, &["What do you have to offer?", "No thanks."])?;
                d.stage += 1;
            }
            2 => match button {
                1 => {
                    h.end(p)?;
                    let n = npc_of(d)?;
                    h.open_shop(&n, p)?;
                }
                2 => {
                    h.player_says(p, &["No thanks."])?;
                    d.stage += 1;
                }
                _ => {}
            },
            3 => {
                says(h, p, d, &["Well let me know if you need one."])?;
                d.stage += 1;
            }
            4 => h.end(p)?,
            _ => {}
        }
        return Ok(true);
    } else if stage >= 2 {
        match d.stage {
            0 => {
                d.god = get_cape(h, p)?;
                if d.god.is_none() {
                    h.player_says(p, &["Sorry, I'm still looking."])?;
                    d.stage += 1;
                } else {
                    h.player_says(p, &["I have."])?;
                    d.stage += 2;
                }
            }
            1 => h.end(p)?,
            2 => {
                says(
                    h,
                    p,
                    d,
                    &[
                        "Good, good, I hope you have chosen well. I will now",
                        "present you with a magic staff. This, along with the",
                        "cape awarded to you by your chosen god, are all the",
                        "weapons and armour you will need here.",
                    ],
                )?;
                d.stage += 1;
            }
            3 => {
                let god = d.god.ok_or(Error::Null)?;
                if !h.has_space_for(p, god.staff())? {
                    h.player_says(p, &["Sorry, I don't have enough inventory space."])?;
                    d.stage = 1;
                    return Ok(true);
                }
                if h.inventory_contains(p, god.cape())? || h.equipment_contains(p, god.cape())? {
                    d.stage += 1;
                    h.inventory_add(p, god.staff())?;
                    h.set_kolodion_stage(p, 3)?;
                    h.item_message(
                        p,
                        god.staff(),
                        "The guardian hands you an ornate magic staff.",
                    )?;
                } else {
                    h.end(p)?;
                }
            }
            4 => h.end(p)?,
            _ => {}
        }
        return Ok(true);
    }
    h.end(p)?;
    Ok(true)
}
