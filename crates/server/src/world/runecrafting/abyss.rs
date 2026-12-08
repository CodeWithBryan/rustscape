//! `content.global.skill.runecrafting.abyss`: `AbyssPlugin` (its listeners,
//! the Mage of Zamorak's teleport, the outer ring's obstacles and the inner
//! ring's rifts), `AbyssLoc` (the polar locations) and `AbyssalNPC`'s
//! pouch drop.
//!
//! The listeners' lambdas are [`Listener`]s, dispatched by [`handle`]; the
//! obstacles' queued script is [`Obstacle`] (`ruins::Script::Obstacle`), the
//! teleport's `Pulse(2, player)` is `WorldPulse::Abyss`.
use super::{Error, Host, Kind, Loc, Node, Result, WorldPulse, altar_for_object, ruins};

pub const PLUGIN_CLASS: &str = "content.global.skill.runecrafting.abyss.AbyssPlugin";
/// `this::class.java` inside the companion object.
pub const COMPANION_CLASS: &str = "content.global.skill.runecrafting.abyss.AbyssPlugin$Companion";
pub const NPC_CLASS: &str = "content.global.skill.runecrafting.abyss.AbyssalNPC";
pub const DARK_MAGE_CLASS: &str = "content.global.skill.runecrafting.abyss.DarkMageDialogue";
pub const ZAMORAK_MAGE_CLASS: &str = "content.global.skill.runecrafting.abyss.ZamorakMageDialogue";
/// The teleport pulse's class (an anonymous object in the companion's
/// `teleport`).
pub const PULSE_CLASS: &str =
    "content.global.skill.runecrafting.abyss.AbyssPlugin$Companion$teleport$1";

/// `NPCs.MAGE_OF_ZAMORAK_2259`, `NPCs.DARK_MAGE_2262`.
pub const MAGE_OF_ZAMORAK: i32 = 2259;
pub const DARK_MAGE: i32 = 2262;
/// `Sceneries.PASSAGE_7154`, `ROCK_7158`, `TENDRILS_7161`, `BOIL_7165`,
/// `EYES_7168`, `GAP_7164`.
pub const PASSAGE: i32 = 7154;
pub const ROCK: i32 = 7158;
pub const TENDRILS: i32 = 7161;
pub const BOIL: i32 = 7165;
pub const EYES: i32 = 7168;
pub const GAP: i32 = 7164;
/// `Items.TINDERBOX_590`.
pub const TINDERBOX: i32 = 590;
/// The obstacles' varbit.
pub const OBSTACLE_VARBIT: i32 = 625;
pub const MINE_PROGRESS: i32 = 12;
pub const CHOP_PROGRESS: i32 = 14;
pub const BURN_PROGRESS: i32 = 16;
pub const DISTRACT_PROGRESS: i32 = 18;
/// `Skills.MINING`, `WOODCUTTING`, `FIREMAKING`, `THIEVING`, `AGILITY`.
pub const MINING: i32 = 14;
pub const WOODCUTTING: i32 = 8;
pub const FIREMAKING: i32 = 11;
pub const THIEVING: i32 = 17;
pub const AGILITY: i32 = 16;
/// `Animations.HUMAN_LIGHT_FIRE_WITH_TINDERBOX_733`,
/// `HUMAN_SQUEEZE_INTO_GAP_1331`; the staff's distract animation and
/// graphics.
pub const BURN_ANIMATION: i32 = 733;
pub const SQUEEZE_ANIMATION: i32 = 1331;
pub const STAFF_ANIMATION: i32 = 10184;
pub const STAFF_GRAPHICS: i32 = 1773;
/// The chaos rift's end: the shortcut past the chaos altar's maze.
pub const CHAOS_END: Loc = [2269, 4840, 0];
pub const TELEPORT_CHAT: &str = "Veniens! Sallakar! Rinnesset!";
/// `Animation(1979)`, `Graphics(4)` of the mage.
pub const MAGE_ANIMATION: i32 = 1979;
pub const MAGE_GRAPHICS: i32 = 4;

pub const DISTRACT_THIEF: &str = "You use your thieving skills to misdirect the eyes...";
pub const DISTRACT_STAFF: &str = "You use your runecrafting staff to misdirect the eyes...";
pub const DISTRACT_SNEAK: &str = "...and sneak past while they're not looking.";
pub const DISTRACT_FAIL: &str = "...but fail to distract the eyes.";

