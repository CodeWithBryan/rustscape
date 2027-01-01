//! Content script invocation in the live world: `ScriptProcessor` bodies
//! (`defineInteraction` handlers and the scripts they queue) run with the
//! whole world.
//!
//! A player's `Entity.tick` runs on the canonical state with
//! [`ScriptHost`] as its services. Every walk service is
//! [`super::walk::WalkHost`]'s, made over the same parts of the world for
//! the call; the script phases (`preMovement`, `postMovement`) run with the
//! host itself as `script_runtime::Bindings`, so a script's execution
//! reaches [`Live::content_script`] where the original invokes the lambda:
//! inside the phase, with its answer deciding what the processor does next.
//!
//! The canonical state is taken out of the world for the tick (the walk
//! kernel holds it) and put back around each script body, which sees the
//! world as every other content body does.
//!
//! Installed bodies: the gathering listeners' interaction scripts and the
//! scripts they queue ([`super::items::woodcutting`], [`super::items::mining`]),
//! and the global handlers' bank booth, chest and deposit box scripts
//! ([`super::banks`]). Anything else is
//! refused by name: where `InteractionListeners.run` would make its script
//! (`Live::script_installed`), and here.
use super::{
    P,
    host::Live,
    inner::Inner,
    walk::{self, WalkHost},
};
use crate::{
    pulses,
    scripts::{self, Arguments, Level, Strength},
    world::{
        component_objects::NativeObject,
        doors::Location,
        interaction::Approach,
        interaction_listeners::{Function, FunctionKind},
        legacy_interaction,
        movement::DestinationService,
        pathfinding::dispatch,
        player_walk::{self, Event, Node, NodeHandle, Query, Services, State},
        script_runtime::{self, Bindings},
        walk_request::Interfaces,
    },
};

/// A `defineInteraction` handler this world runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    /// `WoodcuttingListener::handleWoodcutting`.
    Woodcutting,
    /// `MiningListener::handleMining`.
    Mining,
    /// `FishingListener::handleFishing`.
    Fishing,
    /// MillingListener's hopper controls and flour bins
    /// (super::items::ingredients).
    Milling(crate::world::ingredients::Mill),
    /// DoogleLeafInteraction's "pick-leaf" (super::items::gertrudes_cat).
    Doogle,
}
impl Interaction {
    pub fn class(self) -> &'static str {
        match self {
            Self::Woodcutting => {
                "content.global.skill.gather.woodcutting.WoodcuttingListener$defineListeners$1"
            }
            Self::Mining => "content.global.skill.gather.mining.MiningListener$defineListeners$1",
            Self::Fishing => {
                "content.global.skill.gather.fishing.FishingListener$defineListeners$1"
            }
            Self::Milling(mill) => mill.class(),
            Self::Doogle => {
                "content.global.handlers.scenery.DoogleLeafInteraction$defineListeners$1"
            }
        }
    }
    /// The handler as the registry's function object.
    pub fn function(self) -> Function {
        Function::new(FunctionKind::Interaction, self.class(), self)
    }
}
impl NativeObject for Interaction {}

