//! The Brimhaven Dungeon's listeners (`world::brimhaven_dungeon`:
//! BrimhavenDungeonListeners and BrimhavenUtils) over the live world: the
//! registrations in the InteractionListeners registry when the class scan
//! names the class, the lambdas at their arrival, and BrimhavenUtils' two
//! pulses (the stepping stones' on the world pulser, the vines' on the
//! player's pulse manager) among the agility binding's pulses.
use super::{
    super::{
        super::host::Live,
        woodcutting::{Bound, PLAYER, Target as Gathered, bind},
    },
    Agile, Kept, P, fail, unbound,
};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        agility::{Error, Result},
        brimhaven_dungeon::{self as bd, DungeonPulse, Handler, Kind, Registration, Target},
        doors,
        force_movement::{Location, Node},
        interaction_listeners::{Function, FunctionKind},
        player_managers::diary,
    },
};

/// A BrimhavenDungeonListeners lambda in the InteractionListeners registry.
#[derive(Clone, Copy, Debug)]
pub struct DungeonFn(pub Handler);
impl crate::world::component_objects::NativeObject for DungeonFn {}

impl bd::Host for Agile<'_> {
    fn bd_listen(&mut self, r: &Registration) -> Result<()> {
        use crate::world::interaction_listeners::Kind as K;
        let texts: Vec<Vec<u16>> = r
            .options
            .iter()
            .map(|o| o.encode_utf16().collect())
            .collect();
        let kind = match r.kind {
            Kind::Scenery => K::Scenery.ordinal(),
            Kind::Npc => K::Npc.ordinal(),
        };
        let registry = self.live.item_actions.listeners.clone();
        let ctx = super::super::Ctx(self.live);
        let function = Function::new(FunctionKind::On, r.handler.lambda(), DungeonFn(r.handler));
        registry
            .add_ids(&ctx, r.ids, kind, &texts, function)
            .map_err(fail)
    }
    fn attribute_flag(&mut self, key: &str, default: bool) -> Result<bool> {
        // `player.getAttribute(key, default)` of a Boolean.
        let p = self.p()?;
        match self.live.inner.attribute(p.node(), key) {
            None => Ok(default),
            Some(crate::world::live::combat::Attr::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn remove_flag(&mut self, key: &str) -> Result<()> {
        let p = self.p()?;
        self.live.inner.remove_attribute(p.node(), key);
        Ok(())
    }
    fn diary_all_complete(&mut self, kind: usize) -> Result<bool> {
        // `getDiary(type).isComplete()`.
        let p = self.p()?;
        super::super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            let manager = diary::Host::diaries(h, owner)?;
            let d = manager
                .diaries
                .iter()
                .find(|d| d.kind == kind)
                .ok_or(crate::world::player_managers::Error::Null)?;
            diary::is_complete(d)
        })
        .map_err(fail)
    }
    fn bd_climb(&mut self, animation: Option<i32>, destination: Location) -> Result<()> {
        // ClimbActionHandler.climb(player, animation, destination)
        // (world::global_handlers).
        let p = self.p()?;
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::super::global::GHost { live: self.live },
            &super::super::super::global::GNode::Entity(p.clone()),
            animation,
            destination,
            &[],
        );
        self.live.inner.drain(&p);
        climbed.map(drop).map_err(fail)
    }
    fn open_npc_dialogue(&mut self, id: i32, npc: Node, stage: i32) -> Result<()> {
        // player.dialogueInterpreter.open(id, npc, stage): its answer is not
        // read.
        let p = self.p()?;
        let npc = self.npc_handle(npc)?;
        let interpreter = self.live.interpreter_of(&p);
        let args = [
            crate::world::dialogue::Arg::Npc(npc),
            crate::world::dialogue::Arg::Int(stage),
        ];
        let opened = interpreter.open(self.live, id, &args);
        self.live.inner.drain(&p);
        opened.map(drop).map_err(fail)
    }
    fn submit_dungeon_pulse(&mut self, pulse: DungeonPulse) -> Result<()> {
        // `GameWorld.Pulser.submit(object : Pulse(3, player))`.
        let p = self.p()?;
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            pulse.class().to_owned(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Dungeon(pulse)));
        Ok(())
    }
    fn run_dungeon_pulse(&mut self, pulse: DungeonPulse) -> Result<()> {
        // `player.pulseManager.run(object : Pulse(3, player))`: STANDARD.
        let p = self.p()?;
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            pulse.class().to_owned(),
        ));
        let run = self
            .live
            .run_standard_pulse(&p, handle.clone())
            .map_err(Error::Binding)?;
        if run {
            let kept = &mut self.live.round.agility.pulses;
            kept.push((handle, p.node(), Kept::Dungeon(pulse)));
        }
        Ok(())
    }
    fn hatchet(&mut self) -> Result<Option<i32>> {
        // SkillingTool.getHatchet over the gathering host.
        let p = self.p()?;
        let tool = self
            .live
            .gather_at(&p, Gathered::None, "woodcutting", |g| {
                crate::world::gathering::tools::get_hatchet(g, PLAYER)
            })
            .map_err(fail)?;
        Ok(tool.map(|t| t.animation))
    }
    fn replace_for(
        &mut self,
        id: i32,
        [x, y, z]: Location,
        _: i32,
        to: i32,
        ticks: i32,
    ) -> Result<bool> {
        // SceneryBuilder.replace(node, node.transform(to), ticks): the vine
        // in the scene, replaced for the ticks (clipped).
        use crate::world::scenery::{self as builder, ReplaceMode};
        let walk = &mut self.live.walk;
        let Some(remove) = walk
            .scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)?
            .filter(|o| o.read().id == id)
        else {
            return unbound("the chopped vine is no longer in the scene");
        };
        let (location, shape, rotation) = {
            let o = remove.read();
            (o.location.clone(), o.shape, o.rotation)
        };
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
            ReplaceMode::Temporary { clip: true, ticks },
        )
        .map_err(fail)
    }
}

impl Live {
    /// BrimhavenDungeonListeners' `defineListeners` (ClassScanner).
    pub(super) fn install_brimhaven_dungeon(&mut self) -> Result<()> {
        let mut host = Agile::new(self, None);
        bd::define_listeners(&mut host)
    }

    /// A BrimhavenDungeonListeners lambda at its arrival: the clicked
    /// scenery or NPC.
    pub fn brimhaven_dungeon_on(
        &mut self,
        f: &DungeonFn,
        player: &P,
        node: &super::super::Node,
    ) -> Bound<bool> {
        let target = match node {
            super::super::Node::Scenery(object) => {
                let o = object.read();
                Target::Scenery {
                    id: o.id,
                    location: o.location.coordinates(),
                    rotation: o.rotation,
                }
            }
            super::super::Node::Npc(npc) => Target::Npc(npc.node),
            _ => return Err(bind("BrimhavenDungeonListeners given an item or a player")),
        };
        let mut host = Agile::new(self, Some(player.clone()));
        if let super::super::Node::Scenery(object) = node {
            host.object = Some(object.clone());
        }
        let result = bd::handle(&mut host, f.0, target);
        self.inner.drain(player);
        result.map_err(bind)
    }
}
