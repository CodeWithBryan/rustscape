//! The impling classes in the live world (`world::hunter::implings`):
//! ImplingController as a tick listener (`Live::implings_tick`, in the scan
//! order of `GameWorld.tickListeners`), ImplingSpawnerBehavior's and
//! ImplingBehavior's `tick` before the NPC kernel (`Live::npc_tick_of`, as
//! RockSlug's), their `onCreation` from `NPC.init` of the spawners the
//! controller makes and, at install, of the Puro Puro NPCs the spawn file
//! made, `onRespawn` after the kernel's respawn event
//! (`Deferred::ImplingRespawn`), `onDeathFinished` and `onDropTableRolled`
//! through the live NPC behaviour ([`LiveImpling`]) and ImplingClipper as
//! the walk's custom clipping supplier (`dispatch::IMPLING_CLIPPER`).
//!
//! The NPC's behaviour is `NPCBehavior.forId(id)` of its current id at every
//! step (the impling classes keep it so: the spawner's transform and the
//! Puro impling's reTransform both set `behavior = forId(id)`), so the hooks
//! dispatch on the id. The "transformTime" attribute is the live NPC
//! attribute map's; `setRespawnTicks` writes the definition's
//! `respawn_delay` handler and `isRespawn` the `npc:no-respawn` attribute
//! the death task reads. `poofClear`'s world pulse runs on the tick
//! listener's call: its third run hides the NPC (with graphic 86 when its
//! region is active), its fourth clears it.
use super::super::{P, combat::Attr, host::Live};
use crate::{
    definitions::property::Property,
    world::{
        hunter::{
            Error, Loc, Result,
            implings::{self as imp, Controller, Impling, Spawner},
        },
        npc_behaviour as nb,
        player_walk::Node,
        region_activity, zones,
    },
};

/// The live impling state.
#[derive(Default)]
pub struct ImplingState {
    /// ImplingController's companion state.
    pub controller: Controller<usize>,
    /// The submitted poofClear pulses: the NPC and the pulse's counter.
    pub poofs: Vec<(usize, i32)>,
    /// Whether install ran onCreation over the spawned Puro Puro NPCs.
    pub created: bool,
}

/// Whether the impling classes own the NPC's behaviour (its current id).
pub fn owns(id: i32) -> bool {
    Impling::is_impling(id) || Spawner::is_spawner(id)
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The impling classes' host over the live world.
pub struct Imp<'a> {
    pub live: &'a mut Live,
}

impl Imp<'_> {
    fn handle(&mut self, n: usize) -> Result<P> {
        self.live.inner.state.retain_node(n).map(P).map_err(fail)
    }
    fn row_id(&self, n: usize) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&n)
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn fields(&self, n: usize) -> Result<crate::world::npc::State> {
        self.live
            .inner
            .npcs
            .rows
            .get(&n)
            .map(|row| row.brain.clone())
            .ok_or(Error::Null)
    }
    /// `behavior.onCreation(npc)` of the NPC's current behaviour.
    fn on_creation(&mut self, n: usize) -> Result<()> {
        let id = self.row_id(n)?;
        if Impling::is_impling(id) {
            imp::impling_on_creation(self, &n)
        } else if Spawner::is_spawner(id) {
            imp::spawner_on_creation(self, &n)
        } else {
            Ok(())
        }
    }
}

impl imp::Draws for Imp<'_> {
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32> {
        // Collections.shuffle's own `new Random()` (startup::generators'
        // unseeded constructions).
        let generators = &mut self.live.inner.generators;
        let mut random = generators.construct_unseeded(|n| n as i64);
        random.next_bound(bound).ok_or(Error::Null)
    }
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64> {
        let v = self.live.inner.generators.shared_next_double();
        let (min, max) = (a.min(b), a.max(b));
        Ok(min + (max - min) * v)
    }
}

