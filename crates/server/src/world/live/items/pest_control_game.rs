//! The Pest Control game in the live world (`world::pest_control`, corpus
//! `fixtures/pest-control`): PestControlActivityPlugin's three activities
//! (their pulses on `GameWorld.Pulser`, the activity zones on region 10536
//! and on each session's copy), PestControlSession on a copy of 10536
//! (`DynamicRegion.create`), PCPortalNPC, PCSquireNPC and the seven pests
//! as runtime NPCs whose overrides are reached by node (tick, onImpact,
//! finalizeDeath, commenceDeath, isAttackable), PCObjectHandler on the
//! scenery definitions, PCLanderZone and PCIslandZone, PestControlSquire on
//! NPC 3781 and SquireDialogue (3781, 3790).
//!
//! A player's `PestControlSession` extension and an NPC's are kept by node
//! ([`PcWorld::player_sessions`], [`PcWorld::npc_sessions`]); the session
//! objects are the library's ([`crate::world::pest_control::World`]).
//!
//! Not bound here, each refused or skipped by name where it is reached:
//! the novice and intermediate landers' test bots
//! (`PvMBotsBuilder.createPestControlTestBot`, the `bots` package is not
//! ported: the first crossing logs a skip and boards the player),
//! VoidSealPlugin (no item handler is installed: a seal's "rub" and
//! "operate" keep the item's default handling), PCTorcherNPC's
//! TorcherSpell (a torcher keeps its magic style without an autocast spell),
//! `shouldPreventStacking` (the live movement asks no NPC class), and
//! `PulseManager.cancelDeathTask` of a player who is dying at the game's end.
//! SquireDialogue has no JVM corpus of its own; its bodies follow the
//! pinned source.
use super::{super::host::Live, Ctx, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    inventory::item::Item as NativeItem,
    pulses,
    world::{
        action_locks,
        animation::{Animation, Graphics, Priority},
        combat_pulse as cp, combat_swing as cs,
        dialogue::{self as d, Arg, Entity, Lines, Plugin, PluginBody},
        doors::Location,
        dynamic_region,
        entity_regions::Select,
        pest_control::{
            self as pc, Boat, Class, Destination, Error, Face, Hitsplat, Host, Loc, Pulse, Result,
            Source, Style, World, npcs, objects,
        },
        player_walk::NodeHandle,
        region, region_activity,
        scenery::{self as builder, ReplaceMode},
        zones::{self, Borders, EntityKind, Restriction, Zone},
    },
};
use std::collections::{HashMap, HashSet};

/// The scanned class.
pub const ACTIVITY_CLASS: &str = "content.minigame.pestcontrol.PestControlActivityPlugin";
/// PCObjectHandler.
pub const OBJECT_CLASS: &str = "content.minigame.pestcontrol.PCObjectHandler";
/// PestControlSquire.
pub const SQUIRE_CLASS: &str = "content.minigame.pestcontrol.PestControlSquire";
/// SquireDialogue.
pub const DIALOGUE_CLASS: &str = "content.minigame.pestcontrol.SquireDialogue";
/// PCLanderZone.
pub const LANDER_CLASS: &str = "content.minigame.pestcontrol.PCLanderZone";

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// PCObjectHandler on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct PcObjectPlugin;
impl option_handler::NativeOptionHandler for PcObjectPlugin {}

/// A scenery the package holds: `Scenery.equals` is the id, location,
/// rotation and type.
#[derive(Clone)]
pub struct Obj(pub crate::world::doors::Handle);
impl PartialEq for Obj {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (self.0.read(), other.0.read());
        a.id == b.id
            && a.location.coordinates() == b.location.coordinates()
            && a.rotation == b.rotation
            && a.shape == b.shape
    }
}
impl std::fmt::Debug for Obj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let o = self.0.read();
        write!(f, "Scenery({} {:?})", o.id, o.location.coordinates())
    }
}

/// The game's state in the live world.
#[derive(Default)]
pub struct PcWorld {
    /// Whether the class scan named PestControlActivityPlugin.
    pub installed: bool,
    pub world: World<usize, usize, Obj, i32>,
    /// The submitted world pulses.
    pub pulses: Vec<(pulses::Handle, Pulse<usize, usize, Obj>)>,
    /// The activity zones (the activity objects as MapZones).
    pub zones: HashMap<Boat, Zone<Live>>,
    /// The copies of 10536 by region id.
    pub regions: HashMap<i32, region::Handle>,
    /// `getExtension(PestControlSession.class)` of players and NPCs.
    pub player_sessions: HashMap<usize, usize>,
    pub npc_sessions: HashMap<usize, usize>,
    /// The classes `ClassScanner.definePlugin` registered.
    pub defined: HashSet<&'static str>,
    /// `GameWorld.PCnBotsSpawned`, `PCiBotsSpawned`.
    pub bots: [bool; 2],
    /// PCLanderZone and PCIslandZone.
    pub lander: Option<Zone<Live>>,
    pub island: Option<Zone<Live>>,
    /// The NPCs `NPC.create` made here (transient NPCs,
    /// `Live::npc_new_transient`), each held while the package can still
    /// reach it: [`Live::pc_reclaim`] lets go of the rest.
    pub kept: HashMap<usize, crate::world::player_walk::NodeHandle>,
}

/// `pest_control::Host` over the live world, with an impact's state.
pub struct Pc<'a, 'b> {
    pub live: &'a mut Live,
    impact: Option<(&'b mut cs::BattleState<Live>, Option<P>)>,
    finalize: Option<P>,
}

impl<'a> Pc<'a, '_> {
    pub fn new(live: &'a mut Live) -> Self {
        Self {
            live,
            impact: None,
            finalize: None,
        }
    }
}

impl Pc<'_, '_> {
    fn p(&mut self, node: &usize) -> Result<P> {
        self.live
            .inner
            .state
            .retain_node(*node)
            .map(P)
            .map_err(fail)
    }
    fn pc(&mut self) -> &mut PcWorld {
        &mut self.live.round.pest_control
    }
    fn region_handle(&mut self, r: &i32) -> Result<region::Handle> {
        self.pc().regions.get(r).cloned().ok_or(Error::Null)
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
    fn node_location(&mut self, n: &usize) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(*n)
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn npc_fields(&self, n: &usize) -> Result<crate::world::npc::State> {
        self.live
            .inner
            .npcs
            .rows
            .get(n)
            .map(|row| row.brain.clone())
            .ok_or(Error::Null)
    }
    fn locks<T, E: std::fmt::Debug>(
        &mut self,
        n: &usize,
        f: impl FnOnce(
            &mut crate::world::action_locks::ActionLocks,
            &mut crate::world::player_walk::State,
        ) -> std::result::Result<T, E>,
    ) -> Result<T> {
        let n = self.p(n)?;
        let state = &mut self.live.inner.state;
        let mut locks = state.locks(&n.0).map_err(fail)?;
        f(&mut locks, state).map_err(fail)
    }
    fn region_list(&mut self, r: &region::Handle, npcs: bool, z: usize) -> Result<Vec<usize>> {
        let list = if npcs {
            dynamic_region::assemble_npc_list(r, z)
        } else {
            dynamic_region::assemble_player_list(r, z)
        }
        .map_err(fail)?;
        Ok(list.into_iter().flatten().map(|n| n.node).collect())
    }
    fn local(&mut self, [x, y, z]: Loc, distance: i32, select: Select) -> Result<Vec<usize>> {
        let nodes = self
            .live
            .local(Location::new(x, y, z), distance, select)
            .map_err(fail)?;
        Ok(nodes.into_iter().map(|n| n.node).collect())
    }
    fn entity_visualize(
        &mut self,
        n: &usize,
        anim: Option<Animation>,
        gfx: Option<Graphics>,
    ) -> Result<()> {
        let n = self.p(n)?;
        let shown = self.live.entity_visualize(&n, anim, gfx).map_err(fail);
        self.live.drain_all();
        shown
    }
    fn set_animation(&mut self, n: &usize, slot: usize) -> Result<()> {
        // getProperties().setXAnimation(Animation.create(-1)).
        let row = self.live.inner.npcs.rows.get_mut(n).ok_or(Error::Null)?;
        row.properties.animations[slot] = Some(Animation::new(-1).shared());
        Ok(())
    }
    fn hit(
        &mut self,
        victim: &usize,
        source: &usize,
        hit: i32,
        kind: Hitsplat,
        delay: Option<i32>,
    ) -> Result<()> {
        let (victim, source) = (self.p(victim)?, self.p(source)?);
        let kind = match kind {
            Hitsplat::Normal => Some(cp::HitsplatType::Normal),
            Hitsplat::Poison => Some(cp::HitsplatType::Poison),
            Hitsplat::Default => None,
        };
        let done = match delay {
            None => cp::impact::manual_hit(self.live, &victim, Some(&source), hit, kind),
            Some(ticks) => {
                cp::impact::manual_hit_delayed(self.live, &victim, Some(&source), hit, kind, ticks)
            }
        };
        self.live.drain_all();
        done.map(drop).map_err(fail)
    }
    fn scenery(&mut self, id: i32, [x, y, z]: Loc, shape: i32, rotation: i32) -> Result<Obj> {
        let walk = &mut self.live.walk;
        crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            Location::new(x, y, z),
            shape,
            rotation,
            false,
        )
        .map(Obj)
        .map_err(fail)
    }
    fn dialogue(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Live, &d::Interpreter<Live>) -> d::Result<()>,
    ) -> Result<()> {
        let interpreter = self.live.interpreter_of(p);
        let sent = f(self.live, &interpreter);
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

fn expression(face: Face) -> i32 {
    match face {
        Face::Furious => d::FacialExpression::Furious.animation_id(),
        Face::HalfGuilty => d::FacialExpression::HalfGuilty.animation_id(),
        Face::Default => -1,
    }
}

/// The pulse's class (its anonymous class in the original).
fn pulse_class(pulse: &Pulse<usize, usize, Obj>) -> &'static str {
    match pulse {
        Pulse::Activity(_) => "content.minigame.pestcontrol.PestControlActivityPlugin$1",
        Pulse::Restore(_) => "content.minigame.pestcontrol.PestControlActivityPlugin$2",
        Pulse::RavagerBlow(..) => "content.minigame.pestcontrol.monsters.PCRavagerNPC$1",
        Pulse::ShifterArrive(..) => "content.minigame.pestcontrol.monsters.PCShifterNPC$2",
        Pulse::SplatterExplode(_) => "content.minigame.pestcontrol.monsters.PCSplatterNPC$1",
        Pulse::SpinnerClear(_) => "content.minigame.pestcontrol.monsters.PCSpinnerNPC$2",
    }
}

