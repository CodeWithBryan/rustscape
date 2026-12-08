//! Falconry (`content.global.skill.hunter`): FalconryActivityPlugin (the
//! instanced "falconry" activity with its FalconryPlugin option handler and
//! equipment plugin), `falconry.FalconCatch`, `falconry.FalconryCatchPulse`
//! (with its falcon's return pulse), `falconry.FalconryZone` and
//! `falconry.PiscFalconryListener` (a MapArea).
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter, group 8). Every
//! outside call is a [`Host`] method, in the original's order. ActivityPlugin's
//! own `enter`/`leave` bodies, MapZone.register, the activity registry and the
//! pulse manager are services of the host.
use super::{Error, HUNTER, Loc, Result, distance};

pub const ACTIVITY_CLASS: &str = "content.global.skill.hunter.FalconryActivityPlugin";
pub const PLUGIN_CLASS: &str = "content.global.skill.hunter.FalconryActivityPlugin$FalconryPlugin";
/// The anonymous equipment plugin FalconryPlugin.newInstance defines.
pub const EQUIPMENT_CLASS: &str =
    "content.global.skill.hunter.FalconryActivityPlugin$FalconryPlugin$1";
pub const PULSE_CLASS: &str = "content.global.skill.hunter.falconry.FalconryCatchPulse";
/// The falcon's return pulse (`new Pulse(100, falcon) { .. }`).
pub const RETURN_CLASS: &str = "content.global.skill.hunter.falconry.FalconryCatchPulse$1";
pub const AREA_CLASS: &str = "content.global.skill.hunter.falconry.PiscFalconryListener";
/// The activity's (and its zones') name.
pub const NAME: &str = "falconry";

/// Matthias, the falcon left on a catch, and the kebbits' option.
pub const MATTHIAS: i32 = 5093;
pub const FALCON_NPC: i32 = 5094;
/// `Items.FALCONERS_GLOVE_10024` (the falcon on the glove) and `10023`.
pub const FALCON: i32 = 10024;
pub const GLOVE: i32 = 10023;
pub const BONES: i32 = 526;
/// The falcon's projectile.
pub const PROJECTILE: i32 = 918;
/// `Sounds.HUNTING_FALCON_FLY_2633` and `HUNTING_FALCON_SWOOP_2634`.
pub const FLY_SOUND: i32 = 2633;
pub const SWOOP_SOUND: i32 = 2634;
/// `EquipmentContainer.SLOT_WEAPON`, `SLOT_SHIELD`, `SLOT_HANDS`.
pub const SLOT_WEAPON: i32 = 3;
pub const SLOT_SHIELD: i32 = 5;
pub const SLOT_HANDS: i32 = 9;

/// FalconryActivityPlugin.configure's borders and FalconryZone's
/// (south-west x, y, north-east x, y, plane).
pub const ACTIVITY_BORDERS: [i32; 5] = [2360, 3571, 2396, 3637, 0];
pub const AREA_BORDERS: [i32; 5] = [2364, 3573, 2394, 3620, 0];

pub const UNEQUIP_DIALOGUE: &str = "Leave the area in order to remove your falcon.";
pub const NOT_YOURS: &str = "This isn't your falcon.";
pub const NO_SPACE: &str = "You don't have enough inventory space.";
pub const RETRIEVED: &str = "You retrieve the falcon as well as the fur of the dead kebbit.";
pub const TOO_FAR: &str = "You can't catch a kebbit that far away.";
pub const FREE_HANDS: &str = "Sorry, free your hands, weapon, and shield slot first.";
pub const NO_FALCON: &str = "You need a falcon to catch a kebbit.";
pub const CAUGHT: &str = "The falcon successfully swoops down and captures the kebbit.";
pub const MISSED: &str = "The falcon swoops down on the kebbit, but just misses catching it.";
pub const LEFT_PREY: &str =
    "Your falcon has left its prey. You see it heading back toward the falconer.";

