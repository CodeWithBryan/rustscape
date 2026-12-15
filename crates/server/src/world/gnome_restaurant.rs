//! Gnome Restaurant: the pinned `content/minigame/gnomecooking` package and
//! the stronghold's restaurant dialogues.
//!
//! The cooking sub-recipes: GnomeBattaCooker, GnomeBattaDishFiller,
//! GnomeBattaGarnisher, GnomeBattaInterface, GnomeBattaPrepareHandler, the
//! bowl classes (GnomeBowlCooker, GnomeBowlGarnisher, GnomeBowlInterface,
//! GnomeBowlPrepareHandler, GnomebowlMouldFiller), the cocktail classes
//! (CocktailCooker, CocktailFinisher, CocktailShakerHandler,
//! GnomeCocktailInterface, PourMixerPlugin) and the crunchy classes
//! (GnomeCrunchyCooker, GnomeCrunchyGarnisher, GnomeCrunchyInterface,
//! GnomeCrunchyPrepareHandler, GnomeCrunchyTrayFiller).
//!
//! The deliveries: GnomeCookingJob, GnomeTipper, GCCompletionDialogue,
//! DeliveryBoxHandler, GCRewardTokenHandler with
//! RewardTokenActivationDialogue and its DeliveryPulse, and
//! (content/region/kandarin/gnomestronghold/dialogue)
//! AluftGianneSnrDialogue with `getJob` and GnomeRestaurantPulse,
//! AluftGianneJrDialogue and BlurberryDialogue. NPCTalkListener's delivery
//! branch, which opens GCCompletionDialogue, is `world::npc_classes::talk`.
//!
//! Differential corpus: `fixtures/gnome-restaurant` (oracle/gnome-restaurant),
//! replayed by `tests/gnome_restaurant.rs` over this module with the
//! oracle's declared state. Every outside call is a [`Host`] method.

/// The scanned classes, in the class scan's order.
pub const DELIVERY_BOX_CLASS: &str = "content.minigame.gnomecooking.DeliveryBoxHandler";
pub const REWARD_TOKEN_CLASS: &str = "content.minigame.gnomecooking.GCRewardTokenHandler";
pub const ACTIVATION_CLASS: &str =
    "content.minigame.gnomecooking.GCRewardTokenHandler$RewardTokenActivationDialogue";
pub const SNR_CLASS: &str =
    "content.region.kandarin.gnomestronghold.dialogue.AluftGianneSnrDialogue";
pub const JR_CLASS: &str = "content.region.kandarin.gnomestronghold.dialogue.AluftGianneJrDialogue";
pub const BLURBERRY_CLASS: &str =
    "content.region.kandarin.gnomestronghold.dialogue.BlurberryDialogue";
pub const COMPLETION_CLASS: &str = "content.minigame.gnomecooking.GCCompletionDialogue";
pub const JOB_PULSE_CLASS: &str =
    "content.region.kandarin.gnomestronghold.dialogue.AluftGianneSnrDialogue$GnomeRestaurantPulse";
pub const DELIVERY_PULSE_CLASS: &str = "content.minigame.gnomecooking.GCRewardTokenHandler$RewardTokenActivationDialogue$DeliveryPulse";

/// `Skills.COOKING`.
pub const COOKING: i32 = 7;
/// `UseWithHandler.ITEM_TYPE`, `OBJECT_TYPE`.
pub const ITEM_TYPE: i32 = 0;
pub const OBJECT_TYPE: i32 = 2;
/// The ranges the cookers are registered on.
pub const RANGES: [i32; 2] = [17131, 2728];
/// The cooking animation.
pub const COOK_ANIMATION: i32 = 883;

/// The GnomeCookingConstants attribute keys (with `GC_BASE_ATTRIBUTE`).
pub const TUT_PROG: &str = "gnome_cooking:gnome-cooking:tutorial:stage";
pub const TUT_FIN: &str = "gnome_cooking:gnome-cooking:tutorial:complete";
pub const JOB_ORDINAL: &str = "gnome_cooking:job:job_ordinal";
pub const JOB_COMPLETE: &str = "gnome_cooking:job:job_complete";
pub const NEEDED_ITEM: &str = "gnome_cooking:job:needed_item";
pub const POINTS: &str = "gnome_cooking:job:points";
pub const REDEEMABLE_FOOD: &str = "gnome_cooking:job:redeemable_food";

// Items.
pub const RAW_BATTA: i32 = 2250;
pub const HALF_BAKED_BATTA: i32 = 2249;
pub const TOAD_BATTA: i32 = 2255;
pub const WORM_BATTA: i32 = 2253;
pub const VEGETABLE_BATTA: i32 = 2281;
pub const CHEESE_TOM_BATTA: i32 = 2259;
pub const FRUIT_BATTA: i32 = 2277;
pub const GIANNE_DOUGH: i32 = 2171;
pub const BATTA_TIN: i32 = 2164;
pub const GNOMEBOWL_MOULD: i32 = 2166;
pub const CRUNCHY_TRAY: i32 = 2165;
pub const RAW_CRUNCHIES: i32 = 2202;
pub const HALF_BAKED_CRUNCHY: i32 = 2201;
pub const RAW_GNOMEBOWL: i32 = 2178;
pub const HALF_BAKED_BOWL: i32 = 2177;
pub const TANGLED_TOADS_LEGS: i32 = 2187;
pub const VEG_BALL: i32 = 2195;
pub const WORM_HOLE: i32 = 2191;
pub const CHOCOLATE_BOMB: i32 = 2185;
pub const TOAD_CRUNCHIES: i32 = 2217;
pub const WORM_CRUNCHIES: i32 = 2205;
pub const CHOCCHIP_CRUNCHIES: i32 = 2209;
pub const SPICY_CRUNCHIES: i32 = 2213;
pub const EQUA_LEAVES: i32 = 2128;
pub const GNOME_SPICE: i32 = 2169;
pub const POT_OF_CREAM: i32 = 2130;
pub const CHOCOLATE_DUST: i32 = 1975;
pub const CHOCOLATE_BAR: i32 = 1973;
pub const TOMATO: i32 = 1982;
pub const CHEESE: i32 = 1985;
pub const LIME_CHUNKS: i32 = 2122;
pub const ORANGE_CHUNKS: i32 = 2110;
pub const PINEAPPLE_CHUNKS: i32 = 2116;
pub const LEMON_CHUNKS: i32 = 2104;
pub const TOADS_LEGS: i32 = 2152;
pub const DWELLBERRIES: i32 = 2126;
pub const ONION: i32 = 1957;
pub const CABBAGE: i32 = 1965;
pub const KING_WORM: i32 = 2162;
pub const POTATO: i32 = 1942;
pub const COCKTAIL_SHAKER: i32 = 2025;
pub const COCKTAIL_GLASS: i32 = 2026;
pub const VODKA: i32 = 2015;
pub const GIN: i32 = 2019;
pub const WHISKY: i32 = 2017;
pub const BRANDY: i32 = 2021;
pub const LIME: i32 = 2120;
pub const LEMON: i32 = 2102;
pub const ORANGE: i32 = 2108;
pub const PINEAPPLE: i32 = 2114;
pub const BUCKET_OF_MILK: i32 = 1927;
pub const LEMON_SLICES: i32 = 2106;
pub const LIME_SLICES: i32 = 2124;
pub const ORANGE_SLICES: i32 = 2112;
pub const KNIFE: i32 = 946;
pub const FRUIT_BLAST: i32 = 9514;
pub const DRUNK_DRAGON: i32 = 2092;
pub const CHOC_SATURDAY: i32 = 2074;
pub const SHORT_GREEN_GUY: i32 = 9510;
pub const BLURBERRY_SPECIAL: i32 = 9520;
pub const PINEAPPLE_PUNCH: i32 = 9512;
pub const WIZARD_BLIZZARD: i32 = 9508;
pub const ALUFT_ALOFT_BOX: i32 = 9477;
pub const DELIVERY_TOKEN: i32 = 9474;
/// The cocktail mixes PourMixerPlugin pours.
pub const MIXERS: [i32; 7] = [9566, 9567, 9568, 9569, 9570, 9571, 9574];
/// CocktailFinisher's unfinished drinks.
pub const UNF_CHOC_SAT: i32 = 9573;
pub const UNF_DRUN_DRA: i32 = 9575;

/// The interfaces.
pub const BATTA_INTERFACE: i32 = 434;
pub const BOWL_INTERFACE: i32 = 435;
pub const COCKTAIL_INTERFACE: i32 = 436;
pub const CRUNCHY_INTERFACE: i32 = 437;

/// The NPCs and the activation dialogue's key.
pub const ALUFT_SNR: i32 = 850;
pub const ALUFT_JR: i32 = 4572;
pub const BLURBERRY: i32 = 848;
pub const ACTIVATION_KEY: i32 = 939382893;

/// `core.tools.END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1000000;

