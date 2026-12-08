//! The combat familiar classes: `SpiritWolfNPC`, `ThornySnailNPC`,
//! `ArcticBearNPC`, `SpiritJellyNPC`, `SpiritLarupiaNPC` and the six
//! classes of `MinotaurFamiliarNPC` with its `bullRush`. Each class's
//! constructor arguments, `getIds`, `isPoisonImmune` and `getCombatStyle`
//! overrides, its `specialMove` body and the pulses that body submits.
//!
//! The framework the classes extend (`Familiar`: `canCombatSpecial`,
//! `canAttack`, `sendFamiliarHit`, `visualizeSpecialMove`, `projectile`)
//! is `world::familiars`, reached here through [`Host`] services.
//!
//! Differential corpus: `fixtures/familiar-specials`
//! (oracle/familiar-specials), replayed by `tests/familiar_specials.rs`.
//! See docs/summoning.md.

/// A tile.
pub type Loc = [i32; 3];

/// The failure classes the corpus pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `NullPointerException`.
    Null,
    /// `ClassCastException` (`(Entity) special.getNode()` of a plain node).
    Cast,
    /// A service of the binding failed.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// What `special.getNode()` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Npc,
    Player,
    /// A node that is not an entity.
    Other,
}

/// `Animator.Priority`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Mid,
    High,
}

/// `new Animation(id[, priority])` (delay 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anim {
    pub id: i32,
    pub priority: Priority,
}
impl Anim {
    pub const fn mid(id: i32) -> Self {
        Self {
            id,
            priority: Priority::Mid,
        }
    }
}

/// `new Graphics(id[, height])` (delay 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gfx {
    pub id: i32,
    pub height: i32,
}
impl Gfx {
    pub const fn of(id: i32) -> Self {
        Self { id, height: 0 }
    }
}

/// `Projectile.magic` or `Projectile.ranged`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectileKind {
    Magic,
    Ranged,
}

/// One `Projectile.X(source, victim, id, start, end, delay, angle)` sent,
/// with the speed `setSpeed` gave it (otherwise the distance-based one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Projectile {
    pub kind: ProjectileKind,
    pub id: i32,
    pub start_height: i32,
    pub end_height: i32,
    pub delay: i32,
    pub angle: i32,
    pub speed: Option<i32>,
}

/// `CombatStyle` as the classes name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Melee,
    Magic,
}

/// The pulses the special moves submit to `GameWorld.getPulser()`.
#[derive(Clone, Debug, PartialEq)]
pub enum SpecialPulse<N> {
    /// `SpiritWolfNPC`'s `Pulse(2, this, npc)`: the NPC runs 3 tiles away.
    Howl { wolf: N, npc: N },
    /// `ThornySnailNPC`'s `Pulse(ticks, this, target)`: a magic hit of up
    /// to 8.
    Slime { snail: N, target: N, owner: N },
    /// `bullRush`'s `Pulse(ticks)`: `stun(target, 4)`.
    Stun { target: N },
}

/// The pinned `Skills` ids the classes use.
pub const ATTACK: i32 = 0;
pub const STRENGTH: i32 = 2;
pub const HUNTER: i32 = 21;

/// `WeaponInterface` styles.
pub const STYLE_ACCURATE: i32 = 0;
pub const STYLE_AGGRESSIVE: i32 = 1;
pub const STYLE_CONTROLLED: i32 = 2;
pub const STYLE_DEFENSIVE: i32 = 3;

/// `Sounds.WOLF_HOWL2_4265`.
pub const WOLF_HOWL: i32 = 4265;

/// The minotaurs of `MinotaurFamiliarNPC`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Metal {
    Bronze,
    Iron,
    Steel,
    Mithril,
    Adamant,
    Rune,
}

/// The classes of this module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    SpiritWolf,
    ThornySnail,
    ArcticBear,
    SpiritJelly,
    SpiritLarupia,
    Minotaur(Metal),
}

/// What a class's `construct(owner, id)` passes to its super constructor,
/// and the overrides read off the object.
#[derive(Clone, Debug, PartialEq)]
pub struct Construction {
    pub ticks: i32,
    pub pouch_id: i32,
    pub special_cost: i32,
    pub attack_style: i32,
    /// `BurdenBeast`'s container size, for a beast of burden.
    pub burden: Option<i32>,
    /// `boosts.add(new SkillBonus(skill, bonus))` in order.
    pub boosts: Vec<(i32, f64)>,
    /// `getIds()`.
    pub ids: [i32; 2],
    /// `isPoisonImmune()` (`NPC`'s false unless overridden).
    pub poison_immune: bool,
    /// `getCombatStyle()` (`Familiar`'s MAGIC unless overridden).
    pub style: Style,
}