/// `FalconCatch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FalconCatch {
    SpottedKebbit,
    DarkKebbit,
    DashingKebbit,
}
impl FalconCatch {
    pub const ALL: [FalconCatch; 3] = [Self::SpottedKebbit, Self::DarkKebbit, Self::DashingKebbit];
    pub fn name(self) -> &'static str {
        match self {
            Self::SpottedKebbit => "SPOTTED_KEBBIT",
            Self::DarkKebbit => "DARK_KEBBIT",
            Self::DashingKebbit => "DASHING_KEBBIT",
        }
    }
    pub fn npc(self) -> i32 {
        match self {
            Self::SpottedKebbit => 5098,
            Self::DarkKebbit => 5099,
            Self::DashingKebbit => 5100,
        }
    }
    pub fn level(self) -> i32 {
        match self {
            Self::SpottedKebbit => 43,
            Self::DarkKebbit => 57,
            Self::DashingKebbit => 69,
        }
    }
    pub fn experience(self) -> f64 {
        match self {
            Self::SpottedKebbit => 104.0,
            Self::DarkKebbit => 132.0,
            Self::DashingKebbit => 156.0,
        }
    }
    /// The fur (one of it).
    pub fn item(self) -> i32 {
        match self {
            Self::SpottedKebbit => 10125,
            Self::DarkKebbit => 10115,
            Self::DashingKebbit => 10127,
        }
    }
    /// `forNPC`.
    pub fn for_npc(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.npc() == id)
    }
    /// `forItem`.
    pub fn for_item(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.item() == id)
    }
}

/// An entity a zone callback is given.
#[derive(Clone, Debug, PartialEq)]
pub enum Who<P, N> {
    Player(P),
    Npc(N),
}

/// Every call falconry makes outside its classes.
pub trait Host {
    type Player: Clone;
    type Npc: Clone;

    // ---------------------------------------------------- registration
    /// `NPCDefinition.forId(id).getHandlers().put(key, plugin)`.
    fn put_npc_handler(&mut self, id: i32, key: &str, class: &str) -> Result<()>;
    /// `ItemDefinition.forId(id).getHandlers().put(key, plugin)`.
    fn put_item_handler(&mut self, id: i32, key: &str, class: &str) -> Result<()>;
    /// `ClassScanner.definePlugin(plugin)`: the host runs its `newInstance`
    /// ([`plugin_new_instance`], [`equipment_new_instance`]).
    fn define_plugin(&mut self, class: &str) -> Result<()>;

