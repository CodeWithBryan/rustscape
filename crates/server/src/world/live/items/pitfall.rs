//! Pitfalls in the live world (`world::hunter::pitfall`, HunterPitfall.kt):
//! PitfallListeners' `on` handlers and its `setDest` in the
//! InteractionListeners registry, the collapse pulse on the world tick and
//! PitfallNPC's class (`isAttackable` false, `isIgnoreAttackRestrictions`
//! of a player, `walkRadius` 22).
//!
//! Named deviations: the listeners' player and NPC attributes
//! ("pitfall:count", the timestamps, "pitfall_npc", "last_pit_loc") are kept
//! in this world's pitfall state, not the attribute maps (the original's
//! are not saved either); the collapse pulses run with the hunter catch
//! pulses, after the world runner's other pulses; `playAudio` at the pit is
//! a plain synth sound, without the positioned radius.
use super::{super::host::Live, Node, P};
use crate::world::{
    animation::{Animation, Priority},
    combat_pulse as cp, combat_swing, force_movement as fm,
    hunter::{
        Error, Loc, Result,
        pitfall::{self, Dir},
    },
    interaction_listeners::{Function, FunctionKind, Kind},
};
use rs09_protocol::game::updates;
use std::collections::HashMap;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A PitfallListeners `on` handler, as the registry keeps it.
#[derive(Clone, Copy, Debug)]
pub enum PitfallListener {
    Trap,
    Jump,
    Dismantle,
    /// A caught beast's pit (its scenery id).
    Corpse(i32),
    Tease,
}
impl crate::world::component_objects::NativeObject for PitfallListener {}

/// PitfallListeners' `setDest`.
#[derive(Clone, Copy, Debug)]
pub struct PitfallDestination;
impl crate::world::component_objects::NativeObject for PitfallDestination {}

/// The pitfalls' state in this world.
#[derive(Default)]
pub struct PitfallState {
    pub installed: bool,
    /// Player Integer attributes ("pitfall:count") by (player, key).
    ints: HashMap<(usize, String), i32>,
    /// Player timestamps ("pitfall:timestamp:x:y") by (player, key).
    stamps: HashMap<(usize, String), i64>,
    /// "pitfall_npc": the beast a player teased.
    teased: HashMap<usize, usize>,
    /// "last_pit_loc" of a beast.
    last_pit: HashMap<usize, Loc>,
    /// The collapse pulses: player, pit and updates so far.
    collapses: Vec<(usize, Loc, i32)>,
}

struct Pits<'a> {
    live: &'a mut Live,
}
impl Pits<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn state(&mut self) -> &mut PitfallState {
        &mut self.live.walk.hunter.pitfall
    }
}

fn direction(dir: Dir) -> fm::Direction {
    match dir {
        Dir::North => fm::Direction::North,
        Dir::South => fm::Direction::South,
        Dir::East => fm::Direction::East,
        Dir::West => fm::Direction::West,
    }
}