/// AluftGianneSnrDialogue.kt's `gnomeItems` (the jobs' food).
pub const JOB_ITEMS: [i32; 20] = [
    FRUIT_BATTA,
    TOAD_BATTA,
    CHEESE_TOM_BATTA,
    WORM_BATTA,
    VEGETABLE_BATTA,
    CHOCOLATE_BOMB,
    VEG_BALL,
    TANGLED_TOADS_LEGS,
    WORM_HOLE,
    TOAD_CRUNCHIES,
    WORM_CRUNCHIES,
    CHOCCHIP_CRUNCHIES,
    SPICY_CRUNCHIES,
    FRUIT_BLAST,
    DRUNK_DRAGON,
    CHOC_SATURDAY,
    SHORT_GREEN_GUY,
    BLURBERRY_SPECIAL,
    PINEAPPLE_PUNCH,
    WIZARD_BLIZZARD,
];
/// GCRewardTokenHandler.kt's `gnomeItems` (the deliveries' food).
pub const DELIVERY_ITEMS: [i32; 13] = [
    FRUIT_BATTA,
    TOAD_BATTA,
    CHEESE_TOM_BATTA,
    WORM_BATTA,
    VEGETABLE_BATTA,
    CHOCOLATE_BOMB,
    VEG_BALL,
    TANGLED_TOADS_LEGS,
    WORM_HOLE,
    TOAD_CRUNCHIES,
    WORM_CRUNCHIES,
    CHOCCHIP_CRUNCHIES,
    SPICY_CRUNCHIES,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An IndexOutOfBoundsException.
    Index,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `GnomeTipper.LEVEL`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Hard,
}

/// `GnomeCookingJob`: (name, level, npc_id, tip), in ordinal order.
#[rustfmt::skip]
pub const JOBS: [(&str, Level, i32, &str); 15] = [
    ("CPT_ERRDO", Level::Easy, 3811, "at the top level of the Grand Tree."),
    ("DALILAH", Level::Easy, 4588, "sitting in the Gnome Restaurant."),
    ("GULLUCK", Level::Easy, 602, "on the third level of the Grand Tree."),
    ("ROMETTI", Level::Easy, 601, "on the second level of the Grand Tree."),
    ("NARNODE", Level::Easy, 670, "at the base of the Grand Tree."),
    ("MEEGLE", Level::Easy, 4597, "in the terrorbird enclosure."),
    ("PERRDUR", Level::Easy, 4587, "sitting in the Gnome Restaurant."),
    ("SARBLE", Level::Easy, 4599, "in the swamp west of the Grand Tree."),
    ("GIMLEWAP", Level::Hard, 4580, "upstairs in Ardougne castle."),
    ("BLEEMADGE", Level::Hard, 3810, "at the top of White Wolf Mountain."),
    ("DALBUR", Level::Hard, 3809, "by the gnome glider in Al Kharid"),
    ("BOLREN", Level::Hard, 469, "next to the Spirit Tree in Tree Gnome Village"),
    ("SCHEPBUR", Level::Hard, 3817, "in the battlefield of Khazar, south of the river."),
    ("IMBLEWYN", Level::Hard, 4586, "on the ground floor of the Magic Guild."),
    ("ONGLEWIP", Level::Hard, 4585, "in the Wizard's Tower south of Draynor."),
];
/// `GnomeCookingJob.valueOf(name)`'s ordinal.
pub fn job_ordinal(name: &str) -> Option<usize> {
    JOBS.iter().position(|j| j.0 == name)
}

/// `core.game.node.item.WeightedChanceItem`: (id, minimum, maximum, weight).
pub type Tip = (i32, i32, i32, i32);
/// `GnomeTipper.easyTips`.
pub const EASY_TIPS: [Tip; 3] = [(995, 50, 100, 30), (995, 23, 76, 50), (995, 10, 250, 20)];
/// `GnomeTipper.hardTips`.
#[rustfmt::skip]
pub const HARD_TIPS: [Tip; 28] = [
    (9472, 1, 1, 2), (9470, 1, 1, 2), (9469, 5, 5, 7), (9475, 1, 1, 4), (751, 1, 1, 4),
    (2998, 3, 3, 10), (3000, 1, 1, 10),
    (1613, 1, 1, 8), (1601, 1, 1, 7), (1621, 3, 5, 7), (1627, 2, 3, 7), (1623, 6, 10, 8), (1619, 2, 3, 7),
    (1625, 1, 1, 10),
    (564, 11, 11, 5), (561, 10, 15, 5), (563, 10, 10, 5), (560, 11, 11, 5), (566, 9, 9, 5),
    (9379, 5, 10, 3), (9380, 3, 5, 3), (9381, 1, 3, 3),
    (987, 1, 1, 9), (985, 1, 1, 9), (7937, 97, 97, 3), (5072, 1, 1, 2), (5315, 1, 1, 6), (5290, 1, 1, 6),
];
pub fn tips(level: Level) -> &'static [Tip] {
    match level {
        Level::Easy => &EASY_TIPS,
        Level::Hard => &HARD_TIPS,
    }
}

/// An attribute value this content stores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attr {
    Int(i32),
    Bool(bool),
    /// An `Item` (id, amount).
    Item(i32, i32),
}

/// The FacialExpressions this content names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Friendly,
    OldNormal,
    OldHappy,
    Angry,
    Happy,
    Thinking,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Friendly => "FRIENDLY",
            Expr::OldNormal => "OLD_NORMAL",
            Expr::OldHappy => "OLD_HAPPY",
            Expr::Angry => "ANGRY",
            Expr::Happy => "HAPPY",
            Expr::Thinking => "THINKING",
        }
    }
}

/// Who speaks in `interpreter.sendDialogues`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The player.
    Player,
    /// `sendDialogues(int id, ...)`.
    Id(i32),
}

/// The UseWithHandler classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseClass {
    BattaCooker,
    BattaDishFiller,
    BattaGarnisher,
    BowlCooker,
    BowlGarnisher,
    BowlMouldFiller,
    CocktailCooker,
    CrunchyCooker,
    CrunchyGarnisher,
    CrunchyTrayFiller,
}
impl UseClass {
    pub const ALL: [UseClass; 10] = [
        UseClass::BattaCooker,
        UseClass::BattaDishFiller,
        UseClass::BattaGarnisher,
        UseClass::BowlCooker,
        UseClass::BowlGarnisher,
        UseClass::BowlMouldFiller,
        UseClass::CocktailCooker,
        UseClass::CrunchyCooker,
        UseClass::CrunchyGarnisher,
        UseClass::CrunchyTrayFiller,
    ];
    pub fn simple_name(self) -> &'static str {
        match self {
            UseClass::BattaCooker => "GnomeBattaCooker",
            UseClass::BattaDishFiller => "GnomeBattaDishFiller",
            UseClass::BattaGarnisher => "GnomeBattaGarnisher",
            UseClass::BowlCooker => "GnomeBowlCooker",
            UseClass::BowlGarnisher => "GnomeBowlGarnisher",
            UseClass::BowlMouldFiller => "GnomebowlMouldFiller",
            UseClass::CocktailCooker => "CocktailCooker",
            UseClass::CrunchyCooker => "GnomeCrunchyCooker",
            UseClass::CrunchyGarnisher => "GnomeCrunchyGarnisher",
            UseClass::CrunchyTrayFiller => "GnomeCrunchyTrayFiller",
        }
    }
    pub fn class_name(self) -> String {
        let package = match self {
            UseClass::BattaCooker | UseClass::BattaDishFiller | UseClass::BattaGarnisher => {
                "battas"
            }
            UseClass::BowlCooker | UseClass::BowlGarnisher | UseClass::BowlMouldFiller => "bowls",
            UseClass::CocktailCooker => "cocktails",
            _ => "crunchies",
        };
        format!(
            "content.minigame.gnomecooking.{package}.{}",
            self.simple_name()
        )
    }
    /// The constructor's allowed nodes (the used items).
    pub fn allowed(self) -> &'static [i32] {
        match self {
            UseClass::BattaCooker => &[RAW_BATTA, 9478, 9480, 9482, 9483, 9485],
            UseClass::BattaDishFiller | UseClass::BowlMouldFiller | UseClass::CrunchyTrayFiller => {
                &[GIANNE_DOUGH]
            }
            UseClass::BattaGarnisher => &[9479, 9481, 9484, 9486],
            UseClass::BowlCooker => &[RAW_GNOMEBOWL, 9558, 9559, 9561, 9563],
            UseClass::BowlGarnisher => &[9560, 9562, 9564],
            UseClass::CocktailCooker => &[9572, 9576],
            UseClass::CrunchyCooker => &[9577, 9579, 9581, 9583, RAW_CRUNCHIES],
            UseClass::CrunchyGarnisher => &[9578, 9580, 9582, 9584],
        }
    }
    /// `newInstance`'s `addHandler(id, type, this)` lines, in order.
    pub fn registrations(self) -> Vec<(i32, i32)> {
        match self {
            UseClass::BattaCooker
            | UseClass::BowlCooker
            | UseClass::CocktailCooker
            | UseClass::CrunchyCooker => RANGES.iter().map(|&r| (r, OBJECT_TYPE)).collect(),
            UseClass::BattaDishFiller => vec![(BATTA_TIN, ITEM_TYPE)],
            UseClass::BowlMouldFiller => vec![(GNOMEBOWL_MOULD, ITEM_TYPE)],
            UseClass::CrunchyTrayFiller => vec![(CRUNCHY_TRAY, ITEM_TYPE)],
            UseClass::BattaGarnisher => vec![(EQUA_LEAVES, ITEM_TYPE), (GNOME_SPICE, ITEM_TYPE)],
            UseClass::BowlGarnisher => vec![
                (EQUA_LEAVES, ITEM_TYPE),
                (POT_OF_CREAM, ITEM_TYPE),
                (CHOCOLATE_DUST, ITEM_TYPE),
            ],
            UseClass::CrunchyGarnisher => vec![
                (CHOCOLATE_DUST, ITEM_TYPE),
                (GNOME_SPICE, ITEM_TYPE),
                (EQUA_LEAVES, ITEM_TYPE),
            ],
        }
    }
}