impl Class {
    /// Every class, in the class scan's order of the pinned build.
    pub const ALL: [Class; 11] = [
        Class::ArcticBear,
        Class::Minotaur(Metal::Bronze),
        Class::Minotaur(Metal::Iron),
        Class::Minotaur(Metal::Steel),
        Class::Minotaur(Metal::Mithril),
        Class::Minotaur(Metal::Adamant),
        Class::Minotaur(Metal::Rune),
        Class::SpiritJelly,
        Class::SpiritLarupia,
        Class::SpiritWolf,
        Class::ThornySnail,
    ];

    /// The original's class name.
    pub fn name(self) -> &'static str {
        match self {
            Class::SpiritWolf => "content.global.skill.summoning.familiar.SpiritWolfNPC",
            Class::ThornySnail => "content.global.skill.summoning.familiar.ThornySnailNPC",
            Class::ArcticBear => "content.global.skill.summoning.familiar.ArcticBearNPC",
            Class::SpiritJelly => "content.global.skill.summoning.familiar.SpiritJellyNPC",
            Class::SpiritLarupia => "content.global.skill.summoning.familiar.SpiritLarupiaNPC",
            Class::Minotaur(metal) => match metal {
                Metal::Bronze => {
                    "content.global.skill.summoning.familiar.MinotaurFamiliarNPC$BronzeMinotaurNPC"
                }
                Metal::Iron => {
                    "content.global.skill.summoning.familiar.MinotaurFamiliarNPC$IronMinotaurNPC"
                }
                Metal::Steel => {
                    "content.global.skill.summoning.familiar.MinotaurFamiliarNPC$SteelMinotaurNPC"
                }
                Metal::Mithril => {
                    "content.global.skill.summoning.familiar.MinotaurFamiliarNPC$MithrilMinotaurNPC"
                }
                Metal::Adamant => {
                    "content.global.skill.summoning.familiar.MinotaurFamiliarNPC$AdamantMinotaurNPC"
                }
                Metal::Rune => {
                    "content.global.skill.summoning.familiar.MinotaurFamiliarNPC$RuneMinotaurNPC"
                }
            },
        }
    }

    /// The id of the class's no-argument constructor (the prototype the
    /// class scan registers).
    pub fn prototype_id(self) -> i32 {
        self.construction().ids[0]
    }

    /// The constructor's super call, the boosts it adds and the overrides.
    pub fn construction(self) -> Construction {
        let plain = |ticks, pouch_id, special_cost, attack_style, ids| Construction {
            ticks,
            pouch_id,
            special_cost,
            attack_style,
            burden: None,
            boosts: Vec::new(),
            ids,
            poison_immune: false,
            style: Style::Magic,
        };
        match self {
            Class::SpiritWolf => plain(600, 12047, 3, STYLE_ACCURATE, [6829, 6830]),
            Class::ThornySnail => Construction {
                burden: Some(3),
                poison_immune: true,
                ..plain(1600, 12019, 3, STYLE_DEFENSIVE, [6806, 6807])
            },
            Class::ArcticBear => Construction {
                boosts: vec![(HUNTER, 7.0)],
                ..plain(2800, 12057, 6, STYLE_CONTROLLED, [6839, 6840])
            },
            Class::SpiritJelly => plain(4300, 12027, 6, STYLE_AGGRESSIVE, [6992, 6993]),
            Class::SpiritLarupia => Construction {
                boosts: vec![(HUNTER, 5.0)],
                ..plain(4900, 12784, 6, STYLE_CONTROLLED, [7337, 7338])
            },
            Class::Minotaur(metal) => {
                let (ticks, pouch, ids) = match metal {
                    Metal::Bronze => (3000, 12073, [6853, 6854]),
                    Metal::Iron => (3700, 12075, [6855, 6856]),
                    Metal::Steel => (4600, 12077, [6857, 6858]),
                    Metal::Mithril => (5500, 12079, [6859, 6860]),
                    Metal::Adamant => (6600, 12081, [6861, 6862]),
                    Metal::Rune => (15100, 12083, [6863, 6864]),
                };
                Construction {
                    poison_immune: true,
                    style: if matches!(metal, Metal::Steel | Metal::Adamant) {
                        Style::Melee
                    } else {
                        Style::Magic
                    },
                    ..plain(ticks, pouch, 6, STYLE_DEFENSIVE, ids)
                }
            }
        }
    }

    /// The class whose `getIds()` holds `id`.
    pub fn for_npc(id: i32) -> Option<Class> {
        Class::ALL
            .into_iter()
            .find(|c| c.construction().ids.contains(&id))
    }
}

