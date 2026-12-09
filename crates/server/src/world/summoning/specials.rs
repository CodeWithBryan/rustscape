//! The familiar classes: the combat ones (`SpiritWolfNPC`,
//! `ThornySnailNPC`, `ArcticBearNPC`, `SpiritJellyNPC`, `SpiritLarupiaNPC`
//! and the six classes of `MinotaurFamiliarNPC` with its `bullRush`) and
//! the skilling ones (the foragers `AlbinoRatNPC`, `GraniteCrabNPC`,
//! `GraniteLobsterNPC`, `IbisNPC`, `MagpieNPC`, `EvilTurnipNPC`, and
//! `SpiritKyattNPC`). Each class's constructor arguments, `getIds`,
//! `isPoisonImmune` and `getCombatStyle` overrides, its `specialMove` body
//! and the pulses that body submits; a forager's items, `getRandom`,
//! `handlePassiveAction` and `produceItem` override; the
//! `visualizeSpecialMove` overrides.
//!
//! The framework the classes extend (`Familiar`: `canCombatSpecial`,
//! `canAttack`, `sendFamiliarHit`, `visualizeSpecialMove`, `projectile`)
//! is `world::familiars`, reached here through [`Host`] services.
//!
//! Differential corpus: `fixtures/familiar-specials`
//! (oracle/familiar-specials), replayed by `tests/familiar_specials.rs`.
//! See docs/summoning.md.

pub mod combat;
pub mod drops;
pub mod handlers;
pub mod items;
pub mod kotlin;
pub mod other;
pub mod plugins;
pub mod scenery;
pub mod support;
pub use combat::{Battle, Counter, Void};
pub use other::{gaze_skill, is_charged, owner_special_graphics};

/// A tile.
pub type Loc = [i32; 3];

/// The failure classes the corpus pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `NullPointerException`.
    Null,
    /// `ClassCastException` (`(Entity) special.getNode()` of a plain node).
    Cast,
    /// `IndexOutOfBoundsException` (`SpiritTzKihNPC`'s list read).
    Index,
    /// A service of the binding failed.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub use crate::world::familiars::Item;

/// What `special.getNode()` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Npc,
    Player,
    /// A `Scenery` (`node instanceof Scenery`; not an entity).
    Scenery,
    /// A node that is neither an entity nor a scenery.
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
    /// `Projectile.create(source, victim, id, start, end, delay, speed)`
    /// (angle 5).
    Create,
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

/// The `core.api.Container` a `removeItem` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Inventory,
    Bank,
}

/// `CombatStyle` as the classes name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Melee,
    Magic,
    /// Only read off a battle state (`adjustPlayerBattle`).
    Range,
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
    /// `IbisNPC`'s `Pulse(3, owner, this)`: two fish dropped around the
    /// owner.
    Ibis { owner: N },
    /// `CockatriceFamiliarNPC.petrifyingGaze`'s `Pulse(1, owner, familiar,
    /// target)`: the drain, a projectile and a hit of up to 10.
    Gaze {
        familiar: N,
        target: Option<N>,
        skill: i32,
    },
    /// `GiantChinchompaNPC`'s `Pulse(3, owner, this)`: a hit of up to 13
    /// on each entity of the list, then the familiar is dismissed.
    Chinchompa { familiar: N, entities: Vec<N> },
    /// `VoidFamiliarNPC.callToArms`'s `Pulse(1, owner)` and its counter.
    CallToArms { owner: N, counter: Counter },
    /// `MacawNPC`'s `Pulse(5, owner)`: the herb under the macaw.
    Macaw { familiar: N, owner: N, herb: i32 },
    /// `DesertWyrmNPC`'s burrow handler's `Pulse(1, player, familiar)`:
    /// the wyrm goes invisible at the fourth run and is called back with
    /// the rock's ore at the eighth.
    Burrow {
        player: N,
        familiar: N,
        reward: i32,
        counter: Counter,
    },
    /// `ForgeRegentFiremake`'s and `PyreLordFiremake`'s `Pulse(ticks,
    /// player, familiar)`: the log on the ground (a kept token) lit.
    Firemake {
        player: N,
        familiar: N,
        ground: usize,
        log: Option<i32>,
    },
    /// `DreadfowlNPC`'s `Pulse(ticks, this, target)`: a magic hit of up to
    /// 3 from the owner.
    Dreadfowl { familiar: N, target: N, owner: N },
    /// `FruitBatNPC`'s `Pulse(4, this)`: the fruit around the owner.
    FruitBat {
        familiar: N,
        owner: N,
        any_fruit: bool,
        other_fruit: i32,
    },
    /// `BeaverNPC`'s `Pulse(ticks, owner, this)`: the chop begins at the
    /// tree's location.
    Beaver { familiar: N, owner: N, object: Loc },
    /// `BeaverNPC`'s `Pulse(1, owner, BeaverNPC.this)` with its counter and
    /// `recieved` flag.
    Multichop {
        familiar: N,
        owner: N,
        counter: Counter,
        received: Counter,
    },
}

/// The pinned `Skills` ids the classes use.
pub const ATTACK: i32 = 0;
pub const DEFENCE: i32 = 1;
pub const STRENGTH: i32 = 2;
pub const MAGIC: i32 = 6;
pub const FISHING: i32 = 10;
pub const THIEVING: i32 = 17;
pub const HUNTER: i32 = 21;

/// `WeaponInterface` styles.
pub const STYLE_ACCURATE: i32 = 0;
pub const STYLE_AGGRESSIVE: i32 = 1;
pub const STYLE_CONTROLLED: i32 = 2;
pub const STYLE_DEFENSIVE: i32 = 3;
pub const STYLE_RANGE_ACCURATE: i32 = 4;

/// `Familiar.visualizeSpecialMove`'s owner animation and graphics, which
/// the crab and the magpie repeat in their overrides.
pub const OWNER_SPECIAL_ANIM: Anim = Anim::mid(7660);
pub const OWNER_SPECIAL_GFX: Gfx = Gfx::of(1296);

/// The `Fish` constants the classes name: (item id, experience), from the
/// pinned `Fish.kt`.
pub const RAW_SHRIMPS: (i32, f64) = (317, 10.0);
pub const RAW_MACKEREL: (i32, f64) = (353, 20.0);
pub const RAW_COD: (i32, f64) = (341, 45.0);
pub const RAW_PIKE: (i32, f64) = (349, 60.0);
pub const RAW_BASS: (i32, f64) = (363, 100.0);
pub const RAW_SWORDFISH: (i32, f64) = (371, 100.0);
pub const RAW_SHARK: (i32, f64) = (383, 110.0);
pub const SEAWEED: (i32, f64) = (401, 1.0);
pub const OYSTER: (i32, f64) = (407, 10.0);

