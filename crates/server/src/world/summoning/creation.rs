//! Pouch and scroll creation at an obelisk: `SummoningCreator` (with its
//! `CreatePulse` and `SummoningNode`), `SummoningCreationPlugin` (the
//! component plugin of 669 and 673 and its `ObeliskHandler`) and
//! `ObeliskOptionPlugin` ("infuse-pouch" and "renew-points").
//!
//! Every outside call is a [`Host`] method; the corpus
//! `fixtures/summoning` replays these bodies with the oracle's declared
//! state.
use super::data::{self, CreationPouch, Scroll};

/// `Skills.SUMMONING`.
pub const SUMMONING: i32 = 23;
/// The pouch and scroll creation interfaces.
pub const POUCH_INTERFACE: i32 = 669;
pub const SCROLL_INTERFACE: i32 = 673;
/// `SummoningCreator.ANIMATION`.
pub const ANIMATION: i32 = 9068;
/// The obelisk's animations in `CreatePulse.reward` and `stop`.
pub const OBELISK_ACTIVE: i32 = 8509;
pub const OBELISK_IDLE: i32 = 8510;
/// `Sounds.CRAFT_POUCH_4164`.
pub const CRAFT_POUCH_SOUND: i32 = 4164;
/// ObeliskOptionPlugin's renew: `Animation.create(8502)`,
/// `Graphics.create(1308)` and `Sounds.DREADFOWL_BOOST_4214`.
pub const RENEW_ANIMATION: i32 = 8502;
pub const RENEW_GRAPHICS: i32 = 1308;
pub const RENEW_SOUND: i32 = 4214;
/// `CreatePulse`'s object: `RegionManager.getObject(new Location(2209,
/// 5344, 0))`, read when the pulse is made.
pub const PULSE_OBJECT: [i32; 3] = [2209, 5344, 0];
/// `CS2Mapping.forId(1186)`: the pouch's "List" text.
pub const LIST_MAPPING: i32 = 1186;
/// `ObeliskHandler.IDS`, in order (28278 is the pinned source's, not an
/// obelisk: 28728 is not in the list).
pub const OBELISKS: [i32; 7] = [28716, 28719, 28722, 28725, 28278, 28731, 28734];
/// The `ObeliskHandler` constructor's used items, in order.
pub const OBELISK_ITEMS: [i32; 77] = [
    12047, 12043, 12059, 12019, 12009, 12778, 12049, 12055, 12808, 2067, 12064, 12091, 12800,
    12053, 12065, 12021, 12818, 12781, 12798, 12814, 12073, 12075, 12077, 12079, 12081, 12083,
    12087, 12071, 12051, 12095, 12097, 12099, 12101, 12103, 12105, 12107, 12816, 12041, 12061,
    12007, 12035, 12027, 12531, 12812, 12784, 12710, 12023, 12085, 12037, 12015, 12045, 12123,
    12031, 12029, 12033, 12820, 12057, 12792, 12069, 12011, 12782, 12794, 12013, 12025, 12017,
    12039, 12089, 12093, 12802, 12804, 12806, 12788, 12776, 12786, 12796, 12822, 12790,
];
/// The classes (`scan.initializable`; `ObeliskHandler` is defined by
/// `SummoningCreationPlugin.newInstance`).
pub const CREATION_CLASS: &str = "content.global.skill.summoning.SummoningCreationPlugin";
pub const OBELISK_HANDLER_CLASS: &str =
    "content.global.skill.summoning.SummoningCreationPlugin$ObeliskHandler";
pub const OBELISK_OPTION_CLASS: &str = "content.global.skill.summoning.ObeliskOptionPlugin";
pub const PULSE_CLASS: &str = "content.global.skill.summoning.SummoningCreator$CreatePulse";

/// The interface opcodes `SummoningCreationPlugin.handle` reads.
pub const OP_ONE: i32 = 155;
pub const OP_FIVE: i32 = 196;
pub const OP_TEN: i32 = 124;
pub const OP_ALL: i32 = 199;
pub const OP_X: i32 = 234;
pub const OP_LIST: i32 = 166;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A `sendRunScript` argument.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    Int(i32),
    Text(&'static str),
}