/// The world the special moves reach. `this` is the familiar the special
/// runs on; every method that is not a plain getter is one recorded call
/// of the corpus.
pub trait Host {
    type Node: Clone + PartialEq + std::fmt::Debug;
    type State;

    // ---- getters the original reads as fields (unrecorded)
    /// The familiar object's NPC (`this`).
    fn this(&mut self) -> Result<Self::Node>;
    /// The familiar's `owner` field.
    fn owner(&mut self) -> Result<Self::Node>;
    /// `node instanceof NPC` / `Player` / neither.
    fn kind(&mut self, node: &Self::Node) -> NodeKind;
    fn location(&mut self, node: &Self::Node) -> Result<Option<Loc>>;
    fn npc_id(&mut self, npc: &Self::Node) -> Result<i32>;
    fn walk_radius(&mut self, npc: &Self::Node) -> Result<i32>;
    /// `SpiritWolfNPC.cutscene != null` (the owner's "in-cutscene" read by
    /// the constructor).
    fn in_cutscene(&mut self) -> Result<bool>;
    /// `owner.getAttribute("wolf-dial", null) != null`.
    fn wolf_dialogue(&mut self) -> Result<bool>;

    // ---- the familiar framework (world::familiars)
    fn can_attack(&mut self, target: Option<&Self::Node>) -> Result<bool>;
    fn can_combat_special(&mut self, target: Option<&Self::Node>) -> Result<bool>;
    fn visualize_special_move(&mut self) -> Result<()>;
    fn send_familiar_hit(
        &mut self,
        target: Option<&Self::Node>,
        max_hit: i32,
        graphics: Option<Gfx>,
    ) -> Result<()>;
    /// `Familiar.projectile(target, id)`.
    fn familiar_projectile(&mut self, target: Option<&Self::Node>, id: i32) -> Result<()>;