/// The item OptionHandler classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionClass {
    DeliveryBox,
    RewardToken,
    BattaPrepare,
    BowlPrepare,
    CocktailFinisher,
    CocktailShaker,
    PourMixer,
    CrunchyPrepare,
}
impl OptionClass {
    pub fn class_name(self) -> &'static str {
        match self {
            OptionClass::DeliveryBox => DELIVERY_BOX_CLASS,
            OptionClass::RewardToken => REWARD_TOKEN_CLASS,
            OptionClass::BattaPrepare => {
                "content.minigame.gnomecooking.battas.GnomeBattaPrepareHandler"
            }
            OptionClass::BowlPrepare => {
                "content.minigame.gnomecooking.bowls.GnomeBowlPrepareHandler"
            }
            OptionClass::CocktailFinisher => {
                "content.minigame.gnomecooking.cocktails.CocktailFinisher"
            }
            OptionClass::CocktailShaker => {
                "content.minigame.gnomecooking.cocktails.CocktailShakerHandler"
            }
            OptionClass::PourMixer => "content.minigame.gnomecooking.cocktails.PourMixerPlugin",
            OptionClass::CrunchyPrepare => {
                "content.minigame.gnomecooking.crunchies.GnomeCrunchyPrepareHandler"
            }
        }
    }
    /// `newInstance`'s `ItemDefinition.forId(id).handlers[key] = this`, in
    /// order.
    pub fn registrations(self) -> Vec<(i32, &'static str)> {
        match self {
            OptionClass::DeliveryBox => vec![(ALUFT_ALOFT_BOX, "option:check")],
            OptionClass::RewardToken => vec![
                (DELIVERY_TOKEN, "option:check"),
                (DELIVERY_TOKEN, "option:activate"),
            ],
            OptionClass::BattaPrepare => vec![(HALF_BAKED_BATTA, "option:prepare")],
            OptionClass::BowlPrepare => vec![(HALF_BAKED_BOWL, "option:prepare")],
            OptionClass::CocktailFinisher => vec![
                (UNF_CHOC_SAT, "option:add-ingreds"),
                (UNF_DRUN_DRA, "option:add-ingreds"),
            ],
            OptionClass::CocktailShaker => vec![(COCKTAIL_SHAKER, "option:mix-cocktail")],
            OptionClass::PourMixer => MIXERS.iter().map(|&m| (m, "option:pour")).collect(),
            OptionClass::CrunchyPrepare => vec![(HALF_BAKED_CRUNCHY, "option:prepare")],
        }
    }
}

/// The ComponentPlugin classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iface {
    Batta,
    Bowl,
    Cocktail,
    Crunchy,
}
impl Iface {
    pub fn id(self) -> i32 {
        match self {
            Iface::Batta => BATTA_INTERFACE,
            Iface::Bowl => BOWL_INTERFACE,
            Iface::Cocktail => COCKTAIL_INTERFACE,
            Iface::Crunchy => CRUNCHY_INTERFACE,
        }
    }
    pub fn for_id(id: i32) -> Option<Iface> {
        [Iface::Batta, Iface::Bowl, Iface::Cocktail, Iface::Crunchy]
            .into_iter()
            .find(|i| i.id() == id)
    }
    pub fn class_name(self) -> &'static str {
        match self {
            Iface::Batta => "content.minigame.gnomecooking.battas.GnomeBattaInterface",
            Iface::Bowl => "content.minigame.gnomecooking.bowls.GnomeBowlInterface",
            Iface::Cocktail => "content.minigame.gnomecooking.cocktails.GnomeCocktailInterface",
            Iface::Crunchy => "content.minigame.gnomecooking.crunchies.GnomeCrunchyInterface",
        }
    }
}

/// The dialogue plugin classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    Activation,
    Snr,
    Jr,
    Blurberry,
}
impl Dialogue {
    pub fn id(self) -> i32 {
        match self {
            Dialogue::Activation => ACTIVATION_KEY,
            Dialogue::Snr => ALUFT_SNR,
            Dialogue::Jr => ALUFT_JR,
            Dialogue::Blurberry => BLURBERRY,
        }
    }
    pub fn simple_name(self) -> &'static str {
        match self {
            Dialogue::Activation => "RewardTokenActivationDialogue",
            Dialogue::Snr => "AluftGianneSnrDialogue",
            Dialogue::Jr => "AluftGianneJrDialogue",
            Dialogue::Blurberry => "BlurberryDialogue",
        }
    }
    pub fn class_name(self) -> &'static str {
        match self {
            Dialogue::Activation => ACTIVATION_CLASS,
            Dialogue::Snr => SNR_CLASS,
            Dialogue::Jr => JR_CLASS,
            Dialogue::Blurberry => BLURBERRY_CLASS,
        }
    }
}

/// A scanned class of this content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Option(OptionClass),
    Use(UseClass),
    Iface(Iface),
    Dialogue(Dialogue),
}
/// The scanned classes, in the class scan's (scan.initializable) order.
pub fn scan() -> Vec<(String, Class)> {
    use Class as C;
    let mut out: Vec<(String, Class)> = vec![
        (
            DELIVERY_BOX_CLASS.into(),
            C::Option(OptionClass::DeliveryBox),
        ),
        (
            REWARD_TOKEN_CLASS.into(),
            C::Option(OptionClass::RewardToken),
        ),
        (ACTIVATION_CLASS.into(), C::Dialogue(Dialogue::Activation)),
    ];
    let mut push = |c: Class| {
        let name = match c {
            C::Option(o) => o.class_name().to_owned(),
            C::Use(u) => u.class_name(),
            C::Iface(i) => i.class_name().to_owned(),
            C::Dialogue(d) => d.class_name().to_owned(),
        };
        out.push((name, c));
    };
    for c in [
        C::Use(UseClass::BattaCooker),
        C::Use(UseClass::BattaDishFiller),
        C::Use(UseClass::BattaGarnisher),
        C::Iface(Iface::Batta),
        C::Option(OptionClass::BattaPrepare),
        C::Use(UseClass::BowlCooker),
        C::Use(UseClass::BowlGarnisher),
        C::Iface(Iface::Bowl),
        C::Option(OptionClass::BowlPrepare),
        C::Use(UseClass::BowlMouldFiller),
        C::Use(UseClass::CocktailCooker),
        C::Option(OptionClass::CocktailFinisher),
        C::Option(OptionClass::CocktailShaker),
        C::Iface(Iface::Cocktail),
        C::Option(OptionClass::PourMixer),
        C::Use(UseClass::CrunchyCooker),
        C::Use(UseClass::CrunchyGarnisher),
        C::Iface(Iface::Crunchy),
        C::Option(OptionClass::CrunchyPrepare),
        C::Use(UseClass::CrunchyTrayFiller),
        C::Dialogue(Dialogue::Jr),
        C::Dialogue(Dialogue::Snr),
        C::Dialogue(Dialogue::Blurberry),
    ] {
        push(c);
    }
    out
}

/// The cook pulses' bodies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cook {
    Batta,
    Bowl,
    Crunchy,
    Cocktail,
}

/// What each pulse of this content is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PulseKind<P> {
    /// A cooker's anonymous `Pulse()`: the raw item (id, amount) and the
    /// product.
    Cook {
        p: P,
        cook: Cook,
        raw: (i32, i32),
        product: i32,
        counter: i32,
    },
    /// `GnomeRestaurantPulse(player, minutes)`.
    Job {
        p: P,
        end_time: i64,
        timer_msg_sent: bool,
    },
    /// `DeliveryPulse(player, items)`.
    Delivery { p: P, items: Vec<i32> },
}

