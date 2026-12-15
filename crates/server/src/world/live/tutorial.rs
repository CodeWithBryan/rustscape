//! Tutorial Island's start and its skip over the live world
//! (world::content::tutisland, docs/tutorial-island.md): the live world as
//! the [`TutorialHost`], the login listener's and the stages' pulses (a
//! `GameWorld.Pulser` pulse for `TutorialLoginCheck`'s `Pulse(2)` and stage
//! 32's `Pulse(3)`, the player's pulse manager for ContentAPI `runTask`),
//! run by identity from the world's pulse runner ([`Live::tutorial_pulse_body`]),
//! and SkippyNPC's tick ([`Live::skippy_tick`]).
//!
//! What the live world does not answer: the full tutorial's
//! `TutorialEventReceivers` (hooked at login and unhooked at the leave) are a
//! named skip, so a player who does not take Skippy's skip stays at stage 0
//! (nothing advances the stage); `RulesAndInfo` and the magic instructor's
//! relock (only with `RULES_AND_INFO_ENABLED`) are refused by name.
use super::{P, host::Live, inner::Inner};
use crate::{
    definitions::item::Shared,
    inventory::{container::Container as InvContainer, item::Item},
    player::appearance::Gender,
    pulses,
    world::{
        action_locks,
        content::{
            self,
            tutisland::{self as tut, Kept, Kind, Receiver, Tab, TeleportType, TutorialHost},
        },
        dialogue::{self as d, NodeHandle, Result},
        interfaces,
        player_managers::hint_icons::{self, Target},
        teleport as tp,
    },
};

/// The class name of the pulses this binding submits (the anonymous
/// `Pulse` objects of TutorialLoginCheck, TutorialStage and ContentAPI
/// `runTask`).
const PULSE_CLASS: &str = "content.region.misc.tutisland.handlers.TutorialStage$Pulse";

/// The pulses waiting to run.
#[derive(Default)]
pub struct TutorialWorld {
    /// (the pulse, its player, what it runs).
    pub pulses: Vec<(pulses::Handle, P, Kept)>,
}

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// The container operations the tutorial makes.
enum Op<'a> {
    /// `Container.clear()`.
    Clear,
    /// `Container.add(Item...)`.
    Add(&'a crate::inventory::container::Items),
}
impl Op<'_> {
    fn run(
        &self,
        target: &mut InvContainer,
        defs: &crate::definitions::item::Registry,
        ctx: &mut impl crate::inventory::container::Context,
    ) -> crate::inventory::Result<()> {
        match self {
            Op::Clear => target.clear(true, defs, ctx),
            Op::Add(items) => target.add_many(items, defs, ctx).map(|_| ()),
        }
    }
}

