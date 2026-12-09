//! The kitchen in the live world (`world::construction::kitchen`):
//! LarderListener's and ShelfListener's "Search" (AbstractContainer as a
//! native DialogueFile of the player's interpreter, opened by ContentAPI
//! openDialogue), BeerBarrelInteraction's and StoveInteraction's
//! `onUseWith` and StoveInteraction's "take-kettle". The kettle's SOFT
//! script is the workshop's queued script (`workshop::Script::Kettle`).
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::world::{
    construction::{
        Error, Result,
        chapel::Chapel,
        kitchen::{self, ContainerFile, Kitchen},
        servant::Servants,
    },
    content::java_plugin::lines,
    dialogue::{self as d, FacialExpression, File, FileBody, Target, Topic, TopicData},
    interaction_listeners::{self as listeners, Function, FunctionKind},
};

/// The four listeners' lambdas: `on` "Search" (larders and shelves),
/// "take-kettle", and the two `onUseWith`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitchenListener {
    Search,
    TakeKettle,
    Barrel,
    Kettle,
}
impl crate::world::component_objects::NativeObject for KitchenListener {}

impl Kitchen for Visitor<'_> {
    fn scenery_name(&mut self, id: i32) -> Result<String> {
        let definition = self.live.walk.scene.definitions.for_id(id);
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn open_container(&mut self, player: &P, id: i32) -> Result<()> {
        let file = File::new(ContainerBody(id));
        let dialogue = crate::world::dialogue_dsl::Dialogue::File(file);
        let opened =
            crate::world::dialogue_dsl::api::open_dialogue(self.live, &player.0, &dialogue, &[]);
        self.live.inner.drain(player);
        opened.map_err(fail)
    }
}

/// AbstractContainer (LarderDialogue or ShelfDialogue) of the container.
pub struct ContainerBody(pub i32);

impl FileBody<Live> for ContainerBody {
    fn class_name(&self) -> &str {
        kitchen::dialogue_class(self.0)
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut shelf = Shelf {
            live: host,
            file: this.clone(),
        };
        let out = kitchen::container_handle(&mut shelf, &p, self.0, button);
        host.inner.drain(&p);
        out.map_err(|e| d::Error::Binding(format!("AbstractContainer: {e:?}")))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The open container's services: the player's inventory and the file.
struct Shelf<'a> {
    live: &'a mut Live,
    file: File<Live>,
}

impl ContainerFile for Shelf<'_> {
    type P = P;
    fn free_slots(&mut self, player: &P) -> Result<i32> {
        Servants::free_slots(&mut Visitor { live: self.live }, player)
    }
    fn add_item(&mut self, player: &P, id: i32) -> Result<bool> {
        Chapel::add_item(&mut Visitor { live: self.live }, player, id)
    }
    fn send_dialogue(&mut self, player: &P, text: &str) -> Result<()> {
        // ContentAPI sendDialogue: splitLines(message), then the
        // interpreter's sendDialogue.
        let units: Vec<u16> = text.encode_utf16().collect();
        let split = crate::world::plain_dialogue::split_lines(&units, 54).map_err(fail)?;
        let split: Vec<String> = split.iter().map(|l| String::from_utf16_lossy(l)).collect();
        let split: Vec<&str> = split.iter().map(String::as_str).collect();
        let interpreter = self.live.interpreter_of(player);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(&split)));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn stage(&mut self) -> Result<i32> {
        self.file.stage(self.live).map_err(fail)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.file.set_stage(self.live, stage).map_err(fail)
    }
    fn show_topics(&mut self, topics: &[(&str, i32)]) -> Result<()> {
        // Topic(text, stage, skipPlayer = true): the ASKING expression.
        let topics: Vec<Topic<Live>> = topics
            .iter()
            .map(|(text, stage)| {
                Topic::new(TopicData {
                    expr: FacialExpression::Asking,
                    text: d::text(text),
                    to_stage: Target::Stage(*stage),
                    skip_player: true,
                    show_condition: None,
                })
            })
            .collect();
        self.file
            .show_topics(self.live, &topics, Some(&d::text("Select an Option")))
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        self.file.end(self.live).map_err(fail)
    }
}

