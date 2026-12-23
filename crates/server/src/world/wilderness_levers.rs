//! The Wilderness levers: `WildernessLeverPlugin` (its `LeverSets`, the
//! Ardougne/Edgeville levers 1814/1815, the Mage Bank's 5959/5960 and the
//! Mage Arena's 9706/9707, `pullLever` and its two-tick pulse, and the
//! `LeverDialogue` it defines), `WildernessPlugin.KBDPlugin` (the King
//! Black Dragon lair's levers 1816/1817 and its ladders 1765/1766, whose
//! `newInstance` WildernessPlugin's calls), and `WildernessGateHandler` (the
//! deep-wilderness gates 1596/1597, `enterDeepWilderness` and its
//! `GateDialogue`, which the Ardougne lever's dialogue opens when the world
//! enables the enhanced deep wilderness).
//!
//! Differential corpus: `fixtures/wilderness-levers`
//! (oracle/wilderness-levers), replayed by `tests/wilderness_levers.rs`
//! over these functions with the oracle's declared state. Every outside
//! call is a [`Host`] method.

/// The option handler classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// `WildernessLeverPlugin`.
    Lever,
    /// `WildernessPlugin.KBDPlugin`.
    Kbd,
}
impl Class {
    pub const ALL: [Class; 2] = [Class::Lever, Class::Kbd];
    /// The handler's class name.
    pub fn class(self) -> &'static str {
        match self {
            Class::Lever => LEVER_CLASS,
            Class::Kbd => KBD_CLASS,
        }
    }
    /// The scanned class whose `newInstance` makes these registrations:
    /// KBDPlugin's are made by WildernessPlugin's (`new
    /// KBDPlugin().newInstance(arg)`, before WildernessPlugin's own lines).
    pub fn scanned(self) -> &'static str {
        match self {
            Class::Lever => LEVER_CLASS,
            Class::Kbd => WILDERNESS_CLASS,
        }
    }
    /// `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key,
    /// this)` lines, in its order.
    pub fn keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::Lever => &[
                (1814, "option:pull"),
                (1815, "option:pull"),
                (5959, "option:pull"),
                (5960, "option:pull"),
                (9706, "option:pull"),
                (9707, "option:pull"),
            ],
            Class::Kbd => &[
                (KBD_LADDER_DOWN, "option:climb-down"),
                (KBD_LADDER_UP, "option:climb-up"),
                (KBD_LEVER_IN, "option:pull"),
                (KBD_LEVER_OUT, "option:pull"),
            ],
        }
    }
    /// The class by its name.
    pub fn of_class(class: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == class)
    }
}

/// WildernessPlugin's own `newInstance` lines, after KBDPlugin's: its
/// handler is not ported (the live world leaves these pairs to the door
/// claims' refusal by name).
pub const WILDERNESS_OWN_KEYS: [(i32, &str); 6] = [
    (37749, "option:go-through"),
    (37928, "option:go-through"),
    (37929, "option:go-through"),
    (38811, "option:go-through"),
    (39191, "option:climb-up"),
    (39188, "option:open"),
];

pub const LEVER_CLASS: &str = "content.region.kandarin.ardougne.handlers.WildernessLeverPlugin";
pub const KBD_CLASS: &str = "content.region.wilderness.handlers.WildernessPlugin$KBDPlugin";
pub const WILDERNESS_CLASS: &str = "content.region.wilderness.handlers.WildernessPlugin";
/// `LeverDialogue`, defined by WildernessLeverPlugin's `newInstance`
/// (`ClassScanner.definePlugin(new LeverDialogue())`).
pub const LEVER_DIALOGUE_CLASS: &str =
    "content.region.kandarin.ardougne.handlers.WildernessLeverPlugin$LeverDialogue";
/// `DialogueInterpreter.getDialogueKey("wilderness-lever")`.
pub const LEVER_DIALOGUE_NAME: &str = "wilderness-lever";
pub const GATE_CLASS: &str = "content.region.wilderness.handlers.WildernessGateHandler";
/// `WildernessGateHandler.defineListeners`' lambda (`::handleGate`).
pub const GATE_LAMBDA: &str =
    "content.region.wilderness.handlers.WildernessGateHandler$defineListeners$1";
