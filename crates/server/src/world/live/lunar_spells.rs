//! `world::spells::lunar` (`LunarListeners` and the lunar `MagicSpell`
//! plugins) over the live world: `lunar::Host` for the listeners'
//! [`ModernHost`].
//!
//! A service of another player ([`Who::Other`]) runs on a `ModernHost` of
//! that player. The services of the listeners the live world does not bind
//! yet are refused by name (and those listeners are refused before their
//! lookup: super::modern_spells::other_registration).
use super::{P, items::Node, modern_spells::ModernHost};
use crate::world::farming::{CompostType, FarmingPatch, compost::CompostBins};
use crate::world::spells::book::{SpellBook, SpellbookChangeSource};
use crate::world::spells::{
    lunar::{self as l, Consumable, Local, Who},
    modern::{self as m, Animation, Attr, Error, Graphics, Result},
    plugins as p,
};
use crate::world::{combat_pulse as cp, combat_swing as cs, content_api as api};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// The scenery's id (`obj.id`).
fn scenery_id(node: &Node) -> Result<i32> {
    match node {
        Node::Scenery(object) => Ok(object.read().id),
        _ => Err(Error::Cast),
    }
}

impl ModernHost<'_> {
    /// `SceneryDefinition.forId(id).varbitID`.
    fn object_varbit(&mut self, id: i32) -> i32 {
        let def = self.live.walk.scene.definitions.for_id(id);
        def.read().config_file_id
    }
    /// `f` over the patch `fPatch.getPatchFor(player)` answers
    /// (`getOrStartTimer<CropGrowth>`, the patch added when missing) with
    /// the live farming host.
    fn with_patch<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::world::farming::Patch,
            &mut super::farming::LiveFarm<'_>,
        ) -> crate::world::farming::Result<T>,
    ) -> Result<T> {
        let fp = self.live.round.magic.lunar_patch.ok_or(Error::Null)?;
        let p = self.p.clone();
        let result = self
            .live
            .with_crops(&p, |crops, farm| {
                let i = crops
                    .get_patch(fp, true)
                    .ok_or(crate::world::farming::Error::Null)?;
                f(&mut crops.patches[i].1, farm)
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        result
    }
    /// The NPC's definition (`npc.definition`).
    fn npc_definition(&mut self, node: &Node) -> Result<crate::definitions::npc::Handle> {
        let Node::Npc(npc) = node else {
            return Err(Error::Cast);
        };
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&P(npc.clone()).node())
            .ok_or(Error::Null)?;
        Ok(row.definition.clone())
    }
    /// A ContentAPI call on the caster.
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut super::ported::content_api::LiveApi<'_>,
            &super::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(bind)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(bind);
        let p = self.p.clone();
        self.live.inner.drain(&p);
        result
    }
    /// The player a service acts on.
    fn who(&self, who: Who<'_, Node>) -> Result<P> {
        match who {
            Who::Caster => Ok(self.p.clone()),
            Who::Other(Node::Player(handle)) => Ok(P(handle.clone())),
            Who::Other(_) => Err(Error::Cast),
        }
    }
    /// Runs `f` on a host of that player.
    fn on<T>(
        &mut self,
        who: Who<'_, Node>,
        f: impl FnOnce(&mut ModernHost<'_>) -> Result<T>,
    ) -> Result<T> {
        let p = self.who(who)?;
        let mut h = ModernHost {
            live: &mut *self.live,
            p,
        };
        f(&mut h)
    }
}