impl Host for Pc<'_, '_> {
    type P = usize;
    type N = usize;
    type O = Obj;
    type R = i32;

    fn world(&mut self) -> &mut World<usize, usize, Obj, i32> {
        &mut self.live.round.pest_control.world
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn submit(&mut self, pulse: Pulse<usize, usize, Obj>, delay: i32) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            None,
            pulses::Class::Other,
            pulse_class(&pulse).into(),
        ));
        if matches!(pulse, Pulse::Activity(_)) {
            // pulse.start() before the submit.
            pulses::start_base(&handle);
        }
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.pc().pulses.push((handle, pulse));
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Argument)
    }
    fn next_boolean(&mut self) -> Result<bool> {
        Ok(self.live.inner.generators.shared.next_bool())
    }
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32> {
        // RandomFunction.random(a, b): a + RANDOM.nextInt(b - a + 1) (a
        // bound below one answers a).
        let n = b.wrapping_sub(a).wrapping_add(1);
        if n <= 0 {
            return Ok(a);
        }
        Ok(a.wrapping_add(self.next_int(n)?))
    }
    fn randomize(&mut self, value: i32) -> Result<i32> {
        // RandomFunction.randomize(value): RANDOM.nextInt(value), 0 below 1.
        if value <= 0 {
            return Ok(0);
        }
        self.next_int(value)
    }
    fn register_activity(&mut self, boat: Boat) -> Result<()> {
        // ActivityManager.register(activity): register(), the map, then
        // configure() (the activity is not instanced).
        self.live.pc_activity_zone(boat);
        pc::register(self, boat)?;
        pc::configure(self, boat)
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        let class: &'static str = match class {
            "PCObjectHandler" => {
                self.live.pc_define_object_handler();
                "PCObjectHandler"
            }
            "PestControlSquire" => {
                for option in objects::SQUIRE_OPTIONS {
                    self.live.put_content_npc_handler(
                        pc::SQUIRE_DIALOGUE,
                        &format!("option:{option}"),
                        SQUIRE_CLASS,
                    );
                }
                "PestControlSquire"
            }
            "VoidSealPlugin" => {
                self.live.inner.not_ported.skip(
                    "VoidSealPlugin's \"rub\" and \"operate\" handlers on the void seals (no item handler installed)",
                );
                "VoidSealPlugin"
            }
            "PCPortalNPC" => "PCPortalNPC",
            "PCSquireNPC" => "PCSquireNPC",
            "PCTorcherNPC" => "PCTorcherNPC",
            "PCDefilerNPC" => "PCDefilerNPC",
            "PCRavagerNPC" => "PCRavagerNPC",
            "PCShifterNPC" => "PCShifterNPC",
            "PCSplatterNPC" => "PCSplatterNPC",
            "PCSpinnerNPC" => "PCSpinnerNPC",
            "PCBrawlerNPC" => "PCBrawlerNPC",
            other => return Err(Error::Binding(format!("no class {other}"))),
        };
        self.pc().defined.insert(class);
        Ok(())
    }
    fn configure_zone(&mut self, zone: &str) -> Result<()> {
        self.live.pc_configure_zone(zone).map_err(fail)
    }
    fn register_region(&mut self, boat: Boat, region: i32) -> Result<()> {
        // registerRegion(id): ActivityPlugin.register(borders) registers
        // MultiwayCombatZone.INSTANCE on the borders first (multicombat).
        let zone = self.pc().zones.get(&boat).cloned().ok_or(Error::Null)?;
        let borders = Borders::for_region(region);
        if let Some(multiway) = self.live.zones.multiway.clone() {
            multiway.register(self.live, &borders).map_err(fail)?;
        }
        zone.register(self.live, &borders).map_err(fail)
    }
    fn start_activity(&mut self, p: &usize, name: &str) -> Result<bool> {
        // ActivityManager.start(player, name, false): the registered
        // activity's start(player, login, args).
        let Some(boat) = Boat::ALL.into_iter().find(|b| b.activity_name() == name) else {
            return Ok(false);
        };
        if !self.pc().zones.contains_key(&boat) {
            return Ok(false);
        }
        pc::activity_start(self, boat, p)
    }
    fn bots_spawned(&mut self, novice: bool) -> Result<bool> {
        Ok(self.pc().bots[usize::from(!novice)])
    }
    fn set_bots_spawned(&mut self, novice: bool, value: bool) -> Result<()> {
        self.pc().bots[usize::from(!novice)] = value;
        Ok(())
    }
    fn create_bot(&mut self, _: bool, _: Loc) -> Result<()> {
        self.live.inner.not_ported.skip(
            "PvMBotsBuilder.createPestControlTestBot (the pestcontrol bots package is not ported)",
        );
        Ok(())
    }
    fn create_region(&mut self, id: i32) -> Result<i32> {
        let handle =
            crate::world::activities::Host::create_instance(self.live, id).map_err(fail)?;
        let region_id = handle.read().id();
        self.pc().regions.insert(region_id, handle);
        Ok(region_id)
    }
    fn region_active(&mut self, r: &i32) -> Result<bool> {
        let handle = self.region_handle(r)?;
        Ok(region_activity::is_active(&handle))
    }
    fn flag_active(&mut self, r: &i32) -> Result<()> {
        let handle = self.region_handle(r)?;
        dynamic_region::flag_active(self.live, &handle).map_err(fail)
    }
    fn toggle_multicombat(&mut self, r: &i32) -> Result<()> {
        let handle = self.region_handle(r)?;
        dynamic_region::toggle_multicombat(self.live, &handle).map_err(fail)
    }
    fn set_music(&mut self, r: &i32, id: i32) -> Result<()> {
        let handle = self.region_handle(r)?;
        dynamic_region::set_music_id(&handle, id).map_err(fail)
    }
    fn base(&mut self, r: &i32) -> Result<Loc> {
        let handle = self.region_handle(r)?;
        Ok(dynamic_region::base_location(&handle).coordinates())
    }
    fn region_id(&mut self, r: &i32) -> Result<i32> {
        Ok(*r)
    }
    fn region_players(&mut self, r: &i32) -> Result<Vec<usize>> {
        let handle = self.region_handle(r)?;
        self.region_list(&handle, false, 0)
    }
    fn region_objects(&mut self, r: &i32) -> Result<Vec<Obj>> {
        let handle = self.region_handle(r)?;
        let list = dynamic_region::assemble_object_list(&handle, 0).map_err(fail)?;
        Ok(list.into_iter().map(Obj).collect())
    }
    fn chunk_players(&mut self, r: &i32) -> Result<Vec<usize>> {
        let handle = self.region_handle(r)?;
        let list = dynamic_region::assemble_chunk_players(&handle).map_err(fail)?;
        Ok(list.into_iter().flatten().map(|n| n.node).collect())
    }
    fn add_region_zone(&mut self, r: &i32, boat: Boat) -> Result<()> {
        // region.getRegionZones().add(new RegionZone(activity,
        // region.getBorders())).
        let handle = self.region_handle(r)?;
        let zone = self.pc().zones.get(&boat).cloned().ok_or(Error::Null)?;
        let borders = dynamic_region::borders(&handle)
            .map_err(fail)?
            .ok_or(Error::Null)?;
        let zones = region_activity::region_zones::<Live>(&handle).map_err(fail)?;
        zones.add(zones::RegionZone::new(zone, borders));
        Ok(())
    }
    fn clear_region_zones(&mut self, r: &i32) -> Result<()> {
        let handle = self.region_handle(r)?;
        region_activity::region_zones::<Live>(&handle)
            .map_err(fail)?
            .clear();
        Ok(())
    }
    fn players_in_region_of(&mut self, n: &usize) -> Result<i32> {
        let at = self.node_location(n)?;
        let handle = self.live.region(pc::region_id_of(at));
        Ok(self.region_list(&handle, false, 0)?.len() as i32)
    }
    fn npcs_in_region_of(&mut self, n: &usize) -> Result<i32> {
        let at = self.node_location(n)?;
        let handle = self.live.region(pc::region_id_of(at));
        Ok(self.region_list(&handle, true, 0)?.len() as i32)
    }
    fn local_players(&mut self, at: Loc, distance: i32) -> Result<Vec<usize>> {
        let all = self.local(at, distance, Select::Players)?;
        Ok(all
            .into_iter()
            .filter(|n| self.live.inner.players.contains_key(n))
            .collect())
    }
    fn local_npcs(&mut self, at: Loc, distance: i32) -> Result<Vec<usize>> {
        self.local(at, distance, Select::Npcs)
    }
    fn region_id_at(&mut self, at: Loc) -> Result<i32> {
        let handle = self.live.region(pc::region_id_of(at));
        Ok(dynamic_region::region_id(&handle))
    }
    fn teleport_permitted(&mut self, [x, y, z]: Loc) -> Result<bool> {
        let live = &mut *self.live;
        live.walk
            .scene
            .context(&mut live.walk.maps)
            .teleport_permitted(Some(&Location::new(x, y, z)))
            .map_err(|e| Error::Binding(e.0))
    }
    fn prior(&mut self, p: &usize) -> Result<i32> {
        self.int_attribute(p, "pc_prior", 0)
    }
    fn int_attribute(&mut self, p: &usize, key: &str, default: i32) -> Result<i32> {
        match self.live.inner.attribute(*p, key) {
            None => Ok(default),
            Some(super::super::combat::Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_int_attribute(&mut self, p: &usize, key: &str, value: i32) -> Result<()> {
        self.live
            .inner
            .set_attribute(*p, key, super::super::combat::Attr::Int(value));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        self.live.inner.remove_attribute(*p, key);
        Ok(())
    }
    fn player_session(&mut self, p: &usize) -> Result<Option<usize>> {
        Ok(self.pc().player_sessions.get(p).copied())
    }
    fn set_player_session(&mut self, p: &usize, session: usize) -> Result<()> {
        self.pc().player_sessions.insert(*p, session);
        Ok(())
    }
    fn remove_player_session(&mut self, p: &usize) -> Result<()> {
        self.pc().player_sessions.remove(p);
        Ok(())
    }
    fn connected(&mut self, p: &usize) -> Result<bool> {
        Ok(self.live.inner.players.contains_key(p))
    }
    fn player_active(&mut self, p: &usize) -> Result<bool> {
        Ok(self.live.inner.players.contains_key(p))
    }
    fn artificial(&mut self, _: &usize) -> Result<bool> {
        // No AIPlayer is made in this world.
        Ok(false)
    }
    fn username(&mut self, p: &usize) -> Result<String> {
        let p = self.p(p)?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn admin(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        let rights = self
            .live
            .inner
            .with_profile(&p, |profile| profile.details.rights())
            .map_err(fail)?
            .map_err(fail)?;
        Ok(rights == crate::player::details::Rights::Administrator)
    }
    fn combat_level(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        cp::Host::combat_level(self.live, &p).map_err(fail)
    }
    fn pest_points(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.pest_points)
            .map_err(fail)
    }
    fn increase_pest_points(&mut self, p: &usize, amount: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| {
                profile.saved.activity.increase_pest_points(amount)
            })
            .map_err(fail)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn string(&mut self, p: &usize, text: &str, iface: i32, child: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.text(&p, text, iface, child).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn interface_config(&mut self, p: &usize, iface: i32, child: i32, hidden: bool) -> Result<()> {
        let p = self.p(p)?;
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::interface_hidden(
            hidden,
            counter,
            iface.wrapping_shl(16) | child,
        );
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn varp(&mut self, p: &usize, index: i32, value: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), index, value, false)
            })
            .map_err(fail)
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.ui(&p, crate::world::interfaces::close_overlay)
    }
    fn has_component(&mut self, p: &usize, id: i32) -> Result<bool> {
        let p = self.p(p)?;
        let mut found = false;
        self.ui(&p, |inner, m| {
            found = crate::world::interfaces::get_component(inner, m, id)?.is_some();
            Ok(())
        })?;
        Ok(found)
    }
    fn teleport(&mut self, p: &usize, at: Loc) -> Result<()> {
        self.live
            .set_teleport_location_of(*p, at)
            .map_err(Error::Binding)
    }
    fn set_location(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        let node = *p;
        let slot = self.live.inner.players.get_mut(&node).ok_or(Error::Null)?;
        super::super::walk::place(&self.live.inner.state, node, slot, &Location::new(x, y, z))
            .map_err(fail)
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.node_location(p)
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        self.locks(p, |locks, state| {
            locks.lock(ticks, state, &mut action_locks::Clock)
        })
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        self.entity_visualize(p, Some(Animation::new(id)), None)
    }
    fn graphics(&mut self, p: &usize, id: i32) -> Result<()> {
        self.entity_visualize(p, None, Some(Graphics::new(id, 0, 0)))
    }
    fn full_restore(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let done = cp::Host::full_restore(self.live, &p).map_err(fail);
        self.live.inner.drain(&p);
        done
    }
    fn restore_skills(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let done = crate::world::npc_death::Host::skills_restore(self.live, &p.0).map_err(fail);
        self.live.inner.drain(&p);
        done
    }
    fn poisoned(&mut self, p: &usize) -> Result<bool> {
        let p = self.p(p)?;
        self.live
            .with_timers(&p, |_, manager| {
                crate::timers::content::is_poisoned(manager)
            })
            .map_err(fail)
    }
    fn cure_poison(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let done = self
            .live
            .with_timers(&p, |natives, manager| {
                crate::timers::content::cure_poison(natives, manager)
            })
            .map_err(fail);
        self.live.inner.drain(&p);
        done
    }
    fn cancel_death_task(&mut self, p: &usize) -> Result<()> {
        // PulseManager.cancelDeathTask(p): nothing unless the player is dead.
        let p = self.p(p)?;
        if !crate::world::npc_behaviour::Host::is_dead(self.live, &p).map_err(fail)? {
            return Ok(());
        }
        refuse("PulseManager.cancelDeathTask of a dying player")
    }
    fn has_familiar(&mut self, p: &usize) -> Result<bool> {
        Ok(self.live.has_familiar_of(*p))
    }
    fn inventory_contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let node = super::Node::Player(self.p(p)?.0);
        let container = Ctx(self.live)
            .container(&node, crate::world::packet_handlers::Container::Inventory)
            .map_err(fail)?;
        let items = self.live.inner.items.clone();
        Ok(container.amount_id(id, &items) >= amount)
    }
    fn inventory_add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let player = self.p(p)?;
        let node = super::Node::Player(player.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&player);
        added.map_err(fail)
    }
    fn inventory_remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let player = self.p(p)?;
        let node = super::Node::Player(player.0.clone());
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&player);
        removed.map_err(fail)
    }
    fn drop_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        // GroundItemManager.create(item, player): at the player's location.
        let player = self.p(p)?;
        let [x, y, z] = self.node_location(p)?;
        let item = Shared::new(NativeItem::new(id, amount, 1000, &self.live.inner.items));
        let created =
            self.live
                .ground_create(item, Some(Location::new(x, y, z)), Some(player.0.clone()));
        self.live.inner.drain(&player);
        created.map(drop).map_err(fail)
    }
    fn replace_item(&mut self, _: &usize, _: bool, _: Option<i32>, _: i32) -> Result<()> {
        refuse("VoidSealPlugin (no item handler installed)")
    }
    fn sail(&mut self, p: &usize, to_outpost: bool) -> Result<()> {
        let p = self.p(p)?;
        let ship = if to_outpost {
            crate::world::ships::Ship::PortSarimToPestControl
        } else {
            crate::world::ships::Ship::PestToPortSarim
        };
        let sailed =
            crate::world::ships::sail(&mut super::ships::Sail::new(self.live, p.clone()), ship)
                .map_err(fail);
        self.live.inner.drain(&p);
        sailed
    }
    fn jingle(&mut self, p: &usize, id: i32) -> Result<()> {
        // ContentAPI.playJingle: the secondary MusicPacket.
        let p = self.p(p)?;
        self.live
            .inner
            .queue_native(&p, super::super::tabs::music_frame(id, true));
        Ok(())
    }
    fn super_leave(&mut self, _: Boat, p: &usize, _: bool) -> Result<bool> {
        // ActivityPlugin.leave: the spawn location home, no safe zone, the
        // home as the safe respawn, no "activity" attribute; MapZone's true.
        let p = self.p(p)?;
        let home = self.live.inner.constants.home_location.clone();
        self.live
            .inner
            .with_profile(&p, |profile| {
                profile.properties.spawn_location = home.clone();
                profile.properties.safe_zone = false;
                profile.properties.safe_respawn = home;
            })
            .map_err(fail)?;
        self.live.inner.remove_attribute(p.node(), "activity");
        Ok(true)
    }
    fn zone_leave(&mut self, _: &usize, _: bool) -> Result<bool> {
        // MapZone.leave.
        Ok(true)
    }
    fn zone_teleport(&mut self, _: &usize, _: i32) -> Result<bool> {
        // MapZone.teleport.
        Ok(true)
    }
    fn super_death(&mut self, _: Boat, _: &usize) -> Result<bool> {
        // ActivityPlugin has no death: MapZone's false.
        Ok(false)
    }
    fn open_squire_end(&mut self, p: &usize, kind: i32, points: Option<&str>) -> Result<()> {
        let p = self.p(p)?;
        let mut args = vec![Arg::Bool(true), Arg::Int(kind)];
        args.push(match points {
            Some(text) => Arg::Text(d::text(text)),
            None => Arg::Null,
        });
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, pc::SQUIRE_DIALOGUE, &args);
        self.live.inner.drain(&p);
        opened.map(drop).map_err(fail)
    }
    fn open_squire_game(&mut self, p: &usize, npc: &usize) -> Result<()> {
        let (p, npc) = (self.p(p)?, self.p(npc)?);
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(
            self.live,
            pc::SQUIRE_DIALOGUE,
            &[Arg::Npc(npc), Arg::Bool(true)],
        );
        self.live.inner.drain(&p);
        opened.map(drop).map_err(fail)
    }
    fn npc_id_dialogue(&mut self, p: &usize, npc: i32, face: Face, texts: &[&str]) -> Result<()> {
        let p = self.p(p)?;
        self.dialogue(&p, |live, i| {
            i.send_dialogues(live, npc, expression(face), false, &lines(texts))
                .map(drop)
        })
    }
    fn default_talk(&mut self, p: &usize, npc: &usize) -> Result<()> {
        // The global "talk-to" handler (DialogueInterpreter.open(npc id, npc)).
        let (p, npc) = (self.p(p)?, self.p(npc)?);
        let id = self.npc_id(&npc.node())?;
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter.open(self.live, id, &[Arg::Npc(npc)]);
        self.live.inner.drain(&p);
        opened.map(drop).map_err(fail)
    }
    fn npc_create(&mut self, id: i32, [x, y, z]: Loc) -> Result<usize> {
        // NPC.create(id, location): the class registered for the id.
        // Transient: once the package lets go of it (Live::pc_reclaim), the
        // cleared NPC goes as the JVM's collector would take it.
        let npc = self
            .live
            .npc_new_transient(id, Some(Location::new(x, y, z)), None)
            .map_err(fail)?;
        let node = npc.node;
        self.pc().kept.insert(node, npc);
        if let Some(class) = Class::for_id(id).filter(|c| self.defined(*c)) {
            npcs::construct(self, &node, class);
        }
        Ok(node)
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        let node = *n;
        if npcs::class_of(self, n).is_none() {
            return self.live.npc_init(node).map_err(fail);
        }
        npcs::init(self, n, |h: &mut Self| {
            h.live.npc_init_base(node).map_err(fail)
        })
    }
    fn npc_session(&mut self, n: &usize) -> Result<Option<usize>> {
        Ok(self.pc().npc_sessions.get(n).copied())
    }
    fn set_npc_session(&mut self, n: &usize, session: usize) -> Result<()> {
        self.pc().npc_sessions.insert(*n, session);
        Ok(())
    }
    fn set_no_spawn_return(&mut self, n: &usize) -> Result<()> {
        self.live.inner.set_attribute(
            *n,
            "no-spawn-return",
            super::super::combat::Attr::Bool(true),
        );
        self.npc_fields(n)?.fields.write().no_spawn_return = true;
        Ok(())
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(n)
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn npc_active(&mut self, n: &usize) -> Result<bool> {
        Ok(self
            .live
            .inner
            .npcs
            .rows
            .get(n)
            .is_some_and(|row| row.active))
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.node_location(n)
    }
    fn npc_center(&mut self, n: &usize) -> Result<Loc> {
        let [x, y, z] = self.node_location(n)?;
        let size = self.live.inner.state.node_size(*n).map_err(fail)?;
        let offset = size >> 1;
        Ok([x + offset, y + offset, z])
    }
    fn npc_transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.live.npc_transform(*n, id).map_err(fail)
    }
    fn npc_retransform(&mut self, n: &usize) -> Result<()> {
        // NPC.reTransform(): back to the original id, nothing when it is it.
        let original = self.live.content.spawning.original.get(n).copied();
        match original {
            Some(original) if original != self.npc_id(n)? => {
                self.live.npc_transform(*n, original).map_err(fail)
            }
            _ => Ok(()),
        }
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        crate::world::hunter::implings::Host::send_chat(
            &mut super::implings::Imp { live: self.live },
            n,
            text,
        )
        .map_err(fail)
    }
    fn npc_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.npc_fields(n)?.fields.write().walks = walks;
        Ok(())
    }
    fn npc_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        crate::world::hunter::implings::Host::set_respawn(
            &mut super::implings::Imp { live: self.live },
            n,
            respawn,
        )
        .map_err(fail)
    }
    fn npc_aggressive(&mut self, n: &usize, aggressive: bool) -> Result<()> {
        self.npc_fields(n)?.fields.write().aggressive = aggressive;
        Ok(())
    }
    fn npc_retaliating(&mut self, n: &usize, retaliating: bool) -> Result<()> {
        // getProperties().setRetaliating(value).
        self.live.inner.set_attribute(
            *n,
            "properties:retaliating",
            super::super::combat::Attr::Bool(retaliating),
        );
        Ok(())
    }
    fn npc_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        self.npc_fields(n)?.fields.write().radius = radius;
        Ok(())
    }
    fn npc_attack_animation_none(&mut self, n: &usize) -> Result<()> {
        self.set_animation(n, 0)
    }
    fn npc_defence_animation_none(&mut self, n: &usize) -> Result<()> {
        self.set_animation(n, 1)
    }
    fn npc_death_animation_none(&mut self, n: &usize) -> Result<()> {
        self.set_animation(n, 2)
    }
    fn npc_combat_distance(&mut self, n: &usize, distance: i32) -> Result<()> {
        // getDefinition().setCombatDistance(distance): the shared definition.
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        row.definition.write().combat_distance = distance;
        Ok(())
    }
    fn npc_style(&mut self, n: &usize, style: Style) -> Result<()> {
        use crate::definitions::property::CombatStyle as S;
        let style = match style {
            Style::Melee => S::Melee,
            Style::Range => S::Range,
            Style::Magic => S::Magic,
        };
        let row = self.live.inner.npcs.rows.get_mut(n).ok_or(Error::Null)?;
        row.properties.combat_style = Some(Property::CombatStyle(style));
        Ok(())
    }
    fn npc_torcher_spell(&mut self, _: &usize) -> Result<()> {
        self.live.inner.not_ported.skip(
            "PCTorcherNPC's TorcherSpell as the autocast spell (a torcher keeps its magic style without one)",
        );
        Ok(())
    }
    fn npc_lifepoints(&mut self, n: &usize) -> Result<i32> {
        let n = self.p(n)?;
        cs::Host::lifepoints(self.live, &n).map_err(fail)
    }
    fn npc_max_lifepoints(&mut self, n: &usize) -> Result<i32> {
        let n = self.p(n)?;
        cs::Host::maximum_lifepoints(self.live, &n).map_err(fail)
    }
    fn npc_heal(&mut self, n: &usize, amount: i32) -> Result<()> {
        let n = self.p(n)?;
        cp::Host::heal(self.live, &n, amount)
            .map(drop)
            .map_err(fail)
    }
    fn npc_in_combat(&mut self, n: &usize) -> Result<bool> {
        let n = self.p(n)?;
        crate::world::npc_behaviour::combat::in_combat(self.live, &n).map_err(fail)
    }
    fn npc_attacking(&mut self, n: &usize) -> Result<bool> {
        Ok(self.live.inner.combat_is_attacking(*n))
    }
    fn npc_victim_location(&mut self, n: &usize) -> Result<Option<Loc>> {
        let n = self.p(n)?;
        let victim =
            crate::world::npc_behaviour::Host::combat_victim(self.live, &n).map_err(fail)?;
        match victim {
            None => Ok(None),
            Some(v) => self.node_location(&v.node()).map(Some),
        }
    }
    fn npc_attack(&mut self, n: &usize, target: &usize) -> Result<()> {
        let (n, target) = (self.p(n)?, self.p(target)?);
        let done = self.live.combat_attack(&n, &target).map_err(fail);
        self.live.drain_all();
        done
    }
    fn npc_pulses_clear(&mut self, n: &usize) -> Result<()> {
        let n = self.p(n)?;
        cp::Host::pulse_manager_clear(self.live, &n).map_err(fail)
    }
    fn npc_pulse_running(&mut self, n: &usize) -> Result<bool> {
        let node = *n;
        self.live
            .with_walk(|world| world.manager_running(node))
            .map_err(fail)
    }
    fn npc_move(&mut self, n: &usize, to: Destination<usize, Obj>, smart: bool) -> Result<()> {
        let node = *n;
        let class = if smart {
            "content.minigame.pestcontrol.monsters.PCRavagerNPC$2"
        } else {
            "content.minigame.pestcontrol.monsters.PCSpinnerNPC$1"
        };
        let finder = smart.then_some(crate::world::movement::SMART);
        let target = match to {
            Destination::Node(m) => crate::world::player_walk::ContentTarget::Node(m),
            Destination::Tile([x, y, z]) => {
                crate::world::player_walk::ContentTarget::Location(Location::new(x, y, z))
            }
            Destination::Object(o) => {
                let handle = self
                    .live
                    .inner
                    .state
                    .scenery_target(o.0.clone())
                    .map_err(fail)?;
                crate::world::player_walk::ContentTarget::Retained(handle)
            }
        };
        self.live
            .with_walk(|world| world.content_motion(node, target, finder, class))
            .map_err(fail)
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        let node = *n;
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn npc_lock_movement(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.locks(n, |locks, state| {
            locks.lock_kind(
                action_locks::Kind::Movement,
                ticks,
                state,
                &mut action_locks::Clock,
            )
        })
    }
    fn npc_lock(&mut self, n: &usize, ticks: i32) -> Result<()> {
        self.locks(n, |locks, state| {
            locks.lock(ticks, state, &mut action_locks::Clock)
        })
    }
    fn npc_face_location(&mut self, n: &usize, at: Option<Loc>) -> Result<()> {
        let at = at.map(|[x, y, z]| Location::new(x, y, z));
        self.live.npc_face_location(*n, at).map(drop).map_err(fail)
    }
    fn npc_face_temporary(&mut self, n: &usize, other: &usize, ticks: i32) -> Result<()> {
        let (n, other) = (self.p(n)?, self.p(other)?);
        cp::Host::face_temporary(self.live, &n, Some(&other), ticks).map_err(fail)
    }
    fn npc_attack_animate(&mut self, n: &usize) -> Result<()> {
        let np = self.p(n)?;
        let attack = cp::Host::combat_animation(self.live, &np, 0).map_err(fail)?;
        let id = attack.map_or(-1, |a| a.id());
        self.entity_visualize(n, Some(Animation::new(id)), None)
    }
    fn npc_death_animate(&mut self, n: &usize) -> Result<()> {
        let np = self.p(n)?;
        let death = cp::Host::combat_animation(self.live, &np, 4).map_err(fail)?;
        let id = death.map_or(-1, |a| a.id());
        self.entity_visualize(n, Some(Animation::new(id)), None)
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        self.entity_visualize(n, Some(Animation::new(id)), None)
    }
    fn npc_visualize(&mut self, n: &usize, anim: i32, gfx: i32) -> Result<()> {
        self.entity_visualize(
            n,
            Some(Animation::with(anim, 0, Some(Priority::High))),
            Some(Graphics::new(gfx, 0, 0)),
        )
    }
    fn npc_graphics(&mut self, n: &usize, id: i32) -> Result<()> {
        self.entity_visualize(n, None, Some(Graphics::new(id, 0, 0)))
    }
    fn graphics_at(&mut self, id: i32, at: Loc) -> Result<()> {
        self.live
            .send_graphics_at([id, 0, 0], at)
            .map_err(Error::Binding)
    }
    fn npc_teleport(&mut self, n: &usize, at: Loc) -> Result<()> {
        self.live
            .set_teleport_location_of(*n, at)
            .map_err(Error::Binding)
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        let handle = self.p(n)?;
        self.live.npc_clear(&handle.0).map_err(fail)
    }
    fn npc_combat_level(&mut self, n: &usize) -> Result<i32> {
        let n = self.p(n)?;
        cp::Host::combat_level(self.live, &n).map_err(fail)
    }
    fn npc_dead(&mut self, n: &usize) -> Result<bool> {
        let n = self.p(n)?;
        crate::world::npc_behaviour::Host::is_dead(self.live, &n).map_err(fail)
    }
    fn hit_player(&mut self, p: &usize, source: &usize, hit: i32, kind: Hitsplat) -> Result<()> {
        self.hit(p, source, hit, kind, None)
    }
    fn hit_npc(
        &mut self,
        n: &usize,
        source: Source<usize, usize>,
        hit: i32,
        kind: Hitsplat,
        delay: Option<i32>,
    ) -> Result<()> {
        let source = match source {
            Source::Player(s) | Source::Npc(s) => s,
        };
        self.hit(n, &source, hit, kind, delay)
    }
    fn apply_poison(&mut self, p: &usize, source: &usize, damage: i32) -> Result<()> {
        let (p, source) = (self.p(p)?, self.p(source)?);
        let done =
            super::super::combat::death::apply_poison(self.live, &p, &source, damage).map_err(fail);
        self.live.drain_all();
        done
    }
    fn super_tick(&mut self, n: &usize) -> Result<()> {
        let n = self.p(n)?;
        self.live.npc_tick_of(&n).map_err(fail)
    }
    fn super_on_impact(&mut self, n: &usize, _: Option<(i32, i32)>) -> Result<Option<(i32, i32)>> {
        let (state, attacker) = self.impact.take().ok_or(Error::Null)?;
        let n = self.p(n)?;
        crate::world::npc_behaviour::combat::on_impact(
            self.live,
            &n,
            attacker.as_ref(),
            &mut *state,
        )
        .map_err(fail)?;
        Ok(Some((state.estimated_hit, state.secondary_hit)))
    }
    fn super_finalize_death(&mut self, n: &usize) -> Result<()> {
        let killer = self.finalize.take().ok_or(Error::Null)?;
        let n = self.p(n)?;
        crate::world::npc_death::npc_finalize_death(self.live, &n.0, &killer.0).map_err(fail)
    }
    fn object_id(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.0.read().id)
    }
    fn object_location(&mut self, o: &Obj) -> Result<Loc> {
        Ok(o.0.read().location.coordinates())
    }
    fn object_local(&mut self, o: &Obj) -> Result<(i32, i32)> {
        let [x, y, _] = o.0.read().location.coordinates();
        Ok((x & 63, y & 63))
    }
    fn object_rotation(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.0.read().rotation)
    }
    fn object_type(&mut self, o: &Obj) -> Result<i32> {
        Ok(o.0.read().shape)
    }
    fn object_active(&mut self, o: &Obj) -> Result<bool> {
        Ok(o.0.read().active)
    }
    fn object_name(&mut self, o: &Obj) -> Result<String> {
        let id = o.0.read().id;
        let definition = self.live.walk.scene.definitions.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn object_transform(&mut self, o: &Obj, id: i32, rotation: i32, kind: i32) -> Result<Obj> {
        let at = o.0.read().location.coordinates();
        self.scenery(id, at, kind, rotation)
    }
    fn object_new(&mut self, id: i32, at: Loc, kind: i32, rotation: i32) -> Result<Obj> {
        self.scenery(id, at, kind, rotation)
    }
    fn replace(&mut self, remove: &Obj, construct: &Obj) -> Result<()> {
        let walk = &mut self.live.walk;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&remove.0),
            Some(&construct.0),
            ReplaceMode::default(),
        )
        .map(drop)
        .map_err(fail)
    }
    fn object_at(&mut self, [x, y, z]: Loc) -> Result<Option<Obj>> {
        let live = &mut *self.live;
        Ok(live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(|e| Error::Binding(e.0))?
            .map(Obj))
    }
    fn next_to(&mut self, [x, y, _]: Loc, n: &usize) -> Result<bool> {
        // Location.isNextTo(node).
        let [nx, ny, _] = self.node_location(n)?;
        Ok(if ny == y {
            (nx - x).abs() == 1
        } else if nx == x {
            (ny - y).abs() == 1
        } else {
            false
        })
    }
    fn npc_region_active(&mut self, n: &usize) -> Result<bool> {
        let at = self.node_location(n)?;
        let handle = self.live.region(pc::region_id_of(at));
        Ok(region_activity::is_active(&handle))
    }
}