pub const GATE_DIALOGUE_CLASS: &str =
    "content.region.wilderness.handlers.WildernessGateHandler$GateDialogue";
/// `WildernessGateHandler.gates`, in its order.
pub const GATES: [i32; 2] = [1597, 1596];
/// `IntType.SCENERY.ordinal`.
pub const SCENERY: i32 = 1;

/// `PULL_ANIMATION`, the arena's animation, the transform id and its ticks.
pub const PULL_ANIMATION: i32 = 2140;
pub const ARENA_ANIMATION: i32 = 2142;
pub const PULLED_LEVER: i32 = 1817;
pub const PULLED_TICKS: i32 = 2;
/// `Sounds.LEVER_2400` and `Audio.defaultAudioRadius`.
pub const LEVER_SOUND: i32 = 2400;
pub const AUDIO_RADIUS: i32 = 8;
/// `TeleportManager.WILDY_TELEPORT`.
pub const WILDY_TELEPORT: i32 = crate::world::teleport::WILDY_TELEPORT;
/// Kolodion, who refuses 9706 to a player who has not beaten him.
pub const KOLODION: i32 = 905;
/// `MapDistance.RENDERING`: `withinDistance(other)`'s default.
pub const RENDERING: i32 = 15;
/// The KBD lair's ladders and levers.
pub const KBD_LADDER_DOWN: i32 = 1765;
pub const KBD_LADDER_UP: i32 = 1766;
pub const KBD_LEVER_IN: i32 = 1816;
pub const KBD_LEVER_OUT: i32 = 1817;
/// `KBDPlugin.LOCATIONS`.
pub const KBD_LOCATIONS: [[i32; 3]; 7] = [
    [3017, 3849, 0],
    [3069, 10257, 0],
    [3069, 3856, 0],
    [3017, 3850, 0],
    [2272, 4680, 0],
    [3067, 10253, 0],
    [3069, 10256, 0],
];
/// `ClimbActionHandler.climb`'s `new Animation(827)` and `(828)`.
pub const CLIMB_DOWN: i32 = 827;
pub const CLIMB_UP: i32 = 828;
/// The ticks of KBDPlugin's second message (`sendMessage(message, 5)`).
pub const KBD_MESSAGE_TICKS: i32 = 5;

/// `ServerConstants.ENHANCED_DEEP_WILDERNESS`'s gate: north of this y.
pub const DEEP_GATE_ABOVE: i32 = 3890;
/// `/save:skip-deep-wilderness-warning`.
pub const SKIP_WARNING: &str = "/save:skip-deep-wilderness-warning";
/// `END_DIALOGUE` (core.tools.DialogueConst).
pub const END_DIALOGUE: i32 = 1_000_000;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A scenery: the option's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: i32,
    pub location: [i32; 3],
    pub rotation: i32,
}

