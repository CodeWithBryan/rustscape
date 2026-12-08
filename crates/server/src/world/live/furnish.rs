//! Building and removing furniture in the live world
//! (`world::construction::furnish`): BuildOptionPlugin's global "build" and
//! "remove" scenery options with its RemoveDialogue ("con:removedec"),
//! ConstructionInterface's on(396) build button and BuildingUtils' 3-tick
//! build pulse.
//!
//! [`super::house::Visitor`] is the library's `Furnish` host. A door
//! hotspot opens the room interface (402) or RemovalDialogue
//! (super::rooms). Refused by name (docs/construction.md):
//! WorkbenchListeners' flatpack mode.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
    items::{Ctx, Node as ItemNode},
};
use crate::{
    definitions::{item::Shared, option_handler},
    inventory::item::Item,
    pulses,
    world::{
        animation::Animation,
        combat_pulse, combat_swing,
        construction::{
            Error, Result,
            furnish::{self, BuildPulse, Furnish, Spot},
        },
        dialogue::{self as d, Arg, Lines, Plugin, PluginBody},
        doors::Handle as Scenery,
        interface_listeners::Button,
        packet_handlers::Container,
        player_walk::Node,
    },
};
use rs09_protocol::game::updates::{WireItem, inventory_full};
use std::{any::Any, collections::BTreeMap, sync::Mutex};

/// BuildOptionPlugin's class and RemoveDialogue's key name.
pub const BUILD_CLASS: &str = "content.global.skill.construction.BuildOptionPlugin";
pub const REMOVE_DIALOGUE: &str = "con:removedec";
/// The build pulse's class (BuildingUtils' anonymous Pulse).
const PULSE_CLASS: &str = "content.global.skill.construction.BuildingUtils$1";

/// The furnishing state of the live houses.
#[derive(Default)]
pub struct Furnishing {
    /// BuildOptionPlugin's handler object, once installed.
    pub plugin: Option<option_handler::Handle>,
    /// Each player's "con:hotspot" and "con:hsobject" attributes.
    pub targets: BTreeMap<Node, (Option<Spot>, Option<Scenery>)>,
    /// The running build pulses: the player, the pulse and its ticks.
    pub pulses: Vec<(pulses::Handle, P, BuildPulse, i32)>,
}

/// BuildOptionPlugin's handler object on the scenery definitions' defaults.
#[derive(Clone, Copy, Debug)]
pub struct BuildPlugin;
impl option_handler::NativeOptionHandler for BuildPlugin {}

/// ConstructionInterface's on(396).
pub struct BuildInterface;
impl crate::world::component_objects::NativeObject for BuildInterface {}

