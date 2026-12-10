//! Raw ingredients from the world: `SoftclayPlugin` (clay and water),
//! `FieldPickingPlugin` (picking wheat, cabbages, potatoes, onions, flax,
//! bananas and the other plants of its `PickingPlant` table) and
//! `MillingListener` (grain and sweetcorn to flour at a windmill).
//!
//! Differential corpus: `fixtures/ingredients` (oracle/ingredients),
//! replayed by `tests/ingredients.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method.
//!
//! Covered: what the three classes register, `SoftclayPlugin.handle`, its
//! skill dialogue's `create` and `getAll` and its pulse's `pulse()`,
//! `FieldPickingPlugin.handle` and its world pulse's `pulse()`, and the
//! four MillingListener handlers. Not covered: how an option, a use-with or
//! an interaction reaches them, and when a pulse runs (docs/ingredients.md).

/// `Items.CLAY_434` and `Items.SOFT_CLAY_1761`.
pub const CLAY: i32 = 434;
pub const SOFT_CLAY: i32 = 1761;
/// The three waters SoftclayPlugin adds itself to (ITEM_TYPE), in order,
/// with what each leaves behind.
pub const WATERS: [(i32, i32); 3] = [(1921, 1923), (1929, 1925), (1937, 1935)];
/// `DiaryType.LUMBRIDGE.ordinal()` and its name.
pub const LUMBRIDGE: i32 = 2;
/// The Lumbridge region of the soft clay diary task.
pub const LUMBRIDGE_REGION: i32 = 12341;
pub const SOFTCLAY_CLASS: &str = "content.global.handlers.item.withitem.SoftclayPlugin";
pub const SOFTCLAY_DIALOGUE_CLASS: &str = "content.global.handlers.item.withitem.SoftclayPlugin$1";
pub const SOFTCLAY_PULSE_CLASS: &str = "content.global.handlers.item.withitem.SoftclayPlugin$1$1";
pub const SOFTCLAY_MESSAGE: &str =
    "You mix the clay and water. You now have some soft, workable clay.";

pub const PICKING_CLASS: &str = "content.global.handlers.scenery.FieldPickingPlugin";
pub const PICKING_PULSE_CLASS: &str = "content.global.handlers.scenery.FieldPickingPlugin$1";
/// FieldPickingPlugin's animation, sound and delay attribute.
pub const PICK_ANIMATION: i32 = 827;
pub const PICK_SOUND: i32 = 2581;
pub const PICK_DELAY: &str = "delay:picking";
/// `EquipmentContainer.SLOT_HANDS`.
pub const SLOT_HANDS: i32 = 9;
/// The cutting option of the budding branch.
pub const CUTTING_ID: i32 = 3511;

