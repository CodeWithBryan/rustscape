//! Vinesweeper (`content/minigame/vinesweeper`; docs/vinesweeper.md): the
//! `Vinesweeper` listener class (its MapArea's enter and leave, the portal,
//! the signs, the holes' dig, flag and inspect, the farmers' and rabbits'
//! options, the reward shop 686), its companion (`populateSeeds`, `dig`,
//! `plantFlag`, `feedRabbit`, `sendPoints`, `scheduleNPCs`, `buy`,
//! `VinesweeperTeleport`), `VinesweeperNPC` (the rabbits' and farmers' tick
//! and movement destination, the seed and flag handlers, `farmerClear`),
//! `restoreOriginalHole` and the Blinkin and Winkin dialogue files.
//!
//! The companion's statics (`SEED_LOCS`) and each VinesweeperNPC's
//! `seedDestinations` are [`Farm`], held by the caller. Every call outside
//! the classes is a [`Host`] (or [`Chat`]) method named after the call; the
//! pulses the classes submit are [`Pulse`] values the caller runs.

use std::collections::BTreeSet;

pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A Kotlin NullPointerException (`!!`, a missing value).
    Null,
    /// A ClassCastException (`value as Int`).
    Cast,
    /// A world call the binding refused.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub const REGION: i32 = 6473;
pub const ENTRANA_REGION: i32 = 11060;
pub const PORTAL: i32 = 29534;
pub const SIGNS: [i32; 4] = [29461, 29462, 29463, 29464];
/// `INSTRUCTION_SIGNS`: sign to interface.
pub const INSTRUCTION_SIGNS: [(i32, i32); 4] =
    [(29463, 684), (29464, 687), (29462, 688), (29461, 690)];
pub const HOLES: [i32; 3] = [29476, 29477, 29478];
pub const NUMBERS: [i32; 9] = [
    29447, 29448, 29449, 29450, 29451, 29452, 29453, 29454, 29455,
];
pub const DEAD_PLANT: i32 = 29456;
pub const FLAG_SCENERY: i32 = 29457;

pub const IFACE: i32 = 686;
pub const TUTORIAL: i32 = 685;
pub const OVERLAY: i32 = 689;
pub const POINTS_VARBIT: i32 = 4449;
pub const TRADE_FOR_XP_BUTTON: i32 = 53;
pub const XP_CONFIRM: i32 = 72;
pub const XP_DENY: i32 = 73;
/// `Opcode`: VALUE, BUY1, BUY5, BUY10, BUYX.
pub const OP_VALUE: i32 = 155;
pub const OP_BUY1: i32 = 196;
pub const OP_BUY5: i32 = 124;
pub const OP_BUY10: i32 = 199;
pub const OP_BUYX: i32 = 234;

pub const SPADE: i32 = 952;
pub const FLAG: i32 = 12625;
pub const OGLEROOT: i32 = 12624;
pub const COINS: i32 = 995;

pub const WINKIN: i32 = 7132;
pub const BLINKIN: i32 = 7131;
pub const RABBITS: [i32; 3] = [7125, 7126, 7127];
pub const FARMERS: [i32; 3] = [7128, 7129, 7130];

pub const DIG_ANIM: i32 = 8709;
pub const DIG_GFX: i32 = 1543;
pub const INSPECT_ANIM: i32 = 8710;
pub const PLANT_FLAG_ANIM: i32 = 8711;
pub const PLANT_FLAG_GFX: i32 = 1541;
pub const RABBIT_EAT_OGLEROOT: i32 = 8734;
pub const RABBIT_EAT_SEED: i32 = 8718;
pub const FARMER_DIG_SEED: i32 = 8730;
pub const FARMER_SPADE_SMACK: i32 = 8732;
pub const FARMER_CLEAR_HOLES: i32 = 8724;
pub const FARMER_DIG_FLAG: i32 = 8725;
pub const FARMER_HOORAY: i32 = 8731;
pub const TELEPORT_NPC_GFX: i32 = 108;
pub const TELEPORT_PROJECTILE: i32 = 109;
pub const TELEPORT_PLAYER_GFX: i32 = 110;
pub const CURSE_ALL_SOUND: i32 = 125;

pub const FARMING: i32 = 19;
pub const HUNTER: i32 = 21;

pub const AVACH_NIMPORTO_LOC: Loc = [1637, 4709, 0];
pub const MAX_SEEDS: i32 = 300;
pub const FARMER_CLEAR_RADIUS: i32 = 3;

pub const POINTS: &str = "vinesweeper:points";
pub const SAVE_POINTS: &str = "/save:vinesweeper:points";
pub const STORED_FLAGS: &str = "vinesweeper:stored-flags";
pub const SAVE_STORED_FLAGS: &str = "/save:vinesweeper:stored-flags";
pub const RETURN_X: &str = "vinesweeper:return-tele:x";
pub const RETURN_Y: &str = "vinesweeper:return-tele:y";

/// `Reward(itemID, points)` of `REWARDS[buttonID]`.
pub fn reward(button: i32) -> Option<(i32, i32)> {
    Some(match button {
        18 => (5322, 10),
        19 => (5320, 150),
        20 => (5323, 165),
        21 => (5321, 680),
        22 => (5291, 10),
        23 => (5292, 10),
        24 => (5295, 4000),
        25 => (5299, 1000),
        26 => (5293, 10),
        27 => (5098, 10),
        28 => (5099, 30),
        29 => (5100, 70),
        30 => (5308, 5),
        31 => (5310, 20),
        32 => (5101, 5),
        33 => (5102, 5),
        34 => (5103, 5),
        35 => (5104, 10),
        36 => (5105, 25),
        37 => (5106, 30),
        38 => (5312, 100),
        39 => (5313, 1800),
        40 => (5314, 12000),
        41 => (5287, 10000),
        42 => (5315, 29000),
        43 => (5289, 35000),
        44 => (5317, 55000),
        45 => (6470, 5000),
        46 => (FLAG, 50),
        _ => return None,
    })
}

/// `SeedDestination(player, loc, alive)`: equal (and hashed) by `loc`.
#[derive(Debug, Clone)]
pub struct SeedDestination<P> {
    pub player: P,
    pub loc: Loc,
    pub alive: bool,
}

/// A pulse the classes submit, with its own counter.
#[derive(Debug, Clone)]
pub enum Pulse<P, N> {
    /// The "flag" option's `MovementPulse(player, hole, hole.destinationFlag)`.
    FlagMove {
        player: P,
        hole: (Loc, i32),
        count: i32,
    },
    /// `plantFlag`'s `Pulse(2, player)`.
    PlantFlag { player: P, hole: (Loc, i32) },
    /// "inspect"'s `Pulse(5)`.
    Inspect { player: P, hole: Loc },
    /// `feedRabbit`'s `Pulse(3, player)`.
    FeedRabbit { player: P, rabbit: N },
    /// `VinesweeperTeleport.teleport`'s `Pulse(1, player)`.
    Teleport { npc: N, player: P, counter: i32 },
    /// `handleFarmerSeed`'s `Pulse(3)`.
    FarmerSeed {
        npc: N,
        hole: (Loc, i32),
        dest: SeedDestination<P>,
        i: i32,
    },
    /// `handleFarmerFlag`'s `Pulse(3)`.
    FarmerFlag {
        npc: N,
        hole: (Loc, i32),
        dest: SeedDestination<P>,
        i: i32,
    },
}

