//! `impl/TelekineticZone`: the Telekinetic Theatre. Every player gets a
//! zone of their own over a new copy of region 13463 (`setZone`), with ten
//! mazes; the statue is a ground item moved by Telekinetic Grab
//! ([`move_statue`] and its mover pulse), the maze guardian appears on a
//! solve.
use super::{Camera, Cont, Error, Host, Loc, MAGIC, Result, Room, Type, increment_points};

pub const CLASS: &str = "content.minigame.mta.impl.TelekineticZone";
pub const NAME: &str = "Telekinetic Theatre";
/// The statue (a ground item), the guardians.
pub const STATUE: i32 = 6888;
pub const GUARDIAN: i32 = 3098;
pub const MAZE_GUARDIAN: i32 = 3102;
/// The region every theatre copies.
pub const REGION: i32 = 13463;
pub const ZONE_ATTRIBUTE: &str = "tele-zone";
pub const CAMERA_ATTRIBUTE: &str = "camera";

/// The mover's direction (`getDir()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    North,
    South,
    West,
    East,
}
impl Dir {
    pub fn step(self) -> (i32, i32) {
        match self {
            Dir::North => (0, 1),
            Dir::South => (0, -1),
            Dir::West => (-1, 0),
            Dir::East => (1, 0),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Dir::North => "NORTH",
            Dir::South => "SOUTH",
            Dir::West => "WEST",
            Dir::East => "EAST",
        }
    }
}

/// `Maze`, in ordinal order: base, statue, guardian, end, camera, data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Maze(pub usize);

const MAZES: [[Loc; 5]; 10] = [
    [
        [8, 54, 0],
        [15, 41, 0],
        [8, 39, 0],
        [19, 50, 0],
        [15, 45, 0],
    ],
    [
        [34, 49, 1],
        [22, 53, 1],
        [26, 48, 1],
        [13, 44, 1],
        [17, 48, 1],
    ],
    [
        [54, 34, 1],
        [48, 22, 1],
        [45, 15, 1],
        [57, 22, 1],
        [53, 17, 1],
    ],
    [
        [50, 42, 1],
        [46, 49, 1],
        [57, 41, 1],
        [55, 49, 1],
        [50, 53, 1],
    ],
    [
        [46, 32, 0],
        [45, 14, 0],
        [45, 23, 0],
        [47, 18, 0],
        [45, 13, 0],
    ],
    [
        [26, 26, 0],
        [15, 16, 0],
        [23, 24, 0],
        [14, 20, 0],
        [14, 15, 0],
    ],
    [
        [51, 52, 0],
        [40, 48, 0],
        [55, 50, 0],
        [39, 56, 0],
        [43, 51, 0],
    ],
    [
        [31, 37, 2],
        [18, 54, 2],
        [28, 41, 2],
        [17, 54, 2],
        [19, 49, 2],
    ],
    [
        [40, 16, 2],
        [20, 10, 2],
        [34, 15, 2],
        [11, 19, 2],
        [16, 14, 2],
    ],
    [
        [27, 29, 1],
        [23, 20, 1],
        [31, 25, 1],
        [25, 16, 1],
        [23, 20, 1],
    ],
];
const DATA: [[i32; 4]; 10] = [
    [51, 40, 9, 20],
    [54, 43, 12, 23],
    [23, 12, 47, 58],
    [59, 48, 45, 56],
    [19, 8, 40, 51],
    [21, 10, 9, 10],
    [57, 46, 37, 48],
    [55, 44, 14, 25],
    [20, 9, 10, 21],
    [26, 15, 17, 28],
];
const FOURTH: usize = 3;

impl Maze {
    pub const COUNT: usize = 10;
    pub fn all() -> Vec<Maze> {
        (0..Self::COUNT).map(Maze).collect()
    }
    pub fn base(self) -> Loc {
        MAZES[self.0][0]
    }
    pub fn statue(self) -> Loc {
        MAZES[self.0][1]
    }
    pub fn guardian(self) -> Loc {
        MAZES[self.0][2]
    }
    pub fn end(self) -> Loc {
        MAZES[self.0][3]
    }
    pub fn camera(self) -> Loc {
        MAZES[self.0][4]
    }
    pub fn data(self) -> [i32; 4] {
        DATA[self.0]
    }
}