pub const MILLING_CLASS: &str = "content.global.handlers.scenery.MillingListener";
pub const GRAIN: i32 = 1947;
pub const SWEETCORN: i32 = 5986;
pub const EMPTY_POT: i32 = 1931;
pub const POT_OF_FLOUR: i32 = 1933;
pub const POT_OF_CORNFLOUR: i32 = 7468;
pub const HOPPERS: [i32; 5] = [36881, 2717, 24071, 2716, 22422];
pub const HOPPER_CONTROLS: [i32; 5] = [2718, 2721, 24072, 2720, 22424];
pub const FLOUR_BINS: [i32; 6] = [1782, 5792, 22420, 22421, 24070, 36878];
pub const MILL_VARP: i32 = 695;
pub const MILL_ANIMATION: i32 = 3571;
/// `Sounds.GIANT_ROC_APPROACHES_3189`.
pub const MILL_SOUND: i32 = 3189;
pub const HOPPER: &str = "milling:hopper";
pub const MILLED_GRAIN: &str = "milling:grain";
pub const MILLED_SWEETCORN: &str = "milling:sweetcorn";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A `PickingPlant` constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plant {
    pub name: &'static str,
    pub object: i32,
    pub reward: i32,
    pub respawn: i32,
}
const fn plant(name: &'static str, object: i32, reward: i32, respawn: i32) -> Plant {
    Plant {
        name,
        object,
        reward,
        respawn,
    }
}
/// `PickingPlant.values()`, in order.
pub const PLANTS: [Plant; 63] = [
    plant("POTATO", 312, 1942, 30),
    plant("WHEAT_0", 313, 1947, 30),
    plant("WHEAT_1", 5583, 1947, 30),
    plant("WHEAT_2", 5584, 1947, 30),
    plant("WHEAT_3", 5585, 1947, 30),
    plant("WHEAT_4", 15506, 1947, 30),
    plant("WHEAT_5", 15507, 1947, 30),
    plant("WHEAT_6", 15508, 1947, 30),
    plant("WHEAT_7", 22300, 1947, 30),
    plant("WHEAT_8", 22473, 1947, 30),
    plant("WHEAT_9", 22474, 1947, 30),
    plant("WHEAT_10", 22475, 1947, 30),
    plant("WHEAT_11", 22476, 1947, 30),
    plant("CABBAGE_0", 1161, 1965, 30),
    plant("CABBAGE_1", 11494, 1967, 30),
    plant("CABBAGE_2", 22301, 1965, 30),
    plant("NETTLES_0", 1181, 4241, 30),
    plant("NETTLES_1", 5253, 4241, 30),
    plant("NETTLES_2", 5254, 4241, 30),
    plant("NETTLES_3", 5255, 4241, 30),
    plant("NETTLES_4", 5256, 4241, 30),
    plant("NETTLES_5", 5257, 4241, 30),
    plant("NETTLES_6", 5258, 4241, 30),
    plant("PINEAPPLE_PLANT_0", 1408, 2114, 30),
    plant("PINEAPPLE_PLANT_1", 1409, 2114, 30),
    plant("PINEAPPLE_PLANT_2", 1410, 2114, 30),
    plant("PINEAPPLE_PLANT_3", 1411, 2114, 30),
    plant("PINEAPPLE_PLANT_4", 1412, 2114, 30),
    plant("PINEAPPLE_PLANT_5", 1413, 2114, 30),
    plant("PINEAPPLE_PLANT_6", 4827, 2114, 30),
    plant("BANANA_TREE_0", 2073, 1963, 2074),
    plant("BANANA_TREE_1", 2074, 1963, 2075),
    plant("BANANA_TREE_2", 2075, 1963, 2076),
    plant("BANANA_TREE_3", 2076, 1963, 2077),
    plant("BANANA_TREE_4", 2077, 1963, 2078),
    plant("BANANA_TREE_5", 12606, 1963, 2079),
    plant("BANANA_TREE_6", 12607, 1963, 2080),
    plant("FLAX", 2646, 1779, 30),
    plant("ONION_0", 3366, 1957, 30),
    plant("ONION_1", 5538, 1957, 30),
    plant("FUNGI_ON_LOG", 3509, 2970, -1),
    plant("BUDDING_BRANCH", 3511, 2972, -1),
    plant("GOLDEN_PEAR_BUSH", 3513, 2974, -1),
    plant("GLOWING_FUNGUS_0", 4932, 4075, 30),
    plant("GLOWING_FUNGUS_1", 4933, 4075, 30),
    plant("BLACK_MUSHROOMS", 6311, 4620, 30),
    plant("KELP", 12478, 7516, 30),
    plant("RED_BANANA_TREE", 12609, 7572, 30),
    plant("BUSH", 12615, 7573, 30),
    plant("RED_FLOWERS", 15846, 8938, 30),
    plant("BLUE_FLOWERS", 15872, 8936, 30),
    plant("HARDY_GOUTWEED", 18855, 3261, 30),
    plant("HERBS_0", 21668, 199, 30),
    plant("HERBS_1", 21669, 201, 30),
    plant("HERBS_2", 21670, 203, 30),
    plant("HERBS_3", 21671, 205, 30),
    plant("FEVER_GRASS", 29113, 12574, 30),
    plant("LAVENDER", 29114, 12572, 30),
    plant("TANSYMUM", 29115, 12576, 30),
    plant("PRIMWEED", 29116, 12588, 30),
    plant("STINKBLOOM", 29117, 12590, 30),
    plant("TROLLWEISS_FLOWERS", 5006, 4086, 30),
    plant("HOLLOW_LOG", 37830, 10968, 30),
];
/// `PickingPlant.forId(objectId)`.
pub fn plant_for(object: i32) -> Option<&'static Plant> {
    PLANTS.iter().find(|p| p.object == object)
}
/// FieldPickingPlugin's registrations: each plant's "option:pick", then
/// the budding branch's "option:take-cutting".
pub fn picking_options() -> Vec<(i32, &'static str)> {
    let mut options: Vec<_> = PLANTS.iter().map(|p| (p.object, "option:pick")).collect();
    options.push((CUTTING_ID, "option:take-cutting"));
    options
}