/// A script a content body queued (`queueScript(player, delay, strength)`),
/// with what its lambda captured.
pub enum Queued {
    /// A woodcutting body: the task and the tree it names.
    Woodcutting(
        crate::world::gathering::service::Task,
        crate::world::doors::Handle,
    ),
    /// BoneBuryListener's script: the bones' id and the item.
    BoneBury(i32, crate::inventory::item::Handle),
    /// TheDigSiteListeners' "steal-from" script: the rolled loot.
    DigsiteSteal(Vec<(i32, i32)>),
    /// PrayerAltarListener's script: the chaos altar's trap.
    AltarTrap,
    /// CraftItemWithLogScript's script: the craft's index and the amount.
    LogCraft(usize, i32),
    /// A stringing or arrow script of `fletching_assembly` with its amount.
    Assembly(crate::world::fletching_assembly::Job, i32),
    /// A bolt, dart, limb, gem or grapple script of `fletching_ammo` with
    /// its amount.
    Ammo(crate::world::fletching_ammo::Script, i32),
    /// A farming handler's script (super::items::farming).
    Farming(crate::world::farming::actions::Script),
    /// WildernessCourse's stepping stones: the `fail` the script captured.
    WildStones(bool),
    /// CanoeListener's chop-down and float scripts (super::items::agility::canoe).
    Canoe(crate::world::canoe::Script),
    /// SteppingStoneShortcut's: the destination and the offset.
    SteppingStones([i32; 3], (i32, i32)),
    /// StileShortcut's and the grapples' scripts.
    AgilityListener(crate::world::agility_grapples::Script),
    /// The Werewolf agility course's scripts (super::items::agility::werewolf).
    Werewolf(crate::world::agility_werewolf::Script),
    /// ContentAPI forceMove's script (StileShortcut's).
    ForceMove(crate::definitions::item::Shared<super::items::agility::ForceMove>),
    /// A dungeon entrance listener's script (super::items::dungeon_entrances):
    /// the script and the scenery it captured.
    Dungeon(
        crate::world::dungeon_entrances::Queued,
        crate::world::doors::Handle,
    ),
    /// A queued lambda of the standard book's listeners
    /// (`world::spells::modern`): home teleport and orb charging.
    ModernSpell(std::sync::Mutex<crate::world::spells::modern::Script>),
    /// MixScript's script (`world::cooking_recipes`): the mix and its sets.
    CookingMix(crate::world::cooking_recipes::Mix, i32),
    /// A brewing script (`world::brewing`: the vats, Kelda Stout, apple
    /// mush).
    Brewing(crate::world::brewing::Script),
    /// MysteriousRuinListener's scripts (the teleport into the altar, the
    /// equipment's varbits).
    Ruin(crate::world::runecrafting::ruins::Script),
    /// WorkbenchListeners' and StaySeated's scripts (super::workshop).
    Workshop(crate::world::construction::workshop::Script),
    /// A `world::global_items` queued script (EnchantedJewellery's
    /// teleport, super::house_tablet).
    GlobalItems(std::sync::Mutex<crate::world::global_items::Task<super::house_tablet::TabNode>>),
    /// A quest class's `queueScript` (super::quests).
    Quest(crate::world::quests::Queued),
    /// EctophialListener's "empty" script: the ectophial item it captured
    /// (super::ectophial).
    Ectophial(crate::inventory::item::Handle),
    /// An AFUBeaconListeners script (super::items::all_fired_up).
    AllFiredUp(crate::world::all_fired_up::Script),
    /// PyreSiteListener's ritual, by its id in `round.pyre`
    /// (super::items::pyre_site).
    PyreSite(u64),
    /// WallBeastNTrigger's two lambdas (super::wall_beast): the hole's runs
    /// on the NPC's own script queue.
    WallBeast(crate::world::wall_beast::Script<super::P>),
    /// A PlagueCityListeners or MournerKidnapDialogueFile script
    /// (super::plague_city): the kidnap mourners' runs on the mourner's own
    /// queue.
    PlagueCity(Box<super::plague_city::QueuedScript>),
    /// The Fremennik Trials' lyre concert (super::fremennik_trials).
    FremennikTrials(Box<super::fremennik_trials::QueuedConcert>),
    /// A Desert Treasure script (super::desert_treasure).
    DesertTreasure(super::desert_treasure::Script),
    /// A Horror from the Deep script (super::horror_from_the_deep).
    HorrorFromTheDeep(super::horror_from_the_deep::Script),
    /// A Dig Site script (super::dig_site).
    DigSite(super::dig_site::Script),
    /// A Waterfall Quest script (super::waterfall_quest).
    Waterfall(super::waterfall_quest::Script),
    /// JunglePotionListeners' findHerb script (super::jungle_potion).
    JunglePotion(super::jungle_potion::Script),
}
impl NativeObject for Queued {}

