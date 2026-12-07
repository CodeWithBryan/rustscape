//! `SlayerRewardPlugin` (the reward interfaces 161, 163 and 164 and their
//! buttons, `purchase`, `openTab`, `updateInterface`), its
//! `SlayerMasterPlugin` (the masters' "rewards" option) and
//! `SlayerHelmCraftPlugin` (the helm from its five parts, and the helm's
//! "disassemble").
//!
//! Every call leaving the plugin is one [`Host`] method, in the original's
//! order; `SlayerManager.getInstance(player)` is [`Host::instance`] at each
//! of the original's reads, the manager itself the caller's.
use super::data::{MASTERS, Task};
use super::{Manager, Result};

/// The plugin's class, as the class scan names it.
pub const CLASS: &str = "content.global.skill.slayer.SlayerRewardPlugin";
/// The assignment tab (reassign, block, unblock).
pub const ASSIGNMENT: i32 = 161;
/// The learn tab (broads, the ring, the helm).
pub const LEARN: i32 = 163;
/// The buy tab (experience, the ring of slaying, runes, bolts, arrows).
pub const BUY: i32 = 164;
/// `Skills.SLAYER`.
pub const SLAYER: i32 = 18;
/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// `SlayerHelmCraftPlugin.SLAYER_HELM`.
pub const SLAYER_HELM: i32 = 13263;
/// `SlayerHelmCraftPlugin.SPINY_HELMET`.
pub const SPINY_HELMET: i32 = 4551;
/// `SlayerHelmCraftPlugin.INGREDIENTS`: nose peg, earmuffs, face mask,
/// black mask.
pub const INGREDIENTS: [i32; 4] = [4168, 4166, 4164, 8921];
/// The ring of slaying the buy tab sells.
pub const RING_OF_SLAYING: i32 = 13281;
/// The quest the "rewards" option asks for.
pub const SMOKING_KILLS: &str = "SMOKING_KILLS";