/// One of MillingListener's four handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mill {
    /// `defineInteraction(SCENERY, HOPPER_CONTROLS, "operate", "pull")`.
    Controls,
    /// `defineInteraction(SCENERY, FLOUR_BINS, "empty")`.
    Bin,
    /// `onUseWith(SCENERY, [GRAIN, SWEETCORN], *HOPPERS)`.
    Hopper,
    /// `onUseWith(SCENERY, EMPTY_POT, *FLOUR_BINS)`.
    PotOnBin,
}
impl Mill {
    /// The Kotlin lambda's class.
    pub fn class(self) -> &'static str {
        match self {
            Self::Controls => "content.global.handlers.scenery.MillingListener$defineListeners$1",
            Self::Bin => "content.global.handlers.scenery.MillingListener$defineListeners$2",
            Self::Hopper => "content.global.handlers.scenery.MillingListener$defineListeners$3",
            Self::PotOnBin => "content.global.handlers.scenery.MillingListener$defineListeners$4",
        }
    }
}
/// One `defineInteraction` registration: handler, ids, options, persistent
/// and allowed distance.
pub type MillInteraction = (Mill, &'static [i32], &'static [&'static str], bool, i32);
/// `defineInteraction`'s registrations (persistent and distance are the
/// defaults, false and 1).
pub const MILL_INTERACTIONS: [MillInteraction; 2] = [
    (
        Mill::Controls,
        &HOPPER_CONTROLS,
        &["operate", "pull"],
        false,
        1,
    ),
    (Mill::Bin, &FLOUR_BINS, &["empty"], false, 1),
];
/// `onUseWith`'s registrations: handler, used ids and the scenery.
pub const MILL_USES: [(Mill, &[i32], &[i32]); 2] = [
    (Mill::Hopper, &[GRAIN, SWEETCORN], &HOPPERS),
    (Mill::PotOnBin, &[EMPTY_POT], &FLOUR_BINS),
];

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// A scenery node.
    type Scenery: Clone;

    /// `player.getInventory().getAmount(item)`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().contains(id, amount)` (and `containsItem`).
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(item)`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(item)`.
    fn add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().hasSpaceFor(item)`.
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().freeSlot()`.
    fn free_slot(&mut self) -> Result<i32>;
    /// `player.getEquipment().get(slot)`: the item's id.
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `Item.getName()` and `getItemName(id)` (not recorded).
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `sendMessage` and `PacketDispatch.sendMessage`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `playAudio(player, id, delay, loops)`.
    fn audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()>;
    /// `setVarp(player, index, value, save)`.
    fn varp(&mut self, index: i32, value: i32, save: bool) -> Result<()>;
    /// `player.getAttribute(key, default)` of an integer attribute.
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32>;
    /// `player.setAttribute(key, value)`.
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()>;
    /// `AchievementDiaryManager.hasCompletedTask(type, level, index)`.
    fn has_completed_task(&mut self, diary: i32, level: i32, index: i32) -> Result<bool>;
    /// `finishTask(player, type, level, index)`.
    fn finish_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()>;
    /// `player.getLocation().getRegionId()`.
    fn region_id(&mut self) -> Result<i32>;
    /// SoftclayPlugin's `SkillDialogueHandler(player, ONE_OPTION, SOFT_CLAY)
    /// {..}.open()` with the event's two items.
    fn open_clay_dialogue(&mut self, event: ClayEvent) -> Result<()>;
    /// `player.getPulseManager().run(new Pulse(2, player) {..})`.
    fn run_clay_pulse(&mut self, pulse: ClayPulse) -> Result<()>;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `node.getId()` (not recorded).
    fn scenery_id(&mut self, node: &Self::Scenery) -> i32;
    fn is_active(&mut self, node: &Self::Scenery) -> Result<bool>;
    fn set_active(&mut self, node: &Self::Scenery, active: bool) -> Result<()>;
    fn charge(&mut self, node: &Self::Scenery) -> Result<i32>;
    fn set_charge(&mut self, node: &Self::Scenery, charge: i32) -> Result<()>;
    /// `node.transform(id)`.
    fn transform(&mut self, node: &Self::Scenery, id: i32) -> Result<Self::Scenery>;
    /// `SceneryBuilder.replace(remove, construct[, restoreTicks])`.
    fn replace(
        &mut self,
        remove: &Self::Scenery,
        construct: &Self::Scenery,
        ticks: Option<i32>,
    ) -> Result<()>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.animate(new Animation(id))`.
    fn player_animate(&mut self, id: i32) -> Result<()>;
    /// `animate(entity, animation)`: `entity.animator.animate(animation)`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.dispatch(new ResourceProducedEvent(id, amount, node, -1))`.
    fn resource_produced(&mut self, id: i32, amount: i32, node: &Self::Scenery) -> Result<()>;
    /// `player.getImpactHandler().manualHit(player, hit, POISON)`.
    fn poison_hit(&mut self, hit: i32) -> Result<()>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `GameWorld.getPulser().submit(new Pulse(1, player) {..})`.
    fn submit_pick(&mut self, pulse: PickPulse<Self::Scenery>) -> Result<()>;
}

fn name<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<String> {
    h.item_name(id)?.ok_or(Error::Null)
}

/// `RandomFunction.random(maxValue)`.
fn random<H: Host + ?Sized>(h: &mut H, max: i32) -> Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    h.next_int(max)
}
/// `RandomFunction.random(a, b)`.
fn random_between<H: Host + ?Sized>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = (b.wrapping_sub(a)).wrapping_abs();
    Ok(a.min(b) + if n == 0 { 0 } else { random(h, n)? })
}

