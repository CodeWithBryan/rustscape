//! Lost City in the live world (world::content::lumbridge::lost_city,
//! docs/lost-city.md): the login listener, `DramenTreeHook` and the Tree
//! Spirit, ShamusTreeListener's static Shamus, and LostCityListeners' shed
//! door and knife.
//!
//! - The pulses (Shamus's hiding pulse, the shed door's pulse to Zanaris and
//!   the knife's `runTask`) are kept in [`LostCityWorld`] and run at the
//!   start of the tick they are due ([`Live::lost_city_pulses`]). The
//!   knife's task goes there too, not through the player's pulse manager,
//!   so a walk does not stop it (as global.rs's runTask: a named
//!   difference, docs/lost-city.md).
//! - The Tree Spirit is a transient NPC (`npc_new_transient`, `init` with
//!   no class, no respawn); TreeSpiritNPC.handleTickActions' own part runs
//!   inside the NPC tick before the kernel's, which is its
//!   `super.handleTickActions()` (super::npcs), and its finalizeDeath after
//!   NPC's (super::subclasses).
use super::{P, host::Live};
use crate::world::{
    content::{
        self, ApiContainer, Container, ItemArg,
        lumbridge::{
            lost_city::{self as lc, HookHost},
            lost_city_listeners as lcl,
            rune_mysteries::{QuestCall, quest_value},
            shamus_dialogue, shamus_tree_listener as stl, tree_spirit_npc as tsn,
        },
    },
    dialogue::{self as d, NodeHandle},
    doors::Location,
    interaction_listeners::{self as listeners, Function, FunctionKind},
};
use std::collections::HashMap;

/// Lost City's static NPCs and pending pulses.
#[derive(Default)]
pub struct LostCityWorld {
    /// ShamusTreeListener's `SHAMUS` (made by the listener's init block at
    /// boot).
    pub shamus: Option<P>,
    /// The ticks Shamus's hiding pulses are due at.
    pub shamus_pulses: Vec<i32>,
    /// The shed door's pulses: (player, the tick it runs at, its count).
    pub door_pulses: Vec<(P, i32, i32)>,
    /// The knife's tasks: (player, the tick it runs at).
    pub knife_tasks: Vec<(P, i32)>,
    /// The Tree Spirits and their targets (the `target` field).
    pub spirits: HashMap<crate::world::player_walk::Node, Option<P>>,
    /// The spirit DramenTreeHook made last (its `sendChat`).
    pub last_spirit: Option<P>,
}

/// LostCityListeners' lambdas in the listener registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    Door,
    Knife,
}
impl crate::world::component_objects::NativeObject for Lambda {}

const LOST_CITY: &str = "LOST_CITY";

type Result<T> = d::Result<T>;

fn bind<E: std::fmt::Debug>(e: E) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

impl Live {
    /// LostCity's `login(player)` (`GameWorld.loginListeners`): the
    /// Dramen tree hook at stage 20 or below.
    pub fn lost_city_login(&mut self, p: &P) -> std::result::Result<(), String> {
        use crate::world::content::lumbridge::lost_city::{self, LostCity};
        let result = self
            .inner
            .quest_call(p, |h, me| lost_city::login(&LostCity::default(), h, me));
        self.inner.drain(p);
        result.map_err(|e| format!("LostCity.login: {e:?}"))
    }

    /// `DramenTreeHook.process(player, event)` for an interaction whose
    /// target and option pass its first test (`target` None: a site that
    /// does not know the target's id, refused by name).
    pub fn dramen_tree_hook(
        &mut self,
        p: &P,
        target: Option<i32>,
        option: &str,
    ) -> std::result::Result<(), String> {
        let Some(target) = target else {
            return Err(format!(
                "{}DramenTreeHook on an interaction whose target this site does not name",
                content::REFUSED
            ));
        };
        let result = lc::dramen_tree_hook(
            &mut Hook {
                live: self,
                p: p.clone(),
            },
            target,
            option,
        );
        self.inner.drain(p);
        result.map_err(|e| format!("{e:?}"))
    }

