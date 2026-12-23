//! The live world's answers to the everyday `content::Services` members.
//! Each goes through the library that owns it, never a reimplementation and
//! never a fabricated success:
//!
//! - the calls on another class (`container_*`, `send_chat`, `animate`,
//!   `force_animation`, `graphics`, `visualize`, the attributes,
//!   `add_experience`): the canonical player's containers through their
//!   listeners, the NPC's ForceChat mask, the player's or NPC's `Animator`,
//!   the canonical GameAttributes (with `"/save:"`), the canonical skills. A
//!   player's ForceChat is refused (the prepared player masks carry no
//!   force-chat text yet);
//! - the ContentAPI functions (`api_*`, the varps): the ported ContentAPI
//!   bodies of world/content_api over the live binding (super::content_api),
//!   and `player::variables` for the varps.
use super::super::{P, host::Live};
use super::content_api::{LiveApi, Node as ApiNode};
use crate::{
    player::attributes::AttributeValue,
    world::{
        animation::{Animation, Graphics, Priority as AnimPriority},
        content::{Actor, Anim, Attr, Container, Gfx, everyday::Priority},
        content_api::{self as api, Value},
        dialogue::{self as d, NodeHandle},
        interfaces,
    },
};

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// A hook's failure in a dispatch, as the dialogue library's error.
fn event_error(e: super::super::events::EventError) -> d::Error {
    match e {
        super::super::events::EventError::Dialogue(e) => e,
        super::super::events::EventError::Message(m) => d::Error::Binding(m),
    }
}

fn animation(anim: Anim) -> Animation {
    let priority = match anim.priority {
        Priority::Low => AnimPriority::Low,
        Priority::Mid => AnimPriority::Mid,
        Priority::High => AnimPriority::High,
        Priority::VeryHigh => AnimPriority::VeryHigh,
    };
    Animation::with(anim.id, 0, Some(priority))
}

fn graphics(gfx: Gfx) -> Graphics {
    Graphics::new(gfx.id, gfx.height, gfx.delay)
}