/// What the plugin reaches outside itself, one original call each.
pub trait Host {
    /// `SlayerManager.getInstance(player)`: the attribute read.
    fn instance(&mut self) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// `player.sendMessages(lines...)`.
    fn send_messages(&mut self, lines: &[&str]) -> Result<()>;
    /// `player.isAdmin()`.
    fn is_admin(&mut self) -> Result<bool>;
    /// `player.getQuestRepository().getAvailablePoints()`.
    fn available_quest_points(&mut self) -> Result<i32>;
    /// `player.getInterfaceManager().getOpened()`: its id, `None` for null.
    fn opened(&mut self) -> Result<Option<i32>>;
    /// `player.getInterfaceManager().open(new Component(id))`. True when
    /// the component's plugin is this one: `Component.open` then runs its
    /// `open(player, component)` ([`update_interface`]), which the caller
    /// does.
    fn open(&mut self, id: i32) -> Result<bool>;
    /// `player.getPacketDispatch().sendString(text, interface, child)`.
    fn send_string(&mut self, text: Option<&str>, interface: i32, child: i32) -> Result<()>;
    /// `player.getPacketDispatch().sendInterfaceConfig(interface, child, hidden)`.
    fn send_interface_config(&mut self, interface: i32, child: i32, hidden: bool) -> Result<()>;
    /// `NPCDefinition.forId(id).getName()`; `None` is a null name.
    fn npc_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `player.getSkills().addExperience(skill, experience, multiply)`.
    fn add_experience(&mut self, skill: i32, experience: f64, multiply: bool) -> Result<()>;
    /// `player.getInventory().freeSlots()`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `player.getInventory().add(new Item(id, amount), player)`: what does
    /// not fit is dropped at the player's feet (and answers false).
    fn add_or_drop(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(new Item(id, amount))`.
    fn add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(new Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(node.asItem())`: the used helm itself.
    fn remove_node(&mut self) -> Result<bool>;
    /// `player.getInventory().containItems(ids...)`.
    fn contains_items(&mut self, ids: &[i32]) -> Result<bool>;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// ContentAPI `hasRequirement(player, quest, message)`.
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool>;
}

/// What `newInstance` registers, one original call each.
pub trait Registrar {
    /// `ComponentDefinition.forId(id).setPlugin(this)`.
    fn set_component_plugin(&mut self, id: i32) -> Result<()>;
    /// `ClassScanner.definePlugin(plugin)`: the plugin's simple class name
    /// (empty for the anonymous disassemble handler), before its
    /// `newInstance`.
    fn define_plugin(&mut self, name: &str) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers().put(key, SlayerMasterPlugin)`.
    fn put_npc_handler(&mut self, id: i32, key: &str) -> Result<()>;
    /// `UseWithHandler.addHandler(id, type, SlayerHelmCraftPlugin)`.
    fn add_use_handler(&mut self, id: i32, kind: i32) -> Result<()>;
    /// `ItemDefinition.forId(id).getHandlers().put(key, handler)` of the
    /// anonymous disassemble handler.
    fn put_item_handler(&mut self, id: i32, key: &str) -> Result<()>;
}

/// `SlayerRewardPlugin.newInstance(arg)`: the three components, then
/// `ClassScanner.definePlugins(SlayerMasterPlugin, SlayerHelmCraftPlugin)`.
pub fn define<R: Registrar + ?Sized>(r: &mut R) -> Result<()> {
    for id in [ASSIGNMENT, LEARN, BUY] {
        r.set_component_plugin(id)?;
    }
    r.define_plugin("SlayerMasterPlugin")?;
    for master in MASTERS {
        r.put_npc_handler(master.npc, "option:rewards")?;
    }
    r.define_plugin("SlayerHelmCraftPlugin")?;
    // UseWithHandler.ITEM_TYPE.
    r.add_use_handler(SPINY_HELMET, 0)?;
    r.define_plugin("")?;
    r.put_item_handler(SLAYER_HELM, "option:disassemble")
}

/// `open(player, component)`: `updateInterface(player, open)`.
pub fn open<H: Host + ?Sized>(h: &mut H, m: &mut Manager, component: i32) -> Result<()> {
    update_interface(h, m, Some(component))
}

/// `handle(player, component, opcode, button, slot, itemId)`: always true.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    m: &mut Manager,
    component: i32,
    button: i32,
) -> Result<bool> {
    match component {
        ASSIGNMENT => assignment(h, m, button)?,
        LEARN => learn(h, m, component, button)?,
        BUY => buy(h, m, button)?,
        _ => {}
    }
    Ok(true)
}

fn assignment<H: Host + ?Sized>(h: &mut H, m: &mut Manager, button: i32) -> Result<()> {
    match button {
        23 | 26 => {
            h.instance()?;
            if !m.has_task() {
                return h.send_message("You don't have an active task right now.");
            }
            if purchase(h, m, 30)? {
                h.instance()?;
                m.clear();
                h.send_message("You have canceled your current task.")?;
            }
        }
        24 | 27 => {
            // `getTask() == null` never holds: the flags always name a task
            // (an ordinal past the table throws).
            h.instance()?;
            m.flags.task()?;
            h.instance()?;
            if m.flags.removed.len() >= 4 {
                return h.send_message("You can't remove anymore tasks.");
            }
            h.instance()?;
            if m.flags.points() >= 30 && !h.is_admin()? {
                h.instance()?;
                let size = m.flags.removed.len();
                let qp = h.available_quest_points()?;
                let refusal = match size {
                    0 if qp < 50 => Some(("one task", 50)),
                    1 if qp < 100 => Some(("two tasks", 100)),
                    2 if qp < 150 => Some(("three tasks", 150)),
                    3 if qp < 200 => Some(("four tasks", 200)),
                    _ => None,
                };
                if let Some((what, points)) = refusal {
                    return h.send_message(&format!(
                        "You need {points} quest points as a requirement in order to block {what}."
                    ));
                }
            }
            if purchase(h, m, 100)? {
                // `getInstance().getRemoved().add(getInstance().getTask())`.
                h.instance()?;
                h.instance()?;
                let task = m.flags.task()?;
                m.flags.removed.push(task);
                h.instance()?;
                m.clear();
                let opened = h.opened()?;
                update_interface(h, m, opened)?;
            }
        }
        36..=39 => {
            let index = 3 - (39 - button);
            h.instance()?;
            if m.flags.removed.is_empty() {
                return Ok(());
            }
            h.instance()?;
            if index > m.flags.removed.len() as i32 - 1 {
                return Ok(());
            }
            // `getRemoved().get(index) == null`: a list of constants.
            h.instance()?;
            h.instance()?;
            m.flags.removed.remove(index as usize);
            let opened = h.opened()?;
            update_interface(h, m, opened)?;
        }
        15 => open_tab(h, m, BUY)?,
        14 => open_tab(h, m, LEARN)?,
        _ => {}
    }
    Ok(())
}

/// The learn tab's three unlocks: (broads, ring, helm).
#[derive(Clone, Copy)]
enum Unlock {
    Broads,
    Ring,
    Helm,
}
impl Unlock {
    fn unlocked(self, m: &Manager) -> bool {
        match self {
            Self::Broads => m.flags.is_broads_unlocked(),
            Self::Ring => m.flags.is_ring_unlocked(),
            Self::Helm => m.flags.is_helm_unlocked(),
        }
    }
    fn unlock(self, m: &mut Manager) {
        match self {
            Self::Broads => m.flags.unlock_broads(),
            Self::Ring => m.flags.unlock_ring(),
            Self::Helm => m.flags.unlock_helm(),
        }
    }
}

fn learn<H: Host + ?Sized>(h: &mut H, m: &mut Manager, component: i32, button: i32) -> Result<()> {
    let (unlock, cost) = match button {
        14 => return open_tab(h, m, ASSIGNMENT),
        15 => return open_tab(h, m, BUY),
        22 | 29 => (Unlock::Broads, 300),
        23 | 30 => (Unlock::Ring, 300),
        24 | 31 => (Unlock::Helm, 400),
        _ => return Ok(()),
    };
    h.instance()?;
    if unlock.unlocked(m) {
        return h.send_message("You don't need to learn this ability again.");
    }
    if purchase(h, m, cost)? {
        h.instance()?;
        unlock.unlock(m);
        update_interface(h, m, Some(component))?;
    }
    Ok(())
}

// The purchases stay as the original's `if` blocks, not match guards.
#[allow(clippy::collapsible_match)]
fn buy<H: Host + ?Sized>(h: &mut H, m: &mut Manager, button: i32) -> Result<()> {
    match button {
        16 => open_tab(h, m, LEARN)?,
        17 => open_tab(h, m, ASSIGNMENT)?,
        24 | 32 => {
            if purchase(h, m, 400)? {
                h.add_experience(SLAYER, 10000.0, false)?;
            }
        }
        26 | 33 => {
            if h.free_slots()? < 1 && {
                h.instance()?;
                m.flags.points() >= 75
            } {
                return h.send_message("You don't have enough inventory space.");
            }
            if purchase(h, m, 75)? {
                h.add_or_drop(RING_OF_SLAYING, 1)?;
            }
        }
        28 | 36 => {
            if purchase(h, m, 35)? {
                h.add_or_drop(558, 1000)?;
                h.add_or_drop(560, 250)?;
            }
        }
        34 | 37 => {
            if purchase(h, m, 35)? {
                h.add_or_drop(13280, 250)?;
            }
        }
        35 | 39 => {
            if purchase(h, m, 35)? {
                h.add_or_drop(4172, 250)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// `purchase(player, amount)`: the points spent, then the opened interface
/// updated.
pub fn purchase<H: Host + ?Sized>(h: &mut H, m: &mut Manager, amount: i32) -> Result<bool> {
    h.instance()?;
    if m.flags.points() < amount {
        h.send_message(&format!(
            "You need {amount} slayer points in order to purchase this reward."
        ))?;
        return Ok(false);
    }
    // `getInstance().setSlayerPoints(getInstance().getSlayerPoints() - amount)`.
    h.instance()?;
    h.instance()?;
    m.flags.set_points(m.flags.points().wrapping_sub(amount));
    let opened = h.opened()?;
    update_interface(h, m, opened)?;
    Ok(true)
}

/// `openTab(player, open)`: the interface opens (with its plugin's own
/// update), then it is updated again.
pub fn open_tab<H: Host + ?Sized>(h: &mut H, m: &mut Manager, id: i32) -> Result<()> {
    if h.open(id)? {
        open(h, m, id)?;
    }
    update_interface(h, m, Some(id))
}

/// `updateInterface(player, open)`: the points (after as many spaces as
/// they have digits: `num != "0"` compares a new String with the literal,
/// so it always holds), the blocked tasks or the unlocks.
pub fn update_interface<H: Host + ?Sized>(
    h: &mut H,
    m: &mut Manager,
    open: Option<i32>,
) -> Result<()> {
    let Some(id) = open else {
        return Ok(());
    };
    h.instance()?;
    let space = " ".repeat(m.flags.points().to_string().len());
    let child = match id {
        ASSIGNMENT => {
            let children = [35, 30, 31, 32];
            let letters = ["A", "B", "C", "D"];
            for i in 0..4 {
                h.instance()?;
                let task: Option<Task> = if i as i32 > m.flags.removed.len() as i32 - 1 {
                    None
                } else {
                    h.instance()?;
                    Some(m.flags.removed[i])
                };
                let name = match task {
                    None => Some(letters[i].to_owned()),
                    // Tasks.getName(): NPCDefinition.forId(ids[0]).getName().
                    Some(task) => {
                        let first = *task.row().ids.first().ok_or(super::Error::Index)?;
                        h.npc_name(first)?
                    }
                };
                h.send_string(name.as_deref(), id, children[i])?;
            }
            19
        }
        LEARN => {
            for (i, unlock) in [Unlock::Broads, Unlock::Ring, Unlock::Helm]
                .into_iter()
                .enumerate()
            {
                h.instance()?;
                h.send_interface_config(id, 25 + i as i32, !unlock.unlocked(m))?;
            }
            18
        }
        BUY => 20,
        _ => return Ok(()),
    };
    h.instance()?;
    let text = format!("{space}{}", m.flags.points());
    h.send_string(Some(&text), id, child)
}

/// `SlayerMasterPlugin.handle(player, node, option)`: Smoking Kills, then
/// the buy tab. Always true.
pub fn master_rewards<H: Host + ?Sized>(h: &mut H, m: &mut Manager) -> Result<bool> {
    if !h.has_requirement(SMOKING_KILLS, true)? {
        return Ok(true);
    }
    open_tab(h, m, BUY)?;
    Ok(true)
}

/// `SlayerHelmCraftPlugin.handle(event)`: Crafting 55, the helm unlocked,
/// the five parts; then the spiny helmet and each part go and the helm
/// comes. Always true.
pub fn craft_helm<H: Host + ?Sized>(h: &mut H, m: &mut Manager) -> Result<bool> {
    if h.static_level(CRAFTING)? < 55 {
        h.send_message("You need a Crafting level of at least 55 in order to do this.")?;
        return Ok(true);
    }
    h.instance()?;
    if !m.flags.is_helm_unlocked() {
        h.send_message("You need to unlock the ability to do that first.")?;
        return Ok(true);
    }
    if !h.contains_items(&INGREDIENTS)? {
        h.send_messages(&[
            "You need a nosepeg, facemask, earmuffs, spiny helmet, and a black mask in",
            "your inventory in order to construct a Slayer helm.",
        ])?;
        return Ok(true);
    }
    h.lock(1)?;
    if h.remove(SPINY_HELMET, 1)? {
        for id in INGREDIENTS {
            if !h.remove(id, 1)? {
                return Ok(true);
            }
        }
        h.add(SLAYER_HELM, 1)?;
        h.send_message("You combine the items into a Slayer helm.")?;
    }
    Ok(true)
}

/// The helm's "disassemble" (the anonymous OptionHandler): four free
/// slots, then the helm goes and its parts come. Always true.
pub fn disassemble<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    if h.free_slots()? < 4 {
        h.send_message("You don't have enough inventory space.")?;
        return Ok(true);
    }
    h.lock(1)?;
    if h.remove_node()? {
        for id in INGREDIENTS {
            h.add(id, 1)?;
        }
        h.add(SPINY_HELMET, 1)?;
    }
    h.send_message("You dissasemble your Slayer helm.")?;
    Ok(true)
}
