//! `world::spells::modern` (the standard book's listener-based spells,
//! `SpellListeners.run` and `ModernListeners`) over the live world.
//!
//! [`ModernHost`] answers the library's services from the canonical player
//! (attributes, skills and experience, inventory and equipment through
//! their listeners, the walking queue, the pulse manager, the script
//! processor, timers, locks, the zone monitor, the saved activity data),
//! the teleporter (super::magic's `TeleHost`), the quest framework
//! (`hasRequirement`), the diaries, the animator and update masks, the
//! audio packets and the entity event hooks. A queued script is a
//! [`Queued::ModernSpell`](super::scripts::Queued) run back through
//! [`Live::modern_spell_script`].
//!
//! Refused by name: the player-owned house (`HouseManager`), the movement
//! pulse of a spell cast on scenery (the charge-orb walk) and the charge-orb
//! skill dialogue, until they are bound.
use super::{
    P,
    host::Live,
    items::{Ctx, Node},
    scripts::{Queued, ScriptCall},
};
use crate::{
    definitions::item::Shared,
    inventory::item::Item as NativeItem,
    player::attributes::{AttributeObject, AttributeValue},
    scripts::Strength as ScriptStrength,
    world::{
        action_locks,
        animation::{Animation as NativeAnimation, Graphics as NativeGraphics, Priority},
        combat_pulse as cp, combat_swing as cs,
        doors::Location,
        interaction_listeners::{Function, FunctionKind},
        packet_handlers::Container,
        spells::modern::{
            self as m, Attr, Error, Event, ItemNode, MovementPulse, Result, Script, SkillDialogue,
            Strength, Target,
        },
        teleport::{self as tp, TeleportType},
        zones,
    },
};
use std::sync::{Arc, Mutex};

/// The class name the queued lambdas are registered under (the original's
/// generated lambda classes).
pub const HOME_LAMBDA: &str = "content.global.skill.magic.HomeTeleportHelperKt$homeTeleport$1";
pub const CHARGE_ORB_LAMBDA: &str =
    "content.global.skill.magic.modern.ModernListeners$chargeOrb$1$3$1";

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// `world::spells::modern::Host` for one player of the live world.
pub struct ModernHost<'a> {
    pub live: &'a mut Live,
    pub p: P,
}

impl ModernHost<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    fn native(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(NativeItem::new(id, amount, 1000, &self.live.inner.items))
    }
    fn script_call(&mut self, call: ScriptCall) -> Result<bool> {
        let p = self.p.clone();
        let result = self.live.script_call(&p, call).map_err(bind);
        self.live.inner.drain(&p);
        result
    }
    fn definition(&self, id: i32) -> crate::definitions::item::Handle {
        self.live.inner.items.for_id(id)
    }
}