    // ---------------------------------------------------- the activity
    /// Whether ActivityManager holds the "falconry" plugin (its `getActivity`
    /// answers it, or null).
    fn activity_registered(&mut self, name: &str) -> Result<bool>;
    /// `ActivityManager.getActivity(name) != null` (PiscFalconryListener's
    /// call).
    fn get_activity(&mut self, name: &str) -> Result<bool>;
    /// ActivityManager.start's dev-mode log of an unknown name.
    fn unhandled_activity(&mut self, name: &str) -> Result<()>;
    /// `MapZone.register(borders)` of a new instance of the activity zone.
    fn zone_register(&mut self, name: &str, borders: [i32; 5]) -> Result<()>;
    /// ActivityPlugin's own `enter(entity)` (the spawn location, safe zone
    /// and "activity" attribute, then MapZone.enter).
    fn activity_base_enter(&mut self, who: &Who<Self::Player, Self::Npc>) -> Result<bool>;
    /// ActivityPlugin's own `leave(entity, logout)`.
    fn activity_base_leave(
        &mut self,
        who: &Who<Self::Player, Self::Npc>,
        logout: bool,
    ) -> Result<bool>;
    /// `player.setAttribute(key, true)`.
    fn set_attribute_true(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `entity.removeAttribute(key)`.
    fn remove_attribute(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `player.getZoneMonitor().isInZone(name)`.
    fn in_zone(&mut self, p: &Self::Player, name: &str) -> Result<bool>;

    // ---------------------------------------------------- containers
    /// `player.getInventory().getAmount(new Item(id))`.
    fn inventory_amount(&mut self, p: &Self::Player, id: i32) -> Result<i32>;
    /// `player.getInventory().remove(new Item(id, amount))`.
    fn inventory_remove(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(new Item(id))`.
    fn inventory_add(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    fn free_slots(&mut self, p: &Self::Player) -> Result<i32>;
    /// `player.getEquipment().get(slot)`'s id.
    fn equipment_slot(&mut self, p: &Self::Player, slot: i32) -> Result<Option<i32>>;
    /// `player.getEquipment().containsItem(new Item(id))`.
    fn equipment_contains(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `player.getEquipment().remove(new Item(id))`.
    fn equipment_remove(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `player.getEquipment().add(new Item(id), fire, fromInventory)`.
    fn equipment_add(
        &mut self,
        p: &Self::Player,
        id: i32,
        fire: bool,
        from_inventory: bool,
    ) -> Result<bool>;
    /// ContentAPI `removeAll(player, id, container)` (the inventory, or the
    /// equipment).
    fn remove_all(&mut self, p: &Self::Player, id: i32, equipment: bool) -> Result<bool>;

    // ---------------------------------------------------- the player
    fn username(&mut self, p: &Self::Player) -> Result<String>;
    fn player_location(&mut self, p: &Self::Player) -> Result<Loc>;
    /// `player.getSkills().getLevel(skill)`.
    fn level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    fn add_experience(
        &mut self,
        p: &Self::Player,
        skill: i32,
        xp: f64,
        player_mod: bool,
    ) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(text)`.
    fn send_dialogue(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `player.getDialogueInterpreter().open(5093, null, true)`.
    fn open_quick_falconry(&mut self, p: &Self::Player) -> Result<()>;
    /// `player.face(npc)` (`None`: `face(null)`).
    fn face(&mut self, p: &Self::Player, npc: Option<&Self::Npc>) -> Result<()>;
    /// `player.faceTemporary(npc, ticks)`.
    fn face_temporary(&mut self, p: &Self::Player, npc: &Self::Npc, ticks: i32) -> Result<()>;
    fn walk_reset(&mut self, p: &Self::Player) -> Result<()>;
    fn lock(&mut self, p: &Self::Player, ticks: i32) -> Result<()>;
    fn unlock(&mut self, p: &Self::Player) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self, p: &Self::Player) -> Result<()>;
    /// ContentAPI `playAudio(player, id, delay, loops, location, radius)`.
    fn audio(
        &mut self,
        p: &Self::Player,
        id: i32,
        delay: i32,
        loops: i32,
        location: Option<Loc>,
        radius: i32,
    ) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the manager starts it
    /// ([`CatchPulse::start`]) and keeps it while it runs.
    fn run_pulse(&mut self, p: &Self::Player, pulse: CatchPulse<Self::Npc>) -> Result<()>;
    /// `HintIconManager.registerHintIcon(player, npc)`.
    fn hint_icon(&mut self, p: &Self::Player, npc: &Self::Npc) -> Result<i32>;
    /// `HintIconManager.removeHintIcon(player, slot)`.
    fn remove_hint_icon(&mut self, p: &Self::Player, slot: i32) -> Result<()>;

    // ---------------------------------------------------- NPCs
    fn npc_location(&mut self, n: &Self::Npc) -> Result<Loc>;
    fn npc_walk_reset(&mut self, n: &Self::Npc) -> Result<()>;
    fn npc_lock(&mut self, n: &Self::Npc, ticks: i32) -> Result<()>;
    fn npc_id(&mut self, n: &Self::Npc) -> Result<i32>;
    fn npc_active(&mut self, n: &Self::Npc) -> Result<bool>;
    /// `npc.finalizeDeath(player)`.
    fn npc_finalize_death(&mut self, n: &Self::Npc, p: &Self::Player) -> Result<()>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Self::Npc>;
    fn npc_init(&mut self, n: &Self::Npc) -> Result<()>;
    fn npc_clear(&mut self, n: &Self::Npc) -> Result<()>;
    /// `npc.setAttribute("falcon:owner", name)`.
    fn set_falcon_owner(&mut self, n: &Self::Npc, name: &str) -> Result<()>;
    /// `npc.setAttribute("falcon:catch", catch)`.
    fn set_falcon_catch(&mut self, n: &Self::Npc, catch: FalconCatch) -> Result<()>;
    /// `npc.getAttribute("falcon:owner", "")`.
    fn falcon_owner(&mut self, n: &Self::Npc) -> Result<String>;
    /// `npc.getAttribute("falcon:catch")`.
    fn falcon_catch(&mut self, n: &Self::Npc) -> Result<Option<FalconCatch>>;
    /// `Repository.findNPC(id)`.
    fn find_npc(&mut self, id: i32) -> Result<Option<Self::Npc>>;
    /// `Projectile.create(source, victim, id)` with the given fields, sent.
    /// `None` victim: the original fails reading its location.
    #[allow(clippy::too_many_arguments)]
    fn projectile(
        &mut self,
        source: &Who<Self::Player, Self::Npc>,
        victim: &Who<Self::Player, Self::Npc>,
        id: i32,
        start_height: i32,
        end_height: i32,
        delay: i32,
        speed: i32,
        angle: i32,
        distance: i32,
    ) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(100, falcon) { .. })`: the
    /// host updates [`ReturnPulse`] once a tick.
    fn submit_return(&mut self, p: &Self::Player, pulse: ReturnPulse<Self::Npc>) -> Result<()>;

    // ---------------------------------------------------- randomness
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.getRandom(max)`: `(int) (Math.random() * (max + 1))`
    /// (Math.random() is unseeded in the original).
    fn math_random(&mut self, max: i32) -> Result<i32>;
}

/// Whether an error is a Java exception a pulse catches (a binding
/// failure is not).
fn thrown(e: &Error) -> bool {
    !matches!(e, Error::Binding(_))
}

/// `FalconryPlugin.newInstance(arg)`.
pub fn plugin_new_instance<H: Host>(h: &mut H) -> Result<()> {
    h.put_npc_handler(MATTHIAS, "option:quick-falconry", PLUGIN_CLASS)?;
    h.put_npc_handler(FALCON_NPC, "option:retrieve", PLUGIN_CLASS)?;
    for c in FalconCatch::ALL {
        h.put_npc_handler(c.npc(), "option:catch", PLUGIN_CLASS)?;
    }
    h.define_plugin(EQUIPMENT_CLASS)
}

/// The equipment plugin's `newInstance(arg)`.
pub fn equipment_new_instance<H: Host>(h: &mut H) -> Result<()> {
    h.put_item_handler(FALCON, "equipment", EQUIPMENT_CLASS)?;
    h.put_item_handler(GLOVE, "equipment", EQUIPMENT_CLASS)
}

/// FalconryActivityPlugin.register() (ActivityManager.register runs it;
/// the plugin is instanced, so it is not configured there).
pub fn activity_register<H: Host>(h: &mut H) -> Result<()> {
    h.define_plugin(PLUGIN_CLASS)
}

/// The equipment plugin's `fireEvent(identifier, player, item)`.
pub fn equipment_event<H: Host>(h: &mut H, p: &H::Player, identifier: &str) -> Result<bool> {
    if identifier == "unequip" && h.in_zone(p, NAME)? {
        h.send_dialogue(p, UNEQUIP_DIALOGUE)?;
        return Ok(false);
    }
    Ok(true)
}

/// `ActivityManager.start(player, "falconry", login)`: a new instance,
/// configured (its zone registered), then `start`.
pub fn activity_start<H: Host>(h: &mut H, p: &H::Player, _login: bool) -> Result<bool> {
    if !h.activity_registered(NAME)? {
        h.unhandled_activity(NAME)?;
        return Ok(false);
    }
    // newInstance(player).configure().
    h.zone_register(NAME, ACTIVITY_BORDERS)?;
    // start: setAttribute("/save:falconry", true), then ActivityPlugin.start.
    h.set_attribute_true(p, "/save:falconry")?;
    Ok(true)
}

/// FalconryActivityPlugin.removeItems(player).
pub fn remove_items<H: Host>(h: &mut H, p: &H::Player) -> Result<()> {
    for id in [GLOVE, FALCON] {
        let amount = h.inventory_amount(p, id)?;
        h.inventory_remove(p, id, amount)?;
    }
    h.equipment_remove(p, GLOVE)?;
    h.equipment_remove(p, FALCON)?;
    Ok(())
}

/// FalconryActivityPlugin.leave(entity, logout).
pub fn activity_leave<H: Host>(
    h: &mut H,
    who: &Who<H::Player, H::Npc>,
    logout: bool,
) -> Result<bool> {
    if let Who::Player(p) = who
        && !logout
    {
        h.remove_attribute(p, NAME)?;
        remove_items(h, p)?;
    }
    h.activity_base_leave(who, logout)
}

/// FalconryActivityPlugin.enter is ActivityPlugin's.
pub fn activity_enter<H: Host>(h: &mut H, who: &Who<H::Player, H::Npc>) -> Result<bool> {
    h.activity_base_enter(who)
}

/// FalconryActivityPlugin.teleport(entity, type, node).
pub fn activity_teleport<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    remove_items(h, p)?;
    Ok(true)
}

/// FalconryActivityPlugin.interact: always false.
pub fn activity_interact() -> bool {
    false
}

/// FalconryPlugin.isWalk() and isWalk(player, node) (an NPC's id).
pub fn is_walk(npc_id: Option<i32>) -> (bool, bool) {
    (false, matches!(npc_id, Some(MATTHIAS | FALCON_NPC)))
}

/// FalconryPlugin.handle(player, node, option).
pub fn handle<H: Host>(h: &mut H, p: &H::Player, npc: &H::Npc, option: &str) -> Result<bool> {
    match option {
        "quick-falconry" => h.open_quick_falconry(p)?,
        "catch" => {
            h.face(p, Some(npc))?;
            let id = h.npc_id(npc)?;
            let pulse =
                CatchPulse::new(npc.clone(), FalconCatch::for_npc(id), h.npc_location(npc)?);
            h.run_pulse(p, pulse)?;
        }
        "retrieve" => return retrieve(h, p, npc),
        _ => {}
    }
    Ok(true)
}

/// FalconryPlugin's "retrieve".
fn retrieve<H: Host>(h: &mut H, p: &H::Player, npc: &H::Npc) -> Result<bool> {
    let owner = h.falcon_owner(npc)?;
    if owner != h.username(p)? {
        h.message(p, NOT_YOURS)?;
        return Ok(true);
    }
    if h.free_slots(p)? == 0 {
        h.message(p, NO_SPACE)?;
        return Ok(true);
    }
    h.npc_clear(npc)?;
    h.remove_hint_icon(p, 1)?;
    let catch = h.falcon_catch(npc)?;
    let catch = catch.ok_or(Error::Null)?;
    h.add_experience(p, HUNTER, catch.experience(), true)?;
    h.message(p, RETRIEVED)?;
    h.inventory_add(p, catch.item())?;
    h.inventory_add(p, BONES)?;
    if h.equipment_remove(p, GLOVE)? {
        h.equipment_add(p, FALCON, true, false)?;
    } else {
        h.inventory_remove(p, GLOVE, 1)?;
        h.inventory_add(p, FALCON)?;
    }
    Ok(true)
}

/// PiscFalconryListener.areaLeave(entity, logout).
pub fn area_leave<H: Host>(h: &mut H, who: &Who<H::Player, H::Npc>, logout: bool) -> Result<()> {
    let Who::Player(p) = who else {
        return Ok(());
    };
    if logout {
        return Ok(());
    }
    // ContentAPI removeAttribute(entity, "falconry").
    h.remove_attribute(p, NAME)?;
    // ActivityManager.getActivity("falconry").leave(entity, false).
    if !h.get_activity(NAME)? {
        return Err(Error::Null);
    }
    activity_leave(h, who, false)?;
    for id in [GLOVE, FALCON] {
        h.remove_all(p, id, false)?;
        h.remove_all(p, id, true)?;
    }
    Ok(())
}

/// FalconryCatchPulse.
#[derive(Clone, Debug)]
pub struct CatchPulse<N> {
    pub npc: N,
    pub catch: Option<FalconCatch>,
    /// `originalLocation`: compared by value (the original compares the
    /// Location objects; a locked NPC does not move in between).
    pub original: Loc,
    pub checked: bool,
    pub ticks: i32,
    pub running: bool,
    pub ticks_passed: i32,
}

impl<N: Clone> CatchPulse<N> {
    /// `new FalconryCatchPulse(player, node, catch)`: SkillPulse's
    /// constructor leaves it stopped.
    pub fn new(npc: N, catch: Option<FalconCatch>, original: Loc) -> Self {
        Self {
            npc,
            catch,
            original,
            checked: false,
            ticks: 0,
            running: false,
            ticks_passed: 0,
        }
    }