/// What a content body asks of the player's `ScriptProcessor`.
pub enum ScriptCall {
    /// `delayScript(player, ticks)`.
    Delay(i32),
    /// `keepRunning(player)`.
    KeepRunning,
    /// `restartScript(player)`.
    Restart,
    /// `stopExecuting(player)`.
    Stop,
    /// `clearScripts(player)`.
    Clear,
    /// `queueScript(player, delay, strength, persist, script)`.
    Queue(Function, i32, Strength, bool),
    /// The same `queueScript`, asked for at tick `at` (the first field) and
    /// handed over at a later tick start: the next execution `addToQueue`
    /// gave it at `at` (`Runtime::queue_script_from`).
    QueueFrom(i32, Function, i32, Strength, bool),
    /// `player.scripts.removeWeakScripts()`.
    RemoveWeak,
    /// `setCurrentScriptState(player, state)`: one below on the active
    /// script; without one, the warning and (in dev mode) the failure.
    SetState(i32),
}

fn refused(what: &str) -> scripts::Error {
    scripts::Error::Binding(format!("not ported in the live world: {what}"))
}

/// The walk services and script bindings of a player's `Entity.tick`, with
/// the whole world behind the script bodies.
pub struct ScriptHost<'a> {
    live: &'a mut Live,
    lines: Vec<String>,
}

impl ScriptHost<'_> {
    /// The walk host over the world's parts, as `Live::with_walk_host`
    /// makes it.
    fn host(&mut self) -> WalkHost<'_> {
        let Live {
            inner,
            walk,
            deferred,
            npc_views,
            ..
        } = &mut *self.live;
        let Inner {
            frames,
            players,
            not_ported,
            npcs,
            generators,
            combat,
            entity_hooks,
            varbits,
            ..
        } = inner;
        WalkHost {
            walk,
            frames,
            players,
            not_ported,
            deferred,
            log: &mut self.lines,
            npcs,
            random: generators,
            npc_views: Some(npc_views),
            combat,
            entity_hooks,
            varbits,
        }
    }
}

impl Services for ScriptHost<'_> {
    fn query(&mut self, state: &mut State, query: Query<'_>) -> player_walk::Result<bool> {
        self.host().query(state, query)
    }
    fn event(&mut self, state: &mut State, event: Event<'_>) -> player_walk::Result<()> {
        if let Event::Scripts(node, phase) = event {
            // The processor's phase with this host: a script's execution
            // reaches `invoke` below.
            let owner = state.retain_node(node)?;
            return script_runtime::phase(state, self, &owner, phase)
                .map_err(|e| player_walk::Error::Binding(format!("{e:?}")));
        }
        self.host().event(state, event)
    }
    fn interfaces(&self, _: &State, node: Node) -> player_walk::Result<Interfaces> {
        walk::interfaces_of(&self.live.inner.players, node)
    }
    fn region(&mut self, state: &mut State, l: &Location) -> player_walk::Result<Option<bool>> {
        self.host().region(state, l)
    }
    fn clipping(&mut self, state: &mut State, z: i32, x: i32, y: i32) -> player_walk::Result<i32> {
        self.host().clipping(state, z, x, y)
    }
    fn water_clipping(
        &mut self,
        state: &mut State,
        z: i32,
        x: i32,
        y: i32,
    ) -> player_walk::Result<i32> {
        self.host().water_clipping(state, z, x, y)
    }
    fn now_millis(&mut self) -> i64 {
        self.host().now_millis()
    }
    fn metrics_enabled(&self) -> bool {
        walk::METRICS_ENABLED
    }
    fn external_pulse(
        &mut self,
        state: &mut State,
        pulse: &pulses::Handle,
    ) -> pulses::Result<bool> {
        self.host().external_pulse(state, pulse)
    }
    fn external_inactive(
        &mut self,
        state: &mut State,
        pulse: &pulses::Handle,
    ) -> pulses::Result<bool> {
        self.host().external_inactive(state, pulse)
    }
    fn external_stop(&mut self, state: &mut State, pulse: &pulses::Handle) -> pulses::Result<()> {
        self.host().external_stop(state, pulse)
    }
    fn npc_finder(&mut self, state: &mut State, node: Node) -> player_walk::Result<Option<usize>> {
        self.host().npc_finder(state, node)
    }
    fn npc_supplier(
        &mut self,
        state: &mut State,
        node: Node,
    ) -> player_walk::Result<Option<dispatch::Supplier>> {
        self.host().npc_supplier(state, node)
    }
    fn npc_arrival(&mut self, state: &mut State, node: Node) -> player_walk::Result<bool> {
        self.host().npc_arrival(state, node)
    }
    fn node_active(&mut self, state: &mut State, node: Node) -> player_walk::Result<bool> {
        self.host().node_active(state, node)
    }
    fn interaction_arrival(
        &mut self,
        state: &mut State,
        approach: &Approach,
    ) -> player_walk::Result<bool> {
        self.host().interaction_arrival(state, approach)
    }
    fn delayed_interaction(
        &mut self,
        state: &mut State,
        task: &legacy_interaction::Task,
    ) -> player_walk::Result<bool> {
        self.host().delayed_interaction(state, task)
    }
    fn destination(
        &mut self,
        state: &mut State,
        mover: Option<Node>,
        target: Option<Node>,
        service: DestinationService,
    ) -> player_walk::Result<Option<Location>> {
        self.host().destination(state, mover, target, service)
    }
    fn door_destination(
        &mut self,
        state: &mut State,
        mover: Option<Node>,
        target: Option<Node>,
    ) -> player_walk::Result<Option<Location>> {
        self.host().door_destination(state, mover, target)
    }
    fn teleport_permitted(
        &mut self,
        state: &mut State,
        location: Option<Location>,
    ) -> player_walk::Result<bool> {
        self.host().teleport_permitted(state, location)
    }
}