/// A player's `TelekineticZone` object.
#[derive(Clone, Debug, PartialEq)]
pub struct Theatre<G, N> {
    pub mazes: Vec<Maze>,
    pub base: Option<Loc>,
    pub maze: Option<Maze>,
    pub statue: Option<G>,
    pub guardian: Option<N>,
    pub solved: i32,
    /// The zone object's `type` (set on its first enter).
    pub zone_type: Option<Type>,
    /// The running mover pulse's `win` flag.
    pub win: bool,
}

/// `Location.transform(Location)`: the planes add modulo 4.
pub fn add(a: Loc, b: Loc) -> Loc {
    [a[0] + b[0], a[1] + b[1], (a[2] + b[2]) % 4]
}

/// The static `MTAType.TELEKINETIC` zone's `configure()` (no player):
/// `setUid`, its region and `registerRegion`.
pub fn configure_static<H: Host>(h: &mut H) -> Result<()> {
    h.theatre_region(None).map(drop)
}

/// `start(player)` (`setZone`).
pub fn start<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    set_zone(h, p).map(drop)
}

/// `setZone(player)`: a new zone (its constructor reads the solved
/// mazes), `configure()`, `setUp()`, the "tele-zone" attribute.
pub fn set_zone<H: Host>(h: &mut H, p: &H::P) -> Result<Theatre<H::G, H::N>> {
    let solved = h.solved_mazes(p)?;
    let mut zone = Theatre {
        mazes: Maze::all(),
        base: None,
        maze: None,
        statue: None,
        guardian: None,
        solved,
        zone_type: None,
        win: false,
    };
    zone.base = Some(h.theatre_region(Some(p))?);
    set_up(h, p, &mut zone)?;
    h.set_theatre(p, Some(zone.clone()))?;
    Ok(zone)
}

/// `getZone(player)`.
pub fn get_zone<H: Host>(h: &mut H, p: &H::P) -> Result<Theatre<H::G, H::N>> {
    match h.theatre(p)? {
        Some(zone) => Ok(zone),
        None => set_zone(h, p),
    }
}

/// The zone's `solved`, for `update`.
pub fn solved_of<H: Host>(h: &mut H, p: &H::P) -> Result<i32> {
    Ok(h.theatre(p)?.ok_or(Error::Null)?.solved)
}

fn base<G, N>(zone: &Theatre<G, N>) -> Result<Loc> {
    zone.base.ok_or(Error::Null)
}

fn pick<H: Host>(h: &mut H, mazes: &[Maze]) -> Result<Maze> {
    // `RandomFunction.getRandomElement(array)`: an empty array is index 0.
    let i = h.random(mazes.len() as i32)? as usize;
    mazes
        .get(i)
        .copied()
        .ok_or_else(|| Error::Throw("java.lang.ArrayIndexOutOfBoundsException".into()))
}

/// `setUp()`.
pub fn set_up<H: Host>(h: &mut H, p: &H::P, zone: &mut Theatre<H::G, H::N>) -> Result<()> {
    let mut maze = if zone.maze.is_none() {
        Some(pick(h, &zone.mazes.clone())?)
    } else {
        None
    };
    while maze.is_none() {
        let m = pick(h, &zone.mazes.clone())?;
        maze = (Some(m) != zone.maze).then_some(m);
    }
    let maze = maze.unwrap_or(Maze(0));
    if let Some(i) = zone.mazes.iter().position(|m| *m == maze) {
        zone.mazes.remove(i);
    }
    zone.maze = Some(maze);
    set_nodes(h, p, zone)?;
    let b = base(zone)?;
    h.teleport(p, add(b, maze.base()))
}

/// `setNodes()`.
pub fn set_nodes<H: Host>(h: &mut H, p: &H::P, zone: &mut Theatre<H::G, H::N>) -> Result<()> {
    if let Some(s) = zone.statue.clone() {
        h.ground_destroy(&s)?;
    }
    if let Some(g) = zone.guardian.clone() {
        h.clear_npc(&g)?;
    }
    let maze = zone.maze.ok_or(Error::Null)?;
    let b = base(zone)?;
    move_statue_to(h, p, zone, add(b, maze.statue()))?;
    zone.guardian = Some(h.spawn_npc(GUARDIAN, add(b, maze.guardian()), true)?);
    Ok(())
}

