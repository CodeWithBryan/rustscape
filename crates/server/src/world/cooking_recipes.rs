//! The rest of `content.global.skill.cooking` beside CookingRewrite
//! (docs/cooking-recipes.md): the item-on-item listeners (CakeListener,
//! CoconutListener, DoughMakingListener with its DoughMakeDialogue,
//! NettleTeaListener, SaucyKebabListener, SkeweredFoodListener,
//! TeaInteraction, WatermelonSliceListener, WineFermentListener with
//! `fermenting.WineFermentingPulse`), the `recipe` package (`standardMix`,
//! its SkillDialogueHandler and `MixScript`, and the twelve lambdas of the
//! ten classes that call it), ChocolateBarCutter, MakeStewPlugin and the `dairy` package
//! (DairyChurnOptionPlugin, DairyChurnDialogue, DairyChurnPulse,
//! DairyProduct).
//!
//! Differential corpus: `fixtures/cooking-recipes` (oracle/cooking-recipes),
//! replayed by `tests/cooking_recipes.rs` over these functions with the
//! oracle's declared state. Every call the original makes outside these
//! classes is a [`Host`] method; the player is the host's.
use rs09_game_core::java_lower::lowercase_root;

/// `Skills.COOKING`.
pub const COOKING: i32 = 7;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An IndexOutOfBoundsException (an array index too).
    Index,
    /// An ArithmeticException (an integer division by zero).
    Arithmetic,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// An item node as a lambda sees it: its id, amount and slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: i32,
    pub amount: i32,
    pub slot: i32,
}
impl Item {
    /// `Item(id)`: one, in no slot.
    pub const fn new(id: i32) -> Self {
        Self {
            id,
            amount: 1,
            slot: -1,
        }
    }
    pub const fn of(id: i32, amount: i32) -> Self {
        Self {
            id,
            amount,
            slot: -1,
        }
    }
}

/// The container a Java call names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    Inventory,
    Bank,
}
impl Holder {
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "inventory",
            Self::Bank => "bank",
        }
    }
}

/// An argument of `DialogueInterpreter.open(key, args...)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Int(i32),
    Text(String),
}

pub mod items {
    pub const BUCKET: i32 = 1925;
    pub const BUCKET_OF_MILK: i32 = 1927;
    pub const BUCKET_OF_WATER: i32 = 1929;
    pub const EMPTY_POT: i32 = 1931;
    pub const POT_OF_FLOUR: i32 = 1933;
    pub const JUG: i32 = 1935;
    pub const JUG_OF_WATER: i32 = 1937;
    pub const BOWL_OF_WATER: i32 = 1921;
    pub const BOWL: i32 = 1923;
    pub const EGG: i32 = 1944;
    pub const CAKE_TIN: i32 = 1887;
    pub const UNCOOKED_CAKE: i32 = 1889;
    pub const CAKE: i32 = 1891;
    pub const CHOCOLATE_CAKE: i32 = 1897;
    pub const COCONUT: i32 = 5974;
    pub const CRUSHED_COCONUT: i32 = 5976;
    pub const HAMMER: i32 = 2347;
    pub const VIAL: i32 = 229;
    pub const COCONUT_SHELL: i32 = 5978;
    pub const COCONUT_MILK: i32 = 5935;
    pub const BREAD_DOUGH: i32 = 2307;
    pub const PASTRY_DOUGH: i32 = 1953;
    pub const PIZZA_BASE: i32 = 2283;
    pub const PITTA_DOUGH: i32 = 1863;
    pub const EMPTY_CUP: i32 = 1980;
    pub const NETTLE_TEA: i32 = 4239;
    pub const NETTLE_TEA_MILKY: i32 = 4240;
    pub const CUP_OF_TEA: i32 = 4242;
    pub const RED_HOT_SAUCE: i32 = 4610;
    pub const SUPER_KEBAB: i32 = 4608;
    pub const IRON_SPIT: i32 = 7225;
    pub const RAW_CHOMPY: i32 = 2876;
    pub const RAW_RABBIT: i32 = 3226;
    pub const RAW_BIRD_MEAT: i32 = 9978;
    pub const RAW_BEAST_MEAT: i32 = 9986;
    pub const BOWL_OF_HOT_WATER: i32 = 4456;
    pub const NETTLES: i32 = 4241;
    pub const NETTLE_WATER: i32 = 4237;
    pub const PORCELAIN_CUP: i32 = 4244;
    pub const TEA_LEAVES: i32 = 7738;
    pub const HOT_KETTLE: i32 = 7691;
    pub const KETTLE: i32 = 7688;
    pub const EMPTY_BUILDERS_CUP: i32 = 7728;
    pub const WATERMELON: i32 = 5982;
    pub const WATERMELON_SLICE: i32 = 5984;
    pub const KNIFE: i32 = 946;
    pub const GRAPES: i32 = 1987;
    pub const UNFERMENTED_WINE: i32 = 1995;
    pub const JUG_OF_BAD_WINE: i32 = 1991;
    pub const JUG_OF_WINE: i32 = 1993;
    pub const CHOCOLATE_BAR: i32 = 1973;
    pub const CHOCOLATE_DUST: i32 = 1975;
    pub const CHOCOLATEY_MILK: i32 = 1977;
    pub const SNAPE_GRASS: i32 = 231;
    pub const HANGOVER_CURE: i32 = 1504;
    pub const UNCOOKED_STEW: i32 = 2001;
    pub const UNCOOKED_CURRY: i32 = 2009;
    pub const CURRY_LEAF: i32 = 5970;
    pub const SPICE: i32 = 2007;
    pub const RAW_OOMLIE: i32 = 2337;
    pub const PALM_LEAF: i32 = 2339;
    pub const WRAPPED_OOMLIE: i32 = 2341;
    pub const PIE_DISH: i32 = 2313;
    pub const PIE_SHELL: i32 = 2315;
    pub const BAKED_POTATO: i32 = 6701;
    pub const PAT_OF_BUTTER: i32 = 6697;
    pub const POTATO_WITH_BUTTER: i32 = 6703;
    pub const POT_OF_CREAM: i32 = 2130;
    pub const CHEESE: i32 = 1985;
    pub const COOKED_MEAT: i32 = 2142;
    pub const COMPOST: i32 = 6032;
    pub const FRIED_MUSHROOMS: i32 = 7082;
}
use items::*;

