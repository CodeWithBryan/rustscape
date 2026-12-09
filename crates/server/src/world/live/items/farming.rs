//! The farming handlers in the live world (`world::farming::actions`,
//! corpus `fixtures/farming`): UseWithPatchHandler's `onUseWith` lambda
//! (registered at boot in the class scan's order, super::everyday),
//! CropHarvester on the scenery options "harvest" and "pick",
//! InspectionHandler on "inspect", HealthChecker on "check-health",
//! FruitAndBerryPicker on its ten "pick-..." options and FruitTreeChopper on
//! "chop-down" and "chop down" (option handlers set on the scenery
//! definitions when `scan.initializable` names them), their pulses as
//! STANDARD pulses of the player's pulse manager (dispatched by identity,
//! [`FarmWorld`]) and their scripts as WEAK scripts of the player's
//! ScriptProcessor (super::super::scripts).
//!
//! [`Farm`] is the library's `Actions` over the live world: the farming
//! host of super::super::farming (varbits, clock, random) and the services
//! [`Everyday`] joins (messages, dialogue, animator, the canonical
//! inventory with its listeners, the synth sound), the skills, the face
//! mask, the persisted Seers' Village diary and the quest requirement.
//!
//! `familiarManager.familiar is GiantEntNPC` and `is WolpertingerNPC` read
//! the player's current familiar's class (super::super::familiars), so
//! `GiantEntNPC.modifyFarmingReward` runs on a harvest with a giant ent.
//! [`Live::familiar_patch`], [`Live::familiar_regrow`],
//! [`Live::familiar_bin`] and [`Live::familiar_bin_fill`] are the farming
//! reads of the hydra's and the compost mound's specials. `SkillingTool.getHatchet` is the gathering library's over the
//! gathering host (super::woodcutting). DigUpPatchDialogue (the spade on a
//! living patch) is super::dig's.
use super::{
    super::{
        farming::LiveFarm,
        host::Live,
        scripts::{Queued, ScriptCall},
    },
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{PLAYER, Target},
};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    scripts::{self as sc, Strength},
    world::{
        animation::{Animation, Priority},
        combat_pulse, combat_swing,
        doors::{self, Location},
        farming::{
            Crops, Error, FarmingPatch, Host, Level, PatchDefinition, Result,
            actions::{self, Actions, FarmPulse, Script},
            compost::{self, BinPulse, Compost},
        },
        global_items2 as gi,
        interaction_listeners::{Function, FunctionKind},
        packet_handlers::Container as Held,
        player_managers::diary,
    },
};
use rs09_protocol::game::updates;

/// `DiaryType`'s constants, by ordinal.
const DIARIES: [&str; 6] = [
    "KARAMJA",
    "VARROCK",
    "LUMBRIDGE",
    "FALADOR",
    "FREMENNIK",
    "SEERS_VILLAGE",
];

/// UseWithPatchHandler's `onUseWith` lambda.
#[derive(Clone, Copy, Debug)]
pub struct PatchUse;
impl crate::world::component_objects::NativeObject for PatchUse {}

/// UseWithBinHandler's `onUseWith` lambda.
#[derive(Clone, Copy, Debug)]
pub struct BinUse;
impl crate::world::component_objects::NativeObject for BinUse {}

/// CropHarvester and InspectionHandler on the scenery definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchPlugin {
    Harvest,
    Inspect,
    Health,
    Pick,
    Chop,
    /// CompostBinOptionHandler (on the bins' child definitions).
    Bin,
}
impl option_handler::NativeOptionHandler for PatchPlugin {}
impl PatchPlugin {
    pub fn class(self) -> &'static str {
        match self {
            Self::Harvest => actions::HARVEST_CLASS,
            Self::Inspect => actions::INSPECT_CLASS,
            Self::Health => actions::HEALTH_CLASS,
            Self::Pick => actions::PICK_CLASS,
            Self::Chop => actions::CHOP_CLASS,
            Self::Bin => compost::OPTION_CLASS,
        }
    }
}

