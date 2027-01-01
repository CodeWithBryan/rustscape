//! Troll Stronghold in the live world (docs/troll-stronghold.md, "The live
//! binding"): `TrollStrongholdListener`'s lambdas (the arena's entrance and
//! exit, the prison door, Twig's and Berry's pickpocketing, the two cell doors
//! with Mad Eadgar's and Godric's walks home, the stronghold's exit and its
//! secret door), `DadDialogue` with `DadDialogueFile`, and the classes
//! `DadNpc` (the champion's challenge, his surrender under 30 life points, his
//! death), `TrollGeneralsNpc` (the prison key), `TwigNpc` and `BerryNpc` (the
//! sleeping guards waking when attacked, the cell keys), written over the live
//! world's services with the original's messages, ids, checks and their order.
//! No corpus checks them: the scenario `tests/live_quests/troll_stronghold.toml`
//! walks them.
//!
//! The pulses are kept as tasks run at the start of each tick
//! ([`Live::troll_stronghold_tick`]). A player's pickpocket and Dad's
//! surrender dialogue are dropped at the player's logout; the NPCs' walks home
//! and the guards' transforms hold no player and run on.
use super::{P, host::Live};
use crate::world::{
    combat_swing::{self as cs, BattleState, CombatStyle},
    content::{
        Actor, Anim, ApiContainer, ItemArg, Services,
        burthorpe::{death_plateau::TROLL_STRONGHOLD, files as f},
        listener::ListenerHost,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, Plugin, PluginBody,
        Result, START_DIALOGUE,
    },
    dialogue_dsl::{Dialogue, api},
    doors::{self, Location},
    interaction_listeners::{self as listeners, Function, FunctionKind},
    npc_behaviour as nb,
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn nberr(e: Error) -> nb::Error {
    nb::Error::Binding(format!("{e:?}"))
}
type R<T> = std::result::Result<T, String>;

/// The scanned classes this module installs.
pub const LISTENER_CLASS: &str =
    "content.region.asgarnia.burthorpe.quest.trollstronghold.TrollStrongholdListener";
pub const DAD_DIALOGUE_CLASS: &str =
    "content.region.asgarnia.burthorpe.quest.trollstronghold.DadDialogue";
pub const DAD_NPC_CLASS: &str = "content.region.asgarnia.burthorpe.quest.trollstronghold.DadNpc";
pub const GENERALS_CLASS: &str =
    "content.region.asgarnia.burthorpe.quest.trollstronghold.TrollGeneralsNpc";
pub const TWIG_CLASS: &str = "content.region.asgarnia.burthorpe.quest.trollstronghold.TwigNpc";
pub const BERRY_CLASS: &str = "content.region.asgarnia.burthorpe.quest.trollstronghold.BerryNpc";

/// `Scenery.ARENA_ENTRANCE_3782/3783`, `ARENA_EXIT_3785/3786`,
/// `PRISON_DOOR_3780`, `CELL_DOOR_3765` (Mad Eadgar's), `CELL_DOOR_3767`
/// (Godric's), `EXIT_3761`, `SECRET_DOOR_3762`.
const ARENA_ENTRANCE: [i32; 2] = [3782, 3783];
const ARENA_EXIT: [i32; 2] = [3785, 3786];
const PRISON_DOOR: i32 = 3780;
const EADGAR_CELL: i32 = 3765;
const GODRIC_CELL: i32 = 3767;
const EXIT: i32 = 3761;
const SECRET_DOOR: i32 = 3762;
/// `Items.PRISON_KEY_3135`, `CELL_KEY_1_3136`, `CELL_KEY_2_3137`.
pub const PRISON_KEY: i32 = 3135;
pub const CELL_KEY_1: i32 = 3136;
pub const CELL_KEY_2: i32 = 3137;
/// `NPCs.DAD_1125`, `TROLL_GENERAL_1115..1117`, `TWIG_1126` (awake),
/// `TWIG_1128` (asleep), `BERRY_1127`, `BERRY_1129`, `EADGAR_1113`,
/// `GODRIC_1114`.
pub const DAD: i32 = 1125;
pub const GENERALS: [i32; 3] = [1115, 1116, 1117];
pub const TWIG_AWAKE: i32 = 1126;
pub const TWIG_ASLEEP: i32 = 1128;
pub const BERRY_AWAKE: i32 = 1127;
pub const BERRY_ASLEEP: i32 = 1129;
pub const EADGAR: i32 = 1113;
pub const GODRIC: i32 = 1114;
/// `Skills.THIEVING`.
const THIEVING: i32 = 17;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TsLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for TsLambda {}

/// The listener's lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    ArenaEntrance,
    ArenaExit,
    PrisonDoor,
    PickpocketTwig,
    PickpocketBerry,
    KeyOnEadgarCell,
    EadgarCell,
    KeyOnGodricCell,
    GodricCell,
    Exit,
    SecretDoor,
}

