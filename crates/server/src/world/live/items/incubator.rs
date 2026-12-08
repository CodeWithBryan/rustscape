//! The incubator in the live world (`world::summoning::incubator`,
//! docs/summoning.md "The incubator"): IncubatorHandler's "inspect" and
//! "take-egg" on the three incubators and its egg-on-incubator handler,
//! and the services of IncubatorTimer, which runs beside the engine timers
//! through [`super::super::farming::Farmed`] (registered, run every 500
//! ticks after 50, saved and parsed with the save file's timers).
//!
//! The handlers take the player's running IncubatorTimer's eggs out of the
//! timer for the call; a timer the call starts (`registerEgg` without one)
//! is registered on the player's manager in place (its `onRegister` sets
//! the varbits then, as the original's), and the eggs go back into it after
//! the call.
use super::{
    super::{
        farming::{Farmed, LiveFarm, SavingFarm, incubator_timer, put_any, take_any},
        host::Live,
    },
    Ctx, Node, P,
    everyday::Everyday,
};
use crate::{
    definitions::item::Shared,
    inventory::item::Item as NativeItem,
    player::variables,
    timers::Handle,
    world::{
        component_objects::NativeObject,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::Container as Held,
        summoning::incubator::{self as inc, Error, Incubator, Result},
    },
};

/// The "inspect" lambda (`::handleInspectOption`).
pub struct Inspect;
impl NativeObject for Inspect {}
/// The "take-egg" lambda (`::handleTakeOption`).
pub struct TakeEgg;
impl NativeObject for TakeEgg {}
/// The egg-on-incubator lambda (`::handleEggOnIncubator`).
pub struct EggOnIncubator;
impl NativeObject for EggOnIncubator {}

const INSPECT_LAMBDA: &str =
    "content.global.skill.summoning.pet.IncubatorHandler$defineListeners$1";
const TAKE_LAMBDA: &str = "content.global.skill.summoning.pet.IncubatorHandler$defineListeners$2";
const USE_LAMBDA: &str = "content.global.skill.summoning.pet.IncubatorHandler$defineListeners$3";

fn binding(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl inc::Host for LiveFarm<'_> {
    fn now(&mut self) -> Result<i64> {
        Ok((self.live.inner.clock)())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(binding)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.live
            .inner
            .variables(&self.p, |ctx, owner| {
                variables::set_varbit(ctx, Some(owner), id, value, save)
            })
            .map_err(binding)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        Ok(self.live.inner.items.for_id(id).read().name.clone())
    }
}

/// While a save file is written or parsed: only `onRegister`'s varbits are
/// reached (the varbit's varp is in the file, so it is saved already).
impl inc::Host for SavingFarm<'_, '_> {
    fn now(&mut self) -> Result<i64> {
        crate::world::farming::Host::now(self).map_err(binding)
    }
    fn send_message(&mut self, _: &str) -> Result<()> {
        Err(Error::Binding(
            "IncubatorTimer: sendMessage while a save file is read".into(),
        ))
    }
    fn set_varbit(&mut self, id: i32, value: i32, _save: bool) -> Result<()> {
        crate::world::farming::Host::set_varbit(self, id, value).map_err(binding)
    }
    fn item_name(&mut self, _: i32) -> Result<Option<String>> {
        Err(Error::Binding(
            "IncubatorTimer: an item name while a save file is read".into(),
        ))
    }
}

/// The handlers' host: the live farming host (the timer's services) and
/// the player's inventory and location.
struct Handlers<'a> {
    farm: LiveFarm<'a>,
    /// A timer `registerEgg` started during the call.
    started: Option<Handle>,
}

impl inc::Host for Handlers<'_> {
    fn now(&mut self) -> Result<i64> {
        self.farm.now()
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.farm.send_message(text)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        inc::Host::set_varbit(&mut self.farm, id, value, save)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        self.farm.item_name(id)
    }
}