/// `GraniteCrabNPC.FISH`.
const CRAB_FISH: [(i32, f64); 4] = [RAW_COD, RAW_PIKE, SEAWEED, OYSTER];
/// `GraniteLobsterNPC.FISH`.
const LOBSTER_FISH: [(i32, f64); 2] = [RAW_SHARK, RAW_SWORDFISH];
/// `IbisNPC.FISH`.
const IBIS_FISH: [(i32, f64); 4] = [RAW_SHRIMPS, RAW_BASS, RAW_COD, RAW_MACKEREL];
/// `AlbinoRatNPC.CHEESE`.
const CHEESE: (i32, i32) = (1985, 4);
/// `IbisNPC`'s items: `new Item(359)` (raw tuna) and `new Item(371)`.
pub const RAW_TUNA: (i32, f64) = (359, 80.0);
/// `MagpieNPC.ITEMS`: the uncut sapphire, emerald, ruby and diamond of the
/// pinned `Gems`.
const UNCUT_GEMS: [(i32, i32); 4] = [(1623, 1), (1621, 1), (1619, 1), (1617, 1)];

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
    AlbinoRat,
    GraniteCrab,
    GraniteLobster,
    Ibis,
    Magpie,
    EvilTurnip,
    SpiritKyatt,
    // ---- the classes of `other` (see there)
    AbyssalLurker,
    AbyssalParasite,
    BarkerToad,
    BullAnt,
    SpiritTerrorbird,
    WarTortoise,
    SpiritKalphite,
    KaramthulhuOverlord,
    LavaTitan,
    PrayingMantis,
    SpiritDagannoth,
    SwampTitan,
    TalonBeast,
    GiantEnt,
    ObsidianGolem,
    Wolpertinger,
    ElementalTitan(Element),
    GeyserTitan,
    HoneyBadger,
    VampireBat,
    SpiritMosquito,
    DesertWyrm,
    StrangerPlant,
    Cockatrice(Gaze),
    // ---- the classes of `support` (see there)
    BloatedLeech,
    UnicornStallion,
    SpiritTzKih,
    SmokeDevil,
    // ---- the classes of `combat` (see there)
    RavenousLocust,
    SpiritScorpion,
    GiantChinchompa,
    ForgeRegent,
    Void(Void),
    // ---- the classes of `drops` (see there)
    SpiritSpider,
    Macaw,
    FruitBat,
    // ---- the classes of `items` (see there)
    SpiritCobra,
    PackYak,
    Bunyip,
    PyreLord,
    // ---- the classes of `kotlin` (see there)
    AbyssalTitan,
    SpiritGraahk,
    // ---- the classes of `handlers` (see there)
    Dreadfowl,
    IronTitan,
    SteelTitan,
    // ---- the classes of `scenery` (see there)
    Beaver,
    CompostMound,
    Hydra,
}

/// The three `ElementalTitanNPC` classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    Fire,
    Ice,
    Moss,
}

/// The seven classes `CockatriceFamiliarNPC.newInstance` defines, in its
/// order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gaze {
    Cockatrice,
    Guthatrice,
    Zamatrice,
    Pengatrice,
    Coraxatrice,
    Vulatrice,
    Saratrice,
}
impl Gaze {
    pub const ALL: [Gaze; 7] = [
        Gaze::Cockatrice,
        Gaze::Guthatrice,
        Gaze::Zamatrice,
        Gaze::Pengatrice,
        Gaze::Coraxatrice,
        Gaze::Vulatrice,
        Gaze::Saratrice,
    ];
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
    pub ids: Vec<i32>,
    /// `isPoisonImmune()` (`NPC`'s false unless overridden).
    pub poison_immune: bool,
    /// `getCombatStyle()` (`Familiar`'s MAGIC unless overridden).
    pub style: Style,
    /// A `Forager`'s items (`(id, amount)`), for a forager (a beast of
    /// burden of 30).
    pub forager: Option<Vec<(i32, i32)>>,
    /// The id the class's no-argument constructor passes.
    pub prototype: i32,
}

impl Class {
    /// Every class, in the class scan's order of the pinned build
    /// (`MinotaurFamiliarNPC` and `CockatriceFamiliarNPC` define theirs in
    /// their `newInstance` order).
    pub const ALL: [Class; 77] = [
        Class::AbyssalLurker,
        Class::AbyssalParasite,
        Class::AbyssalTitan,
        Class::AlbinoRat,
        Class::ArcticBear,
        Class::BarkerToad,
        Class::Beaver,
        Class::BloatedLeech,
        Class::BullAnt,
        Class::Bunyip,
        Class::Cockatrice(Gaze::Cockatrice),
        Class::Cockatrice(Gaze::Guthatrice),
        Class::Cockatrice(Gaze::Zamatrice),
        Class::Cockatrice(Gaze::Pengatrice),
        Class::Cockatrice(Gaze::Coraxatrice),
        Class::Cockatrice(Gaze::Vulatrice),
        Class::Cockatrice(Gaze::Saratrice),
        Class::CompostMound,
        Class::DesertWyrm,
        Class::Dreadfowl,
        Class::EvilTurnip,
        Class::ElementalTitan(Element::Fire),
        Class::ForgeRegent,
        Class::FruitBat,
        Class::GeyserTitan,
        Class::GiantChinchompa,
        Class::GiantEnt,
        Class::GraniteCrab,
        Class::GraniteLobster,
        Class::HoneyBadger,
        Class::Hydra,
        Class::Ibis,
        Class::ElementalTitan(Element::Ice),
        Class::IronTitan,
        Class::KaramthulhuOverlord,
        Class::LavaTitan,
        Class::Macaw,
        Class::Magpie,
        Class::Minotaur(Metal::Bronze),
        Class::Minotaur(Metal::Iron),
        Class::Minotaur(Metal::Steel),
        Class::Minotaur(Metal::Mithril),
        Class::Minotaur(Metal::Adamant),
        Class::Minotaur(Metal::Rune),
        Class::ElementalTitan(Element::Moss),
        Class::ObsidianGolem,
        Class::PackYak,
        Class::PrayingMantis,
        Class::PyreLord,
        Class::RavenousLocust,
        Class::SmokeDevil,
        Class::SpiritCobra,
        Class::SpiritDagannoth,
        Class::SpiritGraahk,
        Class::SpiritJelly,
        Class::SpiritKalphite,
        Class::SpiritKyatt,
        Class::SpiritLarupia,
        Class::SpiritMosquito,
        Class::SpiritScorpion,
        Class::SpiritSpider,
        Class::SpiritTerrorbird,
        Class::SpiritTzKih,
        Class::SpiritWolf,
        Class::SteelTitan,
        Class::StrangerPlant,
        Class::SwampTitan,
        Class::TalonBeast,
        Class::ThornySnail,
        Class::UnicornStallion,
        Class::VampireBat,
        Class::Void(Void::Ravager),
        Class::Void(Void::Shifter),
        Class::Void(Void::Spinner),
        Class::Void(Void::Torcher),
        Class::WarTortoise,
        Class::Wolpertinger,
    ];

