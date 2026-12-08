//! Adding and removing rooms in the live world
//! (`world::construction::rooms`): ConstructionInterface's on(402) room
//! list, BuildRoomDialogue ("con:room", with its ghost room) and
//! RemovalDialogue ("con:remove").
//!
//! [`super::house::Visitor`] is the library's `Rooms` host.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::world::{
    construction::{
        Result,
        rooms::{self, Next, REMOVAL_DIALOGUE, ROOM_DIALOGUE, Removal, RoomBuild, Rooms},
    },
    dialogue::{self as d, Arg, Lines, Plugin, PluginBody},
    interface_listeners::Button,
};
use std::{any::Any, sync::Mutex};

/// BuildRoomDialogue's and RemovalDialogue's classes.
pub const ROOM_DIALOGUE_CLASS: &str = "content.global.skill.construction.BuildRoomDialogue";
pub const REMOVAL_DIALOGUE_CLASS: &str = "content.global.skill.construction.RemovalDialogue";
/// POH_ROOMS_402.
pub const ROOM_INTERFACE: i32 = 402;

/// ConstructionInterface's on(402).
pub struct RoomInterface;
impl crate::world::component_objects::NativeObject for RoomInterface {}

fn binding(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

fn lines(texts: &[&str]) -> Lines {
    Lines::new(texts.iter().map(|l| Some(d::text(l))).collect())
}

impl Rooms for Visitor<'_> {
    fn plain_message(&mut self, player: &P, text: &str) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_plain_message(self.live, false, &lines(&[text]));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn send_options(&mut self, player: &P, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_options(self.live, Some(d::text(title)), &lines(options));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn open_room_dialogue(&mut self, player: &P, properties: usize) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(ROOM_DIALOGUE));
        let arg = Arg::Object("RoomProperties", std::sync::Arc::new(properties));
        let opened = interpreter.open(self.live, key, &[arg]);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
}

/// `open_remove_room` of the furnishing host: RemovalDialogue with
/// ("room", pos).
pub(super) fn open_removal(visitor: &mut Visitor<'_>, player: &P, pos: [i32; 2]) -> Result<()> {
    let interpreter = visitor.live.interpreter_of(player);
    let key = d::Registry::<Live>::dialogue_key(&d::text(REMOVAL_DIALOGUE));
    let args = [
        Arg::Text(d::text("room")),
        Arg::Object("int[]", std::sync::Arc::new(pos)),
    ];
    let opened = interpreter.open(visitor.live, key, &args);
    visitor.live.inner.drain(player);
    opened.map(|_| ()).map_err(fail)
}

/// BuildRoomDialogue: its fields between screens.
#[derive(Default)]
pub struct RoomDialogue(Mutex<Option<RoomBuild>>);
impl PluginBody<Live> for RoomDialogue {
    fn class_name(&self) -> &str {
        "BuildRoomDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            ROOM_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RoomDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `(RoomProperties) args[0]`.
        let properties = match args.first() {
            Some(Arg::Object(_, o)) => *o.downcast_ref::<usize>().ok_or(d::Error::Cast)?,
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(RoomBuild::stopped(0));
        let opened = RoomBuild::open(&mut Visitor { live: host }, &p, properties);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(opened.map_err(binding)?);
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
        match next.map_err(binding)? {
            Next::End => {
                this.end(host)?;
                Ok(true)
            }
            Next::Open => Ok(true),
            Next::Unhandled => Ok(false),
        }
    }
    fn close(&self, host: &mut Live, this: &Plugin<Live>) -> d::Result<bool> {
        // `close()`: the ghost room's objects removed, then DialoguePlugin's.
        let taken = self.0.lock().map_err(|_| d::Error::Null)?.take();
        if let Some(mut build) = taken {
            let closed = build.close(&mut Visitor { live: host });
            *self.0.lock().map_err(|_| d::Error::Null)? = Some(build);
            closed.map_err(binding)?;
        }
        this.base_close(host)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// RemovalDialogue: its fields between screens.
#[derive(Default)]
pub struct RemovalBody(Mutex<Option<Removal>>);
impl PluginBody<Live> for RemovalBody {
    fn class_name(&self) -> &str {
        "RemovalDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            REMOVAL_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RemovalBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `pos = (int[]) args[1]`; `args[2]` the plane when an Integer.
        let pos = match args.get(1) {
            Some(Arg::Object(_, o)) => *o.downcast_ref::<[i32; 2]>().ok_or(d::Error::Cast)?,
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        let plane = match args.get(2) {
            Some(Arg::Int(plane)) => Some(*plane),
            _ => None,
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        let opened = Removal::open(&mut Visitor { live: host }, &p, pos, plane);
        host.inner.drain(&p);
        let opened = opened.map_err(binding)?;
        let open = opened.is_some();
        *self.0.lock().map_err(|_| d::Error::Null)? = opened;
        Ok(open)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let Some(mut removal) = self.0.lock().map_err(|_| d::Error::Null)?.take() else {
            return Err(d::Error::Null);
        };
        let next = removal.handle(&mut Visitor { live: host }, &p, button);
        host.inner.drain(&p);
        let next = next.and_then(|next| host.house_changed(&p).map(|()| next));
        *self.0.lock().map_err(|_| d::Error::Null)? = Some(removal);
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
    /// BuildRoomDialogue, RemovalDialogue and ConstructionInterface's
    /// on(402), each if the class scan names it.
    pub fn install_rooms(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let registry = self.round.talk.registry.clone();
        if scanned.contains(&ROOM_DIALOGUE_CLASS) {
            Plugin::prototype(RoomDialogue::default())
                .init(self, &registry)
                .map_err(|e| format!("{ROOM_DIALOGUE_CLASS}: {e:?}"))?;
        }
        if scanned.contains(&REMOVAL_DIALOGUE_CLASS) {
            Plugin::prototype(RemovalBody::default())
                .init(self, &registry)
                .map_err(|e| format!("{REMOVAL_DIALOGUE_CLASS}: {e:?}"))?;
        }
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if interfaces.contains(&super::house::INTERFACE_CLASS) {
            self.listeners
                .clone()
                .add(
                    ROOM_INTERFACE,
                    None,
                    crate::world::interface_listeners::Callback::button(RoomInterface),
                )
                .map_err(|e| format!("{}: {e:?}", super::house::INTERFACE_CLASS))?;
        }
        Ok(())
    }

    /// ConstructionInterface's on(402) buttons.
    pub fn house_room_button(&mut self, p: &P, button: Button) -> Result<bool> {
        let handled = rooms::room_button(&mut Visitor { live: self }, p, button.button);
        self.inner.drain(p);
        let handled = handled?;
        self.house_changed(p)?;
        Ok(handled)
    }
}

/// Whether a component object is ConstructionInterface's on(402).
pub fn is_room_interface(callback: &crate::world::interface_listeners::Callback) -> bool {
    callback.value::<RoomInterface>().is_some()
}