/// Every call the original makes outside these classes. The player is the
/// host's. The recorded names in brackets are the corpus's.
pub trait Host {
    /// `player.skills.getLevel(skill)` (ContentAPI `getDynLevel` and
    /// `hasLevelDyn`, DairyChurnPulse) ["level"].
    fn level(&mut self, skill: i32) -> Result<i32>;
    /// The item definition's name (ContentAPI `getItemName`,
    /// `Item.getName`); not recorded.
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
    /// ContentAPI `sendMessage` ["message"].
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage` ["packetMessage"].
    fn packet_message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendDialogue` ["dialogue"].
    fn send_dialogue(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendItemDialogue` of an id ["itemDialogue"].
    fn send_item_dialogue(&mut self, item: i32, text: &str) -> Result<()>;
    /// `Container.contains(id, amount)` and `containsItem` (ContentAPI
    /// `inInventory`) ["contains"].
    fn contains(&mut self, holder: Holder, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.getAmount(id)` (ContentAPI `amountInInventory`)
    /// ["getAmount"].
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `removeItem(player, item)` from the inventory
    /// ["removeItem"].
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItem(player, id, amount)` ["addItem"].
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItemOrDrop` ["addItemOrDrop"].
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `freeSlots` ["freeSlots"].
    fn free_slots(&mut self) -> Result<i32>;
    /// ContentAPI `rewardXP` ["rewardXP"].
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// `Skills.addExperience(skill, xp, playerMod)` ["addExperience"].
    fn add_experience(&mut self, skill: i32, xp: f64, player_mod: bool) -> Result<()>;
    /// ContentAPI `replaceSlot(player, slot, Item(id), current)`
    /// ["replaceSlot"].
    fn replace_slot(&mut self, slot: i32, id: i32, current: Item) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, default)` of a Boolean
    /// ["getAttribute"].
    fn attribute(&mut self, key: &str, default: bool) -> Result<bool>;
    /// ContentAPI `setAttribute(player, key, value)` of an Int
    /// ["setAttribute"].
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()>;
    /// `TutorialStage.load(player, stage)` ["tutorialStage"].
    fn tutorial_stage(&mut self, stage: i32) -> Result<()>;
    /// `inventory.remove(Item(id))` ["invRemove"].
    fn inventory_remove(&mut self, id: i32) -> Result<bool>;
    /// `inventory.add(Item(id))` ["invAdd"].
    fn inventory_add(&mut self, id: i32) -> Result<bool>;
    /// `Container.getSlot(Item(id))` ["getSlot"].
    fn slot(&mut self, holder: Holder, id: i32) -> Result<i32>;
    /// `Container.replace(Item(id), slot)` ["replace"].
    fn replace(&mut self, holder: Holder, id: i32, slot: i32) -> Result<()>;
    /// `GroundItemManager.create(Item(id), player)` ["groundCreate"].
    fn ground_create(&mut self, id: i32) -> Result<()>;
    /// `player.animate(Animation(id))` or, with `high`,
    /// `Animation(id, Priority.HIGH)` ["animate"].
    fn animate(&mut self, id: i32, high: bool) -> Result<()>;
    /// `RandomFunction.RANDOM.nextInt(bound)` ["random"].
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `player.dispatch(ResourceProducedEvent(item, amount, source,
    /// original))`, the source an item's id or the player (`None`)
    /// ["resourceProduced"].
    fn resource_produced(
        &mut self,
        item: i32,
        amount: i32,
        source: Option<i32>,
        original: i32,
    ) -> Result<()>;
    /// `player.dialogueInterpreter.close()` ["closeDialogue"].
    fn close_dialogue(&mut self) -> Result<()>;
    /// `player.dialogueInterpreter.open(file)`: the interpreter makes the
    /// EmptyPlugin, which hands the file `handle(0, -1)` ["openFile"].
    fn open_dough(&mut self, dialogue: DoughDialogue) -> Result<()>;
    /// The file's `interpreter.sendOptions(title, options...)`
    /// ["options"].
    fn options(&mut self, title: &str, options: &[String]) -> Result<()>;
    /// `DialogueFile.end()` ["end"].
    fn end(&mut self) -> Result<()>;
    /// `player.pulseManager.run(pulse)`: the manager calls `start()`
    /// ["run"].
    fn run_pulse(&mut self, pulse: Pulse) -> Result<()>;
    /// `GameWorld.Pulser.submit(pulse)` ["submit"].
    fn submit(&mut self, pulse: WinePulse) -> Result<()>;
    /// `SkillDialogueHandler(player, ONE_OPTION, product).open()`
    /// ["open"].
    fn open_mix(&mut self, mix: Mix) -> Result<()>;
    /// `queueScript(player, delay)` of a MixScript ["queue"].
    fn queue_mix(&mut self, delay: i32, mix: Mix, sets: i32) -> Result<()>;
    /// ContentAPI `delayScript` ["delayScript"].
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// ContentAPI `stopExecuting` ["stopExecuting"].
    fn stop_executing(&mut self) -> Result<bool>;
    /// `player.getDialogueInterpreter().open(key, args...)` ["openKey"].
    fn open_key(&mut self, key: i32, args: &[Arg]) -> Result<bool>;
    /// `interfaceManager.openChatbox(Component(id))` ["openChatbox"].
    fn open_chatbox(&mut self, interface: i32) -> Result<()>;
    /// `interfaceManager.closeChatbox()` ["closeChatbox"].
    fn close_chatbox(&mut self) -> Result<()>;
}

/// `RandomFunction.random(maxValue)`.
pub fn random<H: Host + ?Sized>(h: &mut H, max: i32) -> Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    h.next_int(max)
}
/// `RandomFunction.random(a, b)`.
pub fn random_between<H: Host + ?Sized>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    Ok(a.min(b) + if n == 0 { 0 } else { random(h, n)? })
}
/// `hasLevelDyn(player, skill, level)`.
fn has_level_dyn<H: Host + ?Sized>(h: &mut H, level: i32) -> Result<bool> {
    Ok(h.level(COOKING)? >= level)
}
/// `StringUtils.isPlusN(word)` (an empty word's `charAt(0)` throws).
pub fn is_plus_n(word: Option<&str>) -> Result<bool> {
    let Some(word) = word else { return Ok(false) };
    let s: Vec<u16> = lowercase_root(word).encode_utf16().collect();
    let first = *s.first().ok_or(Error::Index)?;
    let c = char::from_u32(u32::from(first));
    Ok(matches!(c, Some('a' | 'e' | 'i' | 'o' | 'u'))
        || (c == Some('h') && s.len() > 1 && s[1] != u16::from(b'e')))
}

// ---------------------------------------------------------------------
// The InteractionListener registrations.