    /// Runs the Lost City pulses due this tick.
    pub fn lost_city_pulses(&mut self) {
        let now = self.inner.ticks;
        let pulses = &mut self.content.lost_city.shamus_pulses;
        let (due, later): (Vec<i32>, Vec<i32>) = std::mem::take(pulses)
            .into_iter()
            .partition(|at| *at <= now);
        self.content.lost_city.shamus_pulses = later;
        let doors = std::mem::take(&mut self.content.lost_city.door_pulses);
        let (doors, later): (Vec<_>, Vec<_>) = doors.into_iter().partition(|(_, at, _)| *at <= now);
        self.content.lost_city.door_pulses = later;
        for (p, _, mut count) in doors {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let result = lcl::door_pulse(&mut City { live: self }, &p, &mut count);
            self.inner.drain(&p);
            match result {
                Ok(true) => {}
                Ok(false) => self.content.lost_city.door_pulses.push((p, now + 2, count)),
                Err(e) => self
                    .inner
                    .log_line(format!("LostCityListeners' door pulse failed: {e:?}")),
            }
        }
        let tasks = std::mem::take(&mut self.content.lost_city.knife_tasks);
        let (tasks, later): (Vec<_>, Vec<_>) = tasks.into_iter().partition(|(_, at)| *at <= now);
        self.content.lost_city.knife_tasks = later;
        for (p, _) in tasks {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let result = lcl::knife_task(&mut City { live: self }, &p);
            self.inner.drain(&p);
            if let Err(e) = result {
                self.inner
                    .log_line(format!("LostCityListeners' knife task failed: {e:?}"));
            }
        }
        for _ in due {
            match stl::pulse(self) {
                Ok(true) => {}
                Ok(false) => self
                    .content
                    .lost_city
                    .shamus_pulses
                    .push(now + stl::PULSE_DELAY),
                Err(e) => self
                    .inner
                    .log_line(format!("ShamusTreeListener's pulse failed: {e:?}")),
            }
        }
    }

    fn shamus(&self) -> Result<P> {
        self.content.lost_city.shamus.clone().ok_or(d::Error::Null)
    }
}

impl stl::Host for Live {
    fn shamus_init(&mut self) -> Result<()> {
        // `NPC(SHAMUS_654, Location(3138, 3211, 0))` (the companion's
        // class initialiser, once), then `init()`.
        let npc = match self.content.lost_city.shamus.clone() {
            Some(npc) => npc,
            None => {
                let [x, y, z] = stl::SHAMUS_SPAWN;
                let npc = P(self
                    .npc_new(stl::SHAMUS, Some(Location::new(x, y, z)), None)
                    .map_err(bind)?);
                self.content.lost_city.shamus = Some(npc.clone());
                npc
            }
        };
        Live::npc_init(self, npc.node()).map_err(bind)
    }
    fn shamus_set_walks(&mut self, walks: bool) -> Result<()> {
        let npc = self.shamus()?;
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(d::Error::Null)?
            .brain
            .fields
            .write()
            .walks = walks;
        Ok(())
    }
    fn shamus_invisible(&mut self) -> Result<bool> {
        let npc = self.shamus()?;
        Ok(self
            .inner
            .npcs
            .ai
            .get(&npc.node())
            .is_some_and(|ai| ai.invisible))
    }
    fn shamus_set_invisible(&mut self, invisible: bool) -> Result<()> {
        let npc = self.shamus()?;
        crate::world::zones::Host::set_invisible(self, &npc.0, invisible).map_err(bind)
    }
    fn shamus_teleport_to_spawn(&mut self) -> Result<()> {
        let npc = self.shamus()?;
        let [x, y, z] = stl::SHAMUS_SPAWN;
        self.inner
            .state
            .actor(npc.node())
            .map_err(bind)?
            .queue
            .state
            .write()
            .entity
            .teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn shamus_dialogue_player_none(&mut self) -> Result<bool> {
        let npc = self.shamus()?;
        let row = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(d::Error::Null)?;
        Ok(row.brain.fields.read().dialogue.is_none())
    }
    fn shamus_hatchet(&mut self, player: &NodeHandle) -> Result<bool> {
        self.has_usable_hatchet(&P(player.clone())).map_err(bind)
    }
    fn shamus_submit_pulse(&mut self, delay: i32) -> Result<()> {
        let at = self.inner.ticks + delay;
        self.content.lost_city.shamus_pulses.push(at);
        Ok(())
    }
}

impl shamus_dialogue::Host for Live {
    fn disappear_shamus(&mut self) -> Result<()> {
        // `SHAMUS.isInvisible = true`.
        stl::Host::shamus_set_invisible(self, true)
    }
}

fn lerr(e: impl std::fmt::Debug) -> lcl::Error {
    lcl::Error::Binding(format!("{e:?}"))
}

/// LostCityListeners' [`lcl::World`] over the live world; the door being
/// opened, for its walk.
struct City<'a> {
    live: &'a mut Live,
}