/// The running farming pulses, by their pulse object, with the player's
/// node.
#[derive(Default)]
pub struct FarmWorld {
    pub pulses: Vec<(pulses::Handle, usize, Task)>,
    /// The FarmerPayOptionDialogue file being handled (super::farmers).
    pub file: Option<crate::world::dialogue::File<Live>>,
    /// The dialogue `attemptPay` opened, opened once the patch map is back.
    pub opened: Option<crate::world::farming::farmers::PayDialogue>,
    /// The DigUpPatchDialogue being handled (super::dig).
    pub plugin: Option<crate::world::dialogue::Plugin<Live>>,
    /// The patch UseWithPatchHandler opens DigUpPatchDialogue for, opened
    /// once the patch map is back.
    pub dig: Option<FarmingPatch>,
}

/// A running farming pulse: a patch's or a compost bin's.
#[derive(Clone, Debug)]
pub enum Task {
    Patch(FarmPulse),
    Bin(BinPulse),
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `world::farming::actions`' host over the live world, for one player
/// and (for `faceLocation`) the patch's location.
pub struct Farm<'a, 'b> {
    pub(super) farm: &'b mut LiveFarm<'a>,
    at: Option<[i32; 3]>,
}
impl Farm<'_, '_> {
    fn node(&self) -> Node {
        Node::Player(self.farm.p.0.clone())
    }
    fn everyday(&mut self) -> Everyday<'_> {
        Everyday(Ctx(self.farm.live))
    }
    fn drain(&mut self) {
        let p = self.farm.p.clone();
        self.farm.live.inner.drain(&p);
    }
    /// `player.familiarManager.familiar is <class>`.
    fn familiar_is(&self, class: crate::world::summoning::specials::Class) -> bool {
        self.farm
            .live
            .familiar_of_player(self.farm.p.node())
            .is_some_and(|f| f.class() == super::super::familiars::Class::Content(class))
    }
    fn script(&mut self, call: ScriptCall) -> Result<bool> {
        let p = self.farm.p.clone();
        self.farm.live.script_call(&p, call).map_err(fail)
    }
}

impl Host for Farm<'_, '_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        self.farm.varbit(id)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> Result<()> {
        self.farm.set_varbit(id, value)
    }
    fn now(&mut self) -> Result<i64> {
        self.farm.now()
    }
    fn minute(&mut self) -> Result<i32> {
        self.farm.minute()
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.farm.next_int(bound)
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        self.farm.log(origin, level, message)
    }
    fn username(&mut self) -> Result<String> {
        self.farm.username()
    }
    fn debug(&mut self, message: &str) -> Result<()> {
        self.farm.debug(message)
    }
    fn patch_definition(&mut self, varbit: i32) -> Result<Option<PatchDefinition>> {
        self.farm.patch_definition(varbit)
    }
}