impl pitfall::Host for Pits<'_> {
    type Player = usize;
    type Npc = usize;
    fn level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(*p)?;
        self.live.inner.message(&p, text).map_err(fail)
    }
    fn api_message(&mut self, p: &usize, text: &str) -> Result<()> {
        // sendMessage(player, text): splitLines(text, 86) of these short
        // texts is the text itself.
        self.message(p, text)
    }
    fn maximum_traps(&mut self, p: &usize) -> Result<i32> {
        if self.live.walk.hunter.hunting.manager_of(p).is_none() {
            return Err(Error::Null);
        }
        crate::world::hunter::maximum_traps(&mut super::hunter::Hunt { live: self.live }, p)
    }
    fn int_attribute(&mut self, p: &usize, key: &str, default: i32) -> Result<i32> {
        Ok(*self
            .state()
            .ints
            .get(&(*p, key.to_owned()))
            .unwrap_or(&default))
    }
    fn set_int_attribute(&mut self, p: &usize, key: &str, value: i32) -> Result<()> {
        self.state().ints.insert((*p, key.to_owned()), value);
        Ok(())
    }
    fn set_stamp(&mut self, p: &usize, key: &str) -> Result<()> {
        let now = self.now_millis()?;
        self.state().stamps.insert((*p, key.to_owned()), now);
        Ok(())
    }
    fn stamp(&mut self, p: &usize, key: &str) -> Result<i64> {
        let now = self.now_millis()?;
        Ok(*self
            .state()
            .stamps
            .get(&(*p, key.to_owned()))
            .unwrap_or(&now))
    }
    fn now_millis(&mut self) -> Result<i64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(fail)?;
        Ok(now.as_millis() as i64)
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        let state = self.state();
        state.ints.remove(&(*p, key.to_owned()));
        state.stamps.remove(&(*p, key.to_owned()));
        Ok(())
    }
    fn contains(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        crate::world::hunter::Host::contains(
            &mut super::hunter::Hunt { live: self.live },
            p,
            id,
            amount,
        )
    }
    fn remove_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        crate::world::hunter::Host::remove_item(
            &mut super::hunter::Hunt { live: self.live },
            p,
            id,
            amount,
        )
    }
    fn add_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        crate::world::hunter::Host::add_item(
            &mut super::hunter::Hunt { live: self.live },
            p,
            id,
            amount,
        )
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        crate::world::hunter::Host::free_slots(&mut super::hunter::Hunt { live: self.live }, p)
    }
    fn set_varbit(&mut self, p: &usize, varbit: i32, value: i32) -> Result<()> {
        let p = self.p(*p)?;
        crate::world::login::Host::set_varbit(self.live, &p, varbit, value, false).map_err(fail)
    }
    fn audio(
        &mut self,
        p: &usize,
        id: i32,
        delay: i32,
        loops: i32,
        _: Option<Loc>,
        _: i32,
    ) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .queue_native(&p, updates::synth_sound(id, loops, delay));
        Ok(())
    }
    fn submit_collapse(&mut self, p: &usize, pit: Loc) -> Result<()> {
        self.state().collapses.push((*p, pit, 0));
        Ok(())
    }
    fn player_location(&mut self, p: &usize) -> Result<Loc> {
        let at = self.live.inner.state.node_location(*p).map_err(fail)?;
        at.map(|l| l.coordinates()).ok_or(Error::Null)
    }
    fn force_jump(&mut self, p: &usize, start: Loc, end: Loc, dir: Dir) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .force_movement_run(&p, start, end, pitfall::JUMP_ANIMATION, direction(dir), 16)
            .map_err(fail)
    }
    fn pitfall_npc(&mut self, p: &usize) -> Result<Option<usize>> {
        Ok(self.state().teased.get(p).copied())
    }
    fn set_pitfall_npc(&mut self, p: &usize, n: &usize) -> Result<()> {
        self.state().teased.insert(*p, *n);
        Ok(())
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.player_location(n)
    }
    fn npc_name(&mut self, n: &usize) -> Result<String> {
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        let name = row.definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn npc_last_pit(&mut self, n: &usize) -> Result<Option<Loc>> {
        Ok(self.state().last_pit.get(n).copied())
    }
    fn set_npc_last_pit(&mut self, n: &usize, pit: Loc) -> Result<()> {
        self.state().last_pit.insert(*n, pit);
        Ok(())
    }
    fn remove_npc_last_pit(&mut self, n: &usize) -> Result<()> {
        self.state().last_pit.remove(n);
        Ok(())
    }
    fn next_double(&mut self) -> Result<f64> {
        Ok(self.live.inner.generators.shared_next_double())
    }
    fn teleport_npc(&mut self, n: &usize, [x, y, z]: Loc) -> Result<()> {
        // ContentAPI.teleport(npc, location, INSTANT).
        let actor = self.live.inner.state.actor(*n).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location =
            Some(crate::world::doors::Location::new(x, y, z));
        Ok(())
    }
    fn npc_start_death(&mut self, n: &usize) -> Result<()> {
        let npc = self.p(*n)?;
        super::super::combat::death::start_death(self.live, &npc, None).map_err(fail)
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        let npc = self.p(*n)?;
        let animation = Animation::with(id, 0, Some(Priority::High));
        self.live
            .entity_visualize(&npc, Some(animation), None)
            .map_err(fail)
    }
    fn npc_attack(&mut self, n: &usize, p: &usize) -> Result<()> {
        let (npc, p) = (self.p(*n)?, self.p(*p)?);
        let attacked = cp::Host::attack(self.live, &npc, &p);
        self.live.inner.drain(&p);
        attacked.map_err(fail)
    }
    fn add_experience(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        let p = self.p(*p)?;
        let added = cp::Host::add_experience(self.live, &p, skill, xp, true);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn finish_task(&mut self, p: &usize, diary: &str, level: i32, index: i32) -> Result<()> {
        if diary != "KARAMJA" {
            return Err(Error::Binding(format!("DiaryType {diary}")));
        }
        let p = self.p(*p)?;
        let done = super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            crate::world::player_managers::diary::finish_task(
                h,
                owner,
                owner,
                Some(0),
                level,
                index,
            )
        });
        self.live.inner.drain(&p);
        done.map_err(fail)
    }
}

