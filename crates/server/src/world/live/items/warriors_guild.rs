//! The Warriors' Guild in the live world (`world::warriors_guild`, corpus
//! `fixtures/warriors-guild`): WarriorsGuild's NPC options ("claim-tokens"
//! on every NPC definition, "claim-shield" on 4287) with
//! ClaimTokenDialogue, DummyRoom (the dummies' "hit", the board's "view" and
//! its world pulse), ShotPutRoom (the piles' "throw" with its
//! getDestination, the `shot_put` dialogue and both pulses),
//! DustHandListeners ("dust-hands"), AnimationRoom (the animator's
//! use-with handler, its pulse, its MapZone's leave and the
//! `animation-room` logout listener) with AnimatedArmour (init, clear,
//! handleTickActions, onImpact, isAttackable, finalizeDeath) and
//! CyclopesRoom (its MapZone's leave and death, the doors, KamfreenaDial,
//! the token pulse and the `cyclopes` logout listener), BarrelRoom (the keg
//! pile's "pick-up", its pulses, its MapZone's leave, the equipment lock),
//! CatapultRoom (the board's "view", the launches, interface 411, its
//! MapZone's enter, leave and locationUpdate) and WGuildListeners (the
//! defensive shield's onEquip and onUnequip). The guild door is
//! `super::guild_doors`.
//!
//! The library's `Host` is [`Wg`] over the live world. Answered differently,
//! by name (docs/warriors-guild.md):
//! - The classes' pulses (`GameWorld.Pulser.submit`) are world pulses of
//!   the driver's pulser with delay 1 whose body runs the library's
//!   `Pulse.update` (its own delay and tick count, as the original's).
//! - The player attributes the classes keep (`dummy_ts`, `hand_dust`,
//!   `animated_set`, `cyclops_ticks`, `sent_dialogue`) live in this world's
//!   side map, dropped when the player is gone (none is saved).
//! - AnimatedArmour.handleTickActions runs before the NPC tick, whose base
//!   handleTickActions still runs after it (the kernel does not expose an
//!   override of it).
//! - CatapultRoom's "option:wield" on the shield is recorded as a skip: the
//!   original's EquipHandler listener answers "wield" first.
//! - Not installed (refused by name where reached): the shots' "take" item
//!   handlers (the live world has no item
//!   definition handlers for ground items: a thrown shot is taken as any
//!   ground item) and dialogue 4287 (claim-shield's NPC dialogue, other
//!   content).
use super::{super::host::Live, Ctx, Node, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    inventory::item::Item,
    pulses,
    world::{
        action_locks,
        animation::{Animation, Graphics},
        combat_pulse::{self as cp, impact},
        combat_swing::{BattleState, CombatStyle},
        content::java_plugin::lines,
        dialogue::{self as d, FacialExpression, Plugin, PluginBody, text},
        doors::{self, Location},
        force_movement as fm, ground_item, ground_manager as gm,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::{
            Container as Held,
            use_with::{HandlerData, OBJECT_TYPE},
        },
        player_managers::hint_icons::{self, Target},
        player_walk::NodeHandle,
        scenery::{self as builder, ReplaceMode},
        warriors_guild::{
            self as wg, Arg, Attr, ClaimTokens, Entity, Error, Expr, Guild, Key, Loc, Logout,
            Pulse, Registration, Result, Scenery,
        },
        zones::{self, Borders, EntityKind, Restriction, Zone},
    },
};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Mutex,
};

/// A class's `newInstance` over the statics.
type Init = dyn Fn(&mut Guild<P, P>, &mut Wg<'_, '_>) -> Result<()>;

/// The classes the scans name.
const PACKAGE: &str = "content.region.asgarnia.burthorpe.handlers.wguild";
pub const GUILD_CLASS: &str = "content.region.asgarnia.burthorpe.handlers.wguild.WarriorsGuild";
const DUMMY_CLASS: &str = "content.region.asgarnia.burthorpe.handlers.wguild.dummy.DummyRoom";
const SHOT_CLASS: &str = "content.region.asgarnia.burthorpe.handlers.wguild.shot.ShotPutRoom";
const DUST_CLASS: &str = "content.region.asgarnia.burthorpe.handlers.wguild.shot.DustHandListeners";
const ANIMATION_CLASS: &str =
    "content.region.asgarnia.burthorpe.handlers.wguild.animator.AnimationRoom";
const CYCLOPES_CLASS: &str =
    "content.region.asgarnia.burthorpe.handlers.wguild.cyclopes.CyclopesRoom";
const BARREL_CLASS: &str = "content.region.asgarnia.burthorpe.handlers.wguild.barrel.BarrelRoom";
const CATAPULT_CLASS: &str =
    "content.region.asgarnia.burthorpe.handlers.wguild.catapult.CatapultRoom";
const LISTENERS_CLASS: &str = "content.region.asgarnia.burthorpe.handlers.wguild.WGuildListeners";
const EQUIP_LAMBDA: &str =
    "content.region.asgarnia.burthorpe.handlers.wguild.WGuildListeners$defineListeners$1";
const UNEQUIP_LAMBDA: &str =
    "content.region.asgarnia.burthorpe.handlers.wguild.WGuildListeners$defineListeners$2";
const DUST_LAMBDA: &str =
    "content.region.asgarnia.burthorpe.handlers.wguild.shot.DustHandListeners$defineListeners$1";
/// The animator's UseWithHandler (`AnimationRoom$2`).
pub const ANIMATOR_HANDLER: usize = 68;

/// The room whose OptionHandler a scenery definition holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WgRoom {
    /// DummyRoom ("view" and "hit").
    Dummy,
    /// ShotPutRoom's anonymous OptionHandler ("throw").
    ShotPut,
    /// CyclopesRoom's anonymous OptionHandler ("open").
    Cyclopes,
    /// BarrelRoom's anonymous OptionHandler (the keg pile's "pick-up").
    Barrel,
    /// CatapultRoom's anonymous OptionHandler (the board's "view").
    Catapult,
}
impl WgRoom {
    pub fn class(self) -> &'static str {
        match self {
            WgRoom::Dummy => DUMMY_CLASS,
            WgRoom::ShotPut => {
                "content.region.asgarnia.burthorpe.handlers.wguild.shot.ShotPutRoom$1"
            }
            WgRoom::Cyclopes => {
                "content.region.asgarnia.burthorpe.handlers.wguild.cyclopes.CyclopesRoom$2"
            }
            WgRoom::Barrel => {
                "content.region.asgarnia.burthorpe.handlers.wguild.barrel.BarrelRoom$2"
            }
            WgRoom::Catapult => {
                "content.region.asgarnia.burthorpe.handlers.wguild.catapult.CatapultRoom$2"
            }
        }
    }
    /// `getDestination(n, node)`: ShotPutRoom's handler's override, the
    /// others OptionHandler's null.
    pub fn destination(self, object: &doors::Scenery) -> Option<Location> {
        match self {
            WgRoom::ShotPut => {
                let [x, y, z] = Guild::<P, P>::shot_put_destination(&scenery_of(object));
                Some(Location::new(x, y, z))
            }
            _ => None,
        }
    }
}