/// One pulse: the original's Pulse fields and its body's state. None of
/// this content's pulses has a checked node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulse<P> {
    pub kind: PulseKind<P>,
    pub delay: i32,
    pub ticks: i32,
    pub running: bool,
}
impl<P: Clone> Pulse<P> {
    fn new(delay: i32, kind: PulseKind<P>) -> Self {
        Self {
            kind,
            delay,
            ticks: 0,
            running: true,
        }
    }
    /// The player the pulse acts on.
    pub fn player(&self) -> P {
        match &self.kind {
            PulseKind::Cook { p, .. }
            | PulseKind::Job { p, .. }
            | PulseKind::Delivery { p, .. } => p.clone(),
        }
    }
    /// The class `getClass().getName()` names.
    pub fn class_name(&self) -> &'static str {
        match &self.kind {
            PulseKind::Cook { cook, .. } => match cook {
                Cook::Batta => "content.minigame.gnomecooking.battas.GnomeBattaCooker$cook$1",
                Cook::Bowl => "content.minigame.gnomecooking.bowls.GnomeBowlCooker$cook$1",
                Cook::Crunchy => {
                    "content.minigame.gnomecooking.crunchies.GnomeCrunchyCooker$cook$1"
                }
                Cook::Cocktail => "content.minigame.gnomecooking.cocktails.CocktailCooker$cook$1",
            },
            PulseKind::Job { .. } => JOB_PULSE_CLASS,
            PulseKind::Delivery { .. } => DELIVERY_PULSE_CLASS,
        }
    }

    /// `Pulse.update()`: `true` when the pulse is finished. The body's
    /// exception is caught (printed by the original), the pulse stopped,
    /// and returned here for the caller's log.
    pub fn update<H: Host<P = P> + ?Sized>(&mut self, h: &mut H) -> (bool, Option<Error>) {
        if !self.running {
            return (true, None);
        }
        self.ticks += 1;
        if self.ticks >= self.delay {
            self.ticks = 0;
            match self.pulse(h) {
                Ok(true) => {
                    self.running = false;
                    return (true, None);
                }
                Ok(false) => {}
                Err(e) => {
                    self.running = false;
                    return (true, Some(e));
                }
            }
            return (!self.running, None);
        }
        (false, None)
    }

    /// The body (`pulse()`).
    pub fn pulse<H: Host<P = P> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        match &mut self.kind {
            PulseKind::Cook {
                p,
                cook,
                raw,
                product,
                counter,
            } => {
                let at = *counter;
                *counter += 1;
                match at {
                    0 => {
                        h.lock(p)?;
                        h.animate(p, COOK_ANIMATION)?;
                    }
                    2 => {
                        cook_done(h, p, *cook, *raw, *product)?;
                        h.unlock(p)?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
            PulseKind::Job {
                p,
                end_time,
                timer_msg_sent,
            } => {
                let is_complete = int_attr(h, p, JOB_ORDINAL, -1)? == -1;
                // TimeUnit.MILLISECONDS.toMinutes: truncation toward zero.
                let mins_left = end_time.wrapping_sub(h.now()?) / 60000;
                if mins_left % 2 == 0 && !*timer_msg_sent {
                    *timer_msg_sent = true;
                    let text = colorize(&format!(
                        "%RYou have {mins_left} minutes remaining on your job."
                    ));
                    h.send_message(p, &text)?;
                } else if mins_left % 2 != 0 {
                    *timer_msg_sent = false;
                }
                if h.now()? >= *end_time {
                    h.send_message(
                        p,
                        &colorize("%RYou have run out of time and your job has expired."),
                    )?;
                    h.remove_attribute(p, JOB_ORDINAL)?;
                    h.remove_attribute(p, JOB_COMPLETE)?;
                    h.remove_attribute(p, NEEDED_ITEM)?;
                    return Ok(true);
                }
                Ok(is_complete)
            }
            PulseKind::Delivery { p, items } => {
                let all: Vec<(i32, i32)> = items.iter().map(|&i| (i, 1)).collect();
                h.add_all(p, &all)?;
                h.send_dialogue(p, &["Your food delivery has arrived!"])?;
                Ok(true)
            }
        }
    }
}

/// The cook pulse's counter-2 body (inside the `containsItem(raw)` check
/// where the original has it there).
fn cook_done<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    cook: Cook,
    (raw, amount): (i32, i32),
    product: i32,
) -> Result<()> {
    match cook {
        Cook::Batta => {
            if h.contains_item(p, raw, amount)? {
                h.remove(p, raw, amount)?;
                h.add(p, product, 1)?;
                let xp = if product == TOAD_BATTA { 82.0 } else { 40.0 };
                h.add_experience(p, COOKING, xp)?;
            }
        }
        Cook::Bowl => {
            if h.contains_item(p, raw, amount)? {
                if product > 2180 {
                    h.add(p, GNOMEBOWL_MOULD, 1)?;
                }
                h.remove(p, raw, amount)?;
                h.add(p, product, 1)?;
                h.add_experience(p, COOKING, 30.0)?;
            }
        }
        Cook::Crunchy => {
            if h.contains_item(p, raw, amount)? {
                h.remove(p, raw, amount)?;
                h.add(p, product, 1)?;
                if raw != RAW_CRUNCHIES {
                    h.add(p, CRUNCHY_TRAY, 1)?;
                }
            }
            if raw == RAW_CRUNCHIES {
                h.add_experience(p, COOKING, 30.0)?;
            }
        }
        Cook::Cocktail => {
            if h.contains_item(p, raw, amount)? {
                h.remove(p, raw, amount)?;
                h.add(p, product, 1)?;
            }
        }
    }
    Ok(())
}

/// `core.tools.colorize(line)`.
pub fn colorize(line: &str) -> String {
    crate::timers::content::colorize(line)
}

/// Java's `String.toLowerCase()` (the root rules this content's names need).
fn lower(s: &str) -> String {
    s.to_lowercase()
}

/// Everything the package's classes call outside themselves.
pub trait Host {
    /// A player as the host knows it.
    type P: Clone;

    // Registrations.
    /// `UseWithHandler.addHandler(id, type, handler)`.
    fn use_handler(&mut self, id: i32, kind: i32, class: UseClass) -> Result<()>;
    /// `ItemDefinition.forId(id).handlers[key] = handler`.
    fn item_handler(&mut self, id: i32, key: &str, class: OptionClass) -> Result<()>;
    /// `ComponentDefinition.put(id, plugin)`.
    fn component(&mut self, id: i32, iface: Iface) -> Result<()>;
    /// `DialoguePlugin.init()`: `DialogueInterpreter.add(id, plugin)`.
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()>;

    // The player.
    /// `player.lock()`.
    fn lock(&mut self, p: &Self::P) -> Result<()>;
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `animator.animate(Animation(id))`.
    fn animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `skills.getLevel(skill)`.
    fn level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `skills.addExperience(skill, experience)`.
    fn add_experience(&mut self, p: &Self::P, skill: i32, experience: f64) -> Result<()>;
    /// The inventory's `add(Item(id, amount))`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `remove(Item(id, amount))`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `containsItem(Item(id, amount))`.
    fn contains_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `add(Item...)`.
    fn add_all(&mut self, p: &Self::P, items: &[(i32, i32)]) -> Result<bool>;
    /// The inventory's `remove(Item...)`.
    fn remove_all(&mut self, p: &Self::P, items: &[(i32, i32)]) -> Result<bool>;
    /// The inventory's `hasSpaceFor(Item...)`.
    fn has_space_for(&mut self, p: &Self::P, items: &[(i32, i32)]) -> Result<bool>;
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    /// The bank's `containsItem(Item(id, amount))`.
    fn bank_contains_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `interfaceManager.open(Component(id))`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `interfaceManager.close()`.
    fn close_interfaces(&mut self, p: &Self::P) -> Result<()>;
    /// `packetDispatch.sendItemOnInterface(item, amount, iface, child)`.
    fn send_item_on_interface(
        &mut self,
        p: &Self::P,
        item: i32,
        amount: i32,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getAttribute(key)` (`None`: absent).
    fn get_attribute(&mut self, p: &Self::P, key: &str) -> Result<Option<Attr>>;
    /// `setAttribute(key, value)` (a "/save:" key as written).
    fn set_attribute(&mut self, p: &Self::P, key: &str, value: Attr) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `Item(id).name` (`ItemDefinition.getName()`).
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `NPC(id).name`.
    fn npc_name(&mut self, id: i32) -> Result<String>;

    // The world.
    /// `GameWorld.Pulser.submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self::P>) -> Result<()>;
    /// `System.currentTimeMillis()`.
    fn now(&mut self) -> Result<i64>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// Kotlin's `Array.random()`: an index below `size`.
    fn kotlin_random(&mut self, size: i32) -> Result<i32>;
    /// `RandomFunction.rollWeightedChanceTable(table)` of GnomeTipper's
    /// level table (the host keeps the list, which the roll shuffles in
    /// place), then `getItem()`: the tip's (id, amount).
    fn roll_tip(&mut self, level: Level) -> Result<(i32, i32)>;
    /// `GlobalScope.launch { .. }` begins (the block runs at once).
    fn launch(&mut self) -> Result<()>;
    /// The launched block threw (the coroutine's handler logs it).
    fn launch_failed(&mut self, error: &Error) -> Result<()>;