/// `WildernessLeverPlugin.LeverSets`, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeverSet {
    Ardy,
    MageBank,
    Arena,
}
impl LeverSet {
    pub const ALL: [LeverSet; 3] = [LeverSet::Ardy, LeverSet::MageBank, LeverSet::Arena];
    /// The constant's name.
    pub fn name(self) -> &'static str {
        match self {
            LeverSet::Ardy => "ARDY",
            LeverSet::MageBank => "MAGE_BANK",
            LeverSet::Arena => "ARENA",
        }
    }
    /// The set's `name` (the messages').
    pub fn place(self) -> &'static str {
        match self {
            LeverSet::Ardy => "wilderness",
            LeverSet::MageBank => "mage's cave",
            LeverSet::Arena => "arena",
        }
    }
    /// `getIds()`.
    pub fn ids(self) -> [i32; 2] {
        match self {
            LeverSet::Ardy => [1814, 1815],
            LeverSet::MageBank => [5959, 5960],
            LeverSet::Arena => [9706, 9707],
        }
    }
    /// `getLocations()`.
    pub fn locations(self) -> [[i32; 3]; 2] {
        match self {
            LeverSet::Ardy => [[2561, 3311, 0], [3154, 3923, 0]],
            LeverSet::MageBank => [[3090, 3956, 0], [2539, 4712, 0]],
            LeverSet::Arena => [[3105, 3956, 0], [3105, 3951, 0]],
        }
    }
    /// `forId(id)`: null for an id of no set.
    pub fn for_id(id: i32) -> Option<LeverSet> {
        LeverSet::ALL.into_iter().find(|s| s.ids().contains(&id))
    }
    /// `getIndex(id)`.
    pub fn index(self, id: i32) -> i32 {
        self.ids()
            .iter()
            .position(|i| *i == id)
            .map_or(-1, |i| i as i32)
    }
    /// `getLocation(index)`: the other end.
    pub fn location(self, index: i32) -> [i32; 3] {
        self.locations()[if index == 0 { 1 } else { 0 }]
    }
    /// `getId(index)`: an index out of the array throws.
    pub fn id(self, index: i32) -> Result<i32> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.ids().get(i).copied())
            .ok_or_else(|| Error::Binding(format!("ArrayIndexOutOfBoundsException: {index}")))
    }
    /// `getAnimation()`.
    pub fn animation(self) -> i32 {
        match self {
            LeverSet::Arena => ARENA_ANIMATION,
            _ => PULL_ANIMATION,
        }
    }
    /// `getTransformId()`.
    pub fn transform(self) -> i32 {
        match self {
            LeverSet::Arena => -1,
            _ => PULLED_LEVER,
        }
    }
    /// The constant by its name.
    pub fn of_name(name: &str) -> Option<LeverSet> {
        LeverSet::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// A pulse these classes submit to the world pulser, with what it captured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pulse {
    /// `pullLever`'s `new Pulse(2, player)`: the set and the index.
    Lever(LeverSet, i32),
}

/// What `enterDeepWilderness`'s callback does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callback {
    /// WildernessGateHandler's local `enter`: the door walk through the
    /// gate, then the deep wilderness flag.
    Gate(Node),
    /// LeverDialogue's lambda: `lever.pull(player, lever.getIndex(id),
    /// true)`.
    Lever(LeverSet, i32),
}

