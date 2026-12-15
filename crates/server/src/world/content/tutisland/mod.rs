//! Tutorial Island's start and its skip (content/region/misc/tutisland):
//! `TutorialLoginCheck` (the login listener), `TutorialStage.load` with
//! `hideTabs`, the progress bar and the hint icons, `TutorialDialogs`
//! (`sendStageDialog` for every stage and `TutorialDialogPreserver`),
//! `CharacterDesign` with `CharacterDesignInterface` (the stage-0 design
//! interface 771), `SkippyNPC` and `SkipTutorialDialogue` (the skip to
//! stage 71), and `TutorialMagicTutorDialogue` (Terrova, who sends a player
//! at stage 71 to Lumbridge with the starter items and `tutorial:complete`).
//!
//! The full tutorial's stage progression (`TutorialEventReceivers`,
//! `TutorialListeners`, the other instructors' dialogues, `RatTutorialNPC`,
//! `TutorialArea`) is not ported: [`stage::load`] hooks those receivers
//! through [`TutorialHost::tutorial_hook`], which the live world refuses by
//! name. Every stage of `TutorialStage.load` and of `sendStageDialog` is
//! ported, so the rest of the island can be layered on these.
//!
//! The JVM corpus fixtures/tutorial (oracle/tutorial: the original classes
//! over the dialogue content kit with the listener kit) is replayed against
//! this module by tests/tutorial.rs over the kit's recording host
//! (docs/tutorial-island.md).
pub mod design;
pub mod magic_tutor;
pub mod skippy;
pub mod stage;

use crate::world::{
    content,
    dialogue::{NodeHandle, Result},
};

/// `TutorialLoginCheck`, a login listener.
pub const LOGIN_CHECK_CLASS: &str = "content.region.misc.tutisland.handlers.TutorialLoginCheck";

/// The attributes the tutorial keeps.
pub const STAGE: &str = "tutorial:stage";
pub const STAGE_SAVE: &str = "/save:tutorial:stage";
pub const COMPLETE: &str = "tutorial:complete";
pub const COMPLETE_SAVE: &str = "/save:tutorial:complete";
pub const HINT_ICON: &str = "tutorial:hinticon";

/// The containers the tutorial reads and empties.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Inventory,
    Bank,
    Equipment,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Inventory => "inventory",
            Kind::Bank => "bank",
            Kind::Equipment => "equipment",
        }
    }
}

/// What a submitted pulse or a run task does when it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// TutorialLoginCheck's `Pulse(2)`: `TutorialStage.load(player,
    /// getAttribute(player, "tutorial:stage", 0), true)`.
    LoginLoad,
    /// Stage 32's `Pulse(3)`: the stage set to 33 and loaded.
    Stage33,
    /// Stage 0's and 45's `runTask(player, 10)`: `sendStageDialog(player,
    /// stage)` of the stage that ran it.
    StageDialog(i32),
}

/// A tab `InterfaceManager.openTab` opens: a `Component` of an id, the
/// player's `WeaponInterface` extension, or a `Component` of the player's
/// `spellBookManager.spellBook` (read after the interface manager).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Id(i32),
    Weapon,
    SpellBook,
}

/// The receivers `TutorialStage.load` hooks at login (besides
/// `TutorialDialogPreserver`), by the event class each hooks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receiver {
    Button,
    Interaction,
    Resource,
    UseWith,
    Fire,
    Kill,
}
impl Receiver {
    /// The receiver object's name.
    pub fn name(self) -> &'static str {
        match self {
            Receiver::Button => "TutorialButtonReceiver",
            Receiver::Interaction => "TutorialInteractionReceiver",
            Receiver::Resource => "TutorialResourceReceiver",
            Receiver::UseWith => "TutorialUseWithReceiver",
            Receiver::Fire => "TutorialFireReceiver",
            Receiver::Kill => "TutorialKillReceiver",
        }
    }
    /// The event class it hooks (`Event.ButtonClicked`, ...): its simple name.
    pub fn event(self) -> &'static str {
        match self {
            Receiver::Button => "ButtonClickEvent",
            Receiver::Interaction => "InteractionEvent",
            Receiver::Resource => "ResourceProducedEvent",
            Receiver::UseWith => "UseWithEvent",
            Receiver::Fire => "LitFireEvent",
            Receiver::Kill => "NPCKillEvent",
        }
    }
}

/// `TeleportManager.TeleportType` of a ContentAPI teleport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeleportType {
    Instant,
    Normal,
}
impl TeleportType {
    pub fn name(self) -> &'static str {
        match self {
            TeleportType::Instant => "INSTANT",
            TeleportType::Normal => "NORMAL",
        }
    }
}

