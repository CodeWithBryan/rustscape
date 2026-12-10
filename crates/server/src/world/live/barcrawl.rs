//! Alfred Grimhand's Barcrawl over the live world
//! (world::content::kandarin::barcrawl, docs/barcrawl.md): the players'
//! managers (made by the login listener, kept in [`BarcrawlWorld`], saved
//! and parsed under `barCrawl` by the PersistPlayer hook in super::inner's
//! `Rest`), the drink's 6-tick pulse and the Rising Sun's 3-tick camera
//! reset (each a `GameWorld.Pulser` pulse, run at the start of the tick it
//! is due: [`Live::barcrawl_pulses`]), and the dialogue host.
use super::{P, host::Live};
use crate::world::{
    combat_pulse::{self as cp, impact},
    combat_swing as cs,
    content::kandarin::barcrawl::{self as bc, Effects, Manager},
    dialogue::{self as d, Entity, NodeHandle, Result},
};
use std::collections::HashMap;

/// A pulse of the barcrawl: the drink's (`message(false)`, `effect`) and
/// the Rising Sun's camera reset.
#[derive(Clone, Copy, Debug)]
pub enum Pending {
    Drink(usize),
    CameraReset,
}

/// The players' managers and the pending pulses.
#[derive(Default)]
pub struct BarcrawlWorld {
    pub managers: HashMap<crate::world::player_walk::Node, Manager>,
    /// (player, the tick it runs at, the pulse).
    pub pulses: Vec<(P, i32, Pending)>,
}

/// BarbarianOutpostCourse as the barcrawl card's "read" option handler.
pub struct CardOption;
impl crate::definitions::option_handler::NativeOptionHandler for CardOption {}

/// The manager's PersistPlayer hook index in the scan.
pub fn hook_index() -> Option<usize> {
    crate::startup::scan::section("listeners.persistPlayer")
        .iter()
        .position(|class| *class == bc::MANAGER_CLASS)
}

fn bind<E: std::fmt::Debug>(e: E) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// The player's side of `BarcrawlType.message`/`effect` and the card.
pub struct Drinker<'a> {
    pub live: &'a mut Live,
    pub p: P,
}

impl Effects for Drinker<'_> {
    type Error = d::Error;
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(bind)
    }
    fn chat(&mut self, text: &str) -> Result<()> {
        let handle = self.p.0.clone();
        crate::world::content::Services::send_chat(
            self.live,
            crate::world::content::Actor::Player(&handle),
            text,
        )
        .map(|_| ())
    }
    fn hit(&mut self, amount: i32) -> Result<()> {
        let p = self.p.clone();
        impact::manual_hit(
            self.live,
            &p,
            Some(&p),
            amount,
            Some(cp::HitsplatType::Normal),
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        let p = self.p.clone();
        cs::Host::level(self.live, &p, skill).map_err(bind)
    }
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        let p = self.p.clone();
        cp::Host::update_level(self.live, &p, skill, amount, maximum)
            .map(|_| ())
            .map_err(bind)
    }
    fn player_dialogue(&mut self, text: &str) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let entity: Entity<Live> = bc::player_entity(&self.p.0);
        let lines = crate::world::content::java_plugin::lines(&[text]);
        interpreter
            .send_dialogues_for(self.live, Some(&entity), -1, &lines)
            .map(|_| ())
    }
    fn shake_camera(&mut self) -> Result<()> {
        use crate::world::command_packets::CameraType;
        self.camera(CameraType::Shake)?;
        let due = self.live.inner.ticks + 3;
        self.live
            .inner
            .barcrawl
            .pulses
            .push((self.p.clone(), due, Pending::CameraReset));
        Ok(())
    }
    fn open_card(&mut self) -> Result<()> {
        crate::world::social::Host::open_component(&mut self.live.inner, &self.p, bc::COMPONENT)
            .map_err(bind)
    }
    fn card_string(&mut self, text: &str, child: i32) -> Result<()> {
        self.live
            .inner
            .text(&self.p, text, bc::COMPONENT, child)
            .map_err(bind)
    }
}