    // Dialogues.
    /// `DialogueInterpreter.open(key)`.
    fn open_dialogue(&mut self, p: &Self::P, key: i32) -> Result<bool>;
    /// `interpreter.sendDialogues(player or id, expression, messages)`.
    fn send_dialogues(
        &mut self,
        p: &Self::P,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendDialogue(messages)`.
    fn send_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end).
    fn close(&mut self, p: &Self::P) -> Result<()>;
}

/// `getAttribute(key, default)` read as an Int.
pub fn int_attr<H: Host + ?Sized>(h: &mut H, p: &H::P, key: &str, default: i32) -> Result<i32> {
    match h.get_attribute(p, key)? {
        None => Ok(default),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}
/// `getAttribute(key, default)` read as a Boolean.
pub fn bool_attr<H: Host + ?Sized>(h: &mut H, p: &H::P, key: &str, default: bool) -> Result<bool> {
    match h.get_attribute(p, key)? {
        None => Ok(default),
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}
/// `getAttribute<Item>(key, default)`.
fn item_attr<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    key: &str,
    default: Option<(i32, i32)>,
) -> Result<Option<(i32, i32)>> {
    match h.get_attribute(p, key)? {
        None => Ok(default),
        Some(Attr::Item(id, amount)) => Ok(Some((id, amount))),
        Some(_) => Err(Error::Cast),
    }
}

/// A scanned class's registration (`newInstance(null)`, or `init()` for a
/// dialogue).
pub fn define<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<()> {
    match class {
        Class::Option(o) => {
            for (id, key) in o.registrations() {
                h.item_handler(id, key, o)?;
            }
        }
        Class::Use(u) => {
            for (id, kind) in u.registrations() {
                h.use_handler(id, kind, u)?;
            }
        }
        Class::Iface(i) => h.component(i.id(), i)?,
        Class::Dialogue(d) => h.add_dialogue(d.id(), d)?,
    }
    Ok(())
}

/// A UseWithHandler's `handle(event)`: the used item (id, amount) and the
/// node it is used with (its id).
pub fn use_with<H: Host + ?Sized>(
    h: &mut H,
    class: UseClass,
    p: &H::P,
    used: (i32, i32),
    with: (i32, i32),
) -> Result<bool> {
    let cook = |h: &mut H, kind: Cook, product: i32| {
        h.submit(Pulse::new(
            1,
            PulseKind::Cook {
                p: p.clone(),
                cook: kind,
                raw: used,
                product,
                counter: 0,
            },
        ))
    };
    match class {
        UseClass::BattaCooker => {
            let product = match used.0 {
                RAW_BATTA => HALF_BAKED_BATTA,
                9478 => 9479,
                9480 => 9481,
                9483 => 9484,
                9485 => 9486,
                9482 => TOAD_BATTA,
                _ => 0,
            };
            if product == 0 {
                return Ok(false);
            }
            cook(h, Cook::Batta, product)?;
            Ok(true)
        }
        UseClass::BowlCooker => {
            let product = match used.0 {
                RAW_GNOMEBOWL => HALF_BAKED_BOWL,
                9558 => 9560,
                9559 => TANGLED_TOADS_LEGS,
                9561 => 9562,
                9563 => 9564,
                _ => 0,
            };
            if product == 0 {
                return Ok(false);
            }
            cook(h, Cook::Bowl, product)?;
            Ok(true)
        }
        UseClass::CrunchyCooker => {
            let product = match used.0 {
                9577 => Some(9578),
                9579 => Some(9580),
                9581 => Some(9582),
                9583 => Some(9584),
                RAW_CRUNCHIES => Some(HALF_BAKED_CRUNCHY),
                _ => None,
            };
            if let Some(product) = product {
                cook(h, Cook::Crunchy, product)?;
            }
            Ok(true)
        }
        UseClass::CocktailCooker => {
            let product = match used.0 {
                9572 => Some(9573),
                9576 => Some(DRUNK_DRAGON),
                _ => None,
            };
            if let Some(product) = product {
                cook(h, Cook::Cocktail, product)?;
            }
            Ok(true)
        }
        UseClass::BattaDishFiller | UseClass::BowlMouldFiller | UseClass::CrunchyTrayFiller => {
            let product = match class {
                UseClass::BattaDishFiller => RAW_BATTA,
                UseClass::BowlMouldFiller => RAW_GNOMEBOWL,
                _ => RAW_CRUNCHIES,
            };
            h.remove(p, used.0, used.1)?;
            h.remove(p, with.0, with.1)?;
            h.add(p, product, 1)?;
            Ok(true)
        }
        UseClass::BattaGarnisher => {
            let product = match (with.0, used.0) {
                (EQUA_LEAVES, 9486) => WORM_BATTA,
                (EQUA_LEAVES, 9484) => VEGETABLE_BATTA,
                (EQUA_LEAVES, 9479) => CHEESE_TOM_BATTA,
                (GNOME_SPICE, 9481) => FRUIT_BATTA,
                _ => -1,
            };
            if product == -1 {
                return Ok(false);
            }
            h.remove(p, used.0, used.1)?;
            h.remove(p, with.0, with.1)?;
            h.add(p, product, 1)?;
            h.add_experience(p, COOKING, 88.0)?;
            Ok(true)
        }
        UseClass::BowlGarnisher => {
            let product = match (with.0, used.0) {
                (EQUA_LEAVES, 9562) => VEG_BALL,
                (EQUA_LEAVES, 9564) => WORM_HOLE,
                (POT_OF_CREAM | CHOCOLATE_DUST, 9560) => CHOCOLATE_BOMB,
                _ => -1,
            };
            if product == CHOCOLATE_BOMB {
                if !h.contains_item(p, CHOCOLATE_DUST, 1)?
                    || !h.contains_item(p, POT_OF_CREAM, 2)?
                {
                    h.send_dialogue(p, &["You don't have enough ingredients to finish that."])?;
                    return Ok(true);
                }
                h.remove(p, POT_OF_CREAM, 2)?;
                h.remove(p, CHOCOLATE_DUST, 1)?;
            }
            if product == -1 {
                return Ok(false);
            }
            h.remove(p, used.0, used.1)?;
            h.remove(p, with.0, with.1)?;
            h.add(p, product, 1)?;
            Ok(true)
        }
        UseClass::CrunchyGarnisher => {
            let product = match (with.0, used.0) {
                (CHOCOLATE_DUST, 9578) => CHOCCHIP_CRUNCHIES,
                (GNOME_SPICE, 9584) => WORM_CRUNCHIES,
                (GNOME_SPICE, 9580) => SPICY_CRUNCHIES,
                (EQUA_LEAVES, 9582) => TOAD_CRUNCHIES,
                _ => -1,
            };
            if product == -1 {
                return Ok(false);
            }
            h.remove(p, used.0, used.1)?;
            if with.0 != GNOME_SPICE {
                h.remove(p, with.0, with.1)?;
            }
            h.add(p, product, 1)?;
            h.add_experience(p, COOKING, 64.0)?;
            Ok(true)
        }
    }
}

/// A recipe of the interfaces and the finishers: (product, level,
/// experience, required items).
pub struct Recipe {
    pub product: i32,
    pub level: i32,
    pub experience: f64,
    pub required: &'static [(i32, i32)],
}

/// `GnomeBattaInterface.CookedProduct` by button.
pub fn batta_recipe(button: i32) -> Option<(&'static str, Recipe)> {
    Some(match button {
        3 => (
            "HALF_MADE_FR",
            Recipe {
                product: 9480,
                level: 25,
                experience: 40.0,
                required: &[
                    (EQUA_LEAVES, 4),
                    (LIME_CHUNKS, 1),
                    (ORANGE_CHUNKS, 1),
                    (PINEAPPLE_CHUNKS, 1),
                ],
            },
        ),
        14 => (
            "HALF_MADE_TO",
            Recipe {
                product: 9482,
                level: 26,
                experience: 40.0,
                required: &[(EQUA_LEAVES, 1), (CHEESE, 1), (TOADS_LEGS, 1)],
            },
        ),
        25 => (
            "HALF_MADE_WO",
            Recipe {
                product: 9485,
                level: 27,
                experience: 40.0,
                required: &[(KING_WORM, 1), (CHEESE, 1)],
            },
        ),
        34 => (
            "HALF_MADE_VE",
            Recipe {
                product: 9483,
                level: 28,
                experience: 40.0,
                required: &[
                    (TOMATO, 2),
                    (CHEESE, 1),
                    (DWELLBERRIES, 1),
                    (ONION, 1),
                    (CABBAGE, 1),
                ],
            },
        ),
        47 => (
            "HALF_MADE_CT",
            Recipe {
                product: 9478,
                level: 29,
                experience: 40.0,
                required: &[(TOMATO, 1), (CHEESE, 1)],
            },
        ),
        _ => return None,
    })
}
/// `GnomeBowlInterface.PreparedProduct` by button (no experience).
pub fn bowl_recipe(button: i32) -> Option<(&'static str, Recipe)> {
    Some(match button {
        3 => (
            "HALF_MADE_WOR_HO",
            Recipe {
                product: 9563,
                level: 30,
                experience: 0.0,
                required: &[(KING_WORM, 4), (ONION, 2)],
            },
        ),
        12 => (
            "HALF_MADE_VEG_BA",
            Recipe {
                product: 9561,
                level: 35,
                experience: 0.0,
                required: &[(POTATO, 2), (ONION, 2)],
            },
        ),
        21 => (
            "HALF_MADE_TAN_TO",
            Recipe {
                product: 9559,
                level: 40,
                experience: 0.0,
                required: &[
                    (TOADS_LEGS, 4),
                    (CHEESE, 2),
                    (DWELLBERRIES, 1),
                    (EQUA_LEAVES, 2),
                ],
            },
        ),
        34 => (
            "HALF_MADE_CHOC_B",
            Recipe {
                product: 9558,
                level: 42,
                experience: 0.0,
                required: &[(CHOCOLATE_BAR, 4), (EQUA_LEAVES, 1)],
            },
        ),
        _ => return None,
    })
}
/// `GnomeCrunchyInterface.HalfMadeCrunchy` by button (30 experience each).
pub fn crunchy_recipe(button: i32) -> Option<(&'static str, Recipe)> {
    Some(match button {
        3 => (
            "TOAD",
            Recipe {
                product: 9581,
                level: 10,
                experience: 30.0,
                required: &[(TOADS_LEGS, 2)],
            },
        ),
        10 => (
            "SPICY",
            Recipe {
                product: 9579,
                level: 12,
                experience: 30.0,
                required: &[(EQUA_LEAVES, 2)],
            },
        ),
        17 => (
            "WORM",
            Recipe {
                product: 9583,
                level: 14,
                experience: 30.0,
                required: &[(EQUA_LEAVES, 1), (KING_WORM, 2)],
            },
        ),
        26 => (
            "CHOCCHIP",
            Recipe {
                product: 9577,
                level: 16,
                experience: 30.0,
                required: &[(CHOCOLATE_BAR, 2)],
            },
        ),
        _ => return None,
    })
}
/// `GnomeCocktailInterface.FruitCocktail` by button.
pub fn cocktail_recipe(button: i32) -> Option<(&'static str, Recipe)> {
    Some(match button {
        3 => (
            "WIZARD_BLIZZARD",
            Recipe {
                product: 9566,
                level: 18,
                experience: 110.0,
                required: &[(VODKA, 2), (GIN, 1), (LIME, 1), (LEMON, 1), (ORANGE, 1)],
            },
        ),
        16 => (
            "SHORT_GREEN_GUY",
            Recipe {
                product: 9567,
                level: 20,
                experience: 120.0,
                required: &[(VODKA, 1), (LIME, 3)],
            },
        ),
        23 => (
            "FRUIT_BLAST",
            Recipe {
                product: 9568,
                level: 6,
                experience: 50.0,
                required: &[(PINEAPPLE, 1), (LEMON, 1), (ORANGE, 1)],
            },
        ),
        32 => (
            "PINEAPPLE_PUNCH",
            Recipe {
                product: 9569,
                level: 8,
                experience: 70.0,
                required: &[(PINEAPPLE, 2), (LEMON, 1), (ORANGE, 1)],
            },
        ),
        41 => (
            "DRUNK_DRAGON",
            Recipe {
                product: 9574,
                level: 32,
                experience: 160.0,
                required: &[(VODKA, 1), (GIN, 1), (DWELLBERRIES, 1)],
            },
        ),
        50 => (
            "CHOC_SATURDAY",
            Recipe {
                product: 9571,
                level: 33,
                experience: 170.0,
                required: &[
                    (WHISKY, 1),
                    (CHOCOLATE_BAR, 1),
                    (EQUA_LEAVES, 1),
                    (BUCKET_OF_MILK, 1),
                ],
            },
        ),
        61 => (
            "BLURBERRY_SPEC",
            Recipe {
                product: 9570,
                level: 37,
                experience: 180.0,
                required: &[(VODKA, 1), (BRANDY, 1), (GIN, 1), (LEMON, 2), (ORANGE, 1)],
            },
        ),
        _ => return None,
    })
}
/// `PourMixerPlugin.PouredDrink` by mix: (product, garnishes).
pub fn poured(mix: i32) -> Option<(i32, &'static [(i32, i32)])> {
    Some(match mix {
        9566 => (WIZARD_BLIZZARD, &[(PINEAPPLE_CHUNKS, 1), (LIME_SLICES, 1)]),
        9567 => (SHORT_GREEN_GUY, &[(LIME_SLICES, 1), (EQUA_LEAVES, 1)]),
        9568 => (FRUIT_BLAST, &[(LEMON_SLICES, 1)]),
        9569 => (
            PINEAPPLE_PUNCH,
            &[(LIME_CHUNKS, 1), (PINEAPPLE_CHUNKS, 1), (ORANGE_SLICES, 1)],
        ),
        9570 => (
            BLURBERRY_SPECIAL,
            &[
                (LEMON_CHUNKS, 1),
                (ORANGE_CHUNKS, 1),
                (EQUA_LEAVES, 1),
                (LIME_SLICES, 1),
            ],
        ),
        9571 => (9572, &[]),
        9574 => (9575, &[]),
        _ => return None,
    })
}

/// A ComponentPlugin's `open(player, component)`.
pub fn interface_open<H: Host + ?Sized>(h: &mut H, iface: Iface, p: &H::P) -> Result<()> {
    let id = iface.id();
    let items: &[(i32, i32, i32)] = match iface {
        // `sendItemOnInterface(item, component.id, component.id, child)`.
        Iface::Batta => &[
            (2225, id, 3),
            (2221, id, 14),
            (2219, id, 25),
            (2227, id, 34),
            (2223, id, 47),
        ],
        Iface::Bowl => &[],
        Iface::Cocktail => &[
            (2054, 1, 3),
            (2080, 1, 16),
            (2084, 1, 23),
            (2048, 1, 32),
            (2092, 1, 41),
            (2074, 1, 50),
            (2064, 1, 61),
        ],
        Iface::Crunchy => &[(9538, 1, 3), (9540, 1, 10), (9542, 1, 17), (9544, 1, 26)],
    };
    for &(item, amount, child) in items {
        h.send_item_on_interface(p, item, amount, id, child)?;
    }
    Ok(())
}

fn has_all<H: Host + ?Sized>(h: &mut H, p: &H::P, items: &[(i32, i32)]) -> Result<bool> {
    for &(id, amount) in items {
        if !h.contains_item(p, id, amount)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A ComponentPlugin's `handle(player, component, opcode, button, slot,
/// itemId)`.
pub fn interface_button<H: Host + ?Sized>(
    h: &mut H,
    iface: Iface,
    p: &H::P,
    button: i32,
) -> Result<bool> {
    match iface {
        Iface::Batta => {
            let Some((name, recipe)) = batta_recipe(button) else {
                return Ok(true);
            };
            let spiced = name == "HALF_MADE_TO" || name == "HALF_MADE_WO";
            if !h.contains_item(p, GNOME_SPICE, 1)? && spiced {
                h.send_dialogue(p, &["You need gnome spices for this."])?;
                return Ok(true);
            }
            if h.level(p, COOKING)? < recipe.level {
                h.send_dialogue(p, &["You don't have the needed level to make this."])?;
                return Ok(true);
            }
            if !has_all(h, p, recipe.required)? {
                h.send_dialogue(p, &["You don't have all the ingredients needed for this."])?;
                return Ok(true);
            }
            h.remove_all(p, recipe.required)?;
            h.remove(p, HALF_BAKED_BATTA, 1)?;
            h.add(p, recipe.product, 1)?;
            h.add_experience(p, COOKING, recipe.experience)?;
            h.close_interfaces(p)?;
        }
        Iface::Bowl => {
            let Some((name, recipe)) = bowl_recipe(button) else {
                return Ok(true);
            };
            if !h.contains_item(p, GNOME_SPICE, 1)? && name != "HALF_MADE_CHOC_B" {
                h.send_dialogue(p, &["You need gnome spices for this."])?;
                return Ok(true);
            }
            if h.level(p, COOKING)? < recipe.level {
                h.send_dialogue(p, &["You don't have the needed level to make this."])?;
                return Ok(true);
            }
            if !has_all(h, p, recipe.required)? {
                h.send_dialogue(p, &["You don't have all the ingredients needed for this."])?;
                return Ok(true);
            }
            h.remove_all(p, recipe.required)?;
            h.remove(p, HALF_BAKED_BOWL, 1)?;
            h.add(p, recipe.product, 1)?;
            h.close_interfaces(p)?;
        }
        Iface::Crunchy => {
            let Some((_, recipe)) = crunchy_recipe(button) else {
                return Ok(true);
            };
            if h.level(p, COOKING)? < recipe.level {
                h.send_dialogue(p, &["You don't have the required level to make these."])?;
                return Ok(true);
            }
            if !h.contains_item(p, GNOME_SPICE, 1)? {
                h.send_dialogue(p, &["You need some gnome spice to make these."])?;
                return Ok(true);
            }
            if !has_all(h, p, recipe.required)? {
                h.send_dialogue(
                    p,
                    &["You don't have the required ingredients to make these."],
                )?;
                return Ok(true);
            }
            h.remove_all(p, recipe.required)?;
            h.remove(p, HALF_BAKED_CRUNCHY, 1)?;
            h.add(p, recipe.product, 1)?;
            h.add_experience(p, COOKING, 30.0)?;
            h.close_interfaces(p)?;
        }
        Iface::Cocktail => {
            let Some((_, recipe)) = cocktail_recipe(button) else {
                return Ok(true);
            };
            if h.level(p, COOKING)? < recipe.level {
                h.send_dialogue(p, &["You don't have the necessary level to make that."])?;
                return Ok(true);
            }
            if !has_all(h, p, recipe.required)? {
                h.send_dialogue(p, &["You don't have the ingredients to make that."])?;
                return Ok(true);
            }
            h.remove_all(p, recipe.required)?;
            h.remove(p, COCKTAIL_SHAKER, 1)?;
            h.add(p, recipe.product, 1)?;
            h.add_experience(p, COOKING, recipe.experience)?;
            h.close_interfaces(p)?;
        }
    }
    Ok(true)
}

/// The delivery line DeliveryBoxHandler and `getJob` send.
fn delivery_line<H: Host + ?Sized>(h: &mut H, item: i32, job: usize) -> Result<[String; 2]> {
    let (_, _, npc, tip) = JOBS[job];
    let item = lower(&h.item_name(item)?);
    let npc = lower(&h.npc_name(npc)?);
    Ok([
        format!("I need to deliver a {item} to {npc},"),
        format!("who is {tip}"),
    ])
}

/// An item OptionHandler's `handle(player, node, option)`: the item (id,
/// amount).
pub fn option<H: Host + ?Sized>(
    h: &mut H,
    class: OptionClass,
    p: &H::P,
    item: (i32, i32),
    option: &str,
) -> Result<bool> {
    match class {
        OptionClass::BattaPrepare => h.open_interface(p, BATTA_INTERFACE)?,
        OptionClass::BowlPrepare => h.open_interface(p, BOWL_INTERFACE)?,
        OptionClass::CrunchyPrepare => h.open_interface(p, CRUNCHY_INTERFACE)?,
        OptionClass::CocktailShaker => h.open_interface(p, COCKTAIL_INTERFACE)?,
        OptionClass::CocktailFinisher => {
            let (product, required): (i32, &[(i32, i32)]) = match item.0 {
                UNF_CHOC_SAT => (CHOC_SATURDAY, &[(CHOCOLATE_DUST, 1), (POT_OF_CREAM, 1)]),
                UNF_DRUN_DRA => (9576, &[(PINEAPPLE_CHUNKS, 1), (POT_OF_CREAM, 1)]),
                _ => return Ok(true),
            };
            if !has_all(h, p, required)? {
                h.send_dialogue(p, &["You don't have the ingredients for this."])?;
                return Ok(true);
            }
            h.remove_all(p, required)?;
            h.remove(p, item.0, item.1)?;
            h.add(p, product, 1)?;
        }
        OptionClass::PourMixer => {
            let Some((product, required)) = poured(item.0) else {
                return Ok(true);
            };
            if !h.contains_item(p, COCKTAIL_GLASS, 1)? {
                h.send_dialogue(p, &["You need a glass to pour this into."])?;
                return Ok(true);
            }
            // No break: every garnish is checked.
            let mut all = true;
            for &(id, amount) in required {
                if !h.contains_item(p, id, amount)? {
                    all = false;
                }
            }
            if !all {
                h.send_dialogue(p, &["You don't have the garnishes for this."])?;
                return Ok(true);
            }
            h.remove_all(p, required)?;
            h.remove(p, item.0, item.1)?;
            h.remove(p, COCKTAIL_GLASS, 1)?;
            h.add(p, product, 1)?;
            h.add(p, COCKTAIL_SHAKER, 1)?;
            h.add_experience(p, COOKING, 50.0)?;
        }
        OptionClass::DeliveryBox => {
            let job = int_attr(h, p, JOB_ORDINAL, -1)?;
            if job == -1 {
                h.send_dialogue(p, &["You do not currently have a job."])?;
            } else {
                // `GnomeCookingJob.values()[jobId]`.
                let job = usize::try_from(job)
                    .ok()
                    .filter(|&j| j < JOBS.len())
                    .ok_or(Error::Index)?;
                // The default Item(0) is made before the read.
                let (needed, _) = item_attr(h, p, NEEDED_ITEM, Some((0, 1)))?.ok_or(Error::Null)?;
                let [a, b] = delivery_line(h, needed, job)?;
                h.send_dialogue(p, &[&a, &b])?;
            }
        }
        OptionClass::RewardToken => match option {
            "check" => {
                let charges = int_attr(h, p, REDEEMABLE_FOOD, 0)?;
                h.send_dialogue(p, &[&format!("You have {charges} redeemable charges.")])?;
            }
            "activate" => {
                h.open_dialogue(p, ACTIVATION_KEY)?;
            }
            _ => {}
        },
    }
    Ok(true)
}

/// `GCCompletionDialogue(job).handle(componentID, buttonID)`: the file's
/// stage after.
pub fn completion<H: Host + ?Sized>(h: &mut H, p: &H::P, job: usize, stage: i32) -> Result<i32> {
    if stage != 0 {
        return Ok(stage);
    }
    let (_, level, npc, _) = JOBS[job];
    let needed = item_attr(h, p, NEEDED_ITEM, None)?;
    let held = match needed {
        Some((id, amount)) => h.contains_item(p, id, amount)?,
        None => false,
    };
    if let (Some((id, amount)), true) = (needed, held) {
        h.send_dialogues(p, Speaker::Id(npc), Some(Expr::OldHappy), &["Thank you!"])?;
        h.remove(p, id, amount)?;
        let (tip, tip_amount) = h.roll_tip(level)?;
        h.add(p, tip, tip_amount)?;
        h.remove_attribute(p, JOB_ORDINAL)?;
        h.remove_attribute(p, NEEDED_ITEM)?;
        let mut points = int_attr(h, p, POINTS, 0)?;
        points = points.wrapping_add(3);
        if points == 12 {
            h.add(p, DELIVERY_TOKEN, 1)?;
            h.send_message(
                p,
                &colorize(
                    "%RYou have been granted a food delivery token. Use it to have food delivered.",
                ),
            )?;
        } else if points % 12 == 0 {
            let redeems = int_attr(h, p, REDEEMABLE_FOOD, 0)?;
            let value = if redeems != 10 { redeems + 1 } else { redeems };
            h.set_attribute(p, &format!("/save:{REDEEMABLE_FOOD}"), Attr::Int(value))?;
            h.send_message(
                p,
                &colorize("%RYou have been granted a single food delivery charge."),
            )?;
        }
        h.set_attribute(p, &format!("/save:{POINTS}"), Attr::Int(points))?;
    } else {
        h.send_dialogues(
            p,
            Speaker::Id(npc),
            Some(Expr::Angry),
            &["Where's my food?!"],
        )?;
    }
    Ok(END_DIALOGUE)
}

/// One open dialogue plugin: its class, `stage` and the fields of its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Talk {
    pub dialogue: Dialogue,
    pub stage: i32,
    pub tutorial_progress: i32,
    pub tutorial_complete: bool,
}

impl Talk {
    pub fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            stage: 0,
            tutorial_progress: -1,
            tutorial_complete: false,
        }
    }