/// `distractEmotes`.
pub const DISTRACT_EMOTES: [i32; 32] = [
    855, 856, 857, 858, 859, 860, 861, 862, 863, 864, 865, 866, 2113, 2109, 2111, 2106, 2107, 2108,
    0x558, 2105, 2110, 2112, 0x84F, 0x850, 1131, 1130, 1129, 1128, 1745, 3544, 3543, 2836,
];

/// `AbyssLoc.talismanStaff`.
pub const TALISMAN_STAFF: [i32; 13] = [
    13630, 13631, 13632, 13633, 13634, 13635, 13636, 13637, 13638, 13639, 13640, 13641, 13642,
];

/// `AbyssLoc.origin`, `outerRadius`.
pub const ORIGIN: Loc = [3039, 4832, 0];
pub const OUTER_RADIUS: f64 = 25.1;

/// The original loops `attract` until a location is valid; past this many
/// steps the binding stops with an error instead of hanging the world (the
/// original would loop for ever).
pub const MAX_ATTRACT: i32 = 100_000;

/// `AbyssLoc(radius, angle)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AbyssLoc {
    pub radius: f64,
    pub angle: f64,
}
impl AbyssLoc {
    /// `attract(steps)`.
    pub fn attract(self, steps: i32) -> Self {
        Self {
            radius: self.radius - f64::from(steps),
            angle: self.angle,
        }
    }
    /// `getSegment()`.
    pub fn segment(self) -> i32 {
        let angle_to_circle = self.angle * 12.0 / (2.0 * std::f64::consts::PI);
        // Kotlin's Double.toInt(): truncation, saturating, NaN is 0.
        let angle_segment = (angle_to_circle + 0.5) as i32;
        9i32.wrapping_sub(angle_segment).rem_euclid(12)
    }
    /// `toAbs()`.
    pub fn to_abs(self) -> Loc {
        let x = (self.radius * self.angle.cos()) as i32;
        let y = (self.radius * self.angle.sin()) as i32;
        [
            ORIGIN[0].wrapping_add(x),
            ORIGIN[1].wrapping_add(y),
            ORIGIN[2],
        ]
    }
    /// `fromAbs(loc)`.
    pub fn from_abs(at: Loc) -> Self {
        let x = at[0].wrapping_sub(ORIGIN[0]);
        let y = at[1].wrapping_sub(ORIGIN[1]);
        let squares = x.wrapping_mul(x).wrapping_add(y.wrapping_mul(y));
        Self {
            radius: f64::from(squares).sqrt(),
            angle: fdlibm::atan2(f64::from(y), f64::from(x)),
        }
    }
    /// `isValid()`.
    pub fn is_valid<H: Host + ?Sized>(self, h: &mut H) -> Result<bool> {
        let abs = self.to_abs();
        Ok(h.teleport_permitted(abs)? && !h.object_at(abs)?)
    }
    /// `randomLoc()`: `Random.nextDouble() * 2 * Math.PI` on the outer ring.
    pub fn random<H: Host + ?Sized>(h: &mut H) -> Result<Self> {
        let angle = h.kotlin_random_double()? * 2.0 * std::f64::consts::PI;
        Ok(Self {
            radius: OUTER_RADIUS,
            angle,
        })
    }
}

/// One of `defineListeners`' registrations, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Registration {
    /// `definePlugin(X())`.
    Define(&'static str),
    /// `on(id, type, option)`, or `on(type, option)` for every node
    /// (`id` `None`).
    On {
        id: Option<i32>,
        kind: Kind,
        option: &'static str,
        listener: Listener,
    },
}

/// The lambdas `defineListeners` registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listener {
    Teleport,
    RepairPouches,
    ExitThrough,
    GoThrough,
    Mine,
    Chop,
    BurnDown,
    Distract,
    Squeeze,
}
impl Listener {
    /// The lambda's class (`AbyssPlugin$defineListeners$<n>`).
    pub fn class(self) -> String {
        let n = self as usize + 1;
        format!("{PLUGIN_CLASS}$defineListeners${n}")
    }
}