impl<P, N> Pulse<P, N> {
    /// The pulse's delay in ticks.
    pub fn delay(&self) -> i32 {
        match self {
            Pulse::FlagMove { .. } | Pulse::Teleport { .. } => 1,
            Pulse::PlantFlag { .. } => 2,
            Pulse::Inspect { .. } => 5,
            Pulse::FeedRabbit { .. } | Pulse::FarmerSeed { .. } | Pulse::FarmerFlag { .. } => 3,
        }
    }
}

/// The companion's `SEED_LOCS` and each VinesweeperNPC's
/// `seedDestinations` (by the NPC's handle).
#[derive(Debug, Clone)]
pub struct Farm<P, N> {
    pub seeds: BTreeSet<Loc>,
    pub destinations: Vec<(N, Vec<SeedDestination<P>>)>,
}

impl<P, N> Default for Farm<P, N> {
    fn default() -> Self {
        Farm {
            seeds: BTreeSet::new(),
            destinations: Vec::new(),
        }
    }
}

impl<P: Clone, N: Clone + PartialEq> Farm<P, N> {
    pub fn destinations_of(&mut self, npc: &N) -> &mut Vec<SeedDestination<P>> {
        let at = match self.destinations.iter().position(|(n, _)| n == npc) {
            Some(at) => at,
            None => {
                self.destinations.push((npc.clone(), Vec::new()));
                self.destinations.len() - 1
            }
        };
        &mut self.destinations[at].1
    }
}

/// What the minigame asks of the world.
pub trait Host {
    type P: Clone + PartialEq;
    type N: Clone + PartialEq;