    /// `start()`.
    pub fn start<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        let npc = self.npc.clone();
        h.face_temporary(p, &npc, 1)?;
        h.npc_walk_reset(&npc)?;
        h.walk_reset(p)?;
        // SkillPulse.start().
        if self.check(h, p)? {
            self.running = true;
        }
        Ok(())
    }

    fn distance<H: Host<Npc = N>>(&self, h: &mut H, p: &H::Player) -> Result<i32> {
        let npc = self.npc.clone();
        let d = distance(h.player_location(p)?, h.npc_location(&npc)?);
        Ok((2.0 + d * 0.5) as i32)
    }

    /// `checkRequirements()`.
    pub fn check<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        if self.checked {
            return Ok(true);
        }
        self.checked = true;
        let npc = self.npc.clone();
        if distance(h.npc_location(&npc)?, h.player_location(p)?) > 15.0 {
            h.message(p, TOO_FAR)?;
            return Ok(false);
        }
        let level = h.level(p, HUNTER)?;
        let catch = self.catch.ok_or(Error::Null)?;
        if level < catch.level() {
            h.message(
                p,
                &format!(
                    "You need a Hunter level of at least {} to catch this kebbit.",
                    catch.level()
                ),
            )?;
            return Ok(false);
        }
        if h.equipment_slot(p, SLOT_HANDS)?.is_some() || h.equipment_slot(p, SLOT_SHIELD)?.is_some()
        {
            h.send_dialogue(p, FREE_HANDS)?;
            return Ok(false);
        }
        if h.equipment_slot(p, SLOT_WEAPON)?.is_none() || !h.equipment_contains(p, FALCON)? {
            h.message(p, NO_FALCON)?;
            return Ok(false);
        }
        if h.equipment_remove(p, FALCON)? {
            h.equipment_add(p, GLOVE, true, false)?;
            // sendProjectile().
            h.projectile(
                &Who::Player(p.clone()),
                &Who::Npc(npc.clone()),
                PROJECTILE,
                26,
                1,
                41,
                80,
                5,
                32,
            )?;
            h.audio(p, FLY_SOUND, 0, 1, None, 8)?;
        }
        let d = self.distance(h, p)?;
        h.npc_lock(&npc, d.wrapping_add(1))?;
        let d = self.distance(h, p)?;
        h.lock(p, d.wrapping_add(1))?;
        Ok(true)
    }

    /// `stop()`: SkillPulse.stop (the animation reset), then unlock.
    pub fn stop<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        h.reset_animation(p)?;
        self.running = false;
        h.unlock(p)
    }

    /// `Pulse.update()`: whether the pulse is done. Of its checked nodes the
    /// player is active while the host runs it.
    pub fn update<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let npc = self.npc.clone();
        if !h.npc_active(&npc)? {
            self.stop(h, p)?;
            return Ok(true);
        }
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed < 1 {
            return Ok(false);
        }
        self.ticks_passed = 0;
        match self.pulse(h, p) {
            Ok(true) => {
                self.stop(h, p)?;
                Ok(true)
            }
            Ok(false) => Ok(!self.running),
            Err(e) if thrown(&e) => {
                self.stop(h, p)?;
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    /// SkillPulse.pulse(): checkRequirements (already checked), animate()
    /// (nothing), reward().
    fn pulse<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        if !self.check(h, p)? {
            return Ok(true);
        }
        self.ticks = self.ticks.wrapping_add(1);
        let d = self.distance(h, p)?;
        if d == 0 {
            return Err(Error::Arithmetic);
        }
        if self.ticks % d != 0 {
            return Ok(false);
        }
        let success = self.success(h, p)?;
        h.message(p, if success { CAUGHT } else { MISSED })?;
        let npc = self.npc.clone();
        if success {
            let catch = self.catch.ok_or(Error::Null)?;
            h.npc_finalize_death(&npc, p)?;
            let at = h.npc_location(&npc)?;
            let falcon = h.npc_create(FALCON_NPC, at)?;
            let name = h.username(p)?;
            h.set_falcon_owner(&falcon, &name)?;
            h.set_falcon_catch(&falcon, catch)?;
            h.npc_init(&falcon)?;
            h.hint_icon(p, &falcon)?;
            let at = h.npc_location(&npc)?;
            h.audio(p, SWOOP_SOUND, 10, 1, Some(at), 12)?;
            h.submit_return(
                p,
                ReturnPulse {
                    falcon,
                    kebbit: npc,
                    running: true,
                    ticks_passed: 0,
                },
            )?;
        } else if h.equipment_remove(p, GLOVE)? {
            h.equipment_add(p, FALCON, true, false)?;
        }
        h.face(p, None)?;
        Ok(true)
    }

    /// `success()`.
    fn success<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let npc = self.npc.clone();
        if self.original != h.npc_location(&npc)? {
            // RandomFunction.random(1, 3) == 2.
            return Ok(1 + h.random(2)? == 2);
        }
        let draw = h.math_random(3)?;
        let level = h.level(p, HUNTER)?;
        let catch = self.catch.ok_or(Error::Null)?;
        Ok(draw.wrapping_mul(level) / 3 > catch.level() / 2)
    }
}