impl City<'_> {
    fn quest(&mut self, p: &P, call: QuestCall) -> lcl::Result<i32> {
        quest_value(self.live, &p.0, LOST_CITY, call).map_err(lerr)
    }
}

impl lcl::World for City<'_> {
    type P = P;
    fn on_scenery(&mut self, id: i32, options: &[&str], _: &'static str) -> lcl::Result<()> {
        let casing = super::global::RootCasing;
        let options: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        self.live
            .item_actions
            .listeners
            .clone()
            .add_ids(
                &casing,
                &[id],
                listeners::Kind::Scenery.ordinal(),
                &options,
                Function::new(FunctionKind::On, lcl::DOOR_LAMBDA, Lambda::Door),
            )
            .map_err(lerr)
    }
    fn on_use_with_item(&mut self, used: i32, with: &[i32], _: &'static str) -> lcl::Result<()> {
        self.live
            .item_actions
            .listeners
            .clone()
            .add_use_ids(
                listeners::Kind::Item.ordinal(),
                used,
                with,
                Function::new(FunctionKind::UseWith, lcl::KNIFE_LAMBDA, Lambda::Knife),
            )
            .map_err(lerr)
    }
    fn handle_autowalk_door(&mut self, _: &P, _: i32, _: lcl::Loc) -> lcl::Result<bool> {
        // Live::lost_city_on walks the player through the door itself (it
        // holds the door's scenery node), right before the body.
        Ok(true)
    }
    fn player_location(&mut self, p: &P) -> lcl::Result<lcl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(p.node())
            .map_err(lerr)?;
        Ok(at.ok_or(lcl::Error::Null)?.coordinates())
    }
    fn in_equipment(&mut self, p: &P, id: i32, amount: i32) -> lcl::Result<bool> {
        content::Services::container_contains(self.live, &p.0, Container::Equipment, id, amount)
            .map_err(lerr)
    }
    fn quest_stage(&mut self, p: &P) -> lcl::Result<i32> {
        self.quest(p, QuestCall::ApiStage)
    }
    fn submit_door_pulse(&mut self, p: &P, delay: i32) -> lcl::Result<()> {
        let at = self.live.inner.ticks + delay;
        self.live
            .content
            .lost_city
            .door_pulses
            .push((p.clone(), at, 0));
        Ok(())
    }
    fn tele_blocked(&mut self, p: &P) -> lcl::Result<bool> {
        crate::world::zones::is_tele_blocked(self.live, &p.0).map_err(lerr)
    }
    fn message(&mut self, p: &P, text: &str) -> lcl::Result<()> {
        self.live.inner.message(p, text).map_err(lerr)
    }
    fn teleport_fairy_ring(&mut self, p: &P, [x, y, z]: lcl::Loc) -> lcl::Result<bool> {
        // ContentAPI teleport(player, to, FAIRY_RING): teleporter.send.
        use crate::world::teleport as tp;
        let location = Location::new(x, y, z);
        self.live
            .with_teleports(|h| {
                let manager = tp::Host::teleporter(h, p)?;
                manager.send_type(h, Some(&location), Some(tp::TeleportType::FairyRing))
            })
            .map_err(lerr)
    }
    fn quest_complete(&mut self, p: &P) -> lcl::Result<bool> {
        Ok(self.quest(p, QuestCall::ApiIsComplete)? != 0)
    }
    fn finish_quest(&mut self, p: &P) -> lcl::Result<()> {
        self.quest(p, QuestCall::ApiFinish).map(|_| ())
    }
    fn has_level(&mut self, p: &P, skill: i32, level: i32) -> lcl::Result<bool> {
        let have =
            crate::world::combat_swing::Host::static_level(self.live, p, skill).map_err(lerr)?;
        Ok(have >= level)
    }
    fn send_dialogue(&mut self, p: &P, text: &str) -> lcl::Result<()> {
        self.live.content_send_dialogue(p, text).map_err(lerr)
    }
    fn run_task(&mut self, p: &P, delay: i32, _: i32) -> lcl::Result<()> {
        let at = self.live.inner.ticks + delay;
        self.live
            .content
            .lost_city
            .knife_tasks
            .push((p.clone(), at));
        Ok(())
    }
    fn remove_item(&mut self, p: &P, id: i32, amount: i32) -> lcl::Result<bool> {
        if amount != 1 {
            return Err(lerr("removeItem of more than one"));
        }
        content::Services::api_remove_item(
            self.live,
            &p.0,
            ItemArg::Id(id),
            ApiContainer::Inventory,
        )
        .map_err(lerr)
    }
    fn add_item(&mut self, p: &P, id: i32, amount: i32) -> lcl::Result<bool> {
        content::Services::api_add_item(self.live, &p.0, id, amount, ApiContainer::Inventory)
            .map_err(lerr)
    }
}