/// A world pulse of the module.
enum Task {
    /// The pickpocket pulse (`Pulse()`, its `counter`), Twig's or Berry's.
    Pickpocket {
        player: P,
        npc: P,
        counter: i32,
        twig: bool,
    },
    /// DadNpc.checkImpact's pulse: DadDialogueFile(3) on its second run.
    Surrender { player: P, dad: P, counter: i32 },
    /// `transformNpc(npc, id, 50)`'s restore (`reTransform`).
    Restore { npc: P, at: i32 },
    /// A prisoner's walk home (`Pulse(0)`, its `stage`, `trigger`,
    /// `targetLocation` and `count`).
    Escort {
        npc: P,
        door: doors::Handle,
        godric: bool,
        stage: i32,
        trigger: bool,
        target: [i32; 3],
        count: i32,
    },
}

/// The module's state in the world.
#[derive(Default)]
pub struct TrollStrongholdWorld {
    installed: bool,
    classes: bool,
    tasks: Vec<Task>,
}

fn stage_of(live: &mut Live, p: &P) -> Result<i32> {
    quest_value(live, &p.0, TROLL_STRONGHOLD, QuestCall::ApiStage)
}
fn set_stage(live: &mut Live, p: &P, stage: i32) -> Result<()> {
    quest_value(live, &p.0, TROLL_STRONGHOLD, QuestCall::ApiSetStage(stage)).map(|_| ())
}