impl Live {
    /// The live player of a content node.
    fn tutorial_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(d::Error::Cast)
        }
    }

    /// An interface manager call with the player current; what it queued is
    /// sent.
    fn tutorial_ui<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Inner, &interfaces::Manager) -> interfaces::Result<T>,
    ) -> Result<T> {
        let manager = self.inner.canonical(p).player.manager();
        let previous = self.inner.current.replace(p.clone());
        let result = f(&mut self.inner, &manager);
        self.inner.current = previous;
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// The player's container of `kind` (`player.getBank()` is the bank in
    /// use).
    fn tutorial_container(&self, p: &P, kind: Kind) -> InvContainer {
        let player = &self.inner.canonical(p).player;
        match kind {
            Kind::Inventory => player.inventory(),
            Kind::Bank => player.bank().container(),
            Kind::Equipment => player.equipment(),
        }
    }
    /// A container operation with the context its listeners are bound to:
    /// the inventory's through the canonical player, the bank's through the
    /// banking context, the EquipmentListener's through the equipment one.
    fn tutorial_on_container(&mut self, p: &P, kind: Kind, op: Op<'_>) -> Result<()> {
        let mut target = self.tutorial_container(p, kind);
        let defs = self.inner.items.clone();
        let result = match kind {
            Kind::Inventory => {
                let canonical = self.inner.canonical(p).player.clone();
                let inner = &mut self.inner;
                canonical.apply(
                    &mut inner.state,
                    &mut inner.frames,
                    super::now_millis,
                    |_, defs, ctx| op.run(&mut target, defs, ctx),
                )
            }
            Kind::Bank => op.run(
                &mut target,
                &defs,
                &mut super::bank::BankUi::new(&mut self.inner),
            ),
            Kind::Equipment => op.run(
                &mut target,
                &defs,
                &mut super::inner::EquipmentContext {
                    inner: &mut self.inner,
                    p: p.clone(),
                    listeners: None,
                    in_falconry: None,
                    falconry_refused: false,
                },
            ),
        };
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it. Each runs once (`return true`); a player who left drops it
    /// without running it.
    pub fn tutorial_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.tutorial.pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, p, kept) = pulses.remove(at);
        pulses::stop_base(&handle);
        if !self.inner.players.contains_key(&p.node()) {
            return Some(Ok(true));
        }
        let result = tut::stage::run_kept(self, &p.0, kept);
        self.inner.drain(&p);
        Some(result.map(|()| true))
    }

    /// `SkippyNPC.tick()` for Skippy (2796): it replaces `NPC.tick()`, so no
    /// base tick runs; `None` for every other NPC.
    pub fn skippy_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let row = self.inner.npcs.rows.get(&npc.node())?;
        if row.id != tut::skippy::SKIPPY {
            return None;
        }
        let result = match tut::skippy::tick(self) {
            Ok(Some(text)) => self
                .npc_chat(npc.node(), text.to_owned())
                .map(|_| ())
                .map_err(|e| crate::world::npc::Error::Binding(format!("{e:?}"))),
            Ok(None) => Ok(()),
            Err(e) => Err(crate::world::npc::Error::Binding(format!("{e:?}"))),
        };
        Some(result)
    }

    /// `CharacterDesign.handleButtons(player, button)` (the
    /// CharacterDesignInterface component plugin of 771).
    pub fn character_design_button(&mut self, p: &P, button: i32) -> Result<bool> {
        let handled = tut::design::handle_buttons(self, &p.0, button);
        self.inner.drain(p);
        handled
    }

    /// The JoinClanRequest of the leave (`ManagementEvents.publish`).
    fn tutorial_join_clan(&mut self, clan: &str, username: &str) {
        self.social
            .publish(crate::world::social::Event::JoinClanRequest {
                clan_name: clan.to_owned(),
                username: username.to_owned(),
            });
    }
}