/// DramenTreeHook's [`HookHost`] for one player.
struct Hook<'a> {
    live: &'a mut Live,
    p: P,
}

impl HookHost for Hook<'_> {
    type Error = d::Error;
    fn quest_stage(&mut self) -> Result<i32> {
        quest_value(self.live, &self.p.0, LOST_CITY, QuestCall::ApiStage)
    }
    fn tree_spawned(&mut self) -> Result<bool> {
        // player.getAttribute("treeSpawned", false).
        Ok(matches!(
            self.live.inner.attribute(self.p.node(), tsn::TREE_SPAWNED),
            Some(super::combat::Attr::Bool(true))
        ))
    }
    fn spawn_spirit(&mut self) -> Result<()> {
        // TreeSpiritNPC(655, Location(2862, 9734, 0)): the constructor's
        // isWalks and isRespawn, `target = player`, init(), attack(player).
        let [x, y, z] = lc::SPIRIT_SPAWN;
        let npc = P(self
            .live
            .npc_new_transient(lc::TREE_SPIRIT, Some(Location::new(x, y, z)), None)
            .map_err(bind)?);
        self.live.content.lost_city.spirits.insert(npc.node(), None);
        tsn::init_block(&mut Spirit { live: self.live }, &npc).map_err(bind)?;
        self.live
            .content
            .lost_city
            .spirits
            .insert(npc.node(), Some(self.p.clone()));
        self.live.npc_init_base(npc.node()).map_err(bind)?;
        self.live.combat_attack(&npc, &self.p).map_err(bind)?;
        self.live.content.lost_city.last_spirit = Some(npc);
        Ok(())
    }
    fn set_tree_spawned(&mut self) -> Result<()> {
        self.live.inner.set_attribute(
            self.p.node(),
            tsn::TREE_SPAWNED,
            super::combat::Attr::Bool(true),
        );
        Ok(())
    }
    fn spirit_chat(&mut self, text: &str) -> Result<()> {
        let npc = self
            .live
            .content
            .lost_city
            .last_spirit
            .clone()
            .ok_or(d::Error::Null)?;
        content::Services::send_chat(self.live, content::Actor::Npc(&npc), text).map(|_| ())
    }
}

