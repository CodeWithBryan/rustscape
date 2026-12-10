//! Brewing in the live world (`world::brewing`, docs/cooking-recipes.md
//! "Brewing"): BrewingListener's and AppleMushListener's registrations in
//! the InteractionListeners registry, their queued scripts, and the two
//! timers, BrewGrowth and KeldaStoutGrowth, which run beside the engine
//! timers through [`super::super::farming::Farmed`] (registered, run every
//! 36000 and 500 ticks, saved and parsed with the save file's timers).
//!
//! The handlers and scripts take the player's running BrewGrowth's vats out
//! of the timer for the call; a timer `getOrStartTimer` starts is
//! registered on the player's manager in place (its `onRegister` runs
//! then), and the vats go back into it after the call. While a save is
//! parsed, `parse`'s `updateVat` writes the vats' varbits into the save's
//! projected varps (the farming varbit layouts carry 736 to 739) and the
//! catch-up's messages are queued (`TimerCall::Message`).
//!
//! Joined through the live ContentAPI binding: `inInventory`,
//! `getDynLevel`, `rewardXP`, `lock`, `animate` and the attributes;
//! `forceWalk`, `face` and `forceMove` through the agility binding's
//! (super::agility), `unlock` and `stopWalk` on the player's locks and
//! walking queue, `sendGraphics` on the location's chunk.
//! `removeItem`/`addItem` are the canonical inventory's; `getScenery` and
//! `replaceScenery` the scene's objects. CalquatDecant's `replaceSlot` is
//! the canonical inventory's (house_tablet's replaceSlot body; the
//! dupe-alert branch refused by name) and `playAudio` the synth sound, for
//! DecantListener (super::decant).
use super::{
    super::{
        farming::{Farmed, LiveFarm, SavingFarm, growth_timer, kelda_timer, put_any, take_any},
        host::Live,
        scripts::{Queued, ScriptCall},
        timers::TimerCall,
    },
    Ctx, Node, P,
    everyday::Everyday,
};
use crate::{
    definitions::item::Shared,
    inventory::item::Item as NativeItem,
    player::variables,
    scripts::{self as sc, Strength},
    timers::Handle,
    world::{
        animation::Animation,
        brewing::{self as b, Actions, Brewing, Error, Handler, Host, Loc, Result, Script},
        component_objects::NativeObject,
        content_api as api,
        farming::Host as FarmHost,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container as Held,
    },
};

/// A BrewingListener or AppleMushListener lambda.
pub struct Lambda(pub Handler);
impl NativeObject for Lambda {}

fn binding(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Host for LiveFarm<'_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        FarmHost::varbit(self, id).map_err(binding)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.live
            .inner
            .variables(&self.p, |ctx, owner| {
                variables::set_varbit(ctx, Some(owner), id, value, save)
            })
            .map_err(binding)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(binding)
    }
    fn now(&mut self) -> Result<i64> {
        Ok((self.live.inner.clock)())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.random(max): 0 for a bound <= 0, else RANDOM.nextInt.
        if bound <= 0 {
            return Ok(0);
        }
        FarmHost::next_int(self, bound).map_err(binding)
    }
}

/// While a save file is written or parsed: `parse`'s varbits go to the
/// projected varps, the catch-up's messages are queued for after the parse.
impl Host for SavingFarm<'_, '_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        FarmHost::varbit(self, id).map_err(binding)
    }
    fn set_varbit(&mut self, id: i32, value: i32, _save: bool) -> Result<()> {
        FarmHost::set_varbit(self, id, value).map_err(binding)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.saving
            .calls
            .push(TimerCall::Message(self.p.clone(), text.to_owned()));
        Ok(())
    }
    fn now(&mut self) -> Result<i64> {
        FarmHost::now(self).map_err(binding)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        FarmHost::next_int(self, bound).map_err(binding)
    }
}

/// The handlers' and scripts' host.
struct Brewer<'a> {
    farm: LiveFarm<'a>,
    /// A BrewGrowth `getOrStartTimer` started during the call.
    started: Option<Handle>,
}