    /// The class scan names a class defining several of these in its
    /// `newInstance` (`MinotaurFamiliarNPC`, `CockatriceFamiliarNPC`):
    /// that class's name, or none.
    pub fn definer(self) -> Option<&'static str> {
        match self {
            Class::Minotaur(_) => {
                Some("content.global.skill.summoning.familiar.MinotaurFamiliarNPC")
            }
            Class::Cockatrice(_) => {
                Some("content.global.skill.summoning.familiar.CockatriceFamiliarNPC")
            }
            Class::Void(_) => Some("content.global.skill.summoning.familiar.VoidFamiliarNPC"),
            _ => None,
        }
    }

    /// The original's class name.
    pub fn name(self) -> &'static str {
        match self {
            Class::SpiritWolf => "content.global.skill.summoning.familiar.SpiritWolfNPC",
            Class::ThornySnail => "content.global.skill.summoning.familiar.ThornySnailNPC",
            Class::ArcticBear => "content.global.skill.summoning.familiar.ArcticBearNPC",
            Class::SpiritJelly => "content.global.skill.summoning.familiar.SpiritJellyNPC",
            Class::SpiritLarupia => "content.global.skill.summoning.familiar.SpiritLarupiaNPC",
            Class::AlbinoRat => "content.global.skill.summoning.familiar.AlbinoRatNPC",
            Class::GraniteCrab => "content.global.skill.summoning.familiar.GraniteCrabNPC",
            Class::GraniteLobster => "content.global.skill.summoning.familiar.GraniteLobsterNPC",
            Class::Ibis => "content.global.skill.summoning.familiar.IbisNPC",
            Class::Magpie => "content.global.skill.summoning.familiar.MagpieNPC",
            Class::EvilTurnip => "content.global.skill.summoning.familiar.EvilTurnipNPC",
            Class::SpiritKyatt => "content.global.skill.summoning.familiar.SpiritKyattNPC",
            Class::AbyssalLurker => "content.global.skill.summoning.familiar.AbyssalLurkerNPC",
            Class::AbyssalParasite => "content.global.skill.summoning.familiar.AbyssalParasiteNPC",
            Class::BarkerToad => "content.global.skill.summoning.familiar.BarkerToadNPC",
            Class::BullAnt => "content.global.skill.summoning.familiar.BullAntNPC",
            Class::SpiritTerrorbird => {
                "content.global.skill.summoning.familiar.SpiritTerrorbirdNPC"
            }
            Class::WarTortoise => "content.global.skill.summoning.familiar.WarTortoiseNPC",
            Class::SpiritKalphite => "content.global.skill.summoning.familiar.SpiritKalphiteNPC",
            Class::KaramthulhuOverlord => {
                "content.global.skill.summoning.familiar.KaramthulhuOverlordNPC"
            }
            Class::LavaTitan => "content.global.skill.summoning.familiar.LavaTitanNPC",
            Class::PrayingMantis => "content.global.skill.summoning.familiar.PrayingMantisNPC",
            Class::SpiritDagannoth => "content.global.skill.summoning.familiar.SpiritDagannothNPC",
            Class::SwampTitan => "content.global.skill.summoning.familiar.SwampTitanNPC",
            Class::TalonBeast => "content.global.skill.summoning.familiar.TalonBeastNPC",
            Class::GiantEnt => "content.global.skill.summoning.familiar.GiantEntNPC",
            Class::ObsidianGolem => "content.global.skill.summoning.familiar.ObsidianGolemNPC",
            Class::Wolpertinger => "content.global.skill.summoning.familiar.WolpertingerNPC",
            Class::ElementalTitan(Element::Fire) => {
                "content.global.skill.summoning.familiar.FireTitanNPC"
            }
            Class::ElementalTitan(Element::Ice) => {
                "content.global.skill.summoning.familiar.IceTitanNPC"
            }
            Class::ElementalTitan(Element::Moss) => {
                "content.global.skill.summoning.familiar.MossTitanNPC"
            }
            Class::GeyserTitan => "content.global.skill.summoning.familiar.GeyserTitanNPC",
            Class::HoneyBadger => "content.global.skill.summoning.familiar.HoneyBadgerNPC",
            Class::VampireBat => "content.global.skill.summoning.familiar.VampireBatNPC",
            Class::SpiritMosquito => "content.global.skill.summoning.familiar.SpiritMosquitoNPC",
            Class::DesertWyrm => "content.global.skill.summoning.familiar.DesertWyrmNPC",
            Class::StrangerPlant => "content.global.skill.summoning.familiar.StrangerPlantNPC",
            Class::BloatedLeech => "content.global.skill.summoning.familiar.BloatedLeechNPC",
            Class::UnicornStallion => "content.global.skill.summoning.familiar.UnicornStallionNPC",
            Class::SpiritTzKih => "content.global.skill.summoning.familiar.SpiritTzKihNPC",
            Class::SmokeDevil => "content.global.skill.summoning.familiar.SmokeDevilNPC",
            Class::RavenousLocust
            | Class::SpiritScorpion
            | Class::GiantChinchompa
            | Class::ForgeRegent
            | Class::Void(_) => combat::name(self),
            Class::SpiritSpider | Class::Macaw | Class::FruitBat => drops::name(self),
            Class::SpiritCobra | Class::PackYak | Class::Bunyip | Class::PyreLord => {
                items::name(self)
            }
            Class::AbyssalTitan | Class::SpiritGraahk => kotlin::name(self),
            Class::Dreadfowl | Class::IronTitan | Class::SteelTitan => handlers::name(self),
            Class::Beaver | Class::CompostMound | Class::Hydra => scenery::name(self),
            Class::Cockatrice(gaze) => match gaze {
                Gaze::Cockatrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritCockatrice"
                }
                Gaze::Guthatrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritGuthatrice"
                }
                Gaze::Zamatrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritZamatrice"
                }
                Gaze::Pengatrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritPengatrice"
                }
                Gaze::Coraxatrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritCoraxatrice"
                }
                Gaze::Vulatrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritVulatrice"
                }
                Gaze::Saratrice => {
                    "content.global.skill.summoning.familiar.CockatriceFamiliarNPC$SpiritSaratrice"
                }
            },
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
        self.construction().prototype
    }

    /// Whether the class extends `Forager`.
    pub fn is_forager(self) -> bool {
        self.construction().forager.is_some()
    }

    /// A forager's `getRandom()` (`Forager`'s 11 unless overridden).
    pub fn forager_random(self) -> i32 {
        match self {
            Class::Magpie => 14,
            Class::EvilTurnip => 20,
            Class::Macaw => 40,
            _ => 11,
        }
    }

    /// The constructor's super call, the boosts it adds and the overrides.
    pub fn construction(self) -> Construction {
        let plain = |ticks, pouch_id, special_cost, attack_style, ids: &[i32]| Construction {
            ticks,
            pouch_id,
            special_cost,
            attack_style,
            burden: None,
            boosts: Vec::new(),
            ids: ids.to_vec(),
            poison_immune: false,
            style: Style::Magic,
            forager: None,
            prototype: ids[0],
        };
        let forager =
            |ticks, pouch_id, special_cost, attack_style, ids, items: &[(i32, i32)]| Construction {
                burden: Some(30),
                forager: Some(items.to_vec()),
                ..plain(ticks, pouch_id, special_cost, attack_style, ids)
            };
        let fish = |f: (i32, f64)| (f.0, 1);
        match self {
            Class::SpiritWolf => plain(600, 12047, 3, STYLE_ACCURATE, &[6829, 6830]),
            Class::ThornySnail => Construction {
                burden: Some(3),
                poison_immune: true,
                ..plain(1600, 12019, 3, STYLE_DEFENSIVE, &[6806, 6807])
            },
            Class::ArcticBear => Construction {
                boosts: vec![(HUNTER, 7.0)],
                ..plain(2800, 12057, 6, STYLE_CONTROLLED, &[6839, 6840])
            },
            Class::SpiritJelly => plain(4300, 12027, 6, STYLE_AGGRESSIVE, &[6992, 6993]),
            Class::SpiritLarupia => Construction {
                boosts: vec![(HUNTER, 5.0)],
                ..plain(4900, 12784, 6, STYLE_CONTROLLED, &[7337, 7338])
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
                    ..plain(ticks, pouch, 6, STYLE_DEFENSIVE, &ids)
                }
            }
            Class::AlbinoRat => forager(2200, 12067, 6, STYLE_ACCURATE, &[6847, 6848], &[CHEESE]),
            Class::GraniteCrab => Construction {
                boosts: vec![(FISHING, 1.0)],
                ..forager(1800, 12009, 12, STYLE_DEFENSIVE, &[6796, 6797], &[])
            },
            Class::GraniteLobster => Construction {
                boosts: vec![(FISHING, 4.0)],
                ..forager(4700, 12069, 6, STYLE_DEFENSIVE, &[6849, 6850], &[])
            },
            Class::Ibis => Construction {
                boosts: vec![(FISHING, 3.0)],
                ..forager(
                    3800,
                    12531,
                    12,
                    STYLE_DEFENSIVE,
                    &[6991],
                    &[fish(RAW_TUNA), fish(RAW_SWORDFISH)],
                )
            },
            Class::Magpie => Construction {
                boosts: vec![(THIEVING, 3.0)],
                ..forager(3400, 12041, 3, STYLE_DEFENSIVE, &[6824], &UNCUT_GEMS)
            },
            Class::EvilTurnip => forager(
                3000,
                12051,
                6,
                STYLE_RANGE_ACCURATE,
                &[6833, 6834],
                &[(12136, 1)],
            ),
            Class::SpiritKyatt => Construction {
                boosts: vec![(HUNTER, 5.0)],
                prototype: 7366,
                ..plain(4900, 12812, 3, STYLE_ACCURATE, &[7365, 7366])
            },
            Class::BloatedLeech
            | Class::UnicornStallion
            | Class::SpiritTzKih
            | Class::SmokeDevil => support::construction(self),
            Class::RavenousLocust
            | Class::SpiritScorpion
            | Class::GiantChinchompa
            | Class::ForgeRegent
            | Class::Void(_) => combat::construction(self),
            Class::SpiritSpider | Class::Macaw | Class::FruitBat => drops::construction(self),
            Class::SpiritCobra | Class::PackYak | Class::Bunyip | Class::PyreLord => {
                items::construction(self)
            }
            Class::AbyssalTitan | Class::SpiritGraahk => kotlin::construction(self),
            Class::Dreadfowl | Class::IronTitan | Class::SteelTitan => handlers::construction(self),
            Class::Beaver | Class::CompostMound | Class::Hydra => scenery::construction(self),
            other => other::construction(other),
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

    // ---- the skilling familiars
    /// `Forager.produceItem(item)`: the base body (world::familiars).
    fn forager_produce(&mut self, item: Item) -> Result<bool>;
    /// `Familiar.isOwnerAttackable()` (world::familiars).
    fn is_owner_attackable(&mut self) -> Result<bool>;
    /// `Familiar.call()` (world::familiars).
    fn call(&mut self) -> Result<bool>;
    /// `entity.lock(ticks)`.
    fn lock(&mut self, entity: &Self::Node, ticks: i32) -> Result<()>;
    /// `getSkills().updateLevel(skill, amount)`.
    fn update_level_by(&mut self, entity: &Self::Node, skill: i32, amount: i32) -> Result<()>;
    /// `getSkills().heal(amount)`.
    fn heal(&mut self, entity: &Self::Node, amount: i32) -> Result<()>;
    /// `getSkills().addExperience(skill, experience)`.
    fn add_experience(&mut self, player: &Self::Node, skill: i32, experience: f64) -> Result<()>;
    /// `RegionManager.getObject(location) != null`.
    fn object_at(&mut self, location: Loc) -> Result<bool>;
    /// `GroundItemManager.create(item, location, player)`.
    fn ground_item(&mut self, item: Item, location: Loc, player: &Self::Node) -> Result<()>;

    // ---- the world
    fn random(&mut self, max: i32) -> Result<i32>;
    fn randomize(&mut self, max: i32) -> Result<i32>;
    // ---- the classes of `other`
    /// `getSkills().getLevel(skill)`.
    fn level(&mut self, entity: &Self::Node, skill: i32) -> Result<i32>;
    /// `getSkills().getLifepoints()`.
    fn lifepoints(&mut self, entity: &Self::Node) -> Result<i32>;
    /// `getSkills().getMaximumLifepoints()`.
    fn maximum_lifepoints(&mut self, entity: &Self::Node) -> Result<i32>;
    /// `getSkills().healNoRestrictions(amount)`.
    fn heal_no_restrictions(&mut self, entity: &Self::Node, amount: i32) -> Result<()>;
    /// `getSkills().decrementPrayerPoints(amount)`.
    fn decrement_prayer_points(&mut self, entity: &Self::Node, amount: f64) -> Result<()>;
    /// `getSettings().getRunEnergy()`.
    fn run_energy(&mut self, player: &Self::Node) -> Result<f64>;
    /// `getSettings().updateRunEnergy(amount)`.
    fn update_run_energy(&mut self, player: &Self::Node, amount: f64) -> Result<()>;
    /// `RandomFunction.random(a, b)`.
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `getProperties().getAttackAnimation()`.
    fn attack_animation(&mut self, entity: &Self::Node) -> Result<Option<Anim>>;
    /// `getProperties().getBonuses()`.
    fn bonuses(&mut self, entity: &Self::Node) -> Result<Vec<i32>>;
    /// `getProperties().getCombatPulse().attack(target)`.
    fn combat_attack(&mut self, entity: &Self::Node, target: Option<&Self::Node>) -> Result<()>;
    /// ContentAPI `applyPoison(victim, source, severity)`.
    fn apply_poison(
        &mut self,
        victim: &Self::Node,
        source: &Self::Node,
        severity: i32,
    ) -> Result<()>;
    /// `victim.getImpactHandler().manualHit(source, hit, NORMAL)`.
    fn manual_hit(&mut self, victim: &Self::Node, source: &Self::Node, hit: i32) -> Result<()>;
    /// The familiar's `charged` field (unrecorded).
    fn charged(&mut self) -> Result<bool>;
    /// `Familiar.charge()`.
    fn charge(&mut self) -> Result<()>;
    /// `Familiar.isCharged()` (world::familiars).
    fn is_charged(&mut self) -> Result<bool>;

    /// ContentAPI `curePoison(entity)`.
    fn cure_poison(&mut self, entity: &Self::Node) -> Result<()>;
    /// ContentAPI `removeTimer(entity, identifier)`.
    fn remove_timer(&mut self, entity: &Self::Node, identifier: &str) -> Result<()>;
    /// `RegionManager.getLocalEntities(location, distance)`.
    fn local_entities(&mut self, at: Loc, distance: i32) -> Result<Vec<Self::Node>>;
    /// `Familiar.canCombatSpecial(target, false)` (world::familiars): no
    /// message.
    fn can_combat_special_quiet(&mut self, target: Option<&Self::Node>) -> Result<bool>;

    // ---- the classes of `combat`
    /// `entity.sendChat(text)`.
    fn send_chat(&mut self, entity: &Self::Node, text: &str) -> Result<()>;
    /// `this.executeSpecialMove(new FamiliarSpecial(node))` (world::familiars).
    fn execute_special_move(&mut self, node: Option<&Self::Node>) -> Result<bool>;
    /// `this.dismiss()` (world::familiars).
    fn dismiss(&mut self) -> Result<()>;
    /// `Familiar.setCharged(charged)`.
    fn set_charged(&mut self, charged: bool) -> Result<()>;
    /// `entity.lock()`.
    fn lock_indefinitely(&mut self, entity: &Self::Node) -> Result<()>;
    /// `entity.unlock()`.
    fn unlock(&mut self, entity: &Self::Node) -> Result<()>;
    /// `getProperties().setTeleportLocation(location)`.
    fn set_teleport_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// An int field of the familiar's class (unrecorded): its value, the
    /// constructor's initial value until set.
    fn field(&mut self, name: &'static str) -> Result<i32>;
    fn set_field(&mut self, name: &'static str, value: i32) -> Result<()>;
    /// `player.getInventory().toArray()`.
    fn inventory(&mut self, player: &Self::Node) -> Result<Vec<Option<Item>>>;
    /// `player.getInventory().remove(item)`.
    fn inventory_remove(&mut self, player: &Self::Node, item: Item) -> Result<bool>;
    /// `player.getInventory().add(item)`.
    fn inventory_add(&mut self, player: &Self::Node, item: Item) -> Result<bool>;
    /// `player.getInventory().freeSlots()`.
    fn free_slots(&mut self, player: &Self::Node) -> Result<i32>;
    /// `player.getEquipment().get(slot)`.
    fn equipment(&mut self, player: &Self::Node, slot: i32) -> Result<Option<Item>>;
    /// `player.getEquipment().remove(item)`.
    fn equipment_remove(&mut self, player: &Self::Node, item: Item) -> Result<bool>;
    /// `Consumables.getConsumableById(id) != null`.
    fn consumable(&mut self, id: i32) -> Result<bool>;
    /// `new Item(id).getName()`.
    fn item_name(&mut self, id: i32) -> Result<String>;

    // ---- the classes of `drops`
    /// `player.getPacketDispatch().sendPositionedGraphic(id, height, delay,
    /// location)`.
    fn positioned_graphic(
        &mut self,
        player: &Self::Node,
        id: i32,
        height: i32,
        delay: i32,
        location: Loc,
    ) -> Result<()>;
    /// `RegionManager.isTeleportPermitted(location)`.
    fn teleport_permitted(&mut self, location: Loc) -> Result<bool>;
    /// `entity.animate(animation, delay)`.
    fn animate_delayed(&mut self, entity: &Self::Node, anim: Anim, delay: i32) -> Result<()>;
    /// `player.getAttribute(key, default)` of an int (unrecorded).
    fn attribute_int(&mut self, player: &Self::Node, key: &str, default: i32) -> Result<i32>;
    /// `player.setAttribute(key, value)` of an int.
    fn set_attribute_int(&mut self, player: &Self::Node, key: &str, value: i32) -> Result<()>;
    /// One `nextInt(bound)` of `Collections.shuffle`'s random (unrecorded).
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32>;

    /// `Container.replace(item, slot)` of the player's inventory.
    fn inventory_replace(&mut self, player: &Self::Node, item: Item, slot: i32) -> Result<()>;
    /// `item.getDefinition().getConfiguration(BANKABLE, true)` (unrecorded).
    fn bankable(&mut self, id: i32) -> Result<bool>;
    /// `item.getDefinition().isUnnoted()` (unrecorded).
    fn unnoted(&mut self, id: i32) -> Result<bool>;
    /// `item.getNoteChange()` (unrecorded).
    fn note_change(&mut self, id: i32) -> Result<i32>;
    /// `ContentAPI.addItem(player, id, amount, Container.BANK)`.
    fn bank_add(&mut self, player: &Self::Node, id: i32, amount: i32) -> Result<bool>;
    /// `ContentAPI.removeItem(player, item, container)`.
    fn container_remove(&mut self, player: &Self::Node, holder: Holder, item: Item)
    -> Result<bool>;
    /// `PlayerMonitor.log(player, LogType.DUPE_ALERT, text)`.
    fn dupe_alert(&mut self, player: &Self::Node, text: &str) -> Result<()>;
    /// `player.getDialogueInterpreter().close()`.
    fn close_dialogue(&mut self, player: &Self::Node) -> Result<()>;
    /// `Consumables.getConsumableById(id).getConsumable() != null`; a
    /// missing entry is `Error::Null`.
    fn cooked_consumable(&mut self, id: i32) -> Result<bool>;
    /// `CookableItems.forId(id).level`; a missing row is `Error::Null`.
    fn cook_level(&mut self, id: i32) -> Result<i32>;
    /// `getConsumableById(id).getConsumable().getHealthEffectValue(player)`.
    fn health_effect(&mut self, player: &Self::Node, id: i32) -> Result<i32>;
    /// `JewelleryCrafting.open(player)`.
    fn open_jewellery(&mut self, player: &Self::Node) -> Result<()>;

    // ---- the Kotlin classes (`kotlin`)
    /// `amountInInventory(player, id)` (`player.inventory.getAmount(id)`).
    fn inventory_amount(&mut self, player: &Self::Node, id: i32) -> Result<i32>;
    /// The beast of burden's `container.getAmount(id)`.
    fn burden_amount(&mut self, id: i32) -> Result<i32>;
    /// The beast of burden's `container.remove(item)`.
    fn burden_remove(&mut self, item: Item) -> Result<bool>;
    /// `player.bank.hasSpaceFor(items...)`.
    fn bank_has_space(&mut self, player: &Self::Node, items: &[Item]) -> Result<bool>;

    /// `player.getFamiliarManager().isOwner(this)` (the manager's "This is
    /// not your familiar." for a player with another familiar included).
    fn is_owner(&mut self, player: &Self::Node) -> Result<bool>;
    /// `npc.getLocks().isMovementLocked()`.
    fn movement_locked(&mut self, entity: &Self::Node) -> Result<bool>;
    /// `ContentAPI.isPoisoned(entity)`.
    fn is_poisoned(&mut self, entity: &Self::Node) -> Result<bool>;
    /// `npc.setInvisible(invisible)`.
    fn set_invisible(&mut self, entity: &Self::Node, invisible: bool) -> Result<()>;
    /// `RegionManager.getObject(location)`: the object's id and `getName()`.
    fn scenery_at(&mut self, location: Loc) -> Result<Option<(i32, String)>>;

    /// `animation.getDefinition().getDurationTicks()`.
    fn animation_ticks(&mut self, id: i32) -> Result<i32>;
    /// `entity.getZoneMonitor().isInZone(name)`.
    fn in_zone(&mut self, entity: &Self::Node, name: &str) -> Result<bool>;
    /// `entity.moveStep()`.
    fn move_step(&mut self, entity: &Self::Node) -> Result<()>;
    /// `entity.faceLocation(location)`.
    fn face_location(&mut self, entity: &Self::Node, location: Loc) -> Result<()>;
    /// `GroundItemManager.create(item, location, player)`, kept for the
    /// pulse that reads it: a token of the ground item.
    fn ground_item_kept(&mut self, item: Item, location: Loc, player: &Self::Node)
    -> Result<usize>;
    /// `ground.isActive()` of a kept ground item.
    fn ground_active(&mut self, ground: usize) -> Result<bool>;
    /// `GroundItemManager.destroy(ground)` of a kept ground item (the token
    /// is forgotten).
    fn ground_destroy(&mut self, ground: usize) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(fire, location), life,
    /// FireMakingPulse.getAsh(player, log, object))`: the fire and the ashes
    /// it leaves for the player.
    fn add_fire(&mut self, player: &Self::Node, fire: i32, location: Loc, life: i32) -> Result<()>;
    /// `player.getAchievementDiaryManager().finishTask(player, type, level,
    /// task)` (the type's ordinal).
    fn finish_diary(&mut self, player: &Self::Node, kind: i32, level: i32, task: i32)
    -> Result<()>;

    /// `entity.getProperties().getCombatPulse().isAttacking()`.
    fn is_attacking(&mut self, entity: &Self::Node) -> Result<bool>;
    /// `entity.inCombat()`.
    fn in_combat(&mut self, entity: &Self::Node) -> Result<bool>;
    /// `entity.getProperties().getCombatPulse().getNextAttack()`.
    fn next_attack_tick(&mut self, entity: &Self::Node) -> Result<i32>;
    /// `CombatStyle.MAGIC.getSwingHandler().canSwing(entity, victim)`.
    fn magic_can_swing(
        &mut self,
        entity: &Self::Node,
        victim: Option<&Self::Node>,
    ) -> Result<crate::world::combat_swing::InteractionType>;
    /// The running swing handler's base class `canSwing` (`super`).
    fn super_can_swing(
        &mut self,
        entity: &Self::Node,
        victim: &Self::Node,
    ) -> Result<crate::world::combat_swing::InteractionType>;
    /// The running swing handler's base class `swing` (`super`).
    fn super_swing(
        &mut self,
        entity: &Self::Node,
        victim: Option<&Self::Node>,
        state: &mut Self::State,
    ) -> Result<i32>;
    /// The running swing handler's `isAccurateImpact(entity, victim)`.
    fn handler_accurate_impact(&mut self, entity: &Self::Node, victim: &Self::Node)
    -> Result<bool>;
    /// The running swing handler's `calculateHit(entity, victim, 1.0)`.
    fn handler_calculate_hit(&mut self, entity: &Self::Node, victim: &Self::Node) -> Result<i32>;
    /// The running `MultiSwingHandler`'s `getCurrent().getStyle()`.
    fn handler_current_style(&mut self) -> Result<Option<Style>>;
    /// `state.setMaximumHit(max)`.
    fn set_maximum_hit(&mut self, state: &mut Self::State, max: i32) -> Result<()>;
    /// `state.setStyle(style)`.
    fn set_style(&mut self, state: &mut Self::State, style: Option<Style>) -> Result<()>;
    /// `s.setTargets(states)` with `s` first.
    fn set_targets(&mut self, state: &mut Self::State, extra: Vec<Self::State>) -> Result<()>;

    // ---- the classes of `scenery`
    /// `Scenery.getName()` (unrecorded getter).
    fn scenery_name(&mut self, scenery: &Self::Node) -> Result<String>;
    /// `Pathfinder.find(start, destination).walk(entity)`.
    fn walk_from(&mut self, entity: &Self::Node, start: Loc, destination: Loc) -> Result<()>;
    /// `entity.getPulseManager().clear()`.
    fn clear_pulses(&mut self, entity: &Self::Node) -> Result<()>;
    /// `player.getInventory().add(item, player)`: added, or dropped on the
    /// ground for the player.
    fn inventory_add_or_drop(&mut self, player: &Self::Node, item: Item) -> Result<bool>;
    /// `FarmingPatch.forObject(scenery) != null`.
    fn farming_patch(&mut self, scenery: &Self::Node) -> Result<bool>;
    /// `FarmingPatch.forObject(scenery).getPatchFor(owner, true)
    /// .regrowIfTreeStump()`.
    fn regrow_patch(&mut self, owner: &Self::Node, scenery: &Self::Node) -> Result<()>;
    /// `CompostBins.forObject(scenery)`, then `getBinForPlayer(owner)` when
    /// there is one: its getters.
    fn compost_bin(
        &mut self,
        owner: &Self::Node,
        scenery: &Self::Node,
    ) -> Result<Option<scenery::Bin>>;
    /// The bin's `addItem(item)`, then `close()`.
    fn compost_bin_fill(
        &mut self,
        owner: &Self::Node,
        scenery: &Self::Node,
        item: Item,
    ) -> Result<()>;

    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, delay: i32, pulse: SpecialPulse<Self::Node>) -> Result<()>;
}

/// `(Entity) special.getNode()`: a plain node or a scenery throws.
fn entity<H: Host>(h: &mut H, node: Option<&H::Node>) -> Result<Option<H::Node>> {
    match node {
        Some(n) if matches!(h.kind(n), NodeKind::Other | NodeKind::Scenery) => Err(Error::Cast),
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
        Class::AlbinoRat => {
            if produce_item(h, class, Item::new(CHEESE.0, CHEESE.1))? {
                let owner = h.owner()?;
                h.lock(&owner, 7)?;
                let me = h.this()?;
                h.visualize(&me, Anim::mid(4934), Gfx::of(1384))?;
                return Ok(true);
            }
            Ok(false)
        }
        Class::GraniteCrab => {
            let owner = h.owner()?;
            h.update_level_by(&owner, DEFENCE, 4)?;
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8109), Gfx::of(1326))?;
            Ok(true)
        }
        Class::GraniteLobster => {
            // special.getTarget(): `(Entity) node`.
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let me = h.this()?;
            h.animate(&me, Anim::mid(8118))?;
            h.graphics(&me, Gfx::of(1351), 0)?;
            h.projectile(
                &me,
                target.as_ref(),
                Projectile {
                    kind: ProjectileKind::Ranged,
                    ..magic(1352, 60, 40, 1, 45)
                },
            )?;
            h.send_familiar_hit(target.as_ref(), 14, None)?;
            Ok(true)
        }
        Class::Ibis => {
            let me = h.this()?;
            h.animate(&me, Anim::mid(8201))?;
            let owner = h.owner()?;
            h.submit(3, SpecialPulse::Ibis { owner })?;
            Ok(true)
        }
        Class::Magpie => {
            let me = h.this()?;
            h.visualize(&me, Anim::mid(8020), Gfx::of(1336))?;
            Ok(true)
        }
        Class::EvilTurnip => {
            let target = entity(h, node)?;
            if !h.can_combat_special(target.as_ref())? {
                return Ok(false);
            }
            let ticks = hit_delay(h, target.as_ref())?;
            let me = h.this()?;
            h.heal(&me, 2)?;
            h.face_temporary(&me, target.as_ref(), None, 2)?;
            h.send_familiar_hit(target.as_ref(), 10, None)?;
            h.animate(&me, Anim::mid(8251))?;
            let t = target.clone().ok_or(Error::Null)?;
            h.graphics(&t, Gfx::of(1329), ticks)?;
            h.update_level(&t, MAGIC, -1, 0)?;
            h.projectile(&me, target.as_ref(), magic(1330, 40, 36, 51, 10))?;
            Ok(true)
        }
        Class::SpiritKyatt => {
            if !h.is_owner_attackable()? {
                return Ok(false);
            }
            h.call()?;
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
        Class::BloatedLeech | Class::UnicornStallion | Class::SpiritTzKih | Class::SmokeDevil => {
            support::special_move(h, class, node)
        }
        Class::RavenousLocust
        | Class::SpiritScorpion
        | Class::GiantChinchompa
        | Class::ForgeRegent
        | Class::Void(_) => combat::special_move(h, class, node),
        Class::SpiritSpider | Class::Macaw | Class::FruitBat => drops::special_move(h, class),
        Class::SpiritCobra | Class::PackYak | Class::Bunyip | Class::PyreLord => {
            items::special_move(h, class, items::Node::Entity(node))
        }
        Class::AbyssalTitan | Class::SpiritGraahk => kotlin::special_move(h, class, node, false),
        Class::Dreadfowl | Class::IronTitan | Class::SteelTitan => {
            handlers::special_move(h, class, node, false)
        }
        Class::Beaver | Class::CompostMound | Class::Hydra => scenery::special_move(h, class, node),
        other => other::special_move(h, other, node),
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
        SpecialPulse::Burrow {
            player,
            familiar,
            reward,
            counter,
        } => plugins::burrow_pulse(h, player, familiar, *reward, counter),
        SpecialPulse::Dreadfowl {
            familiar,
            target,
            owner,
        } => handlers::dreadfowl_pulse(h, familiar, target, owner),
        SpecialPulse::Firemake {
            player,
            familiar,
            ground,
            log,
        } => plugins::firemake_pulse(h, player, familiar, *ground, *log),
        SpecialPulse::Ibis { owner } => {
            for _ in 0..2 {
                let at = h.location(owner)?.ok_or(Error::Null)?;
                // owner.getLocation().transform(random(2), random(2), 0).
                let dx = h.random(2)?;
                let dy = h.random(2)?;
                let loc = [at[0].wrapping_add(dx), at[1].wrapping_add(dy), at[2] % 4];
                if h.object_at(loc)? {
                    continue;
                }
                let fish = IBIS_FISH[index(h.random(IBIS_FISH.len() as i32)?, IBIS_FISH.len())?];
                h.ground_item(Item::one(fish.0), loc, owner)?;
            }
            Ok(true)
        }
        SpecialPulse::Gaze {
            familiar,
            target,
            skill,
        } => other::gaze_pulse(h, familiar, target.as_ref(), *skill),
        SpecialPulse::Chinchompa { familiar, entities } => {
            combat::chinchompa_pulse(h, familiar, entities)
        }
        SpecialPulse::CallToArms { owner, counter } => {
            combat::call_to_arms_pulse(h, owner, counter)
        }
        SpecialPulse::Macaw {
            familiar,
            owner,
            herb,
        } => drops::macaw_pulse(h, familiar, owner, *herb),
        SpecialPulse::FruitBat {
            owner,
            any_fruit,
            other_fruit,
            ..
        } => drops::fruitfall_pulse(h, owner, *any_fruit, *other_fruit),
        SpecialPulse::Beaver {
            familiar,
            owner,
            object,
        } => scenery::beaver_pulse(h, familiar, owner, *object),
        SpecialPulse::Multichop {
            owner,
            counter,
            received,
            ..
        } => scenery::multichop_pulse(h, owner, counter, received),
    }
}