    /// `npc(messages)`: AluftGianneSnr's and Jr's override (OLD_NORMAL),
    /// Blurberry's base (the first id; FRIENDLY for ids up to 8591). The
    /// plugins never set their `npc` field.
    fn npc<H: Host + ?Sized>(&self, h: &mut H, p: &H::P, lines: &[&str]) -> Result<()> {
        let id = self.dialogue.id();
        let expr = match self.dialogue {
            Dialogue::Snr | Dialogue::Jr => Expr::OldNormal,
            _ if id > 8591 => Expr::OldNormal,
            _ => Expr::Friendly,
        };
        h.send_dialogues(p, Speaker::Id(id), Some(expr), lines)
    }
    fn player<H: Host + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        h.send_dialogues(p, Speaker::Player, expr, lines)
    }
    fn end<H: Host + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<()> {
        h.close(p)
    }

    /// `open(args)`.
    pub fn open<H: Host + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<bool> {
        match self.dialogue {
            Dialogue::Activation => {
                h.send_options(p, "How many charges?", &["1", "5", "10"])?;
                self.stage = 0;
            }
            Dialogue::Snr => {
                self.tutorial_complete = bool_attr(h, p, TUT_FIN, false)?;
                self.tutorial_progress = int_attr(h, p, TUT_PROG, -1)?;
                if self.tutorial_complete {
                    self.npc(h, p, &["Hello, adventurer. How can I help you?"])?;
                    self.stage = 300;
                } else if self.tutorial_progress == -1 {
                    self.npc(h, p, &["Who are you and what do you want?"])?;
                    self.stage = 1000;
                } else if self.tutorial_progress == 0 {
                    self.npc(
                        h,
                        p,
                        &[
                            "Hello, adventurer. I heard from my son",
                            "that you'd like to do some work.",
                        ],
                    )?;
                    self.stage = 0;
                } else {
                    self.npc(h, p, &["Hello, adventurer. How goes the training?"])?;
                    self.stage = self.tutorial_progress;
                }
            }
            Dialogue::Jr => {
                self.tutorial_progress = int_attr(h, p, TUT_PROG, -1)?;
                if self.tutorial_progress == -1 {
                    self.player(h, p, None, &["Hey can I get a job here?"])?;
                    self.stage = 0;
                } else {
                    self.npc(h, p, &["Having fun?"])?;
                    self.stage = 1000;
                }
            }
            Dialogue::Blurberry => {
                self.tutorial_complete = bool_attr(h, p, TUT_FIN, false)?;
                self.tutorial_progress = int_attr(h, p, TUT_PROG, -1)?;
                if self.tutorial_progress == 18 {
                    self.npc(h, p, &["Yes, you, Aluft said you would be coming."])?;
                    self.stage = 0;
                } else if self.tutorial_complete {
                    self.npc(h, p, &["I do hope you're enjoying your work!"])?;
                    self.stage = 1000;
                } else {
                    self.npc(h, p, &["Hello, have you made that drink for me?"])?;
                    self.stage = self.tutorial_progress;
                }
            }
        }
        Ok(true)
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<H: Host + ?Sized>(&mut self, h: &mut H, p: &H::P, button: i32) -> Result<bool> {
        match self.dialogue {
            Dialogue::Activation => {
                if self.stage == 0 {
                    self.end(h, p)?;
                    match button {
                        1 => send_charges(h, p, 1)?,
                        2 => send_charges(h, p, 5)?,
                        3 => send_charges(h, p, 10)?,
                        _ => {}
                    }
                }
            }
            Dialogue::Snr => self.snr(h, p, button)?,
            Dialogue::Jr => match self.stage {
                0 => {
                    self.npc(
                        h,
                        p,
                        &["Sure, go talk to my dad. I'll put", "a good word in!"],
                    )?;
                    self.stage += 1;
                }
                1 => {
                    self.player(h, p, Some(Expr::Thinking), &["Th-thanks...?"])?;
                    self.stage += 1;
                }
                2 => {
                    self.end(h, p)?;
                    h.set_attribute(p, &format!("/save:{TUT_PROG}"), Attr::Int(0))?;
                }
                1000 => self.end(h, p)?,
                _ => {}
            },
            Dialogue::Blurberry => self.blurberry(h, p)?,
        }
        Ok(true)
    }

    fn snr<H: Host + ?Sized>(&mut self, h: &mut H, p: &H::P, button: i32) -> Result<()> {
        let save_progress = |h: &mut H, value: i32| {
            h.set_attribute(p, &format!("/save:{TUT_PROG}"), Attr::Int(value))
        };
        match self.stage {
            0 => {
                self.player(h, p, Some(Expr::Happy), &["Yes, how do I get started?"])?;
                self.stage += 1;
            }
            1 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Well first thing's first I need to teach",
                        "you how to cook!",
                    ],
                )?;
                self.stage += 1;
            }
            2 => {
                self.player(h, p, Some(Expr::Thinking), &["But I already-"])?;
                self.stage += 1;
            }
            3 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Stop whatever it is you're saying, no one knows",
                        "how to cook gnome food except gnomes!",
                    ],
                )?;
                self.stage += 1;
            }
            4 => {
                self.player(h, p, None, &["Alright, go on..."])?;
                self.stage += 1;
            }
            5 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Alright, first thing I want you to do is",
                        "make me a toad batta. Here's all the",
                        "ingredients, now get to work!",
                    ],
                )?;
                self.stage += 1;
            }
            6 => {
                self.end(h, p)?;
                let items = [
                    (BATTA_TIN, 1),
                    (GIANNE_DOUGH, 1),
                    (EQUA_LEAVES, 1),
                    (GNOME_SPICE, 1),
                    (CHEESE, 1),
                    (TOADS_LEGS, 1),
                ];
                if !h.has_space_for(p, &items)? {
                    h.send_dialogue(p, &["You don't have space for the items."])?;
                } else {
                    h.add_all(p, &items)?;
                    save_progress(h, 10)?;
                }
            }
            10 => {
                if h.contains_item(p, TOAD_BATTA, 1)? {
                    self.player(h, p, None, &["Very well! I have the batta right here!"])?;
                    self.stage = 11;
                } else {
                    self.player(h, p, None, &["Not well, I haven't got the batta yet."])?;
                    self.stage = 1000;
                }
            }
            11 => {
                self.npc(h, p, &["Very well, hand it over then!"])?;
                self.stage += 1;
            }
            12 => {
                h.remove(p, TOAD_BATTA, 1)?;
                save_progress(h, 13)?;
                h.send_dialogue(p, &["You hand over the toad batta."])?;
                self.stage += 1;
            }
            13 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Very nicely done. Now I would like you to make me",
                        "toad crunchies. Here's everything you need.",
                    ],
                )?;
                self.stage += 1;
            }
            14 => {
                self.end(h, p)?;
                let items = [
                    (CRUNCHY_TRAY, 1),
                    (EQUA_LEAVES, 1),
                    (GIANNE_DOUGH, 1),
                    (TOADS_LEGS, 2),
                ];
                if !h.has_space_for(p, &items)? {
                    h.send_dialogue(p, &["You don't have enough space for the items."])?;
                } else {
                    h.add_all(p, &items)?;
                    save_progress(h, 15)?;
                }
            }
            15 => {
                if h.contains_item(p, TOAD_CRUNCHIES, 1)? {
                    self.player(h, p, None, &["Very well! I have the crunchies right here!"])?;
                    self.stage = 16;
                } else {
                    self.player(h, p, None, &["Not well, I haven't got the crunchies yet."])?;
                    self.stage = 1000;
                }
            }
            16 => {
                self.npc(h, p, &["Very well, hand it over then!"])?;
                self.stage += 1;
            }
            17 => {
                h.remove(p, TOAD_CRUNCHIES, 1)?;
                save_progress(h, 18)?;
                h.send_dialogue(p, &["You hand over the toad crunchies."])?;
                self.stage += 1;
            }
            18 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Very nice indeed. Now I'd like you to go see my friend",
                        "Blurberry at the bar.",
                    ],
                )?;
                self.stage = 1000;
            }
            300 => {
                h.send_options(
                    p,
                    "Select an Option",
                    &[
                        "I'd like to take on a hard job.",
                        "I'd like an easy job please.",
                    ],
                )?;
                self.stage += 1;
            }
            301 => {
                self.end(h, p)?;
                match button {
                    1 => get_job(h, p, Level::Hard)?,
                    2 => get_job(h, p, Level::Easy)?,
                    _ => {}
                }
            }
            1000 => self.end(h, p)?,
            _ => {
                self.player(h, p, None, &["Uhhhh, good."])?;
                self.stage = 1000;
            }
        }
        Ok(())
    }

    fn blurberry<H: Host + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<()> {
        match self.stage {
            0 => {
                self.player(h, p, None, &["Yes! What is it I need to do?"])?;
                self.stage += 1;
            }
            1 => {
                self.npc(
                    h,
                    p,
                    &["Well, I'd like to show you how to make", "a drink."],
                )?;
                self.stage += 1;
            }
            2 => {
                self.player(h, p, None, &["Woah, sounds like fun!"])?;
                self.stage += 1;
            }
            3 => {
                self.npc(h, p, &["Alright, then, let's get to it!"])?;
                self.stage += 1;
            }
            4 => {
                self.npc(
                    h,
                    p,
                    &["I want you to make me a fruit blast. Simple drink!"],
                )?;
                self.stage += 1;
            }
            5 => {
                self.npc(h, p, &["Here's everything you need."])?;
                self.stage += 1;
            }
            6 => {
                self.end(h, p)?;
                let items = [
                    (KNIFE, 1),
                    (COCKTAIL_SHAKER, 1),
                    (COCKTAIL_GLASS, 1),
                    (PINEAPPLE, 1),
                    (LEMON, 2),
                    (ORANGE, 1),
                ];
                if h.has_space_for(p, &items)? {
                    h.add_all(p, &items)?;
                    h.set_attribute(p, &format!("/save:{TUT_PROG}"), Attr::Int(20))?;
                } else {
                    h.send_dialogue(p, &["You don't have enough room for the items."])?;
                }
            }
            20 => {
                if h.contains_item(p, FRUIT_BLAST, 1)? {
                    self.player(h, p, None, &["Yes, yes I have! Here you go."])?;
                    self.stage += 1;
                } else {
                    self.player(h, p, None, &["No I have not."])?;
                    self.stage = 1000;
                }
            }
            21 => {
                h.send_dialogue(p, &["You hand over the fruit blast."])?;
                h.remove(p, FRUIT_BLAST, 1)?;
                h.set_attribute(p, &format!("/save:{TUT_PROG}"), Attr::Int(22))?;
                self.stage += 1;
            }
            22 => {
                self.npc(h, p, &["Excellent, I think you're ready to go on the job!"])?;
                self.stage += 1;
            }
            23 => {
                self.npc(h, p, &["Go back and speak with Aluft now."])?;
                h.set_attribute(p, &format!("/save:{TUT_FIN}"), Attr::Bool(true))?;
                self.stage = 1000;
            }
            1000 => self.end(h, p)?,
            _ => {}
        }
        Ok(())
    }
}