pub fn registrations() -> Vec<Registration> {
    use Listener as L;
    let on = |id, kind, option, listener| Registration::On {
        id,
        kind,
        option,
        listener,
    };
    vec![
        Registration::Define(NPC_CLASS),
        Registration::Define(DARK_MAGE_CLASS),
        Registration::Define(ZAMORAK_MAGE_CLASS),
        on(Some(MAGE_OF_ZAMORAK), Kind::Npc, "teleport", L::Teleport),
        on(
            Some(DARK_MAGE),
            Kind::Npc,
            "repair-pouches",
            L::RepairPouches,
        ),
        on(None, Kind::Scenery, "exit-through", L::ExitThrough),
        on(Some(PASSAGE), Kind::Scenery, "go-through", L::GoThrough),
        on(Some(ROCK), Kind::Scenery, "mine", L::Mine),
        on(Some(TENDRILS), Kind::Scenery, "chop", L::Chop),
        on(Some(BOIL), Kind::Scenery, "burn-down", L::BurnDown),
        on(Some(EYES), Kind::Scenery, "distract", L::Distract),
        on(Some(GAP), Kind::Scenery, "squeeze-through", L::Squeeze),
    ]
}

/// What an obstacle is: its skill, progress varbit value and messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObstacleKind {
    Mine,
    Chop,
    Burn,
    /// The eyes, distracted with a talisman staff wielded (`staff`) or not.
    Distract {
        staff: bool,
    },
    Squeeze,
}
impl ObstacleKind {
    pub fn skill(self) -> i32 {
        match self {
            Self::Mine => MINING,
            Self::Chop => WOODCUTTING,
            Self::Burn => FIREMAKING,
            Self::Distract { .. } => THIEVING,
            Self::Squeeze => AGILITY,
        }
    }
    pub fn progress(self) -> Option<i32> {
        match self {
            Self::Mine => Some(MINE_PROGRESS),
            Self::Chop => Some(CHOP_PROGRESS),
            Self::Burn => Some(BURN_PROGRESS),
            Self::Distract { .. } => Some(DISTRACT_PROGRESS),
            Self::Squeeze => None,
        }
    }
    pub fn messages(self) -> [&'static str; 3] {
        match self {
            Self::Mine => [
                "You attempt to mine your way through...",
                "...and manage to break through the rock.",
                "...but fail to break-up the rock.",
            ],
            Self::Chop => [
                "You attempt to chop your way through...",
                "...and manage to chop down the tendrils.",
                "...but fail to cut through the tendrils.",
            ],
            Self::Burn => [
                "You attempt to burn your way through...",
                "...and manage to burn it down and get past.",
                "...but fail to set it on fire.",
            ],
            Self::Distract { staff } => [
                if staff {
                    DISTRACT_STAFF
                } else {
                    DISTRACT_THIEF
                },
                DISTRACT_SNEAK,
                DISTRACT_FAIL,
            ],
            Self::Squeeze => [
                "You attempt to squeeze through the narrow gap...",
                "...and you manage to crawl through.",
                "...but fail to crawl through.",
            ],
        }
    }
}

/// `handleObstacle`'s queued script: the obstacle's kind and location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Obstacle {
    pub kind: ObstacleKind,
    pub at: Loc,
}

/// A listener's lambda over `node` (the NPC for the NPC options).
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    listener: Listener,
    node: &Node,
    npc: Option<&H::Npc>,
) -> Result<bool> {
    match listener {
        Listener::Teleport => {
            teleport(h, npc.ok_or(Error::Cast)?)?;
            Ok(true)
        }
        Listener::RepairPouches => {
            // player.dialogueInterpreter.open(node.id, node, true).
            h.open_npc_dialogue(npc.ok_or(Error::Cast)?)?;
            Ok(true)
        }
        Listener::ExitThrough => {
            if node.kind != Kind::Scenery {
                return Err(Error::Cast);
            }
            let altar = altar_for_object(node.id);
            if altar.is_some_and(|a| a.name == "CHAOS") {
                if ruins::check_req(h, altar.ok_or(Error::Null)?)? {
                    h.teleport(CHAOS_END)?;
                }
            } else if let Some(altar) = altar {
                // Altar.enterRift.
                if ruins::check_req(h, altar)? {
                    let end = match altar.ruin() {
                        Some(ruin) => ruin.end,
                        None => h.player_location()?,
                    };
                    h.teleport(end)?;
                }
            }
            Ok(true)
        }
        Listener::GoThrough => {
            let to = inner_ring(h, node.location.ok_or(Error::Null)?)?;
            h.teleport(to)?;
            Ok(true)
        }
        Listener::Mine | Listener::Chop => {
            let pickaxe = listener == Listener::Mine;
            let Some(animation) = h.tool_animation(pickaxe)? else {
                h.message(if pickaxe {
                    "You need a pickaxe in order to do that."
                } else {
                    "You need an axe in order to do that."
                })?;
                return Ok(true);
            };
            let kind = if pickaxe {
                ObstacleKind::Mine
            } else {
                ObstacleKind::Chop
            };
            handle_obstacle(h, node, kind, animation, (-1, 0))
        }
        Listener::BurnDown => {
            if !h.in_inventory(TINDERBOX, 1)? {
                h.message("You don't have a tinderbox to burn it.")?;
                return Ok(true);
            }
            handle_obstacle(
                h,
                node,
                ObstacleKind::Burn,
                (BURN_ANIMATION, "MID"),
                (-1, 0),
            )
        }
        Listener::Distract => {
            // The emote is drawn before the weapon is read.
            let emote = DISTRACT_EMOTES
                [super::craft::random_range(h, 0, DISTRACT_EMOTES.len() as i32)? as usize];
            let weapon = h.item_from_equipment("WEAPON")?;
            if weapon.is_some_and(|w| TALISMAN_STAFF.contains(&w)) {
                handle_obstacle(
                    h,
                    node,
                    ObstacleKind::Distract { staff: true },
                    (STAFF_ANIMATION, "MID"),
                    (STAFF_GRAPHICS, 0),
                )
            } else {
                handle_obstacle(
                    h,
                    node,
                    ObstacleKind::Distract { staff: false },
                    (emote, "MID"),
                    (-1, 0),
                )
            }
        }
        Listener::Squeeze => handle_obstacle(
            h,
            node,
            ObstacleKind::Squeeze,
            (SQUEEZE_ANIMATION, "MID"),
            (-1, 0),
        ),
    }
}