impl imp::Host for Imp<'_> {
    type Npc = usize;
    /// The attacker.
    type Entity = P;
    fn controller(&mut self) -> &mut Controller<usize> {
        &mut self.live.walk.hunter.implings.controller
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<usize> {
        let [x, y, z] = at;
        let npc = self
            .live
            .npc_construct(id, Some(crate::world::doors::Location::new(x, y, z)), None)
            .map_err(fail)?;
        Ok(npc.node)
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        // NPC.init(): the start-up's body (its behaviour hook is the
        // default there), then the impling behaviour's onCreation.
        self.live.npc_init(*n).map_err(fail)?;
        self.on_creation(*n)
    }
    fn poof_clear(&mut self, n: &usize) -> Result<()> {
        self.live.walk.hunter.implings.poofs.push((*n, 0));
        Ok(())
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        let p = self.handle(*n)?;
        self.live.npc_clear(&p.0).map_err(fail)
    }
    fn npc_id(&mut self, n: &usize) -> Result<i32> {
        self.row_id(*n)
    }
    fn original_id(&mut self, n: &usize) -> Result<i32> {
        let id = self.row_id(*n)?;
        Ok(self
            .live
            .content
            .spawning
            .original
            .get(n)
            .copied()
            .unwrap_or(id))
    }
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(*n)
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn teleport_location(&mut self, n: &usize) -> Result<Option<Loc>> {
        // The respawn's teleport location: the NPC's spawn.
        Ok(self
            .fields(*n)?
            .fields
            .read()
            .spawn
            .as_ref()
            .map(|l| l.coordinates()))
    }
    fn set_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.fields(*n)?.fields.write().walks = walks;
        Ok(())
    }
    fn set_never_walks(&mut self, n: &usize, never: bool) -> Result<()> {
        self.fields(*n)?.fields.write().never_walks = never;
        Ok(())
    }
    fn set_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        self.fields(*n)?.fields.write().radius = radius;
        Ok(())
    }
    fn set_respawn_ticks(&mut self, n: &usize, ticks: i32) -> Result<()> {
        // definition.getHandlers().put(RESPAWN_DELAY, ticks).
        let row = self.live.inner.npcs.rows.get(n).ok_or(Error::Null)?;
        let handlers = row.definition.read().handlers.clone();
        handlers.write().insert(
            crate::world::npc_death::RESPAWN_DELAY.into(),
            Property::Int(ticks),
        );
        Ok(())
    }
    fn set_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        self.live
            .inner
            .set_attribute(*n, "npc:no-respawn", Attr::Bool(!respawn));
        Ok(())
    }
    fn set_invisible(&mut self, n: &usize, invisible: bool) -> Result<()> {
        let p = self.handle(*n)?;
        zones::Host::set_invisible(self.live, &p.0, invisible).map_err(fail)
    }
    fn transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.live.npc_transform(*n, id).map_err(fail)
    }
    fn re_transform(&mut self, n: &usize) -> Result<()> {
        // NPC.reTransform(): transform(originalId) unless already it.
        let original = imp::Host::original_id(self, n)?;
        if self.row_id(*n)? != original {
            self.live.npc_transform(*n, original).map_err(fail)?;
        }
        Ok(())
    }
    fn set_behaviour(&mut self, _: &usize, _: i32) -> Result<()> {
        // NPCBehavior.forId(id): the live hooks dispatch on the current id.
        Ok(())
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn int_attribute(&mut self, n: &usize, key: &str) -> Result<i32> {
        Ok(match self.live.inner.attribute(*n, key) {
            Some(Attr::Int(v)) => v,
            _ => 0,
        })
    }
    fn set_int_attribute(&mut self, n: &usize, key: &str, value: i32) -> Result<()> {
        self.live.inner.set_attribute(*n, key, Attr::Int(value));
        Ok(())
    }
    fn remove_attribute(&mut self, n: &usize, key: &str) -> Result<()> {
        if let Some(attrs) = self.live.inner.combat.attrs.get_mut(n) {
            attrs.remove(key);
        }
        Ok(())
    }
    fn send_graphics(&mut self, id: i32, at: Option<Loc>) -> Result<()> {
        let at = at.ok_or(Error::Null)?;
        self.live.send_graphics_at([id, 0, 0], at).map_err(fail)
    }
    fn send_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        // Entity.sendChat(text): the NPC's force chat mask.
        let masks = self
            .live
            .inner
            .combat
            .npc_masks
            .entry(*n)
            .or_insert_with(|| {
                crate::world::update_masks::Masks::new(*n, crate::world::update_masks::Kind::Npc)
            })
            .clone();
        masks
            .register(
                &mut super::super::combat::masks::Registry,
                crate::world::update_masks::Flag::ForceChat,
                Some(super::super::combat::masks::Payload::Chat(text.into())),
                false,
            )
            .map(|_| ())
            .map_err(fail)
    }
    fn roll(&mut self, chance: i32) -> Result<bool> {
        if chance <= 1 {
            return Ok(true);
        }
        let v = self
            .live
            .inner
            .generators
            .shared_next_int(chance)
            .ok_or(Error::Null)?;
        Ok(v == 1)
    }
    fn log_error(&mut self, class: &str, message: &str) -> Result<()> {
        self.live.inner.log_line(format!("ERR  {class}: {message}"));
        Ok(())
    }
    fn is_player(&mut self, e: &P) -> Result<bool> {
        Ok(self.live.inner.players.contains_key(&e.node()))
    }
    fn spell_book(&mut self, e: &P) -> Result<i32> {
        // spellBookManager.spellBook: the interface id.
        self.live
            .inner
            .with_profile(e, |profile| profile.spell_book)
            .map_err(fail)
    }
    fn spell_id(&mut self, e: &P) -> Result<i32> {
        // properties.spell.spellId (a null spell fails).
        let spell = self
            .live
            .inner
            .with_profile(e, |profile| profile.properties.spell)
            .map_err(fail)?;
        spell.map(|(_, id)| id).ok_or(Error::Null)
    }
    fn message(&mut self, e: &P, text: &str) -> Result<()> {
        self.live.inner.message(e, text).map_err(fail)
    }
}