impl Pc<'_, '_> {
    fn defined(&mut self, class: Class) -> bool {
        let name = match class {
            Class::Portal => "PCPortalNPC",
            Class::Squire => "PCSquireNPC",
            Class::Brawler => "PCBrawlerNPC",
            Class::Defiler => "PCDefilerNPC",
            Class::Ravager => "PCRavagerNPC",
            Class::Shifter => "PCShifterNPC",
            Class::Spinner => "PCSpinnerNPC",
            Class::Splatter => "PCSplatterNPC",
            Class::Torcher => "PCTorcherNPC",
        };
        self.pc().defined.contains(name)
    }
}

// --- the zones ------------------------------------------------------------------

/// Which of the package's MapZones a zone object is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PcZone {
    Activity(Boat),
    Lander,
    Island,
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        other => zones::Error::Binding(format!("{other:?}")),
    }
}

fn player_of(host: &mut Live, entity: &NodeHandle) -> zones::Result<Option<usize>> {
    Ok(match zones::Host::kind(host, entity)? {
        EntityKind::Player => Some(entity.node),
        _ => None,
    })
}

impl zones::Behavior<Live> for PcZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn configure(&self, _: &Zone<Live>, host: &mut Live) -> zones::Result<()> {
        match self {
            PcZone::Activity(_) => Ok(()),
            PcZone::Lander => {
                let zone = host
                    .round
                    .pest_control
                    .lander
                    .clone()
                    .ok_or(zones::Error::Null)?;
                for [x1, y1, x2, y2] in objects::LANDER_BORDERS {
                    zone.register(host, &Borders::new(x1, y1, x2, y2))?;
                }
                Ok(())
            }
            PcZone::Island => {
                let zone = host
                    .round
                    .pest_control
                    .island
                    .clone()
                    .ok_or(zones::Error::Null)?;
                zone.register_region(host, objects::ISLAND_REGION)
            }
        }
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        if let PcZone::Activity(_) = self {
            // ActivityPlugin.enter: the spawn location (home) of a player,
            // the safe zone, the safe respawn, the "activity" attribute.
            if let Some(p) = player_of(host, entity)? {
                let p = P(host
                    .inner
                    .state
                    .retain_node(p)
                    .map_err(|e| zones::Error::Binding(format!("{e:?}")))?);
                let home = host.inner.constants.home_location.clone();
                let respawn = {
                    let [x, y, z] = pc::SAFE_RESPAWN;
                    Location::new(x, y, z)
                };
                host.inner
                    .with_profile(&p, |profile| {
                        profile.properties.spawn_location = home;
                        profile.properties.safe_zone = true;
                        profile.properties.safe_respawn = Some(respawn);
                    })
                    .map_err(|e| zones::Error::Binding(format!("{e:?}")))?;
                // setAttribute("activity", this): the activity object is
                // read by no ported code (ActivityPlugin.leave removes it).
            }
        }
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        logout: bool,
    ) -> zones::Result<bool> {
        let Some(p) = player_of(host, entity)? else {
            return Ok(true);
        };
        let mut h = Pc::new(host);
        let left = match self {
            PcZone::Activity(boat) => pc::activity_leave(&mut h, *boat, &p, logout),
            PcZone::Lander => objects::lander_leave(&mut h, &p, logout),
            PcZone::Island => Ok(true),
        };
        h.live.drain_all();
        left.map_err(zerr)
    }
    fn death(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: Option<&NodeHandle>,
    ) -> zones::Result<bool> {
        let Some(p) = player_of(host, entity)? else {
            return Ok(false);
        };
        let mut h = Pc::new(host);
        let died = match self {
            PcZone::Activity(boat) => pc::activity_death(&mut h, *boat, &p),
            PcZone::Island => objects::island_death(&mut h, &p),
            PcZone::Lander => Ok(false),
        };
        h.live.drain_all();
        died.map_err(zerr)
    }
    fn teleport(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        kind: i32,
        _: Option<&<Live as zones::Host>::Target>,
    ) -> zones::Result<bool> {
        if *self != PcZone::Lander {
            return Ok(true);
        }
        let Some(p) = player_of(host, entity)? else {
            return Ok(true);
        };
        let mut h = Pc::new(host);
        let allowed = objects::lander_teleport(&mut h, &p, kind);
        h.live.drain_all();
        allowed.map_err(zerr)
    }
}