/// `POUCH_PARAMS`.
pub const POUCH_PARAMS: [Arg; 9] = [
    Arg::Text("List<col=FF9040>"),
    Arg::Text("Infuse-X<col=FF9040>"),
    Arg::Text("Infuse-All<col=FF9040>"),
    Arg::Text("Infuse-10<col=FF9040>"),
    Arg::Text("Infuse-5<col=FF9040>"),
    Arg::Text("Infuse<col=FF9040>"),
    Arg::Int(20),
    Arg::Int(4),
    Arg::Int(669 << 16 | 15),
];
/// `SCROLL_PARAMS`.
pub const SCROLL_PARAMS: [Arg; 8] = [
    Arg::Text("Transform-X<col=ff9040>"),
    Arg::Text("Transform-All<col=ff9040>"),
    Arg::Text("Transform-10<col=ff9040>"),
    Arg::Text("Transform-5<col=ff9040>"),
    Arg::Text("Transform<col=ff9040>"),
    Arg::Int(20),
    Arg::Int(4),
    Arg::Int(673 << 16 | 15),
];

/// A `SummoningPouch` or `SummoningScroll`: the `Object node` of
/// `SummoningCreator.create`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Base {
    Pouch(&'static CreationPouch),
    Scroll(&'static Scroll),
}

/// `SummoningCreator.SummoningNode`.
#[derive(Debug, Clone, PartialEq)]
pub struct SummoningNode {
    pub base: Base,
    /// `(id, amount)`: a pouch's items, or one of each of a scroll's.
    pub required: Vec<(i32, i32)>,
    /// `(id, amount)`: the pouch, or ten scrolls.
    pub product: (i32, i32),
    pub experience: f64,
    pub level: i32,
}
impl SummoningNode {
    /// `SummoningNode.parse(node)`.
    pub fn parse(base: Base) -> Self {
        match base {
            Base::Pouch(p) => Self {
                base,
                required: p.items.to_vec(),
                product: (p.pouch_id, 1),
                experience: p.experience,
                level: p.level,
            },
            Base::Scroll(s) => Self {
                base,
                required: s.items.iter().map(|&id| (id, 1)).collect(),
                product: (s.item_id, 10),
                experience: s.experience,
                level: s.level,
            },
        }
    }
    /// `isPouch()`.
    pub fn is_pouch(&self) -> bool {
        matches!(self.base, Base::Pouch(_))
    }
}

/// A scenery node the host found (`RegionManager.getObject`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Object {
    pub id: i32,
    pub location: [i32; 3],
}

/// What an amount prompt was answered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Int(i32),
    Text(String),
}