    // ---- the player
    /// `player.location`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `player.name`.
    fn name(&mut self, p: &Self::P) -> Result<String>;
    /// `getAttribute(key, default)` of an Int attribute.
    fn attribute(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    /// `setAttribute(key, value)`.
    fn set_attribute(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    /// `player.incrementAttribute(key, amount)`.
    fn increment_attribute(&mut self, p: &Self::P, key: &str, amount: i32) -> Result<()> {
        let value = self.attribute(p, key, 0)?;
        self.set_attribute(p, key, value.wrapping_add(amount))
    }
    /// `setVarbit(player, varbit, value)`.
    fn set_varbit(&mut self, p: &Self::P, varbit: i32, value: i32) -> Result<()>;
    /// `openOverlay(player, id)`, `interfaceManager.closeOverlay()`.
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `interfaceManager.open(Component(id))`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `packetDispatch.sendInterfaceConfig(iface, child, hidden)`.
    fn interface_config(&mut self, p: &Self::P, iface: i32, child: i32, hidden: bool)
    -> Result<()>;
    /// `sendMessage`, `player.sendMessage`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `sendDialogue(player, text)`.
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `inventory.getAmount(id)`.
    fn inventory_amount(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    /// `inventory.contains(id, amount)` (and `containsItem(Item(id, amount))`).
    fn inventory_contains(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(Item(id, amount))`.
    fn inventory_remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(Item(id, amount))`.
    fn inventory_add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(Item(id, amount), player)`.
    fn ground_create(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `Item(id).name`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `ItemDefinition.canEnterEntrana(player)`.
    fn can_enter_entrana(&mut self, p: &Self::P) -> Result<bool>;
    /// `teleport(player, loc)`.
    fn teleport(&mut self, p: &Self::P, loc: Loc) -> Result<()>;
    /// `player.visualize(Animation(anim), Graphics(gfx))`, `player.animate`,
    /// `player.graphics`, `player.faceLocation`.
    fn visualize(&mut self, p: &Self::P, anim: i32, gfx: i32) -> Result<()>;
    fn animate(&mut self, p: &Self::P, anim: i32) -> Result<()>;
    fn graphics(&mut self, p: &Self::P, gfx: i32) -> Result<()>;
    fn face_location(&mut self, p: &Self::P, loc: Loc) -> Result<()>;
    /// `player.lock()` (None) or `player.lock(ticks)`; `player.unlock()`.
    fn lock(&mut self, p: &Self::P, ticks: Option<i32>) -> Result<()>;
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `skills.getStaticLevel(skill)`, `skills.addExperience(skill, xp)`.
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    fn add_experience(&mut self, p: &Self::P, skill: i32, xp: f64) -> Result<()>;
    /// `hasTimerActive(player, name)`.
    fn timer_active(&mut self, p: &Self::P, name: &str) -> Result<bool>;
    /// `playAudio(player, id, delay, loops)`.
    fn play_audio(&mut self, p: &Self::P, id: i32, delay: i32, loops: i32) -> Result<()>;
    /// `savedData.globalData.essenceTeleporter = id`.
    fn set_essence_teleporter(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `properties.teleportLocation = loc`.
    fn set_teleport_location(&mut self, p: &Self::P, loc: Loc) -> Result<()>;
    /// `sendNPCDialogue(player, npc, text, OLD_ANGRY1)`.
    fn npc_dialogue_angry(&mut self, p: &Self::P, npc: i32, text: &str) -> Result<()>;
    /// `sendInputDialogue`/`sendInput` of the reward shop's X (the
    /// `runscript` attribute's lambda is [`buy`] with the button).
    fn buy_x_prompt(&mut self, p: &Self::P, button: i32) -> Result<()>;
    /// `openDialogue(player, dialogue, npc)` at `stage`.
    fn open_dialogue(&mut self, p: &Self::P, file: Farmer, stage: i32, npc: &Self::N)
    -> Result<()>;
    /// `GameWorld.Pulser.submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self::P, Self::N>) -> Result<()>;
    /// `RandomFunction.random(a, b)`.
    fn random(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `GameWorld.ticks`.
    fn ticks(&mut self) -> Result<i32>;

    // ---- the field
    /// `Region.load(VINESWEEPER_REGION)`.
    fn load_region(&mut self) -> Result<()>;
    /// The scenery of chunk (cx, cy) of plane 0, in `objects[x][y][i]`
    /// order: (tile, id).
    fn chunk_objects(&mut self, cx: i32, cy: i32) -> Result<Vec<(Loc, i32)>>;
    /// `getScenery(loc)`: the scenery's id.
    fn scenery(&mut self, loc: Loc) -> Result<Option<i32>>;
    /// `chunk.getStatObjects(x, y)`: the map's own objects at the tile.
    fn static_objects(&mut self, loc: Loc) -> Result<Vec<Option<i32>>>;
    /// `SceneryBuilder.replace(scenery, scenery.transform(id))`.
    fn replace_scenery(&mut self, loc: Loc, old: i32, id: i32) -> Result<()>;
    /// `emptyHoleList.shuffle()` (`java.util.Collections.shuffle`).
    fn shuffle(&mut self, list: &mut Vec<Loc>) -> Result<()>;

    // ---- NPCs
    /// `npc.id`, `npc.location`.
    fn npc_id(&mut self, n: &Self::N) -> Result<i32>;
    fn npc_location(&mut self, n: &Self::N) -> Result<Loc>;
    /// `findLocalNPCs(player, ids, 30)` that are VinesweeperNPCs.
    fn local_npcs(&mut self, p: &Self::P, ids: &[i32], distance: i32) -> Result<Vec<Self::N>>;
    /// `location.region.assembleNpcList(0)` that are VinesweeperNPCs.
    fn region_npcs(&mut self, n: &Self::N) -> Result<Vec<Self::N>>;
    /// `RegionManager.getLocalPlayers(loc)`.
    fn local_players(&mut self, loc: Loc) -> Result<Vec<Self::P>>;
    /// `npc.resetWalk()`.
    fn reset_walk(&mut self, n: &Self::N) -> Result<()>;
    /// `npc.isInvisible`, `DeathTask.isDead(npc)`.
    fn npc_invisible(&mut self, n: &Self::N) -> Result<bool>;
    fn npc_dead(&mut self, n: &Self::N) -> Result<bool>;
    /// `npc.getAttribute("dead", 0)`, `npc.setAttribute("dead", value)`.
    fn npc_dead_until(&mut self, n: &Self::N) -> Result<i32>;
    fn set_npc_dead_until(&mut self, n: &Self::N, tick: i32) -> Result<()>;
    /// `npc.locks.isMovementLocked || locks.isInteractionLocked`.
    fn npc_locked(&mut self, n: &Self::N) -> Result<bool>;
    /// `npc.lock()` (None) or `npc.lock(ticks)`; `npc.unlock()`.
    fn npc_lock(&mut self, n: &Self::N, ticks: Option<i32>) -> Result<()>;
    fn npc_unlock(&mut self, n: &Self::N) -> Result<()>;
    fn npc_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    fn npc_animate(&mut self, n: &Self::N, anim: i32) -> Result<()>;
    fn npc_graphics(&mut self, n: &Self::N, gfx: i32) -> Result<()>;
    /// `Projectile.create(npc, player, gfx).send()`.
    fn projectile(&mut self, n: &Self::N, p: &Self::P, gfx: i32) -> Result<()>;
    /// `rabbit.finalizeDeath(player)`, then
    /// `rabbit.properties.teleportLocation = rabbit.properties.spawnLocation`.
    fn finalize_death(&mut self, n: &Self::N, p: &Self::P) -> Result<()>;
    fn npc_teleport_to_spawn(&mut self, n: &Self::N) -> Result<()>;
}

/// The two DialogueFiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Farmer {
    Blinkin,
    Winkin,
}

fn manhattan_inside_region(loc: Loc, region: i32) -> bool {
    // ZoneBorders.forRegion(id).insideBorder(loc): the region's 64x64 tiles
    // on any plane (forRegion sets no plane).
    let (bx, by) = ((region >> 8) << 6, (region & 0xff) << 6);
    loc[0] >= bx && loc[0] <= bx + 63 && loc[1] >= by && loc[1] <= by + 63
}

/// `areaEnter(entity)` of a player.
pub fn area_enter<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    h.open_overlay(p, OVERLAY)?;
    send_updated_points(h, p)
}

/// `areaLeave(entity, logout)` of a player.
pub fn area_leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<()> {
    h.close_overlay(p)?;
    if !logout {
        h.message(p, "Winkin's Farm thanks you for your visit.")?;
        h.message(
            p,
            "Leftover ogleroots and flags have been returned to the establishment.",
        )?;
        h.message(
            p,
            "You have been reimbursed at a rate of 10gp per ogleroot and the flags have been collected.",
        )?;
        let flags = h.inventory_amount(p, FLAG)?;
        if flags > 0 {
            h.set_attribute(p, SAVE_STORED_FLAGS, flags)?;
            h.inventory_remove(p, FLAG, flags)?;
        }
        let roots = h.inventory_amount(p, OGLEROOT)?;
        if roots > 0 {
            h.inventory_remove(p, OGLEROOT, roots)?;
            h.inventory_add(p, COINS, roots.wrapping_mul(10))?;
        }
    }
    Ok(())
}

/// The registered interactions of `defineListeners`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Option_ {
    Portal,
    Sign,
    Dig,
    Flag,
    Inspect,
    WinkinTalk,
    WinkinTrade,
    WinkinFlags,
    Feed,
    BlinkinTalk,
    BlinkinFlags,
    BlinkinRoots,
}

/// A registration of `defineListeners`, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registration {
    /// `on(ids, SCENERY or NPC, option)`.
    On(Vec<i32>, bool, &'static str, Option_),
    /// `onUseWith(SCENERY or NPC, used, *with)`.
    UseWith(bool, i32, Vec<i32>),
}

/// `defineListeners`' registrations (after its `populateSeeds()`), then
/// `defineInterfaceListeners`' `on(IFACE)`.
pub fn registrations() -> Vec<Registration> {
    use Registration::{On, UseWith};
    vec![
        On(vec![PORTAL], true, "enter", Option_::Portal),
        On(SIGNS.to_vec(), true, "read", Option_::Sign),
        On(HOLES.to_vec(), true, "dig", Option_::Dig),
        UseWith(true, SPADE, HOLES.to_vec()),
        On(HOLES.to_vec(), true, "flag", Option_::Flag),
        UseWith(true, FLAG, HOLES.to_vec()),
        On(HOLES.to_vec(), true, "inspect", Option_::Inspect),
        On(vec![WINKIN], false, "talk-to", Option_::WinkinTalk),
        On(vec![WINKIN], false, "trade", Option_::WinkinTrade),
        On(vec![WINKIN], false, "buy flags", Option_::WinkinFlags),
        On(RABBITS.to_vec(), false, "feed", Option_::Feed),
        UseWith(false, OGLEROOT, RABBITS.to_vec()),
        On(vec![BLINKIN], false, "talk-to", Option_::BlinkinTalk),
        On(vec![BLINKIN], false, "buy-flags", Option_::BlinkinFlags),
        On(vec![BLINKIN], false, "buy-roots", Option_::BlinkinRoots),
    ]
}

/// The node an option was used on.
#[derive(Debug, Clone)]
pub enum Target<N> {
    Scenery(Loc, i32),
    Npc(N),
}

/// An option's lambda.
pub fn handle<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    p: &H::P,
    option: Option_,
    node: &Target<H::N>,
) -> Result<bool> {
    let scenery = || match node {
        Target::Scenery(loc, id) => Ok((*loc, *id)),
        Target::Npc(_) => Err(Error::Cast),
    };
    let npc = || match node {
        Target::Npc(n) => Ok(n.clone()),
        Target::Scenery(..) => Err(Error::Cast),
    };
    match option {
        Option_::Portal => {
            let x = h.attribute(p, RETURN_X, 3052)?;
            let y = h.attribute(p, RETURN_Y, 3304)?;
            let loc = [x, y, 0];
            if manhattan_inside_region(loc, ENTRANA_REGION) && !h.can_enter_entrana(p)? {
                h.message(
                    p,
                    "The power of Saradomin prevents you from taking armour or weaponry to Entrana.",
                )?;
                return Ok(true);
            }
            h.teleport(p, loc)?;
        }
        Option_::Sign => {
            let (_, id) = scenery()?;
            let iface = INSTRUCTION_SIGNS
                .iter()
                .find(|(s, _)| *s == id)
                .map(|(_, i)| *i)
                .ok_or(Error::Null)?;
            h.open_interface(p, iface)?;
        }
        Option_::Dig => {
            let (loc, _) = scenery()?;
            if !h.inventory_contains(p, SPADE, 1)? {
                h.message(p, "You need a spade to dig here.")?;
            } else {
                h.visualize(p, DIG_ANIM, DIG_GFX)?;
                dig(h, farm, p, loc)?;
            }
        }
        Option_::Flag => {
            let hole = scenery()?;
            if h.location(p)? != hole.0 {
                plant_flag(h, p, hole)?;
                return Ok(true);
            }
            h.submit(Pulse::FlagMove {
                player: p.clone(),
                hole,
                count: 0,
            })?;
        }
        Option_::Inspect => {
            let (loc, _) = scenery()?;
            h.animate(p, INSPECT_ANIM)?;
            h.lock(p, Some(5))?;
            h.submit(Pulse::Inspect {
                player: p.clone(),
                hole: loc,
            })?;
        }
        Option_::WinkinTalk => h.open_dialogue(p, Farmer::Winkin, 0, &npc()?)?,
        Option_::WinkinTrade => h.open_interface(p, IFACE)?,
        Option_::WinkinFlags => h.open_dialogue(p, Farmer::Winkin, 20, &npc()?)?,
        Option_::Feed => feed_rabbit(h, p, &npc()?)?,
        Option_::BlinkinTalk => h.open_dialogue(p, Farmer::Blinkin, 0, &npc()?)?,
        Option_::BlinkinFlags => h.open_dialogue(p, Farmer::Blinkin, 21, &npc()?)?,
        Option_::BlinkinRoots => h.open_dialogue(p, Farmer::Blinkin, 40, &npc()?)?,
    }
    Ok(true)
}