/// AluftGianneSnrDialogue's `getJob(level)`.
pub fn get_job<H: Host + ?Sized>(h: &mut H, p: &H::P, level: Level) -> Result<()> {
    if !h.contains_item(p, ALUFT_ALOFT_BOX, 1)? && !h.bank_contains_item(p, ALUFT_ALOFT_BOX, 1)? {
        h.add(p, ALUFT_ALOFT_BOX, 1)?;
    }
    if int_attr(h, p, JOB_ORDINAL, -1)? != -1 {
        h.send_dialogue(p, &["You already have a job."])?;
        return Ok(());
    }
    // GlobalScope.launch { .. }: a failure is the coroutine's, not the
    // caller's.
    h.launch()?;
    if let Err(e) = job_block(h, p, level) {
        h.launch_failed(&e)?;
    }
    Ok(())
}

fn job_block<H: Host + ?Sized>(h: &mut H, p: &H::P, level: Level) -> Result<()> {
    let random_job = |h: &mut H| -> Result<usize> {
        let i = h.kotlin_random(JOBS.len() as i32)?;
        usize::try_from(i)
            .ok()
            .filter(|&i| i < JOBS.len())
            .ok_or(Error::Index)
    };
    let mut job = random_job(h)?;
    while JOBS[job].1 != level {
        job = random_job(h)?;
    }
    let i = h.kotlin_random(JOB_ITEMS.len() as i32)?;
    let item = *usize::try_from(i)
        .ok()
        .and_then(|i| JOB_ITEMS.get(i))
        .ok_or(Error::Index)?;
    h.set_attribute(p, JOB_ORDINAL, Attr::Int(job as i32))?;
    h.set_attribute(p, NEEDED_ITEM, Attr::Item(item, 1))?;
    let [a, b] = delivery_line(h, item, job)?;
    h.send_dialogue(p, &[&a, &b])?;
    let minutes: i64 = if level == Level::Hard { 11 } else { 6 };
    let end_time = h.now()?.wrapping_add(minutes * 60000);
    h.submit(Pulse::new(
        1,
        PulseKind::Job {
            p: p.clone(),
            end_time,
            timer_msg_sent: false,
        },
    ))
}