/// What the Infuse-X / Transform-X prompt's lambda captured: the
/// component and the slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prompt {
    pub component: i32,
    pub slot: i32,
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `packetDispatch.sendRunScript(id, types, args)`.
    fn run_script(&mut self, id: i32, types: &str, args: &[Arg]) -> Result<()>;
    /// `packetDispatch.sendIfaceSettings(hash, child, iface, offset,
    /// length)`.
    fn iface_settings(
        &mut self,
        hash: i32,
        child: i32,
        iface: i32,
        offset: i32,
        length: i32,
    ) -> Result<()>;
    /// `packetDispatch.sendMessage(message)` of a non-null message (the
    /// original returns at once for null).
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// `player.getSkills().getStaticLevel(Skills.SUMMONING)`.
    fn static_level(&mut self) -> Result<i32>;
    /// `player.getSkills().getLevel(Skills.SUMMONING)`.
    fn level(&mut self) -> Result<i32>;
    /// `player.getSkills().setLevel(Skills.SUMMONING, level)`.
    fn set_level(&mut self, level: i32) -> Result<()>;
    /// `player.getInventory().containsItem(new Item(id, amount))`.
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(items)`: each is tried; whether
    /// every one was removed.
    fn remove_all(&mut self, items: &[(i32, i32)]) -> Result<bool>;
    /// `player.getInventory().add(new Item(id, amount))`; the answer is not
    /// read.
    fn add(&mut self, id: i32, amount: i32) -> Result<()>;
    /// `player.getSkills().addExperience(Skills.SUMMONING, xp, true)`.
    fn add_experience(&mut self, xp: f64) -> Result<()>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.animate(new Animation(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
    /// `player.visualize(Animation.create(animation),
    /// Graphics.create(graphics))`.
    fn visualize(&mut self, animation: i32, graphics: i32) -> Result<()>;
    /// `playAudio(player, id)`.
    fn play_audio(&mut self, id: i32) -> Result<()>;
    /// `RegionManager.getObject(new Location(x, y, z))`.
    fn object_at(&mut self, location: [i32; 3]) -> Result<Option<Object>>;
    /// `packetDispatch.sendSceneryAnimation(object, animation)` of a
    /// non-null object (the null case is this library's NPE).
    fn scenery_animation(&mut self, object: Object, animation: i32) -> Result<()>;
    /// `player.dispatch(new SummoningPointsRechargeEvent(node))`.
    fn dispatch_recharge(&mut self, obelisk: i32) -> Result<()>;
    /// `CS2Mapping.forId(id).getMap()`: `None` when the mapping or its map
    /// is null (the original's NPE); string values only.
    fn cs2_map(&mut self, id: i32) -> Result<Option<std::collections::HashMap<i32, String>>>;
    /// `ItemDefinition.forId(id).getExamine()`.
    fn examine(&mut self, id: i32) -> Result<Option<String>>;
    /// `sendInputDialogue(player, true, "Enter the amount:", handler)`:
    /// the handler is [`input`].
    fn send_input(&mut self, prompt: Prompt) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the pulse is constructed
    /// stopped and the manager runs [`CreatePulse::start`].
    fn run_pulse(&mut self, pulse: CreatePulse) -> Result<()>;
}