    // ---- entities
    fn message(&mut self, player: &Self::Node, text: &str) -> Result<()>;
    fn play_audio(&mut self, player: &Self::Node, sound: i32) -> Result<()>;
    fn face_temporary(
        &mut self,
        entity: &Self::Node,
        target: Option<&Self::Node>,
        reset: Option<&Self::Node>,
        ticks: i32,
    ) -> Result<()>;
    fn visualize(&mut self, entity: &Self::Node, anim: Anim, gfx: Gfx) -> Result<()>;
    fn animate(&mut self, entity: &Self::Node, anim: Anim) -> Result<()>;
    fn graphics(&mut self, entity: &Self::Node, gfx: Gfx, delay: i32) -> Result<()>;
    fn projectile(
        &mut self,
        source: &Self::Node,
        target: Option<&Self::Node>,
        projectile: Projectile,
    ) -> Result<()>;
    /// `getProperties().getCombatPulse().setNextAttack(ticks)`.
    fn next_attack(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    fn static_level(&mut self, entity: &Self::Node, skill: i32) -> Result<i32>;
    fn update_level(
        &mut self,
        entity: &Self::Node,
        skill: i32,
        amount: i32,
        maximum: i32,
    ) -> Result<()>;
    /// ContentAPI `stun(entity, ticks)`.
    fn stun(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    /// `Pathfinder.find(entity, destination)` then `path.walk(entity)`.
    fn walk_to(&mut self, entity: &Self::Node, destination: Loc) -> Result<()>;
    fn cutscene_stop(&mut self, fade: bool) -> Result<()>;
    /// The "wolf-dial" dialogue's `handle(0, 0)`.
    fn wolf_dialogue_handle(&mut self) -> Result<()>;

    // ---- the combat of the snail's pulse
    fn battle_state(&mut self, attacker: &Self::Node, victim: &Self::Node) -> Result<Self::State>;
    fn accurate_impact(
        &mut self,
        style: Style,
        attacker: &Self::Node,
        victim: &Self::Node,
    ) -> Result<bool>;
    fn set_estimated_hit(&mut self, state: &mut Self::State, hit: i32) -> Result<()>;
    fn handle_impact(
        &mut self,
        target: &Self::Node,
        source: &Self::Node,
        hit: i32,
        style: Style,
        state: &mut Self::State,
    ) -> Result<()>;

    // ---- the world
    fn random(&mut self, max: i32) -> Result<i32>;
    fn randomize(&mut self, max: i32) -> Result<i32>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, delay: i32, pulse: SpecialPulse<Self::Node>) -> Result<()>;
}

/// `(Entity) special.getNode()`: a plain node throws.
fn entity<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<Option<H::Node>> {
    match node {
        Some(n) if h.kind(n) == NodeKind::Other => Err(Error::Cast),
        other => Ok(other.cloned()),
    }
}

fn located<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<Loc> {
    let node = node.ok_or(Error::Null)?;
    h.location(node)?.ok_or(Error::Null)
}

/// `Location.getDistance`: int differences squared, then the root.
fn distance(a: Loc, b: Loc) -> f64 {
    let x = a[0].wrapping_sub(b[0]);
    let y = a[1].wrapping_sub(b[1]);
    (x.wrapping_mul(x).wrapping_add(y.wrapping_mul(y)) as f64).sqrt()
}

/// `2 + (int) Math.floor(getLocation().getDistance(target.getLocation()) * 0.5)`.
fn hit_delay<H: Host>(h: &mut H, target: Option<&H::Node>) -> Result<i32> {
    let me = h.this()?;
    let from = h.location(&me)?.ok_or(Error::Null)?;
    let to = located(h, target)?;
    Ok(2 + (distance(from, to) * 0.5).floor() as i32)
}

/// `Direction.getLogicalDirection(location, l)` as its step.
pub fn logical_direction(location: Loc, l: Loc) -> (i32, i32) {
    let offset_x = (l[0] - location[0]).abs();
    let offset_y = (l[1] - location[1]).abs();
    if offset_x > offset_y {
        if l[0] > location[0] { (1, 0) } else { (-1, 0) }
    } else if l[1] < location[1] {
        (0, -1)
    } else {
        (0, 1)
    }
}

/// The class's `specialMove(special)`; `node` is `special.getNode()`.
pub fn special_move<H: Host>(h: &mut H, class: Class, node: Option<&H::Node>) -> Result<bool> {
    match class {
        Class::SpiritWolf => howl(h, node),
        Class::ThornySnail => slime_spray(h, node),
        Class::ArcticBear => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.animate(&me, Anim::mid(4926))?;
            h.graphics(&me, Gfx::of(1405), 0)?;
            h.projectile(
                &me,
                target.as_ref(),
                Projectile {
                    kind: ProjectileKind::Magic,
                    id: 1406,
                    start_height: 40,
                    end_height: 40,
                    delay: 1,
                    angle: 10,
                    speed: Some(25),
                },
            )?;
            h.send_familiar_hit(target.as_ref(), 15, Some(Gfx::of(1407)))?;
            Ok(true)
        }
        Class::SpiritJelly => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.face_temporary(&me, target.as_ref(), None, 2)?;
            h.send_familiar_hit(target.as_ref(), 13, None)?;
            h.animate(&me, Anim::mid(8575))?;
            h.projectile(&me, target.as_ref(), magic(1360, 40, 36, 51, 10))?;
            let target = target.ok_or(Error::Null)?;
            let level = h.static_level(&target, ATTACK)?;
            h.update_level(&target, ATTACK, -3, level.wrapping_sub(3))?;
            Ok(true)
        }
        Class::SpiritLarupia => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let t = target.clone().ok_or(Error::Null)?;
            let level = h.static_level(&t, STRENGTH)?;
            h.update_level(&t, STRENGTH, -1, level.wrapping_sub(1))?;
            let me = h.this()?;
            h.face_temporary(&me, target.as_ref(), None, 2)?;
            h.familiar_projectile(target.as_ref(), 1371)?;
            h.send_familiar_hit(target.as_ref(), 10, None)?;
            h.visualize(&me, Anim::mid(5229), Gfx::of(1370))?;
            Ok(true)
        }
        Class::Minotaur(metal) => {
            let max_hit = match metal {
                Metal::Bronze => 4,
                Metal::Iron => 6,
                Metal::Steel => 9,
                Metal::Mithril => 13,
                Metal::Adamant => 16,
                Metal::Rune => 20,
            };
            bull_rush(h, metal, node, max_hit)
        }
    }
}

fn magic(id: i32, start_height: i32, end_height: i32, delay: i32, angle: i32) -> Projectile {
    Projectile {
        kind: ProjectileKind::Magic,
        id,
        start_height,
        end_height,
        delay,
        angle,
        speed: None,
    }
}

