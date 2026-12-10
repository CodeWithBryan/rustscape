//! The Slayer Tower doors and the slayer dungeon entrances in the live world
//! (`world::slayer_entrances`, corpus `fixtures/slayer-entrances`):
//! SlayerTowerPlugin's and SlayerPlugin's scenery handlers, put on their
//! definitions' keys at boot when the class scan names the class, and
//! SlayerPlugin's eight Bryne dig actions in DigSpadeHandler's registry
//! (super::everyday's `NoCallback::BryneDig`).
//!
//! `Entrance` is the library's `Host` over the live world: ContentAPI
//! `handleAutowalkDoor` over the door binding (super::doors),
//! `RegionManager.getObject` and `SceneryBuilder.replace` over the cache
//! scene, `player.teleport` (the teleport location), `sendMessages` and
//! `hasRequirement` (world::live::quests). `getDestination` is run in the
//! walk host (live/walk.rs). The binding has no JVM corpus of its own.
use super::{super::host::Live, P, doors::Opener};
use crate::{
    definitions::option_handler,
    world::{
        doors,
        scenery::{self as builder, ReplaceMode},
        slayer_entrances::{self as se, Class, Error, Host, Node, Result},
    },
};

/// A class's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct SlayerEntrancePlugin(pub Class);
impl option_handler::NativeOptionHandler for SlayerEntrancePlugin {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The scenery of the option as the library sees it.
pub fn node_of(object: &doors::Handle) -> Node {
    let o = object.read();
    Node {
        id: o.id,
        location: o.location.coordinates(),
    }
}

/// `world::slayer_entrances`'s host over the live world, for one player
/// (and the scenery of the option, when there is one).
struct Entrance<'a> {
    live: &'a mut Live,
    p: P,
    door: Option<doors::Handle>,
}

impl Entrance<'_> {
    fn object(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<doors::Handle>> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)
    }
}

impl Host for Entrance<'_> {
    fn autowalk(&mut self, _: &Node) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let door = self.door.clone().ok_or(Error::Null)?;
        let player = self.p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &door).map_err(fail)?;
        doors::autowalk(&mut opener, player, &door, end)
            .map(|_| ())
            .map_err(fail)
    }
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        Ok(self.object(at)?.map(|o| o.read().id))
    }
    fn replace(&mut self, _: i32, at: [i32; 3], to: i32) -> Result<()> {
        // SceneryBuilder.replace(object, object.transform(id)):
        // replace(remove, construct, true, false).
        let remove = self.object(at)?.ok_or(Error::Null)?;
        let (location, shape, rotation) = {
            let o = remove.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            to,
            location,
            shape,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&remove),
            Some(&construct),
            ReplaceMode::default(),
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        // Entity.teleport(location): `properties.teleportLocation = location`.
        let actor = self.live.inner.state.actor(self.p.node()).map_err(fail)?;
        actor.queue.state.write().entity.teleport_location = Some(doors::Location::new(x, y, z));
        Ok(())
    }
    fn messages(&mut self, lines: &[&str]) -> Result<()> {
        for line in lines {
            self.live.inner.message(&self.p, line).map_err(fail)?;
        }
        Ok(())
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        let ordinal = crate::world::live::quests::ordinal(quest).map_err(fail)?;
        let p = self.p.clone();
        self.live
            .inner
            .quest_call(&p, |h, me| {
                crate::world::quests::api::has_requirement(h, me, ordinal, true)
            })
            .map_err(fail)
    }
}

impl Live {
    /// Each class's `newInstance(null)`, if the class scan names it: the
    /// scenery handler lines, then SlayerPlugin's DigSpadeHandler
    /// registrations.
    pub fn install_slayer_entrances(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for class in Class::ALL {
            if !scanned.contains(&class.scanned()) {
                continue;
            }
            let plugin = option_handler::Handler::new(class.class(), SlayerEntrancePlugin(class));
            for (id, key) in class.keys() {
                let definition = self.walk.scene.definitions.for_id(*id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    (*key).to_owned(),
                    crate::definitions::property::Property::OptionHandler(plugin.clone()),
                );
            }
            if class == Class::Slayer {
                for at in se::BRYNE_DIGS {
                    let mut host = super::everyday::Everyday(super::Ctx(self));
                    crate::world::global_items2::dig::register(
                        &mut host,
                        at,
                        super::everyday::NoCallback::BryneDig,
                    )
                    .map_err(|e| format!("{}: {e:?}", class.class()))?;
                }
            }
        }
        Ok(())
    }

    /// The class's `handle(player, node, option)`.
    pub fn slayer_entrance_handle(
        &mut self,
        player: &P,
        class: Class,
        object: &doors::Handle,
    ) -> Result<bool> {
        let node = node_of(object);
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: Some(object.clone()),
        };
        let handled = se::handle(&mut host, class, &node);
        self.inner.drain(player);
        handled
    }

    /// A Bryne dig action's `run(player)`.
    pub fn slayer_bryne_dig(&mut self, player: &P) -> Result<()> {
        let mut host = Entrance {
            live: self,
            p: player.clone(),
            door: None,
        };
        let dug = se::bryne_dig(&mut host);
        self.inner.drain(player);
        dug
    }
}