impl Brewer<'_> {
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let live = &mut *self.farm.live;
        let node = live.content_api_player(&self.farm.p.0).map_err(binding)?;
        live.with_content_api(|h| f(h, &node)).map_err(binding)
    }
    fn object(&mut self, at: Loc) -> Result<Option<crate::world::doors::Handle>> {
        let [x, y, z] = at;
        let walk = &mut self.farm.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), -1, -1)
            .map_err(binding)
    }
}

impl Host for Brewer<'_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        Host::varbit(&mut self.farm, id)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        Host::set_varbit(&mut self.farm, id, value, save)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        Host::message(&mut self.farm, text)
    }
    fn now(&mut self) -> Result<i64> {
        Host::now(&mut self.farm)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        Host::random(&mut self.farm, bound)
    }
}

impl Actions for Brewer<'_> {
    fn region(&mut self) -> Result<i32> {
        let at = self.location()?;
        Ok(((at[0] >> 6) << 8) | (at[1] >> 6))
    }
    fn location(&mut self) -> Result<Loc> {
        let at = self
            .farm
            .live
            .inner
            .state
            .node_location(self.farm.p.node())
            .map_err(binding)?
            .ok_or(Error::Null)?;
        Ok(at.coordinates())
    }
    fn dialogue(&mut self, text: &str) -> Result<()> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .content_send_dialogue(&p, text)
            .map_err(binding)
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `player.inventory.remove(item)`.
        let node = Node::Player(self.farm.p.0.clone());
        let item = Shared::new(NativeItem::new(
            id,
            amount,
            1000,
            &self.farm.live.inner.items,
        ));
        Ctx(self.farm.live)
            .with_container(&node, Held::Inventory, |c, defs, ctx| {
                c.remove(Some(&item), None, true, defs, ctx)
            })
            .map_err(binding)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = Node::Player(self.farm.p.0.clone());
        Everyday(Ctx(self.farm.live))
            .add_to_inventory(&node, id, amount)
            .map_err(binding)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.api(|h, p| api::items::in_inventory(h, p, id, amount))
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        self.api(|h, p| api::services::get_dyn_level(h, p, skill))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self
            .farm
            .live
            .inner
            .items
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into()))
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.farm.live.walk.animations))
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.api(|h, p| api::visuals::animate(h, p, &api::Value::Int(id), false))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.api(|h, p| api::state::lock(h, p, ticks))
    }
    fn unlock(&mut self) -> Result<()> {
        // `entity.unlock()`: the movement and interaction locks.
        let p = self.farm.p.clone();
        let state = &mut self.farm.live.inner.state;
        state.locks(&p.0).map_err(binding)?.unlock();
        Ok(())
    }
    fn stop_walk(&mut self) -> Result<()> {
        // `entity.walkingQueue.reset()`.
        let p = self.farm.p.clone();
        self.farm.live.walk_reset(&p).map_err(binding)
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.api(|h, p| api::services::reward_xp(h, p, skill, xp))
    }
    fn queue_script(&mut self, delay: i32, strength: Strength, script: Script) -> Result<()> {
        let function = Function::new(FunctionKind::Void, script.lambda(), Queued::Brewing(script));
        let p = self.farm.p.clone();
        self.farm
            .live
            .script_call(&p, ScriptCall::Queue(function, delay, strength, false))
            .map(|_| ())
            .map_err(binding)
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .script_call(&p, ScriptCall::Delay(ticks))
            .map_err(binding)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .script_call(&p, ScriptCall::Stop)
            .map_err(binding)
    }
    fn start_growth(&mut self, timer: &mut Brewing) -> Result<()> {
        // registerTimer: beforeRegister and onRegister run over the
        // timer's own copy, which the call's vats replace afterwards.
        let handle = growth_timer(timer.clone());
        let p = self.farm.p.clone();
        self.farm
            .live
            .with_timers(&p, |natives, manager| {
                manager.register(Some(&handle), &mut (), &mut Farmed { inner: natives })
            })
            .map_err(binding)?;
        *timer = take_any::<Brewing>(&handle, b::GROWTH_CLASS).map_err(binding)?;
        self.started = Some(handle);
        Ok(())
    }
    fn register_kelda(&mut self) -> Result<()> {
        let handle = kelda_timer();
        let p = self.farm.p.clone();
        self.farm
            .live
            .with_timers(&p, |natives, manager| {
                manager.register(Some(&handle), &mut (), &mut Farmed { inner: natives })
            })
            .map_err(binding)
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        match self.api(|h, p| api::state::get_attribute(h, p, key, api::Value::Bool(false)))? {
            api::Value::Bool(v) => Ok(v),
            _ => Err(Error::Cast),
        }
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        self.api(|h, p| api::state::set_attribute(h, p, key, &api::Value::Bool(true)))
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.api(|h, p| api::state::remove_attribute(h, p, key))
    }
    fn force_walk(&mut self, dest: Loc, kind: &str) -> Result<()> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .content_force_walk(&p, dest, kind)
            .map_err(binding)
    }
    fn face(&mut self, at: Loc) -> Result<()> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .content_face_location(&p, at)
            .map_err(binding)
    }
    fn force_move(&mut self, start: Loc, dest: Loc, sa: i32, da: i32, anim: i32) -> Result<()> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .content_force_move_plain(&p, start, dest, sa, da, anim)
            .map_err(binding)
    }
    fn send_graphics(&mut self, id: i32, at: Loc) -> Result<()> {
        self.farm
            .live
            .send_graphics_at([id, 0, 0], at)
            .map_err(Error::Binding)
    }
    fn scenery(&mut self, at: Loc) -> Result<Option<i32>> {
        Ok(self.object(at)?.map(|o| o.read().id))
    }
    fn replace_scenery(&mut self, id: i32, at: Loc, with: i32, ticks: i32) -> Result<()> {
        // The scenery the handler was given (the scene's object at its
        // location, which must still be that id).
        let object = self
            .object(at)?
            .filter(|o| o.read().id == id)
            .ok_or_else(|| Error::Binding(format!("replaceScenery: no scenery {id} at {at:?}")))?;
        crate::world::content::listener::ListenerHost::replace_scenery(
            self.farm.live,
            &object,
            with,
            ticks,
            None,
        )
        .map_err(binding)
    }
    fn replace_slot(&mut self, slot: i32, with: i32, old: i32) -> Result<()> {
        // ContentAPI replaceSlot(player, slot, Item(with), Item(old),
        // INVENTORY) on the canonical inventory; its dupe-alert branch (the
        // old item not at the slot: PlayerMonitor.log, then the equipment's
        // removal) is refused by name.
        let node = Node::Player(self.farm.p.0.clone());
        let items = self.farm.live.inner.items.clone();
        let item = Shared::new(NativeItem::new(with, 1, 1000, &items));
        let current = Shared::new(NativeItem::new(old, 1, 1000, &items));
        let replaced = Ctx(self.farm.live)
            .with_container(&node, Held::Inventory, |c, defs, ctx| {
                super::super::house_tablet::replace_slot_body(
                    c,
                    defs,
                    ctx,
                    &item,
                    Some(&current),
                    slot,
                )
            })
            .map_err(binding)?;
        if replaced.is_none() && with != 65535 {
            return Err(Error::Binding(
                "not ported in the live world: CalquatDecant's replaceSlot dupe-alert branch (PlayerMonitor.log)"
                    .into(),
            ));
        }
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // ContentAPI playAudio(player, id): delay 0, one loop, no location
        // (the synth sound).
        let p = self.farm.p.clone();
        self.farm
            .live
            .inner
            .queue_native(&p, rs09_protocol::game::updates::synth_sound(id, 1, 0));
        Ok(())
    }
}