/// `SpiritWolfNPC.specialMove` (Howl).
fn howl<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<bool> {
    let owner = h.owner()?;
    let npc = match node {
        Some(n) if h.kind(n) == NodeKind::Npc => n.clone(),
        _ => {
            h.message(
                &owner,
                "You can only target monsters with this special move.",
            )?;
            return Ok(false);
        }
    };
    if h.walk_radius(&npc)? > 20 {
        h.message(
            &owner,
            "This monster won't get intimidated by your familiar.",
        )?;
        return Ok(false);
    }
    if h.in_cutscene()? {
        if h.npc_id(&npc)? != 6990 {
            h.message(&owner, "You can't do this right now.")?;
            return Ok(false);
        }
        if h.wolf_dialogue()? {
            h.wolf_dialogue_handle()?;
        } else {
            h.cutscene_stop(true)?;
        }
        return Ok(false);
    }
    if !h.can_attack(Some(&npc))? {
        return Ok(false);
    }
    h.visualize_special_move()?;
    h.play_audio(&owner, WOLF_HOWL)?;
    let me = h.this()?;
    h.face_temporary(&me, Some(&npc), Some(&owner), 2)?;
    h.visualize(
        &me,
        Anim::mid(8293),
        Gfx {
            id: 1334,
            height: 96,
        },
    )?;
    h.projectile(&me, Some(&npc), magic(1333, 40, 36, 50, 5))?;
    h.submit(2, SpecialPulse::Howl { wolf: me, npc })?;
    Ok(true)
}

/// `ThornySnailNPC.specialMove` (Slime Spray).
fn slime_spray<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<bool> {
    let target = entity(h, node)?;
    if !h.can_combat_special(target.as_ref())? {
        return Ok(false);
    }
    h.visualize_special_move()?;
    let me = h.this()?;
    h.visualize(
        &me,
        Anim {
            id: 8148,
            priority: Priority::High,
        },
        Gfx::of(1385),
    )?;
    h.projectile(&me, target.as_ref(), magic(1386, 40, 36, 51, 10))?;
    let ticks = hit_delay(h, target.as_ref())?;
    h.next_attack(&me, 4)?;
    h.face_temporary(&me, target.as_ref(), None, 2)?;
    // The pulse captures `owner` when it runs; the field never changes.
    let owner = h.owner()?;
    let target = target.ok_or(Error::Null)?;
    h.submit(
        ticks,
        SpecialPulse::Slime {
            snail: me,
            target,
            owner,
        },
    )?;
    Ok(true)
}

/// `MinotaurFamiliarNPC.bullRush(familiar, special, maxHit)`.
fn bull_rush<H: Host>(
    h: &mut H,
    metal: Metal,
    node: Option<&H::Node>,
    max_hit: i32,
) -> Result<bool> {
    let target = entity(h, node)?;
    if !h.can_combat_special(target.as_ref())? {
        return Ok(false);
    }
    let hit = h.random(max_hit)?;
    h.send_familiar_hit(target.as_ref(), hit, None)?;
    let me = h.this()?;
    h.projectile(&me, target.as_ref(), magic(1497, 80, 36, 70, 10))?;
    h.visualize(&me, Anim::mid(8026), Gfx::of(1496))?;
    if !matches!(metal, Metal::Bronze | Metal::Rune) && h.random(10)? < 6 {
        let ticks = hit_delay(h, target.as_ref())?;
        let target = target.ok_or(Error::Null)?;
        h.submit(ticks, SpecialPulse::Stun { target })?;
    }
    Ok(true)
}

/// A submitted pulse's `pulse()`.
pub fn pulse<H: Host>(h: &mut H, pulse: &SpecialPulse<H::Node>) -> Result<bool> {
    match pulse {
        SpecialPulse::Howl { wolf, npc } => {
            h.face_temporary(npc, Some(wolf), None, 2)?;
            let location = h.location(wolf)?.ok_or(Error::Null)?;
            let at = h.location(npc)?.ok_or(Error::Null)?;
            let (dx, dy) = logical_direction(location, at);
            let destination = [at[0] + dx * 3, at[1] + dy * 3, at[2]];
            h.walk_to(npc, destination)?;
            Ok(true)
        }
        SpecialPulse::Slime {
            snail,
            target,
            owner,
        } => {
            let mut state = h.battle_state(snail, target)?;
            let mut hit = 0;
            if h.accurate_impact(Style::Magic, snail, target)? {
                hit = h.randomize(8)?;
            }
            h.set_estimated_hit(&mut state, hit)?;
            h.handle_impact(target, owner, hit, Style::Magic, &mut state)?;
            h.graphics(target, Gfx::of(1387), 0)?;
            Ok(true)
        }
        SpecialPulse::Stun { target } => {
            h.stun(target, 4)?;
            Ok(true)
        }
    }
}
