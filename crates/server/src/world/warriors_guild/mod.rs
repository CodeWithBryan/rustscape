//! The Warriors' Guild (`content.region.asgarnia.burthorpe.handlers.wguild`):
//! WarriorsGuild's NPC options with ClaimTokenDialogue, WGuildListeners (the
//! defensive shield's equip and unequip), DummyRoom, ShotPutRoom with
//! DustHandListeners, AnimationRoom with AnimatedArmour, CyclopesRoom with
//! KamfreenaDial, BarrelRoom and CatapultRoom (`rooms`).
//!
//! WarriorsGuild's door handler is `world::guild_doors` (its own corpus).
//! Everything outside the classes is a [`Host`] service: the draws
//! (`RandomFunction.random`, `randomize`, `getRandomElement`), the
//! player's tokens (`ActivityData.warriorGuildTokens`), containers,
//! attributes, locks, settings, appearance, interfaces, dialogue senders,
//! the landscape, ground items, projectiles, the pathfinder, the NPC base
//! class and the pulser. Verified against the original by
//! `fixtures/warriors-guild` (docs/warriors-guild.md).
pub mod rooms;

pub use rooms::*;

pub type Loc = [i32; 3];

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// A Java null dereference.
    Null,
    /// A host failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `WarriorsGuild.TOKEN`.
pub const TOKEN: i32 = 8851;
/// `Items.DEFENSIVE_SHIELD_8856`.
pub const SHIELD: i32 = 8856;
/// `Items.GROUND_ASHES_8865`.
pub const GROUND_ASHES: i32 = 8865;
/// The skills the classes name.
pub const ATTACK: i32 = 0;
pub const DEFENCE: i32 = 1;
pub const STRENGTH: i32 = 2;
/// `EquipmentContainer` slots.
pub const SLOT_HAT: i32 = 0;
pub const SLOT_WEAPON: i32 = 3;
pub const SLOT_SHIELD: i32 = 5;
pub const SLOT_HANDS: i32 = 9;
/// `CatapultRoom.TARGET`.
pub const TARGET: Loc = [2842, 3545, 1];
/// The tabs the defensive shield hides (`removeTabs`).
pub const SHIELD_TABS: [i32; 7] = [2, 3, 5, 6, 7, 11, 12];

/// `Location.withinDistance(other, dist)`: Euclidean, on one plane.
pub fn within_distance(at: Loc, other: Loc, dist: i32) -> bool {
    crate::world::guild_doors::within_distance(at, other, dist)
}

/// A scenery object: id, location, type and rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scenery {
    pub id: i32,
    pub loc: Loc,
    pub kind: i32,
    pub rotation: i32,
}
impl Scenery {
    /// `new Scenery(id, x, y, z, type, rotation)`.
    pub const fn new(id: i32, loc: Loc, kind: i32, rotation: i32) -> Self {
        Self {
            id,
            loc,
            kind,
            rotation,
        }
    }
    /// `transform(id)`.
    pub fn transform(&self, id: i32) -> Self {
        Self { id, ..*self }
    }
}

/// `FacialExpression`, by the names the classes use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Furious,
    HalfGuilty,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Furious => "FURIOUS",
            Expr::HalfGuilty => "HALF_GUILTY",
        }
    }
}

/// An entity argument: a player or an NPC.
#[derive(Clone, Debug, PartialEq)]
pub enum Entity<P, N> {
    Player(P),
    Npc(N),
}

/// An attribute value the classes store.
#[derive(Clone, Debug, PartialEq)]
pub enum Attr<N> {
    Int(i32),
    Bool(bool),
    /// `animated_set`: the AnimatedArmour.
    Npc(N),
    /// `catapult_def`: a `CatapultAttack` ordinal.
    Catapult(usize),
}

/// A `DialogueInterpreter.open` key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Id(i32),
    Name(&'static str),
}
/// An argument of `DialogueInterpreter.open`.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg<N> {
    Npc(N),
    Int(i32),
    Bool(bool),
}

