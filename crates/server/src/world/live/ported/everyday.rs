//! The live world's answers to the everyday `content::Services` members
//! (world/content/everyday.rs): each goes through the ported library that
//! owns it, never a reimplementation and never a fabricated success.
//!
//! - containers: the canonical player's inventory, banks and equipment
//!   (`inventory::container`), through their InventoryListeners, as an add
//!   or remove in the original sends its container update;
//! - items: the item definitions, and the ground item manager for a drop;
//! - chat, animations, graphics: the NPC's update masks (ForceChat) and the
//!   player's or NPC's `Animator`; a player's ForceChat is refused (the
//!   prepared player masks carry no force-chat payload yet);
//! - varps and varbits: `player::variables`; attributes: the canonical
//!   player's GameAttributes (with `"/save:"`);
//! - interfaces: the interface manager with the world's interface context;
//!   messages: PacketDispatch.sendMessage; experience: `Skills.addExperience`.
use super::super::{P, combat::masks::Animations, host::Live};
use crate::{
    definitions::property::Property,
    inventory::{container::Container as Held, item::Handle as ItemHandle},
    player::attributes::AttributeValue,
    world::{
        animation::{Animation, Graphics, Priority as AnimPriority},
        content::{self, Actor, Anim, Attr, Container, Gfx, everyday::Priority},
        dialogue::{self as d, NodeHandle},
        interfaces,
    },
};

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

fn animation(anim: Anim) -> Animation {
    let priority = match anim.priority {
        Priority::Low => AnimPriority::Low,
        Priority::Mid => AnimPriority::Mid,
        Priority::High => AnimPriority::High,
        Priority::VeryHigh => AnimPriority::VeryHigh,
    };
    Animation::with(anim.id, anim.delay, Some(priority))
}

fn graphics(gfx: Gfx) -> Graphics {
    Graphics::new(gfx.id, gfx.height, gfx.delay)
}

/// A player's or an NPC's node, checked against the world.
enum Who {
    Player(P),
    Npc(P),
}