impl m::Host for ModernHost<'_> {
    type Node = Node;

    fn remove_weak_scripts(&mut self) -> Result<()> {
        self.script_call(ScriptCall::RemoveWeak).map(|_| ())
    }
    fn movement_pulse(&mut self, _: MovementPulse<Node>) -> Result<()> {
        refuse("SpellListeners.run's MovementPulse to a spell's target node (spells on scenery)")
    }
    fn walk_step(&mut self) -> Result<bool> {
        refuse("SpellListeners.run's MovementPulse")
    }
    fn stop_pulse(&mut self) -> Result<()> {
        refuse("SpellListeners.run's MovementPulse")
    }
    fn center_location(&mut self, _: &Target<Node>) -> Result<Option<[i32; 3]>> {
        refuse("SpellListeners.run's MovementPulse")
    }
    fn node_face_location(&mut self, _: &Target<Node>, _: [i32; 3]) -> Result<Option<[i32; 3]>> {
        refuse("SpellListeners.run's MovementPulse")
    }
    fn line_of_sight(&mut self, _: &Target<Node>) -> Result<bool> {
        refuse("SpellListeners.run's MovementPulse")
    }
    fn face_location(&mut self, location: Option<[i32; 3]>) -> Result<()> {
        // entity.faceLocation(location): the face-coordinates mask.
        let location = location.map(|[x, y, z]| Location::new(x, y, z));
        self.live
            .inner
            .canonical(&self.p)
            .player
            .masks()
            .face_location(location)
            .map(|_| ())
            .map_err(bind)
    }

    fn attribute(&mut self, key: &str) -> Result<Option<Attr>> {
        let value = self
            .live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .get(key);
        Ok(match value {
            None => None,
            Some(AttributeValue::Int(v)) => Some(Attr::Int(v)),
            Some(AttributeValue::Bool(v)) => Some(Attr::Bool(v)),
            Some(AttributeValue::Text(v)) => Some(Attr::Str(v)),
            Some(AttributeValue::Object(o)) => {
                match o.as_any().downcast_ref::<super::magic::RuneList>() {
                    Some(list) => Some(Attr::Items(list.0.clone())),
                    None => return Err(Error::Cast),
                }
            }
            Some(_) => return Err(Error::Cast),
        })
    }
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()> {
        let value = match value {
            Attr::Int(v) => AttributeValue::Int(v),
            Attr::Bool(v) => AttributeValue::Bool(v),
            Attr::Str(v) => AttributeValue::Text(v),
            Attr::Items(items) => AttributeValue::Object(
                Arc::new(super::magic::RuneList(items)) as Arc<dyn AttributeObject>
            ),
        };
        self.live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .remove(key);
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        cs::Host::level_with(self.live, &self.p, skill, false).map_err(bind)
    }
    fn add_experience(&mut self, skill: i32, amount: f64) -> Result<()> {
        // Skills.addExperience(slot, experience): playerMod false.
        let p = self.p.clone();
        let added = cp::Host::add_experience(self.live, &p, skill, amount, false).map_err(bind);
        self.live.inner.drain(&p);
        added
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(bind)
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        // core.api.sendMessage: player.sendMessages(*splitLines(message, 86)).
        let lines = crate::world::content_api::ui::split_lines(text, 86).map_err(bind)?;
        for line in lines {
            self.live.inner.message(&self.p, &line).map_err(bind)?;
        }
        Ok(())
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(bind)
    }
    fn dialogue(&mut self, text: &str) -> Result<()> {
        // ContentAPI sendDialogue (super::talk).
        let p = self.p.clone();
        self.live.content_send_dialogue(&p, text).map_err(bind)
    }
    fn equipment(&mut self, slot: i32) -> Result<Option<i32>> {
        Ok(self
            .live
            .equipment_slot(&self.p, slot)
            .map(|i| i.read().id()))
    }
    fn inventory_amount(&mut self, id: i32) -> Result<i32> {
        let inventory = self.live.inner.canonical(&self.p).player.inventory();
        Ok(inventory.amount_id(id, &self.live.inner.items))
    }
    fn inventory_remove(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        let p = self.p.clone();
        let removed = self
            .live
            .with_spells(|h| h.inventory_remove_all(&p, items))
            .map_err(bind);
        self.live.inner.drain(&p);
        removed
    }
    fn is_tele_blocked(&mut self) -> Result<bool> {
        zones::is_tele_blocked(self.live, &self.p.0).map_err(bind)
    }
    fn teleport(&mut self, location: [i32; 3]) -> Result<bool> {
        let [x, y, z] = location;
        let location = Location::new(x, y, z);
        let p = self.p.clone();
        let sent = self
            .live
            .with_teleports(|h| {
                let manager = tp::Host::teleporter(h, &p)?;
                manager.send_type(h, Some(&location), Some(TeleportType::Normal))
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        sent
    }
    fn dispatch(&mut self, event: Event) -> Result<()> {
        use super::events::LiveEvent;
        let event = match event {
            Event::SpellCast(book, spell, _) => LiveEvent::SpellCast { book, spell },
            Event::Teleport(_) => LiveEvent::Teleport,
            Event::ItemAlchemization(item, high) => LiveEvent::ItemAlchemization { item, high },
            Event::ResourceProduced(item, amount, _) => {
                LiveEvent::ResourceProduced { item, amount }
            }
        };
        let node = self.p.0.clone();
        self.live
            .entity_event(&node, event)
            .map_err(|e| Error::Binding(e.to_string()))
    }
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool> {
        // ContentAPI hasRequirement over the quest framework (super::quests).
        let p = self.p.clone();
        let met =
            crate::world::login::Host::has_requirement(self.live, &p, quest, message).map_err(bind);
        self.live.inner.drain(&p);
        met
    }
    fn finish_task(&mut self, diary: &str, level: i32, index: i32) -> Result<()> {
        let kind = diary_kind(diary)?;
        let p = self.p.clone();
        super::subclasses::with_diaries(self.live, &p, |h, owner| {
            crate::world::player_managers::diary::finish_task(
                h,
                owner,
                owner,
                Some(kind),
                level,
                index,
            )
        })
        .map_err(bind)
    }
    fn diary_level(&mut self, diary: &str) -> Result<i32> {
        use crate::world::player_managers::diary;
        let kind = diary_kind(diary)?;
        let p = self.p.clone();
        super::subclasses::with_diaries(self.live, &p, |h, owner| {
            let manager = diary::Host::diaries(h, owner)?;
            let found = manager.diaries.iter().find(|d| d.kind == kind);
            diary::completed_level(found.ok_or(crate::world::player_managers::Error::Null)?)
        })
        .map_err(bind)
    }
    fn house_exit(&mut self) -> Result<Option<[i32; 3]>> {
        refuse("the player-owned house (HouseManager) of the house teleport")
    }
    fn house_pre_enter(&mut self, _: bool) -> Result<()> {
        refuse("HouseManager.preEnter")
    }
    fn house_enter_location(&mut self) -> Result<Option<[i32; 3]>> {
        refuse("HouseManager.getEnterLocation")
    }
    fn house_post_enter(&mut self, _: bool) -> Result<()> {
        refuse("HouseManager.postEnter")
    }
    fn home_location(&mut self) -> Result<Option<[i32; 3]>> {
        Ok(self
            .live
            .inner
            .constants
            .home_location
            .as_ref()
            .map(Location::coordinates))
    }
    fn reset_walk(&mut self) -> Result<()> {
        self.live.walk_reset(&self.p).map_err(bind)
    }
    fn clear_pulses(&mut self) -> Result<()> {
        let p = self.p.clone();
        cp::Host::pulse_manager_clear(self.live, &p).map_err(bind)
    }
    fn has_timer(&mut self, name: &str) -> Result<bool> {
        self.live.has_timer_of(self.p.node(), name).map_err(bind)
    }
    fn teleport_locked(&mut self) -> Result<bool> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(bind)?;
        locks
            .is_kind_locked(
                action_locks::Kind::Teleport,
                state,
                &mut action_locks::Clock,
            )
            .map_err(bind)
    }
    fn restricted(&mut self, restriction: &str) -> Result<bool> {
        if restriction != "TELEPORT" {
            return refuse("ZoneMonitor.isRestricted of a restriction other than TELEPORT");
        }
        let monitor = self.live.monitor(&self.p.0);
        monitor
            .is_restricted(zones::Restriction::Teleport.flag())
            .map_err(bind)
    }
    fn queue_script(
        &mut self,
        delay: i32,
        strength: Strength,
        persist: bool,
        script: Script,
    ) -> Result<()> {
        let class = match script {
            Script::HomeTeleport(_) => HOME_LAMBDA,
            Script::ChargeOrb { .. } => CHARGE_ORB_LAMBDA,
        };
        let strength = match strength {
            Strength::Weak => ScriptStrength::Weak,
            Strength::Normal => ScriptStrength::Normal,
            Strength::Strong => ScriptStrength::Strong,
            Strength::Soft => ScriptStrength::Soft,
        };
        let function = Function::new(
            FunctionKind::Void,
            class,
            Queued::ModernSpell(Mutex::new(script)),
        );
        self.script_call(ScriptCall::Queue(function, delay, strength, persist))
            .map(|_| ())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.script_call(ScriptCall::Delay(ticks))
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.script_call(ScriptCall::Stop)
    }
    fn global_audio(
        &mut self,
        location: [i32; 3],
        id: i32,
        delay: i32,
        loops: i32,
        radius: i32,
    ) -> Result<()> {
        let [x, y, z] = location;
        self.live
            .global_audio_full(Location::new(x, y, z), id, delay, loops, radius)
            .map_err(bind)
    }
    fn send_graphic(&mut self, id: i32) -> Result<()> {
        // packetDispatch.sendGraphic(id): the SpotAnim mask, registered on
        // the update masks directly.
        let masks = self.live.inner.canonical(&self.p).player.masks();
        masks
            .spot(crate::world::appearance::SpotAnimation {
                id,
                height: 0,
                delay: 0,
            })
            .map(|_| ())
            .map_err(bind)
    }
    fn send_animation(&mut self, id: i32) -> Result<()> {
        // packetDispatch.sendAnimation(id): the Animate mask.
        let masks = self.live.inner.canonical(&self.p).player.masks();
        masks.animate(id, 0).map(|_| ()).map_err(bind)
    }
    fn set_teleport_location(&mut self, location: [i32; 3]) -> Result<()> {
        let [x, y, z] = location;
        let p = self.p.clone();
        self.live
            .with_teleports(|h| {
                tp::Host::set_teleport_location(h, &p, Some(Location::new(x, y, z)))
            })
            .map_err(bind)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = self.native(id, amount);
        let node = self.node();
        let added = Ctx(self.live)
            .with_container(&node, Container::Inventory, |c, defs, ctx| {
                c.add(Some(&item), true, -1, defs, ctx)
            })
            .map_err(bind);
        self.live.inner.drain(&self.p);
        added
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = self.native(id, amount);
        let inventory = self.live.inner.canonical(&self.p).player.inventory();
        inventory.has_space_for(Some(&item)).map_err(bind)
    }
    fn inventory_slots(&mut self) -> Result<Vec<Option<ItemNode>>> {
        let inventory = self.live.inner.canonical(&self.p).player.inventory();
        let items = inventory.items();
        let slots = items.read();
        Ok(slots
            .iter()
            .enumerate()
            .map(|(slot, item)| {
                item.as_ref().map(|i| {
                    let i = i.read();
                    ItemNode {
                        id: i.id(),
                        amount: i.amount(),
                        slot: slot as i32,
                    }
                })
            })
            .collect())
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        // inventory.contains(id, amount): the summed amount.
        let inventory = self.live.inner.canonical(&self.p).player.inventory();
        Ok(inventory.amount_id(id, &self.live.inner.items) >= amount)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.inventory_amount(id)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.inventory_add(id, amount)
    }
    fn current_pulse_is_movement(&mut self) -> Result<bool> {
        let manager = self
            .live
            .inner
            .state
            .actor(self.p.node())
            .map_err(bind)?
            .manager
            .clone();
        Ok(manager
            .current()
            .is_some_and(|pulse| pulse.read().class == crate::pulses::Class::Movement))
    }
    fn in_zone(&mut self, name: &str) -> Result<bool> {
        let monitor = self.live.monitor(&self.p.0);
        monitor.is_in_zone(Some(name)).map_err(bind)
    }
    fn bones_to_peaches(&mut self) -> Result<bool> {
        self.live
            .inner
            .with_profile(&self.p, |profile| profile.saved.activity.bones_to_peaches)
            .map_err(bind)
    }
    fn set_script_state(&mut self, state: i32) -> Result<()> {
        self.script_call(ScriptCall::SetState(state)).map(|_| ())
    }
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, _: i32) -> Result<()> {
        // playAudio(player, id, delay, loops) with no location: the synth
        // sound packet.
        self.live.inner.queue_native(
            &self.p,
            rs09_protocol::game::updates::synth_sound(id, loops, delay),
        );
        Ok(())
    }
    fn visualize(&mut self, animation: m::Animation, graphics: m::Graphics) -> Result<()> {
        let priority = match animation.priority {
            "LOW" => Priority::Low,
            "HIGH" => Priority::High,
            "VERY_HIGH" => Priority::VeryHigh,
            _ => Priority::Mid,
        };
        let p = self.p.clone();
        self.live
            .entity_visualize(
                &p,
                Some(NativeAnimation::with(animation.id, 0, Some(priority))),
                Some(NativeGraphics::new(
                    graphics.id,
                    graphics.height,
                    graphics.delay,
                )),
            )
            .map_err(bind)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&self.p.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(bind)
    }
    fn viewed_tab(&mut self, tab: i32) -> Result<()> {
        let p = self.p.clone();
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::set_viewed_tab(ui, m, tab)
            })
            .map_err(bind)
    }
    fn run_smelting(&mut self, item: ItemNode, bar: usize, amount: i32, heat: bool) -> Result<()> {
        let _ = item;
        let node = self.node();
        let pulse =
            crate::world::smelting::SmeltingPulse::with_heat(node.clone(), Some(bar), amount, heat);
        let ran = crate::world::smelting::Host::run_pulse(
            &mut super::items::smelting::Smelt(Ctx(self.live)),
            &node,
            pulse,
        )
        .map_err(bind);
        self.live.inner.drain(&self.p);
        ran
    }
    fn skill_dialogue(&mut self, _: SkillDialogue) -> Result<()> {
        refuse("sendSkillDialogue of the charge-orb spells")
    }
    fn location(&mut self) -> Result<Option<[i32; 3]>> {
        Ok(self.live.cloc(&self.p).map(|l| l.coordinates()))
    }
    fn item_name(&mut self, id: i32) -> Option<String> {
        self.definition(id).read().name.clone()
    }
    fn tradeable(&mut self, id: i32) -> Result<bool> {
        crate::inventory::item::definition_tradeable(&self.definition(id)).map_err(bind)
    }
    fn alchemizable(&mut self, id: i32) -> Result<bool> {
        // ItemDefinition.isAlchemizable: getConfiguration(ALCHEMIZABLE, false).
        use crate::definitions::property::Property;
        let definition = self.definition(id);
        let definition = definition.read();
        match definition.handlers.get("alchemizable") {
            None | Some(Property::Null) => Ok(false),
            Some(Property::Bool(v)) => Ok(*v),
            _ => Err(Error::Cast),
        }
    }
    fn alchemy_value(&mut self, id: i32, high: bool) -> Result<i32> {
        let definition = self.definition(id);
        crate::inventory::item::definition_alchemy(&definition, high, &self.live.inner.items)
            .map_err(bind)
    }
}

