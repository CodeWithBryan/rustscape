//! The house staircases in the live world (`world::construction::stairs`):
//! StaircasePlugin's options on the staircases, the dungeon entrance, the
//! oubliette's ladders and the trapdoors, its ClimbPohLadder
//! ("con:climbdial") and BuildDialogue ("con:nfroom") dialogue plugins and
//! the "Remove which room?" dialogue action, installed when the class scan
//! names the plugin.
//!
//! [`super::house::Visitor`] is the library's `Stairs` host: the climb's
//! 1-tick pulse runs on the world pulser, the trapdoor's restore is
//! SceneryBuilder's temporary replace pulse.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    pulses,
    world::{
        construction::{
            Error, Result,
            rooms::Next,
            stairs::{self, Nfroom, Stairs},
        },
        dialogue::{self as d, Arg, Lines, Plugin, PluginBody},
        doors::Handle as Scenery,
    },
};
use std::{any::Any, sync::Arc, sync::Mutex};

/// StaircasePlugin's handler object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct StaircasePlugin;
impl option_handler::NativeOptionHandler for StaircasePlugin {}

fn binding(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

impl Stairs for Visitor<'_> {
    fn replace_transformed(&mut self, object: &Scenery, id: i32, ticks: Option<i32>) -> Result<()> {
        use crate::world::scenery::{self as builder, ReplaceMode};
        let bind =
            |e: &dyn std::fmt::Debug| Error::Service(format!("SceneryBuilder.replace: {e:?}"));
        // object.transform(id): the same location, type and rotation.
        let (at, shape, rotation) = {
            let o = object.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            at,
            shape,
            rotation,
            false,
        )
        .map_err(|e| bind(&e))?;
        let mut world = walk.scene.context(&mut walk.maps);
        let mode = match ticks {
            Some(ticks) => ReplaceMode::Temporary { clip: true, ticks },
            None => ReplaceMode::default(),
        };
        builder::replace(&mut world, Some(object), Some(&construct), mode).map_err(|e| bind(&e))?;
        Ok(())
    }
    fn plain_lines(&mut self, player: &P, texts: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_plain_message(self.live, false, &lines(texts));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn open_removal_at(&mut self, player: &P, pos: [i32; 2], plane: i32) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(
            crate::world::construction::rooms::REMOVAL_DIALOGUE,
        ));
        let args = [
            Arg::Null,
            Arg::Object("int[]", Arc::new(pos)),
            Arg::Int(plane),
        ];
        let opened = interpreter.open(self.live, key, &args);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn add_removal_action(&mut self, player: &P, pos: [i32; 2], z: i32) -> Result<()> {
        let action: d::Action<Live> = Arc::new(RemoveAction { pos, z });
        self.live.interpreter_of(player).add_action(Some(action));
        Ok(())
    }
    fn open_climb_dialogue(&mut self, player: &P, object: &Scenery) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(stairs::CLIMB_DIALOGUE));
        let args = [
            Arg::Other("HouseManager"),
            Arg::Object("Scenery", Arc::new(object.clone())),
        ];
        let opened = interpreter.open(self.live, key, &args);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn open_build_dialogue(&mut self, player: &P, build: Nfroom, _: &Scenery) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(stairs::BUILD_DIALOGUE));
        let args = [
            Arg::Int(build.plane),
            Arg::Int(build.x),
            Arg::Int(build.y),
            Arg::Object("Room", Arc::new(build.room.clone())),
            Arg::Object("Scenery", Arc::new(build.stairs)),
        ];
        let opened = interpreter.open(self.live, key, &args);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn submit_climb(&mut self, player: &P, dz: i32, object: &Scenery) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(1) {...}): no checks.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            None,
            pulses::Class::Other,
            if dz > 0 {
                stairs::CLIMB_UP_PULSE
            } else {
                stairs::CLIMB_DOWN_PULSE
            }
            .into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live
            .inner
            .houses
            .climbs
            .push((handle, player.clone(), dz, object.clone()));
        Ok(())
    }
    fn end_stairs_dialogue(&mut self, player: &P) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(player);
        closed.map(|_| ()).map_err(fail)
    }
}