/// TreeSpiritNPC's [`tsn::World`] over the live world.
struct Spirit<'a> {
    live: &'a mut Live,
}

impl tsn::World for Spirit<'_> {
    type P = P;
    type N = P;
    fn set_walks(&mut self, n: &P, walks: bool) -> lcl::Result<()> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .ok_or(lcl::Error::Null)?;
        row.brain.fields.write().walks = walks;
        Ok(())
    }
    fn set_respawn(&mut self, n: &P, respawn: bool) -> lcl::Result<()> {
        // isRespawn = false: the start-up's no-respawn attribute.
        if !respawn {
            self.live.inner.set_attribute(
                n.node(),
                "npc:no-respawn",
                super::combat::Attr::Bool(true),
            );
        }
        Ok(())
    }
    fn target(&mut self, n: &P) -> lcl::Result<Option<P>> {
        Ok(self
            .live
            .content
            .lost_city
            .spirits
            .get(&n.node())
            .cloned()
            .flatten())
    }
    fn clear(&mut self, n: &P) -> lcl::Result<()> {
        self.live.content.lost_city.spirits.remove(&n.node());
        self.live.npc_clear(&n.0).map_err(lerr)
    }
    fn super_tick(&mut self, _: &P) -> lcl::Result<()> {
        // NPC.handleTickActions: the kernel's NPC tick right after this
        // part (super::npcs).
        Ok(())
    }
    fn in_combat(&mut self, n: &P) -> lcl::Result<bool> {
        crate::world::npc_behaviour::combat::in_combat(self.live, n).map_err(lerr)
    }
    fn attack(&mut self, n: &P, p: &P) -> lcl::Result<()> {
        self.live.combat_attack(n, p).map_err(lerr)
    }
    fn player_active(&mut self, p: &P) -> lcl::Result<bool> {
        Ok(self.live.inner.node_active(p.node()))
    }
    fn player_location(&mut self, p: &P) -> lcl::Result<lcl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(p.node())
            .map_err(lerr)?;
        Ok(at.ok_or(lcl::Error::Null)?.coordinates())
    }
    fn npc_location(&mut self, n: &P) -> lcl::Result<lcl::Loc> {
        let at = self
            .live
            .inner
            .state
            .node_location(n.node())
            .map_err(lerr)?;
        Ok(at.ok_or(lcl::Error::Null)?.coordinates())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> lcl::Result<()> {
        self.live.inner.remove_attribute(p.node(), key);
        Ok(())
    }
    fn super_finalize_death(&mut self, _: &P, _: &tsn::Killer<P, P>) -> lcl::Result<()> {
        // NPC.finalizeDeath ran before (super::subclasses).
        Ok(())
    }
    fn quest_stage(&mut self, p: &P) -> lcl::Result<i32> {
        quest_value(self.live, &p.0, LOST_CITY, QuestCall::ApiStage).map_err(lerr)
    }
    fn set_quest_stage(&mut self, p: &P, stage: i32) -> lcl::Result<()> {
        quest_value(self.live, &p.0, LOST_CITY, QuestCall::ApiSetStage(stage))
            .map(|_| ())
            .map_err(lerr)
    }
    fn send_dialogue(&mut self, p: &P, text: &str) -> lcl::Result<()> {
        self.live.content_send_dialogue(p, text).map_err(lerr)
    }
}

impl Live {
    /// LostCityListeners.defineListeners, if the class scan names it.
    pub fn install_lost_city_listeners(&mut self) -> std::result::Result<(), String> {
        let content = crate::startup::scan::section("scan.contentInterfaces");
        if !content.contains(&lcl::CLASS) {
            return Ok(());
        }
        lcl::define(&mut City { live: self }).map_err(|e| format!("{}: {e:?}", lcl::CLASS))
    }