/// BuildOptionPlugin.RemoveDialogue: the object is its `open` argument.
#[derive(Default)]
pub struct RemoveDialogue(Mutex<Option<Scenery>>);
impl PluginBody<Live> for RemoveDialogue {
    fn class_name(&self) -> &str {
        "RemoveDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            REMOVE_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RemoveDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let lines = Lines::new(["Yes", "No"].iter().map(|l| Some(d::text(l))).collect());
        this.interpreter().ok_or(d::Error::Null)?.send_options(
            host,
            Some(d::text("Really remove it?")),
            &lines,
        )?;
        // `object = (Scenery) args[0]`.
        let object = match args.first() {
            Some(Arg::Object(_, o)) => o.downcast_ref::<Scenery>().cloned(),
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        *self.0.lock().map_err(|_| d::Error::Null)? = object;
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let object = self.0.lock().map_err(|_| d::Error::Null)?.clone();
        let p = P(this.player().ok_or(d::Error::Null)?);
        let answered = match object {
            Some(object) => {
                furnish::remove_answer(&mut Visitor { live: host }, &p, &object, button)
            }
            // removeDecoration(player, null).
            None if button == 1 => Err(Error::Null),
            None => Ok(()),
        };
        host.inner.drain(&p);
        let answered = answered.and_then(|()| host.house_changed(&p));
        answered.map_err(|e| d::Error::Binding(format!("{e:?}")))?;
        this.end(host)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Visitor<'_> {
    pub(super) fn item_node(&self, p: &P) -> ItemNode {
        ItemNode::Player(p.0.clone())
    }
    pub(super) fn native(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(Item::new(id, amount, 1000, &self.live.inner.items))
    }
    fn target(&mut self, p: &P) -> &mut (Option<Spot>, Option<Scenery>) {
        self.live
            .inner
            .houses
            .furnishing
            .targets
            .entry(p.node())
            .or_default()
    }
}

impl Furnish for Visitor<'_> {
    fn send_string(&mut self, player: &P, interface: i32, child: i32, text: &str) -> Result<()> {
        self.live
            .inner
            .text(player, text, interface, child)
            .map_err(fail)
    }
    fn send_items(
        &mut self,
        player: &P,
        interface: i32,
        child: i32,
        key: i32,
        items: &[Option<i32>],
    ) -> Result<()> {
        // ContainerPacket of a ContainerContext(player, interface, child,
        // key, items, false): each item is `new Item(id)`.
        let wire: Vec<Option<WireItem>> = items
            .iter()
            .map(|i| i.map(|id| WireItem { id, amount: 1 }))
            .collect();
        let frame = inventory_full((interface << 16) | child, key, &wire).map_err(fail)?;
        self.live.inner.queue_native(player, frame);
        Ok(())
    }
    fn open_component(&mut self, player: &P, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_component(self.live, &player.0, id).map_err(fail)
    }
    fn close_interface(&mut self, player: &P) -> Result<()> {
        crate::world::player_death::Host::close_interface(self.live, &player.0).map_err(fail)
    }
    fn level(&mut self, player: &P, skill: i32) -> Result<i32> {
        combat_swing::Host::level(self.live, player, skill).map_err(fail)
    }
    fn player_static_level(&mut self, player: &P, skill: i32) -> Result<i32> {
        combat_swing::Host::static_level(self.live, player, skill).map_err(fail)
    }
    fn contains(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let canonical = &self.live.inner.canonical(player).player;
        Ok(canonical.inventory().contains(id, amount))
    }
    fn remove(&mut self, player: &P, id: i32, amount: i32) -> Result<bool> {
        let node = self.item_node(player);
        let item = self.native(id, amount);
        let removed = Ctx(self.live).with_container(&node, Container::Inventory, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        });
        self.live.inner.drain(player);
        removed.map_err(fail)
    }
    fn remove_all_of(&mut self, player: &P, items: &[(i32, i32)]) -> Result<bool> {
        // `inventory.remove(Item...)`: every item removed, true if each was.
        let mut all = true;
        for &(id, amount) in items {
            if !self.remove(player, id, amount)? {
                all = false;
            }
        }
        Ok(all)
    }
    fn slot_of(&mut self, player: &P, id: i32) -> Result<Option<i32>> {
        let item = self.native(id, 1);
        let canonical = &self.live.inner.canonical(player).player;
        let slot = canonical.inventory().slot(Some(&item), false);
        Ok((slot >= 0).then_some(slot))
    }
    fn replace_slot(&mut self, player: &P, id: i32, slot: i32) -> Result<()> {
        let node = self.item_node(player);
        let item = self.native(id, 1);
        let replaced =
            Ctx(self.live).with_container(&node, Container::Inventory, |c, defs, ctx| {
                c.replace(Some(&item), slot, true, defs, ctx)
            });
        self.live.inner.drain(player);
        replaced.map(|_| ()).map_err(fail)
    }
    fn add_or_drop(&mut self, player: &P, id: i32, amount: i32) -> Result<()> {
        let node = self.live.content_api_player(&player.0).map_err(fail)?;
        let added = self.live.with_content_api(|h| {
            crate::world::content_api::items::add_item_or_drop(h, &node, id, amount)
        });
        self.live.inner.drain(player);
        added.map_err(fail)
    }
    fn is_admin(&mut self, player: &P) -> Result<bool> {
        let rights = self
            .live
            .inner
            .with_profile(player, |profile| profile.details.rights())
            .map_err(fail)?
            .map_err(fail)?;
        Ok(rights == crate::player::details::Rights::Administrator)
    }
    fn is_staff(&mut self, player: &P) -> Result<bool> {
        let rights = self
            .live
            .inner
            .with_profile(player, |profile| profile.details.rights())
            .map_err(fail)?
            .map_err(fail)?;
        Ok(rights != crate::player::details::Rights::RegularPlayer)
    }
    fn animate(&mut self, player: &P, id: i32) -> Result<()> {
        self.live
            .entity_visualize(player, Some(Animation::new(id)), None)
            .map_err(fail)?;
        Ok(())
    }
    fn unlock(&mut self, player: &P) -> Result<()> {
        self.live
            .inner
            .state
            .locks(&player.0)
            .map_err(fail)?
            .unlock();
        Ok(())
    }
    fn add_experience(&mut self, player: &P, skill: i32, xp: f64) -> Result<()> {
        let added = combat_pulse::Host::add_experience(self.live, player, skill, xp, true);
        self.live.inner.drain(player);
        added.map_err(fail)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        // RandomFunction.getRandom: `(int) (Math.random() * (max + 1))`.
        let r = self.live.inner.generators.math_random();
        Ok((r * f64::from(max + 1)) as i32)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let name = self.live.inner.items.for_id(id).read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn requirement_name(&mut self, id: i32) -> Result<String> {
        // The enum's Items were made after the definitions were loaded.
        self.item_name(id)
    }
    fn dialogue_lines(&mut self, player: &P, lines: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let lines = Lines::new(lines.iter().map(|l| Some(d::text(l))).collect());
        let sent = interpreter.send_dialogue(self.live, Some(&lines));
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn set_hotspot(&mut self, player: &P, spot: Spot) -> Result<()> {
        self.target(player).0 = Some(spot);
        Ok(())
    }
    fn set_hotspot_object(&mut self, player: &P, object: Option<&Scenery>) -> Result<()> {
        self.target(player).1 = object.cloned();
        Ok(())
    }
    fn hotspot(&mut self, player: &P) -> Result<Option<Spot>> {
        Ok(self.target(player).0)
    }
    fn hotspot_object(&mut self, player: &P) -> Result<Option<Scenery>> {
        Ok(self.target(player).1.clone())
    }
    fn flatpack_mode(&mut self, player: &P) -> Result<bool> {
        self.live
            .inner
            .canonical(player)
            .player
            .attributes()
            .boolean(furnish::ATTRIBUTE_FLATPACK_MODE, false)
            .map_err(|_| Error::Cast)
    }
    fn run_build(&mut self, player: &P, pulse: BuildPulse) -> Result<()> {
        // player.getPulseManager().run(new Pulse(3, player, object)): the
        // pulse object runs every tick; `house_build_body` keeps the delay
        // and the object's check.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(vec![Some(player.node())])),
            pulses::Class::Other,
            PULSE_CLASS.into(),
        ));
        let submitted = self
            .live
            .run_standard_pulse(player, handle.clone())
            .map_err(Error::Service)?;
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live
                .inner
                .houses
                .furnishing
                .pulses
                .push((handle, player.clone(), pulse, 0));
        }
        Ok(())
    }
    fn open_remove_decoration(&mut self, player: &P, object: &Scenery) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let key = d::Registry::<Live>::dialogue_key(&d::text(REMOVE_DIALOGUE));
        let arg = Arg::Object("Scenery", std::sync::Arc::new(object.clone()));
        let opened = interpreter.open(self.live, key, &[arg]);
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn open_remove_room(&mut self, player: &P, pos: [i32; 2]) -> Result<()> {
        super::rooms::open_removal(self, player, pos)
    }
}