impl Live {
    /// The listeners, the dialogue and the NPC classes of the scanned classes.
    pub fn install_troll_stronghold(&mut self) -> R<()> {
        let initializable = crate::startup::scan::section("scan.initializable");
        self.content.troll_stronghold.classes = initializable.contains(&DAD_NPC_CLASS);
        if initializable.contains(&DAD_DIALOGUE_CLASS) {
            let plugin = Plugin::prototype(DadDialogue);
            let registry = self.round.talk.registry.clone();
            registry
                .add(DAD, Some(&plugin))
                .map_err(|e| format!("{DAD_DIALOGUE_CLASS}: {e:?}"))?;
        }
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&LISTENER_CLASS) {
            return Ok(());
        }
        self.content.troll_stronghold.installed = true;
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f = |kind: FunctionKind, l: Lambda| Function::new(kind, LISTENER_CLASS, TsLambda(l));
        let s = |e: listeners::Error| format!("{e:?}");
        let scenery = listeners::Kind::Scenery.ordinal();
        let npc = listeners::Kind::Npc.ordinal();
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(FunctionKind::On, l))
                .map_err(s)
        };
        let use_with = |used: i32, with: i32, l: Lambda| {
            registry
                .add_use_ids(scenery, used, &[with], f(FunctionKind::UseWith, l))
                .map_err(s)
        };
        // defineListeners, in the source's order.
        on(&ARENA_ENTRANCE, scenery, &["open"], Lambda::ArenaEntrance)?;
        on(&ARENA_EXIT, scenery, &["open"], Lambda::ArenaExit)?;
        on(&[PRISON_DOOR], scenery, &["unlock"], Lambda::PrisonDoor)?;
        on(&[TWIG_ASLEEP], npc, &["pickpocket"], Lambda::PickpocketTwig)?;
        on(
            &[BERRY_ASLEEP],
            npc,
            &["pickpocket"],
            Lambda::PickpocketBerry,
        )?;
        use_with(CELL_KEY_1, EADGAR_CELL, Lambda::KeyOnEadgarCell)?;
        on(&[EADGAR_CELL], scenery, &["unlock"], Lambda::EadgarCell)?;
        use_with(CELL_KEY_2, GODRIC_CELL, Lambda::KeyOnGodricCell)?;
        on(&[GODRIC_CELL], scenery, &["unlock"], Lambda::GodricCell)?;
        on(&[EXIT], scenery, &["open"], Lambda::Exit)?;
        on(&[SECRET_DOOR], scenery, &["open"], Lambda::SecretDoor)?;
        Ok(())
    }

    /// An `on` lambda `(player, node)`.
    pub fn troll_stronghold_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Troll Stronghold: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.ts_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Troll Stronghold {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn troll_stronghold_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        _used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Troll Stronghold: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let door = scenery_of(with);
        let result = door.and_then(|door| match lambda {
            Lambda::KeyOnEadgarCell => self.ts_cell(&p, door, false),
            Lambda::KeyOnGodricCell => self.ts_cell(&p, door, true),
            _ => Err(Error::Binding(format!(
                "{lambda:?} is not a use-with lambda"
            ))),
        });
        self.inner.drain(&p);
        result
            .map(|_| true)
            .map_err(|e| format!("Troll Stronghold {lambda:?}: {e:?}"))
    }

    fn ts_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> Result<bool> {
        match lambda {
            Lambda::ArenaEntrance => {
                // Only get the dialogue once.
                if stage_of(self, p)? == 1 {
                    self.ts_dad_file(p, 1, None)?;
                }
                if stage_of(self, p)? > 0 {
                    self.ts_door(p, node)?;
                } else {
                    self.ts_message(p, "You need to start the Troll Stronghold quest.")?;
                }
            }
            Lambda::ArenaExit => {
                if stage_of(self, p)? < 5 {
                    self.ts_dad_file(p, 1, None)?;
                } else {
                    self.ts_door(p, node)?;
                }
            }
            Lambda::PrisonDoor => {
                if stage_of(self, p)? >= 8 {
                    self.ts_door(p, node)?;
                } else if self.api_in_inventory(&p.0, PRISON_KEY, 1)? {
                    if stage_of(self, p)? == 5 {
                        set_stage(self, p, 8)?;
                    }
                    if self.api_remove_item(
                        &p.0,
                        ItemArg::Id(PRISON_KEY),
                        ApiContainer::Inventory,
                    )? {
                        self.ts_door(p, node)?;
                        self.ts_message(p, "You unlock the prison door.")?;
                    }
                } else {
                    self.ts_message(p, "The prison door is locked.")?;
                }
            }
            Lambda::PickpocketTwig | Lambda::PickpocketBerry => {
                let super::items::Node::Npc(npc) = node else {
                    return Err(Error::Null);
                };
                // player.lock(): every action lock, with no end.
                self.ts_lock(p)?;
                self.content.troll_stronghold.tasks.push(Task::Pickpocket {
                    player: p.clone(),
                    npc: P(npc.clone()),
                    counter: 0,
                    twig: lambda == Lambda::PickpocketTwig,
                });
            }
            Lambda::EadgarCell | Lambda::GodricCell => {
                let door = scenery_of(node)?;
                self.ts_cell(p, door, lambda == Lambda::GodricCell)?;
            }
            Lambda::Exit => {
                self.set_teleport_location_of(p.node(), [2827, 3646, 0])
                    .map_err(Error::Binding)?;
            }
            Lambda::SecretDoor => {
                if stage_of(self, p)? >= 8 {
                    self.set_teleport_location_of(p.node(), [2824, 10050, 0])
                        .map_err(Error::Binding)?;
                } else {
                    self.ts_message(p, "The door is locked.")?;
                }
            }
            _ => return Err(Error::Binding(format!("{lambda:?} is not an `on` lambda"))),
        }
        Ok(true)
    }

    /// `unlockMadEadgarCellDoor` / `unlockGodricCellDoor`: the key checked
    /// (and kept), the stage moved on, the prisoner's line and his walk home.
    fn ts_cell(&mut self, p: &P, door: doors::Handle, godric: bool) -> Result<()> {
        let key = if godric { CELL_KEY_2 } else { CELL_KEY_1 };
        if !self.api_in_inventory(&p.0, key, 1)? {
            return self.ts_message(p, "The cell door is locked.");
        }
        self.ts_message(p, "You unlock the cell door.")?;
        let (first, second) = if godric { (10, 11) } else { (9, 11) };
        let other = if godric { 9 } else { 10 };
        match stage_of(self, p)? {
            8 => set_stage(self, p, first)?,
            s if s == other => set_stage(self, p, second)?,
            _ => {}
        }
        // findNPC(id)!!.
        let id = if godric { GODRIC } else { EADGAR };
        let npc = self.ts_find_npc(id)?.ok_or(Error::Null)?;
        let line = if godric {
            "Thank you, my friend."
        } else {
            "Thanks! I'm off back home!"
        };
        self.content_send_npc_dialogue(p, id, F::Friendly, false, line)?;
        if !godric {
            // npc.walkRadius = 40.
            self.ts_fields(&npc, |f| f.radius = 40)?;
        }
        self.content.troll_stronghold.tasks.push(Task::Escort {
            npc,
            door,
            godric,
            stage: 0,
            trigger: true,
            target: [0, 0, 0],
            count: 0,
        });
        Ok(())
    }

    /// `handleAutowalkDoor(player, node.asScenery())`.
    fn ts_door(&mut self, p: &P, node: &super::items::Node) -> Result<()> {
        let door = scenery_of(node)?;
        ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
        Ok(())
    }

    fn ts_message(&mut self, p: &P, text: &str) -> Result<()> {
        self.inner.message(p, text).map_err(bind)
    }

    /// `player.lock()`.
    fn ts_lock(&mut self, p: &P) -> Result<()> {
        let state = &mut self.inner.state;
        state
            .locks(&p.0)
            .map_err(bind)?
            .lock(i32::MAX, state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }

    /// `openDialogue(player, DadDialogueFile(n), dad)`: `dad` the NPC, else
    /// `findNPC(NPCs.DAD_1125)!!`.
    fn ts_dad_file(&mut self, p: &P, n: i32, dad: Option<P>) -> Result<()> {
        let dad = match dad {
            Some(dad) => dad,
            None => self.ts_find_npc(DAD)?.ok_or(Error::Null)?,
        };
        let file = File::new(DadDialogueFile(n));
        api::open_dialogue(self, &p.0, &Dialogue::File(file), &[d::Arg::Npc(dad)])
    }

    /// `Repository.findNPC(id)`: the first active NPC of the type.
    fn ts_find_npc(&mut self, id: i32) -> Result<Option<P>> {
        let node = self
            .inner
            .npcs
            .rows
            .iter()
            .find(|(_, row)| row.id == id && row.active)
            .map(|(node, _)| *node);
        match node {
            None => Ok(None),
            Some(node) => self
                .inner
                .state
                .retain_node(node)
                .map(|h| Some(P(h)))
                .map_err(bind),
        }
    }

    fn ts_fields(&mut self, npc: &P, f: impl FnOnce(&mut crate::world::npc::Fields)) -> Result<()> {
        let row = self.inner.npcs.rows.get(&npc.node()).ok_or(Error::Null)?;
        f(&mut row.brain.fields.write());
        Ok(())
    }

    fn ts_npc_id(&self, npc: &P) -> Option<i32> {
        self.inner.npcs.rows.get(&npc.node()).map(|row| row.id)
    }

    fn ts_location(&self, node: usize) -> Result<[i32; 3]> {
        Ok(self
            .inner
            .state
            .node_location(node)
            .map_err(bind)?
            .ok_or(Error::Null)?
            .coordinates())
    }

    /// `npc.skills.lifepoints = amount`.
    fn ts_set_lifepoints(&mut self, npc: &P, amount: i32) -> Result<()> {
        self.inner
            .npcs
            .rows
            .get_mut(&npc.node())
            .ok_or(Error::Null)?
            .lifepoints = amount.max(0);
        Ok(())
    }

    /// `this.transform(id)` keeping the life points (TwigNpc's and BerryNpc's).
    fn ts_transform_keeping(&mut self, npc: &P, id: i32) -> Result<()> {
        let lifepoints = cs::Host::lifepoints(self, npc).map_err(bind)?;
        self.npc_transform(npc.node(), id).map_err(bind)?;
        self.ts_set_lifepoints(npc, lifepoints)
    }

    /// `forceWalk(npc, location, "dumb")`.
    fn ts_force_walk(&mut self, npc: &P, [x, y, z]: [i32; 3]) -> Result<()> {
        let node = npc.node();
        self.with_walk(|world| {
            let path = world.find_path(
                node,
                Location::new(x, y, z),
                crate::world::movement::DUMB,
                true,
            )?;
            world.walk_path(node, path)
        })
        .map_err(bind)
    }

    /// `produceGroundItem(killer, id, 1, location)`: GroundItemManager.create
    /// with the killer as owner.
    fn ts_drop(&mut self, killer: &P, id: i32, at: [i32; 3]) -> Result<()> {
        let [x, y, z] = at;
        let item = crate::definitions::item::Shared::new(crate::inventory::item::Item::new(
            id,
            1,
            1000,
            &self.inner.items,
        ));
        self.ground_create(item, Some(Location::new(x, y, z)), Some(killer.0.clone()))
            .map_err(bind)?;
        self.inner.drain(killer);
        Ok(())
    }

    /// The module's NPC class of the NPC, when its class is installed.
    fn ts_class(&self, npc: &P) -> Option<Class> {
        if !self.content.troll_stronghold.classes {
            return None;
        }
        match self.ts_npc_id(npc)? {
            DAD => Some(Class::Dad),
            id if GENERALS.contains(&id) => Some(Class::General),
            TWIG_AWAKE | TWIG_ASLEEP => Some(Class::Twig),
            BERRY_AWAKE | BERRY_ASLEEP => Some(Class::Berry),
            _ => None,
        }
    }

    /// Whether the NPC's runtime class is one of this module's.
    pub fn is_troll_stronghold_npc(&self, npc: &P) -> bool {
        self.ts_class(npc).is_some()
    }

    /// The classes' `finalizeDeath(killer)`: `None` when the NPC is not one.
    pub fn ts_finalize_death(&mut self, npc: &P, killer: &P) -> Option<R<()>> {
        let class = self.ts_class(npc)?;
        Some(
            self.ts_death(class, npc, killer)
                .map_err(|e| format!("{class:?}.finalizeDeath: {e:?}")),
        )
    }

    fn ts_death(&mut self, class: Class, npc: &P, killer: &P) -> Result<()> {
        let base = |live: &mut Live| {
            crate::world::npc_death::npc_finalize_death(live, &npc.0, &killer.0).map_err(bind)
        };
        // `killer as Player` / `killer!!.asPlayer()`: a non-player killer is
        // the original's ClassCastException (NullPointerException for Dad).
        if !self.inner.is_player_node(killer.node()) {
            return Err(Error::Null);
        }
        match class {
            Class::Dad => {
                // In case Dad gets one shotted to death.
                base(self)?;
                if stage_of(self, killer)? == 4 {
                    set_stage(self, killer, 5)?;
                }
            }
            Class::General => {
                let at = self.ts_location(npc.node())?;
                if (1..=7).contains(&stage_of(self, killer)?) {
                    self.ts_drop(killer, PRISON_KEY, at)?;
                }
                base(self)?;
            }
            Class::Twig | Class::Berry => {
                let at = self.ts_location(npc.node())?;
                if (8..=10).contains(&stage_of(self, killer)?) {
                    let key = if class == Class::Twig {
                        CELL_KEY_1
                    } else {
                        CELL_KEY_2
                    };
                    self.ts_drop(killer, key, at)?;
                }
                base(self)?;
            }
        }
        self.inner.drain(killer);
        Ok(())
    }

    /// The classes' `handleTickActions` own part, after the kernel's (their
    /// super call): Dad's `RandomFunction.roll(35)` (drawn, nothing done), a
    /// guard returning to its spawn put back to sleep.
    pub fn ts_npc_tick(&mut self, npc: &P) -> Option<R<()>> {
        let class = self.ts_class(npc)?;
        let result = match class {
            Class::Dad => cs::Host::next_int(self, 35).map(|_| ()).map_err(bind),
            Class::Twig | Class::Berry => {
                let (awake, asleep) = if class == Class::Twig {
                    (TWIG_AWAKE, TWIG_ASLEEP)
                } else {
                    (BERRY_AWAKE, BERRY_ASLEEP)
                };
                let returning = matches!(
                    self.inner.attribute(npc.node(), "return-to-spawn"),
                    Some(super::combat::Attr::Bool(true))
                );
                if returning && self.ts_npc_id(npc) == Some(awake) {
                    self.ts_transform_keeping(npc, asleep)
                } else {
                    Ok(())
                }
            }
            Class::General => Ok(()),
        };
        Some(result.map_err(|e| format!("{class:?}.handleTickActions: {e:?}")))
    }

    /// DadNpc.isAttackable (after super's answer `attackable`).
    fn ts_dad_attackable(&mut self, dad: &P, attacker: &P, attackable: bool) -> Result<bool> {
        // entity.asPlayer(): an NPC attacker is the original's NullPointerException.
        if !self.inner.is_player_node(attacker.node()) {
            return Err(Error::Null);
        }
        match stage_of(self, attacker)? {
            3 => {
                self.ts_dad_file(attacker, 2, Some(dad.clone()))?;
                self.inner.drain(attacker);
                Ok(false)
            }
            4 => Ok(attackable),
            5..=100 => {
                self.ts_message(attacker, "You don't need to fight him again.")?;
                self.inner.drain(attacker);
                Ok(false)
            }
            _ => Ok(attackable),
        }
    }

    /// DadNpc.checkImpact (after super's): under 30 life points both combat
    /// pulses stop, stage 4 moves to 5, and the surrender dialogue follows.
    fn ts_dad_impact(&mut self, dad: &P, attacker: Option<&P>) -> Result<()> {
        if cs::Host::lifepoints(self, dad).map_err(bind)? >= 30 {
            return Ok(());
        }
        let player = attacker.ok_or(Error::Null)?.clone();
        cs::Host::stop_combat_pulse(self, &player).map_err(bind)?;
        cs::Host::stop_combat_pulse(self, dad).map_err(bind)?;
        if !self.inner.is_player_node(player.node()) {
            return Err(Error::Null);
        }
        if stage_of(self, &player)? == 4 {
            set_stage(self, &player, 5)?;
        }
        self.inner.drain(&player);
        self.content.troll_stronghold.tasks.push(Task::Surrender {
            player,
            dad: dad.clone(),
            counter: 0,
        });
        Ok(())
    }

    /// TwigNpc's and BerryNpc's isAttackable: a sleeping guard wakes up.
    fn ts_guard_attackable(&mut self, npc: &P, class: Class) -> Result<()> {
        let (awake, asleep) = if class == Class::Twig {
            (TWIG_AWAKE, TWIG_ASLEEP)
        } else {
            (BERRY_AWAKE, BERRY_ASLEEP)
        };
        if self.ts_npc_id(npc) == Some(asleep) {
            self.ts_transform_keeping(npc, awake)?;
        }
        Ok(())
    }

    /// The pulses due this tick.
    pub fn troll_stronghold_tick(&mut self) {
        let tasks = std::mem::take(&mut self.content.troll_stronghold.tasks);
        let mut kept = Vec::new();
        for task in tasks {
            match self.ts_task(task) {
                Ok(Some(task)) => kept.push(task),
                Ok(None) => {}
                Err(e) => self
                    .inner
                    .log_line(format!("a Troll Stronghold pulse failed: {e:?}")),
            }
        }
        // Tasks made while these ran come after the kept ones.
        kept.append(&mut self.content.troll_stronghold.tasks);
        self.content.troll_stronghold.tasks = kept;
    }

    /// One task's run: `Some` to run again next tick.
    fn ts_task(&mut self, task: Task) -> Result<Option<Task>> {
        match task {
            Task::Pickpocket {
                player,
                npc,
                counter,
                twig,
            } => {
                if !self.inner.players.contains_key(&player.node()) {
                    return Ok(None);
                }
                let name = if twig { "Twig" } else { "Berry" };
                let next = counter + 1;
                let result = match counter {
                    0 => {
                        if self.api_get_dyn_level(&player.0, THIEVING)? >= 30 {
                            self.api_animate(Actor::Player(&player.0), Anim::new(881), false)?;
                            None
                        } else {
                            let m =
                                format!("You need to be a level 30 thief to pickpocket {name}.");
                            self.ts_message(&player, &m)?;
                            Some(())
                        }
                    }
                    3 => {
                        if self.ts_success(&player)? {
                            if (8..=10).contains(&stage_of(self, &player)?) {
                                let key = if twig { CELL_KEY_1 } else { CELL_KEY_2 };
                                self.api_add_item(&player.0, key, 1, ApiContainer::Inventory)?;
                                let m = format!("You find a small key on {name}.");
                                self.ts_message(&player, &m)?;
                            } else {
                                let m = format!("You find nothing on {name}.");
                                self.ts_message(&player, &m)?;
                            }
                        } else {
                            self.npc_chat(npc.node(), "What you think you doing?".into())
                                .map_err(bind)?;
                            // transformNpc(npc, awake, 50).
                            let awake = if twig { TWIG_AWAKE } else { BERRY_AWAKE };
                            self.npc_transform(npc.node(), awake).map_err(bind)?;
                            let at = self.inner.ticks + 50;
                            self.content.troll_stronghold.tasks.push(Task::Restore {
                                npc: npc.clone(),
                                at,
                            });
                            self.combat_attack(&npc, &player).map_err(bind)?;
                        }
                        self.inner.state.locks(&player.0).map_err(bind)?.unlock();
                        Some(())
                    }
                    _ => None,
                };
                self.inner.drain(&player);
                Ok(match result {
                    Some(()) => None,
                    None => Some(Task::Pickpocket {
                        player,
                        npc,
                        counter: next,
                        twig,
                    }),
                })
            }
            Task::Surrender {
                player,
                dad,
                counter,
            } => {
                if !self.inner.players.contains_key(&player.node()) {
                    return Ok(None);
                }
                if counter == 1 {
                    self.ts_dad_file(&player, 3, Some(dad))?;
                    self.inner.drain(&player);
                    return Ok(None);
                }
                Ok(Some(Task::Surrender {
                    player,
                    dad,
                    counter: counter + 1,
                }))
            }
            Task::Restore { npc, at } => {
                if self.inner.ticks < at {
                    return Ok(Some(Task::Restore { npc, at }));
                }
                if self.inner.node_active(npc.node()) {
                    // NPC.reTransform(): the original id unless already it.
                    let original = self.content.spawning.original.get(&npc.node()).copied();
                    if let Some(original) = original
                        && self.ts_npc_id(&npc) != Some(original)
                    {
                        self.npc_transform(npc.node(), original).map_err(bind)?;
                    }
                }
                Ok(None)
            }
            Task::Escort {
                npc,
                door,
                godric,
                mut stage,
                mut trigger,
                mut target,
                mut count,
            } => {
                if !self.inner.node_active(npc.node()) {
                    return Ok(None);
                }
                if self.ts_location(npc.node())? == target {
                    stage += 1;
                    trigger = true;
                }
                let y = if godric { 10078 } else { 10082 };
                if trigger {
                    trigger = false;
                    match stage {
                        0 => {
                            self.ts_force_walk(&npc, [2831, y, 0])?;
                            self.ts_fields(&npc, |f| {
                                f.radius = 11;
                                f.walks = false;
                            })?;
                            target = [2831, y, 0];
                        }
                        1 => {
                            ListenerHost::handle_autowalk_door(self, &npc.0, Some(&door))?;
                            target = [2832, y, 0];
                        }
                        // Delay 2 ticks for the door to finish handling.
                        4 => {
                            self.ts_force_walk(&npc, [2836, y, 0])?;
                            target = [2836, y, 0];
                        }
                        5 => {
                            self.ts_force_walk(&npc, [2836, 10061, 0])?;
                            target = [2836, 10061, 0];
                        }
                        6 => {
                            self.ts_force_walk(&npc, [2824, 10050, 0])?;
                            target = [2824, 10050, 0];
                        }
                        7 => {
                            // Out of sight death to trigger respawn.
                            self.set_teleport_location_of(npc.node(), [2823, 10035, 0])
                                .map_err(Error::Binding)?;
                            self.ts_end_escort(&npc)?;
                            return Ok(None);
                        }
                        _ => {}
                    }
                }
                // Keep counting (Godric's pulse only: Mad Eadgar's never
                // counts), if more than 100 ticks, end this pulse as a failsafe.
                if godric {
                    count += 1;
                }
                if count > 100 {
                    self.ts_end_escort(&npc)?;
                    return Ok(None);
                }
                self.drain_all();
                Ok(Some(Task::Escort {
                    npc,
                    door,
                    godric,
                    stage,
                    trigger,
                    target,
                    count,
                }))
            }
        }
    }

    /// `npc.startDeath(null)`, `npc.setWalks(true)`.
    fn ts_end_escort(&mut self, npc: &P) -> Result<()> {
        super::combat::death::start_death(self, npc, None).map_err(bind)?;
        self.ts_fields(npc, |f| f.walks = true)?;
        self.drain_all();
        Ok(())
    }

    /// TrollStrongholdListener.success(player, THIEVING): the current level,
    /// `ceil((level * 50 - 30) / 30 / 3 * 4) >= RandomFunction.random(99)`.
    fn ts_success(&mut self, p: &P) -> Result<bool> {
        let level = f64::from(self.api_get_dyn_level(&p.0, THIEVING)?);
        let req = 30.0;
        let chance = ((level * 50.0 - req) / req / 3.0 * 4.0).ceil();
        let roll = cs::Host::next_int(self, 99).map_err(bind)?;
        Ok(chance >= f64::from(roll))
    }

    /// At a player's logout: their pickpocket and Dad's surrender dialogue
    /// go (the original's pulses would act on a departed player).
    pub fn troll_stronghold_logout(&mut self, node: usize) {
        self.content.troll_stronghold.tasks.retain(|t| match t {
            Task::Pickpocket { player, .. } | Task::Surrender { player, .. } => {
                player.node() != node
            }
            _ => true,
        });
    }
}