    /// The shed door's "open" lambda `(player, node)`: the walk through the
    /// door (ContentAPI handleAutowalkDoor), then the body.
    pub fn lost_city_on(
        &mut self,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        use super::items::Node;
        let (Node::Player(player), Node::Scenery(door)) = (player, node) else {
            return Err("LostCityListeners: the door opened by a node that is not a player".into());
        };
        let p = P(player.clone());
        let (id, at) = {
            let o = door.read();
            (o.id, o.location.coordinates())
        };
        crate::world::content::listener::ListenerHost::handle_autowalk_door(
            self,
            player,
            Some(door),
        )
        .map_err(|e| format!("{e:?}"))?;
        let result = lcl::door(&mut City { live: self }, &p, id, at);
        self.inner.drain(&p);
        result.map_err(|e| format!("LostCityListeners: {e:?}"))
    }

    /// The knife-on-branch lambda `(player, used, with)`.
    pub fn lost_city_use(
        &mut self,
        player: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let super::items::Node::Player(player) = player else {
            return Err("LostCityListeners: a knife used by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = lcl::knife(&mut City { live: self }, &p);
        self.inner.drain(&p);
        result.map_err(|e| format!("LostCityListeners: {e:?}"))
    }

    /// Whether the NPC is a Tree Spirit DramenTreeHook made.
    pub fn is_tree_spirit(&self, npc: &P) -> bool {
        self.content.lost_city.spirits.contains_key(&npc.node())
    }

    /// TreeSpiritNPC.handleTickActions' own part (the kernel's NPC tick is
    /// its super call, right after).
    pub fn tree_spirit_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        if !self.is_tree_spirit(npc) {
            return None;
        }
        let target = self
            .content
            .lost_city
            .spirits
            .get(&npc.node())
            .cloned()
            .flatten();
        let result = tsn::tick(&mut Spirit { live: self }, npc);
        if let Some(target) = target {
            self.inner.drain(&target);
        }
        Some(result.map_err(|e| crate::world::npc::Error::Binding(format!("TreeSpiritNPC: {e:?}"))))
    }

    /// TreeSpiritNPC.finalizeDeath after NPC's.
    pub fn tree_spirit_death(&mut self, npc: &P, killer: &P) -> std::result::Result<(), String> {
        self.content.lost_city.spirits.remove(&npc.node());
        let killer = if self.inner.is_player_node(killer.node()) {
            tsn::Killer::Player(killer.clone())
        } else {
            tsn::Killer::Npc(killer.clone())
        };
        let result = tsn::finalize_death(&mut Spirit { live: self }, npc, &killer);
        if let tsn::Killer::Player(p) = &killer {
            self.inner.drain(p);
        }
        result.map_err(|e| format!("TreeSpiritNPC.finalizeDeath: {e:?}"))
    }
}

/// CaveMonk's (`world::content::entrana::cave_monk::Host`): the prayer
/// points and their drain are the combat host's, the teleport the
/// player's `properties.teleportLocation`.
impl crate::world::content::entrana::cave_monk::Host for Live {
    fn prayer_points(&mut self, player: &NodeHandle) -> Result<f64> {
        crate::world::combat_pulse::Host::prayer_points(self, &P(player.clone())).map_err(bind)
    }
    fn decrement_prayer_points(&mut self, player: &NodeHandle, amount: f64) -> Result<()> {
        crate::world::combat_pulse::Host::decrement_prayer_points(self, &P(player.clone()), amount)
            .map_err(bind)
    }
    fn set_teleport_location(&mut self, player: &NodeHandle, [x, y, z]: [i32; 3]) -> Result<()> {
        let actor = self.inner.state.actor(player.node).map_err(bind)?;
        actor.queue.state.write().entity.teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
}