/// An array index drawn by `RandomFunction.random(length)`.
fn index(drawn: i32, len: usize) -> Result<usize> {
    usize::try_from(drawn)
        .ok()
        .filter(|i| *i < len)
        .ok_or_else(|| Error::Binding("ArrayIndexOutOfBoundsException".into()))
}

/// The class's `produceItem(item)`: `Forager`'s body, then `IbisNPC`'s
/// override (10 Fishing experience for a swordfish it produced).
pub fn produce_item<H: Host>(h: &mut H, class: Class, item: Item) -> Result<bool> {
    if !h.forager_produce(item)? {
        return Ok(false);
    }
    produced(h, class, item)?;
    Ok(true)
}

/// What a class's `produceItem(item)` override adds after `Forager`'s
/// body answered true.
pub fn produced<H: Host>(h: &mut H, class: Class, item: Item) -> Result<()> {
    if class == Class::Ibis && item.id == RAW_SWORDFISH.0 {
        let owner = h.owner()?;
        h.add_experience(&owner, FISHING, 10.0)?;
    }
    Ok(())
}

/// `Forager.produceItem()`: one of the items at random, through the
/// class's `produceItem(item)`.
pub fn produce_random<H: Host>(h: &mut H, class: Class) -> Result<bool> {
    let items = class.construction().forager.unwrap_or_default();
    if items.is_empty() {
        return Ok(false);
    }
    let (id, amount) = items[index(h.random(items.len() as i32)?, items.len())?];
    produce_item(h, class, Item::new(id, amount))
}

