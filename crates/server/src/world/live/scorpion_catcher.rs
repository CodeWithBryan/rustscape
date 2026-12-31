//! Scorpion Catcher's listeners, bound live (no corpus; the quest class and its three dialogues are replayed in
//! fixtures/quests, peksa-dialogue, thormac-dialogue and seer-dialogue): SCWallListener (the old wall 2117 in the
//! Taverley Dungeon's spider room, searched open between stages 20 and 99) and ScorpionCatcherUseListener (a cage on
//! one of the three Kharid scorpions: the cage that holds one more, the saved attribute, and two ticks later the
//! scorpion's respawn tick, which freezes it for its respawn delay). docs/scorpion-catcher.md has the scope.
use super::{P, host::Live};
use crate::world::{
    content::{
        ApiContainer, Attr, ItemArg, Services,
        kandarin::scorpion_catcher::{
            ATTRIBUTE_BARB, ATTRIBUTE_MONK, ATTRIBUTE_TAVERLEY, QUEST_STATE_DARK_PLACE,
            SCORPION_CATCHER,
        },
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, Result},
    doors,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    npc_death,
};

type R<T> = std::result::Result<T, String>;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The listeners' class names.
pub const WALL_CLASS: &str = "content.region.kandarin.quest.scorpioncatcher.SCWallListener";
pub const USE_CLASS: &str =
    "content.region.kandarin.quest.scorpioncatcher.ScorpionCatcherUseListener";
/// `Scenery.OLD_WALL_2117`.
pub const OLD_WALL: i32 = 2117;
/// The wall's outer tile.
pub const OUTSIDE: [i32; 3] = [2875, 9799, 0];
/// `NPCs.KHARID_SCORPION_385` (barbarian), `_386` (Taverley), `_387` (monastery) and their attributes.
pub const SCORPIONS: [(i32, &str); 3] = [
    (385, ATTRIBUTE_BARB),
    (386, ATTRIBUTE_TAVERLEY),
    (387, ATTRIBUTE_MONK),
];
/// `cageToScorps`, in the source's order: each cage and the scorpions it holds.
pub const CAGES: [(i32, &[i32]); 8] = [
    (456, &[]),
    (457, &[386]),
    (458, &[386, 385]),
    (459, &[385]),
    (460, &[385, 387]),
    (461, &[387]),
    (462, &[386, 387]),
    (463, &[386, 385, 387]),
];

/// The listeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// `on(OLD_WALL_2117, SCENERY, "search")`.
    Wall,
    /// `onUseWith(NPC, cage, scorpion)`.
    Catch,
}

/// A lambda as a listener's native value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for ScLambda {}

/// This binding's state in the live world: the `runTask(player, 2)` tasks (due tick, the player, the scorpion).
#[derive(Default)]
pub struct ScorpionCatcherWorld {
    pub tasks: Vec<(i32, P, P)>,
}

/// The cage holding `held` (as a set): the last cage of `cageToScorps` whose set equals it.
fn cage_for(held: &[i32]) -> Option<i32> {
    let mut found = None;
    for (cage, scorps) in CAGES {
        if scorps.len() == held.len() && held.iter().all(|s| scorps.contains(s)) {
            found = Some(cage);
        }
    }
    found
}