/// `onUseWith(SCENERY, SPADE, *HOLES)`.
pub fn spade_on_hole<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    p: &H::P,
    loc: Loc,
) -> Result<bool> {
    h.visualize(p, DIG_ANIM, DIG_GFX)?;
    dig(h, farm, p, loc)?;
    Ok(true)
}

/// `onUseWith(SCENERY, FLAG, *HOLES)`.
pub fn flag_on_hole<H: Host>(h: &mut H, p: &H::P, hole: (Loc, i32)) -> Result<bool> {
    plant_flag(h, p, hole)?;
    Ok(true)
}

/// `onUseWith(NPC, OGLEROOT, *RABBITS)`.
pub fn root_on_rabbit<H: Host>(h: &mut H, p: &H::P, rabbit: &H::N) -> Result<bool> {
    feed_rabbit(h, p, rabbit)?;
    Ok(true)
}

/// `on(IFACE)`: the reward shop's buttons.
pub fn shop_button<H: Host>(h: &mut H, p: &H::P, opcode: i32, button: i32) -> Result<bool> {
    match opcode {
        OP_VALUE => match button {
            TRADE_FOR_XP_BUTTON => h.interface_config(p, IFACE, 60, false)?,
            XP_CONFIRM => {
                h.interface_config(p, IFACE, 60, true)?;
                let level = h.static_level(p, FARMING)?;
                let per_xp = if level < 40 {
                    f64::max(1.0, 2.0 * (40.0 - f64::from(level)) / 10.0)
                } else {
                    1.0
                };
                let points = h.attribute(p, POINTS, 0)?;
                let xp = f64::from(points) / per_xp;
                h.add_experience(p, FARMING, xp)?;
                h.set_attribute(p, SAVE_POINTS, 0)?;
                send_updated_points(h, p)?;
            }
            XP_DENY => h.interface_config(p, IFACE, 60, true)?,
            _ => {
                let Some((item, points)) = reward(button) else {
                    return Ok(true);
                };
                let name = h.item_name(item)?;
                h.message(p, &format!("{name}: {points} vinesweeper points"))?;
            }
        },
        OP_BUY1 => buy(h, p, button, 1)?,
        OP_BUY5 => buy(h, p, button, 5)?,
        OP_BUY10 => buy(h, p, button, 10)?,
        OP_BUYX => h.buy_x_prompt(p, button)?,
        _ => {}
    }
    Ok(true)
}

/// `buy(player, buttonID, amount)`.
pub fn buy<H: Host>(h: &mut H, p: &H::P, button: i32, amount: i32) -> Result<()> {
    let Some((item, points)) = reward(button) else {
        return Ok(());
    };
    let cost = amount.wrapping_mul(points);
    let have = h.attribute(p, POINTS, 0)?;
    if (1..have).contains(&cost) {
        if !h.inventory_add(p, item, amount)? {
            h.ground_create(p, item, amount)?;
        }
        h.increment_attribute(p, SAVE_POINTS, cost.wrapping_neg())?;
        send_updated_points(h, p)?;
    } else {
        h.message(p, "You don't have enough points for that.")?;
    }
    Ok(())
}

/// `sendUpdatedPoints(player)`.
pub fn send_updated_points<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    let points = h.attribute(p, POINTS, 0)?;
    h.set_varbit(p, POINTS_VARBIT, points)
}

/// `isSeed(loc)`.
pub fn is_seed<H: Host>(h: &mut H, farm: &Farm<H::P, H::N>, loc: Loc) -> Result<bool> {
    Ok(h.scenery(loc)?.is_some() && farm.seeds.contains(&loc))
}

/// `isHole(loc)`.
pub fn is_hole<H: Host>(h: &mut H, loc: Loc) -> Result<bool> {
    Ok(h.scenery(loc)?.is_some_and(|id| HOLES.contains(&id)))
}

/// `restoreOriginalHole(scenery)`.
pub fn restore_original_hole<H: Host>(h: &mut H, (loc, id): (Loc, i32)) -> Result<()> {
    let original = h
        .static_objects(loc)?
        .into_iter()
        .flatten()
        .next()
        .unwrap_or(HOLES[0]);
    h.replace_scenery(loc, id, original)
}