/// One `onUseWith(IntType.ITEM, ...)` lambda of the item-on-item classes,
/// in the class scan's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Listener {
    Cake,
    CoconutCrush,
    CoconutMilk,
    Dough,
    NettleTea,
    Kebab,
    Skewer,
    TeaMilk,
    TeaCup,
    NettleWater,
    TeaPorcelain,
    TeaLeaves,
    TeaKettle,
    BuildersTea,
    Watermelon,
    Wine,
    ChocolateCake,
    Curry,
    ChocolateMilk,
    HangoverCure,
    Oomlie,
    Pie,
    PieShell,
    Pizza,
    ButterPotato,
    PotatoTopping,
    Stew,
    Topping,
}
impl Listener {
    pub const ALL: [Self; 28] = [
        Self::Cake,
        Self::CoconutCrush,
        Self::CoconutMilk,
        Self::Dough,
        Self::NettleTea,
        Self::Kebab,
        Self::Skewer,
        Self::TeaMilk,
        Self::TeaCup,
        Self::NettleWater,
        Self::TeaPorcelain,
        Self::TeaLeaves,
        Self::TeaKettle,
        Self::BuildersTea,
        Self::Watermelon,
        Self::Wine,
        Self::ChocolateCake,
        Self::Curry,
        Self::ChocolateMilk,
        Self::HangoverCure,
        Self::Oomlie,
        Self::Pie,
        Self::PieShell,
        Self::Pizza,
        Self::ButterPotato,
        Self::PotatoTopping,
        Self::Stew,
        Self::Topping,
    ];
    /// The listener's class (`scan.contentInterfaces`).
    pub fn class(self) -> &'static str {
        use Listener::*;
        match self {
            Cake => "content.global.skill.cooking.CakeListener",
            CoconutCrush | CoconutMilk => "content.global.skill.cooking.CoconutListener",
            Dough => "content.global.skill.cooking.DoughMakingListener",
            NettleTea => "content.global.skill.cooking.NettleTeaListener",
            Kebab => "content.global.skill.cooking.SaucyKebabListener",
            Skewer => "content.global.skill.cooking.SkeweredFoodListener",
            TeaMilk | TeaCup | NettleWater | TeaPorcelain | TeaLeaves | TeaKettle | BuildersTea => {
                "content.global.skill.cooking.TeaInteraction"
            }
            Watermelon => "content.global.skill.cooking.WatermelonSliceListener",
            Wine => "content.global.skill.cooking.WineFermentListener",
            ChocolateCake => "content.global.skill.cooking.recipe.ChocolateCakeListener",
            Curry => "content.global.skill.cooking.recipe.CurryListener",
            ChocolateMilk | HangoverCure => "content.global.skill.cooking.recipe.HangoverRecipe",
            Oomlie => "content.global.skill.cooking.recipe.OomlieWrapListener",
            Pie => "content.global.skill.cooking.recipe.PieListener",
            PieShell => "content.global.skill.cooking.recipe.PieShellListener",
            Pizza => "content.global.skill.cooking.recipe.PizzaListener",
            ButterPotato | PotatoTopping => "content.global.skill.cooking.recipe.PotatoListener",
            Stew => "content.global.skill.cooking.recipe.StewListener",
            Topping => "content.global.skill.cooking.recipe.ToppingListener",
        }
    }
    /// The lambda's place in its class (`$defineListeners$<n>`).
    fn place(self) -> usize {
        use Listener::*;
        match self {
            CoconutMilk | TeaCup | HangoverCure | PotatoTopping => 1,
            NettleWater => 2,
            TeaPorcelain => 3,
            TeaLeaves => 4,
            TeaKettle => 5,
            BuildersTea => 6,
            _ => 0,
        }
    }
    /// The lambda's class name.
    pub fn lambda(self) -> String {
        let n = self.place() + 1;
        format!("{}$defineListeners${n}", self.class())
    }
    /// Whether the registration is `onUseWith(type, used: Int, ...)`, which
    /// InteractionListeners validates (a key in use throws), not the
    /// `IntArray` overload, which overwrites.
    pub fn validated(self) -> bool {
        use Listener::*;
        matches!(
            self,
            CoconutCrush
                | CoconutMilk
                | NettleTea
                | NettleWater
                | Watermelon
                | Wine
                | ChocolateCake
                | Curry
                | ChocolateMilk
                | HangoverCure
                | Oomlie
                | PieShell
                | ButterPotato
        )
    }
    /// The `used` ids, as the registration passes them.
    pub fn used(self) -> Vec<i32> {
        use Listener::*;
        match self {
            Cake => vec![EGG, BUCKET_OF_MILK, POT_OF_FLOUR],
            CoconutCrush => vec![COCONUT],
            CoconutMilk => vec![CRUSHED_COCONUT],
            // `hashMapOf(...).keys.toIntArray()`: HashMap order.
            Dough => DOUGH_WATER.iter().map(|(full, _)| *full).collect(),
            NettleTea => vec![EMPTY_CUP],
            Kebab => vec![1971, 1883, 1885],
            // `hashMapOf(...).keys.toIntArray()`: HashMap order.
            Skewer => SKEWERS.iter().map(|(raw, _)| *raw).collect(),
            TeaMilk => TEA_MILK.iter().map(|(tea, _)| *tea).collect(),
            TeaCup => TEA_CUP.iter().map(|(tea, _)| *tea).collect(),
            NettleWater => vec![BOWL_OF_WATER],
            TeaPorcelain => TEA_PORCELAIN.iter().map(|(tea, _)| *tea).collect(),
            TeaLeaves => EMPTY_TEAPOTS.to_vec(),
            TeaKettle => LEAF_TEAPOTS.to_vec(),
            BuildersTea => FILLED_TEAPOTS.to_vec(),
            Watermelon => vec![WATERMELON],
            Wine => vec![GRAPES],
            ChocolateCake => vec![CAKE],
            Curry => vec![UNCOOKED_STEW],
            ChocolateMilk => vec![CHOCOLATE_DUST],
            HangoverCure => vec![SNAPE_GRASS],
            Oomlie => vec![RAW_OOMLIE],
            Pie => PIES.iter().map(|p| p.base).collect(),
            PieShell => vec![PIE_DISH],
            Pizza => PIZZAS.iter().map(|p| p.base).collect(),
            ButterPotato => vec![BAKED_POTATO],
            PotatoTopping => POTATOES.iter().map(|p| p.added).collect(),
            Stew => STEWS.iter().map(|p| p.base).collect(),
            Topping => TOPPINGS.iter().map(|p| p.base).collect(),
        }
    }
    /// The `with` ids.
    pub fn with(self) -> Vec<i32> {
        use Listener::*;
        match self {
            Cake => vec![CAKE_TIN],
            CoconutCrush => vec![HAMMER],
            CoconutMilk => vec![VIAL],
            Dough => vec![POT_OF_FLOUR],
            NettleTea => vec![NETTLE_TEA],
            Kebab => vec![RED_HOT_SAUCE],
            Skewer => vec![IRON_SPIT],
            TeaMilk => vec![BUCKET_OF_MILK],
            TeaCup => vec![EMPTY_CUP],
            NettleWater => vec![NETTLES],
            TeaPorcelain => vec![PORCELAIN_CUP],
            TeaLeaves => vec![TEA_LEAVES],
            TeaKettle => vec![HOT_KETTLE],
            BuildersTea => BUILDERS_CUPS.to_vec(),
            Watermelon => vec![KNIFE],
            Wine => vec![JUG_OF_WATER],
            ChocolateCake => vec![CHOCOLATE_BAR, CHOCOLATE_DUST],
            Curry => vec![CURRY_LEAF, SPICE],
            ChocolateMilk => vec![BUCKET_OF_MILK],
            HangoverCure => vec![CHOCOLATEY_MILK],
            Oomlie => vec![PALM_LEAF],
            Pie => PIES.iter().map(|p| p.added).collect(),
            PieShell => vec![PASTRY_DOUGH],
            Pizza => PIZZAS.iter().map(|p| p.added).collect(),
            ButterPotato => vec![PAT_OF_BUTTER],
            PotatoTopping => vec![POTATO_WITH_BUTTER],
            Stew => STEWS.iter().map(|p| p.added).collect(),
            Topping => TOPPINGS.iter().map(|p| p.added).collect(),
        }
    }
}

/// DoughMakingListener's `FULL_WATER_CONTAINERS_TO_EMPTY_CONTAINERS`, in
/// its HashMap's iteration order (`hashMapOf` of three: a table of 8, all
/// three keys in bucket 1, in insertion order).
pub const DOUGH_WATER: [(i32, i32); 3] = [
    (BUCKET_OF_WATER, BUCKET),
    (BOWL_OF_WATER, BOWL),
    (JUG_OF_WATER, JUG),
];
/// SkeweredFoodListener's `skewerMap` in its HashMap's order (a table of
/// 8: 3226, 9978 and 9986 in bucket 2, 2876 in bucket 4).
pub const SKEWERS: [(i32, i32); 4] = [
    (RAW_RABBIT, 7224),
    (RAW_BIRD_MEAT, 9984),
    (RAW_BEAST_MEAT, 9992),
    (RAW_CHOMPY, 7230),
];
/// TeaInteraction's `teaMilkMap` (a LinkedHashMap: declaration order).
pub const TEA_MILK: [(i32, i32); 6] = [
    (NETTLE_TEA, NETTLE_TEA_MILKY),
    (CUP_OF_TEA, 4243),
    (4245, 4246),
    (7730, 7731),
    (7733, 7734),
    (7736, 7737),
];
/// `teaCupMap`.
pub const TEA_CUP: [(i32, i32); 3] = [
    (NETTLE_TEA, CUP_OF_TEA),
    (NETTLE_TEA_MILKY, 4243),
    (BOWL_OF_HOT_WATER, 4460),
];
/// `teaCupPorcelainMap`.
pub const TEA_PORCELAIN: [(i32, i32); 2] = [(NETTLE_TEA, 4245), (NETTLE_TEA_MILKY, 4246)];
/// `emptyTeaPot`.
pub const EMPTY_TEAPOTS: [i32; 3] = [7702, 7714, 7726];
/// `leafTeaPot`.
pub const LEAF_TEAPOTS: [i32; 3] = [7700, 7712, 7724];
/// `filledTeaPot`.
pub const FILLED_TEAPOTS: [i32; 12] = [
    7692, 7694, 7696, 7698, 7704, 7706, 7708, 7710, 7716, 7718, 7720, 7722,
];
/// `emptyBuilderCup`.
pub const BUILDERS_CUPS: [i32; 3] = [EMPTY_BUILDERS_CUP, 7732, 7735];

