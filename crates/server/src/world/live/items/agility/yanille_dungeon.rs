//! The Yanille Agility Dungeon's listeners (`world::yanille_dungeon`:
//! YanilleAgilityDungeonListeners) over the live world: its MapZone and
//! registrations in the InteractionListeners registry when the class scan
//! names the class, the lambdas at their arrival, and the balancing
//! ledge's failure pulse among the agility binding's pulses (a
//! [`DungeonPulse`], as BrimhavenUtils' are).
use super::{
    super::{
        super::host::Live,
        woodcutting::{Bound, bind},
    },
    Agile, P, fail,
};
use crate::world::{
    agility::Result,
    interaction_listeners::{Function, FunctionKind},
    yanille_dungeon::{self as ya, Handler, Registration, Target},
};

/// A YanilleAgilityDungeonListeners lambda in the InteractionListeners
/// registry.
#[derive(Clone, Copy, Debug)]
pub struct YanilleFn(pub Handler);
impl crate::world::component_objects::NativeObject for YanilleFn {}

/// The zone `YanilleAgilityDungeon` (a plain MapZone: its enter, leave
/// and interact are MapZone's own).
pub struct YanilleZone;
impl crate::world::zones::Behavior<Live> for YanilleZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl ya::Host for Agile<'_> {
    fn ya_listen(&mut self, r: &Registration) -> Result<()> {
        use crate::world::interaction_listeners::Kind as K;
        let texts: Vec<Vec<u16>> = r
            .options
            .iter()
            .map(|o| o.encode_utf16().collect())
            .collect();
        let registry = self.live.item_actions.listeners.clone();
        let ctx = super::super::Ctx(self.live);
        let function = Function::new(FunctionKind::On, r.handler.lambda(), YanilleFn(r.handler));
        registry
            .add_ids(&ctx, r.ids, K::Scenery.ordinal(), &texts, function)
            .map_err(fail)
    }
    fn ya_zone(&mut self) -> Result<()> {
        // `YanilleAgilityDungeon()`: the zone ZoneBuilder.configure sets up
        // (zone_uid and zone_register act on it).
        self.zone = Some(crate::world::zones::Zone::new(
            Some(ya::ZONE_NAME),
            true,
            &[],
            YanilleZone,
        ));
        Ok(())
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.inventory(|c, _, _| Ok(c.free_slots()))
    }
    fn poison_self(&mut self, severity: i32) -> Result<()> {
        // ContentAPI applyPoison(player, player, severity) over the
        // player's timers (timers::content).
        let p = self.p()?;
        let done = super::super::super::combat::death::apply_poison(self.live, &p, &p, severity);
        self.live.inner.drain(&p);
        done.map_err(fail)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        // ContentAPI addItemOrDrop (world::content_api::items).
        let p = self.p()?;
        let node = self.live.content_api_player(&p.0).map_err(fail)?;
        let done = self.live.with_content_api(|h| {
            crate::world::content_api::items::add_item_or_drop(h, &node, id, amount)
        });
        self.live.inner.drain(&p);
        done.map_err(fail)
    }
}

impl Live {
    /// YanilleAgilityDungeonListeners' `defineListeners` (ClassScanner).
    pub(super) fn install_yanille_dungeon(&mut self) -> Result<()> {
        let mut host = Agile::new(self, None);
        ya::define_listeners(&mut host)
    }

    /// A YanilleAgilityDungeonListeners lambda at its arrival: the clicked
    /// scenery.
    pub fn yanille_dungeon_on(
        &mut self,
        f: &YanilleFn,
        player: &P,
        node: &super::super::Node,
    ) -> Bound<bool> {
        let super::super::Node::Scenery(object) = node else {
            return Err(bind(
                "YanilleAgilityDungeonListeners given a node other than scenery",
            ));
        };
        let target = {
            let o = object.read();
            Target {
                id: o.id,
                location: o.location.coordinates(),
                rotation: o.rotation,
            }
        };
        let mut host = Agile::new(self, Some(player.clone()));
        host.object = Some(object.clone());
        let result = ya::handle(&mut host, f.0, target);
        self.inner.drain(player);
        result.map_err(bind)
    }
}