/// `populateSeeds()`.
pub fn populate_seeds<H: Host>(h: &mut H, farm: &mut Farm<H::P, H::N>) -> Result<()> {
    h.load_region()?;
    // resetChunkIfBarren for each chunk.
    for cx in 0..8 {
        for cy in 0..8 {
            let objects = h.chunk_objects(cx, cy)?;
            if objects.iter().any(|(_, id)| HOLES.contains(id)) {
                continue;
            }
            let wiped: Vec<_> = objects
                .into_iter()
                .filter(|(_, id)| *id == NUMBERS[0])
                .collect();
            for scenery in wiped {
                restore_original_hole(h, scenery)?;
            }
        }
    }
    let mut empty = Vec::new();
    let mut seeded = 0i32;
    for cx in 0..8 {
        for cy in 0..8 {
            for (loc, id) in h.chunk_objects(cx, cy)? {
                if HOLES.contains(&id) {
                    if farm.seeds.contains(&loc) {
                        seeded += 1;
                    } else {
                        empty.push(loc);
                    }
                }
            }
        }
    }
    let total = seeded + empty.len() as i32;
    let target = f64::min(f64::from(MAX_SEEDS), f64::from(total) * 0.13) as i32;
    let to_add = target - seeded;
    if to_add < 1 {
        return Ok(());
    }
    h.shuffle(&mut empty)?;
    for i in 0..to_add as usize {
        // emptyHoleList[i]: an IndexOutOfBoundsException past the end.
        let loc = *empty.get(i).ok_or_else(|| {
            Error::Binding(format!(
                "Index {i} out of bounds for length {}",
                empty.len()
            ))
        })?;
        farm.seeds.insert(loc);
    }
    Ok(())
}

/// `plantFlag(player, hole)`.
pub fn plant_flag<H: Host>(h: &mut H, p: &H::P, hole: (Loc, i32)) -> Result<()> {
    if h.inventory_remove(p, FLAG, 1)? {
        h.lock(p, None)?;
        h.visualize(p, PLANT_FLAG_ANIM, PLANT_FLAG_GFX)?;
        h.message(p, "You add a flag to the patch.")?;
        h.submit(Pulse::PlantFlag {
            player: p.clone(),
            hole,
        })?;
    } else {
        h.message(p, "You do not have a flag to place in the patch.")?;
    }
    Ok(())
}

/// `feedRabbit(player, rabbit)`.
pub fn feed_rabbit<H: Host>(h: &mut H, p: &H::P, rabbit: &H::N) -> Result<()> {
    let respawn = 50;
    if h.npc_invisible(rabbit)? || h.npc_dead(rabbit)? {
        return Ok(());
    }
    let ticks = h.ticks()?;
    if h.npc_dead_until(rabbit)? > ticks {
        return Ok(());
    }
    if h.inventory_remove(p, OGLEROOT, 1)? {
        h.set_npc_dead_until(rabbit, ticks.wrapping_add(respawn))?;
        h.add_experience(p, HUNTER, 30.0)?;
        h.npc_chat(rabbit, "Squeak!")?;
        h.npc_animate(rabbit, RABBIT_EAT_OGLEROOT)?;
        h.npc_lock(rabbit, Some(4))?;
        h.submit(Pulse::FeedRabbit {
            player: p.clone(),
            rabbit: rabbit.clone(),
        })?;
    } else {
        h.message(p, "You don't have any ogleroots to feed the rabbit.")?;
    }
    Ok(())
}

/// `dig(player, loc)`.
pub fn dig<H: Host>(h: &mut H, farm: &mut Farm<H::P, H::N>, p: &H::P, loc: Loc) -> Result<()> {
    if is_seed(h, farm, loc)? {
        let old = h.attribute(p, POINTS, 0)?;
        h.set_attribute(p, SAVE_POINTS, (old.wrapping_sub(10)).max(0))?;
        send_updated_points(h, p)?;
        h.message(
            p,
            "Oh dear! It looks like you dug up a potato seed by mistake.",
        )?;
        schedule_npcs(h, farm, p, loc, false, false)?;
        if let Some(id) = h.scenery(loc)? {
            h.replace_scenery(loc, id, DEAD_PLANT)?;
        }
    } else {
        h.increment_attribute(p, SAVE_POINTS, 1)?;
        send_updated_points(h, p)?;
        let mut count = 0usize;
        for dx in -1..=1 {
            for dy in -1..=1 {
                if is_seed(h, farm, [loc[0] + dx, loc[1] + dy, loc[2]])? {
                    count += 1;
                }
            }
        }
        if let Some(id) = h.scenery(loc)? {
            h.replace_scenery(loc, id, NUMBERS[count])?;
        }
        if count == 0 {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let next = [loc[0] + dx, loc[1] + dy, loc[2]];
                    if is_hole(h, next)? {
                        dig(h, farm, p, next)?;
                    }
                }
            }
        }
    }
    Ok(())
}

/// `sendPoints(npc, dest)`.
pub fn send_points<H: Host>(h: &mut H, npc: &H::N, dest: &SeedDestination<H::P>) -> Result<()> {
    let level = h.static_level(&dest.player, FARMING)?;
    let points = h.random(level, level.wrapping_mul(4))?;
    h.increment_attribute(&dest.player, SAVE_POINTS, points)?;
    h.inventory_add(&dest.player, FLAG, 1)?;
    send_updated_points(h, &dest.player)?;
    let name = h.name(&dest.player)?;
    let at = h.npc_location(npc)?;
    for other in h.local_players(at)? {
        if h.name(&other)? != name {
            h.increment_attribute(&other, SAVE_POINTS, points / 2)?;
            send_updated_points(h, &other)?;
        }
    }
    Ok(())
}

/// `scheduleNPCs(player, loc, alive, rabbit)`.
pub fn schedule_npcs<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    p: &H::P,
    loc: Loc,
    alive: bool,
    rabbit: bool,
) -> Result<()> {
    let ids: Vec<i32> = if rabbit {
        RABBITS.iter().chain(FARMERS.iter()).copied().collect()
    } else {
        FARMERS.to_vec()
    };
    let dest = SeedDestination {
        player: p.clone(),
        loc,
        alive,
    };
    for npc in h.local_npcs(p, &ids, 30)? {
        farm.destinations_of(&npc).push(dest.clone());
        h.reset_walk(&npc)?;
    }
    Ok(())
}

/// `VinesweeperTeleport.teleport(npc, player)`.
pub fn teleport<H: Host>(h: &mut H, npc: &H::N, p: &H::P) -> Result<()> {
    if h.timer_active(p, "teleblock")? {
        let id = h.npc_id(npc)?;
        return h.npc_dialogue_angry(p, id, "I can't do that, you're teleblocked!");
    }
    h.npc_graphics(npc, TELEPORT_NPC_GFX)?;
    h.lock(p, None)?;
    h.play_audio(p, CURSE_ALL_SOUND, 0, 1)?;
    h.projectile(npc, p, TELEPORT_PROJECTILE)?;
    h.npc_chat(npc, "Avach nimporto!")?;
    h.submit(Pulse::Teleport {
        npc: npc.clone(),
        player: p.clone(),
        counter: 0,
    })
}