/// A room's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct WgScenery(pub WgRoom);
impl option_handler::NativeOptionHandler for WgScenery {}

/// DustHandListeners' `on(GROUND_ASHES, ITEM, "dust-hands")` lambda.
pub struct DustHands;
impl crate::world::component_objects::NativeObject for DustHands {}

/// WGuildListeners' `onEquip` (true) and `onUnequip` (false) lambdas of the
/// defensive shield.
pub struct ShieldListener(pub bool);
impl crate::world::component_objects::NativeObject for ShieldListener {}

/// CatapultRoom's ComponentPlugin on interface 411.
pub struct CatapultPlugin;
impl crate::world::component_objects::NativeObject for CatapultPlugin {}

/// The guild's state in this world.
#[derive(Default)]
pub struct WgWorld {
    /// The rooms' statics (none until installed).
    pub guild: Option<Guild<P, P>>,
    /// The submitted pulses: the pulser's handle and the library's pulse.
    pulses: Vec<(pulses::Handle, Pulse<P, P>)>,
    /// The classes' player attributes, by player node and key.
    attrs: HashMap<(usize, String), Attr<P>>,
    /// The logout listeners the classes put, by player node and key.
    logouts: HashMap<usize, BTreeMap<&'static str, Logout>>,
    /// The dialogue plugin being handled while the library speaks.
    talking: Option<Plugin<Live>>,
    /// The class whose `newInstance` is registering.
    installing: Option<&'static str>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "{}{what}",
        crate::world::content::REFUSED
    )))
}
fn loc(l: &Location) -> Loc {
    l.coordinates()
}
fn location([x, y, z]: Loc) -> Location {
    Location::new(x, y, z)
}
fn scenery_of(object: &doors::Scenery) -> Scenery {
    Scenery::new(
        object.id,
        object.location.coordinates(),
        object.shape,
        object.rotation,
    )
}
fn expression(e: Option<Expr>) -> i32 {
    FacialExpression::or_unset(e.map(|e| match e {
        Expr::Furious => FacialExpression::Furious,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
    }))
}

/// The library's Host over the live world, with the battle state of an
/// `onImpact` call, the style and message of an `isAttackable` call and the
/// door of a door option when there is one.
pub struct Wg<'a, 'b> {
    pub live: &'a mut Live,
    state: Option<&'b mut BattleState<Live>>,
    attackable: Option<(Option<CombatStyle>, bool)>,
    door: Option<doors::Handle>,
}

