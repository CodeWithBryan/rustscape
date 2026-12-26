//! Gertrude's Cat's content outside its quest class and dialogues: the
//! pinned GCItemOnCat (the milk, the doogle sardine, a raw sardine and the
//! kittens on Fluffs, with the kittens' pulse), LumberYardCratePlugin (the
//! crates' and the kittens' "search", the fence's "squeeze-under"),
//! FluffNPC and LumberKittenNPC (their `isHidden`, the kittens' tick),
//! SeasonedSardinePlugin (doogle leaves on a raw sardine) and
//! DoogleLeafInteraction (picking the leaves). The quest class is
//! `world::content::varrock::gertrudes_cat` (the quests corpus); the
//! dialogues are the content kit's (`world::content::varrock`).
//!
//! GertrudeCatUsePlugin (a UseWithHandler on Fluffs for the same four items)
//! is not ported: InteractionListeners run before UseWithHandler, so
//! GCItemOnCat answers every use it would (docs/gertrudes-cat.md).
//!
//! Differential corpus: `fixtures/gertrudes-cat` (oracle/gertrudes-cat),
//! replayed by `tests/gertrudes_cat.rs` over this module with the oracle's
//! declared state. Every outside call is a [`Host`] method.

pub const ITEM_ON_CAT_CLASS: &str = "content.global.handlers.item.withnpc.GCItemOnCat";
pub const CRATE_CLASS: &str = "content.region.misthalin.varrock.handlers.LumberYardCratePlugin";
pub const FLUFF_CLASS: &str = "content.region.misthalin.varrock.quest.gertrude.FluffNPC";
pub const KITTEN_CLASS: &str = "content.region.misthalin.varrock.quest.gertrude.LumberKittenNPC";
pub const SARDINE_CLASS: &str = "content.global.handlers.item.withitem.SeasonedSardinePlugin";
pub const DOOGLE_CLASS: &str = "content.global.handlers.scenery.DoogleLeafInteraction";

/// `NPCs.GERTRUDES_CAT_2997`: Fluffs in the lumber yard.
pub const FLUFFS: i32 = 2997;
/// LumberKittenNPC's id: the kittens among the crates.
pub const LUMBER_KITTEN: i32 = 767;
/// The kitten GCItemOnCat's pulse makes.
pub const PULSE_KITTEN: i32 = 761;
pub const CRATE: i32 = 2620;
pub const FENCE: i32 = 31149;
pub const DOOGLE_BUSH: i32 = 31155;
pub const BUCKET_OF_MILK: i32 = 1927;
pub const BUCKET: i32 = 1925;
pub const DOOGLE_SARDINE: i32 = 1552;
pub const RAW_SARDINE: i32 = 327;
pub const DOOGLE_LEAVES: i32 = 1573;
pub const KITTENS: i32 = 13236;
/// GCItemOnCat's `BEND_DOWN`.
pub const BEND_DOWN: i32 = 827;
/// LumberYardCratePlugin's squeeze-under animation.
pub const SQUEEZE: i32 = 9221;
/// `UseWithHandler.ITEM_TYPE`.
pub const ITEM_TYPE: i32 = 0;
/// `IntType.NPC.ordinal` and `IntType.SCENERY.ordinal`.
pub const NPC_TYPE: i32 = 2;
pub const SCENERY_TYPE: i32 = 1;
pub const HIDE_FLUFF: &str = "hidefluff";
pub const FIND_KITTEN: &str = "findkitten";
/// Where the pulse walks Fluffs and the kitten: `Location(3310, 3510, 1)`.
pub const HOME: Loc = [3310, 3510, 1];
/// The use-with pairs GCItemOnCat registers, in order (each on Fluffs).
pub const USES: [i32; 4] = [BUCKET_OF_MILK, DOOGLE_SARDINE, RAW_SARDINE, KITTENS];

pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The classes of this content, in the class scan's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    ItemOnCat,
    Crate,
    Fluff,
    Kitten,
    Sardine,
    Doogle,
}
impl Class {
    pub const ALL: [Class; 6] = [
        Class::ItemOnCat,
        Class::Crate,
        Class::Fluff,
        Class::Kitten,
        Class::Sardine,
        Class::Doogle,
    ];
    pub fn class(self) -> &'static str {
        match self {
            Class::ItemOnCat => ITEM_ON_CAT_CLASS,
            Class::Crate => CRATE_CLASS,
            Class::Fluff => FLUFF_CLASS,
            Class::Kitten => KITTEN_CLASS,
            Class::Sardine => SARDINE_CLASS,
            Class::Doogle => DOOGLE_CLASS,
        }
    }
    pub fn simple_name(self) -> &'static str {
        let class = self.class();
        &class[class.rfind('.').map_or(0, |i| i + 1)..]
    }
    pub fn of_simple_name(name: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.simple_name() == name)
    }
    pub fn of_class(name: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == name)
    }
}