// --- SquireDialogue ---------------------------------------------------------------

/// SquireDialogue (3781, 3790): the stage and NPC are the plugin's.
struct SquireDialogue;

impl SquireDialogue {
    fn speak(
        host: &mut Live,
        this: &Plugin<Live>,
        who: Option<Entity<Live>>,
        face: i32,
        texts: &[&str],
    ) -> d::Result<()> {
        let interpreter = this.interpreter().ok_or(d::Error::Null)?;
        interpreter
            .send_dialogues_for(host, who.as_ref(), face, &lines(texts))
            .map(drop)
    }
    fn npc(this: &Plugin<Live>) -> Option<Entity<Live>> {
        this.npc().map(Entity::Npc)
    }
    fn player(this: &Plugin<Live>) -> Option<Entity<Live>> {
        this.player().map(Entity::Player)
    }
    fn select(host: &mut Live, this: &Plugin<Live>, options: &[&str]) -> d::Result<()> {
        let interpreter = this.interpreter().ok_or(d::Error::Null)?;
        interpreter
            .send_options(host, Some(d::text("Select an Option")), &lines(options))
            .map(drop)
    }
    fn sail(host: &mut Live, this: &Plugin<Live>, to_outpost: bool) -> d::Result<()> {
        this.end(host)?;
        let player = this.player().ok_or(d::Error::Null)?;
        let mut h = Pc::new(host);
        let node = player.node;
        h.sail(&node, to_outpost)
            .and_then(|_| h.jingle(&node, 172))
            .map_err(|e| d::Error::Binding(format!("{e:?}")))
    }
}