/// The class's `handlePassiveAction()` (`Forager`'s is empty; the fishing
/// listener and pulse call it for a forager).
pub fn passive_action<H: Host>(h: &mut H, class: Class) -> Result<()> {
    match class {
        Class::GraniteCrab => {
            if h.random(4)? == 1 {
                let fish = CRAB_FISH[index(h.random(CRAB_FISH.len() as i32)?, CRAB_FISH.len())?];
                let me = h.this()?;
                h.animate(&me, Anim::mid(8107))?;
                if fish.0 == RAW_COD.0 || fish.0 == RAW_PIKE.0 {
                    let owner = h.owner()?;
                    h.add_experience(&owner, FISHING, 5.5)?;
                }
                produce_item(h, class, Item::one(fish.0))?;
            }
        }
        Class::GraniteLobster => {
            if h.random(40)? == 1 {
                let fish =
                    LOBSTER_FISH[index(h.random(LOBSTER_FISH.len() as i32)?, LOBSTER_FISH.len())?];
                let me = h.this()?;
                h.animate(&me, Anim::mid(8107))?;
                // Fish.forItem(item).getExperience() * 0.10
                let owner = h.owner()?;
                h.add_experience(&owner, FISHING, fish.1 * 0.10)?;
                produce_item(h, class, Item::one(fish.0))?;
            }
        }
        Class::Ibis if h.random(15)? < 4 => {
            produce_random(h, class)?;
        }
        _ => {}
    }
    Ok(())
}