/// `moveStatue(location)`.
pub fn move_statue_to<H: Host>(
    h: &mut H,
    p: &H::P,
    zone: &mut Theatre<H::G, H::N>,
    at: Loc,
) -> Result<()> {
    if let Some(s) = zone.statue.clone() {
        h.ground_destroy(&s)?;
    }
    let s = h.statue_new(p, at)?;
    zone.statue = Some(s.clone());
    h.ground_create(&s)
}

/// The zone's `enter` for its own player: MTAZone's, with this zone's type.
pub fn enter<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    let mut zone = h.theatre(p)?.ok_or(Error::Null)?;
    if zone.zone_type.is_none() {
        zone.zone_type = Some(Type::Telekinetic);
    }
    h.set_theatre(p, Some(zone))?;
    h.open_overlay(p, Type::Telekinetic.overlay())?;
    update(h, p)?;
    h.set_spawn(p, super::HALL)?;
    Ok(true)
}

/// `update(player)`.
pub fn update<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    let zone = h.theatre(p)?.ok_or(Error::Null)?;
    let t = zone.zone_type.ok_or(Error::Null)?;
    let points = h.pizazz(p, t.ordinal())?;
    h.send_string(p, &points.to_string(), t.overlay(), 4)?;
    h.send_string(p, &zone.solved.to_string(), 198, 7)
}

/// `leave(entity, logout)` for the zone's own player.
pub fn leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<bool> {
    if let Some(zone) = h.theatre(p)? {
        if let Some(s) = zone.statue.clone() {
            h.ground_destroy(&s)?;
        }
        if let Some(g) = zone.guardian.clone() {
            h.clear_npc(&g)?;
        }
        h.remove_attr(p, CAMERA_ATTRIBUTE)?;
    }
    super::zone_leave(h, p, Room::Telekinetic, logout)
}

/// `interact` for the theatre: MTAZone's exit portal.
pub fn interact<H: Host>(h: &mut H, p: &H::P, target: i32) -> Result<bool> {
    if target == super::EXIT_PORTAL {
        let zone = h.theatre(p)?.ok_or(Error::Null)?;
        let t = zone.zone_type.ok_or(Error::Null)?;
        super::exit_type(h, p, t)?;
        return Ok(true);
    }
    Ok(false)
}