impl PluginBody<Live> for SquireDialogue {
    fn class_name(&self) -> &str {
        "SquireDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![3781, 3790])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, SquireDialogue).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let half = d::FacialExpression::HalfGuilty.animation_id();
        if args.len() == 3 {
            let kind = match args.get(1) {
                Some(Arg::Int(v)) => *v,
                _ => return Err(d::Error::Cast),
            };
            let interpreter = this.interpreter().ok_or(d::Error::Null)?;
            let sent = match kind {
                0 => {
                    this.set_stage(110);
                    lines(&[
                        "The Void Knight was killed, another of our Order has",
                        "fallen and that Island is lost.",
                    ])
                }
                1 => {
                    let points = match args.get(2) {
                        Some(Arg::Text(t)) => String::from_utf16_lossy(t),
                        Some(Arg::Null) => "null".into(),
                        _ => return Err(d::Error::Cast),
                    };
                    this.set_stage(100);
                    lines(&[
                        "Congratulations! You managed to destroy all the portals!",
                        &format!("We've awarded you {points} Void Knight Commendation"),
                        "points. Please also accept these coins as a reward.",
                    ])
                }
                _ => {
                    this.set_stage(101);
                    lines(&[
                        "Congratulations! You managed to destroy all the portals!",
                        "However, you did not succeed in reaching the required",
                        "amount of damage delt we cannot grant you a reward.",
                    ])
                }
            };
            // The stage is set after the dialogue in the original; neither
            // reads the other.
            interpreter.send_dialogues(host, 3781, half, false, &sent)?;
            return Ok(true);
        }
        let npc = match args.first() {
            Some(Arg::Npc(n)) => n.clone(),
            _ => return Err(d::Error::Cast),
        };
        this.set_npc(Some(npc));
        if args.len() == 2 {
            this.npc_lines(host, &lines(&["Be quick, we're under attack!"]))?;
            this.set_stage(699);
            return Ok(true);
        }
        Self::speak(
            host,
            this,
            Self::npc(this),
            half,
            &["Hi, how can I help you?"],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let half = d::FacialExpression::HalfGuilty.animation_id();
        let say = |host: &mut Live,
                   this: &Plugin<Live>,
                   npc: bool,
                   face: i32,
                   texts: &[&str],
                   next: i32| {
            let who = if npc {
                Self::npc(this)
            } else {
                Self::player(this)
            };
            Self::speak(host, this, who, face, texts)?;
            this.set_stage(next);
            Ok::<(), d::Error>(())
        };
        match this.stage() {
            0 => {
                let id = match this.npc() {
                    Some(n) => d::Host::npc_id(host, &n)?,
                    None => return Err(d::Error::Null),
                };
                if id == 3781 {
                    Self::select(
                        host,
                        this,
                        &[
                            "I'd like to go back to Port Sarim please.",
                            "I'm fine thanks.",
                        ],
                    )?;
                    this.set_stage(500);
                    return Ok(true);
                }
                Self::select(
                    host,
                    this,
                    &[
                        "Who are you?",
                        "Where does this ship go?",
                        "I'd like to go to your outpost.",
                        "I'm fine thanks.",
                    ],
                )?;
                this.set_stage(1);
            }
            500 => match button {
                1 => say(
                    host,
                    this,
                    false,
                    -1,
                    &["I'd like to go back to Port Sarim please."],
                    502,
                )?,
                2 => say(host, this, false, -1, &["I'm fine thanks."], 501)?,
                _ => {}
            },
            501 | 13 | 200 | 40 | 711 | 721 | 730 | 740 | 101 | 110 => this.end(host)?,
            502 => say(
                host,
                this,
                true,
                -1,
                &["Ok, but please come back soon and help us."],
                503,
            )?,
            503 => Self::sail(host, this, false)?,
            1 => match button {
                1 => say(host, this, false, half, &["Who are you?"], 10)?,
                2 => say(host, this, false, half, &["Where does this ship go?"], 20)?,
                3 => say(
                    host,
                    this,
                    false,
                    half,
                    &["I'd like to go to your outpost."],
                    30,
                )?,
                4 => say(host, this, false, half, &["I'm fine thanks."], 40)?,
                _ => {}
            },
            10 => say(
                host,
                this,
                true,
                half,
                &["I'm a Squire for the Void Knights."],
                11,
            )?,
            11 => say(host, this, false, half, &["The who?"], 12)?,
            12 => say(
                host,
                this,
                true,
                half,
                &[
                    "The Void Knights, they are great warriors of balance",
                    "who do Guthix's work here in Gielinor.",
                ],
                13,
            )?,
            20 => say(
                host,
                this,
                true,
                half,
                &[
                    "To the Void Knight outpost. It's a small island just off",
                    "Karamja.",
                ],
                21,
            )?,
            21 => {
                Self::select(
                    host,
                    this,
                    &["I'd like to go to your outpost.", "That's nice."],
                )?;
                this.set_stage(22);
            }
            22 => match button {
                1 => say(
                    host,
                    this,
                    false,
                    half,
                    &["I'd like to go to your outpost."],
                    23,
                )?,
                2 => say(host, this, false, half, &["That's nice."], 200)?,
                _ => {}
            },
            23 | 30 => say(host, this, true, half, &["Certainly, right this way."], 24)?,
            24 => Self::sail(host, this, true)?,
            699 => {
                this.options(
                    host,
                    &lines(&[
                        "What's going on?",
                        "How do I repair things?",
                        "I want to leave.",
                        "I'd better get back to it then.",
                    ]),
                )?;
                this.set_stage(700);
            }
            700 => {
                let (text, next) = match button {
                    1 => ("What's going on?", 710),
                    2 => ("How do I repair things?", 720),
                    3 => ("I want to leave.", 730),
                    4 => ("I'd better get back to it then.", 740),
                    _ => return Ok(true),
                };
                this.player_lines(host, &lines(&[text]))?;
                this.set_stage(next);
            }
            710 => {
                this.npc_lines(
                    host,
                    &lines(&[
                        "This island is being invaded by outsiders and the Void",
                        "Knight over there is using a ritual to unsummon their",
                        "portals. We must defend the Void Knight at all costs.",
                        "however if you get an opening you can destroy the portals.",
                    ]),
                )?;
                this.set_stage(711);
            }
            720 => {
                this.npc_lines(
                    host,
                    &lines(&[
                        "There are trees on the island. You'll need to chop them",
                        "down for logs and use a hammer to repair the defences.",
                        "Be careful tough, the trees here don't grow back very",
                        "fast so your resources are limited!",
                    ]),
                )?;
                this.set_stage(721);
            }
            100 => {
                let player = this.player().ok_or(d::Error::Null)?;
                let p = P(player);
                let points = host
                    .inner
                    .with_profile(&p, |profile| profile.saved.activity.pest_points)
                    .map_err(|e| d::Error::Binding(format!("{e:?}")))?;
                let (red, blue) = ("<col=8A0808>", "<col=08088A>");
                let interpreter = this.interpreter().ok_or(d::Error::Null)?;
                interpreter.send_dialogue(
                    host,
                    Some(&lines(&[
                        &format!("{blue}You now have {red}{points}{blue} Void Knight Commendation points!</col>"),
                        "You can speak to a Void Knight to exchange your points for",
                        "rewards.",
                    ])),
                )?;
                this.set_stage(101);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

// --- the live world's entry points ---------------------------------------------

impl Live {
    /// PestControlActivityPlugin when the class scan names it:
    /// `ActivityManager.register` of the novice activity (its `register()`
    /// registers the other two, defines the package's plugins, configures
    /// the lander and island zones and submits the pulse), then its
    /// `configure()`; SquireDialogue's `init()` when the scan names it.
    pub fn install_pest_control_game(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&ACTIVITY_CLASS) {
            self.round.pest_control.installed = true;
            let mut h = Pc::new(self);
            h.live.pc_activity_zone(Boat::Novice);
            let done = pc::register(&mut h, Boat::Novice)
                .and_then(|_| pc::configure(&mut h, Boat::Novice));
            self.drain_all();
            done.map_err(|e| format!("{ACTIVITY_CLASS}: {e:?}"))?;
        }
        if scanned.contains(&DIALOGUE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(SquireDialogue)
                .init(self, &registry)
                .map_err(|e| format!("{DIALOGUE_CLASS}: {e:?}"))?;
        }
        Ok(())
    }

    /// A new activity object: `new PestControlActivityPlugin(type)` as a
    /// MapZone ("pest control <type>", overlappable, random events and
    /// cannons restricted, a safe zone).
    fn pc_activity_zone(&mut self, boat: Boat) {
        let zone = Zone::new(
            Some(boat.activity_name()),
            true,
            &[Restriction::RandomEvents, Restriction::Cannon],
            PcZone::Activity(boat),
        );
        // ZoneType.SAFE.
        zone.set_zone_type(1);
        self.round.pest_control.zones.insert(boat, zone);
    }

    /// `ZoneBuilder.configure(new PCLanderZone(activities))` or
    /// `(new PCIslandZone())`.
    fn pc_configure_zone(&mut self, which: &str) -> zones::Result<()> {
        let zone = match which {
            "lander" => {
                let zone = Zone::new(
                    Some("pest control lander"),
                    true,
                    &[
                        Restriction::RandomEvents,
                        Restriction::Fires,
                        Restriction::Followers,
                        Restriction::Cannon,
                    ],
                    PcZone::Lander,
                );
                self.round.pest_control.lander = Some(zone.clone());
                zone
            }
            _ => {
                let zone = Zone::new(
                    Some("pest control island"),
                    true,
                    &[
                        Restriction::Cannon,
                        Restriction::Fires,
                        Restriction::RandomEvents,
                    ],
                    PcZone::Island,
                );
                self.round.pest_control.island = Some(zone.clone());
                zone
            }
        };
        let name = zone.name().unwrap_or_default();
        zone.set_uid(zones::string_hash(&name));
        zone.configure(self)
    }

    /// `PCObjectHandler.newInstance`: the handler on each listed scenery
    /// definition's option.
    fn pc_define_object_handler(&mut self) {
        let plugin = option_handler::Handler::new(OBJECT_CLASS, PcObjectPlugin);
        for (id, option) in objects::HANDLERS {
            let property = Property::OptionHandler(plugin.clone());
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers
                .write()
                .insert(format!("option:{option}"), property);
        }
    }

    /// Whether an option handler is PCObjectHandler.
    pub fn is_pc_object_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<PcObjectPlugin>().is_some()
    }

    /// PCObjectHandler.handle(player, scenery, option).
    pub fn pc_object_handle(
        &mut self,
        player: &P,
        object: &crate::world::doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let handled = objects::handle(
            &mut Pc::new(self),
            &player.node(),
            &Obj(object.clone()),
            option,
        );
        self.drain_all();
        handled
    }

    /// PCLanderZone.interact on a scenery target (the exit ladders).
    pub fn pc_lander_interact(&mut self, player: &P, id: i32) -> Result<bool> {
        let handled = objects::lander_interact(&mut Pc::new(self), &player.node(), id);
        self.drain_all();
        handled
    }

    /// PestControlSquire.handle(player, npc, option).
    pub fn pc_squire_option(&mut self, player: &P, npc: &P, option: &str) -> Result<bool> {
        let done = objects::squire_option(&mut Pc::new(self), &player.node(), &npc.node(), option);
        self.drain_all();
        done.map(|action| action != objects::SquireAction::Unhandled)
    }

    /// A Pest Control world pulse by identity: `Some` with whether the
    /// pulser drops it.
    pub fn pc_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let list = &mut self.round.pest_control.pulses;
        let at = list.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, body) = list.remove(at);
        let class = pulse_class(&body);
        let result = npcs::pulse(&mut Pc::new(self), &body);
        self.drain_all();
        Some(match result {
            Ok(false) => {
                self.round.pest_control.pulses.push((handle, body));
                Ok(false)
            }
            Ok(true) => Ok(true),
            Err(e) => Err(format!("{class}.pulse: {e:?}")),
        })
    }

    /// Whether an NPC is one of the package's classes.
    pub fn is_pc_npc(&mut self, node: usize) -> bool {
        self.round.pest_control.world.npc_index.contains_key(&node)
    }

    /// The class's `tick()` from `NPC.tick()`: `Some` for the package's NPCs.
    pub fn pc_npc_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        if !self.is_pc_npc(npc.node()) {
            return None;
        }
        let result = npcs::tick(&mut Pc::new(self), &npc.node());
        self.drain_all();
        Some(result.map_err(|e| {
            crate::world::npc::Error::Binding(format!("Pest Control NPC tick: {e:?}"))
        }))
    }

