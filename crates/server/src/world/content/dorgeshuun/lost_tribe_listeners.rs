//! The Lost Tribe's handlers and the content they start:
//! `LostTribeOptionHandler` (the brooch, the book, the bookcase, the crate,
//! the goblins' follow, the Dorgeshuun doors), `PickaxeOnRubble` (the cellar
//! wall), `PickpocketSigmund`, `SigmundChestHandler`, `CaveRockHandler` (the
//! cave's markers), `HistoryOfTheGoblinRace` (interface 183), `CaveZone` (the
//! cave's traps), `GoblinFollower` (the goblins' guided walks),
//! `LostTribeCutscene` (the treaty and the finish) and the GOBLIN_BOW
//! override of `Emotes.play` (Mistag's greeting), all in
//! content/region/misthalin/dorgeshuun/quest/thelosttribe/ (the emote in
//! core/game/node/entity/player/link/emote/Emotes.java).
//!
//! Every body is over [`World`], whose answers are the world's: the live
//! world's (world/live/lost_tribe.rs) or the corpus's recording world
//! (oracle/lost-tribe/native.rs). Checked against fixtures/lost-tribe
//! (docs/lost-tribe.md). Not here: `CaveGoblinMinerNPC` (docs/lost-tribe.md,
//! "Not ported").

/// A location `[x, y, z]`.
pub type Loc = [i32; 3];

/// What a body can fail with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException (`!!` on a null).
    Null,
    /// A ClassCastException (an attribute of another type).
    ClassCast,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scanned class names.
pub const OPTION_HANDLER_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribeOptionHandler";
pub const PICKAXE_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.PickaxeOnRubble";
pub const PICKPOCKET_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.PickpocketSigmund";
pub const CHEST_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.SigmundChestHandler";
pub const ROCK_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.CaveRockHandler";
pub const BOOK_CLASS: &str =
    "content.region.misthalin.dorgeshuun.quest.thelosttribe.HistoryOfTheGoblinRace";
pub const ZONE_CLASS: &str = "content.region.misthalin.dorgeshuun.quest.thelosttribe.CaveZone";
pub const QUEST: &str = "THE_LOST_TRIBE";

// org.rs09.consts.
pub const BROOCH: i32 = 5008;
pub const GOBLIN_BOOK: i32 = 5009;
pub const SILVERWARE: i32 = 5011;
pub const KEY: i32 = 423;
pub const HAM_ROBE: i32 = 4300;
pub const HAM_SHIRT: i32 = 4298;
pub const HAM_HOOD: i32 = 4302;
pub const BOOKCASE: i32 = 6916;
pub const CRATE: i32 = 6911;
pub const CHEST: i32 = 6910;
pub const DOORS: [i32; 2] = [32952, 32953];
pub const MISTAG: i32 = 2084;
pub const KAZGAR: i32 = 2085;
/// The NPC LostTribeOptionHandler registers "follow" on beside Mistag
/// (2086, not Kazgar: its `when` sends Kazgar's 2085, which has no handler).
pub const FOLLOW_SECOND: i32 = 2086;
pub const SIGMUND: i32 = 2082;
/// `PickaxeOnRubble`'s pickaxes (the used items) and the wall's stages.
pub const PICKAXES: [i32; 6] = [1265, 1267, 1269, 1271, 1273, 1275];
pub const RUBBLE: [i32; 4] = [6898, 6903, 6904, 6905];
/// The cave's markers and the models they show.
pub const ROCKS: [(i32, i32); 4] = [(6921, 6923), (6922, 6924), (6923, 6922), (6924, 6927)];
/// `Components`.
pub const BROOCH_INTERFACE: i32 = 50;
pub const BOOK_INTERFACE: i32 = 183;
pub const MARKERS_INTERFACE: i32 = 62;
pub const FADE_TO_BLACK: i32 = 120;
pub const FADE_FROM_BLACK: i32 = 170;
/// `Skills.MINING`.
pub const MINING: i32 = 14;
/// The Lost Tribe's varbit.
pub const VARBIT: i32 = 532;
pub const HOLE_ATTRIBUTE: &str = "/save:tlt-hole-cleared";
pub const BOOK_INDEX: &str = "hgr-index";
pub const GREETED: &str = "mistag-greeted";
pub const GREETED_SAVE: &str = "/save:mistag-greeted";
/// GoblinFollower's destinations.
pub const MINES: Loc = [3319, 9616, 0];
pub const LUMBRIDGE: Loc = [3232, 9610, 0];
/// The tunnel's end (`addPath(3219, 9618, true)`).
pub const TUNNEL: (i32, i32) = (3219, 9618);
/// CaveZone's borders (`ZoneBorders(3306, 9661, 3222, 9600)`) and traps.
pub const ZONE_BORDERS: [i32; 4] = [3306, 9661, 3222, 9600];
pub const TRAPS: [Loc; 11] = [
    [3241, 9614, 0],
    [3257, 9616, 0],
    [3258, 9633, 0],
    [3244, 9635, 0],
    [3233, 9626, 0],
    [3249, 9646, 0],
    [3260, 9638, 0],
    [3273, 9641, 0],
    [3275, 9631, 0],
    [3287, 9631, 0],
    [3302, 9618, 0],
];
/// Where a fall lands.
pub const FALL: Loc = [3159, 9546, 0];
/// The cutscene's NPCs (`DUKE`, `MISTAG`, `SIGMUND`, `URTAG`) and Ur-tag's bow.
pub const CS_DUKE: i32 = 2088;
pub const CS_MISTAG: i32 = 2089;
pub const CS_SIGMUND: i32 = 2090;
pub const CS_URTAG: i32 = 5858;
pub const URTAG_BOW_ANIM: i32 = 6000;
/// `Emotes.BOW`, `LAUGH`, `GOBLIN_BOW` animations.
pub const BOW_ANIM: i32 = 858;
pub const LAUGH_ANIM: i32 = 861;
pub const GOBLIN_BOW_ANIM: i32 = 2127;
/// Mistag's region and the bow's reach.
pub const MISTAG_REGION: i32 = 13206;