fn lookup(map: &[(i32, i32)], key: i32) -> Option<i32> {
    map.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// A recipe enum's row (PieProduct, PizzaProduct, StewProduct,
/// ToppingProduct, PotatoProduct).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Recipe {
    pub name: &'static str,
    pub base: i32,
    pub added: i32,
    pub product: i32,
    pub level: i32,
    pub experience: f64,
    pub message: &'static str,
    /// ToppingProduct's `cut_name`.
    pub cut: &'static str,
}
const fn r(
    name: &'static str,
    base: i32,
    added: i32,
    product: i32,
    level: i32,
    experience: f64,
    message: &'static str,
) -> Recipe {
    Recipe {
        name,
        base,
        added,
        product,
        level,
        experience,
        message,
        cut: "",
    }
}
#[allow(clippy::too_many_arguments)]
const fn t(
    name: &'static str,
    base: i32,
    added: i32,
    product: i32,
    level: i32,
    experience: f64,
    message: &'static str,
    cut: &'static str,
) -> Recipe {
    Recipe {
        name,
        base,
        added,
        product,
        level,
        experience,
        message,
        cut,
    }
}
/// `PieListener.PieProduct` (`ingredientMessage` as `message`; no
/// experience).
pub const PIES: [Recipe; 21] = [
    r("REDBERRY_PIE", 1951, 2315, 2321, 10, 0.0, "redberries"),
    r("MEAT_PIE", 2142, 2315, 2319, 20, 0.0, "meat"),
    r("MUD_PIE_1", 6032, 2315, 7164, 29, 0.0, "compost"),
    r("MUD_PIE_2", 7164, 1929, 7166, 29, 0.0, "water"),
    r("MUD_PIE_3", 7166, 434, 7168, 29, 0.0, "clay"),
    r("APPLE_PIE", 1955, 2315, 2317, 30, 0.0, "cooking apple"),
    r("GARDEN_PIE_1", 1982, 2315, 7172, 34, 0.0, "tomato"),
    r("GARDEN_PIE_2", 7172, 1957, 7174, 34, 0.0, "onion"),
    r("GARDEN_PIE_3", 7174, 1965, 7176, 34, 0.0, "cabbage"),
    r("FISH_PIE_1", 333, 2315, 7182, 47, 0.0, "trout"),
    r("FISH_PIE_2", 7182, 339, 7184, 47, 0.0, "cod"),
    r("FISH_PIE_3", 7184, 1942, 7186, 47, 0.0, "potato"),
    r("ADMIRAL_PIE_1", 329, 2315, 7192, 70, 0.0, "salmon"),
    r("ADMIRAL_PIE_2", 7192, 361, 7194, 70, 0.0, "tuna"),
    r("ADMIRAL_PIE_3", 7194, 1942, 7196, 70, 0.0, "potato"),
    r("WILD_PIE_1", 2136, 2315, 7202, 85, 0.0, "raw bear meat"),
    r("WILD_PIE_2", 7202, 2876, 7204, 85, 0.0, "raw chompy"),
    r("WILD_PIE_3", 7204, 3226, 7206, 85, 0.0, "raw rabbit"),
    r("SUMMER_PIE_1", 5504, 2315, 7212, 95, 0.0, "strawberry"),
    r("SUMMER_PIE_2", 7212, 5982, 7214, 95, 0.0, "watermelon"),
    r("SUMMER_PIE_3", 7214, 1955, 7216, 95, 0.0, "apple"),
];
/// `PizzaListener.PizzaProduct`.
pub const PIZZAS: [Recipe; 7] = [
    r("PIZZA_1", 1982, 2283, 2285, 35, 0.0, "tomato"),
    r("PIZZA_2", 1985, 2285, 2287, 35, 0.0, "cheese"),
    r("MEAT_PIZZA_1", 2142, 2289, 2293, 45, 26.0, "meat"),
    r("MEAT_PIZZA_2", 2140, 2289, 2293, 45, 26.0, "cooked chicken"),
    r("ANCHOVY_PIZZA", 319, 2289, 2297, 55, 39.0, "anchovies"),
    r("PINEAPPLE_PIZZA_1", 2116, 2289, 2301, 65, 52.0, "pineapple"),
    r("PINEAPPLE_PIZZA_2", 2118, 2289, 2301, 65, 52.0, "pineapple"),
];
/// `StewListener.StewProduct`.
pub const STEWS: [Recipe; 4] = [
    r("STEW_1", 1942, 1921, 1997, 25, 0.0, "potato"),
    r("STEW_2", 1997, 2142, 2001, 25, 0.0, "meat"),
    r("STEW_3", 2142, 1921, 1999, 25, 0.0, "meat"),
    r("STEW_4", 1999, 1942, 2001, 25, 0.0, "potato"),
];
/// `ToppingListener.ToppingProduct`.
pub const TOPPINGS: [Recipe; 12] = [
    t(
        "UNCOOKED_EGG",
        1944,
        1923,
        7076,
        1,
        0.0,
        "You carefully break the egg into the bowl.",
        "",
    ),
    t(
        "BOWL_OF_SWEETCORN",
        5988,
        1923,
        7088,
        1,
        0.0,
        "You put the cooked sweetcorn into the bowl.",
        "",
    ),
    t(
        "SLICED_MUSHROOM",
        6004,
        1923,
        7080,
        1,
        0.0,
        "You chop the mushrooms into the bowl.",
        "mushrooms",
    ),
    t(
        "CHOPPED_TUNA",
        361,
        1923,
        7086,
        1,
        0.0,
        "You chop the tuna into the bowl.",
        "tuna",
    ),
    t(
        "CHOPPED_ONION",
        1957,
        1923,
        1871,
        1,
        0.0,
        "You chop the onion into the bowl.",
        "onion",
    ),
    t(
        "CHOPPED_GARLIC",
        1550,
        1923,
        7074,
        1,
        0.0,
        "You chop the garlic into the bowl.",
        "garlic",
    ),
    t(
        "SPICY_SAUCE",
        7074,
        2169,
        7072,
        9,
        25.0,
        "You mix the ingredients to make the topping.",
        "",
    ),
    t(
        "CHILLI_CON_CARNE",
        7072,
        2142,
        7062,
        9,
        0.0,
        "You mix the ingredients to make the topping.",
        "meat",
    ),
    t(
        "EGG_AND_TOMATO",
        1982,
        7078,
        7064,
        23,
        50.0,
        "You mix the ingredients to make the topping.",
        "",
    ),
    t(
        "MUSHROOM_AND_ONION",
        7082,
        7084,
        7066,
        57,
        120.0,
        "You mix the ingredients to make the topping.",
        "",
    ),
    t(
        "TUNA_AND_CORN_1",
        7086,
        5988,
        7068,
        67,
        204.0,
        "You mix the ingredients to make the topping.",
        "",
    ),
    t(
        "TUNA_AND_CORN_2",
        7088,
        361,
        7068,
        67,
        204.0,
        "You mix the ingredients to make the topping.",
        "tuna",
    ),
];
/// `PotatoListener.PotatoProduct` (`base` is the potato with butter).
pub const POTATOES: [Recipe; 5] = [
    r(
        "CHEESE_POTATO",
        POTATO_WITH_BUTTER,
        1985,
        6705,
        47,
        10.0,
        "",
    ),
    r(
        "CHILLI_POTATO",
        POTATO_WITH_BUTTER,
        7062,
        7054,
        41,
        15.0,
        "",
    ),
    r("EGG_POTATO", POTATO_WITH_BUTTER, 7064, 7056, 51, 50.0, ""),
    r("TUNA_POTATO", POTATO_WITH_BUTTER, 7068, 7060, 68, 10.0, ""),
    r(
        "MUSHROOM_POTATO",
        POTATO_WITH_BUTTER,
        7066,
        7058,
        64,
        55.0,
        "",
    ),
];