/// The falcon's return pulse: `new Pulse(100, falcon)`.
#[derive(Clone, Debug)]
pub struct ReturnPulse<N> {
    pub falcon: N,
    /// The caught kebbit (the projectile's source).
    pub kebbit: N,
    pub running: bool,
    pub ticks_passed: i32,
}

impl<N: Clone> ReturnPulse<N> {
    /// `Pulse.update()`: whether the pulse is done.
    pub fn update<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let falcon = self.falcon.clone();
        if !h.npc_active(&falcon)? {
            self.running = false;
            return Ok(true);
        }
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed < 100 {
            return Ok(false);
        }
        self.ticks_passed = 0;
        match self.pulse(h, p) {
            Ok(_) => {
                self.running = false;
                Ok(true)
            }
            Err(e) if thrown(&e) => {
                self.running = false;
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    fn pulse<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let falcon = self.falcon.clone();
        if !h.npc_active(&falcon)? {
            return Ok(true);
        }
        let matthias = h.find_npc(MATTHIAS)?.ok_or(Error::Null)?;
        let kebbit = self.kebbit.clone();
        h.projectile(
            &Who::Npc(kebbit),
            &Who::Npc(matthias),
            PROJECTILE,
            40,
            36,
            41,
            80,
            5,
            32,
        )?;
        h.message(p, LEFT_PREY)?;
        h.npc_clear(&falcon)?;
        Ok(true)
    }
}