impl Actions for Farm<'_, '_> {
    fn message(&mut self, text: &str) -> Result<()> {
        let node = self.node();
        self.everyday().message(&node, text).map_err(fail)
    }
    fn dialogue(&mut self, text: &str) -> Result<()> {
        let node = self.node();
        let shown = self.everyday().dialogue(&node, text).map_err(fail);
        self.drain();
        shown
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        let p = self.farm.p.clone();
        self.farm
            .live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.farm.live.walk.animations))
    }
    fn reset_animator(&mut self) -> Result<()> {
        // `animator.animate(Animation(-1, Animator.Priority.VERY_HIGH))`.
        let p = self.farm.p.clone();
        self.farm
            .live
            .entity_visualize(
                &p,
                Some(Animation::with(-1, 0, Some(Priority::VeryHigh))),
                None,
            )
            .map_err(fail)
    }
    fn audio(&mut self, id: i32) -> Result<()> {
        // AudioPacket with no location: the synth sound.
        let p = self.farm.p.clone();
        self.farm
            .live
            .inner
            .queue_native(&p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
    fn face_patch(&mut self) -> Result<()> {
        let at = self.at.ok_or(Error::Null)?;
        let p = self.farm.p.clone();
        self.farm
            .live
            .inner
            .canonical(&p)
            .player
            .masks()
            .face_location(Some(Location::new(at[0], at[1], at[2])))
            .map_err(fail)?;
        Ok(())
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let added = self.everyday().add_to_inventory(&node, id, amount);
        self.drain();
        added.map_err(fail)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        let node = self.node();
        let added = gi::Host::add_item_or_drop(&mut self.everyday(), &node, id, amount);
        self.drain();
        added.map_err(fail)
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = self.everyday();
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.drain();
        removed.map_err(fail)
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `player.inventory.remove(item, false)`: no refresh is fired.
        let node = self.node();
        let item = self.everyday().native(id, amount);
        let removed = Ctx(self.farm.live)
            .with_container(&node, Held::Inventory, |c, defs, ctx| {
                c.remove(Some(&item), None, false, defs, ctx)
            })
            .map_err(fail);
        self.drain();
        removed
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = self.everyday().native(id, 1);
        let p = self.farm.p.clone();
        let player = &self.farm.live.inner.canonical(&p).player;
        Ok(player.inventory().amount(Some(&item)) >= amount)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        let item = self.everyday().native(id, 1);
        let p = self.farm.p.clone();
        let player = &self.farm.live.inner.canonical(&p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = self.everyday().native(id, amount);
        let p = self.farm.p.clone();
        let player = &self.farm.live.inner.canonical(&p).player;
        player.inventory().has_space_for(Some(&item)).map_err(fail)
    }
    fn reward_xp(&mut self, xp: f64) -> Result<()> {
        let p = self.farm.p.clone();
        let added =
            combat_pulse::Host::add_experience(self.farm.live, &p, actions::FARMING, xp, false);
        self.drain();
        added.map_err(fail)
    }
    fn level(&mut self) -> Result<i32> {
        let p = self.farm.p.clone();
        combat_swing::Host::level(self.farm.live, &p, actions::FARMING).map_err(fail)
    }
    fn my_arms_requirement(&mut self) -> Result<bool> {
        // ContentAPI hasRequirement(player, Quests.MY_ARMS_BIG_ADVENTURE).
        let node = self.node();
        let met =
            gi::Host::has_requirement(&mut self.everyday(), &node, "MY_ARMS_BIG_ADVENTURE", true);
        self.drain();
        met.map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let item = self.everyday().native(id, 1);
        // `Item.getName()` of an item without a definition name is null.
        let name = item.read().name.clone();
        name.ok_or(Error::Null)
    }
    fn object_varbit(&mut self, id: i32) -> Result<i32> {
        // `SceneryDefinition.forId(id).varbitID`.
        let def = self.farm.live.walk.scene.definitions.for_id(id);
        let varbit = def.read().config_file_id;
        Ok(varbit)
    }
    fn seers_task_done(&mut self, level: i32, task: i32) -> Result<bool> {
        let p = self.farm.p.clone();
        super::super::subclasses::with_diaries(self.farm.live, &p, |h, owner| {
            diary::has_completed_task(h, owner, Some(5), level, task)
        })
        .map_err(fail)
    }
    fn finish_task(&mut self, name: &str, level: i32, task: i32) -> Result<()> {
        let diary = DIARIES
            .iter()
            .position(|d| *d == name)
            .ok_or_else(|| Error::Binding(format!("DiaryType {name}")))?;
        let p = self.farm.p.clone();
        let finished = super::super::subclasses::with_diaries(self.farm.live, &p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(diary), level, task)
        });
        self.drain();
        finished.map_err(fail)
    }
    fn giant_ent(&mut self) -> Result<bool> {
        Ok(self.familiar_is(crate::world::summoning::specials::Class::GiantEnt))
    }
    fn wolpertinger(&mut self) -> Result<bool> {
        Ok(self.familiar_is(crate::world::summoning::specials::Class::Wolpertinger))
    }
    fn hatchet_animation(&mut self) -> Result<Option<i32>> {
        // SkillingTool.getHatchet over the gathering host.
        let p = self.farm.p.clone();
        let tool = self
            .farm
            .live
            .gather_at(&p, Target::None, "farming", |g| {
                crate::world::gathering::tools::get_hatchet(g, PLAYER)
            })
            .map_err(fail)?;
        Ok(tool.map(|t| t.animation))
    }
    fn dig_up_dialogue(&mut self, fp: FarmingPatch) -> Result<()> {
        // `openDialogue(player, 67984003, patch)`: opened by Live::patch_use
        // once the patch map is back (super::dig).
        self.farm.live.round.farming.dig = Some(fp);
        Ok(())
    }
    fn queue(&mut self, script: Script) -> Result<()> {
        let function = Function::new(FunctionKind::Void, script.lambda(), Queued::Farming(script));
        self.script(ScriptCall::Queue(function, 0, Strength::Weak, false))
            .map(|_| ())
    }
    fn submit(&mut self, pulse: FarmPulse) -> Result<()> {
        let (delay, class) = (pulse.delay, pulse.class());
        self.run_pulse(delay, class, Task::Patch(pulse))
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.script(ScriptCall::Delay(ticks))
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.script(ScriptCall::Stop)
    }
    fn inventory_full(&mut self) -> Result<bool> {
        let p = self.farm.p.clone();
        let player = &self.farm.live.inner.canonical(&p).player;
        Ok(player.inventory().free_slots() < 1)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `player.inventory.add(item)`.
        self.add_item(id, amount)
    }
    fn start_compost(&mut self) -> Result<()> {
        // Live::with_compost registers the timer the handler started.
        Ok(())
    }
    fn submit_bin(&mut self, pulse: BinPulse) -> Result<()> {
        let (delay, class) = (pulse.delay, pulse.class());
        self.run_pulse(delay, class, Task::Bin(pulse))
    }
}