pub trait Host {
    /// `player.getLocation()`.
    fn player_location(&mut self) -> Result<[i32; 3]>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.animate(animation)`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `animate(entity, anim, forced)`.
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()>;
    /// ContentAPI `playAudio(player, id, delay, loops, location, radius)`
    /// (no location).
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, radius: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(delay, player) {...})`.
    fn submit(&mut self, delay: i32, pulse: Pulse) -> Result<()>;
    /// `player.timers.getTimer(name) != null`.
    fn has_timer(&mut self, name: &str) -> Result<bool>;
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(message, ticks)`: a pulse of
    /// `ticks` (with the player as its node) that sends it.
    fn message_later(&mut self, text: &str, ticks: i32) -> Result<()>;
    /// ContentAPI `sendMessage(player, message)`.
    fn api_message(&mut self, text: &str) -> Result<()>;
    /// `player.getTeleporter().send(location, type, teleportType)` (its
    /// answer is not read).
    fn teleport(&mut self, to: [i32; 3], kind: &'static str, teleport_type: i32) -> Result<()>;
    /// `SceneryBuilder.replace(node, node.transform(id), ticks)`.
    fn replace_for(&mut self, node: &Node, to: i32, ticks: i32) -> Result<()>;
    /// `player.getSavedData().getActivityData().hasKilledKolodion()`.
    fn killed_kolodion(&mut self) -> Result<bool>;
    /// `player.getDialogueInterpreter().sendDialogues(npc, expression,
    /// messages)` (no expression).
    fn send_dialogues(&mut self, npc: i32, lines: &[&str]) -> Result<()>;
    /// `player.getDialogueInterpreter().open("wilderness-lever", set, id)`.
    fn open_lever_dialogue(&mut self, set: LeverSet, id: i32) -> Result<()>;
    /// `ServerConstants.ENHANCED_DEEP_WILDERNESS`.
    fn enhanced_deep_wilderness(&mut self) -> Result<bool>;
    /// LeverDialogue's `interpreter.sendDialogue(messages)`.
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// LeverDialogue's `options(options)`.
    fn options(&mut self, options: &[&str]) -> Result<()>;
    /// LeverDialogue's `end()`.
    fn end(&mut self) -> Result<()>;
    /// `player.getAttribute(key, false)`.
    fn attribute_flag(&mut self, key: &str) -> Result<bool>;
    /// `player.setAttribute(key, true)`.
    fn set_attribute_flag(&mut self, key: &str) -> Result<()>;
    /// ContentAPI `openDialogue(player, GateDialogue(callback, firstLine))`.
    fn open_gate_dialogue(&mut self, callback: Callback, first_line: &str) -> Result<()>;
    /// ContentAPI `sendDialogueLines(player, lines)` (GateDialogue's).
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()>;
    /// GateDialogue's `showTopics(topics)`: (text, stage) with the NEUTRAL
    /// expression and skipPlayer true.
    fn show_topics(&mut self, topics: &[(&str, i32)]) -> Result<()>;
    /// GateDialogue's `stage = value`.
    fn set_file_stage(&mut self, stage: i32) -> Result<()>;
    /// GateDialogue's `end()`.
    fn file_end(&mut self) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer is not
    /// read).
    fn autowalk(&mut self, door: &Node) -> Result<()>;
    /// `player.skullManager.isDeepWilderness`.
    fn deep_wilderness(&mut self) -> Result<bool>;
    /// `player.skullManager.isDeepWilderness = value`.
    fn set_deep_wilderness(&mut self, deep: bool) -> Result<()>;
    /// `player.properties.combatPulse.isInCombat`.
    fn in_combat(&mut self) -> Result<bool>;
    /// `ClimbActionHandler.climb(player, animation, destination)`.
    fn climb(&mut self, animation: i32, to: [i32; 3]) -> Result<()>;
    /// `ClimbActionHandler.climbLadder(player, ladder, option)` (its answer
    /// is not read).
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()>;
}

/// The class's `handle(player, node, option)`.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    class: Class,
    node: &Node,
    option: &str,
) -> Result<bool> {
    match class {
        Class::Lever => lever(h, node),
        Class::Kbd => kbd(h, node, option),
    }
}

/// `getDestination(player, node)`: neither class overrides OptionHandler's
/// (KBDPlugin's override is commented out to `return null`).
pub fn destination(_: Class, _: &Node) -> Option<[i32; 3]> {
    None
}

/// WildernessLeverPlugin's `handle`.
fn lever<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    // `LeverSets.forId(object.getId())`: null for another id, then
    // `set.canPull` throws.
    let set = LeverSet::for_id(node.id).ok_or(Error::Null)?;
    if !can_pull(h, set, node)? {
        return Ok(true);
    }
    pull(h, set, set.index(node.id), false)?;
    if set.transform() != -1 {
        h.replace_for(node, set.transform(), PULLED_TICKS)?;
    }
    Ok(true)
}

/// `canPull(player, object)`.
fn can_pull<H: Host + ?Sized>(h: &mut H, set: LeverSet, node: &Node) -> Result<bool> {
    if set == LeverSet::Arena && !h.killed_kolodion()? && node.id == 9706 {
        h.send_dialogues(
            KOLODION,
            &[
                "You're not allowed in there. Come downstairs if you",
                "want to enter my arena.",
            ],
        )?;
        return Ok(false);
    }
    Ok(true)
}

/// `pull(player, index, force)`: ARDY's own asks before the pull into the
/// wilderness.
pub fn pull<H: Host + ?Sized>(h: &mut H, set: LeverSet, index: i32, force: bool) -> Result<()> {
    if set == LeverSet::Ardy && index == 0 && !force {
        let id = set.id(index)?;
        return h.open_lever_dialogue(set, id);
    }
    pull_lever(h, set, index)
}

/// `pullLever(player, lever, index)`.
fn pull_lever<H: Host + ?Sized>(h: &mut H, set: LeverSet, index: i32) -> Result<()> {
    h.lock(2)?;
    h.animate(set.animation())?;
    h.play_audio(LEVER_SOUND, 0, 1, AUDIO_RADIUS)?;
    h.submit(2, Pulse::Lever(set, index))
}