/// The class's `visualizeSpecialMove()` override, if it has one (true when
/// it ran in place of `Familiar`'s).
pub fn visualize_override<H: Host>(h: &mut H, class: Class) -> Result<bool> {
    if items::visualize_override(h, class)? || kotlin::visualize_override(h, class)? {
        return Ok(true);
    }
    match class {
        Class::GraniteCrab => {
            let owner = h.owner()?;
            h.visualize(&owner, OWNER_SPECIAL_ANIM, OWNER_SPECIAL_GFX)?;
            Ok(true)
        }
        Class::Magpie => {
            let owner = h.owner()?;
            h.update_level_by(&owner, THIEVING, 2)?;
            h.visualize(&owner, OWNER_SPECIAL_ANIM, OWNER_SPECIAL_GFX)?;
            Ok(true)
        }
        _ => match owner_special_graphics(class) {
            Some(gfx) => {
                let owner = h.owner()?;
                h.visualize(&owner, OWNER_SPECIAL_ANIM, Gfx::of(gfx))?;
                Ok(true)
            }
            None => Ok(false),
        },
    }
}

/// The class's `getText()`: the graahk draws its text; every other class
/// answers its constant (`Familiar`'s "" unless overridden).
pub fn text<H: Host>(h: &mut H, class: Class) -> Result<String> {
    match kotlin::text(h, class)? {
        Some(text) => Ok(text),
        None => Ok(other::text(class).to_owned()),
    }
}