/// Every call Tutorial Island's classes make beyond the dialogue library,
/// the content services ([`content::Host`]) and the listener host. The
/// recording host (tests/tutorial.rs) records each as the oracle's
/// stand-ins do; the live world answers it (world/live/tutorial.rs) or
/// refuses it by name.
pub trait TutorialHost: content::listener::ListenerHost {
    /// `player.skills.totalLevel`.
    fn tutorial_total_level(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `player.<container>.itemCount()`.
    fn tutorial_item_count(&mut self, player: &NodeHandle, kind: Kind) -> Result<i32>;
    /// `player.<container>.clear()`.
    fn tutorial_clear(&mut self, player: &NodeHandle, kind: Kind) -> Result<()>;
    /// `player.<container>.add(*items)` (its answer is not read).
    fn tutorial_add_all(
        &mut self,
        player: &NodeHandle,
        kind: Kind,
        items: &[(i32, i32)],
    ) -> Result<()>;
    /// `GameWorld.Pulser.submit(pulse)` of a pulse of `delay` ticks.
    fn tutorial_submit_pulse(&mut self, player: &NodeHandle, delay: i32, pulse: Kept)
    -> Result<()>;
    /// ContentAPI `runTask(player, delay)` (one repetition).
    fn tutorial_run_task(&mut self, player: &NodeHandle, delay: i32, task: Kept) -> Result<()>;
    /// `player.hook(event, receiver)` of a receiver of the full tutorial.
    fn tutorial_hook(&mut self, player: &NodeHandle, receiver: Receiver) -> Result<()>;
    /// `player.unhook(receiver)` of a receiver of the full tutorial.
    fn tutorial_unhook(&mut self, player: &NodeHandle, receiver: Receiver) -> Result<()>;
    /// ContentAPI `openOverlay(player, id)`.
    fn tutorial_open_overlay(&mut self, player: &NodeHandle, id: i32) -> Result<()>;
    /// ContentAPI `closeOverlay(player)`.
    fn tutorial_close_overlay(&mut self, player: &NodeHandle) -> Result<()>;
    /// ContentAPI `setInterfaceText(player, text, iface, child)`.
    fn tutorial_interface_text(
        &mut self,
        player: &NodeHandle,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// ContentAPI `lock(player, ticks)`.
    fn tutorial_lock(&mut self, player: &NodeHandle, ticks: i32) -> Result<()>;
    /// `player.lock()` (with no duration).
    fn tutorial_lock_player(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.unlock()`.
    fn tutorial_unlock(&mut self, player: &NodeHandle) -> Result<()>;
    /// ContentAPI `teleport(player, location, type)` (its answer is not read).
    fn tutorial_teleport(
        &mut self,
        player: &NodeHandle,
        to: [i32; 3],
        kind: TeleportType,
    ) -> Result<()>;
    /// ContentAPI `stopWalk(player)`.
    fn tutorial_stop_walk(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.locks.lockMovement(ticks)`.
    fn tutorial_lock_movement(&mut self, player: &NodeHandle, ticks: i32) -> Result<()>;
    /// `player.locks.unlockMovement()`.
    fn tutorial_unlock_movement(&mut self, player: &NodeHandle) -> Result<()>;
    /// `interfaceManager.tabs` (read for `isNotEmpty()`: the original's
    /// array of 15 slots is never empty).
    fn tutorial_tabs(&mut self, player: &NodeHandle) -> Result<()>;
    /// `interfaceManager.removeTabs(tabs...)`.
    fn tutorial_remove_tabs(&mut self, player: &NodeHandle, tabs: &[i32]) -> Result<()>;
    /// `interfaceManager.openTab(component)`.
    fn tutorial_open_tab(&mut self, player: &NodeHandle, tab: Tab) -> Result<()>;
    /// `interfaceManager.restoreTabs()`.
    fn tutorial_restore_tabs(&mut self, player: &NodeHandle) -> Result<()>;
    /// `interfaceManager.setViewedTab(index)`.
    fn tutorial_set_viewed_tab(&mut self, player: &NodeHandle, index: i32) -> Result<()>;
    /// `interfaceManager.openComponent(id)` (CharacterDesign's 771): the
    /// component opened, `None` when the manager refused it.
    fn tutorial_open_component(
        &mut self,
        player: &NodeHandle,
        id: i32,
    ) -> Result<Option<Self::Component>>;
    /// `interfaceManager.close()` (its answer is not read).
    fn tutorial_close_interface(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.getExtension(WeaponInterface.class) != null`.
    fn tutorial_weapon_extension(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `WeaponInterface(player)` then `player.addExtension(WeaponInterface.class, it)`.
    fn tutorial_new_weapon_extension(&mut self, player: &NodeHandle) -> Result<()>;
    /// `Repository.findNPC(id)`.
    fn tutorial_find_npc(&mut self, id: i32) -> Result<Option<Self::Npc>>;
    /// `HintIconManager.registerHintIcon(player, npc)`: the slot.
    fn tutorial_hint_npc(&mut self, player: &NodeHandle, npc: &Self::Npc) -> Result<i32>;
    /// `player.hintIconManager.freeSlot()`.
    fn tutorial_hint_free_slot(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `HintIconManager.registerHintIcon(player, location, 1, -1, slot,
    /// height, 3)`: the slot.
    fn tutorial_hint_at(
        &mut self,
        player: &NodeHandle,
        at: [i32; 3],
        slot: i32,
        height: i32,
    ) -> Result<i32>;
    /// `HintIconManager.removeHintIcon(player, slot)`.
    fn tutorial_hint_remove(&mut self, player: &NodeHandle, slot: i32) -> Result<()>;
    /// `player.appearance.isMale`.
    fn tutorial_appearance_male(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getAppearance().getGender()`: whether it is MALE.
    fn tutorial_gender_male(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getAppearance().changeGender(gender)`.
    fn tutorial_change_gender(&mut self, player: &NodeHandle, male: bool) -> Result<()>;
    /// `player.getAppearance().setGender(gender)`.
    fn tutorial_set_gender(&mut self, player: &NodeHandle, male: bool) -> Result<()>;
    /// `getAppearanceCache()[part].getLook()`.
    fn tutorial_look(&mut self, player: &NodeHandle, part: i32) -> Result<i32>;
    /// `getAppearanceCache()[part].getColor()`.
    fn tutorial_color(&mut self, player: &NodeHandle, part: i32) -> Result<i32>;
    /// `getAppearanceCache()[part].changeLook(look)`.
    fn tutorial_change_look(&mut self, player: &NodeHandle, part: i32, look: i32) -> Result<()>;
    /// `getAppearanceCache()[part].changeColor(color)`.
    fn tutorial_change_color(&mut self, player: &NodeHandle, part: i32, color: i32) -> Result<()>;
    /// `player.getAppearance().sync()`.
    fn tutorial_appearance_sync(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.isArtificial()`.
    fn tutorial_is_artificial(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getSettings().toggleMouseButton()`.
    fn tutorial_toggle_mouse_button(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.name`.
    fn tutorial_player_name(&mut self, player: &NodeHandle) -> Result<String>;
    /// `player.skills.experienceMultiplier`.
    fn tutorial_experience_multiplier(&mut self, player: &NodeHandle) -> Result<f64>;
    /// `player.skills.experienceMultiplier = rate`.
    fn tutorial_set_experience_multiplier(&mut self, player: &NodeHandle, rate: f64) -> Result<()>;
    /// `ServerConstants.XP_RATES`, `IRONMAN`, `RULES_AND_INFO_ENABLED`
    /// (static field reads, not recorded).
    fn tutorial_xp_rates(&mut self) -> Result<bool>;
    fn tutorial_ironman_option(&mut self) -> Result<bool>;
    fn tutorial_rules_enabled(&mut self) -> Result<bool>;
    /// `GameWorld.settings!!.enable_default_clan` (the settings read is
    /// recorded; `None` is null settings).
    fn tutorial_default_clan(&mut self) -> Result<Option<bool>>;
    /// `player.communication.currentClan = name`.
    fn tutorial_set_current_clan(&mut self, player: &NodeHandle, name: &str) -> Result<()>;
    /// `ManagementEvents.publish(JoinClanRequest(clanName, username))`.
    fn tutorial_publish_join_clan(&mut self, clan: &str, username: &str) -> Result<()>;
    /// `RulesAndInfo.openFor(player)`.
    fn tutorial_rules_and_info(&mut self, player: &NodeHandle) -> Result<()>;
    /// ContentAPI `queueScript(player, 4, QueueStrength.SOFT)` of the
    /// magic instructor's relock: its script locks the player and stops.
    fn tutorial_queue_relock(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `getAttribute(player, "tutorial:stage", 0)` (ContentAPI).
#[inline]
pub fn stage_of<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<i32> {
    content::everyday::get_attribute_int(h, p, STAGE, 0)
}

/// `TutorialLoginCheck.login(player)`: nothing once `tutorial:complete`; an
/// account at stage 0 with a total level over 33 or any item banked or
/// carried is marked complete; otherwise a 2-tick pulse loads the stage
/// (`TutorialStage.load(player, stage, true)`).
pub fn login_check<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    if content::everyday::get_attribute_bool(h, p, COMPLETE, false)? {
        return Ok(());
    }
    if stage_of(h, p)? == 0
        && (h.tutorial_total_level(p)? > 33
            || h.tutorial_item_count(p, Kind::Bank)? > 0
            || h.tutorial_item_count(p, Kind::Inventory)? > 0)
    {
        return content::Services::api_set_attribute(
            h,
            p,
            COMPLETE_SAVE,
            content::Attr::Bool(true),
        );
    }
    h.tutorial_submit_pulse(p, 2, Kept::LoginLoad)
}