impl Bindings for ScriptHost<'_> {
    fn modal_open(&mut self, state: &mut State, owner: &NodeHandle) -> scripts::Result<bool> {
        self.host().modal_open(state, owner)
    }
    fn interface_open(&mut self, state: &mut State, owner: &NodeHandle) -> scripts::Result<bool> {
        self.host().interface_open(state, owner)
    }
    fn chatbox_open(&mut self, state: &mut State, owner: &NodeHandle) -> scripts::Result<bool> {
        self.host().chatbox_open(state, owner)
    }
    fn close_interfaces(&mut self, state: &mut State, owner: &NodeHandle) -> scripts::Result<()> {
        self.host().close_interfaces(state, owner)
    }
    fn reset_animator(&mut self, state: &mut State, owner: &NodeHandle) -> scripts::Result<()> {
        self.host().reset_animator(state, owner)
    }
    fn node_description(
        &mut self,
        state: &mut State,
        node: Option<NodeHandle>,
    ) -> scripts::Result<String> {
        self.host().node_description(state, node)
    }
    fn face_location(
        &mut self,
        state: &mut State,
        node: NodeHandle,
        from: Option<Location>,
    ) -> scripts::Result<Option<Location>> {
        self.host().face_location(state, node, from)
    }
    fn center_location(
        &mut self,
        state: &mut State,
        node: NodeHandle,
    ) -> scripts::Result<Option<Location>> {
        self.host().center_location(state, node)
    }
    fn line_of_sight(
        &mut self,
        state: &mut State,
        owner: &NodeHandle,
        location: &Location,
    ) -> scripts::Result<bool> {
        self.host().line_of_sight(state, owner, location)
    }
    fn face(
        &mut self,
        state: &mut State,
        owner: &NodeHandle,
        location: Location,
    ) -> scripts::Result<()> {
        self.host().face(state, owner, location)
    }
    fn execution_equals(
        &mut self,
        state: &mut State,
        left: Option<Function>,
        right: Option<Function>,
    ) -> scripts::Result<bool> {
        self.host().execution_equals(state, left, right)
    }
    fn invoke(
        &mut self,
        state: &mut State,
        owner: &NodeHandle,
        execution: Option<Function>,
        arguments: Arguments<NodeHandle>,
    ) -> scripts::Result<bool> {
        // The lambda's call: the canonical state goes back into the world
        // for the body and comes out again for the rest of the phase.
        let function = execution.ok_or(scripts::Error::Null)?;
        std::mem::swap(&mut self.live.inner.state, state);
        let result = self.live.content_script(owner, &function, arguments);
        std::mem::swap(&mut self.live.inner.state, state);
        result
    }
    fn exception_text(
        &mut self,
        state: &mut State,
        error: &scripts::Error,
    ) -> scripts::Result<String> {
        self.host().exception_text(state, error)
    }
    fn log(
        &mut self,
        state: &mut State,
        owner: &str,
        level: Level,
        text: String,
    ) -> scripts::Result<()> {
        self.host().log(state, owner, level, text)
    }
    fn lock_entity(
        &mut self,
        state: &mut State,
        owner: &NodeHandle,
        ticks: i32,
    ) -> scripts::Result<()> {
        self.host().lock_entity(state, owner, ticks)
    }
}