/// A `NodeUsageEvent`'s used item and the item it was used with (a null
/// node is `None`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClayEvent {
    pub used: Option<i32>,
    pub with: Option<i32>,
}

/// `SoftclayPlugin.handle(event)`.
pub fn softclay_handle<H: Host + ?Sized>(h: &mut H, event: ClayEvent) -> Result<bool> {
    if h.amount(CLAY)? == 1 {
        softclay_create(h, event)?;
    } else {
        h.open_clay_dialogue(event)?;
    }
    Ok(true)
}

/// The dialogue's `create(amount, index)`: the pulse on the pulse manager.
pub fn softclay_dialogue_create<H: Host + ?Sized>(
    h: &mut H,
    event: ClayEvent,
    amount: i32,
) -> Result<()> {
    h.run_clay_pulse(ClayPulse {
        event,
        amount,
        count: 0,
    })
}

/// The dialogue's `getAll(index)`: the clay held.
pub fn softclay_dialogue_get_all<H: Host + ?Sized>(h: &mut H) -> Result<i32> {
    h.amount(CLAY)
}

/// `new Pulse(2, player) {..}` of the dialogue's `create`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClayPulse {
    pub event: ClayEvent,
    pub amount: i32,
    pub count: i32,
}
impl ClayPulse {
    pub const DELAY: i32 = 2;
    /// `pulse()`: whether the pulse is done.
    pub fn pulse<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if !softclay_create(h, self.event)? {
            return Ok(true);
        }
        self.count += 1;
        Ok(self.count >= self.amount)
    }
}

/// `SoftclayPlugin.create(player, event)`.
fn softclay_create<H: Host + ?Sized>(h: &mut H, event: ClayEvent) -> Result<bool> {
    let mut chosen = None;
    for (water, empty) in [WATERS[1], WATERS[0], WATERS[2]] {
        // `event.getUsedItem().getId() == water || event.getBaseItem().getId() == water`.
        let used = event.used.ok_or(Error::Null)?;
        if used == water || event.with.ok_or(Error::Null)? == water {
            chosen = Some((water, empty));
        }
    }
    if !h.contains(CLAY, 1)? {
        return Ok(false);
    }
    // `Objects.requireNonNull(removeItem)`.
    let (water, empty) = chosen.ok_or(Error::Null)?;
    if !h.contains(water, 1)? {
        return Ok(false);
    }
    h.remove(water, 1)?;
    h.remove(CLAY, 1)?;
    h.message(SOFTCLAY_MESSAGE)?;
    h.add(SOFT_CLAY, 1)?;
    h.add(empty, 1)?;
    if !h.has_completed_task(LUMBRIDGE, 0, 6)? && h.region_id()? == LUMBRIDGE_REGION {
        h.finish_task(LUMBRIDGE, 0, 6)?;
    }
    Ok(true)
}