/// The live NPC behaviour of the impling and spawner ids (`NPCBehavior.forId`).
pub struct LiveImpling;

fn behaviour_error(e: Error) -> nb::Error {
    nb::Error::Binding(format!("{e:?}"))
}

impl nb::Behaviour<Live> for LiveImpling {
    fn on_death_finished(&self, h: &mut Live, npc: &P, _: &P) -> nb::Result<()> {
        let n = npc.node();
        let mut imp = Imp { live: h };
        if Impling::is_impling(imp.row_id(n).map_err(behaviour_error)?) {
            imp::impling_on_death_finished(&mut imp, &n).map_err(behaviour_error)?;
        }
        Ok(())
    }
    fn on_drop_table_rolled(
        &self,
        h: &mut Live,
        npc: &P,
        _: &P,
        drops: &mut Vec<crate::world::drop_tables::RolledItem>,
    ) -> nb::Result<()> {
        let imp = Imp { live: h };
        if Impling::is_impling(imp.row_id(npc.node()).map_err(behaviour_error)?) {
            imp::impling_on_drop_table_rolled(drops);
        }
        Ok(())
    }
    fn can_be_attacked_by(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        style: crate::world::combat_swing::CombatStyle,
        message: bool,
    ) -> nb::Result<bool> {
        use crate::world::combat_swing::CombatStyle as S;
        let mut imp = Imp { live: h };
        if !Impling::is_impling(imp.row_id(npc.node()).map_err(behaviour_error)?) {
            // The spawners keep NPCBehavior's default.
            return nb::DefaultBehaviour.can_be_attacked_by(h, npc, attacker, style, message);
        }
        let style = match style {
            S::Magic => imp::Style::Magic,
            S::Range => imp::Style::Range,
            _ => imp::Style::Melee,
        };
        imp::impling_can_be_attacked_by(&mut imp, attacker, style, message).map_err(behaviour_error)
    }
}