impl l::Host for ModernHost<'_> {
    fn is_player_node(&mut self, node: &Node) -> bool {
        matches!(node, Node::Player(_))
    }
    fn username(&mut self, who: Who<'_, Node>) -> Result<String> {
        let p = self.who(who)?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn location_of(&mut self, who: Who<'_, Node>) -> Result<[i32; 3]> {
        self.on(who, |h| m::Host::location(h)?.ok_or(Error::Null))
    }
    fn local_players(&mut self, at: [i32; 3], distance: i32) -> Result<Vec<Local<Node>>> {
        let [x, y, z] = at;
        let nodes = self
            .live
            .local(
                crate::world::doors::Location::new(x, y, z),
                distance,
                crate::world::entity_regions::Select::Players,
            )
            .map_err(bind)?;
        Ok(nodes
            .into_iter()
            .map(|n| {
                if n.node == self.p.node() {
                    Local::Caster
                } else {
                    Local::Other(Node::Player(n))
                }
            })
            .collect())
    }
    fn active(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        Ok(self
            .live
            .inner
            .players
            .get(&p.node())
            .is_some_and(|slot| slot.active))
    }
    fn interaction_locked_of(&mut self, who: Who<'_, Node>) -> Result<bool> {
        self.on(who, |h| p::Host::interaction_locked(h))
    }
    fn accept_aid(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        Ok(settings.fields.read().accept_aid)
    }
    fn tele_blocked_of(&mut self, who: Who<'_, Node>) -> Result<bool> {
        self.on(who, |h| m::Host::is_tele_blocked(h))
    }
    fn ironman(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        let manager = self.live.inner.canonical(&p).player.ironman();
        Ok(manager
            .mode()
            .is_some_and(|m| m != crate::player::ironman::Mode::None))
    }
    fn zone_teleport(&mut self, kind: i32) -> Result<bool> {
        // entity.zoneMonitor.teleport(type, null).
        let monitor = self.live.monitor(&self.p.0);
        monitor
            .teleport(self.live, kind, None)
            .map_err(|e| Error::Binding(e.to_string()))
    }
    fn interface_opened_of(&mut self, who: Who<'_, Node>) -> Result<bool> {
        let p = self.who(who)?;
        let manager = self.live.inner.canonical(&p).player.manager();
        Ok(crate::world::interfaces::is_opened(&manager))
    }
    fn in_zone_of(&mut self, who: Who<'_, Node>, name: &str) -> Result<bool> {
        self.on(who, |h| m::Host::in_zone(h, name))
    }
    fn combat_pulse_in_combat(&mut self, who: Who<'_, Node>) -> Result<bool> {
        // CombatPulse.isInCombat: the combat-attacker attribute's pulse is
        // attacking (super::combat).
        let p = self.who(who)?;
        Ok(
            match self.live.inner.attribute(p.node(), "combat-attacker") {
                Some(super::combat::Attr::Entity(attacker)) => {
                    self.live.inner.combat_is_attacking(attacker.node())
                }
                _ => false,
            },
        )
    }
    fn send_string_of(
        &mut self,
        who: Who<'_, Node>,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        let p = self.who(who)?;
        self.live.inner.text(&p, text, iface, child).map_err(bind)
    }
    fn graphics_at(&mut self, g: Graphics, at: [i32; 3]) -> Result<()> {
        // Graphics.send(graphic, location) (super::graphics).
        self.live
            .send_graphics_at([g.id, g.height, g.delay], at)
            .map_err(Error::Binding)
    }
    fn attribute_of(&mut self, who: Who<'_, Node>, key: &str) -> Result<Option<Attr>> {
        self.on(who, |h| m::Host::attribute(h, key))
    }
    fn set_attribute_of(&mut self, who: Who<'_, Node>, key: &str, value: Attr) -> Result<()> {
        self.on(who, |h| m::Host::set_attribute(h, key, value))
    }
    fn open_interface_of(&mut self, who: Who<'_, Node>, id: i32) -> Result<()> {
        self.on(who, |h| p::Host::open_interface(h, id))
    }
    fn interface_text(
        &mut self,
        who: Who<'_, Node>,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        let p = self.who(who)?;
        self.live.inner.text(&p, text, iface, child).map_err(bind)
    }
    fn open_single_tab(&mut self, id: i32) -> Result<()> {
        // `player.interfaceManager.openSingleTab(Component(id))`.
        let p = self.p.clone();
        let inner = &mut self.live.inner;
        let manager = inner.canonical(&p).player.manager();
        let component = inner.registry.component(id);
        let opened = crate::world::interfaces::open_single_tab(inner, &manager, &component)
            .map(|_| ())
            .map_err(bind);
        self.live.inner.drain(&p);
        opened
    }
    fn poisoned(&mut self, who: Who<'_, Node>) -> Result<bool> {
        // ContentAPI isPoisoned: a Poison timer is running.
        let p = self.who(who)?;
        self.live
            .with_timers(&p, |_, manager| {
                crate::timers::content::is_poisoned(manager)
            })
            .map_err(bind)
    }
    fn cure_poison(&mut self, who: Who<'_, Node>) -> Result<()> {
        let p = self.who(who)?;
        let cured = self
            .live
            .with_timers(&p, |natives, manager| {
                crate::timers::content::cure_poison(natives, manager)
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        cured
    }
    fn api_message_of(&mut self, who: Who<'_, Node>, text: &str) -> Result<()> {
        self.on(who, |h| m::Host::api_message(h, text))
    }
    fn visualize_of(&mut self, who: Who<'_, Node>, a: Animation, g: Graphics) -> Result<()> {
        self.on(who, |h| m::Host::visualize(h, a, g))
    }
    fn graphics_of(&mut self, who: Who<'_, Node>, g: Graphics) -> Result<()> {
        self.on(who, |h| p::Host::graphics(h, Some(g)))
    }
    fn face_entity(&mut self, target: Who<'_, Node>, _: i32) -> Result<()> {
        let target = match target {
            // Monster Examine's `face(player, npc)`.
            Who::Other(Node::Npc(npc)) => P(npc.clone()),
            other => self.who(other)?,
        };
        let p = self.p.clone();
        self.live
            .face_entity(&p, Some(&target))
            .map_err(Error::Binding)
    }
    fn lifepoints(&mut self, who: Who<'_, Node>) -> Result<i32> {
        let p = self.who(who)?;
        cs::Host::lifepoints(self.live, &p).map_err(bind)
    }
    fn maximum_lifepoints(&mut self, who: Who<'_, Node>) -> Result<i32> {
        let p = self.who(who)?;
        cs::Host::maximum_lifepoints(self.live, &p).map_err(bind)
    }
    fn level_of(&mut self, who: Who<'_, Node>, skill: i32) -> Result<i32> {
        self.on(who, |h| m::Host::level(h, skill))
    }
    fn static_level(&mut self, who: Who<'_, Node>, skill: i32) -> Result<i32> {
        let p = self.who(who)?;
        cs::Host::static_level(self.live, &p, skill).map_err(bind)
    }
    fn heal(&mut self, who: Who<'_, Node>, amount: i32) -> Result<()> {
        let p = self.who(who)?;
        let healed = cp::Host::heal(self.live, &p, amount)
            .map(|_| ())
            .map_err(bind);
        self.live.inner.drain(&p);
        healed
    }
    fn impact(&mut self, amount: i32) -> Result<()> {
        // ContentAPI impact(player, amount, NORMAL): the manual hit, then
        // playHurtAudio.
        self.manual_hit(amount, Some("NORMAL"))?;
        let p = self.p.clone();
        cp::Host::play_hurt_audio(self.live, &p).map_err(bind)
    }
    fn manual_hit(&mut self, amount: i32, kind: Option<&str>) -> Result<()> {
        // `player.getImpactHandler().manualHit(player, amount, kind)`.
        let kind = match kind {
            None => None,
            Some("NORMAL") => Some(cp::HitsplatType::Normal),
            Some(other) => return refuse(&format!("manualHit with {other}")),
        };
        let p = self.p.clone();
        let hit = cp::impact::manual_hit(self.live, &p, Some(&p), amount, kind)
            .map(|_| ())
            .map_err(bind);
        self.live.inner.drain(&p);
        hit
    }
    fn run_energy(&mut self, who: Who<'_, Node>) -> Result<f64> {
        let p = self.who(who)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        let energy = settings.fields.read().run_energy;
        Ok(energy)
    }
    fn set_run_energy(&mut self, who: Who<'_, Node>, value: f64) -> Result<()> {
        // Settings.setRunEnergy: the field alone, no packet.
        let p = self.who(who)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        settings.fields.write().run_energy = value;
        Ok(())
    }
    fn special_energy(&mut self, who: Who<'_, Node>) -> Result<i32> {
        let p = self.who(who)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        let energy = settings.fields.read().special_energy;
        Ok(energy)
    }
    fn set_special_energy(&mut self, who: Who<'_, Node>, value: i32) -> Result<()> {
        // Settings.setSpecialEnergy: the field, then varp 300.
        let p = self.who(who)?;
        let settings = self.live.inner.canonical(&p).player.settings();
        let mut ctx = super::inner::SettingsContext {
            inner: &mut self.live.inner,
            p: p.clone(),
        };
        let set = settings.set_special_energy(&mut ctx, value).map_err(bind);
        self.live.inner.drain(&p);
        set
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.api(|h, n| api::items::free_slots(h, n))
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        // ContentAPI removeItem(player, Item(id, amount), INVENTORY).
        self.api(|h, n| {
            let item = api::new_item(h, id, amount, 1000)?;
            api::items::remove_item(h, n, &api::Value::Node(item), api::Container::Inventory)
        })
    }
    fn random_double(&mut self, max: f64) -> Result<f64> {
        crate::world::drop_tables::random::random_double(&mut self.live.inner.generators, max)
            .map_err(bind)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(crate::world::animation::Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn delay_entity(&mut self, ticks: i32) -> Result<()> {
        // ContentAPI delayEntity: the script processor's delay, then lock.
        let delay = self.live.inner.ticks.wrapping_add(ticks);
        self.live
            .inner
            .canonical(&self.p)
            .player
            .scripts()
            .set_delay(delay);
        m::Host::lock(self, ticks)
    }
    fn send_graphics(&mut self, id: i32, at: [i32; 3]) -> Result<()> {
        // ContentAPI sendGraphics(id, location): Graphics(id) at height 0,
        // no delay.
        self.live.send_graphics_at([id, 0, 0], at).map_err(bind)
    }
    fn reset_animator(&mut self) -> Result<()> {
        self.api(|h, n| api::visuals::reset_animator(h, n))
    }
    fn get_or_start_timer(&mut self, identifier: &str) -> Result<()> {
        use crate::timers::content::{self as t, Kind};
        let kind = match identifier {
            "skillrestore" => Kind::SkillRestore,
            other => return refuse(&format!("getOrStartTimer<{other}> from the lunar book")),
        };
        let p = self.p.clone();
        let started = self
            .live
            .with_timers(&p, |natives, manager| {
                t::get_or_start(natives, manager, kind, &[]).map(|_| ())
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        started
    }
    fn heal_amount(&mut self) -> Result<i32> {
        let p = self.p.clone();
        self.live
            .with_timers(&p, |natives, _| {
                crate::timers::content::skill_restore_heal_amount(natives)
            })
            .map_err(bind)
    }
    fn teleport_as(&mut self, at: [i32; 3], kind: &str) -> Result<bool> {
        use crate::world::teleport::{self as tp, TeleportType};
        let kind = match kind {
            "LUNAR" => TeleportType::Lunar,
            "ANCIENT" => TeleportType::Ancient,
            other => return refuse(&format!("TeleportManager.send with {other}")),
        };
        let [x, y, z] = at;
        let location = crate::world::doors::Location::new(x, y, z);
        let p = self.p.clone();
        let sent = self
            .live
            .with_teleports(|h| {
                let manager = tp::Host::teleporter(h, &p)?;
                manager.send_type(h, Some(&location), Some(kind))
            })
            .map_err(bind);
        self.live.inner.drain(&p);
        sent
    }
    fn pulse_delay(&mut self, ticks: i32) -> Result<()> {
        // `delay = ...` inside the running pulse.
        let Some(handle) = self.live.round.magic.current_plugin_pulse.clone() else {
            return refuse("a pulse's delay outside its pulse");
        };
        handle.write().delay = ticks;
        Ok(())
    }
    fn compost_bin(&mut self, node: &Node) -> Result<bool> {
        // CompostBins.forObject(obj): forObjectID(obj.id).
        let id = scenery_id(node)?;
        self.compost_bin_id(id)
    }
    fn compost_bin_id(&mut self, id: i32) -> Result<bool> {
        // bins[SceneryDefinition.forId(id).varbitID].
        let varbit = self.object_varbit(id);
        Ok(CompostBins::for_varbit(varbit).is_some())
    }
    fn farming_patch(&mut self, node: &Node) -> Result<bool> {
        // FarmingPatch.forObject(obj): patches[forId(obj.id).varbitID].
        let id = scenery_id(node)?;
        let varbit = self.object_varbit(id);
        let patch = FarmingPatch::for_varbit(varbit);
        self.live.round.magic.lunar_patch = patch;
        Ok(patch.is_some())
    }
    fn patch_for(&mut self) -> Result<()> {
        // fPatch.getPatchFor(player): getOrStartTimer<CropGrowth>, then
        // crops.getPatch(fPatch, true).
        self.with_patch(|_, _| Ok(()))
    }
    fn patch(&mut self, query: &str) -> Result<bool> {
        let query = query.to_string();
        self.with_patch(move |patch, farm| match query.as_str() {
            "isWeedy" => patch.is_weedy(farm),
            "isEmptyAndWeeded" => patch.is_empty_and_weeded(farm),
            "isGrown" => Ok(patch.is_grown()),
            "isDead" => Ok(patch.is_dead),
            "isDiseased" => Ok(patch.is_diseased),
            "isFertilized" => Ok(patch.is_fertilized()),
            other => Err(crate::world::farming::Error::Binding(format!(
                "Patch.{other} from the lunar book"
            ))),
        })
    }
    fn cure_disease(&mut self) -> Result<()> {
        self.with_patch(|patch, farm| patch.cure_disease(farm))
    }
    fn supercompost(&mut self) -> Result<()> {
        // patch.compost = CompostType.SUPERCOMPOST: the field alone.
        self.with_patch(|patch, _| {
            patch.compost = CompostType::Supercompost;
            Ok(())
        })
    }
    fn npc_name(&mut self, node: &Node) -> Result<String> {
        // Kotlin's template of a null name is "null".
        let definition = self.npc_definition(node)?;
        let name = definition.read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn npc_combat_level(&mut self, node: &Node) -> Result<i32> {
        let definition = self.npc_definition(node)?;
        let level = definition.read().combat_level;
        Ok(level)
    }
    fn npc_lifepoints(&mut self, node: &Node) -> Result<Option<String>> {
        // definition.handlers[NPCConfigParser.LIFEPOINTS] as text.
        use crate::definitions::property::Property;
        let definition = self.npc_definition(node)?;
        let handlers = definition.read().handlers.clone();
        let value = handlers.read().get("lifepoints").cloned();
        Ok(match value {
            None | Some(Property::Null) => None,
            Some(Property::Int(v)) => Some(v.to_string()),
            Some(Property::Long(v)) => Some(v.to_string()),
            Some(Property::Text(v)) => Some(v),
            Some(other) => {
                return refuse(&format!("an NPC lifepoints handler of {other:?}"));
            }
        })
    }
    fn npc_max_hit(&mut self, node: &Node) -> Result<i32> {
        // npc.getSwingHandler(false).calculateHit(npc, player, 1.0).
        let Node::Npc(npc) = node else {
            return Err(Error::Cast);
        };
        let npc = P(npc.clone());
        let r = super::combat::behaviour::npc_swing_handler(self.live, &npc).map_err(bind)?;
        let p = self.p.clone();
        let hit =
            cp::handler::calculate_hit(self.live, &r, Some(&npc), Some(&p), 1.0).map_err(bind);
        self.live.inner.drain(&p);
        hit
    }
    fn npc_poison_immune(&mut self, node: &Node) -> Result<bool> {
        let Node::Npc(npc) = node else {
            return Err(Error::Cast);
        };
        self.live
            .npc_poison_immune(&P(npc.clone()))
            .map_err(Error::Binding)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.api(|h, n| api::items::add_item_or_drop(h, n, id, amount))
    }
    fn prayer_points(&mut self) -> Result<f64> {
        let p = self.p.clone();
        self.live
            .inner
            .with_profile(&p, |profile| profile.skills.prayer_points)
            .map_err(bind)
    }
    fn decrement_prayer_points(&mut self, amount: f64) -> Result<()> {
        let p = self.p.clone();
        let done = cp::Host::decrement_prayer_points(self.live, &p, amount).map_err(bind);
        self.live.inner.drain(&p);
        done
    }
    fn weapon_interface(&mut self) -> Result<bool> {
        // The WeaponInterface extension the login adds.
        let p = self.p.clone();
        Ok(self.live.inner.slot_mut(&p).canonical.weapon_tab.is_some())
    }
    fn select_auto_spell(&mut self, button: i32, adjust: bool, forced: bool) -> Result<()> {
        let p = self.p.clone();
        let selected = self
            .live
            .tabs(&p)
            .weapon(|tabs, w| w.select_auto_spell(tabs, button, adjust, forced))
            .map_err(bind);
        self.live.inner.drain(&p);
        selected
    }
    fn spellbook_change(
        &mut self,
        old: SpellBook,
        new: SpellBook,
        source: SpellbookChangeSource,
    ) -> Result<()> {
        use super::events::LiveEvent;
        let node = self.p.0.clone();
        self.live
            .entity_event(&node, LiveEvent::SpellbookChange { old, new, source })
            .map_err(|e| Error::Binding(e.to_string()))
    }
    fn set_spell_book(&mut self, book: SpellBook) -> Result<()> {
        let p = self.p.clone();
        self.live
            .inner
            .with_profile(&p, |profile| {
                crate::world::spells::book::SpellBookManager::set_spell_book(
                    &mut profile.spell_book,
                    book,
                )
            })
            .map_err(bind)
    }
    fn update_spell_book(&mut self) -> Result<()> {
        // SpellBookManager.update: openTab(Component(spellBook)), then
        // varbit 357 to the book's ordinal.
        let p = self.p.clone();
        let book = self
            .live
            .inner
            .with_profile(&p, |profile| profile.spell_book)
            .map_err(bind)?;
        let inner = &mut self.live.inner;
        let manager = inner.canonical(&p).player.manager();
        let component = inner.registry.component(book);
        crate::world::interfaces::open_tab_auto(inner, &manager, &component).map_err(bind)?;
        let ordinal = SpellBook::for_interface(book).ok_or(Error::Null)?.ordinal();
        self.live
            .inner
            .variables(&p, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), 357, ordinal, false)
            })
            .map_err(bind)?;
        self.live.inner.drain(&p);
        Ok(())
    }
    fn swap_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        // interpreter.sendOptions(title, options...).
        let p = self.p.clone();
        let lines = crate::world::dialogue::Lines::new(
            options
                .iter()
                .map(|o| Some(o.encode_utf16().collect()))
                .collect(),
        );
        let interpreter = self.live.interpreter_of(&p);
        let sent =
            interpreter.send_options(self.live, Some(title.encode_utf16().collect()), &lines);
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(bind)
    }
    fn open_tab(&mut self, id: i32) -> Result<()> {
        // interfaceManager.openTab(Component(id)).
        let p = self.p.clone();
        let inner = &mut self.live.inner;
        let manager = inner.canonical(&p).player.manager();
        let component = inner.registry.component(id);
        let opened =
            crate::world::interfaces::open_tab_auto(inner, &manager, &component).map_err(bind);
        self.live.inner.drain(&p);
        opened
    }
    fn end_dialogue(&mut self) -> Result<()> {
        // DialoguePlugin.end(): the interpreter's close.
        let p = self.p.clone();
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(&p);
        closed.map(|_| ()).map_err(bind)
    }
    fn consumable(&mut self, id: i32) -> Result<Option<Consumable>> {
        use crate::world::consumables::Kind;
        let table = self.live.round.eat.table.clone();
        Ok(table.lookup(id).map(|row| {
            let row = &table.rows[row];
            match row.consumable.kind {
                // BarbarianMix extends Potion.
                Kind::Potion | Kind::BarbarianMix => Consumable::Potion {
                    name: row.name.to_string(),
                    ids: row.consumable.ids.clone(),
                },
                _ => Consumable::Other,
            }
        }))
    }
    fn potion_effect(&mut self, who: Who<'_, Node>, potion: &str) -> Result<()> {
        let p = self.who(who)?;
        self.live
            .consumable_effect(&p, potion)
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
}

/// `MagicAltarListener`'s `on(ANCIENT_ALTAR, LUNAR_ALTAR, SCENERY,
/// "pray-at", "pray")` lambda.
pub struct MagicAltar;
impl crate::world::component_objects::NativeObject for MagicAltar {}

/// MagicAltarListener's class (its lambda's class in the registry).
pub const MAGIC_ALTAR_LISTENER: &str = "content.global.skill.magic.MagicAltarListener";

impl super::host::Live {
    /// `MagicAltarListener.defineListeners`: its one registration.
    pub fn define_magic_altar_listener(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{self as listeners, Function, FunctionKind};
        let casing = super::global::RootCasing;
        let options: Vec<Vec<u16>> = l::ALTAR_OPTIONS
            .iter()
            .map(|option| option.encode_utf16().collect())
            .collect();
        self.item_actions
            .listeners
            .clone()
            .add_ids(
                &casing,
                &[l::ANCIENT_ALTAR, l::LUNAR_ALTAR],
                listeners::Kind::Scenery.ordinal(),
                &options,
                Function::new(
                    FunctionKind::On,
                    format!("{MAGIC_ALTAR_LISTENER}$defineListeners$1"),
                    MagicAltar,
                ),
            )
            .map_err(|e| format!("{MAGIC_ALTAR_LISTENER}: {e:?}"))
    }

    /// The altar lambda on a player and the scenery.
    pub fn magic_altar_pray(
        &mut self,
        player: &Node,
        node: &Node,
    ) -> std::result::Result<bool, String> {
        let (Node::Player(player), Node::Scenery(scenery)) = (player, node) else {
            return Err("MagicAltarListener's option on a node that is not scenery".into());
        };
        let p = P(player.clone());
        let id = scenery.read().id;
        let mut host = ModernHost {
            live: self,
            p: p.clone(),
        };
        let result = l::pray_at_altar(&mut host, id);
        self.inner.drain(&p);
        result.map_err(|e| format!("MagicAltarListener: {e:?}"))
    }
}

/// `HunterKitInteraction`'s `on(Items.HUNTER_KIT_11159, ITEM, "open")` lambda.
pub struct HunterKitOpen;
impl crate::world::component_objects::NativeObject for HunterKitOpen {}

/// HunterKitInteraction's class (LunarData.kt).
pub const HUNTER_KIT_LISTENER: &str = "content.global.skill.magic.lunar.HunterKitInteraction";

/// `SpellTablets`' two `on(tablet, ITEM, "break")` lambdas.
pub struct SpellTabletBreak;
impl crate::world::component_objects::NativeObject for SpellTabletBreak {}

impl super::host::Live {
    /// `SpellTablets.defineListeners`: one registration per tablet.
    pub fn define_spell_tablets_listener(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{self as listeners, Function, FunctionKind};
        let option: Vec<u16> = m::TABLET_OPTION.encode_utf16().collect();
        for (n, tablet) in [m::B2B_TABLET, m::B2P_TABLET].into_iter().enumerate() {
            self.item_actions
                .listeners
                .clone()
                .add_ids(
                    &super::global::RootCasing,
                    &[tablet],
                    listeners::Kind::Item.ordinal(),
                    std::slice::from_ref(&option),
                    Function::new(
                        FunctionKind::On,
                        format!("{}$defineListeners${}", m::TABLETS_LISTENER, n + 1),
                        SpellTabletBreak,
                    ),
                )
                .map_err(|e| format!("{}: {e:?}", m::TABLETS_LISTENER))?;
        }
        Ok(())
    }

    /// A tablet's "break" on a player.
    pub fn spell_tablet_break(
        &mut self,
        player: &Node,
        tablet: i32,
    ) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("SpellTablets' option of a node that is not a player".into());
        };
        let p = P(player.clone());
        let mut host = ModernHost {
            live: self,
            p: p.clone(),
        };
        let result = m::break_tablet(&mut host, tablet);
        self.inner.drain(&p);
        result.map_err(|e| format!("SpellTablets: {e:?}"))
    }

    /// `HunterKitInteraction.defineListeners`: its one registration.
    pub fn define_hunter_kit_listener(&mut self) -> std::result::Result<(), String> {
        use crate::world::interaction_listeners::{self as listeners, Function, FunctionKind};
        let option: Vec<u16> = l::HUNTER_KIT_OPTION.encode_utf16().collect();
        self.item_actions
            .listeners
            .clone()
            .add_ids(
                &super::global::RootCasing,
                &[l::HUNTER_KIT],
                listeners::Kind::Item.ordinal(),
                &[option],
                Function::new(
                    FunctionKind::On,
                    format!("{HUNTER_KIT_LISTENER}$defineListeners$1"),
                    HunterKitOpen,
                ),
            )
            .map_err(|e| format!("{HUNTER_KIT_LISTENER}: {e:?}"))
    }

    /// The kit's "open" on a player.
    pub fn hunter_kit_open(&mut self, player: &Node) -> std::result::Result<bool, String> {
        let Node::Player(player) = player else {
            return Err("HunterKitInteraction's option of a node that is not a player".into());
        };
        let p = P(player.clone());
        let mut host = ModernHost {
            live: self,
            p: p.clone(),
        };
        let result = l::hunter_kit_open(&mut host);
        self.inner.drain(&p);
        result.map_err(|e| format!("HunterKitInteraction: {e:?}"))
    }
}