/// `FieldPickingPlugin.handle(player, node, option)`.
pub fn pick<H: Host + ?Sized>(h: &mut H, object: &H::Scenery) -> Result<bool> {
    let delay = h.attribute(PICK_DELAY, -1)?;
    if delay > h.ticks()? {
        return Ok(true);
    }
    let id = h.scenery_id(object);
    let Some(plant) = plant_for(id) else {
        return Ok(false);
    };
    if !h.is_active(object)? {
        return Ok(true);
    }
    let reward = if plant.name == "POTATO" && random(h, 10)? == 0 {
        5318
    } else {
        plant.reward
    };
    if !h.has_space_for(reward, 1)? {
        h.message("Not enough space in your inventory!")?;
        return Ok(true);
    }
    if h.free_slot()? == -1 {
        return Ok(true);
    }
    h.lock(1)?;
    let flax = plant.name == "FLAX";
    let ticks = h.ticks()?;
    h.set_attribute(PICK_DELAY, ticks.wrapping_add(if flax { 2 } else { 3 }))?;
    h.player_animate(PICK_ANIMATION)?;
    h.audio(PICK_SOUND, 30, 1)?;
    h.resource_produced(reward, 1, object)?;
    if plant.name.starts_with("NETTLES") {
        let stung = match h.equipment_get(SLOT_HANDS)? {
            None => true,
            Some(_) => match h.equipment_get(SLOT_HANDS)? {
                None => false,
                Some(_) => {
                    let worn = h.equipment_get(SLOT_HANDS)?.ok_or(Error::Null)?;
                    !name(h, worn)?.contains("glove")
                }
            },
        };
        if stung {
            h.message("You have been stung by the nettles!")?;
            h.poison_hit(6)?;
            return Ok(true);
        }
    }
    if plant.respawn != -1 && !flax {
        h.set_active(object, false)?;
    }
    h.submit_pick(PickPulse {
        plant,
        reward,
        object: object.clone(),
    })?;
    Ok(true)
}

/// `new Pulse(1, player) {..}` of FieldPickingPlugin's handle, on the world
/// pulser.
#[derive(Debug, Clone)]
pub struct PickPulse<S> {
    pub plant: &'static Plant,
    pub reward: i32,
    pub object: S,
}
impl<S: Clone> PickPulse<S> {
    pub const DELAY: i32 = 1;
    /// `pulse()`: whether the pulse is done (always, after one run).
    pub fn pulse<H: Host<Scenery = S> + ?Sized>(&self, h: &mut H) -> Result<bool> {
        let (plant, object) = (self.plant, &self.object);
        if !h.add(self.reward, 1)? {
            h.message("Not enough space in your inventory!")?;
            return Ok(true);
        }
        if plant.name == "FLAX" {
            flax_pick(h, object, plant)?;
            return Ok(true);
        }
        let banana = plant.name.starts_with("BANANA");
        let mut full = None;
        if plant.name == "BANANA_TREE_4" {
            let made = h.transform(object, 2073)?;
            h.replace(object, &made, None)?;
            full = Some(made);
        }
        let bloom = matches!(
            plant.name,
            "FUNGI_ON_LOG" | "BUDDING_BRANCH" | "GOLDEN_PEAR_BUSH"
        );
        if bloom {
            let id = h.scenery_id(object);
            let made = h.transform(object, id - 1)?;
            h.replace(object, &made, None)?;
        }
        if !bloom {
            let remove = if plant.name == "BANANA_TREE_4" {
                full.clone().ok_or(Error::Null)?
            } else {
                object.clone()
            };
            let construct = h.transform(object, if banana { plant.respawn } else { 0 })?;
            let ticks = if banana { 300 } else { plant.respawn };
            h.replace(&remove, &construct, Some(ticks))?;
        }
        if plant.name.starts_with("NETTLES") {
            h.message("You pick a handful of nettles.")?;
        } else if plant.name.starts_with("GLOWING") {
            h.message("You pull the fungus from the water, it is very cold to the touch.")?;
        } else {
            let reward = name(h, self.reward)?.to_lowercase();
            h.message(&format!("You pick a {reward}."))?;
        }
        Ok(true)
    }
}

/// `FieldPickingPlugin.handleFlaxPick(player, object, plant)`.
fn flax_pick<H: Host + ?Sized>(h: &mut H, object: &H::Scenery, plant: &Plant) -> Result<()> {
    let charge = h.charge(object)?;
    h.audio(PICK_SOUND, 0, 1)?;
    h.message("You pick some flax.")?;
    if charge > 1000 + random_between(h, 2, 8)? {
        h.set_active(object, false)?;
        h.set_charge(object, 1000)?;
        let empty = h.transform(object, 0)?;
        h.replace(object, &empty, Some(plant.respawn))?;
        return Ok(());
    }
    h.set_charge(object, charge.wrapping_add(1))
}