/// The module's NPC classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    Dad,
    General,
    Twig,
    Berry,
}

/// The classes' `isAttackable` and `checkImpact` as the NPC's runtime class
/// in the combat kernel.
pub struct TrollStrongholdClass;
impl nb::NpcClass<Live> for TrollStrongholdClass {
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        style: Option<CombatStyle>,
        message: bool,
    ) -> nb::Result<bool> {
        let attackable = nb::combat::npc_is_attackable(h, npc, attacker, style, message)?;
        match h.ts_class(npc) {
            Some(Class::Dad) => h
                .ts_dad_attackable(npc, attacker, attackable)
                .map_err(nberr),
            Some(class @ (Class::Twig | Class::Berry)) => {
                h.ts_guard_attackable(npc, class).map_err(nberr)?;
                Ok(attackable)
            }
            _ => Ok(attackable),
        }
    }
    fn check_impact(&self, h: &mut Live, npc: &P, state: &mut BattleState<Live>) -> nb::Result<()> {
        nb::combat::npc_check_impact(h, npc, state)?;
        if h.ts_class(npc) == Some(Class::Dad) {
            let attacker = state.entity.clone();
            h.ts_dad_impact(npc, attacker.as_ref()).map_err(nberr)?;
        }
        Ok(())
    }
}