/// An attribute value as ContentAPI's `Value`.
pub(super) fn api_value(attr: Attr) -> Value<ApiNode> {
    match attr {
        Attr::Int(v) => Value::Int(v),
        Attr::Long(v) => Value::Long(v),
        Attr::Bool(v) => Value::Bool(v),
        Attr::Text(v) => Value::Text(v),
    }
}
/// ContentAPI's `Value` as an attribute value (`Cast` for another class).
pub(super) fn attr_value(value: Value<ApiNode>) -> d::Result<Option<Attr>> {
    Ok(match value {
        Value::Null => None,
        Value::Int(v) => Some(Attr::Int(v)),
        Value::Long(v) => Some(Attr::Long(v)),
        Value::Bool(v) => Some(Attr::Bool(v)),
        Value::Text(v) => Some(Attr::Text(v)),
        _ => return Err(d::Error::Cast),
    })
}
/// An animation as ContentAPI's `Value`.
pub(super) fn api_anim(anim: Anim) -> Value<ApiNode> {
    Value::Anim(api::Anim::with(anim.id, anim.priority))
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
    pub(crate) fn content_container<T>(
        &mut self,
        player: &NodeHandle,
        container: Container,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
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

    /// `GroundItemManager.create(item, player)`: at the player's location.
    pub(in crate::world::live) fn content_drop(
        &mut self,
        item: &crate::inventory::item::Handle,
        player: &NodeHandle,
    ) -> d::Result<()> {
        let p = self.content_player(player)?;
        let at = self.inner.state.node_location(p.node()).map_err(bind)?;
        let manager = self.walk.ground.manager.clone();
        let dropped = crate::world::ground_manager::create_at(
            self,
            &manager,
            Some(item.clone()),
            at,
            Some(player.clone()),
        )
        .map(|_| ())
        .map_err(bind);
        self.inner.drain(&p);
        dropped
    }

    pub(super) fn content_send_chat(
        &mut self,
        entity: Actor<'_, P>,
        text: &str,
    ) -> d::Result<bool> {
        match self.content_actor(entity)? {
            Who::Npc(npc) => self.npc_chat(npc.node(), text.to_owned()).map_err(bind),
            // `entity.sendChat(text)`: the player's ForceChat mask.
            Who::Player(p) => self
                .inner
                .canonical(&p)
                .player
                .masks()
                .force_chat(text)
                .map_err(bind),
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
            Who::Npc(npc) => self.npc_force_animation(npc.node(), anim).map_err(bind),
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
            Some(AttributeValue::Text(v)) => Some(Attr::Text(v)),
            Some(_) => return Err(d::Error::Cast),
        })
    }

    pub(super) fn content_put_attribute(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: Option<Attr>,
    ) -> d::Result<()> {
        match value {
            Some(value) => self.content_set_attribute_value(
                player,
                key,
                Some(match value {
                    Attr::Int(v) => AttributeValue::Int(v),
                    Attr::Long(v) => AttributeValue::Long(v),
                    Attr::Bool(v) => AttributeValue::Bool(v),
                    Attr::Text(v) => AttributeValue::Text(v),
                }),
            ),
            None => self.content_remove_attribute(player, key),
        }
    }

    /// `Entity.setAttribute(key, value)`: the canonical GameAttributes, then
    /// `dispatch(AttributeSetEvent(this, key, value))` (the key as given).
    pub(super) fn content_set_attribute_value(
        &mut self,
        player: &NodeHandle,
        key: &str,
        value: Option<AttributeValue>,
    ) -> d::Result<()> {
        let p = self.content_player(player)?;
        self.inner
            .canonical(&p)
            .player
            .attributes()
            .set_value(key, value);
        let event = super::super::events::LiveEvent::AttributeSet { key: key.into() };
        self.entity_event(player, event).map_err(event_error)
    }

    /// `Entity.removeAttribute(key)`: the canonical GameAttributes, then
    /// `dispatch(AttributeRemoveEvent(this, key))`.
    pub(super) fn content_remove_attribute(
        &mut self,
        player: &NodeHandle,
        key: &str,
    ) -> d::Result<()> {
        let p = self.content_player(player)?;
        self.inner.canonical(&p).player.attributes().remove(key);
        let event = super::super::events::LiveEvent::AttributeRemove { key: key.into() };
        self.entity_event(player, event).map_err(event_error)
    }

    /// `interfaceManager.open(Component(id))`, with the world's interface
    /// context (super::super::global_ui).
    pub(crate) fn content_open_interface(&mut self, player: &NodeHandle, id: i32) -> d::Result<()> {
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

    /// `interfaceManager.close()`.
    pub(crate) fn content_close_interface(&mut self, player: &NodeHandle) -> d::Result<bool> {
        let p = self.content_player(player)?;
        let closed = self
            .with_world_ui(&p, |ui, m| interfaces::close(ui, m))
            .map_err(bind);
        self.inner.drain(&p);
        closed
    }

    /// `Skills.addExperience(slot, experience)`: (slot, experience, false).
    pub(super) fn content_add_experience(
        &mut self,
        player: &NodeHandle,
        skill: i32,
        experience: f64,
    ) -> d::Result<()> {
        let p = self.content_player(player)?;
        let added =
            crate::world::combat_pulse::Host::add_experience(self, &p, skill, experience, false)
                .map_err(bind);
        self.inner.drain(&p);
        added
    }

    /// Runs a ContentAPI body over the live binding for one player.
    pub(super) fn content_api_call<T>(
        &mut self,
        player: &NodeHandle,
        f: impl FnOnce(&mut LiveApi<'_>, &ApiNode) -> api::Result<T>,
    ) -> d::Result<T> {
        let node = self.content_api_player(player)?;
        let answered = self.with_content_api(|h| f(h, &node));
        let p = self.content_player(player)?;
        self.inner.drain(&p);
        answered
    }

    /// Runs a ContentAPI body over the live binding for one entity.
    pub(super) fn content_api_entity<T>(
        &mut self,
        entity: Actor<'_, P>,
        f: impl FnOnce(&mut LiveApi<'_>, &ApiNode) -> api::Result<T>,
    ) -> d::Result<T> {
        let node = self.content_api_actor(entity)?;
        self.with_content_api(|h| f(h, &node))
    }
}