/// The node a handler is given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node<N> {
    Item(i32),
    /// A scenery's id, location and `direction` (its rotation as a
    /// Direction, for CaveRockHandler's destination).
    Scenery(i32, Loc, Direction),
    Npc(N),
}

/// `Direction` (the values CaveRockHandler compares and the cutscene's
/// NPCs face).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    NorthWest,
    North,
    NorthEast,
    West,
    East,
    SouthWest,
    South,
    SouthEast,
}
impl Direction {
    pub fn name(self) -> &'static str {
        match self {
            Self::NorthWest => "NORTH_WEST",
            Self::North => "NORTH",
            Self::NorthEast => "NORTH_EAST",
            Self::West => "WEST",
            Self::East => "EAST",
            Self::SouthWest => "SOUTH_WEST",
            Self::South => "SOUTH",
            Self::SouthEast => "SOUTH_EAST",
        }
    }
    pub fn from_name(name: &str) -> Option<Self> {
        [
            Self::NorthWest,
            Self::North,
            Self::NorthEast,
            Self::West,
            Self::East,
            Self::SouthWest,
            Self::South,
            Self::SouthEast,
        ]
        .into_iter()
        .find(|d| d.name() == name)
    }
}

/// A saved attribute value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attr {
    Bool(bool),
    Int(i32),
}

/// `SkillingTool.getPickaxe(player)`: the tool's item id and animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tool {
    pub id: i32,
    pub animation: i32,
}