/// `DadDialogue`.
pub struct DadDialogue;
impl PluginBody<Live> for DadDialogue {
    fn class_name(&self) -> &str {
        DAD_DIALOGUE_CLASS
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> Result<Vec<i32>> {
        Ok(vec![DAD])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, DadDialogue).map(Some)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, _: i32) -> Result<bool> {
        let p = P(this.player().ok_or(Error::Null)?);
        match stage_of(host, &p)? {
            3..=4 => match this.stage() {
                START_DIALOGUE => {
                    let m = "What tiny human do in troll arena? Dad challenge human to fight!";
                    this.npcl(host, Some(F::OldHappy), Some(&d::text(m)))?;
                    this.set_stage(this.stage() + 1);
                }
                1 => {
                    let t = [
                        f::topic(F::Thinking, "Why are you called Dad?", 2),
                        f::topic(F::Friendly, "I accept your challenge!", 3),
                        f::topic(F::Scared, "Eek! No thanks.", END_DIALOGUE),
                    ];
                    this.show_topics(host, &t)?;
                }
                2 => {
                    let m = "Troll named after first thing try to eat!";
                    this.npcl(host, Some(F::OldHappy), Some(&d::text(m)))?;
                    this.set_stage(1);
                }
                3 => {
                    let m = "Tiny human brave. Dad squish!";
                    this.npcl(host, Some(F::OldHappy), Some(&d::text(m)))?;
                    this.set_stage(this.stage() + 1);
                }
                4 => {
                    let dad = this.npc().ok_or(Error::Null)?;
                    host.ts_challenge(&dad, &p)?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            5..=100 => {
                host.ts_message(&p, "He doesn't seem interested in talking right now.")?;
            }
            _ => {}
        }
        host.inner.drain(&p);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// `npc!!.attack(player)`, Dad's life points reset to their maximum,
    /// stage 4.
    fn ts_challenge(&mut self, dad: &P, p: &P) -> Result<()> {
        self.combat_attack(dad, p).map_err(bind)?;
        let maximum = cs::Host::maximum_lifepoints(self, dad).map_err(bind)?;
        self.ts_set_lifepoints(dad, maximum)?;
        set_stage(self, p, 4)?;
        self.inner.drain(p);
        Ok(())
    }
}

/// `DadDialogueFile(dialogueNum)`.
pub struct DadDialogueFile(pub i32);
impl FileBody<Live> for DadDialogueFile {
    fn class_name(&self) -> &str {
        "DadDialogueFile"
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> Result<()> {
        let p = P(this.player().ok_or(Error::Null)?);
        let stage = this.stage(host)?;
        match (self.0, stage) {
            (1, START_DIALOGUE) => {
                let m = "No human pass through arena without defeating Dad!";
                f::npcl(host, this, F::OldHappy, m)?;
                this.set_stage(host, END_DIALOGUE)?;
                set_stage(host, &p, 3)?;
            }
            (2, START_DIALOGUE) => {
                f::npcl(host, this, F::OldNormal, "Tiny human brave. Dad squish!")?;
                this.set_stage(host, 1)?;
            }
            (2, 1) => {
                let dad = this.npc().ok_or(Error::Null)?;
                host.ts_challenge(&dad, &p)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            (3, START_DIALOGUE) => {
                f::npcl(host, this, F::OldNormal, "Stop! You win. Not hurt Dad.")?;
                this.set_stage(host, 1)?;
            }
            (3, 1) => {
                let t = [
                    f::topic(F::Friendly, "I'll be going now.", END_DIALOGUE),
                    f::topic(F::AngryWithSmile, "I'm not done yet! Prepare to die!", 2),
                ];
                f::topics(host, this, &t)?;
            }
            (3, 2) => {
                let dad = this.npc().ok_or(Error::Null)?;
                host.combat_attack(&p, &dad).map_err(bind)?;
                set_stage(host, &p, 5)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        host.inner.drain(&p);
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn scenery_of(node: &super::items::Node) -> Result<doors::Handle> {
    match node {
        super::items::Node::Scenery(o) => Ok(o.clone()),
        _ => Err(Error::Null),
    }
}