/// `parseCommand(player, name, arguments)`.
pub fn parse_command<H: Host>(h: &mut H, p: &H::P, name: &str) -> Result<bool> {
    match name {
        "childs" => {
            for i in 0..8 {
                h.send_string(p, &format!("child={i}"), 198, i)?;
            }
            Ok(false)
        }
        "reset" => {
            if h.attr_bool(p, CAMERA_ATTRIBUTE, false)? {
                reset_camera(h, p)?;
                h.set_attr_bool(p, CAMERA_ATTRIBUTE, false)?;
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn reset_camera<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    h.camera(p, Camera::Reset, [0, 0, 400, 1, 20])
}

/// `win()`.
fn win<H: Host>(h: &mut H, p: &H::P, zone: &mut Theatre<H::G, H::N>) -> Result<()> {
    zone.solved = zone.solved.wrapping_add(1);
    if let Some(s) = zone.statue.clone() {
        h.ground_destroy(&s)?;
    } else {
        return Err(Error::Null);
    }
    let mut points = 2;
    h.send_dialogue(
        p,
        &["Congratulations! You have received two Telekinetic Pizazz Points!"],
    )?;
    if zone.solved >= 5 {
        zone.mazes.extend(Maze::all());
        zone.solved = 0;
        points += 8;
        h.add_experience(p, MAGIC, 1000.0, true)?;
        h.add(p, Cont::Inventory, 563, 10)?;
        h.set_solved_mazes(p, 0)?;
        h.add_win_action(p)?;
    }
    h.set_solved_mazes(p, zone.solved)?;
    h.set_theatre(p, Some(zone.clone()))?;
    increment_points(h, p, Room::Telekinetic, Type::Telekinetic.ordinal(), points)?;
    update(h, p)?;
    h.set_attr_bool(p, CAMERA_ATTRIBUTE, false)?;
    reset_camera(h, p)?;
    let maze = zone.maze.ok_or(Error::Null)?;
    let b = base(zone)?;
    h.spawn_npc(MAZE_GUARDIAN, add(b, maze.end()), false)?;
    Ok(())
}

/// The win action's dialogue (`DialogueAction.handle`).
pub fn win_action<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    h.send_dialogue(
        p,
        &[
            "Congratulations on solving five mazes in a row, have 8 bonus points,",
            "10 law runes and extra magic XP!",
        ],
    )
}

/// `getDir()`.
pub fn get_dir<H: Host>(h: &mut H, p: &H::P, zone: &Theatre<H::G, H::N>) -> Result<Option<Dir>> {
    let at = h.location(p)?;
    let (x, y) = (at[0] & 63, at[1] & 63);
    let data = zone.maze.ok_or(Error::Null)?.data();
    Ok(if y >= data[0] {
        Some(Dir::North)
    } else if y <= data[1] {
        Some(Dir::South)
    } else if x <= data[2] {
        Some(Dir::West)
    } else if x >= data[3] {
        Some(Dir::East)
    } else {
        None
    })
}

/// `moveStatue()`: the telekinetic grab's move.
pub fn move_statue<H: Host>(h: &mut H, p: &H::P, zone: &mut Theatre<H::G, H::N>) -> Result<()> {
    let Some(dir) = get_dir(h, p, zone)? else {
        return h.message(p, "Invalid move!");
    };
    h.lock(p, i32::MAX)?;
    zone.win = false;
    h.submit_mover(p, dir)
}

/// The mover pulse's `pulse()`: true ends it.
pub fn mover_pulse<H: Host>(h: &mut H, p: &H::P, dir: Dir) -> Result<bool> {
    let mut zone = h.theatre(p)?.ok_or(Error::Null)?;
    if zone.win {
        win(h, p, &mut zone)?;
        h.set_theatre(p, Some(zone))?;
        return Ok(true);
    }
    let statue = zone.statue.clone().ok_or(Error::Null)?;
    let from = h.ground_location(&statue)?;
    let (sx, sy) = dir.step();
    let next = [from[0] + sx, from[1] + sy, from[2]];
    let (ok, near, points) = h.find_path(from, next)?;
    if !ok || near || points > 2 {
        return Ok(true);
    }
    let maze = zone.maze.ok_or(Error::Null)?;
    if next == add(base(&zone)?, maze.end()) {
        zone.win = true;
    }
    move_statue_to(h, p, &mut zone, next)?;
    h.set_theatre(p, Some(zone))?;
    Ok(false)
}

/// The mover pulse's `stop()`.
pub fn mover_stop<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    h.unlock(p)
}

/// `observe(player)`.
pub fn observe<H: Host>(h: &mut H, p: &H::P, zone: &mut Theatre<H::G, H::N>) -> Result<()> {
    if h.attr_bool(p, CAMERA_ATTRIBUTE, false)? {
        reset_camera(h, p)?;
        return h.set_attr_bool(p, CAMERA_ATTRIBUTE, false);
    }
    h.message(
        p,
        "Click observe on the guardian to reset your camera, or use the command ::reset !",
    )?;
    let maze = zone.maze.ok_or(Error::Null)?;
    let l = add(base(zone)?, maze.camera());
    let (mut x, mut y) = (l[0], l[1]);
    let (y_inc, x_inc, speed) = (-10, 0, 95);
    let mut height = 798;
    h.set_attr_bool(p, CAMERA_ATTRIBUTE, true)?;
    if maze.0 == FOURTH {
        x += 11;
        y += 15;
        height = 799;
        h.camera(
            p,
            Camera::Position,
            [x + x_inc, y + y_inc, height, 1, speed],
        )?;
        return h.camera(p, Camera::Rotation, [x - 55, y - 25, height, 1, speed]);
    }
    h.camera(
        p,
        Camera::Position,
        [x + x_inc, y + y_inc, height, 1, speed],
    )?;
    h.camera(
        p,
        Camera::Rotation,
        [x + x_inc, y + y_inc, height, 1, speed],
    )
}

/// `reset(player)`.
pub fn reset<H: Host>(h: &mut H, p: &H::P, zone: &mut Theatre<H::G, H::N>) -> Result<()> {
    let maze = zone.maze.ok_or(Error::Null)?;
    let at = add(base(zone)?, maze.statue());
    move_statue_to(h, p, zone, at)
}