impl Drinker<'_> {
    /// `PacketRepository.send(CameraViewPacket, CameraContext(player, kind,
    /// 4, 4, 1, 4, 4))`.
    fn camera(&mut self, kind: crate::world::command_packets::CameraType) -> Result<()> {
        use crate::world::command_packets as packets;
        let p = self.p.clone();
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let last_scene = self
            .live
            .inner
            .state
            .actor(p.node())
            .map_err(bind)?
            .queue
            .state
            .read()
            .entity
            .last_scene
            .as_ref()
            .map(crate::world::doors::Location::coordinates);
        let frame = packets::camera(
            packets::Camera {
                kind,
                x: 4,
                y: 4,
                height: 1,
                speed: 4,
                zoom_speed: 4,
            },
            counter,
            last_scene,
        )
        .map_err(bind)?;
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
}

impl Live {
    /// `BarcrawlManager.login(player)`: a new manager for the player.
    pub fn barcrawl_login(&mut self, p: &P) {
        self.inner
            .barcrawl
            .managers
            .insert(p.node(), Manager::default());
    }
    /// `BarcrawlManager.getInstance(player)`: the login listener's manager,
    /// or a fresh one.
    pub fn barcrawl_manager(&self, p: &P) -> Manager {
        self.inner
            .barcrawl
            .managers
            .get(&p.node())
            .cloned()
            .unwrap_or_default()
    }
    /// The card's "read": `BarcrawlManager.getInstance(player).read()`.
    pub fn barcrawl_read(&mut self, p: &P) -> Result<()> {
        let manager = self.barcrawl_manager(p);
        bc::read(
            &mut Drinker {
                live: self,
                p: p.clone(),
            },
            &manager,
        )
    }
    /// Runs the barcrawl pulses due this tick (a player gone drops them).
    pub fn barcrawl_pulses(&mut self) {
        let now = self.inner.ticks;
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.inner.barcrawl.pulses)
            .into_iter()
            .partition(|(_, at, _)| *at <= now);
        self.inner.barcrawl.pulses = later;
        for (p, _, pending) in due {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let mut drinker = Drinker {
                live: self,
                p: p.clone(),
            };
            let result = match pending {
                Pending::Drink(ordinal) => bc::message(&mut drinker, ordinal, false)
                    .and_then(|_| bc::effect(&mut drinker, ordinal)),
                Pending::CameraReset => {
                    drinker.camera(crate::world::command_packets::CameraType::Reset)
                }
            };
            if let Err(e) = result {
                self.inner
                    .log_line(format!("BarcrawlType pulse ({pending:?}): {e:?}"));
            }
        }
    }
    /// Registers the barcrawl dialogue (the class scan's BarcrawlDialogue).
    pub fn barcrawl_register_dialogue(&mut self, registry: &d::Registry<Live>) -> Result<()> {
        bc::dialogue_prototype::<Live>().init(self, registry)
    }
    /// `ClassScanner.definePlugin(new BarbarianGuardDialogue())`.
    pub fn barcrawl_register_guard(&mut self) -> Result<()> {
        let registry = self.round.talk.registry.clone();
        bc::guard_prototype::<Live>().init(self, &registry)
    }
}

impl bc::BarcrawlHost for Live {
    fn barcrawl(&mut self, player: &NodeHandle) -> Result<Manager> {
        Ok(self.barcrawl_manager(&P(player.clone())))
    }
    fn set_barcrawl(&mut self, player: &NodeHandle, manager: Manager) -> Result<()> {
        // A fresh manager (no login listener reached the player) is dropped.
        if let Some(m) = self.inner.barcrawl.managers.get_mut(&player.node) {
            *m = manager;
        }
        Ok(())
    }
    fn barcrawl_message(&mut self, player: &NodeHandle, ordinal: usize, start: bool) -> Result<()> {
        bc::message(
            &mut Drinker {
                live: self,
                p: P(player.clone()),
            },
            ordinal,
            start,
        )
    }
    fn barcrawl_drink(&mut self, player: &NodeHandle, ordinal: usize) -> Result<()> {
        crate::world::content::lumbridge::rune_mysteries::Host::lock_player(self, player, 6)?;
        let due = self.inner.ticks + 6;
        self.inner
            .barcrawl
            .pulses
            .push((P(player.clone()), due, Pending::Drink(ordinal)));
        Ok(())
    }
}
