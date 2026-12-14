//! The Mage Arena in the live world (`world::mage_arena`, corpus
//! `fixtures/mage-arena`): MageArenaPlugin's handlers (the god statues'
//! "pray at", the pools' "step-into", the capes' "drop" and "take"), the
//! "mage arena" zone (MageArenaZone's borders and RANDOM_EVENTS restriction,
//! its `leave`), the three dialogue plugins (KolodionDialogue 905,
//! LundailDialogue 903, ChamberGuardianDialogue 904) and the Kolodion fight
//! (KolodionSession, KolodionNPC with its swing handler).
//!
//! [`Mage`] answers the library's Host over this world: the dialogue
//! interpreter and the open plugin (`npc`, `player`, `options`, `end`), the
//! world pulser (the pools', GodType's prayer, the zone's leave, the
//! session's and the transformation's pulses), the action locks, animations,
//! PacketDispatch's positioned graphic, the containers, GroundItemManager's
//! `get`, `create` and `destroy`, PickupHandler.take, the saved Kolodion
//! stage and boss, the pools' attributes, AgilityHandler.walk
//! (super::agility), the zone monitor and RandomFunction.
//!
//! KolodionNPC is a plain runtime NPC (`new NPC(id, location)`) whose node
//! the arena's state lists; its overrides are reached by node: its
//! `handleTickActions` after `NPC.tick()` (super::super::subclasses: the
//! original runs the extra lines inside the tick, right after the base
//! `handleTickActions`), `startDeath` from the impact handler
//! (super::super::combat::death), `getSwingHandler` (super::super::subclasses:
//! one MagicSwingHandler object whose `impact` override draws a new spell),
//! `isAttackable` and `canSelectTarget` (its [`KolodionClass`], chosen by
//! super::super::combat::behaviour). `setRandomSpell` writes the NPC row's
//! spell and autocast spell (SpellBook.MODERN's buttons 41 to 43), which
//! the NPC magic of super::super::magic casts.
//!
//! Not bound: MageArenaNPC (the battle mages stay plain NPCs: their
//! `init` spell and magic style, tick chat and `canSelectTarget`) and
//! MageArenaZone.continueAttack (the zone monitor passes no combat style
//! here). The binding has no JVM corpus of its own.
use super::{super::host::Live, Ctx, P, everyday::Everyday};
use crate::{
    definitions::{item::Shared, option_handler},
    inventory::item::Item as NativeItem,
    player::attributes::{AttributeLocation, AttributeObject, AttributeValue},
    pulses,
    startup::npcs::NpcSpell,
    world::{
        action_locks,
        animation::{Animation, Graphics, Priority},
        combat_pulse as cp, combat_swing as cs,
        dialogue::{self as d, Arg, Lines, Plugin, PluginBody},
        doors::Location,
        ground_item::Handle as Ground,
        ground_manager as manager,
        mage_arena::{
            self as ma, Action, Arena, Dialogue, Dir, Error, Host, Loc, Obj, Pulse, Result, Style,
            Target, Who,
        },
        packet_handlers::Container as Held,
        player_walk::NodeHandle,
        spells::SpellBook,
        zones::{self, Borders, EntityKind, Restriction, Zone},
    },
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// MageArenaPlugin on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct MageArenaPlugin;
impl option_handler::NativeOptionHandler for MageArenaPlugin {}

/// The arena's state in the live world.
#[derive(Default)]
pub struct MageArenaWorld {
    /// The sessions and KolodionNPCs.
    pub arena: Arena<usize, usize>,
    /// The submitted world pulses.
    pub pulses: Vec<(pulses::Handle, Pulse<usize, usize>)>,
    /// Each player's KolodionSession (`getExtension(KolodionSession.class)`).
    pub sessions: HashMap<usize, usize>,
    /// [`Live::kolodion_handler`]'s handler slot.
    pub handler: Option<usize>,
}

/// `mage_arena::Host` over the live world, with the open dialogue plugin
/// and, inside the Kolodion swing handler's `impact`, that call's arguments.
struct Mage<'a> {
    live: &'a mut Live,
    plugin: Option<Plugin<Live>>,
    impact: Option<Impact<'a>>,
}

/// The arguments of `KolodionNPC.SWING_HANDLER.impact(entity, victim,
/// state)`, for its `super.impact`.
struct Impact<'a> {
    handler: usize,
    entity: Option<P>,
    victim: Option<P>,
    state: &'a mut cs::BattleState<Live>,
}

