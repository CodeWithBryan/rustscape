//! `processComponentUseWith` (`world::packet_handlers::component`) over the
//! live world: a spell from the spell book on an NPC, a player, an item or a
//! ground item (`SpellListeners.run`, then `MagicSpell.castSpell`, both in
//! super::super::magic). Spells on scenery (the charge-orb listeners) and
//! familiar specials on a ground item or scenery are refused by name.
use super::super::{P, host::Live, magic};
use super::{Ctx, Node, err, refused};
use crate::world::{
    packet_handlers::{
        Base, Result,
        component::{self, ComponentAction},
    },
    spells::{
        SpellBook,
        modern::{ItemNode, Target},
    },
};

impl Ctx<'_> {
    /// An entity node as the world's entity handle; `None` for an item, a
    /// ground item or scenery.
    /// The node as `world::spells::plugins` takes it.
    fn plugin_target(
        &mut self,
        player: &Node,
        node: &Node,
    ) -> Result<super::super::magic_plugins::PluginTarget> {
        use crate::world::spells::plugins::CastTarget;
        Ok(match node {
            _ if node == player => CastTarget::Caster,
            Node::Item(item) => {
                let item = item.read();
                CastTarget::Item(ItemNode {
                    id: item.id(),
                    amount: item.amount(),
                    slot: item.index,
                })
            }
            Node::Ground(g) => CastTarget::Ground(g.clone()),
            Node::Player(_) | Node::Npc(_) => CastTarget::Entity(node.clone(), self.id(node)?),
            Node::Scenery(_) => CastTarget::Scenery(node.clone(), self.id(node)?),
        })
    }
    fn entity(node: &Node) -> Option<P> {
        match node {
            Node::Player(h) | Node::Npc(h) => Some(P(h.clone())),
            Node::Item(_) | Node::Ground(_) | Node::Scenery(_) => None,
        }
    }
}

impl component::Context for Ctx<'_> {
    fn object_at(&mut self, x: i32, y: i32, z: i32) -> Result<Option<Node>> {
        // RegionManager.getObject(x, y, z): the cache scene's object.
        let walk = &mut self.0.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(crate::world::doors::Location::new(x, y, z), -1, -1)
            .map(|found| found.map(Node::Scenery))
            .map_err(|e| crate::world::packet_handlers::Error::Binding(Some(e.0)))
    }
    fn attribute_int(&mut self, player: &Node, key: &str, default: i32) -> Result<i32> {
        let canonical = self.canonical(player)?;
        canonical.attributes().integer(key, default).map_err(err)
    }
    fn ticks(&mut self) -> i32 {
        self.0.inner.ticks
    }
    fn spell_book(&mut self, player: &Node) -> Result<i32> {
        let p = self.player_of(player)?;
        self.0
            .inner
            .with_profile(&p, |profile| profile.spell_book)
            .map_err(err)
    }
    fn spell_listeners(
        &mut self,
        button: i32,
        kind: i32,
        book: &str,
        player: &Node,
        node: &Node,
    ) -> Result<()> {
        let p = self.player_of(player)?;
        let target = match node {
            Node::Item(item) => {
                let item = item.read();
                Target::Item(ItemNode {
                    id: item.id(),
                    amount: item.amount(),
                    slot: item.index,
                })
            }
            other => Target::Node(other.clone(), self.id(other)?),
        };
        magic::spell_listeners(self.0, button, kind, book, &p, target)
            .map_err(|e| crate::world::packet_handlers::Error::Binding(Some(e)))
    }
    fn cast_spell(
        &mut self,
        player: &Node,
        book: SpellBook,
        spell: i32,
        target: &Node,
    ) -> Result<()> {
        let p = self.player_of(player)?;
        let plugin_target = self.plugin_target(player, target)?;
        let target = Self::entity(target);
        magic::cast_spell(self.0, &p, book, spell, target.as_ref(), plugin_target)
            .map_err(|e| crate::world::packet_handlers::Error::Binding(Some(e)))?;
        self.0.drain_all();
        Ok(())
    }
    fn has_familiar(&mut self, player: &Node) -> Result<bool> {
        // familiarManager.hasFamiliar() (super::super::familiars).
        let p = self.player_of(player)?;
        Ok(self.0.has_familiar_of(p.node()))
    }
    fn familiar_special(
        &mut self,
        player: &Node,
        target: &Node,
        iface: i32,
        child: i32,
        item: Option<&Node>,
    ) -> Result<()> {
        // getFamiliarManager().getFamiliar().executeSpecialMove(new
        // FamiliarSpecial(target, iface, child, item)) (super::super::familiars).
        let p = self.player_of(player)?;
        // An inventory item is the node and the item: the framework's
        // special carries it as the item (with its slot) and no entity node.
        let (entity, item) = match (target, item) {
            (Node::Item(handle), Some(_)) => {
                let handle = handle.read();
                let item = crate::world::familiars::Item {
                    id: handle.id(),
                    amount: handle.amount(),
                    slot: handle.index,
                };
                (None, Some(item))
            }
            _ => {
                let Some(entity) = Self::entity(target) else {
                    return refused(
                        "Familiar.executeSpecialMove on a ground item or scenery (no ported familiar class takes one)",
                    );
                };
                if item.is_some() {
                    return refused("Familiar.executeSpecialMove with an item");
                }
                (Some(entity), None)
            }
        };
        let binding = |e: crate::world::familiars::Error| {
            crate::world::packet_handlers::Error::Binding(Some(format!("{e:?}")))
        };
        let familiar = self
            .0
            .familiar_of_player(p.node())
            .ok_or(crate::world::packet_handlers::Error::Null)?;
        let special = crate::world::familiars::FamiliarSpecial::with(entity, iface, child, item);
        familiar
            .execute_special_move(self.0, &special)
            .map(|_| ())
            .map_err(binding)?;
        self.0.drain_all();
        Ok(())
    }
}

impl Live {
    /// `processComponentUseWith`.
    pub fn component_use_with(
        &mut self,
        player: &P,
        action: &rs09_protocol::game::ClientAction,
    ) -> Result<()> {
        let Some(request) = ComponentAction::from_action(action) else {
            return refused("a component use-with packet without its decoded form");
        };
        let node = Node::Player(player.0.clone());
        component::process(&mut Ctx(self), &node, request)
    }
}
