//! Gertrude's Cat's content outside its quest class and dialogues in the
//! live world (`world::gertrudes_cat`, corpus `fixtures/gertrudes-cat`):
//! GCItemOnCat's four `onUseWith` lambdas on Fluffs in the
//! InteractionListeners registry (with the kittens' pulse),
//! LumberYardCratePlugin on the crates' and the fence's scenery definitions
//! and on the lumber kittens' NPC definition, SeasonedSardinePlugin as a
//! UseWithHandler, DoogleLeafInteraction's `defineInteraction` on the doogle
//! bush, and FluffNPC's and LumberKittenNPC's overrides on the spawned NPCs.
//!
//! [`Cat`] answers the library's Host over this world. The quest stage is
//! the quest framework's (world::live::quests): `Quest.setStage` is the
//! repository's monotonic setStage, ContentAPI `setQuestStage` adds the
//! tab's synchronisation.
//!
//! Named deviations (docs/gertrudes-cat.md): Fluffs and the lumber kittens
//! are the start-up world's spawned NPCs (constructed as base NPCs);
//! `install_gertrudes_cat` gives each kitten its LumberKittenNPC fields and
//! `setWalks(false)` (its `init`), and the NPC renderer and tick ask
//! [`Live::gc_hidden`] and [`Live::gc_kitten_tick`]. The kittens' pulse
//! runs from [`Live::gertrudes_cat_pulses`] each tick, not on the world
//! pulser; a departed player's pulse runs on (the kitten walks home and is
//! cleared) but the `hidefluff` attribute of a player no longer in the world
//! is not set.
use super::{super::host::Live, Ctx, Node, P};
use crate::player::attributes::AttributeValue;
use crate::{
    definitions::{item::Shared, option_handler},
    world::{
        content_api as api, dialogue as d, doors,
        gertrudes_cat::{self as gc, Class, Error, Kitten, KittensPulse, Loc, Result},
        interaction_listeners::{Function, FunctionKind, Kind as LKind, Metadata},
        packet_handlers::{Container as Held, use_with::HandlerData},
    },
};
use std::collections::HashMap;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The UseWithHandler id of SeasonedSardinePlugin (items::milking
/// dispatches it).
pub const SARDINE_HANDLER: usize = 92;

/// LumberYardCratePlugin's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CratePlugin;
impl option_handler::NativeOptionHandler for CratePlugin {}

/// One of GCItemOnCat's `onUseWith` lambdas: the used item's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GcUse(pub i32);
impl crate::world::component_objects::NativeObject for GcUse {}

/// GCItemOnCat's lambda classes, in `defineListeners` order.
fn use_lambda(used: i32) -> &'static str {
    match used {
        gc::BUCKET_OF_MILK => "content.global.handlers.item.withnpc.GCItemOnCat$defineListeners$1",
        gc::DOOGLE_SARDINE => "content.global.handlers.item.withnpc.GCItemOnCat$defineListeners$2",
        gc::RAW_SARDINE => "content.global.handlers.item.withnpc.GCItemOnCat$defineListeners$3",
        _ => "content.global.handlers.item.withnpc.GCItemOnCat$defineListeners$4",
    }
}

/// This binding's state.
#[derive(Default)]
pub struct GcWorld {
    /// FluffNPC is registered (the class scan named it).
    pub fluff: bool,
    /// LumberKittenNPC is registered: each spawned kitten's fields.
    pub kitten_class: bool,
    pub kittens: HashMap<usize, Kitten>,
    /// The kittens' pulses: (the tick it runs, the pulse).
    pub pulses: Vec<(i32, KittensPulse<P, P>)>,
}

/// `world::gertrudes_cat`'s Host over the live world.
pub struct Cat<'a> {
    live: &'a mut Live,
}

impl Cat<'_> {
    fn node(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn present(&self, p: &P) -> bool {
        self.live.inner.players.contains_key(&p.node())
    }
    fn with_inventory<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let node = Self::node(p);
        let done = Ctx(self.live).with_container(&node, Held::Inventory, f);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    fn quest<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut dyn crate::world::quests::Host,
            crate::world::quests::Player,
            i32,
        ) -> crate::world::quests::Result<T>,
    ) -> Result<T> {
        let ordinal = super::super::quests::ordinal("GERTRUDES_CAT").map_err(fail)?;
        let done = self
            .live
            .inner
            .quest_call(p, |h, me| f(h, me, ordinal))
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    fn attribute(&mut self, p: &P, key: &str) -> Option<AttributeValue> {
        let attributes = self.live.inner.canonical(p).player.attributes();
        attributes.get(key)
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: AttributeValue) {
        self.live
            .inner
            .canonical(p)
            .player
            .attributes()
            .set_value(key, Some(value));
    }
}