/// The pulses the handlers submit (`GameWorld.Pulser.submit`), with their
/// counters: each [`Pulse::pulse`] is one run of the original's `pulse()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pulse {
    /// PickaxeOnRubble's dig.
    Dig { counter: i32, tool: Tool },
    /// PickpocketSigmund's.
    Pickpocket { counter: i32 },
    /// GoblinFollower.travel's.
    Travel { counter: i32, to: Loc },
    /// CaveZone's fall (`Pulse(5)`).
    Fall,
    /// The cutscene's `timedUpdate(ticks, newStage)`.
    Timed { ticks: i32, new_stage: i32 },
}
impl Pulse {
    /// The delay it is submitted with (`Pulse()` is 1).
    pub fn delay(&self) -> i32 {
        match self {
            Self::Fall => 5,
            Self::Timed { ticks, .. } => *ticks,
            _ => 1,
        }
    }
    /// One `pulse()`: true when it is done; `delay` is set where the
    /// original sets it.
    pub fn pulse<W: World>(&mut self, w: &mut W, delay: &mut i32) -> Result<bool> {
        match self {
            Self::Dig { counter, tool } => {
                let at = *counter;
                *counter += 1;
                match at {
                    0 => {
                        w.walk_reset()?;
                        w.add_path(TUNNEL.0, TUNNEL.1, true)?;
                    }
                    1 => {
                        w.animate(tool.animation, None)?;
                        *delay = w.animation_duration(tool.animation)?;
                    }
                    2 => {
                        w.send_item_message(
                            tool.id,
                            &["You dig a narrow tunnel through the rocks."],
                        )?;
                        w.set_attribute(HOLE_ATTRIBUTE, Attr::Bool(true))?;
                        w.set_varbit(VARBIT, 4, true)?;
                        w.unlock()?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
            Self::Pickpocket { counter } => {
                let at = *counter;
                *counter += 1;
                match at {
                    0 => w.animate(881, None)?,
                    3 => {
                        if w.stage()? == 47 && !w.inventory_contains_item(KEY, 1)? {
                            w.inventory_add(KEY, 1)?;
                            w.send_item_message(KEY, &["You find a small key on Sigmund."])?;
                        } else {
                            w.npc_says(SIGMUND, "ANGRY", &["What do you think you're doing?!"])?;
                        }
                        w.unlock()?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
            Self::Travel { counter, to } => {
                let at = *counter;
                *counter += 1;
                match at {
                    0 => {
                        w.lock()?;
                        w.open_interface(FADE_TO_BLACK)?;
                    }
                    3 => w.teleport(*to)?,
                    4 => {
                        w.close_interface(FADE_TO_BLACK)?;
                        w.open_interface(FADE_FROM_BLACK)?;
                    }
                    6 => {
                        w.unlock()?;
                        w.close_interface(FADE_FROM_BLACK)?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
            Self::Fall => {
                w.unlock()?;
                w.teleport(FALL)?;
                w.animator_reset()?;
                Ok(true)
            }
            Self::Timed { new_stage, .. } => {
                if *new_stage == -1 {
                    w.cs_increment_stage()?;
                } else {
                    w.cs_update_stage(*new_stage)?;
                }
                Ok(true)
            }
        }
    }
}

/// The registrations the classes make: `(kind, id, option)`; kind is
/// "item", "scenery", "npc" (definition handlers), "use" (PickaxeOnRubble's
/// object handlers, the option the used item), "component", "listener"
/// (PickpocketSigmund's `on`) and "zone".
pub fn registrations() -> Vec<(&'static str, i32, &'static str)> {
    let mut out = vec![
        ("item", BROOCH, "look-at"),
        ("item", GOBLIN_BOOK, "read"),
        ("scenery", BOOKCASE, "search"),
        ("scenery", CRATE, "search"),
        ("npc", MISTAG, "follow"),
        ("npc", FOLLOW_SECOND, "follow"),
        ("scenery", DOORS[0], "open"),
        ("scenery", DOORS[1], "open"),
    ];
    out.extend(RUBBLE.iter().map(|&id| ("use", id, "")));
    out.push(("scenery", CHEST, "open"));
    out.extend(ROCKS.iter().map(|&(id, _)| ("scenery", id, "look-at")));
    out.push(("component", BOOK_INTERFACE, ""));
    out.push(("listener", SIGMUND, "pickpocket"));
    out.push(("zone", 0, "TLT Cave Zone"));
    out
}

/// Everything the bodies call outside themselves.
pub trait World {
    type Npc: Clone;
    /// `getQuest(THE_LOST_TRIBE).getStage(player)`.
    fn stage(&mut self) -> Result<i32>;
    /// `getQuest(THE_LOST_TRIBE).setStage(player, stage)`.
    fn set_stage(&mut self, stage: i32) -> Result<()>;
    /// `getQuest(THE_LOST_TRIBE).finish(player)`.
    fn finish(&mut self) -> Result<()>;
    /// `interfaceManager.open(Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `interfaceManager.close(Component(id))`.
    fn close_interface(&mut self, id: i32) -> Result<()>;
    /// `packetDispatch.sendInterfaceConfig(iface, child, hidden)`.
    fn interface_config(&mut self, iface: i32, child: i32, hidden: bool) -> Result<()>;
    /// `packetDispatch.sendModelOnInterface(model, iface, child, zoom)`.
    fn model_on_interface(&mut self, model: i32, iface: i32, child: i32, zoom: i32) -> Result<()>;
    /// ContentAPI `storeBookInHouse(player, node)` of the book item.
    fn store_book(&mut self, item: i32) -> Result<bool>;
    /// `inventory.containsItem(Item(id, amount))`.
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `bank.containsItem(Item(id, amount))`.
    fn bank_contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.contains(id, amount)`.
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(Item(id, amount))`.
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(Item(id, amount))`.
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(Item(id, amount), player)`.
    fn ground_create(&mut self, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `addItemOrDrop(player, id)`.
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// `dialogueInterpreter.sendDialogue(lines...)`.
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.sendItemMessage(id, lines...)`.
    fn send_item_message(&mut self, item: i32, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.sendDialogues(player, expression, lines...)`.
    fn player_says(&mut self, expression: &str, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.sendDialogues(npcId, expression, lines...)`.
    fn npc_says(&mut self, npc: i32, expression: &str, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.open(id, npc, arg)`.
    fn open_dialogue(&mut self, id: i32, npc: &Self::Npc, arg: &str) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.lock()` and `unlock()`.
    fn lock(&mut self) -> Result<()>;
    fn unlock(&mut self) -> Result<()>;
    /// `walkingQueue.reset()` and `addPath(x, y, run)`.
    fn walk_reset(&mut self) -> Result<()>;
    fn add_path(&mut self, x: i32, y: i32, run: bool) -> Result<()>;
    /// `animator.animate(Animation(id)[, Graphics(id, height, delay)])`.
    fn animate(&mut self, animation: i32, graphics: Option<(i32, i32, i32)>) -> Result<()>;
    /// `Animation.getDuration()` of that animation.
    fn animation_duration(&mut self, animation: i32) -> Result<i32>;
    /// `animator.reset()`.
    fn animator_reset(&mut self) -> Result<()>;
    /// `player.setAttribute(key, value)`.
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()>;
    /// `player.getAttribute(key, fail)`: `None` for a value of another type.
    fn get_attribute(&mut self, key: &str, fail: Attr) -> Result<Option<Attr>>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// ContentAPI `setVarbit(player, id, value, save)`.
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    /// `skills.getLevel(skill)`.
    fn skill_level(&mut self, skill: i32) -> Result<i32>;
    /// `SkillingTool.getPickaxe(player)`.
    fn pickaxe(&mut self) -> Result<Option<Tool>>;
    /// `GameWorld.Pulser.submit(pulse)`.
    fn submit(&mut self, pulse: Pulse) -> Result<()>;
    /// `properties.teleportLocation = location`.
    fn teleport(&mut self, to: Loc) -> Result<()>;
    /// `RandomFunction.random(a, b)`.
    fn random(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `impactHandler.manualHit(player, amount, NORMAL)`.
    fn manual_hit(&mut self, amount: i32) -> Result<()>;
    /// `player.location` and its `regionId`.
    fn location(&mut self) -> Result<Loc>;
    /// `RegionManager.getLocalNPCs(player.location)`.
    fn local_npcs(&mut self) -> Result<Vec<Self::Npc>>;
    fn npc_id(&mut self, npc: &Self::Npc) -> Result<i32>;
    fn npc_location(&mut self, npc: &Self::Npc) -> Result<Loc>;
    /// `equipment.get(slot)`: the item id there.
    fn equipment(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `player.locks.lock(key, ticks)`.
    fn lock_key(&mut self, key: &str, ticks: i32) -> Result<()>;
    /// `player.settings.isRunToggled` and `toggleRun()`.
    fn run_toggled(&mut self) -> Result<bool>;
    fn toggle_run(&mut self) -> Result<()>;
    /// `player.username`.
    fn username(&mut self) -> Result<String>;
    /// `player.faceLocation(location)`.
    fn face_location(&mut self, at: Loc) -> Result<()>;

    // The Kotlin Cutscene utility's members LostTribeCutscene calls.
    fn cs_set_exit(&mut self, at: Loc) -> Result<()>;
    fn cs_load_region(&mut self, region: i32) -> Result<()>;
    fn cs_add_npc(&mut self, id: i32, x: i32, y: i32, direction: Direction) -> Result<()>;
    fn cs_get_npc(&mut self, id: i32) -> Result<Option<Self::Npc>>;
    fn cs_fade_to_black(&mut self) -> Result<()>;
    fn cs_fade_from_black(&mut self) -> Result<()>;
    fn cs_timed_update(&mut self, ticks: i32, new_stage: i32) -> Result<()>;
    fn cs_teleport_player(&mut self, x: i32, y: i32) -> Result<()>;
    fn cs_move_player(&mut self, x: i32, y: i32) -> Result<()>;
    fn cs_move_npc(&mut self, npc: &Self::Npc, x: i32, y: i32) -> Result<()>;
    fn cs_move_camera(&mut self, x: i32, y: i32, height: i32, speed: i32) -> Result<()>;
    fn cs_rotate_camera(&mut self, x: i32, y: i32, height: i32, speed: i32) -> Result<()>;
    /// `DoorActionHandler.handleDoor(player, getObject(x, y))`.
    fn cs_open_door(&mut self, x: i32, y: i32) -> Result<()>;
    fn cs_player_dialogue(&mut self, expression: &str, message: &str) -> Result<()>;
    fn cs_dialogue(&mut self, npc: i32, expression: &str, message: &str) -> Result<()>;
    /// ContentAPI `animate(npc, animation)`.
    fn cs_animate_npc(&mut self, npc: &Self::Npc, animation: i32) -> Result<()>;
    /// ContentAPI `face(npc, location)` and `face(player, location)`.
    fn cs_face_npc(&mut self, npc: &Self::Npc, at: Loc) -> Result<()>;
    fn cs_face_player(&mut self, at: Loc) -> Result<()>;
    /// `end { finish }`: the end with its action kept.
    fn cs_end(&mut self) -> Result<()>;
    fn cs_increment_stage(&mut self) -> Result<()>;
    fn cs_update_stage(&mut self, stage: i32) -> Result<()>;
}

/// `LostTribeOptionHandler.handle(player, node, option)`.
pub fn option<W: World>(w: &mut W, node: &Node<W::Npc>, option: &str) -> Result<bool> {
    let id = match node {
        Node::Item(id) | Node::Scenery(id, ..) => *id,
        Node::Npc(n) => w.npc_id(n)?,
    };
    match id {
        BROOCH => w.open_interface(BROOCH_INTERFACE)?,
        GOBLIN_BOOK => {
            w.open_interface(BOOK_INTERFACE)?;
            w.store_book(GOBLIN_BOOK)?;
        }
        BOOKCASE => {
            if !w.inventory_contains_item(GOBLIN_BOOK, 1)?
                && !w.bank_contains_item(GOBLIN_BOOK, 1)?
                && w.stage()? >= 41
            {
                w.send_dialogue(&["'A History of the Goblin Race.' This must be it."])?;
                w.inventory_add(GOBLIN_BOOK, 1)?;
            } else {
                return Ok(false);
            }
        }
        CRATE => {
            if !w.inventory_contains_item(SILVERWARE, 1)? && w.stage()? == 48 {
                w.send_item_message(SILVERWARE, &["You find the missing silverware!"])?;
                w.add_item_or_drop(SILVERWARE, 1)?;
                w.set_stage(49)?;
            } else {
                w.message("You find nothing.")?;
            }
        }
        32952 | 32953 => {
            w.player_says(
                "THINKING",
                &["I don't think I have permission to go in there."],
            )?;
        }
        _ => {}
    }
    if option == "follow" {
        // `when(node.id)` again: an NPC's id is read anew.
        let id = match node {
            Node::Npc(n) => w.npc_id(n)?,
            _ => id,
        };
        match id {
            MISTAG => goblin_follower(w, LUMBRIDGE)?,
            KAZGAR => goblin_follower(w, MINES)?,
            _ => {}
        }
    }
    Ok(true)
}

/// `GoblinFollower.sendToMines` / `sendToLumbridge`: `travel(player, to)`.
pub fn goblin_follower<W: World>(w: &mut W, to: Loc) -> Result<()> {
    w.submit(Pulse::Travel { counter: 0, to })
}

/// `PickaxeOnRubble.handle(event)`: a pickaxe used on the cellar wall.
pub fn pickaxe_on_rubble<W: World>(w: &mut W, used: i32) -> Result<bool> {
    if w.stage()? < 30 {
        let l = [
            "I should probably figure out what happened",
            "before vandalizing the castle more.",
        ];
        w.send_item_message(used, &l)?;
        return Ok(true);
    }
    let Some(tool) = w.pickaxe()? else {
        w.send_dialogue(&["You don't have a pick which you have the level to use."])?;
        return Ok(true);
    };
    if w.skill_level(MINING)? < 13 {
        w.send_dialogue(&["You need 13 mining to break through."])?;
        return Ok(true);
    }
    w.lock()?;
    w.submit(Pulse::Dig { counter: 0, tool })?;
    Ok(true)
}

/// PickpocketSigmund's "pickpocket" lambda.
pub fn pickpocket<W: World>(w: &mut W) -> Result<bool> {
    w.lock()?;
    w.submit(Pulse::Pickpocket { counter: 0 })?;
    Ok(true)
}

/// `SigmundChestHandler.handle`.
pub fn chest<W: World>(w: &mut W) -> Result<bool> {
    if w.stage()? == 47 && w.inventory_contains(KEY, 1)? {
        w.inventory_remove(KEY, 1)?;
        for id in [HAM_ROBE, HAM_SHIRT, HAM_HOOD] {
            if !w.inventory_add(id, 1)? {
                w.ground_create(id, 1)?;
            }
        }
        w.set_stage(48)?;
    } else {
        w.message("This chest requires a key.")?;
    }
    Ok(true)
}

/// `CaveRockHandler.handle`: the marker's model on interface 62.
pub fn rock<W: World>(w: &mut W, id: i32) -> Result<bool> {
    if let Some(&(_, model)) = ROCKS.iter().find(|(rock, _)| *rock == id) {
        w.open_interface(MARKERS_INTERFACE)?;
        w.model_on_interface(model, MARKERS_INTERFACE, 1, 1)?;
    }
    Ok(true)
}

/// `CaveRockHandler.getDestination(player, node)`: the tile beside the
/// marker its direction names.
pub fn rock_destination(at: Loc, direction: Direction) -> Loc {
    let (mut dx, mut dy) = (0, 0);
    match direction {
        Direction::South => dx = -1,
        Direction::North => dx = 1,
        Direction::West => dy = 1,
        Direction::East => dy = -1,
        _ => {}
    }
    [at[0] + dx, at[1] + dy, at[2]]
}

/// `HistoryOfTheGoblinRace.open`: the component opened (its `super.open`
/// is the caller's), child 17 hidden, and the stage read for the close
/// event: the stage the close event keeps.
pub fn book_open<W: World>(w: &mut W) -> Result<i32> {
    w.interface_config(BOOK_INTERFACE, 17, true)?;
    w.stage()
}

/// The book's close event, with the stage `open` read.
pub fn book_close<W: World>(w: &mut W, opened_at: i32) -> Result<bool> {
    if opened_at == 42 || opened_at == 41 {
        let l = [
            "Hey... The symbol of the 'Dorgeshuun' tribe looks just",
            "like the symbol on the brooch I found.",
        ];
        w.player_says("THINKING", &l)?;
        w.set_stage(43)?;
    }
    w.remove_attribute(BOOK_INDEX)?;
    Ok(true)
}

fn book_index<W: World>(w: &mut W) -> Result<i32> {
    match w.get_attribute(BOOK_INDEX, Attr::Int(0))? {
        Some(Attr::Int(i)) => Ok(i),
        _ => Err(Error::ClassCast),
    }
}

/// `HistoryOfTheGoblinRace.handle`: the page buttons, then `update`.
pub fn book_button<W: World>(w: &mut W, button: i32) -> Result<bool> {
    match button {
        16 => {
            let i = book_index(w)?;
            w.set_attribute(BOOK_INDEX, Attr::Int(i.wrapping_add(1)))?;
        }
        17 => {
            let i = book_index(w)?;
            w.set_attribute(BOOK_INDEX, Attr::Int(i.wrapping_sub(1)))?;
        }
        _ => {}
    }
    let index = book_index(w)?;
    w.interface_config(BOOK_INTERFACE, 32, index != 0)?;
    w.interface_config(BOOK_INTERFACE, 14, index != 1)?;
    w.interface_config(BOOK_INTERFACE, 15, index != 2)?;
    w.interface_config(BOOK_INTERFACE, 16, index == 2)?;
    w.interface_config(BOOK_INTERFACE, 17, index == 0)?;
    Ok(true)
}

/// `CaveZone.move(player, from, to)`: a trap on the tile left. The zone's
/// own `super.move` answers true.
pub fn zone_move<W: World>(w: &mut W, from: Loc) -> Result<bool> {
    if TRAPS.contains(&from) {
        w.walk_reset()?;
        w.lock()?;
        if w.random(1, 6)? <= 2 {
            w.animate(1950, Some((572, 1, 3)))?;
            w.submit(Pulse::Fall)?;
        } else {
            w.unlock()?;
            // Animation.RESET with Graphics(302).
            w.animate(-1, Some((302, 0, 0)))?;
            let amount = w.random(1, 7)?;
            w.manual_hit(amount)?;
        }
    }
    Ok(true)
}

/// The GOBLIN_BOW override of `Emotes.play`: Mistag's greeting when bowed
/// to within 3 tiles at stage 45, then `super.play` (the bow's animation).
pub fn goblin_bow<W: World>(w: &mut W) -> Result<()> {
    mistag_greeting(w)?;
    force_emote(w, GOBLIN_BOW_ANIM)
}

/// The GOBLIN_BOW override's own part, before its `super.play`.
pub fn mistag_greeting<W: World>(w: &mut W) -> Result<()> {
    let at = w.location()?;
    let region = ((at[0] >> 6) << 8) | (at[1] >> 6);
    let greeted = |w: &mut W| match w.get_attribute(GREETED, Attr::Bool(false))? {
        Some(Attr::Bool(b)) => Ok(b),
        _ => Err(Error::ClassCast),
    };
    if region == MISTAG_REGION && !greeted(w)? {
        for npc in w.local_npcs()? {
            if w.npc_id(&npc)? != MISTAG {
                continue;
            }
            let there = w.npc_location(&npc)?;
            // Location.withinDistance(other, 3): the same plane and a
            // Euclidean distance of at most 3.
            let (dx, dy) = (f64::from(there[0] - at[0]), f64::from(there[1] - at[1]));
            let near = there[2] == at[2] && (dx * dx + dy * dy).sqrt() <= 3.0;
            if near && w.stage()? == 45 {
                w.open_dialogue(MISTAG, &npc, "greeting")?;
                w.set_attribute(GREETED_SAVE, Attr::Bool(true))?;
            }
        }
    }
    Ok(())
}

/// `Emotes.forceEmote(player, animation, null)`.
fn force_emote<W: World>(w: &mut W, animation: i32) -> Result<()> {
    w.animate(animation, None)?;
    let duration = w.animation_duration(animation)?;
    w.lock_key("emote", duration)
}

/// `Emotes.BOW.play(player)`: the legs' 10396 bow or the plain one.
pub fn bow<W: World>(w: &mut W) -> Result<()> {
    // EquipmentContainer.SLOT_LEGS.
    if w.equipment(7)? == Some(10396) {
        return force_emote(w, 5312);
    }
    force_emote(w, BOW_ANIM)
}

/// `LostTribeCutscene.setup()`.
pub fn cutscene_setup<W: World>(w: &mut W) -> Result<()> {
    w.cs_set_exit([3207, 3221, 0])?;
    if w.run_toggled()? {
        w.toggle_run()?;
    }
    w.cs_load_region(12850)?;
    w.cs_add_npc(CS_DUKE, 6, 23, Direction::South)?;
    w.cs_add_npc(CS_MISTAG, 8, 17, Direction::North)?;
    w.cs_add_npc(CS_URTAG, 8, 15, Direction::North)?;
    w.cs_add_npc(CS_SIGMUND, 13, 22, Direction::NorthWest)?;
    Ok(())
}

fn cs_npc<W: World>(w: &mut W, id: i32) -> Result<W::Npc> {
    w.cs_get_npc(id)?.ok_or(Error::Null)
}

/// `LostTribeCutscene.runStage(stage)`.
pub fn cutscene_stage<W: World>(w: &mut W, stage: i32) -> Result<()> {
    match stage {
        0 => {
            w.cs_fade_to_black()?;
            w.cs_timed_update(6, -1)?;
        }
        1 => {
            w.cs_teleport_player(7, 17)?;
            w.cs_timed_update(2, -1)?;
        }
        2 => {
            w.cs_fade_from_black()?;
            w.cs_move_camera(8, 26, 300, 100)?;
            w.cs_rotate_camera(5, 18, 300, 100)?;
            w.cs_timed_update(6, -1)?;
        }
        3 => {
            w.cs_open_door(7, 17)?;
            w.cs_timed_update(3, -1)?;
        }
        4 => {
            w.cs_move_player(7, 22)?;
            let m = cs_npc(w, CS_MISTAG)?;
            w.cs_move_npc(&m, 7, 19)?;
            let u = cs_npc(w, CS_URTAG)?;
            w.cs_move_npc(&u, 7, 18)?;
            w.cs_timed_update(5, -1)?;
        }
        5 => {
            let m = cs_npc(w, CS_MISTAG)?;
            w.cs_move_npc(&m, 7, 20)?;
            let u = cs_npc(w, CS_URTAG)?;
            w.cs_move_npc(&u, 6, 21)?;
            w.cs_timed_update(3, -1)?;
        }
        6 => {
            let duke = cs_npc(w, CS_DUKE)?;
            let at = w.npc_location(&duke)?;
            w.face_location(at)?;
            w.cs_player_dialogue(
                "FRIENDLY",
                "Your grace, I present Ur-tag, headman of the Dorgeshuun.",
            )?;
            bow(w)?;
        }
        7 => {
            w.cs_move_player(7, 24)?;
            w.cs_timed_update(5, -1)?;
        }
        8 => {
            let duke = cs_npc(w, CS_DUKE)?;
            w.cs_animate_npc(&duke, BOW_ANIM)?;
            let u = cs_npc(w, CS_URTAG)?;
            w.cs_animate_npc(&u, URTAG_BOW_ANIM)?;
            let m = "Welcome, Ur-tag. I am sorry that your race came under suspicion.";
            w.cs_dialogue(CS_DUKE, "FRIENDLY", m)?;
        }
        9 => {
            let m = "I assure you that the warmongering element has been dealt with.";
            w.cs_dialogue(CS_DUKE, "ANGRY", m)?;
            w.cs_move_camera(9, 22, 300, 100)?;
            w.cs_rotate_camera(6, 22, 300, 100)?;
        }
        10 => {
            let m = "I apologize for the damage to your cellar. I will send workers to repair the hole.";
            w.cs_dialogue(CS_URTAG, "OLD_NORMAL", m)?;
        }
        11 => {
            let m = "No, let it stay. It can be a route of commerce between our lands.";
            w.cs_dialogue(CS_DUKE, "FRIENDLY", m)?;
        }
        12 => {
            let duke = cs_npc(w, CS_DUKE)?;
            let at = w.location()?;
            w.cs_face_npc(&duke, at)?;
            let there = w.npc_location(&duke)?;
            w.cs_face_player(there)?;
            w.cs_rotate_camera(6, 22, 300, 3)?;
            w.cs_move_camera(11, 22, 325, 3)?;
            let name = w.username()?;
            let m = format!(
                "{name}, Lumbridge is in your debt. Please accept this ring as a token of my thanks."
            );
            w.cs_dialogue(CS_DUKE, "FRIENDLY", &m)?;
        }
        13 => {
            let m = "It is enchanted to save you in your hour of need.";
            w.cs_dialogue(CS_DUKE, "FRIENDLY", m)?;
        }
        14 => {
            let u = cs_npc(w, CS_URTAG)?;
            w.cs_move_npc(&u, 7, 23)?;
            let m = "I too thank you. Accept the freedom of the Dorgeshuun mines.";
            w.cs_dialogue(CS_URTAG, "OLD_NORMAL", m)?;
        }
        15 => {
            let m = "These are strange times. I never dreamed that I would see the surface, still less that I would be on friendly terms with its people.";
            w.cs_dialogue(CS_URTAG, "OLD_NORMAL", m)?;
            w.cs_move_camera(16, 21, 300, 3)?;
            w.cs_rotate_camera(6, 22, 300, 2)?;
        }
        16 => w.cs_dialogue(CS_SIGMUND, "ANGRY", "Prattle on, goblin.")?,
        17 => {
            let s = cs_npc(w, CS_SIGMUND)?;
            w.cs_animate_npc(&s, LAUGH_ANIM)?;
            w.cs_dialogue(CS_SIGMUND, "EVIL_LAUGH", "Soon you will be destroyed!")?;
        }
        18 => {
            let s = cs_npc(w, CS_SIGMUND)?;
            w.cs_move_npc(&s, 16, 17)?;
            w.cs_timed_update(4, -1)?;
        }
        19 => w.cs_end()?,
        _ => {}
    }
    Ok(())
}

/// The cutscene's kept end action: `getQuest(THE_LOST_TRIBE).finish(player)`.
pub fn cutscene_end_action<W: World>(w: &mut W) -> Result<()> {
    w.finish()
}