/// A node a handler receives.
#[derive(Clone, Debug)]
pub enum Node<N, O> {
    Npc(N),
    Scenery(O),
}

/// What the content asks of the world. Each call is one recorded call of
/// the oracle's adapters, in the same order.
pub trait Host {
    type P: Clone;
    type N: Clone;
    type O: Clone;

    // The registrations.
    /// `onUseWith(IntType.NPC, used, with) { ... }`.
    fn on_use_with_npc(&mut self, used: i32, with: i32) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers().put(key, this)`.
    fn npc_handler(&mut self, id: i32, key: &str) -> Result<()>;
    /// `SceneryDefinition.forId(id).getHandlers().put(key, this)`.
    fn scenery_handler(&mut self, id: i32, key: &str) -> Result<()>;
    /// `AbstractNPC.newInstance`: the class's ids registered.
    fn abstract_npc(&mut self, class: Class, ids: &[i32]) -> Result<()>;
    /// `UseWithHandler.addHandler(id, type, this)` with its allowed nodes.
    fn use_handler(&mut self, id: i32, kind: i32, allowed: &[i32]) -> Result<()>;
    /// `defineInteraction(type, ids, options...)` with its defaults
    /// (`persistent` false, `allowedDistance` 1).
    fn define_interaction(&mut self, kind: i32, ids: &[i32], option: &str) -> Result<()>;

    // The player.
    /// `player.getLocation()`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `quest.getStage(player)` (GERTRUDES_CAT).
    fn quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// `quest.setStage(player, stage)`: the repository's monotonic setStage.
    fn set_quest_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    /// ContentAPI `getQuestStage(player, GERTRUDES_CAT)`.
    fn api_quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// ContentAPI `setQuestStage(player, GERTRUDES_CAT, stage)`.
    fn api_set_quest_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    /// `player.getInventory().remove(item)`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(item)`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().containsItem(item)`.
    fn contains_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `player.getBank().containsItem(item)`.
    fn bank_contains_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().freeSlots()`.
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn dispatch_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(text)`.
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `player.getAttribute(key, false)`.
    fn attribute_bool(&mut self, p: &Self::P, key: &str) -> Result<bool>;
    /// `player.getAttribute(key, 0L)`.
    fn attribute_long(&mut self, p: &Self::P, key: &str) -> Result<i64>;
    /// `player.setAttribute(key, true)`.
    fn set_attribute_bool(&mut self, p: &Self::P, key: &str, value: bool) -> Result<()>;
    /// `player.setAttribute(key, value)` of a Long.
    fn set_attribute_long(&mut self, p: &Self::P, key: &str, value: i64) -> Result<()>;
    /// ContentAPI `animate(player, id)`.
    fn api_animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `ForceMovement.run(player, start, destination, Animation.create(id))`.
    fn force_movement(&mut self, p: &Self::P, start: Loc, destination: Loc, id: i32) -> Result<()>;

    // The world.
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn random_next_int(&mut self, bound: i32) -> Result<i32>;
    /// `System.currentTimeMillis()`.
    fn millis(&mut self) -> Result<i64>;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `Pulser.submit(pulse)` of the kittens' pulse (delay 1).
    fn submit(&mut self, pulse: KittensPulse<Self::P, Self::N>) -> Result<()>;

    // NPCs.
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Self::N>;
    /// `npc.init()`.
    fn npc_init(&mut self, n: &Self::N) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, n: &Self::N) -> Result<()>;
    /// `entity.face(other)`.
    fn npc_face(&mut self, n: &Self::N, other: &Self::N) -> Result<()>;
    /// `entity.sendChat(text)` of an NPC.
    fn npc_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    /// `Pathfinder.find(npc, destination).walk(npc)`.
    fn npc_walk(&mut self, n: &Self::N, destination: Loc) -> Result<()>;
    /// `setWalks(false)` of LumberKittenNPC's init.
    fn npc_set_walks(&mut self, n: &Self::N, walks: bool) -> Result<()>;
}

/// `RandomFunction.random(a, b)`: `min(a, b) + random(|b - a|)`, the
/// latter 0 for a non-positive bound.
pub fn random<H: Host>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    let r = if n <= 0 { 0 } else { h.random_next_int(n)? };
    Ok(a.min(b).wrapping_add(r))
}

/// The class scan's registration of one class.
pub fn define<H: Host>(h: &mut H, class: Class) -> Result<()> {
    match class {
        // `defineListeners`: the four use-with pairs on Fluffs.
        Class::ItemOnCat => {
            for used in USES {
                h.on_use_with_npc(used, FLUFFS)?;
            }
        }
        Class::Crate => {
            h.npc_handler(LUMBER_KITTEN, "option:search")?;
            h.scenery_handler(CRATE, "option:search")?;
            h.scenery_handler(FENCE, "option:squeeze-under")?;
        }
        Class::Fluff => h.abstract_npc(class, &[FLUFFS])?,
        Class::Kitten => h.abstract_npc(class, &[LUMBER_KITTEN])?,
        Class::Sardine => h.use_handler(DOOGLE_LEAVES, ITEM_TYPE, &[RAW_SARDINE])?,
        Class::Doogle => h.define_interaction(SCENERY_TYPE, &[DOOGLE_BUSH], "pick-leaf")?,
    }
    Ok(())
}

/// GCItemOnCat's use-with handlers: `used` on Fluffs (`with`). Each
/// answers true.
pub fn item_on_cat<H: Host>(h: &mut H, p: &H::P, used: i32, with: &H::N) -> Result<bool> {
    match used {
        BUCKET_OF_MILK => {
            if h.api_quest_stage(p)? == 20 && h.remove(p, used, 1)? {
                h.add(p, BUCKET, 1)?;
                h.api_animate(p, BEND_DOWN)?;
                h.npc_chat(with, "Mew!")?;
                h.api_set_quest_stage(p, 30)?;
            }
        }
        DOOGLE_SARDINE => {
            if h.api_quest_stage(p)? == 30 && h.remove(p, used, 1)? {
                h.api_animate(p, BEND_DOWN)?;
                h.npc_chat(with, "Mew!")?;
                h.api_set_quest_stage(p, 40)?;
            }
        }
        RAW_SARDINE => h.api_send_message(p, "The cat doesn't seem interested in that.")?,
        KITTENS => {
            if h.remove(p, used, 1)? {
                h.api_set_quest_stage(p, 60)?;
                // The object's `kitten` property: made with the pulse.
                let at = h.location(p)?;
                let kitten = h.npc_create(PULSE_KITTEN, at)?;
                let pulse = KittensPulse {
                    count: 0,
                    kitten,
                    fluffs: with.clone(),
                    player: p.clone(),
                };
                h.submit(pulse)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// GCItemOnCat's `object : Pulse(1)`: the kitten and Fluffs purr and walk
/// home, and after five more runs the kitten goes and Fluffs hides from the
/// player for a minute.
#[derive(Clone, Debug)]
pub struct KittensPulse<P, N> {
    pub count: i32,
    pub kitten: N,
    pub fluffs: N,
    pub player: P,
}
impl<P: Clone, N: Clone> KittensPulse<P, N> {
    /// `pulse()`: true when it is done.
    pub fn pulse<H: Host<P = P, N = N>>(&mut self, h: &mut H) -> Result<bool> {
        match self.count {
            0 => {
                h.npc_init(&self.kitten)?;
                h.npc_face(&self.kitten, &self.fluffs)?;
                h.npc_face(&self.fluffs, &self.kitten)?;
                h.npc_chat(&self.fluffs, "Pur...")?;
                h.npc_chat(&self.kitten, "Pur...")?;
                h.npc_walk(&self.fluffs, HOME)?;
                h.npc_walk(&self.kitten, HOME)?;
            }
            5 => {
                h.npc_clear(&self.kitten)?;
                let until = h.millis()?.wrapping_add(60000);
                h.set_attribute_long(&self.player, HIDE_FLUFF, until)?;
            }
            _ => {}
        }
        self.count += 1;
        Ok(self.count == 6)
    }
}

/// LumberYardCratePlugin's `handle(player, node, option)`: true.
pub fn crate_option<H: Host>(
    h: &mut H,
    p: &H::P,
    node: &Node<H::N, H::O>,
    at: Option<Loc>,
    option: &str,
) -> Result<bool> {
    match option {
        "squeeze-under" => {
            // `start = node.getLocation()`, then the two x reads.
            let x = h.location(p)?[0];
            let fence = at.ok_or(Error::Null)?;
            let mut start = fence;
            let dest;
            if x > fence[0] {
                start = [3296, 3498, 0];
                dest = [3295, 3498, 0];
            } else {
                dest = [3296, 3498, 0];
            }
            h.force_movement(p, start, dest, SQUEEZE)?;
        }
        "search" => {
            if h.quest_stage(p)? == 50
                && !h.contains_item(p, KITTENS, 1)?
                && !h.bank_contains_item(p, KITTENS, 1)?
            {
                h.set_quest_stage(p, 40)?;
            }
            if matches!(node, Node::Npc(_)) {
                h.dispatch_message(p, "You search the crate.")?;
                h.dispatch_message(p, "You find nothing.")?;
            }
            if h.quest_stage(p)? == 40 {
                if h.attribute_bool(p, FIND_KITTEN)? && h.free_slots(p)? > 0 {
                    h.set_quest_stage(p, 50)?;
                    let text = "You find a kitten! You carefully place it in your backpack.";
                    h.send_dialogue(p, text)?;
                    h.add(p, KITTENS, 1)?;
                    return Ok(true);
                }
                h.dispatch_message(p, "You search the crate.")?;
                h.dispatch_message(p, "You find nothing.")?;
                if random(h, 0, 3)? == 1 {
                    h.dispatch_message(p, "You can hear kittens mewing close by...")?;
                    h.set_attribute_bool(p, FIND_KITTEN, true)?;
                }
            } else {
                h.dispatch_message(p, "You search the crate.")?;
                h.dispatch_message(p, "You find nothing.")?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// FluffNPC's `isHidden(player)`.
pub fn fluff_hidden<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    if h.quest_stage(p)? < 20 {
        return Ok(true);
    }
    let until = h.attribute_long(p, HIDE_FLUFF)?;
    Ok(until > h.millis()?)
}

/// LumberKittenNPC's fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kitten {
    pub hidden: bool,
    pub next_speak: i32,
    pub hide_delay: i32,
}
impl Default for Kitten {
    fn default() -> Self {
        Kitten {
            hidden: true,
            next_speak: 0,
            hide_delay: 0,
        }
    }
}
impl Kitten {
    /// `init()`'s own part: `setWalks(false)` (then NPC's init).
    pub fn init<H: Host>(&mut self, h: &mut H, n: &H::N) -> Result<()> {
        h.npc_set_walks(n, false)
    }
    /// `tick()`'s own part (then NPC's tick).
    pub fn tick<H: Host>(&mut self, h: &mut H, n: &H::N) -> Result<()> {
        if self.next_speak < h.ticks()? {
            self.hidden = false;
            let now = h.ticks()?;
            self.next_speak = now.wrapping_add(random(h, 10, 40)?);
            self.hide_delay = h.ticks()?.wrapping_add(4);
            h.npc_chat(n, "Mew!")?;
        }
        if self.hide_delay < h.ticks()? {
            self.hidden = true;
            let rand = random(h, 20, 40)?;
            self.hide_delay = h.ticks()?.wrapping_add(rand);
            self.next_speak = h.ticks()?.wrapping_add(rand);
        }
        Ok(())
    }
    /// `isHidden(player)`.
    pub fn hidden<H: Host>(&self, h: &mut H, p: &H::P) -> Result<bool> {
        if self.hidden {
            return Ok(true);
        }
        if h.quest_stage(p)? < 20 || h.quest_stage(p)? > 50 {
            return Ok(true);
        }
        Ok(false)
    }
}

/// SeasonedSardinePlugin's `handle(event)`: the used item and the base
/// item removed, then the line and the seasoned sardine; true.
pub fn sardine<H: Host>(h: &mut H, p: &H::P, used: (i32, i32), with: (i32, i32)) -> Result<bool> {
    if h.remove(p, used.0, used.1)? && h.remove(p, with.0, with.1)? {
        h.send_dialogue(p, "You rub the doogle leaves over the sardine.")?;
        h.add(p, DOOGLE_SARDINE, 1)?;
    }
    Ok(true)
}

/// DoogleLeafInteraction's `handleDoogle(player, node, state)`: true.
pub fn doogle<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    if !h.add(p, DOOGLE_LEAVES, 1)? {
        h.api_send_message(p, "You don't have enough space in your inventory.")?;
        return Ok(true);
    }
    h.api_send_message(p, "You pick some doogle leaves.")?;
    Ok(true)
}