/// An enum's `productMap`: filled by `values()` in order, a later row
/// replacing an earlier one with the same key.
fn product_map(
    rows: &'static [Recipe],
    key: impl Fn(&Recipe) -> i32,
    id: i32,
) -> Option<&'static Recipe> {
    rows.iter().rev().find(|row| key(row) == id)
}

/// The lambda `which` with the used and with nodes, as InteractionListeners
/// invokes it (the pair as registered).
pub fn use_with<H: Host + ?Sized>(
    h: &mut H,
    which: Listener,
    used: Item,
    with: Item,
) -> Result<bool> {
    use Listener::*;
    match which {
        Cake => cake(h),
        CoconutCrush => {
            if h.remove_item(used.id, 1)? {
                h.add_item(CRUSHED_COCONUT, 1)?;
                h.send_message("You crush the coconut with a hammer.")?;
                return Ok(true);
            }
            Ok(false)
        }
        CoconutMilk => {
            if h.remove_item(used.id, 1)? && h.remove_item(with.id, 1)? {
                h.add_item(COCONUT_SHELL, 1)?;
                h.add_item(COCONUT_MILK, 1)?;
                h.send_message("You overturn the coconut into a vial.")?;
                return Ok(true);
            }
            Ok(false)
        }
        Dough => dough(h, used, with),
        NettleTea => {
            h.replace_slot(with.slot, BOWL, with)?;
            h.replace_slot(used.slot, CUP_OF_TEA, used)?;
            Ok(true)
        }
        Kebab => {
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                return h.add_item(SUPER_KEBAB, 1);
            }
            Ok(false)
        }
        Skewer => {
            let level = match used.id {
                RAW_BIRD_MEAT => 11,
                RAW_RABBIT => 16,
                RAW_BEAST_MEAT => 21,
                RAW_CHOMPY => 30,
                _ => 0,
            };
            if h.level(COOKING)? < level {
                h.send_message(&format!(
                    "You need a Cooking level of at least {level} in order to do this."
                ))?;
                return Ok(true);
            }
            if h.remove_item(used.id, 1)? && h.remove_item(with.id, 1)? {
                if let Some(product) = lookup(&SKEWERS, used.id) {
                    h.add_item(product, 1)?;
                }
                return Ok(true);
            }
            Ok(false)
        }
        TeaMilk => {
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                h.add_item(lookup(&TEA_MILK, used.id).ok_or(Error::Null)?, 1)?;
                h.add_item(BUCKET, 1)?;
            }
            Ok(true)
        }
        TeaCup => {
            if used.id != BOWL_OF_HOT_WATER && h.level(COOKING)? < 20 {
                h.send_dialogue("You need a cooking level of 20 to make tea.")?;
                return Ok(false);
            }
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                h.add_item(lookup(&TEA_CUP, used.id).ok_or(Error::Null)?, 1)?;
                h.add_item(BOWL, 1)?;
            }
            Ok(true)
        }
        NettleWater => {
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                h.add_item(NETTLE_WATER, 1)?;
            }
            Ok(true)
        }
        TeaPorcelain => {
            if h.level(COOKING)? < 20 {
                h.send_dialogue("You need a cooking level of 20 to make tea.")?;
                return Ok(false);
            }
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                h.add_item(lookup(&TEA_PORCELAIN, used.id).ok_or(Error::Null)?, 1)?;
                h.add_item(BOWL, 1)?;
            }
            Ok(true)
        }
        TeaLeaves => {
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                h.add_item(used.id - 2, 1)?;
            }
            Ok(true)
        }
        TeaKettle => {
            if h.level(COOKING)? < 20 {
                h.send_dialogue("You need to be level 20 to make tea.")?;
                return Ok(false);
            }
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                h.add_item(KETTLE, 1)?;
                h.add_item(used.id - 8, 1)?;
                h.reward_xp(COOKING, 53.0)?;
            }
            Ok(true)
        }
        BuildersTea => {
            // fillBuildersTea.
            if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
                if EMPTY_TEAPOTS.contains(&(used.id + 4)) {
                    h.add_item(used.id + 4, 1)?;
                } else {
                    h.add_item(used.id + 2, 1)?;
                }
                if with.id == EMPTY_BUILDERS_CUP {
                    h.add_item(with.id + 2, 1)?;
                } else {
                    h.add_item(with.id + 1, 1)?;
                }
                return Ok(true);
            }
            Ok(false)
        }
        Watermelon => {
            if h.remove_item(used.id, used.amount)? {
                h.add_item_or_drop(WATERMELON_SLICE, 3)?;
                h.send_message("You slice the watermelon into three slices.")?;
                return Ok(true);
            }
            Ok(false)
        }
        Wine => {
            if h.level(COOKING)? < 35 {
                h.send_message("You need a cooking level of 35 to do this.")?;
                return Ok(true);
            }
            if h.remove_item(used.id, 1)? && h.remove_item(with.id, 1)? {
                h.add_item(UNFERMENTED_WINE, 1)?;
                h.submit(WinePulse::new(1))?;
                return Ok(true);
            }
            Ok(false)
        }
        ChocolateCake => {
            let level = 50;
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    CHOCOLATE_CAKE,
                    level,
                    30.0,
                    String::new(),
                    format!("You need a Cooking level of {level} in order to do that."),
                ),
            )
        }
        Curry => {
            let added = match with.id {
                CURRY_LEAF => 3,
                SPICE => 1,
                _ => 0,
            };
            let level = 60;
            standard_mix(
                h,
                Mix::new(
                    used,
                    Item::of(with.id, added),
                    UNCOOKED_CURRY,
                    level,
                    0.0,
                    "You mix the spice with the stew.".into(),
                    format!("You need a Cooking level of at least {level} in order to do this."),
                ),
            )
        }
        ChocolateMilk => {
            if has_level_dyn(h, 4)? {
                // `and`: both removals run.
                let dust = h.remove_item(CHOCOLATE_DUST, 1)?;
                let milk = h.remove_item(BUCKET_OF_MILK, 1)?;
                if dust & milk {
                    h.add_item(CHOCOLATEY_MILK, 1)?;
                    h.send_item_dialogue(
                        CHOCOLATEY_MILK,
                        "You mix the chocolate into the bucket.",
                    )?;
                }
            } else {
                h.send_dialogue("You need a Cooking level of at least 4 to make chocolate milk.")?;
            }
            Ok(true)
        }
        HangoverCure => {
            if h.remove_item(SNAPE_GRASS, 1)? && h.remove_item(CHOCOLATEY_MILK, 1)? {
                h.send_item_dialogue(HANGOVER_CURE, "You mix the snape grass into the bucket.")?;
                h.add_item(HANGOVER_CURE, 1)?;
                return Ok(true);
            }
            Ok(false)
        }
        Oomlie => {
            let level = 50;
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    WRAPPED_OOMLIE,
                    level,
                    0.0,
                    "You wrap the raw oomlie in the palm leaf.".into(),
                    format!("You need a Cooking level of at least {level} in order to do that."),
                ),
            )
        }
        Pie => {
            let Some(pie) = product_map(&PIES, |p| p.base, used.id) else {
                return Ok(true);
            };
            if pie.added != with.id {
                return Ok(false);
            }
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    pie.product,
                    pie.level,
                    0.0,
                    format!("You fill the pie with {}.", pie.message),
                    format!("You need a Cooking level of {} to make this.", pie.level),
                ),
            )
        }
        PieShell => standard_mix(
            h,
            Mix::new(
                used,
                with,
                PIE_SHELL,
                1,
                0.0,
                "You put the pastry dough into the pie dish to make a pie shell.".into(),
                String::new(),
            ),
        ),
        Pizza => {
            let Some(pizza) = product_map(&PIZZAS, |p| p.base, used.id) else {
                return Ok(true);
            };
            if pizza.added != with.id {
                return Ok(false);
            }
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    pizza.product,
                    pizza.level,
                    pizza.experience,
                    format!("You add the {} to the pizza.", pizza.message),
                    format!(
                        "You need a Cooking level of at least {} in order to do this.",
                        pizza.level
                    ),
                ),
            )
        }
        ButterPotato => {
            let level = 39;
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    POTATO_WITH_BUTTER,
                    level,
                    40.5,
                    "You add a pat of butter to the potato.".into(),
                    format!("You need a Cooking level of at least {level} in order to do this."),
                ),
            )
        }
        PotatoTopping => {
            let Some(topping) = product_map(&POTATOES, |p| p.added, used.id) else {
                return Ok(true);
            };
            let level = topping.level;
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    topping.product,
                    level,
                    topping.experience,
                    String::new(),
                    format!("You need a Cooking level of at least {level} in order to do this."),
                ),
            )
        }
        Stew => {
            let Some(stew) = product_map(&STEWS, |p| p.base, used.id) else {
                return Ok(true);
            };
            if stew.added != with.id {
                return Ok(false);
            }
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    stew.product,
                    stew.level,
                    0.0,
                    format!("You cut up the {} and put it into the stew.", stew.message),
                    format!(
                        "You need a Cooking level of at least {} in order to do this.",
                        stew.level
                    ),
                ),
            )
        }
        Topping => {
            let Some(topping) = product_map(&TOPPINGS, |p| p.base, used.id) else {
                return Ok(true);
            };
            let verb = if with.id == COOKED_MEAT {
                "cut"
            } else {
                "slice"
            };
            if topping.added != with.id {
                return Ok(false);
            }
            if !topping.cut.is_empty() && !h.contains(Holder::Inventory, KNIFE, 1)? {
                h.send_dialogue(&format!(
                    "You need a knife in order to {verb} up the {}.",
                    topping.cut
                ))?;
                return Ok(true);
            }
            standard_mix(
                h,
                Mix::new(
                    used,
                    with,
                    topping.product,
                    topping.level,
                    topping.experience,
                    topping.message.into(),
                    format!(
                        "You need a Cooking level of at least {} in order to do this.",
                        topping.level
                    ),
                ),
            )
        }
    }
}