/// The class's `isAllowed(owner, item)` override before `super.isAllowed`:
/// false (after the message) refuses, true goes on to `BurdenBeast`'s.
pub fn allowed<H: Host>(h: &mut H, class: Class, item: Item) -> Result<bool> {
    match kotlin::allowed(h, class, item)? {
        Some(go) => Ok(go),
        None => other::allowed(h, class, item),
    }
}

/// The class's `handleFamiliarTick()` body (`Familiar`'s is empty).
pub fn familiar_tick<H: Host>(h: &mut H, class: Class) -> Result<()> {
    combat::familiar_tick(h, class)?;
    drops::familiar_tick(h, class)
}

/// The field initializers the class's constructor runs (a prototype's and
/// each `construct`ed instance's).
pub fn constructed<H: Host>(h: &mut H, class: Class) -> Result<()> {
    drops::constructed(h, class)?;
    items::constructed(h, class)
}

/// The class's `specialMove(special)` for a special whose node is an
/// inventory item (the 662 packet on an item): the item classes take it;
/// `None` for every other class (not ported: the live world refuses it by
/// name).
pub fn special_move_on_item<H: Host>(
    h: &mut H,
    class: Class,
    item: items::ItemNode,
) -> Option<Result<bool>> {
    if kotlin::is_kotlin_class(class) {
        return Some(kotlin::special_move(h, class, None, true));
    }
    if handlers::is_handler_class(class) {
        return Some(handlers::special_move(h, class, None, true));
    }
    items::is_item_class(class).then(|| items::special_move(h, class, items::Node::Item(item)))
}

/// What the class's `tick()` override does after `super.tick()`.
pub fn ticked<H: Host>(h: &mut H, class: Class) -> Result<()> {
    items::ticked(h, class)
}

/// The class's `adjustPlayerBattle(state)` (`Familiar`'s is empty).
pub fn adjust_player_battle<H: Host>(
    h: &mut H,
    class: Class,
    battle: &Battle<H::Node>,
) -> Result<()> {
    combat::adjust_player_battle(h, class, battle)
}

/// The class's `onAttack(entity)` override, after `Entity`'s empty body.
pub fn on_attack<H: Host>(h: &mut H, class: Class) -> Result<()> {
    combat::on_attack(h, class)
}