impl Live {
    /// The two listeners' `defineListeners`, when the class scan registers them.
    pub fn install_scorpion_catcher(&mut self) -> R<()> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let s = |e: listeners::Error| format!("{e:?}");
        if scanned.contains(&WALL_CLASS) {
            registry
                .add_ids(
                    &casing,
                    &[OLD_WALL],
                    listeners::Kind::Scenery.ordinal(),
                    &[d::text("search")],
                    Function::new(FunctionKind::On, WALL_CLASS, ScLambda(Lambda::Wall)),
                )
                .map_err(s)?;
        }
        if scanned.contains(&USE_CLASS) {
            let npc = listeners::Kind::Npc.ordinal();
            for (scorpion, _) in SCORPIONS {
                for (cage, _) in CAGES {
                    registry
                        .add_use_ids(
                            npc,
                            cage,
                            &[scorpion],
                            Function::new(
                                FunctionKind::UseWith,
                                USE_CLASS,
                                ScLambda(Lambda::Catch),
                            ),
                        )
                        .map_err(s)?;
                }
            }
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn scorpion_catcher_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Scorpion Catcher: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = match (lambda, node) {
            (Lambda::Wall, super::items::Node::Scenery(o)) => self.sc_wall(&p, o),
            (Lambda::Wall, _) => Err(Error::Null),
            _ => Err(Error::Binding(format!("{lambda:?} is not an `on` lambda"))),
        };
        self.inner.drain(&p);
        result.map_err(|e| format!("Scorpion Catcher {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn scorpion_catcher_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Scorpion Catcher: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = match (lambda, used, with) {
            (Lambda::Catch, super::items::Node::Item(item), super::items::Node::Npc(n)) => {
                let cage = item.read().id();
                self.sc_catch(&p, cage, &P(n.clone()))
            }
            (Lambda::Catch, _, _) => Err(Error::Null),
            _ => Err(Error::Binding(format!(
                "{lambda:?} is not a use-with lambda"
            ))),
        };
        self.inner.drain(&p);
        result.map_err(|e| format!("Scorpion Catcher {lambda:?}: {e:?}"))
    }

    /// SCWallListener's search: through the wall between stages 20 and 99 (the message only from the outer tile),
    /// otherwise nothing found.
    fn sc_wall(&mut self, p: &P, object: &doors::Handle) -> Result<bool> {
        let stage = quest_value(self, &p.0, SCORPION_CATCHER, QuestCall::ApiStage)?;
        if (QUEST_STATE_DARK_PLACE..=99).contains(&stage) {
            let at = self.inner.state.node_location(p.node()).map_err(bind)?;
            if at.map(|l| l.coordinates()) == Some(OUTSIDE) {
                self.inner
                    .message(p, "You've found a secret door")
                    .map_err(bind)?;
            }
            ListenerHost::handle_autowalk_door(self, &p.0, Some(object))?;
        } else {
            self.inner
                .message(p, "You search the wall but find nothing.")
                .map_err(bind)?;
        }
        Ok(true)
    }

    /// ScorpionCatcherUseListener's `catchScorpion(player, cage, scorpion)`.
    fn sc_catch(&mut self, p: &P, cage: i32, scorpion: &P) -> Result<bool> {
        let Some((_, held)) = CAGES.iter().find(|(c, _)| *c == cage) else {
            return Ok(false);
        };
        let id = self
            .inner
            .npcs
            .rows
            .get(&scorpion.node())
            .map(|row| row.id)
            .ok_or(Error::Null)?;
        if held.contains(&id) {
            self.inner
                .message(p, "You already have this scorpion in this cage.")
                .map_err(bind)?;
            return Ok(true);
        }
        let mut now: Vec<i32> = held.to_vec();
        now.push(id);
        let Some(new_item) = cage_for(&now) else {
            // log(Log.ERR, "Error looking up new scorpion cage item - this isn't possible")
            return Ok(false);
        };
        let attribute = SCORPIONS
            .iter()
            .find(|(s, _)| *s == id)
            .map(|(_, a)| *a)
            .ok_or(Error::Null)?;
        let item = crate::world::dialogue_dsl::Host::new_item_amount(self, cage, 1)?;
        if self.api_remove_item(&p.0, ItemArg::Item(&item), ApiContainer::Inventory)?
            && self.api_add_item(&p.0, new_item, 1, ApiContainer::Inventory)?
        {
            self.inner
                .message(p, "You catch a scorpion!")
                .map_err(bind)?;
            self.api_set_attribute(&p.0, &format!("/save:{attribute}"), Attr::Bool(true))?;
            let due = self.inner.ticks + 2;
            self.content
                .scorpion_catcher
                .tasks
                .push((due, p.clone(), scorpion.clone()));
            return Ok(true);
        }
        Ok(false)
    }

    /// The due `runTask(player, 2)` tasks: the scorpion's respawn tick set to now plus its respawn delay (34 when
    /// the definition has none). A task of a player no longer in the world is dropped with the player's queue.
    pub fn scorpion_catcher_tick(&mut self) {
        if self.content.scorpion_catcher.tasks.is_empty() {
            return;
        }
        let ticks = self.inner.ticks;
        let tasks = std::mem::take(&mut self.content.scorpion_catcher.tasks);
        for (due, p, npc) in tasks {
            if due > ticks {
                self.content.scorpion_catcher.tasks.push((due, p, npc));
                continue;
            }
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            if let Err(e) = self.sc_respawn_tick(&npc) {
                eprintln!("[live] Scorpion Catcher's scorpion task: {e:?}");
            }
        }
    }

    fn sc_respawn_tick(&mut self, npc: &P) -> Result<()> {
        let ticks = self.inner.ticks;
        let definition = npc_death::Host::npc_definition(self, &npc.0)
            .map_err(bind)?
            .ok_or(Error::Null)?;
        let handlers = definition.read().handlers.clone();
        let delay = match handlers.read().get(npc_death::RESPAWN_DELAY) {
            None | Some(crate::definitions::property::Property::Null) => 34,
            Some(crate::definitions::property::Property::Int(delay)) => *delay,
            Some(_) => return Err(Error::Cast),
        };
        let state = npc_death::Host::npc_state(self, &npc.0).map_err(bind)?;
        state.fields.write().respawn_tick = ticks.wrapping_add(delay);
        Ok(())
    }

    /// A logged-out player's tasks go with the player's queue.
    pub fn scorpion_catcher_logout(&mut self, node: usize) {
        self.content
            .scorpion_catcher
            .tasks
            .retain(|(_, p, _)| p.node() != node);
    }
}