/// StaircasePlugin's "Remove which room?" action.
struct RemoveAction {
    pos: [i32; 2],
    z: i32,
}
impl d::DialogueAction<Live> for RemoveAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> d::Result<()> {
        let p = P(player.clone());
        let handled = stairs::removal_action(&mut Visitor { live }, &p, self.pos, self.z, button);
        live.inner.drain(&p);
        handled.map_err(binding)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// ClimbPohLadder: the ladder between screens.
#[derive(Default)]
pub struct ClimbDialogue(Mutex<Option<Scenery>>);
impl PluginBody<Live> for ClimbDialogue {
    fn class_name(&self) -> &str {
        "ClimbPohLadder"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            stairs::CLIMB_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ClimbDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `ladder = (Scenery) args[1]`.
        let ladder = match args.get(1) {
            Some(Arg::Object(_, o)) => o.downcast_ref::<Scenery>().ok_or(d::Error::Cast)?.clone(),
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(ladder);
        let p = P(this.player().ok_or(d::Error::Null)?);
        let opened = stairs::climb_open(&mut Visitor { live: host }, &p);
        host.inner.drain(&p);
        opened.map_err(binding)?;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let ladder = self
            .0
            .lock()
            .map_err(|_| d::Error::Null)?
            .clone()
            .ok_or(d::Error::Null)?;
        let handled = stairs::climb_handle(&mut Visitor { live: host }, &p, &ladder, button);
        host.inner.drain(&p);
        handled.map_err(binding)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// BuildDialogue: its fields between screens.
#[derive(Default)]
pub struct BuildBody(Mutex<Option<Nfroom>>);
impl PluginBody<Live> for BuildBody {
    fn class_name(&self) -> &str {
        "BuildDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            stairs::BUILD_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, BuildBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let int = |i: usize| match args.get(i) {
            Some(Arg::Int(v)) => Ok(*v),
            None => Err(d::Error::Index),
            Some(_) => Err(d::Error::Cast),
        };
        let object = |i: usize| match args.get(i) {
            Some(Arg::Object(_, o)) => Ok(o.clone()),
            None => Err(d::Error::Index),
            Some(_) => Err(d::Error::Cast),
        };
        let room = object(3)?
            .downcast_ref::<Option<crate::world::construction::Room>>()
            .ok_or(d::Error::Cast)?
            .clone();
        let stairs = *object(4)?.downcast_ref::<i32>().ok_or(d::Error::Cast)?;
        let mut build = Nfroom {
            stage: 0,
            plane: int(0)?,
            x: int(1)?,
            y: int(2)?,
            room,
            stairs,
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        let opened = build.open(&mut Visitor { live: host }, &p);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(build);
        opened.map_err(binding)?;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let Some(mut build) = self.0.lock().map_err(|_| d::Error::Null)?.take() else {
            return Err(d::Error::Null);
        };
        let next = build.handle(&mut Visitor { live: host }, &p, button);
        host.inner.drain(&p);
        let next = next.and_then(|next| host.house_changed(&p).map(|()| next));
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(build);
        if next.map_err(binding)? == Next::End {
            this.end(host)?;
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    /// StaircasePlugin.newInstance (its option handlers and the two
    /// dialogues it defines) if the class scan names it.
    pub fn install_stairs(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&stairs::CLASS) {
            return Ok(());
        }
        let registry = self.round.talk.registry.clone();
        let plugin = option_handler::Handler::new(stairs::CLASS, StaircasePlugin);
        let mut keys = Vec::new();
        for id in stairs::STAIRCASES {
            for option in ["climb", "climb-up", "climb-down", "remove-room"] {
                keys.push((id, option));
            }
        }
        keys.push((stairs::DUNGEON_ENTRANCE, "enter"));
        keys.push((stairs::DUNGEON_ENTRANCE, "remove-room"));
        for id in stairs::LADDERS {
            keys.push((id, "climb"));
            keys.push((id, "remove-room"));
        }
        for id in stairs::TRAPDOORS {
            if id < 13678 {
                keys.push((id, "open"));
            } else {
                keys.push((id, "go-down"));
                keys.push((id, "close"));
            }
            keys.push((id, "remove-room"));
        }
        for (id, option) in keys {
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(
                format!("option:{option}"),
                Property::OptionHandler(plugin.clone()),
            );
        }
        Plugin::prototype(BuildBody::default())
            .init(self, &registry)
            .map_err(|e| format!("{}: {e:?}", stairs::CLASS))?;
        Plugin::prototype(ClimbDialogue::default())
            .init(self, &registry)
            .map_err(|e| format!("{}: {e:?}", stairs::CLASS))?;
        Ok(())
    }

    /// StaircasePlugin.handle.
    pub fn stairs_handle(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let handled = stairs::handle(&mut Visitor { live: self }, p, object, option);
        self.inner.drain(p);
        handled
    }

    /// ClimbPohLadder's 1-tick pulse: the climb, then done.
    pub fn climb_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let climbs = &mut self.inner.houses.climbs;
        let at = climbs.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, p, dz, object) = climbs.remove(at);
        if !self.inner.players.contains_key(&p.node()) {
            return Some(Ok(true));
        }
        let result = stairs::climb(&mut Visitor { live: self }, &p, dz, &object);
        self.inner.drain(&p);
        Some(
            result
                .map(|()| true)
                .map_err(|e| format!("ClimbPohLadder's pulse: {e:?}")),
        )
    }
}