    /// The class's `onImpact(entity, state)`.
    pub fn pc_npc_impact(
        &mut self,
        npc: &P,
        attacker: Option<&P>,
        state: &mut cs::BattleState<Live>,
    ) -> cs::Result<()> {
        let source = attacker.map(|a| {
            if self.inner.is_player_node(a.node()) {
                Source::Player(a.node())
            } else {
                Source::Npc(a.node())
            }
        });
        let hits = Some((state.estimated_hit, state.secondary_hit));
        let mut h = Pc {
            live: self,
            impact: Some((state, attacker.cloned())),
            finalize: None,
        };
        let result = npcs::on_impact(&mut h, &npc.node(), source.as_ref(), hits);
        h.live.drain_all();
        result.map_err(|e| cs::Error::Binding(format!("Pest Control NPC onImpact: {e:?}")))
    }

    /// The class's `finalizeDeath(killer)`.
    pub fn pc_npc_finalize_death(
        &mut self,
        npc: &P,
        killer: &P,
    ) -> Option<std::result::Result<(), String>> {
        if !self.is_pc_npc(npc.node()) {
            return None;
        }
        let mut h = Pc {
            live: self,
            impact: None,
            finalize: Some(killer.clone()),
        };
        let result = npcs::finalize_death(&mut h, &npc.node());
        h.live.drain_all();
        Some(result.map_err(|e| format!("Pest Control NPC finalizeDeath: {e:?}")))
    }