/// The companion's `teleport(player, npc)`.
pub fn teleport<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    let mut to = AbyssLoc::random(h)?;
    let mut steps = 0;
    while !to.is_valid(h)? {
        steps += 1;
        if steps > MAX_ATTRACT {
            return Err(Error::Binding(
                "AbyssPlugin.teleport: no valid location on the ring (the original loops for ever)"
                    .into(),
            ));
        }
        to = to.attract(1);
    }
    h.lock(3)?;
    h.npc_visualize(npc, MAGE_ANIMATION, MAGE_GRAPHICS)?;
    h.npc_chat(npc, TELEPORT_CHAT)?;
    h.decrement_prayer_points(100.0)?;
    h.remove_timer("Skulled")?;
    h.register_skulled(2000)?;
    h.submit(WorldPulse::Abyss {
        npc: npc.clone(),
        to,
    })
}

/// The teleport pulse's body.
pub fn teleport_step<H: Host + ?Sized>(h: &mut H, npc: &H::Npc, to: AbyssLoc) -> Result<bool> {
    // rotateObstacles.
    h.set_varbit(OBSTACLE_VARBIT, to.segment(), true)?;
    h.teleport(to.to_abs())?;
    h.npc_reset_masks(npc)?;
    Ok(true)
}

/// `innerRing(node)`.
pub fn inner_ring<H: Host + ?Sized>(h: &mut H, at: Loc) -> Result<Loc> {
    let mut to = AbyssLoc::from_abs(at).attract(5);
    let mut steps = 0;
    while !to.is_valid(h)? {
        steps += 1;
        if steps > MAX_ATTRACT {
            return Err(Error::Binding(
                "AbyssPlugin.innerRing: no valid location (the original loops for ever)".into(),
            ));
        }
        to = to.attract(1);
    }
    Ok(to.to_abs())
}

/// `handleObstacle(obstacle, player, skill, varbitVal, animation,
/// messages, graphics)`.
pub fn handle_obstacle<H: Host + ?Sized>(
    h: &mut H,
    obstacle: &Node,
    kind: ObstacleKind,
    (animation, priority): (i32, &str),
    (graphics, height): (i32, i32),
) -> Result<bool> {
    let name = h.node_name(obstacle)?;
    let name = name.as_deref().unwrap_or("null");
    h.log(COMPANION_CLASS, "FINE", &format!("handled abyss {name}"))?;
    h.lock(8)?;
    h.visualize(animation, priority, graphics, height)?;
    let at = obstacle.location.ok_or(Error::Null)?;
    h.queue_script(1, "SOFT", ruins::Script::Obstacle(Obstacle { kind, at }))?;
    Ok(true)
}