impl Live {
    /// PitfallListeners.defineListeners, if the class scan names it: the
    /// pits' `on` handlers, the beasts' "tease" and the pits' `setDest`.
    pub fn install_pitfalls(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&pitfall::LISTENERS_CLASS) || !self.walk.hunter.installed {
            return Ok(());
        }
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let text = |o: &str| -> Vec<u16> { o.encode_utf16().collect() };
        let lambda = |n: i32| format!("{}$defineListeners${n}", pitfall::LISTENERS_CLASS);
        let scenery = Kind::Scenery.ordinal();
        let error = |e: &dyn std::fmt::Debug| format!("{}: {e:?}", pitfall::LISTENERS_CLASS);
        registry
            .add_destinations(
                &casing,
                scenery,
                Some(&pitfall::DEST_IDS),
                &pitfall::DEST_OPTIONS.map(text),
                Function::new(FunctionKind::Destination, lambda(1), PitfallDestination),
            )
            .map_err(|e| error(&e))?;
        let ons: [(&[i32], &str, i32, PitfallListener, i32); 6] = [
            (&[pitfall::PIT], "trap", 2, PitfallListener::Trap, scenery),
            (
                &[pitfall::SPIKED_PIT],
                "jump",
                3,
                PitfallListener::Jump,
                scenery,
            ),
            (
                &[pitfall::SPIKED_PIT],
                "dismantle",
                4,
                PitfallListener::Dismantle,
                scenery,
            ),
            (
                &[pitfall::LARUPIA_PIT],
                "dismantle",
                5,
                PitfallListener::Corpse(pitfall::LARUPIA_PIT),
                scenery,
            ),
            (
                &[pitfall::GRAAHK_PIT],
                "dismantle",
                6,
                PitfallListener::Corpse(pitfall::GRAAHK_PIT),
                scenery,
            ),
            (
                &[pitfall::KYATT_PIT],
                "dismantle",
                7,
                PitfallListener::Corpse(pitfall::KYATT_PIT),
                scenery,
            ),
        ];
        for (ids, option, n, handler, kind) in ons {
            registry
                .add_ids(
                    &casing,
                    ids,
                    kind,
                    &[text(option)],
                    Function::new(FunctionKind::On, lambda(n), handler),
                )
                .map_err(|e| error(&e))?;
        }
        registry
            .add_ids(
                &casing,
                &pitfall::BEAST_IDS,
                Kind::Npc.ordinal(),
                &[text("tease")],
                Function::new(FunctionKind::On, lambda(8), PitfallListener::Tease),
            )
            .map_err(|e| error(&e))?;
        // PitfallNPC's `walkRadius = 22` on the beasts this world spawned.
        for row in self.inner.npcs.rows.values() {
            if pitfall::BEAST_IDS.contains(&row.id) {
                row.brain.fields.write().radius = pitfall::WALK_RADIUS;
            }
        }
        self.walk.hunter.pitfall.installed = true;
        Ok(())
    }

    /// Whether an NPC id is PitfallNPC's (its class in this world).
    pub fn is_pitfall_npc(&self, id: i32) -> bool {
        self.walk.hunter.pitfall.installed && pitfall::BEAST_IDS.contains(&id)
    }

    /// A PitfallListeners `on` handler.
    pub fn pitfall_on(&mut self, handler: PitfallListener, p: &Node, n: &Node) -> Result<bool> {
        let Node::Player(player) = p else {
            return Err(Error::Cast);
        };
        let player = P(player.clone());
        let node = player.node();
        let result = match (handler, n) {
            (PitfallListener::Tease, Node::Npc(npc)) => {
                pitfall::tease(&mut Pits { live: self }, &node, &npc.node)
            }
            (PitfallListener::Tease, _) => Err(Error::Cast),
            (handler, Node::Scenery(object)) => {
                let at = object.read().location.coordinates();
                let mut h = Pits { live: self };
                match handler {
                    PitfallListener::Trap => pitfall::trap(&mut h, &node, at),
                    PitfallListener::Jump => pitfall::jump(&mut h, &node, at),
                    PitfallListener::Dismantle => pitfall::dismantle(&mut h, &node, at),
                    PitfallListener::Corpse(id) => pitfall::dismantle_corpse(&mut h, &node, id, at),
                    PitfallListener::Tease => unreachable!(),
                }
            }
            _ => Err(Error::Cast),
        };
        self.inner.drain(&player);
        result
    }

    /// PitfallListeners' `setDest` for a pit.
    pub fn pitfall_destination(
        &mut self,
        player: usize,
        pit: &crate::world::doors::Handle,
    ) -> Result<[i32; 3]> {
        let at = pit.read().location.coordinates();
        let p = self.inner.state.retain_node(player).map(P).map_err(fail)?;
        let result = pitfall::destination(&mut Pits { live: self }, &player, at);
        self.inner.drain(&p);
        result
    }

    /// The collapse pulses (`Pulse(201, player)` on the world pulser): a
    /// pulse whose player left stops without its body.
    pub fn pitfall_tick(&mut self) {
        let pulses = std::mem::take(&mut self.walk.hunter.pitfall.collapses);
        let mut kept = Vec::new();
        for (player, pit, ticks) in pulses {
            if !self.inner.node_active(player) {
                continue;
            }
            let ticks = ticks + 1;
            if ticks < pitfall::COLLAPSE_DELAY {
                kept.push((player, pit, ticks));
                continue;
            }
            if let Err(e) = pitfall::collapse(&mut Pits { live: self }, &player, pit) {
                self.inner.log_line(format!(
                    "{}'s collapse pulse failed: {e:?}",
                    pitfall::LISTENERS_CLASS
                ));
            }
            if let Ok(p) = self.inner.state.retain_node(player) {
                self.inner.drain(&P(p));
            }
        }
        kept.append(&mut self.walk.hunter.pitfall.collapses);
        self.walk.hunter.pitfall.collapses = kept;
    }

    /// A player's pitfall attributes go with the player (the original's
    /// are not saved).
    pub fn pitfall_logout(&mut self, player: usize) {
        let state = &mut self.walk.hunter.pitfall;
        state.ints.retain(|(p, _), _| *p != player);
        state.stamps.retain(|(p, _), _| *p != player);
        state.teased.remove(&player);
    }
}

/// PitfallNPC: `isAttackable` false and `isIgnoreAttackRestrictions(victim
/// is Player)`.
pub struct PitfallNpcClass;
impl crate::world::npc_behaviour::NpcClass<Live> for PitfallNpcClass {
    fn is_ignore_attack_restrictions(
        &self,
        h: &mut Live,
        _: &P,
        victim: &P,
    ) -> crate::world::npc_behaviour::Result<bool> {
        Ok(h.inner.is_player_node(victim.node()))
    }
    fn is_attackable(
        &self,
        _: &mut Live,
        _: &P,
        _: &P,
        _: Option<crate::world::combat_swing::CombatStyle>,
        _: bool,
    ) -> crate::world::npc_behaviour::Result<bool> {
        Ok(false)
    }
}