/// What the two classes' `newInstance` register, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registration {
    /// `ComponentDefinition.put(id, SummoningCreationPlugin)`.
    Component(i32),
    /// `ClassScanner.definePlugin(new ObeliskHandler())`.
    Define(&'static str),
    /// ObeliskHandler's `addHandler(id, OBJECT_TYPE, this)`.
    Obelisk(i32),
    /// `SceneryDefinition.setOptionHandler(name, ObeliskOptionPlugin)`.
    Option(&'static str),
}

/// `SummoningCreationPlugin.newInstance`, then `ObeliskOptionPlugin.newInstance`.
pub fn registrations() -> Vec<Registration> {
    let mut all = vec![
        Registration::Component(POUCH_INTERFACE),
        Registration::Component(SCROLL_INTERFACE),
        Registration::Define(OBELISK_HANDLER_CLASS),
    ];
    all.extend(OBELISKS.iter().map(|&id| Registration::Obelisk(id)));
    all.push(Registration::Option("infuse-pouch"));
    all.push(Registration::Option("renew-points"));
    all
}

/// `SummoningCreator.open(player, pouch)`: `configure`.
pub fn open<H: Host>(h: &mut H, pouch: bool) -> Result<()> {
    configure(h, pouch)
}

/// `SummoningCreator.configure(player, pouch)`.
pub fn configure<H: Host>(h: &mut H, pouch: bool) -> Result<()> {
    h.open_interface(if pouch {
        POUCH_INTERFACE
    } else {
        SCROLL_INTERFACE
    })?;
    if pouch {
        h.run_script(757, "Iiissssss", &POUCH_PARAMS)?;
    } else {
        h.run_script(765, "Iiisssss", &SCROLL_PARAMS)?;
    }
    h.iface_settings(
        if pouch { 190 } else { 126 },
        15,
        if pouch { 669 } else { 673 },
        0,
        78,
    )
}

/// `SummoningCreator.create(player, amount, node)`.
pub fn create<H: Host>(h: &mut H, amount: i32, node: Option<Base>) -> Result<()> {
    let Some(base) = node else {
        return Ok(());
    };
    let pulse = CreatePulse::new(h, SummoningNode::parse(base), amount)?;
    h.run_pulse(pulse)
}

/// `SummoningCreator.list(player, pouch)`.
pub fn list<H: Host>(h: &mut H, pouch: Option<&CreationPouch>) -> Result<()> {
    // The receiver `CS2Mapping.forId(1186).getMap()` is read before the
    // argument `pouch.getPouchId()`.
    let map = h.cs2_map(LIST_MAPPING)?.ok_or(Error::Null)?;
    let pouch = pouch.ok_or(Error::Null)?;
    if let Some(text) = map.get(&pouch.pouch_id) {
        h.send_message(text)?;
    }
    Ok(())
}

/// `slot > 50 ? slot - 1 : slot`.
fn slot_of(slot: i32) -> i32 {
    if slot > 50 {
        slot.wrapping_sub(1)
    } else {
        slot
    }
}

/// The node of a slot: `SummoningPouch.forSlot` on 669,
/// `SummoningScroll.forId` otherwise.
fn node_of(component: i32, slot: i32) -> Option<Base> {
    let slot = slot_of(slot);
    if component == POUCH_INTERFACE {
        data::pouch_for_slot(slot).map(Base::Pouch)
    } else {
        data::scroll_for_slot(slot).map(Base::Scroll)
    }
}

/// `getItemAmount(opcode)`.
pub fn item_amount(opcode: i32) -> i32 {
    match opcode {
        OP_ONE => 1,
        OP_FIVE => 5,
        OP_TEN => 10,
        OP_ALL => 28,
        _ => -1,
    }
}

/// `SummoningCreationPlugin.handle(player, component, opcode, button,
/// slot, itemId)`: always true.
pub fn handle<H: Host>(
    h: &mut H,
    component: i32,
    opcode: i32,
    button: i32,
    slot: i32,
) -> Result<bool> {
    if button == 18 || button == 17 {
        h.close_interface()?;
        configure(h, button == 17)?;
        return Ok(true);
    }
    match component {
        POUCH_INTERFACE | SCROLL_INTERFACE => match opcode {
            OP_ONE | OP_FIVE | OP_TEN | OP_ALL => {
                create(h, item_amount(opcode), node_of(component, slot))?;
            }
            OP_X => {
                h.send_input(Prompt { component, slot })?;
                return Ok(true);
            }
            OP_LIST => {
                list(h, data::pouch_for_slot(slot_of(slot)))?;
            }
            _ => {}
        },
        168 => {
            // `SummoningScroll.forId(...).getItemId()`: a missing scroll
            // throws.
            let scroll = data::scroll_for_slot(slot_of(slot)).ok_or(Error::Null)?;
            if let Some(text) = h.examine(scroll.item_id)? {
                h.send_message(&text)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// The Infuse-X prompt's lambda: `SummoningCreator.create(player, (int)
/// value, node)`.
pub fn input<H: Host>(h: &mut H, prompt: Prompt, value: &Input) -> Result<()> {
    let amount = match value {
        Input::Int(n) => *n,
        Input::Text(_) => return Err(Error::Cast),
    };
    create(h, amount, node_of(prompt.component, prompt.slot))
}

/// `SummoningCreationPlugin.ObeliskHandler.handle(event)`:
/// `SummoningCreator.open(player, false)`.
pub fn obelisk_use<H: Host>(h: &mut H) -> Result<bool> {
    open(h, false)?;
    Ok(true)
}

/// `ObeliskOptionPlugin.handle(player, node, option)`.
pub fn obelisk_option<H: Host>(h: &mut H, obelisk: i32, option: &str) -> Result<bool> {
    match option {
        "infuse-pouch" => {
            open(h, true)?;
            Ok(true)
        }
        "renew-points" => {
            if h.level()? == h.static_level()? {
                h.send_message("You already have full summoning points.")?;
                return Ok(true);
            }
            h.visualize(RENEW_ANIMATION, RENEW_GRAPHICS)?;
            h.play_audio(RENEW_SOUND)?;
            let level = h.static_level()?;
            h.set_level(level)?;
            h.dispatch_recharge(obelisk)?;
            h.send_message("You renew your summoning points.")?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// `SummoningCreator.CreatePulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct CreatePulse {
    pub node: SummoningNode,
    /// `RegionManager.getObject(2209, 5344, 0)` when made.
    pub object: Option<Object>,
    pub amount: i32,
    /// `Pulse.delay`: `SkillPulse`'s 1, then 4.
    pub delay: i32,
    /// `Pulse.running`.
    pub running: bool,
}
impl CreatePulse {
    /// The constructor: `super(player, null)` (delay 1, stopped), then the
    /// object.
    pub fn new<H: Host>(h: &mut H, node: SummoningNode, amount: i32) -> Result<Self> {
        let object = h.object_at(PULSE_OBJECT)?;
        Ok(Self {
            node,
            object,
            amount,
            delay: 1,
            running: false,
        })
    }

    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        h.close_interface()?;
        if h.static_level()? < self.node.level {
            h.send_message(&format!(
                "You need a Summoning level of at least {} in order to do this.",
                self.node.level
            ))?;
            return Ok(false);
        }
        if self.amount == 0 {
            h.send_message("You don't have the required item(s) to make this.")?;
            return Ok(false);
        }
        for &(id, amount) in &self.node.required {
            if !h.contains(id, amount)? {
                h.send_message("You don't have the required item(s) to make this.")?;
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn object_animation<H: Host>(&self, h: &mut H, id: i32) -> Result<()> {
        // `object.getLocation()` of a null object throws.
        let object = self.object.ok_or(Error::Null)?;
        h.scenery_animation(object, id)
    }

    /// `SkillPulse.start()`.
    pub fn start<H: Host>(&mut self, h: &mut H) -> Result<()> {
        if self.check_requirements(h)? {
            self.running = true;
        }
        Ok(())
    }

    /// `SkillPulse.pulse()`: whether the pulse is done.
    pub fn pulse<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if !self.check_requirements(h)? {
            return Ok(true);
        }
        h.lock(3)?;
        h.animate(ANIMATION)?;
        self.reward(h)
    }

    fn reward<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if self.delay == 1 {
            self.delay = 4;
            self.object_animation(h, OBELISK_ACTIVE)?;
            h.play_audio(CRAFT_POUCH_SOUND)?;
            return Ok(false);
        }
        self.object_animation(h, OBELISK_IDLE)?;
        let mut i = 0;
        while i < self.amount {
            for &(id, amount) in &self.node.required {
                if !h.contains(id, amount)? {
                    return Ok(true);
                }
            }
            if h.remove_all(&self.node.required)? {
                let (id, amount) = self.node.product;
                h.add(id, amount)?;
                h.add_experience(self.node.experience)?;
            }
            i += 1;
        }
        Ok(true)
    }

    /// `CreatePulse.stop()`: `SkillPulse.stop()` (the animation reset,
    /// `running` cleared), then the obelisk's idle animation.
    pub fn stop<H: Host>(&mut self, h: &mut H) -> Result<()> {
        h.reset_animation()?;
        self.running = false;
        self.object_animation(h, OBELISK_IDLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_answer_as_the_enums_do() {
        assert_eq!(data::pouch_for_slot(0).map(|p| p.pouch_id), Some(12047));
        assert_eq!(
            data::pouch_for_slot(-1).map(|p| p.name),
            Some("SACRED_CLAY_POUCH_1")
        );
        assert_eq!(data::scroll_for_slot(40).map(|s| s.items), Some(&[-1][..]));
        assert_eq!(
            data::scroll_for_pouch(12047).map(|s| s.item_id),
            Some(12425)
        );
        assert_eq!(item_amount(OP_ALL), 28);
        assert_eq!(item_amount(OP_X), -1);
        assert_eq!(slot_of(51), 50);
        assert_eq!(slot_of(50), 50);
        let node = SummoningNode::parse(Base::Scroll(data::scroll_for_slot(0).unwrap()));
        assert_eq!(node.product, (12425, 10));
        assert_eq!(node.required, vec![(12047, 1)]);
    }
}