impl TutorialHost for Live {
    fn tutorial_total_level(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.total_level())
            .map_err(bind)
    }
    fn tutorial_item_count(&mut self, player: &NodeHandle, kind: Kind) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        Ok(self.tutorial_container(&p, kind).count())
    }
    fn tutorial_clear(&mut self, player: &NodeHandle, kind: Kind) -> Result<()> {
        // Container.clear(): clear(true), the refresh sent.
        let p = self.tutorial_player(player)?;
        self.tutorial_on_container(&p, kind, Op::Clear)
    }
    fn tutorial_add_all(
        &mut self,
        player: &NodeHandle,
        kind: Kind,
        items: &[(i32, i32)],
    ) -> Result<()> {
        // Container.add(Item...): each added without firing, then update().
        let p = self.tutorial_player(player)?;
        let handles: Vec<_> = items
            .iter()
            .map(|&(id, amount)| Some(Shared::new(Item::new(id, amount, 1000, &self.inner.items))))
            .collect();
        let items = Shared::new(handles);
        self.tutorial_on_container(&p, kind, Op::Add(&items))
    }
    fn tutorial_submit_pulse(
        &mut self,
        player: &NodeHandle,
        delay: i32,
        pulse: Kept,
    ) -> Result<()> {
        // GameWorld.Pulser.submit(object : Pulse(delay) { ... }).
        let p = self.tutorial_player(player)?;
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            PULSE_CLASS.into(),
        ));
        self.driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(bind)?;
        self.round.tutorial.pulses.push((handle, p, pulse));
        Ok(())
    }
    fn tutorial_run_task(&mut self, player: &NodeHandle, delay: i32, task: Kept) -> Result<()> {
        // ContentAPI runTask: entity.pulseManager.run(object : Pulse(delay)),
        // one repetition. Another pulse of the manager replaces it.
        let p = self.tutorial_player(player)?;
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            PULSE_CLASS.into(),
        ));
        let submitted = self
            .run_content_pulse(&p, handle.clone(), |_| true)
            .map_err(d::Error::Binding)?;
        self.round
            .tutorial
            .pulses
            .retain(|(h, _, _)| pulses::is_running_base(h));
        if submitted {
            self.round.tutorial.pulses.push((handle, p, task));
        }
        Ok(())
    }
    fn tutorial_hook(&mut self, _: &NodeHandle, _: Receiver) -> Result<()> {
        self.inner.not_ported.skip(
            "TutorialStage.load's TutorialEventReceivers hook (the full tutorial's stage progression)",
        );
        Ok(())
    }
    fn tutorial_unhook(&mut self, _: &NodeHandle, _: Receiver) -> Result<()> {
        self.inner.not_ported.skip(
            "the magic instructor's unhook of the TutorialEventReceivers (never hooked: the full tutorial)",
        );
        Ok(())
    }
    fn tutorial_open_overlay(&mut self, player: &NodeHandle, id: i32) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn tutorial_close_overlay(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, interfaces::close_overlay)
    }
    fn tutorial_interface_text(
        &mut self,
        player: &NodeHandle,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.inner.text(&p, text, iface, child).map_err(bind)
    }
    fn tutorial_lock(&mut self, player: &NodeHandle, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(player).map_err(bind)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(bind)
    }
    fn tutorial_lock_player(&mut self, player: &NodeHandle) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(player).map_err(bind)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(bind)
    }
    fn tutorial_unlock(&mut self, player: &NodeHandle) -> Result<()> {
        self.inner.state.locks(player).map_err(bind)?.unlock();
        Ok(())
    }
    fn tutorial_teleport(
        &mut self,
        player: &NodeHandle,
        to: [i32; 3],
        kind: TeleportType,
    ) -> Result<()> {
        let p = self.tutorial_player(player)?;
        match kind {
            // entity.properties.teleportLocation = loc.
            TeleportType::Instant => self.set_teleport_location_of(p.node(), to).map_err(bind),
            // entity.teleporter.send(loc, NORMAL).
            TeleportType::Normal => {
                let location = crate::world::doors::Location::new(to[0], to[1], to[2]);
                let sent = self.with_teleports(|h| {
                    let manager = tp::Host::teleporter(h, &p)?;
                    manager.send_type(h, Some(&location), Some(tp::TeleportType::Normal))
                });
                self.inner.drain(&p);
                sent.map(|_| ()).map_err(bind)
            }
        }
    }
    fn tutorial_stop_walk(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.walk_reset(&p).map_err(bind)
    }
    fn tutorial_lock_movement(&mut self, player: &NodeHandle, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        state
            .locks(player)
            .map_err(bind)?
            .lock_kind(
                action_locks::Kind::Movement,
                ticks,
                state,
                &mut action_locks::Clock,
            )
            .map_err(bind)
    }
    fn tutorial_unlock_movement(&mut self, player: &NodeHandle) -> Result<()> {
        self.inner
            .state
            .locks(player)
            .map_err(bind)?
            .unlock_kind(action_locks::Kind::Movement)
            .map_err(bind)
    }
    fn tutorial_tabs(&mut self, _: &NodeHandle) -> Result<()> {
        // A field read: the array of 15 slots is never empty.
        Ok(())
    }
    fn tutorial_remove_tabs(&mut self, player: &NodeHandle, tabs: &[i32]) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, |inner, m| interfaces::remove_tabs(inner, m, tabs))
    }
    fn tutorial_open_tab(&mut self, player: &NodeHandle, tab: Tab) -> Result<()> {
        let p = self.tutorial_player(player)?;
        match tab {
            Tab::Id(id) => {
                let c = self.inner.registry.component(id);
                self.inner.open_tab_of(&p, &c).map_err(bind)
            }
            // openTab(getExtension(WeaponInterface)): a missing one fails.
            Tab::Weapon => self.inner.open_weapon_tab_of(&p).map_err(bind),
            Tab::SpellBook => self.tutorial_ui(&p, |inner, m| {
                let id = interfaces::Context::spellbook(inner)?;
                let c = inner.registry.component(id);
                interfaces::open_tab_auto(inner, m, &c)
            }),
        }
    }
    fn tutorial_restore_tabs(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, interfaces::restore_tabs)
    }
    fn tutorial_set_viewed_tab(&mut self, player: &NodeHandle, index: i32) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, |inner, m| interfaces::set_viewed_tab(inner, m, index))
    }
    fn tutorial_open_component(
        &mut self,
        player: &NodeHandle,
        id: i32,
    ) -> Result<Option<interfaces::Handle>> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, |inner, m| interfaces::open_id(inner, m, id))
    }
    fn tutorial_close_interface(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, |inner, m| interfaces::close(inner, m).map(|_| ()))
    }
    fn tutorial_weapon_extension(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.tutorial_player(player)?;
        Ok(self.inner.canonical(&p).weapon.is_some())
    }
    fn tutorial_new_weapon_extension(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.tutorial_ui(&p, |inner, _| {
            let c = interfaces::Context::create_weapon(inner)?;
            interfaces::Context::add_weapon(inner, c)
        })
    }
    fn tutorial_find_npc(&mut self, id: i32) -> Result<Option<P>> {
        let repository = self.repository.clone();
        repository.find_npc(self, id).map_err(bind)
    }
    fn tutorial_hint_npc(&mut self, player: &NodeHandle, npc: &P) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        let target = Target::Entity(npc.0.clone());
        let slot = hint_icons::register(self, &p, Some(&target)).map_err(bind);
        self.inner.drain(&p);
        slot
    }
    fn tutorial_hint_free_slot(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        Ok(hint_icons::Host::hint_icons(self, &p)
            .map_err(bind)?
            .free_slot())
    }
    fn tutorial_hint_at(
        &mut self,
        player: &NodeHandle,
        at: [i32; 3],
        slot: i32,
        height: i32,
    ) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        let target = Target::Node(at);
        let slot = hint_icons::register_typed(
            &mut super::items::agility::LocationIcons(self),
            &p,
            Some(&target),
            1,
            -1,
            slot,
            height,
            3,
        )
        .map_err(bind);
        self.inner.drain(&p);
        slot
    }
    fn tutorial_hint_remove(&mut self, player: &NodeHandle, slot: i32) -> Result<()> {
        let p = self.tutorial_player(player)?;
        let removed = hint_icons::remove(self, &p, slot).map_err(bind);
        self.inner.drain(&p);
        removed
    }
    fn tutorial_appearance_male(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.tutorial_player(player)?;
        Ok(self.inner.canonical(&p).player.appearance().is_male())
    }
    fn tutorial_gender_male(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.tutorial_player(player)?;
        let gender = self.inner.canonical(&p).player.appearance().gender();
        Ok(gender.ok_or(d::Error::Null)? == Gender::Male)
    }
    fn tutorial_change_gender(&mut self, player: &NodeHandle, male: bool) -> Result<()> {
        self.tutorial_set_gender(player, male)?;
        self.tutorial_appearance_sync(player)
    }
    fn tutorial_set_gender(&mut self, player: &NodeHandle, male: bool) -> Result<()> {
        let p = self.tutorial_player(player)?;
        let gender = if male { Gender::Male } else { Gender::Female };
        self.inner
            .canonical(&p)
            .player
            .appearance()
            .set_gender(Some(gender))
            .map_err(bind)
    }
    fn tutorial_look(&mut self, player: &NodeHandle, part: i32) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        let index = usize::try_from(part).map_err(|_| d::Error::Index)?;
        let appearance = self.inner.canonical(&p).player.appearance();
        let part = appearance
            .part(index)
            .map_err(bind)?
            .ok_or(d::Error::Null)?;
        Ok(part.read().look)
    }
    fn tutorial_color(&mut self, player: &NodeHandle, part: i32) -> Result<i32> {
        let p = self.tutorial_player(player)?;
        let index = usize::try_from(part).map_err(|_| d::Error::Index)?;
        let appearance = self.inner.canonical(&p).player.appearance();
        let part = appearance
            .part(index)
            .map_err(bind)?
            .ok_or(d::Error::Null)?;
        Ok(part.read().color)
    }
    fn tutorial_change_look(&mut self, player: &NodeHandle, part: i32, look: i32) -> Result<()> {
        let p = self.tutorial_player(player)?;
        let index = usize::try_from(part).map_err(|_| d::Error::Index)?;
        let appearance = self.inner.canonical(&p).player.appearance();
        let part = appearance
            .part(index)
            .map_err(bind)?
            .ok_or(d::Error::Null)?;
        part.write().look = look;
        Ok(())
    }
    fn tutorial_change_color(&mut self, player: &NodeHandle, part: i32, color: i32) -> Result<()> {
        let p = self.tutorial_player(player)?;
        let index = usize::try_from(part).map_err(|_| d::Error::Index)?;
        let appearance = self.inner.canonical(&p).player.appearance();
        let part = appearance
            .part(index)
            .map_err(bind)?
            .ok_or(d::Error::Null)?;
        part.write().color = color;
        Ok(())
    }
    fn tutorial_appearance_sync(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        super::appearance::sync(&self.inner, &p).map_err(bind)
    }
    fn tutorial_is_artificial(&mut self, player: &NodeHandle) -> Result<bool> {
        // The live world's players are connected ones (no AIPlayer here).
        self.tutorial_player(player)?;
        Ok(false)
    }
    fn tutorial_toggle_mouse_button(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.tutorial_player(player)?;
        let settings = self.inner.canonical(&p).player.settings();
        let toggled = settings
            .toggle_mouse_button(&mut super::inner::SettingsContext {
                inner: &mut self.inner,
                p: p.clone(),
            })
            .map_err(bind);
        self.inner.drain(&p);
        toggled
    }
    fn tutorial_player_name(&mut self, player: &NodeHandle) -> Result<String> {
        let p = self.tutorial_player(player)?;
        Ok(self.inner.slot(&p).name.clone())
    }
    fn tutorial_experience_multiplier(&mut self, player: &NodeHandle) -> Result<f64> {
        let p = self.tutorial_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.experience_multiplier)
            .map_err(bind)
    }
    fn tutorial_set_experience_multiplier(&mut self, player: &NodeHandle, rate: f64) -> Result<()> {
        let p = self.tutorial_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.experience_multiplier = rate)
            .map_err(bind)
    }
    fn tutorial_xp_rates(&mut self) -> Result<bool> {
        Ok(self.commands.xp_rates)
    }
    fn tutorial_ironman_option(&mut self) -> Result<bool> {
        Ok(self.commands.ironman)
    }
    fn tutorial_rules_enabled(&mut self) -> Result<bool> {
        Ok(self.inner.constants.rules_and_info_enabled)
    }
    fn tutorial_default_clan(&mut self) -> Result<Option<bool>> {
        Ok(Some(self.inner.settings.enable_default_clan))
    }
    fn tutorial_set_current_clan(&mut self, player: &NodeHandle, name: &str) -> Result<()> {
        let p = self.tutorial_player(player)?;
        crate::world::social::Host::with_details(&mut self.inner, &p, |details| {
            details.communication.current_clan = Some(name.to_owned())
        });
        Ok(())
    }
    fn tutorial_publish_join_clan(&mut self, clan: &str, username: &str) -> Result<()> {
        self.tutorial_join_clan(clan, username);
        Ok(())
    }
    fn tutorial_rules_and_info(&mut self, _: &NodeHandle) -> Result<()> {
        Err(content::refused(
            "RulesAndInfo.openFor (the rules interface, with RULES_AND_INFO_ENABLED)",
        ))
    }
    fn tutorial_queue_relock(&mut self, _: &NodeHandle) -> Result<()> {
        Err(content::refused(
            "the magic instructor's queued relock (with RULES_AND_INFO_ENABLED)",
        ))
    }
}
