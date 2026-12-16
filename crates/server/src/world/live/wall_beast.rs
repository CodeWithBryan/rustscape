//! WallBeastBehavior and WallBeastNTrigger in the live world
//! (`world::wall_beast`): the Lumbridge Swamp Caves' holes in the wall.
//!
//! - The MapArea zone `WallBeastNTriggerMapArea` over the seven tiles
//!   (ClassScanner's MapArea branch: `areaEnter`, then `MapZone.enter`) runs
//!   [`wb::area_enter`] for an entity that steps onto one ([`TriggerArea`]).
//! - The player's lambda runs on its own script queue (super::scripts,
//!   `Queued::WallBeast`); the hole's runs on the NPC's queue, whose
//!   `preMovement` runs from the NPC's tick when the kernel reaches
//!   `Entity.tick` ([`Live::wall_beast_tick`], super::npcs).
//! - `onCreation` runs before a hole's first tick (the start-up's NPC init
//!   knows only the default behaviour); `onDeathFinished` is the live
//!   behaviour's hook ([`behaviour_for`], combat/behaviour.rs).
//! - `transformNpc(npc, 7823, 300)`: `NPC.transform`, then a world pulse of
//!   300 ticks whose body is `reTransform` ([`Live::wall_beast_pulse_body`]).
use super::{P, host::Live, scripts::ScriptCall};
use crate::{
    pulses,
    world::{
        animation::Animation,
        combat_pulse::{self as cp, impact},
        doors::Location,
        npc_behaviour as nb,
        wall_beast::{self as wb, Error, Result, Script},
        zones,
    },
};
use std::{collections::HashSet, sync::Arc};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The holes' state in the live world.
#[derive(Default)]
pub struct WallBeastWorld {
    /// The holes whose `onCreation` ran.
    pub created: HashSet<usize>,
    /// `transformNpc`'s restore pulses with their NPC.
    pub restores: Vec<(pulses::Handle, P)>,
}

/// Whether `NPCBehavior.forId(id)` is WallBeastBehavior.
pub fn owns(id: i32) -> bool {
    wb::IDS.contains(&id)
}

/// The library's host over the live world.
pub struct Beast<'a> {
    pub live: &'a mut Live,
}