/// CakeListener's lambda.
fn cake<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    if h.level(COOKING)? < 40 {
        h.send_message("You need a Cooking level of at least 40 in order to do this.")?;
        return Ok(true);
    }
    if h.contains(Holder::Inventory, EGG, 1)?
        && h.contains(Holder::Inventory, BUCKET_OF_MILK, 1)?
        && h.contains(Holder::Inventory, POT_OF_FLOUR, 1)?
        && h.contains(Holder::Inventory, CAKE_TIN, 1)?
    {
        if h.remove_item(EGG, 1)?
            && h.remove_item(BUCKET_OF_MILK, 1)?
            && h.remove_item(POT_OF_FLOUR, 1)?
            && h.remove_item(CAKE_TIN, 1)?
        {
            h.add_item(EMPTY_POT, 1)?;
            h.add_item(UNCOOKED_CAKE, 1)?;
            h.add_item(BUCKET, 1)?;
            h.send_message("You mix the milk, flour and egg together to make a raw cake mix.")?;
        }
    } else {
        h.send_message("You don't have enough ingredients to make that.")?;
    }
    Ok(true)
}

// ---------------------------------------------------------------------
// Dough.

/// DoughMakingListener's lambda.
fn dough<H: Host + ?Sized>(h: &mut H, water: Item, flour: Item) -> Result<bool> {
    if h.attribute("/save:tutorial:complete", false)? {
        // openDialogue(player, file): the interpreter closes, then opens
        // the file.
        h.close_dialogue()?;
        h.open_dough(DoughDialogue::new(water, flour))?;
        return Ok(true);
    }
    // Continue the tutorial.
    h.replace_slot(water.slot, BUCKET, water)?;
    h.replace_slot(flour.slot, EMPTY_POT, flour)?;
    h.add_item_or_drop(BREAD_DOUGH, 1)?;
    h.set_attribute("tutorial:stage", 20)?;
    h.tutorial_stage(20)?;
    Ok(true)
}

/// `DoughMakeDialogue.DoughProduct`: the item and its level (the name is
/// `getItemName(item)`, read when the enum is first used).
pub const DOUGHS: [(i32, i32); 4] = [
    (BREAD_DOUGH, 1),
    (PASTRY_DOUGH, 1),
    (PIZZA_BASE, 35),
    (PITTA_DOUGH, 58),
];
/// DoughMakeDialogue's class.
pub const DOUGH_DIALOGUE_CLASS: &str =
    "content.global.skill.cooking.DoughMakingListener$DoughMakeDialogue";