impl<'a> Wg<'a, '_> {
    fn new(live: &'a mut Live) -> Self {
        Self {
            live,
            state: None,
            attackable: None,
            door: None,
        }
    }
    fn node(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn container<T>(
        &mut self,
        p: &P,
        held: Held,
        f: impl FnOnce(&crate::inventory::container::Container) -> T,
    ) -> Result<T> {
        let container = Ctx(self.live)
            .container(&Self::node(p), held)
            .map_err(fail)?;
        Ok(f(&container))
    }
    fn entity(&self, p: &P) -> Entity<P, P> {
        if self.live.inner.is_player_node(p.node()) {
            Entity::Player(p.clone())
        } else {
            Entity::Npc(p.clone())
        }
    }
    fn of(e: &Entity<P, P>) -> &P {
        match e {
            Entity::Player(p) | Entity::Npc(p) => p,
        }
    }
    fn talking(&self) -> Result<Plugin<Live>> {
        self.live
            .round
            .wg
            .talking
            .clone()
            .ok_or_else(|| Error::Binding("a dialogue sender outside a dialogue".into()))
    }
    fn interpreter_lines(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Live, &d::Interpreter<Live>) -> d::Result<()>,
    ) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let sent = f(self.live, &interpreter);
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn scene_object(&mut self, at: Loc) -> Result<Option<doors::Handle>> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(location(at), -1, -1)
            .map_err(|e| Error::Binding(e.0))
    }
    fn ui(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let manager = self.live.inner.canonical(p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn locks(&mut self, p: &P) -> Result<action_locks::ActionLocks> {
        self.live.inner.state.locks(&p.0).map_err(fail)
    }
    fn ground(&mut self, id: i32, amount: i32, at: Loc, owner: &P, decay: i32) -> Result<()> {
        let item = Shared::new(Item::new(id, amount, 1000, &self.live.inner.items));
        let manager = self.live.walk.ground.manager.clone();
        let ground = ground_item::construct(
            self.live,
            &item,
            Some(location(at)),
            decay,
            Some(owner.0.clone()),
        )
        .map_err(fail)?;
        gm::create(self.live, &manager, Some(ground))
            .map(|_| ())
            .map_err(fail)
    }
}

impl wg::Host for Wg<'_, '_> {
    type Player = P;
    type Npc = P;

    fn register(&mut self, what: Registration) -> Result<()> {
        let class = self.live.round.wg.installing.unwrap_or(GUILD_CLASS);
        let live = &mut *self.live;
        match what {
            // WarriorsGuild's doors: super::guild_doors installs them.
            Registration::Scenery(_, _) if class == GUILD_CLASS => {}
            Registration::Scenery(id, key) => {
                let room = match class {
                    DUMMY_CLASS => WgRoom::Dummy,
                    SHOT_CLASS => WgRoom::ShotPut,
                    CYCLOPES_CLASS => WgRoom::Cyclopes,
                    BARREL_CLASS => WgRoom::Barrel,
                    CATAPULT_CLASS => WgRoom::Catapult,
                    other => return refuse(&format!("{other}'s scenery handlers")),
                };
                let plugin = option_handler::Handler::new(room.class(), WgScenery(room));
                let definition = live.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers
                    .write()
                    .insert(key.to_owned(), Property::OptionHandler(plugin));
            }
            // CatapultRoom's "option:wield" on the shield: EquipHandler's
            // listener answers "wield" first, so the original never reaches
            // it either.
            Registration::Item(_, _) if class == CATAPULT_CLASS => live.inner.not_ported.skip(
                "CatapultRoom's \"option:wield\" on the defensive shield (EquipHandler's \
                 \"wield\" listener answers first)",
            ),
            Registration::Item(_, _) => live.inner.not_ported.skip(
                "ShotPutRoom's \"option:take\" on the shots (no item definition handlers \
                 for ground items in the live world)",
            ),
            Registration::Npc(id, key) => live.put_content_npc_handler(id, key, GUILD_CLASS),
            Registration::NpcOption(option) => {
                live.set_content_npc_option_handler(option, GUILD_CLASS)
            }
            Registration::Plugin(name) => {
                let registry = live.round.talk.registry.clone();
                let defined = match name {
                    "ClaimTokenDialogue" => {
                        Plugin::prototype(ClaimBody::default()).init(live, &registry)
                    }
                    "KamfreenaDial" => {
                        Plugin::prototype(KamfreenaBody::default()).init(live, &registry)
                    }
                    // The rooms' anonymous OptionHandlers: their newInstance is
                    // the registrations that follow.
                    _ => Ok(()),
                };
                defined.map_err(fail)?;
            }
            Registration::UseWith(object, ids) => {
                let handler = Shared::new(HandlerData {
                    name: "AnimationRoom$2".into(),
                    allowed_nodes: Some(ids.to_vec()),
                    dynamic: false,
                    handler: ANIMATOR_HANDLER,
                });
                live.item_actions
                    .use_handlers
                    .add_handler(object, OBJECT_TYPE, &handler);
            }
            Registration::Listener(id, option @ ("equip" | "unequip")) => {
                let equip = option == "equip";
                let lambda = if equip { EQUIP_LAMBDA } else { UNEQUIP_LAMBDA };
                live.item_actions
                    .listeners
                    .add_equip(
                        id,
                        Function::new(FunctionKind::On, lambda, ShieldListener(equip)),
                        equip,
                    )
                    .map_err(fail)?;
            }
            Registration::Listener(id, option) => {
                let casing = super::super::global::RootCasing;
                let registry = live.item_actions.listeners.clone();
                let option: Vec<u16> = option.encode_utf16().collect();
                registry
                    .add_ids(
                        &casing,
                        &[id],
                        listeners::Kind::Item.ordinal(),
                        &[option],
                        Function::new(FunctionKind::On, DUST_LAMBDA, DustHands),
                    )
                    .map_err(fail)?;
            }
            Registration::Zone(name, [x1, y1, x2, y2], plane) => {
                let (zone, restrictions): (Zone<Live>, &[Restriction]) = match name {
                    "wg animation" => (Zone::new(Some(name), true, &[], AnimationArea), &[]),
                    "wg cyclopes" => (
                        Zone::new(Some(name), true, &[Restriction::RandomEvents], CyclopesArea),
                        &[],
                    ),
                    "wg barrel" => (Zone::new(Some(name), true, &[], BarrelArea), &[]),
                    "wg catapult" => (Zone::new(Some(name), true, &[], CatapultArea), &[]),
                    other => return refuse(&format!("the zone {other:?}")),
                };
                let _ = restrictions;
                let borders = match plane {
                    Some(z) => Borders::with_plane(x1, y1, x2, y2, z),
                    None => Borders::new(x1, y1, x2, y2),
                };
                zone.register(live, &borders).map_err(fail)?;
                zone.configure(live).map_err(fail)?;
            }
            Registration::Component(id) => {
                live.inner.registry.for_id(id).write().plugin =
                    Some(crate::world::component_objects::Plugin::new(CatapultPlugin));
            }
        }
        Ok(())
    }

    fn random(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| fail("RandomFunction.RANDOM.nextInt"))
    }
    fn randomize(&mut self, bound: i32) -> Result<i32> {
        wg::Host::random(self, bound)
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn submit(&mut self, pulse: Pulse<P, P>) -> Result<()> {
        // `GameWorld.Pulser.submit(pulse)`: the library counts the delay.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            format!("{PACKAGE}.{}", pulse.name()),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.wg.pulses.push((handle, pulse));
        Ok(())
    }

    fn player_active(&mut self, p: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(p.node()))
    }
    fn location(&mut self, p: &P) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| loc(&l))
            .ok_or(Error::Null)
    }
    fn static_level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::static_level(self.live, p, skill).map_err(fail)
    }
    fn add_experience(
        &mut self,
        p: &P,
        skill: i32,
        xp: f64,
        player_mod: Option<bool>,
    ) -> Result<()> {
        // addExperience(slot, xp) is addExperience(slot, xp, false).
        let added = cp::Host::add_experience(self.live, p, skill, xp, player_mod.unwrap_or(false));
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn tokens(&mut self, p: &P) -> Result<i32> {
        self.live
            .inner
            .with_profile(p, |profile| profile.saved.activity.warrior_guild_tokens)
            .map_err(fail)
    }
    fn set_tokens(&mut self, p: &P, tokens: i32) -> Result<()> {
        self.live
            .inner
            .with_profile(p, |profile| {
                profile.saved.activity.warrior_guild_tokens = tokens;
            })
            .map_err(fail)
    }
    fn update_tokens(&mut self, p: &P, amount: i32) -> Result<()> {
        self.live
            .inner
            .with_profile(p, |profile| {
                profile.saved.activity.update_warrior_tokens(amount);
            })
            .map_err(fail)
    }
    fn attribute(&mut self, p: &P, key: &str) -> Result<Option<Attr<P>>> {
        Ok(self
            .live
            .round
            .wg
            .attrs
            .get(&(p.node(), key.to_owned()))
            .cloned())
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: Attr<P>) -> Result<()> {
        self.live
            .round
            .wg
            .attrs
            .insert((p.node(), key.to_owned()), value);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        self.live.round.wg.attrs.remove(&(p.node(), key.to_owned()));
        Ok(())
    }
    fn run_energy(&mut self, p: &P) -> Result<f64> {
        Ok(self
            .live
            .inner
            .canonical(p)
            .player
            .settings()
            .fields
            .read()
            .run_energy)
    }
    fn update_run_energy(&mut self, p: &P, amount: f64) -> Result<()> {
        // Settings.updateRunEnergy(drain).
        let settings = self.live.inner.canonical(p).player.settings();
        let mut ctx = crate::world::live::inner::SettingsContext {
            inner: &mut self.live.inner,
            p: p.clone(),
        };
        let updated = settings.update_run_energy(&mut ctx, amount).map_err(fail);
        self.live.inner.drain(p);
        updated
    }
    fn movement_locked(&mut self, p: &P) -> Result<bool> {
        let locks = self.locks(p)?;
        let state = &mut self.live.inner.state;
        locks
            .is_kind_locked(
                action_locks::Kind::Movement,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn lock(&mut self, p: &P, ticks: i32) -> Result<()> {
        let locks = self.locks(p)?;
        let state = &mut self.live.inner.state;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn lock_all(&mut self, p: &P) -> Result<()> {
        let locks = self.locks(p)?;
        let state = &mut self.live.inner.state;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, p: &P) -> Result<()> {
        self.locks(p)?.unlock();
        Ok(())
    }
    fn equipment_lock(&mut self, p: &P, message: &str) -> Result<()> {
        // `Lock lock = new Lock(message); lock.lock();
        // getLocks().setEquipmentLock(lock)`.
        let locks = self.locks(p)?;
        let lock = action_locks::Lock::new(Some(message.encode_utf16().collect::<Vec<_>>().into()));
        lock.lock_forever(&mut self.live.inner.state, &mut action_locks::Clock)
            .map_err(fail)?;
        locks.set_equipment(Some(lock));
        Ok(())
    }
    fn unlock_equipment_lock(&mut self, p: &P) -> Result<()> {
        // `if (getEquipmentLock() != null) getEquipmentLock().unlock()`.
        if let Some(lock) = self.locks(p)?.get(action_locks::Kind::Equipment) {
            lock.unlock();
        }
        Ok(())
    }

    fn inventory_contains(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        self.container(p, Held::Inventory, |c| c.contains(id, amount))
    }
    fn has_space_for(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = Everyday(Ctx(self.live)).native(id, amount);
        self.container(p, Held::Inventory, |c| c.has_space_for(Some(&item)))?
            .map_err(fail)
    }
    fn inventory_add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        Everyday(Ctx(self.live))
            .add_to_inventory(&Self::node(p), id, amount)
            .map_err(fail)
    }
    fn inventory_add_or_drop(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        if wg::Host::inventory_add(self, p, id, amount)? {
            return Ok(());
        }
        let at = wg::Host::location(self, p)?;
        self.ground(id, amount, at, p, 200)
    }
    fn inventory_remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        everyday
            .remove_from_inventory(&Self::node(p), &item)
            .map_err(fail)
    }
    fn equipped(&mut self, p: &P, slot: i32) -> Result<Option<i32>> {
        self.container(p, Held::Equipment, |c| c.get(slot).map(|i| i.read().id()))
    }
    fn equipment_replace(&mut self, p: &P, slot: i32, id: Option<i32>) -> Result<()> {
        // `getEquipment().replace(item, slot)`: `new Item(id)` is one with
        // the default charge.
        cp::Host::equipment_replace(self.live, p, id.map(|id| (id, 1, 1000)), slot).map_err(fail)
    }
    fn wield(&mut self, _: &P, _: i32, _: &str) -> Result<()> {
        // Only CatapultRoom's "option:wield" handler calls it, which
        // EquipHandler's listener keeps from running.
        refuse("CatapultRoom's \"option:wield\" handler (EquipHandler's listener answers first)")
    }

    fn attack_style(&mut self, p: &P) -> Result<(i32, i32)> {
        let style = crate::world::combat_swing::Host::attack_style(self.live, p)
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok((style.style, style.bonus_type))
    }
    fn attack_animation(&mut self, p: &P) -> Result<i32> {
        let animation = cp::Host::attack_animation(self.live, p).map_err(fail)?;
        animation.map(|a| a.id()).ok_or(Error::Null)
    }
    fn manual_hit(&mut self, p: &P, amount: i32, delay: Option<i32>) -> Result<()> {
        let kind = Some(cp::HitsplatType::Normal);
        let hit = match delay {
            Some(ticks) => impact::manual_hit_delayed(self.live, p, Some(p), amount, kind, ticks),
            None => impact::manual_hit(self.live, p, Some(p), amount, kind),
        };
        self.live.inner.drain(p);
        hit.map(|_| ()).map_err(fail)
    }

    fn animate(&mut self, p: &P, id: i32) -> Result<()> {
        self.live
            .entity_visualize(p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn visualize(&mut self, p: &P, anim: i32, gfx: i32, height: i32) -> Result<()> {
        self.live
            .entity_visualize(
                p,
                Some(Animation::new(anim)),
                Some(Graphics::new(gfx, height, 0)),
            )
            .map_err(fail)
    }
    fn face_location(&mut self, p: &P, at: Loc) -> Result<()> {
        // player.faceLocation(at).
        self.live
            .inner
            .canonical(p)
            .player
            .masks()
            .face_location(Some(location(at)))
            .map(|_| ())
            .map_err(fail)
    }
    fn send_chat(&mut self, p: &P, text: &str) -> Result<()> {
        // `player.sendChat(text)`: the ForceChat mask.
        self.live
            .inner
            .canonical(p)
            .player
            .masks()
            .force_chat(text)
            .map(|_| ())
            .map_err(fail)
    }
    fn set_animations(&mut self, p: &P, render: Option<i32>) -> Result<()> {
        // `getAppearance().setAnimations(Animation.create(id))`, or
        // `setAnimations()` (the weapon's animations).
        let set = match render {
            Some(id) => super::super::appearance::set_render(&self.live.inner, p, id),
            None => super::super::appearance::set_animations(&self.live.inner, p),
        };
        self.live.inner.drain(p);
        set.map_err(fail)
    }
    fn set_stand_animation(&mut self, p: &P, id: i32) -> Result<()> {
        // `getAppearance().setStandAnimation(id)`: the cached stand slot.
        self.live
            .inner
            .canonical(p)
            .player
            .appearance()
            .set_animation(0, id)
            .map_err(fail)
    }
    fn appearance_sync(&mut self, p: &P) -> Result<()> {
        let synced = super::super::appearance::sync(&self.live.inner, p);
        self.live.inner.drain(p);
        synced.map_err(fail)
    }
    fn force_movement(&mut self, p: &P, to: Loc, direction: &str) -> Result<()> {
        // `ForceMovement.run(player, to).setDirection(Direction.SOUTH)`.
        let direction = match direction {
            "SOUTH" => fm::Direction::South,
            other => return refuse(&format!("ForceMovement direction {other}")),
        };
        self.live.force_movement_to(p, to, direction).map_err(fail)
    }
    fn walk_to(&mut self, e: &Entity<P, P>, _from: Loc, to: Loc) -> Result<()> {
        // Pathfinder.find(location, to).walk(entity): SMART, near.
        let node = Self::of(e).node();
        self.live
            .with_walk(|world| {
                let path =
                    world.find_path(node, location(to), crate::world::movement::SMART, true)?;
                world.walk_path(node, path)
            })
            .map_err(fail)
    }
    fn walking_reset(&mut self, p: &P) -> Result<()> {
        // `getWalkingQueue().reset()`.
        let node = p.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn add_path(&mut self, p: &P, x: i32, y: i32) -> Result<()> {
        // `getWalkingQueue().addPath(x, y)`.
        let node = p.node();
        self.live
            .with_walk(|world| world.queue_add(node, x, y))
            .map_err(fail)
    }
    fn set_run_disabled(&mut self, p: &P, disabled: bool) -> Result<()> {
        // `getWalkingQueue().setRunDisabled(disabled)`.
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        actor.queue.state.write().run_disabled = disabled;
        Ok(())
    }
    fn clear_pulses(&mut self, p: &P) -> Result<()> {
        // pulseManager.clear().
        let node = p.node();
        self.live
            .with_walk(|world| world.clear_pulses(node))
            .map_err(fail)
    }
    fn set_location(&mut self, p: &P, at: Loc) -> Result<()> {
        let node = p.node();
        let slot = self.live.inner.players.get_mut(&node).ok_or(Error::Null)?;
        super::super::walk::place(&self.live.inner.state, node, slot, &location(at)).map_err(fail)
    }
    fn autowalk_door(&mut self, p: &P, door: &Scenery) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation.
        let handle = match self.door.clone().filter(|h| h.read().id == door.id) {
            Some(h) => h,
            None => self.scene_object(door.loc)?.ok_or(Error::Null)?,
        };
        let mut opener = super::doors::Opener { live: self.live };
        let end = doors::end_location(&mut opener, p.node(), &handle).map_err(fail)?;
        doors::autowalk(&mut opener, p.node(), &handle, end)
            .map(|_| ())
            .map_err(fail)
    }

    fn message(&mut self, p: &P, text: &str) -> Result<()> {
        self.live.inner.message(p, text).map_err(fail)
    }
    fn send_messages(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        for line in lines {
            self.live.inner.message(p, line).map_err(fail)?;
        }
        Ok(())
    }
    fn send_dialogue(&mut self, p: &P, text_lines: &[&str]) -> Result<()> {
        self.interpreter_lines(p, |live, i| {
            i.send_dialogue(live, Some(&lines(text_lines))).map(|_| ())
        })
    }
    fn send_dialogues(
        &mut self,
        p: &P,
        npc: i32,
        expr: Option<Expr>,
        text_lines: &[&str],
    ) -> Result<()> {
        let e = expression(expr);
        self.interpreter_lines(p, |live, i| {
            i.send_dialogues(live, npc, e, false, &lines(text_lines))
                .map(|_| ())
        })
    }
    fn send_plain_message(&mut self, p: &P, hide: bool, text_lines: &[&str]) -> Result<()> {
        self.interpreter_lines(p, |live, i| {
            i.send_plain_message(live, hide, &lines(text_lines))
                .map(|_| ())
        })
    }
    fn send_item_message(&mut self, p: &P, id: i32, _: i32, text_lines: &[&str]) -> Result<()> {
        // `sendItemMessage(new Item(id, amount), ...)`: the model is the
        // item's; the amount is not shown.
        self.interpreter_lines(p, |live, i| {
            i.send_item_message_id(live, id, &lines(text_lines))
                .map(|_| ())
        })
    }
    fn send_options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        self.interpreter_lines(p, |live, i| {
            i.send_options(live, Some(text(title)), &lines(options))
                .map(|_| ())
        })
    }
    fn open_dialogue(&mut self, p: &P, key: Key, args: &[Arg<P>]) -> Result<()> {
        let args: Vec<d::Arg<Live>> = args
            .iter()
            .map(|a| match a {
                Arg::Npc(n) => d::Arg::Npc(n.clone()),
                Arg::Int(v) => d::Arg::Int(*v),
                Arg::Bool(v) => d::Arg::Bool(*v),
            })
            .collect();
        let interpreter = self.live.interpreter_of(p);
        let opened = match key {
            Key::Id(id) => interpreter.open(self.live, id, &args),
            Key::Name(name) => interpreter.open_named(self.live, Some(&text(name)), &args),
        };
        self.live.inner.drain(p);
        match opened {
            Ok(true) => Ok(()),
            Ok(false) => refuse(&format!("dialogue plugin {key:?} (no ported plugin)")),
            Err(e) => {
                self.live.end_refused_dialogue(p, &format!("{e:?}"));
                Err(fail(e))
            }
        }
    }
    fn player_line(&mut self, p: &P, text_lines: &[&str]) -> Result<()> {
        let plugin = self.talking()?;
        let sent = plugin.player_lines(self.live, &lines(text_lines));
        self.live.inner.drain(p);
        sent.map(|_| ()).map_err(fail)
    }
    fn npc_line(&mut self, p: &P, npc: i32, text_lines: &[&str]) -> Result<()> {
        let plugin = self.talking()?;
        let sent = plugin.npc_id(self.live, npc, &lines(text_lines));
        self.live.inner.drain(p);
        sent.map(|_| ()).map_err(fail)
    }
    fn end_dialogue(&mut self, p: &P) -> Result<()> {
        let plugin = self.talking()?;
        let ended = plugin.end(self.live);
        self.live.inner.drain(p);
        ended.map_err(fail)
    }
    fn close_chatbox(&mut self, p: &P) -> Result<()> {
        // interfaceManager.closeChatbox().
        let manager = self.live.inner.canonical(p).player.manager();
        let closed = d::Host::close_chatbox(self.live, manager);
        self.live.inner.drain(p);
        closed.map_err(fail)
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        let opened =
            crate::world::player_death::Host::open_component(self.live, &p.0, id).map_err(fail);
        self.live.inner.drain(p);
        opened
    }
    fn remove_tabs(&mut self, p: &P, tabs: &[i32]) -> Result<()> {
        self.ui(p, |inner, m| {
            crate::world::interfaces::remove_tabs(inner, m, tabs)
        })
    }
    fn open_tab(&mut self, p: &P, slot: i32, id: i32) -> Result<()> {
        // `openTab(slot, new Component(id))`.
        self.ui(p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_tab(inner, m, slot, &c)
        })
    }
    fn set_viewed_tab(&mut self, p: &P, tab: i32) -> Result<()> {
        self.ui(p, |inner, m| {
            crate::world::interfaces::set_viewed_tab(inner, m, tab)
        })
    }
    fn restore_tabs(&mut self, p: &P) -> Result<()> {
        self.ui(p, crate::world::interfaces::restore_tabs)
    }
    fn set_varp(&mut self, p: &P, varp: i32, value: i32) -> Result<()> {
        // ContentAPI setVarp(player, varp, value): not saved.
        let set = self.live.inner.variables(p, |ctx, owner| {
            crate::world::content_api::vars::set_varp(ctx, owner, varp, value, false)
        });
        self.live.inner.drain(p);
        set.map_err(fail)
    }
    fn play_audio(&mut self, p: &P, id: i32) -> Result<()> {
        // playAudio(player, id): delay 0, one loop.
        self.live
            .inner
            .queue_native(p, rs09_protocol::game::updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn set_child_index(&mut self, p: &P, node: &Scenery, index: i32) -> Result<()> {
        // `Scenery.setChildIndex(player, index)`: the definition's varbit,
        // else its varp; a child (no children of its own) reads its
        // wrapper's, the map's object at its tile.
        let mut definition = self.live.walk.scene.definitions.for_id(node.id);
        if definition.read().children_ids.is_none()
            && let Some(wrapper) = self.scene_object(node.loc)?
        {
            let id = wrapper.read().id;
            definition = self.live.walk.scene.definitions.for_id(id);
        }
        let (file, config) = {
            let d = definition.read();
            (d.config_file_id, d.config_id)
        };
        let set = if file > -1 {
            self.live.inner.variables(p, |ctx, owner| {
                crate::world::content_api::vars::set_varbit(ctx, owner, file, index, false)
            })
        } else if config > -1 {
            self.live.inner.variables(p, |ctx, owner| {
                crate::world::content_api::vars::set_varp(ctx, owner, config, index, false)
            })
        } else {
            Ok(())
        };
        self.live.inner.drain(p);
        set.map_err(fail)
    }
    fn put_logout(&mut self, p: &P, listener: Logout) -> Result<()> {
        self.live
            .round
            .wg
            .logouts
            .entry(p.node())
            .or_default()
            .insert(listener.key(), listener);
        Ok(())
    }
    fn remove_logout(&mut self, p: &P, key: &str) -> Result<()> {
        if let Some(listeners) = self.live.round.wg.logouts.get_mut(&p.node()) {
            listeners.remove(key);
        }
        Ok(())
    }
    fn hint_icon(&mut self, p: &P, npc: &P) -> Result<()> {
        let registered =
            hint_icons::register(self.live, p, Some(&Target::Entity(npc.0.clone()))).map_err(fail);
        self.live.inner.drain(p);
        registered.map(|_| ())
    }
    fn clear_hint_icons(&mut self, p: &P) -> Result<()> {
        let cleared = hint_icons::clear(self.live, p).map_err(fail);
        self.live.inner.drain(p);
        cleared
    }

    fn object_at(&mut self, at: Loc) -> Result<Option<Scenery>> {
        Ok(self.scene_object(at)?.map(|o| scenery_of(&o.read())))
    }
    fn replace(&mut self, old: &Scenery, new: &Scenery, ticks: i32) -> Result<()> {
        // SceneryBuilder.replace(old, new, restoreTicks).
        let Some(old) = self.scene_object(old.loc)? else {
            return Err(Error::Null);
        };
        let new = crate::world::scenery_node::construct(
            &mut self.live.walk.scene.definitions,
            new.id,
            location(new.loc),
            new.kind,
            new.rotation,
            false,
        )
        .map_err(fail)?;
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&old),
            Some(&new),
            ReplaceMode::Temporary { clip: true, ticks },
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn animate_object(&mut self, object: &Scenery, anim: i32) -> Result<()> {
        let animated = crate::world::command_packets::AnimatedObject {
            location: object.loc,
            kind: object.kind,
            rotation: object.rotation,
        };
        self.live
            .flag_scenery_animation(animated, anim)
            .map_err(Error::Binding)
    }
    fn ground_item(
        &mut self,
        id: i32,
        amount: i32,
        at: Loc,
        owner: &P,
        decay: Option<i32>,
    ) -> Result<()> {
        self.ground(id, amount, at, owner, decay.unwrap_or(200))
    }
    fn projectile(&mut self, from: Loc, to: Loc, id: i32, rest: [i32; 6]) -> Result<()> {
        let [
            start_height,
            end_height,
            start_delay,
            speed,
            angle,
            distance,
        ] = rest;
        self.live
            .projectile_send(super::super::combat::projectiles::Projectile {
                source_location: Some(location(from)),
                victim: None,
                end_location: Some(location(to)),
                id,
                start_height,
                end_height,
                start_delay,
                speed,
                angle,
                distance,
            })
            .map_err(fail)
    }

    fn npc_new(&mut self, id: i32, at: Loc) -> Result<P> {
        self.live
            .npc_new_transient(id, Some(location(at)), None)
            .map(P)
            .map_err(fail)
    }
    fn npc_init(&mut self, n: &P) -> Result<()> {
        // super.init(): NPC.init (no class).
        self.live.npc_init_base(n.node()).map_err(fail)
    }
    fn npc_clear(&mut self, n: &P) -> Result<()> {
        self.live.npc_clear(&n.0).map_err(fail)
    }
    fn npc_active(&mut self, n: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(n.node()))
    }
    fn npc_location(&mut self, n: &P) -> Result<Loc> {
        wg::Host::location(self, n)
    }
    fn npc_id(&mut self, n: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn npc_animate(&mut self, n: &P, id: i32) -> Result<()> {
        self.live
            .npc_animate(n.node(), Some(Animation::new(id)), None)
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_chat(&mut self, n: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(n.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_attack(&mut self, n: &P, target: &P) -> Result<()> {
        self.live.combat_attack(n, target).map_err(fail)
    }
    fn npc_attacking(&mut self, n: &P) -> Result<bool> {
        crate::world::npc_behaviour::Host::is_attacking(self.live, n).map_err(fail)
    }
    fn npc_stop_combat(&mut self, n: &P) -> Result<()> {
        self.live.combat_stop_of(n.node()).map_err(fail)
    }
    fn npc_lifepoints(&mut self, n: &P) -> Result<(i32, i32)> {
        use crate::world::combat_swing::Host as _;
        Ok((
            self.live.lifepoints(n).map_err(fail)?,
            self.live.maximum_lifepoints(n).map_err(fail)?,
        ))
    }
    fn npc_on_impact_base(&mut self, n: &P, entity: &Entity<P, P>) -> Result<()> {
        let state = self.state.as_deref_mut().ok_or(Error::Null)?;
        crate::world::npc_behaviour::combat::on_impact(self.live, n, Some(Self::of(entity)), state)
            .map_err(fail)
    }
    fn npc_attackable_base(&mut self, n: &P, entity: &Entity<P, P>) -> Result<bool> {
        let (style, message) = self.attackable.ok_or(Error::Null)?;
        crate::world::npc_behaviour::combat::is_attackable(
            self.live,
            n,
            Self::of(entity),
            style,
            message,
        )
        .map_err(fail)
    }
}

/// Runs `f` with the rooms' statics taken out and put back.
fn with_guild<T>(
    h: &mut Wg<'_, '_>,
    f: impl FnOnce(&mut Guild<P, P>, &mut Wg<'_, '_>) -> Result<T>,
) -> Result<T> {
    let mut guild = h
        .live
        .round
        .wg
        .guild
        .take()
        .ok_or_else(|| Error::Binding("the Warriors' Guild's statics are in use".into()))?;
    let result = f(&mut guild, h);
    h.live.round.wg.guild = Some(guild);
    result
}

fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("Warriors' Guild dialogue: {other:?}")),
    }
}

/// Runs a dialogue body with its plugin as the speaker.
fn speak<T>(
    host: &mut Live,
    this: &Plugin<Live>,
    f: impl FnOnce(&mut Wg<'_, '_>, &P) -> Result<T>,
) -> d::Result<T> {
    let p = P(this.player().ok_or(d::Error::Null)?);
    let previous = host.round.wg.talking.replace(this.clone());
    let result = f(&mut Wg::new(host), &p);
    host.round.wg.talking = previous;
    host.inner.drain(&p);
    result.map_err(dialogue_error)
}

/// ClaimTokenDialogue (`wg:claim-tokens`).
#[derive(Default)]
pub struct ClaimBody(Mutex<ClaimTokens>);
impl PluginBody<Live> for ClaimBody {
    fn class_name(&self) -> &str {
        "ClaimTokenDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&text(
            "wg:claim-tokens",
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ClaimBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[d::Arg<Live>]) -> d::Result<bool> {
        // `npcId = (int) args[0]`.
        let id = match args.first() {
            Some(d::Arg::Int(id)) => *id,
            Some(_) => return Err(d::Error::Cast),
            None => return Err(d::Error::Index),
        };
        let opened = speak(host, this, |h, p| ClaimTokens::open(h, p, id))?;
        *self.0.lock().map_err(|_| d::Error::Null)? = opened;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, _: i32) -> d::Result<bool> {
        let mut claim = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let handled = speak(host, this, |h, p| claim.handle(h, p))?;
        *self.0.lock().map_err(|_| d::Error::Null)? = claim;
        Ok(handled)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// ShotPutRoom as the `shot_put` dialogue: its `lowWeight` field.
#[derive(Default)]
pub struct ShotBody(Mutex<bool>);
impl PluginBody<Live> for ShotBody {
    fn class_name(&self) -> &str {
        "ShotPutRoom"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&text("shot_put"))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ShotBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[d::Arg<Live>]) -> d::Result<bool> {
        // `lowWeight = (boolean) args[0]`.
        let low = match args.first() {
            Some(d::Arg::Bool(v)) => *v,
            Some(_) => return Err(d::Error::Cast),
            None => return Err(d::Error::Index),
        };
        *self.0.lock().map_err(|_| d::Error::Null)? = low;
        speak(host, this, |h, p| Guild::<P, P>::shot_open(h, p))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let low = *self.0.lock().map_err(|_| d::Error::Null)?;
        speak(host, this, |h, p| {
            Guild::<P, P>::shot_handle(h, p, low, button)
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// KamfreenaDial (`defender entry`): its `defender` field.
#[derive(Default)]
pub struct KamfreenaBody(Mutex<i32>);
impl PluginBody<Live> for KamfreenaBody {
    fn class_name(&self) -> &str {
        "KamfreenaDial"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&text(
            "defender entry",
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, KamfreenaBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[d::Arg<Live>]) -> d::Result<bool> {
        let defender = match args.first() {
            Some(d::Arg::Int(v)) => *v,
            Some(_) => return Err(d::Error::Cast),
            None => return Err(d::Error::Index),
        };
        *self.0.lock().map_err(|_| d::Error::Null)? = defender;
        this.set_stage(0);
        speak(host, this, |h, p| {
            Guild::<P, P>::kamfreena_open(h, p, defender)
        })
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, _: i32) -> d::Result<bool> {
        let defender = *self.0.lock().map_err(|_| d::Error::Null)?;
        let stage = this.stage();
        let next = speak(host, this, |h, p| {
            Guild::<P, P>::kamfreena_handle(h, p, defender, stage)
        })?;
        if next != stage {
            this.set_stage(next);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        Error::Binding(text) => zones::Error::Binding(text),
    }
}

/// AnimationRoom's MapZone: `leave` of a player.
pub struct AnimationArea;
impl zones::Behavior<Live> for AnimationArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        let p = P(entity.clone());
        let mut h = Wg::new(host);
        let left = with_guild(&mut h, |g, h| g.animation_leave(h, &p)).map_err(zerr);
        host.inner.drain(&p);
        host.wg_prune_armours();
        left
    }
}

/// BarrelRoom's MapZone: `leave` of a player.
pub struct BarrelArea;
impl zones::Behavior<Live> for BarrelArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        let p = P(entity.clone());
        let mut h = Wg::new(host);
        let left = with_guild(&mut h, |g, h| g.barrel_leave(h, &p)).map_err(zerr);
        host.inner.drain(&p);
        left
    }
}

/// CatapultRoom's MapZone: `enter`, `leave` and `locationUpdate` of a
/// player.
pub struct CatapultArea;
impl zones::Behavior<Live> for CatapultArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        if matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            let p = P(entity.clone());
            let mut h = Wg::new(host);
            let entered = with_guild(&mut h, |g, h| g.catapult_enter(h, &p)).map_err(zerr);
            host.inner.drain(&p);
            entered?;
        }
        // `super.enter(e)`.
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        let p = P(entity.clone());
        let mut h = Wg::new(host);
        let left = with_guild(&mut h, |g, h| g.catapult_leave(h, &p)).map_err(zerr);
        host.inner.drain(&p);
        left
    }
    fn location_update(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        last: Option<&Location>,
    ) -> zones::Result<()> {
        let (true, Some(last)) = (host.inner.is_player_node(entity.node), last) else {
            return Ok(());
        };
        let p = P(entity.clone());
        let moved = Guild::<P, P>::catapult_moved(&mut Wg::new(host), &p, loc(last)).map_err(zerr);
        host.inner.drain(&p);
        moved
    }
}

/// CyclopesRoom's MapZone: `leave` of a player and `death`.
pub struct CyclopesArea;
impl zones::Behavior<Live> for CyclopesArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        let p = P(entity.clone());
        let mut h = Wg::new(host);
        let left = with_guild(&mut h, |g, h| g.cyclopes_leave(h, &p, logout)).map_err(zerr);
        host.inner.drain(&p);
        left
    }
    fn death(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        killer: Option<&NodeHandle>,
    ) -> zones::Result<bool> {
        // `killer instanceof Player && e instanceof NPC`.
        let Some(killer) = killer else {
            return Ok(false);
        };
        if !host.inner.is_player_node(killer.node)
            || !host.inner.npcs.rows.contains_key(&entity.node)
        {
            return Ok(false);
        }
        let (npc, k) = (P(entity.clone()), P(killer.clone()));
        let mut h = Wg::new(host);
        let died = with_guild(&mut h, |g, h| g.cyclopes_death(h, &npc, &k)).map_err(zerr);
        host.inner.drain(&k);
        died
    }
}

impl Live {
    /// The classes' `newInstance` (and WGuildListeners', DustHandListeners'
    /// `defineListeners`), each if the class scans name it.
    pub fn install_warriors_guild(&mut self) -> std::result::Result<(), String> {
        let initializable = crate::startup::scan::section("scan.initializable");
        let content = crate::startup::scan::section("scan.contentInterfaces");
        self.round.wg.guild = Some(Guild::default());
        let run =
            |live: &mut Live, class: &'static str, f: &Init| -> std::result::Result<(), String> {
                live.round.wg.installing = Some(class);
                let mut h = Wg::new(live);
                let done = with_guild(&mut h, |g, h| f(g, h));
                live.round.wg.installing = None;
                done.map_err(|e| format!("{class}: {e:?}"))
            };
        if initializable.contains(&GUILD_CLASS) {
            run(self, GUILD_CLASS, &|_, h| wg::init_guild(h))?;
        }
        if initializable.contains(&DUMMY_CLASS) {
            run(self, DUMMY_CLASS, &|g, h| g.init_dummy(h))?;
        }
        if initializable.contains(&SHOT_CLASS) {
            run(self, SHOT_CLASS, &|_, h| Guild::<P, P>::init_shot_put(h))?;
            // The DialoguePlugin's own init (`shot_put`).
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(ShotBody::default())
                .init(self, &registry)
                .map_err(|e| format!("{SHOT_CLASS}: {e:?}"))?;
        }
        if initializable.contains(&ANIMATION_CLASS) {
            run(self, ANIMATION_CLASS, &|_, h| {
                Guild::<P, P>::init_animation(h)
            })?;
        }
        if initializable.contains(&CYCLOPES_CLASS) {
            run(self, CYCLOPES_CLASS, &|g, h| g.init_cyclopes(h))?;
        }
        if initializable.contains(&BARREL_CLASS) {
            run(self, BARREL_CLASS, &|g, h| g.init_barrel(h))?;
        }
        if initializable.contains(&CATAPULT_CLASS) {
            run(self, CATAPULT_CLASS, &|g, h| g.init_catapult(h))?;
        }
        if content.contains(&LISTENERS_CLASS) {
            run(self, LISTENERS_CLASS, &|_, h| wg::init_listeners(h))?;
        }
        if content.contains(&DUST_CLASS) {
            run(self, DUST_CLASS, &|_, h| wg::init_dust(h))?;
        }
        Ok(())
    }

    /// WarriorsGuild.handle of an NPC ("claim-tokens", "claim-shield").
    pub fn wg_npc_option(&mut self, p: &P, npc: &P, option: &str) -> Result<bool> {
        let mut h = Wg::new(self);
        let handled = wg::npc_option(&mut h, p, npc, option);
        self.inner.drain(p);
        handled
    }

    /// A room's scenery handler.
    pub fn wg_scenery_handle(
        &mut self,
        p: &P,
        room: WgRoom,
        object: &doors::Handle,
    ) -> Result<bool> {
        let scenery = scenery_of(&object.read());
        let mut h = Wg::new(self);
        h.door = Some(object.clone());
        let handled = match room {
            WgRoom::Dummy => with_guild(&mut h, |g, h| g.dummy_handle(h, p, &scenery)),
            WgRoom::ShotPut => Guild::<P, P>::shot_throw(&mut h, p, scenery.id),
            WgRoom::Cyclopes => with_guild(&mut h, |g, h| g.cyclopes_door(h, p, &scenery)),
            WgRoom::Barrel => Guild::<P, P>::barrel_pick_up(&mut h, p, &scenery),
            WgRoom::Catapult => Guild::<P, P>::catapult_view(&mut h, p),
        };
        self.inner.drain(p);
        handled
    }

    /// The animator's use-with handler.
    pub fn wg_animator_use(
        &mut self,
        p: &P,
        event: &crate::world::packet_handlers::use_with::Event<Node>,
    ) -> Result<bool> {
        let (Node::Item(item), Node::Scenery(object)) = (&event.used, &event.with) else {
            return Err(Error::Binding("the animator used with a non-item".into()));
        };
        let id = item.read().id();
        let scenery = scenery_of(&object.read());
        let mut h = Wg::new(self);
        let handled = with_guild(&mut h, |g, h| g.animator_use(h, p, id, &scenery));
        self.inner.drain(p);
        handled
    }

    /// The defensive shield's `onEquip` (true) or `onUnequip` (false).
    pub fn wg_shield_listener(&mut self, player: &Node, equip: bool) -> Result<bool> {
        let Node::Player(p) = player else {
            return Err(Error::Binding(
                "the defensive shield on a non-player".into(),
            ));
        };
        let p = P(p.clone());
        let mut h = Wg::new(self);
        let allowed = if equip {
            wg::shield_equip(&mut h, &p)
        } else {
            wg::shield_unequip(&mut h, &p)
        };
        self.inner.drain(&p);
        allowed
    }

    /// Interface 411's buttons (CatapultRoom's ComponentPlugin).
    pub fn wg_catapult_button(&mut self, p: &P, button: i32) -> Result<bool> {
        let handled = Guild::<P, P>::catapult_button(&mut Wg::new(self), p, button);
        self.inner.drain(p);
        handled
    }

    /// Ground ashes' "dust-hands".
    pub fn wg_dust_hands(&mut self, player: &Node, node: &Node) -> Result<bool> {
        let (Node::Player(p), Node::Item(item)) = (player, node) else {
            return Err(Error::Binding("dust-hands of a non-item".into()));
        };
        let p = P(p.clone());
        let amount = item.read().amount();
        let handled = wg::dust_hands(&mut Wg::new(self), &p, amount);
        self.inner.drain(&p);
        handled
    }

    /// A pulse of the classes by identity: `Some` with whether the runner
    /// drops it.
    pub fn wg_pulse_body(&mut self, handle: &pulses::Handle) -> Option<Result<bool>> {
        let at = self
            .round
            .wg
            .pulses
            .iter()
            .position(|(h, _)| h.same(handle))?;
        let (handle, mut pulse) = self.round.wg.pulses.remove(at);
        // The attributes and listeners of players who are gone.
        let players = &self.inner.players;
        self.round
            .wg
            .attrs
            .retain(|(n, _), _| players.contains_key(n));
        let mut h = Wg::new(self);
        let done = with_guild(&mut h, |g, h| g.update(&mut pulse, h));
        self.drain_all();
        self.wg_prune_armours();
        match done {
            Ok(false) => {
                self.round.wg.pulses.push((handle, pulse));
                Some(Ok(false))
            }
            finished => {
                pulses::stop_base(&handle);
                Some(finished.map(|_| true))
            }
        }
    }

    /// The `animation-room` and `cyclopes` logout listeners.
    pub fn wg_logout_listeners(&mut self, p: &P) -> std::result::Result<(), String> {
        let Some(listeners) = self.round.wg.logouts.remove(&p.node()) else {
            return Ok(());
        };
        let mut h = Wg::new(self);
        for listener in listeners.into_values() {
            match listener {
                Logout::Animation(set) => Guild::<P, P>::armour_logout(&mut h, p, set),
                Logout::Cyclopes => Guild::<P, P>::cyclopes_logout(&mut h, p),
            }
            .map_err(|e| format!("{} logout listener: {e:?}", listener.key()))?;
        }
        self.inner.drain(p);
        Ok(())
    }

    /// Whether the NPC is an AnimatedArmour.
    pub fn wg_is_armour(&self, npc: &P) -> bool {
        self.round
            .wg
            .guild
            .as_ref()
            .is_some_and(|g| g.armour(npc).is_some())
    }

    /// The armours that were cleared leave the statics.
    fn wg_prune_armours(&mut self) {
        let inner = &self.inner;
        if let Some(g) = self.round.wg.guild.as_mut() {
            g.armours
                .retain(|a| inner.npcs.rows.get(&a.npc.node()).is_some_and(|r| r.active));
        }
    }

    /// AnimatedArmour.handleTickActions, before the NPC tick.
    pub fn wg_armour_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        if !self.wg_is_armour(npc) {
            return None;
        }
        let mut h = Wg::new(self);
        let ticked = with_guild(&mut h, |g, h| g.armour_tick(h, npc));
        self.drain_all();
        Some(ticked.map_err(|e| crate::world::npc::Error::Binding(format!("{e:?}"))))
    }

    /// AnimatedArmour.finalizeDeath(killer).
    pub fn wg_armour_death(&mut self, npc: &P, killer: &P) -> Option<Result<()>> {
        if !self.wg_is_armour(npc) {
            return None;
        }
        let mut h = Wg::new(self);
        let entity = h.entity(killer);
        let died = with_guild(&mut h, |g, h| g.armour_death(h, npc, Some(&entity)));
        self.drain_all();
        self.wg_prune_armours();
        Some(died)
    }

    /// AnimatedArmour.onImpact(entity, state).
    pub fn wg_armour_impact(
        &mut self,
        npc: &P,
        attacker: Option<&P>,
        state: &mut BattleState<Live>,
    ) -> Result<()> {
        let attacker = attacker.ok_or(Error::Null)?;
        let mut h = Wg {
            live: self,
            state: Some(state),
            attackable: None,
            door: None,
        };
        let entity = h.entity(attacker);
        let hit = with_guild(&mut h, |g, h| g.armour_impact(h, npc, &entity));
        self.drain_all();
        hit
    }

    /// AnimatedArmour.isAttackable(entity, style, message).
    pub fn wg_armour_attackable(
        &mut self,
        npc: &P,
        attacker: &P,
        style: Option<CombatStyle>,
        message: bool,
    ) -> Result<bool> {
        let mut h = Wg {
            live: self,
            state: None,
            attackable: Some((style, message)),
            door: None,
        };
        let entity = h.entity(attacker);
        let attackable = with_guild(&mut h, |g, h| g.armour_attackable(h, npc, &entity));
        self.drain_all();
        attackable
    }
}