impl<'a> Mage<'a> {
    fn new(live: &'a mut Live) -> Self {
        Self {
            live,
            plugin: None,
            impact: None,
        }
    }

    fn p(&mut self, node: &usize) -> Result<P> {
        self.live
            .inner
            .state
            .retain_node(*node)
            .map(P)
            .map_err(fail)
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
    fn plugin(&self) -> Result<Plugin<Live>> {
        self.plugin.clone().ok_or(Error::Null)
    }
    fn holds(&mut self, p: &usize, held: Held, id: i32) -> Result<bool> {
        let node = super::Node::Player(self.p(p)?.0);
        let container = Ctx(self.live).container(&node, held).map_err(fail)?;
        let items = self.live.inner.items.clone();
        Ok(container.amount_id(id, &items) >= 1)
    }
    fn locked<T>(&mut self, p: &P, f: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let result = f(self);
        self.live.inner.drain(p);
        result
    }
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

impl Host for Mage<'_> {
    type P = usize;
    type N = usize;
    type G = Ground;
    fn state(&mut self) -> &mut Arena<usize, usize> {
        &mut self.live.round.mage_arena.arena
    }
    fn submit(&mut self, pulse: Pulse<usize, usize>) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            None,
            pulses::Class::Other,
            pulse.class().into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.mage_arena.pulses.push((handle, pulse));
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.message(&p, text).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn dialogue(&mut self, p: &usize, texts: &[&str]) -> Result<()> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(texts)));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn add_action(&mut self, p: &usize, action: Action) -> Result<()> {
        let p = self.p(p)?;
        let action: d::Action<Live> = Arc::new(MageAction(action));
        self.live.interpreter_of(&p).add_action(Some(action));
        Ok(())
    }
    fn npc_says(&mut self, p: &usize, _: &usize, texts: &[&str]) -> Result<()> {
        // DialoguePlugin.npc(lines): the plugin's own NPC.
        let plugin = self.plugin()?;
        let p = self.p(p)?;
        self.locked(&p, |h| {
            plugin
                .npc_lines(h.live, &lines(texts))
                .map(|_| ())
                .map_err(fail)
        })
    }
    fn player_says(&mut self, p: &usize, texts: &[&str]) -> Result<()> {
        let plugin = self.plugin()?;
        let p = self.p(p)?;
        self.locked(&p, |h| {
            plugin
                .player_lines(h.live, &lines(texts))
                .map(|_| ())
                .map_err(fail)
        })
    }
    fn options(&mut self, p: &usize, options: &[&str]) -> Result<()> {
        let plugin = self.plugin()?;
        let p = self.p(p)?;
        self.locked(&p, |h| {
            plugin
                .options(h.live, &lines(options))
                .map(|_| ())
                .map_err(fail)
        })
    }
    fn end(&mut self, p: &usize) -> Result<()> {
        let plugin = self.plugin()?;
        let p = self.p(p)?;
        self.locked(&p, |h| plugin.end(h.live).map_err(fail))
    }
    fn item_message(&mut self, p: &usize, item: i32, text: &str) -> Result<()> {
        let p = self.p(p)?;
        let interpreter = self.live.interpreter_of(&p);
        let sent = interpreter.send_item_message_id(self.live, item, &lines(&[text]));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn open_shop(&mut self, npc: &usize, p: &usize) -> Result<()> {
        let (npc, p) = (self.p(npc)?, self.p(p)?);
        let opened = self.live.npc_open_shop(&npc, &p);
        self.live.inner.drain(&p);
        opened.map(drop).map_err(fail)
    }
    fn server_name(&mut self) -> Result<String> {
        Ok(self.live.inner.constants.server_name.clone())
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn lock_forever(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.live.inner.state.locks(&p.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let p = self.p(p)?;
        let shown = self
            .live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail);
        self.live.inner.drain(&p);
        shown
    }
    fn visualize(&mut self, p: &usize, anim: i32, gfx: i32, height: i32) -> Result<()> {
        let p = self.p(p)?;
        let shown = self
            .live
            .entity_visualize(
                &p,
                Some(Animation::with(anim, 0, Some(Priority::Mid))),
                Some(Graphics::new(gfx, height, 0)),
            )
            .map_err(fail);
        self.live.inner.drain(&p);
        shown
    }
    fn animator_reset(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        let reset = animator.reset(&mut self.live.walk.animations).map_err(fail);
        self.live.inner.drain(&p);
        reset
    }
    fn teleport(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        let p = self.p(p)?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn teleport_delayed(&mut self, p: &usize, at: Loc, ticks: i32) -> Result<()> {
        // Entity.teleport(location, ticks): Pulse(ticks, this) whose body is
        // teleport(location).
        let p = self.p(p)?;
        self.live
            .submit_combat(
                ticks,
                vec![Some(p.node())],
                "core.game.node.entity.Entity$1",
                super::super::combat::Submitted::Teleport(p, at),
            )
            .map_err(Error::Binding)
    }
    fn set_location(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        let node = *p;
        let slot = self.live.inner.players.get_mut(&node).ok_or(Error::Null)?;
        super::super::walk::place(&self.live.inner.state, node, slot, &Location::new(x, y, z))
            .map_err(fail)
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(*p)
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn is_active(&mut self, p: &usize) -> Result<bool> {
        Ok(self.live.inner.players.contains_key(p))
    }
    fn positioned_graphic(
        &mut self,
        p: &usize,
        id: i32,
        height: i32,
        delay: i32,
        at: Loc,
    ) -> Result<()> {
        let p = self.p(p)?;
        if !self
            .live
            .send_positioned_graphic(&p, [id, height, delay], at)
        {
            return Err(Error::Null);
        }
        Ok(())
    }
    fn has_item(&mut self, p: &usize, id: i32) -> Result<bool> {
        // Player.hasItem: the inventory, the bank, then the equipment.
        for held in [Held::Inventory, Held::Bank, Held::Equipment] {
            if self.holds(p, held, id)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn inventory_contains(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.holds(p, Held::Inventory, id)
    }
    fn equipment_contains(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.holds(p, Held::Equipment, id)
    }
    fn inventory_remove(&mut self, p: &usize, id: i32) -> Result<bool> {
        let player = self.p(p)?;
        let node = super::Node::Player(player.0.clone());
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, 1);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&player);
        removed.map_err(fail)
    }
    fn inventory_add(&mut self, p: &usize, id: i32) -> Result<bool> {
        let player = self.p(p)?;
        let node = super::Node::Player(player.0.clone());
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, 1);
        self.live.inner.drain(&player);
        added.map_err(fail)
    }
    fn has_space_for(&mut self, p: &usize, id: i32) -> Result<bool> {
        let node = super::Node::Player(self.p(p)?.0);
        let container = Ctx(self.live)
            .container(&node, Held::Inventory)
            .map_err(fail)?;
        let item = Shared::new(NativeItem::new(id, 1, 1000, &self.live.inner.items));
        container.has_space_for(Some(&item)).map_err(fail)
    }
    fn ground_exists(&mut self, id: i32, [x, y, z]: Loc, p: &usize) -> Result<bool> {
        let player = self.p(p)?.0;
        super::super::ground_items::World::with(self.live, |w| {
            manager::get(w, id, Some(Location::new(x, y, z)), Some(player))
        })
        .map(|g| g.is_some())
        .map_err(fail)
    }
    fn ground_create(&mut self, id: i32, [x, y, z]: Loc, p: &usize) -> Result<()> {
        let player = self.p(p)?;
        let item = Shared::new(NativeItem::new(id, 1, 1000, &self.live.inner.items));
        let created =
            self.live
                .ground_create(item, Some(Location::new(x, y, z)), Some(player.0.clone()));
        self.live.inner.drain(&player);
        created.map(drop).map_err(fail)
    }
    fn ground_destroy(&mut self, item: &Ground) -> Result<()> {
        // GroundItemManager.destroy(item).
        super::super::ground_items::World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            manager::destroy(w, &manager, Some(item.clone()))
        })
        .map(drop)
        .map_err(fail)
    }
    fn pickup(&mut self, p: &usize, item: &Ground) -> Result<()> {
        // PickupHandler.take(player, item).
        let player = self.p(p)?;
        super::super::ground_items::World::with(self.live, |w| {
            let manager = w.ground.manager.clone();
            crate::world::pickup::take(w, &manager, Some(&player.0), Some(item))
        })
        .map(drop)
        .map_err(fail)
    }
    fn kolodion_stage(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.kolodion_stage)
            .map_err(fail)
    }
    fn set_kolodion_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.kolodion_stage = stage)
            .map_err(fail)
    }
    fn kolodion_boss(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.kolodion_boss)
            .map_err(fail)
    }
    fn set_kolodion_boss(&mut self, p: &usize, boss: i32) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.kolodion_boss = boss)
            .map_err(fail)
    }
    fn magic_level(&mut self, p: &usize) -> Result<i32> {
        let p = self.p(p)?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.skills.static_levels)
            .map_err(fail)?
            .get(6)
            .copied()
            .ok_or(Error::Index)
    }
    fn location_attribute(&mut self, p: &usize, key: &str) -> Result<Option<Loc>> {
        let p = self.p(p)?;
        let value = self.live.inner.canonical(&p).player.attributes().get(key);
        match value {
            None => Ok(None),
            Some(AttributeValue::Location(at)) => Ok(Some(at.coordinates())),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_location_attribute(&mut self, p: &usize, key: &str, [x, y, z]: Loc) -> Result<()> {
        let p = self.p(p)?;
        set_location_attribute(&self.live.inner.canonical(&p).player, key, [x, y, z]);
        Ok(())
    }
    fn direction_attribute(&mut self, p: &usize, key: &str) -> Result<Option<Dir>> {
        let p = self.p(p)?;
        let value = self.live.inner.canonical(&p).player.attributes().get(key);
        match value {
            None => Ok(None),
            Some(AttributeValue::Object(object)) => object
                .as_any()
                .downcast_ref::<PoolDirection>()
                .map(|d| Some(d.0))
                .ok_or(Error::Cast),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_direction_attribute(&mut self, p: &usize, key: &str, dir: Dir) -> Result<()> {
        let p = self.p(p)?;
        set_direction_attribute(&self.live.inner.canonical(&p).player, key, dir);
        Ok(())
    }
    fn remove_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .remove(key);
        Ok(())
    }
    fn agility_walk(
        &mut self,
        p: &usize,
        start: Loc,
        end: Loc,
        anim: i32,
        message: Option<&str>,
    ) -> Result<()> {
        // AgilityHandler.walk(player, -1, start, end, Animation(anim), 0.0,
        // message) (super::agility).
        let p = self.p(p)?;
        self.live
            .agility_walk(
                &p,
                crate::world::agility::Walk {
                    course_index: -1,
                    start,
                    end,
                    animation: Some(anim),
                    experience: 0.0,
                    message: message.map(Into::into),
                    infinite_run: false,
                },
            )
            .map_err(fail)
    }
    fn default_animations(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .appearance()
            .set_default_animations();
        Ok(())
    }
    fn sync(&mut self, p: &usize) -> Result<()> {
        let p = self.p(p)?;
        super::super::appearance::sync(&self.live.inner, &p).map_err(fail)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn in_zone(&mut self, p: &usize, name: &str) -> Result<bool> {
        let p = self.p(p)?;
        self.live.monitor(&p.0).is_in_zone(Some(name)).map_err(fail)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Null)
    }
    fn session_of(&mut self, p: &usize) -> Result<Option<usize>> {
        // player.getExtension(KolodionSession.class).
        Ok(self.live.round.mage_arena.sessions.get(p).copied())
    }
    fn set_session(&mut self, p: &usize, session: Option<usize>) -> Result<()> {
        let sessions = &mut self.live.round.mage_arena.sessions;
        match session {
            Some(s) => sessions.insert(*p, s),
            None => sessions.remove(p),
        };
        Ok(())
    }
    fn npc_new(&mut self, id: i32, [x, y, z]: Loc) -> Result<usize> {
        // `new KolodionNPC(id, location, session)`: AbstractNPC's
        // `NPC(id, location)`.
        let npc = self
            .live
            .npc_new(id, Some(Location::new(x, y, z)), None)
            .map_err(fail)?;
        Ok(npc.node)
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
    fn npc_location(&mut self, n: &usize) -> Result<Loc> {
        self.location(n)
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
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.live.npc_init(*n).map_err(fail)
    }
    fn npc_tick(&mut self, n: &usize) -> Result<()> {
        // super.handleTickActions(), with the rest of NPC.tick (the module).
        let n = self.p(n)?;
        self.live.npc_tick_of(&n).map_err(fail)
    }
    fn npc_start_death(&mut self, n: &usize, killer: &Who<usize, usize>) -> Result<()> {
        // super.startDeath(killer).
        let n = self.p(n)?;
        let killer = match killer {
            Who::Player(k) | Who::Npc(k) => self.p(k)?,
        };
        super::super::combat::death::start_death_base(self.live, &n, Some(&killer)).map_err(fail)
    }
    fn magic_impact(&mut self, n: &usize, victim: &Who<usize, usize>) -> Result<()> {
        // MagicSwingHandler's impact(entity, victim, state): super.impact.
        let impact = self.impact.take().ok_or(Error::Null)?;
        let expected = match victim {
            Who::Player(v) | Who::Npc(v) => Some(*v),
        };
        if impact.entity.as_ref().map(P::node) != Some(*n)
            || impact.victim.as_ref().map(P::node) != expected
        {
            return Err(Error::Binding("an impact of another battle".into()));
        }
        cp::handler::impact_super(
            self.live,
            &impact.handler,
            impact.entity.as_ref(),
            impact.victim.as_ref(),
            impact.state,
        )
        .map_err(fail)
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        crate::world::hunter::implings::Host::send_chat(
            &mut super::implings::Imp { live: self.live },
            n,
            text,
        )
        .map_err(fail)
    }
    fn npc_attack(&mut self, n: &usize, p: &usize) -> Result<()> {
        // getProperties().getCombatPulse().attack(player).
        let (n, p) = (self.p(n)?, self.p(p)?);
        self.live.combat_attack(&n, &p).map_err(fail)
    }
    fn npc_is_attacking(&mut self, n: &usize) -> Result<bool> {
        Ok(self.live.inner.combat_is_attacking(*n))
    }
    fn npc_in_combat(&mut self, _: &usize) -> Result<bool> {
        refuse(MAGE_NPCS)
    }
    fn npc_face_temporary(&mut self, n: &usize, p: &usize, ticks: i32) -> Result<()> {
        let (n, p) = (self.p(n)?, self.p(p)?);
        cp::Host::face_temporary(self.live, &n, Some(&p), ticks).map_err(fail)
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        let handle = self.p(n)?;
        self.live.npc_clear(&handle.0).map_err(fail)
    }
    fn npc_animate(&mut self, n: &usize, id: i32) -> Result<()> {
        let n = self.p(n)?;
        self.live
            .entity_visualize(&n, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn npc_death_animation(&mut self, n: &usize) -> Result<()> {
        // animator.forceAnimation(properties.getDeathAnimation()).
        let n = self.p(n)?;
        let death = cp::Host::combat_animation(self.live, &n, 4).map_err(fail)?;
        self.live.npc_force_animation(n.node(), death).map_err(fail)
    }
    fn npc_lock(&mut self, n: &usize) -> Result<()> {
        let n = self.p(n)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&n.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn npc_unlock(&mut self, n: &usize) -> Result<()> {
        let n = self.p(n)?;
        self.live.inner.state.locks(&n.0).map_err(fail)?.unlock();
        Ok(())
    }
    fn npc_pulse_clear(&mut self, n: &usize) -> Result<()> {
        let n = self.p(n)?;
        cp::Host::pulse_manager_clear(self.live, &n).map_err(fail)
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        let node = *n;
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn npc_disabled_ticks(&mut self, n: &usize, ticks: i32) -> Result<()> {
        let n = self.p(n)?;
        cp::impact::set_disabled_ticks(self.live, &n, ticks).map_err(fail)
    }
    fn npc_animator_reset(&mut self, n: &usize) -> Result<()> {
        self.live.npc_animator_reset(*n).map_err(fail)
    }
    fn npc_full_restore(&mut self, n: &usize) -> Result<()> {
        let n = self.p(n)?;
        cp::Host::full_restore(self.live, &n).map_err(fail)
    }
    fn npc_transform(&mut self, n: &usize, id: i32) -> Result<()> {
        self.live.npc_transform(*n, id).map_err(fail)
    }
    fn npc_spell(&mut self, n: &usize, spell: i32) -> Result<()> {
        // properties.setSpell(spell); properties.setAutocastSpell(spell):
        // SpellBook.MODERN's combat spell at the button.
        let spell = Some(NpcSpell::Book(SpellBook::Modern, spell));
        let row = self.live.inner.npcs.rows.get_mut(n).ok_or(Error::Null)?;
        row.properties.spell = spell;
        row.properties.autocast = spell;
        Ok(())
    }
    fn npc_style_magic(&mut self, _: &usize) -> Result<()> {
        refuse(MAGE_NPCS)
    }
}

const MAGE_NPCS: &str = "MageArenaNPC (the battle mages' NPC spells)";

/// A pool's or a statue's DialogueAction.
struct MageAction(Action);
impl d::DialogueAction<Live> for MageAction {
    fn handle(&self, live: &mut Live, player: &NodeHandle, _: i32) -> d::Result<()> {
        let p = P(player.clone());
        let handled = ma::action(&mut Mage::new(live), &p.node(), &self.0);
        live.inner.drain(&p);
        handled.map_err(|e| d::Error::Binding(format!("{}: {e:?}", ma::PLUGIN_CLASS)))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// MageArenaZone.
pub struct MageArenaArea;
impl zones::Behavior<Live> for MageArenaArea {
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
        // A player: MageArenaZone.leave; any other entity: super.leave.
        if !matches!(zones::Host::kind(host, entity)?, EntityKind::Player) {
            return Ok(true);
        }
        ma::zone_leave(&mut Mage::new(host), &entity.node, logout)
            .map_err(|e| zones::Error::Binding(format!("MageArenaZone.leave: {e:?}")))
    }
}

/// One of the three dialogue plugins with its instance's fields.
struct MageDialogue(Mutex<Dialogue<usize>>);
impl MageDialogue {
    fn new(key: i32) -> Self {
        Self(Mutex::new(Dialogue::new(key)))
    }
    fn key(&self) -> d::Result<i32> {
        Ok(self.0.lock().map_err(|_| d::Error::Null)?.key)
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Mage<'_>, usize, &mut Dialogue<usize>) -> Result<T>,
    ) -> d::Result<T> {
        let player = this.player().ok_or(d::Error::Null)?;
        let p = P(player);
        let mut dialogue = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let result = f(
            &mut Mage {
                live: host,
                plugin: Some(this.clone()),
                impact: None,
            },
            p.node(),
            &mut dialogue,
        );
        *self.0.lock().map_err(|_| d::Error::Null)? = dialogue;
        host.inner.drain(&p);
        result.map_err(|e| match e {
            Error::Null => d::Error::Null,
            other => d::Error::Binding(format!("{}: {other:?}", self.class_name())),
        })
    }
}
impl PluginBody<Live> for MageDialogue {
    fn class_name(&self) -> &str {
        match self.key() {
            Ok(ma::KOLODION_DIALOGUE) => "KolodionDialogue",
            Ok(ma::LUNDAIL_DIALOGUE) => "LundailDialogue",
            _ => "ChamberGuardianDialogue",
        }
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![self.key()?])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, MageDialogue::new(self.key()?)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `npc = (NPC) args[0]`: the plugin's NPC, as DialoguePlugin keeps it.
        let npc = match args.first() {
            Some(Arg::Npc(npc)) => Some(npc.clone()),
            _ => None,
        };
        this.set_npc(npc.clone());
        self.run(host, this, |h, p, dialogue| {
            ma::dialogue_open(h, &p, dialogue, npc.map(|n| n.node()))
        })
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _interface: i32,
        button: i32,
    ) -> d::Result<bool> {
        self.run(host, this, |h, p, dialogue| {
            ma::dialogue_handle(h, &p, dialogue, button)
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// MageArenaPlugin.newInstance when the class scan names it: the zone
    /// (`ClassScanner.definePlugin(MAGE_ARENA)`: ZoneBuilder.configure),
    /// the three dialogue plugins' `init()`, the capes' item handlers and
    /// the scenery handlers. KolodionNPC's overrides are reached by node
    /// ([`Live::is_kolodion`]); MageArenaNPC is not bound (see the module).
    pub fn install_mage_arena(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&ma::PLUGIN_CLASS) {
            return Ok(());
        }
        let error = |e: &dyn std::fmt::Debug| format!("{}: {e:?}", ma::PLUGIN_CLASS);
        let zone = Zone::new(
            Some(ma::ZONE_NAME),
            true,
            &[Restriction::RandomEvents],
            MageArenaArea,
        );
        for [x1, y1, x2, y2] in ma::zone_borders() {
            zone.register(self, &Borders::new(x1, y1, x2, y2))
                .map_err(|e| error(&e))?;
        }
        zone.configure(self).map_err(|e| error(&e))?;
        let registry = self.round.talk.registry.clone();
        for key in ma::DIALOGUES {
            Plugin::prototype(MageDialogue::new(key))
                .init(self, &registry)
                .map_err(|e| error(&e))?;
        }
        let plugin = option_handler::Handler::new(ma::PLUGIN_CLASS, MageArenaPlugin);
        for (kind, id, key) in ma::handlers() {
            let property = crate::definitions::property::Property::OptionHandler(plugin.clone());
            if kind == "item" {
                let definition = self.inner.items.for_id(id);
                definition.write().handlers.insert(key.to_owned(), property);
                continue;
            }
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(key.to_owned(), property);
        }
        Ok(())
    }

    /// Whether an option handler is MageArenaPlugin.
    pub fn is_mage_arena_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<MageArenaPlugin>().is_some()
    }

    /// MageArenaPlugin.handle(player, scenery, option).
    pub fn mage_arena_handle(
        &mut self,
        player: &P,
        object: &crate::world::doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let (id, at) = {
            let o = object.read();
            (o.id, o.location.coordinates())
        };
        let handled = ma::handle(
            &mut Mage::new(self),
            &player.node(),
            &Target::Scenery(Obj { id, at }),
            option,
        );
        self.inner.drain(player);
        handled
    }

    /// MageArenaPlugin.handle(player, item, option) of a cape in the
    /// inventory ("drop") or on the ground ("take").
    pub fn mage_arena_item_option(
        &mut self,
        player: &P,
        target: Target<Ground>,
        option: &str,
    ) -> Result<bool> {
        let handled = ma::handle(&mut Mage::new(self), &player.node(), &target, option);
        self.inner.drain(player);
        handled
    }

    /// MageArenaPlugin's "take" of a cape on the ground, reached by the
    /// ground item's option dispatch.
    pub fn mage_arena_ground_option(
        &mut self,
        player: crate::world::player_walk::Node,
        item: Ground,
        option: &str,
    ) {
        let Some(p) = self.player_of(player) else {
            return;
        };
        let id = item.read().item.read().id();
        let result = self.mage_arena_item_option(&p, Target::Ground { item, id }, option);
        match result {
            Ok(false) => {
                let _ = self
                    .inner
                    .message(&p, crate::world::legacy_interaction::NOTHING);
            }
            Ok(true) => {}
            Err(e) => self
                .inner
                .log_line(format!("{} failed: {e:?}", ma::PLUGIN_CLASS)),
        }
        self.inner.drain(&p);
    }

    /// A Mage Arena world pulse by identity: `Some` with whether the
    /// pulser drops it.
    pub fn mage_arena_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.round.mage_arena.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut body) = pulses.remove(at);
        let class = body.class();
        let result = ma::pulse(&mut Mage::new(self), &mut body);
        self.drain_all();
        Some(match result {
            Ok(false) => {
                self.round.mage_arena.pulses.push((handle, body));
                Ok(false)
            }
            Ok(true) => Ok(true),
            Err(e) => Err(format!("{class}.pulse: {e:?}")),
        })
    }

    /// Whether an NPC is a KolodionNPC (made by a KolodionSession).
    pub fn is_kolodion(&self, node: usize) -> bool {
        self.round
            .mage_arena
            .arena
            .kolodions
            .iter()
            .any(|(n, _)| *n == node)
    }

    /// KolodionNPC.handleTickActions from `NPC.tick()`: `Some` when the NPC
    /// is one.
    pub fn kolodion_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        if !self.is_kolodion(npc.node()) {
            return None;
        }
        let result = ma::kolodion_tick(&mut Mage::new(self), &npc.node());
        self.drain_all();
        Some(result.map_err(|e| crate::world::npc::Error::Binding(format!("KolodionNPC: {e:?}"))))
    }

    /// KolodionNPC.startDeath(killer) from `ImpactHandler.handleImpact`:
    /// `Some` when the NPC is one.
    pub fn kolodion_start_death(&mut self, npc: &P, killer: Option<&P>) -> Option<cs::Result<()>> {
        if !self.is_kolodion(npc.node()) {
            return None;
        }
        let killer = killer.map_or(npc.node(), P::node);
        let who = if self.inner.is_player_node(killer) {
            Who::Player(killer)
        } else {
            Who::Npc(killer)
        };
        let result = ma::kolodion_start_death(&mut Mage::new(self), &npc.node(), &who);
        self.drain_all();
        Some(result.map_err(|e| cs::Error::Binding(format!("KolodionNPC.startDeath: {e:?}"))))
    }

    /// `KolodionNPC.SWING_HANDLER`: one MagicSwingHandler subclass object
    /// for every KolodionNPC.
    pub fn kolodion_handler(&mut self) -> usize {
        if let Some(handler) = self.round.mage_arena.handler {
            return handler;
        }
        self.inner
            .combat
            .handlers
            .push(super::super::combat::HandlerSlot {
                handler: cs::Handler::new(cs::HandlerKind::Magic, &[]),
                specials: cp::Specials::default(),
                class: "content.minigame.magearena.KolodionNPC$1",
                special: None,
            });
        let handler = self.inner.combat.handlers.len() - 1;
        self.round.mage_arena.handler = Some(handler);
        handler
    }

    /// The overriding members of [`Live::kolodion_handler`]'s object.
    pub fn kolodion_overrides(&self, handler: &usize) -> Option<cp::Overrides<Live>> {
        (self.round.mage_arena.handler == Some(*handler)).then(|| {
            let mut o = cp::Overrides::none();
            o.impact = Some(kolodion_impact);
            o
        })
    }
}

/// `KolodionNPC.SWING_HANDLER.impact(entity, victim, state)`: the magic
/// handler's impact, then a new random spell four times in ten.
fn kolodion_impact(
    live: &mut Live,
    r: &usize,
    entity: Option<&P>,
    victim: Option<&P>,
    state: &mut cs::BattleState<Live>,
) -> cs::Result<()> {
    let npc = entity.ok_or(cs::Error::Null)?.node();
    let victim_node = victim.ok_or(cs::Error::Null)?.node();
    let who = if live.inner.is_player_node(victim_node) {
        Who::Player(victim_node)
    } else {
        Who::Npc(victim_node)
    };
    let mut host = Mage {
        live,
        plugin: None,
        impact: Some(Impact {
            handler: *r,
            entity: entity.cloned(),
            victim: victim.cloned(),
            state,
        }),
    };
    let result = ma::kolodion_impact(&mut host, &npc, &who);
    host.live.drain_all();
    result.map_err(|e| cs::Error::Binding(format!("KolodionNPC$1.impact: {e:?}")))
}

/// KolodionNPC's `isAttackable` and `canSelectTarget` overrides.
pub struct KolodionClass;
impl crate::world::npc_behaviour::NpcClass<Live> for KolodionClass {
    fn can_select_target(
        &self,
        h: &mut Live,
        npc: &P,
        target: &P,
    ) -> crate::world::npc_behaviour::Result<bool> {
        let who = if h.inner.is_player_node(target.node()) {
            Who::Player(target.node())
        } else {
            Who::Npc(target.node())
        };
        ma::kolodion_can_select(&mut Mage::new(h), &npc.node(), &who)
            .map_err(|e| crate::world::npc_behaviour::Error::Binding(format!("{e:?}")))
    }
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        style: Option<cs::CombatStyle>,
        _: bool,
    ) -> crate::world::npc_behaviour::Result<bool> {
        let style = match style.ok_or(crate::world::npc_behaviour::Error::Null)? {
            cs::CombatStyle::Melee => Style::Melee,
            cs::CombatStyle::Range => Style::Range,
            cs::CombatStyle::Magic => Style::Magic,
        };
        let who = if h.inner.is_player_node(attacker.node()) {
            Who::Player(attacker.node())
        } else {
            Who::Npc(attacker.node())
        };
        ma::kolodion_attackable(&mut Mage::new(h), &npc.node(), &who, style)
            .map_err(|e| crate::world::npc_behaviour::Error::Binding(format!("{e:?}")))
    }
}

/// The pool's "mb-dir" attribute: a `Direction` object.
pub struct PoolDirection(pub Dir);
impl AttributeObject for PoolDirection {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn java_string(&self) -> String {
        match self.0 {
            Dir::North => "NORTH",
            Dir::South => "SOUTH",
            Dir::East => "EAST",
            Dir::West => "WEST",
        }
        .into()
    }
}

fn set_location_attribute(player: &crate::player::owned::Player, key: &str, [x, y, z]: Loc) {
    player.attributes().set_value(
        key,
        Some(AttributeValue::Location(AttributeLocation::new(x, y, z))),
    );
}

fn set_direction_attribute(player: &crate::player::owned::Player, key: &str, dir: Dir) {
    player.attributes().set_value(
        key,
        Some(AttributeValue::Object(Arc::new(PoolDirection(dir)))),
    );
}

/// MageArenaPlugin.getDestination(player, scenery): a statue's tile two
/// south; for the pool 2878 the tile by the player's side, kept with the
/// step's direction as the "mb-loc" and "mb-dir" attributes.
pub fn destination(
    object: &crate::world::doors::Handle,
    player: Option<(&crate::player::owned::Player, Loc)>,
) -> Option<Location> {
    let o = object.read();
    let [x, y, z] = o.location.coordinates();
    if o.id == 2878 {
        let (player, at) = player?;
        let (dest, dir) = ma::pool_destination(at);
        set_location_attribute(player, "mb-loc", dest);
        set_direction_attribute(player, "mb-dir", dir);
        let [dx, dy, dz] = dest;
        return Some(Location::new(dx, dy, dz));
    }
    ma::STATUES
        .contains(&o.id)
        .then(|| Location::new(x, y - 2, z))
}