impl Live {
    /// Runs a walking operation of a player's tick on the canonical state
    /// with the whole world behind its script bodies, then what the walk
    /// services deferred.
    pub fn with_script_host<T>(
        &mut self,
        f: impl FnOnce(&mut player_walk::World<'_, ScriptHost<'_>>) -> T,
    ) -> T {
        let spare = self.spare_state.take().unwrap_or_default();
        let mut state = std::mem::replace(&mut self.inner.state, spare);
        let mut host = ScriptHost {
            live: self,
            lines: Vec::new(),
        };
        let result = f(&mut state.context(&mut host));
        let lines = host.lines;
        self.spare_state = Some(std::mem::replace(&mut self.inner.state, state));
        self.after_walk(lines);
        result
    }

    /// Whether a `defineInteraction` handler is one this world runs.
    pub fn script_installed(function: &Function) -> bool {
        function.value::<Interaction>().is_some() || Self::bank_interaction(function).is_some()
    }

    /// A script's execution: the handler or queued lambda by identity.
    pub fn content_script(
        &mut self,
        owner: &NodeHandle,
        function: &Function,
        arguments: Arguments<NodeHandle>,
    ) -> scripts::Result<bool> {
        // The hole's lambda (super::wall_beast) and the kidnap mourners'
        // script (super::plague_city) are the NPC scripts.
        let npc_script = matches!(
            function.value::<Queued>().as_deref(),
            Some(Queued::WallBeast(_) | Queued::PlagueCity(_))
        ) || matches!(
            function.value::<Queued>().as_deref(),
            Some(Queued::DesertTreasure(script)) if script.on_npc()
        );
        if !npc_script && !self.inner.players.contains_key(&owner.node) {
            return Err(refused(
                "a content script of an entity that is not a player",
            ));
        }
        let p = P(owner.clone());
        let result = match arguments {
            Arguments::Interaction { target, stage } => {
                match function.value::<Interaction>().as_deref() {
                    Some(Interaction::Woodcutting) => self.woodcutting_script(&p, &target, stage),
                    Some(Interaction::Mining) => self.mining_script(&p, &target, stage),
                    Some(Interaction::Fishing) => self.fishing_script(&p, &target, stage),
                    // MillingListener's handlers do not read the stage or
                    // the target beyond its being scenery.
                    Some(Interaction::Milling(mill)) => {
                        let mill = *mill;
                        self.milling_handle(&p, mill, None)
                            .map_err(|e| scripts::Error::Binding(format!("MillingListener: {e:?}")))
                    }
                    // DoogleLeafInteraction's handleDoogle reads neither the
                    // node nor the stage.
                    Some(Interaction::Doogle) => self.gc_doogle(&p).map_err(|e| {
                        scripts::Error::Binding(format!("DoogleLeafInteraction: {e:?}"))
                    }),
                    // The global handlers' bank booth, chest and deposit
                    // box bodies (super::banks).
                    None => match Self::bank_interaction(function) {
                        Some(bank) => self.bank_script(&p, bank, &target, stage),
                        None => Err(refused("an interaction script this world did not install")),
                    },
                }
            }
            Arguments::Void { stage } => match function.value::<Queued>().as_deref() {
                Some(Queued::Woodcutting(task, tree)) => {
                    self.woodcutting_queued(&p, task, tree, stage)
                }
                Some(Queued::BoneBury(id, item)) => self.bone_bury_queued(&p, *id, item),
                Some(Queued::AltarTrap) => self.altar_trap_queued(&p),
                Some(Queued::Dungeon(script, object)) => {
                    self.dungeon_script_queued(&p, *script, object, stage)
                }
                Some(Queued::DigsiteSteal(loot)) => self.digsite_steal_queued(&p, loot, stage),
                Some(Queued::WildStones(fail)) => self.agility_stones_queued(&p, *fail, stage),
                Some(Queued::Canoe(script)) => self.canoe_queued(&p, *script, stage),
                Some(Queued::SteppingStones(dest, offset)) => {
                    self.agility_stepping_queued(&p, *dest, *offset)
                }
                Some(Queued::AgilityListener(script)) => {
                    self.agility_listener_queued(&p, *script, stage)
                }
                Some(Queued::Werewolf(script)) => self.werewolf_queued(&p, script, stage),
                Some(Queued::ForceMove(m)) => {
                    let mut body = m.read().clone();
                    let result = self.agility_force_move_queued(&p, &mut body);
                    *m.write() = body;
                    result
                }
                Some(Queued::LogCraft(craft, amount)) => {
                    self.log_fletching_queued(&p, *craft, *amount, stage)
                }
                Some(Queued::Assembly(job, amount)) => {
                    self.fletching_assembly_queued(&p, *job, *amount, stage)
                }
                Some(Queued::Ammo(script, amount)) => {
                    self.fletching_ammo_queued(&p, script, *amount, stage)
                }
                Some(Queued::Farming(script)) => self.farming_queued(&p, script, stage),
                Some(Queued::ModernSpell(script)) => self.modern_spell_script(&p, script, stage),
                Some(Queued::CookingMix(mix, sets)) => {
                    self.cooking_mix_queued(&p, mix, *sets, stage)
                }
                Some(Queued::Ruin(script)) => self.ruin_script(&p, *script, stage),
                Some(Queued::Brewing(script)) => self.brewing_queued(&p, *script, stage),
                Some(Queued::Workshop(script)) => self.workshop_queued(&p, script, stage),
                Some(Queued::GlobalItems(task)) => self.global_items_script(&p, task, stage),
                Some(Queued::Quest(script)) => self.quest_queued(&p, *script),
                Some(Queued::Ectophial(item)) => self.ectophial_queued(&p, item, stage),
                Some(Queued::AllFiredUp(script)) => self.all_fired_up_queued(&p, *script, stage),
                Some(Queued::PyreSite(id)) => self.pyre_site_queued(&p, *id, stage),
                Some(Queued::WallBeast(script)) => self.wall_beast_queued(script, stage),
                Some(Queued::PlagueCity(script)) => self.plague_city_queued(script, stage),
                Some(Queued::FremennikTrials(script)) => {
                    self.fremennik_trials_queued(script, stage)
                }
                Some(Queued::DesertTreasure(script)) => {
                    self.desert_treasure_queued(&p, script.clone(), stage)
                }
                Some(Queued::HorrorFromTheDeep(script)) => {
                    self.horror_from_the_deep_queued(&p, script.clone(), stage)
                }
                Some(Queued::DigSite(script)) => self.dig_site_queued(&p, *script, stage),
                Some(Queued::Waterfall(script)) => self.waterfall_quest_queued(&p, *script, stage),
                Some(Queued::JunglePotion(script)) => self.jungle_potion_queued(&p, script, stage),
                None => Err(refused("a queued script this world did not queue")),
            },
            Arguments::UseWith { .. } => Err(refused("use-with interaction scripts")),
        };
        self.inner.drain(&p);
        result
    }