/// The obstacle's script at `counter`.
pub fn obstacle_step<H: Host + ?Sized>(h: &mut H, o: Obstacle, counter: i32) -> Result<bool> {
    let messages = o.kind.messages();
    match counter {
        1 => h.message(messages[0])?,
        3 => {
            let staff = messages[0] == DISTRACT_STAFF;
            if staff || h.random(100)? < h.stat_level(o.kind.skill())?.wrapping_add(1) {
                h.message(&colorize(&format!("%G{}", messages[1])))?;
                if let Some(value) = o.kind.progress() {
                    h.set_varbit(OBSTACLE_VARBIT, value, false)?;
                }
            } else {
                h.message(&colorize(&format!("%R{}", messages[2])))?;
                h.unlock()?;
                h.animate_api(-1, false)?;
                return h.stop_executing();
            }
        }
        5 => {
            if let Some(value) = o.kind.progress() {
                h.set_varbit(OBSTACLE_VARBIT, value | 1, false)?;
            }
        }
        7 => {
            h.unlock()?;
            let to = inner_ring(h, o.at)?;
            h.teleport(to)?;
            h.animate_api(-1, false)?;
            return h.stop_executing();
        }
        _ => {}
    }
    Ok(false)
}

/// `core.tools.colorize(line)`.
pub fn colorize(line: &str) -> String {
    crate::world::content_api::api_files::colorize(line)
}

/// `AbyssalNPC.getIds()`.
pub const ABYSSAL_IDS: [i32; 3] = [2263, 2264, 2265];

/// `RunePouch.SMALL..GIANT`: the pouch and its decayed id (`pouch + 1`).
pub const POUCHES: [(i32, i32); 4] = [(5509, 5510), (5510, 5511), (5512, 5513), (5514, 5515)];
/// `WizardKorvakDialogue.medPouchObtainedAttr`.
pub const MED_POUCH_OBTAINED: &str = "/save:med-pouch-obtained";

/// `AbyssalNPC.finalizeDeath(killer)` after `super.finalizeDeath`: the
/// pouch roll of a player killer.
pub fn abyssal_finalize_death<H: Host + ?Sized>(h: &mut H, killer_is_player: bool) -> Result<()> {
    if !killer_is_player {
        return Ok(());
    }
    if h.random(750)? < 12
        && let Some(pouch) = abyssal_pouch(h)?
    {
        h.create_drop(pouch)?;
    }
    Ok(())
}

/// `AbyssalNPC.getPouch(player)`.
pub fn abyssal_pouch<H: Host + ?Sized>(h: &mut H) -> Result<Option<i32>> {
    let [small, medium, large, giant] = POUCHES;
    if !h.has_item(small.0)? {
        return Ok(Some(small.0));
    }
    if !h.has_item(medium.0)? && !h.has_item(medium.1)? {
        if !h.attribute_bool(MED_POUCH_OBTAINED, false)? {
            h.set_attribute_bool(MED_POUCH_OBTAINED, true)?;
        }
        return Ok(Some(medium.0));
    }
    for (pouch, decayed) in [large, giant] {
        if !h.has_item(pouch)? && !h.has_item(decayed)? {
            return Ok(Some(pouch));
        }
    }
    Ok(None)
}

/// `Math.atan2`, which is `StrictMath.atan2`: fdlibm's `e_atan2.c` and
/// `s_atan.c` (the platform's correctly rounded atan2 differs in the last
/// place for some inputs). The constants are fdlibm's literals, kept as
/// written.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
pub mod fdlibm {
    const ATANHI: [f64; 4] = [
        4.636_476_090_008_060_935_15e-01,
        7.853_981_633_974_482_789_99e-01,
        9.827_937_232_473_290_540_82e-01,
        1.570_796_326_794_896_558_00e+00,
    ];
    const ATANLO: [f64; 4] = [
        2.269_877_745_296_168_709_24e-17,
        3.061_616_997_868_383_017_93e-17,
        1.390_331_103_123_099_845_16e-17,
        6.123_233_995_736_766_035_87e-17,
    ];
    const AT: [f64; 11] = [
        3.333_333_333_333_293_180_27e-01,
        -1.999_999_999_987_648_324_76e-01,
        1.428_571_427_250_346_637_11e-01,
        -1.111_111_040_546_235_578_80e-01,
        9.090_887_133_436_506_561_96e-02,
        -7.691_876_205_044_829_994_95e-02,
        6.661_073_137_387_531_206_69e-02,
        -5.833_570_133_790_573_486_45e-02,
        4.976_877_994_615_932_360_17e-02,
        -3.653_157_274_421_691_552_70e-02,
        1.628_582_011_536_578_236_23e-02,
    ];
    const HUGE: f64 = 1.0e300;
    const TINY: f64 = 1.0e-300;
    const PI_O_4: f64 = 7.853_981_633_974_482_790_0e-01;
    const PI_O_2: f64 = 1.570_796_326_794_896_558_0e+00;
    const PI: f64 = 3.141_592_653_589_793_116_0e+00;
    const PI_LO: f64 = 1.224_646_799_147_353_177_2e-16;

