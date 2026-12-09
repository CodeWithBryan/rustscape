//! FarmingPatchZone in the live world (`world::farming::patch_zone`, whose
//! library has the JVM corpus `fixtures/farming`; this binding has none):
//! its MapArea zone (ClassScanner's MapZone over the three borders,
//! `FarmingPatchZoneMapArea`), its tick as the first of the installed tick
//! listeners, Githan's spawn and SpiritDialogue as a DialogueFile of the
//! native interpreter.
//!
//! Joined: the zone monitor's enter and leave, the static Farming level,
//! `new NPC(id)` with its location field, `init()`, `moveStep()` (west,
//! south, east, north: the first step a dumb path reaches), `face(player)`,
//! `openDialogue(player, file, npc)` and `poofClear`'s world pulse (the
//! one the implings' binding runs, super::implings). `isArtificial` is
//! false: every player of this world is a session's player.
use super::super::{P, host::Live};
use crate::world::{
    dialogue::{self as d, Arg, FacialExpression, File, FileBody},
    doors::Location,
    farming::{
        Error, Result,
        farmers::Expression,
        patch_zone::{self as zone, PatchZone, SpiritHost},
    },
    live::combat::masks::FaceTarget,
    player_walk::NodeHandle,
    zones::{self, Borders, EntityKind, Zone},
};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The zone object of this world.
#[derive(Default)]
pub struct PatchZoneWorld {
    pub zone: PatchZone<usize>,
    pub installed: bool,
}

/// `patch_zone::Host` over the live world.
struct Zoned<'a> {
    live: &'a mut Live,
}
impl Zoned<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
}
impl zone::Host for Zoned<'_> {
    type Player = usize;
    type Npc = NodeHandle;
    fn static_level(&mut self, player: &usize) -> Result<i32> {
        let p = self.p(*player)?;
        crate::world::combat_swing::Host::static_level(self.live, &p, zone::FARMING).map_err(fail)
    }
    fn is_artificial(&mut self, _: &usize) -> Result<bool> {
        Ok(false)
    }
    fn npc_new(&mut self, id: i32) -> Result<NodeHandle> {
        // Githan: held by the zone's dialogue and, once initialised, the
        // repository; poofClear's `clear()` drops the repository's handle,
        // and `reclaim_transient_npcs` removes the node once the dialogue
        // has let it go too.
        self.live.npc_new_transient(id, None, None).map_err(fail)
    }
    fn set_npc_location_to(&mut self, npc: &NodeHandle, player: &usize) -> Result<()> {
        let at = self.live.inner.state.node_location(*player).map_err(fail)?;
        self.live.npc_set_location_field(npc.node, at);
        Ok(())
    }
    fn npc_init(&mut self, npc: &NodeHandle) -> Result<()> {
        self.live.npc_init(npc.node).map_err(fail)
    }
    fn npc_move_step(&mut self, npc: &NodeHandle) -> Result<()> {
        // Entity.moveStep: west, south, east, north.
        let node = npc.node;
        let Some(at) = self.live.inner.state.node_location(node).map_err(fail)? else {
            return Err(Error::Null);
        };
        let [x, y, z] = at.coordinates();
        self.live
            .with_walk(|world| {
                for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                    let to = Location::new(x + dx, y + dy, z);
                    let path = world.find_path(node, to, crate::world::movement::DUMB, false)?;
                    if path.successful {
                        return world.walk_path(node, path);
                    }
                }
                Ok(())
            })
            .map_err(fail)
    }
    fn npc_face(&mut self, npc: &NodeHandle, player: &usize) -> Result<()> {
        let p = self.p(*player)?;
        self.live
            .npc_face(npc.node, Some(FaceTarget::Player(p.0)))
            .map(|_| ())
            .map_err(fail)
    }
    fn open_spirit_dialogue(
        &mut self,
        player: &usize,
        first: bool,
        npc: &NodeHandle,
    ) -> Result<()> {
        let p = self.p(*player)?;
        let file = File::new(SpiritFile { first });
        let interpreter = self.live.interpreter_of(&p);
        let opened = interpreter
            .open_file(self.live, Some(&file), &[Arg::Npc(P(npc.clone()))])
            .map_err(fail);
        self.live.inner.drain(&p);
        opened
    }
}

/// SpiritDialogue as a DialogueFile of the native interpreter.
pub struct SpiritFile {
    first: bool,
}