impl Live {
    /// `BrewingListener.defineListeners` (`mush` false) or
    /// `AppleMushListener.defineListeners` (`mush` true).
    pub fn define_brewing_listeners(&mut self, mush: bool) -> std::result::Result<(), String> {
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let kind = listeners::Kind::Scenery.ordinal();
        let handlers = if mush {
            Handler::mush()
        } else {
            Handler::brewing()
        };
        for &h in handlers {
            let fail = |e: listeners::Error| format!("{}: {e:?}", h.class());
            let targets = h.targets();
            match (h.used(), h.option()) {
                (Some(used), _) => {
                    let function = Function::new(FunctionKind::UseWith, h.lambda(), Lambda(h));
                    if h.array() {
                        registry
                            .add_use_arrays(kind, &used, &targets, function)
                            .map_err(fail)?;
                    } else {
                        registry
                            .add_use_ids(kind, used[0], &targets, function)
                            .map_err(fail)?;
                    }
                }
                (None, Some(option)) => {
                    registry
                        .add_ids(
                            &casing,
                            &targets,
                            kind,
                            &[option.encode_utf16().collect()],
                            Function::new(FunctionKind::On, h.lambda(), Lambda(h)),
                        )
                        .map_err(fail)?;
                }
                (None, None) => unreachable!("a registration with neither"),
            }
        }
        Ok(())
    }