/// A handler key the classes put on a definition, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// `SceneryDefinition.forId(id).getHandlers().put(key, handler)`.
    Scenery(i32, &'static str),
    /// `ItemDefinition.forId(id).getHandlers().put(key, handler)`.
    Item(i32, &'static str),
    /// `NPCDefinition.forId(id).getHandlers().put(key, handler)`.
    Npc(i32, &'static str),
    /// `NPCDefinition.setOptionHandler(option, handler)`.
    NpcOption(&'static str),
    /// `ClassScanner.definePlugin` of a class (its simple name).
    Plugin(&'static str),
    /// `UseWithHandler.addHandler(object, OBJECT_TYPE, handler)` with the
    /// handler's item ids.
    UseWith(i32, &'static [i32]),
    /// `ComponentDefinition.put(id, plugin)`.
    Component(i32),
    /// A listener: `on(id, ITEM, option)`, `onEquip(id)`, `onUnequip(id)`.
    Listener(i32, &'static str),
    /// `ZoneBuilder.configure(zone)` and its `register(borders)`:
    /// the zone's name, then [x1, y1, x2, y2] and the plane when one is
    /// given.
    Zone(&'static str, [i32; 4], Option<i32>),
}

/// What the classes ask of the world.
pub trait Host {
    type Player: Clone + PartialEq + std::fmt::Debug;
    type Npc: Clone + PartialEq + std::fmt::Debug;

    // Registration (`newInstance`, `defineListeners`, `configure`).
    fn register(&mut self, what: Registration) -> Result<()>;

    // Draws.
    /// `RandomFunction.random(bound)` with a positive bound.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.randomize(value)` with a positive value
    /// (`getRandomElement` too).
    fn randomize(&mut self, bound: i32) -> Result<i32>;
    /// `GameWorld.getTicks()`.
    fn world_ticks(&mut self) -> Result<i32>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self::Player, Self::Npc>) -> Result<()>;

    // The player.
    fn player_active(&mut self, p: &Self::Player) -> Result<bool>;
    fn location(&mut self, p: &Self::Player) -> Result<Loc>;
    fn static_level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    /// `addExperience(skill, xp, playerMod)`; `None` for the two-argument
    /// overload.
    fn add_experience(
        &mut self,
        p: &Self::Player,
        skill: i32,
        xp: f64,
        player_mod: Option<bool>,
    ) -> Result<()>;
    /// `getSavedData().getActivityData().getWarriorGuildTokens()`.
    fn tokens(&mut self, p: &Self::Player) -> Result<i32>;
    fn set_tokens(&mut self, p: &Self::Player, tokens: i32) -> Result<()>;
    /// `updateWarriorTokens(amount)`.
    fn update_tokens(&mut self, p: &Self::Player, amount: i32) -> Result<()>;
    fn attribute(&mut self, p: &Self::Player, key: &str) -> Result<Option<Attr<Self::Npc>>>;
    fn set_attribute(&mut self, p: &Self::Player, key: &str, value: Attr<Self::Npc>) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `getSettings().getRunEnergy()`.
    fn run_energy(&mut self, p: &Self::Player) -> Result<f64>;
    /// `getSettings().updateRunEnergy(amount)`.
    fn update_run_energy(&mut self, p: &Self::Player, amount: f64) -> Result<()>;
    /// `getLocks().isMovementLocked()`.
    fn movement_locked(&mut self, p: &Self::Player) -> Result<bool>;
    /// `lock(ticks)`.
    fn lock(&mut self, p: &Self::Player, ticks: i32) -> Result<()>;
    /// `lock()`.
    fn lock_all(&mut self, p: &Self::Player) -> Result<()>;
    fn unlock(&mut self, p: &Self::Player) -> Result<()>;
    /// `getLocks().setEquipmentLock(lock)` of a locked `Lock(message)`.
    fn equipment_lock(&mut self, p: &Self::Player, message: &str) -> Result<()>;
    /// `if (getLocks().getEquipmentLock() != null) getEquipmentLock().unlock()`.
    fn unlock_equipment_lock(&mut self, p: &Self::Player) -> Result<()>;

    // Containers.
    /// `getInventory().contains(id, amount)` (and `containsItem`).
    fn inventory_contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().hasSpaceFor(new Item(id, amount))`.
    fn has_space_for(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    fn inventory_add(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().add(item, player)`: added or dropped.
    fn inventory_add_or_drop(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    fn inventory_remove(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `getEquipment().get(slot)`'s id, `None` for an empty slot.
    fn equipped(&mut self, p: &Self::Player, slot: i32) -> Result<Option<i32>>;
    /// `getEquipment().replace(item, slot)`.
    fn equipment_replace(&mut self, p: &Self::Player, slot: i32, id: Option<i32>) -> Result<()>;
    /// `ItemDefinition.getOptionHandlers().get("wield").handle(player, item, option)`.
    fn wield(&mut self, p: &Self::Player, id: i32, option: &str) -> Result<()>;

    // Combat properties.
    /// `getProperties().getAttackStyle()`: its style and bonus type.
    fn attack_style(&mut self, p: &Self::Player) -> Result<(i32, i32)>;
    /// `getProperties().getAttackAnimation()`'s id.
    fn attack_animation(&mut self, p: &Self::Player) -> Result<i32>;
    /// `getImpactHandler().manualHit(player, amount, NORMAL[, delay])`.
    fn manual_hit(&mut self, p: &Self::Player, amount: i32, delay: Option<i32>) -> Result<()>;

    // Visuals and movement.
    fn animate(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `visualize(animation, new Graphics(id, height))`.
    fn visualize(&mut self, p: &Self::Player, anim: i32, gfx: i32, height: i32) -> Result<()>;
    fn face_location(&mut self, p: &Self::Player, at: Loc) -> Result<()>;
    fn send_chat(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `getAppearance().setAnimations(animation)`, `setAnimations()` with
    /// `None`.
    fn set_animations(&mut self, p: &Self::Player, id: Option<i32>) -> Result<()>;
    fn set_stand_animation(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    fn appearance_sync(&mut self, p: &Self::Player) -> Result<()>;
    /// `ForceMovement.run(player, to).setDirection(direction)`.
    fn force_movement(&mut self, p: &Self::Player, to: Loc, direction: &str) -> Result<()>;
    /// `Pathfinder.find(from, to).walk(entity)`.
    fn walk_to(&mut self, e: &Entity<Self::Player, Self::Npc>, from: Loc, to: Loc) -> Result<()>;
    /// `getWalkingQueue().reset()`.
    fn walking_reset(&mut self, p: &Self::Player) -> Result<()>;
    /// `getWalkingQueue().addPath(x, y)`.
    fn add_path(&mut self, p: &Self::Player, x: i32, y: i32) -> Result<()>;
    /// `getWalkingQueue().setRunDisabled(disabled)`.
    fn set_run_disabled(&mut self, p: &Self::Player, disabled: bool) -> Result<()>;
    /// `getPulseManager().clear()`.
    fn clear_pulses(&mut self, p: &Self::Player) -> Result<()>;
    /// `setLocation(location)`.
    fn set_location(&mut self, p: &Self::Player, at: Loc) -> Result<()>;
    /// `handleAutowalkDoor(player, door)`.
    fn autowalk_door(&mut self, p: &Self::Player, door: &Scenery) -> Result<()>;

    // Messages, dialogues and interfaces.
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `Player.sendMessages(messages)`.
    fn send_messages(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    /// The interpreter's `sendDialogue(lines)`.
    fn send_dialogue(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    /// The interpreter's `sendDialogues(npc, expression, lines)`.
    fn send_dialogues(
        &mut self,
        p: &Self::Player,
        npc: i32,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()>;
    /// The interpreter's `sendPlainMessage(hideContinue, lines)`.
    fn send_plain_message(&mut self, p: &Self::Player, hide: bool, lines: &[&str]) -> Result<()>;
    /// The interpreter's `sendItemMessage(item, lines)`.
    fn send_item_message(
        &mut self,
        p: &Self::Player,
        id: i32,
        amount: i32,
        lines: &[&str],
    ) -> Result<()>;
    /// The interpreter's `sendOptions(title, options)`.
    fn send_options(&mut self, p: &Self::Player, title: &str, options: &[&str]) -> Result<()>;
    /// The interpreter's `open(key, args)`.
    fn open_dialogue(&mut self, p: &Self::Player, key: Key, args: &[Arg<Self::Npc>]) -> Result<()>;
    /// A DialoguePlugin's `player(lines)`.
    fn player_line(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    /// A DialoguePlugin's `npc(id, lines)`.
    fn npc_line(&mut self, p: &Self::Player, npc: i32, lines: &[&str]) -> Result<()>;
    /// A DialoguePlugin's `end()`.
    fn end_dialogue(&mut self, p: &Self::Player) -> Result<()>;
    /// `getInterfaceManager().closeChatbox()`.
    fn close_chatbox(&mut self, p: &Self::Player) -> Result<()>;
    /// `getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    fn remove_tabs(&mut self, p: &Self::Player, tabs: &[i32]) -> Result<()>;
    fn open_tab(&mut self, p: &Self::Player, slot: i32, id: i32) -> Result<()>;
    fn set_viewed_tab(&mut self, p: &Self::Player, slot: i32) -> Result<()>;
    fn restore_tabs(&mut self, p: &Self::Player) -> Result<()>;
    fn set_varp(&mut self, p: &Self::Player, varp: i32, value: i32) -> Result<()>;
    fn play_audio(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `scenery.setChildIndex(player, index)`.
    fn set_child_index(&mut self, p: &Self::Player, object: &Scenery, index: i32) -> Result<()>;
    /// `logoutListeners.put(key, ...)` or `registerLogoutListener`.
    fn put_logout(&mut self, p: &Self::Player, listener: Logout) -> Result<()>;
    /// `logoutListeners.remove(key)` or `clearLogoutListener`.
    fn remove_logout(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `HintIconManager.registerHintIcon(player, npc)`.
    fn hint_icon(&mut self, p: &Self::Player, npc: &Self::Npc) -> Result<()>;
    /// `getHintIconManager().clear()`.
    fn clear_hint_icons(&mut self, p: &Self::Player) -> Result<()>;

    // The world.
    /// `RegionManager.getObject(location)`.
    fn object_at(&mut self, at: Loc) -> Result<Option<Scenery>>;
    /// `SceneryBuilder.replace(old, new, ticks)`.
    fn replace(&mut self, old: &Scenery, new: &Scenery, ticks: i32) -> Result<()>;
    /// The chunk's `AnimateObjectUpdateFlag` of the object.
    fn animate_object(&mut self, object: &Scenery, anim: i32) -> Result<()>;
    /// `GroundItemManager.create(new Item(id, amount), at, player)` (with a
    /// decay for `new GroundItem(item, at, decay, player)`).
    fn ground_item(
        &mut self,
        id: i32,
        amount: i32,
        at: Loc,
        owner: &Self::Player,
        decay: Option<i32>,
    ) -> Result<()>;
    /// `Projectile.create(start, end, id, startHeight, endHeight, delay,
    /// speed, angle, distance).send()`.
    fn projectile(&mut self, from: Loc, to: Loc, id: i32, rest: [i32; 6]) -> Result<()>;

    // The NPC base class.
    /// `new AnimatedArmour(player, location, set)`'s `super(id, location)`.
    fn npc_new(&mut self, id: i32, at: Loc) -> Result<Self::Npc>;
    /// `NPC.init()`.
    fn npc_init(&mut self, n: &Self::Npc) -> Result<()>;
    /// `NPC.clear()`.
    fn npc_clear(&mut self, n: &Self::Npc) -> Result<()>;
    fn npc_active(&mut self, n: &Self::Npc) -> Result<bool>;
    fn npc_location(&mut self, n: &Self::Npc) -> Result<Loc>;
    fn npc_id(&mut self, n: &Self::Npc) -> Result<i32>;
    fn npc_animate(&mut self, n: &Self::Npc, id: i32) -> Result<()>;
    fn npc_chat(&mut self, n: &Self::Npc, text: &str) -> Result<()>;
    /// `getProperties().getCombatPulse().attack(player)`.
    fn npc_attack(&mut self, n: &Self::Npc, target: &Self::Player) -> Result<()>;
    /// `getProperties().getCombatPulse().isAttacking()`.
    fn npc_attacking(&mut self, n: &Self::Npc) -> Result<bool>;
    /// `getProperties().getCombatPulse().stop()`.
    fn npc_stop_combat(&mut self, n: &Self::Npc) -> Result<()>;
    /// `getSkills().getLifepoints()` and `getMaximumLifepoints()`.
    fn npc_lifepoints(&mut self, n: &Self::Npc) -> Result<(i32, i32)>;
    /// `NPC.onImpact(entity, state)`.
    fn npc_on_impact_base(
        &mut self,
        n: &Self::Npc,
        entity: &Entity<Self::Player, Self::Npc>,
    ) -> Result<()>;
    /// `NPC.isAttackable(entity, style, message)`.
    fn npc_attackable_base(
        &mut self,
        n: &Self::Npc,
        entity: &Entity<Self::Player, Self::Npc>,
    ) -> Result<bool>;
}

/// `Pulse`'s fields.
#[derive(Clone, Debug, PartialEq)]
pub struct Base<P> {
    pub running: bool,
    pub delay: i32,
    pub ticks_passed: i32,
    /// The node check (`new Pulse(delay, player)`).
    pub check: Option<P>,
}
impl<P> Base<P> {
    pub fn new(delay: i32, check: Option<P>) -> Self {
        Self {
            running: true,
            delay,
            ticks_passed: 0,
            check,
        }
    }
    /// `restart()` then `start()`.
    pub fn restart(&mut self) {
        self.ticks_passed = 0;
        self.running = true;
    }
}

/// A pulse the classes submit. The rooms' static pulses keep their state in
/// [`Guild`]; the others carry theirs.
#[derive(Clone, Debug, PartialEq)]
pub enum Pulse<P, N> {
    /// DummyRoom's world pulse.
    Dummy,
    /// CyclopesRoom.PULSE.
    Cyclopes,
    /// BarrelRoom's pulse.
    Barrel,
    /// CatapultRoom's pulse.
    Catapult,
    /// The catapult's hit, seven ticks after a launch.
    CatapultHit(Base<P>),
    /// AnimationRoom.animateArmour's pulse.
    Animate {
        base: Base<P>,
        player: P,
        object: Scenery,
        set: usize,
        spawn: bool,
    },
    /// The shot put's two-tick pulse before the style dialogue.
    ShotPutFace { base: Base<P>, player: P, low: bool },
    /// ShotPutRoom.throwShotPut's pulse.
    ShotPutThrow {
        base: Base<P>,
        player: P,
        low: bool,
        tiles: i32,
        failed: bool,
        message: &'static str,
        loc: Loc,
        thrown: bool,
    },
    /// BarrelRoom's pick-up pulse.
    BarrelPickUp {
        base: Base<P>,
        player: P,
        node: Scenery,
        barrel: i32,
    },
    #[doc(hidden)]
    _Npc(std::marker::PhantomData<N>),
}

impl<P, N> Pulse<P, N> {
    /// The original's class name (the package left out).
    pub fn name(&self) -> &'static str {
        match self {
            Pulse::Dummy => "DummyRoom$1",
            Pulse::Cyclopes => "CyclopesRoom$1",
            Pulse::Barrel => "BarrelRoom$1",
            Pulse::Catapult => "CatapultRoom$1",
            Pulse::CatapultHit(_) => "CatapultRoom$1$1",
            Pulse::Animate { .. } => "AnimationRoom$1",
            Pulse::ShotPutFace { .. } => "ShotPutRoom$1$1",
            Pulse::ShotPutThrow { .. } => "ShotPutRoom$2",
            Pulse::BarrelPickUp { .. } => "BarrelRoom$2$1",
            Pulse::_Npc(_) => "",
        }
    }
}

/// A logout listener the classes register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Logout {
    /// `animation-room`: the set's pieces back ([`Guild::armour_logout`]).
    Animation(usize),
    /// `cyclopes`: out of the room ([`Guild::cyclopes_logout`]).
    Cyclopes,
}
impl Logout {
    pub fn key(self) -> &'static str {
        match self {
            Logout::Animation(_) => "animation-room",
            Logout::Cyclopes => "cyclopes",
        }
    }
}

/// `ClaimTokenDialogue` (`wg:claim-tokens`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClaimTokens {
    pub npc_id: i32,
    pub stage: i32,
}

/// `WarriorsGuild.newInstance`.
pub fn init_guild<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.register(Registration::Scenery(15653, "option:open"))?;
    h.register(Registration::Scenery(1530, "option:open"))?;
    h.register(Registration::Npc(4287, "option:claim-shield"))?;
    h.register(Registration::NpcOption("claim-tokens"))?;
    h.register(Registration::Plugin("ClaimTokenDialogue"))
}

/// `WarriorsGuild.handle` for an NPC (`claim-shield`, `claim-tokens`).
pub fn npc_option<H: Host + ?Sized>(
    h: &mut H,
    p: &H::Player,
    npc: &H::Npc,
    option: &str,
) -> Result<bool> {
    match option {
        "claim-shield" => {
            h.open_dialogue(p, Key::Id(4287), &[Arg::Npc(npc.clone()), Arg::Bool(true)])?
        }
        "claim-tokens" => {
            let id = h.npc_id(npc)?;
            h.open_dialogue(p, Key::Name("wg:claim-tokens"), &[Arg::Int(id)])?;
        }
        _ => {}
    }
    Ok(true)
}

impl ClaimTokens {
    /// `open(npcId)`.
    pub fn open<H: Host + ?Sized>(h: &mut H, p: &H::Player, npc_id: i32) -> Result<Self> {
        h.player_line(p, &["May I claim my tokens please?"])?;
        Ok(Self { npc_id, stage: 0 })
    }
    /// `handle(interfaceId, buttonId)`.
    pub fn handle<H: Host + ?Sized>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let tokens = h.tokens(p)?;
        match self.stage {
            0 => {
                if tokens < 1 {
                    h.send_dialogues(
                        p,
                        self.npc_id,
                        None,
                        &[
                            "I'm afraid you have not earned any tokens yet. Try",
                            "some of the activities around the guild to earn some.",
                        ],
                    )?;
                    self.stage = 3;
                } else {
                    let line = format!("Of course! Here you go, you've earned {tokens} tokens!");
                    h.send_dialogues(p, self.npc_id, None, &[&line])?;
                    self.stage += 1;
                }
            }
            1 => {
                if !h.has_space_for(p, TOKEN, tokens)? {
                    h.player_line(p, &["Sorry, I don't seem to have enough inventory space."])?;
                    self.stage += 1;
                } else {
                    h.set_tokens(p, 0)?;
                    h.inventory_add(p, TOKEN, tokens)?;
                    h.player_line(p, &["Thanks!"])?;
                    self.stage += 1;
                }
            }
            2 => h.end_dialogue(p)?,
            3 => {
                h.player_line(p, &["Ok, I'll go see what I can find."])?;
                self.stage -= 1;
            }
            _ => {}
        }
        Ok(true)
    }
}

/// `WGuildListeners.defineListeners`.
pub fn init_listeners<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.register(Registration::Listener(SHIELD, "equip"))?;
    h.register(Registration::Listener(SHIELD, "unequip"))
}

/// The defensive shield's `onEquip`.
pub fn shield_equip<H: Host + ?Sized>(h: &mut H, p: &H::Player) -> Result<bool> {
    if h.location(p)? != TARGET {
        h.message(
            p,
            "You may not equip this shield outside the target area in the Warrior's Guild.",
        )?;
        return Ok(false);
    }
    if h.equipped(p, SLOT_WEAPON)?.is_some() {
        h.send_dialogue(
            p,
            &[
                "You will need to make sure your sword hand is free to equip this",
                "shield.",
            ],
        )?;
        return Ok(false);
    }
    h.remove_tabs(p, &SHIELD_TABS)?;
    h.open_tab(p, 4, 411)?;
    h.set_viewed_tab(p, 4)?;
    h.open_interface(p, 410)?;
    Ok(true)
}

/// The defensive shield's `onUnequip`.
pub fn shield_unequip<H: Host + ?Sized>(h: &mut H, p: &H::Player) -> Result<bool> {
    h.restore_tabs(p)?;
    h.open_tab(p, 4, 387)?;
    Ok(true)
}

/// `DustHandListeners.defineListeners`.
pub fn init_dust<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.register(Registration::Listener(GROUND_ASHES, "dust-hands"))
}

/// Ground ashes' "dust-hands" (the item's amount is the node's).
pub fn dust_hands<H: Host + ?Sized>(h: &mut H, p: &H::Player, amount: i32) -> Result<bool> {
    let at = h.location(p)?;
    if !(within_distance(at, [2861, 3553, 1], 1) || within_distance(at, [2861, 3547, 1], 1)) {
        h.message(
            p,
            "You may only dust your hands while in the shotput throwing areas.",
        )?;
        return Ok(true);
    }
    if h.inventory_remove(p, GROUND_ASHES, amount)? {
        h.message(p, "You dust your hands with the finely ground ash.")?;
        h.set_attribute(p, "hand_dust", Attr::Bool(true))?;
    }
    Ok(true)
}

/// An Int attribute with a default (`getAttribute(key, int)`).
pub(crate) fn int_attr<H: Host + ?Sized>(
    h: &mut H,
    p: &H::Player,
    key: &str,
    default: i32,
) -> Result<i32> {
    match h.attribute(p, key)? {
        Some(Attr::Int(v)) => Ok(v),
        None => Ok(default),
        Some(other) => Err(Error::Binding(format!(
            "{key} is not an Integer: {other:?}"
        ))),
    }
}

/// A Boolean attribute with a default.
pub(crate) fn bool_attr<H: Host + ?Sized>(
    h: &mut H,
    p: &H::Player,
    key: &str,
    default: bool,
) -> Result<bool> {
    match h.attribute(p, key)? {
        Some(Attr::Bool(v)) => Ok(v),
        None => Ok(default),
        Some(other) => Err(Error::Binding(format!("{key} is not a Boolean: {other:?}"))),
    }
}