impl inc::Listener for Handlers<'_> {
    fn region(&mut self) -> Result<i32> {
        let at = self
            .farm
            .live
            .inner
            .state
            .node_location(self.farm.p.node())
            .map_err(binding)?
            .ok_or(Error::Null)?;
        Ok(super::super::walk::region_id(&at))
    }
    fn free_slots(&mut self) -> Result<i32> {
        let node = Node::Player(self.farm.p.0.clone());
        let inventory = Ctx(self.farm.live)
            .container(&node, Held::Inventory)
            .map_err(binding)?;
        Ok(inventory.free_slots())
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
    fn add_item(&mut self, id: i32) -> Result<bool> {
        let node = Node::Player(self.farm.p.0.clone());
        Everyday(Ctx(self.farm.live))
            .add_to_inventory(&node, id, 1)
            .map_err(binding)
    }
    fn register_timer(&mut self, timer: &Incubator) -> Result<()> {
        let handle = incubator_timer(timer.clone());
        let p = self.farm.p.clone();
        self.farm
            .live
            .with_timers(&p, |natives, manager| {
                manager.register(Some(&handle), &mut (), &mut Farmed { inner: natives })
            })
            .map_err(binding)?;
        self.started = Some(handle);
        Ok(())
    }
}

impl Live {
    /// `IncubatorHandler.defineListeners`.
    pub fn define_incubator_listeners(&mut self) -> std::result::Result<(), String> {
        let casing = super::super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let fail = |e: listeners::Error| format!("{}: {e:?}", inc::HANDLER_CLASS);
        for id in inc::INCUBATORS {
            registry
                .add(
                    &casing,
                    id,
                    listeners::Kind::Scenery.ordinal(),
                    &["inspect".encode_utf16().collect()],
                    Function::new(FunctionKind::On, INSPECT_LAMBDA, Inspect),
                )
                .map_err(fail)?;
        }
        for id in inc::INCUBATORS {
            registry
                .add(
                    &casing,
                    id,
                    listeners::Kind::Scenery.ordinal(),
                    &["take-egg".encode_utf16().collect()],
                    Function::new(FunctionKind::On, TAKE_LAMBDA, TakeEgg),
                )
                .map_err(fail)?;
        }
        registry
            .add_use_arrays(
                listeners::Kind::Scenery.ordinal(),
                &inc::Egg::ids(),
                &inc::INCUBATORS,
                Function::new(FunctionKind::UseWith, USE_LAMBDA, EggOnIncubator),
            )
            .map_err(fail)
    }

    /// `f` over `p`'s running IncubatorTimer's eggs (`None` when none
    /// runs) with the handlers' host.
    fn with_incubator<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Option<Incubator>, &mut Handlers<'_>) -> Result<T>,
    ) -> std::result::Result<T, String> {
        let running = self
            .with_timers(p, |_, manager| {
                manager.get_where(|t| t.class_name == inc::TIMER_CLASS)
            })
            .map_err(|e| format!("IncubatorTimer: {e:?}"))?;
        let mut slot = match &running {
            Some(t) => Some(
                take_any::<Incubator>(t, inc::TIMER_CLASS)
                    .map_err(|e| format!("IncubatorTimer: {e:?}"))?,
            ),
            None => None,
        };
        let mut host = Handlers {
            farm: LiveFarm {
                live: self,
                p: p.clone(),
            },
            started: None,
        };
        let result = f(&mut slot, &mut host);
        if let (Some(timer), Some(eggs)) = (running.or(host.started), slot) {
            put_any(&timer, eggs);
        }
        result.map_err(|e| format!("{}: {e:?}", inc::HANDLER_CLASS))
    }

    /// The "inspect" and "take-egg" lambdas.
    pub fn incubator_option(
        &mut self,
        take: bool,
        player: &Node,
    ) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("an incubator option of a node that is not a player".into());
        };
        self.with_incubator(&P(player.clone()), |slot, h| {
            if take {
                inc::take_egg(h, slot)
            } else {
                inc::inspect(h, slot)
            }
        })
    }

    /// The egg-on-incubator lambda.
    pub fn incubator_use(
        &mut self,
        player: &Node,
        used: &Node,
    ) -> std::result::Result<bool, String> {
        let (Node::Player(player), Node::Item(item)) = (player, used) else {
            return Err("an egg on an incubator that is not an item of a player".into());
        };
        let (id, amount) = {
            let item = item.read();
            (item.id(), item.amount())
        };
        self.with_incubator(&P(player.clone()), |slot, h| {
            inc::egg_on_incubator(h, slot, id, amount)
        })
    }
}