impl wb::Host for Beast<'_> {
    type N = P;
    fn is_player(&mut self, entity: &P) -> Result<bool> {
        Ok(self.live.inner.players.contains_key(&entity.node()))
    }
    fn npcs(&mut self) -> Result<Vec<P>> {
        // Repository.npcs: the slots in index order.
        let npcs = self.live.repository.npcs().occupied();
        Ok(npcs.into_iter().map(|(_, p)| p).collect())
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        let row = self.live.inner.npcs.rows.get(&npc.node());
        row.map(|row| row.id).ok_or(Error::Null)
    }
    fn location(&mut self, entity: &P) -> Result<Option<[i32; 3]>> {
        let location = self
            .live
            .inner
            .state
            .node_location(entity.node())
            .map_err(fail)?;
        Ok(location.map(|l| l.coordinates()))
    }
    fn set_walk_radius(&mut self, npc: &P, radius: i32) -> Result<()> {
        let row = self.live.inner.npcs.rows.get(&npc.node());
        row.ok_or(Error::Null)?.brain.fields.write().radius = radius;
        Ok(())
    }
    fn set_never_walks(&mut self, npc: &P, value: bool) -> Result<()> {
        let row = self.live.inner.npcs.rows.get(&npc.node());
        row.ok_or(Error::Null)?.brain.fields.write().never_walks = value;
        Ok(())
    }
    fn re_transform(&mut self, npc: &P) -> Result<()> {
        // NPC.reTransform(): transform(originalId) unless already it.
        let node = npc.node();
        let id = self.npc_id(npc)?;
        let original = self
            .live
            .content
            .spawning
            .original
            .get(&node)
            .copied()
            .unwrap_or(id);
        if id != original {
            self.live.npc_transform(node, original).map_err(fail)?;
        }
        Ok(())
    }
    fn in_equipment(&mut self, player: &P, id: i32) -> Result<bool> {
        let node = self.live.content_api_player(&player.0).map_err(fail)?;
        self.live
            .with_content_api(|h| crate::world::content_api::items::in_equipment(h, &node, id, 1))
            .map_err(fail)
    }
    fn lock(&mut self, entity: &P, duration: i32) -> Result<()> {
        // entity.lock(duration): ActionLocks.lock.
        let state = &mut self.live.inner.state;
        let locks = state.locks(&entity.0).map_err(fail)?;
        locks
            .lock(duration, state, &mut crate::world::action_locks::Clock)
            .map_err(fail)
    }
    fn stop_walk(&mut self, entity: &P) -> Result<()> {
        // entity.walkingQueue.reset().
        let node = entity.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn current_is_movement(&mut self, entity: &P) -> Result<bool> {
        let manager = self
            .live
            .inner
            .state
            .actor(entity.node())
            .map_err(fail)?
            .manager
            .clone();
        Ok(manager
            .current()
            .is_some_and(|pulse| pulse.read().class == pulses::Class::Movement))
    }
    fn stop_movement(&mut self, entity: &P) -> Result<()> {
        let node = entity.node();
        let manager = self
            .live
            .inner
            .state
            .actor(node)
            .map_err(fail)?
            .manager
            .clone();
        let Some(pulse) = manager.current() else {
            return Err(Error::Null);
        };
        self.live
            .with_walk(|world| world.stop_pulse(node, &pulse))
            .map_err(fail)
    }
    fn face(&mut self, entity: &P, [x, y, z]: [i32; 3]) -> Result<()> {
        // face(entity, location): entity.faceLocation(location).
        let at = Some(Location::new(x, y, z));
        if self.live.inner.is_npc_node(entity.node()) {
            return self
                .live
                .npc_face_location(entity.node(), at)
                .map(|_| ())
                .map_err(fail);
        }
        self.live
            .inner
            .canonical(entity)
            .player
            .masks()
            .face_location(at)
            .map(|_| ())
            .map_err(fail)
    }
    fn queue_script(&mut self, entity: &P, delay: i32, script: Script<P>) -> Result<()> {
        // queueScript(entity, delay, QueueStrength.STRONG) { ... }.
        let function = crate::world::interaction_listeners::Function::new(
            crate::world::interaction_listeners::FunctionKind::Void,
            script.lambda(),
            super::scripts::Queued::WallBeast(script),
        );
        let call = ScriptCall::Queue(function, delay, crate::scripts::Strength::Strong, false);
        self.live
            .script_call(entity, call)
            .map(|_| ())
            .map_err(fail)
    }
    fn animate(&mut self, entity: &P, id: i32) -> Result<()> {
        self.live
            .entity_visualize(entity, Some(Animation::new(id)), None)
            .map(|_| ())
            .map_err(fail)
    }
    fn delay_script(&mut self, entity: &P, ticks: i32) -> Result<()> {
        self.live
            .script_call(entity, ScriptCall::Delay(ticks))
            .map(|_| ())
            .map_err(fail)
    }
    fn stop_executing(&mut self, entity: &P) -> Result<bool> {
        self.live
            .script_call(entity, ScriptCall::Stop)
            .map_err(fail)
    }
    fn transform_npc(&mut self, npc: &P, id: i32, restore: i32) -> Result<()> {
        // npc.transform(id); Pulser.submit(object : Pulse(restoreTicks) {
        // reTransform; true }).
        self.live.npc_transform(npc.node(), id).map_err(fail)?;
        let handle = crate::definitions::item::Shared::new(pulses::Pulse::new(
            restore,
            None,
            pulses::Class::Other,
            "core.api.ContentAPIKt$transformNpc$1".to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live
            .round
            .wall_beast
            .restores
            .push((handle, npc.clone()));
        Ok(())
    }
    fn random_int(&mut self, from: i32, until: i32) -> Result<i32> {
        // Kotlin's Random.Default: the thread-local generator.
        self.live
            .inner
            .generators
            .thread_local_next_int_range(from, until)
            .ok_or_else(|| Error::Binding("Random.nextInt of an empty range".into()))
    }
    fn impact(&mut self, entity: &P, amount: i32) -> Result<()> {
        // impact(entity, amount, NORMAL): manualHit, then playHurtAudio for
        // a player.
        let kind = Some(cp::HitsplatType::Normal);
        impact::manual_hit(self.live, entity, Some(entity), amount, kind).map_err(fail)?;
        if self.live.inner.players.contains_key(&entity.node()) {
            self.live.content_hurt_audio(entity, 0);
        }
        Ok(())
    }
}

/// The MapArea zone ClassScanner makes for WallBeastNTrigger.
pub struct TriggerArea;
impl zones::Behavior<Live> for TriggerArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> zones::Result<bool> {
        // `clazz.areaEnter(e)`, then `super.enter(e)`.
        let p = P(entity.clone());
        let result = wb::area_enter(&mut Beast { live: host }, &p);
        if host.inner.players.contains_key(&p.node()) {
            host.inner.drain(&p);
        }
        result.map_err(|e| zones::Error::Binding(format!("WallBeastNTrigger.areaEnter: {e:?}")))?;
        zones::base_enter(zone, host, entity)
    }
}

/// The live WallBeastBehavior.
pub struct LiveWallBeast;
impl nb::Behaviour<Live> for LiveWallBeast {
    fn on_death_finished(&self, h: &mut Live, npc: &P, _: &P) -> nb::Result<()> {
        wb::on_death_finished(&mut Beast { live: h }, npc)
            .map_err(|e| nb::Error::Binding(format!("{e:?}")))
    }
}

/// The behaviour `NPCBehavior.forId` answers for the hole and the beast.
pub fn behaviour_for(id: i32) -> Option<Arc<dyn nb::Behaviour<Live>>> {
    owns(id).then(|| Arc::new(LiveWallBeast) as Arc<dyn nb::Behaviour<Live>>)
}

impl Live {
    /// WallBeastNTrigger's MapArea zone (ClassScanner), at its place in the
    /// class scan.
    pub fn install_wall_beast(&mut self) -> std::result::Result<(), String> {
        let class = "content.region.misthalin.lumbridge.handlers.WallBeastNTrigger";
        if !crate::startup::scan::section("scan.contentInterfaces").contains(&class) {
            return Ok(());
        }
        let zone = zones::Zone::new(Some(wb::ZONE), true, &[], TriggerArea);
        for [a, b, c, d] in wb::BORDERS {
            zone.register(self, &zones::Borders::new(a, b, c, d))
                .map_err(|e| format!("{e:?}"))?;
        }
        // ZoneBuilder.configure: `setUid(name.hashCode())`.
        zone.set_uid(zones::string_hash(wb::ZONE));
        Ok(())
    }

    /// A hole's `Entity.tick` step: `onCreation` before its first tick,
    /// then `scripts.preMovement()` while its queue holds a script.
    pub fn wall_beast_tick(&mut self, npc: &P) -> std::result::Result<(), String> {
        let node = npc.node();
        if self.round.wall_beast.created.insert(node) {
            wb::on_creation(&mut Beast { live: self }, npc).map_err(|e| format!("{e:?}"))?;
        }
        let queued = self
            .inner
            .state
            .scripts(&npc.0)
            .map(|s| !s.queue().is_empty())
            .unwrap_or(false);
        if queued {
            self.npc_script_phase(&npc.0)
                .map_err(|e| format!("WallBeastNTrigger's script: {e:?}"))?;
        }
        Ok(())
    }

    /// A queued lambda of WallBeastNTrigger at `stage`.
    pub(super) fn wall_beast_queued(
        &mut self,
        script: &Script<P>,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        wb::run(&mut Beast { live: self }, script, stage)
            .map_err(|e| crate::scripts::Error::Binding(format!("WallBeastNTrigger: {e:?}")))
    }

    /// `transformNpc`'s restore pulse by identity: `reTransform`, done.
    pub fn wall_beast_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let restores = &mut self.round.wall_beast.restores;
        let at = restores.iter().position(|(h, _)| h.same(pulse))?;
        let (_, npc) = restores.remove(at);
        let result = if self.inner.npcs.rows.contains_key(&npc.node()) {
            wb::Host::re_transform(&mut Beast { live: self }, &npc)
        } else {
            Ok(())
        };
        Some(result.map(|_| true))
    }
}