/// The classes the scan names.
const LISTENERS: [(&str, &str); 4] = [
    (
        kitchen::BARREL_CLASS,
        "content.global.skill.construction.decoration.kitchen.BeerBarrelInteraction$defineListeners$1",
    ),
    (
        kitchen::LARDER_CLASS,
        "content.global.skill.construction.decoration.kitchen.LarderListener$defineListeners$1",
    ),
    (
        kitchen::SHELF_CLASS,
        "content.global.skill.construction.decoration.kitchen.ShelfListener$defineListeners$1",
    ),
    (
        kitchen::STOVE_CLASS,
        "content.global.skill.construction.decoration.kitchen.StoveInteraction$defineListeners$1",
    ),
];
const TAKE_KETTLE_LAMBDA: &str =
    "content.global.skill.construction.decoration.kitchen.StoveInteraction$defineListeners$2";

impl Live {
    /// The four listeners' `defineListeners`, each if the class scan names
    /// it.
    pub fn install_kitchen(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let scenery = listeners::Kind::Scenery.ordinal();
        let registry = self.item_actions.listeners.clone();
        for (class, lambda) in LISTENERS {
            if !scanned.contains(&class) {
                continue;
            }
            let err = |e: listeners::Error| format!("{class}: {e:?}");
            match class {
                kitchen::BARREL_CLASS => {
                    let barrels: Vec<i32> = kitchen::BARRELS.iter().map(|(b, _)| *b).collect();
                    let f = Function::new(FunctionKind::UseWith, lambda, KitchenListener::Barrel);
                    registry
                        .add_use_ids(scenery, kitchen::BEER_GLASS, &barrels, f)
                        .map_err(err)?;
                }
                kitchen::STOVE_CLASS => {
                    let f = Function::new(FunctionKind::UseWith, lambda, KitchenListener::Kettle);
                    registry
                        .add_use_ids(scenery, kitchen::FULL_KETTLE, &kitchen::VALID_STOVES, f)
                        .map_err(err)?;
                    let f = Function::new(
                        FunctionKind::On,
                        TAKE_KETTLE_LAMBDA,
                        KitchenListener::TakeKettle,
                    );
                    registry
                        .add_ids(
                            &casing,
                            &kitchen::STOVES_WITH_KETTLE,
                            scenery,
                            &["take-kettle".encode_utf16().collect()],
                            f,
                        )
                        .map_err(err)?;
                }
                _ => {
                    let ids: &[i32] = if class == kitchen::LARDER_CLASS {
                        &kitchen::LARDERS
                    } else {
                        &kitchen::SHELVES
                    };
                    let f = Function::new(FunctionKind::On, lambda, KitchenListener::Search);
                    registry
                        .add_ids(
                            &casing,
                            ids,
                            scenery,
                            &["Search".encode_utf16().collect()],
                            f,
                        )
                        .map_err(err)?;
                }
            }
        }
        Ok(())
    }

    /// "Search" or "take-kettle".
    pub fn kitchen_on(
        &mut self,
        which: KitchenListener,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let (super::items::Node::Player(handle), super::items::Node::Scenery(object)) =
            (player, node)
        else {
            return Err("ClassCastException: the kitchen's nodes".into());
        };
        let p = P(handle.clone());
        let mut visitor = Visitor { live: self };
        let out = match which {
            KitchenListener::TakeKettle => kitchen::take_kettle(&mut visitor, &p, object),
            _ => kitchen::search(&mut visitor, &p, object),
        };
        self.inner.drain(&p);
        out.map_err(|e| format!("the kitchen's listener: {e:?}"))
    }

    /// The beer glass on a barrel or the full kettle on a stove.
    pub fn kitchen_use(
        &mut self,
        which: KitchenListener,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> Result<bool> {
        let (
            super::items::Node::Player(handle),
            super::items::Node::Item(item),
            super::items::Node::Scenery(object),
        ) = (player, used, with)
        else {
            return Err(Error::Cast);
        };
        let p = P(handle.clone());
        let id = item.read().id();
        let mut visitor = Visitor { live: self };
        let out = match which {
            KitchenListener::Barrel => kitchen::fill_glass(&mut visitor, &p, id, object),
            _ => kitchen::place_kettle(&mut visitor, &p, id, object),
        };
        self.inner.drain(&p);
        out
    }
}