/// The body of a pulse these classes submitted: `pulse()`, which answers
/// true (done).
pub fn pulse<H: Host + ?Sized>(h: &mut H, pulse: &Pulse) -> Result<bool> {
    match *pulse {
        Pulse::Lever(set, index) => {
            if !h.has_timer("teleblock")? {
                // `lever.message(player, index)`: sendMessages.
                h.message("You pull the lever...")?;
                h.message(&format!(
                    "...And teleport {} the {}.",
                    if index == 0 { "into" } else { "out of" },
                    set.place()
                ))?;
                h.teleport(set.location(index), "NORMAL", WILDY_TELEPORT)?;
            } else {
                h.message("A magical force has stopped you from teleporting.")?;
            }
        }
    }
    Ok(true)
}

/// `Location.getDistance(a, b)` within `dist`, on one plane
/// (`withinDistance`).
fn within_distance(a: [i32; 3], b: [i32; 3], dist: i32) -> bool {
    if a[2] != b[2] {
        return false;
    }
    let dx = f64::from(b[0] - a[0]);
    let dy = f64::from(b[1] - a[1]);
    (dx * dx + dy * dy).sqrt() <= f64::from(dist)
}

/// KBDPlugin's `handle`: true, but for a ladder away from the lair's.
fn kbd<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<bool> {
    match option {
        "climb-down" => {
            if node.id == KBD_LADDER_DOWN {
                if node.location == KBD_LOCATIONS[0] {
                    h.climb(CLIMB_DOWN, KBD_LOCATIONS[1])?;
                } else {
                    h.climb_ladder(node, option)?;
                    return Ok(true);
                }
            }
        }
        "climb-up" => {
            if node.id == KBD_LADDER_UP {
                if node.location == KBD_LOCATIONS[6] {
                    h.climb(CLIMB_UP, KBD_LOCATIONS[3])?;
                } else {
                    h.climb_ladder(node, option)?;
                    return Ok(true);
                }
            }
        }
        "pull" => {
            // A read of the player's location only: no outside effect.
            let at = h.player_location()?;
            match node.id {
                KBD_LEVER_IN if within_distance(at, KBD_LOCATIONS[5], RENDERING) => {
                    h.animate_api(PULL_ANIMATION, false)?;
                    h.play_audio(LEVER_SOUND, 0, 1, AUDIO_RADIUS)?;
                    h.message("You pull the lever...")?;
                    h.teleport(KBD_LOCATIONS[4], "NORMAL", WILDY_TELEPORT)?;
                    h.message_later(
                        "... and teleport into the lair of the King Black Dragon!",
                        KBD_MESSAGE_TICKS,
                    )?;
                }
                KBD_LEVER_OUT if within_distance(at, KBD_LOCATIONS[4], RENDERING) => {
                    h.animate_api(PULL_ANIMATION, false)?;
                    h.play_audio(LEVER_SOUND, 0, 1, AUDIO_RADIUS)?;
                    h.message("You pull the lever...")?;
                    // `send(location, type)`: teleportType 0.
                    h.teleport(KBD_LOCATIONS[5], "NORMAL", 0)?;
                    h.message_later(
                        "... and teleport out of the lair of the King Black Dragon!",
                        KBD_MESSAGE_TICKS,
                    )?;
                }
                _ => {}
            }
        }
        _ => {}
    }
    Ok(true)
}

/// LeverDialogue's warning without the enhanced deep wilderness.
pub const LEVER_WARNING: &str =
    "Warning! Pulling the lever will teleport you deep into the wilderness.";
/// LeverDialogue's first line for `enterDeepWilderness`.
pub const LEVER_DEEP_LINE: &str = "Pulling the lever will teleport you into the deep wilderness.";
/// WildernessGateHandler's first line.
pub const GATE_DEEP_LINE: &str = "Beyond this gate you enter the deep wilderness!";