impl Live {
    /// `BuildOptionPlugin.newInstance(null)` and the RemoveDialogue it
    /// defines, and ConstructionInterface's on(396), each if the class scan
    /// names it.
    pub fn install_furnishing(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&BUILD_CLASS) {
            let plugin = option_handler::Handler::new(BUILD_CLASS, BuildPlugin);
            for option in ["build", "remove"] {
                option_handler::set_option_handler(
                    &self.walk.scenery.defaults(),
                    Some(option.into()),
                    Some(plugin.clone()),
                );
            }
            self.inner.houses.furnishing.plugin = Some(plugin);
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(RemoveDialogue::default())
                .init(self, &registry)
                .map_err(|e| format!("{BUILD_CLASS}: {e:?}"))?;
        }
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if interfaces.contains(&super::house::INTERFACE_CLASS) {
            self.listeners
                .clone()
                .add(
                    furnish::BUILD_INTERFACE,
                    None,
                    crate::world::interface_listeners::Callback::button(BuildInterface),
                )
                .map_err(|e| format!("{}: {e:?}", super::house::INTERFACE_CLASS))?;
        }
        Ok(())
    }

    /// `BuildOptionPlugin.handle(player, node, option)`.
    pub fn house_build_handle(
        &mut self,
        p: &P,
        object: Option<&Scenery>,
        option: &str,
    ) -> Result<bool> {
        let handled = furnish::handle_option(&mut Visitor { live: self }, p, object, option);
        self.inner.drain(p);
        let handled = handled?;
        self.house_changed(p)?;
        Ok(handled)
    }

    /// ConstructionInterface's on(396) buttons.
    pub fn house_build_button(&mut self, p: &P, button: Button) -> Result<bool> {
        let handled =
            furnish::build_button(&mut Visitor { live: self }, p, button.button, button.slot);
        self.inner.drain(p);
        let handled = handled?;
        self.house_changed(p)?;
        Ok(handled)
    }

    /// The body of a build pulse, if `pulse` is one: `Pulse.update` (the
    /// object's check, every third tick the body).
    pub fn house_build_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.inner.houses.furnishing.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, p, mut task, ticks) = pulses.remove(at);
        if !task.object.read().active {
            return Some(Ok(true));
        }
        if ticks + 1 < 3 {
            self.inner
                .houses
                .furnishing
                .pulses
                .push((handle, p, task, ticks + 1));
            return Some(Ok(false));
        }
        let result = task.pulse(&mut Visitor { live: self }, &p);
        self.inner.drain(&p);
        // setDecoration changed the house: the save view follows.
        let result = result.and_then(|done| self.house_changed(&p).map(|()| done));
        if matches!(result, Ok(false)) {
            self.inner
                .houses
                .furnishing
                .pulses
                .push((handle, p, task, 0));
        }
        Some(result.map_err(|e| format!("BuildingUtils' build pulse: {e:?}")))
    }

    /// A build pulse a pulse manager stopped (Pulse.stop: nothing more).
    pub fn house_build_stopped(&mut self, pulse: &pulses::Handle) -> bool {
        let pulses = &mut self.inner.houses.furnishing.pulses;
        let before = pulses.len();
        pulses.retain(|(h, ..)| !h.same(pulse));
        pulses.len() != before
    }

    pub fn is_build_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<BuildPlugin>().is_some()
    }
}

/// Whether a component object is ConstructionInterface's on(396).
pub fn is_build_interface(callback: &crate::world::interface_listeners::Callback) -> bool {
    callback.value::<BuildInterface>().is_some()
}