/// `DiaryType` by name: its index in the diary manager.
fn diary_kind(name: &str) -> Result<usize> {
    const NAMES: [&str; 7] = [
        "KARAMJA",
        "VARROCK",
        "LUMBRIDGE",
        "FALADOR",
        "FREMENNIK",
        "SEERS_VILLAGE",
        "ARDOUGNE",
    ];
    NAMES
        .iter()
        .position(|n| *n == name)
        .ok_or_else(|| Error::Binding(format!("DiaryType.{name}")))
}

impl Live {
    /// `SpellListeners.run(button, type, book, player, node)` for the
    /// standard book's listeners (`world::spells::modern`).
    pub fn modern_spell_listener(
        &mut self,
        found: m::Listener,
        button: i32,
        kind: i32,
        book: &str,
        player: &P,
        node: Target<Node>,
    ) -> std::result::Result<(), String> {
        let mut h = ModernHost {
            live: self,
            p: player.clone(),
        };
        let result = m::run(&mut h, found, button, kind, book, node);
        self.drain_all();
        result.map_err(|e| match e {
            Error::Binding(s) => s,
            other => other.class().to_string(),
        })
    }

    /// A queued script of the standard book's listeners at a stage.
    pub fn modern_spell_script(
        &mut self,
        p: &P,
        script: &Mutex<Script>,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut current = script
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let mut h = ModernHost {
            live: self,
            p: p.clone(),
        };
        let result = m::script(&mut h, &mut current, stage);
        *script
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = current;
        self.drain_all();
        result.map_err(|e| crate::scripts::Error::Binding(format!("{e:?}")))
    }
}