    /// PCSplatterNPC.commenceDeath(killer): `Some` for a splatter.
    pub fn pc_npc_commence_death(&mut self, npc: &P) -> Option<std::result::Result<(), String>> {
        let class = npcs::class_of(&mut Pc::new(self), &npc.node());
        if class != Some(Class::Splatter) {
            return None;
        }
        let result = npcs::splatter_commence_death(&mut Pc::new(self), &npc.node());
        self.drain_all();
        Some(result.map_err(|e| format!("PCSplatterNPC.commenceDeath: {e:?}")))
    }

    /// PCSquireNPC.isAttackable(entity, style, message): `Some` for the
    /// squire.
    pub fn pc_squire_attackable(
        &mut self,
        npc: &P,
        attacker: &P,
    ) -> Option<std::result::Result<bool, String>> {
        let class = npcs::class_of(&mut Pc::new(self), &npc.node());
        if class != Some(Class::Squire) {
            return None;
        }
        let by_player = self.inner.is_player_node(attacker.node());
        Some(
            npcs::squire_attackable(&mut Pc::new(self), &npc.node(), by_player)
                .map_err(|e| format!("PCSquireNPC.isAttackable: {e:?}")),
        )
    }

    /// Lets go of the package's NPCs that nothing of it can reach any more:
    /// cleared (inactive) ones that no pending pulse of the package names
    /// and that are not the squire or a portal of a running session (one
    /// still in its activity's `sessions`). Their
    /// class fields and session go; [`Live::reclaim_transient_npcs`] then
    /// removes the NPC once nothing else holds it. A portal's spinner slot
    /// may still name a reclaimed spinner: `npc_active` answers false for
    /// it, as for a cleared one.
    pub fn pc_reclaim(&mut self) {
        let pc = &mut self.round.pest_control;
        if pc.kept.is_empty() {
            return;
        }
        let mut named: HashSet<usize> = HashSet::new();
        for (_, pulse) in &pc.pulses {
            match pulse {
                Pulse::RavagerBlow(n, _, _)
                | Pulse::ShifterArrive(n, _)
                | Pulse::SplatterExplode(n)
                | Pulse::SpinnerClear(n) => {
                    named.insert(*n);
                }
                Pulse::Activity(_) | Pulse::Restore(_) => {}
            }
        }
        // A running session is one its activity still updates: an island
        // left empty is dropped from `Activity.sessions` (its region went
        // inactive) with `active` still set, and is never updated again.
        let running: HashSet<usize> = pc
            .world
            .activities
            .iter()
            .flat_map(|a| a.sessions.iter().copied())
            .collect();
        for (_, s) in pc
            .world
            .sessions
            .iter()
            .enumerate()
            .filter(|(i, s)| s.active && running.contains(i))
        {
            named.extend(s.squire.iter().copied());
            named.extend(s.aportals.iter().copied());
            named.extend(s.portals.iter().flatten().copied());
        }
        let gone: Vec<usize> = pc
            .kept
            .keys()
            .copied()
            .filter(|n| !named.contains(n) && !self.inner.node_active(*n))
            .collect();
        for n in gone {
            pc.kept.remove(&n);
            pc.npc_sessions.remove(&n);
            npcs::forget(&mut pc.world, &n);
        }
    }

    /// A player left the world: the zones' logout leave runs through the
    /// monitors; the session extension goes with the slot.
    pub fn pc_forget(&mut self, node: usize) {
        self.round.pest_control.player_sessions.remove(&node);
    }
}