/// A submitted pulse's `pulse()`: true when it is done.
pub fn pulse<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    pulse: &mut Pulse<H::P, H::N>,
) -> Result<bool> {
    match pulse {
        Pulse::FlagMove {
            player,
            hole,
            count,
        } => {
            let n = *count;
            *count += 1;
            match n {
                0 => {
                    h.face_location(player, hole.0)?;
                    Ok(false)
                }
                1 => {
                    plant_flag(h, player, *hole)?;
                    Ok(true)
                }
                _ => Ok(true),
            }
        }
        Pulse::PlantFlag { player, hole } => {
            h.replace_scenery(hole.0, hole.1, FLAG_SCENERY)?;
            let (p, loc) = (player.clone(), hole.0);
            schedule_npcs(h, farm, &p, loc, true, true)?;
            h.unlock(&p)?;
            Ok(true)
        }
        Pulse::Inspect { player, hole } => {
            let text = match h.random(0, 7)? {
                0 => {
                    "You don't see anything interesting. You can't be sure if there's a seed there or not."
                }
                1 => {
                    "You get some mud in your eye and it stings! You have no idea what is in the hole."
                }
                2 => "The mud seems to be too thick to see what is there.",
                3 => {
                    "A slimy worm wriggles out of the mud, making you jump and lose concentration. You're not sure if there is a seed here or not."
                }
                _ => {
                    if is_seed(h, farm, *hole)? {
                        "You notice a seed hidden in the dirt."
                    } else {
                        "You are certain there is no seed planted here."
                    }
                }
            };
            let p = player.clone();
            h.send_dialogue(&p, text)?;
            Ok(true)
        }
        Pulse::FeedRabbit { player, rabbit } => {
            let (p, n) = (player.clone(), rabbit.clone());
            h.finalize_death(&n, &p)?;
            h.npc_teleport_to_spawn(&n)?;
            Ok(true)
        }
        Pulse::Teleport {
            npc,
            player,
            counter,
        } => {
            let n = *counter;
            *counter += 1;
            let (npc, p) = (npc.clone(), player.clone());
            match n {
                2 => {
                    let id = h.npc_id(&npc)?;
                    h.set_essence_teleporter(&p, id)?;
                    let at = h.npc_location(&npc)?;
                    h.set_attribute(&p, "/save:vinesweeper:return-tele:x", at[0])?;
                    h.set_attribute(&p, "/save:vinesweeper:return-tele:y", at[1])?;
                    h.set_teleport_location(&p, AVACH_NIMPORTO_LOC)?;
                    Ok(false)
                }
                3 => {
                    h.graphics(&p, TELEPORT_PLAYER_GFX)?;
                    h.unlock(&p)?;
                    Ok(true)
                }
                _ => Ok(false),
            }
        }
        Pulse::FarmerSeed { npc, hole, dest, i } => {
            let n = *i;
            *i += 1;
            let (npc, hole, dest) = (npc.clone(), *hole, dest.clone());
            match n {
                0 => h.npc_chat(&npc, "Hmm. Looks like there's a plant here.")?,
                1 => {
                    h.npc_animate(&npc, FARMER_SPADE_SMACK)?;
                    h.npc_chat(&npc, "Gracious me! This one's dead")?;
                    restore_original_hole(h, hole)?;
                }
                2 => {
                    h.npc_animate(&npc, FARMER_CLEAR_HOLES)?;
                    farmer_clear(h, farm, &dest)?;
                }
                3 => {
                    h.npc_unlock(&npc)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Pulse::FarmerFlag { npc, hole, dest, i } => {
            let n = *i;
            *i += 1;
            let (npc_, hole_, dest_) = (npc.clone(), *hole, dest.clone());
            match n {
                0 => h.npc_chat(&npc_, "Ah, another flag to clear. Let's see what's there.")?,
                1 => {
                    restore_original_hole(h, hole_)?;
                    if farm.seeds.contains(&dest_.loc) {
                        h.npc_chat(&npc_, "Ah! A seed. Points for everyone near me!")?;
                        h.npc_animate(&npc_, FARMER_HOORAY)?;
                        send_points(h, &npc_, &dest_)?;
                        *i += 1;
                    } else {
                        h.npc_chat(&npc_, "Hmm, no seeds planted here, I'm afraid.")?;
                    }
                }
                2 => {
                    h.npc_chat(&npc_, "I'll have to keep this 'ere flag. Sorry.")?;
                    *i += 1;
                }
                3 => {
                    h.npc_animate(&npc_, FARMER_CLEAR_HOLES)?;
                    farmer_clear(h, farm, &dest_)?;
                }
                4 => {
                    h.npc_unlock(&npc_)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
    }
}

/// `farmerClear(dest)`.
pub fn farmer_clear<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    dest: &SeedDestination<H::P>,
) -> Result<()> {
    let r = FARMER_CLEAR_RADIUS;
    for dx in -r..=r {
        for dy in -r..=r {
            let at = [dest.loc[0] + dx, dest.loc[1] + dy, dest.loc[2]];
            if let Some(id) = h.scenery(at)?
                && (id == DEAD_PLANT || NUMBERS.contains(&id))
            {
                restore_original_hole(h, (at, id))?;
            }
        }
    }
    farm.seeds.remove(&dest.loc);
    populate_seeds(h, farm)
}

/// `VinesweeperNPC.handleTickActions()`'s own part: true when its
/// `super.handleTickActions()` follows (the caller runs it), false when the
/// NPC's locks return first.
pub fn npc_tick<H: Host>(h: &mut H, farm: &mut Farm<H::P, H::N>, npc: &H::N) -> Result<bool> {
    let at = h.npc_location(npc)?;
    let dest = farm
        .destinations_of(npc)
        .iter()
        .find(|d| d.loc == at)
        .cloned();
    if h.npc_locked(npc)? {
        return Ok(false);
    }
    let Some(dest) = dest else {
        return Ok(true);
    };
    for other in h.region_npcs(npc)? {
        let list = farm.destinations_of(&other);
        if list.is_empty() {
            continue;
        }
        if let Some(i) = list.iter().position(|d| d.loc == dest.loc) {
            list.remove(i);
        }
        h.reset_walk(&other)?;
    }
    if let Some(id) = h.scenery(dest.loc)? {
        let hole = (dest.loc, id);
        if RABBITS.contains(&h.npc_id(npc)?) {
            handle_rabbit_seed(h, farm, npc, hole, &dest)?;
        } else if dest.alive {
            h.npc_lock(npc, None)?;
            h.npc_animate(npc, FARMER_DIG_FLAG)?;
            h.submit(Pulse::FarmerFlag {
                npc: npc.clone(),
                hole,
                dest: dest.clone(),
                i: 0,
            })?;
        } else {
            h.npc_lock(npc, None)?;
            h.npc_animate(npc, FARMER_DIG_SEED)?;
            h.submit(Pulse::FarmerSeed {
                npc: npc.clone(),
                hole,
                dest: dest.clone(),
                i: 0,
            })?;
        }
    }
    let list = farm.destinations_of(npc);
    if let Some(i) = list.iter().position(|d| d.loc == dest.loc) {
        list.remove(i);
    }
    Ok(true)
}

/// `handleRabbitSeed(scenery, dest)`.
fn handle_rabbit_seed<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    npc: &H::N,
    (loc, id): (Loc, i32),
    dest: &SeedDestination<H::P>,
) -> Result<()> {
    if farm.seeds.contains(&dest.loc) {
        h.npc_lock(npc, Some(4))?;
        h.npc_animate(npc, RABBIT_EAT_SEED)?;
        h.replace_scenery(loc, id, DEAD_PLANT)?;
        schedule_npcs(h, farm, &dest.player, dest.loc, false, false)
    } else {
        schedule_npcs(h, farm, &dest.player, dest.loc, true, false)
    }
}

/// `VinesweeperNPC.getMovementDestination()`: None for `super`'s.
pub fn movement_destination<H: Host>(
    h: &mut H,
    farm: &mut Farm<H::P, H::N>,
    npc: &H::N,
) -> Result<Option<Loc>> {
    let at = h.npc_location(npc)?;
    Ok(destination_from(farm.destinations_of(npc), at))
}

/// `getMovementDestination()`'s own part over the NPC's `seedDestinations`
/// from its location `at`: None for `super`'s.
pub fn destination_from<P>(list: &mut [SeedDestination<P>], at: Loc) -> Option<Loc> {
    if list.is_empty() {
        return None;
    }
    // sortBy { loc.getDistance(location).toInt() }: a stable sort.
    list.sort_by_key(|d| {
        let (dx, dy) = (d.loc[0] - at[0], d.loc[1] - at[1]);
        f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt() as i32
    });
    Some(list[0].loc)
}

// ------------------------------------------------------------ dialogues

/// What the two DialogueFiles ask of the world besides [`Host`].
pub trait Chat: Host {
    fn npcl(&mut self, p: &Self::P, text: &str) -> Result<()>;
    fn playerl(&mut self, p: &Self::P, text: &str) -> Result<()>;
    fn options(&mut self, p: &Self::P, texts: &[&str]) -> Result<()>;
    fn end(&mut self, p: &Self::P) -> Result<()>;
    /// Blinkin's `sendInputDialogue(player, AMOUNT, "Enter an amount:")`
    /// then `sendInput(false, "Enter the amount:")`; its lambda is
    /// [`roots_input`].
    fn roots_prompt(&mut self, p: &Self::P) -> Result<()>;
}

/// `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;

const BLINKIN_FLAG_LINES: [&str; 9] = [
    "Let me check for ya.",
    "Flags? It appears ya don't have enough room for 'em. Make some space and talk to me again.",
    "Ah! First things first. One of the farm lads dropped off some flags for ya. Ya can have them back. Here ya go.",
    "Righty-ho! Ya can have a total of 10 flags. To get yerself a full set of flags'll cost ya %d gold pieces. Would ya like to buy these flags?",
    "Here ya go, then.",
    "Flags? It appears ya don't have enough room for 'em. Make some space and talk to me again.",
    "Ya don't have the coins fer these, I'm afraid! Come back when yer a little bit richer p'raps?",
    "Right y'are then! See ya.",
    "It looks like ya got all the flags ya need right now. Ya don't need to buy any more.",
];
const WINKIN_FLAG_LINES: [&str; 9] = [
    "Let me check for you.",
    "I'm sorry dear, you don't appear to have enough room. Make some space and talk to me again.",
    "Ah! First things first. One of the farmers dropped off some flags for you. You can have them back. Here you go.",
    "Alright. You can have a total of 10 flags. To obtain a full set of flags will cost you %d coins. Would you like to buy these flags?",
    "Here you are then, dear.",
    "I'm sorry dear, you don't appear to have enough room. Make some space and talk to me again.",
    "I'm afraid it looks like you don't have enough money, dear. Come back and see me again when you have a bit more.",
    "Ok, dear. Goodbye.",
    "It looks like you have all the flags you need. You don't need to buy any more.",
];

/// `FarmerDialogue.handleFlags`: the stage after.
fn handle_flags<H: Chat>(
    h: &mut H,
    p: &H::P,
    stage: i32,
    button: i32,
    lines: &[&str; 9],
) -> Result<i32> {
    Ok(match stage {
        20 => {
            h.npcl(p, lines[0])?;
            21
        }
        21 => {
            let flags = h.attribute(p, STORED_FLAGS, 10)?;
            if flags > 0 {
                if !h.inventory_add(p, FLAG, flags)? {
                    h.npcl(p, lines[1])?;
                    END_DIALOGUE
                } else {
                    h.set_attribute(p, SAVE_STORED_FLAGS, 0)?;
                    h.npcl(p, lines[2])?;
                    22
                }
            } else {
                return handle_flags(h, p, 22, button, lines);
            }
        }
        22 => {
            let flags = h.inventory_amount(p, FLAG)?;
            if flags < 10 {
                let price = 500i32.wrapping_mul(10 - flags);
                h.npcl(p, &lines[3].replace("%d", &price.to_string()))?;
                220
            } else {
                return handle_flags(h, p, 23, button, lines);
            }
        }
        220 => {
            h.options(p, &["Yes, please.", "No, thanks"])?;
            221
        }
        221 => match button {
            1 => {
                h.playerl(p, "Yes, please.")?;
                222
            }
            2 => {
                h.playerl(p, "No, thanks.")?;
                223
            }
            _ => 221,
        },
        222 => {
            let flags = h.inventory_amount(p, FLAG)?;
            let price = 500i32.wrapping_mul(10 - flags);
            if h.inventory_contains(p, COINS, price)? && h.inventory_remove(p, COINS, price)? {
                if h.inventory_add(p, FLAG, 10 - flags)? {
                    h.npcl(p, lines[4])?;
                } else {
                    h.npcl(p, lines[5])?;
                    h.inventory_add(p, COINS, price)?;
                }
            } else {
                h.npcl(p, lines[6])?;
            }
            END_DIALOGUE
        }
        223 => {
            h.npcl(p, lines[7])?;
            END_DIALOGUE
        }
        23 => {
            h.npcl(p, lines[8])?;
            END_DIALOGUE
        }
        other => other,
    })
}

/// A DialogueFile's `handle(componentID, buttonID)` at `stage`: the stage
/// after.
pub fn dialogue<H: Chat>(
    h: &mut H,
    p: &H::P,
    file: Farmer,
    stage: i32,
    button: i32,
) -> Result<i32> {
    match file {
        Farmer::Blinkin => blinkin(h, p, stage, button),
        Farmer::Winkin => winkin(h, p, stage, button),
    }
}

fn lines<H: Chat>(h: &mut H, p: &H::P, npc: bool, text: &str, next: i32) -> Result<i32> {
    if npc {
        h.npcl(p, text)?;
    } else {
        h.playerl(p, text)?;
    }
    Ok(next)
}

fn blinkin<H: Chat>(h: &mut H, p: &H::P, stage: i32, button: i32) -> Result<i32> {
    let (n, y) = (true, false);
    match stage {
        0 => lines(
            h,
            p,
            n,
            "'Ello there! Welcome to Winkin's Farm. What can I do for ya?",
            1,
        ),
        1 => {
            h.options(
                p,
                &[
                    "What is this place?",
                    "Do you have any flags?",
                    "Where is Mr. Winkin?",
                ],
            )?;
            Ok(2)
        }
        2 => match button {
            1 => lines(h, p, y, "What is this place?", 10),
            2 => lines(h, p, y, "Do you have any flags?", 20),
            3 => lines(h, p, y, "Where is Mr. Winkin?", 30),
            _ => Ok(2),
        },
        10 => lines(
            h,
            p,
            n,
            "Ha! I told ya, it's Winkin's Farm. This is where we grow the magical ogleroots for the rest of the world.",
            11,
        ),
        11 => lines(h, p, y, "So, what can I do here?", 12),
        12 => lines(
            h,
            p,
            n,
            "Ya can improve yer Farming skill by getting some flags from me or Mrs. Winkin, inside. Then, head out to the fields and flag where ya think plants are, er, planted.",
            13,
        ),
        13 => lines(h, p, y, "Is that it?", 14),
        14 => lines(
            h,
            p,
            n,
            "Not at all! There's more. When ya've placed yar flags, the farmers will collect them up and give out points. Ya can trade these points for seeds or experience at the shop inside.",
            15,
        ),
        15 => lines(
            h,
            p,
            y,
            "Okay, that sounds great! I'll get planting, then.",
            16,
        ),
        16 => lines(
            h,
            p,
            n,
            "Aye, but be careful where ya plant the flags. If there's no plant under yar flag, the farmer will keep it and they cost a pretty penny to buy more.",
            17,
        ),
        17 => lines(h, p, y, "I see. Thanks for the help.", 18),
        18 => lines(
            h,
            p,
            n,
            "Bye, for now. If I have to say 'flag' one more time, I tell ya...",
            END_DIALOGUE,
        ),
        20 | 21 | 22 | 220 | 221 | 222 | 223 | 23 => {
            handle_flags(h, p, stage, button, &BLINKIN_FLAG_LINES)
        }
        30 => lines(
            h,
            p,
            n,
            "Farmer Winkin? Well, last I 'eard he was heading into market with a fresh load of Ogleroots.",
            31,
        ),
        31 => lines(h, p, y, "Ogleroots?", 32),
        32 => lines(
            h,
            p,
            n,
            "Aye! We get them growing a lot here in the farmyard. We dig 'em up and sell 'em to yar lot.",
            33,
        ),
        33 => lines(h, p, y, "My lot?", 34),
        34 => lines(h, p, n, "Aye! Humans.", 35),
        35 => lines(h, p, y, "Oh, I see. Thanks!", 36),
        36 => lines(h, p, n, "Bye now!", END_DIALOGUE),
        40 => lines(
            h,
            p,
            y,
            "Do you have any Ogleroots to feed the rabbits?",
            41,
        ),
        41 => lines(
            h,
            p,
            n,
            "I sure do. They'll cost ya 10 gold each. Any ya leave with will be returned to us, but ya'll get yer money back for 'em. How many do ya want?",
            42,
        ),
        42 => {
            h.roots_prompt(p)?;
            Ok(42)
        }
        other => Ok(other),
    }
}

/// Blinkin's amount prompt answered (the lambda): the stage after (the
/// file's `stage`, unchanged when the price is not positive).
pub fn roots_input<H: Chat>(h: &mut H, p: &H::P, stage: i32, amount: i32) -> Result<i32> {
    let price = 10i32.wrapping_mul(amount);
    if price <= 0 {
        return Ok(stage);
    }
    if h.inventory_contains(p, COINS, price)? && h.inventory_remove(p, COINS, price)? {
        if h.inventory_add(p, OGLEROOT, amount)? {
            h.npcl(p, "There ya go! Good luck!")?;
        } else {
            h.npcl(p, "TODO (crash): dialogue for no space for ogleroots")?;
            h.inventory_add(p, COINS, price)?;
        }
    } else {
        h.npcl(
            p,
            "Sorry, ya can't afford that many. Come back when yer feeling a bit richer if ya like!",
        )?;
    }
    Ok(END_DIALOGUE)
}

fn winkin<H: Chat>(h: &mut H, p: &H::P, stage: i32, button: i32) -> Result<i32> {
    let (n, y) = (true, false);
    match stage {
        0 => lines(h, p, n, "Oh, hello there, dear. How can I help you?", 1),
        1 => {
            h.options(
                p,
                &[
                    "Where are we?",
                    "Have you got any flags?",
                    "Do you have a spare spade?",
                    "Do you have anything for trade?",
                    "Nothing. I'm fine, thanks.",
                ],
            )?;
            Ok(2)
        }
        2 => match button {
            1 => lines(h, p, y, "Where are we?", 10),
            2 => lines(h, p, y, "Have you got any flags?", 20),
            3 => lines(h, p, y, "Do you have a spare spade?", 30),
            4 => lines(h, p, y, "Do you have anything for trade?", 40),
            5 => lines(h, p, y, "Nothing. I'm fine, thanks.", 50),
            _ => Ok(2),
        },
        10 => lines(h, p, n, "This is Winkin's Farm, dear.", 11),
        11 => lines(h, p, y, "Oh, I see. So where is Mr. Winkin?", 12),
        12 => lines(
            h,
            p,
            n,
            "Oh, he headed off to the market a while back. We look after the farm while he's gone.",
            13,
        ),
        13 => lines(h, p, n, "Now, was there anything else you wanted?", 1),
        20 | 21 | 22 | 220 | 221 | 222 | 223 | 23 => {
            handle_flags(h, p, stage, button, &WINKIN_FLAG_LINES)
        }
        30 => lines(
            h,
            p,
            n,
            "Why, of course. I can sell you one for 5 gold pieces.",
            31,
        ),
        31 => {
            h.options(p, &["Okay, thanks.", "Actually, I've changed my mind."])?;
            Ok(32)
        }
        32 => match button {
            1 => lines(h, p, y, "Okay, thanks.", 320),
            2 => lines(h, p, y, "Actually, I've changed my mind.", 330),
            _ => Ok(32),
        },
        320 => {
            if h.inventory_contains(p, COINS, 5)? && h.inventory_remove(p, COINS, 5)? {
                h.npcl(p, "Here you are, then.")?;
                if !h.inventory_add(p, SPADE, 1)? {
                    h.ground_create(p, SPADE, 1)?;
                }
            } else {
                h.npcl(
                    p,
                    "I'm afraid it looks like you don't have enough money, dear. Come back and see me again when you have a bit more.",
                )?;
            }
            Ok(END_DIALOGUE)
        }
        330 => lines(h, p, n, "Okay then.", END_DIALOGUE),
        40 => lines(h, p, n, "Of course.", 41),
        41 => {
            h.end(p)?;
            h.open_interface(p, IFACE)?;
            Ok(41)
        }
        50 => lines(h, p, y, "Nothing. I'm fine, thanks.", 51),
        51 => lines(h, p, n, "Okay, dear.", END_DIALOGUE),
        other => Ok(other),
    }
}