/// `SpiritHost` over the file and the live world.
struct Spirit<'a> {
    live: &'a mut Live,
    file: File<Live>,
}
impl SpiritHost for Spirit<'_> {
    fn stage(&mut self) -> Result<i32> {
        self.file.stage(self.live).map_err(fail)
    }
    fn set_stage(&mut self, stage: i32) -> Result<()> {
        self.file.set_stage(self.live, stage).map_err(fail)
    }
    fn npcl(&mut self, expression: Expression, message: &str) -> Result<()> {
        let expression = match expression {
            Expression::Neutral => FacialExpression::Neutral,
            other => return Err(Error::Binding(format!("SpiritDialogue's {other:?}"))),
        };
        let text: Vec<u16> = message.encode_utf16().collect();
        self.file
            .npcl(self.live, Some(expression), Some(&text))
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        self.file.end(self.live).map_err(fail)
    }
    fn base_end(&mut self) -> Result<()> {
        self.file.base_end(self.live).map_err(fail)
    }
    fn has_npc(&mut self) -> Result<bool> {
        Ok(self.file.npc().is_some())
    }
    fn poof_clear(&mut self) -> Result<()> {
        // poofClear(npc): its world pulse (super::implings runs the list).
        let npc = self.file.npc().ok_or(Error::Null)?;
        self.live.walk.hunter.implings.poofs.push((npc.node(), 0));
        Ok(())
    }
}

fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Index => d::Error::Index,
        Error::Cast => d::Error::Cast,
        other => d::Error::Binding(format!("{}: {other:?}", zone::DIALOGUE_CLASS)),
    }
}

impl FileBody<Live> for SpiritFile {
    fn class_name(&self) -> &str {
        zone::DIALOGUE_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let mut spirit = Spirit {
            live: host,
            file: this.clone(),
        };
        zone::spirit_handle(&mut spirit, self.first).map_err(dialogue_error)
    }
    fn end(&self, host: &mut Live, this: &File<Live>) -> d::Result<()> {
        let mut spirit = Spirit {
            live: host,
            file: this.clone(),
        };
        zone::spirit_end(&mut spirit).map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The MapZone ClassScanner makes for the MapArea.
pub struct PatchZoneArea;
impl zones::Behavior<Live> for PatchZoneArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
    ) -> zones::Result<bool> {
        // `clazz.areaEnter(e)`, then `super.enter(e)`.
        let player = host.patch_zone_player(entity)?;
        let mut z = std::mem::take(&mut host.round.patch_zone.zone);
        let entered = z.area_enter(&mut Zoned { live: host }, player.as_ref());
        host.round.patch_zone.zone = z;
        if let Some(node) = player
            && host.inner.players.contains_key(&node)
        {
            host.inner.drain(&P(entity.clone()));
        }
        entered.map_err(zerr)?;
        zones::base_enter(zone, host, entity)
    }
    fn leave(
        &self,
        _: &Zone<Live>,
        host: &mut Live,
        entity: &NodeHandle,
        _: bool,
    ) -> zones::Result<bool> {
        // `clazz.areaLeave(e, logout)`, then `super.leave` (true).
        let player = host.patch_zone_player(entity)?;
        host.round.patch_zone.zone.area_leave(player.as_ref());
        Ok(true)
    }
}

fn zerr(e: Error) -> zones::Error {
    match e {
        Error::Null => zones::Error::Null,
        Error::Cast => zones::Error::ClassCast,
        other => zones::Error::Binding(format!("{other:?}")),
    }
}

impl Live {
    fn patch_zone_player(&mut self, entity: &NodeHandle) -> zones::Result<Option<usize>> {
        Ok(match zones::Host::kind(self, entity)? {
            EntityKind::Player => Some(entity.node),
            _ => None,
        })
    }

    /// FarmingPatchZone's MapZone (ClassScanner): its three borders
    /// registered, then configured, when the class is in the scan.
    pub fn install_patch_zone(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&zone::CLASS) {
            return Ok(());
        }
        let name = format!("{}MapArea", zone::SIMPLE_NAME);
        let map_zone = Zone::new(Some(&name), true, &[], PatchZoneArea);
        for [x1, y1, x2, y2, z] in zone::borders() {
            map_zone
                .register(self, &Borders::with_plane(x1, y1, x2, y2, z))
                .map_err(|e| format!("{name}: {e:?}"))?;
        }
        map_zone
            .configure(self)
            .map_err(|e| format!("{name}: {e:?}"))?;
        self.round.patch_zone.installed = true;
        Ok(())
    }

    /// FarmingPatchZone.tick() (the first tick listener in the scan).
    pub fn patch_zone_tick(&mut self) -> std::result::Result<(), String> {
        if !self.round.patch_zone.installed {
            return Ok(());
        }
        let mut z = std::mem::take(&mut self.round.patch_zone.zone);
        let ticked = z.tick(&mut Zoned { live: self });
        self.round.patch_zone.zone = z;
        ticked.map_err(|e| format!("{}.tick: {e:?}", zone::CLASS))
    }
}