    /// `f` over `p`'s running BrewGrowth's vats (`None` when none runs)
    /// with the brewing host.
    fn with_brewing<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Option<Brewing>, &mut Brewer<'_>) -> Result<T>,
    ) -> Result<T> {
        let running = self
            .with_timers(p, |_, manager| {
                manager.get_where(|t| t.class_name == b::GROWTH_CLASS)
            })
            .map_err(binding)?;
        let mut slot = match &running {
            Some(t) => Some(take_any::<Brewing>(t, b::GROWTH_CLASS).map_err(binding)?),
            None => None,
        };
        let mut host = Brewer {
            farm: LiveFarm {
                live: self,
                p: p.clone(),
            },
            started: None,
        };
        let result = f(&mut slot, &mut host);
        let started = host.started.take();
        match (running.or(started), slot) {
            (Some(timer), Some(vats)) => put_any(&timer, vats),
            (Some(timer), None) => put_any(&timer, Brewing::default()),
            _ => {}
        }
        self.inner.drain(p);
        result
    }

    /// A BrewingListener or AppleMushListener lambda: `used` is the item of
    /// a use-with, `with` the scenery.
    pub fn brewing_handle(
        &mut self,
        handler: Handler,
        player: &Node,
        used: Option<&Node>,
        with: &Node,
    ) -> std::result::Result<bool, String> {
        let (Node::Player(player), Node::Scenery(scenery)) = (player, with) else {
            return Err(format!(
                "{}: a lambda of a node that is not scenery",
                handler.class()
            ));
        };
        let used = match used {
            Some(Node::Item(item)) => item.read().id(),
            Some(_) => {
                return Err(format!(
                    "{}: a used node that is not an item",
                    handler.class()
                ));
            }
            None => -1,
        };
        let (id, at) = {
            let s = scenery.read();
            (s.id, s.location.coordinates())
        };
        self.with_brewing(&P(player.clone()), |slot, h| {
            b::handle(h, slot, handler, used, id, at)
        })
        .map_err(|e| format!("{}: {e:?}", handler.class()))
    }

    /// CalquatDecant `combineKegs` (`pour` false) or `pourIntoGlass` (the
    /// first item the glass) for DecantListener (super::decant).
    pub fn calquat_decant(
        &mut self,
        p: &P,
        pour: bool,
        first: b::Held,
        second: b::Held,
    ) -> std::result::Result<bool, String> {
        let mut host = Brewer {
            farm: LiveFarm {
                live: self,
                p: p.clone(),
            },
            started: None,
        };
        let result = if pour {
            b::pour_into_glass(&mut host, first, second)
        } else {
            b::combine_kegs(&mut host, first, second)
        };
        self.inner.drain(p);
        result.map_err(|e| format!("{e:?}"))
    }

    /// A brewing script's run at `stage`.
    pub fn brewing_queued(&mut self, p: &P, script: Script, stage: i32) -> sc::Result<bool> {
        self.with_brewing(p, |slot, h| b::run_script(h, slot, script, stage))
            .map_err(|e| sc::Error::Binding(format!("{}: {e:?}", script.lambda())))
    }
}