impl Farm<'_, '_> {
    /// `pulseManager.run(pulse)` of a farming pulse.
    fn run_pulse(&mut self, delay: i32, class: &str, task: Task) -> Result<()> {
        let p = self.farm.p.clone();
        // `Pulse(delay)`: no checked nodes.
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        let live = &mut *self.farm.live;
        if live.run_standard_pulse(&p, handle.clone()).map_err(fail)? {
            let world = &mut live.round.farming;
            world.pulses.retain(|(h, _, _)| h.read().running);
            world.pulses.push((handle, p.node(), task));
        }
        Ok(())
    }
}

impl Live {
    /// CropHarvester, InspectionHandler, HealthChecker,
    /// FruitAndBerryPicker and FruitTreeChopper's `newInstance`, each when
    /// `scan.initializable` names it, in the scan's order.
    pub fn install_patch_options(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let mut plugins = [
            (PatchPlugin::Harvest, &actions::HARVEST_OPTIONS[..]),
            (PatchPlugin::Inspect, &["inspect"][..]),
            (PatchPlugin::Health, &["check-health"][..]),
            (PatchPlugin::Pick, &actions::PICK_OPTIONS[..]),
            (PatchPlugin::Chop, &actions::CHOP_OPTIONS[..]),
        ];
        plugins.sort_by_key(|(plugin, _)| scanned.iter().position(|c| *c == plugin.class()));
        let bins = scanned.iter().position(|c| *c == compost::OPTION_CLASS);
        let mut bins_done = bins.is_none();
        for (plugin, options) in plugins {
            if !scanned.contains(&plugin.class()) {
                continue;
            }
            if !bins_done && scanned.iter().position(|c| *c == plugin.class()) > bins {
                self.install_bin_options();
                bins_done = true;
            }
            let handler = option_handler::Handler::new(plugin.class(), plugin);
            for name in options {
                option_handler::set_option_handler(
                    &self.walk.scenery.defaults(),
                    Some((*name).into()),
                    Some(handler.clone()),
                );
            }
        }
        if !bins_done {
            self.install_bin_options();
        }
        // ToolLeprechaunHandler.newInstance (super::leprechaun): the NPC
        // definitions' own handlers, which no other installed class writes.
        if scanned.contains(&crate::world::farming::leprechaun::HANDLER_CLASS) {
            self.install_leprechaun_handler();
        }
        Ok(())
    }