/// The listeners other classes register under the standard and lunar books
/// (MTAListeners' playground alchemy, LunarListeners): not ported. The
/// id-specific keys are looked up before the generic ones, as
/// `SpellListeners.run` does.
pub fn other_registration(book: &str, button: i32, kind: i32, id: i32) -> Option<&'static str> {
    use m::kind as k;
    const MTA_ALCH: [i32; 5] = [6893, 6894, 6895, 6896, 6897];
    match book {
        "modern" => (kind == k::ITEM && (button == 13 || button == 34) && MTA_ALCH.contains(&id))
            .then_some("MTAListeners alchemy (Mage Training Arena)"),
        "lunar" => {
            const NONE: [i32; 28] = [
                16, 15, 4, 7, 20, 33, 31, 23, 8, 24, 34, 3, 0, 35, 25, 18, 36, 10, 22, 17, 37, 21,
                38, 28, 39, 12, 2, 32,
            ];
            let registered = match kind {
                k::NONE => NONE.contains(&button) && button != 2 && button != 32,
                k::OBJECT => button == 32 || button == 2,
                k::NPC => button == 6,
                k::PLAYER => matches!(button, 1 | 9 | 5),
                k::ITEM => button == 11,
                _ => false,
            };
            registered.then_some("LunarListeners (the lunar book is not ported)")
        }
        _ => None,
    }
}