    fn hi(x: f64) -> i32 {
        (x.to_bits() >> 32) as i32
    }
    fn lo(x: f64) -> u32 {
        x.to_bits() as u32
    }

    /// `s_atan.c`.
    #[allow(clippy::excessive_precision)]
    pub fn atan(mut x: f64) -> f64 {
        let hx = hi(x);
        let ix = hx & 0x7fff_ffff;
        if ix >= 0x4410_0000 {
            if ix > 0x7ff0_0000 || (ix == 0x7ff0_0000 && lo(x) != 0) {
                return x + x;
            }
            return if hx > 0 {
                ATANHI[3] + ATANLO[3]
            } else {
                -ATANHI[3] - ATANLO[3]
            };
        }
        let id: i32;
        if ix < 0x3fdc_0000 {
            if ix < 0x3e20_0000 && HUGE + x > 1.0 {
                return x;
            }
            id = -1;
        } else {
            x = x.abs();
            if ix < 0x3ff3_0000 {
                if ix < 0x3fe6_0000 {
                    id = 0;
                    x = (2.0 * x - 1.0) / (2.0 + x);
                } else {
                    id = 1;
                    x = (x - 1.0) / (x + 1.0);
                }
            } else if ix < 0x4003_8000 {
                id = 2;
                x = (x - 1.5) / (1.0 + 1.5 * x);
            } else {
                id = 3;
                x = -1.0 / x;
            }
        }
        let z = x * x;
        let w = z * z;
        let s1 = z * (AT[0] + w * (AT[2] + w * (AT[4] + w * (AT[6] + w * (AT[8] + w * AT[10])))));
        let s2 = w * (AT[1] + w * (AT[3] + w * (AT[5] + w * (AT[7] + w * AT[9]))));
        if id < 0 {
            return x - x * (s1 + s2);
        }
        let id = id as usize;
        let z = ATANHI[id] - ((x * (s1 + s2) - ATANLO[id]) - x);
        if hx < 0 { -z } else { z }
    }

    /// `e_atan2.c`.
    pub fn atan2(y: f64, x: f64) -> f64 {
        let (hx, lx) = (hi(x), lo(x));
        let ix = hx & 0x7fff_ffff;
        let (hy, ly) = (hi(y), lo(y));
        let iy = hy & 0x7fff_ffff;
        let nan = |i: i32, l: u32| (i as u32 | ((l | l.wrapping_neg()) >> 31)) > 0x7ff0_0000;
        if nan(ix, lx) || nan(iy, ly) {
            return x + y;
        }
        if (hx.wrapping_sub(0x3ff0_0000) as u32 | lx) == 0 {
            return atan(y);
        }
        let m = ((hy >> 31) & 1) | ((hx >> 30) & 2);
        if (iy as u32 | ly) == 0 {
            return match m {
                0 | 1 => y,
                2 => PI + TINY,
                _ => -PI - TINY,
            };
        }
        if (ix as u32 | lx) == 0 {
            return if hy < 0 {
                -PI_O_2 - TINY
            } else {
                PI_O_2 + TINY
            };
        }
        if ix == 0x7ff0_0000 {
            if iy == 0x7ff0_0000 {
                return match m {
                    0 => PI_O_4 + TINY,
                    1 => -PI_O_4 - TINY,
                    2 => 3.0 * PI_O_4 + TINY,
                    _ => -3.0 * PI_O_4 - TINY,
                };
            }
            return match m {
                0 => 0.0,
                1 => -0.0,
                2 => PI + TINY,
                _ => -PI - TINY,
            };
        }
        if iy == 0x7ff0_0000 {
            return if hy < 0 {
                -PI_O_2 - TINY
            } else {
                PI_O_2 + TINY
            };
        }
        let k = (iy - ix) >> 20;
        let z = if k > 60 {
            PI_O_2 + 0.5 * PI_LO
        } else if hx < 0 && k < -60 {
            0.0
        } else {
            atan((y / x).abs())
        };
        match m {
            0 => z,
            1 => -z,
            2 => PI - (z - PI_LO),
            _ => (z - PI_LO) - PI,
        }
    }
}