    /// `CompostBinOptionHandler.newInstance`: the handler on "open",
    /// "close" and "take-tomato" of every child definition of the bins.
    fn install_bin_options(&mut self) {
        let handler = option_handler::Handler::new(compost::OPTION_CLASS, PatchPlugin::Bin);
        for id in compost::OPTION_BINS {
            let children = self
                .walk
                .scene
                .definitions
                .for_id(id)
                .read()
                .children_ids
                .clone();
            let Some(children) = children else {
                // `childrenIds.forEach` on null: the scan logs and goes on.
                continue;
            };
            let children = children.read().clone();
            for child in children {
                let definition = self.walk.scene.definitions.for_id(child);
                let handlers = definition.read().handlers.clone();
                for key in compost::OPTIONS {
                    handlers.write().insert(
                        key.to_owned(),
                        crate::definitions::property::Property::OptionHandler(handler.clone()),
                    );
                }
            }
        }
    }

    /// `f` over the player's Compost timer (`None` when none runs) and the
    /// actions' host; no CropGrowth is started.
    fn with_bins<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Farm<'_, '_>, &mut Option<Compost>) -> Result<T>,
    ) -> Result<T> {
        let result = self.with_compost(p, |slot, farm| f(&mut Farm { farm, at: None }, slot));
        self.inner.drain(p);
        result
    }

    /// `FarmingPatch.forObject(scenery)` for the hydra's Regrowth.
    pub(crate) fn familiar_patch(
        &mut self,
        owner: &P,
        object: i32,
    ) -> Result<Option<FarmingPatch>> {
        self.with_bins(owner, |h, _| actions::for_object(h, object))
    }

    /// `fp.getPatchFor(owner, true).regrowIfTreeStump()`.
    pub(crate) fn familiar_regrow(&mut self, owner: &P, fp: FarmingPatch) -> Result<()> {
        self.with_farm(owner, None, |h, crops| {
            let i = crops.get_patch(fp, true).expect("an added patch");
            crops.patches[i].1.regrow_if_tree_stump(h)
        })
    }

    /// `CompostBins.forObject(scenery)?.getBinForPlayer(owner)`: its
    /// isFinished, isFull and isClosed.
    pub(crate) fn familiar_bin(
        &mut self,
        owner: &P,
        object: i32,
    ) -> Result<Option<(bool, bool, bool)>> {
        self.with_bins(owner, |h, slot| {
            let Some(bin) = compost::CompostBins::for_object(h, object)? else {
                return Ok(None);
            };
            let handle = compost::bin_for_player(h, slot, bin)?;
            let bin = compost::lock(&handle);
            Ok(Some((bin.is_finished, bin.is_full(), bin.is_closed)))
        })
    }

    /// The compost mound's `bin.addItem(item)`, then `bin.close()`.
    pub(crate) fn familiar_bin_fill(
        &mut self,
        owner: &P,
        object: i32,
        id: i32,
        amount: i32,
    ) -> Result<()> {
        self.with_bins(owner, |h, slot| {
            let bin = compost::CompostBins::for_object(h, object)?.ok_or(Error::Null)?;
            let handle = compost::bin_for_player(h, slot, bin)?;
            let mut bin = compost::lock(&handle);
            bin.add_item(h, id, amount)?;
            bin.close(h)
        })
    }

    /// UseWithBinHandler's lambda: `used` an inventory item, `with` the bin.
    pub fn bin_use(&mut self, player: &Node, used: &Node, with: &Node) -> Result<bool> {
        let (Node::Player(player), Node::Item(used), Node::Scenery(with)) = (player, used, with)
        else {
            return Err(Error::Cast);
        };
        let p = P(player.clone());
        let used = {
            let item = used.read();
            (item.id(), item.amount())
        };
        let object = with.read().id;
        self.with_bins(&p, |h, slot| compost::use_with(h, slot, used, object))
    }

    /// `f` over the player's CropGrowth patch map and the actions' host.
    pub(super) fn with_farm<T>(
        &mut self,
        p: &P,
        at: Option<[i32; 3]>,
        f: impl FnOnce(&mut Farm<'_, '_>, &mut Crops) -> Result<T>,
    ) -> Result<T> {
        let result = self.with_crops(p, |crops, farm| f(&mut Farm { farm, at }, crops));
        self.inner.drain(p);
        result
    }

    /// The use-with lambda: `used` an inventory item, `with` the patch.
    pub fn patch_use(&mut self, player: &Node, used: &Node, with: &Node) -> Result<bool> {
        let (Node::Player(player), Node::Item(used), Node::Scenery(with)) = (player, used, with)
        else {
            return Err(Error::Cast);
        };
        let p = P(player.clone());
        let used = {
            let item = used.read();
            (item.id(), item.amount())
        };
        let (object, at) = {
            let scenery = with.read();
            (scenery.id, scenery.location.coordinates())
        };
        self.round.farming.dig = None;
        let used = self.with_farm(&p, Some(at), |h, crops| {
            actions::use_with(h, crops, used, object)
        })?;
        self.open_dig_up(&p)?;
        Ok(used)
    }

    /// CropHarvester.handle or InspectionHandler.handle.
    pub fn patch_option(
        &mut self,
        p: &P,
        plugin: PatchPlugin,
        scenery: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let object = scenery.read().id;
        if plugin == PatchPlugin::Bin {
            return self.with_bins(p, |h, slot| compost::option(h, slot, object, option));
        }
        self.with_farm(p, None, |h, crops| match plugin {
            PatchPlugin::Harvest => actions::harvest(h, crops, object),
            PatchPlugin::Inspect => actions::inspect(h, crops, object),
            PatchPlugin::Health => actions::check_health(h, crops, object),
            PatchPlugin::Pick => actions::pick(h, crops, object),
            PatchPlugin::Chop => actions::chop(h, crops, object),
            PatchPlugin::Bin => unreachable!("answered above"),
        })
    }

    /// A farming pulse by identity: `Some` with whether the runner drops it.
    pub fn farming_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.farming.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            // The player left: the pulse ends.
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(fail(e))),
        };
        let delay = handle.read().delay;
        let (result, delay) = match &mut task {
            Task::Patch(task) => {
                task.delay = delay;
                let r = self.with_farm(&p, None, |h, crops| task.pulse(h, crops));
                (r, task.delay)
            }
            Task::Bin(task) => {
                task.delay = delay;
                // The pulse holds its bin: no timer is looked up.
                let r = self.with_farm_host(&p, |h| task.pulse(h));
                (r, task.delay)
            }
        };
        // The body's `delay = ...` is the pulse's.
        handle.write().delay = delay;
        if matches!(result, Ok(false)) {
            self.round.farming.pulses.push((handle, owner, task));
        }
        Some(result)
    }

    /// `f` over the actions' host alone.
    pub(super) fn with_farm_host<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Farm<'_, '_>) -> Result<T>,
    ) -> Result<T> {
        let mut farm = LiveFarm {
            live: self,
            p: p.clone(),
        };
        let result = f(&mut Farm {
            farm: &mut farm,
            at: None,
        });
        self.inner.drain(p);
        result
    }

    /// A queued farming script at `stage`.
    pub fn farming_queued(&mut self, p: &P, script: &Script, stage: i32) -> sc::Result<bool> {
        self.with_farm(p, None, |h, crops| actions::script(h, crops, script, stage))
            .map_err(|e| sc::Error::Binding(format!("{}: {e:?}", script.lambda())))
    }
}