impl Live {
    /// ImplingController.tick() (a tick listener), after the poofClear
    /// pulses it submitted.
    pub fn implings_tick(&mut self) -> std::result::Result<(), String> {
        if !self.walk.hunter.implings.created {
            self.implings_install()?;
        }
        let poofs = std::mem::take(&mut self.walk.hunter.implings.poofs);
        let mut kept = Vec::new();
        for (n, counter) in poofs {
            match counter {
                2 => {
                    // npc.isInvisible = true; Graphics.send(86) when the
                    // region is active.
                    let mut imp = Imp { live: self };
                    let _ = imp::Host::set_invisible(&mut imp, &n, true);
                    let at = self.inner.state.node_location(n).ok().flatten();
                    if let Some(at) = at {
                        let region = self.walk.scene.region(super::super::walk::region_id(&at));
                        if region_activity::is_active(&region) {
                            self.send_graphics_at([86, 0, 0], at.coordinates())?;
                        }
                    }
                    kept.push((n, 3));
                }
                3 => {
                    if let Ok(p) = self.inner.state.retain_node(n)
                        && self.inner.node_active(n)
                    {
                        self.npc_clear(&p).map_err(|e| format!("{e:?}"))?;
                    }
                }
                c => kept.push((n, c + 1)),
            }
        }
        kept.append(&mut self.walk.hunter.implings.poofs);
        self.walk.hunter.implings.poofs = kept;
        imp::controller_tick(&mut Imp { live: self })
            .map_err(|e| format!("{}.tick: {e:?}", imp::CONTROLLER_CLASS))
    }

    /// The NPCs the spawn file made with an impling or spawner id ran
    /// `NPC.init` at the start-up without the impling behaviours: their
    /// onCreation, once, at the first tick listener call.
    fn implings_install(&mut self) -> std::result::Result<(), String> {
        self.walk.hunter.implings.created = true;
        let nodes: Vec<Node> = self
            .inner
            .npcs
            .rows
            .iter()
            .filter(|(_, row)| row.active && owns(row.id))
            .map(|(n, _)| *n)
            .collect();
        let mut imp = Imp { live: self };
        for n in nodes {
            imp.on_creation(n)
                .map_err(|e| format!("impling onCreation: {e:?}"))?;
        }
        Ok(())
    }

    /// `behavior.tick(npc)` of an impling or spawner NPC, before the kernel
    /// (both answer true, so the kernel's start-up default goes on).
    pub fn implings_npc_tick(&mut self, n: Node) -> std::result::Result<(), String> {
        let Some(id) = self.inner.npcs.rows.get(&n).map(|row| row.id) else {
            return Ok(());
        };
        let mut imp = Imp { live: self };
        let result = if Impling::is_impling(id) {
            imp::impling_tick(&mut imp, &n)
        } else if Spawner::is_spawner(id) {
            imp::spawner_tick(&mut imp, &n)
        } else {
            return Ok(());
        };
        result
            .map(|_| ())
            .map_err(|e| format!("impling tick: {e:?}"))
    }

    /// `behavior.onRespawn(npc)` of an impling or spawner NPC.
    pub fn implings_respawn(&mut self, n: Node) -> std::result::Result<(), String> {
        let Some(id) = self.inner.npcs.rows.get(&n).map(|row| row.id) else {
            return Ok(());
        };
        let mut imp = Imp { live: self };
        if Impling::is_impling(id) {
            imp::impling_on_respawn(&mut imp, &n)
        } else if Spawner::is_spawner(id) {
            imp::spawner_on_respawn(&mut imp, &n)
        } else {
            Ok(())
        }
        .map_err(|e| format!("impling onRespawn: {e:?}"))
    }
}