fn attribute<H: Host + ?Sized>(h: &mut H, key: &str) -> Result<i32> {
    h.attribute(key, 0)
}

/// MillingListener's handlers: `used` is the used item of a use-with.
pub fn mill<H: Host + ?Sized>(h: &mut H, handler: Mill, used: Option<i32>) -> Result<bool> {
    match handler {
        Mill::Controls => use_hopper_control(h)?,
        Mill::Bin | Mill::PotOnBin => fill_pot(h)?,
        Mill::Hopper => fill_hopper(h, used.ok_or(Error::Null)?)?,
    }
    Ok(true)
}

/// `useHopperControl(player)`.
fn use_hopper_control<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.animate(MILL_ANIMATION)?;
    let contents = attribute(h, HOPPER)?;
    if contents == 0 {
        return h.message("You operate the empty hopper. Nothing interesting happens.");
    }
    h.set_attribute("/save:milling:hopper", 0)?;
    match contents {
        GRAIN => {
            let grain = attribute(h, MILLED_GRAIN)?.wrapping_add(1);
            let cap = 30i32.wrapping_sub(attribute(h, MILLED_SWEETCORN)?);
            h.set_attribute("/save:milling:grain", grain.min(cap))?;
            h.message("You operate the hopper. The grain slides down the chute.")?;
        }
        SWEETCORN => {
            let corn = attribute(h, MILLED_SWEETCORN)?.wrapping_add(1);
            let cap = 30i32.wrapping_sub(attribute(h, MILLED_GRAIN)?);
            h.set_attribute("/save:milling:sweetcorn", corn.min(cap))?;
            h.message("You operate the hopper. The sweetcorn slides down the chute.")?;
        }
        _ => {}
    }
    h.audio(MILL_SOUND, 0, 1)?;
    h.varp(MILL_VARP, 1, true)
}

/// `fillHopper(player, used)`.
fn fill_hopper<H: Host + ?Sized>(h: &mut H, used: i32) -> Result<()> {
    if attribute(h, HOPPER)? == 0 && h.remove(used, 1)? {
        h.set_attribute("/save:milling:hopper", used)?;
        let used = name(h, used)?.to_lowercase();
        return h.message(&format!("You put the {used} in the hopper."));
    }
    let contents = attribute(h, HOPPER)?;
    let contents = name(h, contents)?.to_lowercase();
    h.message(&format!("There is already {contents} in the hopper."))
}

/// `fillPot(player)`.
fn fill_pot<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    if !h.contains(EMPTY_POT, 1)? {
        return h.message("I need an empty pot to hold the flour in.");
    }
    if h.remove(EMPTY_POT, 1)? {
        if attribute(h, MILLED_SWEETCORN)? > 0 {
            let left = attribute(h, MILLED_SWEETCORN)?.wrapping_sub(1);
            h.set_attribute("/save:milling:sweetcorn", left)?;
            if h.add(POT_OF_CORNFLOUR, 1)? {
                let text = if attribute(h, MILLED_SWEETCORN)? > 0 {
                    "You fill a pot with cornflour from the bin."
                } else {
                    "You fill a pot with the last of the cornflour in the bin."
                };
                h.message(text)?;
            }
        } else if attribute(h, MILLED_GRAIN)? > 0 {
            let left = attribute(h, MILLED_GRAIN)?.wrapping_sub(1);
            h.set_attribute("/save:milling:grain", left)?;
            if h.add(POT_OF_FLOUR, 1)? {
                let text = if attribute(h, MILLED_GRAIN)? > 0 {
                    "You fill a pot with flour from the bin."
                } else {
                    "You fill a pot with the last of the flour in the bin."
                };
                h.message(text)?;
            }
        }
        if attribute(h, MILLED_SWEETCORN)?.wrapping_add(attribute(h, MILLED_GRAIN)?) <= 0 {
            h.varp(MILL_VARP, 0, true)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plant_table_is_the_pinned_one() {
        assert_eq!(PLANTS.len(), 63);
        assert_eq!(plant_for(2646).map(|p| p.name), Some("FLAX"));
        assert!(plant_for(1).is_none());
        assert_eq!(picking_options().len(), 64);
    }
}