impl Live {
    /// The player of a content call (`Cast` for a node that is not a player
    /// of this world).
    pub(super) fn content_player(&self, player: &NodeHandle) -> d::Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(d::Error::Cast)
        }
    }

    fn content_actor(&self, entity: Actor<'_, P>) -> d::Result<Who> {
        match entity {
            Actor::Player(player) => self.content_player(player).map(Who::Player),
            Actor::Npc(npc) if self.inner.is_npc_node(npc.node()) => Ok(Who::Npc(npc.clone())),
            Actor::Npc(_) => Err(d::Error::Cast),
        }
    }

    /// Runs `f` on one of a player's containers, through the canonical
    /// player's inventory services (its listeners send the update), then
    /// sends what the change queued.
    pub(super) fn content_container<T>(
        &mut self,
        player: &NodeHandle,
        container: Container,
        f: impl FnOnce(
            &mut Held,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> d::Result<T> {
        let p = self.content_player(player)?;
        let canonical = self.inner.canonical(&p).player.clone();
        let mut target = match container {
            Container::Inventory => canonical.inventory(),
            Container::Equipment => canonical.equipment(),
            Container::Bank => canonical.bank().container(),
            Container::BankPrimary => canonical.bank_primary().container(),
            Container::BankSecondary => canonical.bank_secondary().container(),
        };
        let inner = &mut self.inner;
        let result = canonical.apply(
            &mut inner.state,
            &mut inner.frames,
            super::super::now_millis,
            |_, defs, ctx| f(&mut target, defs, ctx),
        );
        inner.drain(&p);
        result.map_err(bind)
    }

    pub(super) fn content_bank_first_amount(
        &mut self,
        player: &NodeHandle,
        bank: Container,
        id: i32,
    ) -> d::Result<i32> {
        self.content_container(player, bank, |c, _, _| {
            // getAmountInBank: `toArray().forEach { if (it?.id == id) return it.amount }`.
            let items = c.items();
            let found = items
                .read()
                .iter()
                .flatten()
                .find(|item| item.read().id() == id)
                .map(|item| item.read().amount());
            Ok(found.unwrap_or(0))
        })
    }

    pub(super) fn content_item_stackable(&mut self, item: &ItemHandle) -> d::Result<bool> {
        let id = item.read().id();
        Ok(self.inner.items.for_id(id).read().is_stackable())
    }

    pub(super) fn content_equip_slot(&mut self, id: i32) -> d::Result<i32> {
        // getConfiguration(EQUIP_SLOT, -1): the definition's handler map.
        let definition = self.inner.items.for_id(id);
        let definition = definition.read();
        match definition.handlers.get("equipment_slot") {
            Some(Property::Int(slot)) => Ok(*slot),
            None => Ok(-1),
            Some(_) => Err(d::Error::Cast),
        }
    }

    pub(super) fn content_drop(&mut self, item: &ItemHandle, player: &NodeHandle) -> d::Result<()> {
        // GroundItemManager.create(item, player): at the player's location.
        let p = self.content_player(player)?;
        let at = self.inner.state.node_location(p.node()).map_err(bind)?;
        let manager = self.walk.ground.manager.clone();
        crate::world::ground_manager::create_at(
            self,
            &manager,
            Some(item.clone()),
            at,
            Some(player.clone()),
        )
        .map(|_| ())
        .map_err(bind)
    }

    pub(super) fn content_send_chat(
        &mut self,
        entity: Actor<'_, P>,
        text: &[u16],
    ) -> d::Result<bool> {
        match self.content_actor(entity)? {
            Who::Npc(npc) => self
                .npc_chat(npc.node(), String::from_utf16_lossy(text))
                .map_err(bind),
            Who::Player(_) => Err(content::refused(
                "Player.sendChat (the prepared player masks carry no ForceChat text)",
            )),
        }
    }

    pub(super) fn content_visualize(
        &mut self,
        entity: Actor<'_, P>,
        anim: Option<Anim>,
        gfx: Option<Gfx>,
    ) -> d::Result<bool> {
        let (anim, gfx) = (anim.map(animation), gfx.map(graphics));
        match self.content_actor(entity)? {
            Who::Npc(npc) => self.npc_animate(npc.node(), anim, gfx).map_err(bind),
            Who::Player(p) => {
                let animator = self.inner.canonical(&p).animator.clone();
                animator
                    .animate(&mut self.walk.animations, anim, gfx)
                    .map_err(bind)
            }
        }
    }

    pub(super) fn content_force_animation(
        &mut self,
        entity: Actor<'_, P>,
        anim: Anim,
    ) -> d::Result<()> {
        let anim = Some(animation(anim));
        match self.content_actor(entity)? {
            Who::Npc(npc) => {
                let animator = self.npc_animator(npc.node());
                animator
                    .force_animation(
                        &mut Animations {
                            world: &mut self.walk.animations,
                        },
                        anim,
                    )
                    .map_err(bind)
            }
            Who::Player(p) => {
                let animator = self.inner.canonical(&p).animator.clone();
                animator
                    .force_animation(&mut self.walk.animations, anim)
                    .map_err(bind)
            }
        }
    }

    pub(super) fn content_attribute(
        &mut self,
        player: &NodeHandle,
        key: &str,
    ) -> d::Result<Option<Attr>> {
        let p = self.content_player(player)?;
        let value = self.inner.canonical(&p).player.attributes().get(key);
        Ok(match value {
            None => None,
            Some(AttributeValue::Int(v)) => Some(Attr::Int(v)),
            Some(AttributeValue::Long(v)) => Some(Attr::Long(v)),
            Some(AttributeValue::Bool(v)) => Some(Attr::Bool(v)),
            Some(AttributeValue::Text(v)) => Some(Attr::Text(v.encode_utf16().collect())),
            Some(_) => return Err(d::Error::Cast),
        })
    }

    pub(super) fn content_put_attribute(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: Option<Attr>,
    ) -> d::Result<()> {
        let p = self.content_player(player)?;
        let attributes = self.inner.canonical(&p).player.attributes();
        match value {
            Some(value) => attributes.set_value(
                key,
                Some(match value {
                    Attr::Int(v) => AttributeValue::Int(v),
                    Attr::Long(v) => AttributeValue::Long(v),
                    Attr::Bool(v) => AttributeValue::Bool(v),
                    Attr::Text(v) => AttributeValue::Text(String::from_utf16_lossy(&v)),
                }),
            ),
            None => attributes.remove(key),
        }
        Ok(())
    }

    pub(super) fn content_open_interface(&mut self, player: &NodeHandle, id: i32) -> d::Result<()> {
        // interfaceManager.open(Component(id)), with the world's interface
        // context (super::super::global_ui), as ContentAPI.openInterface.
        let p = self.content_player(player)?;
        let opened = self
            .with_world_ui(&p, |ui, m| {
                let c = interfaces::Context::component(ui, id)?;
                interfaces::open(ui, m, Some(c)).map(|_| ())
            })
            .map_err(bind);
        self.inner.drain(&p);
        opened
    }

    pub(super) fn content_close_interface(&mut self, player: &NodeHandle) -> d::Result<bool> {
        let p = self.content_player(player)?;
        let closed = self
            .with_world_ui(&p, |ui, m| interfaces::close(ui, m))
            .map_err(bind);
        self.inner.drain(&p);
        closed
    }

    pub(super) fn content_send_messages(
        &mut self,
        player: &NodeHandle,
        lines: &[d::Text],
    ) -> d::Result<()> {
        let p = self.content_player(player)?;
        for line in lines {
            self.inner
                .message(&p, &String::from_utf16_lossy(line))
                .map_err(bind)?;
        }
        self.inner.drain(&p);
        Ok(())
    }

    pub(super) fn content_open_npc_shop(
        &mut self,
        player: &NodeHandle,
        npc: i32,
    ) -> d::Result<bool> {
        // openNpcShop: `Shops.shopsByNpc[npc]?.openFor(player)` over the live
        // shops (world::shops), as NPC.openShop's own path does.
        let p = self.content_player(player)?;
        let opened = self
            .shop_call(None, |host| {
                match crate::world::shops::Host::world(host)?.shop_by_npc(npc) {
                    None => Ok(false),
                    Some(shop) => {
                        crate::world::shops::shop::open_for(host, &shop, &p.0, None)?;
                        Ok(true)
                    }
                }
            })
            .map_err(bind);
        self.inner.drain(&p);
        opened
    }

    pub(super) fn content_add_experience(
        &mut self,
        player: &NodeHandle,
        skill: i32,
        experience: f64,
    ) -> d::Result<()> {
        // Skills.addExperience(slot, experience): (slot, experience, false).
        let p = self.content_player(player)?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self, &p, skill, experience, false)
                .map_err(bind);
        self.inner.drain(&p);
        added
    }
}