/// DoughMakeDialogue: its two items and its stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoughDialogue {
    pub water: Item,
    pub flour: Item,
    pub stage: i32,
}
impl DoughDialogue {
    pub fn new(water: Item, flour: Item) -> Self {
        Self {
            water,
            flour,
            stage: 0,
        }
    }
    /// `handle(componentID, buttonID)`.
    pub fn handle<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<()> {
        match self.stage {
            0 => {
                let mut options = Vec::new();
                for (item, _) in DOUGHS {
                    let name = h.item_name(item)?;
                    options.push(format!("{}.", name.as_deref().unwrap_or("null")));
                }
                h.options("What do you wish to make?", &options)?;
                self.stage += 1;
            }
            1 => {
                // runTask(player!!, 1) { ... }: repeatTimes 1.
                h.run_pulse(Pulse::task(DoughTask {
                    water: self.water,
                    flour: self.flour,
                    button,
                }))?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// The body DoughMakeDialogue gives `runTask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoughTask {
    pub water: Item,
    pub flour: Item,
    pub button: i32,
}
impl DoughTask {
    pub fn run<H: Host + ?Sized>(&self, h: &mut H) -> Result<()> {
        h.end()?;
        let index = usize::try_from(self.button - 1).map_err(|_| Error::Index)?;
        let (item, level) = *DOUGHS.get(index).ok_or(Error::Index)?;
        let name = h.item_name(item)?.ok_or(Error::Null)?;
        if has_level_dyn(h, level)? {
            if h.free_slots()? < 1 {
                h.send_message("Not enough space in your inventory.")?;
                return Ok(());
            }
            if h.remove_item(self.water.id, self.water.amount)?
                && h.remove_item(self.flour.id, self.flour.amount)?
            {
                h.add_item(item, 1)?;
                h.resource_produced(item, 1, None, -1)?;
                let empty = lookup(&DOUGH_WATER, self.water.id).ok_or(Error::Null)?;
                h.add_item(empty, 1)?;
                h.add_item(EMPTY_POT, 1)?;
                h.send_message(&format!(
                    "You mix the flour and the water to make some {}.",
                    lowercase_root(&name)
                ))?;
            }
        } else {
            h.send_dialogue(&format!(
                "You need a Cooking level of at least {level} in order to make {}.",
                lowercase_root(&name)
            ))?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------
// recipe: standardMix, its handler and MixScript.

/// The arguments of `standardMix` (`used` and `with` as items with their
/// amounts).
#[derive(Debug, Clone, PartialEq)]
pub struct Mix {
    pub used: Item,
    pub with: Item,
    pub product: i32,
    pub level: i32,
    pub experience: f64,
    pub message: String,
    pub fail: String,
}
impl Mix {
    pub fn new(
        used: Item,
        with: Item,
        product: i32,
        level: i32,
        experience: f64,
        message: String,
        fail: String,
    ) -> Self {
        Self {
            used,
            with,
            product,
            level,
            experience,
            message,
            fail,
        }
    }
}
/// `MixScript.delay`.
pub const MIX_DELAY: i32 = 2;
/// The MixScript lambda's class.
pub const MIX_SCRIPT_LAMBDA: &str = "content.global.skill.cooking.recipe.MixScript$invoke$1";

/// `standardMix(player, used, with, product, level, experience, message,
/// failMessage)`.
pub fn standard_mix<H: Host + ?Sized>(h: &mut H, mix: Mix) -> Result<bool> {
    let (used, with) = (mix.used, mix.with);
    if h.amount(used.id)? < used.amount || h.amount(with.id)? < with.amount {
        h.send_message("You don't have enough ingredients to make that.")?;
        return Ok(true);
    }
    if h.amount(used.id)? == used.amount || h.amount(with.id)? == with.amount {
        if h.level(COOKING)? < mix.level {
            h.send_dialogue(&mix.fail)?;
            return Ok(true);
        }
        if h.remove_item(used.id, used.amount)? && h.remove_item(with.id, with.amount)? {
            h.send_message(&mix.message)?;
            h.reward_xp(COOKING, mix.experience)?;
            h.add_item(mix.product, 1)?;
            container_ingredient(h, used.id)?;
            container_ingredient(h, with.id)?;
        }
        return Ok(true);
    }
    h.open_mix(mix)?;
    Ok(true)
}

/// The mix handler's `create(amount, index)`.
pub fn mix_create<H: Host + ?Sized>(h: &mut H, mix: &Mix, amount: i32, _index: i32) -> Result<()> {
    // playerMeetsInitialRequirements.
    if h.level(COOKING)? < mix.level {
        h.send_dialogue(&mix.fail)?;
        return Ok(());
    }
    // MixScript(...).invoke(): queueScript(player, delay).
    h.queue_mix(MIX_DELAY, mix.clone(), amount)
}

/// The mix handler's `getAll(index)`.
pub fn mix_get_all<H: Host + ?Sized>(h: &mut H, mix: &Mix, _index: i32) -> Result<i32> {
    let used = h.amount(mix.used.id)?;
    let used = used.checked_div(mix.used.amount).ok_or(Error::Arithmetic)?;
    let with = h.amount(mix.with.id)?;
    let with = with.checked_div(mix.with.amount).ok_or(Error::Arithmetic)?;
    Ok(used.min(with))
}

/// The script MixScript queues, at `stage`.
pub fn mix_script<H: Host + ?Sized>(h: &mut H, mix: &Mix, sets: i32, stage: i32) -> Result<bool> {
    if h.level(COOKING)? < mix.level {
        h.send_dialogue(&mix.fail)?;
        return h.stop_executing();
    }
    if h.contains(Holder::Inventory, mix.used.id, mix.used.amount)?
        && h.contains(Holder::Inventory, mix.with.id, mix.with.amount)?
    {
        if h.remove_item(mix.used.id, mix.used.amount)?
            && h.remove_item(mix.with.id, mix.with.amount)?
        {
            h.send_message(&mix.message)?;
            h.reward_xp(COOKING, mix.experience)?;
            h.add_item(mix.product, 1)?;
            container_ingredient(h, mix.used.id)?;
            container_ingredient(h, mix.with.id)?;
        }
    } else {
        return h.stop_executing();
    }
    if stage >= sets.wrapping_sub(1) {
        return h.stop_executing();
    }
    h.delay_script(MIX_DELAY)
}

/// `containerIngredient(player, ingredient)`.
fn container_ingredient<H: Host + ?Sized>(h: &mut H, ingredient: i32) -> Result<bool> {
    match ingredient {
        BUCKET_OF_WATER | COMPOST => h.add_item(BUCKET, 1),
        FRIED_MUSHROOMS => h.add_item(BOWL, 1),
        _ => Ok(false),
    }
}

// ---------------------------------------------------------------------
// Pulses: ChocolateBarCutter's, runTask's, DairyChurnPulse.

/// What a player's pulse runs.
#[derive(Debug, Clone, PartialEq)]
pub enum PulseKind {
    /// ChocolateBarCutter's anonymous `Pulse(1)`.
    Chocolate,
    /// `runTask`'s anonymous `Pulse(delay)` with its body and cycles.
    Task(DoughTask, i32),
    /// DairyChurnPulse.
    Dairy(DairyPulse),
}
/// A pulse a lambda gives `pulseManager.run`, with the base Pulse's
/// `delay` and `running`.
#[derive(Debug, Clone, PartialEq)]
pub struct Pulse {
    pub kind: PulseKind,
    pub delay: i32,
    pub running: bool,
}
impl Pulse {
    /// `object : Pulse(1)`.
    pub fn chocolate() -> Self {
        Self {
            kind: PulseKind::Chocolate,
            delay: 1,
            running: true,
        }
    }
    /// `runTask(player, 1) { ... }`.
    pub fn task(task: DoughTask) -> Self {
        Self {
            kind: PulseKind::Task(task, 1),
            delay: 1,
            running: true,
        }
    }
    /// `DairyChurnPulse(player, item, product, amount)`: SkillPulse's
    /// constructor stops it, then the delay is 8.
    pub fn dairy(product: Option<usize>, amount: i32) -> Self {
        Self {
            kind: PulseKind::Dairy(DairyPulse {
                product,
                amount,
                node: BUCKET_OF_MILK,
            }),
            delay: 8,
            running: false,
        }
    }
    /// The pulse's class.
    pub fn class(&self) -> &'static str {
        match self.kind {
            PulseKind::Chocolate => "content.global.skill.cooking.ChocolateBarCutter$handle$1",
            PulseKind::Task(..) => "core.api.ContentAPIKt$runTask$1",
            PulseKind::Dairy(_) => "content.global.skill.cooking.dairy.DairyChurnPulse",
        }
    }
    /// `start()`.
    pub fn start<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        match &mut self.kind {
            PulseKind::Dairy(dairy) => {
                // SkillPulse.start: message(0) does nothing.
                if dairy.check_requirements(h)? {
                    self.running = true;
                }
            }
            _ => self.running = true,
        }
        Ok(())
    }
    /// `pulse()`: whether it is done.
    pub fn pulse<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        match &mut self.kind {
            PulseKind::Chocolate => {
                self.delay = 4;
                let amount = h.amount(CHOCOLATE_BAR)?;
                if amount > 0 {
                    // `remove(...).also { ... }`: the block runs whatever
                    // the removal answers.
                    h.inventory_remove(CHOCOLATE_BAR)?;
                    h.animate(1989, false)?;
                    h.inventory_add(CHOCOLATE_DUST)?;
                }
                Ok(amount <= 0)
            }
            PulseKind::Task(task, cycles) => {
                task.run(h)?;
                *cycles -= 1;
                Ok(*cycles <= 0)
            }
            PulseKind::Dairy(dairy) => {
                // SkillPulse.pulse.
                if !dairy.check_requirements(h)? {
                    return Ok(true);
                }
                h.animate(DAIRY_ANIMATION, false)?;
                dairy.reward(h)
            }
        }
    }
    /// `stop()`.
    pub fn stop<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        if let PulseKind::Dairy(_) = self.kind {
            // SkillPulse.stop: resetAnimation, then the base, then
            // message(1) (nothing).
            h.animate(-1, true)?;
        }
        self.running = false;
        Ok(())
    }
}

/// ChocolateBarCutter's handler: `UseWithHandler(946)` under 1973.
pub const CHOCOLATE_CUTTER_CLASS: &str = "content.global.skill.cooking.ChocolateBarCutter";
/// `ChocolateBarCutter.handle(event)`.
pub fn chocolate_cutter<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    h.run_pulse(Pulse::chocolate())?;
    Ok(true)
}

/// MakeStewPlugin: `UseWithHandler(2001)` under these objects.
pub const STEW_CLASS: &str = "content.global.skill.cooking.MakeStewPlugin";
pub const STEW_OBJECTS: [i32; 28] = [
    114, 2728, 2729, 2730, 2731, 2859, 3039, 4172, 5275, 8750, 9682, 12102, 14919, 16893, 21792,
    22154, 22713, 22714, 24283, 24284, 25730, 33500, 34410, 34495, 34546, 34565, 36973, 37629,
];
/// `MakeStewPlugin.handle(event)`: the dialogue 43989, which no plugin
/// registers.
pub fn make_stew<H: Host + ?Sized>(h: &mut H, used: i32) -> Result<bool> {
    h.open_key(43989, &[Arg::Int(used), Arg::Text("stew".into())])?;
    Ok(true)
}

// ---------------------------------------------------------------------
// Wine.

/// `fermenting.WineFermentingPulse`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinePulse {
    pub delay: i32,
    pub count: i32,
}
pub const WINE_PULSE_CLASS: &str = "content.global.skill.cooking.fermenting.WineFermentingPulse";
impl WinePulse {
    pub fn new(delay: i32) -> Self {
        Self { delay, count: 0 }
    }
    /// `pulse()`: whether it is done.
    pub fn pulse<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        let count = self.count;
        self.count = self.count.wrapping_add(1);
        if count >= 16 {
            let rand = random_between(h, 1, 3)?;
            let (product, xp, inventory_mod) = match rand {
                1 => (JUG_OF_BAD_WINE, None, false),
                2 => (JUG_OF_WINE, Some(200.0), true),
                3 => (JUG_OF_WINE, Some(200.0), false),
                _ => return Ok(true),
            };
            if h.contains(Holder::Inventory, UNFERMENTED_WINE, 1)? {
                let slot = h.slot(Holder::Inventory, UNFERMENTED_WINE)?;
                h.replace(Holder::Inventory, product, slot)?;
                if let Some(xp) = xp {
                    h.add_experience(COOKING, xp, inventory_mod)?;
                }
            } else if h.contains(Holder::Bank, UNFERMENTED_WINE, 1)? {
                let slot = h.slot(Holder::Bank, UNFERMENTED_WINE)?;
                h.replace(Holder::Bank, product, slot)?;
                if let Some(xp) = xp {
                    h.add_experience(COOKING, xp, false)?;
                }
            }
            return Ok(true);
        }
        self.count = self.count.wrapping_add(1);
        Ok(false)
    }
}