/// LeverDialogue's `open(args)`: `(set, id)`; true. Its stage stays 0.
pub fn lever_open<H: Host + ?Sized>(h: &mut H, set: LeverSet, id: i32) -> Result<bool> {
    if h.enhanced_deep_wilderness()? {
        enter_deep_wilderness(h, Callback::Lever(set, id), LEVER_DEEP_LINE)?;
    } else {
        h.send_dialogue(&[LEVER_WARNING])?;
    }
    Ok(true)
}

/// LeverDialogue's `handle(interfaceId, buttonId)` at `stage`: the next
/// stage (true always).
pub fn lever_handle<H: Host + ?Sized>(
    h: &mut H,
    set: LeverSet,
    id: i32,
    stage: i32,
    button: i32,
) -> Result<i32> {
    match stage {
        0 => {
            h.options(&["Yes I'm brave.", "Eep! The wilderness... No thank you."])?;
            Ok(stage + 1)
        }
        1 => {
            match button {
                1 => {
                    pull(h, set, set.index(id), true)?;
                    h.end()?;
                }
                2 => h.end()?,
                _ => {}
            }
            Ok(stage)
        }
        _ => Ok(stage),
    }
}

/// `enterDeepWilderness(player, callback, firstLine)`.
pub fn enter_deep_wilderness<H: Host + ?Sized>(
    h: &mut H,
    callback: Callback,
    first_line: &str,
) -> Result<()> {
    if h.attribute_flag(SKIP_WARNING)? {
        run_callback(h, callback)
    } else {
        h.open_gate_dialogue(callback, first_line)
    }
}

/// The callback `enterDeepWilderness` was given.
pub fn run_callback<H: Host + ?Sized>(h: &mut H, callback: Callback) -> Result<()> {
    match callback {
        Callback::Gate(door) => {
            h.autowalk(&door)?;
            h.set_deep_wilderness(true)
        }
        Callback::Lever(set, id) => pull(h, set, set.index(id), true),
    }
}

/// WildernessGateHandler's `handleGate(player, node)`: true.
pub fn gate_handle<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    let [_, y, _] = h.player_location()?;
    if y > DEEP_GATE_ABOVE && h.enhanced_deep_wilderness()? {
        let entering = !h.deep_wilderness()?;
        if entering {
            enter_deep_wilderness(h, Callback::Gate(*node), GATE_DEEP_LINE)?;
        } else if h.in_combat()? {
            h.api_message("You cannot leave while you are under attack.")?;
        } else {
            h.autowalk(node)?;
            h.set_deep_wilderness(false)?;
        }
    } else {
        h.autowalk(node)?;
    }
    Ok(true)
}

/// GateDialogue's `handle(interfaceId, buttonId)` at `stage`.
pub fn gate_dialogue<H: Host + ?Sized>(
    h: &mut H,
    callback: Callback,
    first_line: &str,
    stage: i32,
) -> Result<()> {
    match stage {
        0 => {
            h.send_dialogue_lines(&[
                "WARNING!",
                first_line,
                "Anyone will be able to attack you without consequence!",
                "You WILL NOT be able to leave during combat!",
            ])?;
            h.set_file_stage(stage + 1)
        }
        1 => {
            h.send_dialogue_lines(&[
                "While you are there, you will be skulled:",
                "you will lose all your items if you die!",
                "The skull will go away when you leave the deep wilderness.",
            ])?;
            h.set_file_stage(stage + 1)
        }
        2 => {
            h.send_dialogue_lines(&[
                "If you are risking sufficient value, the skull will become red.",
                "This increases your chances of receiving special loot from killing",
                "revenants and the Chaos Elemental!",
            ])?;
            h.set_file_stage(stage + 1)
        }
        3 => h.show_topics(&[
            ("I wish to proceed.", 10),
            ("I wish to proceed, and don't show this warning again.", 11),
            ("Never mind.", END_DIALOGUE),
        ]),
        10 => {
            h.file_end()?;
            run_callback(h, callback)
        }
        11 => {
            h.set_attribute_flag(SKIP_WARNING)?;
            h.file_end()?;
            run_callback(h, callback)
        }
        _ => Ok(()),
    }
}