fn location(l: Loc) -> doors::Location {
    doors::Location::new(l[0], l[1], l[2])
}

impl gc::Host for Cat<'_> {
    type P = P;
    type N = P;
    type O = doors::Handle;

    fn on_use_with_npc(&mut self, used: i32, with: i32) -> Result<()> {
        let registry = self.live.item_actions.listeners.clone();
        let function = Function::new(FunctionKind::UseWith, use_lambda(used), GcUse(used));
        registry
            .add_use_ids(LKind::Npc.ordinal(), used, &[with], function)
            .map_err(fail)
    }
    fn npc_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.live.put_content_npc_handler(id, key, gc::CRATE_CLASS);
        Ok(())
    }
    fn scenery_handler(&mut self, id: i32, key: &str) -> Result<()> {
        let handler = option_handler::Handler::new(gc::CRATE_CLASS, CratePlugin);
        let definition = self.live.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn abstract_npc(&mut self, class: Class, _: &[i32]) -> Result<()> {
        // The spawned NPCs of the ids answer the class's overrides
        // (install_gertrudes_cat, Live::gc_hidden).
        let world = &mut self.live.content.gertrudes_cat.world;
        match class {
            Class::Fluff => world.fluff = true,
            _ => world.kitten_class = true,
        }
        Ok(())
    }
    fn use_handler(&mut self, id: i32, kind: i32, allowed: &[i32]) -> Result<()> {
        let handler = Shared::new(HandlerData {
            name: Class::Sardine.simple_name().into(),
            allowed_nodes: Some(allowed.to_vec()),
            dynamic: false,
            handler: SARDINE_HANDLER,
        });
        self.live
            .item_actions
            .use_handlers
            .add_handler(id, kind, &handler);
        Ok(())
    }
    fn define_interaction(&mut self, _: i32, ids: &[i32], option: &str) -> Result<()> {
        let registry = self.live.item_actions.listeners.clone();
        let options = vec![option.encode_utf16().collect::<Vec<u16>>()];
        registry.add_metadata(
            &super::super::global::RootCasing,
            ids,
            LKind::Scenery,
            &options,
            Shared::new(Metadata {
                function: super::super::scripts::Interaction::Doogle.function(),
                distance: 1,
                persist: false,
            }),
        );
        Ok(())
    }

    fn location(&mut self, p: &P) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn quest_stage(&mut self, p: &P) -> Result<i32> {
        self.quest(p, |h, me, quest| {
            crate::world::quests::api::get_quest_stage(h, me, quest)
        })
    }
    fn set_quest_stage(&mut self, p: &P, stage: i32) -> Result<()> {
        // Quest.setStage: the repository's monotonic setStage (no tab sync).
        self.quest(p, |h, me, quest| {
            let object = crate::world::quests::repository::get_quest(h, quest)
                .ok_or(crate::world::quests::Error::Null)?;
            crate::world::quests::repository::set_stage(h, me, object.definition(), stage)
        })
    }
    fn api_quest_stage(&mut self, p: &P) -> Result<i32> {
        self.quest_stage(p)
    }
    fn api_set_quest_stage(&mut self, p: &P, stage: i32) -> Result<()> {
        self.quest(p, |h, me, quest| {
            crate::world::quests::api::set_quest_stage(h, me, quest, stage)
        })
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn contains_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        let player = &self.live.inner.canonical(p).player;
        player.inventory().contains_item(Some(&item)).map_err(fail)
    }
    fn bank_contains_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        let player = &self.live.inner.canonical(p).player;
        player
            .bank()
            .container()
            .contains_item(Some(&item))
            .map_err(fail)
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        self.with_inventory(p, |c, _, _| Ok(c.free_slots()))
    }
    fn dispatch_message(&mut self, p: &P, text: &str) -> Result<()> {
        let sent = self.live.inner.message(p, text).map_err(fail);
        self.live.inner.drain(p);
        sent
    }
    fn api_send_message(&mut self, p: &P, text: &str) -> Result<()> {
        // ContentAPI sendMessage: `player.sendMessages(*splitLines(message, 86))`.
        let lines = api::ui::split_lines(text, 86).map_err(fail)?;
        for line in &lines {
            self.live.inner.message(p, line).map_err(fail)?;
        }
        self.live.inner.drain(p);
        Ok(())
    }
    fn send_dialogue(&mut self, p: &P, text: &str) -> Result<()> {
        let interpreter: d::Interpreter<Live> = self.live.interpreter_of(p);
        let lines = crate::world::content::java_plugin::lines(&[text]);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn attribute_bool(&mut self, p: &P, key: &str) -> Result<bool> {
        match self.attribute(p, key) {
            None => Ok(false),
            Some(AttributeValue::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn attribute_long(&mut self, p: &P, key: &str) -> Result<i64> {
        match self.attribute(p, key) {
            None => Ok(0),
            Some(AttributeValue::Long(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute_bool(&mut self, p: &P, key: &str, value: bool) -> Result<()> {
        self.set_attribute(p, key, AttributeValue::Bool(value));
        Ok(())
    }
    fn set_attribute_long(&mut self, p: &P, key: &str, value: i64) -> Result<()> {
        // The kittens' pulse of a player who left: nothing to set.
        if !self.present(p) {
            return Ok(());
        }
        self.set_attribute(p, key, AttributeValue::Long(value));
        Ok(())
    }
    fn api_animate(&mut self, p: &P, id: i32) -> Result<()> {
        let live = &mut *self.live;
        let node = live.content_api_player(&p.0).map_err(fail)?;
        let done = live
            .with_content_api(|h| api::visuals::animate(h, &node, &api::Value::Int(id), false))
            .map_err(fail);
        live.inner.drain(p);
        done
    }
    fn force_movement(&mut self, p: &P, start: Loc, destination: Loc, id: i32) -> Result<()> {
        self.live
            .force_movement_animation(p, start, destination, id)
            .map_err(fail)
    }

    fn random_next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| Error::Binding("Random.nextInt: bound must be positive".into()))
    }
    fn millis(&mut self) -> Result<i64> {
        Ok((self.live.inner.clock)())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn submit(&mut self, pulse: KittensPulse<P, P>) -> Result<()> {
        // `GameWorld.getPulser().submit(object : Pulse(1))`: its first run
        // is the next tick.
        let at = self.live.inner.ticks + 1;
        self.live
            .content
            .gertrudes_cat
            .world
            .pulses
            .push((at, pulse));
        Ok(())
    }

    fn npc_create(&mut self, id: i32, at: Loc) -> Result<P> {
        // NPC.create(id, location): the registered class or a base NPC,
        // facing south.
        self.live
            .npc_construct(
                id,
                Some(location(at)),
                Some(rs09_game_core::direction::Direction::South),
            )
            .map(P)
            .map_err(fail)
    }
    fn npc_init(&mut self, n: &P) -> Result<()> {
        Live::npc_init(self.live, n.node()).map_err(fail)
    }
    fn npc_clear(&mut self, n: &P) -> Result<()> {
        Live::npc_clear(self.live, &n.0).map_err(fail)
    }
    fn npc_face(&mut self, n: &P, other: &P) -> Result<()> {
        self.live.entity_face(n, Some(other)).map_err(fail)
    }
    fn npc_chat(&mut self, n: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(n.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn npc_walk(&mut self, n: &P, destination: Loc) -> Result<()> {
        // Pathfinder.find(npc, destination).walk(npc): SMART, near.
        let node = n.node();
        self.live
            .with_walk(|world| {
                let path = world.find_path(
                    node,
                    location(destination),
                    crate::world::movement::SMART,
                    true,
                )?;
                world.walk_path(node, path)
            })
            .map_err(fail)
    }
    fn npc_set_walks(&mut self, n: &P, walks: bool) -> Result<()> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .ok_or(Error::Null)?;
        row.brain.fields.write().walks = walks;
        Ok(())
    }
}

impl Live {
    /// The classes' registrations as the class scan names them: the
    /// scanned LumberYardCratePlugin, FluffNPC, LumberKittenNPC and
    /// SeasonedSardinePlugin; GCItemOnCat and DoogleLeafInteraction when
    /// scan.contentInterfaces names them. Each spawned kitten then gets
    /// LumberKittenNPC's fields and its `init` (`setWalks(false)`).
    pub fn install_gertrudes_cat(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        let err = |class: Class, e: Error| format!("{}: {e:?}", class.class());
        for class in Class::ALL {
            let named = match class {
                Class::ItemOnCat | Class::Doogle => interfaces.contains(&class.class()),
                _ => initializable.contains(&class.class()),
            };
            if named {
                gc::define(&mut Cat { live: self }, class).map_err(|e| err(class, e))?;
            }
        }
        if self.content.gertrudes_cat.world.kitten_class {
            let kittens: Vec<P> = self
                .inner
                .npcs
                .rows
                .iter()
                .filter(|(_, row)| row.id == gc::LUMBER_KITTEN)
                .filter_map(|(node, _)| self.inner.state.retain_node(*node).ok().map(P))
                .collect();
            for n in kittens {
                let mut kitten = Kitten::default();
                kitten
                    .init(&mut Cat { live: self }, &n)
                    .map_err(|e| err(Class::Kitten, e))?;
                self.content
                    .gertrudes_cat
                    .world
                    .kittens
                    .insert(n.node(), kitten);
            }
        }
        Ok(())
    }

    /// LumberYardCratePlugin's scenery `handle(player, node, option)`.
    pub fn gc_scenery(&mut self, p: &P, object: &doors::Handle, option: &str) -> Result<bool> {
        let at = {
            let o = object.read();
            o.location.coordinates()
        };
        let node = gc::Node::Scenery(object.clone());
        let result = gc::crate_option(&mut Cat { live: self }, p, &node, Some(at), option);
        self.inner.drain(p);
        result
    }

    /// LumberYardCratePlugin's NPC `handle(player, node, option)` (a
    /// lumber kitten's "search").
    pub fn gc_npc_option(&mut self, p: &P, npc: &P, option: &str) -> Result<bool> {
        let at = self
            .inner
            .state
            .node_location(npc.node())
            .map_err(fail)?
            .map(|l| l.coordinates());
        let node = gc::Node::Npc(npc.clone());
        let result = gc::crate_option(&mut Cat { live: self }, p, &node, at, option);
        self.inner.drain(p);
        result
    }

    /// One of GCItemOnCat's lambdas: `used` on Fluffs.
    pub fn gc_item_on_cat(&mut self, p: &P, used: i32, cat: &P) -> Result<bool> {
        let result = gc::item_on_cat(&mut Cat { live: self }, p, used, cat);
        self.inner.drain(p);
        result
    }

    /// SeasonedSardinePlugin's `handle(event)`.
    pub fn gc_sardine(&mut self, p: &P, used: (i32, i32), with: (i32, i32)) -> Result<bool> {
        let result = gc::sardine(&mut Cat { live: self }, p, used, with);
        self.inner.drain(p);
        result
    }

    /// DoogleLeafInteraction's `handleDoogle(player, node, state)`.
    pub fn gc_doogle(&mut self, p: &P) -> Result<bool> {
        let result = gc::doogle(&mut Cat { live: self }, p);
        self.inner.drain(p);
        result
    }

    /// FluffNPC's or LumberKittenNPC's `isHidden(player)` of an NPC: `None`
    /// when the NPC is neither (or its class is not registered).
    pub fn gc_hidden(&mut self, viewer: &P, npc: usize) -> Option<Result<bool>> {
        let world = &self.content.gertrudes_cat.world;
        if !world.fluff && !world.kitten_class {
            return None;
        }
        if let Some(kitten) = world.kittens.get(&npc).copied() {
            return Some(kitten.hidden(&mut Cat { live: self }, viewer));
        }
        if !world.fluff || self.inner.npcs.rows.get(&npc)?.id != gc::FLUFFS {
            return None;
        }
        Some(gc::fluff_hidden(&mut Cat { live: self }, viewer))
    }

    /// LumberKittenNPC.tick's own part of a kitten (then NPC's tick):
    /// `None` when the NPC is not one.
    pub fn gc_kitten_tick(&mut self, npc: &P) -> Option<Result<()>> {
        let mut kitten = *self.content.gertrudes_cat.world.kittens.get(&npc.node())?;
        let result = kitten.tick(&mut Cat { live: self }, npc);
        self.content
            .gertrudes_cat
            .world
            .kittens
            .insert(npc.node(), kitten);
        Some(result)
    }

    /// Runs the kittens' pulses due this tick.
    pub fn gc_kitten_pulses(&mut self) {
        let now = self.inner.ticks;
        let pulses = std::mem::take(&mut self.content.gertrudes_cat.world.pulses);
        for (at, mut pulse) in pulses {
            if at > now {
                self.content.gertrudes_cat.world.pulses.push((at, pulse));
                continue;
            }
            let player = pulse.player.clone();
            let result = pulse.pulse(&mut Cat { live: self });
            if self.inner.players.contains_key(&player.node()) {
                self.inner.drain(&player);
            }
            match result {
                Ok(true) => {}
                Ok(false) => self
                    .content
                    .gertrudes_cat
                    .world
                    .pulses
                    .push((now + 1, pulse)),
                // Pulse.update catches the exception and stops the pulse.
                Err(e) => self
                    .inner
                    .log_line(format!("GCItemOnCat's pulse failed: {e:?}")),
            }
        }
    }
}