    /// `Entity.tick`'s `scripts.preMovement()` of an NPC (the wall beast
    /// holes' queue, super::wall_beast), with the whole world behind the
    /// script bodies as a player's tick has.
    pub fn npc_script_phase(&mut self, owner: &NodeHandle) -> scripts::Result<()> {
        let spare = self.spare_state.take().unwrap_or_default();
        let mut state = std::mem::replace(&mut self.inner.state, spare);
        let mut host = ScriptHost {
            live: self,
            lines: Vec::new(),
        };
        let result = script_runtime::phase(&mut state, &mut host, owner, player_walk::Scripts::Pre);
        let lines = host.lines;
        self.spare_state = Some(std::mem::replace(&mut self.inner.state, state));
        self.after_walk(lines);
        result
    }

    /// A call of a content body into its player's `ScriptProcessor`.
    pub fn script_call(&mut self, p: &P, call: ScriptCall) -> scripts::Result<bool> {
        let owner = p.0.clone();
        if let ScriptCall::SetState(value) = call {
            let processor = self
                .inner
                .state
                .scripts(&owner)
                .map_err(script_runtime::error)?;
            match processor.active() {
                Some(script) => {
                    script.write().state = value.wrapping_sub(1);
                    return Ok(true);
                }
                None => {
                    self.inner.log_line(
                        "[WARN] ContentAPI: Tried to set a script state when no script was being ran!"
                            .into(),
                    );
                    if !self.inner.settings.dev_mode {
                        return Ok(false);
                    }
                    return Err(scripts::Error::Binding(
                        "java.lang.IllegalStateException: Script execution mistake - check stack trace and above warning log!".into(),
                    ));
                }
            }
        }
        if let ScriptCall::RemoveWeak = call {
            let processor = self
                .inner
                .state
                .scripts(&owner)
                .map_err(script_runtime::error)?;
            processor.remove_weak();
            return Ok(true);
        }
        self.with_walk_host(|state, host| {
            let processor = state.scripts(&owner).map_err(script_runtime::error)?;
            let mut ctx = script_runtime::Context::new(state, host, &processor)?;
            match call {
                ScriptCall::Delay(ticks) => processor.delay_script(ticks, state, &mut ctx),
                ScriptCall::KeepRunning => processor.keep_running(state, &mut ctx),
                ScriptCall::Restart => processor.restart_script(state, &mut ctx),
                ScriptCall::Stop => processor.stop_executing(state, &mut ctx),
                ScriptCall::Clear => {
                    processor.reset(state, &mut ctx)?;
                    Ok(true)
                }
                ScriptCall::RemoveWeak | ScriptCall::SetState(_) => Ok(true),
                ScriptCall::Queue(function, delay, strength, persist) => {
                    processor.queue_script(
                        Some(function),
                        delay,
                        strength,
                        persist,
                        state,
                        &mut ctx,
                    )?;
                    Ok(true)
                }
                ScriptCall::QueueFrom(at, function, delay, strength, persist) => {
                    processor.queue_script_from(
                        Some(function),
                        at,
                        delay,
                        strength,
                        persist,
                        state,
                        &mut ctx,
                    )?;
                    Ok(true)
                }
            }
        })
    }

    /// A clock of the player (`Clocks`' slot).
    pub fn script_clock(&mut self, p: &P, clock: usize) -> scripts::Result<i32> {
        let clocks = self
            .inner
            .state
            .clocks(&p.0)
            .map_err(script_runtime::error)?;
        let value = clocks.read().get(clock).copied();
        value.ok_or(scripts::Error::Index)
    }
    /// Writes a clock of the player.
    pub fn set_script_clock(&mut self, p: &P, clock: usize, value: i32) -> scripts::Result<()> {
        let clocks = self
            .inner
            .state
            .clocks(&p.0)
            .map_err(script_runtime::error)?;
        *clocks.write().get_mut(clock).ok_or(scripts::Error::Index)? = value;
        Ok(())
    }
}