/// RewardTokenActivationDialogue's `sendCharges(amount, player)`.
pub fn send_charges<H: Host + ?Sized>(h: &mut H, p: &H::P, amount: i32) -> Result<()> {
    let charges = int_attr(h, p, REDEEMABLE_FOOD, 0)?;
    if charges < amount {
        h.send_dialogue(p, &["You don't have that many charges."])?;
        return Ok(());
    }
    if h.free_slots(p)? < amount {
        h.send_dialogue(p, &["You don't have enough space in your inventory."])?;
        return Ok(());
    }
    let mut items = Vec::new();
    for _ in 0..amount {
        let i = h.kotlin_random(DELIVERY_ITEMS.len() as i32)?;
        let item = *usize::try_from(i)
            .ok()
            .and_then(|i| DELIVERY_ITEMS.get(i))
            .ok_or(Error::Index)?;
        items.push(item);
    }
    h.send_dialogue(
        p,
        &[&format!(
            "You put in for delivery of {amount} items. Wait a bit..."
        )],
    )?;
    // Pulse(RandomFunction.random(15, 30)).
    let delay = 15 + h.next_int(15)?;
    h.submit(Pulse::new(
        delay,
        PulseKind::Delivery {
            p: p.clone(),
            items,
        },
    ))?;
    h.set_attribute(
        p,
        &format!("/save:{REDEEMABLE_FOOD}"),
        Attr::Int(charges - amount),
    )
}