// ---------------------------------------------------------------------
// Dairy.

/// `DairyProduct`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dairy {
    pub name: &'static str,
    pub level: i32,
    pub experience: f64,
    pub product: i32,
    pub inputs: &'static [i32],
}
pub const DAIRY: [Dairy; 3] = [
    Dairy {
        name: "POT_OF_CREAM",
        level: 21,
        experience: 18.0,
        product: POT_OF_CREAM,
        inputs: &[BUCKET_OF_MILK],
    },
    Dairy {
        name: "PAT_OF_BUTTER",
        level: 38,
        experience: 40.5,
        product: PAT_OF_BUTTER,
        inputs: &[BUCKET_OF_MILK, POT_OF_CREAM],
    },
    Dairy {
        name: "CHEESE",
        level: 48,
        experience: 64.0,
        product: CHEESE,
        inputs: &[BUCKET_OF_MILK, POT_OF_CREAM, PAT_OF_BUTTER],
    },
];
/// DairyChurnPulse's animation.
pub const DAIRY_ANIMATION: i32 = 2793;
/// The churns DairyChurnOptionPlugin puts "option:churn" on.
pub const CHURNS: [i32; 5] = [10093, 10094, 25720, 34800, 35931];
/// DairyChurnDialogue's key.
pub const CHURN_DIALOGUE: i32 = 984374;
/// The chatbox DairyChurnDialogue opens.
pub const CHURN_CHATBOX: i32 = 74;
pub const CHURN_OPTION_CLASS: &str = "content.global.skill.cooking.dairy.DairyChurnOptionPlugin";
pub const CHURN_DIALOGUE_CLASS: &str = "content.global.skill.cooking.dairy.DairyChurnDialogue";

/// `DairyChurnOptionPlugin.handle(player, node, option)`.
pub fn churn<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    if !h.contains(Holder::Inventory, BUCKET_OF_MILK, 1)?
        && !h.contains(Holder::Inventory, POT_OF_CREAM, 1)?
        && !h.contains(Holder::Inventory, PAT_OF_BUTTER, 1)?
    {
        h.packet_message("You need some milk, cream or butter to use in the churn.")?;
        return Ok(true);
    }
    h.open_key(CHURN_DIALOGUE, &[])?;
    Ok(true)
}

/// `DairyChurnDialogue.open(args)`.
pub fn churn_dialogue_open<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    h.open_chatbox(CHURN_CHATBOX)?;
    Ok(true)
}

/// `DairyChurnDialogue.handle(interfaceId, buttonId)`.
pub fn churn_dialogue_handle<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    let (product, amount) = match button {
        6 => (Some(0), 1),
        5 => (Some(0), 5),
        4 => (Some(0), 10),
        9 => (Some(1), 1),
        8 => (Some(1), 5),
        7 => (Some(1), 10),
        12 => (Some(2), 1),
        11 => (Some(2), 5),
        10 => (Some(2), 10),
        _ => (None, 0),
    };
    h.run_pulse(Pulse::dairy(product, amount))?;
    Ok(true)
}

/// DairyChurnPulse's fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DairyPulse {
    /// The `DairyProduct` ordinal (null for a button with no case).
    pub product: Option<usize>,
    pub amount: i32,
    /// SkillPulse's `node`: the input found.
    pub node: i32,
}
impl DairyPulse {
    fn dairy(&self) -> Result<&'static Dairy> {
        DAIRY
            .get(self.product.ok_or(Error::Null)?)
            .ok_or(Error::Null)
    }
    /// `checkRequirements()`.
    pub fn check_requirements<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        h.close_chatbox()?;
        let dairy = self.dairy()?;
        let mut found = false;
        for input in dairy.inputs {
            if h.contains(Holder::Inventory, *input, 1)? {
                found = true;
                self.node = *input;
                break;
            }
        }
        if !found {
            h.packet_message("You need a bucket of milk.")?;
            return Ok(false);
        }
        if h.level(COOKING)? < dairy.level {
            h.packet_message(&format!(
                "You need a cooking level of {} to cook this.",
                dairy.level
            ))?;
            return Ok(false);
        }
        if self.amount > h.amount(self.node)? {
            self.amount = h.amount(self.node)?;
        }
        if self.amount < 1 {
            return Ok(false);
        }
        h.animate(DAIRY_ANIMATION, false)?;
        Ok(true)
    }
    /// `reward()`: whether it is done.
    pub fn reward<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        let dairy = self.dairy()?;
        self.amount = self.amount.wrapping_sub(1);
        for input in dairy.inputs {
            if h.inventory_remove(*input)? {
                h.inventory_add(dairy.product)?;
                if *input == BUCKET_OF_MILK && !h.inventory_add(BUCKET)? {
                    h.ground_create(BUCKET)?;
                }
                let name = h.item_name(dairy.product)?.ok_or(Error::Null)?;
                let name = lowercase_root(&name);
                let article = if is_plus_n(Some(&name))? { "an" } else { "a" };
                h.packet_message(&format!("You make {article} {name}."))?;
                h.resource_produced(dairy.product, self.amount, Some(self.node), BUCKET_OF_MILK)?;
                h.add_experience(COOKING, dairy.experience, true)?;
                break;
            }
        }
        Ok(self.amount < 1)
    }
}
